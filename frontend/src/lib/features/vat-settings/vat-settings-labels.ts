/**
 * Story tva1-3 (AC-15, AC-16) — les textes de l'écran *Paramètres → TVA*, traduits
 * par `i18nMsg` (repli français).
 *
 * ⚠️ **Forme imposée (C-3-27) : un test Rust lit ce fichier**
 * (`crates/kesh-api/tests/textes_coherents.rs`, G28) et égale les clés des deux
 * tables, dans les deux sens, aux listes closes de `kesh-core`
 * (`CodeAvertissement::ALL`, `CODES_REFUS`). Un seul objet par table, **une entrée
 * par ligne**, clé littérale en début de ligne, repli compris, et **aucun
 * commentaire dans le bloc**. Les deux tables sont exportées aussi pour
 * `i18n-keys.test.ts` (cardinalité des familles `vat-settings-warning-` et
 * `vat-settings-refusal-`).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { isApiError } from '$lib/shared/utils/api-client';
import { errorMessageOf } from '$lib/shared/utils/error-message';
import type {
	Coverage,
	VatConsideration,
	VatPeriodicity,
	VatWarning,
	WarningNature,
} from './vat-settings.types';

/** Code d'avertissement → `[suffixe de clé, repli français]`. */
export const VAT_SETTINGS_WARNING_LABELS: Record<string, [string, string]> = {
	NET_TAX_RATE_TOO_EARLY: ['net-tax-rate-too-early', 'Année { $year } : passage à la méthode TDFN avant trois périodes complètes en méthode effective (art. 37 al. 4 LTVA ; durée à confirmer).'],
	NET_TAX_RATE_THRESHOLDS: ['net-tax-rate-thresholds', "Année { $year } : la méthode TDFN suppose, l'année précédente, un chiffre d'affaires et un impôt sous les seuils de l'art. 37 al. 1 LTVA — à vérifier."],
	EFFECTIVE_TOO_EARLY: ['effective-too-early', 'Année { $year } : retour à la méthode effective avant une période complète en TDFN (art. 37 al. 4 LTVA ; art. 81 al. 1 OTVA).'],
	FLAT_RATE_TOO_SHORT: ['flat-rate-too-short', 'Année { $year } : sortie du taux forfaitaire avant une période complète (art. 98 OTVA).'],
	FLAT_RATE_PERIODICITY_UNCONFIRMED: ['flat-rate-periodicity-unconfirmed', "Année { $year } : périodicité du taux forfaitaire autre qu'annuelle — point de droit à confirmer."],
	NEW_REGISTRANT_NET_TAX_RATE: ['new-registrant-net-tax-rate', 'Année { $year } : nouvel assujettissement — la TDFN se choisit dans les 60 jours de la notification du numéro (art. 78 OTVA), à vérifier.'],
	ANNOUNCEMENT_DEADLINE_PASSED: ['announcement-deadline-passed', "Année { $year } : un changement s'annonce à l'AFC dans les 60 jours du début de la période — à vérifier que l'annonce a été faite à temps."],
	YEARLY_TOO_SHORT: ['yearly-too-short', 'Année { $year } : sortie du décompte annuel avant une période complète (art. 35a LTVA).'],
	YEARLY_RETURN_TOO_EARLY: ['yearly-return-too-early', "Année { $year } : retour au décompte annuel moins de trois périodes après l'avoir quitté (art. 35a LTVA)."],
	YEARLY_CONDITIONS: ['yearly-conditions', "Année { $year } : le décompte annuel suppose un chiffre d'affaires sous le seuil et des décomptes déposés et payés à temps (art. 35a LTVA) — à vérifier."],
	MONTHLY_CONDITIONS: ['monthly-conditions', "Année { $year } : le décompte mensuel suppose un excédent régulier d'impôt préalable (art. 35 al. 1bis LTVA) — à vérifier."],
	CONSIDERATION_TOO_SHORT: ['consideration-too-short', "Année { $year } : changement de mode de décompte avant une période complète dans l'ancien mode (art. 39 al. 3 LTVA)."],
	RECEIVED_NOT_AUTHORIZED: ['received-not-authorized', "Année { $year } : décompte selon les contre-prestations reçues sans date d'autorisation de l'AFC (art. 39 al. 2 LTVA)."],
	MID_YEAR_CHANGE: ['mid-year-change', "Année { $year } : changement d'une année déjà commencée — un réglage ne prend effet qu'au 1er janvier, sauf décision de l'AFC."],
	TRANSITION_ENTRIES_NOT_PROPOSED: ['transition-entries-not-proposed', 'Année { $year } : Kesh ne propose pas encore les écritures de transition du changement de méthode ou de mode.'],
	YEAR_NOT_REGISTERED: ['year-not-registered', 'Année { $year } : aucune inscription ne la couvre ; elle reste non assujettie.'],
	YEAR_PARTIALLY_REGISTERED: ['year-partially-registered', "Année { $year } : les inscriptions ne la couvrent qu'en partie ; les jours hors inscription sont non assujettis."],
	REGISTRATION_YEARS_NOT_SET: ['registration-years-not-set', 'Années sans réglage, donc non assujetties : { $years }.'],
	EXEMPTION_THRESHOLD: ['exemption-threshold', "Assujettissement : seuil de libération de 100 000 francs de chiffre d'affaires, ou renonciation à la libération — à vérifier."],
};

