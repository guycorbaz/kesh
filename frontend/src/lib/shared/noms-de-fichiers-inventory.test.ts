// @vitest-environment node
/**
 * Inventaire clos des noms de fichiers — Story 120-7a (#2284) : un nom venu d'ailleurs s'affiche par `isolateName`,
 * sans quoi un contrôle de direction (`U+202E`) y cache la vraie extension.
 *
 * Lu par l'arbre syntaxique de `svelte/compiler` : les `.svelte` (balisage et scripts) ; un `.ts` se lit enveloppé
 * d'un `<script lang="ts">`. Tests exclus.
 *
 * Ce qui se relève :
 * (a) la lecture d'une propriété qui porte un nom de fichier (`NOMS`) ; `.name` d'un fichier choisi (`PORTEURS`) ;
 *     `.entry`, l'entrée d'un zip, dans les écrans de Wise seulement ;
 * (b) une variable du même nom (`VARIABLES`) rendue au balisage, ou mise dans un objet (les arguments d'`i18nMsg`).
 *
 * Ce qui est couvert : ce qui passe par `isolateName(…)` ou `.map(isolateName)` ; par `triggerDownload(…)`, qui retire
 * lui-même les contrôles ; un envoi (`form.append`) ; la prop `fileName` d'un composant, relevé à son tour. **Tout autre
 * site est inscrit à `EXEMPTIONS`**, avec son nombre et son motif ; un site neuf ÉCHOUE, une ligne périmée aussi.
 *
 * ⚠️ Angles morts : un nom recopié dans une variable d'un autre nom ; `.entry` hors de Wise ; un nom rendu par une
 * fonction (`entryDocumentFileName`, `entryDocumentItemLabel`) ; `.name` d'un fichier tenu par une variable hors de
 * `PORTEURS`. Les tests des écrans prouvent ce qui s'affiche.
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { parse } from 'svelte/compiler';

const RACINE = 'src';
/** Les propriétés qui portent un nom de fichier. */
const NOMS = ['originalFilename', 'fileName', 'existingFilename', 'filename', 'filenames', 'archive', 'movedTo'];
/** Les mêmes noms tenus par une variable, et `moved` (« Documents à traiter »). */
const VARIABLES = [...NOMS, 'moved'];
/** Les variables et propriétés qui tiennent un `File` choisi : leur `.name` est un nom de fichier. */
const PORTEURS = ['file', 'f', 'pdf', 'selectedFile', 'chosen'];
/** `.entry` n'est le nom d'une entrée de zip que là. */
const WISE = /(^|\/)wise\//;

/** Les lectures qui ne passent pas par `isolateName` : par fichier, leur nombre et leur motif. */
const TVA = 'écran ou dépôt de TVA, laissé au contributeur (#2284, #2287)';
const EXEMPTIONS: Record<string, [number, string]> = {
	'lib/features/accounts/group-proposals.ts': [1, 'homonyme : `moved` n’y est pas un nom de fichier'],
	'lib/features/admin-restore/AdminRestorePanel.svelte': [1, 'contrôle de l’extension `.keshbackup`, rien ne s’affiche'],
	'lib/features/bank-import/DeleteBankImportAction.svelte': [1, 'passé à la page (`onDeleted`), qui l’isole'],
	'lib/features/imported-supplier-invoices/imported-supplier-invoices.types.ts': [
		10,
		'lignes du rapport et leur tri : la page isole ce qu’elle montre',
	],
	'lib/features/invoices/ExternalInvoiceFields.svelte': [1, 'le nom propose le numéro et le total, il ne s’affiche pas'],
	'lib/features/journal-entries/AttachPieceDialog.svelte': [1, 'passé à `pieceGoneMessage`, qui l’isole'],
	'lib/features/journal-entries/DeletePieceDialog.svelte': [1, 'passé à `pieceGoneMessage`, qui l’isole'],
	'lib/features/reports/entry-documents.ts': [
		17,
		'nom et libellé d’un justificatif, TVA comprise : isolés par la visionneuse et la liste des pièces',
	],
	'lib/features/vat-returns/VatReturnDocumentsPanel.svelte': [4, TVA],
	'lib/features/vat-returns/vat-return-documents.api.ts': [1, TVA],
	'lib/features/wise/wise-labels.ts': [
		7,
		'lecture typée des `details` du refus, isolée à l’emploi ; `entry.entryNumber`, une écriture',
	],
	'routes/(app)/supplier-invoices/import/+page.svelte': [
		3,
		'deux conditions sur `movedTo`, et `movedOf` qui le lit : la page isole ce qu’elle montre',
	],
	'routes/(app)/reconciliation/wise/+page.svelte': [1, 'condition `{f.archive ? …}`, rien ne s’affiche'],
};

