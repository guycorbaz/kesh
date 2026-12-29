// @vitest-environment node
// Story 116-2b (#223) — le loyer réglé, ceux qui resteront dus, deux paiements pour un même loyer.
// Montants, noms et immeubles inventés.
import { describe, expect, it } from 'vitest';
import type { OpenRent, ReconciliationProposal } from './reconciliation.types';
import type { GapTreatmentChoice } from './proposal-gap';
import { overpaidRents, rentSummary } from './rent-remaining';
import { choiceScope, clientInvoiceOptions } from './row-review';

/** Le loyer du mois `m` de 2026, dû le 1er. */
function mois(m: number, over: Partial<OpenRent> = {}): OpenRent {
	const mm = String(m).padStart(2, '0');
	return {
		invoiceId: m,
		invoiceNumber: `L-${mm}`,
		leaseId: 1,
		unitLabel: 'Appartement 3',
		buildingName: 'Les Tilleuls',
		periodStart: `2026-${mm}-01`,
		periodEnd: `2026-${mm}-28`,
		amountDue: '1500.00',
		dueDate: `2026-${mm}-01`,
		...over,
	};
}

/** Un paiement du 15 mai 2026 pour le loyer `vise`, parmi `ouverts`. */
function ligne(
	vise: OpenRent,
	ouverts: OpenRent[],
	amount = '1500.00',
	{ tx = 1, fees = '0.00' }: { tx?: number; fees?: string } = {},
): ReconciliationProposal {
	return {
		bankTransactionId: tx,
		transaction: {
			bookingDate: '2026-05-16',
			valueDate: '2026-05-15',
			amount,
			currency: 'CHF',
			counterpartyName: null,
			details: '',
		},
		candidates: [
			{
				candidateType: 'invoice',
				invoiceId: vise.invoiceId,
				supplierInvoiceId: null,
				contactName: 'Jeanne Duval',
				contactId: 7,
				invoiceNumber: vise.invoiceNumber,
				internalNumber: null,
				invoiceAmount: vise.amountDue,
				invoiceTotalTtc: null,
				invoiceDate: vise.periodStart,
				dueDate: vise.dueDate,
				unpaidReminderFees: fees,
				leaseId: vise.leaseId,
				leaseKind: 'rent',
				leasePeriodStart: vise.periodStart,
				leasePeriodEnd: vise.periodEnd,
				openRents: ouverts,
				ruleId: null,
				ruleLabel: null,
				ruleMatchType: null,
				counterpartyAccountId: null,
				counterpartyAccountName: null,
				score: { total: 0.6, amountScore: 1, referenceScore: 0, contactScore: 1 },
			},
		],
		notice: null,
		review: null,
		alreadyBooked: null,
	};
}

const reglages = {
	threshold: '0.05',
	maxDifference: '5.00',
	designated: { roundingAccountId: 6960 },
} as unknown as Parameters<typeof rentSummary>[1];
const ids = (l: { invoiceId: number }[]) => l.map((r) => r.invoiceId);

