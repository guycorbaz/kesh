// @vitest-environment node
/**
 * Inventaire clos des champs de date natifs — Story 98-6 (#1978), règle FO6 de la charte (« saisie et
 * affichage au format suisse ; jamais le champ de date natif du navigateur »).
 *
 * L'ENSEMBLE CLOS des fichiers `.svelte` (hors tests) qui écrivent un `<input type="date">` ou un
 * `<Input type="date">`, lu par l'arbre syntaxique (`svelte/compiler`) et non par expression régulière :
 * la même chaîne en commentaire (cas d'`onboarding/+page.svelte`) ne compte pas.
 *
 * **La table ne fait que raccourcir.** Un fichier absent de la table qui écrit un champ de date natif
 * ÉCHOUE (employer `DateInput`) ; une ligne dont le fichier ne le fait plus ÉCHOUE aussi (elle se retire
 * à la migration de l'écran). #1897 garde le déploiement aux autres écrans.
 *
 * **Sites non résolus** : un `type={…}` dynamique sur `input` ou `Input` ÉCHOUE, sauf s'il se résout en
 * littéral. L'ensemble des non résolus est VIDE au relevé ; la sonde positive le prouve. Exempté, seul :
 * `ui/input/input.svelte`, qui reçoit `type` de son appelant.
 *
 * Ce qu'elle ne voit pas (angles morts assumés) : un SECOND champ de date dans un fichier déjà inscrit
 * (la table est par fichier, la story de déploiement retire le fichier entier) ; `<svelte:element
 * this="input">` ; un `type` posé par un attribut étalé (`{...rest}`) ; un composant de date tiers ;
 * un champ de date écrit en `type="text"` ; un `<input type="date">` hors de `src/` (aucun).
 *
 * **Relevé du 2026-12-11, par cet extracteur** (périmètre : les `.svelte` de `frontend/src`, tests
 * exclus) : voir `TOTAL_FICHIERS`, recompté depuis la source par le test « le total ».
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { parse } from 'svelte/compiler';

const RACINE = 'src';
const EXEMPTES = ['lib/components/ui/input/input.svelte'];

const DEPLOIEMENT = 'à la story de déploiement de #1897';
const TVA = 'TVA, epic du contributeur';

/** Les champs de date natifs encore écrits : chaque fichier avec le motif de son maintien. */
const DATES_NATIVES: Record<string, string> = {
	'lib/components/invoices/InvoiceForm.svelte': TVA,
	'lib/features/accounts/AccountFreezeDialog.svelte': TVA,
	'lib/features/accounts/AccountUnfreezeDialog.svelte': TVA,
	'lib/features/bank-import/ManualStatementForm.svelte': DEPLOIEMENT,
	'lib/features/invoices/SettleInvoiceDialog.svelte': DEPLOIEMENT,
	'lib/features/invoices/WriteOffDialog.svelte': DEPLOIEMENT,
	'lib/features/journal-entries/ConversionAssistant.svelte': DEPLOIEMENT,
	'lib/features/journal-entries/JournalEntryForm.svelte': TVA,
	// Story 80-1b (fiche de bail), écrite avant la charte, entrée à la reprise de main v0.29.0.
	'lib/features/leases/LeaseForm.svelte': DEPLOIEMENT,
	'lib/features/mcp-server/McpKeysSection.svelte': DEPLOIEMENT,
	'lib/features/open-items/OpenItemsScreen.svelte': DEPLOIEMENT,
	'lib/features/provider-download/ProviderDownloadDialog.svelte': DEPLOIEMENT,
	'lib/features/reconciliation/ManualMatchModal.svelte': DEPLOIEMENT,
	'lib/features/reconciliation/TransactionSplitModal.svelte': DEPLOIEMENT,
	'lib/features/reminders/ManualReminderDialog.svelte': DEPLOIEMENT,
	'lib/features/reports/ReportSelector.svelte': DEPLOIEMENT,
	'lib/features/supplier-invoices/SupplierInvoiceForm.svelte': TVA,
	'lib/features/vat-recoding/VatRecodingPeriodFilter.svelte': TVA,
	'lib/features/vat-returns/VatReturnSettleDialog.svelte': TVA,
	'lib/features/vat-settings/VatSettingsScreen.svelte': TVA,
	'routes/(app)/audit-log/+page.svelte': DEPLOIEMENT,
	'routes/(app)/bank-accounts/+page.svelte': DEPLOIEMENT,
	'routes/(app)/invoices/due-dates/+page.svelte': DEPLOIEMENT,
	'routes/(app)/journal-entries/+page.svelte': DEPLOIEMENT,
	'routes/(app)/payment-batches/+page.svelte': DEPLOIEMENT,
	'routes/(app)/payment-batches/[id]/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/api-keys/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/fiscal-years/+page.svelte': DEPLOIEMENT,
	'routes/(app)/settings/vat-rates/+page.svelte': TVA,
	'routes/(app)/supplier-invoices/[id]/+page.svelte': DEPLOIEMENT,
	'routes/onboarding/+page.svelte': DEPLOIEMENT,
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

interface Releve {
	/** Nombre de `type="date"` (littéral, ou expression qui se résout en littéral). */
	dates: number;
	/** Nombre de `type={…}` qui ne se résout pas en littéral : un site non résolu. */
	nonResolus: number;
}

type Attribut = { type: string; name?: string; value?: unknown };

/** La valeur littérale d'un attribut `type`, `null` si elle ne se résout pas. */
function typeLitteral(a: Attribut): string | null {
	const lit = (v: unknown): string | null => {
		const x = v as Noeud | undefined;
		if (!x) return null;
		if (x.type === 'Text') return (x.data as string) ?? null;
		if (x.type === 'ExpressionTag') {
			const e = x.expression as Noeud;
			return e?.type === 'Literal' && typeof e.value === 'string' ? e.value : null;
		}
		return null;
	};
	if (Array.isArray(a.value)) return a.value.length === 1 ? lit(a.value[0]) : null;
	return lit(a.value);
}

/** Relève les champs de date natifs d'un source `.svelte` (le script et les commentaires sont exclus). */
export function releverDates(source: string): Releve {
	const r: Releve = { dates: 0, nonResolus: 0 };
	visiter(parse(source, { modern: true }).fragment, (x) => {
		const estChamp = (x.type === 'RegularElement' && x.name === 'input') || (x.type === 'Component' && x.name === 'Input');
		if (!estChamp) return;
		for (const a of (x.attributes ?? []) as Attribut[]) {
			if (a.type !== 'Attribute' || a.name !== 'type') continue;
			const v = typeLitteral(a);
			if (v === null) r.nonResolus++;
			else if (v === 'date') r.dates++;
		}
	});
	return r;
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
const SVELTE = [...fichiers(RACINE)]
	.filter((p) => p.endsWith('.svelte') && !EST_TEST.test(p))
	.map((p) => ({ p, r: rel(p), releve: releverDates(readFileSync(p, 'utf8')) }));

const relevé = SVELTE.filter((f) => f.releve.dates > 0 && !EXEMPTES.includes(f.r))
	.map((f) => f.r)
	.sort();

// ---------------------------------------------------------------------------------------------
// L'ensemble clos
// ---------------------------------------------------------------------------------------------

describe('dates — les champs de date natifs sont un ensemble clos (98-6, FO6)', () => {
	it('sonde positive : l’extracteur lit les .svelte et trouve des champs de date', () => {
		expect(SVELTE.length).toBeGreaterThan(200);
		expect(relevé.length).toBeGreaterThan(20);
	});

	it('tout fichier qui écrit un champ de date natif est à la table (sinon : employer DateInput)', () => {
		const absents = relevé.filter((r) => !(r in DATES_NATIVES));
		expect(absents, 'écrit un <input type="date"> sans être inscrit : employer DateInput').toEqual([]);
	});

	it('toute ligne de la table écrit encore un champ de date natif (la table se vide à mesure)', () => {
		const perimees = Object.keys(DATES_NATIVES).filter((r) => !relevé.includes(r));
		expect(perimees, 'ligne à retirer de DATES_NATIVES : le fichier n’écrit plus de type="date"').toEqual([]);
	});

	it('chaque ligne a son motif, « TVA, epic du contributeur » ou « à la story de déploiement de #1897 »', () => {
		for (const [r, motif] of Object.entries(DATES_NATIVES)) {
			expect([DEPLOIEMENT, TVA], r).toContain(motif);
		}
		for (const r of ['settings/vat-rates', 'InvoiceForm', 'JournalEntryForm', 'SupplierInvoiceForm']) {
			const f = Object.keys(DATES_NATIVES).find((k) => k.includes(r));
			expect(f, r).toBeDefined();
			expect(DATES_NATIVES[f as string], r).toBe(TVA);
		}
	});

	it('les deux écrans pilotes et /design-system ne sont plus à la table', () => {
		for (const r of [
			'routes/(app)/settings/projects/+page.svelte',
			'routes/(app)/invoices/+page.svelte',
			'routes/design-system/+page.svelte',
		]) {
			expect(r in DATES_NATIVES, r).toBe(false);
			expect(relevé.includes(r), r).toBe(false);
		}
	});

	it('le total : la table et le relevé disent le même nombre de fichiers (périmètre : .svelte de src, hors tests)', () => {
		expect(Object.keys(DATES_NATIVES).length).toBe(relevé.length);
		expect(relevé.length).toBe(TOTAL_FICHIERS);
	});
});

// ---------------------------------------------------------------------------------------------
// Les sites NON RÉSOLUS
// ---------------------------------------------------------------------------------------------

describe('dates — les sites non résolus (type={…} dynamique)', () => {
	it('l’ensemble des non résolus est vide, hors l’exempté nommé', () => {
		const non = SVELTE.filter((f) => f.releve.nonResolus > 0 && !EXEMPTES.includes(f.r)).map((f) => f.r);
		expect(non, 'type={…} dynamique sur input/Input : le résoudre en littéral').toEqual([]);
	});

	it('sonde positive : l’exempté est bien le seul qui reçoit `type`, et l’extracteur le voit', () => {
		expect(EXEMPTES).toEqual(['lib/components/ui/input/input.svelte']);
		const f = SVELTE.find((x) => x.r === EXEMPTES[0]);
		expect(f?.releve.nonResolus).toBeGreaterThan(0);
	});
});

// ---------------------------------------------------------------------------------------------
// Sondes de l'extracteur
// ---------------------------------------------------------------------------------------------

describe('dates — sondes positives de l’extracteur', () => {
	const n = (s: string) => releverDates(s).dates;
	it('un <input type="date"> dans {#if}, {#each}, un snippet, enfant d’un composant est compté', () => {
		expect(n('{#if a}<input type="date" />{/if}')).toBe(1);
		expect(n('{#each xs as x}<input type="date" />{/each}')).toBe(1);
		expect(n('{#snippet s()}<input type="date" />{/snippet}')).toBe(1);
		expect(n('<Dialog.Content><input type="date" /></Dialog.Content>')).toBe(1);
	});
	it('<Input type="date"> est compté ; type={"date"} littéral aussi', () => {
		expect(n('<Input type="date" />')).toBe(1);
		expect(n("<Input type={'date'} />")).toBe(1);
	});
	it('la même chaîne en commentaire n’est pas comptée ; type="text" non plus', () => {
		expect(n('<!-- <input type="date" /> --><p>x</p>')).toBe(0);
		expect(n('<script>// <input type="date" />\n</script><p>x</p>')).toBe(0);
		expect(n('<input type="text" />')).toBe(0);
		expect(n('<DateInput />')).toBe(0);
	});
	it('type={x} non résolu est un site non résolu (échec de la garde)', () => {
		expect(releverDates('<input type={x} />').nonResolus).toBe(1);
		expect(releverDates('<Input {type} />').nonResolus).toBe(1);
		expect(releverDates('<input type="date" />').nonResolus).toBe(0);
	});
});

/** 31 fichiers : 26 au relevé du 2026-12-11, plus cinq écrans de TVA entrés par la release 0.27.0 (accounts : gel et dégel, vat-recoding, vat-returns, vat-settings) ; 32 à la reprise de main (v0.29.0) dans l'Epic 80 (`LeaseForm.svelte`, Story 80-1b). */
const TOTAL_FICHIERS = 32;
