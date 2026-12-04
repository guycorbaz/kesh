/**
 * Story 74-3 (#1827, point 3) — au bilan par groupes, le montant d'un groupe des
 * capitaux propres se lit « (comptes seuls) » : le résultat reporté calculé et le
 * résultat de l'exercice s'ajoutent après lui jusqu'au total des capitaux propres.
 *
 * ⚠️ Ce que seul un E2E vérifie : que `subtotalPosition` traverse la frontière
 * HTTP et que l'écran, sur la réponse réelle, qualifie la seule section des
 * capitaux propres.
 *
 * Plan : le preset `with-company` (comptes plats, sans fonds propres), plus un
 * groupe `28 Fonds propres du test` > `2850 Réserves du test` (rôle `EquityOther`),
 * crédité de 700.00 contre `1000`.
 *
 * Captures : `KESH_CAPTURES_DIR` (thème clair), une par état touché.
 */

import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { creerCompte, login } from './helpers/reports-groupes';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const CAPTURES = process.env.KESH_CAPTURES_DIR ?? 'test-results';

async function capture(page: Page, nom: string): Promise<void> {
	await page.screenshot({ path: `${CAPTURES}/74-3-${nom}.png`, fullPage: true });
}

/** Le groupe 28 et son compte de fonds propres, crédité contre 1000. */
async function preparerFondsPropres(page: Page): Promise<void> {
	const api = await authedApiContext(page);
	try {
		const g28 = await creerCompte(api, {
			number: '28',
			name: 'Fonds propres du test',
			postable: false,
			accountType: 'Liability',
		});
		const reserves = await creerCompte(api, {
			number: '2850',
			name: 'Réserves du test',
			parentId: g28,
			accountType: 'Liability',
			role: 'EquityOther',
		});
		const acc = await api.get('/api/v1/accounts?includeArchived=false');
		const caisse = ((await acc.json()) as Array<{ id: number; number: string }>).find(
			(a) => a.number === '1000',
		);
		expect(caisse, 'compte 1000 du preset').toBeTruthy();
		const entry = await api.post('/api/v1/journal-entries', {
			data: {
				entryDate: todayInZurich(),
				journal: 'OD',
				description: 'Apport du test des capitaux propres',
				lines: [
					{ accountId: caisse!.id, debit: '700.00', credit: '0.00' },
					{ accountId: reserves, debit: '0.00', credit: '700.00' },
				],
			},
		});
		expect(entry.ok(), `écriture : ${entry.status()} ${await entry.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(api);
	}
}

/** Le texte de la cellule du libellé d'une ligne groupée. */
function libelle(page: Page, testId: string) {
	return page.getByTestId(testId).locator('td').nth(1);
}

test('bilan par groupes : le montant du groupe des capitaux propres se lit « (comptes seuls) » (Story 74-3)', async ({
	page,
}) => {
	await login(page);
	await preparerFondsPropres(page);

	// 1. Sous-totaux sur le titre (défaut) : le titre de 28 porte le montant, qualifié.
	const premier = page.waitForRequest((r) => /\/api\/v1\/reports\/balance-sheet\?/.test(r.url()));
	await page.goto('/reports');
	expect(new URL((await premier).url()).searchParams.get('subtotalPosition')).toBe('header');
	await expect(page.getByTestId('grouped-group-28')).toContainText('700.00');
	await expect(libelle(page, 'grouped-group-28')).toHaveText('Fonds propres du test (comptes seuls)');
	await expect(page.getByTestId('grouped-account-2850')).not.toContainText('comptes seuls');
	await expect(page.getByTestId('balance-sheet-equity')).toContainText('Total capitaux propres');
	await capture(page, '1-sur-le-titre');

	// 2. Sous-totaux en pied : « Total … (comptes seuls) », titre ouvert nu.
	const req = page.waitForRequest((r) => /reports\/balance-sheet\?/.test(r.url()));
	await page.getByTestId('grouping-position').selectOption('footer');
	expect(new URL((await req).url()).searchParams.get('subtotalPosition')).toBe('footer');
	await expect(libelle(page, 'grouped-subtotal-28')).toHaveText(
		'Total Fonds propres du test (comptes seuls)',
	);
	await expect(page.getByTestId('grouped-subtotal-28')).toContainText('700.00');
	await expect(libelle(page, 'grouped-group-28')).toHaveText('Fonds propres du test');
	// Aucune autre ligne n'est qualifiée : une seule mention sur la page.
	await expect(page.getByText('(comptes seuls)')).toHaveCount(1);
	await capture(page, '2-en-pied');
});
