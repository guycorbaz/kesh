// Story 82-5b (AC-1, AC-2, AC-8) — le composant partagé du code TVA d'une proposition : la ligne
// selon le choix effectif, le sélecteur de 81-1d et ses réglages (codes offerts, provenance dite une
// fois, « Aucune » présélectionnée sur l'impôt préalable calculé), les états vides et d'erreur.
//
// ⚠️ Aucun nom de code écrit en dur (81-1c) : codes retrouvés par genre, catégorie et chiffre.

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatProposalLine from './VatProposalLine.svelte';
import { jeuSuisse, codeDeFixture } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { VatProposalView } from './provider-review.types';

const JEU = jeuSuisse();
function trouver(pred: (c: VatCodeResponse) => boolean): VatCodeResponse {
	const c = JEU.find(pred);
	if (!c) throw new Error('fixture : aucun code ne correspond');
	return c;
}
const VENTE_NORMALE = trouver((c) => c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null);
const ACHAT_NORMAL = trouver((c) => c.kind === 'purchase' && c.rateCategory === 'normal' && c.formBox === 400);
const VENTE_SANS_TAUX = trouver((c) => c.kind === 'sale' && c.rateCategory === null && c.formBox === 220);
const HORS_CHAMP = trouver((c) => c.kind === 'outside');

const PRODUIT = { id: 10, number: '3200', name: 'Ventes', accountType: 'Revenue', active: true, postable: true } as AccountResponse;
const CHARGE = { id: 11, number: '6500', name: 'Frais', accountType: 'Expense', active: true, postable: true } as AccountResponse;
const TVA_DUE = { id: 20, number: '2200', name: 'TVA due', accountType: 'Liability', active: true, postable: true } as AccountResponse;
const IMPOT_PREALABLE = { id: 21, number: '1170', name: 'Impôt préalable', accountType: 'Asset', active: true, postable: true } as AccountResponse;
const EN_EUR = { id: 30, number: '3201', name: 'Ventes EUR', accountType: 'Revenue', currency: 'EUR', active: true, postable: true } as AccountResponse;
const COMPTES = [PRODUIT, CHARGE, TVA_DUE, IMPOT_PREALABLE, EN_EUR];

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
	taxLine: { accountId: IMPOT_PREALABLE.id, amount: '8.10', computed: true },
});

function monter(over: Record<string, unknown> = {}) {
	const onchoose = vi.fn();
	const r = render(VatProposalLine, {
		props: {
			kind: 'rule',
			vat: vue(),
			codes: JEU,
			accounts: COMPTES,
			counterpartyAccountId: PRODUIT.id,
			registration: 'registered',
			transactionCurrency: 'CHF',
			transactionId: 42,
			choice: undefined,
			onchoose,
			idPrefix: 'p-1',
			...over,
		},
	});
	return { ...r, onchoose };
}
const champ = (r: ReturnType<typeof monter>) => r.queryByTestId('p-1-vat-code') as HTMLInputElement | null;
const texte = (r: ReturnType<typeof monter>) => r.container.textContent ?? '';

