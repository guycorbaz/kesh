/**
 * fix-2348 (#2348, #2349, #2350) — les messages de la réconciliation qui conseillaient un geste
 * faux disent un constat, une mise en garde, et renvoient au manuel. Contre l'API réelle, sans
 * interception : un débit dont le montant est retenu par un lot en cours, puis un débit sans
 * écriture correspondante.
 *
 * C'est aussi la recette visuelle : une capture de chaque message, dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du test.
 *
 * Montants uniques à chaque exécution ; en `finally`, le lot est annulé et l'import supprimé.
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type Locator, type Page, type TestInfo } from '@playwright/test';
import path from 'path';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createManualDebitStatementViaApi,
	createSupplierInvoiceViaApi,
	openGroup,
	todayInZurich,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';

const LOT =
	"Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois.";
const VERIFIER =
	"Avant toute écriture, vérifiez que ce mouvement n'est pas déjà dans vos livres et qu'il ne règle aucune facture encore ouverte.";
const RENVOI = 'La marche à suivre est au manuel, « Quel geste pour quel paiement ».';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.beforeEach(async ({ page }) => {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

/** Un montant propre à l'exécution, entre `base` et `base + 100` francs. */
function montantUnique(base: number): string {
	return ((base * 100 + (Date.now() % 10000)) / 100).toFixed(2);
}

/** Un débit seul sur le compte ; rend l'import et sa transaction. */
async function debit(page: Page, bankAccountId: number, amount: string, nom: string) {
	const importId = await createManualDebitStatementViaApi(page, {
		bankAccountId,
		bookingDate: todayInZurich(),
		amount,
		counterpartyName: nom,
		details: nom,
	});
	const ctx = await authedApiContext(page);
	try {
		const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
			transactions: Array<{ id: number }>;
		};
		expect(detail.transactions).toHaveLength(1);
		return { importId, txId: detail.transactions[0].id };
	} finally {
		await disposeContextSafe(ctx);
	}
}

type Compte = { id: number; number: string; version: number };

