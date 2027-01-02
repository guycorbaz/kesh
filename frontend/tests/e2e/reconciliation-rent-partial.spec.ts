/**
 * Story 116-2a (#223) — un loyer payé en moins : proposé en paiement partiel quand le locataire est
 * reconnu, réglé par « Régler des factures… » sinon ; jusqu'au seuil (0.05), Kesh demande de garder la
 * différence due ou de l'abandonner, ligne par ligne, et rappelle les abandons du bail.
 *
 * C'est le seul test qui voit `leaseKind`, la période et `leaseAbandonedCount` traverser la frontière
 * HTTP, et le chemin de la fenêtre sans perte (règlement, puis rattachement) écrire au serveur.
 *
 * Chaque test repart d'une société neuve. Captures en thème clair, dans `KESH_E2E_CAPTURES_DIR` s'il
 * est posé, sinon dans la sortie du test.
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
	add,
	clientInvoice,
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
	expenseAccount,
	openGroup,
	rentInvoicesViaApi,
	setDesignatedAccountsViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
	type PlanAccount,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { reglerLoyersEtBaux } from './helpers/menu';

const AUJOURDHUI = todayInZurich();
const MOIS = AUJOURDHUI.slice(0, 7);
/** Le mois suivant : le 32e jour après le premier du mois y tombe toujours. */
const MOIS_SUIVANT = ajouterJoursIso(`${MOIS}-01`, 31).slice(0, 7);

let ctx: APIRequestContext;
let bankAccountId: number;
let arrondi: PlanAccount;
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
	arrondi = await expenseAccount(ctx, 'Différences d’arrondi');
	const pertes = await expenseAccount(ctx, 'Pertes sur créances');
	await setDesignatedAccountsViaApi(page, {
		defaultRoundingAccountId: arrondi.id,
		defaultBadDebtAccountId: pertes.id,
		differenceRoundingThreshold: '0.05',
		roundTo5Centimes: false,
	});
	bankAccountId = await wiredBankAccountViaApi(page, 'CH4431999123000889012');
});

test.afterEach(async ({ page }) => {
	await disposeContextSafe(ctx);
	await clearAuthStorage(page);
});

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	await page.screenshot({
		animations: 'disabled',
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
	});
}

