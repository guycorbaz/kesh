/**
 * Enregistrer à l'écran une facture émise ailleurs — Story 115-4 (#1609) : la saisie de l'original, ses contrôles
 * avant l'envoi, sa comparaison avec le calcul de Kesh et les phrases d'un écart refusé.
 *
 * Les bornes d'un écart et les règles du numéro ne sont **pas** ici : le serveur seul les tient.
 */
import Big from 'big.js';
import { readJournalAmount } from '$lib/features/journal-entries/balance';
import { pieceFileError, pieceFileRefusalText } from '$lib/features/journal-entries/entry-pieces';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatExactAmount, hasSubCentime } from './invoice-helpers';
import type { DocumentFooterData, ExternalInvoiceRequest, VatRounding } from './invoices.types';

/** Ce que l'utilisateur a saisi de l'original. */
export interface ExternalEntry {
	number: string;
	totalInclVat: string;
	vatTotal: string;
	vatRounding: VatRounding;
	paymentReference: string;
	pdf: File | null;
	/** Pourquoi le fichier choisi est refusé ; vide sinon. */
	pdfError: string;
	/** Ce que le nom du fichier a rempli ; ici, pour survivre à la case décochée puis recochée. */
	proposed: FileNameProposal;
}

export type ExternalField = 'number' | 'reference' | 'totalInclVat' | 'vatTotal' | 'pdf';

/** L'identifiant du champ à l'écran, où va le curseur après un refus. */
export const EXTERNAL_FIELD_IDS: Record<ExternalField, string> = {
	number: 'invoice-external-number',
	reference: 'invoice-external-reference',
	totalInclVat: 'invoice-external-total',
	vatTotal: 'invoice-external-vat',
	pdf: 'invoice-external-pdf',
};

export function emptyExternalEntry(): ExternalEntry {
	return {
		number: '',
		totalInclVat: '',
		vatTotal: '',
		vatRounding: 'per_rate',
		paymentReference: '',
		pdf: null,
		pdfError: '',
		proposed: { number: '', totalInclVat: '' },
	};
}

/** Le numéro et le total que propose le nom du fichier ; vide s'il n'en dit rien. */
export interface FileNameProposal {
	number: string;
	totalInclVat: string;
}

/** Les longueurs que le serveur admet (`NUMERO_MAX` et `REFERENCE_MAX`, `invoice_external.rs`). */
const NUMBER_MAX = 64;
const REFERENCE_MAX = 140;

/**
 * Ce que propose le nom du PDF, que l'utilisateur vérifie :
 *
 * - `<numéro>-<montant>-<devise>.pdf` : le numéro, et le montant s'il est en CHF ;
 * - un autre nom, sans espace, d'au moins six lettres ou chiffres dont un chiffre : le nom entier comme numéro.
 *
 * Un numéro sans chiffre n'est pas proposé ; le « (1) » d'un second téléchargement est retiré.
 */
export function proposalFromFileName(fileName: string): FileNameProposal {
	// Certains systèmes rendent « ö » en deux caractères : le numéro serait un autre.
	const name = fileName.normalize('NFC').replace(/\.pdf$/i, '').replace(/\s?\(\d+\)$/, '');
	const named = /^(.+)-(\d+\.\d{2})-([A-Z]{3})$/i.exec(name);
	if (named) {
		const [, number, amount, currency] = named;
		return {
			number: /\d/.test(number) ? shortened(number.trim()) : '',
			totalInclVat: currency.toUpperCase() === 'CHF' ? amount : '',
		};
	}
	const usable = !/\s/.test(name) && /\d/.test(name) && signCount(name) >= DESIGNATION_MIN;
	return { number: usable ? shortened(name) : '', totalInclVat: '' };
}

/** Un numéro désigne une pièce à partir de six lettres ou chiffres (`is_whole_designation`, `matching.rs`). */
const DESIGNATION_MIN = 6;

const signCount = (text: string) => text.match(/[\p{L}\p{N}]/gu)?.length ?? 0;

/** Un numéro trop long est réduit à sa racine ; vide s'il n'en a pas. */
function shortened(number: string): string {
	if ([...number].length <= NUMBER_MAX) return number;
	const root = rootOf(number);
	return [...root].length <= NUMBER_MAX ? root : '';
}

