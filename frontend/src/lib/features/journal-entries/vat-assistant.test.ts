// Story 82-1b (AC-1 à AC-5, AC-9) — les fonctions pures de l'Assistant TVA : lecture des
// montants, convention de l'année, codes offerts, corps de la requête, conversion de la
// réponse en lignes (CHF et devise), libellé proposé, avertissements. Les codes se tirent de
// la fixture du jeu suisse de 81-1d et se retrouvent par genre et catégorie, jamais par nom.

import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ ?\$(\w+) ?\}/g, (_m: string, k: string) => String(args?.[k] ?? '')),
	i18nLocale: () => 'fr-CH'
}));

import Big from 'big.js';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { aLaDate, codeDeFixture, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatCodeResponse, VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import { newForeign } from './fx-lines';
import type { VatAssistantResponse } from './journal-entries.types';
import {
	amountLabel,
	amountLabelKind,
	amountProblem,
	assistantCodes,
	assistantDescription,
	assistantMethod,
	assistantWarningTexts,
	buildAssistantRequest,
	codeSelectorShown,
	invoicedVatHiddenCause,
	invoicedVatProblem,
	knownStatus,
	readAssistantAmount,
	readInvoicedVat,
	responseLabelKind,
	responseToDrafts,
	statusFromResponse,
	statusLabelKind
} from './vat-assistant';

const DATE = '2026-03-15';
const CODES = aLaDate(jeuSuisse(), DATE);

/** Le premier code du genre et de la catégorie (jamais par son nom). */
function codeDe(kind: VatCodeResponse['kind'], category: string | null, methods?: VatMethod[]): VatCodeResponse {
	const c = CODES.find(
		(x) =>
			x.kind === kind &&
			x.rateCategory === category &&
			(methods === undefined || methods.every((m) => x.methods.includes(m)))
	);
	if (!c) throw new Error(`fixture : aucun code ${kind}/${category}`);
	return c;
}

function status(over: Partial<VatStatusResponse> & { method?: VatMethod; pricesIncludeVat?: boolean } = {}): VatStatusResponse {
	const { method = 'effective', pricesIncludeVat = false, ...rest } = over;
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
			pricesIncludeVat,
			roundPayableTo5ct: false
		},
		...rest
	};
}
const NON_ASSUJETTIE = status({ subject: false, reason: 'not_registered', setting: null });

