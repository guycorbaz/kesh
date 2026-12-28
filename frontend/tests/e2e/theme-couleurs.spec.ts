/**
 * Story 98-2 (#645, #1971) — filets, champs, survols, liens et contours, tels que le navigateur
 * les calcule.
 *
 * Presque tout tient dans `app.css` : les règles de base s'y disputent la priorité avec les
 * classes écrites aux balises, et jsdom ne charge pas cette feuille. Ces critères ne se prouvent
 * donc qu'ici. Les contrastes, eux, se calculent dans `theme-contrastes.test.ts`.
 *
 * Aucun sélecteur sur un libellé (KF-043, #326). `toHaveCSS` réessaie : les transitions de 150 ms
 * des boutons et des champs ne rendent pas la mesure instable.
 */
import { expect, test, type Page } from '@playwright/test';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createJournalEntryViaApi,
	createSupplierInvoiceViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';

const FILET = 'rgb(226, 232, 240)';
const BORD_CHAMP = 'rgb(127, 142, 163)';
const SURVOL = 'rgb(241, 245, 249)';
const DESIGNE = 'rgb(219, 234, 254)';
const BLEU = 'rgb(30, 64, 175)';
const BLEU_FOCUS = 'rgb(59, 130, 246)';
const ROUGE = 'rgb(185, 28, 28)';
const TEXTE = 'rgb(30, 41, 59)';
const BLANC = 'rgb(255, 255, 255)';

const IBAN = 'CH9300762011623852957';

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

