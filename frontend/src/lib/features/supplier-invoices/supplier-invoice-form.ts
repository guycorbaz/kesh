/**
 * Calculs et traductions du formulaire de facture fournisseur — Story 30-2b (#685,
 * AC10 à AC12-bis, AC16).
 *
 * Extraits du formulaire de complétion en ligne de la page d'import (12-5d) et du
 * formulaire en ligne de la liste (12-2), qui disparaissent au profit de
 * `SupplierInvoiceForm.svelte` : une définition au lieu de deux (DRY).
 */

import Big from 'big.js';
import { lineVatAmount, vatFromGross } from '$lib/features/journal-entries/vat-amount';
import {
	amountEntryPayload,
	amountEntryProblem,
	isValidAmount,
	parseAmount,
	readJournalAmount,
} from '$lib/features/journal-entries/balance';
import { codeSansImpotPrealable, type ProvenanceDuCode } from '$lib/features/vat-codes/vat-code-select';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import { totauxAchat, type FormeAchat, type LigneMiroir } from './purchase-totals';
import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
import { formatSwissDate } from '$lib/features/reports/reports.api';
import { isApiError } from '$lib/shared/utils/api-error';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import {
	normalizeIban,
	qrIbanHasValidQrIid,
	stripPaymentBlanks,
	trimPaymentBlanks,
} from '$lib/shared/utils/iban';
import type {
	CreateSupplierInvoiceLineRequest,
	CreateSupplierInvoiceRequest,
	SupplierInvoiceLineResponse,
	SupplierInvoiceResponse,
} from './supplier-invoices.types';

// ---------------------------------------------------------------------------
// Story 85-7b (AC-9, AC-15) — la ligne d'écran, distincte de la requête
// ---------------------------------------------------------------------------

/** La forme d'une ligne tenue par l'écran (C-7b-10) ; l'acquisition se lit au genre du code. */
export type SupplierLineKind = 'ordinary' | 'vat_only';

/**
 * Story 85-7b (AC-15) — **la saisie d'une ligne**, telle que l'écran la tient : les champs de la
 * requête en chaîne tels que saisis, plus l'état d'écran qui ne part **jamais** (`_uid`, `_kind`,
 * provenance et proposition). `linesForServer` est le seul pont vers la requête.
 */
export interface SupplierFormLine {
	/** Identifiant d'écran stable (AC-4) : les propositions se rangent par lui, jamais par rang. */
	_uid: number;
	/** La forme (AC-9) : une ligne ajoutée par *Ajouter une ligne de TVA d'importation* est `vat_only`. */
	_kind: SupplierLineKind;
	/** D'où vient le code : proposé (placé), choisi, relu d'un brouillon ; absent sans code. */
	_codeSource?: 'proposed' | 'chosen' | 'read';
	/** La provenance d'un code proposé (`account`, `equivalence`), `null` sinon. */
	_provenance: ProvenanceDuCode;
	/** Une proposition non posée (taux de la ligne différent), montrée avec « Appliquer ». */
	_proposalNotApplied: { vatCodeId: number; rate: string } | null;
	/** L'acquisition de la famille du code proposé (`acquisitionEnTete`), jamais posée. */
	_acquisitionCodeId: number | null;
	/**
	 * Revue P1 M3 (Q-7b-3) — le taux a-t-il été choisi par l'utilisateur ? Une ligne neuve porte le
	 * taux 0 par défaut, qui n'est pas une décision : tant qu'il n'est pas touché, la proposition se
	 * place avec le taux de son code ; une ligne relue d'un brouillon compte comme touchée.
	 */
	_rateTouched: boolean;
	description: string;
	quantity: string;
	unitPrice: string;
	vatRate: string;
	expenseAccountId: number;
	/** Le code affiché (proposé et placé, ou choisi) ; `null` : colonne vide. */
	vatCodeId: number | null;
	/** La TVA facturée telle que saisie : vide ne part pas, « 0 » part (AC-6). */
	vatAmountInput: string;
	/** La valeur déclarée d'une ligne de TVA seule, telle que saisie (AC-9). */
	declaredBaseInput: string;
}

let prochainUid = 1;
/** Un identifiant d'écran neuf (jamais réemployé dans la page). */
export function newLineUid(): number {
	return prochainUid++;
}

/** Une ligne vide de la forme `kind`, telle que le formulaire l'ajoute. */
export function emptyFormLine(kind: SupplierLineKind): SupplierFormLine {
	return {
		_uid: newLineUid(),
		_kind: kind,
		_provenance: null,
		_proposalNotApplied: null,
		_acquisitionCodeId: null,
		_rateTouched: false,
		description: '',
		quantity: '1',
		unitPrice: '',
		vatRate: '0',
		expenseAccountId: 0,
		vatCodeId: null,
		vatAmountInput: '',
		declaredBaseInput: '',
	};
}

/** Une ligne ordinaire vide, telle que le formulaire l'ajoute. */
export function emptyLine(): SupplierFormLine {
	return emptyFormLine('ordinary');
}

/**
 * La forme d'une ligne (85-7a AC-2) : TVA seule par son état d'écran ; acquisition par le genre de
 * son code (lu dans `codes`) ; ordinaire sinon.
 */
export function formeDeLigne(l: Pick<SupplierFormLine, '_kind' | 'vatCodeId'>, codes: readonly VatCodeResponse[]): FormeAchat {
	if (l._kind === 'vat_only') return 'vat_only';
	if (l.vatCodeId !== null && codes.find((c) => c.id === l.vatCodeId)?.kind === 'acquisition') return 'acquisition';
	return 'ordinary';
}

/**
 * Story 85-7b (registre C-0-17) — le code **sans impôt préalable** se reconnaît par le seul prédicat
 * d'écran, `codeSansImpotPrealable` (`features/vat-codes/vat-code-select.ts`, revue P1 L2), réexporté
 * ici pour le formulaire : l'écran ne le propose pas sur une ligne qui porte une TVA saisie, et
 * n'offre pas le champ *TVA facturée* sous ce code (C-7b-14).
 */
export { codeSansImpotPrealable };

/**
 * Une ligne ordinaire qui offre le champ *TVA facturée* (AC-6) : ni acquisition, ni TVA seule, ni
 * code sans impôt préalable.
 */
export function porteUneTvaFacturee(l: Pick<SupplierFormLine, '_kind' | 'vatCodeId'>, codes: readonly VatCodeResponse[]): boolean {
	if (formeDeLigne(l, codes) !== 'ordinary') return false;
	return !codeSansImpotPrealable(l.vatCodeId === null ? undefined : codes.find((c) => c.id === l.vatCodeId));
}

