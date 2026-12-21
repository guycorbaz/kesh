// @vitest-environment node
/**
 * Story 98-2 (#645, #996, #1971) — les couleurs de texte et de champ du thème se lisent (AC5, AC3).
 *
 * Les paires sont écrites en toutes lettres, les valeurs sont LUES dans `app.css` : changer une
 * couleur sans la mesurer fait rougir ce fichier.
 *
 * Un texte d'état (`text-warning`) ne lit pas la même variable que sa bordure (`border-warning`) :
 * Tailwind 4 cherche `--text-color-*`, `--border-color-*` et `--background-color-*` avant
 * `--color-*`. Sa documentation cite peu ces espaces de noms ; on demande donc au moteur quelle
 * variable chaque classe lit, et une version qui les retirerait rougit ici.
 *
 * Ce qu'elle ne voit pas : un texte posé sur le fond d'un ancêtre. Elle tient des paires, non
 * chaque emboîtement ; les contrôles axe des E2E couvrent leurs écrans.
 */
import { beforeAll, describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { blend, contrastRatio, type Rgb } from '../../../../tests/e2e/helpers/contrast';
import { blocTheme } from '../../../../tests/e2e/helpers/theme';

const CSS = readFileSync('src/app.css', 'utf8');
const THEME = blocTheme(CSS);

/** Valeur `#rrggbb` d'une variable du `@theme`, nommée en entier. */
function variable(nom: string): string {
	const m = new RegExp(`(?:^|[\\s;])${nom}:\\s*(#[0-9a-f]{6})\\s*;`, 'i').exec(THEME);
	if (!m) throw new Error(`app.css : ${nom} n'est pas définie en #rrggbb dans @theme`);
	return m[1];
}

/** Classe → variable qu'elle doit lire. */
const TEXTES: Record<string, string> = {
	'text-success': '--text-color-success',
	'text-warning': '--text-color-warning',
	'text-info': '--text-color-info',
	'text-error': '--text-color-error',
	'text-text-muted': '--text-color-text-muted',
	'text-muted-foreground': '--color-muted-foreground',
};
const FONDS = [
	'--color-surface',
	'--color-surface-alt',
	'--color-muted',
	'--color-warning-soft',
	'--color-error-soft',
];

let cssDe: (classes: string[]) => (string | null)[];
beforeAll(async () => {
	const { __unstable__loadDesignSystem } = await import('@tailwindcss/node');
	const ds = await __unstable__loadDesignSystem(CSS, { base: resolve('src') });
	cssDe = (classes) => ds.candidatesToCss(classes);
}, 60_000);

describe('AC5 — textes d’état et textes secondaires', () => {
	for (const [classe, nom] of Object.entries(TEXTES)) {
		it.each(FONDS)(`${classe} sur %s : 4,5:1 au moins`, (fond) => {
			expect(contrastRatio(variable(nom), variable(fond))).toBeGreaterThanOrEqual(4.5);
		});
	}

	it('la seconde ligne de l’infobulle comptable (fond à 80 % sur le texte courant) : 4,5:1 au moins', () => {
		const fond = variable('--color-foreground');
		const texte = blend(variable('--color-background'), fond, 0.8);
		expect(contrastRatio(texte, fond)).toBeGreaterThanOrEqual(4.5);
	});

	it('sonde : le calcul refuse l’ancien orange (#d97706 sur blanc)', () => {
		expect(contrastRatio('#d97706', '#ffffff')).toBeLessThan(4.5);
	});
});

describe('AC3 — bord des champs', () => {
	it.each(['--color-surface', '--color-surface-alt', '--color-muted'])('3:1 au moins sur %s', (fond) => {
		expect(contrastRatio(variable('--border-color-input'), variable(fond))).toBeGreaterThanOrEqual(3);
	});
});

describe('la variable que lit chaque classe, selon Tailwind', () => {
	it.each([
		...Object.entries(TEXTES),
		['border-warning', '--color-warning'],
		['border-error', '--color-error'],
		['bg-success', '--color-success'],
		['bg-info', '--color-info'],
		['border-input', '--border-color-input'],
		['bg-input', '--background-color-input'],
	])('%s lit %s', (classe, nom) => {
		expect(cssDe([classe])[0]).toContain(`var(${nom})`);
	});
});

describe('AC8 — le variant dark ne suit pas le système', () => {
	it('se compile sous la classe .dark, sans prefers-color-scheme', () => {
		const css = cssDe(['dark:bg-red-500'])[0];
		expect(css).not.toBeNull();
		expect(css).not.toContain('prefers-color-scheme');
		expect(css).toContain('.dark');
	});
});

// --- Couleurs de la palette de Tailwind écrites en clair ---

/** `oklch(L% C H)` → sRGB 0-255 (CSS Color 4), bornée au gamut. */
function oklchVersRgb(valeur: string): Rgb {
	const m = /^oklch\(([\d.]+)%\s+([\d.]+)\s+([\d.]+|none)\)$/.exec(valeur);
	if (!m) throw new Error(`couleur de palette illisible : ${valeur}`);
	const L = Number(m[1]) / 100;
	const h = (m[3] === 'none' ? 0 : Number(m[3])) * (Math.PI / 180);
	const [a, b] = [Number(m[2]) * Math.cos(h), Number(m[2]) * Math.sin(h)];
	const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const n = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
	const canal = (x: number) =>
		255 * Math.min(1, Math.max(0, x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055));
	return [
		canal(4.0767416621 * l - 3.3077115913 * n + 0.2309699292 * s),
		canal(-1.2684380046 * l + 2.6097574011 * n - 0.3413193965 * s),
		canal(-0.0041960863 * l - 0.7034186147 * n + 1.707614701 * s),
	];
}

const PALETTE = new Map(
	[
		...readFileSync('node_modules/tailwindcss/theme.css', 'utf8').matchAll(
			/--color-([a-z]+-\d+):\s*(oklch\([^)]*\));/g,
		),
	].map((m) => [m[1], m[2]]),
);