/** Une facture fournisseur validée, à payer. */
async function factureFournisseur(page: Page): Promise<number> {
	const n = `${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
	const { supplierInvoiceId } = await createSupplierInvoiceViaApi(page, {
		supplierName: `Fournisseur ${n}`,
		number: `F-${n}`,
		paymentReference: 'Facture E2E',
		invoiceDate: todayInZurich(),
		dueDate: null,
		amount: '100.00',
		creditorIban: 'CH5604835012345678009',
	});
	return supplierInvoiceId;
}

test.describe('couleurs du thème (98-2)', () => {
	test('AC3 — Factures : les trois écritures de champ ont le même bord ; focus bleu', async ({ page }) => {
		await login(page);
		await page.goto('/invoices');
		// `ui/input` (border-input), puis une liste en `border-border`.
		await expect(page.locator('#invoice-search')).toHaveCSS('border-top-color', BORD_CHAMP);
		await expect(page.locator('#invoice-date-from')).toHaveCSS('border-top-color', BORD_CHAMP);
		await expect(page.locator('#invoice-status-filter')).toHaveCSS('border-top-color', BORD_CHAMP);
		await page.locator('#invoice-search').focus();
		await expect(page.locator('#invoice-search')).toHaveCSS('border-top-color', BLEU_FOCUS);
		// Un champ nu (`border` sans couleur).
		await page.goto('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-search')).toHaveCSS('border-top-color', BORD_CHAMP);
	});

	test('AC3 — un champ en erreur garde son bord rouge, dans les deux écritures', async ({ page }) => {
		await login(page);
		// Champ nu et `class:border-destructive`.
		await page.goto('/supplier-invoices/new');
		const montant = page.getByTestId('supplier-invoice-expected-amount');
		await expect(montant).toHaveCSS('border-top-color', BORD_CHAMP);
		await montant.fill('abc');
		await expect(montant).toHaveCSS('border-top-color', ROUGE);
		// `class:border-border` qui cède la place à `class:border-destructive`.
		await page.goto('/settings/invoicing');
		const minimum = page.getByTestId('settings-minimum-invoice-amount');
		await expect(minimum).toHaveCSS('border-top-color', BORD_CHAMP);
		await minimum.fill('abc');
		await expect(minimum).toHaveCSS('border-top-color', ROUGE);
	});

	test('AC2, AC4 — Factures fournisseurs : filets gris, ligne survolée', async ({ page }) => {
		await login(page);
		await factureFournisseur(page);
		await page.goto('/supplier-invoices');
		const ligne = page.getByTestId('supplier-invoice-row').first();
		await expect(ligne).toHaveCSS('border-bottom-color', FILET);
		await expect(page.locator('[data-testid="supplier-invoices-table"] thead tr')).toHaveCSS(
			'border-bottom-color',
			FILET,
		);
		await ligne.hover();
		await expect(ligne).toHaveCSS('background-color', SURVOL);
	});

	test('AC4 — menu, infobulle : l’élément désigné se voit, le fond est opaque', async ({ page }) => {
		await login(page);
		await page.getByTestId('user-menu-trigger').click();
		await page.keyboard.press('ArrowDown');
		const designe = page.locator('[data-slot="dropdown-menu-item"]:focus');
		await expect(designe).toHaveCSS('background-color', DESIGNE);
		await page.goto('/journal-entries');
		await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
		await page.locator('th [data-slot="tooltip-trigger"]').first().hover();
		const bulle = page.locator('[data-slot="tooltip-content"]');
		await expect(bulle).toHaveCSS('background-color', TEXTE);
		await expect(bulle).toHaveCSS('color', BLANC);
	});

	test('AC4, AC7 — écriture : dialogue à fond blanc, lien bleu et souligné', async ({ page }) => {
		await login(page);
		const id = await createJournalEntryViaApi(page, 'Écriture à contre-passer');
		await page.goto(`/journal-entries/${id}`);
		await page.getByTestId('reverse-entry').click();
		// #1848 : la fenêtre commune, dont le contenu porte lui-même le fond (`bg-popover`).
		await expect(page.getByRole('dialog')).toHaveCSS('background-color', BLANC);
		await page.getByTestId('reverse-entry-confirm').click();
		const lien = page.getByTestId('reverses-link').locator('a');
		await expect(lien).toHaveCSS('color', BLEU);
		await expect(lien).toHaveCSS('text-decoration-line', 'underline');
		// Le lien d'un compte, par `LINK_CLASS`.
		const compte = page.locator('a[href*="tab=general-ledger"].underline').first();
		await expect(compte).toHaveCSS('color', BLEU);
		// Le menu garde la couleur du texte.
		await expect(page.locator('nav a[href="/contacts"]').first()).toHaveCSS('color', TEXTE);
	});

	// Verts avant la story : ils tiennent la quatrième règle de base (les contours colorés).
	test('AC9 — lot de paiement : le bouton bleu et le bouton rouge gardent leur contour', async ({ page }) => {
		await login(page);
		const facture = await factureFournisseur(page);
		const bankAccountId = await wiredBankAccountViaApi(page, IBAN);
		const ctx = await authedApiContext(page);
		let lot: number;
		try {
			const res = await ctx.post('/api/v1/payment-batches', {
				data: { bankAccountId, requestedExecutionDate: todayInZurich(), supplierInvoiceIds: [facture] },
			});
			expect(res.ok(), `lot : ${res.status()} ${await res.text()}`).toBeTruthy();
			lot = (await res.json()).batch.id as number;
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto(`/payment-batches/${lot}`);
		await expect(page.getByTestId('payment-batch-download')).toHaveCSS('border-top-color', BLEU);
		await expect(page.getByTestId('payment-batch-cancel')).toHaveCSS('border-top-color', ROUGE);
	});

	test('AC8 — Contacts : un système en sombre ne change rien', async ({ page }) => {
		await login(page);
		await createContactWithAddressViaApi(page, `Contact sombre ${Date.now()}`);
		/** Couleurs calculées de tout ce que la page et son dialogue affichent. */
		const couleurs = async (colorScheme: 'light' | 'dark') => {
			await page.emulateMedia({ colorScheme });
			await page.goto('/contacts');
			await expect(page.locator('tbody tr').first()).toBeVisible();
			await page.getByTestId('contact-new').click();
			await expect(page.locator('#form-name')).toBeVisible();
			// Les transitions et l'animation d'ouverture du dialogue, finies.
			await page.evaluate(() => Promise.all(document.getAnimations().map((a) => a.finished.catch(() => {}))));
			return page.evaluate(() =>
				[...document.querySelectorAll('body *')].map((e) => {
					const s = getComputedStyle(e);
					return [e.tagName, s.color, s.backgroundColor, s.borderTopColor].join(' ');
				}),
			);
		};
		const clair = await couleurs('light');
		expect(clair.length).toBeGreaterThan(100);
		expect(await couleurs('dark')).toEqual(clair);
	});
});