/**
 * Story 85-7b (AC-10) — une ligne d'écran traduite vers le miroir (`purchase-totals.ts`) : le
 * montant de ligne (quantité × prix lus par {@link quantityOf} et {@link unitPriceOf}), le taux
 * par forme (0 pour une acquisition et une TVA seule), la TVA facturée **saisie** (ordinaire
 * seulement : vide = attendue, « 0 » = nulle), le taux et la part déductible du code. `null` tant
 * que la saisie ne se lit pas (prix vide, ambigu ou illisible ; TVA saisie illisible).
 */
export function ligneDuMiroir(l: SupplierFormLine, codes: readonly VatCodeResponse[]): LigneMiroir | null {
	const forme = formeDeLigne(l, codes);
	let lineTotal: string;
	try {
		const price = unitPriceOf(l);
		if (price === null) return null;
		lineTotal = (forme === 'vat_only' ? new Big(price) : quantityOf(l).times(new Big(price))).toFixed();
	} catch {
		return null;
	}
	const code = l.vatCodeId === null ? undefined : codes.find((c) => c.id === l.vatCodeId);
	let vatAmount: string | null = null;
	if (porteUneTvaFacturee(l, codes) && l.vatAmountInput.trim() !== '') {
		vatAmount = amountEntryPayload(l.vatAmountInput.trim());
		if (vatAmount === null) return null;
	}
	let vatRate = '0';
	if (forme === 'ordinary') {
		try {
			vatRate = new Big(l.vatRate || '0').toFixed();
		} catch {
			vatRate = '0';
		}
	}
	return {
		form: forme,
		lineTotal,
		vatRate,
		vatAmount,
		codeRate: code?.atDate?.rate ?? null,
		deductiblePct: code ? code.deductiblePct : null,
	};
}

/**
 * Story 85-7b (AC-6) — la TVA **attendue** d'une ligne ordinaire, par le miroir : `lineVatAmount`
 * du net en HT, `vatFromGross` du brut en TTC ; `null` pour une autre forme ou une saisie illisible.
 */
export function expectedVat(l: SupplierFormLine, codes: readonly VatCodeResponse[], pricesIncludeVat: boolean): string | null {
	const m = ligneDuMiroir({ ...l, vatAmountInput: '' }, codes);
	if (m === null || m.form !== 'ordinary') return null;
	return pricesIncludeVat ? vatFromGross(m.lineTotal, m.vatRate) : lineVatAmount(m.lineTotal, m.vatRate);
}

/**
 * Story 85-7b (AC-6) — le refus d'une TVA facturée saisie (ligne ordinaire seulement) : ambiguë
 * ou illisible (lue comme le prix, `amountEntryProblem`), ou, en TTC, égale ou supérieure au brut
 * de la ligne (le serveur refuserait `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`). Bloquant.
 */
export function vatAmountProblem(
	l: SupplierFormLine,
	codes: readonly VatCodeResponse[],
	pricesIncludeVat: boolean,
): 'ambiguous' | 'unreadable' | 'not_below_gross' | null {
	if (!porteUneTvaFacturee(l, codes)) return null;
	const brut = l.vatAmountInput.trim();
	if (brut === '') return null;
	const problem = amountEntryProblem(brut);
	if (problem !== null) return problem;
	if (!pricesIncludeVat) return null;
	const m = ligneDuMiroir({ ...l, vatAmountInput: '' }, codes);
	const saisie = amountEntryPayload(brut);
	if (m === null || saisie === null) return null;
	return new Big(saisie).gte(new Big(m.lineTotal)) ? 'not_below_gross' : null;
}

/**
 * Story 85-7b (AC-6) — l'écart d'une TVA facturée saisie à l'attendue, **signalé, jamais
 * bloquant** : plus d'un centime (miroir de `tolerance_tva(1)`), le « 0 » saisi sur un taux non nul
 * compris. Un champ vide n'a jamais d'écart (l'attendue est retenue).
 */
export function vatAmountDeviation(
	l: SupplierFormLine,
	codes: readonly VatCodeResponse[],
	pricesIncludeVat: boolean,
): { found: string; expected: string } | null {
	if (vatAmountProblem(l, codes, pricesIncludeVat) !== null) return null;
	const brut = l.vatAmountInput.trim();
	if (brut === '' || !porteUneTvaFacturee(l, codes)) return null;
	const saisie = amountEntryPayload(brut);
	const attendue = expectedVat(l, codes, pricesIncludeVat);
	if (saisie === null || attendue === null) return null;
	const found = new Big(saisie);
	return found.minus(new Big(attendue)).abs().gt(new Big('0.01')) ? { found: found.toFixed(2), expected: attendue } : null;
}

/** Story 85-7b (AC-9) — la valeur déclarée d'une ligne de TVA seule est-elle absente, illisible ou ≤ 0 ? */
export function declaredBaseProblem(l: Pick<SupplierFormLine, 'declaredBaseInput'>): boolean {
	const v = amountEntryPayload(l.declaredBaseInput.trim());
	if (v === null) return true;
	try {
		return !new Big(v).gt(0);
	} catch {
		return true;
	}
}

/**
 * Story 85-7b (AC-9) — **le garde de l'écran** (le serveur n'en a pas, C-7a-3) : la première ligne
 * de TVA seule (rang 0-based) sans valeur déclarée lisible et > 0, ou `null`. Sans lui, la ligne
 * partirait ordinaire (la TVA passée en charge, rien de déduit).
 */
export function firstVatOnlyWithoutDeclaredBase(lines: readonly SupplierFormLine[]): number | null {
	const i = lines.findIndex((l) => l._kind === 'vat_only' && declaredBaseProblem(l));
	return i === -1 ? null : i;
}

/**
 * Story 85-7b (AC-14) — un taux figure-t-il dans `details.rates` d'un `VAT_RATE_NOT_VALID_AT_DATE` ?
 * **Par valeur décimale** : le serveur écrit `8.10` (`taux_affiche`), la ligne porte `8.1`.
 */
export function ratesMatch(rate: string, rates: readonly string[]): boolean {
	try {
		const r = new Big(rate);
		return rates.some((x) => {
			try {
				return new Big(x).eq(r);
			} catch {
				return false;
			}
		});
	} catch {
		return false;
	}
}

/**
 * Story 85-7b (AC-14) — les rangs (0-based) des lignes dont le taux figure dans `rates` : au
 * formulaire, les lignes **sans code** seulement (`codedToo: false`) ; à la fiche (validation), toutes.
 */
export function linesWithRatesNotValidAtDate(
	lines: readonly Pick<SupplierFormLine, 'vatRate' | 'vatCodeId'>[],
	rates: readonly string[],
	opts: { codedToo: boolean },
): number[] {
	const out: number[] = [];
	lines.forEach((l, i) => {
		if ((opts.codedToo || l.vatCodeId === null) && ratesMatch(l.vatRate, rates)) out.push(i);
	});
	return out;
}

/**
 * Story v017-4b (#849, AC-23) — ce que la page d'édition passe au formulaire : la facture
 * relue, dont il ne lit que la saisie (en-tête, coordonnées, projet, lignes).
 */
