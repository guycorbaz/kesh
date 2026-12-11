/**
 * Gardes de dépôt sur les **assertions** des tests (story 94-4) : trois défauts de
 * tests qui passent au vert sans rien prouver, et qui reviennent sans garde.
 *
 * - **G1** (#1148, #1144) : aucun test ne fige un espace fin (U+202F, U+2009) écrit en
 *   littéral ou en échappement. La sortie d'`Intl` change avec ICU ; un test qui la
 *   recopie rougit à la montée d'ICU, sans qu'aucun comportement de Kesh ait changé.
 * - **G2** (#1781, #1792, #1793) : un nombre nu (un à trois chiffres) cherché par
 *   `toContainText('1')` ou `textContent).toContain('1')` passe dès que le texte
 *   contient ce chiffre n'importe où (une date, un autre décompte).
 * - **G-NAME** (#1244) : la limite `NAME_MAX` recopiée par l'écran des paramètres est
 *   celle de la source Rust (`kesh-qrbill`).
 *
 * Les motifs et les sondes se forment par code : ce fichier se lit lui-même comme les
 * autres tests, sans exemption ni compte par fichier.
 *
 * Angles morts assumés (cas rares, rien de codé) :
 * - G1 ne voit pas un glyphe **formé par code** (`String.fromCharCode(…)`, `0x…`) :
 *   les neuf sites actuels sont des assertions négatives ou des entrées de saisie ;
 *   ni U+00A0 ; ni les fichiers de données JSON (`opening-amount-cases.json`, entrées
 *   de saisie) ; ni les dates figées au glyphe près.
 * - G2 ne voit que les chaînes littérales de un à trois chiffres : `String(n)`, un
 *   gabarit, un attribut (`title`) ou `textContent?.` ne sont pas relevés, ni une
 *   assertion négative (`.not.toContain('999')`, `TrialBalanceView.test.ts`).
 * - G-NAME ne voit pas `trim()` / `str::trim` (U+0085 : #992), ni les deux
 *   `maxlength={70}` de `ContactPersonsManager.svelte`.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { sansCommentaires } from './utils/sans-commentaires.test-helper';

// Chemins relatifs au cwd de vitest (la racine `frontend/`).
const SRC = 'src';
const TESTS = 'tests';
const E2E = 'tests/e2e';
const SOURCE_RUST = '../crates/kesh-qrbill/src/validation.rs';
const DOSSIERS_REGLAGES = ['src/routes/(app)/settings', 'src/lib/features/settings'];

function fichiers(dir: string, garde: (chemin: string) => boolean): string[] {
	const out: string[] = [];
	for (const nom of readdirSync(dir)) {
		if (nom === 'node_modules') continue;
		const chemin = join(dir, nom);
		if (statSync(chemin).isDirectory()) out.push(...fichiers(chemin, garde));
		else if (garde(chemin)) out.push(chemin);
	}
	return out.sort();
}

/**
 * Le texte sans ses lignes de commentaire : celles qui commencent, après des espaces, par un
 * double oblique, un oblique-étoile ou une étoile. Pas `sansCommentaires` : un glob de route
 * (une chaîne `'**` puis un oblique) y ouvre un « commentaire » de bloc qui avale des centaines de
 * lignes. Un commentaire de fin de ligne qui citerait le motif rougirait la garde (refus bruyant).
 */
const sansLignesDeCommentaire = (texte: string) =>
	texte
		.split('\n')
		.filter((l) => !/^\s*(\/\/|\/\*|\*)/.test(l))
		.join('\n');

const estTestSrc = (c: string) => /\.test\.[a-z.]+$/.test(c);
const lire = (c: string) => readFileSync(c, 'utf-8');

describe('G1 : aucun espace fin figé dans un test (#1148, #1144)', () => {
	const fin = String.fromCharCode(0x202f);
	const mince = String.fromCharCode(0x2009);
	const barre = String.fromCharCode(92);
	// Le glyphe lui-même, ou son échappement `\uXXXX` / `\u{XXXX}` (casse indifférente).
	const MOTIF = new RegExp(`[${fin}${mince}]|${barre}${barre}u\\{?(?:202f|2009)\\}?`, 'i');

	const sondes = (hex: string, glyphe: string) => [
		`x${glyphe}y`,
		`x${barre}u${hex}y`,
		`x${barre}u{${hex}}y`,
	];

	it('voit le glyphe, son échappement et sa forme à accolades, pour chacun des deux', () => {
		const vues = [...sondes('202f', fin), ...sondes('2009', mince), ...sondes('202F', fin)].map((s) =>
			MOTIF.test(s),
		);
		expect(vues).toHaveLength(9);
		expect(vues.every(Boolean)).toBe(true);
	});

	it('ne voit pas une forme formée par code ni un autre échappement', () => {
		expect(MOTIF.test('String.fromCharCode(0x202f)')).toBe(false);
		expect(MOTIF.test(`x${barre}u00a0y`)).toBe(false);
		expect(MOTIF.test('x y')).toBe(false);
	});

	it('aucun test ne porte U+202F ni U+2009, littéral ou échappé', () => {
		const lus = [
			...fichiers(SRC, estTestSrc),
			...fichiers(TESTS, (c) => c.endsWith('.ts')),
		];
		expect(lus.length).toBeGreaterThan(500);
		const fautifs = lus.filter((c) => MOTIF.test(lire(c)));
		expect(fautifs).toEqual([]);
	});
});

