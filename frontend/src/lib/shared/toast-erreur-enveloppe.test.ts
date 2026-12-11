/**
 * Garde — Story 98-7 (#1893, T7) : rien ne contourne l'enveloppe de `toast.error`.
 *
 * `configurerToastErreur()` (`shared/utils/notify.ts`) rend durables tous les toasts d'erreur
 * en enveloppant `toast.error`. Cinq voies la contourneraient et rendraient un toast d'erreur
 * éphémère, ou perdraient son message : **réaffecter** `toast.error` ailleurs que dans
 * `notify.ts`, appeler **`toast(`** (la fonction nue, qui appelle `create` directement),
 * **`toast.promise(`**, **`toast.custom(`** (accepte `type: 'error'` tel quel) ou
 * **`toast.loading(`** (`toast.error(msg, { id })` sur son `id` serait avalé par le
 * dédoublonnage de l'enveloppe).
 *
 * **Angle mort écrit** : un `toast` importé sous un autre nom (`import { toast as t }`) n'est vu
 * que par la seconde vérification (l'import renommé est lui-même refusé).
 * Les fichiers de test sont hors périmètre.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

const RACINE = 'src'; // cwd = frontend/ (comme les autres gardes statiques)

function sources(rep: string): string[] {
	const out: string[] = [];
	for (const e of readdirSync(rep, { withFileTypes: true })) {
		const chemin = join(rep, e.name);
		if (e.isDirectory()) out.push(...sources(chemin));
		else if (/\.(ts|svelte)$/.test(e.name) && !/\.test\./.test(e.name)) out.push(chemin);
	}
	return out;
}

/** Sources de production : tout `src/` (hors fichiers de test). */
const FICHIERS = sources(RACINE);

/** Appels qui contournent l'enveloppe : la fonction nue et les méthodes `promise`, `custom`, `loading`. */
const APPELS_INTERDITS = /(?<![\w.$])toast\s*\(|\btoast\.(?:promise|custom|loading)\s*\(/;

const hors = (nom: string) => FICHIERS.filter((f) => !f.endsWith(nom));

describe('garde — l’enveloppe de toast.error n’est pas contournée (Story 98-7)', () => {
	it('le périmètre lu est non vide (sonde positive)', () => {
		expect(FICHIERS.length).toBeGreaterThan(200);
		expect(FICHIERS.some((f) => f.endsWith('notify.ts'))).toBe(true);
	});

	it('aucun fichier hors notify.ts ne réaffecte toast.error', () => {
		const fautifs = hors('utils/notify.ts').filter((f) =>
			/\btoast\.error\s*=[^=]/.test(readFileSync(f, 'utf-8'))
		);
		expect(fautifs).toEqual([]);
	});

	it('aucun fichier n’appelle toast(, toast.promise(, toast.custom( ni toast.loading(', () => {
		const fautifs = FICHIERS.filter((f) => APPELS_INTERDITS.test(readFileSync(f, 'utf-8')));
		expect(fautifs).toEqual([]);
	});

	it('aucun import renommé de toast', () => {
		const fautifs = FICHIERS.filter((f) =>
			/import\s*\{[^}]*\btoast\s+as\s+\w+/.test(readFileSync(f, 'utf-8'))
		);
		expect(fautifs).toEqual([]);
	});

	it('le motif voit bien une réaffectation, un appel nu, custom et loading (sondes positives)', () => {
		expect(APPELS_INTERDITS.test('toast.custom(Comp, { type: "error" })')).toBe(true);
		expect(APPELS_INTERDITS.test('const id = toast.loading("…")')).toBe(true);
		expect(APPELS_INTERDITS.test('toast.promise(p, {})')).toBe(true);
		expect(APPELS_INTERDITS.test('toast.error("x")')).toBe(false);
		expect(/\btoast\.error\s*=[^=]/.test('toast.error = vi.fn()')).toBe(true);
		expect(/(?<![\w.$])toast\s*\(/.test('toast("x")')).toBe(true);
		expect(/(?<![\w.$])toast\s*\(/.test('notify.toast("x")')).toBe(false);
	});
});
