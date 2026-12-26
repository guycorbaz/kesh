// Story 81-5b (AC-1, C-5-26) — le prédicat unique des rôles de TVA, miroir de
// `AccountRole::is_vat_account` (kesh-db).
// Story 81-5a (AC-4 à AC-7) — rôle, groupe, ligne de TVA sur bouton, scission, écart, corps
// envoyé : fonctions pures, codes du jeu définitif de 81-1c (`TVA`, `IPM`, `IPI`, `EXPORT`,
// `APSETRM` depuis la Story 83-4a, `COR`), plus des codes de fixture (achats à 50 %, 33,33 % et 0 %, code `DE`).

import { describe, it, expect } from 'vitest';
import { ACCOUNT_ROLES, type AccountResponse, type AccountRole } from '$lib/features/accounts/accounts.types';
import { aLaDate, codeDeFixture, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import type { LineDraft } from './form-helpers';
import {
	activiteDExportationOfferte,
	applyCode,
	groupFor,
	isPartlyDeductible,
	isVatAccountRole,
	isVatDeferredRole,
	isVatRecoverableSide,
	isVatTaxRole,
	rederiveRole,
	scinderTva,
	shiftAfterInsertion,
	shiftAfterRemoval,
	taxLineOffer,
	tvaAttendue,
	vatDeviations,
	vatToPayload,
	type LineVatDraft,
	type TaxLineContext,
} from './vat-lines';

describe('isVatAccountRole', () => {
	// Story 81-1c (AC-6) : les deux rôles de TVA étrangère s'y ajoutent.
	it('vrai pour les six rôles de TVA, faux pour les huit autres', () => {
		const vrais = ACCOUNT_ROLES.filter((r) => isVatAccountRole(r));
		expect(vrais).toEqual([
			'VatRecoverable',
			'VatPayable',
			'VatPayableDeferred',
			'VatRecoverableDeferred',
			'ForeignVatPayable',
			'ForeignVatRecoverable',
		]);
		expect(ACCOUNT_ROLES.length - vrais.length).toBe(8);
	});

	it('faux pour « Aucun » (null, ou la sentinelle vide) et pour une chaîne inconnue', () => {
		expect(isVatAccountRole(null)).toBe(false);
		expect(isVatAccountRole('')).toBe(false);
		expect(isVatAccountRole('VatSettlement')).toBe(false);
		expect(isVatAccountRole('vatpayable')).toBe(false);
	});
});

describe('isVatTaxRole, isVatDeferredRole, isVatRecoverableSide (six rôles de TVA)', () => {
	const SIX: AccountRole[] = [
		'VatRecoverable',
		'VatPayable',
		'VatPayableDeferred',
		'VatRecoverableDeferred',
		'ForeignVatPayable',
		'ForeignVatRecoverable',
	];
	it('isVatTaxRole : les quatre rôles qui portent une ligne `tax` posée par le formulaire', () => {
		expect(SIX.filter(isVatTaxRole)).toEqual(['VatRecoverable', 'VatPayable', 'ForeignVatPayable', 'ForeignVatRecoverable']);
		expect(isVatTaxRole(null)).toBe(false);
		expect(isVatTaxRole('Receivable')).toBe(false);
	});
	it('isVatDeferredRole : les deux rôles différés', () => {
		expect(SIX.filter(isVatDeferredRole)).toEqual(['VatPayableDeferred', 'VatRecoverableDeferred']);
		expect(isVatDeferredRole(null)).toBe(false);
	});
	it('isVatRecoverableSide : impôt préalable, différé et étranger compris', () => {
		expect(SIX.filter(isVatRecoverableSide)).toEqual(['VatRecoverable', 'VatRecoverableDeferred', 'ForeignVatRecoverable']);
		expect(isVatRecoverableSide(null)).toBe(false);
	});
});

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

const DATE = '2026-03-10';

function compte(
	id: number,
	number: string,
	accountType: AccountResponse['accountType'],
	role: AccountRole | null = null,
	over: Partial<AccountResponse> = {},
): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType,
		parentId: null,
		active: true,
		role,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over,
	} as AccountResponse;
}

const VENTES = 1;
const TVA_DUE = 2;
const IMPOT_PREALABLE = 3;
const CHARGE = 4;
const BANQUE = 5;
const TVA_ETR = 6;
const IP_DESIGNE = 7;
const DIFFERE = 8;

function comptes(over: Record<number, Partial<AccountResponse>> = {}): AccountResponse[] {
	return [
		compte(VENTES, '3000', 'Revenue'),
		compte(TVA_DUE, '2200', 'Liability', 'VatPayable'),
		compte(IMPOT_PREALABLE, '1170', 'Asset', 'VatRecoverable'),
		compte(CHARGE, '4000', 'Expense'),
		compte(BANQUE, '1020', 'Asset'),
		compte(TVA_ETR, '2205', 'Liability', 'ForeignVatPayable'),
		compte(IP_DESIGNE, '1171', 'Asset'),
		compte(DIFFERE, '2201', 'Liability', 'VatPayableDeferred'),
	].map((a) => ({ ...a, ...(over[a.id] ?? {}) }));
}