export type SupplierInvoiceFormInitial = Pick<
	SupplierInvoiceResponse,
	| 'contactId'
	| 'supplierInvoiceNumber'
	| 'internalNumber'
	| 'invoiceDate'
	| 'dueDate'
	| 'creditorIban'
	| 'creditorQrIban'
	| 'paymentReference'
	| 'expectedPaymentAmount'
	| 'projectId'
	| 'lines'
	// Story 85-7b (AC-1) : la convention du brouillon relu, jamais recopiée de l'année.
	| 'pricesIncludeVat'
>;

/**
 * Story v017-4b (#830, AC-24 (c)) — un montant saisi, **lu une fois** par
 * `parseAmount` (virgule ou point), rendu avec un point décimal et le nombre de
 * décimales saisi (« 12,50 » → `"12.50"`). L'appelant ne l'appelle que sur une saisie
 * validée (`AMOUNT_RE`) : `parseAmount` lève sur une saisie illisible.
 */
export function decimalForServer(raw: string): string {
	const s = raw.trim();
	const decimals = /[.,](\d+)$/.exec(s)?.[1].length ?? 0;
	return parseAmount(s).toFixed(decimals);
}

/**
 * La quantité d'une ligne : vide, elle vaut 1 — au total vivant comme à l'envoi. Story 85-7b
 * (AC-10) : exportée et typée sur le seul champ lu, la lecture unique du miroir et de l'envoi.
 */
export function quantityOf(l: Pick<SupplierFormLine, 'quantity'>): Big {
	return l.quantity.trim() === '' ? new Big(1) : parseAmount(l.quantity.trim());
}

/**
 * Story 36-18a (#1159, D6) — le prix d'une ligne tel qu'il partira : la charge de la
 * lecture du journal sur la saisie rognée (« 1'250 » → `1250`), `null` pour un prix
 * vide, ambigu (« 1.250 ») ou illisible. Story 85-7b (AC-10) : exportée, typée sur le seul champ.
 */
export function unitPriceOf(l: Pick<SupplierFormLine, 'unitPrice'>): string | null {
	return amountEntryPayload(l.unitPrice.trim());
}

/**
 * Story 85-7b (AC-10) — le **brut** des lignes, par le miroir de `purchase_invoice_totals`
 * (`purchase-totals.ts`) : trois formes de ligne, la convention de la pièce, la TVA facturée saisie
 * (vide = attendue, « 0 » = nulle). Une ligne qui ne se lit pas (prix vide, ambigu ou illisible)
 * n'est pas totalisée. Remplace l'ancien Σ TTC (`line_total + line_vat_amount`), juste en HT seul.
 */
export function sumGross(lines: readonly SupplierFormLine[], codes: readonly VatCodeResponse[] = [], pricesIncludeVat = false): Big {
	return new Big(totauxAchat(pricesIncludeVat, lines.map((l) => ligneDuMiroir(l, codes))).gross);
}

/**
 * Indicateur visuel : le brut des lignes diffère-t-il du montant du QR (pleine précision) ?
 * Le serveur reste juge (`AMOUNT_MISMATCH`) : cet indicateur ne bloque rien.
 */
export function amountMismatch(
	lines: readonly SupplierFormLine[],
	target: string | null,
	codes: readonly VatCodeResponse[] = [],
	pricesIncludeVat = false,
): boolean {
	if (!target) return false;
	try {
		return !sumGross(lines, codes, pricesIncludeVat).eq(new Big(target));
	} catch {
		return false;
	}
}

/**
 * Le montant d'une ligne qui **n'est pas au centime**, ou `null` — Story v017-3b
 * (#687, AC-12) : le miroir de `kesh_core::accounting::purchase_line_total`, qui
 * reste juge (`SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES`).
 *
 * `quantité × prix` en `big.js` (jamais `parseFloat`) ; la quantité vide se lit `1`,
 * comme l'envoi ; la virgule décimale, qu'`AMOUNT_RE` admet, se lit comme un point —
 * par `parseAmount`, la même lecture que l'envoi (Story v017-4b, #830).
 * Une saisie vide, ambiguë ou illisible ne refuse rien (Story 36-18a : le prix lu par
 * {@link unitPriceOf} ; la quantité en `try/catch`, comme {@link amountMismatch}) :
 * c'est {@link linesInvalid} qui la juge. Le montant rendu l'est par `toFixed()`,
 * jamais en notation exponentielle.
 */
export function lineNotInCentimes(line: Pick<SupplierFormLine, 'quantity' | 'unitPrice'>): string | null {
	const price = unitPriceOf(line);
	if (price === null) return null;
	try {
		const total = quantityOf(line).times(new Big(price));
		return total.round(2, Big.roundDown).eq(total) ? null : total.toFixed();
	} catch {
		return null;
	}
}

/** La première ligne qui n'est pas au centime (rang 0-based) et son montant, ou `null`. */
export function firstLineNotInCentimes(
	lines: readonly SupplierFormLine[],
): { index: number; lineTotal: string } | null {
	for (const [index, line] of lines.entries()) {
		// Story 85-7b : une ligne de TVA seule part à la quantité 1, son montant est la TVA saisie.
		const lineTotal = lineNotInCentimes(line._kind === 'vat_only' ? { ...line, quantity: '1' } : line);
		if (lineTotal !== null) return { index, lineTotal };
	}
	return null;
}

/**
 * Lignes **structurellement** invalides (description, compte, quantité, prix).
 *
 * Story v017-4b (#830, AC-24 (c), C-v017-4-36) — le prix est **obligatoire** : un prix
 * vide n'est jamais lu `0`, et le formulaire le refuse avant le serveur. La quantité vide
 * reste admise (elle vaut 1). Story 36-18a (#1159, D6) : le prix se lit comme le montant
 * d'une écriture ({@link unitPriceOf}) — « 1.250 » (ambigu) et « 12'34 » (illisible)
 * rendent la ligne invalide ; la quantité garde `isValidAmount` (hors de la règle,
 * C-e360-6).
 */
export function linesInvalid(lines: readonly SupplierFormLine[]): boolean {
	if (lines.length === 0) return true;
	return lines.some(
		(l) =>
			!l.description.trim() ||
			!l.expenseAccountId ||
			(l._kind !== 'vat_only' && !isValidAmount(l.quantity.trim())) ||
			unitPriceOf(l) === null,
	);
}

/**
 * Story 36-18a (#1159, D6) — la première ligne (rang 0-based) dont le prix est ambigu ou
 * illisible, et le refus, ou `null`. Un prix vide n'est pas un refus de prix : c'est
 * {@link linesInvalid} qui le dit. L'envoi s'arrête dessus **avant** `linesInvalid`,
 * pour nommer la ligne et dire comment écrire le prix.
 */
