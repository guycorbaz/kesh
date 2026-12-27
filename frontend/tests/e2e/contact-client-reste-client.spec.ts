import { expect, test, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createAndValidateInvoiceViaApi,
	createInvoiceWithLinesViaApi,
} from './helpers/api-fixtures';

/**
 * Tests E2E — un client qui a des factures émises le reste (Story 72-6a, #2083).
 *
 * Deux parcours : la case « Client » grisée d'un contact à factures émises (avec sa
 * phrase), et l'écran périmé — la fiche s'ouvre avant qu'une facture ne soit validée,
 * la décoche est refusée par le serveur (409), la case se recoche et la phrase dit
 * le nombre. Contacts et montants inventés. Captures : `KESH_CAPTURES_DIR`.
 *
 * ⚠️ Nommé `*.spec.ts` : `playwright.config.ts` ignore le reste.
 */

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

async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	// La case est sous les champs du formulaire : on la ramène à l'écran.
	await page.getByTestId('contact-form-is-client').scrollIntoViewIfNeeded();
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/72-6a-${nom}.png` });
}

async function ouvrirEdition(page: Page, nom: string): Promise<void> {
	await page.goto(`/contacts?search=${encodeURIComponent(nom)}`);
	const ligne = page.locator('tr', { hasText: nom }).first();
	await ligne.getByRole('button', { name: /Modifier/ }).click();
	await expect(page.getByTestId('contact-form-is-client')).toBeVisible();
}

test.describe('Un client qui a des factures émises le reste', () => {
	test('la case Client est grisée et la phrase dit le nombre', async ({ page }) => {
		await login(page);
		const nom = `Reste Client ${Date.now()}`;
		const id = await createContactWithAddressViaApi(page, nom);

		// Sans facture : case active, aucune phrase.
		await ouvrirEdition(page, nom);
		await expect(page.getByTestId('contact-form-is-client')).toBeEnabled();
		await expect(page.getByTestId('contact-form-is-client-locked-hint')).toHaveCount(0);
		await capture(page, 'case-active');
		await page.getByTestId('contact-form-cancel').click();

		// Une facture émise : singulier.
		await createAndValidateInvoiceViaApi(page, id);
		await ouvrirEdition(page, nom);
		await expect(page.getByTestId('contact-form-is-client')).toBeDisabled();
		await expect(page.getByTestId('contact-form-is-client')).toBeChecked();
		await expect(page.getByTestId('contact-form-is-client-locked-hint')).toHaveText(
			'Ce contact a 1 facture émise : il reste client.'
		);
		await capture(page, 'case-grisee-singulier');
		await page.getByTestId('contact-form-cancel').click();

		// Deux factures émises : pluriel.
		await createAndValidateInvoiceViaApi(page, id);
		await ouvrirEdition(page, nom);
		await expect(page.getByTestId('contact-form-is-client-locked-hint')).toHaveText(
			'Ce contact a 2 factures émises : il reste client.'
		);
		await capture(page, 'case-grisee-pluriel');

		// Enregistrer un champ sans rapport garde le rôle.
		await page.fill('#form-phone', '021 555 00 00');
		await page.getByTestId('contact-form-submit').click();
		await expect(page.getByTestId('contact-form-is-client')).toHaveCount(0);
		const ctx = await authedApiContext(page);
		try {
			const r = await ctx.get(`/api/v1/contacts/${id}`);
			const c = await r.json();
			expect(c.isClient).toBe(true);
			expect(c.clientInvoiceCount).toBe(2);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('écran périmé : le serveur refuse la décoche, la case se recoche', async ({ page }) => {
		await login(page);
		const nom = `Reste Client Perime ${Date.now()}`;
		const id = await createContactWithAddressViaApi(page, nom);

		// La fiche s'ouvre quand le contact n'a encore aucune facture…
		await ouvrirEdition(page, nom);
		await expect(page.getByTestId('contact-form-is-client')).toBeEnabled();
		// …puis deux factures sont validées pendant qu'elle reste ouverte.
		await createAndValidateInvoiceViaApi(page, id);
		await createAndValidateInvoiceViaApi(page, id);

		await page.getByTestId('contact-form-is-client').uncheck();
		await page.fill('#form-phone', '021 555 11 11');
		await page.getByTestId('contact-form-submit').click();

		await expect(page.getByTestId('contact-form-is-client-locked-hint')).toHaveText(
			'Ce contact a 2 factures émises : il reste client.'
		);
		await expect(page.getByTestId('contact-form-is-client')).toBeChecked();
		await expect(page.getByTestId('contact-form-is-client')).toBeDisabled();
		await expect(page.locator('#form-phone')).toHaveValue('021 555 11 11');
		await capture(page, 'ecran-perime');
	});

	test('un contact non client qui n\'a qu\'un brouillon reste modifiable : case active, aucune phrase', async ({ page }) => {
		await login(page);
		const nom = `Non Client ${Date.now()}`;
		const ctx = await authedApiContext(page);
		let id: number;
		try {
			const r = await ctx.post('/api/v1/contacts', {
				data: { contactType: 'Entreprise', name: nom, isClient: false, isSupplier: true },
			});
			expect(r.ok()).toBeTruthy();
			id = (await r.json()).id as number;
		} finally {
			await disposeContextSafe(ctx);
		}
		// Story 72-6b : valider poserait le rôle ; un brouillon, lui, ne change rien. Le non-client qui a des
		// factures émises (données d'avant la 72-6) n'est plus fabricable par l'API : il est couvert par le test
		// d'intégration `la_garde_ne_porte_que_sur_la_decoche` (kesh-db) et par `contacts-page.test.ts` (case active).
		await createInvoiceWithLinesViaApi(page, id, 1, 'draft');
		await ouvrirEdition(page, nom);
		await expect(page.getByTestId('contact-form-is-client')).toBeEnabled();
		await expect(page.getByTestId('contact-form-is-client')).not.toBeChecked();
		await expect(page.getByTestId('contact-form-is-client-locked-hint')).toHaveCount(0);
		await capture(page, 'non-client-brouillon-seul');
	});
});