const JEU = jeuSuisse();
const DEMI = codeDeFixture({ id: 100, code: 'IPMDEMI', kind: 'purchase', formBox: 400, rateCategory: 'normal', deductiblePct: '50.00' });
const TIERS = codeDeFixture({ id: 102, code: 'IPMTIERS', kind: 'purchase', formBox: 400, rateCategory: 'normal', deductiblePct: '33.33' });
const NUL = codeDeFixture({ id: 103, code: 'IPMNUL', kind: 'purchase', formBox: 400, rateCategory: 'normal', deductiblePct: '0.00' });
const ALLEMAND = codeDeFixture({ id: 101, code: 'DEUST', kind: 'sale', rateCategory: 'normal', jurisdiction: 'DE' });
const TOUS = aLaDate([...JEU, DEMI, TIERS, NUL, ALLEMAND], DATE);
const id = (code: string) => par(TOUS, code).id;

let uidSuivant = 1;
function L(accountId: number | null, debit = '', credit = '', vat?: Partial<LineVatDraft>): LineDraft {
	const line: LineDraft = { accountId, debit, credit, projectId: null, uid: uidSuivant++ };
	if (vat) {
		line.vat = {
			codeId: null,
			role: null,
			group: null,
			baseAmount: '',
			source: 'chosen',
			provenance: null,
			storedCodeId: null,
			activityId: null,
			...vat,
		};
	}
	return line;
}
const base = (accountId: number, debit: string, credit: string, code: string, group = 1, over: Partial<LineVatDraft> = {}) =>
	L(accountId, debit, credit, { codeId: id(code), role: 'base', group, ...over });
const tax = (accountId: number, debit: string, credit: string, code: string, group = 1, over: Partial<LineVatDraft> = {}) =>
	L(accountId, debit, credit, { codeId: id(code), role: 'tax', group, ...over });

function statut(
	over: Partial<VatStatusResponse> = {},
	method: 'effective' | 'net_tax_rate' | 'flat_rate' = 'effective',
): VatStatusResponse {
	return {
		date: DATE,
		subject: true,
		reason: null,
		registration: { id: 1, registeredFrom: '2020-01-01', registeredTo: null },
		setting: {
			year: 2026,
			method,
			periodicity: 'quarterly',
			consideration: 'agreed',
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
		},
		...over,
	} as VatStatusResponse;
}

function ctx(over: Partial<TaxLineContext> = {}): TaxLineContext {
	return {
		date: DATE,
		status: statut(),
		statusState: 'ok',
		codes: TOUS,
		codesState: 'ok',
		accounts: comptes(),
		recoverableAccountId: null,
		...over,
	};
}

// ---------------------------------------------------------------------------
// Rôle et groupe (AC-4)
// ---------------------------------------------------------------------------

