/**
 * Story 75-2 (#1354) — la création d'une facture client dont la réponse est coupée APRÈS
 * l'écriture : l'écran se fige, dit que la facture a peut-être été créée, mène à la liste
 * des factures du client et ne renvoie rien avant la vérification.
 *
 * La coupure est réelle (patron `supplier-invoice-unknown-outcome.spec.ts`) : seule la
 * requête `POST /api/v1/invoices` est interceptée ; `route.fetch()` l'envoie au serveur,
 * puis `route.abort()` jette sa réponse — un `abort()` seul n'enverrait rien, et rien ne
 * serait écrit. Le `GET` des réglages qui la précède passe.
 *
 * Décor synthétique : le seed `with-company`, un client créé par l'API. Les captures
 * (thème clair) s'écrivent dans `KESH_E2E_CAPTURES_DIR`, sinon dans la sortie du test.
 */
import path from 'node:path';
import { expect, test, type Page, type Request, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
} from './helpers/api-fixtures';
import { aucunToast } from './helpers/toasts';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	await page.screenshot({
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
		fullPage: true,
	});
}

/** Les factures du client, lues par l'API. */
async function invoicesOf(page: Page, contactId: number): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get(`/api/v1/invoices?contactId=${contactId}`);
		expect(res.ok(), `liste : ${res.status()}`).toBeTruthy();
		return ((await res.json()) as { total: number }).total;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Ouvre le formulaire de création : client choisi, une ligne libre décrite. */
async function fillInvoice(page: Page, contactName: string): Promise<void> {
	await page.goto('/invoices/new');
	await expect(page.getByTestId('create-invoice-button')).toBeVisible();
	// Le champ porte le libellé « Contact » depuis la 71-4 (#1232) : on le vise par son
	// identifiant, comme `invoices.spec.ts` (interaction relevée au gate de la release).
	const contact = page.locator('#invoice-contact');
	await contact.click();
	await contact.fill(contactName);
	await page.getByRole('option', { name: new RegExp(contactName) }).first().click();
	const premiere = page.locator('tbody tr').first();
	await premiere.locator('input[type="text"]').first().fill('Conseil');
	const nombres = premiere.locator('input[inputmode="decimal"]');
	await nombres.nth(0).fill('2');
	await nombres.nth(1).fill('100.00');
	await page.locator('#invoice-payment-terms').fill('30 jours net');
}

test('création coupée après l’écriture : avis, lien vers la liste du client, reprise sans requête', async ({
	page,
	context,
}, testInfo) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contactName = `Client réponse perdue ${Date.now()}`;
	const contactId = await createContactWithAddressViaApi(page, contactName);
	await fillInvoice(page, contactName);
	await capture(page, testInfo, '1-formulaire-rempli');

	// Le serveur écrit, la réponse est jetée. Seul le POST de création est visé.
	const posts: Request[] = [];
	await page.route('**/api/v1/invoices', async (route) => {
		if (route.request().method() !== 'POST') return route.fallback();
		posts.push(route.request());
		const response = await route.fetch();
		expect(response.status(), 'le serveur a bien écrit').toBe(201);
		await route.abort('connectionreset');
	});

	await page.getByTestId('create-invoice-button').click();

	// Figé : avis, lien, bouton de reprise ; « Créer la facture » absent ; ni bandeau ni toast.
	const avis = page.getByTestId('invoice-unknown-outcome');
	await expect(avis).toBeVisible();
	await expect(page.getByTestId('invoice-unknown-outcome-text')).toHaveText(
		'La création a peut-être abouti. Vérifiez dans la liste si la facture existe avant de la saisir de nouveau.',
	);
	await expect(page.getByTestId('create-invoice-button')).toHaveCount(0);
	await expect(page.getByTestId('invoice-form-error')).toHaveCount(0);
	await aucunToast(page);
	await expect(page.locator('#invoice-payment-terms')).toBeDisabled();
	await expect(page.getByTestId('invoice-form-cancel')).toBeEnabled();
	await capture(page, testInfo, '2-issue-inconnue');

	// Entrée (le focus est sur le corps de la page, aucun champ n'est actif) : rien ne part.
	await page.keyboard.press('Enter');
	await page.waitForTimeout(300);
	expect(posts).toHaveLength(1);

	// Le lien s'ouvre dans un nouvel onglet : la liste du client, une seule facture.
	const link = page.getByTestId('invoice-unknown-outcome-link');
	await expect(link).toHaveAttribute(
		'href',
		`/invoices?contactId=${contactId}&sortBy=CreatedAt&sortDirection=Desc`,
	);
	await expect(link).toHaveAttribute('target', '_blank');
	const nouvelOnglet = context.waitForEvent('page');
	await link.click();
	const liste = await nouvelOnglet;
	await liste.waitForLoadState();
	await expect(liste.locator('[data-testid="invoice-row-date"]')).toHaveCount(1);
	await capture(liste, testInfo, '3-liste-du-client');
	await liste.close();
	expect(await invoicesOf(page, contactId)).toBe(1);

	// La reprise rend la saisie intacte, sans requête.
	await page.getByTestId('invoice-resume-entry').click();
	expect(posts).toHaveLength(1);
	await expect(avis).toHaveCount(0);
	await expect(page.locator('#invoice-payment-terms')).toBeEnabled();
	await expect(page.locator('#invoice-payment-terms')).toHaveValue('30 jours net');
	await expect(page.locator('tbody tr').first().locator('input[type="text"]').first()).toHaveValue(
		'Conseil',
	);
	await expect(page.getByTestId('create-invoice-button')).toBeEnabled();
	await capture(page, testInfo, '4-apres-reprise');

	// « Annuler » quitte le formulaire ; la liste du client compte toujours une facture.
	await page.getByTestId('invoice-form-cancel').click();
	await expect(page).toHaveURL(/\/invoices$/);
	expect(await invoicesOf(page, contactId)).toBe(1);
});

test('refus ordinaire (422) : message affiché, formulaire modifiable, aucun avis', async ({
	page,
}, testInfo) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contactName = `Client refus ${Date.now()}`;
	await createContactWithAddressViaApi(page, contactName);
	await fillInvoice(page, contactName);

	await page.route('**/api/v1/invoices', (route) => {
		if (route.request().method() !== 'POST') return route.fallback();
		return route.fulfill({
			status: 422,
			contentType: 'application/json',
			body: JSON.stringify({ error: { code: 'VALIDATION_ERROR', message: 'Refus de test du serveur' } }),
		});
	});
	await page.getByTestId('create-invoice-button').click();

	await expect(page.getByTestId('invoice-form-error')).toContainText('Refus de test du serveur');
	await expect(page.getByTestId('invoice-unknown-outcome')).toHaveCount(0);
	await expect(page.locator('#invoice-payment-terms')).toBeEnabled();
	await expect(page.getByTestId('create-invoice-button')).toBeEnabled();
	await capture(page, testInfo, '5-refus-ordinaire');
});
