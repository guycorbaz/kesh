/**
 * Story 56-2 (D5, AC-5, AC-6) — *Retour* rend la position de défilement de la page d'origine.
 *
 * # Le problème
 *
 * SvelteKit rend la position enregistrée à la fin d'une navigation `popstate`, avant les rappels
 * `afterNavigate`. Mais les pages de Kesh chargent leurs données après le montage : la page est encore
 * courte, et la position revient vers zéro. Une page qui normalise son adresse au montage par un `goto` en
 * `replaceState` (liste des écritures, liste des factures) supplante en outre la navigation de *Retour*
 * avant son défilement. Le `snapshot` ne convient pas : il est rendu aussi au démarrage, et un
 * `replaceState` le recapture sur l'entrée courante.
 *
 * # Le module
 *
 * - **La table** associe chaque adresse (`href`) à sa position (`scrollX`, `scrollY`). Elle vit en
 *   `sessionStorage`, bornée à 50 entrées : la moins récemment écrite part la première. Une erreur de
 *   stockage, ou une table illisible, est ignorée.
 * - **Départ** : à chaque `beforeNavigate`, avant toute transition, la position est écrite pour l'adresse
 *   quittée — sauf pour l'adresse dont la position est en attente (elle n'est pas encore rendue).
 * - **Un automate à trois états** (repos, annoncé, attente), décrit par la table de l'AC-5 de la fiche
 *   56-2, qui fait foi. L'objet `Navigation` ne signale pas un remplacement : les règles ne parlent que de
 *   types et de chemins.
 * - **Appliquer** : dans l'état *attente*, la position est appliquée dès que la page est assez haute
 *   (`scrollHeight - clientHeight >= y - 1`), surveillée par un `ResizeObserver` ; un geste de
 *   l'utilisateur l'abandonne ; au bout de trois secondes, elle est appliquée, bornée par le navigateur.
 *   Pendant les 300 premières millisecondes, seuls les choix (clic du bouton principal, Entrée, Espace)
 *   arrêtent l'attente : la molette et le toucher peuvent n'être que l'inertie du geste de *Retour*, et une
 *   touche répétée, une touche encore enfoncée.
 * - **La page qui se positionne elle-même l'emporte** : un élément `[data-scroll-target]` (ligne surlignée
 *   du Grand livre, 56-1) fait abandonner l'attente sans rien appliquer.
 *
 * # Ce que *Retour* rend, et ce qu'il ne rend pas (AC-6)
 *
 * Il rend l'adresse, avec les filtres qui y sont tenus, et la position de défilement. Il ne rend pas un
 * dialogue ouvert au moment du clic, ni un filtre tenu dans un `$state`, sauf les pages qui posent leur
 * `snapshot` : le plan comptable (56-4) et les comptes bancaires (56-3). Une page dont le contenu se
 * vide pendant un chargement lancé par *Retour* sur la même route peut perdre la position : pendant
 * l'attente, la position attend que la page regrandisse ; après le délai ou un geste, le module n'agit
 * plus, et la page qui se vide ensuite la perd. La position est bornée si la page a changé de hauteur.
 * Une ligne surlignée du Grand livre prime sur la position mémorisée. Au rechargement, la position est
 * perdue : le module n'agit qu'au *Retour* et au *Suivant*, jamais à un lien ni au démarrage. Deux visites
 * de la même adresse dans l'historique partagent une position, la dernière mémorisée.
 */

import { afterNavigate, beforeNavigate } from '$app/navigation';
import { onDestroy } from 'svelte';
import { SCROLL_TARGET_ATTRIBUTE } from './highlight';

/** La clé de la table en `sessionStorage`. */
export const RETURN_SCROLL_STORAGE_KEY = 'kesh-return-scroll';
/** Le nombre d'entrées gardées. */
export const RETURN_SCROLL_MAX_ENTRIES = 50;
/** Le délai au bout duquel la position est appliquée quoi qu'il arrive. */
export const RETURN_SCROLL_TIMEOUT_MS = 3000;
/**
 * Les gestes des premières millisecondes de l'attente sont ignorés (inertie, touche encore enfoncée), sauf
 * un choix : un tri, une page ou un onglet choisis doivent arrêter l'attente avant leur `goto`.
 */
export const RETURN_SCROLL_GESTURE_GRACE_MS = 300;