/**
 * La racine d'un numéro : ce qui précède sa première partie faite de lettres qui suit une partie à chiffres,
 * « RE-2026118 » pour « RE-2026118-Exemple-Chaise ». C'est la règle de `racine` (`matching.rs`, Story 115-5), qui
 * reconnaît le numéro cité par un payeur : `racines-de-numeros.json`, lu par les deux tests, les tient égales sur
 * ses cas. Le serveur replie davantage : une ligature ou un signe diacritique rare peut donner une autre racine.
 */
export function rootOf(raw: string): string {
	const number = raw.trim().replace(/\s+/g, ' ');
	const parts = number.split(/[-/_. ]/);
	const at = parts.findIndex((part, i) => parts.slice(0, i).some((p) => /\p{N}/u.test(p)) && isDescription(part));
	if (at === -1) return '';
	const root = number.slice(0, parts.slice(0, at).join('-').length);
	const last = parts[at - 1];
	const yearOnly = /^(19|20)\d\d$/.test(last);
	const holdsSequence = (last.match(/\p{N}/gu)?.length ?? 0) >= 9;
	const sequenceFollows = parts.slice(at + 1).some((p) => /^\p{N}+$/u.test(p));
	const designates = signCount(root) >= DESIGNATION_MIN && /\p{N}$/u.test(root) && !yearOnly;
	return designates && (holdsSequence || !sequenceFollows) ? root : '';
}

/** Un mot (client, produit), non un suffixe qui désigne une autre pièce. */
function isDescription(part: string): boolean {
	return /^\p{L}{3,}$/u.test(part) && !['bis', 'ter'].includes(part.toLowerCase());
}

/** Un montant de l'original, tel qu'il part au serveur ; `null` s'il manque, est ambigu, illisible ou sous le centime. */
export function originalAmount(raw: string): string | null {
	const read = readJournalAmount(raw.trim());
	return read.kind === 'clear' && !hasSubCentime(read.payload) ? read.payload : null;
}

function amountMessage(field: 'totalInclVat' | 'vatTotal', raw: string): string | null {
	if (originalAmount(raw) !== null) return null;
	if (raw.trim() === '') {
		return field === 'totalInclVat'
			? i18nMsg('invoices-external-total-required', 'Indiquez le total TVA comprise imprimé sur la facture.')
			: i18nMsg('invoices-external-vat-required', 'Indiquez la TVA totale imprimée sur la facture, ou 0 s’il n’y en a pas.');
	}
	const label = field === 'totalInclVat' ? totalLabel() : vatLabel();
	return readJournalAmount(raw.trim()).kind === 'ambiguous'
		? i18nMsg(
				'invoices-external-amount-ambiguous',
				'« { $field } » est ambigu : écrivez 1’250 pour mille deux cent cinquante francs, ou 1.25 pour un franc vingt-cinq.',
				{ field: label },
			)
		: i18nMsg(
				'invoices-external-amount-unreadable',
				'« { $field } » est illisible : chiffres, apostrophe des milliers, point ou virgule, deux décimales au plus.',
				{ field: label },
			);
}

export function externalTitle(): string {
	return i18nMsg('invoices-external-title', 'Facture émise ailleurs');
}

export function numberLabel(): string {
	return i18nMsg('invoices-external-number', 'Numéro de la facture');
}

export function referenceLabel(): string {
	return i18nMsg('invoices-external-reference', 'Référence de paiement');
}

export function totalLabel(): string {
	return i18nMsg('invoices-external-total', 'Total TVA comprise');
}

export function vatLabel(): string {
	return i18nMsg('invoices-external-vat', 'TVA totale');
}

export function roundingLabel(): string {
	return i18nMsg('invoices-external-rounding', 'Arrondi de la TVA');
}

export function roundingRuleLabel(rule: VatRounding): string {
	return rule === 'per_line'
		? i18nMsg('invoices-external-rounding-per-line', 'ligne par ligne')
		: i18nMsg('invoices-external-rounding-per-rate', 'une fois par taux');
}

