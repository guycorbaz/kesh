/**
 * Story 86-2 (C-2-14, AC-18) — l'adresse de la section des activités (*Paramètres → TVA*),
 * réemployée par 86-5b. Avec une activité et une année, la section ouvre au chargement le
 * panneau du taux de cette activité et de cette année, sans rien écrire.
 */

/** La section des activités. */
export const VAT_ACTIVITIES_HREF = '/settings/vat#vat-activities';

/** L'adresse du panneau du taux d'une activité et d'une année ; sans les deux, la section. */
export function vatActivitiesHref(activityId?: number, year?: number): string {
	if (activityId === undefined || year === undefined) return VAT_ACTIVITIES_HREF;
	return `/settings/vat?activity=${activityId}&year=${year}#vat-activities`;
}
