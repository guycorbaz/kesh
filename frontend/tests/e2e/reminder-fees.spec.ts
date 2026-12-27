/**
 * Story 67-1b (#401, AC 13) — les frais de rappel encaissés, de bout en bout.
 *
 * Seule la frontière HTTP réelle dit que les grandeurs traversent jusqu'à l'écran :
 * `feeAmount` des rappels unitaires (D28), le refus D29 du rappel manuel et l'annulation
 * d'un rappel (D30), la ligne des frais de la fiche (D31, D34) relue après chaque geste (D35),
 * le règlement avec frais, le règlement groupé `Σ R + frais`, et l'absence du compte de produit
 * des frais (D32).
 *
 * ⚠️ Les tests touchent un réglage de la société (le compte de produit des frais) : ils se jouent
 * en série, et chacun pose le réglage qu'il lui faut. Montants et noms uniques à chaque exécution.
 *
 * # Recette visuelle (AC 10)
 *
 * Captures en thème clair, dans `KESH_E2E_CAPTURES_DIR` s'il est posé (en recette :
 * `kesh-gate-logs/e67/67-1b/captures/`), sinon dans la sortie du test. Hors dépôt.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true + SMTP factice (cf. docs/testing.md).
 */

import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import path from 'path';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
	fetchSentEmails,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
	ensurePrimaryBankAccountViaApi,
	clearFeeAccountInDb,
	feeAccountAndSeededFees,
	feeIncomeAccount,
	overdueDate,
	setFeeAccount,
	todayInZurich,
	wiredBankAccountViaApi,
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

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

/** La date suisse `JJ.MM.AAAA` d'un jour `AAAA-MM-JJ`. */
function swiss(iso: string): string {
	const [y, m, d] = iso.split('-');
	return `${d}.${m}.${y}`;
}

/** Une facture client validée de 100.00 sans TVA, échue. */
async function invoice100(ctx: APIRequestContext, contactId: number): Promise<number> {
	const date = overdueDate();
	const created = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: date,
			paymentTerms: '30 jours net',
			lines: [{ description: 'Prestation 67-1b', quantity: '1', unitPrice: '100.00', vatRate: '0.00' }],
		},
	});
	expect(created.ok(), `facture : ${created.status()} ${await created.text()}`).toBeTruthy();
	const { id } = (await created.json()) as { id: number };
	const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
	expect(validated.ok(), `validation : ${validated.status()}`).toBeTruthy();
	return id;
}

/**
 * Instant d'envoi d'un rappel daté de `day` : midi. Le serveur refuse `sentAt` à partir du
 * début du jour de Zurich suivant (`REMINDER_DATE_IN_FUTURE`, Story 102-1) : midi du jour
 * de Zurich passe à toute heure, y compris entre 00 h et 01 h (02 h en été).
 */
function sentAtFor(day: string): string {
	return `${day}T12:00:00`;
}

/** Enregistre un rappel manuel du niveau `level`, daté de `day` (midi). */
async function manualReminder(
	ctx: APIRequestContext,
	invoiceId: number,
	level: number,
	day: string,
): Promise<void> {
	const res = await ctx.post(`/api/v1/invoices/${invoiceId}/reminders/manual`, {
		data: { levelNumber: level, sentAt: sentAtFor(day), note: null },
	});
	expect(res.ok(), `rappel manuel : ${res.status()} ${await res.text()}`).toBeTruthy();
}

type Level = { id: number; delayDays: number; feeAmount: string; version: number };

/**
 * Pose le délai de chaque niveau à `delay` jours (rend les niveaux d'avant) : à 0, une facture
 * qui vient de recevoir un rappel reste dans la liste des factures à rappeler, ce qui permet
 * d'y rouvrir les dialogues le jour même.
 */
async function setDelays(ctx: APIRequestContext, delay: number | Level[]): Promise<Level[]> {
	const levels = (await (await ctx.get('/api/v1/dunning-levels')).json()) as Level[];
	for (const l of levels) {
		const wanted = typeof delay === 'number' ? delay : (delay.find((d) => d.id === l.id)?.delayDays ?? l.delayDays);
		const res = await ctx.put(`/api/v1/dunning-levels/${l.id}`, {
			data: { delayDays: wanted, feeAmount: l.feeAmount, version: l.version },
		});
		expect(res.ok(), `niveau ${l.id} : ${res.status()} ${await res.text()}`).toBeTruthy();
	}
	return levels;
}

