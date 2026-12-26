// Story 84-3b (AC-1, AC-3, AC-7, AC-8, C-3b-8, C-3b-13, C-3b-14) — libellés des statuts et des
// genres (switch littéraux, valeur inconnue brute), notice réduite au repli (jamais le code brut),
// abréviation d'empreinte, montant au signe dit en lettres, condition d'écriture.

import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
}));

import {
	VAT_RETURN_NOTICE_CODES,
	shortHash,
	vatReturnKindLabel,
	vatReturnNoticeAction,
	vatReturnNoticeDeclaredDelta,
	vatReturnNoticeLabel,
	vatReturnPayablePhrase,
	vatReturnStatusLabel,
	formatRfReference,
	unsignedAmountString,
	amountTwoDecimals,
	vatReturnPaymentStatusLabel,
	vatReturnServedNoticeLabel,
	vatSettlementCancelBlockedLabel,
	vatReturnRefLabel,
	vatReturnHref,
} from './vat-returns-labels';
import { buildVatFormSearch } from '$lib/features/vat-form/vat-form-url';
import { canWriteVatReturns } from './vat-returns-access';

afterEach(() => vi.restoreAllMocks());

describe('vatReturnStatusLabel', () => {
	it('les cinq statuts, et une valeur inconnue brute', () => {
		expect(vatReturnStatusLabel('none')).toBe('Non déposée');
		expect(vatReturnStatusLabel('draft')).toBe('Brouillon');
		expect(vatReturnStatusLabel('filed')).toBe('Déposée');
		expect(vatReturnStatusLabel('reopened')).toBe('Rouverte');
		expect(vatReturnStatusLabel('superseded')).toBe('Remplacée');
		expect(vatReturnStatusLabel('archived')).toBe('archived');
	});
});

describe('vatReturnKindLabel', () => {
	it('les trois genres, et un genre inconnu brut', () => {
		expect(vatReturnKindLabel('initial')).toBe('Décompte initial');
		expect(vatReturnKindLabel('correction')).toBe('Décompte rectificatif');
		expect(vatReturnKindLabel('annual')).toBe('Concordance annuelle');
		expect(vatReturnKindLabel('x')).toBe('x');
	});
});

describe('vatReturnNoticeLabel (C-3b-13, Story 84-4b AC-5)', () => {
	it('les cinq codes de 84-4a et celui de 84-5 (littéral, arbitrage A7)', () => {
		expect([...VAT_RETURN_NOTICE_CODES]).toEqual([
			'BOOKS_LOCK_COVERS_PERIOD',
			'FISCAL_YEAR_CLOSED_IN_PERIOD',
			'ANNUAL_RECONCILIATION_FILED',
			'PRESCRIPTION_LIKELY',
			'PRESCRIPTION_ABSOLUTE',
			'PERIOD_REOPENED',
			'CORRECTION_DRAFT_ORPHANED',
		]);
	});

	it('Story 84-7 (AC-12) — CORRECTION_DRAFT_ORPHANED : les périodes, sans avertissement', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const t = vatReturnNoticeLabel({
			code: 'CORRECTION_DRAFT_ORPHANED',
			params: { periods: [{ period: 2, returnId: 41 }, { period: 3, returnId: 42 }] },
		});
		expect(t).toBe(
			'Brouillons rectificatifs devenus sans objet (périodes 2, 3) : la concordance a déclaré les corrections de ces périodes et les a regelées ; ces brouillons ne se déposent plus. Supprimez-les ; si une correction reste à faire, rouvrez la période.',
		);
		expect(warn).not.toHaveBeenCalled();
	});

	it('une phrase par code, variables en forme suisse, jamais le code brut ni de console.warn', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const lock = vatReturnNoticeLabel({
			code: 'BOOKS_LOCK_COVERS_PERIOD',
			params: { booksLockedThrough: '2025-06-30', periodEnd: '2025-03-31' },
		});
		expect(lock).toContain('30.06.2025');
		expect(lock).toContain('31.03.2025');
		expect(lock).toContain('verrou de période');
		const fy = vatReturnNoticeLabel({ code: 'FISCAL_YEAR_CLOSED_IN_PERIOD', params: { fiscalYearNames: ['2024', '2025'] } });
		expect(fy).toContain('2024, 2025');
		const annual = vatReturnNoticeLabel({
			code: 'ANNUAL_RECONCILIATION_FILED',
			params: { year: 2025, annualReturnId: 12, filedAt: '2026-04-01T08:00:00', declaredDelta: [] },
		});
		expect(annual).toContain('concordance annuelle est déposée pour 2025');
		expect(annual).toContain('ne pas déclarer deux fois la même différence');
		const likely = vatReturnNoticeLabel({ code: 'PRESCRIPTION_LIKELY', params: { year: 2018, prescribedFrom: '2024-01-01' } });
		expect(likely).toContain('01.01.2024');
		const absolue = vatReturnNoticeLabel({
			code: 'PRESCRIPTION_ABSOLUTE',
			params: { year: 2013, absolutelyPrescribedFrom: '2024-01-01' },
		});
		expect(absolue).toContain('aucune interruption ne la prolonge');
		for (const t of [lock, fy, annual, likely, absolue]) {
			expect(t).not.toMatch(/[A-Z]{3,}_[A-Z_]+/);
			expect(t).not.toContain('vat-returns-notice-');
		}
		expect(warn).not.toHaveBeenCalled();
	});

	it('paramètres en plus ignorés sans erreur', () => {
		expect(
			vatReturnNoticeLabel({ code: 'PRESCRIPTION_LIKELY', params: { year: 2018, prescribedFrom: '2024-01-01', extra: 1 } }),
		).toContain('2018');
	});

	it('code inconnu : phrase générique et console.warn, jamais le code', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const t = vatReturnNoticeLabel({ code: 'PERIOD_REOPENED_X', params: {} });
		expect(t).toContain('point à vérifier');
		expect(t).not.toContain('PERIOD_REOPENED_X');
		expect(warn).toHaveBeenCalledTimes(1);
	});

	it('Story 84-5 (A7) — PERIOD_REOPENED : les périodes, nombres ou objets, sans avertissement', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const t = vatReturnNoticeLabel({
			code: 'PERIOD_REOPENED',
			params: { periods: [{ period: 2, declaredDelta: [] }, { period: 4 }] },
		});
		expect(t).toBe(
			'Périodes rouvertes (2, 4) : elles sont regelées au dépôt de la concordance annuelle ; leurs corrections sont déclarées par elle.',
		);
		expect(vatReturnNoticeLabel({ code: 'PERIOD_REOPENED', params: { periods: [3] } })).toContain('(3)');
		expect(warn).not.toHaveBeenCalled();
	});
});

