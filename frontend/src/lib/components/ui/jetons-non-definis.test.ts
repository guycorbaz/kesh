// @vitest-environment node
/**
 * Garde d'ensemble clos des classes de couleur sans jeton défini — Story 28-1
 * (#640, AC7 (4), C-28-1-23, C-28-1-30, C-28-1-34, C-28-1-35).
 *
 * Le défaut d'origine de #640 : une classe de couleur (`bg-destructive`…) dont le
 * jeton n'est pas défini dans le `@theme` d'`app.css`. Tailwind v4 n'engendre
 * alors AUCUNE règle, en silence. Cette garde ne liste pas les formes correctes :
 * elle **inventorie les non-résolus** (CLAUDE.md, « Inventorier les sites NON
 * RÉSOLUS ») et exige qu'ils égalent une table fermée.
 *
 * ## Méthode
 *
 * 1. **Relevé** (`releverCandidats`) : dans tous les `.svelte` et `.ts` de `src/`
 *    (hors `.test.`), un mot suivi de `=` est d'abord retiré s'il ne commence pas par
 *    `class:` : c'est un nom d'attribut (`stroke-width="2"`, `text-anchor="end"`), jamais une
 *    classe (Story 98-2, #990). Puis le texte est découpé sur `` [\s"'`{}()=] `` — le `=` compris,
 *    pour que la directive `class:bg-x={…}` livre `bg-x` (C-28-1-34). Pour chaque
 *    morceau : préfixes de variante retirés (tout ce qui précède le dernier `:`,
 *    `class:` compris), puis un `!` initial ou final, puis une opacité `/<n>` finale ;
 *    il est retenu s'il s'écrit `<préfixe de couleur>-<nom>` (`MOTIF` ci-dessous).
 * 2. **Décision par Tailwind lui-même** : `__unstable__loadDesignSystem` de
 *    `@tailwindcss/node`, chargé sur `app.css`, puis `candidatesToCss`, qui rend
 *    `null` pour un candidat que rien ne résout. Les candidats qui ne sont pas des
 *    couleurs (`text-sm`, `border-b`, `text-right`) sont résolus par leur propre
 *    utilité et ne remontent donc pas.
 * 3. **Table fermée** des NOMS non résolus (`NON_DEFINIS`), vide depuis la
 *    Story 98-2. La garde rougit (a) si un nom neuf non défini apparaît, (b) si un nom
 *    listé devient défini sans que la table soit mise à jour.
 *
 * ## Ce qu'elle ne voit pas (angles morts assumés)
 *
 * - un nom suivi d'une ponctuation de prose (`text-foo.`) : l'ancre `$` l'écarte
 *   (angle mort 12) ; aucune classe ne s'écrit ainsi dans un attribut ;
 * - une classe construite par concaténation (`'bg-' + couleur`) ;
 * - un jeton défini mais mal choisi (contraste) : c'est l'objet d'autres gardes ;
 * - les fichiers `.js` de `src/` et `app.html`, non lus (aucune classe de couleur au
 *   2026-10-13) ;
 * - la table tient des NOMS, non des classes : un nom qu'on y inscrirait passerait sous
 *   toutes ses utilités ;
 * - le relevé lit TOUT le texte des `.svelte` et `.ts`, non les seules valeurs de
 *   `class` (les classes passent aussi par des chaînes de `cn(…)` en script) : un mot
 *   de prose ou un identifiant qui commence par `to-`, `from-` ou `via-` (`to-do`)
 *   serait relevé, et rougirait la garde au premier ajout s'il n'est pas une utilité.
 *   Faux rouge bruyant, jamais silencieux : l'examiner, puis le traiter par la
 *   table, avec son motif — pas en retirant le préfixe du motif (revue de code P2,
 *   P2-2 ; aucun tel mot au 2026-10-13).
 *
 * ## Mettre la table à jour
 *
 * Elle est vide, et le reste d'ordinaire : définir la couleur dans `app.css`. Un écart entre la sortie du compilateur et la
 * table s'examine NOM PAR NOM avant d'être recopié : la table ne se remplit pas
 * depuis la sortie de la garde qu'elle contrôle (le défaut de l'AC7 de l'Epic 23,
 * vert par construction).
 *
 * ## Moteur (C-28-1-35)
 *
 * `@tailwindcss/node` est déclaré au même spécificateur que `tailwindcss` ; il
 * dépend de `tailwindcss` exactement à sa propre version. S'ils divergent, il en
 * embarque une copie et la garde déciderait avec un autre moteur que celui du
 * build : d'où l'assertion de version en tête.
 */