// ---------------------------------------------------------------------------------------------
// Lecture
// ---------------------------------------------------------------------------------------------

interface Noeud {
	type: string;
	name?: unknown;
	[cle: string]: unknown;
}

const nomDe = (n: unknown): string => {
	const x = n as Noeud | undefined;
	if (x?.type === 'Identifier') return String(x.name);
	if (x?.type === 'MemberExpression') return nomDe(x.property);
	if (x?.type === 'ChainExpression' || x?.type === 'TSNonNullExpression') return nomDe(x.expression);
	return '';
};

function visiter(n: unknown, ancetres: Noeud[], f: (n: Noeud, ancetres: Noeud[]) => void): void {
	if (!n || typeof n !== 'object') return;
	if (Array.isArray(n)) return n.forEach((x) => visiter(x, ancetres, f));
	const noeud = n as Noeud;
	const estNoeud = typeof noeud.type === 'string';
	if (estNoeud) f(noeud, ancetres);
	const suite = estNoeud ? [...ancetres, noeud] : ancetres;
	for (const [cle, v] of Object.entries(noeud)) if (cle !== 'metadata') visiter(v, suite, f);
}

/** (a) la lecture d'une propriété. */
function estLecture(n: Noeud, fichier: string): boolean {
	if (n.type !== 'MemberExpression' || n.computed) return false;
	const prop = nomDe(n.property);
	if (prop === 'name') return PORTEURS.includes(nomDe(n.object));
	return NOMS.includes(prop) || (prop === 'entry' && WISE.test(fichier));
}

/** (b) une variable rendue au balisage ou mise dans un objet. */
function estVariableRendue(n: Noeud, ancetres: Noeud[]): boolean {
	if (n.type !== 'Identifier' || !VARIABLES.includes(String(n.name))) return false;
	const parent = ancetres.at(-1);
	if (parent?.type === 'ExpressionTag') return true;
	return parent?.type === 'Property' && parent.value === n && ancetres.at(-2)?.type === 'ObjectExpression';
}

function estCouvert(ancetres: Noeud[]): boolean {
	return ancetres.some((a, i) => {
		if (a.type === 'CallExpression') {
			const callee = a.callee as Noeud;
			if (callee.type === 'Identifier') return ['isolateName', 'triggerDownload'].includes(nomDe(callee));
			if (nomDe(callee) === 'append') return true;
			return nomDe(callee) === 'map' && nomDe((a.arguments as unknown[])[0]) === 'isolateName';
		}
		return a.type === 'Attribute' && a.name === 'fileName' && ancetres[i - 1]?.type === 'Component';
	});
}

/** Les lectures d'un nom de fichier qui ne passent pas par `isolateName`, par leur nom. */
function lecturesNues(source: string, fichier: string): string[] {
	const svelte = fichier.endsWith('.ts') ? `<script lang="ts">\n${source}\n</script>` : source;
	const ast = parse(svelte, { modern: true });
	const out: string[] = [];
	visiter([ast.instance, ast.module, ast.fragment], [], (n, ancetres) => {
		if ((estLecture(n, fichier) || estVariableRendue(n, ancetres)) && !estCouvert(ancetres)) out.push(nomDe(n));
	});
	return out;
}

