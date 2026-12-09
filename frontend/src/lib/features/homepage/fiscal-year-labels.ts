// Story 95-5 (#1951) — le libellé d'un exercice sur l'accueil : celui du menu des
// rapports (`libellesExercices`), suivi de « (Clôturé) » pour un exercice clos. La
// liste et les deux cartes le partagent : le même exercice porte le même texte.

import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { libellesExercices } from '$lib/features/reports/fiscal-year-menu';

/**
 * Le libellé de chaque exercice, par identifiant.
 *
 * @param closedText le mot « Clôturé » dans la langue courante, sans parenthèses.
 */
export function homepageFiscalYearLabels(
	fiscalYears: readonly FiscalYearResponse[],
	closedText: string,
): Map<number, string> {
	const base = libellesExercices(fiscalYears);
	return new Map(
		fiscalYears.map((fy) => [
			fy.id,
			`${base.get(fy.id) ?? fy.name}${fy.status === 'Closed' ? ` (${closedText})` : ''}`,
		]),
	);
}
