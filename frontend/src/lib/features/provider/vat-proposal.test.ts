// Story 82-5b (AC-1, AC-2, AC-8) — les fonctions pures du code TVA d'une proposition : ce que le
// corps envoie (`vatCodeIdToSend`), ce que la ligne montre (`vatLineForm`, jumelle, testée sur les
// mêmes cas), les codes du sélecteur (`selectorCodes`), l'offre du choix (`vatChoiceOffered`) et
// les textes (`vatLineText`).
//
// ⚠️ Aucun nom de code écrit en dur (renommage de 81-1c) : les codes de la fixture du jeu suisse se
// retrouvent par genre, catégorie et chiffre.

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import { jeuSuisse, codeDeFixture } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { VatProposalView } from './provider-review.types';
import {
	cardGroupNoteText,
	choiceOf,
	counterpartyAccountOf,
	exigeLAssujettissement,
	selectorCodes,
	vatChoiceOffered,
	vatCodeIdToSend,
	vatLineForm,
	vatLineText,
	type VatChoice,
} from './vat-proposal';

const JEU = jeuSuisse();
/** Le premier code de la fixture qui satisfait `pred` (lève sinon : une fixture fausse ne passe pas). */
function trouver(pred: (c: VatCodeResponse) => boolean): VatCodeResponse {
	const c = JEU.find(pred);
	if (!c) throw new Error('fixture : aucun code ne correspond');
	return c;
}
const VENTE_NORMALE = trouver((c) => c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null);
const ACHAT_NORMAL = trouver((c) => c.kind === 'purchase' && c.rateCategory === 'normal');
const VENTE_SANS_TAUX = trouver((c) => c.kind === 'sale' && c.rateCategory === null);
const HORS_CHAMP = trouver((c) => c.kind === 'outside');
const ACQUISITION = trouver((c) => c.kind === 'acquisition');
const CORRECTION = trouver((c) => c.kind === 'correction');

function compte(over: Partial<AccountResponse> & { id: number }): AccountResponse {
	return {
		companyId: 1,
		number: String(3000 + over.id),
		name: `Compte ${over.id}`,
		accountType: 'Revenue',
		parentId: null,
		active: true,
		postable: true,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...over,
	} as AccountResponse;
}
const PRODUIT = compte({ id: 10, accountType: 'Revenue', defaultVatCodeId: VENTE_NORMALE.id });
const TVA_DUE = compte({ id: 20, number: '2200', name: 'TVA due', accountType: 'Liability' });
const EN_EUR = compte({ id: 30, currency: 'EUR' });
const COMPTES = [PRODUIT, TVA_DUE, EN_EUR];

function vue(over: Partial<VatProposalView> = {}): VatProposalView {
	return {
		status: 'coded',
		vatCodeId: VENTE_NORMALE.id,
		code: VENTE_NORMALE.code,
		label: VENTE_NORMALE.label,
		source: 'account',
		method: 'effective',
		taxLine: { accountId: TVA_DUE.id, amount: '8.10', computed: true },
		baseAmount: '100.00',
		category: 'normal',
		role: 'VatPayable',
		...over,
	};
}
const ACHAT_CALCULE = vue({
	vatCodeId: ACHAT_NORMAL.id,
	code: ACHAT_NORMAL.code,
	label: ACHAT_NORMAL.label,
	explicitChoiceRequired: true,
	role: 'VatRecoverable',
});

describe('choiceOf — la Map des choix : clé absente ≠ null', () => {
	it('clé absente : aucun choix (undefined) ; null : « Aucune » choisie ; nombre : ce code', () => {
		const m = new Map<string, number | null>([
			['a', null],
			['b', 7],
		]);
		expect(choiceOf(m, 'absente')).toBeUndefined();
		expect(choiceOf(m, 'a')).toBeNull();
		expect(choiceOf(m, 'b')).toBe(7);
	});
});

describe('counterpartyAccountOf', () => {
	it('frais : le compte de frais ; règle et groupe : la contrepartie ; autre genre : null', () => {
		expect(counterpartyAccountOf({ type: 'fee', feeAccountId: 5 })).toBe(5);
		expect(counterpartyAccountOf({ type: 'rule', counterpartyAccountId: 6 })).toBe(6);
		expect(counterpartyAccountOf({ type: 'card_group', counterpartyAccountId: 8 })).toBe(8);
		expect(counterpartyAccountOf({ type: 'withdrawal', counterpartyAccountId: 9 })).toBeNull();
	});
});

