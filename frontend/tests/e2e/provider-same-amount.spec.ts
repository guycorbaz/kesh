/**
 * Story 110-4 (#1850, AC10) — la revue d'un prestataire signale d'une ligne à pastille bleue qu'un montant
 * identique est déjà comptabilisé sur un autre compte bancaire ; le bleu disparaît avec sa cause.
 *
 * Montage par l'API seule (patron de `reconciliation-already-booked-provider.spec.ts`) :
 * 1. un compte PayPal CHF et une banque **principale** de réception, chacun relié à son compte du
 *    plan (la contrepartie préremplie d'un retrait est le compte du plan de la banque principale) ;
 * 2. l'import du seul retrait `0TEST00000000007G` (1000 CHF, 28.02.2020) de la fixture fictive ;
 * 3. un relevé saisi à la main sur la banque : la réception de 1000.00 (01.03.2020), comptabilisée
 *    par la réconciliation générique (`POST /reconciliation/manual`) **avant** la revue.
 *
 * Le montage se fait en Admin, puis le parcours en **Comptable** (`createUser`, `api-fixtures.ts`) :
 * à l'écran, la revue PayPal porte la ligne et sa pastille (ciblées par `data-testid`, jamais par un
 * libellé traduit) ; la sortie du manuel se joue dans l'ordre : annuler le rapprochement de la
 * réception (par l'API, `…/cancel`), la revue ne porte plus la ligne ; accepter le retrait (par
 * l'API, pour lire l'écriture écrite) ; rattacher la réception à cette écriture (`…/link-entry`) ;
 * la revue n'a plus de proposition. Thème clair. Pré-requis : MariaDB up + KESH_TEST_MODE=true.
 */

import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

