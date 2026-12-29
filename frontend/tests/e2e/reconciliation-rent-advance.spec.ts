/**
 * Story 116-1 (#223) — un loyer payé d'avance : la facture du 1er, sans TVA, se propose au
 * paiement reçu quatre jours plus tôt, et « Accepter » la solde à la date du paiement. Une
 * facture ordinaire du même jour n'est pas proposée. Sur la fiche, le dialogue de règlement
 * nomme le premier jour admis et refuse le jour d'avant.
 *
 * Le mois est le mois courant : le paiement est toujours passé. Captures en thème clair, dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du test.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import path from 'path';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	clientInvoice,
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { reglerLoyersEtBaux } from './helpers/menu';

const PREMIER = `${todayInZurich().slice(0, 7)}-01`;
/** Le premier jour du mois précédent : la borne d'un loyer du 1er. */
const BORNE = `${ajouterJoursIso(PREMIER, -1).slice(0, 7)}-01`;

const suisse = (iso: string) => iso.split('-').reverse().join('.');

let ctx: APIRequestContext;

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

async function poster<T>(chemin: string, data: Record<string, unknown>): Promise<T> {
	const res = await ctx.post(chemin, { data });
	expect(res.ok(), `${chemin} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as T;
}

/** La facture de loyer du 1er du mois, préparée depuis une fiche de bail et validée. */
async function loyerDuMois(contactId: number, montant: string): Promise<number> {
	const compte = await poster<{ id: number }>('/api/v1/accounts', {
		number: 'R3600',
		name: 'Produits des loyers',
		accountType: 'Revenue',
	});
	const immeuble = await poster<{ id: number }>('/api/v1/buildings', {
		name: 'Rue du Lac 12',
		address: null,
	});
	const objet = await poster<{ id: number }>(`/api/v1/buildings/${immeuble.id}/units`, {
		label: 'Studio 3',
		usage: 'dwelling',
	});
	await poster('/api/v1/leases', {
		contactId,
		unitId: objet.id,
		rentAccountId: compte.id,
		startDate: PREMIER,
		amounts: [{ validFrom: PREMIER, rentAmount: montant }],
	});
	const lot = await poster<{ accepted: Array<{ invoiceId: number }> }>(
		'/api/v1/leases/invoices/prepare',
		{ month: PREMIER.slice(0, 7) },
	);
	const { invoiceId } = lot.accepted[0];
	await poster(`/api/v1/invoices/${invoiceId}/validate`, {});
	return invoiceId;
}

test('le loyer du 1er est proposé pour un paiement reçu quatre jours plus tôt, puis réglé', async ({
	page,
}, testInfo) => {
	const paiement = ajouterJoursIso(PREMIER, -4);
	const bankAccountId = await wiredBankAccountViaApi(page, 'CH4431999123000889012');
	const contactId = await createContactWithAddressViaApi(page, 'Alix Perret');
	const loyer = await loyerDuMois(contactId, '1500.00');
	const ordinaire = await clientInvoice(ctx, contactId, '1480.00', PREMIER);
	const releve = async (amount: string) =>
		(
			await createManualCreditStatementViaApi(ctx, {
				bankAccountId,
				bookingDate: paiement,
				amount,
				counterpartyName: 'Alix Perret',
				details: 'Loyer',
			})
		).txId;
	const txLoyer = await releve('1500.00');
	const txOrdinaire = await releve('1480.00');

	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	const ligne = (tx: number) =>
		page.locator(`[data-testid="reconciliation-row"][data-tx-id="${tx}"]`);
	await expect(
		ligne(txLoyer).locator(`[data-testid="candidate-top-1"][data-invoice-id="${loyer}"]`),
	).toBeVisible({ timeout: 10000 });
	await expect(ligne(txOrdinaire)).toBeVisible();
	await expect(
		ligne(txOrdinaire).getByTestId('candidate-top-1'),
		'une facture ordinaire garde un jour',
	).toHaveCount(0);
	await ligne(txLoyer).scrollIntoViewIfNeeded();
	await capture(page, testInfo, 'rapprochement-loyer-a-venir');

	await ligne(txLoyer).getByTestId('tx-checkbox').check();
	await page.getByTestId('reconciliation-accept-btn').click();
	await expect(ligne(txLoyer)).toHaveCount(0);
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);

	const reglements = (await (
		await ctx.get(`/api/v1/invoices/${loyer}/settlements`)
	).json()) as unknown;
	expect(JSON.stringify(reglements), 'réglé à la date du paiement').toContain(paiement);
	const reste = async (id: number) =>
		Number(((await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { amountDue: string }).amountDue);
	expect(await reste(loyer)).toBe(0);
	expect(await reste(ordinaire.id)).toBe(1480);
});

test('la fiche dit le premier jour admis d’un loyer, et refuse le jour d’avant', async ({
	page,
}, testInfo) => {
	await wiredBankAccountViaApi(page, 'CH4431999123000889012');
	const contactId = await createContactWithAddressViaApi(page, 'Alix Perret');
	const loyer = await loyerDuMois(contactId, '1500.00');
	const ordinaire = await clientInvoice(ctx, contactId, '1480.00', PREMIER);
	const date = page.locator('#settle-date');

	await page.goto(`/invoices/${loyer}`);
	await page.getByTestId('settle-open').click();
	await expect(page.getByTestId('settle-rent-advance')).toContainText(suisse(BORNE));
	await expect(date).toHaveAttribute('min', BORNE);
	await date.fill(BORNE);
	await expect(page.getByTestId('settle-confirm')).toBeEnabled();
	await capture(page, testInfo, 'reglement-loyer');
	await date.fill(ajouterJoursIso(BORNE, -1));
	await expect(page.locator('#settle-client-error')).toContainText(suisse(BORNE));
	await expect(page.getByTestId('settle-confirm')).toBeDisabled();
	await capture(page, testInfo, 'reglement-loyer-trop-tot');
	await date.fill(BORNE);
	await page.getByTestId('settle-confirm').click();
	await expect(date).toHaveCount(0);

	await page.goto(`/invoices/${ordinaire.id}`);
	await page.getByTestId('settle-open').click();
	await expect(date).toHaveAttribute('min', PREMIER);
	await expect(page.getByTestId('settle-rent-advance')).toHaveCount(0);
	await capture(page, testInfo, 'reglement-facture-ordinaire');
	await date.fill(ajouterJoursIso(PREMIER, -1));
	await expect(page.locator('#settle-client-error')).toContainText(/\S/);
	await expect(page.getByTestId('settle-confirm')).toBeDisabled();
});
