/**
 * Story 43-3 (#823) — « Régler des factures… » : une transaction du relevé règle plusieurs
 * factures, ajoutées une à une par recherche, avec l'écart et son compte.
 *
 * C'est le seul test qui voit les identifiants des factures et le compte de l'écart traverser la
 * frontière HTTP jusqu'à `POST /reconciliation/accept` (`invoice_group`, `supplier_invoice_group`),
 * et la recherche (`GET …/group-candidates`) en revenir (`CLAUDE.md`, § *E2E*).
 *
 * Se joue sur la branche réunie (43-1a, 43-1b et 43-2 fusionnées), fiche 43-3, § *Planning*.
 *
 * ⚠️ **Montants et références UNIQUES à chaque exécution** (patron de
 * `reconciliation-link.spec.ts`) : prix des factures et contreparties tirés de l'horloge. En
 * `finally` : groupe annulé, factures annulées (avoir) quand l'API le permet, import supprimé,
 * comptes désignés restaurés.
 *
 * ⚠️ **Sélecteurs par `data-testid`** (garde KF-043, #326).
 *
 * # Recette visuelle (AC8)
 *
 * Captures en thème clair, dans `KESH_E2E_CAPTURES_DIR` s'il est posé (en recette :
 * `kesh-gate-logs/e433/captures/`), sinon dans la sortie du test. Hors dépôt.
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
	clientScene,
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi as creditStatement,
	createManualDebitStatementViaApi,
	createSupplierInvoiceViaApi,
	expenseAccount,
	openGroup,
	setDesignatedAccountsViaApi,
	sumCents,
	todayInZurich,
	wiredBankAccountViaApi,
	type DesignatedAccounts,
	type PlanAccount as Account,
} from './helpers/api-fixtures';
import { contrastRatio } from './helpers/contrast';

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

/** Le nettoyage : groupe annulé s'il a été passé, import supprimé. */
async function cleanup(ctx: APIRequestContext, txId: number, importId: number) {
	await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
	await ctx.delete(`/api/v1/bank-imports/${importId}`);
}