const FIXTURE = path.join(
	process.cwd(),
	'../crates/kesh-import/tests/fixtures/paypal-balance-affecting-fictif.csv',
);
const WITHDRAWAL_TX = '0TEST00000000007G';
const PAYPAL = 'PayPal 110-4';
const RECEPTION_IBAN = 'CH5604835012345678009';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function api<T>(
	ctx: APIRequestContext,
	method: 'get' | 'post',
	url: string,
	data?: unknown,
): Promise<T> {
	const res = await ctx[method](url, data === undefined ? undefined : { data });
	expect(res.ok(), `${method.toUpperCase()} ${url} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as T;
}

async function ensureAccount(
	ctx: APIRequestContext,
	number: string,
	name: string,
	accountType: string,
): Promise<number> {
	const accounts = await api<Array<{ id: number; number: string }>>(ctx, 'get', '/api/v1/accounts');
	const found = accounts.find((a) => a.number === number);
	if (found) return found.id;
	return (await api<{ id: number }>(ctx, 'post', '/api/v1/accounts', { number, name, accountType })).id;
}

function withdrawalCsv(): Buffer {
	const lines = readFileSync(FIXTURE, 'utf8').split(/\r?\n/);
	const row = lines.find((l) => l.includes(`"${WITHDRAWAL_TX}"`));
	expect(row, `ligne ${WITHDRAWAL_TX} de la fixture`).toBeTruthy();
	return Buffer.from(`${lines[0]}\n${row}\n`, 'utf8');
}

test('la revue PayPal signale un montant identique déjà comptabilisé, puis le bleu disparaît avec sa cause (#1850)', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let withdrawalTxId = 0;
	let receptionTxId = 0;
	let counterpartyAccountId = 0;
	try {
		const paypalLedger = await ensureAccount(ctx, '1098', 'PayPal CHF 110-4', 'Asset');
		const bankLedger = await ensureAccount(ctx, '1097', 'Banque de réception 110-4', 'Asset');
		const fee = await ensureAccount(ctx, '6947', 'Frais PayPal 110-4', 'Expense');
		const produit = await ensureAccount(ctx, '3947', 'Produits 110-4', 'Revenue');
		await api(ctx, 'post', '/api/v1/bank-accounts', {
			bankName: PAYPAL,
			journalAccountId: paypalLedger,
			paypal: { account: PAYPAL, feeAccountId: fee },
		});
		const bank = await api<{ id: number }>(ctx, 'post', '/api/v1/bank-accounts', {
			bankName: 'Banque de réception 110-4',
			iban: RECEPTION_IBAN,
			isPrimary: true,
			journalAccountId: bankLedger,
		});
		const imported = await ctx.post('/api/v1/paypal-imports', {
			multipart: {
				file: { name: 'paypal-retrait-110-4.csv', mimeType: 'text/csv', buffer: withdrawalCsv() },
				account: PAYPAL,
			},
		});
		expect(imported.status(), await imported.text()).toBe(201);

		const statement = await api<{ id: number }>(ctx, 'post', '/api/v1/bank-imports/manual', {
			bankAccountId: bank.id,
			periodFrom: '2020-03-01',
			periodTo: '2020-03-01',
			statementNumber: null,
			openingBalance: '0.00',
			closingBalance: '1000.00',
			lines: [
				{
					bookingDate: '2020-03-01',
					valueDate: '2020-03-01',
					details: 'Virement PayPal',
					counterpartyName: 'PayPal',
					reference: null,
					amount: '1000.00',
					direction: 'credit',
				},
			],
			confirmDuplicateFile: true,
			confirmDuplicateLines: true,
			confirmOpeningBalanceGap: true,
		});
		const detail = await api<{ transactions: Array<{ id: number }> }>(
			ctx,
			'get',
			`/api/v1/bank-imports/${statement.id}`,
		);
		receptionTxId = detail.transactions[0].id;
		await api(ctx, 'post', '/api/v1/reconciliation/manual', {
			bankAccountId: bank.id,
			bankTransactionId: receptionTxId,
			counterpartyAccountId: produit,
			description: 'Encaissement 110-4',
		});

		const years = await api<Array<{ id: number; startDate: string; endDate: string }>>(
			ctx,
			'get',
			'/api/v1/fiscal-years',
		);
		const year = years.find((y) => y.startDate <= '2020-02-28' && y.endDate >= '2020-02-28')!;
		const review = await api<{
			proposals: Array<{
				type: string;
				transaction: { id: number };
				counterpartyAccountId?: number | null;
			}>;
			sameAmountReceived: Array<{ proposedTransactionId: number; bankTransactionId: number }>;
		}>(ctx, 'get', `/api/v1/paypal/review?account=${encodeURIComponent(PAYPAL)}&fiscalYearId=${year.id}`);
		const withdrawal = review.proposals.find((p) => p.type === 'withdrawal')!;
		withdrawalTxId = withdrawal.transaction.id;
		counterpartyAccountId = withdrawal.counterpartyAccountId!;
		// La frontière HTTP : le champ traverse jusqu'ici.
		expect(review.sameAmountReceived.map((b) => b.proposedTransactionId)).toEqual([withdrawalTxId]);
		expect(review.sameAmountReceived[0].bankTransactionId).toBe(receptionTxId);
	} finally {
		await disposeContextSafe(ctx);
	}

	// Le parcours se joue en Comptable (AC10).
	await clearAuthStorage(page);
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);

	await page.goto('/reconciliation/paypal');
	const ligne = page.getByTestId(`paypal-same-amount-${withdrawalTxId}`);
	await expect(ligne).toBeVisible({ timeout: 15000 });
	await expect(page.getByTestId(`paypal-same-amount-badge-${withdrawalTxId}`)).toBeVisible();
	// Non bloquant : la case de la proposition reste cochable.
	await expect(page.getByTestId(`paypal-check-${withdrawalTxId}`)).toBeEnabled();
	await page
		.getByTestId(`paypal-proposal-${withdrawalTxId}`)
		.screenshot({ path: capturePath(testInfo, 'e1104-ligne-bleue') });

	// La cause disparaît : annuler le rapprochement de la réception.
	const ctx2 = await authedApiContext(page);
	try {
		const res = await ctx2.post(`/api/v1/reconciliation/transactions/${receptionTxId}/cancel`, {
			data: {},
		});
		expect(res.ok(), await res.text()).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.reload();
	await expect(page.getByTestId(`paypal-proposal-${withdrawalTxId}`)).toBeVisible({ timeout: 15000 });
	await expect(page.getByTestId(`paypal-same-amount-${withdrawalTxId}`)).toHaveCount(0);

	// La suite du manuel : accepter le retrait, puis rattacher la réception à son écriture.
	const ctx3 = await authedApiContext(page);
	try {
		const accepted = await ctx3.post('/api/v1/paypal/accept', {
			data: {
				account: PAYPAL,
				proposals: [
					{
						type: 'withdrawal',
						bankTransactionId: withdrawalTxId,
						counterpartyAccountId,
					},
				],
			},
		});
		expect(accepted.ok(), await accepted.text()).toBeTruthy();
		const body = (await accepted.json()) as {
			accepted: Array<{ journalEntryIds: number[] }>;
			failed: unknown[];
		};
		expect(body.failed).toEqual([]);
		const entryId = body.accepted[0].journalEntryIds[0];
		const linked = await ctx3.post(`/api/v1/reconciliation/transactions/${receptionTxId}/link-entry`, {
			data: { journalEntryId: entryId },
		});
		expect(linked.ok(), await linked.text()).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx3);
	}
	await page.reload();
	await expect(page.getByTestId(`paypal-proposal-${withdrawalTxId}`)).toHaveCount(0);
	await expect(page.getByTestId(`paypal-same-amount-${withdrawalTxId}`)).toHaveCount(0);
});
