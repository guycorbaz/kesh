// Story 106-1 (#2049) — l'état des numéros de client à corriger, lu par le
// bandeau du layout. Un échec de lecture GARDE le dernier état lu (éteindre un
// avertissement sur la restaurabilité des sauvegardes sur une lecture manquée
// serait le mauvais sens) ; tant qu'aucune lecture n'a réussi, l'état reste
// `null` et le bandeau ne s'affiche pas. Une réponse tardive, arrivée après une
// lecture plus récente, est ignorée (compteur de séquence, comme
// `backup-schedule.svelte.ts`).

import { fetchClientNumberIssues, type ClientNumberIssues } from './client-number-issues.api';

let _value = $state<ClientNumberIssues | null>(null);
let _sequence = 0;

export const clientNumberIssuesState = {
	/** Le dernier état lu ; `null` tant qu'aucune lecture n'a réussi. */
	get value(): ClientNumberIssues | null {
		return _value;
	},
};

/** Pose l'état (tests, ou page qui vient de le lire) ; toute lecture en vol est périmée. */
export function setClientNumberIssuesState(value: ClientNumberIssues | null): void {
	_sequence += 1;
	_value = value;
}

/** Relit l'état ; un échec garde le dernier état lu. */
export async function refreshClientNumberIssuesState(): Promise<void> {
	_sequence += 1;
	const sequence = _sequence;
	try {
		const value = await fetchClientNumberIssues();
		if (sequence === _sequence) _value = value;
	} catch {
		// Le dernier état lu reste affiché.
	}
}
