// @vitest-environment node
import { describe, expect, it } from 'vitest';
import { treatmentKey, type GapTreatmentChoice } from './proposal-gap';
import type { ReconciliationCandidate, ReconciliationProposal } from './reconciliation.types';
import {
	answerFor,
	awaitingGesture,
	carryAnswers,
	clientInvoiceOptions,
	displayedProposals,
	withChoice,
	type ReviewAnswer,
} from './row-review';

const CHOOSE = { kind: 'choose', reason: 'several_customers' } as const;
const CONFIRM = { kind: 'confirm', reason: 'doubtful_name' } as const;

function facture(id: number, over: Partial<ReconciliationCandidate> = {}): ReconciliationCandidate {
	return {
		candidateType: 'invoice',
		invoiceId: id,
		supplierInvoiceId: null,
		contactName: `Client ${id}`,
		contactId: id,
		invoiceNumber: `F-${id}`,
		internalNumber: null,
		invoiceAmount: '100.00',
		invoiceTotalTtc: null,
		invoiceDate: '2026-05-10',
		dueDate: null,
		ruleId: null,
		ruleLabel: null,
		ruleMatchType: null,
		counterpartyAccountId: null,
		counterpartyAccountName: null,
		score: { total: 0.6, amountScore: 1, referenceScore: 0, contactScore: 1 },
		...over,
	};
}

function ligne(
	review: ReconciliationProposal['review'],
	candidates: ReconciliationCandidate[],
	amount = '100.00',
	tx = 1,
): ReconciliationProposal {
	return {
		bankTransactionId: tx,
		transaction: {
			bookingDate: '2026-05-15',
			valueDate: null,
			amount,
			currency: 'CHF',
			counterpartyName: 'Rossi Marc',
			details: '',
		},
		candidates,
		notice: null,
		review,
		alreadyBooked: null,
	};
}

const etat = (answers: [number, ReviewAnswer][] = [], treatments: [string, GapTreatmentChoice][] = []) => ({
	answers: new Map(answers),
	treatments: new Map(treatments),
});

/** La ligne telle que l'écran la montre, et ce qu'elle attend. */
function attend(p: ReconciliationProposal, s: ReturnType<typeof etat>) {
	return awaitingGesture(displayedProposals([p], s.answers)[0], s);
}

describe('awaitingGesture — un seul mécanisme (Story 116-6, AC-5)', () => {
	const deux = [facture(1), facture(2)];
	const perte: GapTreatmentChoice = { kind: 'loss', gap: -1000n };

	it('rien à dire', () => {
		expect(attend(ligne(null, deux), etat())).toBeNull();
		// Un serveur antérieur n'envoie pas `review`.
		expect(attend(ligne(undefined, deux), etat())).toBeNull();
		expect(attend(ligne(null, []), etat())).toBeNull();
	});

	it('choix, confirmation, écart : la table des trois gestes', () => {
		const choix = ligne(CHOOSE, deux);
		expect(attend(choix, etat())).toBe('choose');
		expect(attend(choix, etat([[1, answerFor(choix, 2, 'choice')!]]))).toBeNull();

		const doute = ligne(CONFIRM, deux);
		expect(attend(doute, etat())).toBe('confirm');
		expect(attend(doute, etat([[1, answerFor(doute, 1, 'confirmation')!]]))).toBeNull();
		// Un choix vaut confirmation.
		expect(attend(doute, etat([[1, answerFor(doute, 2, 'choice')!]]))).toBeNull();

		const ecart = ligne(null, deux, '99.90');
		expect(attend(ecart, etat())).toBe('gap');
		expect(attend(ecart, etat([], [[treatmentKey(ecart)!, perte]]))).toBeNull();
	});

	it('le geste sur la facture passe avant l’écart, qui attend ensuite', () => {
		const p = ligne(CONFIRM, deux, '99.90');
		expect(attend(p, etat())).toBe('confirm');
		expect(attend(p, etat([[1, answerFor(p, 1, 'confirmation')!]]))).toBe('gap');
	});

	it('une confirmation ne vaut pas choix : « review » devenu « choose », la ligne attend', () => {
		const avant = ligne(CONFIRM, deux);
		const { answers, lost } = carryAnswers([ligne(CHOOSE, deux)], new Map([[1, answerFor(avant, 1, 'confirmation')!]]), new Set());
		expect(lost.size).toBe(0);
		expect(attend(ligne(CHOOSE, deux), { answers, treatments: new Map() })).toBe('choose');
	});
});

