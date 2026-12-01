// Story 56-2 (D5, AC-5) — le module de *Retour* : la table adresse → position, l'automate à trois états
// (repos, annoncé, attente) et l'application de la position. Les rappels de navigation sont appelés dans
// l'ordre où SvelteKit les appelle ; `ResizeObserver`, `scrollTo`, la hauteur de la page et le stockage
// sont simulés.
//
// ⚠️ Chaque cas nomme la mutation qu'il tue.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const nav = vi.hoisted(() => ({
	before: [] as Array<(n: unknown) => void>,
	after: [] as Array<(n: unknown) => void>,
	destroy: [] as Array<() => void>,
}));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: (fn: (n: unknown) => void) => nav.after.push(fn),
}));
vi.mock('svelte', async (orig) => ({
	...(await orig<typeof import('svelte')>()),
	onDestroy: (fn: () => void) => nav.destroy.push(fn),
}));

import {
	createReturnScroll,
	installReturnScroll,
	readPosition,
	writePosition,
	RETURN_SCROLL_MAX_ENTRIES,
	RETURN_SCROLL_STORAGE_KEY,
	type NavLike,
	type ReturnScroll,
} from './return-scroll.svelte';

const ORIGIN = 'http://localhost';
const href = (p: string) => `${ORIGIN}${p}`;
const url = (p: string) => new URL(href(p));

/** Une navigation : `from` nul simule `enter` (`from.url` nul en `ssr = false`). */
function n(type: string, from: string | null, to: string | null): NavLike {
	return { type, from: { url: from === null ? null : url(from) }, to: to === null ? null : { url: url(to) } };
}

// --- Simulations ------------------------------------------------------------------------------------

class FakeObserver {
	static all: FakeObserver[] = [];
	active = false;
	constructor(public cb: () => void) {
		FakeObserver.all.push(this);
	}
	observe() {
		this.active = true;
	}
	disconnect() {
		this.active = false;
	}
}
function resize(): void {
	for (const o of FakeObserver.all) if (o.active) o.cb();
}
const activeObservers = () => FakeObserver.all.filter((o) => o.active).length;

let scrollHeight = 0;
let clientHeight = 400;
function setScroll(x: number, y: number): void {
	Object.defineProperty(window, 'scrollX', { value: x, configurable: true });
	Object.defineProperty(window, 'scrollY', { value: y, configurable: true });
}
let scrollTo: ReturnType<typeof vi.fn>;

beforeEach(() => {
	vi.useFakeTimers();
	sessionStorage.clear();
	FakeObserver.all = [];
	vi.stubGlobal('ResizeObserver', FakeObserver);
	scrollHeight = 400;
	clientHeight = 400;
	Object.defineProperty(document.documentElement, 'scrollHeight', { get: () => scrollHeight, configurable: true });
	Object.defineProperty(document.documentElement, 'clientHeight', { get: () => clientHeight, configurable: true });
	scrollTo = vi.fn();
	window.scrollTo = scrollTo as unknown as typeof window.scrollTo;
	setScroll(0, 0);
	document.body.innerHTML = '';
});

afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllGlobals();
});

/** *Retour* de `/b` vers `/a` : `beforeNavigate` puis `afterNavigate` de type `popstate`. */
function back(rs: ReturnScroll, from: string, to: string): void {
	rs.before(n('popstate', from, to));
	rs.after(n('popstate', from, to));
}

/** La page `/a` défilée à `y`, quittée par un lien vers `/b`. */
function leaveByLink(rs: ReturnScroll, from: string, to: string, x: number, y: number): void {
	setScroll(x, y);
	rs.before(n('link', from, to));
	rs.after(n('link', from, to));
	setScroll(0, 0);
}

