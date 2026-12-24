// @vitest-environment node
/**
 * Inventaire clos des formulaires — Story 98-5 (#1977), règle D1 (« un composant par geste ») et
 * décision Q5 de Guy (2026-12-11) : `NativeSelect` est LE composant du choix dans une liste de
 * formulaire ; `ui/select` (bits-ui) sort des formulaires au fil des stories de déploiement.
 *
 * Deux ENSEMBLES CLOS, lus par l'arbre syntaxique et non par expression régulière (un `<select>` ou un
 * import en commentaire ne compte pas) : `svelte/compiler` lit les `.svelte` (le balisage, et le
 * `<script>` pour les imports) ; l'API de `typescript` lit les `.ts` — `svelte/compiler` ne lit pas un `.ts`.
 *
 * (a) les fichiers `.svelte` qui écrivent un `<select>` BRUT (`SELECTS_BRUTS`) ;
 * (b) les fichiers `.svelte` et `.ts` qui importent `$lib/components/ui/select` (`IMPORTEURS_UI_SELECT`).
 *
 * **Les tables ne font que raccourcir.** Un fichier absent de la table qui écrit un `<select>` brut ou
 * importe `ui/select` ÉCHOUE ; une ligne dont le fichier ne le fait plus ÉCHOUE aussi (elle se retire à
 * la migration de l'écran). Avant d'ajouter une ligne : le composant `NativeSelect` ne convient-il pas ?
 *
 * Exempté de (a), seul : `native-select.svelte`, qui écrit LE `<select>`. Le dossier `ui/select/` lui-même
 * est hors de (b) (il ne s'importe pas par ce chemin). Tests exclus.
 *
 * Écran pilote (AC10) : la page des Comptes analytiques n'a ni `<input>` (hors la case des archivés), ni
 * `<select>`, ni `<label>` enveloppant un contrôle.
 *
 * Ce qu'elle ne voit pas (angles morts assumés) : `<svelte:element this="select">`, un import
 * dynamique `import('…/ui/select')`, les labels enveloppants et les erreurs reliées à la main hors de
 * la page migrée.
 *
 * **Relevé du 2026-12-11, par cet extracteur** : 266 fichiers `.svelte` hors tests ; 43 écrivent un
 * `<select>` brut (dont `native-select.svelte`, exempté : 42 lignes à la table ; 47 depuis l'entrée des écrans de TVA de la release 0.27.0, sur 48 fichiers) ; `grep -rlE "<select\b"`
 * en voit 44, car `accounts/+page.svelte` n'écrit `<select` qu'en commentaire (il choisit par bits-ui :
 * il est de l'ensemble (b)) et `native-select.svelte` s'y ajoute ; 50 depuis la même entrée, `AccountVatDefaultField.svelte`
 * ne l'écrivant aussi qu'en commentaire. 7 importeurs de `ui/select` (6 depuis que `VatPurchaseAssistant` n'existe plus).
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, posix, relative, sep } from 'node:path';
import { parse } from 'svelte/compiler';
import ts from 'typescript';

const RACINE = 'src';
const UI_SELECT = 'lib/components/ui/select';

const EXEMPTES = ['lib/components/ui/native-select/native-select.svelte'];

const DEPLOIEMENT = 'à la story de déploiement (98-5-d1 à d3, à nommer par le Project Lead)';
const D4 = 'à la story de déploiement d4, après l’Epic 99 (contacts)';
const TVA = 'TVA, epic du contributeur';
/** Écran des baux (Story 80-1b), écrit avant la charte et entré à la reprise de main v0.29.0 : à migrer, story à planifier. */
const BAUX = 'à migrer vers les composants de la charte, story à planifier dans l’Epic 80';

