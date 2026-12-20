/**
 * Story 85-7b (AC-11, AC-14) — la fiche d'une facture fournisseur codée, en fonctions pures :
 *
 * - **les totaux de la fiche**, Σ des montants **lus au serveur** par ligne (`lineNet`, `lineVat`,
 *   `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` de 85-7a AC-16) — jamais par le miroir
 *   du formulaire (aucun troisième calcul) ; le brut reste `totalAmount` ;
 * - **la lecture d'un refus de validation** : quels refus gardent le dialogue ouvert (ceux dont
 *   l'écran lit les détails), et ce qu'il y liste — les lignes à coder (`VAT_CODE_REQUIRED`), la
 *   ligne nommée (`details.line`), les lignes dont le taux n'est pas valable à la date
 *   (`VAT_RATE_NOT_VALID_AT_DATE`, comparaison **par valeur décimale** : `ratesMatch`).
 */

import Big from 'big.js';
import { isApiError } from '$lib/shared/utils/api-error';
import { linesWithRatesNotValidAtDate } from './supplier-invoice-form';
import type { SupplierInvoiceLineResponse } from './supplier-invoices.types';
import { libelleOption } from '$lib/features/vat-codes/vat-code-select';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

/**
 * Story 85-7b (revue P2 L3) — les groupes de TVA de l'écriture d'achat, nommés par ce que la fiche
 * montre : l'écriture numérote **les codes de la pièce dans l'ordre de leurs identifiants**
 * (`vat_group`, 85-7a, `docs/api-external.md`) ; le groupe N est donc le N-ième code distinct des
 * lignes, rendu par son libellé (taux et chiffre à la date). Un code absent de la liste : « #id ».
 */
export function groupesDesCodes(
	lines: readonly Pick<SupplierInvoiceLineResponse, 'vatCodeId'>[],
	codes: readonly VatCodeResponse[],
	locale: string,
): Record<number, string> {
	const ids = [...new Set(lines.map((l) => l.vatCodeId ?? null).filter((id): id is number => id !== null))].sort(
		(a, b) => a - b,
	);
	const out: Record<number, string> = {};
	ids.forEach((id, i) => {
		const c = codes.find((x) => x.id === id);
		out[i + 1] = c ? libelleOption(c, locale) : `#${id}`;
	});
	return out;
}

/** Les totaux de la fiche (chaînes décimales à deux décimales). */
export interface TotauxDeLaFiche {
	net: string;
	vat: string;
	deductibleVat: string;
	nonDeductibleVat: string;
	acquisitionTax: string;
}

/** Σ des montants lus au serveur ; un champ absent (`null`, réponse antérieure) compte 0. */
export function totauxDeLaFiche(lines: readonly SupplierInvoiceLineResponse[]): TotauxDeLaFiche {
	const somme = (champ: keyof TotauxDeLaFicheSource) =>
		lines
			.reduce((acc, l) => {
				const v = l[champ];
				try {
					return v === null || v === undefined ? acc : acc.plus(new Big(v));
				} catch {
					return acc;
				}
			}, new Big(0))
			.toFixed(2);
	return {
		net: somme('lineNet'),
		vat: somme('lineVat'),
		deductibleVat: somme('deductibleVat'),
		nonDeductibleVat: somme('nonDeductibleVat'),
		acquisitionTax: somme('acquisitionTax'),
	};
}

type TotauxDeLaFicheSource = Pick<
	SupplierInvoiceLineResponse,
	'lineNet' | 'lineVat' | 'deductibleVat' | 'nonDeductibleVat' | 'acquisitionTax'
>;

/** Vrai si le montant (chaîne décimale du serveur) est posé et non nul. */
export function estNonNul(v: string | null | undefined): v is string {
	if (v === null || v === undefined) return false;
	try {
		return !new Big(v).eq(0);
	} catch {
		return false;
	}
}

/**
 * Les refus de validation qui nomment **une** ligne de la pièce (`details.line`, position
 * 1-based) : le dialogue reste ouvert et la nomme (AC-14).
 */
export const REFUS_A_LIGNE_NOMMEE = [
	'SUPPLIER_LINE_VAT_CODE_KIND',
	'VAT_CODE_INACTIVE',
	'VAT_CODE_NOT_VALID_FOR_METHOD',
	'VAT_CODE_NOT_REGISTERED',
	'VAT_CODE_NOT_FOUND',
	'VAT_ACQUISITION_RATE_MISSING',
	// Revue P1 L4 : une ligne « sans impôt préalable » qui porte une TVA (brouillon antérieur).
	'SUPPLIER_LINE_VAT_NOT_ALLOWED',
] as const;

/** Ce que le dialogue de validation montre d'un refus. */
export interface RefusDeValidation {
	/** Le dialogue reste ouvert (refus dont l'écran lit les détails) ; sinon il se ferme, message au bandeau. */
	keepOpen: boolean;
	message: string;
	/** `VAT_CODE_REQUIRED` : les lignes à coder et le code proposé du moment. */
	missing: { position: number; proposedVatCodeId: number | null }[];
	/** Un refus à ligne nommée : sa position. */
	refusedLine: number | null;
	/** `VAT_RATE_NOT_VALID_AT_DATE` : les positions des lignes dont le taux figure dans `details.rates`. */
	rateLines: number[];
}

/**
 * Lit un refus de validation ; `null` si ce n'est pas une `ApiError` (issue inconnue : l'appelant
 * garde son traitement). Les lignes sont celles de la pièce (positions 1-based = rang + 1).
 */
export function lireRefusDeValidation(
	err: unknown,
	lines: readonly Pick<SupplierInvoiceLineResponse, 'vatRate' | 'vatCodeId'>[],
): RefusDeValidation | null {
	if (!isApiError(err)) return null;
	const d = (err.details ?? {}) as Record<string, unknown>;
	const r: RefusDeValidation = { keepOpen: false, message: err.message, missing: [], refusedLine: null, rateLines: [] };
	if (err.code === 'VAT_CODE_REQUIRED') {
		const brut = Array.isArray(d.lines) ? (d.lines as Record<string, unknown>[]) : [];
		r.missing = brut
			.filter((l) => typeof l.position === 'number')
			.map((l) => ({
				position: l.position as number,
				proposedVatCodeId: typeof l.proposedVatCodeId === 'number' ? l.proposedVatCodeId : null,
			}));
		r.keepOpen = true;
	} else if ((REFUS_A_LIGNE_NOMMEE as readonly string[]).includes(err.code)) {
		r.refusedLine = typeof d.line === 'number' ? d.line : null;
		r.keepOpen = true;
	} else if (err.code === 'VAT_RATE_NOT_VALID_AT_DATE') {
		const rates = Array.isArray(d.rates) ? d.rates.map(String) : [];
		// À la validation, la ligne porte un code : la règle « sans code » du formulaire ne vaut pas.
		r.rateLines = linesWithRatesNotValidAtDate(
			lines.map((l) => ({ vatRate: l.vatRate, vatCodeId: l.vatCodeId ?? null })),
			rates,
			{ codedToo: true },
		).map((i) => i + 1);
		r.keepOpen = true;
	}
	return r;
}
