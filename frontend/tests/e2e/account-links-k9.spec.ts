/**
 * Epic 56, bloc `56-4` (AC-3, AC-5, AC-6, AC-8, AC-9) — ce qui demande une société multi-devises :
 *
 * 1. *Préparer la clôture* : le compte en devise non réévalué (K9) ouvre son grand livre de l'exercice contrôlé ;
 *    *Retour* rend la liste des exercices, dialogue fermé, `body` libre, à sa hauteur.
 * 2. La réévaluation modifiée (mode `full`) : le lien d'un compte (X3) fait paraître le dialogue de confirmation ;
 *    *Rester*, puis Échap, gardent la réévaluation ouverte et le cours saisi, le focus sur le lien ; *Quitter sans
 *    enregistrer* ouvre le grand livre.
 * 3. *Paramètres*, section des devises (S1) : l'icône « Grand livre » à côté des trois comptes de change ; un
 *    compte changé la retient.
 *
 * Fichier à part : l'activation du multi-devises est irréversible. Comme `fx-revaluation.spec.ts`, dont il reprend
 * le décor (`mountFxRevaluation`), il part d'un `with-company-no-fy` neuf et en reseede un `with-company` à la fin.
 * Captures (thème clair) dans `KESH_CAPTURES_DIR` quand il est posé.
 */

import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { mountFxRevaluation, type FxRevaluationScene } from './helpers/api-fixtures';
import { login } from './helpers/bank-import-fixtures';

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company-no-fy');
});

