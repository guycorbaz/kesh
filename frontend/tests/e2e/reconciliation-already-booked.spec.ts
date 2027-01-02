/**
 * Story 34-4 (#828, AC-10) — une transaction qui semble déjà comptabilisée est signalée sur la
 * page *Réconciliation*, et *Écriture manuelle* demande confirmation avant d'ouvrir son dialogue.
 *
 * C'est le seul test qui voit le champ `alreadyBooked` traverser la frontière HTTP jusqu'à
 * l'écran (`CLAUDE.md`, § *E2E*) : Vitest teste le texte à partir d'une réponse simulée, les
 * tests Rust le calcul du champ, et ni l'un ni l'autre ne voit une clé qui disparaîtrait entre
 * les deux.
 *
 * Parcours : un Comptable saisit par l'API une écriture `D charge / C banque` d'un montant
 * unique, puis un relevé dont un **débit** l'égale (`createManualDebitStatementViaApi`) ;
 * *Réconciliation* : la ligne porte l'avertissement (a) ; *Écriture manuelle* → la confirmation
 * nomme la transaction → *Annuler* → aucun dialogue d'écriture ; *Rattacher à une écriture
 * existante* → l'écriture → la ligne quitte la liste. Le second côté d'un virement (b) est
 * couvert par les tests HTTP (AC-2) et Vitest (AC-5) ; un E2E à deux comptes bancaires n'est pas
 * exigé (choix C-e342-8).
 *
 * Depuis la revue P1 (B1-7) : *Écriture manuelle* → *Continuer quand même* ouvre le dialogue
 * d'écriture, fermé sans rien passer, avant le rattachement.
 *
 * ⚠️ Montant UNIQUE à chaque exécution (base partagée entre specs). En `finally` : rattachement
 * annulé (l'écriture saisie est contre-passée) ou, si le test a échoué avant, écriture
 * contre-passée directement (revue P1, E1-7) ; import supprimé.
 *
 * # Recette visuelle
 *
 * Captures de la ligne signalée et de la confirmation, dans `KESH_E2E_CAPTURES_DIR` s'il est
 * posé, sinon dans le dossier de sortie du test. Schéma clair seulement (Kesh n'a pas de thème
 * sombre).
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
	createManualDebitStatementViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';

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

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test. */
function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

