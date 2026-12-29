import { expect, test } from '@playwright/test';
import type { Page, TestInfo } from '@playwright/test';
import path from 'node:path';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	PDF_SANS_QR,
	PNG_SANS_QR,
	assertInboxDirsUsable,
	createSupplierViaApi,
	deposit,
	ensurePayableAndExpense,
	fillFirstInvoiceLine,
	importViaApi,
	inboxHandshake,
	readFixture,
	stillInInbox,
	token,
	uniqueCopy,
} from './helpers/inbox';
import { todayInZurich } from './helpers/api-fixtures';

/**
 * Parcours « Documents à traiter » — Story 30-2a (#685), parcours E1-a, E2-a et E3 de la
 * fiche ; Story 30-2b, parcours E1, E2 et E4 (la facture se crée à côté du document, ou
 * sans document) ; Story 30-2c, parcours E5, E6 et E7 (joindre un document après coup, le
 * voir depuis l'écriture, le détacher). Guy ne testera qu'en fin d'epic : ces specs portent
 * la recette.
 *
 * ⚠️ **Aucun `test.skip`.** Les répertoires se lisent dans `helpers/inbox.ts` (défauts de la
 * recette documentée) ; un répertoire absent fait échouer le `beforeAll`, un backend qui lit
 * un autre dossier fait échouer la poignée de main. Les assertions portent sur le **nom** du
 * fichier déposé, jamais sur un nombre de lignes : un résidu d'un run interrompu est
 * réimporté au suivant.
 *
 * Pour un PDF, le test vérifie le type servi par l'API et la première page dessinée ; le rendu lui-même
 * est à `document-preview-readonly.spec.ts` (Story 41-7).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
	await assertInboxDirsUsable();
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

let handshakeDone = false;

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	if (!handshakeDone) {
		await inboxHandshake(page);
		handshakeDone = true;
	}
}

/** Importe depuis l'écran et rend la ligne du fichier `fileName`. */
async function importAndFindRow(page: Page, fileName: string) {
	await page.goto('/supplier-invoices/import');
	await page.getByTestId('inbox-import-trigger').click();
	await expect(page.getByTestId('inbox-import-report')).toBeVisible();
	const row = page.getByTestId('imported-row').filter({ hasText: fileName });
	await expect(row).toHaveCount(1);
	return row;
}

test.describe('Documents à traiter', () => {
	test('E1-a — un document avec QR : badge « QR-facture », aperçu visible', async ({ page }) => {
		await login(page);
		const name = `e2e-e1a-${token()}.png`;
		await deposit(name, uniqueCopy(await readFixture('spc_e2e_invoice.png'), 'png'));

		const row = await importAndFindRow(page, name);
		await expect(row.getByTestId('imported-badge-qr')).toBeVisible();
		await expect(row.getByTestId('imported-badge-qr')).toContainText('Fournisseur E2E SA');
		await expect(row.getByTestId('imported-badge-no-qr')).toHaveCount(0);

		await row.getByTestId('imported-preview').click();
		const img = row.getByTestId('document-preview-image');
		await expect(img).toBeVisible();
		await expect(img).toHaveAttribute('src', /^blob:/);
	});

	test('E2-a — un PNG sans QR : badge « Aucune QR-facture exploitable », aperçu <img>, le fichier a quitté le dossier', async ({
		page,
	}) => {
		await login(page);
		const name = `e2e-e2a-${token()}.png`;
		await deposit(name, uniqueCopy(PNG_SANS_QR, 'png'));

		const row = await importAndFindRow(page, name);
		await expect(row.getByTestId('imported-badge-no-qr')).toBeVisible();
		// Story v017-5 (#854, AC-7) : le badge dit ce que Kesh sait, non ce que porte le document.
		await expect(row.getByTestId('imported-badge-no-qr')).toContainText(
			'Aucune QR-facture exploitable',
		);
		await expect(row.getByTestId('imported-badge-qr')).toHaveCount(0);
		// Le rapport dit « aucune QR-facture exploitable » pour ce fichier.
		await expect(
			page.getByTestId('inbox-import-accepted-row').filter({ hasText: name }),
		).toContainText('aucune QR-facture exploitable');
		expect(await stillInInbox(name), 'le fichier quitte le dossier dès l’import').toBe(false);

		await row.getByTestId('imported-preview').click();
		await expect(row.getByTestId('document-preview-image')).toHaveAttribute('src', /^blob:/);
	});

	test('E3 — un document qui n’est pas une facture : retiré de la liste, puis revenu en le redéposant', async ({
		page,
	}) => {
		await login(page);
		const name = `e2e-e3-${token()}.pdf`;
		const bytes = uniqueCopy(PDF_SANS_QR, 'pdf');
		await deposit(name, bytes);

		const row = await importAndFindRow(page, name);
		// Aperçu d'un PDF : la première page dessinée, et le type servi par l'API.
		const served = page.waitForResponse((r) => r.url().includes('/source-document'));
		await row.getByTestId('imported-preview').click();
		expect((await served).headers()['content-type']).toBe('application/pdf');
		await expect(row.locator('[data-page="1"]')).toHaveAttribute('data-drawn', 'true');

		page.once('dialog', (d) => d.accept());
		await row.getByTestId('imported-discard').click();
		await expect(page.getByTestId('imported-row').filter({ hasText: name })).toHaveCount(0);

		// Le même fichier, redéposé sous un autre nom, réactive la ligne retirée : elle garde
		// son nom d'origine.
		await deposit(`e2e-e3-retour-${token()}.pdf`, bytes);
		await importAndFindRow(page, name);
	});
});

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test (hors dépôt). */
function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