/**
 * Les `text-<palette>` sous 4,5:1 sur blanc, par fichier : aucun ne porte un texte à lire.
 * Liste close : elle ne fait que raccourcir.
 */
const PALES: Record<string, number> = {
	// Un tiret « — » masqué aux lecteurs d'écran.
	'lib/features/open-items/OpenItemsTable.svelte text-gray-400': 1,
	// Deux boutons désactivés, hors du critère WCAG 1.4.3.
	'lib/features/reports/ReportSelector.svelte text-gray-400': 2,
};

function sources(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dir, e.name);
		if (e.isDirectory()) return sources(chemin);
		return /\.(svelte|ts)$/.test(e.name) && !e.name.includes('.test.') ? [chemin] : [];
	});
}

/** Les classes `text-<palette>` d'un source, variantes retirées ; `dark:` écarté (inerte, AC8). */
function textesDePalette(source: string): string[] {
	return [...source.matchAll(/(?<![\w:-])((?:[\w-]+:)*)text-([a-z]+-\d+)(?![\w-])/g)]
		.filter((m) => !m[1].split(':').includes('dark') && PALETTE.has(m[2]))
		.map((m) => m[2]);
}

describe('textes de la palette de Tailwind écrits en clair', () => {
	it('la palette est lue, et la conversion rend les valeurs connues', () => {
		expect(PALETTE.size).toBeGreaterThan(200);
		// gray-400 = #99a1af en sRGB, 2,60:1 sur blanc.
		expect(contrastRatio(oklchVersRgb(PALETTE.get('gray-400')!), '#ffffff')).toBeCloseTo(2.6, 1);
	});

	it('sonde : le relevé voit une variante, écarte dark: et ce qui n’est pas une couleur', () => {
		expect(textesDePalette('hover:text-red-300 dark:text-red-400 text-sm context-gray-400')).toEqual([
			'red-300',
		]);
	});

	it('sous 4,5:1 sur blanc : la liste close, et rien d’autre', () => {
		const releve: Record<string, number> = {};
		for (const f of sources('src')) {
			for (const nom of textesDePalette(readFileSync(f, 'utf8'))) {
				if (contrastRatio(oklchVersRgb(PALETTE.get(nom)!), '#ffffff') >= 4.5) continue;
				const cle = `${f.replace(/\\/g, '/').slice('src/'.length)} text-${nom}`;
				releve[cle] = (releve[cle] ?? 0) + 1;
			}
		}
		expect(releve).toEqual(PALES);
	});
});

describe('112-5b (#1993, #1998) — le contour des boutons et des listes vides se voit', () => {
	const SRC = (f: string) => readFileSync(resolve('src/lib/components/ui', f), 'utf8');

	it('la variante `outline` du bouton emploie `border-input` (mutation : `border-border`)', () => {
		const ligne = SRC('button/button.svelte')
			.split('\n')
			.find((l) => /^\s*outline:/.test(l));
		expect(ligne).toBeDefined();
		expect(ligne).toMatch(/(^|[\s"])border-input(\s|")/);
		expect(ligne).not.toMatch(/(^|[\s"])border-border(\s|")/);
	});

	it('`EmptyState` emploie `border-input` (mutation : `border-border`)', () => {
		const src = SRC('empty-state/empty-state.svelte');
		expect(src).toMatch(/border-dashed border-input/);
		expect(src).not.toMatch(/border-dashed border-border/);
	});
});
