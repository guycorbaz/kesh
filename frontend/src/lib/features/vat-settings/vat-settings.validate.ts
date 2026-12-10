/**
 * Story tva1-3 (AC-15) — logique pure de l'écran *Paramètres → TVA* : périodicités
 * admises (lues dans `rules`, jamais recopiées), méthodes offertes, champs du
 * mode reçu, regroupement des avertissements par nature.
 */

import type {
	VatConsideration,
	VatMethod,
	VatPeriodicity,
	VatRules,
	VatWarning,
	WarningNature,
	YearPayload,
} from './vat-settings.types';

/** Les méthodes, dans l'ordre de déclaration. */
export const METHODS: readonly VatMethod[] = ['effective', 'net_tax_rate', 'flat_rate'];

/**
 * Les méthodes offertes : le taux forfaitaire seulement si la société le peut —
 * ou si c'est la méthode **courante** de l'année modifiée (revue de code P1, L3) :
 * une société qui n'est plus Association garde son année en taux forfaitaire
 * (C-3-17), et une liste sans cette option ferait afficher une autre méthode que
 * celle envoyée.
 */
export function offeredMethods(rules: VatRules, current?: VatMethod): VatMethod[] {
	return METHODS.filter((m) => m !== 'flat_rate' || rules.flatRateAllowed || m === current);
}

/** Les périodicités admises pour une méthode, telles que le serveur les dit. */
export function periodicitiesFor(rules: VatRules, method: VatMethod): VatPeriodicity[] {
	return rules.periodicitiesByMethod[method] ?? [];
}

/**
 * La périodicité gardée quand la méthode change : la même si elle reste admise,
 * sinon la première admise.
 */
export function keepPeriodicity(
	rules: VatRules,
	method: VatMethod,
	current: VatPeriodicity,
): VatPeriodicity {
	const admises = periodicitiesFor(rules, method);
	return admises.includes(current) ? current : (admises[0] ?? current);
}

/** Les champs d'autorisation ne se montrent, et ne s'envoient, qu'en mode reçu. */
export function showsAuthorization(c: VatConsideration): boolean {
	return c === 'received';
}

/** Le corps d'une année : les champs d'autorisation vidés hors du mode reçu. */
export function yearPayload(form: YearPayload): YearPayload {
	const recu = showsAuthorization(form.consideration);
	const ref = form.afcReference?.trim() ?? '';
	return {
		...form,
		receivedAuthorizedOn: recu && form.receivedAuthorizedOn ? form.receivedAuthorizedOn : null,
		afcReference: recu && ref !== '' ? ref : null,
	};
}

/** L'ordre d'affichage des natures. */
export const NATURES: readonly WarningNature[] = ['exception', 'to_verify', 'information'];

/** Les avertissements groupés par nature, groupes vides omis, dans l'ordre. */
export function groupWarnings(
	warnings: VatWarning[],
): { nature: WarningNature; warnings: VatWarning[] }[] {
	return NATURES.map((nature) => ({
		nature,
		warnings: warnings.filter((w) => w.nature === nature),
	})).filter((g) => g.warnings.length > 0);
}

/** `true` si l'un des avertissements exige un motif. */
export function needsReason(warnings: VatWarning[]): boolean {
	return warnings.some((w) => w.nature === 'exception');
}
