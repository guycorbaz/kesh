/**
 * Story 74-2 (#1596, AC13) — la réception d'un versement de prestataire déjà comptabilisée : la
 * page *Réconciliation* le dit d'avance et désactive les gestes que le serveur refuserait.
 *
 * C'est le seul test qui voit `alreadyBooked.providerPostedCount` traverser la frontière HTTP
 * jusqu'à l'écran (`CLAUDE.md`, § *E2E*) : Vitest teste l'écran sur des réponses forgées, les tests
 * Rust le calcul du champ et le refus.
 *
 * Montage par l'API seule (patron de `paypal-import.spec.ts`, sans son multi-devises : tout est en
 * CHF) :
 * 1. un compte PayPal CHF (`POST /bank-accounts`, `paypal: { account }`) et un compte de banque
 *    de réception, chacun relié à son compte du plan ;
 * 2. un CSV PayPal d'**un** retrait (l'en-tête et la ligne `0TEST00000000007G`, 1000 CHF, de la
 *    fixture fictive de `crates/kesh-import/tests/fixtures/`), importé par
 *    `POST /api/v1/paypal-imports` (multipart) ;
 * 3. la revue PayPal (`GET /paypal/review`) propose le retrait ; il est accepté vers le compte du
 *    plan de la banque (`POST /paypal/accept`) : son écriture est rapprochée du côté PayPal ;
 * 4. un relevé saisi à la main sur la banque (`POST /bank-imports/manual`) : la réception
 *    (1000.00) et, en sonde, une recette d'un autre montant (999.00).
 *
 * À l'écran : la ligne de la réception porte l'avertissement « versement », *Écriture manuelle*,
 * *Éclater* et *Régler des factures…* sont désactivés ; la ligne de 999.00 n'a ni
 * avertissement ni bouton désactivé ; *Rattacher à une écriture existante* rattache la réception
 * à l'écriture du retrait, et la ligne quitte la liste.
 *
 * La spec monte sa propre société (`with-company`, exercice 2020-2030 ouvert) et la remet à neuf
 * en fin de parcours. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon
 * dans le dossier de sortie du test.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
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

const FIXTURE = path.join(
	process.cwd(),
	'../crates/kesh-import/tests/fixtures/paypal-balance-affecting-fictif.csv',
);
/** Le retrait de 1000 CHF du 28.02.2020 dans la fixture. */
const WITHDRAWAL_TX = '0TEST00000000007G';
const PAYPAL = 'PayPal 74-2';
const RECEPTION_IBAN = 'CH5604835012345678009';

