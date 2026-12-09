// @vitest-environment node
/**
 * Inventaire clos du gabarit de page — Story 98-3 (#1973), règle D1 de l'Epic 98.
 *
 * `PageHeader`, `Pagination` et `EmptyState` sont le titre, la navigation par pages et la liste
 * vide communs. Cette garde lit le BALISAGE de chaque `.svelte` de `src/` (par `svelte/compiler` :
 * un `<h1>` ou un « Précédent » en commentaire ou dans le script ne compte pas) et exige que
 * (a) les `<h1>` faits à la main, par fichier, ÉGALENT `H1_A_LA_MAIN` ; (b) les fichiers qui écrivent
 * « Précédent / Suivant » ou les clés `common-previous` / `common-next` ÉGALENT `PAGINATION_A_LA_MAIN` ;
 * (c) les trois pilotes emploient les composants.
 *
 * **Les tables ne font que raccourcir.** Une entrée en plus se justifie en revue ; avant, se
 * demander si le composant ne convient pas.
 *
 * Exemptés : les composants eux-mêmes (`page-header.svelte` porte LE `<h1>`, `pagination.svelte`
 * les deux clés) et `/design-system`, dont la page de référence montre plusieurs `PageHeader`, donc
 * plusieurs `<h1>` (aucune option de niveau au composant).
 *
 * Ce qu'elle ne détecte pas : un titre sans `<h1>` ni `PageHeader` (un `<h2>` en guise de titre), une
 * pagination sans le mot « Précédent », une liste vide faite à la main (sa forme est partagée avec
 * des textes qui n'en sont pas : un détecteur ferait plus de faux positifs que de bien).
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { compterComposant, compterH1, ecritUnePagination } from './gabarit.test-helper';

const RACINE = 'src';

const EXEMPTES = [
	'lib/components/ui/page-header/page-header.svelte',
	'lib/components/ui/pagination/pagination.svelte',
	'routes/design-system/+page.svelte',
];

/** Les `<h1>` encore faits à la main, par fichier : les écrans non pilotes, à leur déploiement. */
const H1_A_LA_MAIN: Record<string, number> = {
	'lib/features/admin-backup/AdminBackupPanel.svelte': 1,
	'lib/features/admin-restore/AdminRestorePanel.svelte': 1,
	'lib/features/auth-recovery/ForgotPasswordForm.svelte': 1,
	'lib/features/auth-recovery/ResetPasswordForm.svelte': 1,
	'lib/features/exchange-rates/ExchangeRatesScreen.svelte': 1,
	'lib/features/mcp-prompts/McpPromptDetail.svelte': 1,
	'lib/features/mcp-prompts/McpPromptsList.svelte': 1,
	'lib/features/mcp-sends/McpSendDetail.svelte': 1,
	'lib/features/mcp-sends/McpSendsList.svelte': 1,
	'lib/features/mcp-server/McpServerPanel.svelte': 1,
	'lib/features/open-items/OpenItemsScreen.svelte': 1,
	'lib/features/provider/ProviderReviewPage.svelte': 1,
	'lib/features/setup/SetupForm.svelte': 1,
	'routes/(app)/+page.svelte': 1,
	'routes/(app)/accounts/+page.svelte': 1,
	'routes/(app)/accounts/groups/+page.svelte': 1,
	'routes/(app)/audit-log/+page.svelte': 1,
	'routes/(app)/bank-accounts/+page.svelte': 1,
	'routes/(app)/bank-import/+page.svelte': 1,
	'routes/(app)/bank-import/[id]/+page.svelte': 1,
	'routes/(app)/bank-import/manual/+page.svelte': 1,
	'routes/(app)/bank-import/profiles/+page.svelte': 1,
	'routes/(app)/bank-import/profiles/[id]/+page.svelte': 1,
	'routes/(app)/bank-import/profiles/new/+page.svelte': 1,
	'routes/(app)/contacts/+page.svelte': 1,
	'routes/(app)/credit-notes/+page.svelte': 1,
	'routes/(app)/credit-notes/[id]/+page.svelte': 1,
	'routes/(app)/export/+page.svelte': 1,
	'routes/(app)/invoices/[id]/+page.svelte': 1,
	'routes/(app)/invoices/[id]/edit/+page.svelte': 1,
	'routes/(app)/invoices/due-dates/+page.svelte': 1,
	'routes/(app)/invoices/new/+page.svelte': 1,
	'routes/(app)/invoices/reminders/+page.svelte': 1,
	'routes/(app)/journal-entries/+page.svelte': 1,
	'routes/(app)/journal-entries/[id]/+page.svelte': 2,
	'routes/(app)/journal-entries/conversion/+page.svelte': 1,
	'routes/(app)/payment-batches/+page.svelte': 1,
	'routes/(app)/payment-batches/[id]/+page.svelte': 1,
	'routes/(app)/products/+page.svelte': 1,
	'routes/(app)/reconciliation/+page.svelte': 1,
	'routes/(app)/reconciliation/rules/+page.svelte': 1,
	'routes/(app)/reports/+page.svelte': 1,
	'routes/(app)/settings/+page.svelte': 1,
	'routes/(app)/settings/api-keys/+page.svelte': 1,
	'routes/(app)/settings/dunning/+page.svelte': 1,
	'routes/(app)/settings/email-templates/+page.svelte': 1,
	'routes/(app)/settings/fiscal-years/+page.svelte': 1,
	'routes/(app)/settings/invoicing/+page.svelte': 1,
	'routes/(app)/settings/opening-balances/+page.svelte': 1,
	'routes/(app)/settings/vat-rates/+page.svelte': 1,
	'routes/(app)/supplier-invoices/[id]/+page.svelte': 1,
	'routes/(app)/supplier-invoices/[id]/edit/+page.svelte': 1,
	'routes/(app)/supplier-invoices/import/+page.svelte': 1,
	'routes/(app)/supplier-invoices/new/+page.svelte': 1,
	'routes/(app)/users/+page.svelte': 1,
	'routes/+error.svelte': 1,
	'routes/login/+page.svelte': 1,};

