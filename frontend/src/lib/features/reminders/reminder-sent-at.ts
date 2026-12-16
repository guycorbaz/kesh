import { todayLocal } from '$lib/shared/utils/local-date';

/**
 * Calcule le `sent_at` (NaiveDateTime « YYYY-MM-DDTHH:MM:SS », UTC) transmis au
 * backend pour un rappel manuel enregistré à la date `sentAt` (« YYYY-MM-DD »).
 *
 * #259 : le backend rejette un `sent_at` à partir du début du jour de Zurich suivant (422
 * `REMINDER_DATE_IN_FUTURE`). Avant la story 102-1 (#2042), il rejetait tout instant postérieur à
 * l'instant UTC courant : midi (`${sentAt}T12:00:00`) était alors futur pour la date du
 * jour tant que l'heure UTC était < 12:00, d'où l'envoi de l'instant courant. Cet instant
 * reste valable (il est du jour de Zurich, donc jamais refusé), sans plus être nécessaire.
 * On envoie :
 *   - date du jour → l'instant `now` courant (UTC), tronqué à la seconde ;
 *   - date passée → midi, qui évite tout décalage d'affichage (un fuseau derrière
 *     UTC ne bascule pas sur la veille) et reste dans le passé.
 *
 * #889 (0.17.4) : « la date du jour » est celle **du poste** (`todayLocal`), comme la
 * date que propose le dialogue — non plus celle d'UTC. À 00 h 30 le 5 à Zurich, le 5 est
 * aujourd'hui : il rend l'instant courant ; avant, il rendait midi le 5, futur, refusé.
 *
 * #249 : le suffixe heure est requis dans les deux cas — une date nue
 * « YYYY-MM-DD » est rejetée à la désérialisation `NaiveDateTime`.
 *
 * @param sentAt date choisie, format « YYYY-MM-DD » (date du poste).
 * @param now instant de référence (défaut `new Date()`), injecté pour les tests.
 * @returns chaîne « YYYY-MM-DDTHH:MM:SS » (UTC, sans suffixe de fuseau).
 */
export function reminderSentAtDateTime(sentAt: string, now: Date = new Date()): string {
	if (sentAt === todayLocal(now)) {
		// Instant courant UTC → toujours ≤ now côté backend.
		return now.toISOString().slice(0, 19);
	}
	// Date passée : midi (anti-décalage d'affichage, jamais futur).
	return `${sentAt}T12:00:00`;
}