describe('return-scroll (56-2, AC-5) — appliquer', () => {
	it('application immédiate quand la page est déjà assez haute (mutation : attente même si haute)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		scrollHeight = 1300;
		back(rs, '/b', '/a');
		expect(scrollTo).toHaveBeenCalledTimes(1);
		expect(scrollTo).toHaveBeenCalledWith(0, 800);
		expect(rs.state).toBe('idle');
	});

	it('application après agrandissement (mutation : `ResizeObserver` absent)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		expect(scrollTo).not.toHaveBeenCalled();
		expect(rs.state).toBe('waiting');
		scrollHeight = 900;
		resize();
		expect(scrollTo).not.toHaveBeenCalled();
		scrollHeight = 1200;
		resize();
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 800);
		expect(rs.state).toBe('idle');
	});

	it('maximum fractionnaire : `y - 1` suffit (mutation : `>= y`)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800.5);
		scrollHeight = 1199.6; // 799.6 ≥ 799.5
		back(rs, '/b', '/a');
		expect(scrollTo).toHaveBeenCalledWith(0, 800.5);
	});

	it('`scrollTo(x, y)` avec la position horizontale (mutation : `scrollTo(0, y)`)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 120, 600);
		scrollHeight = 1200;
		back(rs, '/b', '/a');
		expect(scrollTo).toHaveBeenCalledWith(120, 600);
	});

	it('délai : au bout de trois secondes, la position est appliquée (mutation : délai omis)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		vi.advanceTimersByTime(2999);
		expect(scrollTo).not.toHaveBeenCalled();
		vi.advanceTimersByTime(1);
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 800);
		expect(rs.state).toBe('idle');
	});

	it('nettoyage après application : observateur, minuterie et écouteurs retirés (mutation : nettoyage omis)', () => {
		const rs = createReturnScroll();
		const remove = vi.spyOn(window, 'removeEventListener');
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		scrollHeight = 1200;
		resize();
		expect(activeObservers()).toBe(0);
		expect(remove.mock.calls.map((c) => c[0]).sort()).toEqual(['keydown', 'pointerdown', 'touchstart', 'wheel']);
		vi.advanceTimersByTime(5000);
		expect(scrollTo).toHaveBeenCalledTimes(1);
		remove.mockRestore();
	});

	it('nettoyage au démontage : rien n’est appliqué ensuite (mutation : `destroy` sans nettoyage)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		rs.destroy();
		expect(activeObservers()).toBe(0);
		vi.advanceTimersByTime(5000);
		scrollHeight = 2000;
		resize();
		expect(scrollTo).not.toHaveBeenCalled();
		expect(rs.state).toBe('idle');
	});

	it('cible absente de la table : repos, aucun `scrollTo` (mutation : attente sur une position nulle)', () => {
		const rs = createReturnScroll();
		back(rs, '/b', '/a');
		expect(rs.state).toBe('idle');
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
	});

	it('un `[data-scroll-target]` apparu pendant l’attente : aucune application (mutation : la ligne ne prime pas)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		const tr = document.createElement('div');
		tr.setAttribute('data-scroll-target', '');
		document.body.appendChild(tr);
		scrollHeight = 2000;
		resize();
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
		expect(rs.state).toBe('idle');
	});

	it('un `[data-scroll-target]` présent dès l’arrivée, page haute : aucune application', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		document.body.innerHTML = '<table><tr data-scroll-target></tr></table>';
		scrollHeight = 2000;
		back(rs, '/b', '/a');
		expect(scrollTo).not.toHaveBeenCalled();
	});
});

