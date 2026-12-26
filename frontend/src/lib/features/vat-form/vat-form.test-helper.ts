/**
 * Story 83-2b — fixtures des tests de l'écran *Décompte TVA* : un formulaire à deux taux, une
 * ligne à deux contributions (200 et 303 base), deux lignes de TVA pour une même base, une base
 * d'achat sans contribution, une ligne avertie ; et les listes de périodes. ⚠️ Module de test.
 */

import type {
	VatForm,
	VatFormLine,
	VatPeriodListItem,
	VatPeriodsResponse,
} from './vat-form.types';

/** Une ligne de formulaire ; les champs non donnés prennent une valeur neutre. */
export function ligne(p: Partial<VatFormLine> & Pick<VatFormLine, 'lineId' | 'entryId'>): VatFormLine {
	return {
		entryNumber: p.entryId,
		entryDate: '2025-05-10',
		journal: 'Ventes',
		description: `Écriture ${p.entryId}`,
		accountId: 1,
		accountNumber: '3200',
		accountName: 'Ventes de marchandises',
		vatCodeId: 1,
		vatCode: 'C1',
		vatRole: 'base',
		vatGroup: 1,
		debit: '0.00',
		credit: '0.00',
		declaredBase: null,
		contributions: [],
		...p,
	};
}

/** Les 19 chiffres de `figures`, dans l'ordre du formulaire, montants donnés ou nuls. */
export function chiffres(montants: Record<number, string>): VatForm['figures'] {
	return [200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 400, 405, 410, 415, 420, 500, 510, 900, 910].map(
		(box) => ({ box, amount: montants[box] ?? '0.00' }),
	);
}

/** Un formulaire de 2025, 2e trimestre, à deux taux. */
export function formulaire(p: Partial<VatForm> = {}): VatForm {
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
		method: 'effective',
		consideration: 'agreed',
		roundPayableTo5ct: false,
		figures: chiffres({ 200: '1500.00', 299: '1500.00', 400: '21.20', 500: '72.80' }),
		suppliesPerRate: [
			{ box: 303, category: 'normal', rate: '8.10', base: '1000.00', tax: '81.00' },
			{ box: 303, category: 'reduced', rate: '2.60', base: '500.00', tax: '13.00' },
		],
		acquisitions: [],
		totals: {
			taxDue: '94.00',
			inputTax: '21.20',
			payable: '72.80',
			payableRounded: '72.80',
			acquisitionBase: '0.00',
			acquisitionTax: '0.00',
		},
		lines: [
			ligne({
				lineId: 1,
				entryId: 10,
				credit: '1000.00',
				contributions: [
					{ box: 200, rate: null, part: 'base', amount: '1000.00' },
					{ box: 303, rate: '8.10', part: 'base', amount: '1000.00' },
				],
			}),
			ligne({
				lineId: 2,
				entryId: 10,
				vatRole: 'tax',
				accountNumber: '2200',
				accountName: 'TVA due',
				credit: '50.00',
				contributions: [{ box: 303, rate: '8.10', part: 'tax', amount: '50.00' }],
			}),
			ligne({
				lineId: 3,
				entryId: 10,
				vatRole: 'tax',
				accountNumber: '2200',
				accountName: 'TVA due',
				credit: '31.00',
				contributions: [{ box: 303, rate: '8.10', part: 'tax', amount: '31.00' }],
			}),
			ligne({
				lineId: 4,
				entryId: 11,
				credit: '500.00',
				contributions: [
					{ box: 200, rate: null, part: 'base', amount: '500.00' },
					{ box: 303, rate: '2.60', part: 'base', amount: '500.00' },
				],
			}),
			ligne({
				lineId: 5,
				entryId: 11,
				vatRole: 'tax',
				credit: '13.00',
				contributions: [{ box: 303, rate: '2.60', part: 'tax', amount: '13.00' }],
			}),
			ligne({
				lineId: 6,
				entryId: 12,
				journal: 'Achats',
				accountNumber: '4200',
				accountName: 'Achats de marchandises',
				debit: '200.00',
			}),
			ligne({
				lineId: 7,
				entryId: 12,
				journal: 'Achats',
				vatRole: 'tax',
				accountNumber: '1170',
				accountName: 'Impôt préalable',
				debit: '16.20',
				contributions: [{ box: 400, rate: null, part: 'tax', amount: '16.20' }],
			}),
			ligne({
				lineId: 9,
				entryId: 14,
				journal: 'Achats',
				vatRole: 'tax',
				accountNumber: '1170',
				accountName: 'Impôt préalable',
				debit: '5.00',
				declaredBase: '61.73',
				contributions: [{ box: 400, rate: null, part: 'tax', amount: '5.00' }],
			}),
		],
		warnings: [],
		corrections: [],
		nonDeductible: [],
		...p,
	};
}

