/**
 * Story 81-5a / 81-5b (C-5-27) — **le** prédicat d'affichage d'un champ « Code TVA » :
 * la colonne du formulaire d'écriture (81-5a) et le champ « Code TVA par défaut » de
 * l'écran des comptes (81-5b) l'emploient tous deux. Une seule règle ; ce qui diffère
 * d'un écran à l'autre est la **source** de chaque entrée, non la règle.
 *
 * Posé par la première des deux stories qui en a eu besoin (règle de C-5-26) ; l'autre
 * l'importe, ne le recopie pas.
 */

/**
 * L'inscription à la TVA, telle que l'écran la connaît :
 * - `registered` : inscrite (81-5b : au moins une inscription, de toute période ; 81-5a :
 *   statut de la date `subject` ou `year_not_set`) ;
 * - `not_registered` : non inscrite ;
 * - `unknown` : lecture en échec (le champ reste affiché : une société assujettie ne perd
 *   pas sa saisie codée sur un échec passager) ;
 * - `pending` : première lecture en vol (le champ attend son arrivée).
 */
export type VatRegistrationState = 'registered' | 'not_registered' | 'unknown' | 'pending';

export interface VatCodeFieldInputs {
	/** Une donnée affichée porte déjà un code (ligne relue, défaut du compte ouvert). */
	carriesCode: boolean;
	/** La liste des codes compte au moins un code actif. */
	hasActiveCode: boolean;
	registration: VatRegistrationState;
}

/**
 * Vrai si le champ du code s'affiche : toujours quand un code est déjà porté (pour le voir
 * et le retirer) ; sinon, s'il existe un code actif et que la société est inscrite, ou que
 * son inscription est illisible. Jamais pour une société non inscrite sans code porté, ni
 * tant que la première lecture de l'inscription est en vol.
 */
export function showVatCodeField({ carriesCode, hasActiveCode, registration }: VatCodeFieldInputs): boolean {
	if (carriesCode) return true;
	return hasActiveCode && (registration === 'registered' || registration === 'unknown');
}

/** Une période d'inscription (`registrations[]` de `GET /api/v1/vat-settings`). */
export interface VatRegistrationPeriod {
	registeredFrom: string;
	registeredTo: string | null;
}

/**
 * Les inscriptions lues, ou l'état de leur lecture : `'unknown'` (lecture en échec),
 * `'pending'` (lecture en vol).
 */
export type VatRegistrationsRead = readonly VatRegistrationPeriod[] | 'unknown' | 'pending';

/**
 * Story 82-5b (AC-2, C-82-5-38) — l'inscription d'une date, tirée des inscriptions lues **une
 * fois** (une revue d'exercice couvre des centaines de dates) : `registered` si une inscription
 * la couvre (`registeredFrom ≤ date`, `registeredTo` nul ou `≥ date` — le prédicat de
 * `status_at_on`, `kesh-db::repositories::vat_settings`), sinon `not_registered`. Une année non
 * réglée reste `registered`, comme `year_not_set` chez 81-5a. Dates `AAAA-MM-JJ`, comparées
 * comme chaînes. ⚠️ Prédicat recopié du serveur (limite de C-82-5-38).
 */
export function registrationAt(read: VatRegistrationsRead, date: string): VatRegistrationState {
	if (read === 'unknown' || read === 'pending') return read;
	return read.some((r) => r.registeredFrom <= date && (r.registeredTo === null || r.registeredTo >= date))
		? 'registered'
		: 'not_registered';
}

/**
 * Story 82-2b (AC-1) — l'inscription telle que `showVatCodeField` la lit, depuis le statut TVA
 * d'une date (`GET /vat-settings/status`) : `subject` ou `year_not_set` → `registered`,
 * `not_registered` → `not_registered`, échec → `unknown`, aucune réponse → `pending`.
 * Partagée par le formulaire d'écriture (`VatEntry`, 81-5a) et la fiche (82-2b).
 */
export function registrationOfStatus(
	state: 'ok' | 'error' | 'pending',
	status: { subject: boolean; reason: string | null } | null,
): VatRegistrationState {
	if (state === 'pending') return 'pending';
	if (state === 'error' || status === null) return 'unknown';
	return status.subject || status.reason === 'year_not_set' ? 'registered' : 'not_registered';
}
