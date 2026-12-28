/**
 * Story 101-9c (#2050, T8) — la liste des propositions : une ligne à écart porte la marque
 * « Écart à traiter », bloque « Accepter » tant qu'elle est cochée et non traitée, se traite dans
 * un panneau sous la ligne, puis s'accepte : la facture est soldée (compte d'arrondi) ou payée puis
 * soldée en perte (seuil porté à 0).
 *
 * C'est le seul test qui voit `unpaidReminderFees` des propositions et le corps
 * `invoice_group` d'une ligne traitée traverser la frontière HTTP (`CLAUDE.md`, § *E2E*).
 *
 * ⚠️ **Montants et contreparties UNIQUES à chaque exécution** (tirés de l'horloge) ; les réglages
 * touchés (comptes désignés, seuil) sont restaurés en `afterEach`.
 *
 * Captures en thème clair, dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du test.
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
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi as creditStatement,
	expenseAccount,
	feeAccountAndSeededFees,
	overdueDate,
	setDesignatedAccountsViaApi,
	sumCents,
	todayInZurich,
	wiredBankAccountViaApi,
	type DesignatedAccounts,
	type PlanAccount as Account,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

const TEST_IBAN = 'CH4431999123000889012';

test.describe.configure({ mode: 'serial' });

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

/** Un prix unique, de 100.00 à 189.99, décalé de `offset` francs. */
function uniquePrice(offset: number): string {
	return ((10000 + offset * 100 + (Date.now() % 9000)) / 100).toFixed(2);
}

/** Une facture client validée sans TVA, de `price`, datée `date` ; son id et son numéro. */
async function invoice(
	ctx: APIRequestContext,
	contactId: number,
	price: string,
	date = todayInZurich(),
): Promise<{ id: number; number: string }> {
	const created = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: date,
			paymentTerms: '30 jours net',
			lines: [{ description: 'Prestation 101-9c', quantity: '1', unitPrice: price, vatRate: '0.00' }],
		},
	});
	expect(created.ok(), `facture : ${created.status()} ${await created.text()}`).toBeTruthy();
	const { id } = (await created.json()) as { id: number };
	const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
	expect(validated.ok(), `validation : ${validated.status()}`).toBeTruthy();
	return { id, number: ((await validated.json()) as { invoiceNumber: string }).invoiceNumber };
}

/** Un crédit du relevé, la référence au numéro de la facture (comme une proposition réelle). */
async function credit(
	ctx: APIRequestContext,
	bankAccountId: number,
	amount: string,
	counterpartyName: string,
	number: string,
): Promise<{ importId: number; txId: number }> {
	return creditStatement(ctx, {
		bankAccountId,
		bookingDate: todayInZurich(),
		amount,
		counterpartyName,
		details: `Facture ${number}`,
	});
}

async function amountDue(ctx: APIRequestContext, invoiceId: number): Promise<number> {
	return Number(((await (await ctx.get(`/api/v1/invoices/${invoiceId}`)).json()) as { amountDue: string }).amountDue);
}

function row(page: Page, txId: number) {
	return page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
}

async function openList(page: Page, bankAccountId: number, txId: number): Promise<void> {
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	await expect(row(page, txId)).toBeVisible({ timeout: 10000 });
}