export function firstLineUnitPriceProblem(
	lines: readonly Pick<SupplierFormLine, 'unitPrice'>[],
): { index: number; problem: 'ambiguous' | 'unreadable' } | null {
	for (const [index, l] of lines.entries()) {
		const problem = amountEntryProblem(l.unitPrice.trim());
		if (problem !== null) return { index, problem };
	}
	return null;
}

/**
 * Story v017-4b (#830) — les lignes telles qu'elles partent au serveur : description
 * rognée, quantité (vide → `1`) lue une fois et envoyée avec un point, taux (choisi dans
 * une liste, sans virgule) tel quel. Story 36-18a (#1159, D6) : le prix part sous la
 * charge de la lecture du journal (« 1'250 » → `1250`). À n'appeler qu'après
 * {@link linesInvalid}, qui garantit une charge ; appelée hors de cette garde, une ligne
 * au prix ambigu part avec un prix vide, que le serveur refuse — jamais avec « 1.250 »,
 * qu'il lirait 1,25.
 *
 * Story 85-7b (AC-5, AC-6, AC-9, AC-15) — **le seul pont** de la saisie vers la requête, par forme
 * de ligne (`codes` : la liste à la date, pour lire le genre du code) :
 * - toujours `vatCodeId` (le code affiché ; `null` : colonne vide) ;
 * - *ordinaire* : le taux de la ligne ; `vatAmount` seulement **saisi** (« 0 » part en `"0"`, un
 *   champ vide ne part pas : le serveur retient l'attendue) ;
 * - *d'acquisition* : `vatRate` `0`, jamais de `vatAmount` (une saisie d'avant le changement de
 *   code est retirée) ;
 * - *de TVA seule* : `quantity` `1`, `unitPrice` = montant de la TVA, `vatRate` `0`,
 *   `declaredBaseAmount` = la valeur déclarée, sans `vatAmount`.
 * Rien de l'état d'écran ne part (`_uid`, `_kind`, provenance, saisies brutes).
 */
export function linesForServer(
	lines: readonly SupplierFormLine[],
	codes: readonly VatCodeResponse[] = [],
): CreateSupplierInvoiceLineRequest[] {
	return lines.map((l) => {
		const forme = formeDeLigne(l, codes);
		const req: CreateSupplierInvoiceLineRequest = {
			description: l.description.trim(),
			quantity: forme === 'vat_only' || l.quantity.trim() === '' ? '1' : decimalForServer(l.quantity),
			unitPrice: unitPriceOf(l) ?? '',
			vatRate: forme === 'ordinary' ? l.vatRate || '0' : '0',
			expenseAccountId: Number(l.expenseAccountId),
			vatCodeId: l.vatCodeId,
		};
		if (porteUneTvaFacturee(l, codes) && l.vatAmountInput.trim() !== '') {
			const v = amountEntryPayload(l.vatAmountInput.trim());
			if (v !== null) req.vatAmount = v;
		}
		if (forme === 'vat_only') {
			const d = amountEntryPayload(l.declaredBaseInput.trim());
			if (d !== null) req.declaredBaseAmount = d;
		}
		return req;
	});
}

/**
 * Story v017-4b (#853, AC-24 (b)) — l'échéance précède-t-elle la date de facture ? Deux
 * dates ISO `AAAA-MM-JJ` se comparent comme des chaînes ; une date absente ne refuse
 * rien (la date vide a son propre message). Le serveur reste juge
 * (`SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE`).
 */
export function dueBeforeInvoiceDate(invoiceDate: string, dueDate: string): boolean {
	if (!invoiceDate || !dueDate) return false;
	return dueDate < invoiceDate;
}

/**
 * Le message d'une échéance antérieure — **le texte et la clé du serveur**
 * (`error-supplier-invoice-due-before-invoice-date`, `errors.rs`) : un seul texte pour le
 * refus du formulaire et celui du serveur. Dates au format suisse.
 */
export function dueBeforeInvoiceDateMessage(invoiceDate: string, dueDate: string): string {
	return i18nMsg(
		'error-supplier-invoice-due-before-invoice-date',
		"L'échéance ({ $dueDate }) précède la date de la facture ({ $invoiceDate }).",
		{ dueDate: formatSwissDate(dueDate), invoiceDate: formatSwissDate(invoiceDate) },
	);
}

/**
 * Story v017-4b (#835, AC-24 (d)) — le total vivant aux décimales exactes : quatre si le
 * total n'est pas au centime, deux sinon (`formatExactAmount`, celui de la fiche et de la
 * liste). Une ligne à 99.9999 se lit `99.9999`, non `100.00`.
 */
export function formatLiveTotal(total: Big): string {
	return formatExactAmount(total.toFixed());
}

/**
 * Story v017-4b (AC-23) — un montant lu du serveur (`100.2000`), rendu lisible au
 * formulaire : sans zéros inutiles, avec au moins `minDecimals` décimales (`100.2000` →
 * `100.20` pour 2, `1.0000` → `1` pour 0, `33.3333` gardé). Une valeur illisible est
 * rendue telle quelle.
 */
export function readableAmount(raw: string, minDecimals: number): string {
	try {
		const b = new Big(raw);
		const s = b.toFixed();
		const dot = s.indexOf('.');
		const decimals = dot === -1 ? 0 : s.length - dot - 1;
		return decimals < minDecimals ? b.toFixed(minDecimals) : s;
	} catch {
		return raw;
	}
}

/**
 * Story 36-18a (#1159, #1172 ; D2, C-36-18-2) — un montant du serveur rendu à un champ
 * qui le relira par la lecture du journal : la forme lisible de {@link readableAmount}
 * (« 1.2500 » → `1.25`, « 1250.0000 » → `1250.00`), **sauf** si elle serait ambiguë
 * (« 1.2340 » → `1.234`) : alors les quatre décimales du serveur (`1.2340`), forme
 * jamais ambiguë. Un montant rouvert n'est ainsi jamais refusé. Une valeur illisible
 * pour big.js est rendue telle quelle (contrat de `readableAmount`).
 */
export function readableUnambiguousAmount(raw: string, minDecimals: number): string {
	const lisible = readableAmount(raw, minDecimals);
	if (readJournalAmount(lisible).kind !== 'ambiguous') return lisible;
	return new Big(raw).toFixed(4);
}

/**
 * Story v017-4b (AC-23) — une ligne lue du serveur, rendue au formulaire : quantité sans
 * zéros inutiles (`1.0000` → `1`), prix à deux décimales au moins (`100.2000` →
 * `100.20`, `33.3333` gardé), taux aligné sur la valeur d'une option de la liste (`0.00`
 * → `0`, `8.1` → `8.10` si la liste porte `8.10`). Story 36-18a (D2) : un prix qui se
 * lirait ambigu se rouvre sur quatre décimales (`1.2340`), {@link readableUnambiguousAmount}.
 */
