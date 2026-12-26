/**
 * Story 116-6 (#223) — le nom du payeur : confirmer un client, choisir une facture.
 *
 * 1. Trois clients de même nom : la ligne ne propose rien avant le choix. Le panneau se parcourt
 *    au clavier : deux flèches, toujours ouvert, puis *Choisir la facture* retient la troisième
 *    (jsdom ne coche pas un bouton radio par une flèche : ce parcours ne se prouve qu'ici). Le reste
 *    dû change ailleurs : au rechargement, le choix tombe et la ligne le dit.
 * 2. Un nom douteux retient un lot mixte, avec sa raison ; confirmé, le lot part. Le rôle
 *    Consultation lit la phrase, sans aucun geste.
 *
 * Noms uniques à chaque exécution. Captures en thème clair, dans `KESH_E2E_CAPTURES_DIR` s'il est
 * posé, sinon dans la sortie du test.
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
	createManualCreditStatementViaApi as creditStatement,
	settleByApi,
	invoiceVersionViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';
import { tabJusqua } from './helpers/clavier';

const TEST_IBAN = 'CH4431999123000889012';

test.beforeAll(async () => {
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

/** Un suffixe de lettres, unique à chaque exécution : un nom de famille plausible. */
function famille(): string {
	const lettres = Date.now()
		.toString()
		.slice(-7)
		.replace(/\d/g, (d) => 'abcdefghij'[Number(d)]);
	return `Ro${lettres}`;
}

