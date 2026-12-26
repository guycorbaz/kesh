/**
 * Store de session pour les taux TVA (Story 7.2 — KF-003 closure ; Story tva1-2b, #395).
 *
 * Pattern « inflight-promise + generation counter » : si deux composants
 * montent en parallèle, le second attend la promesse en cours plutôt que
 * de relancer un fetch. Le compteur de génération garantit qu'une promesse
 * en vol pendant un `resetVatRatesCache()` (logout, switch tenant, mutation
 * des taux) ne pollue pas le cache suivant.
 *
 * Story tva1-2b (AC-1) — le cache est tenu **par clé** : `'default'` pour la liste par
 * défaut (`getVatRates()`), la date `AAAA-MM-JJ` pour la liste d'une date
 * (`getVatRates(date)`, `?date=`). Une promesse en vol par clé. Le cache des dates est
 * **borné** (`VAT_RATES_CACHE_MAX_DATES`, la plus anciennement lue évincée) : une date change
 * à chaque saisie valide, et l'état d'une session longue ne doit pas croître sans fin.
 *
 * Cache invalidé à chaque changement d'identité (`auth.svelte.ts::viderCachesDeSociete()` :
 * `clearSession()`, `logout()`, `login()` d'un autre utilisateur, diffusion `auth-change` d'un
 * autre onglet — Story 86-2, #2166) et après toute
 * tentative de mutation des taux (écran *Taux de TVA*, installation du jeu suisse sur
 * l'écran *Codes TVA*). Une mutation faite hors de ces écrans (clé d'API, autre navigateur)
 * n'invalide pas le cache d'une session ouverte : le refus du serveur reste l'arbitre.
 * Story 89-7 (#1933) : `load()` de l'écran *Taux de TVA* (`settings/vat-rates/+page.svelte`)
 * le vide aussi, à l'ouverture et à chaque relecture.
 */

import { listVatRates } from './vat-rates.api';
import type { VatRateResponse } from './vat-rates.types';

/** Nombre maximal de listes datées gardées en cache (la liste par défaut en plus). */
export const VAT_RATES_CACHE_MAX_DATES = 32;

const DEFAULT_KEY = 'default';

// L'ordre d'insertion d'une `Map` tient lieu d'ordre de lecture : une clé relue est
// réinsérée en fin, la première est donc la plus anciennement lue.
const cache = new Map<string, VatRateResponse[]>();
const inflight = new Map<string, Promise<VatRateResponse[]>>();
// Compteur incrémenté à chaque reset. Une promesse en vol capture la
// génération courante au moment du fetch ; au resolve, elle ne met à
// jour le cache que si la génération est inchangée.
let generation = 0;

function remember(key: string, rates: VatRateResponse[]): void {
	cache.delete(key);
	cache.set(key, rates);
	const dated = [...cache.keys()].filter((k) => k !== DEFAULT_KEY);
	if (dated.length > VAT_RATES_CACHE_MAX_DATES) cache.delete(dated[0]);
}

/**
 * Retourne les taux TVA de la company de l'user courant : la liste par défaut (taux actifs
 * non échus) sans argument, ou les taux valides à `date` (`AAAA-MM-JJ`). Cache de session
 * par clé — un seul fetch par clé tant que le cache n'est pas vidé.
 * Vidé au logout, après toute tentative de mutation et par `load()` de l'écran *Taux de TVA*
 * (#1933).
 *
 * Sous concurrence (deux mounts simultanés), retourne la même promesse pour la même clé.
 * Si un `resetVatRatesCache()` intervient pendant le fetch, le résultat est rendu à
 * l'appelant mais pas mis en cache ; un nouveau fetch partira au prochain appel.
 */
export async function getVatRates(date?: string): Promise<VatRateResponse[]> {
	const key = date ?? DEFAULT_KEY;
	const hit = cache.get(key);
	if (hit !== undefined) {
		remember(key, hit);
		return hit;
	}
	const pending = inflight.get(key);
	if (pending !== undefined) return pending;
	const fetchGeneration = generation;
	const promise = listVatRates(false, date)
		.then((rates) => {
			if (fetchGeneration === generation) {
				remember(key, rates);
				inflight.delete(key);
			}
			return rates;
		})
		.catch((err) => {
			// Reset inflight pour autoriser une retry au prochain appel —
			// uniquement si la génération est toujours la nôtre.
			if (fetchGeneration === generation) inflight.delete(key);
			throw err;
		});
	inflight.set(key, promise);
	return promise;
}

/**
 * Invalide le cache des taux TVA, toutes clés comprises. À appeler au logout (un
 * utilisateur suivant sur le même navigateur n'hérite pas des taux du précédent) et après
 * toute tentative de mutation des taux (les formulaires rechargent alors leurs listes).
 * Appelée aussi par `load()` de l'écran *Taux de TVA* (#1933).
 *
 * Incrémente la génération pour neutraliser toute promesse en vol qui
 * tenterait d'écrire dans le cache après le reset.
 */
export function resetVatRatesCache(): void {
	cache.clear();
	inflight.clear();
	generation += 1;
}