export function formLineFromResponse(
	line: SupplierInvoiceLineResponse,
	vatRates: { rate: string }[],
): SupplierFormLine {
	const readable = readableAmount;
	const declared = line.declaredBaseAmount ?? null;
	const vatCodeId = line.vatCodeId ?? null;
	const vatAmount = line.vatAmount ?? null;
	return {
		...emptyFormLine(declared !== null ? 'vat_only' : 'ordinary'),
		// Story 85-7b (AC-9, C-7a-3) : TVA seule si et seulement si `declaredBaseAmount` est posé ;
		// un code relu n'est jamais remplacé par une proposition (`read`).
		...(vatCodeId !== null ? { _codeSource: 'read' as const } : {}),
		// Revue P1 M3 : le taux d'une ligne relue est celui du brouillon, une décision gardée.
		_rateTouched: true,
		description: line.description,
		quantity: readable(line.quantity, 0),
		unitPrice: readableUnambiguousAmount(line.unitPrice, 2),
		vatRate: alignVatRate(line.vatRate, vatRates),
		expenseAccountId: line.expenseAccountId,
		vatCodeId,
		vatAmountInput: vatAmount === null ? '' : readableUnambiguousAmount(vatAmount, 2),
		declaredBaseInput: declared === null ? '' : readableUnambiguousAmount(declared, 2),
	};
}

/**
 * Un taux de ligne aligné sur la valeur d'une option de la liste : `0.00` → `0` (l'option
 * fixe), `8.1` → `8.10` si la liste porte `8.10` — **la même valeur décimale, écrite comme
 * l'option**, jamais un autre taux. Absent de la liste (ou illisible) : rendu tel quel.
 * Story tva1-2b (#395, AC-3) : sert aussi après le rechargement de la liste à une autre
 * date, pour qu'une ligne à `7.7000` choisisse l'option `7.70` de la nouvelle liste.
 */
export function alignVatRate(vatRate: string, vatRates: { rate: string }[]): string {
	try {
		const r = new Big(vatRate);
		if (r.eq(0)) return '0';
		return vatRates.find((v) => new Big(v.rate).eq(r))?.rate ?? vatRate;
	} catch {
		// taux illisible : gardé tel quel
		return vatRate;
	}
}

/** Les coordonnées de paiement saisies à la main (document sans QR, ou sans document). */
export interface PaymentInput {
	iban: string;
	reference: string;
	expectedAmount: string;
}

/**
 * Les champs de paiement du corps, depuis la saisie (AC12) : l'IBAN, normalisé, est
 * **routé** vers `creditorQrIban` s'il a la forme d'un QR-IBAN
 * ({@link qrIbanHasValidQrIid}), vers `creditorIban` sinon ; une saisie vide vaut
 * `null`. La validation est celle du serveur (`INVALID_PAYMENT_DETAILS`).
 *
 * Story 36-18a (#1172, D7, V1-4) — le montant attendu : vide → `null` ; clair → la
 * charge de la lecture du journal sur la saisie rognée (« 1'250 » → `1250`) ; ambigu ou
 * illisible → `null`, jamais la saisie brute — le formulaire a arrêté l'envoi avant
 * (garde du montant attendu), et une fonction exportée ne doit pas pouvoir envoyer
 * « 1.250 », que le serveur lirait 1,25.
 */
export function paymentFields(
	input: PaymentInput,
): Pick<
	CreateSupplierInvoiceRequest,
	'creditorIban' | 'creditorQrIban' | 'paymentReference' | 'expectedPaymentAmount'
> {
	const iban = normalizeIban(input.iban);
	const isQr = iban !== '' && qrIbanHasValidQrIid(iban);
	return {
		creditorIban: iban !== '' && !isQr ? iban : null,
		creditorQrIban: isQr ? iban : null,
		paymentReference: input.reference.trim() || null,
		// Story v017-4b (#830, M32) : lu une fois, envoyé avec un point. Story 36-18a
		// (V2-7) : une saisie ambiguë ou illisible n'est plus envoyée (`null`) — le refus
		// serveur `INVALID_PAYMENT_DETAILS` d'un montant illisible n'est plus atteint
		// depuis le formulaire, qui l'arrête avant ; il le reste par l'API.
		expectedPaymentAmount: amountEntryPayload(input.expectedAmount.trim()),
	};
}

/** Le libellé d'un motif de refus `INVALID_PAYMENT_DETAILS` (AC12-bis, sept motifs). */
export function paymentReasonLabel(reason: string): string {
	switch (reason) {
		case 'INVALID_IBAN':
			return i18nMsg(
				'supplier-invoices-payment-error-invalid-iban',
				'IBAN invalide : vérifiez le code pays, la longueur et les chiffres de contrôle.',
			);
		case 'QR_IBAN_IN_IBAN_FIELD':
			return i18nMsg(
				'supplier-invoices-payment-error-qr-iban-in-iban-field',
				'Cet IBAN est un QR-IBAN : il s’emploie avec une référence QRR.',
			);
		case 'NOT_A_QR_IBAN':
			return i18nMsg('supplier-invoices-payment-error-not-a-qr-iban', 'Cet IBAN n’est pas un QR-IBAN.');
		case 'BOTH_IBANS':
			return i18nMsg(
				'supplier-invoices-payment-error-both-ibans',
				'Indiquez un IBAN ou un QR-IBAN, pas les deux.',
			);
		case 'QRR_REQUIRED':
			return i18nMsg(
				'supplier-invoices-payment-error-qrr-required',
				'Un QR-IBAN exige une référence QRR (27 chiffres).',
			);
		case 'INVALID_QRR':
			return i18nMsg(
				'supplier-invoices-payment-error-invalid-qrr',
				'Référence QRR invalide : 27 chiffres, dont un chiffre de contrôle.',
			);
		case 'REFERENCE_TOO_LONG':
			return i18nMsg(
				'supplier-invoices-payment-error-reference-too-long',
				'Référence trop longue : 64 caractères au plus.',
			);
		default:
			return i18nMsg('supplier-invoices-payment-error-generic', 'Coordonnées de paiement invalides.');
	}
}

/**
 * Où afficher un refus : sous l'IBAN, sous la référence, sous une **ligne** (Story
 * v017-3b, #687 : `line`, rang 1-based du serveur), ou en tête du formulaire.
 */
export interface SubmitError {
	/**
	 * Story v017-4b (#853) : `due` — sous l'échéance. Story 85-7b (AC-14) : `rates` — un
	 * `VAT_RATE_NOT_VALID_AT_DATE`, sans numéro de ligne : le formulaire marque les lignes sans
	 * code dont le taux figure dans `rates`, message en tête.
	 */
	field: 'iban' | 'reference' | 'line' | 'due' | 'rates' | null;
	/** Le rang 1-based de la ligne désignée, quand `field === 'line'`. */
	line?: number;
	/** Story 85-7b (AC-14) — le champ en cause dans la ligne, où va le focus. */
	lineField?: 'code' | 'vat' | 'amount' | 'declared';
	/** Story 85-7b (AC-14) — les taux hors vigueur, chaînes du serveur (`8.10`). */
	rates?: string[];
	message: string;
}