// Le tableau « ce que le corps envoie » de l'AC-2, une ligne par cas, et la forme de la ligne
// testée sur les MÊMES cas : les deux fonctions ne peuvent pas diverger.
describe('vatCodeIdToSend et vatLineForm — le tableau de l’AC-2', () => {
	const autre = HORS_CHAMP.id;
	const cas: [string, VatProposalView | undefined, VatChoice, number | null, string][] = [
		['choix d’un code', vue(), autre, autre, 'other-code'],
		['choix « Aucune »', vue(), null, null, 'no-code'],
		['choix du code proposé', vue(), VENTE_NORMALE.id, VENTE_NORMALE.id, 'proposed'],
		['sans choix, coded', vue(), undefined, VENTE_NORMALE.id, 'proposed'],
		['sans choix, rate_missing', vue({ status: 'rate_missing', taxLine: undefined }), undefined, VENTE_NORMALE.id, 'proposed'],
		['sans choix, vat_account_missing', vue({ status: 'vat_account_missing', taxLine: undefined }), undefined, VENTE_NORMALE.id, 'proposed'],
		['sans choix, explicitChoiceRequired', ACHAT_CALCULE, undefined, null, 'proposal-unchosen'],
		// Revue de code P1 (M1) : impôt préalable proposé à taux absent ou compte non désigné.
		['sans choix, rate_missing + explicitChoiceRequired', { ...ACHAT_CALCULE, status: 'rate_missing', taxLine: undefined }, undefined, null, 'proposal-unchosen'],
		['sans choix, vat_account_missing + explicitChoiceRequired', { ...ACHAT_CALCULE, status: 'vat_account_missing', taxLine: undefined }, undefined, null, 'proposal-unchosen'],
		['code choisi, rate_missing + explicitChoiceRequired', { ...ACHAT_CALCULE, status: 'rate_missing', taxLine: undefined }, ACHAT_NORMAL.id, ACHAT_NORMAL.id, 'proposed'],
		['« Aucune » choisie, explicitChoiceRequired', ACHAT_CALCULE, null, null, 'proposal-unchosen'],
		['code choisi, explicitChoiceRequired', ACHAT_CALCULE, ACHAT_NORMAL.id, ACHAT_NORMAL.id, 'proposed'],
		['sans choix, foreign_counterparty', vue({ status: 'foreign_counterparty' }), undefined, null, 'not-coded'],
		['sans choix, kind_not_automated', vue({ status: 'kind_not_automated', vatCodeId: ACQUISITION.id }), undefined, null, 'not-coded'],
		['sans choix, vat absent', undefined, undefined, null, 'none'],
		['« Aucune » choisie, vat absent', undefined, null, null, 'none'],
		['code choisi, vat absent', undefined, autre, autre, 'other-code'],
	];
	it.each(cas)('%s', (_titre, v, choix, envoye, forme) => {
		expect(vatCodeIdToSend(v, choix)).toBe(envoye);
		expect(vatLineForm(v, choix)).toBe(forme);
	});

	it('kind_not_automated : jamais le code proposé (le serveur le refuserait)', () => {
		const v = vue({ status: 'kind_not_automated', vatCodeId: CORRECTION.id });
		expect(vatCodeIdToSend(v, undefined)).toBeNull();
	});
});