/** Capture la page en clair puis en sombre (préférence du navigateur), puis revient au clair. */
async function captureBothSchemes(page: Page, testInfo: TestInfo, name: string) {
	for (const [colorScheme, suffixe] of [
		['light', 'clair'],
		['dark', 'sombre'],
	] as const) {
		await page.emulateMedia({ colorScheme });
		await page.screenshot({ path: capturePath(testInfo, `${name}-${suffixe}`), fullPage: true });
	}
	await page.emulateMedia({ colorScheme: 'light' });
}

/** Lit une facture fournisseur et le statut HTTP de son document, par l'API. */
async function invoiceAndDocumentStatus(page: Page, invoiceId: number) {
	const ctx = await authedApiContext(page);
	try {
		const inv = await (await ctx.get(`/api/v1/supplier-invoices/${invoiceId}`)).json();
		const doc = await ctx.get(`/api/v1/supplier-invoices/${invoiceId}/source-document`);
		return { inv, docStatus: doc.status() };
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** L'id de la facture de la fiche ouverte (`/supplier-invoices/<id>`). */
function invoiceIdFromUrl(page: Page): number {
	const m = /\/supplier-invoices\/(\d+)$/.exec(new URL(page.url()).pathname);
	expect(m, `URL de fiche attendue : ${page.url()}`).not.toBeNull();
	return Number(m![1]);
}

test.describe('Créer la facture à côté du document (Story 30-2b)', () => {
	test('E1 — avec QR : coordonnées verrouillées, fournisseur proposé et retenu, la facture porte le document', async ({
		page,
	}, testInfo) => {
		await login(page);
		const expenseAccountId = await ensurePayableAndExpense(page);
		// Le fournisseur proposé : au NOM EXACT du créancier de la fixture.
		const supplierId = await createSupplierViaApi(page, 'Fournisseur E2E SA');
		const name = `e2e-e1-${token()}.png`;
		await deposit(name, uniqueCopy(await readFixture('spc_e2e_invoice.png'), 'png'));

		const row = await importAndFindRow(page, name);
		await row.getByTestId('imported-create-invoice').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/new\?document=\d+$/);

		// L'aperçu est là pendant la saisie.
		const preview = page.getByTestId('supplier-invoice-new-preview');
		await expect(preview.getByTestId('document-preview-image')).toHaveAttribute('src', /^blob:/);

		// Coordonnées du QR en lecture seule, pas de scan.
		await expect(page.getByTestId('supplier-invoice-iban')).toHaveValue('CH9300762011623852957');
		await expect(page.getByTestId('supplier-invoice-iban')).toHaveAttribute('readonly', '');
		await expect(page.getByTestId('supplier-invoice-expected-amount')).toHaveAttribute('readonly', '');
		await expect(page.getByTestId('supplier-invoice-scan-btn')).toHaveCount(0);

		// Fournisseur PROPOSÉ, jamais présélectionné ; « Retenir » désigné par son nom.
		const proposal = page
			.getByTestId('supplier-proposal')
			.filter({ hasText: 'Fournisseur E2E SA' })
			.first();
		await expect(proposal).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-supplier')).not.toHaveValue(String(supplierId));
		await proposal.getByTestId('supplier-proposal-retain').click();
		await expect(page.getByTestId('supplier-invoice-supplier')).toHaveValue(String(supplierId));

		// Lignes égales au montant du QR (100.00, TVA 0) : plus d'écart signalé.
		await fillFirstInvoiceLine(page, 'Prestation E1', '100.00', expenseAccountId);
		await expect(page.getByTestId('supplier-invoice-mismatch')).toHaveCount(0);
		await expect(preview).toBeVisible();
		await captureBothSchemes(page, testInfo, '302b-cote-a-cote');

		await page.getByTestId('supplier-invoice-submit').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/\d+$/);
		// Story 30-2c (AC18) : la fiche MONTRE le document, et plus seulement l'API.
		await expect(page.getByTestId('supplier-invoice-document-name')).toHaveText(name);
		const { inv, docStatus } = await invoiceAndDocumentStatus(page, invoiceIdFromUrl(page));
		expect(inv.contactId).toBe(supplierId);
		expect(inv.creditorIban).toBe('CH9300762011623852957');
		expect(docStatus, 'la facture créée porte le document').toBe(200);

		await page.goto('/supplier-invoices/import');
		await expect(page.getByTestId('imported-row').filter({ hasText: name })).toHaveCount(0);
	});

	test('E2 — sans QR : IBAN et référence saisis, fournisseur créé dans le panneau, aperçu toujours visible', async ({
		page,
	}, testInfo) => {
		await login(page);
		const expenseAccountId = await ensurePayableAndExpense(page);
		const name = `e2e-e2-${token()}.png`;
		await deposit(name, uniqueCopy(PNG_SANS_QR, 'png'));

		const row = await importAndFindRow(page, name);
		await row.getByTestId('imported-create-invoice').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/new\?document=\d+$/);
		const preview = page.getByTestId('supplier-invoice-new-preview');
		await expect(preview.getByTestId('document-preview-image')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-qr-locked')).toHaveCount(0);

		// IBAN valide synthétique, saisi en groupes ; référence libre.
		await page.getByTestId('supplier-invoice-iban').fill('CH56 0483 5012 3456 7800 9');
		await page.getByTestId('supplier-invoice-reference').fill('Facture E2-302b');
		await fillFirstInvoiceLine(page, 'Prestation E2', '42.00', expenseAccountId);

		// Le fournisseur se crée sans quitter la saisie.
		const supplierName = `Fournisseur Panneau ${token()}`;
		await page.getByTestId('supplier-new-open').click();
		await expect(page.getByTestId('supplier-new-panel')).toBeVisible();
		await expect(preview).toBeVisible();
		await page.getByTestId('supplier-new-name').fill(supplierName);
		await captureBothSchemes(page, testInfo, '302b-panneau-fournisseur');
		// Entrée dans le nom crée le FOURNISSEUR, jamais la facture : le panneau vit dans
		// le formulaire de la facture, dont la soumission implicite est interceptée
		// (revue P1, B1 = E1 = A1 ; C-30-2-41). Le clic sur « Créer le fournisseur » est
		// couvert par Vitest.
		await page.getByTestId('supplier-new-name').press('Enter');
		await expect(page.getByTestId('supplier-new-panel')).toHaveCount(0);
		await expect(page).toHaveURL(/\/supplier-invoices\/new\?document=\d+$/);
		await expect(page.getByTestId('supplier-invoice-form-error')).toHaveCount(0);
		await expect(page.getByTestId('supplier-invoice-supplier').locator('option:checked')).toHaveText(
			supplierName,
		);

		// Saisie intacte, aperçu toujours là.
		await expect(page.getByTestId('supplier-invoice-iban')).toHaveValue('CH56 0483 5012 3456 7800 9');
		await expect(page.getByTestId('supplier-invoice-line-desc').first()).toHaveValue('Prestation E2');
		await expect(preview).toBeVisible();

		await page.getByTestId('supplier-invoice-submit').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/\d+$/);
		// La fiche montre l'IBAN saisi, normalisé par le serveur.
		await expect(page.getByText('CH5604835012345678009')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-document-name')).toHaveText(name);
		const { inv, docStatus } = await invoiceAndDocumentStatus(page, invoiceIdFromUrl(page));
		expect(inv.creditorIban).toBe('CH5604835012345678009');
		expect(inv.paymentReference).toBe('Facture E2-302b');
		expect(docStatus, 'la facture créée porte le document').toBe(200);
	});

});