describe('VatProposalLine — la ligne et le sélecteur', () => {
	it('coded : sélecteur offert, champ « Selon compte : … » une seule fois, ligne aux montants, nom accessible distinct', () => {
		const r = monter();
		const c = champ(r);
		expect(c).not.toBeNull();
		expect(c?.value).toContain('Selon compte :');
		expect(c?.getAttribute('aria-label')).toBe('Code TVA — transaction 42');
		expect(r.getAllByTestId('p-1-line').map((l) => l.textContent).join(' ')).toContain('dont TVA 8.10 CHF (compte 2200 — TVA due)');
		expect(texte(r)).not.toContain('TVA :');
		expect((c?.value.match(/Selon compte/g) ?? []).length + (texte(r).match(/Selon compte/g) ?? []).length).toBe(1);
	});

	it('choisir « Aucune » remonte null ; choisir un code remonte son identifiant', async () => {
		const r = monter();
		await fireEvent.click(champ(r) as HTMLInputElement);
		await fireEvent.mouseDown(r.getByTestId('p-1-vat-code-none'));
		expect(r.onchoose).toHaveBeenLastCalledWith(null);
		await fireEvent.click(champ(r) as HTMLInputElement);
		await fireEvent.mouseDown(r.getByTestId(`p-1-vat-code-option-${HORS_CHAMP.code}`));
		expect(r.onchoose).toHaveBeenLastCalledWith(HORS_CHAMP.id);
	});

	it('« Aucune » choisie : la ligne ne dit plus « dont TVA »', () => {
		const r = monter({ choice: null });
		expect(champ(r)?.value).toBe('Aucune');
		expect(texte(r)).toContain('Aucun code TVA — écrite sans ligne de TVA');
		expect(texte(r)).not.toContain('dont TVA');
	});

	it('vat absent, société non inscrite : aucun contrôle neuf (rien n’est rendu)', () => {
		const r = monter({ vat: undefined, registration: 'not_registered' });
		expect(r.queryByTestId('p-1-vat')).toBeNull();
	});

	it('vat absent, société inscrite : sélecteur offert sur « Aucune », sans ligne', () => {
		const r = monter({ vat: undefined });
		expect(champ(r)?.value).toBe('Aucune');
		expect(r.queryByTestId('p-1-line')).toBeNull();
	});

	it('vat absent, contrepartie tenue en devise : aucun sélecteur', () => {
		const r = monter({ vat: undefined, counterpartyAccountId: EN_EUR.id });
		expect(r.queryByTestId('p-1-vat')).toBeNull();
	});

	it('vat absent, contrepartie absente de la liste des comptes : sélecteur offert', () => {
		const r = monter({ vat: undefined, counterpartyAccountId: 999 });
		expect(champ(r)).not.toBeNull();
	});

	it('liste des codes illisible sur une proposition codée : aucun sélecteur, « TVA : nom (CODE) », jamais « #id »', () => {
		const r = monter({ codes: [] });
		expect(champ(r)).toBeNull();
		expect(texte(r)).toContain(`TVA : ${VENTE_NORMALE.label} (${VENTE_NORMALE.code})`);
		expect(texte(r)).not.toContain(`#${VENTE_NORMALE.id}`);
	});

	it('code supprimé entre deux lectures : sélecteur offert et ligne « TVA : nom (CODE) »', () => {
		const r = monter({ codes: JEU.filter((c) => c.id !== VENTE_NORMALE.id) });
		expect(champ(r)).not.toBeNull();
		expect(texte(r)).toContain(`TVA : ${VENTE_NORMALE.label} (${VENTE_NORMALE.code})`);
	});

	it('code proposé d’une autre juridiction : traité comme supprimé, offert nulle part', async () => {
		const etranger = { ...VENTE_NORMALE, jurisdiction: 'DE' };
		const codes = JEU.map((c) => (c.id === VENTE_NORMALE.id ? etranger : c));
		const r = monter({ codes });
		expect(texte(r)).toContain(`TVA : ${VENTE_NORMALE.label} (${VENTE_NORMALE.code})`);
		await fireEvent.click(champ(r) as HTMLInputElement);
		await fireEvent.mouseDown(r.getByTestId('p-1-vat-code-others'));
		expect(r.queryByTestId(`p-1-vat-code-option-${VENTE_NORMALE.code}`)).toBeNull();
	});

	it('code non proposé d’une autre juridiction : ni dans les options, ni sous « Autres codes… »', async () => {
		const etranger = codeDeFixture({ id: 900, code: 'ETRANGER', kind: 'sale', rateCategory: 'normal', jurisdiction: 'DE' });
		const r = monter({ codes: [...JEU, etranger] });
		await fireEvent.click(champ(r) as HTMLInputElement);
		await fireEvent.mouseDown(r.getByTestId('p-1-vat-code-others'));
		expect(r.queryByTestId('p-1-vat-code-option-ETRANGER')).toBeNull();
	});
});

