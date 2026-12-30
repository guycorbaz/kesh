// Story 121-3 (#1535, #1540, #1543, #1544) — le modèle des champs de prestataire du
// formulaire des comptes bancaires, seul.
import { describe, expect, it } from 'vitest';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from './bank-accounts.api';
import { effectiveId, payoutChoice, type PayoutSituation } from './provider-form';

const seul = (id: number) => (x: number) => x === id;

describe('effectiveId', () => {
	it('le choix d’abord, à défaut la valeur enregistrée ; « Non configuré » est un choix', () => {
		expect(effectiveId(null, 4, true, () => true)).toBe(4);
		expect(effectiveId({ id: 6 }, 4, true, () => true)).toBe(6);
		expect(effectiveId({ id: null }, 4, true, () => true)).toBeNull();
	});
	it('non admise : la valeur enregistrée au compte du plan enregistré, rien ailleurs', () => {
		expect(effectiveId(null, 4, true, () => false)).toBe(4);
		expect(effectiveId(null, 4, false, () => false)).toBeNull();
		expect(effectiveId({ id: 6 }, 4, true, seul(4))).toBe(4);
		expect(effectiveId({ id: 6 }, 4, false, seul(4))).toBeNull();
	});
});

const CHF = { id: 20, currency: null } as unknown as AccountResponse;
const EUR = { id: 22, currency: 'EUR' } as unknown as AccountResponse;
const compte = (id: number, o: Partial<BankAccountSummary> = {}) =>
	({
		id,
		bankName: `Banque ${id}`,
		description: null,
		accountKind: 'bank',
		provider: null,
		archived: false,
		closedOn: null,
		journalAccountId: EUR.id,
		...o,
	}) as unknown as BankAccountSummary;

const situation = (o: Partial<PayoutSituation>): PayoutSituation => ({
	picked: null,
	stored: 4,
	atStoredLedger: true,
	bankAccounts: [compte(4), compte(6)],
	accounts: [CHF, EUR],
	ledgerCurrency: 'EUR',
	selfId: 2,
	...o,
});

describe('payoutChoice', () => {
	it('destination admise : dans la liste, aucune option à part', () => {
		const c = payoutChoice(situation({}));
		expect(c.value).toBe(4);
		expect(c.candidates.map((b) => b.id)).toEqual([4, 6]);
		expect(c.outside).toEqual([]);
	});
	it.each([
		['devenue compte Stripe', { provider: 'stripe' as const }],
		['compte du plan d’une autre devise', { journalAccountId: CHF.id }],
	])('%s : gardée, nommée « refused », encore offerte après un autre choix', (_nom, o) => {
		const bankAccounts = [compte(4, o), compte(6)];
		expect(payoutChoice(situation({ bankAccounts }))).toMatchObject({ value: 4, outside: [{ kind: 'refused', id: 4, stored: true }] });
		expect(payoutChoice(situation({ bankAccounts, picked: { id: 6 } }))).toMatchObject({
			value: 6,
			outside: [{ kind: 'refused', id: 4, stored: true }],
		});
		// Compte du plan changé : le serveur la rejugerait, elle n'est plus offerte.
		expect(payoutChoice(situation({ bankAccounts, atStoredLedger: false }))).toMatchObject({ value: null, outside: [] });
	});
	it('absente des comptes lus : jamais écartée, même compte du plan changé', () => {
		const bankAccounts = [compte(6)];
		for (const atStoredLedger of [true, false]) {
			expect(payoutChoice(situation({ bankAccounts, atStoredLedger }))).toMatchObject({
				value: 4,
				outside: [{ kind: 'missing', id: 4 }],
			});
		}
	});
	it('comptes du plan pas encore lus : rien ne s’écarte', () => {
		expect(payoutChoice(situation({ accounts: [], atStoredLedger: false })).value).toBe(4);
	});
	it.each([
		['archivé', { archived: true }],
		['clos', { closedOn: '2026-03-31' }],
		['compte Stripe', { provider: 'stripe' as const }],
	])('choix devenu %s : reste affiché comme non admis, la destination enregistrée ne le remplace pas', (_nom, o) => {
		const bankAccounts = [compte(4), compte(6, o)];
		const picked = { id: 6 };
		const outside = [{ kind: 'refused', id: 6, stored: false }];
		expect(payoutChoice(situation({ bankAccounts, picked }))).toMatchObject({ value: 6, outside });
		expect(payoutChoice(situation({ bankAccounts, picked, stored: null, atStoredLedger: false }))).toMatchObject({
			value: 6,
			outside,
		});
		// Compte du plan d'une autre devise : c'est la devise qui l'écarte.
		expect(payoutChoice(situation({ bankAccounts, picked, ledgerCurrency: null })).value).not.toBe(6);
	});
	it('destination enregistrée et choix tous deux non admis : les deux sont nommés', () => {
		const bankAccounts = [compte(4, { provider: 'stripe' }), compte(6, { archived: true })];
		expect(payoutChoice(situation({ bankAccounts, picked: { id: 6 } }))).toMatchObject({
			value: 6,
			outside: [
				{ kind: 'refused', id: 4, stored: true },
				{ kind: 'refused', id: 6, stored: false },
			],
		});
	});
	it('création : le choix écarté par la devise revient avec elle', () => {
		const s = { stored: null, atStoredLedger: false, picked: { id: 6 } };
		expect(payoutChoice(situation({ ...s, ledgerCurrency: null })).value).toBeNull();
		expect(payoutChoice(situation(s)).value).toBe(6);
	});
});