/** Un loyer de 1500.00 par mois de `mois`, au nom de `locataire`. */
async function loyers(page: Page, locataire: string, mois = [MOIS]) {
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

async function genresDeReglement(invoiceId: number): Promise<string[]> {
	const liste = (await (await ctx.get(`/api/v1/invoices/${invoiceId}/settlements`)).json()) as Array<{
		settlementType: string;
	}>;
	return liste.map((r) => r.settlementType);
}

const ligne = (page: Page, tx: number) =>
	page.locator(`[data-testid="reconciliation-row"][data-tx-id="${tx}"]`);

async function ouvrirListe(page: Page, tx: number): Promise<void> {
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	await expect(ligne(page, tx)).toBeVisible({ timeout: 10000 });
}

test('locataire reconnu, 100 francs en moins : la ligne dit le reste, et « Accepter » le laisse dû', async ({
	page,
}, testInfo) => {
	const { factures } = await loyers(page, 'Alix Perret');
	const exact = await loyers(page, 'Boris Savoy');
	const tx = await credit('1400.00', 'Alix Perret');
	const txExact = await credit('1500.00', 'Boris Savoy');

	await ouvrirListe(page, tx);
	const l = ligne(page, tx);
	await expect(l.locator(`[data-testid="candidate-top-1"][data-invoice-id="${factures[0].id}"]`)).toContainText(
		'Alix Perret',
	);
	await expect(l.getByTestId('candidate-top-1')).toContainText(`01.${MOIS.slice(5)}.${MOIS.slice(0, 4)}`);
	await expect(l.getByTestId('proposal-rent-partial')).toContainText('il restera 100.00 à payer');
	await expect(l.getByTestId('proposal-gap-mark')).toHaveCount(0);
	await expect(ligne(page, txExact).getByTestId('proposal-rent-partial')).toHaveCount(0);
	await l.scrollIntoViewIfNeeded();
	await capture(page, testInfo, '116-2a-ligne-loyer-exact-et-partiel');

	await l.getByTestId('tx-checkbox').check();
	await page.getByTestId('reconciliation-accept-btn').click();
	await expect(l).toHaveCount(0);
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
	expect(await reste(factures[0].id)).toBe(100);
	expect(await genresDeReglement(factures[0].id)).toEqual(['bank_transfer']);
	expect(await reste(exact.factures[0].id)).toBe(1500);
});

test('payeur inconnu, 100 francs en moins : la fenêtre garde le reste dû, sans perte', async ({
	page,
}, testInfo) => {
	const { factures } = await loyers(page, 'Alix Perret');
	const tx = await credit('1400.00', 'Fondation Exemple');

	const { ligne: l, modal } = await openGroup(page, bankAccountId, tx);
	await expect(l.getByTestId('candidate-top-1')).toHaveCount(0);
	await add(modal, factures[0].number, factures[0].id);
	await expect(modal.getByTestId('group-rent-partial')).toContainText('il restera 100.00 à payer');
	await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
	await expect(modal.getByTestId('group-loss-notice')).toHaveCount(0);
	await capture(page, testInfo, '116-2a-fenetre-partiel');

	await modal.getByTestId('group-submit').click();
	await expect(modal).toHaveCount(0, { timeout: 15000 });
	await expect(page.getByText(`Paiement partiel de la facture ${factures[0].number} enregistré`)).toBeVisible();
	await expect(ligne(page, tx)).toHaveCount(0);
	expect(await reste(factures[0].id)).toBe(100);
	expect(await genresDeReglement(factures[0].id)).toEqual(['bank_transfer']);
});

test('rattachement refusé : la fenêtre dit que le reste demeure dû, sans inviter à le solder', async ({
	page,
}, testInfo) => {
	const { factures } = await loyers(page, 'Alix Perret');
	const tx = await credit('1400.00', 'Fondation Exemple');
	await page.route(`**/api/v1/reconciliation/transactions/${tx}/link`, (route) =>
		route.fulfill({
			status: 409,
			json: { error: { code: 'RESOURCE_CONFLICT', message: 'Refus simulé par le test.' } },
		}),
	);
	const { modal } = await openGroup(page, bankAccountId, tx);
	await add(modal, factures[0].number, factures[0].id);
	await modal.getByTestId('group-submit').click();
	const issue = modal.getByTestId('group-loss-outcome');
	await expect(issue).toContainText('Le reste de 100.00 demeure dû.', { timeout: 15000 });
	await expect(issue).not.toContainText('soldez');
	await capture(page, testInfo, '116-2a-fenetre-rattachement-refuse');
	expect(await reste(factures[0].id)).toBe(100);
});

test('trois centimes en moins : gardés sur une ligne, abandonnés sur l’autre, puis rappelés', async ({
	page,
}, testInfo) => {
	const garde = await loyers(page, 'Alix Perret');
	const abandon = await loyers(page, 'Boris Savoy', [MOIS, MOIS_SUIVANT]);
	const txGarde = await credit('1499.97', 'Alix Perret');
	const txAbandon = await credit('1499.97', 'Boris Savoy');

	await ouvrirListe(page, txGarde);
	const accepter = page.getByTestId('reconciliation-accept-btn');
	for (const tx of [txGarde, txAbandon]) {
		await expect(ligne(page, tx).getByTestId('proposal-gap-mark')).toBeVisible();
		await ligne(page, tx).getByTestId('tx-checkbox').check();
	}
	await expect(accepter).toBeDisabled();
	await expect(page.getByTestId('reconciliation-gap-accept-blocked')).toBeVisible();
	await capture(page, testInfo, '116-2a-seuil-marque-lot-bloque');

	const panneau = page.getByTestId('rent-rest-panel');
	const confirmer = panneau.getByTestId('rent-rest-confirm');
	await ligne(page, txGarde).getByTestId('proposal-gap-treat').click();
	await expect(panneau.getByTestId('rent-rest-keep')).not.toBeChecked();
	await expect(panneau.getByTestId('rent-rest-drop')).not.toBeChecked();
	await expect(panneau.getByTestId('rent-rest-history')).toHaveCount(0);
	await expect(confirmer).toBeDisabled();
	await capture(page, testInfo, '116-2a-seuil-panneau-sans-rappel');
	await panneau.getByTestId('rent-rest-keep').check();
	await confirmer.click();
	await expect(ligne(page, txGarde).getByTestId('proposal-gap-treated')).toContainText('il restera 0.03 à payer');
	await expect(accepter).toBeDisabled();

	await ligne(page, txAbandon).getByTestId('proposal-gap-treat').click();
	await panneau.getByTestId('rent-rest-drop').check();
	await confirmer.click();
	await expect(ligne(page, txAbandon).getByTestId('proposal-gap-treated')).toContainText(
		`Écart de 0.03 au compte ${arrondi.number}`,
	);
	await expect(accepter).toBeEnabled();
	await capture(page, testInfo, '116-2a-seuil-lignes-repondues');

	await accepter.click();
	await expect(ligne(page, txGarde)).toHaveCount(0, { timeout: 15000 });
	await expect(ligne(page, txAbandon)).toHaveCount(0);
	await expect(page.getByTestId('reconciliation-failed')).toHaveCount(0);
	expect(await reste(garde.factures[0].id)).toBe(0.03);
	expect(await reste(abandon.factures[0].id)).toBe(0);
	expect(await reste(abandon.factures[1].id)).toBe(1500);

	// Le loyer suivant du même bail : le rappel compte l'abandon, sans rien griser.
	const suivant = await credit('1499.97', 'Boris Savoy');
	await ouvrirListe(page, suivant);
	await ligne(page, suivant).getByTestId('proposal-gap-treat').click();
	await expect(panneau.getByTestId('rent-rest-history')).toContainText(': 1.');
	await expect(panneau.getByTestId('rent-rest-drop')).toBeEnabled();
	await capture(page, testInfo, '116-2a-seuil-panneau-avec-rappel');
});

test('la fenêtre, trois centimes en moins : la question d’un loyer seul, un compte vide pour deux', async ({
	page,
}, testInfo) => {
	const a = await loyers(page, 'Alix Perret');
	const b = await loyers(page, 'Boris Savoy');
	const seul = await credit('1499.97', 'Fondation Exemple');
	const deux = await credit('2999.97', 'Fondation Exemple');

	const premiere = await openGroup(page, bankAccountId, seul);
	await add(premiere.modal, a.factures[0].number, a.factures[0].id);
	await expect(premiere.modal.getByTestId('group-rent-question')).toBeVisible();
	await expect(premiere.modal.getByTestId('rent-rest-keep')).not.toBeChecked();
	await expect(premiere.modal.getByTestId('rent-rest-drop')).not.toBeChecked();
	await expect(premiere.modal.getByTestId('group-submit')).toBeDisabled();
	await capture(page, testInfo, '116-2a-fenetre-question');

	const seconde = await openGroup(page, bankAccountId, deux);
	await add(seconde.modal, a.factures[0].number, a.factures[0].id);
	await add(seconde.modal, b.factures[0].number, b.factures[0].id);
	await expect(seconde.modal.getByTestId('group-rent-question')).toHaveCount(0);
	await expect(
		seconde.modal.getByTestId('group-account-section').locator('input[aria-autocomplete="list"]'),
	).toHaveValue('');
	await expect(seconde.modal.getByTestId('group-submit')).toBeDisabled();
	await capture(page, testInfo, '116-2a-fenetre-deux-loyers');
});

test('les autres états : sans compte d’arrondi, nom douteux, loyers tronqués, facture ordinaire', async ({
	page,
}, testInfo) => {
	await loyers(page, 'Alix Perret');
	await loyers(page, 'Anna Maria Exemple');
	const client = await createContactWithAddressViaApi(page, 'Carine Rochat');
	const ordinaire = await clientInvoice(ctx, client, '800.00', AUJOURDHUI);
	const txLoyer = await credit('1499.97', 'Alix Perret');
	const txDouteux = await credit('1400.00', 'Exemple Anna');
	const txInconnu = await credit('799.00', 'Fondation Exemple');

	// La lecture coupée demanderait plus de 200 loyers : le champ se pose sur la réponse réelle.
	await page.route('**/api/v1/reconciliation/proposals?**', async (route) => {
		const reponse = await route.fetch();
		const corps = (await reponse.json()) as { proposals: Array<Record<string, unknown>> };
		for (const p of corps.proposals) {
			if (p.bankTransactionId === txInconnu) Object.assign(p, { candidates: [], rentsTruncated: true });
		}
		return route.fulfill({ response: reponse, json: corps });
	});
	await setDesignatedAccountsViaApi(page, { defaultRoundingAccountId: null });
	await ouvrirListe(page, txLoyer);
	await expect(ligne(page, txInconnu).getByTestId('proposal-rents-truncated')).toBeVisible();
	await expect(ligne(page, txDouteux).getByTestId('proposal-review-confirm')).toBeVisible();
	await capture(page, testInfo, '116-2a-nom-douteux-et-loyers-tronques');

	await ligne(page, txLoyer).getByTestId('proposal-gap-treat').click();
	const panneau = page.getByTestId('rent-rest-panel');
	await expect(panneau.getByTestId('rent-rest-drop')).toBeDisabled();
	await expect(panneau.getByTestId('rent-rest-keep')).toBeEnabled();
	await capture(page, testInfo, '116-2a-seuil-sans-compte-d-arrondi');

	const { modal } = await openGroup(page, bankAccountId, txInconnu);
	await add(modal, ordinaire.number, ordinaire.id);
	await expect(modal.getByTestId('group-loss-notice')).toBeVisible();
	await expect(modal.getByTestId('group-rent-partial')).toHaveCount(0);
	await capture(page, testInfo, '116-2a-fenetre-facture-ordinaire');
});

// #2370 (D5) — la fenêtre règle la facture par sa fiche, qui ne connaît pas la transaction : elle
// relit donc les écritures semblables avant de payer.
test('écriture semblable passée pendant la saisie : rien n’est payé, la ligne revient signalée, puis le geste confirmé aboutit', async ({
	page,
}, testInfo) => {
	const { factures } = await loyers(page, 'Alix Perret');
	const tx = await credit('1400.00', 'Fondation Exemple');
	const { ligne: l, modal } = await openGroup(page, bankAccountId, tx);
	await add(modal, factures[0].number, factures[0].id);

	const banque = (
		(await (await ctx.get('/api/v1/bank-accounts')).json()) as Array<{ id: number; journalAccountId: number }>
	).find((b) => b.id === bankAccountId)!;
	const ecriture = await ctx.post('/api/v1/journal-entries', {
		data: {
			entryDate: AUJOURDHUI,
			journal: 'Banque',
			description: 'Encaissement déjà saisi',
			lines: [
				{ accountId: banque.journalAccountId, debit: '1400.00', credit: '0' },
				{ accountId: arrondi.id, debit: '0', credit: '1400.00' },
			],
		},
	});
	expect(ecriture.status(), await ecriture.text()).toBe(201);

	await modal.getByTestId('group-submit').click();
	await expect(modal).toHaveCount(0, { timeout: 15000 });
	await expect(page.locator('[data-sonner-toast][data-type="error"]')).toContainText(
		'Rien n’a été enregistré : une écriture qui ressemble à cette transaction existe déjà.',
	);
	await expect(page.locator(`[data-testid="already-booked-warning"][data-tx-id="${tx}"]`)).toBeVisible();
	expect(await reste(factures[0].id)).toBe(1500);
	expect(await genresDeReglement(factures[0].id)).toEqual([]);
	await capture(page, testInfo, '2370-reglement-de-facture-refuse');

	await l.getByTestId('group-settlement-button').click();
	await page.getByTestId('already-booked-confirm-continue').click();
	await add(modal, factures[0].number, factures[0].id);
	await modal.getByTestId('group-submit').click();
	await expect(modal).toHaveCount(0, { timeout: 15000 });
	await expect(l).toHaveCount(0);
	expect(await reste(factures[0].id)).toBe(100);
});