async function client(ctx: APIRequestContext, firstName: string, lastName: string, city: string): Promise<number> {
	const res = await ctx.post('/api/v1/contacts', {
		data: {
			contactType: 'Personne',
			name: `${firstName} ${lastName}`,
			firstName,
			lastName,
			isClient: true,
			isSupplier: false,
			addressStructured: { street: 'Rue du Lac', building: '3', postalCode: '1000', city, country: 'CH' },
			defaultPaymentTerms: '30 jours net',
		},
	});
	expect(res.ok(), `client : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

const row = (page: Page, tx: number) =>
	page.locator(`[data-testid="reconciliation-row"][data-tx-id="${tx}"]`);

async function openList(page: Page, bankAccountId: number): Promise<void> {
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	await expect(page.getByTestId('reconciliation-table')).toBeVisible({ timeout: 10000 });
}

const dueOf = async (ctx: APIRequestContext, id: number) =>
	Number(((await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { amountDue: string }).amountDue);

/** Base E2E partagée : les factures restées dues se règlent, les relevés se suppriment (409 toléré). */
async function cleanUp(ctx: APIRequestContext, invoices: number[], imports: number[]): Promise<void> {
	for (const id of invoices) {
		const due = await dueOf(ctx, id);
		if (due > 0) await settleByApi(ctx, id, due.toFixed(2), await invoiceVersionViaApi(ctx, id));
	}
	for (const id of imports) await ctx.delete(`/api/v1/bank-imports/${id}`);
	await disposeContextSafe(ctx);
}

test('homonymes : la troisième facture se choisit au clavier ; le choix tombe si elle change', async ({
	page,
}, testInfo) => {
	await page.emulateMedia({ colorScheme: 'light' });
	await login(page);
	const nom = famille();
	const today = todayInZurich();
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const ctx = await authedApiContext(page);
	const imports: number[] = [];
	const invoices: number[] = [];
	try {
		for (const city of ['Lausanne', 'Vevey', 'Bulle']) {
			invoices.push((await clientInvoice(ctx, await client(ctx, 'Marc', nom, city), '300.00', today)).id);
		}
		const { importId, txId } = await creditStatement(ctx, {
			bankAccountId,
			bookingDate: today,
			amount: '300.00',
			counterpartyName: `${nom} Marc`,
			details: 'Paiement',
		});
		imports.push(importId);
		const autre = await creditStatement(ctx, {
			bankAccountId,
			bookingDate: today,
			amount: '7003.35',
			counterpartyName: `Garage ${nom.toLowerCase()}x`,
			details: 'Remboursement',
		});
		imports.push(autre.importId);

		await openList(page, bankAccountId);
		const ligne = row(page, txId);
		await expect(ligne.getByTestId('proposal-review-reason')).toBeVisible();
		await expect(ligne.getByTestId('candidate-top-1')).toHaveCount(0);
		await ligne.scrollIntoViewIfNeeded();
		await page.screenshot({ path: capturePath(testInfo, 'homonymes-avant-choix'), fullPage: true });

		// Au clavier : ouvrir, deux flèches, le panneau reste ouvert.
		const ouvrir = ligne.getByTestId('proposal-review-choose');
		await tabJusqua(page, ouvrir);
		await page.keyboard.press('Enter');
		const panneau = page.getByTestId('invoice-choice-panel');
		const radios = panneau.getByRole('radio');
		await expect(radios).toHaveCount(3);
		await expect(radios.first()).toBeFocused();
		await expect(panneau.getByRole('radio', { checked: true })).toHaveCount(0);
		await expect(panneau.getByTestId('invoice-choice-confirm')).toBeDisabled();
		await expect(panneau.locator('label').first()).toContainText('Lausanne');

		// Échap ferme sans rien changer et rend le focus.
		await page.keyboard.press('Escape');
		await expect(panneau).toHaveCount(0);
		await expect(ouvrir).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(radios.first()).toBeFocused();

		await page.keyboard.press('ArrowDown');
		await page.keyboard.press('ArrowDown');
		await expect(panneau).toBeVisible();
		await expect(radios.nth(2)).toBeChecked();
		await expect(ligne.getByTestId('candidate-top-1')).toHaveCount(0);
		await page.screenshot({ path: capturePath(testInfo, 'homonymes-panneau'), fullPage: true });
		await page.keyboard.press('Tab');
		await expect(panneau.getByTestId('invoice-choice-cancel')).toBeFocused();
		await page.keyboard.press('Tab');
		await page.keyboard.press('Enter');
		await expect(panneau).toHaveCount(0);
		await expect(ligne).toBeFocused();
		const choisie = `[data-testid="candidate-top-1"][data-invoice-id="${invoices[2]}"]`;
		await expect(ligne.locator(choisie)).toBeVisible();
		await page.screenshot({ path: capturePath(testInfo, 'homonymes-apres-choix'), fullPage: true });

		// La facture choisie est réglée en partie ailleurs ; un rejet relit la liste.
		const reglee = await settleByApi(ctx, invoices[2], '100.00', await invoiceVersionViaApi(ctx, invoices[2]));
		expect(reglee.ok(), await reglee.text()).toBeTruthy();
		await row(page, autre.txId).getByTestId('tx-checkbox').check();
		await page.getByTestId('reconciliation-reject-btn').click();
		await expect(row(page, autre.txId)).toHaveCount(0);
		await expect(ligne.getByTestId('proposal-review-lost')).toBeVisible();
		await expect(ligne.getByTestId('candidate-top-1')).toHaveCount(0);
		await ligne.scrollIntoViewIfNeeded();
		await page.screenshot({ path: capturePath(testInfo, 'choix-tombe'), fullPage: true });

		// Un choix neuf vaut réponse, et la facture choisie est réglée.
		await ligne.getByTestId('proposal-review-choose').click();
		await radios.nth(1).check();
		await panneau.getByTestId('invoice-choice-confirm').click();
		await expect(ligne.getByTestId('proposal-review-lost')).toHaveCount(0);
		await ligne.getByTestId('tx-checkbox').check();
		await page.getByTestId('reconciliation-accept-btn').click();
		await expect(row(page, txId)).toHaveCount(0);
		expect(await dueOf(ctx, invoices[1])).toBe(0);
		expect(await dueOf(ctx, invoices[0])).toBe(300);
	} finally {
		await cleanUp(ctx, invoices, imports);
	}
});

test('nom douteux : un lot mixte attend la confirmation ; Consultation lit sans agir', async ({
	page,
}, testInfo) => {
	await page.emulateMedia({ colorScheme: 'light' });
	await login(page);
	const nom = famille();
	const today = todayInZurich();
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const ctx = await authedApiContext(page);
	const imports: number[] = [];
	const invoices: number[] = [];
	let userId: number | null = null;
	try {
		const paires: [string, string, string, string][] = [
			['Anna Maria', nom, '410.00', `${nom} Anna`],
			['Jean', `${nom}y`, '520.00', `${nom}y Jean`],
		];
		const txs: number[] = [];
		for (const [prenom, famille, montant, payeur] of paires) {
			invoices.push((await clientInvoice(ctx, await client(ctx, prenom, famille, 'Vevey'), montant, today)).id);
			const { importId, txId } = await creditStatement(ctx, {
				bankAccountId,
				bookingDate: today,
				amount: montant,
				counterpartyName: payeur,
				details: 'Paiement',
			});
			imports.push(importId);
			txs.push(txId);
		}

		await openList(page, bankAccountId);
		const ligne = row(page, txs[0]);
		await expect(ligne.getByTestId('proposal-review-reason')).toContainText(`${nom} Anna`);
		await expect(ligne.getByTestId('proposal-review-reason')).toContainText(`Anna Maria ${nom}`);
		// « Nom Prénom » pour « Prénom Nom » : reconnu, rien à dire.
		await expect(row(page, txs[1]).getByTestId('proposal-review-reason')).toHaveCount(0);
		for (const tx of txs) await row(page, tx).getByTestId('tx-checkbox').check();
		const accepter = page.getByTestId('reconciliation-accept-btn');
		await expect(accepter).toBeDisabled();
		await expect(page.getByTestId('reconciliation-review-missing')).toBeVisible();
		await page.screenshot({ path: capturePath(testInfo, 'lot-mixte-grise'), fullPage: true });

		// Le rôle Consultation, dans une session à part.
		const username = `consult-payeur-${Date.now()}`;
		const created = await ctx.post('/api/v1/users', {
			data: { username, password: 'MotDePasse12345', role: 'Consultation' },
		});
		expect(created.ok(), `utilisateur : ${created.status()}`).toBeTruthy();
		userId = ((await created.json()) as { id: number }).id;
		const session = await page.context().browser()!.newContext({ baseURL: new URL(page.url()).origin });
		try {
			const lecteur = await session.newPage();
			await login(lecteur, username, 'MotDePasse12345');
			await openList(lecteur, bankAccountId);
			await expect(row(lecteur, txs[0]).getByTestId('proposal-review-reason')).toBeVisible();
			await expect(lecteur.getByTestId('proposal-review-confirm')).toHaveCount(0);
			await expect(lecteur.getByTestId('proposal-review-other')).toHaveCount(0);
			await lecteur.screenshot({ path: capturePath(testInfo, 'consultation'), fullPage: true });
		} finally {
			await session.close();
		}

		await ligne.getByTestId('proposal-review-confirm').check();
		await expect(accepter).toBeEnabled();
		await page.screenshot({ path: capturePath(testInfo, 'nom-douteux-confirme'), fullPage: true });
		await accepter.click();
		await expect(row(page, txs[0])).toHaveCount(0);
		await expect(row(page, txs[1])).toHaveCount(0);
		for (const id of invoices) expect(await dueOf(ctx, id)).toBe(0);
	} finally {
		if (userId !== null) await ctx.put(`/api/v1/users/${userId}/disable`);
		await cleanUp(ctx, invoices, imports);
	}
});
