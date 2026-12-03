/**
 * Story 56-1 (D3, AC-7) — la période d'un lien vers le grand livre, résolue par `AccountLink` quand la
 * page hôte ne la connaît pas : l'exercice d'un identifiant, celui qui contient une date, ou l'exercice
 * courant. Aucune page hôte ne charge les exercices (C-56-1-5) : la liste se lit ici, une fois par
 * utilisateur et par minute.
 *
 * Le cache suit le motif de `vat-rates.store.svelte.ts` (promesse partagée, garde contre une réponse venue
 * pour un autre utilisateur), sans toucher aux fichiers des exercices ni à `auth.svelte.ts` :
 * - **60 secondes**, puis la lecture suivante relit la liste ;
 * - un **échec** n'est pas mis en cache ;
 * - une résolution **manquée** (`{ fiscalYearId }` inconnu, `{ date }` hors de tout exercice) relit la
 *   liste **une fois**, relecture partagée par toutes les résolutions manquées ; la liste relue est marquée
 *   **relue** : une résolution qui manque encore y rend `null` (le libellé reste du texte) ;
 * - sans utilisateur connecté, aucun cache, aucune requête : `null`.
 */

import { authState } from '$lib/app/stores/auth.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { defaultFiscalYearId } from '$lib/features/provider/provider-review';

/** La référence d'une période, telle que la passe la page hôte (`AccountLink`, propriété `at`). */
export type LinkPeriodAt = { fiscalYearId: number } | { date: string } | { today: true };

/** La même référence, la date du jour fixée (fonction pure). */
export type LinkPeriodRef = { fiscalYearId: number } | { date: string } | { today: string };

/** Une période de lien. */
export interface LinkPeriod {
	from: string;
	to: string;
}

/** La durée de vie du cache des exercices. */
export const LINK_PERIOD_CACHE_MS = 60_000;

/**
 * Les bornes de l'exercice désigné par `ref`, ou `null`.
 * - `{ today }` : l'exercice qui contient le jour, sinon le plus récent (`defaultFiscalYearId`) ; `null`
 *   seulement si la liste est vide ;
 * - `{ fiscalYearId }` : `null` si l'identifiant est inconnu ;
 * - `{ date }` : `null` si aucun exercice ne contient la date.
 */
export function fiscalYearBoundsFor(
	years: readonly FiscalYearResponse[],
	ref: LinkPeriodRef,
): LinkPeriod | null {
	let fy: FiscalYearResponse | undefined;
	if ('today' in ref) {
		const id = defaultFiscalYearId(years, ref.today);
		fy = years.find((y) => y.id === id);
	} else if ('fiscalYearId' in ref) {
		fy = years.find((y) => y.id === ref.fiscalYearId);
	} else {
		fy = years.find((y) => y.startDate <= ref.date && ref.date <= y.endDate);
	}
	return fy ? { from: fy.startDate, to: fy.endDate } : null;
}

interface CacheEntry {
	userId: string;
	loadedAt: number;
	years: Promise<FiscalYearResponse[]>;
	/** La liste a été relue après une résolution manquée : plus de relecture avant l'expiration. */
	reread: boolean;
	/** La relecture en vol, partagée. */
	rereading: Promise<FiscalYearResponse[]> | null;
}

let entry: CacheEntry | null = null;

function currentUserId(): string | null {
	return authState.currentUser?.userId ?? null;
}

/** L'entrée du cache de l'utilisateur, relue si elle a expiré ou appartient à un autre utilisateur. */
function entryFor(userId: string, now: number): CacheEntry {
	if (entry && entry.userId === userId && now - entry.loadedAt < LINK_PERIOD_CACHE_MS) return entry;
	const e: CacheEntry = {
		userId,
		loadedAt: now,
		years: listFiscalYears(),
		reread: false,
		rereading: null,
	};
	// Un échec n'est pas mis en cache : la lecture suivante relit.
	e.years.catch(() => {
		if (entry === e) entry = null;
	});
	entry = e;
	return e;
}

/**
 * La liste des exercices de l'utilisateur connecté, en cache 60 s ; `null` sans utilisateur, en cas
 * d'échec, ou si l'utilisateur a changé pendant la lecture.
 */
export async function fiscalYearsOnce(now: number = Date.now()): Promise<FiscalYearResponse[] | null> {
	const userId = currentUserId();
	if (userId === null) return null;
	try {
		const years = await entryFor(userId, now).years;
		return currentUserId() === userId ? years : null;
	} catch {
		return null;
	}
}

/**
 * Résout la période d'un lien (`AccountLink`, propriété `at`) : `null` si elle ne se résout pas, le
 * libellé restant alors du texte. Une résolution manquée relit la liste une fois (voir l'en-tête).
 *
 * @param today — la date du jour à Zurich (`todayInZurich()`), pour `{ today: true }`.
 */
export async function resolveLinkPeriod(
	at: LinkPeriodAt,
	today: string,
	now: number = Date.now(),
): Promise<LinkPeriod | null> {
	const ref: LinkPeriodRef = 'today' in at ? { today } : at;
	const userId = currentUserId();
	if (userId === null) return null;
	const e = entryFor(userId, now);
	let years: FiscalYearResponse[];
	try {
		years = await e.years;
	} catch {
		return null;
	}
	if (currentUserId() !== userId) return null;
	const found = fiscalYearBoundsFor(years, ref);
	if (found !== null || 'today' in ref || e.reread || entry !== e) return found;
	if (e.rereading === null) {
		const p = listFiscalYears();
		e.rereading = p;
		p.then(
			(relue) => {
				if (entry === e) {
					e.years = Promise.resolve(relue);
					e.reread = true;
				}
				e.rereading = null;
			},
			() => {
				// Un échec de la relecture n'est pas mis en cache non plus.
				e.rereading = null;
			},
		);
	}
	try {
		const relue = await e.rereading;
		if (currentUserId() !== userId) return null;
		return fiscalYearBoundsFor(relue ?? years, ref);
	} catch {
		return null;
	}
}

/** Vide le cache (tests). */
export function resetLinkPeriodCache(): void {
	entry = null;
}
