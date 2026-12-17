// @vitest-environment node
/**
 * Inventaire clos des tableaux — Story 98-4 (#1974, #1975, #1976), règle D1 de l'Epic 98.
 *
 * `ui/table` est le tableau commun. Cette garde lit le BALISAGE de chaque `.svelte` de `src/` (par
 * `svelte/compiler`) et exige que (a) les `<table>` faits à la main, par fichier, ÉGALENT
 * `TABLES_A_LA_MAIN` ; (b) les éléments de tableau à gestionnaire de souris ÉGALENT `CLICS` : un
 * `<th onclick>` ne se trie pas au clavier, un `<tr onclick>` ne s'ouvre pas au clavier ; (c) les deux
 * listes pilotes emploient `Table.Root` une fois ; (d) `ui/table` s'importe sous le nom `Table`, que (b)
 * et (c) cherchent.
 *
 * **Les tables ne font que raccourcir.** Un tableau neuf s'écrit avec `ui/table` ; une entrée en plus
 * se justifie en revue, avec son motif.
 *
 * Ce qu'elle ne détecte pas : un geste de souris posé par décomposition (`{...props}`), par une action
 * (`use:`, `{@attach}`) ou par `addEventListener`, ou sur un élément qui entoure le tableau (`<div onclick>`) ; un tableau fait de `<div>` ; un `<svelte:element this="table">` (aucun au
 * 2026-12-09) ; un `scope` absent dans un `<table>` encore à la main, que la table (a) borne.
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { clicsDeTableau, compterComposant, compterElement } from './gabarit.test-helper';

const RACINE = 'src';
const COMPOSANT = 'lib/components/ui/table/table.svelte';

/** Les `<table>` encore faits à la main, par fichier : chacun passe au composant avec l'epic de son écran. */
const TABLES_A_LA_MAIN: Record<string, number> = {
	'lib/components/invoices/InvoiceForm.svelte': 1,
	'lib/features/bank-import/BankImportList.svelte': 1,
	'lib/features/bank-import/BankImportUpload.svelte': 5,
	'lib/features/bank-import/BankProfileList.svelte': 1,
	'lib/features/bank-import/ManualStatementForm.svelte': 1,
	'lib/features/exchange-rates/ExchangeRatesScreen.svelte': 1,
	'lib/features/fiscal-years/RevaluationPanel.svelte': 1,
	'lib/features/homepage/ExpensePieCard.svelte': 1,
	'lib/features/homepage/MonthlyBarsCard.svelte': 1,
	'lib/features/invoices/InvoiceSettlements.svelte': 1,
	'lib/features/journal-entries/ConversionAssistant.svelte': 1,
	'lib/features/journal-entries/JournalEntryForm.svelte': 1,
	'lib/features/mcp-prompts/McpPromptDetail.svelte': 1,
	'lib/features/mcp-prompts/McpPromptsList.svelte': 1,
	'lib/features/mcp-sends/McpSendsList.svelte': 1,
	'lib/features/mcp-server/McpKeysSection.svelte': 1,
	'lib/features/open-items/LetteringGroupPanel.svelte': 1,
	'lib/features/open-items/OpenItemsTable.svelte': 1,
	'lib/features/provider/ProviderReviewPage.svelte': 3,
	'lib/features/reconciliation/GroupSettlementModal.svelte': 2,
	'lib/features/reconciliation/LinkSettlementModal.svelte': 2,
	'lib/features/reconciliation/ReconciliationProposals.svelte': 1,
	'lib/features/reconciliation/TransactionSplitModal.svelte': 1,
	'lib/features/reconciliation/rules/RulesList.svelte': 1,
	'lib/features/reminders/ReminderHistory.svelte': 1,
	'lib/features/reports/AgedReceivablesView.svelte': 1,
	'lib/features/reports/BalanceSheetView.svelte': 3,
	'lib/features/reports/GeneralLedgerView.svelte': 1,
	'lib/features/reports/IncomeStatementView.svelte': 2,
	'lib/features/reports/JournalReportView.svelte': 1,
	'lib/features/reports/ProjectExpensesView.svelte': 1,
	'lib/features/reports/ProjectReturnView.svelte': 1,
	'lib/features/reports/TrialBalanceView.svelte': 1,
	'lib/features/vat-form/VatConcordanceSection.svelte': 3,
	'lib/features/vat-form/VatFormCorrections.svelte': 1,
	'lib/features/vat-form/VatFormFigures.svelte': 3,
	'lib/features/vat-form/VatFormLinesTable.svelte': 1,
	'lib/features/vat-form/VatFormNonDeductible.svelte': 1,
	'lib/features/vat-recoding/VatPairingEntry.svelte': 1,
	'lib/features/vat-recoding/VatRecodingEntry.svelte': 1,
	'lib/features/vat-returns/VatAnnualReconciliation.svelte': 4,
	'lib/features/vat-returns/VatReturnDelta.svelte': 1,
	'lib/features/vat-returns/VatReturnHistory.svelte': 1,
	'lib/features/vat-returns/VatReturnSettleDialog.svelte': 1,
	'lib/features/vat-settings/VatSettingsScreen.svelte': 2,
	'routes/(app)/accounts/vat-defaults/+page.svelte': 1,
	'routes/(app)/audit-log/+page.svelte': 1,
	'routes/(app)/bank-accounts/+page.svelte': 1,
	'routes/(app)/bank-import/[id]/+page.svelte': 1,
	'routes/(app)/contacts/+page.svelte': 1,
	'routes/(app)/credit-notes/+page.svelte': 1,
	'routes/(app)/credit-notes/[id]/+page.svelte': 1,
	'routes/(app)/invoices/[id]/+page.svelte': 1,
	'routes/(app)/invoices/due-dates/+page.svelte': 1,
	'routes/(app)/invoices/reminders/+page.svelte': 1,
	'routes/(app)/journal-entries/+page.svelte': 1,
	'routes/(app)/journal-entries/[id]/+page.svelte': 1,
	'routes/(app)/payment-batches/+page.svelte': 1,
	'routes/(app)/payment-batches/[id]/+page.svelte': 1,
	'routes/(app)/products/+page.svelte': 1,
	'routes/(app)/settings/api-keys/+page.svelte': 1,
	'routes/(app)/settings/dunning/+page.svelte': 1,
	'routes/(app)/settings/opening-balances/+page.svelte': 2,
	'routes/(app)/settings/vat-codes/+page.svelte': 1,
	'routes/(app)/settings/vat-rates/+page.svelte': 1,
	'routes/(app)/supplier-invoices/[id]/+page.svelte': 1,
};