describe('return-scroll (56-2, AC-5) — gestes', () => {
	function waiting(): ReturnScroll {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		expect(rs.state).toBe('waiting');
		return rs;
	}
	const gestures: Array<[string, () => Event]> = [
		['wheel', () => new WheelEvent('wheel', { deltaY: 40 })],
		['touchstart', () => new Event('touchstart')],
		['keydown', () => new KeyboardEvent('keydown', { key: 'PageDown' })],
		['pointerdown', () => new MouseEvent('pointerdown', { button: 0 })],
	];
	for (const [name, make] of gestures) {
		it(`arrêt sur ${name} (mutation : écouteur ${name} absent)`, () => {
			const rs = waiting();
			vi.advanceTimersByTime(301);
			window.dispatchEvent(make());
			expect(rs.state).toBe('idle');
			scrollHeight = 2000;
			resize();
			vi.advanceTimersByTime(5000);
			expect(scrollTo).not.toHaveBeenCalled();
		});
	}

	it('aucun arrêt sur une touche de navigation, ni sur un modificateur seul (mutation : toute touche arrête)', () => {
		const rs = waiting();
		vi.advanceTimersByTime(301);
		for (const init of [
			{ key: 'ArrowLeft', altKey: true },
			{ key: 'ArrowRight', metaKey: true },
			{ key: 'BrowserBack' },
			{ key: 'Alt' },
			{ key: 'AltGraph' },
			{ key: 'Control' },
			{ key: 'Meta' },
			{ key: 'Shift' },
		]) {
			window.dispatchEvent(new KeyboardEvent('keydown', init));
		}
		expect(rs.state).toBe('waiting');
	});

	it('les boutons 3 et 4 de la souris n’arrêtent rien (mutation : tout `pointerdown` arrête)', () => {
		const rs = waiting();
		vi.advanceTimersByTime(301);
		window.dispatchEvent(new MouseEvent('pointerdown', { button: 3 }));
		window.dispatchEvent(new MouseEvent('pointerdown', { button: 4 }));
		expect(rs.state).toBe('waiting');
	});

	it('un `wheel` des 300 premières ms est ignoré (mutation : délai de grâce omis)', () => {
		const rs = waiting();
		vi.advanceTimersByTime(299);
		window.dispatchEvent(new WheelEvent('wheel', { deltaY: 40 }));
		expect(rs.state).toBe('waiting');
	});

	it('un `touchstart` des 300 premières ms est ignoré, comme le `wheel` (inertie)', () => {
		const rs = waiting();
		vi.advanceTimersByTime(100);
		window.dispatchEvent(new Event('touchstart'));
		expect(rs.state).toBe('waiting');
	});

	// Revue P1 (R5) — un choix (clic, Entrée, Espace) pendant la grâce arrête l'attente : un tri, une page ou
	// un onglet traduits par un `goto` du même chemin ne doivent pas voir la position s'appliquer après eux.
	const choices: Array<[string, () => Event]> = [
		['un clic (bouton 0)', () => new MouseEvent('pointerdown', { button: 0 })],
		['Entrée', () => new KeyboardEvent('keydown', { key: 'Enter' })],
		['Espace', () => new KeyboardEvent('keydown', { key: ' ' })],
	];
	for (const [name, make] of choices) {
		it(`${name} pendant la grâce arrête l’attente, même suivi d’un \`goto\` du même chemin (mutation : tout geste ignoré pendant la grâce)`, () => {
			const rs = waiting();
			vi.advanceTimersByTime(100);
			window.dispatchEvent(make());
			expect(rs.state).toBe('idle');
			rs.before(n('goto', '/a', '/a?tri=2'));
			rs.after(n('goto', '/a', '/a?tri=2'));
			scrollHeight = 2000;
			resize();
			vi.advanceTimersByTime(5000);
			expect(scrollTo).not.toHaveBeenCalled();
		});
	}

	// Revue P2 (R2-1) — le `pointerdown` d'un toucher porte `button === 0` : pendant la grâce, il est l'inertie du
	// geste de *Retour* comme le `touchstart` qui le précède, non un choix ; après la grâce, il arrête l'attente.
	const touchDown = (): Event => {
		const e = new MouseEvent('pointerdown', { button: 0 });
		Object.defineProperty(e, 'pointerType', { value: 'touch' });
		return e;
	};
	it('un `pointerdown` tactile pendant la grâce est ignoré (mutation : le toucher compté comme un choix)', () => {
		const rs = waiting();
		vi.advanceTimersByTime(100);
		window.dispatchEvent(touchDown());
		expect(rs.state).toBe('waiting');
	});
	it('un `pointerdown` tactile après la grâce arrête l’attente', () => {
		const rs = waiting();
		vi.advanceTimersByTime(301);
		window.dispatchEvent(touchDown());
		expect(rs.state).toBe('idle');
	});

	it('une touche Entrée répétée (encore enfoncée) pendant la grâce est ignorée', () => {
		const rs = waiting();
		vi.advanceTimersByTime(100);
		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', repeat: true }));
		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'PageDown' }));
		window.dispatchEvent(new MouseEvent('pointerdown', { button: 2 }));
		expect(rs.state).toBe('waiting');
	});

	it('un `wheel` horizontal est ignoré (mutation : `|deltaX| > |deltaY|` non testé)', () => {
		const rs = waiting();
		vi.advanceTimersByTime(301);
		window.dispatchEvent(new WheelEvent('wheel', { deltaX: -60, deltaY: 5 }));
		expect(rs.state).toBe('waiting');
	});
});

