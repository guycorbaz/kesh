/**
 * Story 86-4b (AC-8, AC-9, C-4b-11) — le rendu des refus `400 VAT_CODE_NOT_VALID_FOR_METHOD` à la
 * validation d'une facture datée d'une année en TDFN ou au taux forfaitaire (convenu), selon
 * `details.reason` (86-4c AC-2, AC-16) :
 *
 * - `activity_missing` (un code de vente imposable sans activité) — **selon le rôle** (charte VO7,
 *   Q-3-7 : un rôle ne voit pas ce qu'il ne peut faire) : l'Administrateur lit le chemin
 *   *Paramètres → Codes TVA*, ses deux noms liés (`/settings`, `/settings/vat-codes`) ; les autres
 *   rôles, de demander à l'administrateur le code qui manque, sans chemin ni lien. Aucun ne lit de
 *   donner une activité au code : la ligne l'emploie déjà, et un code employé n'en change plus ;
 * - `option_not_allowed` (une vente au chiffre de l'option) — **la même phrase pour tous**, sans lien :
 *   changer le code de la ligne est à la portée de qui saisit la facture. La phrase dit « la méthode
 *   de l'année » : le refus vaut aussi au taux forfaitaire, ce que le message du serveur ne dit pas.
 *
 * Toute autre raison (le rang 4 générique, sans `reason`, après la réinstallation du jeu suisse),
 * ou `details.vatCode` absent (serveur plus ancien) : `null`, l'écran garde `err.message` — rien ne
 * se perd. `texte` est la phrase en texte seul (le paragraphe d'erreur, la notification) ;
 * `segments`, la même en morceaux, les noms liés pour un rendu à liens. Aucune balise, aucune URL
 * dans une clé.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { SegmentDAvertissement } from '$lib/features/journal-entries/vat-entry-warnings';

/** Un refus tel que l'écran le lit (`ApiError` : code, message, details). */
export type RefusDeValidation = { code: string; message: string; details?: Record<string, unknown> | null };

/** Le rendu d'un refus de méthode : la phrase, et ses morceaux (noms liés pour l'Administrateur). */
export type RenduDuRefusDeMethode = { texte: string; segments: SegmentDAvertissement[] };

/** Les cibles des deux noms du chemin *Paramètres → Codes TVA*. */
const CIBLES_DU_CHEMIN: readonly string[] = ['/settings', '/settings/vat-codes'];

/** Le séparateur des noms du chemin, tel que l'écrit la clé du chemin dans les quatre locales. */
const SEPARATEUR_DU_CHEMIN = ' → ';

/** Un repère qui ne figure dans aucun texte, pour couper la phrase à l'endroit du chemin. */
const REPERE = '\u0000';

function cheminDesCodes(): string {
	return i18nMsg('invoices-validate-vat-codes-path', 'Paramètres → Codes TVA');
}

/** La phrase de l'Administrateur, le chemin rendu par `path`. */
function phraseAdministrateur(code: string, path: string): string {
	return i18nMsg(
		'invoices-validate-activity-missing-admin',
		'Le code TVA « { $code } » n’a pas d’activité, que la méthode de l’année exige pour une vente imposable. Choisissez sur la ligne un code d’activité ; au besoin, créez-le dans { $path }.',
		{ code, path },
	);
}

/** La phrase coupée à l'endroit du chemin, ses noms liés. */
function enMorceaux(code: string): SegmentDAvertissement[] {
	const brut = phraseAdministrateur(code, REPERE);
	const coupe = brut.indexOf(REPERE);
	if (coupe < 0) return [{ texte: brut }];
	const segments: SegmentDAvertissement[] = [];
	if (coupe > 0) segments.push({ texte: brut.slice(0, coupe) });
	cheminDesCodes()
		.split(SEPARATEUR_DU_CHEMIN)
		.forEach((nom, i) => {
			if (i > 0) segments.push({ texte: SEPARATEUR_DU_CHEMIN });
			segments.push(CIBLES_DU_CHEMIN[i] ? { texte: nom, href: CIBLES_DU_CHEMIN[i] } : { texte: nom });
		});
	const fin = brut.slice(coupe + REPERE.length);
	if (fin) segments.push({ texte: fin });
	return segments;
}

/**
 * Le rendu d'un refus de validation `VAT_CODE_NOT_VALID_FOR_METHOD` à raison de méthode, ou `null`
 * (l'écran garde `err.message`). `estAdmin` : le rôle Administrateur (le même dérivé que la page).
 */
export function refusDeMethodeALaValidation(err: RefusDeValidation, estAdmin: boolean): RenduDuRefusDeMethode | null {
	if (err.code !== 'VAT_CODE_NOT_VALID_FOR_METHOD') return null;
	const d = err.details && typeof err.details === 'object' ? err.details : {};
	const code = d.vatCode;
	if (typeof code !== 'string' || code === '') return null;
	if (d.reason === 'activity_missing') {
		if (estAdmin) return { texte: phraseAdministrateur(code, cheminDesCodes()), segments: enMorceaux(code) };
		const texte = i18nMsg(
			'invoices-validate-activity-missing-other',
			'Le code TVA « { $code } » n’a pas d’activité. Choisissez sur la ligne un code d’activité ; s’il manque, demandez à l’administrateur de le créer.',
			{ code },
		);
		return { texte, segments: [{ texte }] };
	}
	if (d.reason === 'option_not_allowed') {
		const texte = i18nMsg(
			'invoices-validate-option-not-allowed',
			'Le code TVA « { $code } » est une vente imposée par option, que Kesh n’admet pas sous la méthode de l’année ; choisissez un code sans option.',
			{ code },
		);
		return { texte, segments: [{ texte }] };
	}
	return null;
}
