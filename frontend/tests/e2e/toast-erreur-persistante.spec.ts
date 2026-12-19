import { test, expect, type Locator, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe
} from './helpers/test-state';
import { aucunToast } from './helpers/toasts';

/**
 * Tests E2E — un message d'erreur reste à l'écran jusqu'à fermeture (Story 98-7, #1893).
 *
 * 1. Archivage d'un compte refusé (409 de version) : l'erreur s'affiche DANS le dialogue,
 *    resté ouvert, sans toast ; elle y est encore après 9 s. Hors dialogue : un geste qui
 *    échoue (la réactivation d'un compte archivé) donne un toast qui reste 9 s, porte « Fermer », et un clic le retire.
 *    (La liste des comptes qui ne se charge pas n'en donne plus : elle affiche un avis, story 105-3.)
 * 2. Une réussite s'efface seule.
 * 3. Au clavier : Alt+T, deux Tab, Entrée ferme le toast ; le focus d'arrivée est consigné.
 * 4. La même erreur deux fois : un seul toast, toujours là après 9 s.
 *
 * `KESH_TEST_MODE=true`, `LANG=fr_CH.UTF-8`. Captures (thème clair) dans `KESH_CAPTURES_DIR` quand il est posé.
 */

// Captures de la recette visuelle à 1440 px.
test.use({ viewport: { width: 1440, height: 900 } });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

/** Capture de la recette visuelle : seulement quand `KESH_CAPTURES_DIR` est posé (aucune assertion n'en dépend). */
async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/${nom}.png` });
}

/** Attend la fin de l'animation d'entrée : le toast est entièrement dans la fenêtre (sans délai fixe). */
async function attendreEntree(page: Page, toast: Locator): Promise<void> {
	const hauteur = page.viewportSize()?.height ?? 900;
	await expect
		.poll(async () => {
			const b = await toast.boundingBox();
			return b ? b.y + b.height <= hauteur - 8 : false;
		})
		.toBe(true);
}

const TOAST = '[data-sonner-toast]';
const TOAST_ERREUR = '[data-sonner-toast][data-type="error"]';

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Crée un compte à numéro unique par l'API ; rend son numéro. */
async function creerCompte(page: Page, number: string): Promise<string> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/accounts', {
			data: { number, name: `Toast E2E ${number}`, accountType: 'Asset', postable: true }
		});
		expect(res.ok(), `création de ${number} : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	return number;
}