test('une transaction déjà comptabilisée est signalée, et Écriture manuelle demande confirmation (#828)', async ({
	page,
}, testInfo) => {
	await login(page);
	const cents = 60000 + (Date.now() % 30000);
	const amount = (cents / 100).toFixed(2);
	const unique = `${Date.now()}${Math.floor(Math.random() * 1000)}`;
	const today = todayInZurich();
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const ctx = await authedApiContext(page);
	let importId: number | null = null;
	let txId: number | null = null;
	let journalEntryId: number | null = null;
	let rattachee = false;
	try {
		const ba = (
			(await (await ctx.get('/api/v1/bank-accounts')).json()) as Array<{
				id: number;
				journalAccountId: number | null;
			}>
		).find((b) => b.id === bankAccountId);
		expect(ba?.journalAccountId, 'compte bancaire relié au grand livre').toBeTruthy();
		const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as Array<{
			id: number;
			accountType: string;
			active: boolean;
			postable: boolean;
		}>;
		const charge = accounts.find((a) => a.accountType === 'Expense' && a.active && a.postable);
		expect(charge, 'un compte de charge imputable').toBeTruthy();
		const entry = await ctx.post('/api/v1/journal-entries', {
			data: {
				entryDate: today,
				journal: 'Banque',
				description: `Dépense déjà payée 34-4 ${unique}`,
				lines: [
					{ accountId: charge!.id, debit: amount, credit: '0' },
					{ accountId: ba!.journalAccountId, debit: '0', credit: amount },
				],
			},
		});
		expect(entry.status(), await entry.text()).toBe(201);
		journalEntryId = ((await entry.json()) as { id: number }).id;

		const counterparty = `Fournisseur 34-4 ${unique}`;
		importId = await createManualDebitStatementViaApi(page, {
			bankAccountId,
			bookingDate: today,
			amount,
			counterpartyName: counterparty,
			details: `Paiement déjà comptabilisé ${unique}`,
		});
		const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
			transactions: Array<{ id: number }>;
		};
		expect(detail.transactions).toHaveLength(1);
		txId = detail.transactions[0].id;

		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
		await expect(ligne).toBeVisible({ timeout: 10000 });

		// (a) — l'avertissement, sous la ligne, au singulier : une écriture lui correspond.
		const avertissement = page.locator(
			`[data-testid="already-booked-warning"][data-tx-id="${txId}"]`,
		);
		await expect(avertissement).toHaveText(
			'Cette transaction semble déjà comptabilisée : une écriture non rapprochée du compte de la banque lui correspond. Rattachez-la (« Rattacher à une écriture existante ») plutôt que de passer une écriture : elle serait comptée deux fois.',
		);
		await page
			.locator('tbody')
			.screenshot({ path: capturePath(testInfo, 'e344-ligne-signalee') });

		// Écriture manuelle → la confirmation nomme la transaction → Annuler : aucun dialogue.
		await ligne.getByTestId('manual-match-button').click();
		const confirmation = page.getByTestId('already-booked-confirm');
		await expect(confirmation).toBeVisible();
		const item = confirmation.getByTestId('already-booked-confirm-item');
		await expect(item).toHaveCount(1);
		// Le serveur rend « -612.3 », « -700 » (`normalize`) ; l'écran, deux décimales (#1020). Le
		// montant de la spec reste sous 1000 : pas de séparateur des milliers.
		await expect(item).toContainText(`${(-Number(amount)).toFixed(2)} CHF`);
		await expect(item).toContainText(counterparty);
		await confirmation.screenshot({
			path: capturePath(testInfo, 'e344-confirmation-ecriture-manuelle'),
		});
		await confirmation.getByTestId('already-booked-confirm-cancel').click();
		await expect(confirmation).toBeHidden();
		await expect(page.getByTestId('manual-match-modal')).toHaveCount(0);

		// Revue P1 (B1-7, E1-3) : Écriture manuelle → Continuer quand même → le dialogue
		// d'écriture s'ouvre, en navigateur réel (deux dialogues qui se relaient) ; fermé sans rien
		// passer.
		await ligne.getByTestId('manual-match-button').click();
		await expect(confirmation).toBeVisible();
		await confirmation.getByTestId('already-booked-confirm-continue').click();
		const ecriture = page.getByTestId('manual-match-modal');
		await expect(ecriture).toBeVisible();
		await expect(confirmation).toHaveCount(0);
		await ecriture.getByTestId('manual-match-cancel').click();
		await expect(ecriture).toHaveCount(0);
		await expect(ligne).toBeVisible();

		// Rattacher à une écriture existante, sans confirmation → l'écriture → la ligne part.
		await ligne.getByTestId('link-settlement-button').click();
		await expect(page.getByTestId('already-booked-confirm')).toHaveCount(0);
		const modal = page.getByTestId('link-settlement-modal');
		const choix = modal.locator(
			`[data-testid="entry-candidate-radio"][data-entry-id="${journalEntryId}"]`,
		);
		await expect(choix).toBeVisible({ timeout: 10000 });
		await choix.check();
		await modal.getByTestId('link-submit').click();
		await expect(modal).toBeHidden();
		rattachee = true;
		await expect(ligne).toHaveCount(0);
		await expect(avertissement).toHaveCount(0);
	} finally {
		// Revue P1 (E1-7) : rattachée, l'annulation du rattachement contre-passe l'écriture ; sinon
		// (échec avant le rattachement), l'écriture est contre-passée directement — non rapprochée,
		// elle signalerait toute transaction de son montant dans les autres specs.
		if (rattachee && txId !== null) {
			await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
		} else if (journalEntryId !== null) {
			await ctx.post(`/api/v1/journal-entries/${journalEntryId}/reverse`);
		}
		if (importId !== null) await ctx.delete(`/api/v1/bank-imports/${importId}`);
		await disposeContextSafe(ctx);
	}
});

