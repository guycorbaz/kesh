/**
 * Story 74-5 (#1736) — **la garde du soulignement léger** (D17 de l'Epic 55, AC-16 de la 55-2).
 *
 * Le balayage de la 55-2 (un lien se voit sans la couleur, WCAG 1.4.1) n'était tenu que par un `grep` joué à
 * la main. Cette garde le tient en deux temps :
 *
 * 1. **Inventaire** (AC-18) — toute balise `<a>` du balisage des `.svelte`, et tout `linkClass=` passé à
 *    `<AccountLink>` ou `<EntryLink>`, porte une classe soulignée au repos (jeton `underline` sans variante),
 *    une constante partagée (`LINK_CLASS`, `LINK_UNDERLINE_CLASS`), ou une forme de bouton (fond ou bordure,
 *    sans variante) ; sinon elle figure dans la **liste close d'exceptions** ci-dessous, avec son motif. La
 *    garde **échoue fermée** sur une classe qu'elle ne sait pas lire (expression, `class:…`, absence de
 *    classe) : elle devient une exception écrite, ou elle est corrigée. Une exception qui ne correspond plus
 *    à rien rougit (exception périmée).
 * 2. **Par site** (AC-19) — les sites du balayage de la 55-2 portent la constante partagée, au nombre près.
 *
 * Choix écrit : le jeton nu `underline` (lien souligné en plein) est accepté ; les liens déjà soulignés
 * restent tels quels (55-2, AC-16 et R-7). L'exigence de la classe partagée vaut pour les sites du balayage.
 *
 * Angle mort écrit : un `underline` ou un `border` neutralisé par un autre jeton (`decoration-transparent`,
 * `decoration-0`, `border-transparent`) n'est pas reconnu ; seul `no-underline` l'est.
 *
 * Angle mort écrit : un `<Button href variant="…">` rend un `<a>` par `button.svelte`, dont la classe vient
 * de `buttonVariants` ; seule la variante `link` est tenue ici. Les `<Button href>` sont aujourd'hui de la
 * variante par défaut (bouton plein), `outline` ou `ghost` (`IconLink`, icône sans texte ; relevé du 2026-12-09).
 *
 * La racine des sources est résolue depuis CE fichier, non depuis le répertoire courant (#1645).
 */
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const SRC = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');

function svelteFiles(dir: string, out: string[] = []): string[] {
	for (const name of readdirSync(dir)) {
		const p = join(dir, name);
		if (statSync(p).isDirectory()) svelteFiles(p, out);
		else if (p.endsWith('.svelte')) out.push(p);
	}
	return out;
}

/** Le balisage seul : `<script>`, `<style>` et commentaires HTML remplacés par des blancs (lignes gardées). */
function markup(src: string): string {
	const blank = (m: string) => m.replace(/[^\n]/g, ' ');
	return src
		.replace(/<script[\s\S]*?<\/script>/g, blank)
		.replace(/<style[\s\S]*?<\/style>/g, blank)
		.replace(/<!--[\s\S]*?-->/g, blank);
}

/** Une balise lue : fichier, ligne, nom, texte brut et la valeur de sa classe (`null` si absente). */
interface Tag {
	file: string;
	line: number;
	name: 'a' | 'AccountLink' | 'EntryLink';
	raw: string;
	cls: string | null;
}