/** Crée un compte puis l'archive par l'API ; rend son numéro (le bouton « Réactiver » de sa ligne est le déclencheur). */
async function creerCompteArchive(page: Page): Promise<string> {
	const number = await creerCompte(page, `96${Date.now().toString().slice(-6)}${Math.floor(Math.random() * 10)}`);
	const ctx = await authedApiContext(page);
	try {
		const liste = await ctx.get('/api/v1/accounts');
		expect(liste.ok()).toBeTruthy();
		const compte = ((await liste.json()) as { id: number; number: string; version: number }[]).find(
			(c) => c.number === number
		)!;
		const res = await ctx.put(`/api/v1/accounts/${compte.id}/archive`, { data: { version: compte.version } });
		expect(res.ok(), `archivage de ${number} : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	return number;
}

/** Fait répondre 500 à la réactivation d'un compte, avec le message donné (lu à chaque appel). */
async function casserReactivation(page: Page, message: () => string) {
	await page.route('**/api/v1/accounts/*/reactivate', (route) =>
		route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: JSON.stringify({ error: { code: 'INTERNAL_ERROR', message: message() } })
		})
	);
}

/** Ouvre le plan, coche les archivés, casse la réactivation ; rend le bouton de la ligne archivée. */
async function preparerReactivation(page: Page, message: () => string): Promise<Locator> {
	const number = await creerCompteArchive(page);
	await page.goto('/accounts');
	await expect(page.getByTestId('account-create-button')).toBeVisible();
	await page.getByTestId('account-show-archived-toggle').check();
	await casserReactivation(page, message);
	const bouton = page.getByTestId(`account-row-${number}-reactivate-button`);
	await expect(bouton).toBeVisible();
	return bouton;
}

test('1a. archivage en conflit : l’erreur reste dans le dialogue, sans toast, après 9 s', async ({
	page
}) => {
	await login(page);
	const number = await creerCompte(page, `98${Date.now().toString().slice(-6)}`);
	await page.route('**/api/v1/accounts/*/archive', (route) =>
		route.fulfill({
			status: 409,
			contentType: 'application/json',
			body: JSON.stringify({
				error: { code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'conflit de version' }
			})
		})
	);
	await page.goto('/accounts');
	await page.locator(`[data-testid="account-row-${number}-archive-button"]`).click();
	await page.getByTestId('account-archive-dialog-confirm').click();

	const alerte = page.getByTestId('account-archive-error');
	// Texte du catalogue fr-CH de `accounts-error-stale` (le repli du code, plus court, n'est qu'un secours).
	await expect(alerte).toContainText("La page n'est plus à jour. Rechargez-la avant de réessayer.");
	await capture(page, '1a-archivage-conflit-t0');
	// Attente fixe voulue : absence d'événement (l'alerte du dialogue ne s'efface pas seule).
	await page.waitForTimeout(9000);
	await expect(alerte).toBeVisible();
	await expect(page.getByTestId('account-archive-dialog-confirm')).toBeVisible();
	await aucunToast(page);
	await capture(page, '1a-archivage-conflit-9s');
});

test('1b. hors dialogue : le toast d’erreur reste 9 s, porte « Fermer », un clic le retire', async ({
	page
}) => {
	await login(page);
	const reactiver = await preparerReactivation(page, () => 'Panne du serveur');
	await reactiver.click();

	const toast = page.locator(TOAST_ERREUR);
	await expect(toast).toHaveCount(1);
	await expect(toast).toHaveAttribute('aria-live', 'assertive');
	await expect(toast.locator('[data-icon] .sr-only')).toHaveText('Erreur :');
	const fermer = toast.locator('[data-close-button]');
	await expect(fermer).toBeVisible();
	await expect(fermer).toHaveAttribute('aria-label', 'Fermer');
	await page.mouse.move(0, 0);
	await attendreEntree(page, toast);
	await capture(page, '1b-toast-erreur-t0');
	// Attente fixe voulue : prouver qu'une erreur ne s'efface pas seule, c'est attendre une absence d'événement.
	await page.waitForTimeout(9000);
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(1);
	await capture(page, '1b-toast-erreur-9s');
	await fermer.click();
	// attend la disparition d'un toast vu
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(0);
});

test('2. une réussite s’efface seule', async ({ page }) => {
	await login(page);
	const number = await creerCompte(page, `97${Date.now().toString().slice(-6)}`);
	await page.goto('/accounts');
	await page.locator(`[data-testid="account-row-${number}-archive-button"]`).click();
	await page.getByTestId('account-archive-dialog-confirm').click();
	const succes = page.locator('[data-sonner-toast][data-type="success"]');
	await expect(succes).toHaveCount(1);
	await expect(succes.locator('.sr-only')).toHaveCount(0);
	// Écarter le pointeur : le survol suspend la minuterie (opening-balances.spec.ts).
	await page.mouse.move(0, 0);
	await attendreEntree(page, succes); // visible en entier sur la capture
	await capture(page, '4-reussite-t0');
	// attend la disparition d'un toast vu
	await expect(succes).toHaveCount(0, { timeout: 10000 });
	await capture(page, '4-reussite-6s');
});

test('3. au clavier : Alt+T, deux Tab, Entrée ferme le toast (le focus d’arrivée est consigné)', async ({
	page,
	browserName
}) => {
	test.skip(browserName !== 'chromium', 'Firefox : Alt+T ouvre le menu Outils.');
	await login(page);
	const reactiver = await preparerReactivation(page, () => 'Panne du serveur');
	await reactiver.click();
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(1);

	await page.keyboard.press('Alt+KeyT');
	await page.keyboard.press('Tab');
	await page.keyboard.press('Tab');
	const fermer = page.locator(TOAST_ERREUR).locator('[data-close-button]');
	await expect(fermer).toBeFocused();
	await capture(page, '3-clavier-focus-fermer');
	await page.keyboard.press('Enter');
	// attend la disparition d'un toast vu
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(0);

	// Consigné, non exigé (C-5) : où va le focus après la fermeture.
	const arrivee = await page.evaluate(() => {
		const a = document.activeElement;
		return a ? `${a.tagName.toLowerCase()}${a.id ? '#' + a.id : ''}` : 'aucun';
	});
	console.log(`98-7 focus après Entrée sur Fermer : ${arrivee}`);
	test.info().annotations.push({ type: 'focus-apres-fermeture', description: arrivee });
});

/**
 * Provoque une erreur de toast **sans clic de bouton** (un clic sur un bouton ferme les toasts d'erreur, Q7 :
 * `notify.ts`, `effacerErreursAuClic`) : à *Réglages de facturation*, un format de numérotation refusé par la
 * validation du formulaire s'annonce par `notifyError` ; `requestSubmit()` soumet le formulaire sans événement `click`.
 */
async function erreurDeFormat(page: Page, champ: 'format' | 'credit-note-format', valeur: string): Promise<void> {
	await page.locator(`#${champ}`).fill(valeur);
	await page.locator('form', { has: page.locator('#format') }).evaluate((f) => (f as HTMLFormElement).requestSubmit());
}

async function ouvrirReglagesFacturation(page: Page): Promise<void> {
	await page.goto('/settings/invoicing');
	await expect(page.locator('#format')).toBeVisible({ timeout: 15000 });
}

test('4. la même erreur deux fois : un seul toast, toujours là après 9 s ; une autre erreur s’empile', async ({
	page
}) => {
	await login(page);
	await ouvrirReglagesFacturation(page);
	await erreurDeFormat(page, 'format', '{ABC}');
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(1);
	// Même erreur, sans clic de bouton : le toast existant n'est pas dupliqué.
	await erreurDeFormat(page, 'format', '{ABC}');
	await page.mouse.move(0, 0);
	// Attente fixe voulue : absence d'événement (le toast ne disparaît pas seul, et le second ne s'ajoute pas).
	await page.waitForTimeout(9000);
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(1);
});

test('5. deux erreurs différentes s’empilent', async ({ page }) => {
	await login(page);
	await ouvrirReglagesFacturation(page);
	await erreurDeFormat(page, 'format', '{ABC}');
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(1);
	// Le format de numérotation devient valide ; c'est celui des avoirs qui est refusé (autre message).
	await page.locator('#format').fill('FA-{YEAR}-{SEQ}');
	await erreurDeFormat(page, 'credit-note-format', '{XYZ}');
	await expect(page.locator(TOAST_ERREUR)).toHaveCount(2);
	await page.mouse.move(0, 0);
	await attendreEntree(page, page.locator(TOAST_ERREUR).first());
	await attendreEntree(page, page.locator(TOAST_ERREUR).last());
	await capture(page, '2-deux-erreurs');
});