/** Code de refus `VAT_*` → `[suffixe de clé, repli français]`. */
export const VAT_SETTINGS_REFUSAL_LABELS: Record<string, [string, string]> = {
	VAT_PERIODICITY_INCOMPATIBLE: ['periodicity-incompatible', "Cette périodicité n'est pas admise pour la méthode choisie (art. 35 al. 1 LTVA)."],
	VAT_FLAT_RATE_NOT_ALLOWED: ['flat-rate-not-allowed', "La méthode des taux forfaitaires est réservée aux collectivités publiques, aux associations et aux fondations (art. 37 al. 5 LTVA ; art. 97 OTVA) ; Kesh ne l'offre aujourd'hui qu'aux sociétés de type Association."],
	VAT_REGISTRATION_OVERLAP: ['registration-overlap', 'Cette inscription chevauche une autre inscription.'],
	VAT_YEAR_FILED: ['year-filed', "L'année porte une période déposée : sa méthode, sa périodicité, son mode et sa couverture ne changent plus."],
	VAT_SETTINGS_REASON_REQUIRED: ['reason-required', "Un motif est exigé pour s'écarter d'une règle."],
};

/** Le texte d'un avertissement, ses paramètres rendus ; code brut si inconnu. */
export function warningText(w: VatWarning): string {
	const entry = VAT_SETTINGS_WARNING_LABELS[w.code];
	if (!entry) return w.code;
	const args: Record<string, string | number> = {};
	if (w.params.year !== undefined) args.year = w.params.year;
	// Fluent ne prend que des variables plates : la liste se joint avant l'appel.
	if (w.params.years !== undefined) args.years = w.params.years.join(', ');
	return i18nMsg(`vat-settings-warning-${entry[0]}`, entry[1], args);
}

/**
 * Le texte d'un refus de l'API : le libellé traduit de son code s'il figure à la
 * table des refus, sinon le message du serveur (`VALIDATION_ERROR`, qui nomme le
 * champ ; `OPTIMISTIC_LOCK_CONFLICT`) — C-3-26.
 */
export function refusalText(err: unknown): string {
	if (isApiError(err)) {
		const entry = VAT_SETTINGS_REFUSAL_LABELS[err.code];
		if (entry) return i18nMsg(`vat-settings-refusal-${entry[0]}`, entry[1]);
	}
	return errorMessageOf(err);
}

/** Libellé d'une périodicité. */
export function periodicityLabel(p: VatPeriodicity): string {
	switch (p) {
		case 'monthly':
			return i18nMsg('vat-settings-periodicity-monthly', 'Mensuel');
		case 'quarterly':
			return i18nMsg('vat-settings-periodicity-quarterly', 'Trimestriel');
		case 'half_yearly':
			return i18nMsg('vat-settings-periodicity-half-yearly', 'Semestriel');
		case 'yearly':
			return i18nMsg('vat-settings-periodicity-yearly', 'Annuel');
	}
}

/** Libellé d'un mode de décompte. */
export function considerationLabel(c: VatConsideration): string {
	switch (c) {
		case 'agreed':
			return i18nMsg('vat-settings-consideration-agreed', 'Contre-prestations convenues');
		case 'received':
			return i18nMsg('vat-settings-consideration-received', 'Contre-prestations reçues');
	}
}

/** Titre d'un groupe d'avertissements, par nature. */
export function natureLabel(n: WarningNature): string {
	switch (n) {
		case 'exception':
			return i18nMsg('vat-settings-nature-exception', 'Exception — un motif est exigé');
		case 'to_verify':
			return i18nMsg('vat-settings-nature-to-verify', 'À vérifier');
		case 'information':
			return i18nMsg('vat-settings-nature-information', 'À savoir');
	}
}

/** Libellé de la couverture d'une année par les inscriptions. */
export function coverageLabel(c: Coverage): string {
	switch (c) {
		case 'full':
			return i18nMsg('vat-settings-coverage-full', 'Entière');
		case 'partial':
			return i18nMsg('vat-settings-coverage-partial', 'Partielle');
		case 'none':
			return i18nMsg('vat-settings-coverage-none', 'Aucune');
	}
}

/** Le numéro TVA affiché, suffixe de la langue de l'interface compris. */
export function vatNumberDisplay(formatted: string): string {
	return i18nMsg('vat-settings-number-display', '{ $number } TVA', { number: formatted });
}