test.describe('Les lignes à écart de la liste des propositions (Story 101-9c, #2050)', () => {
	let before: DesignatedAccounts | null = null;
	let fees: Account;
	let rounding: Account;
	let badDebt: Account;

	test.beforeEach(async ({ page }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			fees = await expenseAccount(ctx, 'Frais bancaires 101-9c');
			rounding = await expenseAccount(ctx, 'Différences d’arrondi 101-9c');
			badDebt = await expenseAccount(ctx, 'Pertes sur créances 101-9c');
		} finally {
			await disposeContextSafe(ctx);
		}
		before = await setDesignatedAccountsViaApi(page, {
			defaultRoundingAccountId: rounding.id,
			defaultBankFeesAccountId: fees.id,
			defaultBadDebtAccountId: badDebt.id,
			differenceRoundingThreshold: '0.05',
			roundTo5Centimes: false,
		});
	});

	test.afterEach(async ({ page }) => {
		if (before) {
			await login(page);
			await setDesignatedAccountsViaApi(page, before);
			before = null;
		}
	});

	test('(a, b, c) marque, blocage, panneau, puis la facture soldée au compte d’arrondi', async ({
		page,
	}, testInfo) => {
		const unique = `${Date.now()}`;
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		const imports: number[] = [];
		try {
			await feeAccountAndSeededFees(ctx);
			const who = `Client 9c ${unique}`;
			const contactId = await createContactWithAddressViaApi(page, who);
			const pa = uniquePrice(0);
			const pb = uniquePrice(100);
			const pc = uniquePrice(200);
			const a = await invoice(ctx, contactId, pa);
			const b = await invoice(ctx, contactId, pb);
			// La facture C, échue, porte un rappel de niveau 2 (20.00 de frais non encaissés).
			const c = await invoice(ctx, contactId, pc, overdueDate());
			const reminder = await ctx.post(`/api/v1/invoices/${c.id}/reminders/manual`, {
				data: { levelNumber: 2, sentAt: `${ajouterJoursIso(todayInZurich(), -1)}T12:00:00`, note: null },
			});
			expect(reminder.ok(), `rappel : ${reminder.status()} ${await reminder.text()}`).toBeTruthy();

			const t1 = await credit(ctx, bankAccountId, ((sumCents(pa) - 3) / 100).toFixed(2), who, a.number);
			const t2 = await credit(ctx, bankAccountId, pb, who, b.number);
			const t3 = await credit(ctx, bankAccountId, ((sumCents(pc) + 2000) / 100).toFixed(2), who, c.number);
			imports.push(t1.importId, t2.importId, t3.importId);

			// (a) la marque : la ligne à écart seule ; ni l'exacte, ni « reste dû + frais exacts ».
			await openList(page, bankAccountId, t1.txId);
			await expect(row(page, t3.txId)).toBeVisible();
			await expect(row(page, t1.txId).getByTestId('proposal-gap-mark')).toBeVisible();
			await expect(row(page, t1.txId).getByTestId('proposal-gap-notice')).toHaveText(
				`${((sumCents(pa) - 3) / 100).toFixed(2)} payé pour ${pa} dû (écart de 0.03).`,
			);
			await expect(row(page, t2.txId).getByTestId('proposal-gap-mark')).toHaveCount(0);
			await expect(row(page, t3.txId).getByTestId('proposal-gap-mark')).toHaveCount(0);
			await page.getByTestId('reconciliation-table').screenshot({ path: capturePath(testInfo, '101-9c-a-marque') });

			// (b) cochées ensemble : Accepter grisé, la phrase, aucun appel.
			let accepts = 0;
			page.on('request', (r) => {
				if (r.url().includes('/api/v1/reconciliation/accept')) accepts += 1;
			});
			await row(page, t1.txId).getByTestId('tx-checkbox').check();
			await row(page, t2.txId).getByTestId('tx-checkbox').check();
			const accept = page.getByTestId('reconciliation-accept-btn');
			await expect(accept).toBeDisabled();
			await expect(page.getByTestId('reconciliation-gap-accept-blocked')).toHaveText(
				'1 ligne cochée porte « Écart à traiter » : traitez-la (« Traiter l’écart ») si le panneau le permet, sinon décochez-la, avant d’accepter.',
			);
			await page.screenshot({ path: capturePath(testInfo, '101-9c-b-accepter-bloque'), fullPage: true });
			await row(page, t1.txId).getByTestId('tx-checkbox').uncheck();
			await expect(accept).toBeEnabled();
			await accept.click();
			await expect(row(page, t2.txId)).toHaveCount(0, { timeout: 15000 });
			expect(accepts).toBe(1);
			expect(await amountDue(ctx, b.id)).toBe(0);
			await expect(row(page, t1.txId).getByTestId('proposal-gap-mark')).toBeVisible();

			// (c) le panneau : compte d'arrondi proposé ; Annuler garde la marque ; Confirmer la retire.
			await row(page, t1.txId).getByTestId('proposal-gap-treat').click();
			const panel = page.getByTestId('gap-panel');
			await expect(panel.locator('input[aria-autocomplete="list"]')).toHaveValue(
				`${rounding.number} — ${rounding.name}`,
			);
			await expect(panel.locator('input[aria-autocomplete="list"]')).toHaveAccessibleDescription(
				'Compte proposé par Kesh ; vous pouvez le changer.',
			);
			await panel.screenshot({ path: capturePath(testInfo, '101-9c-c-panneau-compte') });
			await panel.getByTestId('gap-panel-cancel').click();
			await expect(panel).toHaveCount(0);
			await expect(row(page, t1.txId).getByTestId('proposal-gap-mark')).toBeVisible();
			await row(page, t1.txId).getByTestId('proposal-gap-treat').click();
			await page.getByTestId('gap-panel-confirm').click();
			await expect(row(page, t1.txId).getByTestId('proposal-gap-mark')).toHaveCount(0);
			await expect(row(page, t1.txId).getByTestId('proposal-gap-treated')).toContainText(
				`Écart de 0.03 au compte ${rounding.number}`,
			);
			await page.getByTestId('reconciliation-table').screenshot({ path: capturePath(testInfo, '101-9c-c-ligne-traitee') });
			expect(accepts).toBe(1);

			const bodies: unknown[] = [];
			page.on('request', (r) => {
				if (r.url().includes('/api/v1/reconciliation/accept')) bodies.push(r.postDataJSON());
			});
			await row(page, t1.txId).getByTestId('tx-checkbox').check();
			await expect(accept).toBeEnabled();
			await accept.click();
			await expect(row(page, t1.txId)).toHaveCount(0, { timeout: 15000 });
			expect(bodies).toEqual([
				{
					bankAccountId,
					proposals: [
						{ type: 'invoice_group', bankTransactionId: t1.txId, invoiceIds: [a.id], differenceAccountId: rounding.id },
					],
				},
			]);
			expect(await amountDue(ctx, a.id)).toBe(0);
			const detail = (await (await ctx.get(`/api/v1/bank-imports/${t1.importId}`)).json()) as {
				transactions: Array<{ matchedEntryId: number | null }>;
			};
			const entryId = detail.transactions[0].matchedEntryId;
			expect(entryId, 'transaction rapprochée').not.toBeNull();
			const entry = (await (await ctx.get(`/api/v1/journal-entries/${entryId}`)).json()) as {
				lines: Array<{ accountId: number; debit: string; credit: string }>;
			};
			const onRounding = entry.lines
				.filter((l) => l.accountId === rounding.id)
				.reduce((t, l) => t + Number(l.debit) - Number(l.credit), 0);
			expect(onRounding.toFixed(2)).toBe('0.03');
		} finally {
			for (const id of imports) await ctx.delete(`/api/v1/bank-imports/${id}`);
			await disposeContextSafe(ctx);
		}
	});

	test('(d) seuil porté à 0 : la ligne traitée en perte, payée puis soldée', async ({ page }, testInfo) => {
		await setDesignatedAccountsViaApi(page, { differenceRoundingThreshold: '0.00' });
		const unique = `${Date.now()}`;
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		try {
			const who = `Client perte 9c ${unique}`;
			const contactId = await createContactWithAddressViaApi(page, who);
			const pd = uniquePrice(300);
			const d = await invoice(ctx, contactId, pd);
			const paid = ((sumCents(pd) - 4) / 100).toFixed(2);
			const t = await credit(ctx, bankAccountId, paid, who, d.number);

			await openList(page, bankAccountId, t.txId);
			await row(page, t.txId).getByTestId('proposal-gap-treat').click();
			const panel = page.getByTestId('gap-panel');
			await expect(panel.getByTestId('gap-panel-loss')).toContainText(
				`La facture sera soldée : 0.04 en perte sur débiteur, au compte ${badDebt.number}`,
			);
			await expect(panel.locator('input[aria-autocomplete="list"]')).toHaveCount(0);
			await panel.screenshot({ path: capturePath(testInfo, '101-9c-d-panneau-perte') });
			await panel.getByTestId('gap-panel-confirm').click();
			await expect(row(page, t.txId).getByTestId('proposal-gap-treated')).toHaveText(
				'Écart de 0.04 en perte sur débiteur.',
			);
			await row(page, t.txId).getByTestId('tx-checkbox').check();
			await page.getByTestId('reconciliation-accept-btn').click();
			await expect(row(page, t.txId)).toHaveCount(0, { timeout: 15000 });
			await expect(page.getByTestId('reconciliation-loss-failed-item')).toHaveCount(0);

			expect(await amountDue(ctx, d.id)).toBe(0);
			const settlements = (await (await ctx.get(`/api/v1/invoices/${d.id}/settlements`)).json()) as Array<{
				settlementType: string;
				writeOffNature: string | null;
				amount: string;
				settledOn: string;
			}>;
			expect(settlements.map((x) => x.settlementType).sort()).toEqual(['bank_transfer', 'write_off']);
			const writeOff = settlements.find((x) => x.settlementType === 'write_off')!;
			expect(writeOff.writeOffNature).toBe('bad_debt');
			expect(Number(writeOff.amount)).toBe(0.04);
			expect(writeOff.settledOn).toBe(settlements.find((x) => x.settlementType === 'bank_transfer')!.settledOn);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('(e) une ligne traitée, la page rechargée : la marque revient, rien n’est enregistré', async ({
		page,
	}) => {
		const unique = `${Date.now()}`;
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		let importId = 0;
		try {
			const who = `Client recharge 9c ${unique}`;
			const contactId = await createContactWithAddressViaApi(page, who);
			const pe = uniquePrice(400);
			const e = await invoice(ctx, contactId, pe);
			const t = await credit(ctx, bankAccountId, ((sumCents(pe) - 2) / 100).toFixed(2), who, e.number);
			importId = t.importId;

			await openList(page, bankAccountId, t.txId);
			await row(page, t.txId).getByTestId('proposal-gap-treat').click();
			await page.getByTestId('gap-panel-confirm').click();
			await expect(row(page, t.txId).getByTestId('proposal-gap-treated')).toBeVisible();
			await page.reload();
			await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
			await expect(row(page, t.txId).getByTestId('proposal-gap-mark')).toBeVisible({ timeout: 10000 });
			expect(await amountDue(ctx, e.id)).toBe(Number(pe));
		} finally {
			if (importId) await ctx.delete(`/api/v1/bank-imports/${importId}`);
			await disposeContextSafe(ctx);
		}
	});
});
