/**
 * Helpers de notification harmonisés au-dessus de `svelte-sonner`.
 *
 * Story 3.5 : wrapper minimaliste qui standardise les durées et fournit
 * un point d'entrée unique pour les futures évolutions (changement de
 * lib, ajout d'actions par défaut, etc.).
 *
 * **Convention d'usage** : le nouveau code 3.5+ utilise ces helpers.
 * Les call sites existants (stories 3.2/3.3/3.4) continuent d'utiliser
 * `toast.*` directement — pas de refactor forcé.
 *
 * **Les erreurs sont durables (Story 98-7, #1893)** : {@link configurerToastErreur},
 * appelée une fois au chargement de `routes/+layout.svelte`, enveloppe
 * `toast.error` de la bibliothèque. Tout appel à `toast.error` — par
 * `notifyError`, par `notifyMissingFiscalYearOrFallback` ou directement —
 * reste donc à l'écran jusqu'à fermeture, avec un bouton Fermer. Les
 * réussites, informations et avertissements gardent leur durée.
 *
 * **Un clic sur un bouton efface les erreurs affichées (Q7, variante A, Guy, 2026-12-11)** :
 * un toast d'erreur durable en bas à droite peut recouvrir le bouton « Valider » ou
 * « Enregistrer » sur un petit écran. {@link configurerToastErreur} pose donc, sur `document`
 * et en phase de capture, un écouteur `click` : si la cible est (dans) un bouton
 * (`button`, `[role="button"]`, `input[type=submit|button]`) qui n'est pas dans le toaster
 * (`[data-sonner-toaster]`, croix de fermeture et boutons d'action compris), il ferme tous les
 * toasts d'erreur actifs avant que le gestionnaire du bouton ne s'exécute : l'erreur est
 * dépassée, et s'il en reste une, un nouveau toast la dit. Les réussites et avertissements ne
 * sont pas touchés. **Pas d'écouteur `submit`** : la touche Entrée dans un formulaire qui a un
 * bouton d'envoi déclenche, par la soumission implicite de la spécification HTML, un `click`
 * synthétique sur ce bouton ; un seul écouteur suffit, et il évite qu'un `submit` suivant le
 * `click` n'efface une erreur émise par le gestionnaire de ce clic.
 * **Angle mort assumé** : une action sans clic (raccourci clavier, Entrée dans un formulaire
 * sans bouton d'envoi) n'efface rien.
 * **Réémission après fermeture** : un toast fermé par `toast.dismiss` reste ~200 ms dans l'état de
 * la bibliothèque, marqué `dismiss: true`, puis est retiré **par son `id`**. Un nouveau toast de même
 * `id` émis dans ce délai serait donc une mise à jour du toast fermé (qui resterait invisible) puis
 * retiré avec lui. L'écouteur de clic incrémente donc `generationClic`, qui entre dans l'`id` calculé
 * : la même erreur réémise après le clic reçoit un `id` neuf et s'affiche, quel que soit le délai.
 */

import { goto } from '$app/navigation';
import { toast } from 'svelte-sonner';

import type { ApiError } from '$lib/shared/types/api';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/** Durée par défaut pour les notifications succès/info (ms). */
const DEFAULT_DURATION = 4000;

/** Durée des avertissements (plus visibles que les réussites). */
const WARNING_DURATION = 6000;

/** Marque posée sur la fonction enveloppe : le témoin d'idempotence vit sur l'objet `toast`. */
const TEMOIN_ENVELOPPE = Symbol.for('kesh.toast.error.enveloppe');

type ToastError = typeof toast.error;
type ToastErrorOptions = Parameters<ToastError>[1];

/**
 * Génération des `id` calculés : incrémentée à chaque clic qui ferme des erreurs, pour qu'une
 * erreur réémise ensuite n'hérite pas de l'`id` d'un toast fermé encore présent ~200 ms.
 */
let generationClic = 0;