describe('withChoice (AC-8)', () => {
	it('met la facture choisie en tête, sans toucher la ligne reçue', () => {
		const p = ligne(CHOOSE, [facture(1), facture(2), facture(3)]);
		expect(withChoice(p, 3).candidates.map((c) => c.invoiceId)).toEqual([3, 1, 2]);
		expect(p.candidates.map((c) => c.invoiceId)).toEqual([1, 2, 3]);
	});

	it('facture absente ou déjà en tête : la ligne telle quelle', () => {
		const p = ligne(CHOOSE, [facture(1), facture(2)]);
		expect(withChoice(p, 9)).toBe(p);
		expect(withChoice(p, 1)).toBe(p);
	});
});

describe('carryAnswers — au rechargement (AC-8)', () => {
	const p = ligne(CHOOSE, [facture(1), facture(2)], '99.90');
	const choix = new Map([[1, answerFor(p, 2, 'choice')!]]);

	it('le choix d’une facture non première tient, et l’écart se lit sur elle', () => {
		const { answers, lost } = carryAnswers([p], choix, new Set());
		expect(lost.size).toBe(0);
		const vue = displayedProposals([p], answers)[0];
		expect(vue.candidates[0].invoiceId).toBe(2);
		const traites = new Map<string, GapTreatmentChoice>([[treatmentKey(vue)!, { kind: 'loss', gap: -1000n }]]);
		expect(awaitingGesture(vue, { answers, treatments: traites })).toBeNull();
	});

	it.each([
		['reste dû changé', [facture(1), facture(2, { invoiceAmount: '60.00' })]],
		['frais changés', [facture(1), facture(2, { unpaidReminderFees: '10.00' })]],
		['facture partie', [facture(1)]],
	])('le choix tombe et la ligne le dit : %s', (_, candidates) => {
		const { answers, lost } = carryAnswers([ligne(CHOOSE, candidates)], choix, new Set());
		expect(answers.size).toBe(0);
		expect([...lost]).toEqual([1]);
	});

	it('une confirmation tombe si la première facture a changé', () => {
		const doute = ligne(CONFIRM, [facture(1), facture(2)]);
		const oui = new Map([[1, answerFor(doute, 1, 'confirmation')!]]);
		expect(carryAnswers([doute], oui, new Set()).answers.size).toBe(1);
		const autre = carryAnswers([ligne(CONFIRM, [facture(2), facture(1)])], oui, new Set());
		expect(autre.answers.size).toBe(0);
		expect([...autre.lost]).toEqual([1]);
	});

	it('la phrase tient d’un rechargement à l’autre ; une transaction partie s’oublie', () => {
		expect([...carryAnswers([p], new Map(), new Set([1])).lost]).toEqual([1]);
		const { answers, lost } = carryAnswers([], choix, new Set([1]));
		expect([answers.size, lost.size]).toEqual([0, 0]);
	});
});

describe('clientInvoiceOptions — la liste du panneau (AC-7)', () => {
	it('les factures client seules, par nom, date, puis identifiant', () => {
		const p = ligne(CHOOSE, [
			facture(4, { contactName: 'Rossi Marc', invoiceDate: '2026-05-01' }),
			facture(3, { contactName: 'Anna Rossi', invoiceDate: '2026-05-02' }),
			facture(2, { contactName: 'Anna Rossi', invoiceDate: '2026-05-02', contactId: 3 }),
			facture(1, { contactName: 'Anna Rossi', invoiceDate: '2026-04-30', contactId: 3 }),
			facture(0, { candidateType: 'rule', invoiceId: null }),
		]);
		expect(clientInvoiceOptions(p).map((o) => o.invoiceId)).toEqual([1, 2, 3, 4]);
		expect(clientInvoiceOptions(p).map((o) => o.client)).toEqual([
			'Anna Rossi',
			'Anna Rossi',
			'Anna Rossi',
			'Rossi Marc',
		]);
	});

	it('homonymes : le numéro de client et la localité suivent le nom, s’ils existent', () => {
		const p = ligne(CHOOSE, [
			facture(1, { contactName: 'Marc Rossi', clientNumber: 'C-7', contactCity: 'Lausanne' }),
			facture(2, { contactName: 'Marc Rossi', clientNumber: null, contactCity: 'Vevey' }),
			facture(3, { contactName: 'Marc Rossi' }),
			facture(4, { contactName: 'Zoé', clientNumber: 'C-9', contactCity: 'Bulle' }),
		]);
		expect(clientInvoiceOptions(p).map((o) => o.client)).toEqual([
			'Marc Rossi (C-7, Lausanne)',
			'Marc Rossi (Vevey)',
			'Marc Rossi',
			'Zoé',
		]);
	});
});