/**
 * Story v017-3b (#687, AC-15) — une ligne qui n'est pas au centime : signalée sous elle,
 * refusée au clic par le message dédié sans rien enregistrer ; corrigée, la facture se crée.
 * La valeur traverse la frontière HTTP : seul un E2E le montre de bout en bout.
 */
test.describe('Une ligne au centime (Story v017-3b)', () => {
	test('E8 — 3 × 33.3333 refusée à la saisie, 1 × 99.99 enregistrée', async ({ page }) => {
		await login(page);
		const expenseAccountId = await ensurePayableAndExpense(page);
		const supplierId = await createSupplierViaApi(page, `Fournisseur E8 ${token()}`);

		await page.goto('/supplier-invoices/new');
		// Le fournisseur d'abord : le formulaire le refuse avant les lignes.
		await page.getByTestId('supplier-invoice-supplier').selectOption(String(supplierId));
		await fillFirstInvoiceLine(page, 'Prestation E8', '33.3333', expenseAccountId);
		// `fillFirstInvoiceLine` ne remplit pas la quantité.
		const line = page.getByTestId('supplier-invoice-line').first();
		await line.getByTestId('supplier-invoice-line-qty').fill('3');
		await expect(page.getByTestId('supplier-invoice-line-subcentime')).toHaveText(
			'Le montant de la ligne (99.9999) n’est pas au centime. Saisissez la ligne au montant facturé par le fournisseur, au centime.',
		);

		await page.getByTestId('supplier-invoice-submit').click();
		await expect(page.getByTestId('supplier-invoice-form-error')).toHaveText(
			'Une ligne n’est pas au centime : saisissez-la au montant facturé par le fournisseur, au centime.',
		);
		await expect(page).toHaveURL(/\/supplier-invoices\/new$/);

		await line.getByTestId('supplier-invoice-line-qty').fill('1');
		await line.getByTestId('supplier-invoice-line-unit-price').fill('99.99');
		await expect(page.getByTestId('supplier-invoice-line-subcentime')).toHaveCount(0);
		await page.getByTestId('supplier-invoice-submit').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/\d+$/);
		const { inv } = await invoiceAndDocumentStatus(page, invoiceIdFromUrl(page));
		expect(inv.totalAmount).toBe('99.9900');
	});
});

