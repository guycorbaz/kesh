// Story 33-3b (#918) — la synthèse des graphiques de l'accueil, miroir du contrat
// de `GET /api/v1/reports/homepage-summary` (Story 33-3a).
//
// Tout montant reste une chaîne décimale (cf. `homepage.ts`).

import { apiClient } from '$lib/shared/utils/api-client';

export interface MonthSummary {
	/** `AAAA-MM`. */
	month: string;
	/** Premier jour du mois, borné à l'exercice. */
	from: string;
	/** Dernier jour du mois, borné à l'exercice. */
	to: string;
	revenues: string;
	expenses: string;
}

export interface ExpensePost {
	accountId: number;
	number: string;
	name: string;
	amount: string;
	/** Pourcentage de `expensePostsBase`, une décimale écrite. */
	share: string;
}

export interface OtherExpenses {
	amount: string;
	share: string;
	accountCount: number;
}

export interface SummaryFiscalYear {
	id: number;
	name: string;
	startDate: string;
	endDate: string;
}

interface SummaryCommon {
	asOf: string;
	months: MonthSummary[];
	totalRevenues: string;
	totalExpenses: string;
	expensePosts: ExpensePost[];
	otherExpenses: OtherExpenses | null;
	expensePostsBase: string;
	creditBalanceExpenseAccounts: number;
}

/** `fiscalYear` n'est nul qu'avec `noOpenFiscalYear`. */
export type HomepageSummary =
	| (SummaryCommon & { state: 'open'; fiscalYear: SummaryFiscalYear })
	| (SummaryCommon & { state: 'noOpenFiscalYear'; fiscalYear: null });

/**
 * Les deux paramètres facultatifs de la route (95-5, #1951), exclusifs l'un de l'autre :
 * `defaultFiscalYear` fait choisir l'exercice par le serveur (celui du jour, sinon le dernier
 * terminé) ; `fiscalYearId` désigne un exercice. Sans paramètre : l'exercice ouvert du jour.
 */
export interface HomepageSummaryParams {
	fiscalYearId?: number;
	defaultFiscalYear?: boolean;
}

export async function fetchHomepageSummary(
	params: HomepageSummaryParams = {},
): Promise<HomepageSummary> {
	const query = new URLSearchParams();
	if (params.fiscalYearId !== undefined) query.set('fiscalYearId', String(params.fiscalYearId));
	if (params.defaultFiscalYear) query.set('defaultFiscalYear', 'true');
	const qs = query.toString();
	return apiClient.get<HomepageSummary>(
		`/api/v1/reports/homepage-summary${qs === '' ? '' : `?${qs}`}`,
	);
}