// #2370 — la page est ouverte, puis une écriture semblable est passée ailleurs (ici, par l'API) :
// au moment d'écrire, Kesh n'enregistre rien et le dit ; la ligne revient signalée, et le geste
// refait passe par la confirmation, qui aboutit. Société neuve à chaque test : aucune autre
// écriture ne ressemble à la transaction.
test.describe('écriture semblable passée après la lecture de la page (#2370)', () => {
	const REFUS = 'Rien n’a été enregistré : une écriture qui ressemble à cette transaction existe déjà.';
	const MONTANT = '612.35';

	test.beforeEach(async () => {
		await seedTestState('with-company');
	});

	/**
	 * Une règle, un débit qu'elle reconnaît, la page ouverte sur sa ligne ; `passerAilleurs` saisit
	 * ensuite l'écriture semblable, et `rapprochee` dit si la transaction porte une écriture.
	 */
	async function monter(page: Page) {
		await page.emulateMedia({ colorScheme: 'light' });
		await login(page);
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		const today = todayInZurich();
		const ba = (
			(await (await ctx.get('/api/v1/bank-accounts')).json()) as Array<{ id: number; journalAccountId: number }>
		).find((b) => b.id === bankAccountId)!;
		const charge = (
			(await (await ctx.get('/api/v1/accounts')).json()) as Array<{
				id: number;
				number: string;
				accountType: string;
				active: boolean;
				postable: boolean;
			}>
		).find((a) => a.accountType === 'Expense' && a.active && a.postable)!;
		const regle = await ctx.post('/api/v1/reconciliation/rules', {
			data: {
				label: 'Télécom',
				matchType: 'counterparty_contains',
				matchValue: 'Télécom Exemple',
				counterpartyAccountId: charge.id,
			},
		});
		expect(regle.status(), await regle.text()).toBe(201);
		const importId = await createManualDebitStatementViaApi(page, {
			bankAccountId,
			bookingDate: today,
			amount: MONTANT,
			counterpartyName: 'Télécom Exemple SA',
			details: 'Abonnement',
		});
		const lireTx = async () =>
			(
				(await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
					transactions: Array<{ id: number; matchedEntryId: number | null }>;
				}
			).transactions[0];
		const txId = (await lireTx()).id;
		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
		await expect(ligne).toBeVisible({ timeout: 10000 });
		const avertissement = page.locator(`[data-testid="already-booked-warning"][data-tx-id="${txId}"]`);
		await expect(avertissement).toHaveCount(0);
		return {
			ctx,
			charge,
			ligne,
			avertissement,
			rapprochee: async () => (await lireTx()).matchedEntryId !== null,
			passerAilleurs: async () => {
				const r = await ctx.post('/api/v1/journal-entries', {
					data: {
						entryDate: today,
						journal: 'Banque',
						description: 'Abonnement déjà saisi',
						lines: [
							{ accountId: charge.id, debit: MONTANT, credit: '0' },
							{ accountId: ba.journalAccountId, debit: '0', credit: MONTANT },
						],
					},
				});
				expect(r.status(), await r.text()).toBe(201);
			},
		};
	}

	test('Accepter : refusé dans les échecs partiels, puis confirmé', async ({ page }, testInfo) => {
		const m = await monter(page);
		await m.ligne.getByTestId('tx-checkbox').check();
		await m.passerAilleurs();
		await page.getByTestId('reconciliation-accept-btn').click();

		await expect(page.getByTestId('reconciliation-failed-item')).toContainText(REFUS);
		await expect(m.avertissement).toBeVisible();
		expect(await m.rapprochee()).toBe(false);
		await page.screenshot({ path: capturePath(testInfo, '2370-lot-refuse'), fullPage: true });

		await m.ligne.getByTestId('tx-checkbox').check();
		await page.getByTestId('reconciliation-accept-btn').click();
		await page.getByTestId('already-booked-confirm-continue').click();
		await expect(m.ligne).toHaveCount(0);
		expect(await m.rapprochee()).toBe(true);
		await disposeContextSafe(m.ctx);
	});

	test('Écriture manuelle : la fenêtre se ferme, la ligne revient signalée, puis confirmée', async ({
		page,
	}, testInfo) => {
		const m = await monter(page);
		const fenetre = page.getByTestId('manual-match-modal');
		const saisir = async () => {
			await expect(fenetre).toBeVisible();
			const champ = fenetre.locator('input[aria-autocomplete="list"]');
			await champ.fill(m.charge.number);
			await fenetre.getByRole('option').filter({ hasText: m.charge.number }).first().click();
			await fenetre.getByTestId('manual-match-submit').click();
			await expect(fenetre).toHaveCount(0);
		};
		await m.ligne.getByTestId('manual-match-button').click();
		await m.passerAilleurs();
		await saisir();

		await expect(page.locator('[data-sonner-toast][data-type="error"]')).toContainText(REFUS);
		await expect(m.avertissement).toBeVisible();
		expect(await m.rapprochee()).toBe(false);
		await page.screenshot({ path: capturePath(testInfo, '2370-ecriture-manuelle-refusee'), animations: 'disabled' });

		await m.ligne.getByTestId('manual-match-button').click();
		await expect(page.getByTestId('already-booked-confirm-continue')).toBeVisible();
		await page.screenshot({
			path: capturePath(testInfo, '2370-reouverture-confirmation'),
			animations: 'disabled',
		});
		await page.getByTestId('already-booked-confirm-continue').click();
		await saisir();
		await expect(m.ligne).toHaveCount(0);
		expect(await m.rapprochee()).toBe(true);
		await disposeContextSafe(m.ctx);
	});

	test('Éclater : la fenêtre se ferme, la ligne revient signalée', async ({ page }, testInfo) => {
		const m = await monter(page);
		await m.ligne.getByTestId('split-button').click();
		await m.passerAilleurs();
		const fenetre = page.getByTestId('transaction-split-modal');
		await expect(fenetre).toBeVisible();
		for (const [i, montant] of [
			[0, '600.00'],
			[1, '12.35'],
		] as const) {
			const rangee = fenetre.getByTestId(`split-row-${i}`);
			await rangee.locator('input[aria-autocomplete="list"]').fill(m.charge.number);
			await fenetre.getByRole('option').filter({ hasText: m.charge.number }).first().click();
			await fenetre.getByTestId(`split-amount-${i}`).fill(montant);
			await fenetre.getByTestId(`split-description-${i}`).fill(`Part ${i + 1}`);
		}
		await fenetre.getByTestId('split-submit').click();
		await expect(fenetre).toHaveCount(0);
		await expect(page.locator('[data-sonner-toast][data-type="error"]')).toContainText(REFUS);
		await expect(m.avertissement).toBeVisible();
		expect(await m.rapprochee()).toBe(false);
		await page.screenshot({ path: capturePath(testInfo, '2370-eclatement-refuse'), animations: 'disabled' });
		await disposeContextSafe(m.ctx);
	});
});
