/**
 * Story 116-5 (#223) — le numéro de facture dans la communication d'un virement.
 *
 * Deux factures du même client, du même montant et du même jour : sans indice, l'ordre
 * d'imputation propose la première. La communication cite la seconde, tout à la fin d'un texte
 * long : c'est elle qui est proposée, puis réglée par « Accepter ». La communication s'affiche
 * coupée à deux lignes et se déplie au clavier ; une communication courte s'affiche sans bouton,
 * une communication absente n'affiche rien.
 *
 * Montants uniques à chaque exécution (tirés de l'horloge). Captures en thème clair, dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du test.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type Page, type TestInfo } from '@playwright/test';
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
	createManualCreditStatementViaApi as creditStatement,
	settleByApi,
	invoiceVersionViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';
import { syntheticCamtStatement } from './helpers/camt-synthetic';
import { tabJusqua } from './helpers/clavier';

const TEST_IBAN = 'CH4431999123000889012';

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

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

test('la facture citée dans la communication est proposée et réglée ; la communication se lit au clavier', async ({
	page,
}, testInfo) => {
	await page.emulateMedia({ colorScheme: 'light' });
	await login(page);
	const unique = `${Date.now()}`;
	const today = todayInZurich();
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const contactId = await createContactWithAddressViaApi(page, `Locataire ${unique}`);
	const ctx = await authedApiContext(page);
	const imports: number[] = [];
	const unpaid: Array<{ id: number; total: string }> = [];
	try {
		// Un multiple de 5 centimes : sans cela, la validation demande un compte d'arrondi.
		const price = ((2000 + (Date.now() % 1800)) / 20).toFixed(2);
		const first = await clientInvoice(ctx, contactId, price, today);
		unpaid.push(first);
		const cited = await clientInvoice(ctx, contactId, price, today);
		unpaid.push(cited);
		expect(first.total).toBe(cited.total);

		const long = `${'Loyer du mois et acompte de charges, appartement du deuxième étage. '.repeat(3)}Facture ${cited.number}`;
		const short = `Merci ${unique}`;
		const txs: number[] = [];
		for (const [details, amount] of [
			[long, cited.total],
			[short, '7001.35'],
		]) {
			const { importId, txId } = await creditStatement(ctx, {
				bankAccountId,
				bookingDate: today,
				amount,
				counterpartyName: `Payeur ${unique}`,
				details,
			});
			imports.push(importId);
			txs.push(txId);
		}
		// La saisie manuelle exige une communication : l'absente vient d'un relevé CAMT.
		const bare = syntheticCamtStatement(1, unique, { tag: 'MSG', name: 'Payeur' })
			.replace(/<Ustrd>.*?<\/Ustrd>/, '')
			.replace(/<AddtlNtryInf>.*?<\/AddtlNtryInf>/, '');
		const imported = await ctx.post('/api/v1/bank-imports', {
			multipart: {
				bankAccountId: bankAccountId.toString(),
				file: {
					name: `sans-communication-${unique}.xml`,
					mimeType: 'application/xml',
					buffer: Buffer.from(bare, 'utf8'),
				},
				confirmBalanceMismatch: 'true',
				confirmDuplicateFile: 'true',
			},
		});
		expect(imported.status(), await imported.text()).toBe(201);
		const importId = ((await imported.json()) as { id: number }).id;
		imports.push(importId);
		const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
			transactions: Array<{ id: number }>;
		};
		txs.push(detail.transactions[0].id);

		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		const row = (tx: number) =>
			page.locator(`[data-testid="reconciliation-row"][data-tx-id="${tx}"]`);
		await expect(
			row(txs[0]).locator(`[data-testid="candidate-top-1"][data-invoice-id="${cited.id}"]`),
		).toBeVisible({ timeout: 10000 });

		const details = row(txs[0]).getByTestId('transaction-details');
		await expect(details).toHaveAttribute('aria-expanded', 'false');
		await expect(details).toContainText(cited.number);
		const folded = (await details.boundingBox())!.height;
		await expect(row(txs[1]).getByTestId('transaction-details')).toContainText(short);
		await expect(row(txs[1]).getByTestId('transaction-details')).not.toHaveAttribute('aria-expanded');
		await expect(row(txs[2]).getByTestId('transaction-counterparty')).toBeVisible();
		await expect(row(txs[2]).getByTestId('transaction-details')).toHaveCount(0);
		await row(txs[0]).scrollIntoViewIfNeeded();
		await page.screenshot({ path: capturePath(testInfo, 'communication-repliee'), fullPage: true });

		await tabJusqua(page, details);
		await page.keyboard.press('Enter');
		await expect(details).toHaveAttribute('aria-expanded', 'true');
		await expect(details).toBeFocused();
		expect((await details.boundingBox())!.height).toBeGreaterThan(folded);
		await page.screenshot({ path: capturePath(testInfo, 'communication-depliee'), fullPage: true });

		await row(txs[0]).getByTestId('tx-checkbox').check();
		await page.getByTestId('reconciliation-accept-btn').click();
		await expect(row(txs[0])).toHaveCount(0);
		await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
		const due = async (id: number) =>
			Number(((await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { amountDue: string }).amountDue);
		expect(await due(cited.id)).toBe(0);
		expect(await due(first.id)).toBe(Number(first.total));
	} finally {
		// Base E2E partagée : les factures restées dues se règlent, les relevés non rapprochés
		// se suppriment (409 pour celui du parcours réussi, toléré).
		for (const { id } of unpaid) {
			const inv = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { amountDue: string };
			if (Number(inv.amountDue) > 0) {
				await settleByApi(ctx, id, inv.amountDue, await invoiceVersionViaApi(ctx, id));
			}
		}
		for (const id of imports) await ctx.delete(`/api/v1/bank-imports/${id}`);
		await disposeContextSafe(ctx);
	}
});