test.afterAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-4-${nom}.png`, fullPage: false });
}

async function axeSansViolation(page: Page, selector: string, exclude: string[] = [], rulesOff: string[] = []): Promise<void> {
	let b = new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include(selector);
	for (const e of exclude) b = b.exclude(e);
	if (rulesOff.length > 0) b = b.disableRules(rulesOff);
	const axe = await b.analyze();
	expect(axe.violations.map((v) => ({ id: v.id, cibles: v.nodes.map((n) => n.target.join(' ')) }))).toEqual([]);
}

const GRAND_LIVRE_2025 = (id: number) => `/reports?tab=general-ledger&accountId=${id}&from=2025-01-01&to=2025-12-31`;

let scene: FxRevaluationScene;

test.describe('56-4', () => {
	test.beforeEach(async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
	});

	test('Préparer la clôture : le compte de K9 ouvre son grand livre ; Retour, dialogue fermé, body libre, hauteur ; axe', async ({ page }) => {
		test.setTimeout(90_000);
		const ctx = await authedApiContext(page);
		try {
			scene = await mountFxRevaluation(ctx);
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/settings/fiscal-years');
		const ouvrir = page.getByTestId(`fiscal-year-checks-${scene.fyId}`);
		await expect(ouvrir).toBeVisible({ timeout: 15000 });
		// Défilée à la main avant l'ouverture du dialogue (la page peut être plus courte que la fenêtre).
		await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		await ouvrir.click();
		const dialog = page.getByTestId('fiscal-year-checks-dialog');
		const lien = dialog.getByTestId(`fiscal-year-checks-k9-link-${scene.usdId}`);
		await expect(lien).toHaveAttribute('href', GRAND_LIVRE_2025(scene.usdId), { timeout: 15000 });
		await expect(lien).toHaveText('1027 Banque USD');
		await expect(dialog.getByTestId('fiscal-year-checks-k9-accounts')).toContainText('1027 Banque USD : écart de');
		// La ligne K9 seule : le reste du dialogue porte des défauts antérieurs à la story (contraste de « Rien à
		// signaler », `text-success` à 3.29 ; bouton *Fermer* imbriqué dans `Dialog.Close`), tracés en issues.
		await axeSansViolation(page, '[data-testid="fiscal-year-checks-row-FOREIGN_ACCOUNTS_NOT_REVALUED"]');
		await lien.scrollIntoViewIfNeeded();
		await lien.hover();
		await capture(page, '5-k9-lien-du-compte');
		await lien.click();
		await expect(page).toHaveURL(GRAND_LIVRE_2025(scene.usdId));
		await page.goBack();
		await expect(page).toHaveURL(/\/settings\/fiscal-years$/);
		await expect(page.getByTestId('fiscal-year-checks-dialog')).toHaveCount(0);
		await expect(ouvrir).toBeVisible({ timeout: 15000 });
		await expect
			.poll(() => page.evaluate(() => getComputedStyle(document.body).pointerEvents), { timeout: 2000 })
			.not.toBe('none');
		await expect
			.poll(() => page.evaluate(() => getComputedStyle(document.body).overflow), { timeout: 2000 })
			.not.toBe('hidden');
		await expect
			.poll(async () => Math.abs((await page.evaluate(() => window.scrollY)) - y), { timeout: 2000 })
			.toBeLessThanOrEqual(2);
	});

	test('réévaluation modifiée : le lien du compte demande confirmation ; Rester et Échap gardent la saisie ; Quitter part', async ({ page }) => {
		test.setTimeout(90_000);
		// Arrivée par le menu : *Retour* est alors une navigation de la page (`popstate`), que la garde retient.
		await page.goto('/journal-entries');
		await page.getByTestId('nav-link-settings-fiscal-years').dispatchEvent('click');
		await expect(page).toHaveURL(/\/settings\/fiscal-years$/);
		await page.getByTestId(`fiscal-year-revaluation-${scene.fyId}`).click();
		const dialog = page.getByTestId('fiscal-year-revaluation-dialog');
		const lien = dialog.getByTestId(`revaluation-ledger-${scene.usdId}`);
		await expect(lien).toHaveAttribute('href', GRAND_LIVRE_2025(scene.usdId), { timeout: 15000 });
		await expect(lien).toHaveAttribute('title', 'Voir le détail dans le grand livre');
		await lien.hover();
		await capture(page, '6-reevaluation-titre-du-lien');

		// Le cours tapé, le champ gardant le focus (aucun `change`) : la garde le voit dès la frappe (revue P1,
		// R1-1), et *Retour* au clavier ou par la souris, qui ne déplace pas le focus, demande confirmation.
		const cours = dialog.getByTestId('revaluation-rate-input-USD');
		await cours.fill('0.95');
		await expect(cours).toBeFocused();
		await expect(dialog.getByTestId('revaluation-rate-default-USD')).toBeVisible();
		const confirmation = page.getByTestId('unsaved-changes-dialog');
		await page.goBack();
		await expect(confirmation).toBeVisible();
		await expect(page).toHaveURL(/\/settings\/fiscal-years$/);
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(confirmation).toHaveCount(0);
		await expect(dialog).toBeVisible();
		await expect(cours).toHaveValue('0.95');

		// Rester : la confirmation se ferme, la réévaluation reste ouverte, le cours saisi aussi, focus au lien.
		await lien.click();
		await expect(confirmation).toBeVisible();
		await expect(page).toHaveURL(/\/settings\/fiscal-years$/);
		await expect(page.getByTestId('unsaved-changes-stay')).toBeFocused();
		await axeSansViolation(page, '[data-testid="unsaved-changes-dialog"]');
		await capture(page, '7-reevaluation-dialogue-modifications');
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(confirmation).toHaveCount(0);
		await expect(dialog).toBeVisible();
		await expect(cours).toHaveValue('0.95');
		await expect(lien).toBeFocused();

		// Échap vaut Rester, et ne ferme pas la réévaluation.
		await lien.click();
		await expect(confirmation).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(confirmation).toHaveCount(0);
		await expect(dialog).toBeVisible();
		await expect(cours).toHaveValue('0.95');
		await expect(lien).toBeFocused();

		// Quitter sans enregistrer : le grand livre.
		await lien.click();
		await page.getByTestId('unsaved-changes-leave').click();
		await expect(page).toHaveURL(GRAND_LIVRE_2025(scene.usdId));
	});

	// Suite de la revue P2 (R2-5) — un cours effacé est une saisie : il retient le *Retour*, la relecture de
	// l'aperçu ne le remplit pas, et « Passer les écritures » attend un cours.
	test('réévaluation : un cours effacé retient Retour, reste vide à la relecture ; la passation attend un cours', async ({ page }) => {
		test.setTimeout(90_000);
		await page.goto('/journal-entries');
		await page.getByTestId('nav-link-settings-fiscal-years').dispatchEvent('click');
		await expect(page).toHaveURL(/\/settings\/fiscal-years$/);
		await page.getByTestId(`fiscal-year-revaluation-${scene.fyId}`).click();
		const dialog = page.getByTestId('fiscal-year-revaluation-dialog');
		const cours = dialog.getByTestId('revaluation-rate-input-USD');
		await expect(cours).not.toHaveValue('', { timeout: 15000 });
		const soumettre = dialog.getByTestId('revaluation-submit');
		await expect(soumettre).toBeEnabled();
		// Effacé, le champ gardant le focus : *Retour* demande confirmation (rouge sans le correctif).
		await cours.fill('');
		await expect(cours).toBeFocused();
		const confirmation = page.getByTestId('unsaved-changes-dialog');
		// La relecture part au premier `change` du champ : à l'ouverture de la confirmation, qui prend le focus,
		// ou au plus tard au `blur` qui suit *Rester* (passe ciblée des suites, S89-1). Attendue dès avant.
		const relecture = page.waitForResponse((r) => r.url().includes('/fx-revaluation/preview'));
		await page.goBack();
		await expect(confirmation).toBeVisible();
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(confirmation).toHaveCount(0);
		await expect(cours).toHaveValue('');
		await expect(soumettre).toBeDisabled();
		await expect(dialog.getByTestId('revaluation-rate-empty-USD')).toBeVisible();
		// Le champ quitté : la relecture de l'aperçu ne remet pas le cours par défaut.
		await cours.blur();
		await relecture;
		await expect(cours).toHaveValue('');
		await expect(soumettre).toBeDisabled();
		await capture(page, '8-reevaluation-cours-efface');
		await page.goBack();
		await expect(confirmation).toBeVisible();
		await page.getByTestId('unsaved-changes-leave').click();
		await expect(page).toHaveURL(/\/journal-entries$/);
	});

	test('section des devises (S1) : l’icône « Grand livre » à côté des trois comptes ; un compte changé la retient ; axe', async ({ page }) => {
		test.setTimeout(60_000);
		await page.goto('/settings');
		const gain = page.getByTestId('settings-fx-gain-ledger');
		await expect(gain).toHaveAttribute('href', /^\/reports\?tab=general-ledger&accountId=\d+&from=\d{4}-\d{2}-\d{2}&to=\d{4}-\d{2}-\d{2}$/, {
			timeout: 15000,
		});
		await expect(page.getByTestId('settings-fx-loss-ledger')).toBeVisible();
		await expect(page.getByTestId('settings-fx-transit-ledger')).toBeVisible();
		// L'AC-9 : la page entière, non la seule section des devises (revue P1, R1-3). Le seul `<dl>` de la section
		// Organisation est écarté (antérieur à l'epic, aucune balise touchée par la story, il viole
		// `definition-list`) ; écart E9 et issue au Dev Agent Record. Revue P2 (R2-3) : écarté par son sélecteur,
		// et non la règle sur toute la page — ce qui sort ce seul sous-arbre de TOUTES les règles (revue P3, R3-3) ;
		// le sélecteur est unique sur la page (`settings/+page.svelte`, section Organisation).
		await axeSansViolation(page, 'main', ['dl.grid-cols-2']);
		await gain.scrollIntoViewIfNeeded();
		await gain.focus();
		await capture(page, '8-devises-icones');

		const perte = page.getByTestId('settings-currency-loss');
		const gainId = await page.getByTestId('settings-currency-gain').inputValue();
		await perte.selectOption(gainId);
		await gain.click();
		await expect(page.getByTestId('unsaved-changes-dialog')).toBeVisible();
		await expect(page).toHaveURL(/\/settings$/);
		await capture(page, '9-devises-dialogue-modifications');
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(page.getByTestId('unsaved-changes-dialog')).toHaveCount(0);
		await expect(perte).toHaveValue(gainId);
	});
});