describe('VatProposalLine — impôt préalable calculé (explicitChoiceRequired)', () => {
	const achat = (over: Record<string, unknown> = {}) =>
		monter({ vat: ACHAT_CALCULE, counterpartyAccountId: CHARGE.id, ...over });

	it('« Aucune » présélectionnée, le code proposé offert, avis « à comparer à la pièce », jamais « dont TVA »', async () => {
		const r = achat();
		expect(champ(r)?.value).toBe('Aucune');
		expect(r.getByTestId('p-1-notice').getAttribute('role')).toBe('status');
		expect(r.getByTestId('p-1-notice').textContent).toContain('à comparer à la pièce');
		expect(texte(r)).toContain('choisissez ce code pour l’écrire');
		expect(texte(r)).not.toContain('dont TVA');
		await fireEvent.click(champ(r) as HTMLInputElement);
		expect(r.getByTestId(`p-1-vat-code-option-${ACHAT_NORMAL.code}`)).toBeTruthy();
	});

	it('le code choisi : « dont TVA déductible … à comparer à la pièce »', () => {
		const r = achat({ choice: ACHAT_NORMAL.id });
		expect(texte(r)).toContain('dont TVA déductible 8.10 CHF (compte 1170 — Impôt préalable)');
		expect(texte(r)).not.toContain('n’est écrite que si');
	});

	it('liste illisible : aucun sélecteur, l’avis sans l’invitation', () => {
		const r = achat({ codes: [] });
		expect(champ(r)).toBeNull();
		expect(texte(r)).not.toContain('choisissez ce code');
		expect(texte(r)).toContain('ce code n’est pas offert');
	});

	// Revue de code P1 (M1) : le serveur pose `explicitChoiceRequired` aussi sur un taux absent et
	// un compte d'impôt préalable non désigné ; l'écran ne présélectionne alors pas le code.
	it.each([
		['rate_missing', { status: 'rate_missing' as const, taxLine: undefined, role: undefined }, 'Aucun taux à cette date'],
		['vat_account_missing', { status: 'vat_account_missing' as const, taxLine: undefined }, 'Aucun compte d’impôt préalable utilisable'],
	])('%s d’un impôt préalable proposé : « Aucune » présélectionnée, sans montant vide, avis du statut', (_s, over, avis) => {
		const r = achat({ vat: { ...ACHAT_CALCULE, ...over } });
		expect(champ(r)?.value).toBe('Aucune');
		expect(texte(r)).toContain('choisissez ce code pour l’écrire');
		expect(texte(r)).not.toMatch(/déductible\s+CHF/);
		expect(texte(r)).toContain(avis);
		expect(texte(r)).toContain('à comparer à la pièce');
		// Story 82-6 (AC-1) : sans choix, l'achat s'écrit sans code TVA — rien n'est refusé.
		expect(texte(r)).not.toContain('sera refusée');
		expect(texte(r)).toContain('s’écrit sans code TVA');
	});

	// Revue de code P1 (L1) : liste des codes en vol — rien n'invite à recharger.
	it('liste en vol : ni « ce code n’est pas offert », ni « rechargez la revue »', () => {
		const r = achat({ codes: [], codesPending: true });
		expect(texte(r)).not.toContain('n’est pas offert');
		expect(texte(r)).not.toContain('rechargez');
		expect(texte(r)).toContain('à comparer à la pièce');
		// Story 82-6 (AC-2) : aucune invitation à choisir un code pas encore offert ; l'avis dit que
		// la liste se charge.
		expect(texte(r)).not.toContain('choisissez ce code');
		expect(texte(r)).not.toContain('n’est écrite que si vous choisissez');
		const avis = r.getAllByTestId('p-1-notice');
		expect(avis[avis.length - 1].getAttribute('role')).toBe('status');
		expect(avis[avis.length - 1].textContent).toContain('se charge');
	});
});

describe('VatProposalLine — société non assujettie à qui un code est proposé', () => {
	it('défaut hors champ (method absente) : choix offert, codes admis sans assujettissement seuls', async () => {
		const horsChamp = vue({ vatCodeId: HORS_CHAMP.id, code: HORS_CHAMP.code, label: HORS_CHAMP.label, method: undefined, taxLine: undefined, category: undefined, role: undefined });
		const r = monter({ vat: horsChamp, registration: 'not_registered' });
		expect(texte(r)).toContain('Sans ligne de TVA');
		await fireEvent.click(champ(r) as HTMLInputElement);
		// Compte de produit : vente et hors champ en tête. Story 85-7b (revue P1 M1, registre C-0-17) :
		// l'achat « sans impôt préalable » n'exige pas l'assujettissement (`HORS_ASSUJETTISSEMENT`,
		// voulu par 85-7a) ; d'un autre genre que le compte, il est offert sous « Autres codes… », seul.
		await fireEvent.mouseDown(r.getByTestId('p-1-vat-code-others'));
		const sansImpot = JEU.find((c) => c.kind === 'purchase' && c.rateCategory === null && c.formBox === null)!;
		expect(r.getByTestId(`p-1-vat-code-option-${sansImpot.code}`)).toBeTruthy();
		expect(r.getByTestId(`p-1-vat-code-option-${VENTE_SANS_TAUX.code}`)).toBeTruthy();
		expect(r.getByTestId(`p-1-vat-code-option-${HORS_CHAMP.code}`)).toBeTruthy();
		expect(r.queryByTestId(`p-1-vat-code-option-${VENTE_NORMALE.code}`)).toBeNull();
		expect(r.queryByTestId(`p-1-vat-code-option-${ACHAT_NORMAL.code}`)).toBeNull();
	});

	it('défaut de vente sans catégorie de taux : le code est dans la liste, champ « Selon compte : … », aucun « #id »', () => {
		const export_ = vue({ vatCodeId: VENTE_SANS_TAUX.id, code: VENTE_SANS_TAUX.code, label: VENTE_SANS_TAUX.label, method: undefined, taxLine: undefined, category: undefined, role: undefined });
		const r = monter({ vat: export_, registration: 'not_registered' });
		expect(champ(r)?.value).toContain('Selon compte :');
		expect(champ(r)?.value).not.toContain('#');
		expect(texte(r)).not.toContain('TVA :');
	});
});

describe('VatProposalLine — paiement par carte groupé', () => {
	it('le texte des frais « sans code TVA » sous le choix ; « CHF » sans « au cours du mois »', () => {
		const r = monter({ kind: 'card_group', transactionCurrency: 'EUR' });
		expect(r.getByTestId('p-1-group-note').textContent).toContain('sans code TVA');
		expect(texte(r)).toContain('CHF');
		expect(texte(r)).not.toContain('au cours du mois');
	});
});
