// Story 73-1a (#984, F-5) — les valeurs d'un compte bancaire sous la forme que compare la règle du
// conflit de version : des chaînes, rangées comme le serveur les range.

import { describe, it, expect } from 'vitest';
import {
	BANK_ACCOUNT_CONFLICT_FIELDS,
	BANK_ACCOUNT_CONFLICT_NORMALIZERS,
	bankAccountConflictValues,
	type BankAccountEditSource,
} from './bank-account-conflict';

const BASE: BankAccountEditSource = {
	bankName: 'BCV',
	description: null,
	iban: 'CH9300762011623852957',
	qrIban: null,
	journalAccountId: 1020,
	isPrimary: true,
	cardLast4: null,
	provider: null,
	providerAccount: null,
	feeAccountId: null,
	payoutBankAccountId: null,
};

describe('bankAccountConflictValues (Story 73-1a, F-5)', () => {
	it('range chaque champ sous une forme canonique de chaîne', () => {
		expect(bankAccountConflictValues(BASE)).toEqual({
			bankName: 'BCV',
			description: '',
			cardLast4: '',
			provider: '',
			providerAccount: '',
			feeAccountId: '',
			payoutBankAccountId: '',
			iban: 'CH9300762011623852957',
			qrIban: '',
			journalAccountId: '1020',
			isPrimary: 'true',
		});
	});

	it('booléen : true et false sont deux chaînes distinctes', () => {
		expect(bankAccountConflictValues({ ...BASE, isPrimary: false }).isPrimary).toBe('false');
	});

	it('identifiants : décimal, null vaut la chaîne vide', () => {
		const v = bankAccountConflictValues({
			...BASE,
			journalAccountId: null,
			feeAccountId: 6100,
			payoutBankAccountId: 7,
		});
		expect(v.journalAccountId).toBe('');
		expect(v.feeAccountId).toBe('6100');
		expect(v.payoutBankAccountId).toBe('7');
	});

	it('prestataire et libellé : repris tels quels', () => {
		const v = bankAccountConflictValues({ ...BASE, provider: 'wise', providerAccount: 'Wise Pro' });
		expect(v.provider).toBe('wise');
		expect(v.providerAccount).toBe('Wise Pro');
	});

	it('la liste des champs et celle des valeurs coïncident', () => {
		expect(Object.keys(bankAccountConflictValues(BASE)).sort()).toEqual(
			[...BANK_ACCOUNT_CONFLICT_FIELDS].sort(),
		);
	});

	it("l'IBAN et le QR-IBAN se comparent sans espaces et en majuscules", () => {
		const n = BANK_ACCOUNT_CONFLICT_NORMALIZERS;
		expect(n.iban?.('ch93 0076 2011 6238 5295 7')).toBe('CH9300762011623852957');
		expect(n.qrIban?.(' ch45 3000 0001 2345 6789 0 ')).toBe('CH4530000001234567890');
		expect(n.qrIban?.(null)).toBe('');
	});
});