describe('applyCode, groupFor, rederiveRole', () => {
	it('code choisi ou proposé : même rôle, même groupe (vente sur un compte de produit → base, groupe 1)', () => {
		const lines = [L(VENTES, '', '100.00'), L(BANQUE, '100.00', '')];
		const choisi = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), { source: 'chosen', provenance: null });
		const propose = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), { source: 'proposed', provenance: 'account' });
		for (const r of [choisi, propose]) {
			expect(r[0].vat?.role).toBe('base');
			expect(r[0].vat?.group).toBe(1);
			expect(r[0].vat?.codeId).toBe(id('TVA'));
		}
		expect(choisi[0].vat?.source).toBe('chosen');
		expect(propose[0].vat?.provenance).toBe('account');
		// Le tableau d'origine n'est pas touché (fonction pure).
		expect(lines[0].vat).toBeUndefined();
	});

	it('rôle dérivé du compte : ForeignVatPayable → tax, VatRecoverable → tax, rôle différé → base', () => {
		const lines = [L(TVA_ETR, '', '8.10'), L(IMPOT_PREALABLE, '8.10', ''), L(DIFFERE, '', '1')];
		const choix = { source: 'chosen', provenance: null } as const;
		expect(applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix)[0].vat?.role).toBe('tax');
		expect(applyCode(lines, lines[1].uid!, id('IPM'), comptes(), choix)[1].vat?.role).toBe('tax');
		expect(applyCode(lines, lines[2].uid!, id('TVA'), comptes(), choix)[2].vat?.role).toBe('base');
	});

	it('« Aucune » retire code, rôle et groupe', () => {
		const lines = [base(VENTES, '', '100.00', 'TVA')];
		const r = applyCode(lines, lines[0].uid!, null, comptes(), { source: 'chosen', provenance: null });
		expect(r[0].vat).toMatchObject({ codeId: null, role: null, group: null, source: 'chosen' });
		expect(vatToPayload(r[0])).toBeUndefined();
	});

	it('numéro de groupe libre : le plus petit qu’aucune ligne ne porte (ligne `tax` comprise)', () => {
		const lines = [base(VENTES, '', '100', 'TVA', 1), tax(TVA_DUE, '', '8.10', 'TVA', 1), L(CHARGE, '50', '')];
		expect(groupFor(lines, lines[2].uid!, id('IPM'))).toBe(2);
	});

	it('une base au même code rejoint le groupe des autres bases du code (le plus petit s’il y en a deux)', () => {
		const lines = [base(VENTES, '', '100', 'TVA', 4), base(VENTES, '', '50', 'TVA', 2), L(VENTES, '', '30')];
		expect(groupFor(lines, lines[2].uid!, id('TVA'))).toBe(2);
	});

	it('groupe relu gardé tant que le code ne change pas (deux groupes relus au même code)', () => {
		const lines = [base(VENTES, '', '100', 'TVA', 1, { source: 'read' }), base(VENTES, '', '50', 'TVA', 2, { source: 'read' })];
		expect(groupFor(lines, lines[1].uid!, id('TVA'))).toBe(2);
	});

	it('compte changé sur une base du second groupe relu : groupe gardé, rôle re-dérivé', () => {
		const lines = [base(VENTES, '', '100', 'TVA', 1, { source: 'read' }), base(VENTES, '', '50', 'TVA', 2, { source: 'read' })];
		lines[1] = { ...lines[1], accountId: BANQUE };
		const r = rederiveRole(lines, 1, comptes());
		expect(r[1].vat?.group).toBe(2);
		expect(r[1].vat?.role).toBe('base');
		// Passée sur un compte de TVA : la ligne devient `tax`, dans son groupe.
		const t = rederiveRole([lines[0], { ...lines[1], accountId: TVA_DUE }], 1, comptes());
		expect(t[1].vat).toMatchObject({ role: 'tax', group: 2 });
	});

	it('base relue passée du code A au code B, la ligne `tax` de A gardée : le groupe de B n’est pas celui de A', () => {
		const lines = [base(VENTES, '', '100', 'TVA', 1, { source: 'read' }), tax(TVA_DUE, '', '8.10', 'TVA', 1, { source: 'read' })];
		const r = applyCode(lines, lines[0].uid!, id('TVARED'), comptes(), { source: 'chosen', provenance: null });
		expect(r[0].vat?.group).toBe(2);
		expect(r[1].vat?.group).toBe(1);
	});

	// Revue de code P1, H-1 : une base qui reprend le code d'une ligne `tax` restée sans base
	// rejoint ce groupe orphelin, au lieu d'en ouvrir un second (TVA doublée sinon).
	it('chemin 1, compte corrigé puis rétabli : la base reprend le groupe de sa ligne `tax` restée sans base', () => {
		const choix = { source: 'proposed' as const, provenance: 'account' as const };
		let lines = [L(VENTES, '', '100.00'), tax(TVA_DUE, '', '8.10', 'TVA', 1), L(BANQUE, '108.10', '')];
		lines = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(lines[0].vat?.group).toBe(1);
		// Compte corrigé sans défaut : le code proposé est retiré.
		lines = applyCode(lines, lines[0].uid!, null, comptes(), { source: 'proposed', provenance: null });
		expect(lines[0].vat?.group).toBeNull();
		// Retour au compte de produit : proposition `TVA` → groupe 1, celui de la ligne `tax`.
		lines = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(lines[0].vat?.group).toBe(1);
	});

	it('chemin 2, code changé puis rétabli : la base revient au groupe de la ligne `tax` de son code', () => {
		const choix = { source: 'chosen' as const, provenance: null };
		let lines = [base(VENTES, '', '100', 'TVA', 1, { source: 'read' }), tax(TVA_DUE, '', '8.10', 'TVA', 1, { source: 'read' })];
		lines = applyCode(lines, lines[0].uid!, id('TVARED'), comptes(), choix);
		expect(lines[0].vat?.group).toBe(2);
		lines = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(lines[0].vat?.group).toBe(1);
		expect(lines[1].vat?.group).toBe(1);
	});

	it('chemin 3, ligne de TVA codée avant sa base : la base rejoint le groupe de la ligne `tax`', () => {
		const choix = { source: 'chosen' as const, provenance: null };
		let lines = [L(TVA_DUE, '', '8.10'), L(VENTES, '', '100.00')];
		lines = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(lines[0].vat).toMatchObject({ role: 'tax', group: 1 });
		lines = applyCode(lines, lines[1].uid!, id('TVA'), comptes(), choix);
		expect(lines[1].vat).toMatchObject({ role: 'base', group: 1 });
	});

	// Revue de code P3, M-1 (choix C-0-12) : une ligne `tax` à base déclarée, seule dans son
	// groupe, est orpheline comme une autre ; la base qui la rejoint efface sa base déclarée.
	it('ligne `tax` à base déclarée : la base ajoutée la rejoint, la base déclarée est effacée', () => {
		const choix = { source: 'chosen' as const, provenance: null };
		const lines = [tax(TVA_DUE, '', '8.10', 'TVA', 1, { baseAmount: '100.00' }), L(VENTES, '', '100.00')];
		expect(groupFor(lines, lines[1].uid!, id('TVA'))).toBe(1);
		const r = applyCode(lines, lines[1].uid!, id('TVA'), comptes(), choix);
		expect(r[1].vat).toMatchObject({ role: 'base', group: 1 });
		expect(r[0].vat).toMatchObject({ role: 'tax', group: 1, baseAmount: '' });
		expect(vatToPayload(r[0])).toEqual({ codeId: id('TVA'), role: 'tax', group: 1 });
		// Le groupe est ordinaire : comparé à la somme de ses bases, sans « aucune ligne de TVA ».
		expect(vatDeviations(r, ctx())).toEqual({ lines: {}, missing: {} });
		const faux = [{ ...r[0], credit: '9.10' }, r[1]];
		expect(vatDeviations(faux, ctx()).lines[0]).toEqual({ expected: '8.10', found: '9.10', diff: '1.00' });
		expect(taxLineOffer(r, 1, ctx())).toMatchObject({ offered: false, reason: 'has_tax' });
	});

	it('même code rechoisi sur une base relue : groupe gardé, la base déclarée relue n’est pas touchée', () => {
		const choix = { source: 'chosen' as const, provenance: null };
		const lines = [
			base(VENTES, '', '100', 'TVA', 2, { source: 'read' }),
			tax(TVA_DUE, '', '8.10', 'TVA', 2, { source: 'read', baseAmount: '100.00' }),
		];
		const r = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(r[1].vat?.baseAmount).toBe('100.00');
	});

	it('écriture relue, code de la base changé puis remis : un seul groupe, base déclarée effacée', () => {
		const choix = { source: 'chosen' as const, provenance: null };
		let lines = [
			base(VENTES, '', '100', 'TVA', 2, { source: 'read' }),
			tax(TVA_DUE, '', '8.10', 'TVA', 2, { source: 'read', baseAmount: '100.00' }),
		];
		lines = applyCode(lines, lines[0].uid!, id('TVARED'), comptes(), choix);
		expect(lines[0].vat?.group).not.toBe(2);
		lines = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(lines[0].vat).toMatchObject({ role: 'base', group: 2 });
		expect(lines[1].vat).toMatchObject({ role: 'tax', group: 2, baseAmount: '' });
		expect(vatDeviations(lines, ctx())).toEqual({ lines: {}, missing: {} });
	});

	it('ligne `tax` passée sur un compte de produit : devenue base, elle efface la base déclarée de son groupe', () => {
		const lines = [tax(TVA_DUE, '', '8.10', 'TVA', 1, { baseAmount: '100.00' }), tax(TVA_DUE, '', '100.00', 'TVA', 1)];
		const r = rederiveRole([lines[0], { ...lines[1], accountId: VENTES }], 1, comptes());
		expect(r[1].vat).toMatchObject({ role: 'base', group: 1 });
		expect(r[0].vat?.baseAmount).toBe('');
		// La ligne à base déclarée elle-même devenue base : sa base déclarée, invisible, part.
		const s = rederiveRole([{ ...lines[0], accountId: VENTES }, lines[1]], 0, comptes());
		expect(s[0].vat).toMatchObject({ role: 'base', group: 1, baseAmount: '' });
		expect(vatToPayload(s[0])).toEqual({ codeId: id('TVA'), role: 'base', group: 1 });
	});

	it('groupe orphelin d’un autre code, ou plusieurs groupes orphelins du code', () => {
		// Ligne `tax` de `TVARED` sans base : une base `TVA` ne la rejoint pas.
		const a = [tax(TVA_DUE, '', '2.60', 'TVARED', 1), L(VENTES, '', '100.00')];
		expect(groupFor(a, a[1].uid!, id('TVA'))).toBe(2);
		// Le plus petit groupe orphelin du code s'il y en a deux.
		const b = [tax(TVA_DUE, '', '8.10', 'TVA', 5), tax(TVA_DUE, '', '8.10', 'TVA', 3), L(VENTES, '', '100.00')];
		expect(groupFor(b, b[2].uid!, id('TVA'))).toBe(3);
	});

	it('une ligne `tax` codée au code d’un groupe en rejoint le groupe', () => {
		const lines = [base(CHARGE, '100', '', 'IPM', 3), L(IMPOT_PREALABLE, '8.10', '')];
		const r = applyCode(lines, lines[1].uid!, id('IPM'), comptes(), { source: 'chosen', provenance: null });
		expect(r[1].vat).toMatchObject({ role: 'tax', group: 3 });
	});
});

