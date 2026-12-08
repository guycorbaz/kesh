// @vitest-environment node
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// Story 98-2 (#1971, #1972), revue P1 L1 : le filet d'une ligne de total doit se voir
// (`border-text-muted`), non rester au gris du bord par défaut. VatReportView (TVA,
// zone d'un contributeur) est un angle mort assumé de la fiche.
const FICHIERS = [
	'BalanceSheetView',
	'IncomeStatementView',
	'TrialBalanceView',
	'AgedReceivablesView',
	'GeneralLedgerView'
];

describe('filet des lignes de totaux', () => {
	it.each(FICHIERS)('%s : chaque <tr class="border-t font-semibold"> porte border-text-muted', (nom) => {
		const source = readFileSync(`src/lib/features/reports/${nom}.svelte`, 'utf8');
		const lignes = source.match(/<tr class="[^"]*\bborder-t\b[^"]*\bfont-semibold\b[^"]*"/g) ?? [];
		expect(lignes.length).toBeGreaterThan(0);
		for (const l of lignes) expect(l).toContain('border-text-muted');
	});

	it('GroupedReportRows : le sous-total se filète en border-text-muted', () => {
		const source = readFileSync('src/lib/features/reports/GroupedReportRows.svelte', 'utf8');
		expect(source).toContain("class:border-text-muted={row.kind === 'subtotal'}");
	});
});
