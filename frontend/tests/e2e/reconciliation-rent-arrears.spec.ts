/**
 * Story 116-2b (#223) — un locataire en retard de quatre mois verse deux loyers : chaque ligne dit le mois
 * réglé et ceux qui restent dus, deux lignes pour le même loyer grisent « Accepter », et le bailleur en
 * choisit un autre. C'est le seul test qui voit `openRents` traverser la frontière HTTP.
 *
 * Chaque test repart d'une société neuve. Captures en thème clair, dans `KESH_E2E_CAPTURES_DIR` s'il
 * est posé, sinon dans la sortie du test.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import path from 'path';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
	createUser,
	USER_PASSWORD,
	rentInvoicesViaApi,
	todayInZurich,
	wiredBankAccountViaApi
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { reglerLoyersEtBaux } from './helpers/menu';

const AUJOURDHUI = todayInZurich();
/** Le mois `n` mois avant celui du jour (`AAAA-MM`) : la veille du 1er tombe toujours dans le précédent. */
function moisAvant(n: number): string {
	let mois = AUJOURDHUI.slice(0, 7);
	for (let i = 0; i < n; i += 1) mois = ajouterJoursIso(`${mois}-01`, -1).slice(0, 7);
	return mois;
}
/** Le premier jour d'un mois, tel que l'écran l'écrit. */
const premier = (mois: string) => `01.${mois.slice(5)}.${mois.slice(0, 4)}`;

let ctx: APIRequestContext;
let bankAccountId: number;
/** Deux crédits identiques du même jour passeraient pour un doublon : chacun porte son rang. */
let virements = 0;

test.beforeEach(async ({ page }) => {
	await seedTestState('with-company');
	await page.emulateMedia({ colorScheme: 'light' });
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	ctx = await authedApiContext(page);
	await reglerLoyersEtBaux(ctx, true);
	bankAccountId = await wiredBankAccountViaApi(page, 'CH4431999123000889012');
});

test.afterEach(async ({ page }) => {
	await disposeContextSafe(ctx);
	await clearAuthStorage(page);
});

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	await page.screenshot({
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
	});
}

/** Un loyer de 1500.00 par mois de `mois`, au nom de `locataire`. */
async function loyers(page: Page, locataire: string, mois: string[]) {
	const contactId = await createContactWithAddressViaApi(page, locataire);
	return { contactId, factures: await rentInvoicesViaApi(ctx, contactId, '1500.00', mois) };
}

/** Un crédit du jour ; rend l'identifiant de sa transaction. */
async function credit(amount: string, counterpartyName: string): Promise<number> {
	const { txId } = await createManualCreditStatementViaApi(ctx, {
		bankAccountId,
		bookingDate: AUJOURDHUI,
		amount,
		counterpartyName,
		details: `Virement ${(virements += 1)}`,
	});
	return txId;
}

async function reste(invoiceId: number): Promise<number> {
	return Number(((await (await ctx.get(`/api/v1/invoices/${invoiceId}`)).json()) as { amountDue: string }).amountDue);
}

const ligne = (page: Page, tx: number) =>
	page.locator(`[data-testid="reconciliation-row"][data-tx-id="${tx}"]`);

async function ouvrirListe(page: Page, tx: number): Promise<void> {
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	await expect(ligne(page, tx)).toBeVisible({ timeout: 10000 });
}

test('quatre mois de retard, deux versements : le plus ancien et le mois choisi, les autres restent dus', async ({
	page,
}, testInfo) => {
	const mois = [3, 2, 1, 0].map(moisAvant);
	const { factures } = await loyers(page, 'Alix Perret', mois);
	const arriere = await credit('1500.00', 'Alix Perret');
	const courant = await credit('1500.00', 'Alix Perret');

	await ouvrirListe(page, arriere);
	const accepter = page.getByTestId('reconciliation-accept-btn');
	for (const tx of [arriere, courant]) {
		const l = ligne(page, tx);
		await expect(l.locator(`[data-testid="candidate-top-1"][data-invoice-id="${factures[0].id}"]`)).toBeVisible();
		await expect(l.getByTestId('proposal-rent-settles')).toContainText(premier(mois[0]));
		await expect(l.getByTestId('proposal-rent-overdue').getByRole('listitem')).toHaveCount(3);
		await l.getByTestId('tx-checkbox').check();
	}
	await ligne(page, courant).scrollIntoViewIfNeeded();
	await expect(accepter).toBeDisabled();
	await expect(page.getByTestId('reconciliation-rent-same-twice')).toContainText(premier(mois[0]));
	await capture(page, testInfo, '116-2b-deux-lignes-meme-loyer');

	await ligne(page, courant).getByTestId('proposal-rent-choose-other').click();
	const panneau = page.getByTestId('invoice-choice-panel');
	await expect(panneau.getByRole('radio')).toHaveCount(4);
	await expect(panneau.locator(`input[value="${factures[0].id}"]`)).toBeChecked();
	await capture(page, testInfo, '116-2b-choix-facultatif-ouvert');
	await panneau.locator(`input[value="${factures[3].id}"]`).check();
	await panneau.getByTestId('invoice-choice-confirm').click();
	await expect(ligne(page, courant).getByTestId('proposal-rent-settles')).toContainText(premier(mois[3]));
	await expect(ligne(page, courant).getByTestId('proposal-rent-overdue')).toContainText(premier(mois[0]));
	await expect(page.getByTestId('reconciliation-rent-same-twice')).toHaveCount(0);
	await capture(page, testInfo, '116-2b-deux-lignes-deux-loyers');

	await accepter.click();
	await expect(ligne(page, arriere)).toHaveCount(0, { timeout: 15000 });
	await expect(ligne(page, courant)).toHaveCount(0);
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
	expect(await Promise.all(factures.map((f) => reste(f.id)))).toEqual([0, 1500, 1500, 0]);
});

test('neuf mois dus, un paiement partiel : le reste du mois visé, six mois nommés, les autres comptés', async ({
	page,
}, testInfo) => {
	const mois = [8, 7, 6, 5, 4, 3, 2, 1, 0].map(moisAvant);
	await loyers(page, 'Alix Perret', mois);
	const tx = await credit('1400.00', 'Alix Perret');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	await expect(l.getByTestId('proposal-rent-settles')).toContainText('réglera une partie du loyer');
	const restants = l.getByTestId('proposal-rent-overdue').getByRole('listitem');
	await expect(restants).toHaveCount(6);
	await expect(restants.first()).toContainText(premier(mois[0]));
	await expect(restants.first()).toContainText('100.00');
	await expect(l.getByTestId('proposal-rent-more')).toContainText('Autres loyers dus : 3');
	await l.scrollIntoViewIfNeeded();
	await capture(page, testInfo, '116-2b-partiel-plus-de-six-mois');
});

test('rôle Consultation : les mois se lisent, sans bouton ni invitation à choisir', async ({ page }, testInfo) => {
	await loyers(page, 'Alix Perret', [1, 0].map(moisAvant));
	const tx = await credit('1500.00', 'Alix Perret');
	await clearAuthStorage(page);
	const lecteur = await createUser(page, 'Consultation');
	await page.goto('/login');
	await page.fill('#username', lecteur);
	await page.fill('#password', USER_PASSWORD);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	await expect(l.getByTestId('proposal-rent-overdue').getByRole('listitem')).toHaveCount(1);
	await expect(l.getByTestId('proposal-rent-choose-other')).toHaveCount(0);
	await expect(l.getByTestId('proposal-rent-imputation')).not.toContainText('choisissez-le');
	await capture(page, testInfo, '116-2b-consultation');
});