describe('rentSummary — ce que la ligne annonce (AC-6)', () => {
	const ouverts = [mois(2), mois(3), mois(4), mois(6)];

	it('le mois réglé, les mois échus restants, puis ceux à échoir', () => {
		const s = rentSummary(ligne(ouverts[0], ouverts), undefined, undefined)!;
		expect([s.period, s.partly]).toEqual(['01.02.2026 – 28.02.2026', false]);
		expect(ids(s.overdue)).toEqual([3, 4]);
		expect(ids(s.notYetDue)).toEqual([6]);
		expect(s.more).toBeNull();
		expect(s.overdue[0].period).toBe('01.03.2026 – 28.03.2026');
		expect(s.overdue[0].due).toMatch(/^1.?500\.00$/);
		expect(s.overdue[0].dueDate).toBe('01.03.2026');
	});

	it('un autre mois choisi : le plus ancien reste dû', () => {
		expect(ids(rentSummary(ligne(ouverts[2], ouverts), undefined, undefined)!.overdue)).toEqual([2, 3]);
	});

	it('un seul loyer dû, ou une facture ordinaire : rien', () => {
		expect(rentSummary(ligne(ouverts[0], [ouverts[0]]), undefined, undefined)).toBeNull();
		const p = ligne(ouverts[0], []);
		p.candidates[0] = { ...p.candidates[0], leaseKind: null, openRents: undefined };
		expect(rentSummary(p, undefined, undefined)).toBeNull();
	});

	it('échu le jour même du paiement : échu ; sans échéance : échu', () => {
		const jour = [mois(2), mois(5, { dueDate: '2026-05-15' }), mois(6, { dueDate: '2026-05-16' }), mois(7, { dueDate: null })];
		const s = rentSummary(ligne(jour[0], jour), undefined, undefined)!;
		expect([ids(s.overdue), ids(s.notYetDue)]).toEqual([[5, 7], [6]]);
	});

	it('tous à échoir : un seul groupe, annoncé tout de même', () => {
		const s = rentSummary(ligne(mois(5), [mois(5), mois(6), mois(7)]), undefined, undefined)!;
		expect([ids(s.overdue), ids(s.notYetDue)]).toEqual([[], [6, 7]]);
	});

	it('paiement partiel au-delà du seuil : le reste du mois visé reste dû', () => {
		const p = ligne(ouverts[0], ouverts, '1400.00');
		const s = rentSummary(p, reglages, undefined)!;
		expect(s.partly).toBe(true);
		expect(s.overdue.map((r) => [r.invoiceId, r.due])[0]).toEqual([2, '100.00']);
		// Réglages pas encore lus : le reste n'est pas annoncé, la question peut encore venir.
		expect(ids(rentSummary(p, undefined, undefined)!.overdue)).toEqual([3, 4]);
	});

	it('jusqu’au seuil : rien tant que Kesh demande ; gardé, il reste dû ; abandonné, non', () => {
		const p = ligne(ouverts[0], ouverts, '1499.97');
		const cas: [GapTreatmentChoice | undefined, number[], boolean][] = [
			[undefined, [3, 4], true],
			[{ kind: 'partial', gap: -300n }, [2, 3, 4], true],
			[{ kind: 'account', gap: -300n, accountId: 6960, accountLabel: '6960' }, [3, 4], false],
		];
		for (const [traitement, restants, partly] of cas) {
			const s = rentSummary(p, reglages, traitement)!;
			expect([ids(s.overdue), s.partly], JSON.stringify(traitement?.kind)).toEqual([restants, partly]);
		}
	});

	it('plus de six mois, les deux groupes comptés ensemble : les six plus anciens, puis nombre et total', () => {
		const neuf = [1, 2, 3, 4, 5, 6, 7, 8, 9].map((m) => mois(m, { amountDue: m === 9 ? '1200.50' : '1500.00' }));
		const s = rentSummary(ligne(neuf[0], neuf), undefined, undefined)!;
		expect([ids(s.overdue), ids(s.notYetDue)]).toEqual([
			[2, 3, 4, 5],
			[6, 7],
		]);
		expect(s.more!.count).toBe(2);
		expect(s.more!.total).toMatch(/^2.?700\.50$/);
		const sept = neuf.slice(0, 7);
		expect(rentSummary(ligne(sept[0], sept), undefined, undefined)!.more, 'six restants').toBeNull();
	});

	it('plusieurs baux : l’immeuble et l’objet accompagnent chaque mois ; un seul bail, non', () => {
		const parc = mois(4, { invoiceId: 40, leaseId: 2, unitLabel: 'Place 12', amountDue: '100.00' });
		const s = rentSummary(ligne(ouverts[0], [ouverts[0], parc]), undefined, undefined)!;
		expect(s.period).toBe('01.02.2026 – 28.02.2026, Les Tilleuls, Appartement 3');
		expect(s.overdue[0].period).toBe('01.04.2026 – 28.04.2026, Les Tilleuls, Place 12');
	});
});