/** Un compte qui porte le rôle des créanciers : l'avis suit le rôle, que le jeu d'essai n'attribue pas. */
async function compteCreanciers(page: Page): Promise<{ compte: Compte; retirer: () => Promise<void> }> {
	const ctx = await authedApiContext(page);
	try {
		const comptes = (await (await ctx.get('/api/v1/accounts')).json()) as Array<
			Compte & { role: string | null }
		>;
		const deja = comptes.find((a) => a.role === 'Payable');
		if (deja) return { compte: deja, retirer: async () => {} };
		const name = 'Créanciers fix-2348';
		const res = await ctx.post('/api/v1/accounts', {
			data: {
				number: `20${Date.now() % 1000000}`,
				name,
				accountType: 'Liability',
				parentId: null,
				role: 'Payable',
			},
		});
		expect(res.ok(), await res.text()).toBeTruthy();
		const compte = (await res.json()) as Compte;
		return {
			compte,
			// Le rôle est unique par société : le rendre aux specs suivantes.
			retirer: async () => {
				const c = await authedApiContext(page);
				try {
					const put = await c.put(`/api/v1/accounts/${compte.id}`, {
						data: {
							name,
							accountType: 'Liability',
							role: null,
							postable: true,
							version: compte.version,
						},
					});
					expect(put.ok(), await put.text()).toBeTruthy();
				} finally {
					await disposeContextSafe(c);
				}
			},
		};
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Le message porte ces phrases, à la suite ; le test de catalogue tient qu'il finit par elles. */
async function contientSuite(message: Locator, ...suite: string[]) {
	await expect(message).toContainText(suite.join(' '));
}

test('débit retenu par un lot : l’avis de la ligne, la fenêtre groupée et la fiche renvoient au manuel', async ({
	page,
}, testInfo) => {
	const unique = `${Date.now()}`;
	const today = todayInZurich();
	const amount = montantUnique(600);
	const bankAccountId = await wiredBankAccountViaApi(page, 'LI21088100002324013AA');
	const { supplierInvoiceId } = await createSupplierInvoiceViaApi(page, {
		supplierName: `Fournisseur conseils ${unique}`,
		number: `FC-${unique}`,
		paymentReference: null,
		invoiceDate: today,
		dueDate: today,
		amount,
		creditorIban: 'CH5604835012345678009',
	});
	const ctx = await authedApiContext(page);
	let batchId: number | null = null;
	let importId: number | null = null;
	try {
		const res = await ctx.post('/api/v1/payment-batches', {
			data: {
				bankAccountId,
				requestedExecutionDate: today,
				supplierInvoiceIds: [supplierInvoiceId],
			},
		});
		expect(res.ok(), await res.text()).toBeTruthy();
		const corps = (await res.json()) as { batch: { id: number } | null; failed?: unknown };
		expect(corps.batch, JSON.stringify(corps.failed)).toBeTruthy();
		batchId = corps.batch!.id;
		const d = await debit(page, bankAccountId, amount, `Fournisseur conseils ${unique}`);
		importId = d.importId;

		const { ligne, modal } = await openGroup(page, bankAccountId, d.txId);
		const retenu = modal.getByTestId('group-held-by-batch');
		await expect(retenu).toContainText(`lot de paiement n° ${batchId}`);
		await contientSuite(retenu, LOT, RENVOI);
		await modal.screenshot({ path: capturePath(testInfo, 'fix-2348-fenetre-groupee-lot') });
		await modal.getByTestId('group-cancel').click();
		await expect(modal).toHaveCount(0);

		const avis = ligne.getByTestId('proposal-notice');
		await expect(avis).toContainText(`lot de paiement n° ${batchId}`);
		await contientSuite(avis, LOT, RENVOI);
		await ligne.scrollIntoViewIfNeeded();
		await page.screenshot({ path: capturePath(testInfo, 'fix-2348-avis-du-lot') });

		await page.goto(`/supplier-invoices/${supplierInvoiceId}`);
		const fiche = page.getByTestId('supplier-invoice-pay-in-batch');
		await expect(fiche).toContainText('« Quel geste pour quel paiement »');
		await expect(fiche).not.toContainText('confirmez');
		await fiche.screenshot({ path: capturePath(testInfo, 'fix-2348-fiche-en-lot') });
	} finally {
		if (batchId !== null) await ctx.post(`/api/v1/payment-batches/${batchId}/cancel`, { data: {} });
		if (importId !== null) await ctx.delete(`/api/v1/bank-imports/${importId}`);
		await disposeContextSafe(ctx);
	}
});

test('débit sans écriture : la fenêtre de rattachement et l’avis des créanciers renvoient au manuel', async ({
	page,
}, testInfo) => {
	const bankAccountId = await wiredBankAccountViaApi(page, 'LI21088100002324013AA');
	const ctx = await authedApiContext(page);
	let importId: number | null = null;
	let retirer: (() => Promise<void>) | null = null;
	try {
		const d = await debit(page, bankAccountId, montantUnique(800), `Débit seul ${Date.now()}`);
		importId = d.importId;
		const creanciers = await compteCreanciers(page);
		const { compte } = creanciers;
		retirer = creanciers.retirer;

		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${d.txId}"]`);
		await expect(ligne).toBeVisible({ timeout: 10000 });

		await ligne.getByTestId('link-settlement-button').click();
		const rattacher = page.getByTestId('link-settlement-modal');
		await contientSuite(rattacher.getByTestId('link-entries-empty-debit'), VERIFIER, RENVOI);
		await rattacher.screenshot({ path: capturePath(testInfo, 'fix-2348-rattachement-vide') });
		await rattacher.getByTestId('link-cancel').click();
		await expect(rattacher).toHaveCount(0);

		await ligne.getByTestId('manual-match-button').click();
		const manuelle = page.getByTestId('manual-match-modal');
		await manuelle.locator('input[aria-autocomplete="list"]').fill(compte.number);
		await manuelle.getByRole('option').filter({ hasText: compte.number }).click();
		const avis = manuelle.getByTestId('counterparty-claim-account-notice');
		await expect(avis).toContainText('ne règle aucune facture fournisseur');
		await contientSuite(avis, RENVOI);
		await manuelle.screenshot({ path: capturePath(testInfo, 'fix-2348-avis-creanciers') });
	} finally {
		// Le rôle d'abord : une suppression qui lève ne doit pas empêcher de le rendre.
		await retirer?.();
		if (importId !== null) await ctx.delete(`/api/v1/bank-imports/${importId}`);
		await disposeContextSafe(ctx);
	}
});