/** Ouverture brute d'une balise surveillée : chacune doit être lue par `TAG`, sinon la garde rougit. */
const OUVERTURE = /<(a|AccountLink|EntryLink)(?=[\s>/])/g;
const TAG = /<(a|AccountLink|EntryLink)(?=[\s>/])((?:[^>{"']|"[^"]*"|'[^']*'|\{(?:[^{}]|\{[^{}]*\})*\})*)>/g;
const ATTR = (name: string) =>
	new RegExp(`(?:^|\\s)${name}=("[^"]*"|'[^']*'|\\{(?:[^{}]|\\{[^{}]*\\})*\\})`);

/**
 * Les balises surveillées d'un balisage (déjà passé par `markup`), et les ouvertures que `TAG` n'a pas su lire
 * (accolades trop profondes, `>` mal placé…), en `fichier:ligne`. Fonction pure : ses cas limites sont testés.
 */
function lireBalises(text: string, file: string): { tags: Tag[]; nonLues: string[] } {
	const tags: Tag[] = [];
	const nonLues: string[] = [];
	const lues = new Set<number>();
	for (const m of text.matchAll(TAG)) {
		lues.add(m.index);
		const name = m[1] as Tag['name'];
		const attr = ATTR(name === 'a' ? 'class' : 'linkClass').exec(m[2]);
		// Une décomposition (`{...rest}`) ou un `linkClass` sous une autre forme (raccourci `{linkClass}`) peut
		// poser ou écraser la classe : illisible, donc hors de la règle (la garde échoue fermée).
		const illisible = m[2].includes('{...') || (name !== 'a' && attr === null && m[2].includes('linkClass'));
		// Un `<AccountLink>` / `<EntryLink>` sans `linkClass` garde le défaut `LINK_CLASS` (tenu par leurs tests).
		if (name !== 'a' && attr === null && !illisible) continue;
		tags.push({
			file,
			line: text.slice(0, m.index).split('\n').length,
			name,
			raw: m[0],
			cls: illisible ? null : attr ? attr[1] : null,
		});
	}
	for (const m of text.matchAll(OUVERTURE)) {
		if (!lues.has(m.index)) nonLues.push(`${file}:${text.slice(0, m.index).split('\n').length}`);
	}
	return { tags, nonLues };
}

/** Toutes les balises surveillées des `.svelte` de `frontend/src`, et les ouvertures non lues. */
function readTags(): { tags: Tag[]; nonLues: string[] } {
	const tags: Tag[] = [];
	const nonLues: string[] = [];
	for (const path of svelteFiles(SRC)) {
		const lu = lireBalises(markup(readFileSync(path, 'utf8')), relative(SRC, path));
		tags.push(...lu.tags);
		nonLues.push(...lu.nonLues);
	}
	return { tags, nonLues };
}

const CONSTANTES = ['{LINK_CLASS}', '{LINK_UNDERLINE_CLASS}'];

/** Le bouton « Exercice entier » du sélecteur de période (AC-19). */
const EXERCICE_ENTIER_TESTID = 'data-testid="report-fy-whole"';

/** Les couleurs du thème (`--color-<nom>` de `src/app.css`) : `bg-<nom>` pose un fond. */
const COULEURS_THEME = [...readFileSync(join(SRC, 'app.css'), 'utf8').matchAll(/--color-([a-z0-9-]+)\s*:/g)].map(
	(m) => m[1],
);

/**
 * Les couleurs à nuance de la palette de Tailwind (`--color-<nom>-<nuance>` de son `theme.css`), lues et non
 * recopiées : une palette ajoutée par une version de Tailwind est reconnue d'elle-même.
 */
const THEME_TAILWIND = readFileSync(resolve(SRC, '../node_modules/tailwindcss/theme.css'), 'utf8');
const PALETTE = new Set([...THEME_TAILWIND.matchAll(/--color-([a-z]+-(?:50|[1-9]00|950))\s*:/g)].map((m) => m[1]));

/**
 * Story 74-6 (L-1 de la revue P6 de la 74-5) — les gammes de Tailwind 4.2.2, recopiées **ici seulement** pour tenir
 * la lecture : une gamme perdue rougit, une gamme ajoutée par une version suivante reste admise.
 */
const GAMMES_4_2_2 = [
	'red', 'orange', 'amber', 'yellow', 'lime', 'green', 'emerald', 'teal', 'cyan', 'sky', 'blue', 'indigo', 'violet',
	'purple', 'fuchsia', 'pink', 'rose', 'slate', 'gray', 'zinc', 'neutral', 'stone', 'mauve', 'olive', 'mist', 'taupe',
];
const NUANCES = ['50', '100', '200', '300', '400', '500', '600', '700', '800', '900', '950'];

/**
 * Vrai si un jeton `bg-…` pose une **couleur de fond** (liste blanche, non liste noire : Tailwind 4 range sous
 * `bg-` aussi la position, la taille, l'image, les dégradés, et une valeur arbitraire non typée selon sa forme,
 * `bg-[50%]` étant une position). Fond : une couleur de la palette à nuance (`bg-red-50`, `PALETTE`), `white`, `black`,
 * `current`, une couleur du thème, ou une valeur arbitraire de couleur (`bg-[#fff]`, `bg-[rgb(…)]`,
 * `bg-[color:…]`, `bg-[var(--color-…)]`) ; opacité `/n` admise. Tout le reste échoue fermé.
 */
function poseUnFond(jeton: string): boolean {
	const m = /^bg-(.+?)(?:\/\d+)?$/.exec(jeton);
	if (!m) return false;
	const v = m[1];
	if (v.startsWith('[')) return /^\[(?:#|rgba?\(|hsla?\(|oklch\(|oklab\(|color:|var\(--color-)/.test(v);
	return (
		['white', 'black', 'current'].includes(v) ||
		PALETTE.has(v) ||
		COULEURS_THEME.includes(v)
	);
}

/** Vrai si la classe est lisible et conforme : soulignée au repos, constante partagée, ou forme de bouton. */
function conforme(cls: string | null): boolean {
	if (cls === null) return false;
	if (cls.startsWith('{')) return CONSTANTES.includes(cls);
	const corps = cls.slice(1, -1);
	const interpolations = corps.match(/\{[^}]*\}/g) ?? [];
	// Une expression inconnue, même à côté d'une constante, peut tout poser : la garde échoue fermée.
	if (interpolations.some((i) => !CONSTANTES.includes(i))) return false;
	const jetons = corps.replace(/\{[^}]*\}/g, ' ').split(/\s+/).filter(Boolean);
	// `no-underline` l'emporte sur `underline` comme sur la constante.
	if (jetons.includes('no-underline')) return false;
	if (interpolations.length > 0) return true;
	return jetons.some(
		(j) =>
			j === 'underline' ||
			poseUnFond(j) ||
			j === 'border' ||
			/^border-[1-9]\d*$/.test(j),
	);
}

/**
 * La liste close des exceptions : un fichier, un extrait qui distingue la balise, le nombre attendu, le motif.
 * Relevé du 2026-12-03 (`epic/74-nos-defauts`).
 */
const EXCEPTIONS: { file: string; extrait: string; n: number; motif: string }[] = [
	{ file: 'routes/(app)/+layout.svelte', extrait: 'hover:bg-primary-light/10', n: 3, motif: 'navigation : le menu latéral' },
	{ file: 'lib/shared/components/AppBrand.svelte', extrait: 'href="/"', n: 1, motif: 'navigation : le logo' },
	{ file: 'routes/onboarding/+layout.svelte', extrait: 'href="/"', n: 1, motif: 'navigation : le logo de l’assistant' },
	{ file: 'routes/(app)/journal-entries/+page.svelte', extrait: 'data-testid="journal-entry-open"', n: 1, motif: 'lien icône (chevron sans texte), exclu par la 55-2' },
	{ file: 'lib/features/reports/AccountLink.svelte', extrait: 'class={linkClass}', n: 1, motif: 'classe en propriété : défaut `LINK_CLASS` (tests d’AccountLink), valeurs lues à leurs sites d’appel' },
	{ file: 'lib/shared/navigation/EntryLink.svelte', extrait: 'class={linkClass}', n: 1, motif: 'classe en propriété : défaut `LINK_CLASS` (tests d’EntryLink), valeurs lues à leurs sites d’appel' },
	{ file: 'lib/shared/navigation/MessageLinks.svelte', extrait: 'class={linkClass}', n: 1, motif: 'classe en propriété : défaut `LINK_CLASS` ; une seule autre valeur, la pastille des loyers du mois, soulignée (`LINK_UNDERLINE_CLASS`)' },
	{ file: 'lib/components/ui/button/button.svelte', extrait: 'buttonVariants', n: 1, motif: 'classe des variantes ; la variante `link` est tenue par site' },
	{ file: 'lib/features/reports/LedgerIconLink.svelte', extrait: 'linkClass={ICON_LINK_CLASS}', n: 2, motif: 'lien icône « Grand livre », sans texte' },
	{ file: 'routes/(app)/accounts/+page.svelte', extrait: 'linkClass={ACCOUNT_LINK_CLASS}', n: 1, motif: 'constante locale composée de `LINK_CLASS` (contrôlée ci-dessous)' },
];

describe('Story 74-5 (#1736) — la garde du soulignement léger', () => {
	const { tags, nonLues } = readTags();
	const horsRegle = tags.filter((t) => !conforme(t.cls));

	it('lit la palette de Tailwind et les couleurs du thème (contre une lecture vide)', () => {
		expect(PALETTE.size).toBeGreaterThan(200);
		expect(COULEURS_THEME).toContain('primary');
	});

	it('Story 74-6 (L-1) : aucune gamme perdue, chacune entière, aucune déclaration à nuance laissée hors de la lecture', () => {
		const gammes = new Map<string, Set<string>>();
		for (const couleur of PALETTE) {
			const i = couleur.lastIndexOf('-');
			const g = couleur.slice(0, i);
			gammes.set(g, (gammes.get(g) ?? new Set()).add(couleur.slice(i + 1)));
		}
		// (b) Mutations : une gamme retirée de la lecture (`olive`), ou l'expression étroite resserrée (`[a-m]+`) → rouge
		// ici (observé).
		for (const g of GAMMES_4_2_2) expect(gammes.has(g), `gamme ${g}`).toBe(true);
		// (a) Chaque gamme lue porte ses onze nuances.
		for (const [g, nuances] of gammes) expect([...nuances].sort(), `nuances de ${g}`).toEqual([...NUANCES].sort());
		// (c) Une expression large relève le même ensemble. Avec la palette de la 4.2.2, toute mutation de l'expression
		// étroite rougit (a) ou (b) d'abord : (c) ne se voit seul que sur une gamme ou une nuance absente de la liste
		// ci-dessus (version future de Tailwind) — angle mort de mutation, écrit.
		const large = new Set([...THEME_TAILWIND.matchAll(/--color-([a-z0-9-]+-\d+)\s*:/g)].map((m) => m[1]));
		expect([...PALETTE].sort()).toEqual([...large].sort());
	});

	it('lit le balisage de toute l’application (plancher contre une lecture vide)', () => {
		expect(tags.filter((t) => t.name === 'a').length).toBeGreaterThan(90);
		expect(tags.some((t) => t.name === 'AccountLink')).toBe(true);
	});

	it('chaque ouverture `<a`, `<AccountLink`, `<EntryLink` du balisage est lue (sinon la garde échoue fermée)', () => {
		expect(nonLues).toEqual([]);
	});

	it('toute balise hors de la règle est une exception écrite (mutation : `<a class="text-primary">` ajouté → rouge)', () => {
		const nonCouvertes = horsRegle
			.filter((t) => !EXCEPTIONS.some((e) => e.file === t.file && t.raw.includes(e.extrait)))
			.map((t) => `${t.file}:${t.line} <${t.name} ${t.cls ?? '(aucune classe)'}>`);
		expect(nonCouvertes).toEqual([]);
	});

	it('chaque exception correspond exactement à ses balises (exception périmée → rouge)', () => {
		for (const e of EXCEPTIONS) {
			const n = horsRegle.filter((t) => t.file === e.file && t.raw.includes(e.extrait)).length;
			expect(n, `${e.file} « ${e.extrait} » (${e.motif})`).toBe(e.n);
		}
	});

	it('la forme de bouton ne s’étend pas aux variantes ni aux bordures nulles', () => {
		expect(conforme('"text-primary hover:bg-muted"')).toBe(false);
		expect(conforme('"text-primary hover:underline"')).toBe(false);
		expect(conforme('"text-primary bg-transparent border-0"')).toBe(false);
		expect(conforme('"text-primary no-underline"')).toBe(false);
		expect(conforme('"text-primary {cond ? \'a\' : \'b\'}"')).toBe(false);
		expect(conforme('"{LINK_CLASS} {cond ? \'a\' : \'b\'}"')).toBe(false);
		expect(conforme('"{LINK_CLASS} no-underline"')).toBe(false);
		expect(conforme('"text-primary underline no-underline"')).toBe(false);
		expect(conforme('"text-primary bg-center"')).toBe(false);
		expect(conforme('"text-primary bg-clip-text"')).toBe(false);
		expect(conforme('"text-primary bg-opacity-50"')).toBe(false);
		expect(conforme('"text-primary bg-size-cover"')).toBe(false);
		expect(conforme('"text-primary bg-position-center"')).toBe(false);
		expect(conforme('"text-primary bg-radial"')).toBe(false);
		expect(conforme('"text-primary bg-[length:10px]"')).toBe(false);
		expect(conforme('"rounded bg-[#fff] px-4"')).toBe(true);
		expect(conforme('"rounded bg-current px-4"')).toBe(true);
		expect(conforme('"text-primary bg-[50%]"')).toBe(false);
		expect(conforme('"text-primary bg-[10px]"')).toBe(false);
		expect(conforme('"text-primary bg-[url(/x.png)]"')).toBe(false);
		expect(conforme('"text-primary bg-linear-to-r"')).toBe(false);
		expect(conforme('"text-primary bg-inherit"')).toBe(false);
		expect(conforme('"rounded bg-red-50 px-4"')).toBe(true);
		expect(conforme('"rounded bg-gray-950 px-4"')).toBe(true);
		expect(conforme('"rounded bg-mauve-500 px-4"')).toBe(true);
		// Story 74-6 (L-2) : les trois autres gammes neuves de Tailwind 4.2.2.
		expect(conforme('"rounded bg-olive-500 px-4"')).toBe(true);
		expect(conforme('"rounded bg-taupe-50 px-4"')).toBe(true);
		expect(conforme('"rounded bg-mist-950 px-4"')).toBe(true);
		expect(conforme('"rounded bg-red-55 px-4"')).toBe(false);
		expect(conforme('"rounded bg-white px-4"')).toBe(true);
		expect(conforme('"rounded bg-black/50 px-4"')).toBe(true);
		expect(conforme('"rounded bg-primary/10 px-4"')).toBe(true);
		expect(conforme('"rounded bg-[rgb(0,0,0)] px-4"')).toBe(true);
		expect(conforme("'text-primary underline'")).toBe(true);
		expect(conforme('{maClasse}')).toBe(false);
		expect(conforme(null)).toBe(false);
		expect(conforme('"rounded bg-primary px-4"')).toBe(true);
		expect(conforme('"rounded border px-4"')).toBe(true);
		expect(conforme('"text-primary underline"')).toBe(true);
		expect(conforme('"text-sm text-primary {LINK_UNDERLINE_CLASS}"')).toBe(true);
	});

	it('la lecture des balises échoue fermée sur ce qu’elle ne sait pas lire (cas limites)', () => {
		const lire = (t: string) => lireBalises(t, 'x.svelte');
		// Décomposition sur un `<a>` : elle peut écraser la classe → illisible.
		expect(lire('<a href="/x" class="underline" {...rest}>x</a>').tags[0].cls).toBeNull();
		// `linkClass` en raccourci ou par décomposition → illisible ; sans `linkClass` → défaut, non lu.
		expect(lire('<AccountLink {linkClass} />').tags.map((t) => t.cls)).toEqual([null]);
		expect(lire('<EntryLink {...props} />').tags.map((t) => t.cls)).toEqual([null]);
		expect(lire('<AccountLink accountId={1} />').tags).toEqual([]);
		// Guillemets simples, `>` dans un attribut : la classe est lue entière.
		expect(lire("<a href='/x' title='a > b' class='text-primary'>x</a>").tags[0].cls).toBe("'text-primary'");
		// Trois niveaux d'accolades : l'ouverture n'est pas lue, et elle est signalée.
		const profonde = lire('<a href="/x" class="underline" onclick={() => { f(`/x/${id}`) }}>x</a>');
		expect(profonde.tags).toEqual([]);
		expect(profonde.nonLues).toEqual(['x.svelte:1']);
	});

	/** Les sites du balayage de la 55-2 : le nombre de `<a>` dont la classe porte `LINK_UNDERLINE_CLASS`. */
	const SITES_SOULIGNEMENT_LEGER: Record<string, number> = {
		'lib/features/auth-recovery/ForgotPasswordForm.svelte': 1,
		'lib/features/auth-recovery/ResetPasswordForm.svelte': 1,
		'routes/login/+page.svelte': 1,
		'routes/(app)/supplier-invoices/new/+page.svelte': 2,
		'routes/(app)/supplier-invoices/[id]/edit/+page.svelte': 1,
		'lib/features/bank-import/BankProfileList.svelte': 1,
		// 101-2 (#1986) : l'avis de rôle et son lien sont retirés (renvoi à la liste) ; reste l'avis « validée ou annulée ».
		'routes/(app)/invoices/[id]/edit/+page.svelte': 1,
	};

	it('par site : le balayage de la 55-2 porte `LINK_UNDERLINE_CLASS` (mutation : `hover:underline` à sa place → rouge)', () => {
		for (const [file, n] of Object.entries(SITES_SOULIGNEMENT_LEGER)) {
			const avec = tags.filter((t) => t.file === file && t.name === 'a' && (t.cls ?? '').includes('LINK_UNDERLINE_CLASS'));
			expect(avec.length, file).toBe(n);
		}
	});

	/**
	 * Story 98-2 (D1, #1971) — une seule couleur de lien : `text-primary`. Un lien souligné sans couleur
	 * écrite la prend d'`app.css` (`a:where(.underline)`). Liste close des autres couleurs de texte écrites
	 * sur une balise de lien : elles ne sont pas des liens de texte.
	 */
	const AUTRES_COULEURS: Record<string, number> = {
		'routes/(app)/+layout.svelte text-text': 3, // menu latéral
		'routes/(app)/journal-entries/+page.svelte text-text-muted': 1, // chevron d'une écriture
		'routes/(app)/supplier-invoices/import/+page.svelte text-primary-foreground': 1, // bouton plein
		'routes/(app)/bank-import/profiles/+page.svelte text-white': 1, // bouton plein
	};

	/** Les couleurs de texte au repos d'une classe : `text-…` sans variante, hors taille et alignement. */
	function couleursDeTexte(cls: string): string[] {
		return cls
			.replace(/[{}"'`]/g, ' ')
			.split(/\s+/)
			.map((j) => /^text-([a-z-]+(?:-\d+)?)(?:\/\d+)?$/.exec(j)?.[1])
			.filter((n): n is string => n !== undefined)
			.filter((n) => ['white', 'black', 'current'].includes(n) || PALETTE.has(n) || COULEURS_THEME.includes(n))
			.map((n) => `text-${n}`);
	}

	it('une seule couleur de lien : `text-primary`, hors d’une liste close', () => {
		expect(couleursDeTexte('"text-sm text-blue-700 hover:text-red-500 text-right"')).toEqual(['text-blue-700']);
		const autres: Record<string, number> = {};
		let bleus = 0;
		for (const t of tags) {
			for (const c of couleursDeTexte(t.cls ?? '')) {
				if (c === 'text-primary') bleus++;
				else autres[`${t.file} ${c}`] = (autres[`${t.file} ${c}`] ?? 0) + 1;
			}
		}
		expect(bleus).toBeGreaterThan(50);
		expect(autres).toEqual(AUTRES_COULEURS);
	});

	it('aucun indigo dans la classe des liens ni de leurs icônes, qui sont en `text-primary`', () => {
		const constante = (fichier: string, nom: string) => {
			const m = new RegExp(`const ${nom} =\\s*'([^']+)'`).exec(readFileSync(join(SRC, fichier), 'utf8'));
			expect(m, `${fichier} : ${nom}`).not.toBeNull();
			return m![1];
		};
		for (const classe of [
			constante('lib/shared/navigation/link-class.ts', 'LINK_CLASS'),
			constante('lib/features/reports/LedgerIconLink.svelte', 'ICON_LINK_CLASS'),
			constante('lib/features/reports/AccountInfo.svelte', 'BUTTON_CLASS'),
		]) {
			expect(classe).not.toContain('indigo');
			expect(couleursDeTexte(classe)).toEqual(['text-primary']);
		}
		expect(tags.filter((t) => (t.cls ?? '').includes('indigo'))).toEqual([]);
	});

	it('par site : « Exercice entier », la variante `link` des boutons et la classe des comptes du plan', () => {
		const lire = (f: string) => readFileSync(join(SRC, f), 'utf8');
		// Ancré sur le bouton lui-même (son `data-testid`), non sur n'importe quel `<button>` du fichier.
		const selecteur = markup(lire('lib/features/reports/ReportSelector.svelte'));
		const exerciceEntier = [...selecteur.matchAll(/<button\b(?:[^>"{]|"[^"]*"|\{(?:[^{}]|\{[^{}]*\})*\})*>/g)]
			.map((m) => m[0])
			.filter((b) => b.includes(EXERCICE_ENTIER_TESTID));
		expect(exerciceEntier).toHaveLength(1);
		expect(exerciceEntier[0]).toMatch(/class="[^"]*\{LINK_CLASS\}/);
		expect(lire('lib/components/ui/button/button.svelte')).toContain('link: `text-primary ${LINK_UNDERLINE_CLASS}`');
		expect(lire('routes/(app)/accounts/+page.svelte')).toContain('const ACCOUNT_LINK_CLASS = `flex items-center gap-3 min-w-0 ${LINK_CLASS}`');
	});
});