/** Empreinte stable (djb2) du message et de la description : l'`id` du toast d'erreur. */
function empreinte(message: unknown, description: unknown): string {
	const texte = `${String(message)}\u0000${typeof description === 'string' ? description : ''}`;
	let h = 5381;
	for (let i = 0; i < texte.length; i++) {
		h = ((h << 5) + h + texte.charCodeAt(i)) | 0;
	}
	return `erreur-${(h >>> 0).toString(36)}-${generationClic}`;
}

/**
 * Rend durables les toasts d'erreur (Story 98-7, #1893, WCAG 2.2.1 / 4.1.3).
 *
 * Enveloppe `toast.error` : sauf si l'appelant les a posés lui-même, ajoute
 * `duration: Infinity`, `closeButton: true`, `important: true` (le toast porte
 * `aria-live="assertive"`) et un `id` calculé du texte. Si un toast actif porte
 * déjà cet `id`, la bibliothèque n'est **pas** rappelée : une mise à jour
 * relancerait la minuterie à `Infinity`, c'est-à-dire 0 ms, et le toast
 * disparaîtrait. **Conséquence** : un `toast.loading` suivi d'un `toast.error`
 * sous le même `id` n'affiche jamais l'erreur, car l'enveloppe rend l'`id` sans
 * rappeler la bibliothèque et le message est perdu. D'où l'interdiction, hors de
 * l'enveloppe, de l'appel nu, de `loading`, de `custom` (qui accepte
 * `type: 'error'`) et de `promise` (garde `toast-erreur-enveloppe.test.ts`).
 * Idempotente : le témoin est posé sur la fonction enveloppe,
 * qui vit dans l'objet `toast` (le rechargement à chaud réexécute le module,
 * non l'objet de la bibliothèque).
 */
export function configurerToastErreur(): void {
	const courant = toast.error as ToastError & { [TEMOIN_ENVELOPPE]?: true };
	if (courant[TEMOIN_ENVELOPPE]) return;
	const original = courant;

	const enveloppe = ((message, data?: ToastErrorOptions) => {
		const options = { ...data } as NonNullable<ToastErrorOptions>;
		if (options.id === undefined) options.id = empreinte(message, options.description);
		// Un toast actif de même `id` (calculé ou fourni) : ne pas rappeler la bibliothèque.
		if (toast.getActiveToasts().some((t) => t.id === options.id)) return options.id;
		if (options.duration === undefined) options.duration = Number.POSITIVE_INFINITY;
		if (options.closeButton === undefined) options.closeButton = true;
		if (options.important === undefined) options.important = true;
		return original(message, options);
	}) as ToastError & { [TEMOIN_ENVELOPPE]?: true };
	enveloppe[TEMOIN_ENVELOPPE] = true;
	toast.error = enveloppe;
	// Idempotent comme l'enveloppe : on n'arrive ici qu'une fois par objet `toast`.
	if (typeof document !== 'undefined') {
		document.addEventListener('click', effacerErreursAuClic, { capture: true });
	}
}

/** Sélecteur des éléments qui comptent comme un bouton (Q7). */
const SELECTEUR_BOUTON = 'button, [role="button"], input[type="submit"], input[type="button"]';

/**
 * Écouteur `click` (capture, Q7) : ferme les toasts d'erreur actifs si la cible est un bouton
 * hors du toaster ; ne touche à aucun autre type de toast.
 */
function effacerErreursAuClic(event: Event): void {
	const cible = event.target;
	if (!(cible instanceof Element)) return;
	if (!cible.closest(SELECTEUR_BOUTON)) return;
	if (cible.closest('[data-sonner-toaster]')) return;
	for (const t of toast.getActiveToasts()) {
		if (t.type === 'error') {
			toast.dismiss(t.id);
			// `id` neuf pour toute réémission : l'ancien toast est retiré par `id` à la fin de sa sortie.
			generationClic++;
		}
	}
}

