/**
 * Tests E2E — l'e-mail d'essai de Paramètres (Story 66-1b, #1771, AC16).
 *
 * ⚠️ PRÉ-REQUIS : backend démarré en KESH_TEST_MODE **avec vars SMTP factices** → le boot
 * substitue un `MockMailer` capturant (aucun e-mail réel ne part) et expose
 * `GET /api/v1/_test/sent-emails`. Recette complète : docs/testing.md.
 *
 * Couvre : l'Administrateur ouvre Paramètres, voit l'adresse préremplie (posée au montage par
 * `PUT /companies/current/email`, les presets n'en posant pas), choisit DE, envoie ; l'écran
 * dit « remis au serveur d'envoi », la réponse porte `language: "DE"`, et le courriel capturé a
 * un objet qui commence par le préfixe **de-CH** (et non fr-CH : la société E2E est en `FR`, le
 * serveur retomberait sur elle si la langue n'était pas transmise), une pièce jointe
 * `kesh-specimen.pdf` non vide ; un second clic immédiat affiche le message de cadence et
 * n'ajoute aucun courriel ; un Comptable ne voit pas la section.
 *
 * Le cas « société sans NPA » n'est pas ici : aucune route ne permet de poser une société sans
 * NPA ; il est couvert par le Vitest (`INVOICE_NOT_PDF_READY`) et par AC4 (b) de la 66-1a.
 */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
	fetchSentEmails,
} from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

test.beforeAll(async () => {
	// Purge aussi le limiteur de cadence de l'essai (`clear_transient_test_state`).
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

/** La valeur de `email-test-subject-prefix` d'un catalogue (lu sur disque : l'API ne sert que la langue de l'installation). */
function subjectPrefix(locale: 'fr-CH' | 'de-CH'): string {
	// Playwright tourne depuis `frontend/`.
	const ftl = readFileSync(
		join(process.cwd(), '..', 'crates', 'kesh-i18n', 'locales', locale, 'messages.ftl'),
		'utf-8',
	);
	const m = ftl.match(/^email-test-subject-prefix = (.*)$/m);
	expect(m, `email-test-subject-prefix absent du catalogue ${locale}`).not.toBeNull();
	return m![1].trim();
}

test("l'Administrateur envoie un e-mail d'essai en allemand : remis, objet de-CH, spécimen joint, cadence", async ({
	page,
}) => {
	const prefixeDe = subjectPrefix('de-CH');
	const prefixeFr = subjectPrefix('fr-CH');
	// Sonde positive : deux préfixes égaux feraient passer le test à vide.
	expect(prefixeDe).not.toBe(prefixeFr);

	await login(page);
	const societe = `info-${Date.now()}@pme-essai.ch`;
	const ctx = await authedApiContext(page);
	try {
		const cur = await ctx.get('/api/v1/companies/current');
		expect(cur.ok()).toBeTruthy();
		const { company } = (await cur.json()) as { company: { version: number } };
		const put = await ctx.put('/api/v1/companies/current/email', {
			data: { email: societe, version: company.version },
		});
		expect(put.ok(), `pose de l'e-mail de la société : ${put.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}

	await page.goto('/settings');
	const champ = page.getByTestId('settings-email-test-to');
	await expect(champ).toBeVisible();
	// L'adresse est préremplie par l'e-mail de la société.
	await expect(champ).toHaveValue(societe);

	const destinataire = `essai-${Date.now()}@example.ch`;
	await champ.fill(destinataire);
	await page.getByTestId('settings-email-test-language').selectOption('DE');

	const avant = (await fetchSentEmails(page)).length;
	const [reponse] = await Promise.all([
		page.waitForResponse(
			(r) => r.url().includes('/api/v1/admin/email-test') && r.request().method() === 'POST',
		),
		page.getByTestId('settings-email-test-send').click(),
	]);
	expect(reponse.status()).toBe(200);
	expect((await reponse.json()).language).toBe('DE');

	const ok = page.getByTestId('settings-email-test-delivered');
	await expect(ok).toBeVisible();
	await expect(ok).toContainText("Remis au serveur d'envoi");
	await expect(ok).toContainText(destinataire);

	const mails = await fetchSentEmails(page);
	expect(mails.length).toBe(avant + 1);
	const mail = mails.find((m) => m.to === destinataire);
	expect(mail, `aucun e-mail capturé pour ${destinataire}`).toBeDefined();
	expect(String(mail!.subject).startsWith(prefixeDe)).toBe(true);
	expect(String(mail!.subject).startsWith(prefixeFr)).toBe(false);
	expect(mail!.attachmentFilename).toBe('kesh-specimen.pdf');
	expect(Number(mail!.attachmentSize)).toBeGreaterThan(0);

	// Un second clic immédiat : message de cadence, aucun courriel de plus.
	await page.getByTestId('settings-email-test-send').click();
	const erreur = page.getByTestId('settings-email-test-error-message');
	await expect(erreur).toBeVisible();
	await expect(erreur).toContainText('patientez une trentaine de secondes');
	await expect(page.getByTestId('settings-email-test-delivered')).toHaveCount(0);
	expect((await fetchSentEmails(page)).length).toBe(avant + 1);
});

test("un Comptable ne voit pas la section « E-mail d'essai »", async ({ page }) => {
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);
	await page.goto('/settings');
	// Sonde positive : la page est chargée (la section du verrou de période y figure).
	await expect(page.getByTestId('settings-books-lock')).toBeVisible();
	await expect(page.getByTestId('settings-email-test')).toHaveCount(0);
});