function account(id: number, currency?: string): AccountResponse {
	return {
		id,
		companyId: 1,
		number: String(id),
		name: `Compte ${id}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...(currency ? { currency } : {})
	};
}

function response(over: Partial<VatAssistantResponse> = {}): VatAssistantResponse {
	return {
		kind: 'purchase',
		date: DATE,
		subject: true,
		reason: null,
		method: 'effective',
		consideration: 'agreed',
		amountMode: 'net',
		pricesIncludeVat: false,
		vatCodeId: 16,
		codeSource: 'account',
		rate: '8.10',
		vatSource: 'computed',
		lines: [],
		...over
	};
}

describe('amountLabelKind (AC-2)', () => {
	it.each([
		[true, 'effective', true, 'gross'],
		[true, 'effective', false, 'net'],
		[true, 'net_tax_rate', true, 'vatIncluded'],
		[true, 'flat_rate', false, 'vatIncluded'],
		[false, null, null, 'plain'],
		[false, 'effective', true, 'plain']
	] as const)('subject %s, %s, TTC %s → %s', (subject, method, ttc, attendu) => {
		expect(amountLabelKind(subject, method, ttc)).toBe(attendu);
	});

	it('libellés : une clé par genre', () => {
		expect(amountLabel('plain')).toBe('Montant');
		expect(amountLabel('net')).toBe('Montant HT');
		expect(amountLabel('gross')).toBe('Montant TTC');
		expect(amountLabel('vatIncluded')).toBe('Montant TVA comprise');
	});

	it('statut connu seulement à la date de l’écriture ; inconnu → « Montant »', () => {
		expect(knownStatus(status(), DATE)).not.toBeNull();
		expect(knownStatus(status(), '2026-03-16')).toBeNull();
		expect(knownStatus(null, DATE)).toBeNull();
		expect(statusLabelKind(null)).toBe('plain');
		expect(statusLabelKind(status({ pricesIncludeVat: true }))).toBe('gross');
		expect(statusLabelKind(NON_ASSUJETTIE)).toBe('plain');
	});

	it('statut tenu après « convention changée » : la réponse corrige le statut du formulaire (revue P1, L-4)', () => {
		const tdfn = statusFromResponse(status(), response({ method: 'net_tax_rate', pricesIncludeVat: true }));
		expect(tdfn.date).toBe(DATE);
		expect(tdfn.setting).toMatchObject({ year: 2026, method: 'net_tax_rate', pricesIncludeVat: true, periodicity: 'quarterly' });
		expect(statusLabelKind(tdfn)).toBe('vatIncluded');
		expect(assistantMethod(tdfn)).toBe('net_tax_rate');
		const non = statusFromResponse(status(), response({ subject: false, reason: 'not_registered', method: null, pricesIncludeVat: null }));
		expect(non).toMatchObject({ subject: false, reason: 'not_registered', setting: null });
		const assujettie = statusFromResponse(NON_ASSUJETTIE, response({ pricesIncludeVat: true }));
		expect(assujettie.subject).toBe(true);
		expect(assujettie.setting).toMatchObject({ year: 2026, method: 'effective', pricesIncludeVat: true });
		expect(statusLabelKind(assujettie)).toBe('gross');
	});

	it('genre de la réponse : TTC contre TVA comprise, HT contre Montant', () => {
		expect(responseLabelKind(response({ pricesIncludeVat: true, amountMode: 'gross' }))).toBe('gross');
		expect(responseLabelKind(response({ method: 'net_tax_rate', pricesIncludeVat: true }))).toBe('vatIncluded');
		expect(responseLabelKind(response({ subject: false, method: null, pricesIncludeVat: null, amountMode: null }))).toBe(
			'plain'
		);
	});
});

describe('lecture des montants (AC-2, 36-3)', () => {
	it('« 1.234 » ambigu, « 1’234.50 » clair, « 0.004 » sous le centime', () => {
		expect(readAssistantAmount('1.234')).toEqual({ kind: 'ambiguous', payload: null, usable: false });
		expect(readAssistantAmount("1'234.50")).toEqual({ kind: 'clear', payload: '1234.50', usable: true });
		expect(readAssistantAmount('0.004')).toEqual({ kind: 'clear', payload: '0.004', usable: false });
		expect(readAssistantAmount('')).toEqual({ kind: 'empty', payload: null, usable: false });
	});

	it.each([
		['1.234', 'ambiguous'],
		["12'34", 'unreadable'],
		['0.004', 'below-centime'],
		['', null],
		["1'234.50", null]
	])('problème du montant %s → %s', (raw, attendu) => {
		expect(amountProblem(readAssistantAmount(raw))).toBe(attendu);
	});

	it('TVA facturée : 0.00 admis, vide absente, ambiguë refusée', () => {
		expect(readInvoicedVat('0.00')).toEqual({ kind: 'clear', payload: '0.00' });
		expect(readInvoicedVat('8,15')).toEqual({ kind: 'clear', payload: '8.15' });
		expect(readInvoicedVat('')).toEqual({ kind: 'empty', payload: null });
		expect(invoicedVatProblem(readInvoicedVat('1.234').kind)).toBe('ambiguous');
		expect(invoicedVatProblem(readInvoicedVat('x').kind)).toBe('unreadable');
		expect(invoicedVatProblem(readInvoicedVat('').kind)).toBeNull();
	});
});

describe('codes offerts (AC-1, C-82-1b-12)', () => {
	const ETRANGER = codeDeFixture({ id: 99, code: 'ZZ', kind: 'purchase', rateCategory: 'normal', jurisdiction: 'LI' });
	const avecEtranger = [...CODES, ETRANGER];

	it('effective : seul le genre exact, ni acquisition, ni correction, ni hors champ', () => {
		const achat = assistantCodes(avecEtranger, 'purchase', status());
		expect(new Set(achat.map((c) => c.kind))).toEqual(new Set(['purchase']));
		const vente = assistantCodes(avecEtranger, 'sale', status());
		expect(new Set(vente.map((c) => c.kind))).toEqual(new Set(['sale']));
	});

	it('vente en TDFN : jamais `purchase`, les autres genres restent', () => {
		const kinds = new Set(assistantCodes(CODES, 'sale', status({ method: 'net_tax_rate' })).map((c) => c.kind));
		expect(kinds.has('purchase')).toBe(false);
		expect(kinds.has('acquisition')).toBe(true);
		expect(kinds.has('outside')).toBe(true);
		expect(kinds.has('sale')).toBe(true);
	});

	it('achat à statut inconnu : jamais `sale`', () => {
		const kinds = new Set(assistantCodes(CODES, 'purchase', null).map((c) => c.kind));
		expect(kinds.has('sale')).toBe(false);
		expect(kinds.has('acquisition')).toBe(true);
		expect(kinds.has('correction')).toBe(true);
	});

	it('aucune autre juridiction, dans aucun statut', () => {
		for (const s of [status(), null, status({ method: 'net_tax_rate' }), NON_ASSUJETTIE]) {
			expect(assistantCodes(avecEtranger, 'purchase', s).some((c) => c.id === ETRANGER.id)).toBe(false);
		}
	});

	it('sélecteur : masqué non assujettie et pour un achat en TDFN ou au forfait ; affiché sinon', () => {
		const shown = (kind: 'purchase' | 'sale', s: VatStatusResponse | null) =>
			codeSelectorShown(assistantCodes(CODES, kind, s), kind, s);
		expect(shown('purchase', status())).toBe(true);
		expect(shown('sale', status())).toBe(true);
		expect(shown('purchase', NON_ASSUJETTIE)).toBe(false);
		expect(shown('sale', NON_ASSUJETTIE)).toBe(false);
		expect(shown('purchase', status({ method: 'net_tax_rate' }))).toBe(false);
		expect(shown('purchase', status({ method: 'flat_rate' }))).toBe(false);
		expect(shown('sale', status({ method: 'net_tax_rate' }))).toBe(true);
		expect(shown('purchase', null)).toBe(true);
		expect(codeSelectorShown([], 'purchase', null)).toBe(false);
	});

	// Story 85-7b (revue P1 M1, C-82-1b-12) : le jeu réel porte l'achat « sans impôt préalable »,
	// valable en toutes méthodes ; seul, il ne fait pas reparaître le sélecteur au taux net ni au
	// forfait (pas d'impôt préalable), et l'ouvre en méthode effective.
	it('le code sans impôt préalable seul n’ouvre le sélecteur d’un achat qu’en méthode effective (mutation)', () => {
		const sansImpot = CODES.filter((c) => c.kind === 'purchase' && c.rateCategory === null && c.formBox === null);
		expect(sansImpot).toHaveLength(1);
		const shown = (s: VatStatusResponse) => codeSelectorShown(assistantCodes(sansImpot, 'purchase', s), 'purchase', s);
		expect(shown(status())).toBe(true);
		expect(shown(status({ method: 'net_tax_rate' }))).toBe(false);
		expect(shown(status({ method: 'flat_rate' }))).toBe(false);
	});

	it('méthode : celle du statut connu et assujetti, sinon null', () => {
		expect(assistantMethod(status({ method: 'flat_rate' }))).toBe('flat_rate');
		expect(assistantMethod(NON_ASSUJETTIE)).toBeNull();
		expect(assistantMethod(null)).toBeNull();
	});

	// Story 82-6 (AC-3) : la cause d'une TVA facturée masquée ; `null` = offerte (effective ou
	// statut inconnu, sans code affiché ou avec un code à catégorie de taux). Seule règle depuis
	// la revue de code P1 (L1), qui a retiré `invoicedVatOffered`, devenue sans appelant.
	it('cause du masquage : méthode, puis code sans catégorie ; null si offerte', () => {
		const exonere = codeDe('sale', null);
		const imposable = codeDe('sale', 'normal');
		expect(invoicedVatHiddenCause(status(), null)).toBeNull();
		expect(invoicedVatHiddenCause(status({ method: 'net_tax_rate' }), null)).toBe('method');
		expect(invoicedVatHiddenCause(NON_ASSUJETTIE, null)).toBe('method');
		expect(invoicedVatHiddenCause(status(), exonere)).toBe('code');
		expect(invoicedVatHiddenCause(null, exonere)).toBe('code');
		expect(invoicedVatHiddenCause(status(), imposable)).toBeNull();
		expect(invoicedVatHiddenCause(null, null)).toBeNull();
		expect(invoicedVatHiddenCause(status({ method: 'net_tax_rate' }), exonere)).toBe('method');
	});
});

describe('corps de la requête (AC-3)', () => {
	it('code et TVA facturée omis s’ils sont null', () => {
		expect(
			buildAssistantRequest({
				kind: 'purchase',
				date: DATE,
				accountId: 1,
				counterpartyAccountId: 2,
				vatCodeId: null,
				amount: '1234.50',
				invoicedVat: null
			})
		).toEqual({ kind: 'purchase', date: DATE, accountId: 1, counterpartyAccountId: 2, amount: '1234.50' });
		expect(
			buildAssistantRequest({
				kind: 'sale',
				date: DATE,
				accountId: 1,
				counterpartyAccountId: 2,
				vatCodeId: 7,
				amount: '100',
				invoicedVat: '0.00'
			})
		).toMatchObject({ vatCodeId: 7, invoicedVat: '0.00' });
	});
});

describe('conversion de la réponse (AC-3, AC-5)', () => {
	const lignes = (base: string, tva: string, ttc: string) => [
		{ accountId: 4, debit: base, credit: '0.00', vat: { codeId: 16, role: 'base' as const, group: 1 }, part: 'base' as const },
		{ accountId: 9, debit: tva, credit: '0.00', vat: { codeId: 16, role: 'tax' as const, group: 1 }, part: 'tax' as const },
		{ accountId: 22, debit: '0.00', credit: ttc, part: 'counterparty' as const }
	];

	it('CHF : montants tels quels, côté vide, code « choisi », provenance de `codeSource`, aucun `uid`', () => {
		const r = responseToDrafts(response({ lines: lignes('100.00', '8.10', '108.10') }), [account(4), account(9), account(22)], null);
		if (!('lines' in r)) throw new Error('attendu des lignes');
		expect(r.lines.map((l) => [l.debit, l.credit])).toEqual([
			['100.00', ''],
			['8.10', ''],
			['', '108.10']
		]);
		expect(r.lines[0].vat).toEqual({
			codeId: 16,
			role: 'base',
			group: 1,
			baseAmount: '',
			source: 'chosen',
			provenance: 'account',
			storedCodeId: null,
			activityId: null
		});
		expect(r.lines[2].vat).toBeUndefined();
		expect(r.lines.every((l) => l.uid === undefined)).toBe(true);
	});

	it('code saisi : provenance nulle', () => {
		const r = responseToDrafts(response({ codeSource: 'entered', lines: lignes('1.00', '0.08', '1.08') }), [], null);
		if (!('lines' in r)) throw new Error('attendu des lignes');
		expect(r.lines[0].vat?.provenance).toBeNull();
	});

	const template = (rate: string) => ({ template: { ...newForeign('USD'), rate } });
	const comptes = [account(4), account(9), account(22, 'USD'), account(23, 'EUR')];

	it('USD 100, 0.8846, charge CHF, contrepartie USD : 88.46 / 7.17 / 95.63', () => {
		const r = responseToDrafts(response({ lines: lignes('100.00', '8.10', '108.10') }), comptes, template('0.8846'));
		if (!('lines' in r)) throw new Error('attendu des lignes');
		expect(r.lines.map((l) => [l.debit, l.credit])).toEqual([
			['88.46', ''],
			['7.17', ''],
			['', '95.63']
		]);
		expect(r.lines[2].foreign).toMatchObject({ currency: 'USD', amount: '108.10', side: 'credit', rate: '0.8846' });
		expect(r.lines[0].chfFromForeign).toEqual({ rate: '0.8846' });
		expect(r.lines[1].chfFromForeign).toEqual({ rate: '0.8846' });
	});

	it('cas x.xx5 : USD 12.29, 0.8850 → 10.88, 0.89, 11.76 (un centime d’écart)', () => {
		const r = responseToDrafts(response({ lines: lignes('12.29', '1.00', '13.29') }), comptes, template('0.8850'));
		if (!('lines' in r)) throw new Error('attendu des lignes');
		expect(r.lines.map((l) => l.debit || l.credit)).toEqual(['10.88', '0.89', '11.76']);
		expect(r.lines[2].foreign?.amount).toBe('13.29');
	});

	it('ligne CHF dérivée à 0.00 → FX_LINE_ROUNDS_TO_ZERO ; sans TVA → deux lignes', () => {
		expect(
			responseToDrafts(response({ lines: lignes('0.05', '0.01', '0.06') }), comptes, template('0.0057'))
		).toEqual({ error: 'FX_LINE_ROUNDS_TO_ZERO' });
		const deux = [lignes('100.00', '0', '100.00')[0], lignes('100.00', '0', '100.00')[2]];
		const r = responseToDrafts(response({ lines: deux }), comptes, template('0.9'));
		if (!('lines' in r)) throw new Error('attendu des lignes');
		expect(r.lines).toHaveLength(2);
	});

	it('ligne codée sur un compte en devise (charge USD) : `foreign` et `vat` gardés, CHF dérivé (revue P1, L-7 c)', () => {
		const l = lignes('100.00', '8.10', '108.10');
		l[0] = { ...l[0], accountId: 24 };
		l[2] = { ...l[2], accountId: 20 };
		const r = responseToDrafts(response({ lines: l }), [account(24, 'USD'), account(9), account(20)], template('0.8846'));
		if (!('lines' in r)) throw new Error('attendu des lignes');
		expect(r.lines[0].foreign).toMatchObject({ currency: 'USD', amount: '100.00', side: 'debit', rate: '0.8846' });
		expect(r.lines[0].vat).toMatchObject({ codeId: 16, role: 'base', group: 1, source: 'chosen' });
		expect(r.lines[0].debit).toBe('88.46');
		expect(r.lines[0].chfFromForeign).toBeUndefined();
		expect(r.lines[1]).toMatchObject({ debit: '7.17', chfFromForeign: { rate: '0.8846' } });
		expect(r.lines[1].vat).toMatchObject({ role: 'tax' });
		expect(r.lines[2].credit).toBe('95.63');
	});

	it('compte d’une autre devise que celle de la pièce : TWO_CURRENCIES', () => {
		const l = lignes('100.00', '8.10', '108.10');
		l[1] = { ...l[1], accountId: 23 };
		expect(responseToDrafts(response({ lines: l }), comptes, template('0.9'))).toEqual({ error: 'TWO_CURRENCIES' });
	});

	it('cours illisible : rien', () => {
		expect('error' in responseToDrafts(response({ lines: lignes('1', '0', '1') }), comptes, template('x'))).toBe(true);
	});

	it('équilibre en CHF du cas de référence (écart d’un centime soldé par le formulaire)', () => {
		const r = responseToDrafts(response({ lines: lignes('12.29', '1.00', '13.29') }), comptes, template('0.8850'));
		if (!('lines' in r)) throw new Error('attendu des lignes');
		const d = r.lines.reduce((s, l) => s.plus(l.debit || '0'), new Big(0));
		const c = r.lines.reduce((s, l) => s.plus(l.credit || '0'), new Big(0));
		expect(d.minus(c).toFixed(2)).toBe('0.01');
	});
});

describe('libellé proposé et avertissements (AC-3)', () => {
	it('« Achat — CODE » / « Vente — CODE », `#id` hors liste, genre seul sans code', () => {
		const ip = codeDe('purchase', 'normal');
		expect(assistantDescription('purchase', ip.id, CODES)).toBe(`Achat — ${ip.code}`);
		expect(assistantDescription('sale', 999, CODES)).toBe('Vente — #999');
		expect(assistantDescription('purchase', null, CODES)).toBe('Achat');
		expect(assistantDescription('sale', null, CODES)).toBe('Vente');
	});

	it('table de 81-5a, rang identique ; code inconnu par son code ; absent = vide ; devise en suffixe', () => {
		const w = [
			{ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '8.15' },
			{ code: 'VAT_RATE_MISSING_AT_DATE', line: 1, group: 1, category: 'normal' },
			{ code: 'VAT_INCONNU', line: 1, group: 1 }
		];
		const t = assistantWarningTexts(w, 3, null);
		expect(t[0]).toBe('Ligne 2 : TVA attendue 8.10, saisie 8.15');
		expect(t[1]).toMatch(/^Ligne 1 : aucun taux de la catégorie/);
		expect(t[2]).toBe('VAT_INCONNU');
		expect(assistantWarningTexts(undefined, 3, null)).toEqual([]);
		expect(assistantWarningTexts([w[0]], 3, 'USD')[0]).toBe('Ligne 2 : TVA attendue 8.10, saisie 8.15 (USD)');
	});
});
