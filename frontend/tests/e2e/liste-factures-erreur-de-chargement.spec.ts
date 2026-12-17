import { expect, test, type Page, type Route } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createSupplierInvoiceViaApi,
	todayInZurich,
} from './helpers/api-fixtures';

/**
 * Story 101-3 (#1987) — une erreur de chargement des listes de factures (clients et fournisseurs) ne
 * s'affiche plus comme une liste vide : un avis d'erreur reste à la place de la liste, avec *Réessayer*.
 *
 * L'erreur se provoque par une **interception de route** (`page.route`), jamais en arrêtant le backend :
 * la première lecture rend 500 (que `api-client` ne reprend pas : seuls 503, réseau et délai le sont),
 * les suivantes passent (`route.continue()`).
 *
 * Sélecteurs par `data-testid` (jamais un libellé traduit, garde KF-043).
 *
 * # Recette visuelle
 *
 * Si `KESH_E2E_CAPTURES_DIR` est posé, le dernier test capture chaque état touché (thème clair, base
 * de démonstration inventée) ; hors dépôt. Sans la variable, rien n'est écrit.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

const MESSAGE_SERVEUR = 'Le serveur a rencontré une erreur de test (101-3).';

/** La lecture de la liste (et non une fiche ni une sous-ressource) : le chemin exact. */
const estLaListe = (chemin: string) => (url: URL) => url.pathname === chemin;

/** La première lecture rend 500 ; les suivantes passent. Rend le nombre de lectures vues. */
async function pannePuisReprise(page: Page, chemin: string): Promise<() => number> {
	let lectures = 0;
	await page.route(estLaListe(chemin), async (route: Route) => {
		lectures += 1;
		if (lectures === 1) {
			await route.fulfill({
				status: 500,
				contentType: 'application/json',
				body: JSON.stringify({ error: { code: 'INTERNAL_ERROR', message: MESSAGE_SERVEUR } }),
			});
			return;
		}
		await route.continue();
	});
	return () => lectures;
}