/** Les `<select>` bruts encore écrits à la main : chaque fichier avec le motif de son maintien. */
const SELECTS_BRUTS: Record<string, string> = {
	'lib/components/invoices/InvoiceForm.svelte': TVA,
	'lib/features/accounts/AccountCurrencyFields.svelte': DEPLOIEMENT,
	'lib/features/accounts/AccountMirrorField.svelte': DEPLOIEMENT,
	'lib/features/admin-backup/AutoBackupSection.svelte': DEPLOIEMENT,
	'lib/features/bank-accounts/BankAccountJournalLinkForm.svelte': DEPLOIEMENT,
	'lib/features/bank-import/BankImportUpload.svelte': DEPLOIEMENT,
	'lib/features/bank-import/BankProfileForm.svelte': DEPLOIEMENT,
	'lib/features/bank-import/BankProfileSelector.svelte': DEPLOIEMENT,
	'lib/features/bank-import/ManualStatementForm.svelte': DEPLOIEMENT,
	'lib/features/exchange-rates/ExchangeRatesScreen.svelte': DEPLOIEMENT,
	'lib/features/homepage/FiscalYearPicker.svelte': DEPLOIEMENT,
	'lib/features/invoices/SettleInvoiceDialog.svelte': DEPLOIEMENT,
	'lib/features/journal-entries/JournalEntryForm.svelte': TVA,
	'lib/features/journal-entries/LineAttributesDialog.svelte': TVA,
	'lib/features/leases/LeaseForm.svelte': BAUX,
	'lib/features/open-items/OpenItemsScreen.svelte': DEPLOIEMENT,
	'lib/features/projects/ProjectReassignDialog.svelte': DEPLOIEMENT,
	'lib/features/provider/ProviderReviewPage.svelte': DEPLOIEMENT,
	'lib/features/reconciliation/ManualMatchModal.svelte': DEPLOIEMENT,
	'lib/features/reconciliation/TransactionSplitModal.svelte': DEPLOIEMENT,
	'lib/features/reconciliation/rules/RuleFormModal.svelte': DEPLOIEMENT,
	'lib/features/reminders/ManualReminderDialog.svelte': DEPLOIEMENT,
	'lib/features/reminders/ReminderSendDialog.svelte': DEPLOIEMENT,
	'lib/features/reports/GroupingControls.svelte': DEPLOIEMENT,
	'lib/features/reports/ReportSelector.svelte': DEPLOIEMENT,
	'lib/features/settings/CurrencySettingsSection.svelte': DEPLOIEMENT,
	'lib/features/settings/EmailTestSection.svelte': DEPLOIEMENT,
	'lib/features/supplier-invoices/SupplierCreatePanel.svelte': DEPLOIEMENT,
	'lib/features/supplier-invoices/SupplierInvoiceForm.svelte': TVA,
	'lib/features/vat-codes/VatCodeDialog.svelte': TVA,
	'lib/features/vat-form/VatFormScreen.svelte': TVA,
	'lib/features/vat-recoding/VatRecodingPager.svelte': TVA,
	'lib/features/vat-settings/VatSettingsScreen.svelte': TVA,
	'routes/(app)/accounts/groups/+page.svelte': DEPLOIEMENT,
	'routes/(app)/audit-log/+page.svelte': DEPLOIEMENT,
	'routes/(app)/bank-accounts/+page.svelte': DEPLOIEMENT,
	'routes/(app)/contacts/+page.svelte': D4,
	'routes/(app)/invoices/+page.svelte': DEPLOIEMENT,
	'routes/(app)/payment-batches/+page.svelte': DEPLOIEMENT,
	'routes/(app)/products/+page.svelte': DEPLOIEMENT,
	'routes/(app)/reconciliation/+page.svelte': DEPLOIEMENT,
	'routes/(app)/reconciliation/paypal/+page.svelte': DEPLOIEMENT,
	'routes/(app)/reports/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/api-keys/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/dunning/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/invoicing/+page.svelte': DEPLOIEMENT,
	'routes/(app)/supplier-invoices/[id]/+page.svelte': DEPLOIEMENT,
	'routes/onboarding/+page.svelte': DEPLOIEMENT,
};

/** Les importeurs de `ui/select` (bits-ui), « à migrer vers `NativeSelect` », avec leur story. */
const IMPORTEURS_UI_SELECT: Record<string, string> = {
	'routes/(app)/users/+page.svelte': 'à migrer vers NativeSelect — 98-5-d3',
	'routes/(app)/accounts/+page.svelte': 'à migrer vers NativeSelect — 98-5-d3',
	'routes/(app)/contacts/+page.svelte': 'à migrer vers NativeSelect — d4, après l’Epic 99',
	'routes/(app)/journal-entries/+page.svelte': 'à migrer vers NativeSelect — d4, après l’Epic 99',
	'lib/features/journal-entries/JournalEntryForm.svelte': 'à migrer vers NativeSelect — TVA, epic du contributeur',
	'routes/design-system/+page.svelte': 'démonstration de ui/select, retirée avec son dernier emploi',
};