describe('vatReturnNoticeAction et vatReturnNoticeDeclaredDelta (AC-5)', () => {
	it('lien d’action : verrou → Paramètres, exercice → Exercices, concordance → sa vue ; prescription : aucun', () => {
		expect(vatReturnNoticeAction({ code: 'BOOKS_LOCK_COVERS_PERIOD', params: {} })?.href).toBe('/settings');
		expect(vatReturnNoticeAction({ code: 'FISCAL_YEAR_CLOSED_IN_PERIOD', params: {} })?.href).toBe('/settings/fiscal-years');
		expect(
			vatReturnNoticeAction({ code: 'ANNUAL_RECONCILIATION_FILED', params: { annualReturnId: 12, year: 2025 } })?.href,
		).toBe('/vat?returnId=12');
		expect(vatReturnNoticeAction({ code: 'PRESCRIPTION_LIKELY', params: {} })).toBeNull();
		expect(vatReturnNoticeAction({ code: 'PRESCRIPTION_ABSOLUTE', params: {} })).toBeNull();
		expect(vatReturnNoticeAction({ code: 'X', params: {} })).toBeNull();
		// identifiant invalide : pas de lien
		expect(vatReturnNoticeAction({ code: 'ANNUAL_RECONCILIATION_FILED', params: { annualReturnId: 'a' } })).toBeNull();
	});

	it('Story 84-7 (AC-12, C-7-5) — brouillon orphelin : un lien s’il n’y en a qu’un, aucun s’il y en a plusieurs', () => {
		const un = vatReturnNoticeAction({
			code: 'CORRECTION_DRAFT_ORPHANED',
			params: { periods: [{ period: 2, returnId: 41 }] },
		});
		expect(un?.href).toBe('/vat?returnId=41');
		expect(un?.label).toBe('Voir le brouillon');
		expect(
			vatReturnNoticeAction({
				code: 'CORRECTION_DRAFT_ORPHANED',
				params: { periods: [{ period: 2, returnId: 41 }, { period: 3, returnId: 42 }] },
			}),
		).toBeNull();
		expect(
			vatReturnNoticeAction({ code: 'CORRECTION_DRAFT_ORPHANED', params: { periods: [{ period: 2, returnId: 'x' }] } }),
		).toBeNull();
		expect(vatReturnNoticeAction({ code: 'CORRECTION_DRAFT_ORPHANED', params: {} })).toBeNull();
	});

	it('declaredDelta : une ligne par élément dans l’ordre servi, libellé du chiffre, montant suisse ; vide → rien', () => {
		const n = (declaredDelta: unknown) => ({
			code: 'ANNUAL_RECONCILIATION_FILED',
			params: { year: 2025, annualReturnId: 12, filedAt: '2026-04-01T08:00:00', declaredDelta },
		});
		expect(vatReturnNoticeDeclaredDelta(n([]))).toEqual([]);
		expect(vatReturnNoticeDeclaredDelta(n(undefined))).toEqual([]);
		const lignes = vatReturnNoticeDeclaredDelta(
			n([
				{ box: 500, amount: '1250.00' },
				{ box: 200, amount: '-80.00' },
			]),
		);
		expect(lignes).toEqual([
			{ box: 500, label: 'Montant à payer', amount: '1’250.00' },
			{ box: 200, label: 'Total des contre-prestations convenues', amount: '-80.00' },
		]);
		expect(vatReturnNoticeDeclaredDelta({ code: 'PRESCRIPTION_LIKELY', params: {} })).toEqual([]);
	});

	it('Story 86-5b (passe P4, M2) — période TDFN : le 415 et le 479 sous les intitulés du formulaire TDFN', () => {
		const n = {
			code: 'ANNUAL_RECONCILIATION_FILED',
			params: { declaredDelta: [{ box: 415, amount: '10.00' }, { box: 479, amount: '-10.00' }] },
		};
		const tdfn = vatReturnNoticeDeclaredDelta(n, 'net_tax_rate').map((l) => l.label);
		expect(tdfn).toEqual([
			'Corrections en cas de prise en charge dans le cadre de la procédure de déclaration (art. 38)',
			'Total du crédit d’impôt',
		]);
		expect(tdfn.join(' ')).not.toContain('préalable');
		expect(vatReturnNoticeDeclaredDelta(n).map((l) => l.label)[1]).toBe('Total de l’impôt préalable');
	});
});

