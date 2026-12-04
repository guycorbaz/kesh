/**
 * Story 74-4a (AC-13) et 74-4b (AC-4) — la bulle d'information « i » d'un compte.
 *
 * Ce que seul un E2E constate : que la bulle lit réellement `GET /api/v1/accounts/{id}/summary` à l'ouverture, et
 * jamais avant ; qu'elle s'ouvre et se ferme au clavier, focus rendu ; que son lien ouvre le grand livre ; et, dans
 * le formulaire d'écriture, que ses liens partent dans un nouvel onglet sans rien faire perdre de la saisie.
 *
 * Données (preset `with-company`) : une écriture créée par l'API à la date du jour, sur un compte 10xx et un 3xxx.
 * Sélecteurs par `data-testid` et rôles ; un seul libellé, le bouton « Nouvelle écriture » de la liste, qui n'a pas de
 * `data-testid` (même sélecteur que `journal-entries.spec.ts`). Captures (thème clair) dans
 * `KESH_CAPTURES_DIR` quand il est posé.
 */

import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createJournalEntryViaApi } from './helpers/api-fixtures';

const SUMMARY = /\/api\/v1\/accounts\/\d+\/summary/;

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
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/74-4-${nom}.png`, fullPage: false });
}

/** Le compte au débit de l'écriture de `createJournalEntryViaApi` (un 10xx), et le compte au crédit (un 3xxx). */
async function comptes(
	page: Page,
): Promise<{ debit: { id: number; number: string; name: string }; credit: { number: string } }> {
	const ctx = await authedApiContext(page);
	try {
		const accounts: Array<{ id: number; number: string; name: string }> = await (
			await ctx.get('/api/v1/accounts?includeArchived=false')
		).json();
		const debit = accounts.find((a) => /^10[0-9]{2}$/.test(a.number)) ?? accounts[0];
		const credit = accounts.find((a) => /^3[0-9]{3}$/.test(a.number)) ?? accounts[1];
		return { debit, credit };
	} finally {
		await disposeContextSafe(ctx);
	}
}

test('rapport : la « i » d’un compte s’ouvre au clic, montre le compte, se ferme par Échap, ouvre le grand livre (74-4a)', async ({
	page,
}) => {
	await login(page);
	await createJournalEntryViaApi(page, 'Bulle E2E rapport', '123.45');
	const { debit } = await comptes(page);

	const lectures: string[] = [];
	page.on('request', (r) => {
		if (SUMMARY.test(r.url())) lectures.push(r.url());
	});

	await page.goto('/reports');
	await page.waitForLoadState('networkidle');
	await page.locator('#reports-tab-trial-balance').click();
	const btn = page.getByTestId(`account-info-${debit.number}`).first();
	await expect(btn).toBeVisible();
	await capture(page, 'rapport-fermee');
	// Aucune lecture avant le premier clic.
	expect(lectures).toHaveLength(0);

	const reponse = page.waitForResponse((r) => SUMMARY.test(r.url()));
	await btn.click();
	expect((await reponse).status()).toBe(200);
	expect(lectures).toHaveLength(1);
	expect(lectures[0]).toContain(`/api/v1/accounts/${debit.id}/summary?date=`);
	const bulle = page.getByTestId(`account-info-${debit.number}-content`);
	await expect(bulle).toBeVisible();
	await expect(bulle).toHaveAttribute('role', 'dialog');
	// Le nom du compte en tête (et non le numéro).
	await expect(page.getByTestId(`account-info-${debit.number}-name`)).toHaveText(debit.name);
	await expect(page.getByTestId(`account-info-${debit.number}-balance`)).toBeVisible();
	await expect(page.getByTestId(`account-info-${debit.number}-opening`)).toBeVisible();
	await expect(page.getByTestId(`account-info-${debit.number}-movements`).locator('li').first()).toBeVisible();
	await capture(page, 'rapport-ouverte');

	await page.keyboard.press('Escape');
	await expect(bulle).toBeHidden();
	await expect(btn).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(bulle).toBeVisible();
	// Une lecture de plus par ouverture ; la requête peut partir après que la bulle est visible.
	await expect.poll(() => lectures.length).toBe(2);

	await page.getByTestId(`account-info-${debit.number}-ledger`).click();
	await expect(page).toHaveURL(new RegExp(`tab=general-ledger.*accountId=${debit.id}`));
});

test('saisie : la « i » d’une ligne, liens en nouvel onglet, saisie intacte, focus laissé au champ cliqué (74-4b)', async ({
	page,
}) => {
	await login(page);
	await createJournalEntryViaApi(page, 'Bulle E2E saisie', '10.00');
	const { debit, credit } = await comptes(page);

	await page.goto('/journal-entries');
	await page.waitForLoadState('networkidle');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await page.fill('#entry-description', 'Saisie gardée par la bulle');
	const accountInputs = page.locator('input[aria-autocomplete="list"]');
	await accountInputs.nth(0).fill(debit.number);
	await page.getByRole('listbox').getByRole('option').first().click();
	const montants = page.locator('input[inputmode="decimal"]');
	await montants.nth(0).fill('42.00');

	const btn = page.getByTestId('journal-entry-line-account-info-0');
	await btn.click();
	const bulle = page.getByTestId('journal-entry-line-account-info-0-content');
	await expect(bulle).toBeVisible();
	await expect(page.getByTestId('journal-entry-line-account-info-0-name')).toHaveText(debit.name);
	await expect(page.getByTestId('journal-entry-line-account-info-0-balance')).toBeVisible();
	await capture(page, 'saisie-ouverte');
	await page.keyboard.press('Escape');
	await expect(bulle).toBeHidden();
	await expect(btn).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(bulle).toBeVisible();

	// Le grand livre dans un nouvel onglet.
	const [onglet] = await Promise.all([
		page.context().waitForEvent('page'),
		page.getByTestId('journal-entry-line-account-info-0-ledger').click(),
	]);
	await onglet.waitForLoadState();
	expect(onglet.url()).toMatch(new RegExp(`tab=general-ledger.*accountId=${debit.id}`));
	await onglet.close();

	// L'onglet d'origine : la saisie est intacte.
	await expect(page.locator('#entry-description')).toHaveValue('Saisie gardée par la bulle');
	await expect(montants.nth(0)).toHaveValue('42.00');
	await expect(accountInputs.nth(0)).toHaveValue(new RegExp(`^${debit.number}`));

	// Revue P1 (E1) — au clavier, *Tab* après le dernier lien de la bulle la ferme et passe au champ qui suit la « i »
	// (le débit de la ligne), non en fin de document.
	if (!(await bulle.isVisible())) await btn.click();
	const ledger = page.getByTestId('journal-entry-line-account-info-0-ledger');
	await expect(ledger).toBeVisible();
	await ledger.focus();
	await page.keyboard.press('Tab');
	await expect(bulle).toBeHidden();
	await expect(montants.nth(0)).toBeFocused();

	// Bulle rouverte, un clic dans un champ qu'elle ne couvre pas (le libellé, au-dessus) : la bulle se ferme, la
	// frappe suivante tombe dans ce champ (focus non repris par la « i »).
	if (!(await bulle.isVisible())) await btn.click();
	await expect(bulle).toBeVisible();
	await page.locator('#entry-description').click();
	await expect(bulle).toBeHidden();
	await page.keyboard.press('End');
	await page.keyboard.type(' (suite)');
	await expect(page.locator('#entry-description')).toHaveValue('Saisie gardée par la bulle (suite)');
	await montants.nth(3).fill('42.00');

	// L'écriture s'enregistre ensuite normalement.
	await accountInputs.nth(1).fill(credit.number);
	await page.getByRole('listbox').getByRole('option').first().click();
	await page.getByTestId('journal-entry-submit').click();
	await expect(page.getByText(/Saisie gardée par la bulle/)).toBeVisible({ timeout: 5000 });
});