// ---------------------------------------------------------------------------
// Scission (AC-5)
// ---------------------------------------------------------------------------

describe('scinderTva', () => {
	// Table recopiée telle quelle de `VECTEURS_SCISSION`
	// (`crates/kesh-core/src/accounting/vat_lines_tests.rs`, Story 81-4b) : une constante
	// `pub(super)` d'un fichier de test Rust, que ce test ne peut pas importer.
	// `(montant, pct, déductible, non déductible)`.
	const VECTEURS_SCISSION: [string, string, string, string][] = [
		['8.10', '100', '8.10', '0.00'],
		['8.10', '0', '0.00', '8.10'],
		['8.10', '50', '4.05', '4.05'],
		['8.10', '33.33', '2.70', '5.40'],
		['0.05', '50', '0.03', '0.02'],
		['0.15', '50', '0.08', '0.07'],
		['-0.05', '50', '-0.03', '-0.02'],
	];
	it.each(VECTEURS_SCISSION)('scinderTva(%s, %s) = (%s, %s)', (m, p, d, n) => {
		expect(scinderTva(m, p)).toEqual([d, n]);
	});

	it('isPartlyDeductible compare en décimal', () => {
		expect(isPartlyDeductible(DEMI)).toBe(true);
		expect(isPartlyDeductible(par(TOUS, 'IPM'))).toBe(false);
		expect(isPartlyDeductible({ ...DEMI, deductiblePct: '100' })).toBe(false);
		expect(isPartlyDeductible({ ...DEMI, deductiblePct: '99.99' })).toBe(true);
	});

	it('tvaAttendue : taux, puis part déductible', () => {
		expect(tvaAttendue('1000', '8.10', null)).toBe('81.00');
		expect(tvaAttendue('1000', '8.10', '50.00')).toBe('40.50');
	});
});

