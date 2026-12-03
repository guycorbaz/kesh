import { expect, test } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

/**
 * Tests E2E — Assistant TVA achat (Story 18-1c).
 *
 * Vérifie le round-trip : ouvrir l'assistant → saisir charge/HT/taux/contrepartie
 * → insérer les 3 lignes (D charge / D impôt préalable / C contrepartie TTC) →
 * soumettre via le flux POST /journal-entries existant → l'écriture apparaît.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true + seed `with-company`. Le seed
 * `seed_accounting_company` configure désormais `default_vat_recoverable_account_id`
 * = compte 1000 (Story 18-1c, fixture), sans quoi l'assistant serait en mode
 * « config requise ».
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function goToCreateForm(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
}

test.describe('Assistant TVA achat', () => {
	test('insère 3 lignes équilibrées et soumet l’écriture', async ({ page }) => {
		await goToCreateForm(page);

		const panel = page.getByTestId('vat-purchase-assistant');
		await expect(panel).toBeVisible();

		// Ouvrir le panneau.
		await panel.getByRole('button', { name: /Assistant TVA achat/ }).click();

		// Compte de charge = 4000 (Charges CI, Expense).
		const accountInputs = panel.locator('input[aria-autocomplete="list"]');
		await accountInputs.nth(0).fill('4000');
		await panel.getByRole('option').first().click();

		// Montant HT.
		await panel.locator('input[inputmode="decimal"]').first().fill('1000');

		// Taux TVA 8.10 % (le contenu du Select est rendu en portail → page-level).
		await panel.locator('[data-slot="select-trigger"]').click();
		await page.getByRole('option', { name: /8\.10/ }).click();

		// Contrepartie = 1100 (Banque CI). Différent de charge (4000) et du
		// compte d'impôt préalable (1000).
		await accountInputs.nth(1).fill('1100');
		await panel.getByRole('option').first().click();

		// Insérer les lignes.
		await panel.getByRole('button', { name: /Insérer les lignes/ }).click();

		// Le libellé est auto-rempli (le brouillon était vierge). NB : Fluent entoure
		// la variable interpolée de marques d'isolation directionnelle (U+2068/U+2069),
		// d'où les `.*` autour du taux.
		await expect(page.locator('#entry-description')).toHaveValue(/TVA.*8\.10.*récupérable/);

		// L'écriture générée est équilibrée (créance 1081 = charge 1000 + TVA 81).
		await expect(page.getByText(/✓ Équilibré/)).toBeVisible();

		// Le journal est forcé à « Achats ».
		await expect(page.locator('#entry-journal')).toContainText('Achats');

		// Soumettre.
		await page.getByRole('button', { name: 'Valider' }).click();

		// L'écriture apparaît dans la liste.
		await expect(page.getByText(/TVA.*8\.10.*récupérable/).first()).toBeVisible({
			timeout: 5000
		});
	});

	test('taux exempt (0 %) → 2 lignes, aucune ligne d’impôt préalable', async ({ page }) => {
		await goToCreateForm(page);

		const panel = page.getByTestId('vat-purchase-assistant');
		await panel.getByRole('button', { name: /Assistant TVA achat/ }).click();

		const accountInputs = panel.locator('input[aria-autocomplete="list"]');
		await accountInputs.nth(0).fill('4000');
		await panel.getByRole('option').first().click();
		await panel.locator('input[inputmode="decimal"]').first().fill('500');

		await panel.locator('[data-slot="select-trigger"]').click();
		// Le taux exempt (0 %) — libellé « Exonéré / 0 % ».
		await page.getByRole('option', { name: /0\.00|Exonéré/ }).first().click();

		await accountInputs.nth(1).fill('1100');
		await panel.getByRole('option').first().click();

		await panel.getByRole('button', { name: /Insérer les lignes/ }).click();

		// 2 lignes seulement : la créance = HT (pas de TVA), équilibré.
		await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
		await page.fill('#entry-description', 'Achat exempt E2E');
		await page.getByRole('button', { name: 'Valider' }).click();
		await expect(page.getByText(/Achat exempt E2E/).first()).toBeVisible({ timeout: 5000 });
	});

	// Story 36-3 (#1051, AC8) — le HT lu comme un montant du journal : « 1.234 » refusé
	// comme ambigu ; « 1'234.50 » inséré en 1234.50, jamais en 1.23.
	test('HT ambigu « 1.234 » refusé, « 1’234.50 » inséré en 1234.50 (Story 36-3)', async ({
		page
	}) => {
		await goToCreateForm(page);

		const panel = page.getByTestId('vat-purchase-assistant');
		await panel.getByRole('button', { name: /Assistant TVA achat/ }).click();

		const accountInputs = panel.locator('input[aria-autocomplete="list"]');
		await accountInputs.nth(0).fill('4000');
		await panel.getByRole('option').first().click();
		await panel.locator('[data-slot="select-trigger"]').click();
		await page.getByRole('option', { name: /8\.10/ }).click();
		await accountInputs.nth(1).fill('1100');
		await panel.getByRole('option').first().click();

		const ht = panel.locator('input[inputmode="decimal"]').first();
		await ht.fill('1.234');
		await expect(panel.getByText(/Montant ambigu/)).toBeVisible();
		await expect(panel.getByRole('button', { name: /Insérer les lignes/ })).toBeDisabled();

		await ht.fill("1'234.50");
		await expect(panel.getByText(/Montant ambigu/)).toHaveCount(0);
		await panel.getByRole('button', { name: /Insérer les lignes/ }).click();

		// Première ligne du formulaire : la charge, 1234.50 au débit.
		await expect(page.locator('table input[inputmode="decimal"]').nth(0)).toHaveValue('1234.50');
		await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	});

	// Story 78-3 (#1655, #1787) — « Remplacer le brouillon ? » est un vrai dialogue : le
	// focus y entre sur « Annuler », Tab n'en sort pas, Entrée sur « Annuler » ferme sans
	// rien envoyer, et le focus revient sur « Insérer les lignes ». Le jsdom ne rejoue pas
	// fidèlement le piège de focus : c'est ce test qui le prouve. Les boutons se désignent
	// par leur rang (« Annuler » premier, « Remplacer » dernier), non par leur libellé.
	test('la confirmation de remplacement garde le focus et le rend à « Insérer les lignes » (78-3)', async ({
		page
	}) => {
		await goToCreateForm(page);

		const panel = page.getByTestId('vat-purchase-assistant');
		await panel.getByRole('button', { name: /Assistant TVA achat/ }).click();

		// Brouillon valide et équilibré : un premier passage de l'assistant (HT 500, saisie
		// vierge : aucune confirmation) pose trois lignes équilibrées et un libellé ;
		// « Valider » est alors actif, ce qui donne son sens à « rien n'est envoyé ».
		const accountInputs = panel.locator('input[aria-autocomplete="list"]');
		const ht = panel.locator('input[inputmode="decimal"]').first();
		await accountInputs.nth(0).fill('4000');
		await panel.getByRole('option').first().click();
		await ht.fill('500');
		await panel.locator('[data-slot="select-trigger"]').click();
		await page.getByRole('option', { name: /8\.10/ }).click();
		await accountInputs.nth(1).fill('1100');
		await panel.getByRole('option').first().click();
		const insert = panel.getByTestId('vat-purchase-insert');
		await insert.click();
		await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
		await page.fill('#entry-description', 'Brouillon E2E 78-3');
		const valider = page.getByTestId('journal-entry-submit');
		await expect(valider).toBeEnabled();
		const premiereLigne = page.locator('table input[inputmode="decimal"]').nth(0);
		await expect(premiereLigne).toHaveValue('500.00');

		// Deuxième passage : HT 1000, qui remplacera le brouillon si l'on confirme.
		await ht.fill('1000');
		await expect(insert).toBeEnabled();

		// Aucune écriture ne doit partir pendant toute la suite, sauf à « Valider ».
		let envois = 0;
		page.on('request', (req) => {
			if (req.method() === 'POST' && req.url().includes('/journal-entries')) envois++;
		});

		const dialog = page.getByRole('dialog');
		const annuler = dialog.getByRole('button').first();
		const remplacer = dialog.getByRole('button').last();
		const focusDansDialogue = () =>
			page.evaluate(() =>
				Boolean(document.activeElement?.closest('[data-slot="dialog-content"]'))
			);

		// 1. Ouverture : focus initial sur « Annuler » ; Tab ×6 ne sort pas de la modale.
		await insert.click();
		await expect(dialog).toBeVisible();
		await expect(annuler).toBeFocused();
		for (let i = 0; i < 6; i++) {
			await page.keyboard.press('Tab');
			expect(await focusDansDialogue()).toBe(true);
		}
		// Maj+Tab non plus.
		await page.keyboard.press('Shift+Tab');
		expect(await focusDansDialogue()).toBe(true);
		// « Valider » est grisé derrière la modale, et Ctrl+S n'envoie rien.
		await expect(valider).toBeDisabled();
		await page.keyboard.press('Control+s');
		await expect(dialog).toBeVisible();

		// 2. Entrée sur « Annuler » ferme ; rien n'est envoyé, le brouillon est gardé,
		//    « Valider » est de nouveau actif, le focus revient sur « Insérer les lignes ».
		await annuler.focus();
		await page.keyboard.press('Enter');
		await expect(dialog).toHaveCount(0);
		await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
		await expect(page.locator('#entry-description')).toHaveValue('Brouillon E2E 78-3');
		await expect(premiereLigne).toHaveValue('500.00');
		await expect(valider).toBeEnabled();
		expect(envois).toBe(0);
		await expect(insert).toBeFocused();

		// 3. Seconde ouverture : Échap vaut « Annuler » ; le focus revient de même.
		await insert.click();
		await expect(dialog).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(dialog).toHaveCount(0);
		await expect(page.locator('#entry-description')).toHaveValue('Brouillon E2E 78-3');
		await expect(premiereLigne).toHaveValue('500.00');
		await expect(insert).toBeFocused();

		// 3b. Troisième ouverture : un clic sur le voile (hors du contenu) vaut « Annuler ».
		await insert.click();
		await expect(dialog).toBeVisible();
		// Le clic n'est pris pour un clic extérieur qu'une fois l'animation d'ouverture finie
		// (même attente que `reconciliation-already-booked-reject.spec.ts`).
		await expect
			.poll(() =>
				page.evaluate(
					() =>
						document
							.getAnimations()
							.filter(
								(a) =>
									a.playState === 'running' && a.effect?.getComputedTiming().iterations !== Infinity
							).length
				)
			)
			.toBe(0);
		await page.mouse.click(5, 5);
		await expect(dialog).toHaveCount(0);
		await expect(page.locator('#entry-description')).toHaveValue('Brouillon E2E 78-3');
		await expect(premiereLigne).toHaveValue('500.00');
		await expect(valider).toBeEnabled();
		expect(envois).toBe(0);

		// 4. Quatrième ouverture : « Remplacer » applique l'assistant et ferme.
		await insert.click();
		await expect(dialog).toBeVisible();
		await remplacer.click();
		await expect(dialog).toHaveCount(0);
		await expect(page.locator('table input[inputmode="decimal"]').nth(0)).toHaveValue('1000.00');
		await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	});
});
