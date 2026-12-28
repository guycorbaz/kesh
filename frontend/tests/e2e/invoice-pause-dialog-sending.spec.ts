import { expect, test, type Page, type Route } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createInvoiceWithLinesViaApi,
	ensurePrimaryBankAccountViaApi,
} from './helpers/api-fixtures';

/**
 * Test E2E — Story 120-3 (#2276) : la fenêtre « Suspendre les rappels » ne se ferme pas pendant
 * l'envoi. Le test unitaire prouve Échap et la croix ; le clic au dehors ne se prouve qu'ici, la
 * bibliothèque le lisant par des événements de pointeur que jsdom rend mal.
 *
 * La réponse est retenue puis SIMULÉE en échec par `page.route` : la facture n'est pas suspendue.
 */

const ECHEC = 'Échec simulé de la suspension';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test('Suspendre les rappels : ni clic au dehors ni Échap pendant l’envoi ; l’échec se lit, le motif reste, le bouton rouvre', async ({
	page,
}) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contact = await createContactWithAddressViaApi(page, `Suspension SA ${Date.now()}`);
	const id = await createInvoiceWithLinesViaApi(page, contact, 1, 'validated');

	let repondre: () => void = () => {};
	const retenue = new Promise<void>((resolve) => (repondre = resolve));
	let appels = 0;
	await page.route(new RegExp(`/api/v1/invoices/${id}/dunning-pause$`), async (route: Route) => {
		appels += 1;
		await retenue;
		await route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: JSON.stringify({ error: { code: 'INTERNAL_ERROR', message: ECHEC } }),
		});
	});

	await page.goto(`/invoices/${id}`);
	await page.getByTestId('dunning-pause-button').click();
	const fenetre = page.getByRole('dialog');
	const confirmer = page.getByTestId('dunning-pause-confirm');
	const motif = page.getByTestId('dunning-pause-note');
	await motif.fill('Litige');
	await confirmer.click();
	await expect(confirmer).toBeDisabled();

	// Un contrôle par geste, chacun après le temps d'une animation de fermeture, s'il avait porté.
	await page.mouse.click(5, 5);
	await page.waitForTimeout(400);
	await expect(fenetre, 'le clic au dehors ne ferme pas').toBeVisible();
	await page.keyboard.press('Escape');
	await page.waitForTimeout(400);
	await expect(fenetre, 'Échap ne ferme pas').toBeVisible();
	await expect(fenetre.locator('[data-slot="dialog-close"]')).toHaveCount(0);

	repondre();
	await expect(fenetre).toContainText(ECHEC);
	await expect(motif).toHaveValue('Litige');
	expect(appels).toBe(1);

	// La réponse reçue, le clic au dehors ferme de nouveau, et le bouton rouvre.
	await page.mouse.click(5, 5);
	await expect(fenetre).toHaveCount(0);
	await page.getByTestId('dunning-pause-button').click();
	await expect(motif).toHaveValue('');
});