/**
 * Notification de succès (toast vert). Durée : 4 secondes.
 *
 * @param message - Titre principal du toast
 * @param description - Détails optionnels affichés sous le titre
 */
export function notifySuccess(message: string, description?: string): void {
	toast.success(message, { description, duration: DEFAULT_DURATION });
}

/**
 * Notification informative (toast neutre). Durée : 4 secondes.
 */
export function notifyInfo(message: string, description?: string): void {
	toast.info(message, { description, duration: DEFAULT_DURATION });
}

/**
 * Notification d'avertissement (toast orange). Durée : 6 secondes (plus visible).
 *
 * Usage prévu pour les opérations partielles : import bancaire avec
 * lignes ignorées, doublon détecté, etc. Pas de callsite en v0.1 (story
 * 3.5) — helper préparatoire pour les stories 6.x (import bancaire).
 */
export function notifyWarning(message: string, description?: string): void {
	toast.warning(message, { description, duration: WARNING_DURATION });
}

/**
 * Notification d'erreur (toast d'erreur). Reste affichée jusqu'à fermeture
 * (réglage posé par {@link configurerToastErreur}).
 */
export function notifyError(message: string, description?: string): void {
	toast.error(message, { description });
}

/**
 * Codes d'erreur backend signalant qu'aucun exercice comptable ouvert ne couvre
 * la date demandée (Story 3.7 AC #22). Voir backend `errors.rs:472-478`,
 * `errors.rs:326-338` et `journal_entries::create`.
 *
 * Code Review Pass 1 F5 — `FISCAL_YEAR_CLOSED` est sémantiquement distinct
 * (l'exercice **existe** mais est clos) ; on affiche un message dédié au
 * lieu du « Créez d'abord » trompeur.
 */
const FY_MISSING_CODES = ['FISCAL_YEAR_INVALID', 'NO_FISCAL_YEAR'] as const;
const FY_CLOSED_CODE = 'FISCAL_YEAR_CLOSED';

/**
 * Helper centralisé pour le toast actionnable lié aux erreurs d'exercice
 * comptable (Story 3.7 AC #22). Différencie deux cas :
 *
 * - `FISCAL_YEAR_INVALID` / `NO_FISCAL_YEAR` → « Créez d'abord un exercice » +
 *   bouton « Ouvrir Paramètres ».
 * - `FISCAL_YEAR_CLOSED` (Pass 1 F5) → « L'exercice qui couvre cette date est
 *   clôturé. Vérifiez la date ou consultez vos exercices. » + bouton
 *   « Ouvrir Paramètres » (en lecture seulement — on ne peut pas créer
 *   un exercice qui chevaucherait l'existant).
 *
 * Utilisation :
 * ```ts
 * try { await validateInvoice(id); }
 * catch (err) {
 *   if (isApiError(err) && notifyMissingFiscalYearOrFallback(err)) return;
 *   notifyError(err.message);
 * }
 * ```
 *
 * @returns `true` si le code d'erreur correspond et que le toast a été
 *   affiché (le caller peut alors skip son handler par défaut).
 *   `false` sinon — le caller continue son handler.
 */
export function notifyMissingFiscalYearOrFallback(err: ApiError): boolean {
	const isMissing = (FY_MISSING_CODES as readonly string[]).includes(err.code);
	const isClosed = err.code === FY_CLOSED_CODE;
	if (!isMissing && !isClosed) return false;

	const message = isClosed
		? i18nMsg(
				'error-fiscal-year-closed-for-date',
				"L'exercice qui couvre cette date est clôturé. Vérifiez la date saisie ou consultez vos exercices."
			)
		: i18nMsg(
				'error-fiscal-year-missing',
				"Créez d'abord un exercice comptable dans Paramètres → Exercices comptables"
			);

	toast.error(message, {
		action: {
			label: i18nMsg('go-to-settings', 'Ouvrir Paramètres'),
			onClick: () => {
				void goto('/settings/fiscal-years');
			}
		}
	});
	return true;
}