/**
 * Story 30-2c — joindre un document après coup, le détacher (parcours E4 → E5 → E7).
 *
 * ⚠️ **`describe.serial`, avec son motif** (patron `open-items.spec.ts`) : les trois
 * parcours portent sur UNE même facture — E4 la crée sans document (préparation, rejouée
 * ici), E5 y joint un document, E7 le détache puis en joint un autre. Chacun dépose sa
 * propre copie de fixture.
 */
test.describe.serial('Joindre puis détacher un document (Story 30-2c)', () => {
	let invoiceId = 0;
	let purchaseEntryId = 0;
	let attachedName = '';

	test('E4 — sans document : « Enregistrer une facture » mène à la page, la facture se crée sans pièce', async ({
		page,
	}) => {
		await login(page);
		const expenseAccountId = await ensurePayableAndExpense(page);
		const supplierId = await createSupplierViaApi(page, `Fournisseur E4 ${token()}`);

		await page.goto('/supplier-invoices');
		await page.getByTestId('supplier-invoice-new').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/new$/);
		await expect(page.getByTestId('supplier-invoice-new-preview')).toHaveCount(0);
		await expect(page.getByTestId('supplier-invoice-scan-btn')).toBeVisible();

		await page.getByTestId('supplier-invoice-supplier').selectOption(String(supplierId));
		await fillFirstInvoiceLine(page, 'Prestation E4', '30.00', expenseAccountId);
		await page.getByTestId('supplier-invoice-submit').click();
		await expect(page).toHaveURL(/\/supplier-invoices\/\d+$/);
		invoiceId = invoiceIdFromUrl(page);
		// Story v017-4b (#849, AC-30) : l'enregistrement crée un BROUILLON, sans écriture ;
		// E7 lit l'écriture d'achat : la facture se valide depuis sa fiche.
		await expect(page.getByTestId('supplier-invoice-status')).toHaveText('Brouillon');
		await page.getByTestId('supplier-invoice-validate').click();
		await page.getByTestId('supplier-invoice-validate-confirm').click();
		await expect(page.getByTestId('supplier-invoice-status')).toHaveText('Validée');
		const { inv, docStatus } = await invoiceAndDocumentStatus(page, invoiceId);
		expect(inv.contactId).toBe(supplierId);
		expect(docStatus, 'une facture sans document n’en a pas').toBe(404);
		purchaseEntryId = inv.purchaseJournalEntryId;
		expect(purchaseEntryId, 'la validation a passé l’écriture d’achat').toBeGreaterThan(0);
		// Story 30-2c (AC18) : la fiche propose de joindre, et ne propose rien d'autre.
		await expect(page.getByTestId('supplier-invoice-attach')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-source-document')).toHaveCount(0);
	});

	test('E5 — joindre un document à traiter : la fiche le montre, la liste ne l’a plus', async ({
		page,
	}, testInfo) => {
		expect(invoiceId, 'E4 a créé la facture').toBeGreaterThan(0);
		await login(page);
		attachedName = `e2e-e5-${token()}.png`;
		await deposit(attachedName, uniqueCopy(PNG_SANS_QR, 'png'));
		const report = await importViaApi(page);
		expect(report.accepted.map((a) => a.fileName)).toContain(attachedName);

		await page.goto(`/supplier-invoices/${invoiceId}`);
		await page.getByTestId('supplier-invoice-attach').click();
		const row = page.getByTestId('attach-document-row').filter({ hasText: attachedName });
		await expect(row).toHaveCount(1);
		await expect(row.getByTestId('attach-document-invoice-total')).toContainText('30.00');
		await row.getByTestId('attach-document-preview').click();
		await expect(row.getByTestId('document-preview-image')).toHaveAttribute('src', /^blob:/);
		await captureBothSchemes(page, testInfo, '302c-selecteur');

		page.once('dialog', (d) => void d.accept());
		await row.getByTestId('attach-document-submit').click();
		await expect(page.getByTestId('supplier-invoice-document-name')).toHaveText(attachedName);
		await expect(page.getByTestId('supplier-invoice-attach')).toHaveCount(0);
		await page.getByTestId('supplier-invoice-source-document').click();
		await expect(
			page.getByTestId('supplier-invoice-preview-panel').getByTestId('document-preview-image'),
		).toHaveAttribute('src', /^blob:/);
		await captureBothSchemes(page, testInfo, '302c-fiche-document');
		const { docStatus } = await invoiceAndDocumentStatus(page, invoiceId);
		expect(docStatus, 'le document se lit depuis la facture').toBe(200);

		await page.goto('/supplier-invoices/import');
		await expect(page.getByTestId('imported-row').filter({ hasText: attachedName })).toHaveCount(0);
	});

	test('E7 — détacher : retour dans « Documents à traiter », l’écriture ne le montre plus ; un autre document se joint', async ({
		page,
	}) => {
		expect(attachedName, 'E5 a joint un document').not.toBe('');
		await login(page);
		await page.goto(`/journal-entries/${purchaseEntryId}`);
		await expect(page.getByTestId('entry-source-document')).toBeVisible();

		await page.goto(`/supplier-invoices/${invoiceId}`);
		let message = '';
		page.once('dialog', (d) => {
			message = d.message();
			void d.accept();
		});
		await page.getByTestId('supplier-invoice-detach').click();
		await expect(page.getByTestId('supplier-invoice-attach')).toBeVisible();
		expect(message).toContain('Il reviendra dans les documents à traiter');
		const { docStatus } = await invoiceAndDocumentStatus(page, invoiceId);
		expect(docStatus).toBe(404);

		await page.goto('/supplier-invoices/import');
		await expect(page.getByTestId('imported-row').filter({ hasText: attachedName })).toHaveCount(1);
		await page.goto(`/journal-entries/${purchaseEntryId}`);
		await expect(page.getByText(/Écriture n°/)).toBeVisible();
		await expect(page.getByTestId('entry-source-document')).toHaveCount(0);

		// Un AUTRE document se joint à la même facture (M-c9 : l'unicité ne tient plus
		// l'ancien lien).
		const other = `e2e-e7-${token()}.png`;
		await deposit(other, uniqueCopy(PNG_SANS_QR, 'png'));
		await importViaApi(page);
		await page.goto(`/supplier-invoices/${invoiceId}`);
		await page.getByTestId('supplier-invoice-attach').click();
		const row = page.getByTestId('attach-document-row').filter({ hasText: other });
		page.once('dialog', (d) => void d.accept());
		await row.getByTestId('attach-document-submit').click();
		await expect(page.getByTestId('supplier-invoice-document-name')).toHaveText(other);
	});
});

