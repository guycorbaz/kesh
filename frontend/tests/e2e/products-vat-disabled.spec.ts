import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

/**
 * Tests E2E — Story 89-7 (#1854, P1 ; #1933) : le taux de TVA désactivé d'un article n'est
 * plus remplacé en silence par le premier taux actif. Avant la story, la fiche s'ouvrait sur
 * 8.10 sans rien dire, et l'enregistrement écrivait ce taux, que les factures reprenaient.
 *
 * Spec à part, avec son propre `seedTestState` : `vat-rates.spec.ts` compte exactement
 * quatre options dans le sélecteur des articles ; un taux créé ici les rougirait s'il était
 * dans le même fichier (motif de `vat-rates-form.spec.ts`). Le taux du test (5.55, catégorie
 * `e2e-89-7`) n'existe dans aucun taux semé ; aucun taux semé n'est touché.
 *
 * ⚠️ L'ORDRE est l'objet du test (#1933) : le cache de session des taux n'est rempli que par
 * un composant qui appelle `getVatRates()` (la page d'accueil n'en appelle aucun). Le
 * *Catalogue* est donc ouvert AVANT la désactivation, et tout le parcours passe par le menu,
 * sans `page.goto` après la connexion : sans le vidage du cache dans `load()` de l'écran
 * *Taux de TVA*, l'étape 5 voit encore 5.55 comme actif.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const RATE = '5.55';

test('taux désactivé : marque dans le Catalogue, champ vide et avis, choix obligatoire (89-7)', async ({
	page,
}) => {
	// 1. Connexion.
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');

	// 2. Taux et article créés par l'API (le cookie de connexion authentifie `page.request`).
	const rateResp = await page.request.post('/api/v1/vat-rates', {
		data: { category: 'e2e-89-7', label: 'e2e-89-7', rate: RATE, validFrom: '2024-01-01' },
	});
	expect(rateResp.ok(), `création du taux : ${rateResp.status()}`).toBe(true);
	const name = `Article 89-7 ${Date.now()}`;
	const prodResp = await page.request.post('/api/v1/products', {
		data: { name, unitPrice: '100.00', vatRate: RATE },
	});
	expect(prodResp.ok(), `création de l'article : ${prodResp.status()}`).toBe(true);
	const productId = (await prodResp.json()).id as number;

	// 3. Catalogue par le menu : le cache des taux se remplit, 5.55 compris.
	await page.getByTestId('nav-link-products').click();
	await expect(page).toHaveURL(/\/products/);
	const row = page.locator('tbody tr', { hasText: name });
	await expect(row).toBeVisible();
	await expect(row.getByTestId('product-list-vat-disabled-badge')).toHaveCount(0);

	// 4. Paramètres → Taux de TVA par le menu, puis Désactiver 5.55.
	await page.getByTestId('nav-group-administration-toggle').click();
	await page.getByTestId('nav-link-settings').click();
	await page.getByTestId('settings-vat-rates-manage-link').click();
	await expect(page).toHaveURL(/\/settings\/vat-rates/);
	const rateRow = page.getByTestId('vat-rate-row').filter({ hasText: `${RATE} %` });
	await rateRow.getByTestId('vat-rate-deactivate').click();
	await page.getByTestId('vat-deactivate-confirm').click();
	await expect(rateRow.getByTestId('vat-rate-deactivate')).toHaveCount(0);

	// 5. Retour au Catalogue par le menu, sans rechargement.
	await page.getByTestId('nav-group-quotidien-toggle').click();
	await page.getByTestId('nav-link-products').click();
	await expect(page).toHaveURL(/\/products/);
	await expect(row.getByTestId('product-list-vat-disabled-badge')).toHaveText('Taux désactivé');

	// La fiche s'ouvre avec le champ vide, l'avis, et Enregistrer désactivé.
	await row.getByTestId('product-list-edit').click();
	// Story 85-4b (AC-19) : le formulaire est un panneau de la page, non plus une fenêtre.
	const dialog = page.getByTestId('product-form-panel');
	const select = page.locator('#form-vat-rate');
	await expect(select).toHaveValue('');
	// Story 85-4b (AC-18) : le taux par `formatSwissRate`, le « % » du gabarit (« 5,55 % »).
	await expect(page.getByTestId('product-form-vat-disabled-help')).toHaveText(
		`Le taux de cet article (${RATE.replace('.', ',')} %) a été désactivé : choisissez-en un.`
	);
	await expect(select.locator(`option[value="${RATE}"]`)).toHaveCount(0);
	const enregistrer = dialog.getByTestId('product-form-submit');
	await expect(enregistrer).toBeDisabled();

	// Accessibilité du dialogue ouvert, l'avis compris.
	// `#form-revenue-account` (AccountAutocomplete, `aria-expanded` sur un `<input>`) est exclu :
	// violation `aria-allowed-attr` antérieure à la 89-7, étrangère à son objet (tracée : #1935,
	// l'exclusion se retire à sa fermeture).
	const axe = await new AxeBuilder({ page })
		.include('[data-testid="product-form-panel"]')
		.exclude('#form-revenue-account')
		.analyze();
	expect(axe.violations).toEqual([]);

	// Choisir un taux actif, enregistrer.
	await select.selectOption('2.60');
	await expect(page.getByTestId('product-form-vat-disabled-help')).toHaveCount(0);
	await expect(enregistrer).toBeEnabled();
	await enregistrer.click();
	await expect(dialog).toHaveCount(0);

	// Relu par l'API : le taux choisi est écrit ; la marque a disparu de la liste.
	const reread = await page.request.get(`/api/v1/products/${productId}`);
	expect(reread.ok()).toBe(true);
	expect((await reread.json()).vatRate).toBe('2.60');
	await expect(row.getByTestId('product-list-vat-disabled-badge')).toHaveCount(0);
});
