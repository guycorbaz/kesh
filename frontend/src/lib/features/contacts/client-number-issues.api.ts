// Story 106-1 (#2049) — les fiches de client dont le numéro est à corriger.
//
// `GET /api/v1/admin/client-number-issues` (Administrateur ; refusé aux clés
// d'API) : relu à chaque appel, limité à la société de l'utilisateur. Seules
// les fiches **actives** y figurent ; `count` est le nombre de fiches (membres
// des groupes en collision plus les fiches trop longues), non de groupes.

import { apiClient } from '$lib/shared/utils/api-client';

const CLIENT_NUMBER_ISSUES_URL = '/api/v1/admin/client-number-issues';

/** Une fiche d'un groupe en collision. */
export interface IssueContact {
	id: number;
	clientNumber: string;
}

/** Un groupe de fiches actives dont les numéros partagent la même forme normalisée. */
export interface IssueCollision {
	canonical: string;
	contacts: IssueContact[];
}

/** Une fiche active dont la forme normalisée dépasse la limite. */
export interface IssueOverlong {
	contactId: number;
	clientNumber: string;
	canonicalChars: number;
}

/** Réponse de `GET /api/v1/admin/client-number-issues`. */
export interface ClientNumberIssues {
	count: number;
	collisions: IssueCollision[];
	overlong: IssueOverlong[];
}

/** Lit les fiches de client à corriger. */
export function fetchClientNumberIssues(): Promise<ClientNumberIssues> {
	return apiClient.get<ClientNumberIssues>(CLIENT_NUMBER_ISSUES_URL);
}

/**
 * Adresse de la liste des contacts filtrée sur un numéro (faute de page de
 * fiche) : la page des contacts lit `search`.
 */
export function contactSearchHref(clientNumber: string): string {
	return `/contacts?search=${encodeURIComponent(clientNumber)}`;
}

/** Une ligne de la page de liste : un numéro et son motif. */
export type IssueRow =
	| { kind: 'collision'; contactId: number; clientNumber: string; others: string[] }
	| { kind: 'overlong'; contactId: number; clientNumber: string; canonicalChars: number };

/** Aplatit le rapport en une ligne par fiche (collisions d'abord). */
export function issueRows(issues: ClientNumberIssues): IssueRow[] {
	const rows: IssueRow[] = [];
	for (const group of issues.collisions) {
		for (const c of group.contacts) {
			rows.push({
				kind: 'collision',
				contactId: c.id,
				clientNumber: c.clientNumber,
				others: group.contacts.filter((o) => o.id !== c.id).map((o) => o.clientNumber),
			});
		}
	}
	for (const o of issues.overlong) {
		rows.push({
			kind: 'overlong',
			contactId: o.contactId,
			clientNumber: o.clientNumber,
			canonicalChars: o.canonicalChars,
		});
	}
	return rows;
}