/** Les éléments de tableau à gestionnaire de souris. */
const CLICS: Record<string, Record<string, number>> = {
	'routes/(app)/credit-notes/+page.svelte': { tr: 1 }, // à la souris ; le lien « Voir » de la ligne le double
	'routes/(app)/payment-batches/+page.svelte': { tr: 1 }, // à la souris ; le lien « Voir » de la ligne le double
	'routes/(app)/supplier-invoices/+page.svelte': { 'Table.Row': 1 }, // à la souris ; le lien « Voir » de la ligne le double
};

const PILOTES = ['routes/(app)/invoices/+page.svelte', 'routes/(app)/supplier-invoices/+page.svelte'];

function fichiersSvelte(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dir, e.name);
		if (e.isDirectory()) return fichiersSvelte(chemin);
		return e.name.endsWith('.svelte') && !e.name.includes('.test.') ? [chemin] : [];
	});
}

/** Pour chaque import de `ui/table` d'un source : est-ce `import * as Table` depuis l'index ? */
function importsDeTable(source: string): boolean[] {
	return [...source.matchAll(/import\s+([^;'"]*?)\s+from\s+['"]([^'"]*\/ui\/table(?:\/[^'"]*)?)['"]/g)].map(
		([, quoi, chemin]) => quoi === '* as Table' && chemin === '$lib/components/ui/table',
	);
}

const SOURCES = new Map(
	fichiersSvelte(RACINE).map((f) => [relative(RACINE, f).split(sep).join('/'), readFileSync(f, 'utf8')]),
);

describe('relevé — sondes sur source synthétique', () => {
	it('compte un <table>, ignore celui d’un commentaire et d’un script', () => {
		expect(compterElement('{#if a}<table></table>{/if}<table></table>', 'table')).toBe(2);
		expect(compterElement('<!-- <table></table> --><p>x</p>', 'table')).toBe(0);
		expect(compterElement('<script>const s = "<table>";</script><p>x</p>', 'table')).toBe(0);
	});

	it('relève les onclick des lignes et des cellules, HTML ou composants, et eux seuls', () => {
		expect(
			clicsDeTableau('<table><thead><tr><th onclick={f}>a</th><th {onclick}>b</th><th>c</th></tr></thead></table>'),
		).toEqual({ th: 2 });
		expect(clicsDeTableau('<Table.Row onclick={f}><Table.Cell>x</Table.Cell></Table.Row>')).toEqual({ 'Table.Row': 1 });
		expect(clicsDeTableau('<Table.Head onclick={f}>x</Table.Head>')).toEqual({ 'Table.Head': 1 });
		expect(clicsDeTableau('<Table.Head><button onclick={f}>x</button></Table.Head>')).toEqual({});
		expect(clicsDeTableau('<Table.SortHead direction={null} onsort={f}>x</Table.SortHead>')).toEqual({});
	});

	it('relève aussi tbody et thead, ondblclick, onmousedown et on:click ; non onkeydown ni onmouseenter', () => {
		expect(clicsDeTableau('<table><thead ondblclick={f}></thead><tbody onclick={f}></tbody></table>')).toEqual({
			thead: 1,
			tbody: 1,
		});
		expect(clicsDeTableau('<Table.Body onmousedown={f}></Table.Body>')).toEqual({ 'Table.Body': 1 });
		expect(clicsDeTableau('<table><tbody><tr on:click={f}></tr></tbody></table>')).toEqual({ tr: 1 });
		expect(clicsDeTableau('<Table.Row onkeydown={f} onmouseenter={f}></Table.Row>')).toEqual({});
	});

	it('reconnaît l’import attendu de ui/table, et refuse un autre nom ou un import nommé', () => {
		expect(importsDeTable("import * as Table from '$lib/components/ui/table';")).toEqual([true]);
		expect(importsDeTable("import * as T from '$lib/components/ui/table';")).toEqual([false]);
		expect(importsDeTable("import { Row as R } from '$lib/components/ui/table/index.js';")).toEqual([false]);
		expect(importsDeTable("import {\n\tRoot,\n} from '$lib/components/ui/table';")).toEqual([false]);
		expect(importsDeTable("import * as Tooltip from '$lib/components/ui/tooltip';")).toEqual([]);
	});

	it('compte Table.Root par son nom', () => {
		expect(compterComposant('<Table.Root></Table.Root>', 'Table.Root')).toBe(1);
	});
});

describe('inventaire clos des tableaux', () => {
	it('(a) les <table> faits à la main égalent la table close', () => {
		const releve: Record<string, number> = {};
		for (const [chemin, source] of SOURCES) {
			const n = compterElement(source, 'table');
			if (n > 0 && chemin !== COMPOSANT) releve[chemin] = n;
		}
		expect(
			releve,
			'<table> fait à la main : employer ui/table, ou mettre TABLES_A_LA_MAIN à jour (la table ne fait que raccourcir)',
		).toEqual(TABLES_A_LA_MAIN);
		expect(compterElement(SOURCES.get(COMPOSANT) as string, 'table')).toBe(1);
	});

	it('(b) les éléments de tableau à gestionnaire de souris égalent la table close', () => {
		const releve: Record<string, Record<string, number>> = {};
		for (const [chemin, source] of SOURCES) {
			const clics = clicsDeTableau(source);
			if (Object.keys(clics).length > 0) releve[chemin] = clics;
		}
		expect(
			releve,
			'geste de souris sur un élément de tableau : inatteignable au clavier. Employer Table.SortHead pour trier, un lien pour ouvrir',
		).toEqual(CLICS);
	});

	it('(d) ui/table s’importe partout par `import * as Table`', () => {
		const releve = [...SOURCES].map(([chemin, source]) => [chemin, importsDeTable(source)] as const);
		expect(
			releve.filter(([, i]) => i.includes(false)).map(([chemin]) => chemin),
			"écrire import * as Table from '$lib/components/ui/table' : la garde cherche ce nom",
		).toEqual([]);
		// Le relevé ne passe pas à vide : les deux pilotes y sont.
		const employeurs = releve.filter(([, i]) => i.length > 0).map(([chemin]) => chemin);
		expect(employeurs).toEqual(expect.arrayContaining(PILOTES));
	});

	it('(c) les deux listes pilotes n’écrivent aucune balise de tableau et emploient Table.Root une fois', () => {
		for (const chemin of PILOTES) {
			const source = SOURCES.get(chemin) as string;
			for (const balise of ['table', 'thead', 'tbody', 'tr', 'th', 'td']) {
				expect(compterElement(source, balise), `${chemin} : <${balise}>`).toBe(0);
			}
			expect(compterComposant(source, 'Table.Root'), chemin).toBe(1);
		}
	});
});