test.describe('Le document depuis l’écriture (Story 30-2c)', () => {
	test('E6 — depuis l’écriture d’achat d’une facture à document : lien vers la facture, et le document sous « Pièces justificatives »', async ({
		page,
	}, testInfo) => {
		await login(page);
		const expenseAccountId = await ensurePayableAndExpense(page);
		const supplierId = await createSupplierViaApi(page, `Fournisseur E6 ${token()}`);
		// Préparé par l'API, copie propre de la fixture à QR distincte de celle d'E1.
		const name = `e2e-e6-${token()}.png`;
		await deposit(name, uniqueCopy(await readFixture('spc_e2e_discard.png'), 'png'));
		const report = await importViaApi(page);
		const entry = report.accepted.find((a) => a.fileName === name);
		expect(entry, `${name} importé`).toBeTruthy();
		const number = `FF-E6-${token()}`;
		const inv = await createInvoiceAndAttachViaApi(
			page,
			supplierId,
			number,
			expenseAccountId,
			entry!.importedSupplierInvoiceId,
		);

		await page.goto(`/journal-entries/${inv.purchaseJournalEntryId}`);
		const link = page.getByTestId('entry-supplier-invoice-link');
		// Story 33-1b (#926) : le lien dit le numéro interne, attribué à la validation.
		await expect(link).toHaveText(`Facture fournisseur ${inv.internalNumber}`);
		await expect(link).toHaveAttribute('href', `/supplier-invoices/${inv.id}`);
		// Story 120-7c (#2285) : un seul endroit où l'ouvrir, « Pièces justificatives ».
		await expect(page.getByTestId('entry-source-document-view')).toHaveCount(0);
		await page.getByTestId(`entry-pieces-view-supplierDocument-${inv.id}`).click();
		await expect(
			page
				.getByTestId(`entry-pieces-item-supplierDocument-${inv.id}`)
				.getByTestId('document-preview-image'),
		).toHaveAttribute('src', /^blob:/);
		await captureBothSchemes(page, testInfo, '302c-ecriture-document');
		await link.click();
		await expect(page).toHaveURL(new RegExp(`/supplier-invoices/${inv.id}$`));
		await expect(page.getByTestId('supplier-invoice-document-name')).toHaveText(name);
	});
});