describe('return-scroll (56-2, AC-5) — l’automate', () => {
	it('repos sur `link` pendant l’attente (mutation : l’attente survit à un lien)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		rs.before(n('link', '/a', '/c'));
		expect(rs.state).toBe('idle');
		rs.after(n('link', '/a', '/c'));
		scrollHeight = 2000;
		resize();
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
	});

	it('repos sur un `goto` vers un autre chemin pendant l’attente', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		rs.before(n('goto', '/a', '/c'));
		expect(rs.state).toBe('idle');
	});

	it('`leave` pendant l’attente : repos', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		rs.before({ type: 'leave', from: { url: url('/a') }, to: null });
		expect(rs.state).toBe('idle');
	});

	it('attente gardée, cible non relue, sur un `goto` du même chemin qui change l’adresse (mutation : relecture de la table)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a?x=1', '/b', 0, 800);
		writePosition(href('/a?x=1&tri=2'), 0, 50);
		back(rs, '/b', '/a?x=1');
		rs.before(n('goto', '/a?x=1', '/a?x=1&tri=2'));
		rs.after(n('goto', '/a?x=1', '/a?x=1&tri=2'));
		expect(rs.state).toBe('waiting');
		scrollHeight = 1300;
		resize();
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 800);
	});

	it('un `goto` du même chemin redirigé ailleurs (`afterNavigate` vers `/c`) : repos, aucun `scrollTo` (mutation : `toIdle` omis dans `after` en attente)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		rs.before(n('goto', '/a', '/a?x=1'));
		expect(rs.state).toBe('waiting');
		rs.after(n('goto', '/a', '/c'));
		expect(rs.state).toBe('idle');
		scrollHeight = 2000;
		resize();
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
	});

	it('aucune écriture de la table pour l’adresse en attente (mutation : Départ sans exception)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		setScroll(0, 12); // page encore courte : position fausse
		rs.before(n('goto', '/a', '/a?tri=1'));
		expect(readPosition(href('/a'))?.y).toBe(800);
	});

	it('cible lue sur `u` quand un `goto` du même chemin a supplanté le `popstate` (mutation : lecture sur `to`)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/journal-entries?dateFrom=2026-01-01', '/journal-entries/7', 0, 900);
		rs.before(n('popstate', '/journal-entries/7', '/journal-entries?dateFrom=2026-01-01'));
		// Le `goto` de normalisation (pas de `beforeNavigate` pendant une navigation) ; aucun `afterNavigate` du popstate.
		rs.after(n('goto', '/journal-entries/7', '/journal-entries?dateFrom=2026-01-01&limit=50'));
		expect(rs.state).toBe('waiting');
		scrollHeight = 1400;
		resize();
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 900);
	});

	it('`popstate` dont `to` est absente de la table et `from` présente : repos (mutation : repli sur `from`)', () => {
		const rs = createReturnScroll();
		writePosition(href('/b'), 0, 700);
		rs.before(n('popstate', '/b', '/a'));
		setScroll(0, 0);
		rs.after(n('popstate', '/b', '/a'));
		expect(rs.state).toBe('idle');
		scrollHeight = 2000;
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
	});

	it('`popstate` redirigé hors de `(app)` : aucun `scrollTo`', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		rs.before(n('popstate', '/b', '/a'));
		// Le layout est démonté : ses rappels sont retirés, `onDestroy` appelé.
		rs.destroy();
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
	});

	it('`link`, et `goto` vers un autre chemin, en annoncé sans `beforeNavigate` : repos, sans application', () => {
		for (const type of ['link', 'goto']) {
			sessionStorage.clear();
			const rs = createReturnScroll();
			leaveByLink(rs, '/a', '/b', 0, 800);
			writePosition(href('/c'), 0, 500);
			rs.before(n('popstate', '/b', '/a'));
			rs.after(n(type, '/b', '/c'));
			expect(rs.state).toBe('idle');
		}
		scrollHeight = 2000;
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
	});

	it('second *Retour* pendant l’attente : minuterie et observateur du premier annulés (mutation : nettoyage omis)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 300);
		leaveByLink(rs, '/b', '/c', 0, 900);
		back(rs, '/c', '/b'); // attente de 900 sur /b
		expect(rs.state).toBe('waiting');
		back(rs, '/b', '/a'); // attente de 300 sur /a
		expect(activeObservers()).toBe(1);
		scrollHeight = 2000;
		resize();
		vi.advanceTimersByTime(5000);
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 300);
	});

	it('transition après le Départ : un second *Retour* pendant l’attente laisse `table[w]` inchangée', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 300);
		leaveByLink(rs, '/b', '/c', 0, 900);
		back(rs, '/c', '/b');
		setScroll(0, 20);
		rs.before(n('popstate', '/b', '/a'));
		expect(readPosition(href('/b'))?.y).toBe(900);
	});

	it('un `link` dans les 300 ms laisse `table[w]` inchangée', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		back(rs, '/b', '/a');
		vi.advanceTimersByTime(100);
		setScroll(0, 30);
		rs.before(n('link', '/a', '/c'));
		expect(readPosition(href('/a'))?.y).toBe(800);
	});

	it('`popstate` annulé suivi d’un `link` : repos, rien n’est appliqué (D12)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		writePosition(href('/c'), 0, 600);
		rs.before(n('popstate', '/b', '/a')); // annulé par la garde : aucun afterNavigate
		expect(rs.state).toBe('announced');
		rs.before(n('link', '/b', '/c'));
		expect(rs.state).toBe('idle');
		rs.after(n('link', '/b', '/c'));
		scrollHeight = 2000;
		vi.advanceTimersByTime(5000);
		expect(scrollTo).not.toHaveBeenCalled();
		// Puis un *Retour* : la position est rendue.
		back(rs, '/c', '/b');
		expect(scrollTo).toHaveBeenCalled();
	});

	it('`popstate` annulé puis rejoué par *Quitter sans enregistrer* (`history.go`) : la position est rendue (D12)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		rs.before(n('popstate', '/b', '/a')); // annulé
		back(rs, '/b', '/a'); // rejoué
		scrollHeight = 1300;
		resize();
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 800);
	});

	it('un `beforeNavigate` reçu en annoncé ramène au repos (`popstate` annulé)', () => {
		const rs = createReturnScroll();
		rs.before(n('popstate', '/b', '/a'));
		rs.before(n('goto', '/b', '/b?x=1'));
		expect(rs.state).toBe('idle');
	});

	it('deux *Retour* rapides, le second sans `beforeNavigate` : seule la position du second s’applique', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 300);
		leaveByLink(rs, '/b', '/c', 0, 900);
		rs.before(n('popstate', '/c', '/b'));
		// Le second *Retour* part pendant le premier : pas de `beforeNavigate`, et le premier n'a pas d'`afterNavigate`.
		rs.after(n('popstate', '/c', '/a'));
		scrollHeight = 2000;
		resize();
		expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 300);
	});

	it('un `popstate` non annoncé, depuis le repos : la position est rendue (mutation : ignoré au repos)', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 800);
		scrollHeight = 1300;
		rs.after(n('popstate', '/b', '/a'));
		expect(scrollTo).toHaveBeenCalledWith(0, 800);
	});

	it('aucune action à `link` ni à `enter` (`from.url` nul) : aucune erreur, aucun `scrollTo`', () => {
		const rs = createReturnScroll();
		writePosition(href('/a'), 0, 800);
		scrollHeight = 2000;
		expect(() => rs.after(n('enter', null, '/a'))).not.toThrow();
		rs.before(n('link', '/a', '/b'));
		rs.after(n('link', '/a', '/b'));
		expect(scrollTo).not.toHaveBeenCalled();
		expect(rs.state).toBe('idle');
	});

	it('*Suivant* est un `popstate` comme *Retour* : la position est rendue', () => {
		const rs = createReturnScroll();
		leaveByLink(rs, '/a', '/b', 0, 200);
		setScroll(0, 650);
		rs.before(n('popstate', '/b', '/a'));
		rs.after(n('popstate', '/b', '/a'));
		scrollHeight = 2000;
		resize();
		// *Suivant* vers /b, quittée à 650.
		rs.before(n('popstate', '/a', '/b'));
		rs.after(n('popstate', '/a', '/b'));
		expect(scrollTo).toHaveBeenLastCalledWith(0, 650);
	});
});

