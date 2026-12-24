/**
 * Story 106-5 (#1369) — les valeurs d'un compte analytique sous la forme que compare la règle du
 * conflit de version de la 34-6 (`companyEditConflict`, `features/settings/company-conflict.ts`).
 *
 * Cette règle compare des chaînes. {@link projectConflictValues} range les champs d'un compte
 * sous une **forme canonique de chaîne**, pour `base`, `stored` et `input` à l'identique :
 * texte rogné, `null` → `''`, identifiant du parent en décimal. Ce que le serveur range de la
 * même façon : `trim()` du code et du nom, description rognée, vide ⇔ `null`
 * (`kesh-api/src/routes/projects.rs`). Le code se compare tel quel (casse comprise) : l'unicité
 * sans casse est le travail du serveur.
 *
 * Modèle : `features/bank-accounts/bank-account-conflict.ts`.
 */

import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import type { ProjectResponse } from './projects.types';

/** Les champs comparés, dans l'ordre où l'écran les affiche. */
export const PROJECT_CONFLICT_FIELDS = [
	'code',
	'name',
	'description',
	'parentId',
	'startDate',
	'endDate',
] as const;

/** Un champ comparé d'un compte analytique. */
export type ProjectConflictField = (typeof PROJECT_CONFLICT_FIELDS)[number];

/** Ce qu'un compte porte, du point de vue du formulaire de modification. */
export interface ProjectEditSource {
	code: string;
	name: string;
	description: string | null;
	parentId: number | null;
	startDate: string | null;
	endDate: string | null;
}

/** Les champs du formulaire d'un compte enregistré : source commune de l'ouverture, de `base` et du compte relu. */
export function projectEditSourceOf(p: ProjectResponse): ProjectEditSource {
	return {
		code: p.code,
		name: p.name,
		description: p.description,
		parentId: p.parentId,
		startDate: p.startDate,
		endDate: p.endDate,
	};
}

/** Les valeurs d'un compte, une chaîne par champ comparé (forme canonique, voir l'en-tête). */
export function projectConflictValues(source: ProjectEditSource): Record<ProjectConflictField, string> {
	return {
		code: source.code.trim(),
		name: source.name.trim(),
		description: (source.description ?? '').trim(),
		parentId: source.parentId === null ? '' : String(source.parentId),
		startDate: source.startDate ?? '',
		endDate: source.endDate ?? '',
	};
}

/** Un parent possible, tel que la liste le porte. */
export interface ProjectParentRef {
	id: number;
	code: string;
	name: string;
}

/** Les deux libellés que l'écran fournit (i18n) : l'option vide du parent, et un parent absent de la liste. */
export interface ProjectDisplayLabels {
	none: string;
	missing: string;
}

/**
 * Les chaînes que l'avis montre : le parent « code — nom » (« (compte introuvable) » s'il n'est
 * plus dans la liste, le libellé de l'option vide s'il n'y en a pas), les dates comme l'écran les
 * affiche. `conflictNotice` n'affiche que ce qu'on lui passe : jamais la forme canonique.
 */
export function projectConflictDisplay(
	source: ProjectEditSource,
	parents: readonly ProjectParentRef[],
	labels: ProjectDisplayLabels,
): Record<ProjectConflictField, string> {
	const values = projectConflictValues(source);
	let parent = labels.none;
	if (source.parentId !== null) {
		const found = parents.find((p) => p.id === source.parentId);
		parent = found ? `${found.code} — ${found.name}` : labels.missing;
	}
	// Les dates en forme suisse `JJ.MM.AAAA` (le formateur du frontend), jamais l'ISO du serveur.
	return {
		...values,
		parentId: parent,
		startDate: values.startDate ? formatSwissDate(values.startDate) : '',
		endDate: values.endDate ? formatSwissDate(values.endDate) : '',
	};
}
