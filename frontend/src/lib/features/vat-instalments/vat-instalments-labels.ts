/**
 * Story 87-5b (AC-6, T-5) — la référence d'un acompte et l'adresse de l'écran des acomptes.
 *
 * **Aucun libellé de statut ici** (C-5b-5) : `open`, `paid`, `overdue` passent par
 * `vatReturnPaymentStatusLabel` de l'Epic 104, la catégorie `expected` par 87-4
 * (`vatInstalmentExpectedLabel`), la phrase du retard par `vatPaymentOverduePhrase`.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import type { VatInstalmentRef } from './vat-instalments.types';

/** « 2027 n° 2 — échéance 30.08.2027 » : l'année, la séquence et l'échéance suisse. */
export function vatInstalmentRefLabel(ref: VatInstalmentRef): string {
	return i18nMsg('vat-instalments-ref', '{ $year } n° { $sequence } — échéance { $date }', {
		year: ref.year,
		sequence: ref.sequence,
		date: formatSwissDate(ref.dueDate),
	});
}

/**
 * L'adresse de l'écran des acomptes (`/vat/instalments?year=…`), avec la ligne à mettre en
 * évidence (`highlight`, l'identifiant de l'acompte) si elle est donnée.
 */
export function vatInstalmentsHref(year: number, highlight?: number | null): string {
	const q = new URLSearchParams({ year: String(year) });
	if (highlight !== undefined && highlight !== null) q.set('highlight', String(highlight));
	return `/vat/instalments?${q.toString()}`;
}