describe('return-scroll (56-2, AC-5) — la table', () => {
	it('table bornée à 50 : la moins récemment écrite part la première (mutation : la plus ancienne lue)', () => {
		for (let i = 0; i < RETURN_SCROLL_MAX_ENTRIES + 1; i++) writePosition(href(`/p${i}`), 0, i);
		// Réécrire /p1 la rend la plus récente : /p0 part, /p1 reste.
		writePosition(href('/p1'), 0, 1);
		writePosition(href('/p52'), 0, 52);
		expect(readPosition(href('/p0'))).toBeNull();
		expect(readPosition(href('/p1'))?.y).toBe(1);
		expect(readPosition(href('/p2'))).toBeNull();
		expect(JSON.parse(sessionStorage.getItem(RETURN_SCROLL_STORAGE_KEY)!)).toHaveLength(RETURN_SCROLL_MAX_ENTRIES);
	});

	it('stockage en échec ou table illisible : ignorés, sans erreur', () => {
		sessionStorage.setItem(RETURN_SCROLL_STORAGE_KEY, '{pas du json');
		expect(readPosition(href('/a'))).toBeNull();
		const set = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
			throw new Error('QuotaExceededError');
		});
		const rs = createReturnScroll();
		expect(() => leaveByLink(rs, '/a', '/b', 0, 800)).not.toThrow();
		expect(() => back(rs, '/b', '/a')).not.toThrow();
		set.mockRestore();
		const get = vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
			throw new Error('SecurityError');
		});
		expect(readPosition(href('/a'))).toBeNull();
		get.mockRestore();
	});
});

describe('return-scroll (56-2, AC-5) — l’installation', () => {
	it('`installReturnScroll` pose `beforeNavigate`, `afterNavigate` et `onDestroy`, une fois chacun', () => {
		nav.before.length = 0;
		nav.after.length = 0;
		nav.destroy.length = 0;
		installReturnScroll();
		expect([nav.before.length, nav.after.length, nav.destroy.length]).toEqual([1, 1, 1]);
		setScroll(0, 800);
		nav.before[0](n('link', '/a', '/b'));
		nav.after[0](n('link', '/a', '/b'));
		nav.before[0](n('popstate', '/b', '/a'));
		nav.after[0](n('popstate', '/b', '/a'));
		nav.destroy[0]();
		expect(activeObservers()).toBe(0);
	});
});