// ---------------------------------------------------------------------------------------------
// Lecture
// ---------------------------------------------------------------------------------------------

interface Noeud {
	type: string;
	name?: string;
	[cle: string]: unknown;
}

function visiter(n: unknown, f: (noeud: Noeud) => void): void {
	if (!n || typeof n !== 'object') return;
	if (Array.isArray(n)) return n.forEach((x) => visiter(x, f));
	const noeud = n as Noeud;
	if (noeud.type === 'Comment') return;
	f(noeud);
	for (const v of Object.values(noeud)) visiter(v, f);
}

/** Nombre de `<select>` écrits dans le balisage (le script et les commentaires sont exclus). */
export function compterSelectsBruts(source: string): number {
	let n = 0;
	visiter(parse(source, { modern: true }).fragment, (x) => {
		if (x.type === 'RegularElement' && x.name === 'select') n++;
	});
	return n;
}

/** Les chemins importés (ou ré-exportés) par un source `.svelte` (instance et module) ou `.ts`. */
export function cheminsImportes(source: string, fichier: string): string[] {
	const out: string[] = [];
	if (fichier.endsWith('.ts')) {
		const sf = ts.createSourceFile(fichier, source, ts.ScriptTarget.Latest, true);
		for (const s of sf.statements) {
			if (
				(ts.isImportDeclaration(s) || ts.isExportDeclaration(s)) &&
				s.moduleSpecifier &&
				ts.isStringLiteral(s.moduleSpecifier)
			) {
				out.push(s.moduleSpecifier.text);
			}
		}
		return out;
	}
	const ast = parse(source, { modern: true });
	for (const script of [ast.instance, ast.module]) {
		if (!script) continue;
		for (const s of script.content.body as Noeud[]) {
			if (['ImportDeclaration', 'ExportNamedDeclaration', 'ExportAllDeclaration'].includes(s.type)) {
				const src = s.source as { value?: unknown } | null | undefined;
				if (src && typeof src.value === 'string') out.push(src.value);
			}
		}
	}
	return out;
}

/** Vrai si le source importe le dossier `ui/select` (`$lib/…` ou chemin relatif résolu depuis `fichier`). */
export function importeUiSelect(source: string, fichier: string): boolean {
	return cheminsImportes(source, fichier).some((spec) => {
		const resolu = spec.startsWith('$lib/')
			? `lib/${spec.slice('$lib/'.length)}`
			: spec.startsWith('.')
				? posix.normalize(posix.join(posix.dirname(fichier), spec))
				: spec;
		return resolu === UI_SELECT || resolu.startsWith(`${UI_SELECT}/`);
	});
}

/** Ce que la page des Comptes analytiques n'a plus le droit d'écrire à la main (AC10). */
export function ecartsFormulaire(source: string): { inputs: number; selects: number; labels: number } {
	const fragment = parse(source, { modern: true }).fragment;
	const estCase = (n: Noeud) =>
		((n.attributes ?? []) as { type: string; name?: string; value?: unknown }[]).some(
			(a) =>
				a.type === 'Attribute' &&
				a.name === 'type' &&
				Array.isArray(a.value) &&
				(a.value[0] as { data?: string })?.data === 'checkbox',
		);
	let inputs = 0;
	let selects = 0;
	let labels = 0;
	visiter(fragment, (n) => {
		if (n.type === 'RegularElement' && n.name === 'input' && !estCase(n)) inputs++;
		if (n.type === 'RegularElement' && n.name === 'select') selects++;
		if (n.type === 'RegularElement' && n.name === 'label') {
			let enveloppe = false;
			visiter(n.fragment, (d) => {
				if (d.type === 'Component') enveloppe = true;
				if (d.type === 'RegularElement' && ['input', 'select', 'textarea'].includes(d.name ?? '') && !estCase(d)) {
					enveloppe = true;
				}
			});
			if (enveloppe) labels++;
		}
	});
	return { inputs, selects, labels };
}

function* fichiers(dossier: string): Generator<string> {
	for (const e of readdirSync(dossier, { withFileTypes: true })) {
		const p = join(dossier, e.name);
		if (e.isDirectory()) yield* fichiers(p);
		else yield p;
	}
}