/** Le champ de la requête nommé par `details.field`, vers le champ d'écran de la ligne. */
function champDeLigne(field: unknown): SubmitError['lineField'] {
	switch (field) {
		case 'vatCodeId':
			return 'code';
		case 'vatAmount':
			return 'vat';
		case 'declaredBaseAmount':
			return 'declared';
		default:
			return 'amount';
	}
}

/**
 * Traduit le refus d'un enregistrement (AC16). `INVALID_PAYMENT_DETAILS` va **sous le
 * champ** nommé par `details.field` ; les autres refus en tête du formulaire. Dans
 * tous les cas, la saisie reste intacte : c'est l'appelant qui ne la vide pas.
 */
export function describeSubmitError(err: unknown): SubmitError {
	if (!isApiError(err)) {
		return {
			field: null,
			message: i18nMsg('supplier-invoices-err-generic', 'Erreur inattendue.'),
		};
	}
	switch (err.code) {
		case 'INVALID_PAYMENT_DETAILS': {
			const d = err.details as { field?: string; reason?: string } | undefined;
			const field = d?.field === 'paymentReference' ? 'reference' : 'iban';
			return { field, message: paymentReasonLabel(d?.reason ?? '') };
		}
		case 'SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES': {
			// Story v017-3b (#687) — la clé et le texte du repli d'`errors.rs` : un texte
			// pour un refus (validation P3, F3).
			const d = err.details as { line?: number; lineTotal?: string } | undefined;
			return {
				field: 'line',
				line: d?.line,
				message: i18nMsg(
					'supplier-invoices-errors-line-not-in-centimes',
					'La ligne { $line } donne un montant de { $lineTotal }, qui n’est pas au centime. Saisissez la ligne au montant facturé par le fournisseur, au centime.',
					{ line: d?.line ?? '?', lineTotal: d?.lineTotal ?? '?' },
				),
			};
		}
		case 'SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE': {
			// Story v017-4b (#853, AC-24 (b)) — au même endroit que le refus du formulaire.
			const d = err.details as { invoiceDate?: string; dueDate?: string } | undefined;
			return {
				field: 'due',
				message: dueBeforeInvoiceDateMessage(d?.invoiceDate ?? '?', d?.dueDate ?? '?'),
			};
		}
		case 'OPTIMISTIC_LOCK_CONFLICT':
			// Story v017-4b (AC-23) — le brouillon a changé depuis sa lecture.
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-stale',
					'Cette facture a été modifiée entre-temps : rechargez la page, puis refaites votre correction.',
				),
			};
		case 'QR_FIELDS_FROM_DOCUMENT':
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-qr-fields',
					'Les coordonnées de paiement viennent du QR-code du document : elles ne se saisissent pas.',
				),
			};
		case 'AMOUNT_MISMATCH': {
			const d = err.details as { actual?: string; expected?: string } | undefined;
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-amount',
					'Le total des lignes ({$actual}) ne correspond pas au montant du QR ({$expected}).',
					{ actual: d?.actual ?? '?', expected: d?.expected ?? '?' },
				),
			};
		}
		case 'CURRENCY_NOT_SUPPORTED':
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-currency',
					'Devise non supportée (CHF uniquement). Retirez le document de la liste, ou créez la facture sans document puis joignez-le.',
				),
			};
		case 'IBAN_REFERENCE_MISMATCH':
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-iban-ref',
					'Incohérence entre l’IBAN et la référence QRR du QR-code.',
				),
			};
		case 'IMPORT_NOT_PENDING_COMPLETION':
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-not-pending',
					'Ce document a déjà été traité ou retiré de la liste.',
				),
			};
		case 'IMPORTED_INVOICE_NOT_FOUND':
			return {
				field: null,
				message: i18nMsg('supplier-invoices-err-doc-not-found', 'Document introuvable.'),
			};
		case 'FISCAL_YEAR_INVALID':
			return {
				field: null,
				message: i18nMsg(
					'supplier-invoices-err-fiscal-year',
					'Aucun exercice ouvert ne couvre cette date.',
				),
			};
		// Story 85-7b (AC-14) — les refus de l'enregistrement qui nomment une ligne (`details.line`)
		// vont sous elle, focus sur le champ en cause ; le texte est celui du serveur.
		case 'VAT_CODE_NOT_FOUND':
		case 'SUPPLIER_LINE_VAT_NOT_BELOW_GROSS':
		case 'SUPPLIER_LINE_VAT_NOT_ALLOWED':
		case 'VALIDATION_ERROR': {
			const d = (err.details ?? {}) as { line?: unknown; field?: unknown };
			if (typeof d.line !== 'number') return { field: null, message: err.message };
			const lineField =
				err.code === 'VAT_CODE_NOT_FOUND'
					? 'code'
					: err.code === 'SUPPLIER_LINE_VAT_NOT_BELOW_GROSS'
						? 'vat'
						: champDeLigne(d.field);
			return { field: 'line', line: d.line, lineField, message: err.message };
		}
		case 'VAT_RATE_NOT_VALID_AT_DATE': {
			const d = (err.details ?? {}) as { rates?: unknown };
			const rates = Array.isArray(d.rates) ? d.rates.map(String) : [];
			return { field: 'rates', rates, message: err.message };
		}
		default:
			return { field: null, message: err.message };
	}
}

// ---------------------------------------------------------------------------
// Story 48-12b (#975, #985) — le formulaire, machine à états (table A de la fiche)
// ---------------------------------------------------------------------------

/**
 * Les états du formulaire de saisie (table A de la fiche 48-12b) :
 * - `E1` saisie ; `E2` envoi en cours ; `E3` enregistré (jusqu'à la navigation) ;
 * - `E4` doublon refusé, sans sortie (`confirmable: false`) — saisie modifiable ;
 * - `E5` doublon probable, confirmable — formulaire figé, deux boutons ;
 * - `E6` issue inconnue — figé, lien de vérification et bouton de reprise ;
 * - `E7` erreur ordinaire — saisie modifiable ;
 * - `E8` relecture du document (complétion) — figé ; `E9` déjà enregistrée — figé.
 */
export type SupplierFormState = 'E1' | 'E2' | 'E3' | 'E4' | 'E5' | 'E6' | 'E7' | 'E8' | 'E9';

/** Tous les états, pour les tests et les gardes. */
export const SUPPLIER_FORM_STATES: readonly SupplierFormState[] = [
	'E1',
	'E2',
	'E3',
	'E4',
	'E5',
	'E6',
	'E7',
	'E8',
	'E9',
];