import { describe, it, expect, beforeAll } from 'vitest';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';

const RACINE = 'src';

/**
 * Préfixes d'utilités de couleur relevés ; groupe 2 = le nom de couleur. Les
 * préfixes composés (`ring-offset`, `inset-ring`, `inset-shadow`) précèdent leur
 * racine pour que le nom ne commence pas par `offset-`. `shadow`, `from`, `via`,
 * `to` depuis la revue de code P1 (E4).
 */
const MOTIF =
	/^(ring-offset|inset-ring|inset-shadow|bg|text|border|ring|outline|fill|stroke|divide|placeholder|decoration|caret|accent|shadow|from|via|to)-([a-z][a-z0-9-]*)$/;

/** Séparateurs de jetons — le `=` compris (C-28-1-34). */
const SEPARATEURS = /[\s"'`{}()=]+/;

/** Un nom d'attribut : un mot suivi de `=`, sauf la directive `class:` (Story 98-2, #990). */
const NOM_ATTRIBUT = /(?<![^\s"'`{}()=])(?!class:)[^\s"'`{}()=]+(?==)/g;

/**
 * Candidats de couleur relevés dans un texte source : `bg-x`, `text-y`…, une
 * fois retirés préfixes de variante, `!` initial ou final et opacité.
 */
export function releverCandidats(source: string): string[] {
	const out: string[] = [];
	for (const morceau of source.replace(NOM_ATTRIBUT, '').split(SEPARATEURS)) {
		const candidat = morceau
			.slice(morceau.lastIndexOf(':') + 1)
			.replace(/^!/, '')
			// Fin du jeton : `!` final (forme canonique de l'important en Tailwind v4, revue
			// de code P1, E4) et opacité, dans les deux ordres — `bg-foo/40!` comme
			// `bg-foo!/40` (revue de code P2, P2-1).
			.replace(/!?(?:\/\d+)?!?$/, '');
		if (MOTIF.test(candidat)) out.push(candidat);
	}
	return out;
}

/** Nom de couleur d'un candidat : ce qui suit le préfixe (`bg-error-soft` → `error-soft`, `ring-offset-x` → `x`). */
export function nomDe(candidat: string): string {
	return MOTIF.exec(candidat)?.[2] ?? candidat.slice(candidat.indexOf('-') + 1);
}

/**
 * La table fermée des noms de couleur NON définis. **Vide depuis la Story 98-2 (#645)** : toute
 * couleur employée existe dans `app.css`. Un nom n'y entre qu'avec son motif, jugé en revue ;
 * d'ordinaire, on définit la couleur ou on en emploie une qui existe.
 */
const NON_DEFINIS: Record<string, string> = {};

function fichiersSource(dir: string): string[] {
	const out: string[] = [];
	for (const entry of readdirSync(dir, { withFileTypes: true })) {
		const chemin = join(dir, entry.name);
		if (entry.isDirectory()) out.push(...fichiersSource(chemin));
		else if (/\.(svelte|ts)$/.test(entry.name) && !entry.name.includes('.test.')) out.push(chemin);
	}
	return out;
}

function versionDe(chemin: string): string {
	return JSON.parse(readFileSync(chemin, 'utf8')).version;
}

describe('relevé des candidats — auto-tests sur source synthétique', () => {
	it('une directive class: livre son nom (le = est un séparateur)', () => {
		expect(releverCandidats('<span class:text-inexistant={x}>').map(nomDe)).toEqual(['inexistant']);
	});

	it('la frontière est le début du jeton : context-menu ne livre rien', () => {
		expect(releverCandidats('<div class="context-menu">')).toEqual([]);
	});

	it('préfixes de variante, ! et opacité retirés', () => {
		expect(releverCandidats('<p class="hover:!bg-foo/40">').map(nomDe)).toEqual(['foo']);
	});

	it('le ! final de Tailwind v4 est retiré, avec ou sans opacité', () => {
		expect(releverCandidats('<p class="bg-foo! hover:text-bar/40!">').map(nomDe)).toEqual(['foo', 'bar']);
	});

	it('le ! avant l’opacité est retiré aussi (bg-foo!/40)', () => {
		expect(releverCandidats('<p class="bg-foo!/40">').map(nomDe)).toEqual(['foo']);
	});

	it('shadow-, from-, via-, to- et ring-offset- livrent leur nom de couleur', () => {
		expect(
			releverCandidats('<p class="shadow-a from-b via-c to-d ring-offset-e inset-ring-f">').map(nomDe),
		).toEqual(['a', 'b', 'c', 'd', 'e', 'f']);
	});
});

describe('attributs SVG et directive class: (Story 98-2, #990)', () => {
	it.each([
		'<path stroke-linejoin="round" />',
		'<path fill-rule="evenodd" />',
		'<line stroke-width={2} />',
		"<text text-anchor='middle'>x</text>",
	])('%s : un attribut n’est pas une classe', (source) => {
		expect(releverCandidats(source)).toEqual([]);
	});

	it('class:bg-inexistant={x} reste relevée, comme une classe à côté d’un attribut', () => {
		expect(releverCandidats('<g class:bg-inexistant={x} stroke-width="1" class="text-foo">')).toEqual([
			'bg-inexistant',
			'text-foo',
		]);
	});
});

describe('AC7 (4) — les noms de couleur non définis égalent la table fermée', () => {
	it('@tailwindcss/node décide avec le moteur du build (versions égales, pas de copie)', () => {
		const vNode = versionDe('node_modules/@tailwindcss/node/package.json');
		const vTw = versionDe('node_modules/tailwindcss/package.json');
		const copie = existsSync('node_modules/@tailwindcss/node/node_modules/tailwindcss');
		expect(
			{ vNode, vTw, copie },
			'monter `tailwindcss`, `@tailwindcss/vite` et `@tailwindcss/node` ensemble',
		).toEqual({ vNode: vTw, vTw, copie: false });
	});

	let nonResolus: Map<string, Set<string>>;
	let nbCandidats = 0;
	let resout: (classes: string[]) => boolean[];

	beforeAll(async () => {
		const { __unstable__loadDesignSystem } = await import('@tailwindcss/node');
		const css = readFileSync(join(RACINE, 'app.css'), 'utf8');
		const ds = await __unstable__loadDesignSystem(css, { base: resolve(RACINE) });

		resout = (classes) => ds.candidatesToCss(classes).map((c) => c !== null);

		const sites = new Map<string, Set<string>>();
		for (const fichier of fichiersSource(RACINE)) {
			for (const c of releverCandidats(readFileSync(fichier, 'utf8'))) {
				if (!sites.has(c)) sites.set(c, new Set());
				sites.get(c)!.add(fichier);
			}
		}
		const candidats = [...sites.keys()];
		nbCandidats = candidats.length;
		const css2 = ds.candidatesToCss(candidats);
		nonResolus = new Map();
		candidats.forEach((c, i) => {
			if (css2[i] !== null) return;
			const nom = nomDe(c);
			if (!nonResolus.has(nom)) nonResolus.set(nom, new Set());
			for (const f of sites.get(c)!) nonResolus.get(nom)!.add(f);
		});
	}, 60_000);

	// La table étant vide, le source ne prouve plus que la garde sait refuser : une sonde le fait.
	it('le relevé trouve des candidats, et le moteur refuse une couleur inexistante (montage)', () => {
		expect(nbCandidats).toBeGreaterThan(100);
		expect(resout(releverCandidats('<p class="bg-primary" class:bg-inexistant={x}>'))).toEqual([true, false]);
	});

	it('aucun nom non défini hors de la table (a)', () => {
		const neufs = [...nonResolus.keys()]
			.filter((n) => !(n in NON_DEFINIS))
			.map((n) => `${n} (${[...nonResolus.get(n)!].slice(0, 3).join(', ')})`);
		expect(neufs, 'définir la couleur dans app.css, ou en employer une qui existe').toEqual([]);
	});

	it('aucun nom de la table devenu défini ou disparu (b)', () => {
		const resolus = Object.keys(NON_DEFINIS).filter((n) => !nonResolus.has(n));
		expect(resolus, 'retirer ces noms de la table').toEqual([]);
	});
});