/**
 * La phrase d'un numéro ou d'une référence trop longs ; `null` sinon. Le champ garde le texte entier : le couper
 * changerait en silence ce que porte la facture. Compté comme au serveur : rogné, un « ö » pour un caractère.
 */
export function tooLongText(field: 'number' | 'reference', raw: string): string | null {
	const max = field === 'number' ? NUMBER_MAX : REFERENCE_MAX;
	if ([...raw.trim().normalize('NFC')].length <= max) return null;
	return i18nMsg(
		'invoices-external-too-long',
		'« { $field } » dépasse la limite de { $max } caractères : raccourcissez la saisie.',
		{ field: field === 'number' ? numberLabel() : referenceLabel(), max: String(max) },
	);
}

/** Le premier défaut de la saisie, dans l'ordre de l'écran ; `null` si elle peut partir. */
export function checkExternalEntry(entry: ExternalEntry): { field: ExternalField; message: string } | null {
	if (entry.number.trim() === '') {
		return {
			field: 'number',
			message: i18nMsg('invoices-external-number-required', 'Indiquez le numéro imprimé sur la facture.'),
		};
	}
	const numberTooLong = tooLongText('number', entry.number);
	if (numberTooLong !== null) return { field: 'number', message: numberTooLong };
	const referenceTooLong = tooLongText('reference', entry.paymentReference);
	if (referenceTooLong !== null) return { field: 'reference', message: referenceTooLong };
	for (const field of ['totalInclVat', 'vatTotal'] as const) {
		const message = amountMessage(field, entry[field]);
		if (message !== null) return { field, message };
	}
	if (new Big(originalAmount(entry.vatTotal) ?? 0).gt(originalAmount(entry.totalInclVat) ?? 0)) {
		return {
			field: 'vatTotal',
			message: i18nMsg(
				'invoices-external-vat-over-total',
				'« { $vat } » dépasse « { $total } » : vérifiez les deux montants.',
				{ vat: vatLabel(), total: totalLabel() },
			),
		};
	}
	return entry.pdfError === '' ? null : { field: 'pdf', message: entry.pdfError };
}

/** L'objet `external` d'une saisie que `checkExternalEntry` accepte. */
export function externalRequest(entry: ExternalEntry): ExternalInvoiceRequest {
	const reference = entry.paymentReference.trim();
	return {
		number: entry.number.trim(),
		totalInclVat: originalAmount(entry.totalInclVat) ?? '',
		vatTotal: originalAmount(entry.vatTotal) ?? '',
		vatRounding: entry.vatRounding,
		...(reference === '' ? {} : { paymentReference: reference }),
	};
}

/** Pourquoi ce fichier ne peut pas être le PDF d'origine (vide, trop grand, autre chose qu'un PDF) ; `null` sinon. */
export async function originalPdfError(file: File): Promise<string | null> {
	const refusal = pieceFileError(file);
	if (refusal !== null) return refusal;
	let start: string;
	try {
		start = await file.slice(0, 5).text();
	} catch {
		return pieceFileRefusalText(file, i18nMsg('invoices-external-pdf-unreadable', 'il ne peut pas être lu.'));
	}
	return start === '%PDF-'
		? null
		: pieceFileRefusalText(file, i18nMsg('invoices-external-pdf-not-pdf', 'ce n’est pas un PDF.'));
}

/** Un montant de l'original, celui de Kesh et leur différence ; `null` : rien à montrer. */
export interface ComparedAmount {
	original: string | null;
	kesh: string | null;
	difference: string | null;
}

function compared(original: string | null, kesh: string | null): ComparedAmount {
	return {
		original,
		kesh,
		difference: original === null || kesh === null ? null : new Big(original).minus(kesh).toFixed(4),
	};
}

/** La comparaison du pied ; `footer` est `null` quand Kesh ne peut pas calculer. */
export function compareWithOriginal(
	original: { totalInclVat: string | null; vatTotal: string | null },
	footer: DocumentFooterData | null,
): { vat: ComparedAmount; total: ComparedAmount } {
	const keshVat = footer?.vatByRate.reduce((sum, r) => sum.plus(r.vat), new Big(0)).toFixed(4) ?? null;
	return {
		vat: compared(original.vatTotal, keshVat),
		total: compared(original.totalInclVat, footer?.total ?? null),
	};
}

