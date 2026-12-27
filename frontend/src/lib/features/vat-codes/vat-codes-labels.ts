/**
 * Libellés de l'écran *Codes TVA* (Story tva1-1b, #394, AC-2) — patron de
 * `bank-import/manual-statement-reason-label.ts`.
 *
 * ⚠️ **Forme imposée : la garde G32 de `crates/kesh-api/tests/textes_coherents.rs` lit ce
 * fichier** et égale les clés de chaque table, dans les deux sens, aux ensembles fermés du
 * serveur : `VatCodeKind::ALL` et les chiffres de `form_boxes()` (sans 200, total que le
 * décompte calcule, Story 81-6). Un seul objet par table, `export const … = {` … `};`,
 * **une entrée par ligne**, clé littérale en début de ligne, repli compris, **aucun
 * commentaire dans le bloc**. Le suffixe de clé d'une valeur à trait bas s'écrit à tirets.
 * Les méthodes de décompte ont leur assistant partagé, `vatMethodLabel`
 * (`lib/shared/utils/vat-method-label.ts`, Story 81-6), commun aux réglages.
 *
 * Exportées aussi pour `i18n-keys.test.ts` (cardinalités des familles `vat-codes-kind-` et
 * `vat-codes-box-` de `MOTIFS_DYNAMIQUES`) : toute entrée ajoutée ici l'est aussi dans
 * `MOTIFS_DYNAMIQUES` et dans les quatre catalogues.
 *
 * Les chiffres sont libellés d'après l'objet des chiffres de l'eCH-0217.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { isFormBoxAllowed } from './vat-codes.rules';
import type { SwissSetSkipReason } from './vat-codes.types';

/** Genre → `[suffixe de clé, repli français]`. */
export const VAT_CODE_KIND_LABELS: Record<string, [string, string]> = {
	sale: ['sale', 'Ventes'],
	purchase: ['purchase', 'Impôt préalable'],
	acquisition: ['acquisition', 'Acquisitions'],
	outside: ['outside', 'Hors champ'],
	correction: ['correction', 'Corrections'],
};

/** Chiffre du formulaire → `[suffixe de clé, repli français]`. */
export const VAT_CODE_FORM_BOX_LABELS: Record<string, [string, string]> = {
	205: ['205', 'Prestations pour lesquelles il a été opté'],
	220: ['220', 'Prestations exonérées (art. 23 et 107 LTVA, exportations comprises)'],
	221: ['221', "Prestations fournies à l'étranger"],
	225: ['225', 'Procédure de déclaration'],
	230: ['230', 'Prestations exclues'],
	235: ['235', 'Diminutions de la contre-prestation'],
	280: ['280', 'Divers'],
	400: ['400', 'Impôt préalable sur le matériel et les prestations'],
	405: ['405', 'Impôt préalable sur les investissements'],
	410: ['410', "Dégrèvement ultérieur de l'impôt préalable"],
	415: ['415', "Corrections de l'impôt préalable"],
	420: ['420', "Réductions de la déduction de l'impôt préalable"],
	900: ['900', 'Subventions'],
	910: ['910', 'Dons, dividendes, dédommagements'],
};

/** Libellé traduit d'un genre ; le genre brut s'il est inconnu. */
export function kindLabel(kind: string): string {
	const entry = VAT_CODE_KIND_LABELS[kind];
	if (entry) return i18nMsg(`vat-codes-kind-${entry[0]}`, entry[1]);
	return kind;
}

/** Objet traduit d'un chiffre du formulaire ; le chiffre seul s'il est inconnu. */
export function formBoxLabel(formBox: number): string {
	const entry = VAT_CODE_FORM_BOX_LABELS[String(formBox)];
	if (entry) return i18nMsg(`vat-codes-box-${entry[0]}`, entry[1]);
	return String(formBox);
}

/**
 * Libellé d'un code : la clé du jeu (`vat-code-std-…`) résolue, un texte libre tel quel.
 * ⚠️ **Le seul site de l'écran** — liste et préremplissage du dialogue l'emploient : la clé
 * vient de la colonne `vat_codes.label`, ce site est à l'inventaire des non résolus de
 * `i18n-keys.test.ts`.
 */
export function codeLabel(c: { label: string }): string {
	return i18nMsg(c.label, c.label);
}

