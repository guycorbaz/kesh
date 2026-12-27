/**
 * Story 85-6b2 (AC-1, AC-2, C-6b-10) — la case « autoliquidation par le preneur » d'une facture,
 * côté écran : le **miroir** de la règle de proposition du serveur (`proposer_autoliquidation`,
 * `kesh-core/src/accounting/mentions_tva.rs`, Story 85-6b1), tenu égal à lui par la table de
 * vecteurs commune `crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json` (que Rust lit
 * aussi), et les règles d'affichage de la case, de sa note, de son lien et de la ligne de la fiche.
 *
 * - Le miroir ne sert qu'à l'affichage pendant la saisie ; le serveur reste la source à
 *   l'enregistrement et à la validation (il calcule `reverseChargeProposed` et fige la case).
 * - **Générique** : la règle ne lit que l'attribut `reverseCharge` du code reçu de l'API, jamais
 *   un nom de code ; le chiffre est porté pour la forme des vecteurs, il ne décide rien.
 * - Pays comparé exactement (code ISO alpha-2) ; numéro blanc = absent (C-6b1-4).
 */

import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

/**
 * Le territoire TVA de l'Union européenne : les vingt-sept États **et Monaco** (`MC`, rattaché au
 * territoire TVA français), ni l'île de Man ni les territoires exclus — miroir de la constante
 * de même nom de `kesh-core` (85-6b1), égalée par le Vitest à la liste `territoireTvaUe` des
 * vecteurs communs.
 */
export const TERRITOIRE_TVA_DE_L_UE: readonly string[] = [
	'AT', 'BE', 'BG', 'CY', 'CZ', 'DE', 'DK', 'EE', 'ES', 'FI', 'FR', 'GR', 'HR', 'HU', 'IE', 'IT',
	'LT', 'LU', 'LV', 'MC', 'MT', 'NL', 'PL', 'PT', 'RO', 'SE', 'SI', 'SK',
];

/**
 * Le code d'une ligne chiffrée tel que la proposition le lit — la forme des vecteurs communs
 * (`{ genre, chiffre, attribut }`), pour que le Vitest leur passe chaque cas tel quel.
 */
export type CodeDAutoliquidation = {
	/** Le genre du code (`VatCodeKind`). */
	genre: string;
	/** Le chiffre posé du code, ou `null`. */
	chiffre: number | null;
	/** L'attribut d'autoliquidation du code (`reverseCharge`). */
	attribut: boolean;
};

/** Le numéro TVA est-il présent ? Absent, vide ou blanc : non. */
function numeroPresent(numero: string | null | undefined): boolean {
	return typeof numero === 'string' && numero.trim() !== '';
}

/**
 * **La** règle de proposition de la case (miroir de `proposer_autoliquidation`) : vraie si et
 * seulement si un code des lignes porte l'attribut, le pays du client est dans
 * [`TERRITOIRE_TVA_DE_L_UE`] et son numéro TVA est présent et non blanc. Pays inconnu : faux.
 */
export function proposerAutoliquidation(
	codes: readonly CodeDAutoliquidation[],
	pays: string | null | undefined,
	numero: string | null | undefined,
): boolean {
	return (
		codes.some((c) => c.attribut) &&
		typeof pays === 'string' &&
		TERRITOIRE_TVA_DE_L_UE.includes(pays) &&
		numeroPresent(numero)
	);
}

/**
 * Les codes des lignes chiffrées qui en portent un, lus dans la liste des codes (`kind`,
 * `formBox`, `reverseCharge ?? false`) ; `null` si un identifiant manque à la liste — un code
 * non résolu n'est jamais « sans attribut » (validation P3, L1).
 */
export function codesDesLignes(
	identifiants: readonly number[],
	liste: readonly VatCodeResponse[],
): CodeDAutoliquidation[] | null {
	const codes: CodeDAutoliquidation[] = [];
	for (const id of identifiants) {
		const code = liste.find((c) => c.id === id);
		if (!code) return null;
		codes.push({ genre: code.kind, chiffre: code.formBox, attribut: code.reverseCharge ?? false });
	}
	return codes;
}

/**
 * La note « proposée d'après le code et le client » : seulement quand la case suit la proposition
 * (`choix === null`) et que la proposition est positive (C-6b2-9).
 */
export function noteProposeeVisible(choix: boolean | null, proposee: boolean): boolean {
	return choix === null && proposee;
}

/**
 * Le lien « Revenir à la proposition » : seulement quand il changerait la case — un choix posé
 * qui s'écarte de la proposition (C-6b2-11).
 */
export function lienRetourVisible(choix: boolean | null, proposee: boolean): boolean {
	return choix !== null && choix !== proposee;
}

/** La ligne de la fiche : « oui », « oui (proposée) », « non », ou aucune. */
export type LigneDeFiche = 'yes' | 'yes-proposed' | 'no' | null;

/**
 * Story 85-6b2 (AC-2, C-6b2-8, C-6b2-9, C-6b2-11) — la ligne « Autoliquidation par le preneur » de
 * la fiche d'une facture :
 * - facture qui n'est plus un brouillon : « oui » si la case figée est cochée, rien sinon ;
 * - brouillon : « oui » pour un choix `true` ; « non » pour un choix `false` **seulement si** une
 *   proposition positive a été reçue (l'utilisateur l'a écartée) ; sans choix, « oui (proposée) »
 *   si la proposition reçue est vraie ; rien sinon — l'écran n'affirme pas une proposition qu'il
 *   n'a pas reçue (`reverseChargeProposed` absent).
 */
export function ligneDeFiche(facture: {
	status: string;
	reverseCharge?: boolean | null;
	reverseChargeProposed?: boolean;
}): LigneDeFiche {
	if (facture.status !== 'draft') return facture.reverseCharge === true ? 'yes' : null;
	const proposee = facture.reverseChargeProposed === true;
	if (facture.reverseCharge === true) return 'yes';
	if (facture.reverseCharge === false) return proposee ? 'no' : null;
	return proposee ? 'yes-proposed' : null;
}