const rel = (p: string) => relative(RACINE, p).split(sep).join('/');
const EST_TEST = /\.(test|spec)(-helper)?\.|\.test-helper\./;
const TOUS = [...fichiers(RACINE)].filter((p) => !EST_TEST.test(p)).map((p) => ({ p, r: rel(p) }));

// ---------------------------------------------------------------------------------------------
// (a) les <select> bruts
// ---------------------------------------------------------------------------------------------

describe('formulaires — (a) les <select> bruts sont un ensemble clos', () => {
	const svelte = TOUS.filter((f) => f.r.endsWith('.svelte'));
	const relevé = svelte
		.filter((f) => compterSelectsBruts(readFileSync(f.p, 'utf8')) > 0)
		.map((f) => f.r)
		.filter((r) => !EXEMPTES.includes(r))
		.sort();

	it('sonde positive : l’extracteur lit les .svelte (le relevé n’est pas vide)', () => {
		expect(svelte.length).toBeGreaterThan(200);
		expect(relevé.length).toBeGreaterThan(20);
	});

	it('tout fichier qui écrit un <select> brut est à la table (sinon : utiliser NativeSelect)', () => {
		const absents = relevé.filter((r) => !(r in SELECTS_BRUTS));
		expect(absents, 'écrit un <select> brut sans être inscrit : employer NativeSelect').toEqual([]);
	});

	it('toute ligne de la table écrit encore un <select> brut (la table se vide à mesure)', () => {
		const perimees = Object.keys(SELECTS_BRUTS).filter((r) => !relevé.includes(r));
		expect(perimees, 'ligne à retirer de SELECTS_BRUTS : le fichier n’écrit plus de <select>').toEqual([]);
	});

	it('les exemptés sont les seuls composants qui écrivent LE <select>, et chaque ligne a son motif', () => {
		expect(EXEMPTES).toEqual(['lib/components/ui/native-select/native-select.svelte']);
		expect(compterSelectsBruts(readFileSync(join(RACINE, EXEMPTES[0]), 'utf8'))).toBe(1);
		for (const [r, motif] of Object.entries(SELECTS_BRUTS)) expect(motif.length, r).toBeGreaterThan(5);
	});

	// 48 à la reprise de main (v0.29.0) dans l'Epic 80 : + `LeaseForm.svelte` (Story 80-1b).
	it('le total : 48 lignes (49 fichiers à <select> brut au relevé, moins l’exempté)', () => {
		expect(Object.keys(SELECTS_BRUTS).length).toBe(48);
		expect(relevé.length).toBe(48);
	});

	it('la page des Comptes analytiques et /design-system ne sont plus à la table', () => {
		expect('routes/(app)/settings/projects/+page.svelte' in SELECTS_BRUTS).toBe(false);
		expect('routes/design-system/+page.svelte' in SELECTS_BRUTS).toBe(false);
	});

	it('sondes : un <select> dans {#if}, {#each}, un snippet, un composant est compté ; en commentaire, non', () => {
		expect(compterSelectsBruts('{#if a}<select></select>{/if}')).toBe(1);
		expect(compterSelectsBruts('{#each xs as x}<select></select>{/each}')).toBe(1);
		expect(compterSelectsBruts('{#snippet s()}<select></select>{/snippet}')).toBe(1);
		expect(compterSelectsBruts('<Dialog.Content><select></select></Dialog.Content>')).toBe(1);
		expect(compterSelectsBruts('<!-- <select></select> --><p>x</p>')).toBe(0);
		expect(compterSelectsBruts('<script>// <select></select>\n</script><p>x</p>')).toBe(0);
	});
});

// ---------------------------------------------------------------------------------------------
// (b) les importeurs de ui/select
// ---------------------------------------------------------------------------------------------