describe('shortHash (C-3b-14)', () => {
	it('plus de douze caractères : les douze premiers suivis de « … »', () => {
		expect(shortHash('abcdef0123456789')).toBe('abcdef012345…');
	});
	it('douze caractères et moins : inchangée', () => {
		expect(shortHash('abcdef012345')).toBe('abcdef012345');
		expect(shortHash('abc')).toBe('abc');
	});
});

describe('vatReturnPayablePhrase', () => {
	it('positif ou nul : à payer ; négatif : à recevoir, montant sans signe', () => {
		expect(vatReturnPayablePhrase('338.89')).toBe('338.89 à payer à l’AFC');
		expect(vatReturnPayablePhrase('0.00')).toBe('0.00 à payer à l’AFC');
		expect(vatReturnPayablePhrase('-0.00')).toBe('0.00 à payer à l’AFC');
		expect(vatReturnPayablePhrase('-1250.50')).toBe('1’250.50 à recevoir de l’AFC');
	});

	it('Story 84-4b, revue P2 (L-7) : un zéro négatif écrit autrement (« -.00 ») reste « à payer » — règle commune de l’écart', () => {
		expect(vatReturnPayablePhrase('-.00')).toBe('0.00 à payer à l’AFC');
	});
});

describe('canWriteVatReturns', () => {
	it('Administrateur et Comptable ; ni Consultation ni absence de rôle', () => {
		expect(canWriteVatReturns('Admin')).toBe(true);
		expect(canWriteVatReturns('Comptable')).toBe(true);
		expect(canWriteVatReturns('Consultation')).toBe(false);
		expect(canWriteVatReturns(undefined)).toBe(false);
		expect(canWriteVatReturns(null)).toBe(false);
	});
});

// Story tva4b-5 (AC-3, AC-5, AC-8, AC-10, AC-11, C-5-11, C-5-14) — statut du paiement, référence RF
// groupée, phrase servie des avertissements, raison d'une annulation impossible, montant sans signe.
describe('tva4b-5 — formatRfReference', () => {
	it('groupes de quatre, longueur non multiple de quatre, vide', () => {
		expect(formatRfReference('RF18539007547034')).toBe('RF18 5390 0754 7034');
		expect(formatRfReference('RF18539007547034X')).toBe('RF18 5390 0754 7034 X');
		expect(formatRfReference('')).toBe('');
	});
});

describe('tva4b-5 — unsignedAmountString', () => {
	it('retire le seul « - » de tête, laisse le reste', () => {
		expect(unsignedAmountString('-1250.00')).toBe('1250.00');
		expect(unsignedAmountString('  -3.5 ')).toBe('3.5');
		expect(unsignedAmountString('1250.00')).toBe('1250.00');
	});
});

describe('tva4b-5 (revue P2, issue 15) — amountTwoDecimals', () => {
	it('retire les zéros de queue au-delà du centime, complète, ne coupe jamais une décimale significative', () => {
		expect(amountTwoDecimals('338.8500')).toBe('338.85');
		expect(amountTwoDecimals('1250.0000')).toBe('1250.00');
		expect(amountTwoDecimals('1250')).toBe('1250.00');
		expect(amountTwoDecimals('3.5')).toBe('3.50');
		expect(amountTwoDecimals('338.8501')).toBe('338.8501');
		expect(amountTwoDecimals('abc')).toBe('abc');
	});
});