/** Un montant comparé, sans arrondi ; « — » s'il manque. `signed` écrit le « + » d'une différence. */
export function comparedText(amount: string | null, signed = false): string {
	if (amount === null) return '—';
	const text = formatExactAmount(amount);
	return signed && new Big(amount).gt(0) ? `+${text}` : text;
}

/** Le champ en cause d'un refus du serveur, s'il en est un du bloc. */
export function refusedField(code: string): ExternalField | null {
	if (/^INVOICE_EXTERNAL_NUMBER_(INVALID|IN_SEQUENCE|TAKEN)$/.test(code)) return 'number';
	if (code === 'INVOICE_EXTERNAL_VAT_MISMATCH') return 'vatTotal';
	return code === 'INVOICE_EXTERNAL_TOTAL_MISMATCH' ? 'totalInclVat' : null;
}

/**
 * « La TVA de l'original est de 2.46, Kesh calcule 2.55. » : l'écart refusé, composé depuis les montants de
 * `details`. `null` si ce n'est pas un refus d'écart, ou si un montant manque : l'appelant montre alors le message
 * du serveur.
 */
export function mismatchText(code: string, details: Record<string, unknown> | undefined): string | null {
	const amount = (key: string) => formatExactAmount(String(details?.[key] ?? ''));
	if (code === 'INVOICE_EXTERNAL_VAT_MISMATCH') {
		const [original, kesh] = [amount('vatTotal'), amount('computedVat')];
		if (original === '' || kesh === '') return null;
		return i18nMsg('invoices-external-vat-mismatch', 'La TVA de l’original est de { $original }, Kesh calcule { $kesh }.', {
			original,
			kesh,
		});
	}
	if (code === 'INVOICE_EXTERNAL_TOTAL_MISMATCH') {
		const [original, kesh] = [amount('totalInclVat'), amount('computedTotal')];
		if (original === '' || kesh === '') return null;
		return i18nMsg(
			'invoices-external-total-mismatch',
			'Le total de l’original est de { $original }, Kesh calcule { $kesh }.',
			{ original, kesh },
		);
	}
	return null;
}

/** L'écart refusé à la création, et ce qu'il faut vérifier dans le formulaire. */
export function mismatchTextWhileEntering(
	code: string,
	details: Record<string, unknown> | undefined,
): string | null {
	const text = mismatchText(code, details);
	if (text === null) return null;
	const advice =
		code === 'INVOICE_EXTERNAL_VAT_MISMATCH'
			? i18nMsg('invoices-external-vat-mismatch-advice', 'Vérifiez « { $field } », puis les codes TVA des lignes.', {
					field: roundingLabel(),
				})
			: i18nMsg('invoices-external-total-mismatch-advice', 'Vérifiez les montants de l’original, puis les lignes.');
	return `${text} ${advice}`;
}

/** L'écart refusé sur la page, où l'original ne se corrige plus. `canDelete` : l'utilisateur est administrateur. */
export function mismatchTextAfterEntry(
	code: string,
	details: Record<string, unknown> | undefined,
	canDelete: boolean,
): string | null {
	const text = mismatchText(code, details);
	if (text === null) return null;
	const advice = canDelete
		? i18nMsg(
				'invoices-external-mismatch-after-entry',
				'Vérifiez les lignes. Si les montants ou l’arrondi de l’original sont faux, supprimez ce brouillon et saisissez-le de nouveau.',
			)
		: i18nMsg(
				'invoices-external-mismatch-after-entry-ask',
				'Vérifiez les lignes. Si les montants ou l’arrondi de l’original sont faux, demandez à un administrateur de supprimer ce brouillon, puis saisissez-le de nouveau.',
			);
	return `${text} ${advice}`;
}

/** À la suppression d'un brouillon émis ailleurs : son numéro n'est d'aucune suite de Kesh, il ne laisse pas de trou. */
export function numberFreedText(): string {
	return i18nMsg(
		'invoices-external-delete-number-free',
		'Son numéro redevient libre : vous pourrez la saisir de nouveau.',
	);
}