/** Story 86-5b — les 15 chiffres de `figures` d'une méthode simple (liste TDFN de 86-5a1). */
export function chiffresSimples(montants: Record<number, string>): VatForm['figures'] {
	return [200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910].map((box) => ({
		box,
		amount: montants[box] ?? '0.00',
	}));
}

/**
 * Story 86-5b — un formulaire TDFN de 2025, semestre 1 : deux activités au **même** taux net
 * (A « 12345 Conseil », id 7 ; B « 20000 Vente », id 3), une activité sans taux net (C « 30000
 * Atelier », id 9), une acquisition au taux légal (base seule), une correction 415 hors comptes.
 * L'impôt de A porte quatre décimales (`74.4124`), arrondi à l'affichage seulement.
 */
export function formulaireTdfn(p: Partial<VatForm> = {}): VatForm {
	return formulaire({
		method: 'net_tax_rate',
		period: {
			year: 2025,
			number: 1,
			periodicity: 'half_yearly',
			calendarFrom: '2025-01-01',
			calendarTill: '2025-06-30',
			from: '2025-01-01',
			till: '2025-06-30',
			provisional: false,
		},
		figures: chiffresSimples({ 200: '1750.00', 299: '1750.00', 415: '10.00', 500: '123.51' }),
		suppliesPerRate: [],
		suppliesPerActivity: [
			{ box: 323, activityId: 7, activityNumber: '12345', label: 'Conseil', rate: '6.20', ownRate: true, base: '1200.20', tax: '74.4124' },
			{ box: 323, activityId: 3, activityNumber: '20000', label: 'Vente', rate: '6.20', ownRate: true, base: '500.00', tax: '31.00' },
			{ box: 323, activityId: 9, activityNumber: '30000', label: 'Atelier', rate: null, ownRate: null, base: '49.80', tax: null },
		],
		acquisitions: [{ box: 383, category: 'normal', rate: '8.10', base: '100.00', tax: '8.10' }],
		totals: {
			taxDue: '113.5125',
			inputTax: '-10.00',
			payable: '123.5125',
			payableRounded: '123.51',
			acquisitionBase: '100.00',
			acquisitionTax: '8.10',
		},
		lines: [
			ligne({
				lineId: 21,
				entryId: 40,
				credit: '1000.20',
				contributions: [
					{ box: 200, rate: null, part: 'base', amount: '1000.20' },
					{ box: 323, rate: '6.20', part: 'base', amount: '1000.20', activityId: 7 },
				],
			}),
			ligne({
				lineId: 22,
				entryId: 41,
				credit: '500.00',
				contributions: [
					{ box: 200, rate: null, part: 'base', amount: '500.00' },
					{ box: 323, rate: '6.20', part: 'base', amount: '500.00', activityId: 3 },
				],
			}),
			ligne({
				lineId: 23,
				entryId: 42,
				credit: '200.00',
				contributions: [
					{ box: 200, rate: null, part: 'base', amount: '200.00' },
					{ box: 323, rate: '6.20', part: 'base', amount: '200.00', activityId: 7 },
				],
			}),
			ligne({
				lineId: 24,
				entryId: 43,
				credit: '49.80',
				contributions: [
					{ box: 200, rate: null, part: 'base', amount: '49.80' },
					{ box: 323, rate: null, part: 'base', amount: '49.80', activityId: 9 },
				],
			}),
			ligne({
				lineId: 25,
				entryId: 44,
				journal: 'Achats',
				accountNumber: '4200',
				debit: '100.00',
				contributions: [{ box: 383, rate: '8.10', part: 'base', amount: '100.00' }],
			}),
		],
		...p,
	});
}

/** Une période de la liste. */
export function periode(p: Partial<VatPeriodListItem> & Pick<VatPeriodListItem, 'number'>): VatPeriodListItem {
	return {
		calendarFrom: '2025-01-01',
		calendarTill: '2025-03-31',
		from: null,
		till: null,
		provisional: false,
		available: true,
		unavailableReason: null,
		...p,
	};
}

/** Les quatre trimestres d'une année, tous disponibles ; `close` = nombre de trimestres terminés, les suivants provisoires. */
export function trimestres(year: number, close: number, p: Partial<VatPeriodsResponse> = {}): VatPeriodsResponse {
	const bornes = [
		['01-01', '03-31'],
		['04-01', '06-30'],
		['07-01', '09-30'],
		['10-01', '12-31'],
	];
	return {
		year,
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'agreed',
		roundPayableTo5ct: false,
		periods: bornes.map(([du, au], i) =>
			periode({
				number: i + 1,
				calendarFrom: `${year}-${du}`,
				calendarTill: `${year}-${au}`,
				from: `${year}-${du}`,
				till: `${year}-${au}`,
				provisional: i + 1 > close,
			}),
		),
		...p,
	};
}

/** Une promesse dont on décide la résolution (réponses tardives). */
export function differee<T>(): { promise: Promise<T>; resolve: (v: T) => void; reject: (e: unknown) => void } {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}
