/**
 * La validation du formulaire des comptes analytiques (Story 98-5, #1977, C-4) : fonction pure, sans
 * I/O, qui rend TOUTES les erreurs d'un coup, dans l'ordre de l'écran (Code, Nom, Description, Parent,
 * Début, Fin). Elle reprend les règles que le serveur applique (`routes/projects.rs`), aux mots près :
 * les phrases des refus du manuel ne changent pas.
 *
 * Le serveur ne nomme pas le champ (aucun changement d'API) : c'est le client qui le déduit, par
 * `classerRefusServeur`, à partir du seul CODE d'erreur — jamais du texte du message.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { isApiError } from '$lib/shared/utils/api-error';
import { REPLI_ERR_DATE_FORMAT } from '$lib/shared/utils/swiss-date-parse';

/** Les champs du formulaire, dans l'ordre de l'écran. */
export type ChampCompte = 'code' | 'name' | 'description' | 'parent' | 'start' | 'end';

/** Les valeurs saisies. */
export interface ValeursCompte {
	code: string;
	name: string;
	description: string;
	parentId: number | null;
	startDate: string;
	endDate: string;
	/** Le texte du champ Début n'est pas une date (Story 98-6) : `startDate` garde alors sa dernière valeur. */
	startInvalide?: boolean;
	/** Idem pour Fin. */
	endInvalide?: boolean;
}

/** Longueur maximale du code, comptée en points de code comme le serveur (`code VARCHAR(32)`). */
export const CODE_MAX = 32;
/** Longueur maximale du nom (`name VARCHAR(150)`). */
export const NAME_MAX = 150;

/** Le nombre de points de code (un « é » ou un emoji compte un), comme `chars().count()` côté serveur. */
const longueur = (s: string): number => [...s].length;

/**
 * Valide les valeurs saisies. L'objet rendu ne contient que les champs en erreur, dans l'ordre de
 * l'écran. Le `trim` précède le décompte ; rien n'est coupé (le texte saisi reste entier).
 */
export function validateProjectForm(v: ValeursCompte): { errors: Partial<Record<ChampCompte, string>> } {
	const errors: Partial<Record<ChampCompte, string>> = {};
	const code = v.code.trim();
	const name = v.name.trim();
	if (!code) {
		errors.code = i18nMsg('projects-err-code', 'Le code du compte analytique est requis.');
	} else if (longueur(code) > CODE_MAX) {
		errors.code = i18nMsg('projects-err-code-too-long', 'Le code du compte analytique dépasse 32 caractères.');
	}
	if (!name) {
		errors.name = i18nMsg('projects-err-name', 'Le nom du compte analytique est requis.');
	} else if (longueur(name) > NAME_MAX) {
		errors.name = i18nMsg('projects-err-name-too-long', 'Le nom du compte analytique dépasse 150 caractères.');
	}
	// Un texte de date illisible (98-6) : le message de format, sous le champ fautif. Il prend la place de
	// « postérieure » : la comparaison ne se juge que si les deux dates sont lisibles (C-9), puisque `startDate`
	// ou `endDate` y garderait une valeur que l'écran ne montre plus.
	if (v.startInvalide) errors.start = i18nMsg('common-err-date-format', REPLI_ERR_DATE_FORMAT);
	if (v.endInvalide) errors.end = i18nMsg('common-err-date-format', REPLI_ERR_DATE_FORMAT);
	// Dates ISO `AAAA-MM-JJ` : la comparaison de chaînes est exacte jusqu'à quatre chiffres d'année.
	if (!v.startInvalide && !v.endInvalide && v.startDate && v.endDate && v.startDate > v.endDate) {
		errors.end = i18nMsg('projects-err-dates', 'La date de début est postérieure à la date de fin.');
	}
	return { errors };
}

/**
 * Où afficher un refus du serveur. Ne dépend que du CODE d'erreur (jamais du seul statut, ni du texte) :
 * un `409 RESOURCE_CONFLICT` est un doublon de code ; un `400 VALIDATION_ERROR` avec un parent choisi
 * est un refus de hiérarchie (les contrôles de longueur, de vide et de dates sont faits avant) ; tout le
 * reste — réseau, 500, 409 de version, 422 en texte (`UNKNOWN_ERROR`, #950) — est un message de
 * formulaire, en tête du panneau.
 */
export function classerRefusServeur(
	erreur: unknown,
	ctx: { parentChoisi: boolean },
): { champ: 'code' | 'parent' } | { formulaire: true } {
	if (isApiError(erreur)) {
		if (erreur.status === 409 && erreur.code === 'RESOURCE_CONFLICT') return { champ: 'code' };
		if (erreur.status === 400 && erreur.code === 'VALIDATION_ERROR' && ctx.parentChoisi) {
			return { champ: 'parent' };
		}
	}
	return { formulaire: true };
}