function* fichiers(dossier: string): Generator<string> {
	for (const e of readdirSync(dossier, { withFileTypes: true })) {
		const p = join(dossier, e.name);
		if (e.isDirectory()) yield* fichiers(p);
		else yield p;
	}
}

const EST_TEST = /\.(test|spec)(-helper)?\.|\.test-helper\./;
/** Lus par l'arbre seulement s'ils nomment l'un des mots cherchés : les autres n'ont rien à relever. */
const CANDIDAT = new RegExp(`\\b(${[...VARIABLES, 'name', 'entry'].join('|')})\\b`);

function relever(): Map<string, string[]> {
	const out = new Map<string, string[]>();
	for (const p of fichiers(RACINE)) {
		if (!/\.(svelte|ts)$/.test(p) || EST_TEST.test(p)) continue;
		const source = readFileSync(p, 'utf8');
		if (!CANDIDAT.test(source)) continue;
		const r = relative(RACINE, p).split(sep).join('/');
		const nues = lecturesNues(source, r);
		if (nues.length > 0) out.set(r, nues);
	}
	return out;
}

// ---------------------------------------------------------------------------------------------
// La garde
// ---------------------------------------------------------------------------------------------

describe('noms de fichiers — les lectures hors d’`isolateName` sont un ensemble clos (#2284)', () => {
	const releve = relever();

	it('un site neuf passe par `isolateName`, ou s’inscrit avec son motif ; une ligne périmée se retire', () => {
		const vu = Object.fromEntries([...releve].map(([f, l]) => [f, l.length]).sort());
		const inscrit = Object.fromEntries(Object.entries(EXEMPTIONS).map(([f, [n]]) => [f, n]).sort());
		expect(vu).toEqual(inscrit);
	});

	it('chaque exemption a son motif', () => {
		for (const [f, [, motif]] of Object.entries(EXEMPTIONS)) expect(motif.length, f).toBeGreaterThan(15);
	});
});

describe('noms de fichiers — sondes de l’extracteur', () => {
	const svelte = (s: string, f = 'x.svelte') => lecturesNues(s, f);

	it('relève un nom nu, au balisage, en argument et dans un script', () => {
		expect(svelte('<p>{doc.originalFilename}</p>')).toEqual(['originalFilename']);
		expect(svelte('<p>{file?.name ?? "x"}</p>')).toEqual(['name']);
		expect(svelte('<p>{entry.pdf?.name}</p>')).toEqual(['name']);
		expect(svelte('<img alt={fileName} />')).toEqual(['fileName']);
		expect(svelte("<p>{t('k', 'r', { movedTo: moved })}</p>")).toEqual(['moved']);
		expect(svelte("<p>{t('k', 'r', { filename })}</p>")).toEqual(['filename']);
		expect(svelte('export const f = (d: { filename: string }) => d.filename;', 'x.ts')).toEqual(['filename']);
	});

	it('`.entry` ne compte que dans les écrans de Wise', () => {
		expect(svelte('<li>{e.entry}</li>', 'routes/(app)/reconciliation/wise/+page.svelte')).toEqual(['entry']);
		expect(svelte('<li>{e.entry}</li>', 'lib/features/journal-entries/X.svelte')).toEqual([]);
	});

	it('laisse un nom couvert, un type, une déstructuration, un commentaire', () => {
		expect(svelte('<p>{isolateName(doc.originalFilename)}</p>')).toEqual([]);
		expect(svelte("<p>{noms(d?.filenames).map(isolateName).join(', ')}</p>")).toEqual([]);
		expect(svelte('<Apercu fileName={doc.originalFilename} />')).toEqual([]);
		expect(svelte("form.append('file', file, file.name); triggerDownload(b, d.filename);", 'x.ts')).toEqual([]);
		expect(svelte('interface P { fileName: string }\nconst { fileName }: P = p; // d.filename', 'x.ts')).toEqual([]);
		expect(svelte('<p>{compte.name}</p>')).toEqual([]);
	});
});