/** Les écrans qui écrivent encore leur pagination : #1525 et leurs epics. */
const PAGINATION_A_LA_MAIN: string[] = [
	'lib/features/open-items/OpenItemsTable.svelte', // 94-3 / #1525
	'routes/(app)/audit-log/+page.svelte', // #1525
	'routes/(app)/contacts/+page.svelte', // 94-3b
	'routes/(app)/invoices/due-dates/+page.svelte', // 94-3
	'routes/(app)/journal-entries/+page.svelte', // TVA
	'routes/(app)/products/+page.svelte', // #1525
	'routes/(app)/users/+page.svelte', // 94-3b
];

const PILOTES = {
	'routes/(app)/invoices/+page.svelte': ['PageHeader', 'Pagination', 'EmptyState'],
	'routes/(app)/supplier-invoices/+page.svelte': ['PageHeader', 'Pagination', 'EmptyState'],
	'routes/(app)/settings/projects/+page.svelte': ['PageHeader', 'EmptyState'],
} as const;

function fichiersSvelte(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dir, e.name);
		if (e.isDirectory()) return fichiersSvelte(chemin);
		return e.name.endsWith('.svelte') && !e.name.includes('.test.') ? [chemin] : [];
	});
}

const sources = (): Map<string, string> =>
	new Map(
		fichiersSvelte(RACINE).map((f) => [
			relative(RACINE, f).split(sep).join('/'),
			readFileSync(f, 'utf8'),
		]),
	);

describe('relevé — sondes sur source synthétique', () => {
	it('compte un <h1> de plus, ignore celui d’un commentaire et d’un script', () => {
		expect(compterH1('<h1>a</h1>')).toBe(1);
		expect(compterH1('<h1>a</h1><section><h1>b</h1></section>')).toBe(2);
		expect(compterH1('<!-- <h1>a</h1> --><p>x</p>')).toBe(0);
		expect(compterH1('<script>const s = "<h1>a</h1>";</script><p>x</p>')).toBe(0);
	});

	it('relève « Précédent », « Suivant » et les deux clés ; ignore commentaire et script', () => {
		expect(ecritUnePagination('<button>Précédent</button>')).toBe(true);
		expect(ecritUnePagination("<b>{i18nMsg('common-next', 'x')}</b>")).toBe(true);
		expect(ecritUnePagination("<b>{i18nMsg('common-previous', 'x')}</b>")).toBe(true);
		expect(ecritUnePagination('<!-- Précédent --><p>x</p>')).toBe(false);
		expect(ecritUnePagination("<script>const a = 'Suivant';</script><p>x</p>")).toBe(false);
		expect(ecritUnePagination("<b>{i18nMsg('common-save', 'Enregistrer')}</b>")).toBe(false);
	});

	it('compte les emplois d’un composant, retiré ou non', () => {
		expect(compterComposant('<PageHeader title="x" />', 'PageHeader')).toBe(1);
		expect(compterComposant('<p>x</p>', 'PageHeader')).toBe(0);
		expect(compterComposant('<!-- <PageHeader title="x" /> -->', 'PageHeader')).toBe(0);
	});
});

describe('inventaire clos du gabarit de page', () => {
	it('(a) les <h1> faits à la main égalent la table : elle ne fait que raccourcir', () => {
		const releve: Record<string, number> = {};
		for (const [chemin, source] of sources()) {
			if (EXEMPTES.includes(chemin)) continue;
			const n = compterH1(source);
			if (n > 0) releve[chemin] = n;
		}
		expect(
			releve,
			'<h1> fait à la main : employer PageHeader, ou mettre H1_A_LA_MAIN à jour (la table ne fait que raccourcir ; une entrée en plus se justifie en revue)',
		).toEqual(H1_A_LA_MAIN);
	});

	it('(b) les paginations écrites à la main égalent la table : elle ne fait que raccourcir', () => {
		const releve = [...sources()]
			.filter(([chemin, source]) => !EXEMPTES.includes(chemin) && ecritUnePagination(source))
			.map(([chemin]) => chemin)
			.sort();
		expect(
			releve,
			'Pagination écrite à la main : employer Pagination, ou mettre PAGINATION_A_LA_MAIN à jour (la table ne fait que raccourcir)',
		).toEqual([...PAGINATION_A_LA_MAIN].sort());
	});

	it('(c) les trois pilotes n’ont aucun <h1> à la main et emploient les composants une fois', () => {
		const tous = sources();
		for (const [chemin, composants] of Object.entries(PILOTES)) {
			const source = tous.get(chemin) as string;
			expect(compterH1(source), `${chemin} : <h1> à la main`).toBe(0);
			expect(ecritUnePagination(source), `${chemin} : pagination à la main`).toBe(false);
			for (const c of ['PageHeader', 'Pagination', 'EmptyState']) {
				const attendu = (composants as readonly string[]).includes(c) ? 1 : 0;
				expect(compterComposant(source, c), `${chemin} : ${c}`).toBe(attendu);
			}
		}
	});

	it('les composants exemptés existent, et page-header porte LE <h1>', () => {
		const tous = sources();
		for (const e of EXEMPTES) expect(tous.has(e), e).toBe(true);
		expect(compterH1(tous.get(EXEMPTES[0]) as string)).toBe(1);
		expect(ecritUnePagination(tous.get(EXEMPTES[1]) as string)).toBe(true);
	});
});
