/**
 * Story 86-2 (AC-12, C-2-15) — les textes des refus et des avertissements de l'écran des
 * activités, traduits par `i18nMsg` (repli français).
 *
 * ⚠️ **Forme imposée** (celle de G28, `vat-settings-labels.ts`) : un seul objet par table, **une
 * entrée par ligne**, clé littérale en début de ligne, repli compris, et **aucun commentaire dans
 * le bloc**. `vat-activities-labels.test.ts` fige les codes exacts et leurs clés dans les quatre
 * catalogues (C-2-16 : pas de garde Rust, 86-1b n'expose aucune liste close).
 *
 * - Refus : les quatre dont le texte dépend de l'écran. `VAT_ACTIVITY_INVALID` et
 *   `VAT_NET_RATE_INVALID` portent plusieurs raisons que le serveur dit déjà en quatre langues :
 *   leur message est celui du serveur (repli de `refusalText`).
 * - Avertissements : `VAT_NET_RATE_METHOD_MISMATCH` de la route des taux nets ; 86-3 y ajoute
 *   ses deux avertissements annuels, 86-5a2 `VAT_NET_RATE_CHANGED_AFTER_FILING`. Un code inconnu
 *   de la table s'affiche tel quel, jamais comme un refus.
 */

import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { isApiError } from '$lib/shared/utils/api-error';
import { errorMessageOf } from '$lib/shared/utils/error-message';
import { formatSwissRate } from '$lib/shared/utils/amount-format';
import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
import type {
	NetRateWarning,
	VatActivityShares,
	VatActivitySharesResponse,
	VatShareWarning,
} from './vat-activities.types';

/** Code de refus → `[suffixe de clé, repli français]`. */
export const VAT_ACTIVITIES_REFUSAL_LABELS: Record<string, [string, string]> = {
	VAT_ACTIVITY_DUPLICATE: ['activity-duplicate', 'Ce numéro d’activité est déjà pris.'],
	VAT_ACTIVITY_NOT_FOUND: ['activity-not-found', 'Cette activité n’existe plus ; la liste a été relue.'],
	VAT_ACTIVITY_IN_USE: ['activity-in-use', 'Cette activité est employée par un code TVA ou une ligne d’écriture : elle ne se supprime pas et son numéro ne change pas ; elle se désactive.'],
	VAT_NET_RATE_TECHNICAL_MISMATCH: ['net-rate-technical-mismatch', 'Le code technique de cette activité impose le taux de la norme, { $expectedRate } %.'],
};

/** Code d'avertissement → `[suffixe de clé, repli français]`. */
export const VAT_ACTIVITIES_WARNING_LABELS: Record<string, [string, string]> = {
	VAT_NET_RATE_METHOD_MISMATCH: ['net-rate-method-mismatch', 'Année { $year } : ce taux est de la méthode { $method }, l’année est réglée en { $yearMethod }.'],
	VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD: ['share-above-threshold', 'L’activité { $activity } a dépassé { $threshold } % de votre chiffre d’affaires pendant { $periods } années civiles de suite ({ $first } à { $last }) sans taux propre : vous devez demander ce taux dans votre décompte dès le 1.1.{ $from } (art. 86 al. 1 OTVA ; Info TVA 12, ch. 15.4).'],
	VAT_NET_RATE_LAPSED: ['net-rate-lapsed', 'L’activité { $activity } n’a pas dépassé { $threshold } % de votre chiffre d’affaires pendant { $periods } années civiles de suite ({ $first } à { $last }) : son taux propre n’est plus autorisé dès le 1.1.{ $from } (art. 86 al. 4 OTVA). Vous devez l’annoncer à l’AFC ; Kesh ne modifie pas vos taux.'],
	VAT_NET_RATE_CHANGED_AFTER_FILING: ['net-rate-changed-after-filing', 'Année { $year } : un décompte déposé compte déjà ce taux. Il reste tel que déposé ; l’écart se reprend par un rectificatif ou à la concordance annuelle.'],
};

/** Un taux reçu en chaîne décimale, écrit selon la locale (le « % » est au gabarit). */
function taux(valeur: unknown): string {
	if (typeof valeur !== 'string') return '';
	try {
		return formatSwissRate(valeur, i18nLocale());
	} catch {
		return valeur;
	}
}

/**
 * Le texte d'un refus de l'API : le libellé traduit de son code s'il est à la table, sinon le
 * message du serveur (`VALIDATION_ERROR`, `VAT_*_INVALID`, `OPTIMISTIC_LOCK_CONFLICT`…).
 */
export function refusalText(err: unknown): string {
	if (isApiError(err)) {
		const entry = VAT_ACTIVITIES_REFUSAL_LABELS[err.code];
		if (entry) {
			return i18nMsg(`vat-activities-refusal-${entry[0]}`, entry[1], {
				expectedRate: taux(err.details?.expectedRate),
			});
		}
	}
	return errorMessageOf(err);
}

/** Le texte d'un avertissement, ses paramètres rendus (méthodes libellées) ; code brut si inconnu. */
export function warningText(w: NetRateWarning): string {
	const entry = VAT_ACTIVITIES_WARNING_LABELS[w.code];
	if (!entry) return w.code;
	const args: Record<string, string | number> = {};
	if (typeof w.params.year === 'number') args.year = w.params.year;
	if (typeof w.params.method === 'string') args.method = vatMethodLabel(w.params.method);
	if (typeof w.params.yearMethod === 'string') args.yearMethod = vatMethodLabel(w.params.yearMethod);
	return i18nMsg(`vat-activities-warning-${entry[0]}`, entry[1], args);
}

/**
 * Story 86-3 (AC-12) — le texte d'un **avertissement annuel** des parts
 * (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`) : l'activité (numéro et libellé,
 * lus de la réponse), le seuil et le nombre d'années **de la réponse** (`thresholdPct`,
 * `periodsBeforeLapse`, jamais écrits ici), les années en chaîne (« 2026 », jamais groupée), la
 * règle et ce que l'utilisateur doit faire. **Une seule variante par code.** Le panneau des parts
 * et le formulaire de la période (86-5b) l'appellent avec la même réponse ; code brut si inconnu.
 */
export function vatActivityWarningText(
	w: VatShareWarning,
	activite: Pick<VatActivityShares, 'activityNumber' | 'label'> | undefined,
	reponse: Pick<VatActivitySharesResponse, 'thresholdPct' | 'periodsBeforeLapse'>,
	locale: string,
): string {
	const entry = VAT_ACTIVITIES_WARNING_LABELS[w.code];
	if (!entry) return w.code;
	const from = w.rateRequiredFrom ?? w.lapsedFrom;
	return i18nMsg(`vat-activities-warning-${entry[0]}`, entry[1], {
		activity: activite ? `${activite.activityNumber} ${activite.label}` : String(w.activityId),
		threshold: formatSwissRate(reponse.thresholdPct, locale),
		periods: String(reponse.periodsBeforeLapse),
		first: String(w.firstYear),
		last: String(w.lastYear),
		from: from === undefined ? '' : String(from),
	});
}