test.describe('Liste en erreur de chargement (Story 101-3, #1987)', () => {
	test('factures clients : l’avis d’erreur, jamais « Aucune facture. » ; Réessayer rend le tableau', async ({ page }) => {
		await login(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('Erreur SA'));
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post('/api/v1/invoices', {
				data: {
					contactId,
					date: todayInZurich(),
					dueDate: todayInZurich(),
					paymentTerms: '30 jours net',
					lines: [{ description: 'Prestation', quantity: '1', unitPrice: '100.00', vatRate: '0.00' }],
				},
			});
			expect(res.ok(), `création : ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		const lectures = await pannePuisReprise(page, '/api/v1/invoices');
		await page.goto('/invoices');

		const avis = page.getByTestId('invoice-list-load-error');
		await expect(avis).toBeVisible({ timeout: 15000 });
		await expect(avis).toHaveAttribute('role', 'alert');
		await expect(avis).toContainText(MESSAGE_SERVEUR);
		await expect(page.getByTestId('invoice-empty-list')).toHaveCount(0);
		await expect(page.getByTestId('invoice-row-date')).toHaveCount(0);

		await page.getByTestId('invoice-list-retry').click();
		await expect(page.getByTestId('invoice-row-date').first()).toBeVisible({ timeout: 15000 });
		await expect(avis).toHaveCount(0);
		await expect(page.getByTestId('invoice-empty-list')).toHaveCount(0);
		expect(lectures()).toBe(2);
	});

	test('factures fournisseurs : l’avis d’erreur, jamais « Aucune facture fournisseur… » ; Réessayer rend le tableau', async ({ page }) => {
		await login(page);
		await createSupplierInvoiceViaApi(page, {
			supplierName: uniq('Fournisseur Erreur SA'),
			number: 'FF-ERR-1',
			paymentReference: null,
			invoiceDate: todayInZurich(),
			dueDate: null,
			amount: '100.00',
		});
		const lectures = await pannePuisReprise(page, '/api/v1/supplier-invoices');
		await page.goto('/supplier-invoices');

		const avis = page.getByTestId('supplier-invoices-load-error');
		await expect(avis).toBeVisible({ timeout: 15000 });
		await expect(avis).toHaveAttribute('role', 'alert');
		await expect(avis).toContainText(MESSAGE_SERVEUR);
		await expect(page.getByTestId('supplier-invoices-empty')).toHaveCount(0);
		await expect(page.getByTestId('supplier-invoices-table')).toHaveCount(0);

		await page.getByTestId('supplier-invoices-retry').click();
		await expect(page.getByTestId('supplier-invoices-table')).toBeVisible({ timeout: 15000 });
		await expect(avis).toHaveCount(0);
		expect(lectures()).toBe(2);
	});
});

// Recette visuelle (hors dépôt) : chaque état touché, thème clair, données inventées.
test.describe('Recette visuelle 101-3', () => {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	test.skip(!dossier, 'KESH_E2E_CAPTURES_DIR non posé : aucune capture');

	/** Une lecture retenue jusqu'à `liberer()` : l'état « Chargement… ». */
	async function retenir(page: Page, chemin: string) {
		let liberer!: () => void;
		const porte = new Promise<void>((ok) => (liberer = ok));
		await page.route(estLaListe(chemin), async (route) => {
			await porte;
			await route.continue();
		});
		return liberer;
	}

	async function vide(page: Page, chemin: string) {
		await page.route(estLaListe(chemin), (route) =>
			route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({ items: [], total: 0, offset: 0, limit: 20 }),
			}),
		);
	}

	test('captures des deux listes et de /design-system', async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 800 });
		await login(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('Cabinet Exemple'));
		const ctx = await authedApiContext(page);
		try {
			for (const montant of ['120.00', '480.00']) {
				const res = await ctx.post('/api/v1/invoices', {
					data: {
						contactId,
						date: todayInZurich(),
						dueDate: todayInZurich(),
						paymentTerms: '30 jours net',
						lines: [{ description: 'Prestation', quantity: '1', unitPrice: montant, vatRate: '0.00' }],
					},
				});
				expect(res.ok()).toBeTruthy();
			}
		} finally {
			await disposeContextSafe(ctx);
		}
		await createSupplierInvoiceViaApi(page, {
			supplierName: uniq('Fournitures Exemple SA'),
			number: 'FF-DEMO-1',
			paymentReference: null,
			invoiceDate: todayInZurich(),
			dueDate: null,
			amount: '250.00',
		});
		const shot = (nom: string) => page.screenshot({ path: `${dossier}/${nom}.png`, fullPage: true });

		for (const [prefixe, url, chemin, tableau, avisId, reessayer, videId] of [
			['clients', '/invoices', '/api/v1/invoices', 'invoice-row-date', 'invoice-list-load-error', 'invoice-list-retry', 'invoice-empty-list'],
			['fournisseurs', '/supplier-invoices', '/api/v1/supplier-invoices', 'supplier-invoices-table', 'supplier-invoices-load-error', 'supplier-invoices-retry', 'supplier-invoices-empty'],
		] as const) {
			// Tableau
			await page.goto(url);
			await expect(page.getByTestId(tableau).first()).toBeVisible({ timeout: 15000 });
			await shot(`${prefixe}-1-tableau`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			// Chargement
			const liberer = await retenir(page, chemin);
			await page.goto(url);
			await expect(page.getByText('Chargement…')).toBeVisible({ timeout: 15000 });
			await shot(`${prefixe}-2-chargement`);
			liberer();
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			// Erreur puis Réessayer réussi
			await pannePuisReprise(page, chemin);
			await page.goto(url);
			await expect(page.getByTestId(avisId)).toBeVisible({ timeout: 15000 });
			await shot(`${prefixe}-3-erreur`);
			await page.getByTestId(reessayer).click();
			await expect(page.getByTestId(tableau).first()).toBeVisible({ timeout: 15000 });
			await shot(`${prefixe}-4-apres-reessayer`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			// Liste réellement vide
			await vide(page, chemin);
			await page.goto(url);
			await expect(page.getByTestId(videId)).toBeVisible({ timeout: 15000 });
			await shot(`${prefixe}-5-vide`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });
		}

		// Erreur après données : tableau affiché, puis échec d'un changement de filtre.
		await page.goto('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-table')).toBeVisible({ timeout: 15000 });
		await page.route(estLaListe('/api/v1/supplier-invoices'), (route) =>
			route.fulfill({
				status: 500,
				contentType: 'application/json',
				body: JSON.stringify({ error: { code: 'INTERNAL_ERROR', message: MESSAGE_SERVEUR } }),
			}),
		);
		await page.getByTestId('supplier-invoices-status-cancelled').click();
		await expect(page.getByTestId('supplier-invoices-load-error')).toBeVisible({ timeout: 15000 });
		await shot('fournisseurs-6-erreur-apres-filtre');
		await page.unrouteAll({ behavior: 'ignoreErrors' });

		await page.goto('/design-system');
		const section = page.getByTestId('ds-notice');
		await expect(section).toBeVisible();
		await section.screenshot({ path: `${dossier}/design-system-avis.png` });
	});
});