/**
 * Vrai si la saisie peut être écrite dans cet état — **E1, E4, E7 seulement** : les
 * états de saisie. C'est aussi la garde de défense en profondeur des écritures
 * asynchrones de la saisie (relevé C : le scan du QR, l'effet de l'échéance) : une
 * écriture qui se résout hors d'un état de saisie n'écrit rien.
 */
export function canWriteEntry(state: SupplierFormState): boolean {
	return state === 'E1' || state === 'E4' || state === 'E7';
}

/**
 * Vrai si un envoi **ordinaire** (« Enregistrer ») peut partir de cet état : E1, E4, E7
 * — les mêmes que la saisie. Le formulaire y ajoute deux conditions qu'il tient seul :
 * aucun scan en cours, panneau « nouveau fournisseur » fermé.
 */
export function canSubmitFrom(state: SupplierFormState): boolean {
	return canWriteEntry(state);
}

/** Vrai si la **confirmation** « Ce n'est pas un doublon » peut partir : E5 seulement. */
export function canConfirmFrom(state: SupplierFormState): boolean {
	return state === 'E5';
}

/** Les deux codes de refus de doublon (Story 48-12a, D7). */
export const SUPPLIER_DUPLICATE_CODES = [
	'SUPPLIER_INVOICE_DUPLICATE',
	'SUPPLIER_INVOICE_PROBABLE_DUPLICATE',
] as const;

/**
 * Un refus de doublon **lisible** (`details` du contrat de la 48-12a) : la facture
 * existante citée, et `confirmable`, qui seul décide d'un bouton de confirmation.
 */
export interface DuplicateRefusal {
	code: (typeof SUPPLIER_DUPLICATE_CODES)[number];
	supplierInvoiceId: number;
	internalNumber: string | null;
	status: string;
	confirmable: boolean;
}

/**
 * Lit un refus de doublon : `null` si ce n'est pas l'un des deux codes, **ou** si ses
 * `details` ne sont pas lisibles (identifiant entier, `confirmable` booléen) — un tel
 * refus est une erreur ordinaire (E7, F6), affichée avec le message du serveur.
 */
export function readDuplicateRefusal(err: unknown): DuplicateRefusal | null {
	if (!isApiError(err)) return null;
	const code = SUPPLIER_DUPLICATE_CODES.find((c) => c === err.code);
	if (code === undefined) return null;
	const d = err.details as Record<string, unknown> | null | undefined;
	if (!d || typeof d !== 'object') return null;
	const id = d.supplierInvoiceId;
	const confirmable = d.confirmable;
	const internal = d.internalNumber;
	if (typeof id !== 'number' || !Number.isInteger(id) || typeof confirmable !== 'boolean') {
		return null;
	}
	if (internal !== null && internal !== undefined && typeof internal !== 'string') return null;
	return {
		code,
		supplierInvoiceId: id,
		internalNumber: typeof internal === 'string' && internal !== '' ? internal : null,
		status: typeof d.status === 'string' ? d.status : '',
		confirmable,
	};
}

/**
 * L'état qui suit un rejet de l'envoi (table A, sorties de E2), **hors** complétion
 * relue (E8, que la page décide par `onRefusal`) : `confirmable: true` → E5 ;
 * `confirmable: false` → E4 ; issue inconnue (`isSettlementOutcomeUnknown` : tout 5xx,
 * coupure, délai, erreur hors `ApiError`) → E6 ; tout le reste — l'un des deux codes
 * sans `details` lisibles compris — → E7.
 */
export function stateAfterRejection(
	err: unknown,
	isUnknown: (e: unknown) => boolean,
): 'E4' | 'E5' | 'E6' | 'E7' {
	const dup = readDuplicateRefusal(err);
	if (dup !== null) return dup.confirmable ? 'E5' : 'E4';
	if (isUnknown(err)) return 'E6';
	return 'E7';
}

/**
 * Le texte d'un refus de doublon, **le même que celui du serveur** (Story 48-12a, D7) :
 * les clés `error-supplier-invoice-*` du catalogue, jamais `err.message`. À la
 * saisie, la règle 1 (`confirmable: false`) ou la règle 2 ; au repassage en brouillon
 * d'une annulée, le texte propre à la dévalidation.
 */
export function duplicateRefusalText(
	code: DuplicateRefusal['code'],
	gesture: 'entry' | 'unvalidate',
): string {
	if (gesture === 'unvalidate') {
		return i18nMsg(
			'error-supplier-invoice-duplicate-unvalidate',
			'Une facture équivalente non annulée existe. Repasser celle-ci en brouillon en ferait un doublon : ne le faites que pour la retirer ou la corriger ensuite.',
		);
	}
	return code === 'SUPPLIER_INVOICE_DUPLICATE'
		? i18nMsg(
				'error-supplier-invoice-duplicate',
				'Une facture de ce fournisseur porte déjà ce numéro pour la même année. Si c’est la même facture, ne l’enregistrez pas une seconde fois. Si le fournisseur a recommencé sa numérotation en cours d’année, ajoutez un caractère au numéro, par exemple « 15-b ».',
			)
		: i18nMsg(
				'error-supplier-invoice-probable-duplicate',
				'Une facture de ce fournisseur porte déjà la même date et le même montant. Si c’est la même facture, ne l’enregistrez pas une seconde fois ; sinon, confirmez que ce n’est pas un doublon.',
			);
}

/**
 * Le libellé de la facture citée par un avis : son numéro interne s'il existe, sinon
 * « brouillon n° <identifiant> ».
 */
export function citedInvoiceLabel(internalNumber: string | null, id: number): string {
	return internalNumber && internalNumber.trim() !== ''
		? internalNumber
		: i18nMsg('supplier-invoices-cited-draft', 'brouillon n° { $id }', { id });
}

/**
 * Un champ de la saisie d'un brouillon, tel que l'encart « modifiée depuis son
 * ouverture » le nomme (Story 73-1c, #986, D8) : un **nom de champ**, jamais une
 * valeur. `lines` vaut dès que les lignes diffèrent en quoi que ce soit.
 */
export type SupplierInvoiceField =
	| 'supplier'
	| 'number'
	| 'date'
	| 'due'
	| 'project'
	| 'iban'
	| 'reference'
	| 'expectedAmount'
	// Story 85-7b (AC-1) : la convention HT / TTC de la pièce.
	| 'pricesIncludeVat'
	| 'lines';

/**
 * Ce que la page rend au formulaire après un refus qu'elle a relu :
 * - page de complétion (D2bis, Story 48-12b) : le document est complété (`completed`,
 *   avec la facture), encore à traiter (`pending`), retiré (`gone`), ou l'issue reste
 *   inconnue (`unknown`) ;
 * - page d'édition d'un brouillon (Story 73-1c, #986, D3) : la facture relue porte déjà la
 *   saisie envoyée (`already-saved`, formulaire figé), n'est plus un brouillon
 *   (`not-draft`, formulaire figé), ou a été modifiée depuis l'ouverture (`changed`,
 *   avec la liste `differing` des champs qui diffèrent, noms seuls ; saisie modifiable).
 */