describe('selectorCodes — la liste privée de ce que le serveur refuserait', () => {
	const etranger = codeDeFixture({ id: 900, code: 'ETR', kind: 'sale', rateCategory: 'normal', jurisdiction: 'DE' });
	const liste = [...JEU, etranger];

	it('genres sale, purchase, outside seulement ; aucun code d’une autre juridiction', () => {
		const codes = selectorCodes(liste, vue());
		expect(codes.some((c) => c.kind === 'acquisition' || c.kind === 'correction')).toBe(false);
		expect(codes.some((c) => c.id === etranger.id)).toBe(false);
		expect(codes.some((c) => c.id === VENTE_NORMALE.id)).toBe(true);
		expect(codes.some((c) => c.id === ACHAT_NORMAL.id)).toBe(true);
		expect(codes.some((c) => c.id === HORS_CHAMP.id)).toBe(true);
	});

	it('juridiction absente vaut CH (fixtures antérieures)', () => {
		const sansJuridiction = { ...VENTE_NORMALE, id: 901, jurisdiction: undefined };
		expect(selectorCodes([sansJuridiction], undefined).map((c) => c.id)).toEqual([901]);
	});

	it('vat sans méthode : seuls les codes admis sans assujettissement (outside, vente sans catégorie de taux)', () => {
		const codes = selectorCodes(liste, vue({ method: undefined, taxLine: undefined }));
		expect(codes.some((c) => c.id === HORS_CHAMP.id)).toBe(true);
		expect(codes.some((c) => c.id === VENTE_SANS_TAUX.id)).toBe(true);
		expect(codes.some((c) => c.id === VENTE_NORMALE.id)).toBe(false);
		expect(codes.some((c) => c.id === ACHAT_NORMAL.id)).toBe(false);
	});

	// Story 85-7a (revue de code P3, MEDIUM-1) — l'achat sans impôt préalable (ni catégorie ni
	// chiffre) n'exige pas l'assujettissement, comme au serveur ; un achat sans catégorie mais à
	// chiffre posé (hors règle) l'exige toujours.
	it('vat sans méthode : l’achat sans impôt préalable reste offert', () => {
		const sansIp = codeDeFixture({ id: 950, code: 'SANSIP', kind: 'purchase', formBox: null, rateCategory: null });
		const horsRegle = codeDeFixture({ id: 951, code: 'AX', kind: 'purchase', formBox: 400, rateCategory: null });
		const codes = selectorCodes([...liste, sansIp, horsRegle], vue({ method: undefined, taxLine: undefined }));
		expect(codes.some((c) => c.id === sansIp.id)).toBe(true);
		expect(codes.some((c) => c.id === horsRegle.id)).toBe(false);
		expect(exigeLAssujettissement(sansIp)).toBe(false);
		expect(exigeLAssujettissement(horsRegle)).toBe(true);
	});

	it('sans vat : aucun filtre de méthode (le sélecteur filtre par la méthode qu’on lui donne)', () => {
		const codes = selectorCodes(liste, undefined);
		expect(codes.some((c) => c.id === VENTE_NORMALE.id)).toBe(true);
	});
});

describe('vatChoiceOffered', () => {
	const base = { codes: JEU, registration: 'registered' as const, counterparty: PRODUIT };

	it('statuts codés : offert si la liste des codes n’est pas vide, sans lire l’inscription', () => {
		for (const status of ['coded', 'rate_missing', 'vat_account_missing'] as const) {
			expect(vatChoiceOffered({ ...base, vat: vue({ status }), registration: 'not_registered' })).toBe(true);
			// La garde rougit si l'offre ne lit que `showVatCodeField({ carriesCode: true })`.
			expect(vatChoiceOffered({ ...base, vat: vue({ status }), codes: [] })).toBe(false);
		}
	});

	it('foreign_counterparty et kind_not_automated : jamais', () => {
		expect(vatChoiceOffered({ ...base, vat: vue({ status: 'foreign_counterparty' }) })).toBe(false);
		expect(vatChoiceOffered({ ...base, vat: vue({ status: 'kind_not_automated' }) })).toBe(false);
	});

	it('sans vat : société inscrite à code actif ; non inscrite, non ; inscription illisible, oui', () => {
		expect(vatChoiceOffered({ ...base, vat: undefined })).toBe(true);
		expect(vatChoiceOffered({ ...base, vat: undefined, registration: 'not_registered' })).toBe(false);
		expect(vatChoiceOffered({ ...base, vat: undefined, registration: 'unknown' })).toBe(true);
		expect(vatChoiceOffered({ ...base, vat: undefined, registration: 'pending' })).toBe(false);
		expect(
			vatChoiceOffered({ ...base, vat: undefined, codes: JEU.map((c) => ({ ...c, active: false })) }),
		).toBe(false);
	});

	// Revue de code P1 (L4) : jugé sur la liste du sélecteur, non sur la liste lue.
	it('sans vat, aucun code actif offrable (acquisition, correction, autre juridiction) : non offert', () => {
		const nonOffrables = [ACQUISITION, CORRECTION, { ...VENTE_NORMALE, jurisdiction: 'DE' }];
		expect(vatChoiceOffered({ ...base, vat: undefined, codes: nonOffrables })).toBe(false);
		expect(vatChoiceOffered({ ...base, vat: undefined, codes: [...nonOffrables, HORS_CHAMP] })).toBe(true);
	});

	it('sans vat, contrepartie en devise : jamais ; compte absent de la liste : offert', () => {
		expect(vatChoiceOffered({ ...base, vat: undefined, counterparty: EN_EUR })).toBe(false);
		expect(vatChoiceOffered({ ...base, vat: undefined, counterparty: undefined })).toBe(true);
	});
});