/** La part de l'objet `Navigation` de SvelteKit que le module lit. */
export interface NavLike {
	type: string;
	from: { url: URL | null } | null;
	to: { url: URL | null } | null;
}

interface Position {
	x: number;
	y: number;
}

type Entry = [href: string, x: number, y: number];

function readTable(): Entry[] {
	try {
		const raw = sessionStorage.getItem(RETURN_SCROLL_STORAGE_KEY);
		if (!raw) return [];
		const parsed: unknown = JSON.parse(raw);
		if (!Array.isArray(parsed)) return [];
		return parsed.filter(
			(e): e is Entry =>
				Array.isArray(e) &&
				typeof e[0] === 'string' &&
				Number.isFinite(e[1]) &&
				Number.isFinite(e[2]),
		);
	} catch {
		return [];
	}
}

/** La position mémorisée d'une adresse, ou `null`. */
export function readPosition(href: string): Position | null {
	const e = readTable().find((x) => x[0] === href);
	return e ? { x: e[1], y: e[2] } : null;
}

/** Écrit la position d'une adresse ; la moins récemment écrite part au-delà de 50 entrées. */
export function writePosition(href: string, x: number, y: number): void {
	try {
		const table = readTable().filter((e) => e[0] !== href);
		table.push([href, x, y]);
		while (table.length > RETURN_SCROLL_MAX_ENTRIES) table.shift();
		sessionStorage.setItem(RETURN_SCROLL_STORAGE_KEY, JSON.stringify(table));
	} catch {
		// Stockage plein, interdit ou absent : la position n'est pas mémorisée.
	}
}

function pathOf(href: string): string {
	try {
		return new URL(href).pathname;
	} catch {
		return href;
	}
}

/** Les touches qui naviguent (et non des gestes de défilement) : elles n'arrêtent pas l'attente. */
const MODIFIER_KEYS = new Set(['Alt', 'AltGraph', 'Control', 'Meta', 'Shift']);
function isNavigationKey(e: KeyboardEvent): boolean {
	if (MODIFIER_KEYS.has(e.key)) return true;
	if (e.key === 'BrowserBack' || e.key === 'BrowserForward') return true;
	return (e.altKey || e.metaKey) && (e.key === 'ArrowLeft' || e.key === 'ArrowRight');
}

/**
 * Un choix de l'utilisateur (revue P1, R5) : clic du bouton principal, Entrée ou Espace non répétés. Il
 * arrête l'attente même pendant la grâce, l'inertie ne le produisant pas. Le `pointerdown` d'un toucher n'en
 * est pas un (revue P2, R2-1) : il accompagne le `touchstart`, que la grâce ignore comme inertie.
 */
function isChoice(e: Event): boolean {
	if (e.type === 'pointerdown') {
		const p = e as PointerEvent;
		return p.button === 0 && p.pointerType !== 'touch';
	}
	if (e.type === 'keydown') {
		const k = e as KeyboardEvent;
		return !k.repeat && (k.key === 'Enter' || k.key === ' ');
	}
	return false;
}

type State =
	| { kind: 'idle' }
	| { kind: 'announced'; u: string }
	| { kind: 'waiting'; x: number; y: number; w: string; cleanup: () => void };

/** L'automate, sans SvelteKit (testé seul ; `installReturnScroll` le branche). */
export interface ReturnScroll {
	before(nav: NavLike): void;
	after(nav: NavLike): void;
	destroy(): void;
	/** L'état courant (tests). */
	readonly state: 'idle' | 'announced' | 'waiting';
}