describe('overpaidRents — deux lignes pour le même loyer (AC-8)', () => {
	const mai = mois(5);
	it('une ligne seule n’est jamais retenue, frais payés compris', () => {
		expect(overpaidRents([ligne(mai, [mai], '1520.00', { fees: '20.00' })])).toEqual([]);
		expect(overpaidRents([ligne(mai, [mai], '1520.00')])).toEqual([]);
	});

	it('deux lignes : retenues au-delà du reste dû et des frais, admises en deux moitiés', () => {
		const deux = (a: string, b: string, fees = '0.00') =>
			overpaidRents([ligne(mai, [mai], a, { tx: 1, fees }), ligne(mai, [mai], b, { tx: 2, fees })]);
		expect(deux('1500.00', '1500.00')).toMatchObject([
			{ invoiceId: 5, period: '01.05.2026 – 28.05.2026', line: { bankTransactionId: 1 } },
		]);
		expect(deux('750.00', '750.00')).toEqual([]);
		expect(deux('750.00', '750.01')).toHaveLength(1);
		expect(deux('750.00', '770.00', '20.00')).toEqual([]);
		expect(deux('750.00', '770.01', '20.00')).toHaveLength(1);
	});

	it('deux loyers différents : rien', () => {
		const juin = mois(6);
		expect(overpaidRents([ligne(mai, [mai, juin]), ligne(juin, [mai, juin], '1500.00', { tx: 2 })])).toEqual([]);
	});
});

describe('la liste de choix d’un loyer (AC-2, AC-7)', () => {
	const [fevrier, mars] = [mois(2), mois(3)];
	const p = ligne(fevrier, [fevrier, mars]);
	const [c] = p.candidates;
	const autre = { ...c, invoiceId: 90, contactId: 8, contactName: 'Marc Rossi', leaseId: 9, openRents: [mois(2, { invoiceId: 90, leaseId: 9, unitLabel: 'Studio' })] };
	const ordinaire = { ...c, invoiceId: 91, leaseKind: null, leaseId: null, openRents: [] };
	const deMars = { ...c, invoiceId: 3, invoiceNumber: 'L-03', leasePeriodStart: '2026-03-01', invoiceDate: '2026-03-01' };

	it('réduite aux loyers du même client ; entière sinon', () => {
		const tous = { ...p, candidates: [c, autre, ordinaire, deMars] };
		expect(ids(clientInvoiceOptions(tous, 'rents'))).toEqual([2, 3]);
		expect(ids(clientInvoiceOptions(tous))).toEqual([2, 91, 3, 90]);
	});

	it('la période d’un loyer, l’objet si la liste montre plusieurs baux', () => {
		expect(clientInvoiceOptions({ ...p, candidates: [c, deMars] })[0].rent).toEqual({
			start: '01.02.2026',
			end: '28.02.2026',
			unit: '',
		});
		const [duval, , rossi] = clientInvoiceOptions({ ...p, candidates: [c, ordinaire, autre] });
		expect([duval.rent?.unit, rossi.rent?.unit]).toEqual([', Les Tilleuls, Appartement 3', ', Les Tilleuls, Studio']);
		expect(clientInvoiceOptions({ ...p, candidates: [ordinaire] })[0].rent).toBeNull();
	});

	it('le bouton : loyers du client sans doute du serveur, toutes les factures avec, rien sans autre loyer', () => {
		const vide = new Map();
		const choix = { kind: 'confirm', reason: 'old_rent_unknown_payer' } as const;
		expect(choiceScope({ ...p, candidates: [c, deMars] }, vide)).toBe('rents');
		expect(choiceScope({ ...p, candidates: [c, deMars], review: choix }, vide)).toBe('all');
		expect(choiceScope({ ...p, candidates: [c, autre, ordinaire] }, vide)).toBeNull();
		expect(choiceScope({ ...p, review: choix }, vide)).toBeNull();
	});
});