describe('vatLineText — ce que la ligne dit', () => {
	const ctx = (over: Partial<Parameters<typeof vatLineText>[0]> = {}) => ({
		kind: 'rule' as const,
		vat: vue(),
		choice: undefined as VatChoice,
		codes: JEU,
		selectorCodes: selectorCodes(JEU, vue()),
		accounts: COMPTES,
		transactionCurrency: 'CHF',
		locale: 'fr-CH',
		...over,
	});
	const tout = (r: { lines: string[]; notices: string[] }) => [...r.lines, ...r.notices].join(' | ');

	it('coded avec ligne de TVA : montant CHF à la forme suisse, compte lu dans la liste, sans répéter le code', () => {
		const r = vatLineText(ctx({ vat: vue({ taxLine: { accountId: TVA_DUE.id, amount: '1234.50', computed: true } }) }));
		const t = tout(r);
		expect(t).toContain('dont TVA 1’234.50 CHF');
		expect(t).toContain('2200 — TVA due');
		expect(t).toContain('calculée du montant payé');
		expect(t).not.toContain('TVA :');
		expect(t).not.toContain('Selon compte');
		expect(t).not.toContain('au cours du mois');
	});

	it('compte de TVA absent de la liste : #id', () => {
		const t = tout(vatLineText(ctx({ vat: vue({ taxLine: { accountId: 77, amount: '8.10', computed: true } }) })));
		expect(t).toContain('#77');
	});

	it('part non déductible : « non déductible, porté à la charge »', () => {
		const t = tout(vatLineText(ctx({ vat: vue({ nonDeductibleAmount: '2.00' }) })));
		expect(t).toContain('dont 2.00 CHF non déductible, porté à la charge');
	});

	it('transaction en devise, frais ou règle : « au cours du mois du paiement » ; groupe : jamais', () => {
		expect(tout(vatLineText(ctx({ transactionCurrency: 'EUR' })))).toContain('au cours du mois du paiement');
		expect(tout(vatLineText(ctx({ kind: 'fee', transactionCurrency: 'EUR' })))).toContain('au cours du mois du paiement');
		const g = tout(vatLineText(ctx({ kind: 'card_group', transactionCurrency: 'EUR' })));
		expect(g).toContain('CHF');
		expect(g).not.toContain('au cours du mois');
	});

	it('coded sans ligne : « TVA comprise » en TDFN et taux forfaitaire seulement, jamais d’un code hors champ', () => {
		const tdfn = vue({ method: 'net_tax_rate', taxLine: undefined });
		expect(tout(vatLineText(ctx({ vat: tdfn })))).toContain('TVA comprise, sans ligne de TVA (Taux de la dette fiscale nette (TDFN))');
		expect(tout(vatLineText(ctx({ vat: vue({ method: 'flat_rate', taxLine: undefined }) })))).toContain('TVA comprise');
		const horsChamp = vue({ method: 'net_tax_rate', taxLine: undefined, vatCodeId: HORS_CHAMP.id, code: HORS_CHAMP.code, label: HORS_CHAMP.label });
		const t1 = tout(vatLineText(ctx({ vat: horsChamp })));
		expect(t1).not.toContain('TVA comprise');
		expect(t1).toContain('Sans ligne de TVA');
		const sansMethode = vue({ method: undefined, taxLine: undefined });
		expect(tout(vatLineText(ctx({ vat: sansMethode })))).not.toContain('TVA comprise');
		// Liste des codes illisible : le texte prudent.
		const t2 = tout(vatLineText(ctx({ vat: tdfn, codes: [], selectorCodes: [] })));
		expect(t2).not.toContain('TVA comprise');
		expect(t2).toContain('Sans ligne de TVA');
	});

	it('code absent de la liste du sélecteur : « TVA : nom (CODE) » par codeLabel, jamais « #id »', () => {
		const t = tout(vatLineText(ctx({ codes: [], selectorCodes: [] })));
		expect(t).toContain(`TVA : ${VENTE_NORMALE.label} (${VENTE_NORMALE.code})`);
		expect(t).not.toContain(`#${VENTE_NORMALE.id}`);
	});

	it('foreign_counterparty et kind_not_automated : « Sans code TVA (motif) — à recoder »', () => {
		expect(tout(vatLineText(ctx({ vat: vue({ status: 'foreign_counterparty' }) })))).toMatch(/Sans code TVA \(.+\) — à recoder/);
		expect(tout(vatLineText(ctx({ vat: vue({ status: 'kind_not_automated' }) })))).toMatch(/Sans code TVA \(.+\) — à recoder/);
	});

	it('rate_missing : catégorie tirée de vat.category ; omise, l’avis sans catégorie ; « Aucune », jamais « Sans code »', () => {
		const r = vatLineText(ctx({ vat: vue({ status: 'rate_missing', taxLine: undefined, category: 'reduced' }) }));
		expect(r.notices.join(' ')).toContain('Aucun taux à cette date pour la catégorie reduced');
		expect(r.notices.join(' ')).toContain('« Aucune »');
		expect(r.notices.join(' ')).not.toContain('Sans code');
		const r2 = vatLineText(ctx({ vat: vue({ status: 'rate_missing', taxLine: undefined, category: undefined }) }));
		expect(r2.notices.join(' ')).toContain('Aucun taux à cette date pour ce code');
	});

	it('vat_account_missing : côté tiré de vat.role, avis sans côté s’il est omis, renvoi à Administration → Facturation', () => {
		const due = vatLineText(ctx({ vat: vue({ status: 'vat_account_missing', taxLine: undefined, role: 'VatPayable' }) }));
		expect(due.notices.join(' ')).toContain('Aucun compte de TVA due utilisable');
		expect(due.notices.join(' ')).toContain('Administration → Facturation');
		expect(due.notices.join(' ')).toContain('« Aucune »');
		const ip = vatLineText(ctx({ vat: vue({ status: 'vat_account_missing', taxLine: undefined, role: 'VatRecoverable' }) }));
		expect(ip.notices.join(' ')).toContain('Aucun compte d’impôt préalable utilisable');
		const sans = vatLineText(ctx({ vat: vue({ status: 'vat_account_missing', taxLine: undefined, role: undefined }) }));
		expect(sans.notices.join(' ')).toContain('Aucun compte de TVA utilisable');
	});

	describe('explicitChoiceRequired (impôt préalable calculé)', () => {
		const achat = (over: Partial<Parameters<typeof vatLineText>[0]> = {}) =>
			ctx({ vat: ACHAT_CALCULE, selectorCodes: selectorCodes(JEU, ACHAT_CALCULE), ...over });

		it('sans choix : « Proposé : … à comparer à la pièce ; choisissez ce code », avis, jamais « dont TVA »', () => {
			const r = vatLineText(achat());
			const t = tout(r);
			expect(t).toContain('Proposé :');
			expect(t).toContain('choisissez ce code pour l’écrire');
			expect(r.notices.join(' ')).toContain('à comparer à la pièce : elle n’est écrite que si vous choisissez ce code');
			expect(t).not.toContain('dont TVA');
		});

		it('code non offert (liste illisible, code supprimé, code étranger) : l’avis sans l’invitation', () => {
			for (const codes of [[], JEU.filter((c) => c.id !== ACHAT_NORMAL.id)]) {
				const r = vatLineText(achat({ codes, selectorCodes: selectorCodes(codes, ACHAT_CALCULE) }));
				const t = tout(r);
				expect(t).not.toContain('choisissez ce code');
				expect(r.notices.join(' ')).toContain('elle ne sera pas écrite, ce code n’est pas offert ; rechargez la revue');
				expect(t).toContain(`${ACHAT_NORMAL.label} (${ACHAT_NORMAL.code})`);
			}
			const etranger = { ...ACHAT_NORMAL, jurisdiction: 'DE' };
			const codes = JEU.map((c) => (c.id === ACHAT_NORMAL.id ? etranger : c));
			const r = vatLineText(achat({ codes, selectorCodes: selectorCodes(codes, ACHAT_CALCULE) }));
			expect(tout(r)).not.toContain('choisissez ce code');
		});

		// Revue de code P1 (M1) : aucun montant calculé — la ligne ne dit pas « TVA déductible  CHF ».
		it('rate_missing ou vat_account_missing : « Proposé » sans montant, avis du statut puis avis de l’impôt préalable', () => {
			for (const [over, avis] of [
				[{ status: 'rate_missing', taxLine: undefined, category: 'normal' }, 'Aucun taux à cette date'],
				[{ status: 'vat_account_missing', taxLine: undefined }, 'Aucun compte d’impôt préalable utilisable'],
			] as const) {
				const v = { ...ACHAT_CALCULE, ...over } as VatProposalView;
				const r = vatLineText(achat({ vat: v, selectorCodes: selectorCodes(JEU, v) }));
				expect(r.lines[0]).toContain('Proposé :');
				expect(r.lines[0]).toContain('choisissez ce code pour l’écrire');
				expect(r.lines[0]).not.toMatch(/déductible\s+CHF/);
				expect(r.notices[0]).toContain(avis);
				expect(r.notices[1]).toContain('elle n’est écrite que si vous choisissez ce code');
			}
		});

		// Revue de code P1 (L1) : liste des codes en vol — ni « non offert », ni « TVA : nom (CODE) ».
		it('liste en vol : le code n’est pas dit absent', () => {
			const r = vatLineText(achat({ codes: [], selectorCodes: [], codesPending: true }));
			expect(tout(r)).not.toContain('n’est pas offert');
			expect(tout(r)).not.toContain('rechargez');
			const c = vatLineText(ctx({ codes: [], selectorCodes: [], codesPending: true }));
			expect(tout(c)).not.toContain('TVA :');
			expect(tout(c)).toContain('dont TVA 8.10 CHF');
		});

		// Story 82-6 (AC-2) : liste en vol — ni invitation à choisir un code qui n'est pas encore
		// offert, ni « rechargez » ; l'avis dit que la liste se charge.
		it('liste en vol : aucune invitation à choisir, l’avis dit que la liste se charge', () => {
			for (const v of [
				ACHAT_CALCULE,
				{ ...ACHAT_CALCULE, status: 'rate_missing', taxLine: undefined, category: 'normal' } as VatProposalView,
			]) {
				const r = vatLineText(achat({ vat: v, codes: [], selectorCodes: [], codesPending: true }));
				const t = tout(r);
				expect(t).not.toContain('choisissez ce code');
				expect(t).not.toContain('n’est écrite que si vous choisissez');
				expect(t).not.toContain('rechargez');
				expect(r.lines[0]).toContain('Proposé :');
				expect(r.lines[0]).toContain('à comparer à la pièce');
				expect(r.notices[r.notices.length - 1]).toContain('se charge');
			}
		});

		it('liste arrivée : code offert, l’invitation revient ; code absent de la liste lue, « non offert »', () => {
			const offert = vatLineText(achat({ codesPending: false }));
			expect(tout(offert)).toContain('choisissez ce code pour l’écrire');
			expect(tout(offert)).not.toContain('se charge');
			const lue = vatLineText(achat({ codes: [], selectorCodes: [], codesPending: false }));
			expect(tout(lue)).toContain('rechargez la revue');
			expect(tout(lue)).not.toContain('se charge');
		});

		// Story 82-6 (AC-1) : proposition non choisie, taux absent ou compte d'impôt préalable non
		// désigné — l'achat s'écrit sans code TVA, rien n'est refusé.
		describe('avis du statut, proposition non choisie (AC-1)', () => {
			const casStatut: [string, Partial<VatProposalView>, string][] = [
				['taux absent, catégorie connue', { status: 'rate_missing', taxLine: undefined, category: 'normal' }, 'Aucun taux à cette date pour la catégorie'],
				['taux absent, sans catégorie', { status: 'rate_missing', taxLine: undefined, category: undefined }, 'Aucun taux à cette date pour ce code'],
				['compte manquant, role VatRecoverable', { status: 'vat_account_missing', taxLine: undefined, role: 'VatRecoverable' }, 'Aucun compte d’impôt préalable utilisable'],
				['compte manquant, role absent', { status: 'vat_account_missing', taxLine: undefined, role: undefined }, 'Aucun compte d’impôt préalable utilisable'],
			];
			it.each(casStatut)('%s : « s’écrit sans code TVA », jamais « sera refusée »', (_n, over, prefixe) => {
				const v = { ...ACHAT_CALCULE, ...over } as VatProposalView;
				const r = vatLineText(achat({ vat: v, selectorCodes: selectorCodes(JEU, v) }));
				expect(r.notices[0].startsWith(prefixe)).toBe(true);
				expect(r.notices[0]).toContain('s’écrit sans code TVA');
				expect(r.notices[0]).toContain('serait refusé');
				expect(r.notices[0]).not.toContain('sera refusée');
				expect(r.notices[0]).not.toContain('choisissez « Aucune »');
				// Code absent de la liste lue, impossible à choisir (revue de code P1, L4) : l'avis
				// « serait refusé » ne se dit pas ; seul reste « non offert ; rechargez la revue ».
				const codes = JEU.filter((c) => c.id !== ACHAT_NORMAL.id);
				const absent = vatLineText(achat({ vat: v, codes, selectorCodes: selectorCodes(codes, v), codesPending: false }));
				expect(absent.notices).toHaveLength(1);
				expect(absent.notices[0]).toContain('rechargez la revue');
				expect(tout(absent)).not.toContain('serait refusé');
				// Liste en vol : le code peut devenir offert, l'avis du statut se dit.
				const enVol = vatLineText(achat({ vat: v, codes: [], selectorCodes: [], codesPending: true }));
				expect(enVol.notices[0]).toBe(r.notices[0]);
			});

			it('code choisi (forme proposed) : l’avis « sera refusée » reste', () => {
				const v = { ...ACHAT_CALCULE, status: 'rate_missing', taxLine: undefined, category: 'normal' } as VatProposalView;
				const r = vatLineText(achat({ vat: v, choice: ACHAT_NORMAL.id, selectorCodes: selectorCodes(JEU, v) }));
				expect(r.notices[0]).toContain('l’acceptation sera refusée');
				expect(r.notices[0]).not.toContain('s’écrit sans code TVA');
			});

			it('vente en rate_missing (forme proposed) : l’avis « sera refusée » reste', () => {
				const r = vatLineText(ctx({ vat: vue({ status: 'rate_missing', taxLine: undefined }) }));
				expect(r.notices[0]).toContain('l’acceptation sera refusée');
				expect(r.notices[0]).not.toContain('s’écrit sans code TVA');
			});
		});

		it('le code choisi : « dont TVA déductible … à comparer à la pièce », sans « n’est écrite que si »', () => {
			const t = tout(vatLineText(achat({ choice: ACHAT_NORMAL.id })));
			expect(t).toContain('dont TVA déductible 8.10 CHF');
			expect(t).toContain('à comparer à la pièce');
			expect(t).not.toContain('n’est écrite que si');
		});
	});

	it('choix effectif : un autre code → « TVA calculée à l’acceptation » ; « Aucune » → « Aucun code TVA », jamais « dont TVA »', () => {
		expect(tout(vatLineText(ctx({ choice: HORS_CHAMP.id })))).toBe('TVA calculée à l’acceptation');
		const t = tout(vatLineText(ctx({ choice: null })));
		expect(t).toContain('Aucun code TVA — écrite sans ligne de TVA');
		expect(t).not.toContain('dont TVA');
	});

	it('vat absent, aucun choix : rien', () => {
		expect(vatLineText(ctx({ vat: undefined }))).toEqual({ lines: [], notices: [] });
	});

	it('le texte des frais d’un paiement par carte groupé : « sans code TVA »', () => {
		expect(cardGroupNoteText()).toContain('sans code TVA');
	});
});