/** Le préfixe des clés de libellé des codes du jeu suisse (`vat-code-std-…`). */
const PREFIXE_DU_JEU = 'vat-code-std-';

/** Le suffixe de la clé de description d'un code du jeu (`…-description`, choix C-1c-19). */
const SUFFIXE_DE_DESCRIPTION = '-description';

/**
 * Description d'un code du jeu (Story 81-1c, AC-13, C-1c-19) : la clé
 * `vat-code-std-<code>-description` de son libellé, résolue ; `null` pour un texte libre, qui
 * n'a pas de description, ou une clé sans description au catalogue. ⚠️ Second site non résolu
 * de l'écran (clé composée depuis `vat_codes.label`), à l'inventaire de `i18n-keys.test.ts`.
 */
export function codeDescription(c: { label: string }): string | null {
	if (!c.label.startsWith(PREFIXE_DU_JEU)) return null;
	const cle = c.label + SUFFIXE_DE_DESCRIPTION;
	const texte = i18nMsg(cle, '');
	return texte === '' ? null : texte;
}

/**
 * Le chiffre d'un code dans la liste (Story 81-1c, AC-13) : le chiffre posé et son objet ; un
 * chiffre déduit du taux, avec sa valeur à la date demandée (`atDate`, `GET /vat-codes?date=`)
 * — « déduit du taux (303 aujourd'hui) » ; sans valeur à la date, « déduit du taux à la date ».
 *
 * Story 83-4a (AC-16) — une acquisition montre le chiffre de sa dette à la date **et** celui de
 * sa déduction (son `formBox`, 400 ou 405) : « 383 aujourd'hui, déduction au 405 », ou, sans
 * chiffre à la date, « chiffre déduit du taux à la date, déduction au 405 ». Une acquisition
 * antérieure dont le chiffre posé est absent ou hors règle (383 posé par SQL) s'affiche comme un
 * chiffre déduit du taux, sans déduction nommée : son chiffre posé n'est pas celui du code.
 */
export function formBoxDisplay(c: {
	kind: string;
	formBox: number | null;
	atDate?: { formBox: number | null } | null;
}): string {
	const aujourdhui = c.atDate?.formBox ?? null;
	if (c.kind === 'acquisition') {
		const deduction = c.formBox !== null && isFormBoxAllowed('acquisition', c.formBox) ? c.formBox : null;
		if (deduction !== null) {
			return aujourdhui !== null
				? i18nMsg('vat-codes-form-box-acquisition', '{ $box } aujourd’hui, déduction au { $deduction }', {
						box: aujourdhui,
						deduction,
					})
				: i18nMsg(
						'vat-codes-form-box-acquisition-by-rate',
						'chiffre déduit du taux à la date, déduction au { $deduction }',
						{ deduction },
					);
		}
	} else if (c.formBox !== null) {
		return `${c.formBox} — ${formBoxLabel(c.formBox)}`;
	} else if (c.kind === 'purchase') {
		return absentFormBoxLabel('purchase');
	}
	if (aujourdhui !== null) {
		return i18nMsg('vat-codes-form-box-derived-today', 'déduit du taux ({ $box } aujourd’hui)', {
			box: aujourdhui,
		});
	}
	return absentFormBoxLabel(c.kind);
}

/**
 * Le libellé d'un chiffre absent : pour une vente, le chiffre se déduit du taux à la date ;
 * pour un achat (Story 85-7a, registre C-0-17), l'achat sans impôt préalable ne compte à
 * aucun chiffre. Lu par le genre, jamais par le nom d'un code.
 */
export function absentFormBoxLabel(kind: string): string {
	return kind === 'purchase'
		? i18nMsg('vat-codes-form-box-none', 'aucun chiffre (sans impôt préalable)')
		: i18nMsg('vat-codes-form-box-by-rate', 'chiffre déduit du taux à la date');
}

/** Raison d'un taux ignoré par l'installation du jeu ; la raison brute si elle est inconnue. */
export function skipReasonLabel(reason: SwissSetSkipReason | string): string {
	if (reason === 'exists') return i18nMsg('vat-codes-report-reason-exists', 'déjà présent');
	if (reason === 'overlap') {
		return i18nMsg(
			'vat-codes-report-reason-overlap',
			'un taux actif de la catégorie couvre déjà la période',
		);
	}
	return reason;
}