export function createReturnScroll(): ReturnScroll {
	let state: State = { kind: 'idle' };

	function toIdle(): void {
		if (state.kind === 'waiting') state.cleanup();
		state = { kind: 'idle' };
	}

	function hasScrollTarget(): boolean {
		return document.querySelector(`[${SCROLL_TARGET_ATTRIBUTE}]`) !== null;
	}

	function tallEnough(y: number): boolean {
		const el = document.documentElement;
		return el.scrollHeight - el.clientHeight >= y - 1;
	}

	/** Entre en attente de la position `pos` pour l'adresse `w`, ou revient au repos. */
	function wait(pos: Position | null, w: string): void {
		toIdle();
		if (pos === null) return;
		const { x, y } = pos;
		const start = Date.now();
		let observer: ResizeObserver | null = null;
		let timer: ReturnType<typeof setTimeout> | null = null;
		const opts: AddEventListenerOptions = { capture: true, passive: true };

		const onGesture = (e: Event): void => {
			if (Date.now() - start < RETURN_SCROLL_GESTURE_GRACE_MS && !isChoice(e)) return;
			if (e.type === 'keydown' && isNavigationKey(e as KeyboardEvent)) return;
			if (e.type === 'pointerdown') {
				const b = (e as PointerEvent).button;
				if (b === 3 || b === 4) return;
			}
			if (e.type === 'wheel') {
				const w2 = e as WheelEvent;
				if (Math.abs(w2.deltaX) > Math.abs(w2.deltaY)) return;
			}
			toIdle();
		};
		const GESTURES = ['wheel', 'touchstart', 'keydown', 'pointerdown'] as const;

		const cleanup = (): void => {
			observer?.disconnect();
			observer = null;
			if (timer !== null) clearTimeout(timer);
			timer = null;
			for (const g of GESTURES) window.removeEventListener(g, onGesture, opts);
		};

		const apply = (): void => {
			const mine = state;
			toIdle();
			if (mine.kind === 'waiting') window.scrollTo(mine.x, mine.y);
		};

		/** Tente d'appliquer ; `force` au délai. */
		const attempt = (force: boolean): void => {
			if (state.kind !== 'waiting' || state.cleanup !== cleanup) return;
			if (hasScrollTarget()) {
				toIdle();
				return;
			}
			if (force || tallEnough(y)) apply();
		};

		state = { kind: 'waiting', x, y, w, cleanup };
		for (const g of GESTURES) window.addEventListener(g, onGesture, opts);
		timer = setTimeout(() => attempt(true), RETURN_SCROLL_TIMEOUT_MS);
		if (typeof ResizeObserver !== 'undefined') {
			observer = new ResizeObserver(() => attempt(false));
			observer.observe(document.body);
		}
		attempt(false);
	}

	return {
		get state() {
			return state.kind;
		},

		before(nav: NavLike): void {
			// Départ — avant toute transition, sur l'état d'avant.
			const fromHref = nav.from?.url?.href ?? null;
			if (fromHref !== null && !(state.kind === 'waiting' && state.w === fromHref)) {
				writePosition(fromHref, window.scrollX, window.scrollY);
			}
			const toHref = nav.to?.url?.href ?? null;
			if (nav.type === 'popstate') {
				toIdle();
				if (toHref !== null) state = { kind: 'announced', u: toHref };
				return;
			}
			if (state.kind === 'announced') {
				// Un `beforeNavigate` reçu en annoncé : aucune navigation n'est en vol, le `popstate` a été annulé.
				toIdle();
				return;
			}
			if (state.kind === 'waiting') {
				if (nav.type === 'goto' && toHref !== null && pathOf(toHref) === pathOf(state.w)) return;
				toIdle();
			}
		},

		after(nav: NavLike): void {
			const toHref = nav.to?.url?.href ?? null;
			if (toHref === null) {
				toIdle();
				return;
			}
			if (state.kind === 'announced') {
				const u = state.u;
				if (nav.type === 'popstate') {
					wait(readPosition(toHref), toHref);
				} else if (nav.type === 'goto' && pathOf(toHref) === pathOf(u)) {
					// Le `goto` de normalisation a supplanté le `popstate` : la position est celle de l'adresse annoncée.
					wait(readPosition(u), toHref);
				} else {
					toIdle();
				}
				return;
			}
			if (state.kind === 'waiting') {
				if (nav.type === 'goto' && pathOf(toHref) === pathOf(state.w)) {
					state.w = toHref;
					return;
				}
				toIdle();
				return;
			}
			// Repos : un *Retour* pressé pendant une navigation arrive sans annonce.
			if (nav.type === 'popstate') wait(readPosition(toHref), toHref);
		},

		destroy(): void {
			toIdle();
		},
	};
}

/**
 * Installe le module de *Retour*. À appeler **une fois**, pendant l'initialisation de
 * `routes/(app)/+layout.svelte`.
 */
export function installReturnScroll(): void {
	const rs = createReturnScroll();
	beforeNavigate((nav) => rs.before(nav));
	afterNavigate((nav) => rs.after(nav));
	onDestroy(() => rs.destroy());
}