/**
 * Crée une facture fournisseur sans document par l'API, puis y joint le document à traiter
 * `importedId` (Story 30-2c, `POST /supplier-invoices/{id}/source-document`).
 */
async function createInvoiceAndAttachViaApi(
	page: Page,
	contactId: number,
	number: string,
	expenseAccountId: number,
	importedId: number,
): Promise<{ id: number; purchaseJournalEntryId: number; internalNumber: string }> {
	const ctx = await authedApiContext(page);
	try {
		const created = await ctx.post('/api/v1/supplier-invoices', {
			data: {
				contactId,
				supplierInvoiceNumber: number,
				invoiceDate: todayInZurich(),
				lines: [
					{
						description: 'Prestation E6',
						quantity: '1',
						unitPrice: '25.00',
						vatRate: '0',
						expenseAccountId,
					},
				],
			},
		});
		expect(created.status(), `création : ${await created.text()}`).toBe(201);
		const draft = await created.json();
		// Story v017-4b (#849, AC-30) : la création rend un brouillon, sans écriture ; E6
		// lit l'écriture d'achat — la facture se valide d'abord.
		const validated = await ctx.post(`/api/v1/supplier-invoices/${draft.id}/validate`, {
			data: { version: draft.version },
		});
		expect(validated.status(), `validation : ${await validated.text()}`).toBe(200);
		const inv = await validated.json();
		const attached = await ctx.post(`/api/v1/supplier-invoices/${inv.id}/source-document`, {
			data: { importedSupplierInvoiceId: importedId },
		});
		expect(attached.status(), `rattachement : ${await attached.text()}`).toBe(200);
		return {
			id: inv.id,
			purchaseJournalEntryId: inv.purchaseJournalEntryId,
			internalNumber: inv.internalNumber,
		};
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 41-1 (#235, AC2, AC4) — le document d'un fournisseur est servi avec
 * son type et `nosniff`, et s'ouvre dans l'aperçu ; un fichier qui n'est pas un
 * PDF, renommé `.pdf`, est refusé à l'import.
 */
test.describe('Type servi et refus à l’import (Story 41-1)', () => {
	test('un PDF est servi avec son type et nosniff ; un HTML et un SVG renommés .pdf sont refusés', async ({
		page,
	}) => {
		await login(page);

		// (a) Un PDF : son type, nosniff, le cadre de l'aperçu.
		const nomPdf = `e2e-41-1-document-${token()}.pdf`;
		await deposit(nomPdf, uniqueCopy(PDF_SANS_QR, 'pdf'));
		const row = await importAndFindRow(page, nomPdf);
		const served = page.waitForResponse((r) => r.url().includes('/source-document'));
		await row.getByTestId('imported-preview').click();
		const resp = await served;
		expect(resp.headers()['content-type']).toBe('application/pdf');
		expect(resp.headers()['x-content-type-options']).toBe('nosniff');
		await expect(row.locator('[data-page="1"]')).toHaveAttribute('data-drawn', 'true');

		// (b) HTML et (c) SVG renommés .pdf : refusés à l'import.
		const nomHtml = `e2e-41-1-html-${token()}.pdf`;
		await deposit(nomHtml, Buffer.from('<!doctype html><html><body>pas un pdf</body></html>'));
		const nomSvg = `e2e-41-1-svg-${token()}.pdf`;
		await deposit(nomSvg, Buffer.from('<svg xmlns="http://www.w3.org/2000/svg"><text>x</text></svg>'));

		await page.goto('/supplier-invoices/import');
		await page.getByTestId('inbox-import-trigger').click();
		await expect(page.getByTestId('inbox-import-report')).toBeVisible();
		for (const n of [nomHtml, nomSvg]) {
			const r = page.getByTestId('inbox-import-file-row').filter({ hasText: n });
			await expect(r).toHaveAttribute('data-state', 'refused');
			await expect(r.getByTestId('inbox-import-failed-row')).toBeVisible();
			await expect(page.getByTestId('imported-row').filter({ hasText: n })).toHaveCount(0);
		}
	});
});