const VERSEMENT_UNE =
	'La réception de ce versement est déjà comptabilisée : l’écriture du versement, passée par la revue de son prestataire, est rapprochée de son côté prestataire. Kesh refuse d’en passer une seconde : rattachez cette transaction à cette écriture (« Rattacher à une écriture existante »).';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterAll(async () => {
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

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test. */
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

/** L'identifiant du compte du plan `number`, créé s'il n'existe pas. */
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

/** Le CSV PayPal du seul retrait : l'en-tête de la fixture (BOM compris) et sa ligne. */
function withdrawalCsv(): Buffer {
	const lines = readFileSync(FIXTURE, 'utf8').split(/\r?\n/);
	const row = lines.find((l) => l.includes(`"${WITHDRAWAL_TX}"`));
	expect(row, `ligne ${WITHDRAWAL_TX} de la fixture`).toBeTruthy();
	return Buffer.from(`${lines[0]}\n${row}\n`, 'utf8');
}

test('la réception d’un retrait PayPal déjà comptabilisé : avertissement « versement », écriture désactivée, rattachement (#1596)', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let receptionBankId = 0;
	let receptionTxId = 0;
	let otherTxId = 0;
	let entryId = 0;
	try {
		// 1. Les comptes.
		const paypalLedger = await ensureAccount(ctx, '1098', 'PayPal CHF 74-2', 'Asset');
		const bankLedger = await ensureAccount(ctx, '1097', 'Banque de réception 74-2', 'Asset');
		const fee = await ensureAccount(ctx, '6947', 'Frais PayPal 74-2', 'Expense');
		const paypalBank = await api<{ id: number }>(ctx, 'post', '/api/v1/bank-accounts', {
			bankName: PAYPAL,
			journalAccountId: paypalLedger,
			paypal: { account: PAYPAL, feeAccountId: fee },
		});
		receptionBankId = (
			await api<{ id: number }>(ctx, 'post', '/api/v1/bank-accounts', {
				bankName: 'Banque de réception 74-2',
				iban: RECEPTION_IBAN,
				journalAccountId: bankLedger,
			})
		).id;

		// 2. L'import du retrait.
		const imported = await ctx.post('/api/v1/paypal-imports', {
			multipart: {
				file: { name: 'paypal-retrait-74-2.csv', mimeType: 'text/csv', buffer: withdrawalCsv() },
				account: PAYPAL,
			},
		});
		expect(imported.status(), await imported.text()).toBe(201);

		// 3. La revue PayPal accepte le retrait vers le compte du plan de la banque.
		const years = await api<Array<{ id: number; startDate: string; endDate: string }>>(
			ctx,
			'get',
			'/api/v1/fiscal-years',
		);
		const year = years.find((y) => y.startDate <= '2020-02-28' && y.endDate >= '2020-02-28');
		expect(year, 'un exercice couvre le 28.02.2020').toBeTruthy();
		const review = await api<{ proposals: Array<{ type: string; bankTransactionId?: number }> }>(
			ctx,
			'get',
			`/api/v1/paypal/review?account=${encodeURIComponent(PAYPAL)}&fiscalYearId=${year!.id}`,
		);
		const withdrawal = review.proposals.find((p) => p.type === 'withdrawal');
		expect(withdrawal, 'la revue propose le retrait').toBeTruthy();
		const accepted = await api<{ accepted: unknown[]; failed: unknown[] }>(ctx, 'post', '/api/v1/paypal/accept', {
			account: PAYPAL,
			proposals: [
				{
					type: 'withdrawal',
					bankTransactionId: withdrawal!.bankTransactionId,
					counterpartyAccountId: bankLedger,
				},
			],
		});
		expect(accepted.failed).toEqual([]);
		expect(accepted.accepted).toHaveLength(1);
		const paypalImports = await api<{ items: Array<{ id: number }> }>(
			ctx,
			'get',
			`/api/v1/bank-imports?bankAccountId=${paypalBank.id}`,
		);
		for (const imp of paypalImports.items) {
			const detail = await api<{ transactions: Array<{ id: number; matchedEntryId: number | null }> }>(
				ctx,
				'get',
				`/api/v1/bank-imports/${imp.id}`,
			);
			const t = detail.transactions.find((x) => x.id === withdrawal!.bankTransactionId);
			if (t) entryId = t.matchedEntryId ?? 0;
		}
		expect(entryId, 'l’écriture du retrait, rapprochée côté PayPal').toBeGreaterThan(0);

		// 4. La réception, et une recette d'un autre montant (sonde).
		const statement = await api<{ id: number }>(ctx, 'post', '/api/v1/bank-imports/manual', {
			bankAccountId: receptionBankId,
			periodFrom: '2020-02-28',
			periodTo: '2020-02-29',
			statementNumber: null,
			openingBalance: '0.00',
			closingBalance: '1999.00',
			lines: [
				{
					bookingDate: '2020-02-28',
					valueDate: '2020-02-28',
					details: 'Virement PayPal',
					counterpartyName: 'PayPal',
					reference: null,
					amount: '1000.00',
					direction: 'credit',
				},
				{
					bookingDate: '2020-02-29',
					valueDate: '2020-02-29',
					details: 'Recette sans rapport',
					counterpartyName: 'Client 74-2',
					reference: null,
					amount: '999.00',
					direction: 'credit',
				},
			],
			confirmDuplicateFile: true,
			confirmDuplicateLines: true,
			confirmOpeningBalanceGap: true,
		});
		const detail = await api<{ transactions: Array<{ id: number; amount: string }> }>(
			ctx,
			'get',
			`/api/v1/bank-imports/${statement.id}`,
		);
		expect(detail.transactions).toHaveLength(2);
		receptionTxId = detail.transactions.find((t) => Number(t.amount) === 1000)!.id;
		otherTxId = detail.transactions.find((t) => Number(t.amount) === 999)!.id;

		// La réponse de la page porte le champ (la frontière HTTP, côté serveur).
		const proposals = await api<{
			proposals: Array<{ bankTransactionId: number; alreadyBooked: { providerPostedCount: number } | null }>;
		}>(ctx, 'get', `/api/v1/reconciliation/proposals?bankAccountId=${receptionBankId}`);
		expect(
			proposals.proposals.find((p) => p.bankTransactionId === receptionTxId)?.alreadyBooked
				?.providerPostedCount,
		).toBe(1);
	} finally {
		await disposeContextSafe(ctx);
	}

	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(receptionBankId.toString());
	const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${receptionTxId}"]`);
	const autre = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${otherTxId}"]`);
	await expect(ligne).toBeVisible({ timeout: 10000 });
	await expect(autre).toBeVisible();

	// La ligne de la réception : la forme « versement », les gestes d'écriture désactivés.
	const avertissement = page.locator(
		`[data-testid="already-booked-warning"][data-tx-id="${receptionTxId}"]`,
	);
	await expect(avertissement).toHaveText(VERSEMENT_UNE);
	for (const bouton of ['manual-match-button', 'split-button', 'group-settlement-button']) {
		await expect(ligne.getByTestId(bouton), bouton).toBeDisabled();
		// Story 116-4b (#2278) : la raison est l'avis sous la ligne, que le bouton désigne ; plus de bulle.
		await expect(ligne.getByTestId(bouton), bouton).toHaveAccessibleDescription(VERSEMENT_UNE);
	}
	await expect(ligne.getByTestId('link-settlement-button')).toBeEnabled();

	// Sonde : la recette d'un autre montant n'a ni avertissement ni bouton désactivé.
	await expect(
		page.locator(`[data-testid="already-booked-warning"][data-tx-id="${otherTxId}"]`),
	).toHaveCount(0);
	for (const bouton of ['manual-match-button', 'split-button', 'group-settlement-button']) {
		await expect(autre.getByTestId(bouton), bouton).toBeEnabled();
	}
	await page.locator('tbody').screenshot({ path: capturePath(testInfo, 'e742-ligne-versement') });

	// Le remède : rattacher la réception à l'écriture du retrait ; la ligne quitte la liste.
	await ligne.getByTestId('link-settlement-button').click();
	await expect(page.getByTestId('already-booked-confirm')).toHaveCount(0);
	const modal = page.getByTestId('link-settlement-modal');
	const choix = modal.locator(`[data-testid="entry-candidate-radio"][data-entry-id="${entryId}"]`);
	await expect(choix).toBeVisible({ timeout: 10000 });
	await modal.screenshot({ path: capturePath(testInfo, 'e742-rattachement') });
	await choix.check();
	await modal.getByTestId('link-submit').click();
	await expect(modal).toBeHidden();
	await expect(ligne).toHaveCount(0);
	await expect(avertissement).toHaveCount(0);
	await expect(autre).toBeVisible();
});