describe('formulaires — (b) les importeurs de ui/select sont un ensemble clos', () => {
	const candidats = TOUS.filter(
		(f) => (f.r.endsWith('.svelte') || f.r.endsWith('.ts')) && !f.r.startsWith(`${UI_SELECT}/`),
	);
	const importeurs = candidats
		.filter((f) => importeUiSelect(readFileSync(f.p, 'utf8'), f.r))
		.map((f) => f.r)
		.sort();

	it('sonde positive : l’extracteur voit des importeurs, .svelte comme .ts lus', () => {
		expect(candidats.some((f) => f.r.endsWith('.ts'))).toBe(true);
		expect(importeurs.length).toBeGreaterThan(0);
	});

	it('tout importeur de ui/select est inscrit « à migrer vers NativeSelect »', () => {
		const absents = importeurs.filter((r) => !(r in IMPORTEURS_UI_SELECT));
		expect(absents, 'importe $lib/components/ui/select sans être inscrit : employer NativeSelect').toEqual([]);
	});

	it('toute ligne de la table importe encore ui/select (la table ne fait que raccourcir)', () => {
		const perimees = Object.keys(IMPORTEURS_UI_SELECT).filter((r) => !importeurs.includes(r));
		expect(perimees, 'ligne à retirer de IMPORTEURS_UI_SELECT').toEqual([]);
	});

	it('le total : 6 importeurs, tous « à migrer vers NativeSelect » ou démonstration', () => {
		expect(Object.keys(IMPORTEURS_UI_SELECT).length).toBe(6);
		expect(importeurs.length).toBe(6);
		for (const [r, motif] of Object.entries(IMPORTEURS_UI_SELECT)) {
			expect(/à migrer vers NativeSelect|démonstration/.test(motif), r).toBe(true);
		}
	});

	it('sondes : un import est compté ; la même chaîne en commentaire, non ; dans un .ts aussi', () => {
		const f = 'routes/(app)/x/+page.svelte';
		expect(importeUiSelect(`<script>import * as Select from '$lib/components/ui/select';</script>`, f)).toBe(true);
		expect(importeUiSelect(`<script>import { Root } from '$lib/components/ui/select/index.js';</script>`, f)).toBe(true);
		expect(importeUiSelect(`<script module>import * as S from '$lib/components/ui/select';</script>`, f)).toBe(true);
		expect(importeUiSelect(`<script>// import * as S from '$lib/components/ui/select';\n</script>`, f)).toBe(false);
		expect(importeUiSelect(`<!-- import * as S from '$lib/components/ui/select' --><p>x</p>`, f)).toBe(false);
		expect(importeUiSelect(`<script>import { Input } from '$lib/components/ui/input';</script>`, f)).toBe(false);
		expect(importeUiSelect(`import * as S from '$lib/components/ui/select';\nexport const a = 1;`, 'lib/x/a.ts')).toBe(true);
		expect(importeUiSelect(`export * from '$lib/components/ui/select';`, 'lib/x/a.ts')).toBe(true);
		expect(importeUiSelect(`// import * as S from '$lib/components/ui/select';\nexport const a = 1;`, 'lib/x/a.ts')).toBe(false);
		// chemin relatif résolu : depuis lib/features/x/, ../../components/ui/select est le dossier visé
		expect(importeUiSelect(`import S from '../../components/ui/select';`, 'lib/features/x/a.ts')).toBe(true);
		expect(importeUiSelect(`import S from '../../components/ui/selection';`, 'lib/features/x/a.ts')).toBe(false);
	});
});

// ---------------------------------------------------------------------------------------------
// Écran pilote : la page des Comptes analytiques (AC10)
// ---------------------------------------------------------------------------------------------

describe('formulaires — la page des Comptes analytiques (AC10)', () => {
	const PAGE = 'routes/(app)/settings/projects/+page.svelte';
	const source = readFileSync(join(RACINE, PAGE), 'utf8');

	it('aucun <input> (hors la case des archivés), aucun <select>, aucun <label> enveloppant un contrôle', () => {
		expect(ecartsFormulaire(source)).toEqual({ inputs: 0, selects: 0, labels: 0 });
	});

	it('sonde positive : la case « Afficher les comptes analytiques archivés » est bien là, exemptée', () => {
		expect(source).toContain('type="checkbox"');
	});

	it('sondes : un <input> brut, un <select> brut, un label enveloppant sont comptés ; la case seule non', () => {
		expect(ecartsFormulaire('<input type="date" />').inputs).toBe(1);
		expect(ecartsFormulaire('<input />').inputs).toBe(1);
		expect(ecartsFormulaire('<select></select>').selects).toBe(1);
		expect(ecartsFormulaire('<label>x <Input /></label>').labels).toBe(1);
		expect(ecartsFormulaire('<label>x <input /></label>')).toEqual({ inputs: 1, selects: 0, labels: 1 });
		expect(ecartsFormulaire('<label><input type="checkbox" /> x</label>')).toEqual({
			inputs: 0,
			selects: 0,
			labels: 0,
		});
	});
});
