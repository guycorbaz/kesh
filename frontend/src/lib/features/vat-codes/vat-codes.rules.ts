/**
 * Règles proposées par l'écran *Codes TVA* (Story tva1-1b, #394, AC-1) — **miroir exact**
 * du tableau de l'AC-4 de tva1-1a (`valider_code`, `VatCodeKind::form_boxes()`,
 * `crates/kesh-core/src/accounting/vat_codes.rs`). Le chiffre 200, total des
 * contre-prestations que le décompte calcule, n'est le chiffre d'aucun code (Story 81-6).
 *
 * ⚠️ **Forme imposée : la garde G31 de `crates/kesh-api/tests/textes_coherents.rs` lit ce
 * fichier** et l'égale aux règles du serveur, dans les deux sens. `VAT_CODE_RULES` : la
 * déclaration en début de ligne, **une entrée par ligne** de la forme
 * `{ kind: '<genre>', formBox: <chiffre ou null>, category: '<required|forbidden>' },`,
 * fermée par `];`, sans commentaire dans le bloc. `GENRES_A_PART_DEDUCTIBLE` : une liste
 * **sur une ligne**. Toute autre forme fait échouer la garde.
 *
 * Le serveur reste l'autorité : un refus montre son message.
 */

import type { VatCodeKind } from './vat-codes.types';

/** La catégorie de taux est exigée, ou interdite. */
export type CategoryRule = 'required' | 'forbidden';

/**
 * Une ligne du tableau : genre, chiffre (`null` : chiffre déduit du taux à la date — vente
 * imposable ; pour une acquisition, depuis la Story 83-4a, le chiffre de sa déduction, 400 ou
 * 405, celui de sa dette se déduisant toujours du taux), catégorie.
 */
export type VatCodeRule = {
	kind: VatCodeKind;
	formBox: number | null;
	category: CategoryRule;
};

/**
 * Le tableau de l'AC-4 de tva1-1a, une entrée par couple genre-chiffre admis. Story 81-1c
 * (AC-10, AC-13) : 235 pour les ventes (catégorie exigée), le 415 à catégorie exigée. Story
 * 83-4a (AC-12) : l'acquisition porte obligatoirement le chiffre de sa déduction, 400 ou 405.
 * Story 85-7a (registre C-0-17) : l'achat sans impôt préalable, sans chiffre ni catégorie.
 */
export const VAT_CODE_RULES: readonly VatCodeRule[] = [
	{ kind: 'sale', formBox: null, category: 'required' },
	{ kind: 'sale', formBox: 205, category: 'required' },
	{ kind: 'sale', formBox: 220, category: 'forbidden' },
	{ kind: 'sale', formBox: 221, category: 'forbidden' },
	{ kind: 'sale', formBox: 225, category: 'forbidden' },
	{ kind: 'sale', formBox: 230, category: 'forbidden' },
	{ kind: 'sale', formBox: 235, category: 'required' },
	{ kind: 'sale', formBox: 280, category: 'forbidden' },
	{ kind: 'purchase', formBox: 400, category: 'required' },
	{ kind: 'purchase', formBox: 405, category: 'required' },
	{ kind: 'purchase', formBox: null, category: 'forbidden' },
	{ kind: 'acquisition', formBox: 400, category: 'required' },
	{ kind: 'acquisition', formBox: 405, category: 'required' },
	{ kind: 'outside', formBox: 900, category: 'forbidden' },
	{ kind: 'outside', formBox: 910, category: 'forbidden' },
	{ kind: 'correction', formBox: 410, category: 'forbidden' },
	{ kind: 'correction', formBox: 415, category: 'required' },
	{ kind: 'correction', formBox: 420, category: 'forbidden' },
];

/** Les genres qui portent une part déductible autre que 100 (`valider_code`). */
export const GENRES_A_PART_DEDUCTIBLE: readonly VatCodeKind[] = ['purchase', 'acquisition'];

/**
 * Story 85-6b2 (AC-3, C-6b2-5) — l'attribut d'autoliquidation (`reverseCharge`, 85-6b1 AC-1) :
 * admis sur un code d'un de ces genres, à un de ces chiffres, sans catégorie de taux
 * (`autoliquidationAdmise`). Listes sur une ligne, égalées à `valider_code` par G31.
 */
export const GENRES_A_AUTOLIQUIDATION: readonly VatCodeKind[] = ['sale'];
export const CHIFFRES_A_AUTOLIQUIDATION: readonly number[] = [220, 221];

/**
 * Story 86-3b (AC-10) — le chiffre des **prestations exonérées** (exportations comprises) du
 * formulaire suisse. Miroir de `CHIFFRE_EXONEREES` de `kesh-core` (`accounting/vat_form.rs:66`) :
 * en TDFN et au taux forfaitaire, la ligne de base d'une vente qui porte ce chiffre peut porter une
 * activité (`activiteDExportationOfferte`).
 */
export const CHIFFRE_EXONEREES = 220;

/** La règle d'un couple genre-chiffre, ou `undefined` s'il n'est pas admis. */
export function ruleOf(kind: VatCodeKind, formBox: number | null): VatCodeRule | undefined {
	return VAT_CODE_RULES.find((r) => r.kind === kind && r.formBox === formBox);
}

/** Le couple genre-chiffre est-il admis ? */
export function isFormBoxAllowed(kind: VatCodeKind, formBox: number | null): boolean {
	return ruleOf(kind, formBox) !== undefined;
}

/** Catégorie exigée ou interdite pour ce couple ; `null` s'il n'est pas admis. */
export function categoryRule(kind: VatCodeKind, formBox: number | null): CategoryRule | null {
	return ruleOf(kind, formBox)?.category ?? null;
}

/**
 * Les chiffres proposés pour un genre, dans l'ordre du tableau, et la valeur courante,
 * toujours montrée (même hors tableau : un chiffre posé hors de l'écran).
 */
export function proposedFormBoxes(kind: VatCodeKind, current?: number | null): (number | null)[] {
	const proposes = VAT_CODE_RULES.filter((r) => r.kind === kind).map((r) => r.formBox);
	if (current !== undefined && !proposes.includes(current)) proposes.push(current);
	return proposes;
}

/**
 * Le genre porte-t-il une part déductible ? Avec le chiffre (Story 85-7a, revue de code P3,
 * LOW-4 ; G31 contrôle la table des règles par chiffre, non le corps de cette fonction, que Vitest couvre) : un code dont la catégorie est interdite — l'achat sans impôt préalable — n'a pas de
 * TVA à scinder, sa part reste 100 (`valider_code` refuse autre chose).
 */
export function hasDeductible(kind: VatCodeKind | '', formBox?: number | null): boolean {
	if (kind === '' || !GENRES_A_PART_DEDUCTIBLE.includes(kind)) return false;
	return formBox === undefined || categoryRule(kind, formBox) !== 'forbidden';
}

/**
 * Story 85-6b2 (AC-3) — l'attribut d'autoliquidation est-il admis pour ce genre et ce chiffre ?
 * Genre et chiffre des listes, et catégorie de taux interdite (une vente sans TVA suisse) :
 * le miroir de la condition de `valider_code`, que G31 contrôle par les deux listes.
 */
export function autoliquidationAdmise(kind: VatCodeKind | '', formBox: number | null): boolean {
	return (
		kind !== '' &&
		GENRES_A_AUTOLIQUIDATION.includes(kind) &&
		formBox !== null &&
		CHIFFRES_A_AUTOLIQUIDATION.includes(formBox) &&
		categoryRule(kind, formBox) === 'forbidden'
	);
}
