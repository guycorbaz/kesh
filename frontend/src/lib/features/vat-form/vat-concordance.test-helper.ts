/**
 * Story 83-3b — fixtures des tests de la section *Concordance* : une réponse à écarts de chaque
 * genre, dont la différence est négative et égale la somme des effets. ⚠️ Module de test.
 */

import type { ConcordanceDiscrepancy, VatConcordance } from './vat-concordance.types';

/** Un écart ; les champs non donnés prennent une valeur neutre. */
export function ecart(p: Partial<ConcordanceDiscrepancy> & Pick<ConcordanceDiscrepancy, 'lineId'>): ConcordanceDiscrepancy {
	return {
		kind: 'UNCODED_LINE_ON_VAT_ACCOUNT',
		entryId: 100 + p.lineId,
		entryNumber: 200 + p.lineId,
		entryDate: '2025-05-10',
		journal: 'Ventes',
		description: `Écriture ${p.lineId}`,
		accountId: 22,
		accountNumber: '2200',
		accountName: 'TVA due',
		accountRole: 'VatPayable',
		debit: '0.00',
		credit: '0.00',
		effectTaxDue: '0.00',
		effectInputTax: '0.00',
		...p,
	};
}

/** Une concordance du 2e trimestre 2025 ; par défaut, cinq écarts dont la somme égale la différence. */
export function concordance(p: Partial<VatConcordance> = {}): VatConcordance {
	return {
		period: {
			year: 2025,
			number: 2,
			periodicity: 'quarterly',
			calendarFrom: '2025-04-01',
			calendarTill: '2025-06-30',
			from: '2025-04-01',
			till: '2025-06-30',
			provisional: false,
		},
		status: 'discrepancies',
		form: { taxDue: '94.00', inputTax: '21.20' },
		ledger: {
			taxDue: '175.00',
			inputTax: '11.20',
			accounts: [
				{ side: 'taxDue', accountId: 22, accountNumber: '2200', accountName: 'TVA due', debit: '0.00', credit: '175.00' },
				{ side: 'inputTax', accountId: 11, accountNumber: '1170', accountName: 'Impôt préalable', debit: '11.20', credit: '0.00' },
			],
		},
		difference: { taxDue: '81.00', inputTax: '-10.00' },
		discrepancies: [
			ecart({ lineId: 1, kind: 'UNCODED_LINE_ON_VAT_ACCOUNT', credit: '81.00', effectTaxDue: '81.00' }),
			ecart({
				lineId: 2,
				kind: 'CODED_LINE_NOT_COUNTED',
				reason: 'foreign_code',
				vatCode: 'DE19',
				accountNumber: '1170',
				accountName: 'Impôt préalable',
				debit: '5.00',
				effectInputTax: '5.00',
			}),
			ecart({
				lineId: 3,
				kind: 'CODED_LINE_NOT_COUNTED',
				reason: 'form_warning',
				formWarning: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION',
				vatCode: 'C1',
				credit: '0.00',
			}),
			ecart({
				lineId: 4,
				kind: 'TAX_LINE_OFF_VAT_ACCOUNT',
				vatCode: 'C2',
				accountNumber: '4000',
				accountName: 'Charges',
				debit: '15.00',
				effectInputTax: '-15.00',
			}),
			ecart({ lineId: 5, kind: 'TAX_AMOUNT_DEVIATION', vatCode: 'C1', expected: '81.00', found: '80.50' }),
		],
		designatedAccountMismatches: [],
		...p,
	};
}