export interface RefusalNotice {
	kind:
		| 'completed'
		| 'pending'
		| 'gone'
		| 'unknown'
		| 'already-saved'
		| 'not-draft'
		| 'changed';
	invoiceId?: number;
	differing?: SupplierInvoiceField[];
}

// ---------------------------------------------------------------------------
// Story 73-1c (#986, D3, D8) — la saisie envoyée contre la facture relue
// ---------------------------------------------------------------------------

/** Ce que la comparaison lit d'une facture relue : les champs que le corps du `PUT` fixe. */
export type StoredSupplierInvoiceInput = Pick<
	SupplierInvoiceResponse,
	| 'contactId'
	| 'supplierInvoiceNumber'
	| 'invoiceDate'
	| 'dueDate'
	| 'creditorIban'
	| 'creditorQrIban'
	| 'paymentReference'
	| 'expectedPaymentAmount'
	| 'projectId'
	| 'lines'
	| 'pricesIncludeVat'
>;

/** Un texte rangé comme le serveur : rogné, chaîne vide ⇔ `null`. */
export function trimmedOrNull(raw: string | null | undefined): string | null {
	const t = (raw ?? '').trim();
	return t === '' ? null : t;
}

/**
 * Deux décimaux égaux **en valeur** (`100.0000` ≡ `100`), absents ensemble ou présents
 * ensemble. `decimals` arrondit les deux côtés comme le rangement (`DECIMAL(19,4)`). Une
 * valeur illisible n'est jamais « égale » : le doute se range du côté « différent ». Partagée avec la
 * facture client (`invoice-differences.ts`, correctif 1828).
 */
export function sameDecimal(
	a: string | null | undefined,
	b: string | null | undefined,
	decimals?: number,
): boolean {
	const x = trimmedOrNull(a);
	const y = trimmedOrNull(b);
	if (x === null || y === null) return x === y;
	try {
		const bx = new Big(x);
		const by = new Big(y);
		return decimals === undefined ? bx.eq(by) : bx.round(decimals, 1).eq(by.round(decimals, 1));
	} catch {
		return false;
	}
}

/** Les lignes enregistrées (triées par `position`) contre celles de la saisie, dans l'ordre. */
function linesDiffer(
	stored: SupplierInvoiceLineResponse[],
	sent: CreateSupplierInvoiceLineRequest[],
): boolean {
	const s = [...stored].sort((p, q) => p.position - q.position);
	if (s.length !== sent.length) return true;
	return s.some((line, i) => {
		const e = sent[i];
		return (
			line.description.trim() !== e.description.trim() ||
			!sameDecimal(line.quantity, e.quantity) ||
			!sameDecimal(line.unitPrice, e.unitPrice) ||
			!sameDecimal(line.vatRate, e.vatRate) ||
			line.expenseAccountId !== e.expenseAccountId ||
			// Story 85-7b : le code, la TVA facturée (absente ≠ « 0 ») et la valeur déclarée.
			(line.vatCodeId ?? null) !== (e.vatCodeId ?? null) ||
			!sameDecimal(line.vatAmount, e.vatAmount) ||
			!sameDecimal(line.declaredBaseAmount, e.declaredBaseAmount)
		);
	});
}

/**
 * Story 73-1c (#986, D3, D8) — **les champs qui diffèrent** entre la facture relue et la
 * saisie que la page vient d'envoyer, dans l'ordre de `SupplierInvoiceField` ; liste
 * vide : la facture porte déjà la saisie. **Source unique** de
 * {@link sameSupplierInvoiceInput} : deux calculs séparés pourraient se contredire.
 *
 * La comparaison se fait **sous la forme que le serveur range** (montants et taux en
 * décimal, textes rognés, chaîne vide ⇔ `null`, IBAN sans espaces ; référence sans aucun blanc si un QR-IBAN est envoyé (QRR), rognée aux seules extrémités sinon, comme `validate_payment_details` ; lignes
 * dans l'ordre) et ne porte que sur les champs que le corps du `PUT` fixe. Jamais sur ce
 * que le serveur dérive (`totalAmount`, `lineTotal`, `internalNumber`, `status`,
 * `version`…). `qrLocked` (au sens du formulaire : le document porte un IBAN) : le corps
 * n'envoie alors **aucune** coordonnée de paiement — elles viennent du document —, qui
 * ne se comparent donc pas.
 */
export function supplierInvoiceDifferences(
	stored: StoredSupplierInvoiceInput,
	sent: CreateSupplierInvoiceRequest,
	opts: { qrLocked: boolean },
): SupplierInvoiceField[] {
	const out: SupplierInvoiceField[] = [];
	if (stored.contactId !== sent.contactId) out.push('supplier');
	if (trimmedOrNull(stored.supplierInvoiceNumber) !== trimmedOrNull(sent.supplierInvoiceNumber))
		out.push('number');
	if (stored.invoiceDate !== sent.invoiceDate) out.push('date');
	if (trimmedOrNull(stored.dueDate) !== trimmedOrNull(sent.dueDate)) out.push('due');
	if ((stored.projectId ?? null) !== (sent.projectId ?? null)) out.push('project');
	if (!opts.qrLocked) {
		// L'écran n'a qu'un champ IBAN : QR-IBAN ou IBAN, selon la forme saisie.
		const iban = (s: { creditorQrIban?: string | null; creditorIban?: string | null }) =>
			normalizeIban(s.creditorQrIban ?? s.creditorIban ?? '');
		if (iban(stored) !== iban(sent)) out.push('iban');
		// Comme le serveur : QR-IBAN envoyé → référence QRR, tous les blancs retirés ;
		// sinon référence libre, rognée aux extrémités seulement.
		const qrr = qrIbanHasValidQrIid(sent.creditorQrIban ?? sent.creditorIban ?? '');
		const ref = qrr ? stripPaymentBlanks : trimPaymentBlanks;
		if (ref(stored.paymentReference) !== ref(sent.paymentReference)) out.push('reference');
		if (!sameDecimal(stored.expectedPaymentAmount, sent.expectedPaymentAmount, 4))
			out.push('expectedAmount');
	}
	// Story 85-7b (AC-1) : la convention (absente d'une réponse simulée antérieure : `false`).
	if ((stored.pricesIncludeVat ?? false) !== sent.pricesIncludeVat) out.push('pricesIncludeVat');
	if (linesDiffer(stored.lines, sent.lines)) out.push('lines');
	return out;
}

/** La facture relue porte-t-elle déjà la saisie envoyée ? (la liste des écarts est vide) */
export function sameSupplierInvoiceInput(
	stored: StoredSupplierInvoiceInput,
	sent: CreateSupplierInvoiceRequest,
	opts: { qrLocked: boolean },
): boolean {
	return supplierInvoiceDifferences(stored, sent, opts).length === 0;
}
