/**
 * Tests E2E — Envoi d'une facture par e-mail (Story 20-4, Epic 20 #224).
 *
 * ⚠️ PRÉ-REQUIS : backend démarré en KESH_TEST_MODE **avec vars SMTP
 * factices** (KESH_SMTP_HOST/USER/PASSWORD/FROM) → le boot substitue un
 * MockMailer capturant (aucun e-mail réel ne part) et expose
 * `GET /api/v1/_test/sent-emails`. Recette complète : docs/testing.md.
 * Sans SMTP factice, le premier test échoue avec un diagnostic explicite.
 *
 * Couvre (décision #17 epic / AC#6 story 20-4) : round-trip complet
 * (modale pré-remplie langue+civilité, destinataire VERROUILLÉ — jamais
 * d'input, envoi, « Envoyée le », e-mail capturé avec PDF joint), renvoi,
 * contact sans e-mail, gate rôle Consultation (bouton absent). Story 118-7 : réponse
 * perdue pendant l'envoi (avis d'issue inconnue), fenêtre retenue pendant l'envoi.
 */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
	fetchSentEmails,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createAndValidateInvoiceViaApi,
} from './helpers/api-fixtures';
import { intercepterUneFois } from './helpers/une-fois';

test.beforeAll(async () => {
	// Mutations scopées à des rows créées par chaque test → beforeAll
	// (règle docs/testing.md ; purge aussi le buffer de capture côté backend).
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

test.describe('Envoi de facture par e-mail — round-trip (Story 20-4)', () => {
	test('round-trip complet : modale pré-remplie, destinataire verrouillé, envoi capturé avec PDF', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const email = `pia-${Date.now()}@example.ch`;
		const contactId = await createContactWithAddressViaApi(page, uniq('Muster'), email, 'Madame');
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		const before = (await fetchSentEmails(page)).length;

		await page.goto(`/invoices/${invoiceId}`);
		const sendButton = page.getByTestId('send-email-button');
		await expect(sendButton).toBeVisible();
		await expect(sendButton).toBeEnabled();
		await sendButton.click();

		// Modale pré-remplie : destinataire affiché en texte, JAMAIS un input.
		await expect(page.getByTestId('send-email-to')).toHaveText(email);
		const inputsWithEmail = page.locator(`input[value="${email}"]`);
		await expect(inputsWithEmail).toHaveCount(0);
		const subject = page.locator('input[id$="-subject"]');
		await expect(subject).not.toHaveValue('');
		// Salutation genrée (contact Madame + nom) rendue dans le corps.
		const body = page.locator('textarea[id$="-body"]');
		await expect(body).toHaveValue(/Chère Madame/);

		await page.getByTestId('send-email-confirm').click();

		// Fiche mise à jour : « Envoyée le … » + destinataire.
		await expect(page.getByTestId('invoice-emailed-at')).toBeVisible({ timeout: 10000 });
		await expect(page.getByTestId('invoice-emailed-to')).toHaveText(email);

		// E-mail réellement capturé côté backend, PDF joint non vide.
		const emails = await fetchSentEmails(page);
		expect(emails.length).toBe(before + 1);
		const sent = emails[emails.length - 1];
		expect(sent.to).toBe(email);
		expect(sent.subject).not.toBe('');
		expect(sent.attachmentFilename).toMatch(/^facture-.*\.pdf$/);
		expect(sent.attachmentContentType).toBe('application/pdf');
		expect(sent.attachmentSize as number).toBeGreaterThan(1000);
	});

	test('renvoi : le bouton devient « Renvoyer », 2e envoi capturé', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const email = `re-${Date.now()}@example.ch`;
		const contactId = await createContactWithAddressViaApi(page, uniq('Renvoi'), email, 'Neutre');
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		await page.goto(`/invoices/${invoiceId}`);
		await page.getByTestId('send-email-button').click();
		await page.getByTestId('send-email-confirm').click();
		await expect(page.getByTestId('invoice-emailed-at')).toBeVisible({ timeout: 10000 });

		const sendButton = page.getByTestId('send-email-button');
		await expect(sendButton).toHaveText(/Renvoyer par e-mail/);
		const before = (await fetchSentEmails(page)).length;
		await sendButton.click();
		await page.getByTestId('send-email-confirm').click();
		await expect
			.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 })
			.toBe(before + 1);
	});

	test("contact sans e-mail : message dédié, bouton d'envoi désactivé", async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('SansEmail'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		await page.goto(`/invoices/${invoiceId}`);
		await page.getByTestId('send-email-button').click();
		await expect(page.getByTestId('send-email-to-missing')).toBeVisible();
		await expect(page.getByTestId('send-email-confirm')).toBeDisabled();
	});

	test('gate rôle : un utilisateur Consultation ne voit pas le bouton', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(
			page,
			uniq('Consult'),
			`c-${Date.now()}@example.ch`,
		);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		// Créer le user Consultation via API (admin connecté).
		const username = `consult-${Date.now()}`;
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post('/api/v1/users', {
				data: { username, password: 'MotDePasse12345', role: 'Consultation' },
			});
			expect(res.ok(), `create user failed: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);

		await login(page, username, 'MotDePasse12345');
		await page.goto(`/invoices/${invoiceId}`);
		// Anti-vacuous (review P1 AA) : confirmer que la fiche a réellement
		// chargé (URL + métadonnée visible) AVANT d'asserter l'absence du
		// bouton — sinon une redirection/erreur ferait passer le test à tort.
		await expect(page).toHaveURL(new RegExp(`/invoices/${invoiceId}$`));
		await expect(page.getByTestId('send-email-button')).toHaveCount(0);
	});

	/**
	 * Story 118-7 (#2271) — la réponse d'un envoi se perd. La coupure est réelle : `route.fetch()`
	 * envoie la requête au serveur, puis `route.abort()` jette sa réponse. L'e-mail est parti et la
	 * facture est marquée ; la relecture le montre, et l'avis cède au message de réussite.
	 */
	test('réponse perdue après un envoi réussi : un seul e-mail, la relecture annonce l’envoi', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const to = `perdue-${Date.now()}@example.ch`;
		const contactId = await createContactWithAddressViaApi(page, uniq('Reponse Perdue SA'), to);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		await page.route(`**/invoices/${invoiceId}/send-email`, async (route) => {
			const response = await route.fetch();
			expect(response.status(), 'le serveur a bien envoyé et enregistré').toBe(200);
			await route.abort('connectionreset');
		});

		await page.goto(`/invoices/${invoiceId}`);
		await page.getByTestId('send-email-button').click();
		// La relecture est retenue le temps de voir l'avis, puis rendue.
		let rendre!: () => void;
		const retenue = new Promise<void>((r) => (rendre = r));
		await intercepterUneFois(
			page,
			`**/api/v1/invoices/${invoiceId}`,
			async (route) => {
				await retenue;
				await route.continue();
			},
		);
		await page.getByTestId('send-email-confirm').click();

		const notice = page.getByTestId('send-email-outcome-unknown');
		await expect(notice).toBeVisible();
		await expect(page.getByTestId('send-email-confirm')).toHaveCount(0);
		await expect(page.getByTestId('invoice-emailed-at')).toHaveCount(0);

		rendre();
		await expect(notice).toHaveCount(0);
		await expect(page.locator('[data-sonner-toast][data-type="success"]')).toBeVisible();
		await expect(page.getByTestId('invoice-emailed-at')).toBeVisible();
		expect((await fetchSentEmails(page)).filter((e) => e.to === to)).toHaveLength(1);
	});

	test('504 avant le serveur : aucun e-mail, l’avis reste ; un nouvel envoi réussit et l’efface', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const to = `passerelle-${Date.now()}@example.ch`;
		const contactId = await createContactWithAddressViaApi(page, uniq('Passerelle SA'), to);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		const recus = async () => (await fetchSentEmails(page)).filter((e) => e.to === to).length;

		// Une seule fois : le second envoi va au serveur.
		await intercepterUneFois(
			page,
			`**/invoices/${invoiceId}/send-email`,
			(route) => route.fulfill({ status: 504, contentType: 'text/html', body: '<h1>504</h1>' }),
		);

		await page.goto(`/invoices/${invoiceId}`);
		await page.getByTestId('send-email-button').click();
		await page.getByTestId('send-email-confirm').click();

		const notice = page.getByTestId('send-email-outcome-unknown');
		await expect(notice).toBeVisible();
		const reread = page.getByTestId('send-email-outcome-unknown-reread');
		await expect(reread).toBeEnabled();
		await reread.click();
		await expect(reread).toBeEnabled();
		await expect(notice).toBeVisible();
		expect(await recus()).toBe(0);

		await page.getByTestId('send-email-button').click();
		await page.getByTestId('send-email-confirm').click();
		await expect.poll(recus, { timeout: 10000 }).toBe(1);
		await expect(notice).toHaveCount(0);
		await expect(page.getByTestId('invoice-emailed-at')).toBeVisible();
	});

	/** L'envoi est retenu, puis refusé (réponse simulée) : le refus se lit dans la fenêtre restée ouverte. */
	test('clic hors de la fenêtre et Échap pendant l’envoi : elle reste ouverte, le refus se lit', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(
			page,
			uniq('Fenetre SA'),
			'fenetre@example.ch',
		);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		let refuser!: () => void;
		const retenue = new Promise<void>((r) => (refuser = r));
		await page.route(`**/invoices/${invoiceId}/send-email`, async (route) => {
			await retenue;
			await route.fulfill({
				status: 500,
				contentType: 'application/json',
				body: JSON.stringify({
					error: { code: 'SMTP_SEND_FAILED', message: 'Refus simulé du serveur d’envoi' },
				}),
			});
		});

		await page.goto(`/invoices/${invoiceId}`);
		await page.getByTestId('send-email-button').click();
		const confirm = page.getByTestId('send-email-confirm');
		await confirm.click();
		await expect(confirm).toBeDisabled();

		// Un clic sur le voile, puis Échap. La bibliothèque traite le clic après 10 ms : laisser à une
		// fermeture le temps de se produire, avant de rendre la réponse.
		await page.mouse.click(5, 5);
		await page.keyboard.press('Escape');
		await page.waitForTimeout(500);
		await expect(confirm).toBeVisible();

		refuser();
		await expect(page.getByTestId('send-email-error')).toContainText('Refus simulé');
		// La fenêtre tient dans l'écran (1280 × 720), message compris.
		const dialogue = page.getByRole('dialog');
		for (const element of [
			dialogue.locator('[data-slot="dialog-title"]'),
			dialogue.locator('[data-slot="dialog-close"]'),
			page.getByTestId('send-email-error'),
			dialogue.locator('[data-slot="dialog-footer"] button').first(),
			confirm,
		])
			await expect(element).toBeInViewport({ ratio: 1 });

		// Après le refus, le clic au dehors ferme de nouveau, et le bouton rouvre sans le message.
		await expect(confirm).toBeEnabled();
		await page.mouse.click(5, 5);
		await expect(confirm).toHaveCount(0);
		await page.getByTestId('send-email-button').click();
		await expect(confirm).toBeEnabled();
		await expect(page.getByTestId('send-email-error')).toHaveCount(0);
	});
});