// ---------------------------------------------------------------------------
// Bouton « Ajouter la ligne de TVA » (AC-4, AC-5)
// ---------------------------------------------------------------------------

describe('taxLineOffer', () => {
	it('offert, vente `TVA` : ligne `tax` au crédit de la TVA due, après la dernière base du groupe', () => {
		const lines = [base(VENTES, '', '100.00', 'TVA'), L(BANQUE, '162.15', ''), base(VENTES, '', '50.00', 'TVA')];
		const o = taxLineOffer(lines, 1, ctx());
		expect(o.offered).toBe(true);
		if (!o.offered) return;
		expect(o.at).toBe(3);
		expect(o.lines).toHaveLength(1);
		expect(o.lines[0]).toMatchObject({ accountId: TVA_DUE, debit: '', credit: '12.15' });
		expect(o.lines[0].vat).toMatchObject({ codeId: id('TVA'), role: 'tax', group: 1 });
	});

	it('offert, achat `IPM` : ligne `tax` au débit de l’impôt préalable', () => {
		const lines = [base(CHARGE, '1000.00', '', 'IPM', 2), L(BANQUE, '', '1081.00')];
		const o = taxLineOffer(lines, 2, ctx());
		expect(o.offered && o.lines[0]).toMatchObject({ accountId: IMPOT_PREALABLE, debit: '81.00', credit: '' });
		expect(o.offered && o.at).toBe(1);
	});

	it('base en devise : calcul sur le CHF de la ligne', () => {
		const l = base(CHARGE, '200.00', '', 'IPM');
		l.foreign = { currency: 'EUR', side: 'debit', amount: '190', rate: '1.0526' } as LineDraft['foreign'];
		const o = taxLineOffer([l], 1, ctx());
		expect(o.offered && o.lines[0].debit).toBe('16.20');
	});

	it('base en devise dont le CHF n’est pas encore dérivé : rien', () => {
		const l = base(CHARGE, '', '', 'IPM');
		l.foreign = { currency: 'EUR', side: 'debit', amount: '190', rate: '' } as LineDraft['foreign'];
		expect(taxLineOffer([l], 1, ctx())).toMatchObject({ offered: false, reason: 'base_unreadable' });
	});

	it('achat à 50 % : la ligne `tax` déductible puis la part non déductible, sans code, au compte de la première base', () => {
		const lines = [base(CHARGE, '1000.00', '', 'IPMDEMI'), L(BANQUE, '', '1081.00')];
		const o = taxLineOffer(lines, 1, ctx());
		expect(o.offered).toBe(true);
		if (!o.offered) return;
		expect(o.lines).toHaveLength(2);
		expect(o.lines[0]).toMatchObject({ accountId: IMPOT_PREALABLE, debit: '40.50' });
		expect(o.lines[1]).toMatchObject({ accountId: CHARGE, debit: '40.50', credit: '' });
		expect(o.lines[1].vat).toBeUndefined();
		expect(vatToPayload(o.lines[1])).toBeUndefined();
	});

	// Revue de code P1, L-4 : sans compte sur la première base, la part non déductible n'a pas
	// de compte où aller ; le bouton n'est pas offert, plutôt que d'omettre la part en silence.
	it('achat à 50 %, première base sans compte : non offert (`base_unreadable`)', () => {
		const lines = [base(CHARGE, '1000.00', '', 'IPMDEMI'), L(BANQUE, '', '1081.00')];
		lines[0] = { ...lines[0], accountId: null };
		expect(taxLineOffer(lines, 1, ctx())).toMatchObject({ offered: false, reason: 'base_unreadable' });
		// À 100 % déductible, rien ne va au compte de la base : offert.
		const tous = [base(CHARGE, '1000.00', '', 'IPM'), L(BANQUE, '', '1081.00')];
		tous[0] = { ...tous[0], accountId: null };
		expect(taxLineOffer(tous, 1, ctx()).offered).toBe(true);
	});

	it('achat à 33,33 % : somme exacte', () => {
		const o = taxLineOffer([base(CHARGE, '1000.00', '', 'IPMTIERS')], 1, ctx());
		expect(o.offered && [o.lines[0].debit, o.lines[1].debit]).toEqual(['27.00', '54.00']);
	});

	it('deux bases au même code : une ligne, la somme', () => {
		const o = taxLineOffer([base(VENTES, '', '100', 'TVA'), base(VENTES, '', '200', 'TVA')], 1, ctx());
		expect(o.offered && o.lines[0].credit).toBe('24.30');
	});

	it.each<[string, Partial<TaxLineContext>, string]>([
		['TDFN', { status: statut({}, 'net_tax_rate') }, 'method'],
		['taux forfaitaire', { status: statut({}, 'flat_rate') }, 'method'],
		['non assujettie', { status: statut({ subject: false, reason: 'not_registered', setting: null }) }, 'not_subject'],
		['statut illisible', { status: null, statusState: 'error' }, 'unreadable'],
		['liste datée illisible', { codes: null, codesState: 'error' }, 'unreadable'],
		['statut d’une autre date', { status: statut({ date: '2025-01-01' }) }, 'pending'],
		['statut en vol', { status: null, statusState: 'pending' }, 'pending'],
		['liste en vol', { codes: null, codesState: 'pending' }, 'pending'],
		['compte du rôle absent', { accounts: comptes().filter((a) => a.id !== TVA_DUE) }, 'no_account'],
		['compte du rôle archivé', { accounts: comptes({ [TVA_DUE]: { active: false } }) }, 'no_account'],
		['compte du rôle non imputable', { accounts: comptes({ [TVA_DUE]: { postable: false } }) }, 'no_account'],
	])('non offert : %s', (_nom, c, reason) => {
		const o = taxLineOffer([base(VENTES, '', '100', 'TVA')], 1, ctx(c));
		expect(o).toMatchObject({ offered: false, reason });
	});

	it('non offert : aucun taux à la date (`atDate.rate` nul)', () => {
		const codes = TOUS.map((c) => (c.code === 'TVA' ? { ...c, atDate: { date: DATE, rate: null, formBox: 303 } } : c));
		expect(taxLineOffer([base(VENTES, '', '100', 'TVA')], 1, ctx({ codes }))).toMatchObject({
			offered: false,
			reason: 'no_rate',
			category: 'normal',
		});
	});

	it('non offert : liste datée d’une autre date (`atDate.date` différente)', () => {
		const codes = aLaDate([...JEU], '2026-01-01');
		expect(taxLineOffer([base(VENTES, '', '100', 'TVA')], 1, ctx({ codes }))).toMatchObject({ offered: false, reason: 'pending' });
	});

	it.each([
		['EXPORT', 'no_category'],
		['APSETRM', 'kind'],
		['COR', 'kind'],
		['DEUST', 'foreign'],
	])('non offert : code %s (%s)', (code, reason) => {
		expect(taxLineOffer([base(VENTES, '', '100', code)], 1, ctx())).toMatchObject({ offered: false, reason });
	});

	it.each([
		['base ambiguë', '1.234', 'base_unreadable'],
		['montant nul', '0.01', 'zero'],
	])('non offert : %s', (_n, montant, reason) => {
		expect(taxLineOffer([base(VENTES, '', montant, 'TVA')], 1, ctx())).toMatchObject({ offered: false, reason });
	});

	it('non offert : base nette nulle', () => {
		const lines = [base(VENTES, '', '100', 'TVA'), base(VENTES, '100', '', 'TVA')];
		expect(taxLineOffer(lines, 1, ctx())).toMatchObject({ offered: false, reason: 'zero' });
	});

	it('non offert : achat à 0 % déductible (part déductible nulle)', () => {
		expect(taxLineOffer([base(CHARGE, '100', '', 'IPMNUL')], 1, ctx())).toMatchObject({ offered: false, reason: 'zero' });
	});

	it('non offert : ligne sans code sur le compte voulu (avec son numéro)', () => {
		const lines = [base(VENTES, '', '100', 'TVA'), L(TVA_DUE, '', '8.10')];
		expect(taxLineOffer(lines, 1, ctx())).toMatchObject({ offered: false, reason: 'untagged_line', accountNumber: '2200' });
	});

	it('non offert : achat, ligne sans code sur le compte d’impôt préalable désigné qui n’a pas le rôle', () => {
		const lines = [base(CHARGE, '100', '', 'IPM'), L(IP_DESIGNE, '8.10', '')];
		expect(taxLineOffer(lines, 1, ctx({ recoverableAccountId: IP_DESIGNE }))).toMatchObject({
			offered: false,
			reason: 'untagged_line',
			accountNumber: '1171',
		});
		// Sans le réglage, cette ligne ne bloque rien.
		expect(taxLineOffer(lines, 1, ctx()).offered).toBe(true);
	});

	it('non offert : groupe qui a déjà sa ligne `tax`', () => {
		const lines = [base(VENTES, '', '100', 'TVA'), tax(TVA_DUE, '', '8.10', 'TVA')];
		expect(taxLineOffer(lines, 1, ctx())).toMatchObject({ offered: false, reason: 'has_tax' });
	});

	it('une ligne codée sur le compte de TVA (groupe A) n’ôte pas le bouton du groupe B', () => {
		const lines = [base(VENTES, '', '100', 'TVA', 1), tax(TVA_DUE, '', '8.10', 'TVA', 1), base(VENTES, '', '50', 'TVARED', 2)];
		const o = taxLineOffer(lines, 2, ctx());
		expect(o.offered && o.lines[0].credit).toBe('1.30');
	});
});