async function unpaidFees(ctx: APIRequestContext, invoiceId: number): Promise<string> {
	const res = await ctx.get(`/api/v1/invoices/${invoiceId}`);
	return ((await res.json()) as { unpaidReminderFees: string }).unpaidReminderFees;
}

async function cashAccountId(ctx: APIRequestContext): Promise<number> {
	const accounts = (await (await ctx.get('/api/v1/accounts?includeArchived=false')).json()) as {
		id: number;
		number: string;
		accountType: string;
		active: boolean;
		postable: boolean;
	}[];
	const cash = accounts.find((a) => a.active && a.postable && a.accountType === 'Asset' && a.number === '1000');
	expect(cash, 'compte 1000 du préréglage').toBeTruthy();
	return cash!.id;
}

test.describe('Frais de rappel encaissés — l’écran (Story 67-1b, #401)', () => {
	test('règlement groupé payé Σ R + frais : les frais d’abord, écart nul', async ({ page }, testInfo) => {
		await login(page);
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		let txId = 0;
		let importId = 0;
		try {
			await feeAccountAndSeededFees(ctx);
			const unique = uniq('Groupe frais');
			const a = await createContactWithAddressViaApi(page, `${unique} A`);
			const b = await createContactWithAddressViaApi(page, `${unique} B`);
			const fa = await invoice100(ctx, a);
			const fb = await invoice100(ctx, b);
			await manualReminder(ctx, fa, 2, ajouterJoursIso(todayInZurich(), -1));
			({ importId, txId } = await createManualCreditStatementViaApi(ctx, {
				bankAccountId,
				bookingDate: todayInZurich(),
				amount: '220.00',
				counterpartyName: `${unique} A`,
				details: `Règlement groupé ${unique}`,
			}));
			const numbers = await Promise.all(
				[fa, fb].map(async (id) => ((await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { invoiceNumber: string }).invoiceNumber),
			);

			await page.goto('/reconciliation');
			await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
			const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
			await expect(ligne).toBeVisible({ timeout: 10000 });
			await ligne.getByTestId('group-settlement-button').click();
			const modal = page.getByTestId('group-settlement-modal');
			for (const [i, id] of [fa, fb].entries()) {
				await modal.getByTestId('group-search-input').fill(numbers[i]);
				await modal.locator(`[data-testid="group-add"][data-invoice-id="${id}"]`).click();
				await expect(modal.locator(`[data-testid="group-imputed-row"][data-invoice-id="${id}"]`)).toBeVisible();
			}
			await expect(modal.getByTestId('group-fees')).toContainText('20.00');
			await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
			await expect(modal.getByTestId('group-submit')).toBeEnabled();
			await modal.screenshot({ path: capturePath(testInfo, '67-1b-groupe-frais-exact') });
			await modal.getByTestId('group-submit').click();
			await expect(modal).toBeHidden();
			expect(await unpaidFees(ctx, fa)).toBe('0.00');
		} finally {
			if (txId) await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
			if (importId) await ctx.delete(`/api/v1/bank-imports/${importId}`);
			await disposeContextSafe(ctx);
		}
	});

	test('rappel par e-mail à frais réduits, puis réémission sans réduction (D28)', async ({ page }, testInfo) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const ctx = await authedApiContext(page);
		await feeAccountAndSeededFees(ctx);
		const levels = await setDelays(ctx, 0);
		try {
			const name = uniq('Frais réduits SA');
			const contact = await createContactWithAddressViaApi(page, name, 'frais@example.ch', 'Madame');
			const id = await invoice100(ctx, contact);
			await manualReminder(ctx, id, 1, ajouterJoursIso(todayInZurich(), -2));

			await page.goto('/invoices/reminders');
			const row = page.locator('div.rounded', { hasText: name }).getByTestId('reminder-row').first();
			const before = (await fetchSentEmails(page)).length;
			await row.getByTestId('reminder-send-open').click();
			const fee = page.getByTestId('reminder-send-fee');
			await expect(fee).toHaveValue('20.00');
			await fee.fill('5.00');
			await expect(page.getByRole('dialog').locator('textarea')).toHaveValue(/5\.00/);
			await expect(page.getByTestId('reminder-send-confirm')).toBeEnabled();
			await page.getByRole('dialog').screenshot({ path: capturePath(testInfo, '67-1b-rappel-email-frais-reduits') });
			await page.getByTestId('reminder-send-confirm').click();
			await expect.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 }).toBe(before + 1);
			await expect.poll(() => unpaidFees(ctx, id)).toBe('5.00');

			// Réémission du niveau 2 : le champ revient aux frais du niveau.
			await row.getByTestId('reminder-send-open').click();
			await page.getByTestId('reminder-send-level').selectOption('2');
			await expect(page.getByTestId('reminder-send-fee')).toHaveValue('20.00');
			await expect(page.getByTestId('reminder-send-confirm')).toBeEnabled();
			await page.getByTestId('reminder-send-confirm').click();
			await expect.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 }).toBe(before + 2);
			await expect.poll(() => unpaidFees(ctx, id)).toBe('20.00');
		} finally {
			await setDelays(ctx, levels);
			await disposeContextSafe(ctx);
		}
	});

	test('texte retouché puis frais changés : avertissement, envoi retenu, texte régénéré (D36)', async ({ page }, testInfo) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const ctx = await authedApiContext(page);
		await feeAccountAndSeededFees(ctx);
		const levels = await setDelays(ctx, 0);
		try {
			const name = uniq('Texte retouché SA');
			const contact = await createContactWithAddressViaApi(page, name, 'frais@example.ch', 'Madame');
			const id = await invoice100(ctx, contact);
			await manualReminder(ctx, id, 1, ajouterJoursIso(todayInZurich(), -2));

			await page.goto('/invoices/reminders');
			const row = page.locator('div.rounded', { hasText: name }).getByTestId('reminder-row').first();
			const before = (await fetchSentEmails(page)).length;
			await row.getByTestId('reminder-send-open').click();
			const dialog = page.getByRole('dialog');
			const texte = dialog.locator('textarea');
			await expect(page.getByTestId('reminder-send-fee')).toHaveValue('20.00');
			await expect(texte).toHaveValue(/20\.00/);
			await texte.fill('Texte retouché, frais de 20.00.');
			await page.getByTestId('reminder-send-fee').fill('5.00');
			await expect(page.getByTestId('reminder-send-text-stale')).toBeVisible();
			await expect(page.getByTestId('reminder-send-confirm')).toBeDisabled();
			await expect(texte).toHaveValue('Texte retouché, frais de 20.00.');
			await dialog.screenshot({ path: capturePath(testInfo, '67-1b-rappel-email-texte-retouche-avertissement') });
			await page.getByTestId('reminder-send-text-regenerate').click();
			await expect(page.getByTestId('reminder-send-text-stale')).toHaveCount(0);
			await expect(texte).toHaveValue(/5\.00/);
			await expect(page.getByTestId('reminder-send-confirm')).toBeEnabled();
			await page.getByTestId('reminder-send-confirm').click();
			await expect.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 }).toBe(before + 1);
			await expect.poll(() => unpaidFees(ctx, id)).toBe('5.00');
		} finally {
			await setDelays(ctx, levels);
			await disposeContextSafe(ctx);
		}
	});

	test('rappel manuel antidaté refusé (D29), annulation par l’Administrateur (D30), puis accepté', async ({ page }, testInfo) => {
		await login(page);
		const ctx = await authedApiContext(page);
		await feeAccountAndSeededFees(ctx);
		const levels = await setDelays(ctx, 0);
		try {
			const name = uniq('Antidaté SA');
			const contact = await createContactWithAddressViaApi(page, name);
			const id = await invoice100(ctx, contact);
			const today = todayInZurich();
			const yesterday = ajouterJoursIso(today, -1);
			await manualReminder(ctx, id, 2, today);

			await page.goto('/invoices/reminders');
			const row = page.locator('div.rounded', { hasText: name }).getByTestId('reminder-row').first();
			await row.getByTestId('reminder-manual-open').click();
			const dialog = page.getByRole('dialog');
			await page.getByTestId('manual-reminder-level').selectOption('2');
			await dialog.locator('input[type="date"]').fill(yesterday);
			await page.getByTestId('manual-reminder-fee').fill('7.00');
			await page.getByTestId('manual-reminder-confirm').click();
			await expect(dialog).toContainText(swiss(today));
			await expect(page.getByTestId('manual-reminder-level')).toHaveValue('2');
			await expect(page.getByTestId('manual-reminder-fee')).toHaveValue('7.00');
			await expect(dialog.locator('input[type="date"]')).toHaveValue(yesterday);
			await dialog.screenshot({ path: capturePath(testInfo, '67-1b-rappel-manuel-refus-d29') });
			await page.keyboard.press('Escape');

			// L'Administrateur annule le rappel du jour.
			await page.goto(`/invoices/${id}`);
			await page.getByTestId('reminder-history-cancel').first().click();
			await expect(page.getByTestId('reminder-cancel-what')).toContainText('niveau 2');
			await expect(page.getByTestId('reminder-cancel-what')).toContainText(swiss(today));
			await page.getByTestId('reminder-cancel-dialog').screenshot({ path: capturePath(testInfo, '67-1b-annuler-rappel-confirmation') });
			await page.getByTestId('reminder-cancel-confirm').click();
			await expect(page.getByTestId('reminder-cancel-dialog')).toBeHidden();
			await expect(page.getByTestId('reminder-history-cancelled-at')).toBeVisible();

			// Le rappel papier daté de la veille passe.
			await page.goto('/invoices/reminders');
			await page.locator('div.rounded', { hasText: name }).getByTestId('reminder-manual-open').first().click();
			await page.getByTestId('manual-reminder-level').selectOption('2');
			await page.getByRole('dialog').locator('input[type="date"]').fill(yesterday);
			await page.getByTestId('manual-reminder-confirm').click();
			await expect(page.getByRole('dialog')).toBeHidden();
			const history = (await (await ctx.get(`/api/v1/invoices/${id}/reminders`)).json()) as {
				levelNumber: number;
				sentAt: string;
				cancelledAt: string | null;
			}[];
			expect(history.some((r) => r.levelNumber === 2 && r.cancelledAt === null && r.sentAt.startsWith(yesterday))).toBe(true);
		} finally {
			await setDelays(ctx, levels);
			await disposeContextSafe(ctx);
		}
	});

	test('fiche : frais non encaissés, règlement avec frais (D34), refus d’annuler un rappel, annulation du règlement (D35)', async ({ page }, testInfo) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			await feeAccountAndSeededFees(ctx);
			const contact = await createContactWithAddressViaApi(page, uniq('Fiche frais SA'));
			const id = await invoice100(ctx, contact);
			await manualReminder(ctx, id, 2, ajouterJoursIso(todayInZurich(), -1));
			const cash = await cashAccountId(ctx);

			await page.goto(`/invoices/${id}`);
			await expect(page.getByTestId('invoice-reminder-fees')).toContainText('20.00');
			await expect(page.getByTestId('invoice-reminder-fees-detail')).toContainText('niveau 2 : 20.00');
			await expect(page.getByTestId('invoice-total-claimed')).toContainText('120.00');
			await page.screenshot({ path: capturePath(testInfo, '67-1b-fiche-frais-non-encaisses'), fullPage: true });

			// Règlement de 110.00 : 10.00 de frais encaissés, la facture passe payée.
			await page.getByTestId('settle-open').click();
			await page.getByTestId('settle-type').selectOption('internal_account');
			await page.getByTestId('settle-account').selectOption(String(cash));
			await page.locator('#settle-amount').fill('110.00');
			await expect(page.getByTestId('settle-fee-part')).toContainText('10.00');
			await page.getByRole('dialog').screenshot({ path: capturePath(testInfo, '67-1b-reglement-part-de-frais') });
			await page.getByTestId('settle-confirm').click();
			await expect(page.getByTestId('invoice-reminder-fees-label')).toContainText('réclamés, non payés');
			await expect(page.getByTestId('invoice-reminder-fees')).toContainText('10.00');
			await expect(page.getByTestId('invoice-reminder-fees-detail')).toContainText('déjà encaissé : 10.00');
			await expect(page.getByTestId('invoice-total-claimed')).toHaveCount(0);
			await page.screenshot({ path: capturePath(testInfo, '67-1b-fiche-frais-reclames-non-payes'), fullPage: true });

			// Annuler un rappel : refusé tant que des frais sont encaissés.
			await page.getByTestId('reminder-history-cancel').first().click();
			await page.getByTestId('reminder-cancel-confirm').click();
			await expect(page.getByTestId('reminder-cancel-error')).toBeVisible();
			await expect(page.getByTestId('reminder-cancel-dialog')).toBeVisible();
			// Story 111-8 (#1826) : la confirmation nomme le règlement qui a encaissé les frais.
			await expect(page.getByTestId('reminder-cancel-collected-by')).toBeVisible();
			await expect(page.getByTestId('reminder-cancel-collected-row')).toHaveCount(1);
			await expect(page.getByTestId('reminder-cancel-collected-row')).toContainText('10.00');
			await page.getByRole('dialog').screenshot({ path: capturePath(testInfo, '67-1b-annuler-rappel-refus') });
			await page.getByTestId('reminder-cancel-back').click();
			await expect(page.getByTestId('reminder-cancel-dialog')).toBeHidden();

			// Annuler le règlement : la ligne et le total reviennent, sans rechargement.
			await page.getByTestId('invoice-settlement-cancel').first().click();
			await page.getByTestId('invoice-settlement-cancel-confirm').click();
			await expect(page.getByTestId('invoice-reminder-fees-label')).toContainText('non encaissés');
			await expect(page.getByTestId('invoice-reminder-fees')).toContainText('20.00');
			await expect(page.getByTestId('invoice-total-claimed')).toContainText('120.00');
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('compte non désigné : avertissement des réglages, avertissement et refus au règlement (D32)', async ({ page }, testInfo) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			// Story 90-3 (#1876) : l'API refuse désormais des frais sans compte désigné. L'état
			// d'avant la 90-3 (niveaux avec frais, compte non désigné), que des données anciennes
			// peuvent encore porter, se forge donc directement en base, après avoir posé le rappel.
			const feeAccount = await feeAccountAndSeededFees(ctx);
			expect(feeAccount).toBeGreaterThan(0);
			const contact = await createContactWithAddressViaApi(page, uniq('Sans compte SA'));
			const id = await invoice100(ctx, contact);
			await manualReminder(ctx, id, 2, ajouterJoursIso(todayInZurich(), -1));
			await clearFeeAccountInDb(ctx);

			await page.goto('/settings/dunning');
			await expect(page.getByTestId('dunning-fee-account-warning')).toBeVisible();
			await page.screenshot({ path: capturePath(testInfo, '67-1b-reglages-compte-non-designe'), fullPage: true });

			const cash = await cashAccountId(ctx);
			await page.goto(`/invoices/${id}`);
			await page.getByTestId('settle-open').click();
			await page.getByTestId('settle-type').selectOption('internal_account');
			await page.getByTestId('settle-account').selectOption(String(cash));
			await page.locator('#settle-amount').fill('110.00');
			await expect(page.getByTestId('settle-fee-account-missing')).toBeVisible();
			await expect(page.getByTestId('settle-fee-account-missing-link')).toHaveAttribute('href', '/settings/dunning');
			await expect(page.getByTestId('settle-confirm')).toBeEnabled();
			await page.getByRole('dialog').screenshot({ path: capturePath(testInfo, '67-1b-reglement-compte-non-designe') });
			await page.getByTestId('settle-confirm').click();
			await expect(page.getByRole('dialog')).toContainText('Rappels débiteurs');
			await expect(page.getByTestId('settle-confirm')).toBeVisible();
			await page.getByRole('dialog').screenshot({ path: capturePath(testInfo, '67-1b-reglement-refus-serveur') });
		} finally {
			await setFeeAccount(ctx, await feeIncomeAccount(ctx));
			await disposeContextSafe(ctx);
		}
	});

	test('compte non désigné : l’écran refuse d’enregistrer un niveau avec frais (90-3, #1876)', async ({ page }, testInfo) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			await feeAccountAndSeededFees(ctx);
			await clearFeeAccountInDb(ctx);

			await page.goto('/settings/dunning');
			await expect(page.getByTestId('dunning-fee-account-warning')).toBeVisible();
			// Modifier le niveau 2 : les frais passent à 25.00, sans compte désigné.
			await page.getByTestId('dunning-level-row').nth(1).getByTestId('dunning-level-edit').click();
			await page.getByTestId('dunning-form-fee').fill('25.00');
			await page.getByTestId('dunning-form-submit').click();
			await expect(page.getByTestId('dunning-form-error')).toContainText('compte de produit');
			await expect(page.getByTestId('dunning-form-submit')).toBeVisible();
			await page.screenshot({ path: capturePath(testInfo, '90-3-reglages-refus-frais-sans-compte'), fullPage: true });
			// Rien n'a été enregistré : le niveau garde ses frais d'origine.
			const levels = (await (await ctx.get('/api/v1/dunning-levels')).json()) as Level[];
			expect(levels.find((l) => l.feeAmount === '25.00' || l.feeAmount === '25')).toBeUndefined();
		} finally {
			await setFeeAccount(ctx, await feeIncomeAccount(ctx));
			await disposeContextSafe(ctx);
		}
	});
});
