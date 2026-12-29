/**
 * Story 81-5a (AC-6 b) — les avertissements TVA de la réponse du `POST` / `PUT
 * /journal-entries` (81-4b), en texte : une ligne par avertissement, rang **du formulaire**
 * (`formIndexOfServerLine`, + 1), montants au format suisse, catégorie traduite.
 *
 * ⚠️ **Forme imposée par les gardes i18n** (patron de `vat-settings-labels.ts`) : une table
 * littérale code → `[suffixe de clé, repli français]`, un seul objet, **une entrée par
 * ligne**, résolue par un **seul** site de gabarit (`journal-entries-vat-warning-…`),
 * exportée pour la garde de cardinalité de `i18n-keys.test.ts`. Un code inconnu s'affiche
 * par son code.
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
import { VAT_ACTIVITIES_HREF } from '$lib/features/vat-activities/vat-activities.href';
import { formatSwissAmount } from './balance';
import { formIndexOfServerLine } from './fx-lines';
import { lineNotServedAtEntryText } from '$lib/features/vat-form/line-not-served';
import type { VatEntryWarning } from './journal-entries.types';

/** Code d'avertissement → `[suffixe de clé, repli français]`. */
export const VAT_ENTRY_WARNING_LABELS: Record<string, [string, string]> = {
	VAT_AMOUNT_DEVIATION: ['amount-deviation', 'Ligne { $line } : TVA attendue { $expected }, saisie { $found }'],
	VAT_RATE_MISSING_AT_DATE: ['rate-missing-at-date', 'Ligne { $line } : aucun taux de la catégorie { $category } à cette date'],
	// Story 85-8a1 (AC-5, AC-8) — un code d'achat ou d'acquisition sur un compte de produit ; sert
	// aussi le recodage et l'appariement (`vatWarningText`), et l'acceptation d'un rapprochement.
	VAT_PURCHASE_CODE_ON_REVENUE: ['purchase-code-on-revenue', 'Ligne { $line } : un code d’achat ou d’acquisition sur un compte de produit — ce montant ne sera pas pris en compte au chiffre 200 du décompte ; un code d’acquisition modifie en outre la base des acquisitions (chiffres 382/383). Vérifiez le code.'],
	// Story 86-3 (AC-13, règle VO7) — le taux net manquant : avec le chemin pour l'Administrateur,
	// la variante `…_OTHER` (aucun code du serveur : choisie par `vatWarningText`) pour les autres.
	VAT_NET_RATE_MISSING: ['net-rate-missing', 'Ligne { $line } : l’activité { $activity } n’a pas de taux net pour { $year } (à saisir sous { $path })'],
	VAT_NET_RATE_MISSING_OTHER: ['net-rate-missing-other', 'Ligne { $line } : l’activité { $activity } n’a pas de taux net pour { $year } ; demandez à l’administrateur de saisir le taux net de l’activité'],
	VAT_NET_RATE_METHOD_MISMATCH: ['net-rate-method-mismatch', 'Ligne { $line } : le taux net { $year } de l’activité { $activity } est de la méthode { $rateMethod }, qui n’est pas celle de l’année'],
	// Story 86-9 (R-10, C-9-19) — la ligne que le formulaire de la période ne comptera pas : le texte de sa raison,
	// celui de la saisie (`lineNotServedAtEntryText`, seule source avec le formulaire), précédé du numéro de ligne.
	VAT_LINE_NOT_SERVED_BY_METHOD: ['line-not-served-by-method', 'Ligne { $line } : { $detail }'],
};

/**
 * Story 86-3 (AC-13) — la résolution d'une activité par le magasin de 86-2
 * (`ActivitesDeLaSociete.parId`) : numéro et libellé, ou `undefined`.
 */
export type ResolveurDActiviteDAvertissement = (
	id: number,
) => { activityNumber: string; label: string } | undefined;

/**
 * Story 86-3 (règle VO7, Q-3-7 ; revue de code P1, L4) — le prédicat des **trois sites d'affichage**
 * des avertissements de saisie (formulaire, page de l'écriture, assistant) : vrai pour
 * l'Administrateur, à qui le gabarit du taux manquant (`vatWarningText`, `vatWarningSegments`) donne
 * le chemin *Paramètres → TVA → Activités*. La garde de l'écran lui-même
 * (`routes/(app)/settings/vat/+page.ts`) garde sa propre condition.
 */
export function peutAllerAuxActivites(role: string | null | undefined): boolean {
	return role === 'Admin';
}

/** Story 86-3 (AC-14) — un morceau du texte d'un avertissement : texte, ou nom de menu lié. */
export type SegmentDAvertissement = { texte: string; href?: string };

/** Les cibles des trois noms du chemin *Paramètres → TVA → Activités* (AC-14). */
const CIBLES_DU_CHEMIN: readonly string[] = ['/settings', '/settings/vat', VAT_ACTIVITIES_HREF];

/** Le séparateur des noms du chemin, tel que l'écrit la clé du chemin dans les quatre locales. */
const SEPARATEUR_DU_CHEMIN = ' → ';