describe('G2 : aucun nombre nu cherché dans un texte (#1781, #1792, #1793)', () => {
	const NU = String.raw`['"\x60]\d{1,3}['"\x60]\s*[,)]`;
	const E2E_MOTIF = new RegExp(String.raw`toContainText\(\s*` + NU);
	const VITEST_MOTIF = new RegExp(String.raw`textContent\)\.toContain\(\s*` + NU);

	it('voit le nombre nu, sa forme à option, et la même chaîne en `toContain`', () => {
		expect(E2E_MOTIF.test(`await expect(x).${'toContain' + 'Text'}('1')`)).toBe(true);
		expect(E2E_MOTIF.test(`x.${'toContain' + 'Text'}('320', { timeout: 5000 })`)).toBe(true);
		expect(VITEST_MOTIF.test(`expect(a.${'text' + 'Content'}).toContain("12")`)).toBe(true);
	});

	it('ne voit ni un motif borné ni un identifiant de quatre chiffres', () => {
		expect(E2E_MOTIF.test(`x.${'toContain' + 'Text'}(/\\b70\\b/)`)).toBe(false);
		expect(E2E_MOTIF.test(`x.${'toContain' + 'Text'}('1000')`)).toBe(false);
		expect(VITEST_MOTIF.test(`expect(a.${'text' + 'Content'}).toContain('1000')`)).toBe(false);
	});

	it('un glob de route ne cache pas le code qui suit : la sonde « glob puis nombre nu » est vue', () => {
		const glob = `await page.route('**/api/v1/invoices/*/dunning-pause', async (route) => {`;
		const nu = `await expect(x).${'toContain' + 'Text'}('1');`;
		const source = ['// commentaire', glob, nu, '/** un commentaire plus loin */'].join('\n');
		// L'ancien extracteur y voit un `/*` : le code qui suit disparaît (faux négatif).
		expect(E2E_MOTIF.test(sansCommentaires(source))).toBe(false);
		expect(E2E_MOTIF.test(sansLignesDeCommentaire(source))).toBe(true);
		// Une ligne de commentaire citant le motif reste écartée.
		expect(E2E_MOTIF.test(sansLignesDeCommentaire(`   // ${nu}\n * ${nu}\n/* ${nu} */`))).toBe(false);
	});

	it('aucun spec E2E ne cherche un nombre nu', () => {
		const specs = fichiers(E2E, (c) => c.endsWith('.spec.ts'));
		expect(specs.length).toBeGreaterThan(100);
		const fautifs = specs.filter((c) => E2E_MOTIF.test(sansLignesDeCommentaire(lire(c))));
		expect(fautifs).toEqual([]);
	});

	it('aucun test Vitest ne cherche un nombre nu dans un textContent', () => {
		const tests = fichiers(SRC, (c) => c.endsWith('.test.ts'));
		expect(tests.length).toBeGreaterThan(400);
		const fautifs = tests.filter((c) => VITEST_MOTIF.test(sansLignesDeCommentaire(lire(c))));
		expect(fautifs).toEqual([]);
	});
});

describe('G-NAME : la limite du nom de société recopiée par l’écran (#1244)', () => {
	it('égale NAME_MAX de kesh-qrbill', () => {
		const rust = lire(SOURCE_RUST).match(/pub const NAME_MAX: usize = (\d+);/);
		expect(rust).not.toBeNull();
		const attendu = Number(rust![1]);

		const recopies: { fichier: string; valeur: number }[] = [];
		for (const dossier of DOSSIERS_REGLAGES) {
			const sources = fichiers(
				dossier,
				(c) => /\.(svelte|ts)$/.test(c) && !estTestSrc(c),
			);
			for (const fichier of sources) {
				const texte = sansCommentaires(lire(fichier));
				for (const m of texte.matchAll(/\bconst NAME_MAX\s*=\s*(\d+)/g)) {
					recopies.push({ fichier, valeur: Number(m[1]) });
				}
			}
		}
		// Plancher : une constante déménagée hors de ces dossiers rougit, elle ne passe pas à vide.
		expect(recopies.length).toBeGreaterThanOrEqual(1);
		expect(recopies.filter((r) => r.valeur !== attendu)).toEqual([]);
	});
});
