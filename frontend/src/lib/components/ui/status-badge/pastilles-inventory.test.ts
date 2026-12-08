// @vitest-environment node
/**
 * Inventaire clos des pastilles faites à la main — Story 98-1 (#1970), règle D1 de l'Epic 98.
 *
 * `StatusBadge` est la pastille d'état commune. Cette garde relève, dans tous les `.svelte`
 * de `src/`, les `<span>` de forme pastille (coins arrondis, `px-…`, `py-0.5`) et exige que
 * leur nombre par fichier ÉGALE la table `RESTE`. Elle rougit quand une pastille neuve
 * s'écrit à la main, et quand un fichier passe au composant sans que la table raccourcisse.
 *
 * **La table ne fait que raccourcir.** Une entrée en plus se justifie en revue, avec son
 * motif ; avant, se demander si `StatusBadge` ne convient pas.
 *
 * Elle relève une FORME, non un sens : une partie de ces pastilles ne dit pas un état
 * (compteur, étiquette). La Story 98-2 les trie.
 *
 * Ce qu'elle ne voit pas : une pastille bâtie sur un autre élément que `<span>`, avec une
 * autre marge que `py-0.5`, par un `style=`, ou dont les classes viennent du script.
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { compterPastilles } from './pastilles.test-helper';

const RACINE = 'src';

/** Pastilles encore faites à la main, par fichier. */
const RESTE: Record<string, number> = {
	'lib/features/imported-supplier-invoices/AttachDocumentPicker.svelte': 2,
	'lib/features/invoices/DunningPausedBadge.svelte': 1,
	'lib/features/invoices/PaymentStatusBadge.svelte': 1,
	'lib/features/mcp-prompts/McpPromptVersion.svelte': 1,
	'lib/features/mcp-sends/McpSendsList.svelte': 1,
	'lib/features/provider-download/ProviderDownloadDialog.svelte': 1,
	'lib/features/reconciliation/ReconciliationProposals.svelte': 2,
	'lib/features/reconciliation/ScoreBadge.svelte': 1,
	'lib/features/reconciliation/rules/RulesList.svelte': 1,
	'lib/features/reminders/ReminderNoEmailBadge.svelte': 1,
	'lib/features/reminders/ReminderTerminalBadge.svelte': 1,
	'routes/(app)/accounts/+page.svelte': 4,
	'routes/(app)/bank-accounts/+page.svelte': 3,
	'routes/(app)/contacts/+page.svelte': 2,
	'routes/(app)/products/+page.svelte': 1,
	'routes/(app)/settings/fiscal-years/+page.svelte': 2,
	'routes/(app)/settings/opening-balances/+page.svelte': 1,
	'routes/(app)/supplier-invoices/import/+page.svelte': 2,
	'routes/(app)/users/+page.svelte': 1,
};

function fichiersSvelte(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dir, e.name);
		if (e.isDirectory()) return fichiersSvelte(chemin);
		return e.name.endsWith('.svelte') && !e.name.includes('.test.') ? [chemin] : [];
	});
}

describe('relevé — sondes sur source synthétique', () => {
	it('relève une pastille ronde, une carrée, et une classe en expression', () => {
		expect(
			compterPastilles(
				'<span class="rounded-full px-2 py-0.5">a</span>' +
					'<span class="rounded border px-1.5 py-0.5 {x}">b</span>' +
					'<span class={`rounded-md px-2 py-0.5 ${x}`}>c</span>',
			),
		).toBe(3);
	});

	it('ne relève ni un bouton, ni un span sans la forme, ni un commentaire', () => {
		expect(
			compterPastilles(
				'<button class="rounded px-2 py-0.5">a</button>' +
					'<span class="rounded px-2">b</span>' +
					'<!-- <span class="rounded px-2 py-0.5">c</span> -->',
			),
		).toBe(0);
	});
});

describe('inventaire clos des pastilles faites à la main', () => {
	it('égale la table : elle ne fait que raccourcir', () => {
		const releve: Record<string, number> = {};
		for (const f of fichiersSvelte(RACINE)) {
			const chemin = relative(RACINE, f).split(sep).join('/');
			if (chemin === 'lib/components/ui/status-badge/status-badge.svelte') continue;
			const n = compterPastilles(readFileSync(f, 'utf8'));
			if (n > 0) releve[chemin] = n;
		}
		expect(
			releve,
			'Pastilles faites à la main : employer StatusBadge, ou mettre RESTE à jour (la table ne fait que raccourcir ; une entrée en plus se justifie en revue)'
		).toEqual(RESTE);
	});
});