test.describe('Règlement groupé — l’écran (Story 43-3, #823)', () => {
	let before: DesignatedAccounts | null = null;
	let fees: Account;
	let rounding: Account;

	test.beforeEach(async ({ page }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			fees = await expenseAccount(ctx, 'Frais bancaires 43-3');
			rounding = await expenseAccount(ctx, 'Différences d’arrondi 43-3');
		} finally {
			await disposeContextSafe(ctx);
		}
		before = await setDesignatedAccountsViaApi(page, {
			defaultRoundingAccountId: rounding.id,
			defaultBankFeesAccountId: fees.id,
			// Sans arrondi des pièces à 5 centimes : le reste dû suit les lignes (cas 20.01).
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

	test('deux factures de deux clients, moins-payé de 0.40 sur un compte choisi, puis annulation', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'moins', -40);
		try {
			const { ligne, modal } = await openGroup(page, s.bankAccountId, s.txId);
			// Aucune présélection ; la recherche est préremplie par la contrepartie.
			await expect(modal.getByTestId('group-imputed-empty')).toBeVisible();
			await expect(modal.getByTestId('group-search-input')).toHaveValue(`Groupe A ${s.unique}`);
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-modale-vide') });

			await add(modal, s.fa.number, s.fa.id);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-une-facture') });
			await add(modal, s.fb.number, s.fb.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Moins-payé de 0.40');
			// Le texte de l'écart reste lisible (L-4, P2) : contraste sur son fond. Les couleurs
			// calculées (souvent `oklab(…)` avec Tailwind 4) passent par un canevas 1 × 1, qui
			// rend leurs composantes sRGB.
			const couleurs = await modal.getByTestId('group-gap').evaluate((el) => {
				const enRgb = (css: string): [number, number, number] => {
					const c = document.createElement('canvas');
					c.width = 1;
					c.height = 1;
					const g = c.getContext('2d')!;
					g.fillStyle = '#ffffff';
					g.fillRect(0, 0, 1, 1);
					g.fillStyle = css;
					g.fillRect(0, 0, 1, 1);
					const [r, v, b] = g.getImageData(0, 0, 1, 1).data;
					return [r, v, b];
				};
				let fond = 'rgb(255, 255, 255)';
				for (let n: Element | null = el; n; n = n.parentElement) {
					const bg = getComputedStyle(n).backgroundColor;
					if (bg && bg !== 'transparent' && !/rgba\(.*,\s*0\)$/.test(bg)) {
						fond = bg;
						break;
					}
				}
				return { texte: enRgb(getComputedStyle(el).color), fond: enRgb(fond) };
			});
			expect(contrastRatio(couleurs.texte, couleurs.fond)).toBeGreaterThanOrEqual(4.5);
			// Story 101-9b (Q-j) : plusieurs factures client payées moins au-delà du seuil — aucun
			// compte proposé ; *Enregistrer* attend le choix de l'utilisateur.
			const champ = modal.locator('input[aria-autocomplete="list"]');
			await expect(champ).toHaveValue('');
			await expect(modal.getByTestId('group-account-hint')).toHaveText(
				'Kesh ne propose pas de compte pour cet écart : choisissez-en un.',
			);
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await champ.fill(fees.number);
			await modal.getByRole('option', { name: new RegExp(fees.number) }).first().click();
			await expect(champ).toHaveValue(`${fees.number} — ${fees.name}`);
			await expect(modal.getByTestId('group-submit')).toBeEnabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-moins-paye-compte-choisi') });

			const accept = page.waitForRequest(
				(r) => r.url().includes('/api/v1/reconciliation/accept') && r.method() === 'POST',
			);
			await modal.getByTestId('group-submit').click();
			const body = (await accept).postDataJSON() as { proposals: unknown[] };
			expect(body.proposals).toEqual([
				{
					type: 'invoice_group',
					bankTransactionId: s.txId,
					invoiceIds: [s.fa.id, s.fb.id],
					differenceAccountId: fees.id,
				},
			]);
			await expect(modal).toBeHidden();
			await expect(page.getByTestId('reconciliation-success')).toHaveText(
				/^\s*1\s+opération\(s\) réussie\(s\)\.\s*$/,
			);
			// Sonde négative : la transaction rapprochée n'offre plus le bouton.
			await expect(ligne).toHaveCount(0);

			const view = (await (
				await s.ctx.get(`/api/v1/reconciliation/transactions/${s.txId}`)
			).json()) as { kind: string; gap: string; groupedInvoices: Array<{ id: number }> };
			expect(view.kind).toBe('grouped_settlement');
			expect(view.gap).toBe('-0.40');
			expect(view.groupedInvoices.map((g) => g.id).sort()).toEqual([s.fa.id, s.fb.id].sort());

			// L'annulation, depuis le détail de l'import : les deux factures, l'écart et son compte.
			await page.goto(`/bank-import/${s.importId}`);
			const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${s.txId}"]`);
			await row.getByTestId('detail-tx-cancel-reconciliation').click();
			const dialog = page.getByTestId('reconciliation-cancel-dialog');
			await expect(dialog.getByTestId('reconciliation-cancel-group-invoice')).toHaveCount(2);
			await expect(dialog.getByTestId('reconciliation-cancel-group-gap')).toContainText(fees.number);
			await dialog.screenshot({ path: capturePath(testInfo, '43-3-annulation-groupe') });
			await dialog.getByTestId('reconciliation-cancel-submit').click();
			await expect(row.getByTestId('detail-tx-cancel-reconciliation')).toHaveCount(0);
			for (const f of [s.fa, s.fb]) {
				const inv = (await (await s.ctx.get(`/api/v1/invoices/${f.id}`)).json()) as { paidAt: string | null };
				expect(inv.paidAt, `${f.number} rouverte`).toBeNull();
			}
		} finally {
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('trop-perçu de 0.40 sur un compte choisi', async ({ page }, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'trop', 40);
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Trop-perçu de 0.40');
			const champ = modal.locator('input[aria-autocomplete="list"]');
			// Story 101-9b (Q-g) : l'excédent d'un client au-delà du seuil — aucun compte proposé.
			await expect(champ).toHaveValue('');
			// Choisir un compte : les frais bancaires.
			await champ.fill(fees.number);
			await modal.getByRole('option', { name: new RegExp(fees.number) }).first().click();
			await expect(champ).toHaveValue(`${fees.number} — ${fees.name}`);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-trop-percu') });
			const accept = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept'));
			await modal.getByTestId('group-submit').click();
			expect(((await accept).postDataJSON() as { proposals: Array<{ differenceAccountId: number }> }).proposals[0].differenceAccountId).toBe(fees.id);
			await expect(modal).toBeHidden();
		} finally {
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('écart nul : aucun compte demandé ; écart trop grand : Enregistrer reste inactif', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'grand', -600);
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			await expect(modal.getByTestId('group-gap')).toHaveText(
				'Écart trop grand : moins-payé de 6.00 (au plus 5.00)',
			);
			await expect(modal.getByTestId('group-block-hint')).toContainText('L’écart dépasse le plafond admis');
			await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-ecart-trop-grand') });
		} finally {
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
		const z = await clientScene(page, TEST_IBAN, 'nul', 0);
		try {
			const { modal } = await openGroup(page, z.bankAccountId, z.txId);
			await add(modal, z.fa.number, z.fa.id);
			await add(modal, z.fb.number, z.fb.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Aucun écart');
			await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-ecart-nul') });
			const accept = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept'));
			await modal.getByTestId('group-submit').click();
			expect(((await accept).postDataJSON() as { proposals: Array<Record<string, unknown>> }).proposals[0]).not.toHaveProperty('differenceAccountId');
			await expect(modal).toBeHidden();
		} finally {
			await cleanup(z.ctx, z.txId, z.importId);
			await disposeContextSafe(z.ctx);
		}
	});

	test('deux restes sous le centime payés 20.01 : aucun écart, aucun compte demandé', async ({ page }, testInfo) => {
		const unique = `${Date.now()}-centime`;
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		const c = await createContactWithAddressViaApi(page, `Centime ${unique}`);
		// 0.5 × 20.01 = 10.005 : un reste dû à fraction de centime (à vérifier sur l'API réelle).
		const f1 = await clientInvoice(ctx, c, '20.01', today, '0.5');
		const f2 = await clientInvoice(ctx, c, '20.01', today, '0.5');
		const { importId, txId } = await creditStatement(ctx, {
			bankAccountId,
			bookingDate: today,
			amount: '20.01',
			counterpartyName: `Centime ${unique}`,
			details: `Centime ${unique}`,
		});
		try {
			const { modal } = await openGroup(page, bankAccountId, txId);
			await add(modal, f1.number, f1.id);
			await add(modal, f2.number, f2.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Aucun écart');
			await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
			await expect(modal.getByTestId('group-submit')).toBeEnabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-sous-le-centime') });
		} finally {
			await cleanup(ctx, txId, importId);
			await disposeContextSafe(ctx);
		}
	});

	test('un compte de créance choisi pour l’écart est refusé, et la phrase le dit sous le sélecteur', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'creance', -40);
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			const champ = modal.locator('input[aria-autocomplete="list"]');
			await champ.fill('1100');
			await modal.getByRole('option', { name: /1100/ }).first().click();
			await modal.getByTestId('group-submit').click();
			await expect(modal.getByTestId('group-account-error')).toHaveText(
				'Le compte choisi pour l’écart est le compte de créance (ou de dette) d’une facture du groupe : choisissez-en un autre.',
			);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-compte-refuse-creance') });
		} finally {
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('une ligne signalée « déjà comptabilisée » demande confirmation avant la modale', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'deja', 0);
		let entryId: number | null = null;
		try {
			const ba = ((await (await s.ctx.get('/api/v1/bank-accounts')).json()) as Array<{
				id: number;
				journalAccountId: number | null;
			}>).find((b) => b.id === s.bankAccountId);
			const entry = await s.ctx.post('/api/v1/journal-entries', {
				data: {
					entryDate: todayInZurich(),
					journal: 'Banque',
					description: `Déjà comptabilisée 43-3 ${s.unique}`,
					lines: [
						{ accountId: ba!.journalAccountId, debit: s.amount, credit: '0' },
						{ accountId: fees.id, debit: '0', credit: s.amount },
					],
				},
			});
			expect(entry.status(), await entry.text()).toBe(201);
			entryId = ((await entry.json()) as { id: number }).id;

			await page.goto('/reconciliation');
			await page.getByTestId('bank-account-select').selectOption(s.bankAccountId.toString());
			const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${s.txId}"]`);
			await expect(ligne).toBeVisible({ timeout: 10000 });
			await ligne.getByTestId('group-settlement-button').click();
			const confirmation = page.getByTestId('already-booked-confirm');
			await expect(confirmation).toBeVisible();
			await page.screenshot({ path: capturePath(testInfo, '43-3-deja-comptabilisee') });
			await confirmation.getByTestId('already-booked-confirm-cancel').click();
			await expect(page.getByTestId('group-settlement-modal')).toHaveCount(0);
			await ligne.getByTestId('group-settlement-button').click();
			await page.getByTestId('already-booked-confirm-continue').click();
			await expect(page.getByTestId('group-settlement-modal')).toBeVisible();
		} finally {
			if (entryId !== null) {
				await s.ctx.post(`/api/v1/journal-entries/${entryId}/reverse`, { data: {} });
			}
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	// D6 — retirable avec le commit fournisseur si la 43-1b sort.
	test('un débit règle deux factures fournisseur (D6)', async ({ page }, testInfo) => {
		const unique = `${Date.now()}-fourn`;
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		const base = 20000 + (Date.now() % 20000);
		const a = (base / 100).toFixed(2);
		const b = ((base + 1100) / 100).toFixed(2);
		const s1 = await createSupplierInvoiceViaApi(page, {
			supplierName: `Fournisseur A ${unique}`,
			number: `FA-${unique}`,
			paymentReference: null,
			invoiceDate: today,
			dueDate: today,
			amount: a,
		});
		const s2 = await createSupplierInvoiceViaApi(page, {
			supplierName: `Fournisseur B ${unique}`,
			number: `FB-${unique}`,
			paymentReference: null,
			invoiceDate: today,
			dueDate: today,
			amount: b,
		});
		const debit = ((sumCents(a, b) + 40) / 100).toFixed(2);
		const importId = await createManualDebitStatementViaApi(page, {
			bankAccountId,
			bookingDate: today,
			amount: debit,
			counterpartyName: `Fournisseur A ${unique}`,
			details: `Paiement groupé ${unique}`,
		});
		const txId = ((await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
			transactions: Array<{ id: number }>;
		}).transactions[0].id;
		try {
			const { modal } = await openGroup(page, bankAccountId, txId);
			await add(modal, `FA-${unique}`, s1.supplierInvoiceId);
			await add(modal, `FB-${unique}`, s2.supplierInvoiceId);
			await expect(modal.getByTestId('group-gap')).toHaveText('Débit supérieur aux factures de 0.40');
			await expect(modal.locator('input[aria-autocomplete="list"]')).toHaveValue(`${fees.number} — ${fees.name}`);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-fournisseur-debit-superieur') });
			const accept = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept'));
			await modal.getByTestId('group-submit').click();
			expect(((await accept).postDataJSON() as { proposals: Array<{ type: string }> }).proposals[0].type).toBe(
				'supplier_invoice_group',
			);
			await expect(modal).toBeHidden();

			// Revue P1 (A L-9) : l'annulation d'un groupe fournisseur, jouée par l'interface.
			await page.goto(`/bank-import/${importId}`);
			const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${txId}"]`);
			await row.getByTestId('detail-tx-cancel-reconciliation').click();
			const dialog = page.getByTestId('reconciliation-cancel-dialog');
			await expect(dialog.getByTestId('reconciliation-cancel-confirm-text')).toContainText(
				'le paiement des factures fournisseur',
			);
			await expect(dialog.getByTestId('reconciliation-cancel-group-invoice')).toHaveCount(2);
			await expect(dialog.getByTestId('reconciliation-cancel-group-gap')).toContainText(
				'Débit supérieur aux factures de 0.40',
			);
			await expect(dialog.getByTestId('reconciliation-cancel-group-gap')).toContainText(fees.number);
			await dialog.screenshot({ path: capturePath(testInfo, '43-3-annulation-groupe-fournisseur') });
			await dialog.getByTestId('reconciliation-cancel-submit').click();
			await expect(row.getByTestId('detail-tx-cancel-reconciliation')).toHaveCount(0);
			for (const id of [s1.supplierInvoiceId, s2.supplierInvoiceId]) {
				const si = (await (await ctx.get(`/api/v1/supplier-invoices/${id}`)).json()) as { status: string };
				expect(si.status, `facture fournisseur ${id} rouverte`).not.toBe('paid');
			}
		} finally {
			await cleanup(ctx, txId, importId);
			await disposeContextSafe(ctx);
		}
	});

	// Revue P1 (A L-4), revue P2 (L-4) : « retenu par un lot » sur un DÉBIT réel, contre l'API
	// réelle (`heldByPaymentBatch` de la 43-2) — un lot `generated` de ce compte porte une facture
	// fournisseur du montant exact du débit. Aucune interception.
	test('un débit dont le montant est retenu par un lot : l’avis nomme le lot', async ({ page }, testInfo) => {
		const unique = `${Date.now()}-retenu`;
		const today = todayInZurich();
		// Story 101-1 (#1843) : un lot de paiement ne se crée plus depuis un QR-IBAN
		// (`TEST_IBAN`) ; ce test prend un compte à IBAN ordinaire.
		const bankAccountId = await wiredBankAccountViaApi(page, 'LI21088100002324013AA');
		const ctx = await authedApiContext(page);
		const amount = ((30000 + (Date.now() % 20000)) / 100).toFixed(2);
		const si = await createSupplierInvoiceViaApi(page, {
			supplierName: `Fournisseur ${unique}`,
			number: `FL-${unique}`,
			paymentReference: null,
			invoiceDate: today,
			dueDate: today,
			amount,
			creditorIban: 'CH5604835012345678009',
		});
		let batchId: number | null = null;
		let importId: number | null = null;
		let txId: number | null = null;
		try {
			const res = await ctx.post('/api/v1/payment-batches', {
				data: { bankAccountId, requestedExecutionDate: today, supplierInvoiceIds: [si.supplierInvoiceId] },
			});
			expect(res.ok(), await res.text()).toBeTruthy();
			const corps = (await res.json()) as { batch: { id: number } | null; failed?: unknown };
			expect(corps.batch, JSON.stringify(corps.failed)).toBeTruthy();
			batchId = corps.batch!.id;
			importId = await createManualDebitStatementViaApi(page, {
				bankAccountId,
				bookingDate: today,
				amount,
				counterpartyName: `Fournisseur ${unique}`,
				details: `Débit retenu ${unique}`,
			});
			txId = ((await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
				transactions: Array<{ id: number }>;
			}).transactions[0].id;
			const reponse = page.waitForResponse((r) => r.url().includes('/group-candidates'));
			const { modal } = await openGroup(page, bankAccountId, txId);
			const lu = (await (await reponse).json()) as { heldByPaymentBatch: { paymentBatchId: number } | null };
			expect(lu.heldByPaymentBatch?.paymentBatchId).toBe(batchId);
			await expect(modal.getByTestId('group-held-by-batch')).toContainText(`lot de paiement n° ${batchId}`);
			await expect(modal.getByTestId('group-gap')).toHaveText('—');
			await modal.screenshot({ path: capturePath(testInfo, '43-3-retenu-par-un-lot') });
		} finally {
			if (batchId !== null) await ctx.post(`/api/v1/payment-batches/${batchId}/cancel`, { data: {} });
			if (txId !== null && importId !== null) await cleanup(ctx, txId, importId);
			await disposeContextSafe(ctx);
		}
	});

	// ---------------------------------------------------------------------------------------
	// Les états de l'écran (AC8). Le décor est réel ; les états fugaces ou rares — chargement,
	// `hasMore`, `direction: null`, refus du serveur, réglages altérés — sont obtenus en
	// interceptant UNE réponse (`page.route`), le reste traversant la frontière HTTP.
	// ---------------------------------------------------------------------------------------

	test('états de la recherche : chargement, hasMore, aucun résultat, aucune facture à proposer', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'recherche', 0);
		let mode: 'lent' | 'hasMore' | 'vide' | 'sansSens' = 'lent';
		const verrou = { relacher: () => {} };
		await page.route('**/group-candidates**', async (route) => {
			const reponse = await route.fetch();
			const corps = (await reponse.json()) as Record<string, unknown>;
			if (mode === 'lent') {
				await new Promise<void>((res) => (verrou.relacher = res));
				return route.fulfill({ response: reponse, json: corps });
			}
			if (mode === 'hasMore') return route.fulfill({ response: reponse, json: { ...corps, hasMore: true } });
			if (mode === 'vide') {
				return route.fulfill({ response: reponse, json: { ...corps, candidates: [], hasMore: false } });
			}
			return route.fulfill({
				response: reponse,
				json: { ...corps, direction: null, candidates: [], hasMore: false },
			});
		});
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await expect(modal.getByTestId('group-loading')).toHaveText('Recherche…');
			await modal.screenshot({ path: capturePath(testInfo, '43-3-chargement') });
			mode = 'hasMore';
			verrou.relacher();
			await modal.getByTestId('group-search-input').fill(s.fa.number);
			await expect(modal.getByTestId('group-has-more')).toBeVisible();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-has-more') });
			mode = 'vide';
			await modal.getByTestId('group-search-input').fill('zzz');
			await expect(modal.getByTestId('group-results-empty')).toBeVisible();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-aucun-resultat') });
			mode = 'sansSens';
			await modal.getByTestId('group-search-input').fill('x');
			await expect(modal.getByTestId('group-no-direction')).toHaveText(
				'Aucune facture à proposer pour cette transaction.',
			);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-aucune-facture-a-proposer') });
		} finally {
			await page.unroute('**/group-candidates**');
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('arrondi : seul, avec un écart, et sans compte d’arrondi désigné', async ({ page }, testInfo) => {
		const unique = `${Date.now()}-arrondi`;
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		const c = await createContactWithAddressViaApi(page, `Arrondi ${unique}`);
		// 0.3 × 33.33 = 9.999 et 10.00 : 19.999 payés 20.00 → arrondi seul de +0.0010.
		const f1 = await clientInvoice(ctx, c, '33.33', today, '0.3');
		const f2 = await clientInvoice(ctx, c, '10.00', today);
		// 3 × (0.5 × 20.01) = 30.015 payés 30.06 → écart de 0.05 et arrondi de -0.0050.
		const g = await Promise.all([1, 2, 3].map(() => clientInvoice(ctx, c, '20.01', today, '0.5')));
		const t1 = await creditStatement(ctx, {
			bankAccountId,
			bookingDate: today,
			amount: '20.00',
			counterpartyName: `Arrondi ${unique}`,
			details: `Arrondi seul ${unique}`,
		});
		const t2 = await creditStatement(ctx, {
			bankAccountId,
			bookingDate: today,
			amount: '30.06',
			counterpartyName: `Arrondi ${unique}`,
			details: `Écart et arrondi ${unique}`,
		});
		try {
			let { modal } = await openGroup(page, bankAccountId, t1.txId);
			await add(modal, f1.number, f1.id);
			await add(modal, f2.number, f2.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Aucun écart');
			await expect(modal.getByTestId('group-rounding')).toHaveText(
				'Arrondi de +0.0010 passé au compte d’arrondi',
			);
			await expect(modal.getByTestId('group-submit')).toBeEnabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-arrondi-seul') });

			({ modal } = await openGroup(page, bankAccountId, t2.txId));
			for (const f of g) await add(modal, f.number, f.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Trop-perçu de 0.05');
			await expect(modal.getByTestId('group-rounding')).toHaveText(
				'Arrondi de -0.0050 passé au compte d’arrondi',
			);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-ecart-et-arrondi') });

			// Sans compte d'arrondi désigné (réglage lu par la modale, réponse altérée).
			await page.route('**/api/v1/company/invoice-settings', async (route) => {
				const reponse = await route.fetch();
				const corps = await reponse.json();
				await route.fulfill({ response: reponse, json: { ...corps, defaultRoundingAccountId: null } });
			});
			({ modal } = await openGroup(page, bankAccountId, t1.txId));
			await add(modal, f1.number, f1.id);
			await add(modal, f2.number, f2.id);
			await expect(modal.getByTestId('group-rounding-not-configured')).toBeVisible();
			// Story 71-4 (#1419) : sans compte désigné, la phrase ne dit plus « passé au compte d'arrondi ».
			await expect(modal.getByTestId('group-rounding')).toHaveText(
				'Arrondi de +0.0010 : il sera passé au compte d’arrondi dès que celui-ci sera désigné.',
			);
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-arrondi-sans-compte') });
		} finally {
			await page.unroute('**/api/v1/company/invoice-settings');
			await cleanup(ctx, t1.txId, t1.importId);
			await cleanup(ctx, t2.txId, t2.importId);
			await disposeContextSafe(ctx);
		}
	});

	test('compte désigné inutilisable : le champ reste vide', async ({ page }, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'inutilisable', -40);
		await page.route('**/api/v1/company/invoice-settings', async (route) => {
			const reponse = await route.fetch();
			const corps = await reponse.json();
			// Un identifiant qu'aucun compte offert ne porte (archivé ou d'une autre société).
			await route.fulfill({ response: reponse, json: { ...corps, defaultBankFeesAccountId: 999999 } });
		});
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Moins-payé de 0.40');
			await expect(modal.locator('input[aria-autocomplete="list"]')).toHaveValue('');
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await modal.screenshot({ path: capturePath(testInfo, '43-3-compte-designe-inutilisable') });
		} finally {
			await page.unroute('**/api/v1/company/invoice-settings');
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('refus du serveur : une phrase par cause du compte de l’écart, et la facture refusée nommée', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'refus', -40);
		let refus: { errorCode: string; details: Record<string, unknown> } | null = null;
		await page.route('**/api/v1/reconciliation/accept', async (route) => {
			if (!refus) return route.continue();
			await route.fulfill({
				json: { accepted: [], failed: [{ bankTransactionId: s.txId, ...refus }] },
			});
		});
		// Revue P1 (A L-3) : une facture refusée « n'est plus réglable » ne revient pas dans les
		// résultats — le serveur, dont le refus est intercepté, la jugerait encore réglable.
		let retiree: number | null = null;
		await page.route('**/group-candidates**', async (route) => {
			const reponse = await route.fetch();
			const corps = (await reponse.json()) as { candidates: Array<{ id: number }> };
			await route.fulfill({
				response: reponse,
				json: { ...corps, candidates: corps.candidates.filter((c) => c.id !== retiree) },
			});
		});
		// Revue P1 (A L-5) : un compte au nom neutre, que la capture ne dément pas.
		const neutre = await expenseAccount(s.ctx, 'Compte choisi pour l’écart 43-3');
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			const champ = modal.locator('input[aria-autocomplete="list"]');
			await champ.fill(neutre.number);
			await modal.getByRole('option', { name: new RegExp(neutre.number) }).first().click();
			await expect(champ).toHaveValue(`${neutre.number} — ${neutre.name}`);
			const causes: [string, string, Record<string, unknown>, string][] = [
				['banque', 'VALIDATION_ERROR', { reason: 'counterparty_equals_bank_ledger' }, 'compte de la banque'],
				['introuvable', 'ACCOUNT_NOT_FOUND', { missingAccountIds: [neutre.id] }, 'introuvable ou archivé'],
				[
					'non-imputable',
					'ACCOUNT_NOT_POSTABLE',
					{ rejected: [{ accountId: neutre.id, accountNumber: neutre.number }] },
					'n’est pas imputable',
				],
				['devise', 'ACCOUNT_IN_FOREIGN_CURRENCY', { accountId: neutre.id, currency: 'EUR' }, 'tenu en EUR'],
			];
			for (const [nom, errorCode, details, phrase] of causes) {
				refus = { errorCode, details };
				await modal.getByTestId('group-submit').click();
				await expect(modal.getByTestId('group-account-error')).toContainText(phrase);
				await modal.screenshot({ path: capturePath(testInfo, `43-3-compte-refuse-${nom}`) });
			}
			refus = {
				errorCode: 'RECONCILIATION_INVOICE_NOT_ELIGIBLE',
				details: { reason: 'invoice_already_paid', invoiceId: s.fb.id, invoiceNumber: s.fb.number },
			};
			retiree = s.fb.id;
			await modal.getByTestId('group-submit').click();
			await expect(modal.getByTestId('group-refusal')).toContainText(`Facture ${s.fb.number}`);
			await expect(
				modal.locator(`[data-testid="group-imputed-row"][data-invoice-id="${s.fb.id}"]`),
			).toHaveCount(0);
			await expect(
				modal.locator(`[data-testid="group-result-row"][data-invoice-id="${s.fb.id}"]`),
			).toHaveCount(0);
			await modal.screenshot({ path: capturePath(testInfo, '43-3-facture-refusee-retiree') });
		} finally {
			await page.unroute('**/group-candidates**');
			await page.unroute('**/api/v1/reconciliation/accept');
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('annulation d’un groupe refusée : la facture en cause est nommée', async ({ page }, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 'annul-refus', 0);
		try {
			const r = await s.ctx.post('/api/v1/reconciliation/accept', {
				data: {
					bankAccountId: s.bankAccountId,
					proposals: [{ type: 'invoice_group', bankTransactionId: s.txId, invoiceIds: [s.fa.id, s.fb.id] }],
				},
			});
			expect(((await r.json()) as { accepted: unknown[] }).accepted).toHaveLength(1);
			// Le motif par facture (avoir sur une facture du groupe) est altéré dans la vue lue.
			await page.route(`**/api/v1/reconciliation/transactions/${s.txId}`, async (route) => {
				const reponse = await route.fetch();
				const corps = await reponse.json();
				await route.fulfill({
					response: reponse,
					json: {
						...corps,
						cancellable: false,
						cancelBlockedBy: 'INVOICE_CREDITED',
						cancelBlockedInvoice: { kind: 'invoice', id: s.fb.id, number: s.fb.number },
					},
				});
			});
			await page.goto(`/bank-import/${s.importId}`);
			const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${s.txId}"]`);
			await row.getByTestId('detail-tx-cancel-reconciliation').click();
			const dialog = page.getByTestId('reconciliation-cancel-dialog');
			await expect(dialog.getByTestId('reconciliation-cancel-motif')).toContainText(
				`Une des factures de ce rapprochement, ${s.fb.number}`,
			);
			await dialog.screenshot({ path: capturePath(testInfo, '43-3-annulation-refusee') });
		} finally {
			await page.unroute(`**/api/v1/reconciliation/transactions/${s.txId}`);
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	// Story 48-14 (#1262, AC8, T6) — la fenêtre fermée par Échap pendant l'envoi retenu, puis
	// rouverte sur une autre transaction : quand l'envoi aboutit, la fenêtre rouverte reste ouverte
	// et intacte (la liste derrière elle encore périmée) ; fermée, la liste est relue et la
	// transaction réglée n'y figure plus.
	test('48-14 — règlement abouti fenêtre fermée puis rouverte : la liste se relit à la fermeture', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 't6', 0);
		const s2 = await clientScene(page, TEST_IBAN, 't6b', 0);
		expect(s2.bankAccountId).toBe(s.bankAccountId);
		let relacher!: () => void;
		const retenu = new Promise<void>((res) => (relacher = res));
		await page.route('**/api/v1/reconciliation/accept', async (route) => {
			await retenu;
			await route.continue();
		});
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Aucun écart');
			await modal.getByTestId('group-submit').click();
			// Prémisse (fiche, étape 0) : Échap ferme la fenêtre pendant l'envoi.
			await page.keyboard.press('Escape');
			await expect(modal).toBeHidden();
			const ligne1 = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${s.txId}"]`);
			const ligne2 = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${s2.txId}"]`);
			await ligne2.getByTestId('group-settlement-button').click();
			await expect(modal).toBeVisible();
			await add(modal, s2.fa.number, s2.fa.id);
			relacher();
			await expect(page.locator('[data-sonner-toast][data-type="success"]').first()).toBeVisible({
				timeout: 10000,
			});
			// La fenêtre rouverte reste, intacte ; la liste derrière elle n'est pas encore relue.
			await expect(modal).toBeVisible();
			await expect(
				modal.locator(`[data-testid="group-imputed-row"][data-invoice-id="${s2.fa.id}"]`),
			).toBeVisible();
			await expect(ligne1).toHaveCount(1);
			await page.screenshot({ path: capturePath(testInfo, '48-14-rouverte-intacte-liste-perimee') });
			await page.keyboard.press('Escape');
			await expect(modal).toBeHidden();
			await expect(ligne1).toHaveCount(0, { timeout: 10000 });
			await expect(ligne2).toBeVisible();
			await page.screenshot({ path: capturePath(testInfo, '48-14-liste-relue-apres-fermeture') });
		} finally {
			relacher();
			await page.unroute('**/api/v1/reconciliation/accept');
			await cleanup(s.ctx, s.txId, s.importId);
			await cleanup(s2.ctx, s2.txId, s2.importId);
			await disposeContextSafe(s.ctx);
			await disposeContextSafe(s2.ctx);
		}
	});

	// Story 48-14 (#1262, AC7) — la confirmation « déjà comptabilisée » compte comme une modale : un
	// règlement abouti en arrière-plan ne la referme pas et ne vide pas la sélection ; Annuler la
	// ferme, et la liste est relue.
	test('48-14 — règlement abouti pendant la confirmation « déjà comptabilisée » : relu à Annuler', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 't6c', 0);
		const s2 = await clientScene(page, TEST_IBAN, 't6d', 0);
		let entryId: number | null = null;
		let relacher!: () => void;
		const retenu = new Promise<void>((res) => (relacher = res));
		try {
			const ba = ((await (await s2.ctx.get('/api/v1/bank-accounts')).json()) as Array<{
				id: number;
				journalAccountId: number | null;
			}>).find((b) => b.id === s2.bankAccountId);
			const entry = await s2.ctx.post('/api/v1/journal-entries', {
				data: {
					entryDate: todayInZurich(),
					journal: 'Banque',
					description: `Déjà comptabilisée 48-14 ${s2.unique}`,
					lines: [
						{ accountId: ba!.journalAccountId, debit: s2.amount, credit: '0' },
						{ accountId: fees.id, debit: '0', credit: s2.amount },
					],
				},
			});
			expect(entry.status(), await entry.text()).toBe(201);
			entryId = ((await entry.json()) as { id: number }).id;
			await page.route('**/api/v1/reconciliation/accept', async (route) => {
				await retenu;
				await route.continue();
			});
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.fa.number, s.fa.id);
			await add(modal, s.fb.number, s.fb.id);
			await modal.getByTestId('group-submit').click();
			await page.keyboard.press('Escape');
			await expect(modal).toBeHidden();
			const ligne1 = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${s.txId}"]`);
			const ligne2 = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${s2.txId}"]`);
			await ligne2.getByTestId('tx-checkbox').check();
			await ligne2.getByTestId('group-settlement-button').click();
			const confirmation = page.getByTestId('already-booked-confirm');
			await expect(confirmation).toBeVisible();
			relacher();
			await expect(page.locator('[data-sonner-toast][data-type="success"]').first()).toBeVisible({
				timeout: 10000,
			});
			await expect(confirmation).toBeVisible();
			await expect(ligne2.getByTestId('tx-checkbox')).toBeChecked();
			await page.screenshot({ path: capturePath(testInfo, '48-14-confirmation-restee-ouverte') });
			await confirmation.getByTestId('already-booked-confirm-cancel').click();
			await expect(confirmation).toBeHidden();
			await expect(ligne1).toHaveCount(0, { timeout: 10000 });
			await expect(ligne2).toBeVisible();
		} finally {
			relacher();
			await page.unroute('**/api/v1/reconciliation/accept');
			if (entryId !== null) {
				await s2.ctx.post(`/api/v1/journal-entries/${entryId}/reverse`, { data: {} });
			}
			await cleanup(s.ctx, s.txId, s.importId);
			await cleanup(s2.ctx, s2.txId, s2.importId);
			await disposeContextSafe(s.ctx);
			await disposeContextSafe(s2.ctx);
		}
	});

	// Story 48-14 (#1263, AC1 à AC3, T7) — le serveur demande un compte (`difference_account_required`,
	// refus simulé) ; la relecture des restes dus (réponse altérée) laisse l'enregistrement retenu,
	// sans sélecteur : la fenêtre dit que rien n'a été enregistré, jamais « Choisissez le compte de
	// l'écart ». Trois états : arrondi sans compte d'arrondi, écart au-delà du plafond, et une
	// facture relue avec une autre non relue.
	test('48-14 — demande de compte après relecture, sans sélecteur : « Rien n’a été enregistré »', async ({
		page,
	}, testInfo) => {
		const s = await clientScene(page, TEST_IBAN, 't7', 0);
		let mode: 'aucun' | 'arrondi' | 'plafond' | 'non-relue' = 'aucun';
		let sansArrondi = false;
		await page.route('**/api/v1/reconciliation/accept', async (route) => {
			await route.fulfill({
				json: {
					accepted: [],
					failed: [
						{
							bankTransactionId: s.txId,
							errorCode: 'RECONCILIATION_GROUP_INVALID',
							details: { reason: 'difference_account_required', gap: '-0.40' },
						},
					],
				},
			});
		});
		await page.route('**/group-candidates**', async (route) => {
			if (mode === 'non-relue' && route.request().url().includes(encodeURIComponent(s.fb.number))) {
				return route.fulfill({ status: 500, json: { code: 'DATABASE_ERROR', message: 'x' } });
			}
			const reponse = await route.fetch();
			const corps = (await reponse.json()) as {
				candidates: Array<{ id: number; amountDue: string; amountDueRaw: string }>;
			};
			const plus = mode === 'arrondi' ? 0.0049 : mode === 'aucun' ? 0 : 100;
			await route.fulfill({
				response: reponse,
				json: {
					...corps,
					candidates: corps.candidates.map((c) =>
						c.id === s.fa.id && plus !== 0
							? {
									...c,
									amountDueRaw: (Number(c.amountDueRaw) + plus).toFixed(4),
									amountDue: (Number(c.amountDueRaw) + plus).toFixed(2),
								}
							: c,
					),
				},
			});
		});
		await page.route('**/api/v1/company/invoice-settings', async (route) => {
			const reponse = await route.fetch();
			const corps = await reponse.json();
			await route.fulfill({
				response: reponse,
				json: sansArrondi ? { ...corps, defaultRoundingAccountId: null } : corps,
			});
		});
		try {
			for (const etat of ['arrondi', 'plafond', 'non-relue'] as const) {
				// Le réglage d'arrondi est lu à l'ouverture : l'état « arrondi » le retire dès là. Les
				// restes dus, eux, ne changent qu'à la relecture (`mode`, posé juste avant l'envoi) :
				// une recherche de l'ouverture ne doit jamais rendre un reste gonflé (rejeu de M1 du
				// 2026-11-20, rouge avant l'envoi).
				sansArrondi = etat === 'arrondi';
				mode = 'aucun';
				const { modal } = await openGroup(page, s.bankAccountId, s.txId);
				await add(modal, s.fa.number, s.fa.id);
				await add(modal, s.fb.number, s.fb.id);
				await expect(modal.getByTestId('group-gap')).toHaveText('Aucun écart');
				await expect(modal.getByTestId('group-submit')).toBeEnabled({ timeout: 15000 });
				mode = etat;
				await modal.getByTestId('group-submit').click();
				await expect(modal.getByTestId('group-refusal')).toHaveText(
					'Rien n’a été enregistré : voyez ce qui retient encore l’enregistrement.',
				);
				await expect(modal).not.toContainText('Choisissez le compte de l’écart.');
				await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
				await expect(modal.getByTestId('group-submit')).toBeDisabled();
				if (etat === 'arrondi') {
					await expect(modal.getByTestId('group-rounding-not-configured')).toBeVisible();
				} else {
					await expect(modal.getByTestId('group-block-hint')).toContainText(
						'L’écart dépasse le plafond admis',
					);
				}
				if (etat === 'non-relue') {
					await expect(modal.getByTestId('group-not-reread-item')).toContainText(
						`Facture ${s.fb.number}`,
					);
				}
				await modal.screenshot({ path: capturePath(testInfo, `48-14-refus-apres-relecture-${etat}`) });
				mode = 'aucun';
				await page.keyboard.press('Escape');
				await expect(modal).toBeHidden();
			}
		} finally {
			await page.unroute('**/api/v1/company/invoice-settings');
			await page.unroute('**/group-candidates**');
			await page.unroute('**/api/v1/reconciliation/accept');
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});
});

// ---------------------------------------------------------------------------------------------------
// Story 101-9b (#2050, T11) — une facture SEULE, avec l'écart du relevé : compte proposé selon le
// sens et le seuil, perte sur débiteur enchaînée pour un client payé en moins au-delà du seuil, et la
// bulle d'aide du bouton (AC19). Montants tirés de l'horloge ; les réglages touchés (comptes
// désignés, seuil) sont restaurés en `afterEach`.
// ---------------------------------------------------------------------------------------------------

/** Le premier identifiant de transaction d'un import. */
async function firstTx(ctx: APIRequestContext, importId: number): Promise<{ id: number; matchedEntryId: number | null }> {
	const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
		transactions: Array<{ id: number; matchedEntryId: number | null }>;
	};
	return detail.transactions[0];
}

/** Une facture fournisseur validée de `amount` et un débit de `debit`, au même compte bancaire. */
async function supplierScene(page: Page, tag: string, amount: string, debit: string) {
	const unique = `${Date.now()}-${tag}`;
	const today = todayInZurich();
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const ctx = await authedApiContext(page);
	const s = await createSupplierInvoiceViaApi(page, {
		supplierName: `Fournisseur ${unique}`,
		number: `F9B-${unique}`,
		paymentReference: null,
		invoiceDate: today,
		dueDate: today,
		amount,
	});
	const importId = await createManualDebitStatementViaApi(page, {
		bankAccountId,
		bookingDate: today,
		amount: debit,
		counterpartyName: `Fournisseur ${unique}`,
		details: `Paiement 101-9b ${unique}`,
	});
	const txId = (await firstTx(ctx, importId)).id;
	return { ctx, unique, bankAccountId, invoiceId: s.supplierInvoiceId, number: `F9B-${unique}`, importId, txId };
}

/** Un montant fournisseur unique (deux décimales), et ce montant augmenté de `cents`. */
function supplierAmounts(cents: number): { amount: string; debit: string } {
	const base = 3000 + (Date.now() % 6000);
	return { amount: (base / 100).toFixed(2), debit: ((base + cents) / 100).toFixed(2) };
}

test.describe('Une facture seule avec l’écart du relevé (Story 101-9b, #2050)', () => {
	let before: DesignatedAccounts | null = null;
	let fees: Account;
	let rounding: Account;
	let badDebt: Account;

	test.beforeEach(async ({ page }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			fees = await expenseAccount(ctx, 'Frais bancaires 101-9b');
			rounding = await expenseAccount(ctx, 'Différences d’arrondi 101-9b');
			badDebt = await expenseAccount(ctx, 'Pertes sur créances 101-9b');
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

	test('(a) fournisseur payé 0.05 de plus : compte d’arrondi proposé, enregistré, puis annulé', async ({
		page,
	}, testInfo) => {
		const { amount, debit } = supplierAmounts(5);
		const s = await supplierScene(page, 'a', amount, debit);
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.number, s.invoiceId);
			await expect(modal.getByTestId('group-imputed-row')).toHaveCount(1);
			await expect(modal.getByTestId('group-gap')).toHaveText('Débit supérieur aux factures de 0.05');
			await expect(modal.locator('input[aria-autocomplete="list"]')).toHaveValue(
				`${rounding.number} — ${rounding.name}`,
			);
			await expect(modal.getByTestId('group-account-hint')).toHaveText(
				'Compte proposé par Kesh ; vous pouvez le changer.',
			);
			await expect(modal.getByTestId('group-submit')).toBeEnabled();
			await modal.screenshot({ path: capturePath(testInfo, '101-9b-a-ecart-au-seuil-arrondi') });
			const accept = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept'));
			await modal.getByTestId('group-submit').click();
			const body = (await accept).postDataJSON() as {
				proposals: Array<{ type: string; supplierInvoiceIds: number[]; differenceAccountId: number }>;
			};
			expect(body.proposals[0].type).toBe('supplier_invoice_group');
			expect(body.proposals[0].supplierInvoiceIds).toEqual([s.invoiceId]);
			expect(body.proposals[0].differenceAccountId).toBe(rounding.id);
			await expect(modal).toBeHidden();
			await expect(page.locator(`[data-testid="reconciliation-row"][data-tx-id="${s.txId}"]`)).toHaveCount(0);

			// Annuler le rapprochement : une facture nommée, puis la ligne revient en attente.
			await page.goto(`/bank-import/${s.importId}`);
			const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${s.txId}"]`);
			await row.getByTestId('detail-tx-cancel-reconciliation').click();
			const dialog = page.getByTestId('reconciliation-cancel-dialog');
			await expect(dialog.getByTestId('reconciliation-cancel-group-invoice')).toHaveCount(1);
			await expect(dialog.getByTestId('reconciliation-cancel-group-gap')).toContainText(rounding.number);
			await dialog.screenshot({ path: capturePath(testInfo, '101-9b-a-annulation-une-facture') });
			await dialog.getByTestId('reconciliation-cancel-submit').click();
			await expect(row.getByTestId('detail-tx-cancel-reconciliation')).toHaveCount(0);
			expect((await firstTx(s.ctx, s.importId)).matchedEntryId).toBeNull();
		} finally {
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('(b) fournisseur payé 0.35 de plus : frais bancaires proposés, un autre compte choisi', async ({
		page,
	}, testInfo) => {
		const { amount, debit } = supplierAmounts(35);
		const s = await supplierScene(page, 'b', amount, debit);
		try {
			const { modal } = await openGroup(page, s.bankAccountId, s.txId);
			await add(modal, s.number, s.invoiceId);
			await expect(modal.getByTestId('group-gap')).toHaveText('Débit supérieur aux factures de 0.35');
			const champ = modal.locator('input[aria-autocomplete="list"]');
			await expect(champ).toHaveValue(`${fees.number} — ${fees.name}`);
			await expect(modal.getByTestId('group-account-hint')).toBeVisible();
			await modal.screenshot({ path: capturePath(testInfo, '101-9b-b-frais-bancaires-proposes') });
			await champ.fill(rounding.number);
			await modal.getByRole('option', { name: new RegExp(rounding.number) }).first().click();
			await expect(champ).toHaveValue(`${rounding.number} — ${rounding.name}`);
			await expect(modal.getByTestId('group-account-hint')).toHaveCount(0);
			await modal.screenshot({ path: capturePath(testInfo, '101-9b-b-compte-modifie') });
			await modal.getByTestId('group-submit').click();
			await expect(modal).toBeHidden();
			const entryId = (await firstTx(s.ctx, s.importId)).matchedEntryId;
			expect(entryId, 'transaction rapprochée').not.toBeNull();
			const entry = (await (await s.ctx.get(`/api/v1/journal-entries/${entryId}`)).json()) as {
				lines: Array<{ accountId: number }>;
			};
			expect(entry.lines.map((l) => l.accountId)).toContain(rounding.id);
			expect(entry.lines.map((l) => l.accountId)).not.toContain(fees.id);
		} finally {
			await cleanup(s.ctx, s.txId, s.importId);
			await disposeContextSafe(s.ctx);
		}
	});

	test('(c) client payé 0.40 de moins à 8.1 %, sans référence : perte sur débiteur, TVA corrigée', async ({
		page,
	}, testInfo) => {
		const unique = `${Date.now()}-perte`;
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		let txId = 0;
		let importId = 0;
		try {
			const contactId = await createContactWithAddressViaApi(page, `Client perte ${unique}`);
			const ht = ((9000 + (Date.now() % 4000)) / 100).toFixed(2);
			const created = await ctx.post('/api/v1/invoices', {
				data: {
					contactId,
					date: today,
					dueDate: today,
					paymentTerms: '30 jours net',
					lines: [{ description: 'Prestation 101-9b', quantity: '1', unitPrice: ht, vatRate: '8.10' }],
				},
			});
			expect(created.ok(), `facture : ${await created.text()}`).toBeTruthy();
			const invoiceId = ((await created.json()) as { id: number }).id;
			const validated = await ctx.post(`/api/v1/invoices/${invoiceId}/validate`);
			expect(validated.ok(), `validation : ${validated.status()}`).toBeTruthy();
			const number = ((await validated.json()) as { invoiceNumber: string }).invoiceNumber;
			const due = ((await (await ctx.get(`/api/v1/invoices/${invoiceId}`)).json()) as { amountDue: string })
				.amountDue;
			const credit = ((sumCents(due) - 40) / 100).toFixed(2);
			// Ni la référence ni la contrepartie ne concordent : la facture vient de la recherche.
			({ importId, txId } = await creditStatement(ctx, {
				bankAccountId,
				bookingDate: today,
				amount: credit,
				counterpartyName: `Tiers sans rapport ${unique}`,
				details: `Versement divers ${unique}`,
			}));
			const { modal } = await openGroup(page, bankAccountId, txId);
			await add(modal, number, invoiceId);
			await expect(modal.getByTestId('group-gap')).toHaveText('Moins-payé de 0.40');
			await expect(modal.getByTestId('group-account-section')).toHaveCount(0);
			await expect(modal.getByTestId('group-loss-notice')).toContainText('0.40 en perte sur débiteur');
			await expect(modal.getByTestId('group-loss-notice')).toContainText(badDebt.number);
			await expect(modal.getByTestId('group-loss-notice')).toContainText(
				'La TVA due est corrigée au prorata des taux de la facture.',
			);
			await modal.screenshot({ path: capturePath(testInfo, '101-9b-c-perte-sur-debiteur') });
			let accepted = false;
			page.on('request', (r) => {
				if (r.url().includes('/api/v1/reconciliation/accept')) accepted = true;
			});
			await modal.getByTestId('group-submit').click();
			await expect(modal).toBeHidden({ timeout: 15000 });
			expect(accepted, 'la perte ne passe jamais par accept').toBe(false);

			const fiche = (await (await ctx.get(`/api/v1/invoices/${invoiceId}`)).json()) as { amountDue: string };
			expect(Number(fiche.amountDue)).toBe(0);
			const settlements = (await (await ctx.get(`/api/v1/invoices/${invoiceId}/settlements`)).json()) as Array<{
				journalEntryId: number;
				settlementType: string;
				writeOffNature: string | null;
				amount: string;
			}>;
			expect(settlements.map((x) => x.settlementType).sort()).toEqual(['bank_transfer', 'write_off']);
			const payment = settlements.find((x) => x.settlementType === 'bank_transfer')!;
			const writeOff = settlements.find((x) => x.settlementType === 'write_off')!;
			expect(Number(payment.amount)).toBe(Number(credit));
			expect(writeOff.writeOffNature).toBe('bad_debt');
			expect((await firstTx(ctx, importId)).matchedEntryId).toBe(payment.journalEntryId);
			const vatAccountId = ((await (await ctx.get('/api/v1/company/invoice-settings')).json()) as {
				defaultVatPayableAccountId: number;
			}).defaultVatPayableAccountId;
			const entry = (await (await ctx.get(`/api/v1/journal-entries/${writeOff.journalEntryId}`)).json()) as {
				lines: Array<{ accountId: number; debit: string; credit: string }>;
			};
			const vatDebit = entry.lines
				.filter((l) => l.accountId === vatAccountId)
				.reduce((t, l) => t + Number(l.debit) - Number(l.credit), 0);
			expect(vatDebit.toFixed(2), 'TVA due corrigée : 0.40 × 8.1 / 108.1').toBe('0.03');
			expect(entry.lines.some((l) => l.accountId === badDebt.id)).toBe(true);

			// Annuler le rapprochement est refusé tant que le solde existe.
			const refused = await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
			expect(refused.ok()).toBe(false);
			expect(await refused.text()).toMatch(/annulez d.abord le solde/);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('(d) client payé 1.00 de plus : aucun compte proposé, Enregistrer grisé jusqu’au choix', async ({
		page,
	}, testInfo) => {
		const unique = `${Date.now()}-plus`;
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		let txId = 0;
		let importId = 0;
		try {
			const res = await ctx.post('/api/v1/accounts', {
				data: { number: `L${Date.now().toString().slice(-6)}`, name: 'Acomptes de clients 101-9b', accountType: 'Liability' },
			});
			expect(res.ok(), `compte de passif : ${await res.text()}`).toBeTruthy();
			const passif = (await res.json()) as Account;
			const contactId = await createContactWithAddressViaApi(page, `Client plus ${unique}`);
			const inv = await clientInvoice(ctx, contactId, ((40000 + (Date.now() % 9000)) / 100).toFixed(2), today);
			({ importId, txId } = await creditStatement(ctx, {
				bankAccountId,
				bookingDate: today,
				amount: ((sumCents(inv.total) + 100) / 100).toFixed(2),
				counterpartyName: `Client plus ${unique}`,
				details: `Versement ${unique}`,
			}));
			const { modal } = await openGroup(page, bankAccountId, txId);
			await add(modal, inv.number, inv.id);
			await expect(modal.getByTestId('group-gap')).toHaveText('Trop-perçu de 1.00');
			const champ = modal.locator('input[aria-autocomplete="list"]');
			await expect(champ).toHaveValue('');
			await expect(modal.getByTestId('group-account-hint')).toHaveText(
				'Kesh ne propose pas de compte pour cet écart : choisissez-en un.',
			);
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await modal.screenshot({ path: capturePath(testInfo, '101-9b-d-client-plus-aucun-compte') });
			await champ.fill(passif.number);
			await modal.getByRole('option', { name: new RegExp(passif.number) }).first().click();
			await expect(modal.getByTestId('group-submit')).toBeEnabled();
			const accept = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept'));
			await modal.getByTestId('group-submit').click();
			const body = (await accept).postDataJSON() as {
				proposals: Array<{ type: string; invoiceIds: number[]; differenceAccountId: number }>;
			};
			expect(body.proposals[0]).toMatchObject({ type: 'invoice_group', invoiceIds: [inv.id], differenceAccountId: passif.id });
			await expect(modal).toBeHidden();
		} finally {
			if (txId) await cleanup(ctx, txId, importId);
			await disposeContextSafe(ctx);
		}
	});

	test('(e) seuil porté à 0 : l’écart de 0.05 va aux frais ; l’écriture passée garde l’arrondi', async ({
		page,
	}, testInfo) => {
		const first = supplierAmounts(5);
		const s1 = await supplierScene(page, 'e1', first.amount, first.debit);
		const second = supplierAmounts(5);
		const s2 = await supplierScene(page, 'e2', second.amount, second.debit);
		try {
			const { modal } = await openGroup(page, s1.bankAccountId, s1.txId);
			await add(modal, s1.number, s1.invoiceId);
			await expect(modal.locator('input[aria-autocomplete="list"]')).toHaveValue(
				`${rounding.number} — ${rounding.name}`,
			);
			await modal.getByTestId('group-submit').click();
			await expect(modal).toBeHidden();

			await setDesignatedAccountsViaApi(page, { differenceRoundingThreshold: '0.00' });
			const again = await openGroup(page, s2.bankAccountId, s2.txId);
			await add(again.modal, s2.number, s2.invoiceId);
			await expect(again.modal.getByTestId('group-gap')).toHaveText('Débit supérieur aux factures de 0.05');
			await expect(again.modal.locator('input[aria-autocomplete="list"]')).toHaveValue(
				`${fees.number} — ${fees.name}`,
			);
			await again.modal.screenshot({ path: capturePath(testInfo, '101-9b-e-seuil-zero-frais') });
			await page.keyboard.press('Escape');

			await page.goto(`/bank-import/${s1.importId}`);
			const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${s1.txId}"]`);
			await row.getByTestId('detail-tx-cancel-reconciliation').click();
			const dialog = page.getByTestId('reconciliation-cancel-dialog');
			await expect(dialog.getByTestId('reconciliation-cancel-group-gap')).toContainText(rounding.number);
			await page.keyboard.press('Escape');
		} finally {
			await cleanup(s1.ctx, s1.txId, s1.importId);
			await cleanup(s2.ctx, s2.txId, s2.importId);
			await disposeContextSafe(s1.ctx);
			await disposeContextSafe(s2.ctx);
		}
	});

	test('(f, g) une facture seule au montant exact : grisé, phrase ; la bulle du bouton (AC19)', async ({
		page,
	}, testInfo) => {
		const unique = `${Date.now()}-exact`;
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
		const ctx = await authedApiContext(page);
		let txId = 0;
		let importId = 0;
		try {
			const contactId = await createContactWithAddressViaApi(page, `Client exact ${unique}`);
			const inv = await clientInvoice(ctx, contactId, ((50000 + (Date.now() % 9000)) / 100).toFixed(2), today);
			({ importId, txId } = await creditStatement(ctx, {
				bankAccountId,
				bookingDate: today,
				amount: inv.total,
				counterpartyName: `Client exact ${unique}`,
				details: `Versement ${unique}`,
			}));
			const { ligne, modal } = await openGroup(page, bankAccountId, txId);
			await add(modal, inv.number, inv.id);
			// Une facture seule sans écart ne se règle pas ici : l'écart n'est pas annoncé (« — »).
			await expect(modal.getByTestId('group-gap')).toHaveText('—');
			await expect(modal.getByTestId('group-submit')).toBeDisabled();
			await expect(modal.getByTestId('group-block-hint')).toContainText('Ajoutez au moins deux factures');
			await modal.screenshot({ path: capturePath(testInfo, '101-9b-f-une-facture-ecart-nul') });
			await modal.getByTestId('group-cancel').click();
			await expect(modal).toBeHidden();

			// (g) La bulle : survol, puis focus clavier, exposée comme description ; Échap la ferme.
			const hint = 'Une ou plusieurs factures, même si le relevé en diffère un peu';
			const bouton = ligne.getByTestId('group-settlement-button');
			await expect(bouton).toHaveText('Régler des factures…');
			await bouton.hover();
			await expect(page.getByText(hint).first()).toBeVisible();
			await page.screenshot({ path: capturePath(testInfo, '101-9b-g-bulle-survol') });
			await page.mouse.move(0, 0);
			await expect(page.getByText(hint)).toHaveCount(0);
			// Le focus au clavier (Tab), non un `focus()` programmatique qui suit un survol.
			await bouton.focus();
			await page.keyboard.press('Shift+Tab');
			await expect(page.getByText(hint)).toHaveCount(0);
			await page.keyboard.press('Tab');
			await expect(bouton).toBeFocused();
			await expect(page.getByText(hint).first()).toBeVisible();
			const describedBy = await bouton.getAttribute('aria-describedby');
			expect(describedBy, 'la bulle décrit le bouton').toBeTruthy();
			await expect(page.locator(`[id="${describedBy}"]`)).toContainText(hint);
			await page.screenshot({ path: capturePath(testInfo, '101-9b-g-bulle-focus') });
			await page.keyboard.press('Escape');
			await expect(page.getByText(hint)).toHaveCount(0);
		} finally {
			if (txId) await cleanup(ctx, txId, importId);
			await disposeContextSafe(ctx);
		}
	});
});
