/**
 * Story 116-2b (#223) — l'ancien et le nouveau locataire : un paiement inconnu peut régler deux loyers,
 * Kesh demande lequel et ne solde que le choisi. Puis un loyer face à une facture ordinaire, et un vieux
 * loyer au payeur inconnu, à confirmer.
 * Story 116-2c : un loyer payé par un autre client, à confirmer ; noté au bail, il ne l'est plus.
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
	clientInvoice,
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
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
		// Les transitions finies : un bouton qui vient de s'activer paraîtrait encore pâle.
		animations: 'disabled',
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

test('ancien et nouveau locataire : rien n’est proposé, le bailleur choisit, l’autre loyer reste dû', async ({
	page,
}, testInfo) => {
	const ancien = await loyers(page, 'Alix Perret', [moisAvant(1)]);
	const nouveau = await loyers(page, 'Boris Savoy', [moisAvant(0)]);
	const tx = await credit('1500.00', 'Fondation Exemple');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	const accepter = page.getByTestId('reconciliation-accept-btn');
	await expect(l.getByTestId('proposal-review-reason')).toContainText('Plusieurs factures peuvent correspondre');
	await expect(l.getByTestId('candidate-top-1')).toHaveCount(0);
	await expect(l.getByTestId('proposal-rent-summary')).toHaveCount(0);
	await l.getByTestId('tx-checkbox').check();
	await expect(accepter).toBeDisabled();
	await capture(page, testInfo, '116-2b-choix-obligatoire-avant');

	await l.getByTestId('proposal-review-choose').click();
	const panneau = page.getByTestId('invoice-choice-panel');
	const options = panneau.getByRole('radio');
	await expect(options).toHaveCount(2);
	for (const option of await options.all()) await expect(option).not.toBeChecked();
	await expect(panneau).toContainText(`loyer du ${premier(moisAvant(1))}`);
	await expect(panneau).toContainText('Studio 3');
	await capture(page, testInfo, '116-2b-choix-obligatoire-liste');
	await panneau.locator(`input[value="${nouveau.factures[0].id}"]`).check();
	await panneau.getByTestId('invoice-choice-confirm').click();
	await expect(l.locator(`[data-testid="candidate-top-1"][data-invoice-id="${nouveau.factures[0].id}"]`)).toBeVisible();
	await capture(page, testInfo, '116-2b-choix-obligatoire-apres');

	await accepter.click();
	await expect(l).toHaveCount(0, { timeout: 15000 });
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
	expect(await reste(nouveau.factures[0].id)).toBe(0);
	expect(await reste(ancien.factures[0].id)).toBe(1500);
});

test('un loyer et une facture ordinaire du même locataire, au même montant : choix obligatoire', async ({
	page,
}, testInfo) => {
	const { contactId, factures } = await loyers(page, 'Alix Perret', [moisAvant(0)]);
	const ordinaire = await clientInvoice(ctx, contactId, '1500.00', AUJOURDHUI);
	const tx = await credit('1500.00', 'Alix Perret');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	await l.getByTestId('proposal-review-choose').click();
	const panneau = page.getByTestId('invoice-choice-panel');
	for (const id of [factures[0].id, ordinaire.id]) {
		await expect(panneau.locator(`input[value="${id}"]`)).not.toBeChecked();
	}
	await capture(page, testInfo, '116-2b-loyer-et-facture-ordinaire');
});

test('un loyer échu depuis plus de 30 jours, payeur inconnu : confirmé, puis accepté', async ({ page }, testInfo) => {
	const { factures } = await loyers(page, 'Alix Perret', [moisAvant(4)]);
	const tx = await credit('1500.00', 'Fondation Exemple');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	const accepter = page.getByTestId('reconciliation-accept-btn');
	await expect(l.getByTestId('proposal-review-reason')).toContainText(
		// `createContactWithAddressViaApi` donne le prénom « Pia » à une `Personne`.
		'Banque : Fondation Exemple. Client : Pia Alix Perret.',
	);
	await l.getByTestId('tx-checkbox').check();
	await expect(accepter).toBeDisabled();
	await capture(page, testInfo, '116-2b-vieux-loyer-a-confirmer');
	await l.getByTestId('proposal-review-confirm').check();
	await accepter.click();
	await expect(l).toHaveCount(0, { timeout: 15000 });
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
	expect(await reste(factures[0].id)).toBe(0);
});

/** Note `contactId` au bail de `locataire`, le contact du locataire (Story 116-3). */
async function noterAuBail(locataire: number, contactId: number): Promise<void> {
	const { items } = (await (await ctx.get('/api/v1/leases?limit=100')).json()) as {
		items: Array<{ id: number; contact: { id: number } }>;
	};
	const url = `/api/v1/leases/${items.find((b) => b.contact.id === locataire)!.id}`;
	const res = await ctx.put(url, {
		data: { ...(await (await ctx.get(url)).json()), parties: [{ contactId, role: 'spouse' }] },
	});
	expect(res.ok(), `${res.status()} ${await res.text()}`).toBeTruthy();
}

test('le loyer payé par un autre client : confirmé, puis accepté (Story 116-2c)', async ({ page }, testInfo) => {
	const { factures } = await loyers(page, 'Alix Perret', [moisAvant(0)]);
	await createContactWithAddressViaApi(page, 'Boris Savoy');
	const tx = await credit('1500.00', 'Savoy Pia Boris');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	const accepter = page.getByTestId('reconciliation-accept-btn');
	await expect(l.getByTestId('proposal-review-reason')).toHaveText(
		'Le nom du payeur, « Savoy Pia Boris », ressemble à celui de votre client Pia Boris Savoy, qui n’est pas noté dans ce bail. Ce loyer est dû par Pia Alix Perret.',
	);
	const confirmer = l.getByTestId('proposal-review-confirm');
	await expect(l.locator('label').filter({ has: page.getByTestId('proposal-review-confirm') })).toHaveText('Ce paiement règle bien ce loyer');
	await expect(confirmer).not.toBeChecked();
	await l.getByTestId('tx-checkbox').check();
	await expect(accepter).toBeDisabled();
	await capture(page, testInfo, '116-2c-autre-client-avant');
	await confirmer.check();
	await expect(accepter).toBeEnabled();
	await capture(page, testInfo, '116-2c-autre-client-apres');
	await accepter.click();
	await expect(l).toHaveCount(0, { timeout: 15000 });
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
	expect(await reste(factures[0].id)).toBe(0);
});

test('deux mois du même bail payés par un autre client, puis le conjoint noté au bail (Story 116-2c)', async ({
	page,
}, testInfo) => {
	const { contactId } = await loyers(page, 'Alix Perret', [moisAvant(1), moisAvant(0)]);
	const conjoint = await createContactWithAddressViaApi(page, 'Boris Savoy');
	const tx = await credit('1500.00', 'Savoy Pia Boris');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	await expect(l.getByTestId('proposal-review-confirm')).toBeVisible();
	await expect(l.getByTestId('proposal-review-other')).toHaveText('Choisir une autre facture');
	await capture(page, testInfo, '116-2c-deux-mois');

	await noterAuBail(contactId, conjoint);
	await ouvrirListe(page, tx);
	await expect(l.getByTestId('candidate-top-1')).toBeVisible();
	await expect(l.getByTestId('proposal-review-reason')).toHaveCount(0);
	await l.getByTestId('tx-checkbox').check();
	await expect(page.getByTestId('reconciliation-accept-btn')).toBeEnabled();
	await capture(page, testInfo, '116-2c-conjoint-au-bail');
});