/** Le chemin du menu des activités, en texte (clé `journal-entries-vat-net-rate-path`). */
function cheminDesActivites(): string {
	return i18nMsg('journal-entries-vat-net-rate-path', 'Paramètres → TVA → Activités');
}

/** Un repère qui ne figure dans aucun texte, pour couper le gabarit à l'endroit du chemin. */
const REPERE = '\u0000';

/** Un montant décimal au format suisse ; la chaîne telle quelle si elle n'est pas lisible. */
function amount(v: string | undefined): string {
	if (v === undefined) return '';
	try {
		return formatSwissAmount(new Big(v));
	} catch {
		return v;
	}
}

/** Story 86-3 (AC-13) — l'activité d'un avertissement : « numéro libellé », sinon « l'activité de ce code ». */
function activiteNommee(w: VatEntryWarning, parId?: ResolveurDActiviteDAvertissement): string {
	const a = w.activityId === undefined || !parId ? undefined : parId(w.activityId);
	return a
		? `${a.activityNumber} ${a.label}`
		: i18nMsg('journal-entries-vat-net-rate-unknown-activity', 'de ce code');
}

/** Le texte d'un avertissement, le chemin rendu par `path`. */
function rendre(
	w: VatEntryWarning,
	sentIndexes: number[],
	parId: ResolveurDActiviteDAvertissement | undefined,
	peutAllerAuxActivites: boolean,
	path: string,
): string {
	const code =
		w.code === 'VAT_NET_RATE_MISSING' && !peutAllerAuxActivites ? 'VAT_NET_RATE_MISSING_OTHER' : w.code;
	const entry = VAT_ENTRY_WARNING_LABELS[code];
	if (!entry) return w.code;
	const index = formIndexOfServerLine(sentIndexes, w.line);
	return i18nMsg(`journal-entries-vat-warning-${entry[0]}`, entry[1], {
		line: index === null ? w.line : index + 1,
		expected: amount(w.expected),
		found: amount(w.found),
		category: w.category === undefined ? '' : vatCategoryLabel(w.category),
		activity: activiteNommee(w, parId),
		// Une année en chaîne, jamais groupée (« 2026 », non « 2 026 »).
		year: w.year === undefined ? '' : String(w.year),
		rateMethod: w.rateMethod === undefined ? '' : vatMethodLabel(w.rateMethod),
		path,
		detail: code === 'VAT_LINE_NOT_SERVED_BY_METHOD' ? lineNotServedAtEntryText(w, w.method === undefined ? '' : vatMethodLabel(w.method)) : '',
	});
}

/**
 * Le texte d'un avertissement ; `sentIndexes` traduit le rang du corps envoyé en rang du
 * formulaire (une ligne vide sautée ne décale pas le numéro affiché).
 *
 * Story 86-3 (AC-13, règle VO7) — `parId` résout l'activité d'un avertissement de taux net (le
 * magasin de 86-2), sans quoi « l'activité de ce code » ; `peutAllerAuxActivites` (l'utilisateur
 * est Administrateur) choisit le gabarit du taux manquant : le chemin du menu en texte, ou
 * « demandez à l'administrateur… ». **Seule source** des gabarits : `vatWarningSegments` la réemploie.
 */
export function vatWarningText(
	w: VatEntryWarning,
	sentIndexes: number[],
	parId?: ResolveurDActiviteDAvertissement,
	peutAllerAuxActivites = false,
): string {
	return rendre(w, sentIndexes, parId, peutAllerAuxActivites, cheminDesActivites());
}

/**
 * Story 86-3 (AC-14, règle VO7) — le même texte en morceaux, les trois noms du chemin
 * *Paramètres → TVA → Activités* **liés** (`/settings`, `/settings/vat`, la section des
 * activités) : pour une ligne de texte rendue par Svelte (la liste de l'assistant). Le gabarit est
 * celui de `vatWarningText`, coupé à l'endroit du chemin ; sans chemin (autre rôle, autre code),
 * un seul morceau de texte.
 */
export function vatWarningSegments(
	w: VatEntryWarning,
	sentIndexes: number[],
	parId?: ResolveurDActiviteDAvertissement,
	peutAllerAuxActivites = false,
): SegmentDAvertissement[] {
	const texte = rendre(w, sentIndexes, parId, peutAllerAuxActivites, REPERE);
	const coupe = texte.indexOf(REPERE);
	if (coupe < 0) return [{ texte }];
	const noms = cheminDesActivites().split(SEPARATEUR_DU_CHEMIN);
	const segments: SegmentDAvertissement[] = [];
	if (coupe > 0) segments.push({ texte: texte.slice(0, coupe) });
	noms.forEach((nom, i) => {
		if (i > 0) segments.push({ texte: SEPARATEUR_DU_CHEMIN });
		segments.push({ texte: nom, href: CIBLES_DU_CHEMIN[i] });
	});
	const fin = texte.slice(coupe + REPERE.length);
	if (fin) segments.push({ texte: fin });
	return segments;
}