describe('shiftAfterInsertion, shiftAfterRemoval', () => {
	it('décale les clés à partir du point d’insertion', () => {
		expect(shiftAfterInsertion({ 0: 'a', 1: 'b', 3: 'c' }, 1, 2)).toEqual({ 0: 'a', 3: 'b', 5: 'c' });
	});
	it('retrait : la clé de la ligne retirée part, les suivantes reculent d’un rang', () => {
		expect(shiftAfterRemoval({ 0: 'a', 1: 'b', 3: 'c' }, 1)).toEqual({ 0: 'a', 2: 'c' });
	});
});

// ---------------------------------------------------------------------------
// Écart (AC-6 a), règle de 81-4b AC-5
// ---------------------------------------------------------------------------

describe('vatDeviations', () => {
	it('exacte : rien ; un centime : rien ; deux centimes : avertie', () => {
		for (const [t, averti] of [
			['8.10', false],
			['8.11', false],
			['8.12', true],
		] as const) {
			const lines = [base(VENTES, '', '100.00', 'TVA'), tax(TVA_DUE, '', t, 'TVA')];
			expect(1 in vatDeviations(lines, ctx()).lines).toBe(averti);
		}
		const lines = [base(VENTES, '', '100.00', 'TVA'), tax(TVA_DUE, '', '9.10', 'TVA')];
		expect(vatDeviations(lines, ctx()).lines[1]).toEqual({ expected: '8.10', found: '9.10', diff: '1.00' });
	});

	it('deux bases : tolérance de deux centimes', () => {
		const lines = [base(VENTES, '', '100', 'TVA'), base(VENTES, '', '100', 'TVA'), tax(TVA_DUE, '', '16.22', 'TVA')];
		expect(vatDeviations(lines, ctx()).lines).toEqual({});
	});

	it('baseAmount : la ligne se compare seule à sa base', () => {
		expect(vatDeviations([tax(TVA_DUE, '', '8.10', 'TVA', 1, { baseAmount: '100.00' })], ctx()).lines).toEqual({});
		const faux = [tax(TVA_DUE, '', '9.00', 'TVA', 1, { baseAmount: '100.00' })];
		expect(vatDeviations(faux, ctx()).lines[0]?.expected).toBe('8.10');
	});

	it('déductible à 50 % : attendu du côté de l’impôt préalable', () => {
		const lines = [base(CHARGE, '1000', '', 'IPMDEMI'), tax(IMPOT_PREALABLE, '40.50', '', 'IPMDEMI')];
		expect(vatDeviations(lines, ctx()).lines).toEqual({});
	});

	it('deux lignes `tax` du même côté : la somme', () => {
		const lines = [base(VENTES, '', '100', 'TVA'), tax(TVA_DUE, '', '4.05', 'TVA'), tax(TVA_DUE, '', '4.05', 'TVA')];
		expect(vatDeviations(lines, ctx()).lines).toEqual({});
	});

	it('acquisition APSETRM juste, à 100 % et à 50 % : aucun avis ; fausse d’un côté : avis sur ce côté', () => {
		const juste = [base(CHARGE, '100', '', 'APSETRM'), tax(TVA_DUE, '', '8.10', 'APSETRM'), tax(IMPOT_PREALABLE, '8.10', '', 'APSETRM')];
		expect(vatDeviations(juste, ctx()).lines).toEqual({});
		const demi = TOUS.map((c) => (c.code === 'APSETRM' ? { ...c, deductiblePct: '50.00' } : c));
		const justeDemi = [base(CHARGE, '100', '', 'APSETRM'), tax(TVA_DUE, '', '8.10', 'APSETRM'), tax(IMPOT_PREALABLE, '4.05', '', 'APSETRM')];
		expect(vatDeviations(justeDemi, ctx({ codes: demi })).lines).toEqual({});
		const fausse = [base(CHARGE, '100', '', 'APSETRM'), tax(TVA_DUE, '', '8.10', 'APSETRM'), tax(IMPOT_PREALABLE, '7.00', '', 'APSETRM')];
		expect(Object.keys(vatDeviations(fausse, ctx()).lines)).toEqual(['2']);
	});

	it('groupe COR à catégorie : 8.10 sans avis, 5.00 averti', () => {
		expect(vatDeviations([base(CHARGE, '100', '', 'COR'), tax(TVA_DUE, '', '8.10', 'COR')], ctx()).lines).toEqual({});
		expect(1 in vatDeviations([base(CHARGE, '100', '', 'COR'), tax(TVA_DUE, '', '5.00', 'COR')], ctx()).lines).toBe(true);
	});

	it('aucune ligne de TVA, méthode effective : attendu du côté de l’impôt préalable, sous la dernière base', () => {
		const d = vatDeviations([base(CHARGE, '1000', '', 'IPMDEMI'), L(BANQUE, '', '1000')], ctx());
		expect(d.missing).toEqual({ 1: { expected: '40.50', at: 0 } });
	});

	it('attendu nul : aucun avis « aucune ligne de TVA » (déductible 0 %, taux nul)', () => {
		expect(vatDeviations([base(CHARGE, '100', '', 'IPMNUL')], ctx()).missing).toEqual({});
		const zero = TOUS.map((c) => (c.code === 'TVA' ? { ...c, atDate: { date: DATE, rate: '0.00', formBox: 303 } } : c));
		expect(vatDeviations([base(VENTES, '', '100', 'TVA')], ctx({ codes: zero })).missing).toEqual({});
	});

	it('hors méthode effective, sans ligne de TVA : rien', () => {
		expect(vatDeviations([base(VENTES, '', '100', 'TVA')], ctx({ status: statut({}, 'net_tax_rate') })).missing).toEqual({});
	});

	it('sans taux lu (liste illisible, d’une autre date, taux nul) : aucun avis', () => {
		const lines = [base(VENTES, '', '100', 'TVA'), tax(TVA_DUE, '', '20.00', 'TVA')];
		const rien = { lines: {}, missing: {} };
		expect(vatDeviations(lines, ctx({ codes: null, codesState: 'error' }))).toEqual(rien);
		expect(vatDeviations(lines, ctx({ codes: aLaDate([...JEU], '2025-01-01') }))).toEqual(rien);
		const sans = TOUS.map((c) => (c.code === 'TVA' ? { ...c, atDate: { date: DATE, rate: null, formBox: null } } : c));
		expect(vatDeviations([base(VENTES, '', '100', 'TVA')], ctx({ codes: sans }))).toEqual(rien);
	});
});