describe('tva4b-5 — vatReturnPaymentStatusLabel', () => {
	it('quatre statuts ; « Reçu » pour un remboursement payé', () => {
		expect(vatReturnPaymentStatusLabel('open', false)).toBe('Ouvert');
		expect(vatReturnPaymentStatusLabel('overdue', false)).toBe('En retard');
		expect(vatReturnPaymentStatusLabel('nothing_due', false)).toBe('Rien à payer');
		expect(vatReturnPaymentStatusLabel('paid', false)).toBe('Payé');
		expect(vatReturnPaymentStatusLabel('paid', true)).toBe('Reçu');
	});
	it('valeur inconnue : brute, avec un avertissement en console', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		expect(vatReturnPaymentStatusLabel('weird', false)).toBe('weird');
		expect(warn).toHaveBeenCalled();
	});
});

describe('tva4b-5 — vatReturnServedNoticeLabel (C-5-14)', () => {
	it('le message du serveur, tel quel', () => {
		expect(vatReturnServedNoticeLabel({ code: 'VAT_SETTLEMENT_DATE_MOVED', params: {}, message: 'Date déplacée.' })).toBe(
			'Date déplacée.',
		);
	});
	it('message vide ou absent : la phrase de vatReturnNoticeLabel (générique pour un code inconnu)', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const generique = 'Kesh signale un point à vérifier sur ce dépôt ; le journal d’audit en garde le détail.';
		expect(vatReturnServedNoticeLabel({ code: 'X_NEUF', params: {}, message: '  ' })).toBe(generique);
		expect(vatReturnServedNoticeLabel({ code: 'X_NEUF', params: {} })).toBe(generique);
		expect(warn).toHaveBeenCalled();
	});
});

describe('tva4b-5 — vatSettlementCancelBlockedLabel', () => {
	it('les deux raisons, puis une inconnue brute', () => {
		expect(vatSettlementCancelBlockedLabel('VAT_SETTLEMENT_PAID')).toBe(
			'Le paiement est rapproché : annulez d’abord le rapprochement, depuis le détail de l’import bancaire.',
		);
		expect(vatSettlementCancelBlockedLabel('VAT_SETTLEMENT_LATER_VERSION_SETTLED')).toBe(
			'Une version plus récente est comptabilisée : annulez d’abord la sienne.',
		);
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		expect(vatSettlementCancelBlockedLabel('AUTRE')).toBe('AUTRE');
		expect(warn).toHaveBeenCalled();
	});
});

describe('tva4b-6 (AC-14) — vatReturnRefLabel, vatReturnHref, unsignedAmountString', () => {
	it('initial : la période seule', () => {
		expect(vatReturnRefLabel({ year: 2026, period: 2, periodicity: 'quarterly', kind: 'initial', revision: 1 })).toBe(
			'Trimestre 2 de 2026',
		);
		expect(vatReturnRefLabel({ year: 2026, period: 1, periodicity: 'yearly', kind: 'initial' })).toBe('Année 2026');
	});
	it('correction : la période, le genre et la révision (jamais `version`)', () => {
		expect(vatReturnRefLabel({ year: 2026, period: 2, periodicity: 'quarterly', kind: 'correction', revision: 2 })).toBe(
			'Trimestre 2 de 2026 — Décompte rectificatif, version 2',
		);
		expect(vatReturnRefLabel({ year: 2026, period: 2, periodicity: 'quarterly', kind: 'correction' })).toBe(
			'Trimestre 2 de 2026 — Décompte rectificatif',
		);
	});
	it('annual : « Concordance annuelle { year } »', () => {
		expect(vatReturnRefLabel({ year: 2025, period: 0, periodicity: 'quarterly', kind: 'annual', revision: 1 })).toBe(
			'Concordance annuelle 2025',
		);
	});
	it('périodicité inconnue : le repli du helper (« année / n »)', () => {
		expect(vatReturnRefLabel({ year: 2026, period: 3, periodicity: 'weekly', kind: 'initial' })).toBe('2026 / 3');
	});
	it('vatReturnHref égale l’adresse de buildVatFormSearch', () => {
		expect(vatReturnHref(42)).toBe(
			`/vat?${buildVatFormSearch({ year: null, period: null, box: null, rate: null, returnId: 42 })}`,
		);
		expect(vatReturnHref(42)).toBe('/vat?returnId=42');
	});
	it('unsignedAmountString : chaîne vide inchangée', () => {
		expect(unsignedAmountString('-12.50')).toBe('12.50');
		expect(unsignedAmountString('12.50')).toBe('12.50');
		expect(unsignedAmountString('')).toBe('');
	});
});
