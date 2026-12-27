// Story v017-3b (#687, AC-12) — le miroir de `purchase_line_total` (kesh-core) et le
// refus serveur `SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES`.
//
// ⚠️ Chaque test nomme la mutation qu'il attrape. i18nMsg rend son repli, variables
// substituées : les textes vérifiés sont ceux du repli français (= catalogue fr-CH).

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback,
}));

import {
	decimalForServer,
	describeSubmitError,
	dueBeforeInvoiceDate,
	emptyLine,
	firstLineNotInCentimes,
	firstLineUnitPriceProblem,
	formatLiveTotal,
	formLineFromResponse,
	lineNotInCentimes,
	linesForServer,
	linesInvalid,
	paymentFields,
	readableUnambiguousAmount,
	sumGross,
	emptyFormLine,
	vatAmountProblem,
	vatAmountDeviation,
	firstVatOnlyWithoutDeclaredBase,
	linesWithRatesNotValidAtDate,
	ratesMatch,
	type SupplierFormLine,
	canConfirmFrom,
	canSubmitFrom,
	canWriteEntry,
	citedInvoiceLabel,
	duplicateRefusalText,
	readDuplicateRefusal,
	stateAfterRejection,
	SUPPLIER_DUPLICATE_CODES,
	SUPPLIER_FORM_STATES,
	supplierInvoiceDifferences,
	sameSupplierInvoiceInput,
} from './supplier-invoice-form';
import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
import { readJournalAmount } from '$lib/features/journal-entries/balance';
import type { CreateSupplierInvoiceRequest } from './supplier-invoices.types';
import { aLaDate, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

function line(quantity: string, unitPrice: string): SupplierFormLine {
	return { ...emptyLine(), description: 'x', quantity, unitPrice, expenseAccountId: 40 };
}

describe('lineNotInCentimes — les cas de l’AC-1', () => {
	it.each([
		['1', '12.50'],
		['2', '0.125'],
		['4', '2.5000'],
		['0.1', '0.1'],
		['0.3', '0.1'],
	])('%s × %s est au centime', (q, p) => {
		expect(lineNotInCentimes(line(q, p))).toBeNull();
	});

	it.each([
		['3', '33.3333', '99.9999'],
		// Story 36-18a (AC3) : « 3.333 » est ambigu (trois décimales, entier sans groupement)
		// et la ligne n'est plus totalisée ; le même prix au millième s'écrit « 3.3330 ».
		['1.5', '3.3330', '4.9995'],
		['1', '0.005', '0.005'],
	])('%s × %s n’est pas au centime (montant %s)', (q, p, total) => {
		expect(lineNotInCentimes(line(q, p))).toBe(total);
	});

	it('accepte la virgule décimale, comme AMOUNT_RE', () => {
		expect(lineNotInCentimes(line('3', '33,3333'))).toBe('99.9999');
		expect(lineNotInCentimes(line('1', '12,50'))).toBeNull();
	});

	it('lit une quantité vide comme 1, comme l’envoi', () => {
		expect(lineNotInCentimes(line('', '0.005'))).toBe('0.005');
		expect(lineNotInCentimes(line('', '12.50'))).toBeNull();
	});

	it('ne refuse rien sur une saisie vide ou illisible', () => {
		expect(lineNotInCentimes(line('1', ''))).toBeNull();
		expect(lineNotInCentimes(line('abc', '1.005'))).toBeNull();
	});

	it('affiche le montant sans notation exponentielle', () => {
		expect(lineNotInCentimes(line('0.0001', '0.0001'))).toBe('0.00000001');
	});

	it('firstLineNotInCentimes rend la première ligne fautive (0-based) et son montant', () => {
		expect(firstLineNotInCentimes([line('1', '10'), line('3', '33.3333')])).toEqual({
			index: 1,
			lineTotal: '99.9999',
		});
		expect(firstLineNotInCentimes([line('1', '10')])).toBeNull();
	});
});

// Story v017-4b (#830, AC-24 (c)) — un montant se lit UNE fois (`parseAmount`) et part
// avec un point décimal ; la quantité vide vaut 1 partout ; un prix vide est refusé.
describe('#830 — la virgule décimale et les valeurs vides', () => {
	it.each([
		['12,50', '12.50'],
		['12.50', '12.50'],
		['1,5', '1.5'],
		['100', '100'],
		[' 3,3333 ', '3.3333'],
	])('decimalForServer(%j) → %j', (raw, sent) => {
		expect(decimalForServer(raw)).toBe(sent);
	});

	it('le montant attendu part avec un point (M32)', () => {
		expect(paymentFields({ iban: '', reference: '', expectedAmount: '10,00' }).expectedPaymentAmount).toBe(
			'10.00',
		);
		expect(paymentFields({ iban: '', reference: '', expectedAmount: '  ' }).expectedPaymentAmount).toBeNull();
	});

	it('le total vivant lit la virgule et la quantité vide comme l’envoi (1)', () => {
		expect(sumGross([line('', '12,50')]).toFixed()).toBe('12.5');
		expect(sumGross([line('2', '1,25')]).toFixed()).toBe('2.5');
	});

	it('un prix vide est une ligne invalide, jamais lue 0 (M33)', () => {
		expect(linesInvalid([line('1', '')])).toBe(true);
		expect(linesInvalid([line('', '10')])).toBe(false);
		expect(linesInvalid([line('1', '10,00')])).toBe(false);
	});
});

// Story v017-4b (#853, AC-24 (b)) — une échéance antérieure à la date est refusée.
describe('#853 — dueBeforeInvoiceDate', () => {
	it('signale une échéance strictement antérieure, laisse passer égale ou absente', () => {
		expect(dueBeforeInvoiceDate('2026-05-10', '2026-05-09')).toBe(true);
		expect(dueBeforeInvoiceDate('2026-05-10', '2026-05-10')).toBe(false);
		expect(dueBeforeInvoiceDate('2026-05-10', '')).toBe(false);
		expect(dueBeforeInvoiceDate('', '2026-05-09')).toBe(false);
	});

	it('le refus du serveur va sous l’échéance, avec les deux dates', () => {
		const e = describeSubmitError({
			code: 'SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE',
			status: 400,
			message: 'serveur',
			details: { invoiceDate: '2026-05-10', dueDate: '2026-05-09' },
		});
		expect(e.field).toBe('due');
		// Le texte et la clé du serveur (`error-supplier-invoice-due-before-invoice-date`),
		// dates au format suisse.
		expect(e.message).toBe("L'échéance (09.05.2026) précède la date de la facture (10.05.2026).");
	});

	it('un conflit de version invite à recharger (AC-23)', () => {
		const e = describeSubmitError({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'x' });
		expect(e.field).toBeNull();
		expect(e.message).toMatch(/rechargez la page/);
	});
});

// Story v017-4b (#835, AC-24 (d)) — le total vivant aux décimales exactes.
describe('#835 — formatLiveTotal', () => {
	it('montre les quatre décimales d’un total sous le centime, deux sinon (M26)', () => {
		expect(formatLiveTotal(sumGross([line('3', '33.3333')]))).toBe('99.9999');
		expect(formatLiveTotal(sumGross([line('1', '100')]))).toBe('100.00');
	});
});

// Story v017-4b (AC-23) — une ligne lue du serveur, rendue au formulaire.
describe('formLineFromResponse', () => {
	const RATES = [{ rate: '8.10' }, { rate: '2.60' }];
	it('quantité et prix lisibles, taux aligné sur la liste', () => {
		expect(
			formLineFromResponse(
				{
					position: 0,
					description: 'Fourniture',
					quantity: '1.0000',
					unitPrice: '100.2000',
					vatRate: '8.10',
					lineTotal: '100.20',
					expenseAccountId: 40,
				},
				RATES,
			),
		).toMatchObject({
			description: 'Fourniture',
			quantity: '1',
			unitPrice: '100.20',
			vatRate: '8.10',
			expenseAccountId: 40,
			// Story 85-7b : sans champ de 85-7a, la ligne relue est ordinaire, sans code ni TVA saisie.
			_kind: 'ordinary',
			vatCodeId: null,
			vatAmountInput: '',
			declaredBaseInput: '',
		});
	});

	// Story 85-7b (AC-9, AC-15, C-7a-3) — la forme d'une ligne relue : TVA seule si et seulement si
	// `declaredBaseAmount` est posé ; la TVA facturée relue (« 0 » compris) se rouvre saisie.
	it('ligne relue : TVA seule par la seule présence de la valeur déclarée ; TVA facturée relue', () => {
		const base = {
			position: 0,
			description: 'Décision 123',
			quantity: '1.0000',
			unitPrice: '81.0000',
			vatRate: '0.00',
			lineTotal: '81.00',
			expenseAccountId: 40,
			vatCodeId: 21,
		};
		const seule = formLineFromResponse({ ...base, vatAmount: null, declaredBaseAmount: '1000.0000' }, RATES);
		expect(seule._kind).toBe('vat_only');
		expect(seule.declaredBaseInput).toBe('1000.00');
		expect(seule.vatCodeId).toBe(21);
		expect(seule._codeSource).toBe('read');
		const ordinaire = formLineFromResponse({ ...base, vatAmount: '0.0000', declaredBaseAmount: null }, RATES);
		expect(ordinaire._kind).toBe('ordinary');
		expect(ordinaire.vatAmountInput).toBe('0.00');
		// Deux lignes relues n'ont jamais le même identifiant d'écran.
		expect(seule._uid).not.toBe(ordinaire._uid);
	});

	it('garde les quatre décimales d’un prix, et un taux nul vaut l’option « 0 »', () => {
		const l = formLineFromResponse(
			{
				position: 1,
				description: 'x',
				quantity: '3.0000',
				unitPrice: '33.3333',
				vatRate: '0.00',
				lineTotal: '99.9999',
				expenseAccountId: 41,
			},
			RATES,
		);
		expect(l.quantity).toBe('3');
		expect(l.unitPrice).toBe('33.3333');
		expect(l.vatRate).toBe('0');
	});
});

// Story 36-18a (#1159, #1172 ; D2, D6, D7 ; AC1, AC3, AC4, AC6) — le prix unitaire et le
// montant attendu se lisent comme le montant d'une écriture ; un montant du serveur ne se
// rouvre jamais ambigu.
describe('Story 36-18a — readableUnambiguousAmount (D2, mutation M2)', () => {
	it.each([
		['1.2340', '1.2340'],
		['12.3450', '12.3450'],
		['1.2500', '1.25'],
		['1250.0000', '1250.00'],
		['33.3333', '33.3333'],
		['100.2000', '100.20'],
		['0.1250', '0.125'],
		['1000.1230', '1000.123'],
	])('%s → %s', (raw, shown) => {
		const s = readableUnambiguousAmount(raw, 2);
		expect(s).toBe(shown);
		expect(readJournalAmount(s).kind).toBe('clear');
	});

	it('une valeur illisible est rendue telle quelle', () => {
		expect(readableUnambiguousAmount('abc', 2)).toBe('abc');
	});
});

describe('Story 36-18a — le prix unitaire fournisseur (D6, AC3, AC6)', () => {
	it('« 1.250 » rend la ligne invalide et n’est pas totalisé (mutation M7)', () => {
		expect(linesInvalid([line('1', '1.250')])).toBe(true);
		expect(sumGross([line('1', '1.250'), line('1', '10')]).toFixed()).toBe('10');
		expect(lineNotInCentimes(line('1', '1.250'))).toBeNull();
	});

	it('« 12’34 » est illisible : ligne invalide', () => {
		expect(linesInvalid([line('1', "12'34")])).toBe(true);
	});

	it('« 1’250 », quantité 2 → unitPrice 1250, quantity 2 (mutation M8)', () => {
		const [l] = linesForServer([line('2', "1'250")]);
		expect(l.unitPrice).toBe('1250');
		expect(l.quantity).toBe('2');
		expect(sumGross([line('2', "1'250")]).toFixed()).toBe('2500');
	});

	it('la quantité « 1.250 » reste acceptée (hors de la règle, C-e360-6)', () => {
		expect(linesInvalid([line('1.250', '10')])).toBe(false);
		expect(linesForServer([line('1.250', '10')])[0].quantity).toBe('1.250');
	});

	it.each([
		['1.25', '1.25'],
		['1250', '1250'],
		["1'250.50", '1250.50'],
		['1’250', '1250'],
		['1,25', '1.25'],
		['0.50', '0.50'],
		['  1250  ', '1250'],
	])('« %s » : ligne valide, prix envoyé %s (AC6)', (raw, sent) => {
		expect(linesInvalid([line('1', raw)])).toBe(false);
		expect(linesForServer([line('1', raw)])[0].unitPrice).toBe(sent);
	});

	it('la première ligne au prix ambigu ou illisible est nommée (mutation M9)', () => {
		expect(firstLineUnitPriceProblem([line('1', '10'), line('1', '1.250')])).toEqual({
			index: 1,
			problem: 'ambiguous',
		});
		expect(firstLineUnitPriceProblem([line('1', "12'34"), line('1', '1.250')])).toEqual({
			index: 0,
			problem: 'unreadable',
		});
		expect(firstLineUnitPriceProblem([line('1', ''), line('1', '10')])).toBeNull();
	});

	it('une ligne rouverte au prix 1.2340 se montre 1.2340, lisible, et repart 1.2340 (mutation M10)', () => {
		const l = formLineFromResponse(
			{
				position: 0,
				description: 'x',
				quantity: '1.0000',
				unitPrice: '1.2340',
				vatRate: '0.00',
				lineTotal: '1.23',
				expenseAccountId: 40,
			},
			[],
		);
		expect(l.unitPrice).toBe('1.2340');
		expect(linesInvalid([l])).toBe(false);
		expect(linesForServer([l])[0].unitPrice).toBe('1.2340');
	});
});

// ---------------------------------------------------------------------------
// Story 85-7b (AC-5, AC-6, AC-9, AC-10, AC-14, AC-15, AC-19) — ce qui part, par forme de ligne.
// ---------------------------------------------------------------------------

const JEU_ACHAT = aLaDate(jeuSuisse(), '2026-06-15');
const IPI = par(JEU_ACHAT, 'IPI');
const APSETRM = par(JEU_ACHAT, 'APSETRM');

describe('Story 85-7b — linesForServer par forme de ligne (AC-5, AC-6, AC-9, AC-15)', () => {
	const ordinaire = (over: Partial<SupplierFormLine> = {}): SupplierFormLine => ({
		...line('1', '100'),
		vatRate: '8.10',
		vatCodeId: IPI.id,
		...over,
	});

	it('ligne ordinaire : `vatCodeId` et `vatRate` ; TVA facturée vide → absente, « 0 » → `"0"` (mutation : vide = 0)', () => {
		const [vide] = linesForServer([ordinaire()], JEU_ACHAT);
		expect(vide.vatCodeId).toBe(IPI.id);
		expect(vide.vatRate).toBe('8.10');
		expect('vatAmount' in vide).toBe(false);
		const [zero] = linesForServer([ordinaire({ vatAmountInput: '0' })], JEU_ACHAT);
		expect(zero.vatAmount).toBe('0');
		const [saisie] = linesForServer([ordinaire({ vatAmountInput: '8,12' })], JEU_ACHAT);
		expect(saisie.vatAmount).toBe('8.12');
		expect('declaredBaseAmount' in saisie).toBe(false);
	});

	it('une colonne vide part en `vatCodeId: null` (le serveur propose)', () => {
		const [l] = linesForServer([ordinaire({ vatCodeId: null })], JEU_ACHAT);
		expect(l.vatCodeId).toBeNull();
	});

	it('acquisition : `vatRate` 0 et jamais de `vatAmount`, même saisi avant le changement de code (mutation)', () => {
		const [l] = linesForServer([ordinaire({ vatCodeId: APSETRM.id, vatAmountInput: '8.10' })], JEU_ACHAT);
		expect(l.vatRate).toBe('0');
		expect('vatAmount' in l).toBe(false);
	});

	it('TVA seule : quantité 1, prix = montant de la TVA, taux 0, valeur déclarée, sans `vatAmount`', () => {
		const seule: SupplierFormLine = {
			...emptyFormLine('vat_only'),
			description: 'Décision de taxation 42',
			unitPrice: '81',
			expenseAccountId: 40,
			vatCodeId: IPI.id,
			vatAmountInput: '5',
			declaredBaseInput: "1'000",
		};
		const [l] = linesForServer([seule], JEU_ACHAT);
		expect(l).toEqual({
			description: 'Décision de taxation 42',
			quantity: '1',
			unitPrice: '81',
			vatRate: '0',
			expenseAccountId: 40,
			vatCodeId: IPI.id,
			declaredBaseAmount: '1000',
		});
	});

	it('aucun champ d’écran ne part (`_uid`, `_kind`, provenance, saisies brutes)', () => {
		const [l] = linesForServer([ordinaire({ vatAmountInput: '1' })], JEU_ACHAT);
		for (const k of Object.keys(l)) expect(k.startsWith('_')).toBe(false);
		expect('vatAmountInput' in l).toBe(false);
		expect('declaredBaseInput' in l).toBe(false);
	});
});

describe('Story 85-7b — la TVA facturée saisie (AC-6)', () => {
	it('vide : rien à signaler ; illisible ou ambiguë : refusée comme le prix', () => {
		expect(vatAmountProblem(line('1', '100'), JEU_ACHAT, false)).toBeNull();
		expect(vatAmountProblem({ ...line('1', '100'), vatAmountInput: '1.250' }, JEU_ACHAT, false)).toBe('ambiguous');
		expect(vatAmountProblem({ ...line('1', '100'), vatAmountInput: 'abc' }, JEU_ACHAT, false)).toBe('unreadable');
	});

	it('en TTC, une TVA saisie ≥ brut bloque (`not_below_gross`)', () => {
		const l = { ...line('1', '108.10'), vatRate: '8.10', vatAmountInput: '108.10' };
		expect(vatAmountProblem(l, JEU_ACHAT, true)).toBe('not_below_gross');
		expect(vatAmountProblem({ ...l, vatAmountInput: '8.10' }, JEU_ACHAT, true)).toBeNull();
		expect(vatAmountProblem(l, JEU_ACHAT, false)).toBeNull();
	});

	it('écart de plus d’un centime signalé ; « 0 » saisi sur un taux non nul signalé ; vide jamais', () => {
		const l = { ...line('1', '100'), vatRate: '8.10' };
		expect(vatAmountDeviation(l, JEU_ACHAT, false)).toBeNull();
		expect(vatAmountDeviation({ ...l, vatAmountInput: '8.11' }, JEU_ACHAT, false)).toBeNull();
		expect(vatAmountDeviation({ ...l, vatAmountInput: '8.12' }, JEU_ACHAT, false)).toEqual({ found: '8.12', expected: '8.10' });
		expect(vatAmountDeviation({ ...l, vatAmountInput: '0' }, JEU_ACHAT, false)).toEqual({ found: '0.00', expected: '8.10' });
		// En TTC, l'attendue est extraite du brut.
		expect(vatAmountDeviation({ ...line('1', '108.10'), vatRate: '8.10', vatAmountInput: '0' }, JEU_ACHAT, true)).toEqual({
			found: '0.00',
			expected: '8.10',
		});
	});

	it('aucun signal ni refus sur une acquisition ou une TVA seule (aucun champ)', () => {
		const acq = { ...line('1', '100'), vatCodeId: APSETRM.id, vatAmountInput: '1.250' };
		expect(vatAmountProblem(acq, JEU_ACHAT, false)).toBeNull();
		expect(vatAmountDeviation({ ...acq, vatAmountInput: '9' }, JEU_ACHAT, false)).toBeNull();
	});
});

describe('Story 85-7b — garde de la valeur déclarée (AC-9)', () => {
	const seule = (declared: string): SupplierFormLine => ({
		...emptyFormLine('vat_only'),
		description: 'x',
		unitPrice: '81',
		expenseAccountId: 40,
		declaredBaseInput: declared,
	});
	it('vide, nulle, illisible ou ambiguë : la ligne est nommée (rang 0-based) ; lisible et > 0 : rien', () => {
		for (const v of ['', '0', 'abc', '1.250', '-5']) {
			expect(firstVatOnlyWithoutDeclaredBase([line('1', '10'), seule(v)]), v).toBe(1);
		}
		expect(firstVatOnlyWithoutDeclaredBase([seule("1'000")])).toBeNull();
		// Une ligne ordinaire n'a pas de valeur déclarée : jamais nommée.
		expect(firstVatOnlyWithoutDeclaredBase([line('1', '10')])).toBeNull();
	});
});

describe('Story 85-7b — `VAT_RATE_NOT_VALID_AT_DATE` : comparaison par valeur décimale (AC-14)', () => {
	it('`8.1` figure dans `["8.10"]` ; une égalité de chaînes ne le verrait pas (mutation)', () => {
		expect(ratesMatch('8.1', ['8.10'])).toBe(true);
		expect(ratesMatch('8.1', ['2.60'])).toBe(false);
		expect(ratesMatch('abc', ['8.10'])).toBe(false);
	});
	it('formulaire : seules les lignes SANS code dont le taux figure sont marquées (rangs 0-based)', () => {
		const lignes = [
			{ ...line('1', '10'), vatRate: '8.1' },
			{ ...line('1', '10'), vatRate: '8.1', vatCodeId: IPI.id },
			{ ...line('1', '10'), vatRate: '2.60' },
		];
		expect(linesWithRatesNotValidAtDate(lignes, ['8.10'], { codedToo: false })).toEqual([0]);
		// Fiche (validation) : la ligne porte un code, la règle « sans code » ne vaut pas.
		expect(linesWithRatesNotValidAtDate(lignes, ['8.10'], { codedToo: true })).toEqual([0, 1]);
	});
});

describe('Story 85-7b — le total vivant par le miroir (AC-10)', () => {
	it('HT : Σ net + TVA attendue ; TTC : le brut saisi', () => {
		const l = { ...line('1', '100'), vatRate: '8.10' };
		expect(sumGross([l], JEU_ACHAT, false).toFixed(2)).toBe('108.10');
		expect(sumGross([{ ...l, unitPrice: '108.10' }], JEU_ACHAT, true).toFixed(2)).toBe('108.10');
		// Acquisition : la dette envers le fournisseur est le montant facturé.
		expect(sumGross([{ ...l, vatCodeId: APSETRM.id }], JEU_ACHAT, false).toFixed(2)).toBe('100.00');
	});
});

describe('Story 36-18a — le montant attendu, contrat de paymentFields (D7, V1-4, mutation M18)', () => {
	const expected = (v: string) =>
		paymentFields({ iban: '', reference: '', expectedAmount: v }).expectedPaymentAmount;
	it('saisie claire → la charge', () => {
		expect(expected("1'250")).toBe('1250');
		expect(expected('1,25')).toBe('1.25');
		expect(expected('  1250  ')).toBe('1250');
		expect(expected('1.2340')).toBe('1.2340');
	});
	it('vide → null', () => {
		expect(expected('')).toBeNull();
	});
	it('ambiguë ou illisible → null, jamais la saisie brute', () => {
		expect(expected('1.250')).toBeNull();
		expect(expected("12'34")).toBeNull();
	});
});

describe('describeSubmitError — SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES', () => {
	it('désigne la ligne et dit le texte du refus serveur (même clé qu’errors.rs)', () => {
		const e = describeSubmitError({
			code: 'SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES',
			status: 400,
			message: 'serveur',
			details: { line: 2, lineTotal: '4.9995' },
		});
		expect(e.field).toBe('line');
		expect(e.line).toBe(2);
		expect(e.message).toBe(
			'La ligne 2 donne un montant de 4.9995, qui n’est pas au centime. Saisissez la ligne au montant facturé par le fournisseur, au centime.',
		);
	});
});

// ---------------------------------------------------------------------------
// Story 48-12b (#975, #985) — la machine à états du formulaire (table A, relevé C)
// ---------------------------------------------------------------------------

describe('canWriteEntry, canSubmitFrom, canConfirmFrom — les neuf états (relevé C, gardes)', () => {
	it.each(SUPPLIER_FORM_STATES.map((s) => [s]))('%s', (s) => {
		const saisie = s === 'E1' || s === 'E4' || s === 'E7';
		// Mutation « canWriteEntry vraie en E5 » : rougit sur E5.
		expect(canWriteEntry(s)).toBe(saisie);
		expect(canSubmitFrom(s)).toBe(saisie);
		// Mutation « confirmation sans garde d'état » : la confirmation hors E5 refusée.
		expect(canConfirmFrom(s)).toBe(s === 'E5');
	});
	it('les neuf états sont comptés', () => {
		expect(SUPPLIER_FORM_STATES).toHaveLength(9);
	});
});

const dup = (code: string, details?: Record<string, unknown>) => ({
	code,
	status: 409,
	message: 'Message du serveur.',
	...(details !== undefined ? { details } : {}),
});
const lisibles = { supplierInvoiceId: 12, internalNumber: null, status: 'draft' };

describe('readDuplicateRefusal et stateAfterRejection — le contrat de la 48-12a', () => {
	const inconnu = (e: unknown) => isSettlementOutcomeUnknown(e);

	it('confirmable: false → E4 ; confirmable: true → E5 — décidé sur confirmable, jamais sur le code', () => {
		expect(stateAfterRejection(dup('SUPPLIER_INVOICE_DUPLICATE', { ...lisibles, confirmable: false }), inconnu)).toBe('E4');
		expect(stateAfterRejection(dup('SUPPLIER_INVOICE_DUPLICATE', { ...lisibles, confirmable: true }), inconnu)).toBe('E5');
		expect(
			stateAfterRejection(dup('SUPPLIER_INVOICE_PROBABLE_DUPLICATE', { ...lisibles, confirmable: false }), inconnu),
		).toBe('E4');
		expect(
			stateAfterRejection(dup('SUPPLIER_INVOICE_PROBABLE_DUPLICATE', { ...lisibles, confirmable: true }), inconnu),
		).toBe('E5');
	});

	it('un des deux codes sans details lisibles → E7 (message du serveur)', () => {
		for (const details of [undefined, {}, { supplierInvoiceId: '12', confirmable: true }, { supplierInvoiceId: 12 }]) {
			const err = dup('SUPPLIER_INVOICE_DUPLICATE', details);
			expect(readDuplicateRefusal(err)).toBeNull();
			expect(stateAfterRejection(err, inconnu)).toBe('E7');
			expect(describeSubmitError(err).message).toBe('Message du serveur.');
		}
	});

	it('issue inconnue → E6 : TIMEOUT, NETWORK_ERROR, 502, 503, 504, erreur hors ApiError', () => {
		for (const err of [
			{ code: 'TIMEOUT', status: 0, message: '' },
			{ code: 'NETWORK_ERROR', status: 0, message: '' },
			{ code: 'X', status: 502, message: '' },
			{ code: 'SERVICE_UNAVAILABLE', status: 503, message: '' },
			{ code: 'X', status: 504, message: '' },
			new TypeError('Failed to fetch'),
		]) {
			expect(stateAfterRejection(err, inconnu)).toBe('E6');
		}
	});

	it('tout autre refus → E7', () => {
		for (const code of ['VALIDATION_ERROR', 'INVALID_PAYMENT_DETAILS', 'AMOUNT_MISMATCH', 'OPTIMISTIC_LOCK_CONFLICT']) {
			expect(stateAfterRejection({ code, status: 400, message: '' }, inconnu)).toBe('E7');
		}
	});

	it('la facture citée : numéro interne, sinon « brouillon n° »', () => {
		expect(citedInvoiceLabel('FF-2026-001', 12)).toBe('FF-2026-001');
		expect(citedInvoiceLabel(null, 12)).toBe('brouillon n° 12');
		expect(readDuplicateRefusal(dup('SUPPLIER_INVOICE_DUPLICATE', { ...lisibles, internalNumber: 'FF-2026-001', confirmable: false }))).toEqual({
			code: 'SUPPLIER_INVOICE_DUPLICATE',
			supplierInvoiceId: 12,
			internalNumber: 'FF-2026-001',
			status: 'draft',
			confirmable: false,
		});
	});

	it('les textes des avis sont ceux du serveur (clés error-supplier-invoice-*), jamais err.message', () => {
		expect(duplicateRefusalText('SUPPLIER_INVOICE_DUPLICATE', 'entry')).toBe(
			'Une facture de ce fournisseur porte déjà ce numéro pour la même année. Si c’est la même facture, ne l’enregistrez pas une seconde fois. Si le fournisseur a recommencé sa numérotation en cours d’année, ajoutez un caractère au numéro, par exemple « 15-b ».',
		);
		expect(duplicateRefusalText('SUPPLIER_INVOICE_PROBABLE_DUPLICATE', 'entry')).toBe(
			'Une facture de ce fournisseur porte déjà la même date et le même montant. Si c’est la même facture, ne l’enregistrez pas une seconde fois ; sinon, confirmez que ce n’est pas un doublon.',
		);
		for (const code of SUPPLIER_DUPLICATE_CODES) {
			const t = duplicateRefusalText(code, 'unvalidate');
			expect(t).toBe(
				'Une facture équivalente non annulée existe. Repasser celle-ci en brouillon en ferait un doublon : ne le faites que pour la retirer ou la corriger ensuite.',
			);
			expect(t).not.toContain('15-b');
		}
	});
});

// ---------------------------------------------------------------------------
// Story 73-1c (#986, D3, D8) — la comparaison de la saisie envoyée et de la facture
// relue : la liste des CHAMPS qui diffèrent (jamais une valeur), source unique de
// `sameSupplierInvoiceInput`.
// ---------------------------------------------------------------------------

type Stored = Parameters<typeof supplierInvoiceDifferences>[0];

function stored(over: Partial<Stored> = {}): Stored {
	return {
		contactId: 1,
		supplierInvoiceNumber: 'FF-9',
		invoiceDate: '2026-05-10',
		dueDate: null,
		creditorIban: 'CH9300762011623852957',
		creditorQrIban: null,
		paymentReference: null,
		expectedPaymentAmount: null,
		projectId: null,
		pricesIncludeVat: false,
		lines: [
			{
				position: 0,
				description: 'Fourniture',
				quantity: '1.0000',
				unitPrice: '100.0000',
				vatRate: '0.00',
				lineTotal: '100.00',
				expenseAccountId: 40,
			},
		],
		...over,
	};
}

function sent(over: Partial<CreateSupplierInvoiceRequest> = {}): CreateSupplierInvoiceRequest {
	return {
		contactId: 1,
		supplierInvoiceNumber: 'FF-9',
		invoiceDate: '2026-05-10',
		dueDate: null,
		projectId: null,
		pricesIncludeVat: false,
		lines: [
			{ description: 'Fourniture', quantity: '1', unitPrice: '100', vatRate: '0', expenseAccountId: 40, vatCodeId: null },
		],
		creditorIban: 'CH9300762011623852957',
		creditorQrIban: null,
		paymentReference: null,
		expectedPaymentAmount: null,
		...over,
	};
}

const OPEN = { qrLocked: false };
const diff = (s: Stored, e: CreateSupplierInvoiceRequest, o = OPEN) =>
	supplierInvoiceDifferences(s, e, o);

describe('supplierInvoiceDifferences — les champs qui diffèrent (D3, D8)', () => {
	it('même saisie sous la forme du serveur : liste vide (M5 : `===` littéral)', () => {
		expect(diff(stored(), sent())).toEqual([]);
		expect(sameSupplierInvoiceInput(stored(), sent(), OPEN)).toBe(true);
	});

	it('`100.0000` ≡ `100`, `1.0000` ≡ `1`, `0.00` ≡ `0`, `8.10` ≡ `8.1`', () => {
		const s = stored({
			lines: [
				{
					position: 0,
					description: 'x',
					quantity: '2.5000',
					unitPrice: '100.0000',
					vatRate: '8.10',
					lineTotal: '270.00',
					expenseAccountId: 40,
				},
			],
		});
		const e = sent({
			lines: [{ description: 'x', quantity: '2.5', unitPrice: '100', vatRate: '8.1', expenseAccountId: 40, vatCodeId: null }],
		});
		expect(diff(s, e)).toEqual([]);
	});

	it('` x ` ≡ `x` et `""` ≡ `null` (numéro, échéance, référence)', () => {
		expect(
			diff(
				stored({ supplierInvoiceNumber: null, paymentReference: null, dueDate: null }),
				sent({ supplierInvoiceNumber: '', paymentReference: '', dueDate: '' }),
			),
		).toEqual([]);
		expect(
			diff(
				stored({ lines: [{ ...stored().lines[0], description: 'x' }] }),
				sent({ lines: [{ ...sent().lines[0], description: ' x ' }] }),
			),
		).toEqual([]);
	});

	const QR = { creditorIban: null, creditorQrIban: 'CH4431999123000889012' };

	it('IBAN `ch93 0076…` ≡ `CH930076…` ; référence QRR sans espaces', () => {
		expect(diff(stored(), sent({ creditorIban: 'ch93 0076 2011 6238 5295 7' }))).toEqual([]);
		expect(
			diff(
				stored({ ...QR, paymentReference: '210000000003139471430009017' }),
				sent({ ...QR, paymentReference: '21 00000 00003 13947 14300 09017' }),
			),
		).toEqual([]);
	});

	it('une référence QRR qui contient U+200B ou U+0085 vaut la même sans : « déjà enregistrée » (R1-M2)', () => {
		// Mutation « /\s+/g à la place du jeu de blancs partagé » : U+200B reste, `reference` apparaît.
		const collee = '21' + String.fromCodePoint(0x200b) + '0000' + String.fromCodePoint(0x85) + '0003';
		expect(
			diff(
				stored({ ...QR, paymentReference: '2100000003' }),
				sent({ ...QR, paymentReference: collee }),
			),
		).toEqual([]);
		expect(
			sameSupplierInvoiceInput(
				stored({ ...QR, paymentReference: '2100000003' }),
				sent({ ...QR, paymentReference: collee }),
				{ qrLocked: false },
			),
		).toBe(true);
	});

	it('une référence libre : les blancs intérieurs comptent, ceux des extrémités non (P2-M1)', () => {
		// Mutation « retrait total des blancs pour la référence libre » : `reference` disparaît.
		expect(
			diff(stored({ paymentReference: 'RF185390' }), sent({ paymentReference: 'RF18 5390' })),
		).toEqual(['reference']);
		const bords = String.fromCodePoint(0x200b) + ' RF185390 ' + String.fromCodePoint(0x85);
		expect(
			diff(stored({ paymentReference: 'RF185390' }), sent({ paymentReference: bords })),
		).toEqual([]);
	});

	it('le QR-IBAN et l’IBAN forment un seul champ de l’écran', () => {
		expect(
			diff(
				stored({ creditorIban: null, creditorQrIban: 'CH4431999123000889012' }),
				sent({ creditorIban: null, creditorQrIban: 'CH4431999123000889012' }),
			),
		).toEqual([]);
		expect(diff(stored(), sent({ creditorIban: null, creditorQrIban: 'CH4431999123000889012' }))).toEqual([
			'iban',
		]);
	});

	it('le montant attendu se compare en décimal, arrondi comme le rangement (4 décimales)', () => {
		expect(
			diff(stored({ expectedPaymentAmount: '199.9500' }), sent({ expectedPaymentAmount: '199.95' })),
		).toEqual([]);
		expect(
			diff(stored({ expectedPaymentAmount: '199.9500' }), sent({ expectedPaymentAmount: '199.96' })),
		).toEqual(['expectedAmount']);
		// Le serveur arrondit à quatre décimales (DECIMAL(19,4)) : 1.23455 est rangé 1.2346.
		expect(
			diff(stored({ expectedPaymentAmount: '1.2346' }), sent({ expectedPaymentAmount: '1.23455' })),
		).toEqual([]);
		expect(diff(stored({ expectedPaymentAmount: '5.0000' }), sent())).toEqual(['expectedAmount']);
	});

	it('chaque champ d’en-tête nommé, dans l’ordre du formulaire, sans valeur', () => {
		const all = diff(
			stored(),
			sent({
				contactId: 2,
				supplierInvoiceNumber: 'AUTRE',
				invoiceDate: '2026-06-01',
				dueDate: '2026-07-01',
				projectId: 3,
				creditorIban: 'CH5604835012345678009',
				paymentReference: 'RF18 5390 0754 7034',
				expectedPaymentAmount: '12',
			}),
		);
		expect(all).toEqual([
			'supplier',
			'number',
			'date',
			'due',
			'project',
			'iban',
			'reference',
			'expectedAmount',
		]);
		for (const f of all) expect(typeof f).toBe('string');
	});

	it('les lignes : une ligne de plus, réordonnées ou modifiées donne « lines » (M21)', () => {
		const l2 = { description: 'B', quantity: '1', unitPrice: '5', vatRate: '0', expenseAccountId: 40, vatCodeId: null };
		// ligne en plus
		expect(diff(stored(), sent({ lines: [...sent().lines, l2] }))).toEqual(['lines']);
		// prix d'une ligne seulement
		expect(
			diff(stored(), sent({ lines: [{ ...sent().lines[0], unitPrice: '99' }] })),
		).toEqual(['lines']);
		// réordonnées : l'ordre compte
		const s2 = stored({
			lines: [
				stored().lines[0],
				{ position: 1, description: 'B', quantity: '1.0000', unitPrice: '5.0000', vatRate: '0.00', lineTotal: '5.00', expenseAccountId: 40 },
			],
		});
		expect(diff(s2, sent({ lines: [sent().lines[0], l2] }))).toEqual([]);
		expect(diff(s2, sent({ lines: [l2, sent().lines[0]] }))).toEqual(['lines']);
		// compte de charge, taux, quantité, description
		for (const patch of [
			{ expenseAccountId: 41 },
			{ vatRate: '8.1' },
			{ quantity: '2' },
			{ description: 'Autre' },
			// Story 85-7b : le code, la TVA facturée et la valeur déclarée comptent aussi.
			{ vatCodeId: 5 },
			{ vatAmount: '0' },
			{ declaredBaseAmount: '1000' },
		]) {
			expect(diff(stored(), sent({ lines: [{ ...sent().lines[0], ...patch }] }))).toEqual(['lines']);
		}
	});

	// Story 85-7b (AC-1) — la convention de la pièce fait partie de la saisie.
	it('la convention HT / TTC différente donne « pricesIncludeVat »', () => {
		expect(diff(stored({ pricesIncludeVat: false }), sent({ pricesIncludeVat: true }))).toEqual(['pricesIncludeVat']);
		expect(diff(stored({ pricesIncludeVat: true }), sent({ pricesIncludeVat: true }))).toEqual([]);
	});

	it('les lignes enregistrées se trient par `position` avant comparaison (D3 (e))', () => {
		const a = { position: 1, description: 'B', quantity: '1', unitPrice: '5', vatRate: '0', lineTotal: '5', expenseAccountId: 40 };
		const b = { position: 0, description: 'A', quantity: '1', unitPrice: '3', vatRate: '0', lineTotal: '3', expenseAccountId: 40 };
		const e = sent({
			lines: [
				{ description: 'A', quantity: '1', unitPrice: '3', vatRate: '0', expenseAccountId: 40, vatCodeId: null },
				{ description: 'B', quantity: '1', unitPrice: '5', vatRate: '0', expenseAccountId: 40, vatCodeId: null },
			],
		});
		expect(diff(stored({ lines: [a, b] }), e)).toEqual([]);
	});

	it('facture née d’un QR : corps sans coordonnées ≡ facture relue qui les porte ; sans `qrLocked`, ≠ (M11)', () => {
		const s = stored({
			creditorIban: null,
			creditorQrIban: 'CH4431999123000889012',
			paymentReference: '210000000003139471430009017',
			expectedPaymentAmount: '100.0000',
		});
		const corps: CreateSupplierInvoiceRequest = {
			contactId: 1,
			supplierInvoiceNumber: 'FF-9',
			invoiceDate: '2026-05-10',
			dueDate: null,
			projectId: null,
			pricesIncludeVat: false,
			lines: sent().lines,
		};
		expect(diff(s, corps, { qrLocked: true })).toEqual([]);
		expect(sameSupplierInvoiceInput(s, corps, { qrLocked: true })).toBe(true);
		expect(diff(s, corps, { qrLocked: false })).toEqual(['iban', 'reference', 'expectedAmount']);
		expect(sameSupplierInvoiceInput(s, corps, { qrLocked: false })).toBe(false);
	});

	it('`totalAmount`, `lineTotal`, `version`, `status` différents sont ignorés', () => {
		const s = {
			...stored({ lines: [{ ...stored().lines[0], lineTotal: '999.99' }] }),
			totalAmount: '999.99',
			version: 12,
			status: 'draft',
			internalNumber: 'FF-1',
		} as Stored;
		expect(diff(s, sent())).toEqual([]);
	});

	it('une valeur illisible ne rend jamais « identique »', () => {
		expect(diff(stored(), sent({ lines: [{ ...sent().lines[0], unitPrice: 'abc' }] }))).toEqual(['lines']);
	});
});