// ---------------------------------------------------------------------------
// Corps envoyé (AC-7)
// ---------------------------------------------------------------------------

describe('vatToPayload', () => {
	it('ligne sans code : aucune clé', () => {
		expect(vatToPayload(L(VENTES, '', '1'))).toBeUndefined();
	});
	it('ligne relue : ses quatre attributs à l’identique (rôle différé compris)', () => {
		const l = tax(TVA_DUE, '', '8.10', 'TVA', 7, { source: 'read', role: 'tax_deferred', baseAmount: '100.00' });
		expect(vatToPayload(l)).toEqual({ codeId: id('TVA'), role: 'tax_deferred', group: 7, baseAmount: '100.00' });
	});
	it('base déclarée vide : pas de `baseAmount`', () => {
		expect(vatToPayload(base(VENTES, '', '1', 'TVA', 3))).toEqual({ codeId: id('TVA'), role: 'base', group: 3 });
	});
});

// ---------------------------------------------------------------------------
// Story 86-3b (AC-10) — l'activité d'une ligne d'exportation
// ---------------------------------------------------------------------------

describe('activité d’une ligne d’exportation (86-3b)', () => {
	const EXO = codeDeFixture({ id: 200, code: 'EXOFIX', kind: 'sale', formBox: 220 });
	const E221 = codeDeFixture({ id: 201, code: 'E221FIX', kind: 'sale', formBox: 221 });
	const ACT = codeDeFixture({ id: 202, code: 'ACTFIX', kind: 'sale', rateCategory: 'normal' });
	const ETR = codeDeFixture({ id: 203, code: 'ETRFIX', kind: 'sale', formBox: 220, jurisdiction: 'DE' });
	const ACH = codeDeFixture({ id: 204, code: 'ACHFIX', kind: 'purchase', formBox: 220 });

	it('offerte sur la base d’une vente au chiffre 220 en TDFN ou au taux forfaitaire seulement', () => {
		expect(activiteDExportationOfferte('base', EXO, true)).toBe(true);
		expect(activiteDExportationOfferte('base', EXO, false)).toBe(false);
		expect(activiteDExportationOfferte('tax', EXO, true)).toBe(false);
		expect(activiteDExportationOfferte('base_deferred', EXO, true)).toBe(false);
		expect(activiteDExportationOfferte(null, EXO, true)).toBe(false);
		for (const c of [E221, ACT, ETR, ACH, undefined]) {
			expect(activiteDExportationOfferte('base', c, true)).toBe(false);
		}
	});

	it('envoyée sur une ligne `base`, jamais sur une ligne de TVA ; absente sans activité', () => {
		expect(vatToPayload(base(VENTES, '', '100.00', 'TVA', 1, { activityId: 7 }))).toEqual({
			codeId: id('TVA'),
			role: 'base',
			group: 1,
			activityId: 7,
		});
		expect(vatToPayload(tax(TVA_DUE, '', '8.10', 'TVA', 1, { activityId: 7 }))).toEqual({
			codeId: id('TVA'),
			role: 'tax',
			group: 1,
		});
		expect(vatToPayload(base(VENTES, '', '1', 'TVA', 3))).not.toHaveProperty('activityId');
	});

	it('se garde quand le code est rechoisi, se retire quand il change ou que la ligne devient `tax`', () => {
		const choix = { source: 'chosen', provenance: null } as const;
		const lines = [base(VENTES, '', '100.00', 'TVA', 1, { activityId: 7 })];
		const meme = applyCode(lines, lines[0].uid!, id('TVA'), comptes(), choix);
		expect(meme[0].vat?.activityId).toBe(7);
		const autre = applyCode(lines, lines[0].uid!, id('IPM'), comptes(), choix);
		expect(autre[0].vat?.activityId).toBeNull();
		const aucune = applyCode(lines, lines[0].uid!, null, comptes(), choix);
		expect(aucune[0].vat?.activityId).toBeNull();
		// Le compte de la ligne devient un compte de TVA due : la ligne passe en `tax`.
		const versTax = [{ ...lines[0], accountId: TVA_DUE }];
		expect(rederiveRole(versTax, 0, comptes())[0].vat).toMatchObject({ role: 'tax', activityId: null });
		// Reste `base` : l'activité demeure.
		expect(rederiveRole(lines, 0, comptes())[0].vat?.activityId).toBe(7);
	});
});
