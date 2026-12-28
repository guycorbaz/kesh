import path from 'node:path';
import { expect, test, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import {
	afficherAncienNomLong,
	nomDe120,
	verifierDefilementDuTableau,
	verifierHauteurParMode,
	verifierLargeurDeListe,
	verifierNomLong,
} from './helpers/largeur';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

/**
 * Tests E2E — Factures fournisseurs & règlement binaire (Story 12.2, #191).
 *
 * Parcours : enregistrer une facture fournisseur (API) puis la régler via l'UI
 * (compte interne), et vérifier que la facture passe « Payée ».
 */

async function login(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

async function createSupplierViaApi(
	page: import('@playwright/test').Page,
	name: string,
): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name,
				isClient: false,
				isSupplier: true,
				address: 'Rue 2\n1000 Lausanne',
				defaultPaymentTerms: '30 jours net',
			},
		});
		expect(res.ok(), `createSupplier failed: ${res.status()}`).toBeTruthy();
		return (await res.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Garantit qu'un compte créanciers (2000) est configuré + retourne un compte de charge + un compte interne. */
async function ensureConfigAndAccounts(page: import('@playwright/test').Page): Promise<{
	expenseAccountId: number;
	internalAccountId: number;
}> {
	const ctx = await authedApiContext(page);
	try {
		const accRes = await ctx.get('/api/v1/accounts');
		expect(accRes.ok()).toBeTruthy();
		const accounts = (await accRes.json()) as Array<{
			id: number;
			number: string;
			accountType: string;
			active: boolean;
			postable: boolean;
		}>;
		const payable = accounts.find((a) => a.number === '2000');
		const expense = accounts.find((a) => a.accountType === 'Expense' && a.active && a.postable);
		const internal = accounts.find((a) => a.accountType === 'Asset' && a.active && a.postable);
		expect(payable, 'compte 2000 attendu dans le plan comptable').toBeTruthy();
		expect(expense, 'un compte de charge attendu').toBeTruthy();
		expect(internal, 'un compte Asset attendu').toBeTruthy();

		// Le seed `with-company` (`seed_accounting_company`) ne désigne pas le compte
		// créanciers : on le pose ici quand il manque (Story 15-5d, AC6 — contournement
		// gardé ; il ne dépend pas de #521).
		const sRes = await ctx.get('/api/v1/company/invoice-settings');
		expect(sRes.ok()).toBeTruthy();
		const s = await sRes.json();
		if (s.defaultPayableAccountId == null) {
			const putRes = await ctx.put('/api/v1/company/invoice-settings', {
				data: { ...s, defaultPayableAccountId: payable!.id },
			});
			expect(putRes.ok(), `set payable failed: ${putRes.status()}`).toBeTruthy();
		}
		return { expenseAccountId: expense!.id, internalAccountId: internal!.id };
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function createSupplierInvoiceViaApi(
	page: import('@playwright/test').Page,
	contactId: number,
	expenseAccountId: number,
	validate = true,
	supplierInvoiceNumber: string | null = uniq('FF'),
): Promise<number> {
	const today = todayInZurich();
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/supplier-invoices', {
			data: {
				contactId,
				supplierInvoiceNumber,
				invoiceDate: today,
				dueDate: today,
				lines: [
					{
						description: 'Achat fourniture',
						quantity: '1',
						unitPrice: '500.00',
						vatRate: '8.10',
						expenseAccountId,
					},
				],
			},
		});
		expect(res.ok(), `create supplier invoice failed: ${res.status()}`).toBeTruthy();
		const draft = (await res.json()) as { id: number; version: number };
		if (!validate) return draft.id;
		// Story v017-4b (#849, AC-30) : la création rend un BROUILLON ; ces tests
		// paient ou annulent, ils valident donc la facture d'abord.
		const val = await ctx.post(`/api/v1/supplier-invoices/${draft.id}/validate`, {
			data: { version: draft.version },
		});
		expect(val.ok(), `validate supplier invoice failed: ${val.status()}`).toBeTruthy();
		return draft.id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test (hors dépôt). */
function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

test.describe('Factures fournisseurs', () => {
	// v0172-correctifs (#870, AC-B4) — la liste se pagine et se filtre par l'adresse :
	// 55 brouillons, 50 en page 1, 5 après « Suivant » ; l'entrée du menu ramène la
	// liste par défaut, page 1 (lecture réactive de l'adresse, même instance de page).
	test('#870 — 55 brouillons : 50, puis 5 après Suivant ; le menu ramène la liste par défaut', async ({
		page,
	}, testInfo) => {
		test.setTimeout(120_000);
		await login(page);
		const { expenseAccountId } = await ensureConfigAndAccounts(page);
		const supplierId = await createSupplierViaApi(page, uniq('Fournisseur'));
		const before = await (async () => {
			const ctx = await authedApiContext(page);
			try {
				const r = await ctx.get('/api/v1/supplier-invoices?status=draft&limit=1');
				return ((await r.json()) as { total: number }).total;
			} finally {
				await disposeContextSafe(ctx);
			}
		})();
		for (let i = 0; i < 55; i++) {
			await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId, false);
		}
		const drafts = before + 55;
		expect(drafts, 'montage : au moins 55 brouillons, au plus 100').toBeLessThanOrEqual(100);

		await page.goto('/supplier-invoices?status=draft');
		const rows = page.getByTestId('supplier-invoice-row');
		// Le contrôle (sonde positive), Brouillon seul coché : plus de bandeau (99-3).
		await expect(page.getByTestId('supplier-invoices-status-filter')).toBeVisible();
		await expect(page.getByTestId('supplier-invoices-status-draft')).toBeChecked();
		await expect(page.getByTestId('supplier-invoices-status-open')).not.toBeChecked();
		await expect(rows).toHaveCount(50);
		await expect(page.getByTestId('supplier-invoices-count')).toHaveText(`${drafts} factures`);
		await expect(page.getByTestId('supplier-invoices-prev')).toBeDisabled();
		await page.screenshot({ path: capturePath(testInfo, 'v0172b-870-brouillons-page1'), fullPage: true });

		await page.getByTestId('supplier-invoices-next').click();
		await expect(page).toHaveURL(/status=draft/);
		await expect(page).toHaveURL(/offset=50/);
		await expect(rows).toHaveCount(drafts - 50);
		await expect(page.getByTestId('supplier-invoices-next')).toBeDisabled();
		await page.screenshot({ path: capturePath(testInfo, 'v0172b-870-brouillons-page2'), fullPage: true });

		await page.getByTestId('nav-link-supplier-invoices').click();
		await expect(page).toHaveURL(/\/supplier-invoices$/);
		// L'adresse nue restaure le défaut : trois cases cochées, Annulée non (99-3).
		await expect(page.getByTestId('supplier-invoices-status-draft')).toBeChecked();
		await expect(page.getByTestId('supplier-invoices-status-open')).toBeChecked();
		await expect(page.getByTestId('supplier-invoices-status-paid')).toBeChecked();
		await expect(page.getByTestId('supplier-invoices-status-cancelled')).not.toBeChecked();
		await expect(page.getByTestId('supplier-invoices-status-reset')).toHaveCount(0);
		await expect(page.getByTestId('supplier-invoices-prev')).toBeDisabled();
		await expect(rows).toHaveCount(50);
	});

	// Story 114-5 (#2063) : au clavier, quand « Suivant » s'éteint à la dernière page, le focus passe
	// sur « Précédent » au lieu de retomber sur la page. Jumeau du test de la liste des factures : ici,
	// l'offset vient de l'adresse et la navigation garde le focus (`keepFocus`).
	test('le focus passe sur Précédent quand Suivant s’éteint (#2063)', async ({ page }) => {
		await login(page);
		const { expenseAccountId } = await ensureConfigAndAccounts(page);
		const supplierId = await createSupplierViaApi(page, uniq('Focus pagination'));
		await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId, false);
		// 120 factures simulées, pages de 50 : depuis offset 50, « Suivant » mène à la dernière page.
		await page.route(
			(url) => url.pathname === '/api/v1/supplier-invoices',
			async (route) => {
				const url = new URL(route.request().url());
				const offset = Number(url.searchParams.get('offset') ?? '0');
				url.searchParams.set('offset', '0');
				const res = await route.fetch({ url: url.toString() });
				await route.fulfill({ response: res, json: { ...(await res.json()), offset, total: 120 } });
			},
		);
		await page.goto('/supplier-invoices?offset=50');
		const next = page.getByTestId('supplier-invoices-next');
		await expect(next).toBeEnabled();
		await next.focus();
		// Sans attendre la relecture offset=100, le test finirait avec une requête interceptée en vol.
		const relue = page.waitForResponse((r) => {
			const url = new URL(r.url());
			return url.pathname === '/api/v1/supplier-invoices' && url.searchParams.get('offset') === '100';
		});
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(/offset=100/);
		await relue;
		await expect(next).toBeDisabled();
		await expect(page.getByTestId('supplier-invoices-prev')).toBeFocused();
	});

	// Story 25-3-a-2 (#414) — payer, puis annuler le RÈGLEMENT : la facture
	// redevient « validée », à payer, et l'écriture inverse est passée (Story v017-4b :
	// l'état `open` se nomme « Validée », décision Q4).
	// Story 98-4 (#1976) — une ligne s'ouvre au clavier, même un brouillon sans aucun numéro ; Ctrl+clic
	// sur le lien ouvre un onglet sans quitter la liste ; un clic ailleurs dans la ligne l'ouvre toujours.
	test('la liste s’ouvre au clavier, à Ctrl+clic et au clic de ligne (98-4)', async ({ page, context }) => {
		await login(page);
		const { expenseAccountId } = await ensureConfigAndAccounts(page);
		const name = uniq('Sans numéro');
		const supplierId = await createSupplierViaApi(page, name);
		const id = await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId, false, null);
		const liste = `/supplier-invoices?q=${encodeURIComponent(name)}`;
		const fiche = new RegExp(`/supplier-invoices/${id}$`);

		await page.goto(liste);
		const lien = page.getByTestId('supplier-invoice-open');
		await expect(lien).toHaveCount(1);
		await expect(lien).toHaveAttribute('aria-label', new RegExp(name));
		await page.getByTestId('supplier-invoices-sort-internal-number').focus();
		await page.keyboard.press('Tab');
		await expect(lien).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(fiche);

		await page.goto(liste);
		await expect(lien).toHaveCount(1);
		const onglet = context.waitForEvent('page');
		await lien.click({ modifiers: ['ControlOrMeta'] });
		const neuf = await onglet;
		await expect(neuf).toHaveURL(fiche);
		await expect(page).toHaveURL(/\/supplier-invoices\?q=/);
		await expect(lien).toBeVisible();
		await neuf.close();

		await page.getByTestId('supplier-invoice-row-date').click();
		await expect(page).toHaveURL(fiche);
	});

	// Story 98-4, revue P2 (AC10) — un nom très long passe à la ligne ; s'il ne se coupe pas, le tableau défile.
	test('un nom de 120 caractères ne cache ni le montant ni l’action (98-4)', async ({ page }) => {
		await login(page);
		const { expenseAccountId } = await ensureConfigAndAccounts(page);
		const total = page.getByTestId('supplier-invoice-row-total');
		const lister = async (nom: string) => {
			const court = uniq('Ancien');
			const supplierId = await createSupplierViaApi(page, court);
			await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId, false);
			await afficherAncienNomLong(page, '/api/v1/supplier-invoices', court, nom);
			await page.goto(`/supplier-invoices?q=${encodeURIComponent(court)}`);
			await expect(total).toHaveCount(1);
		};
		const nom = nomDe120(true);
		await lister(nom);
		await verifierNomLong(page, nom, total, page.getByTestId('supplier-invoice-open'));
		await lister(nomDe120(false));
		await verifierDefilementDuTableau(page);
	});

	// Story 98-4, revue P1 (M1) — la bulle d'un œil s'ouvre vers le haut, sur l'œil de la ligne du dessus : elle
	// ne doit jamais prendre le clic, ni ouverte à la souris, ni ouverte au clavier.
	test('la bulle d’aide d’une ligne ne prend pas le clic de la ligne du dessus (98-4)', async ({ page }) => {
		await login(page);
		const { expenseAccountId } = await ensureConfigAndAccounts(page);
		const name = uniq('Bulle');
		const supplierId = await createSupplierViaApi(page, name);
		await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId, false);
		await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId, false);
		const liste = `/supplier-invoices?q=${encodeURIComponent(name)}`;
		const yeux = page.getByTestId('supplier-invoice-open');
		const bulle = page.locator('[data-slot="tooltip-content"]');
		const centre = async (rang: number) => {
			const b = (await yeux.nth(rang).boundingBox())!;
			return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
		};

		await page.goto(liste);
		await expect(yeux).toHaveCount(2);
		await verifierLargeurDeListe(page);
		await verifierHauteurParMode(page);
		const href = (await yeux.nth(0).getAttribute('href')) as string;

		// À la souris : la bulle de la ligne 2 s'ouvre au survol ; on remonte pas à pas, on clique l'œil 1.
		const [haut, bas] = [await centre(0), await centre(1)];
		await page.mouse.move(bas.x, bas.y);
		await expect(bulle).toBeVisible();
		await expect(bulle).toHaveText((await yeux.nth(1).getAttribute('aria-label')) as string);
		for (let i = 1; i <= 12; i++) {
			await page.mouse.move(bas.x, bas.y + ((haut.y - bas.y) * i) / 12);
			await page.waitForTimeout(15);
		}
		await page.mouse.down();
		await page.mouse.up();
		await expect(page).toHaveURL(new RegExp(`${href}$`));

		// Au clavier : la bulle de la ligne 2 reste ouverte (focus), le clic à la souris sur l'œil 1 passe dessous.
		await page.mouse.move(0, 0);
		await page.goto(liste);
		await expect(yeux).toHaveCount(2);
		await yeux.nth(0).focus();
		await page.keyboard.press('Tab');
		await expect(yeux.nth(1)).toBeFocused();
		// Celle de la ligne 1 finit de se fermer : n'attendre que la bulle de la ligne 2, seule.
		await expect(bulle).toHaveCount(1);
		await expect(bulle).toHaveText((await yeux.nth(1).getAttribute('aria-label')) as string);
		await expect(bulle).toBeVisible();
		const cible = await centre(0);
		await page.mouse.click(cible.x, cible.y);
		await expect(page).toHaveURL(new RegExp(`${href}$`));
	});

	test('payer puis annuler le règlement : la facture redevient validée', async ({ page }) => {
		await login(page);
		const { expenseAccountId, internalAccountId } = await ensureConfigAndAccounts(page);
		const supplierId = await createSupplierViaApi(page, uniq('Fournisseur'));
		const invoiceId = await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId);

		await page.goto(`/supplier-invoices/${invoiceId}`);
		await page.getByLabel(/Compte interne/i).check();
		await page.getByTestId('pay-internal-account').selectOption(String(internalAccountId));
		await page.getByTestId('supplier-invoice-pay-submit').click();
		await expect(page.getByTestId('supplier-invoice-status')).toContainText(/Payée/i);

		// La confirmation est un `confirm()` natif : l'accepter.
		page.once('dialog', (d) => void d.accept());
		await page.getByTestId('supplier-invoice-settlement-cancel').click();

		await expect(page.getByTestId('supplier-invoice-status')).toContainText(/Validée/i);
		await expect(page.getByTestId('supplier-invoice-pay')).toBeVisible();

		const ctx = await authedApiContext(page);
		try {
			const inv = await (await ctx.get(`/api/v1/supplier-invoices/${invoiceId}`)).json();
			expect(inv.status).toBe('open');
			expect(inv.settlementJournalEntryId).toBeNull();
			expect(inv.paidAt).toBeNull();
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	// Story 25-3-c (#454) — annuler une facture PAYÉE : elle passe « annulée »,
	// et son règlement, détaché, redevient une écriture libre — contre-passable
	// depuis sa fiche d'écriture.
	test('annuler une facture payée : le règlement reste, détaché et contre-passable', async ({
		page,
	}) => {
		await login(page);
		const { expenseAccountId, internalAccountId } = await ensureConfigAndAccounts(page);
		const supplierId = await createSupplierViaApi(page, uniq('Fournisseur'));
		const invoiceId = await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId);

		await page.goto(`/supplier-invoices/${invoiceId}`);
		await page.getByLabel(/Compte interne/i).check();
		await page.getByTestId('pay-internal-account').selectOption(String(internalAccountId));
		await page.getByTestId('supplier-invoice-pay-submit').click();
		await expect(page.getByTestId('supplier-invoice-status')).toContainText(/Payée/i);
		const settlementHref = await page
			.getByTestId('supplier-invoice-settlement-entry')
			.getAttribute('href');
		expect(settlementHref).toMatch(/^\/journal-entries\/\d+$/);

		page.once('dialog', (d) => void d.accept());
		await page.getByTestId('supplier-invoice-cancel').click();
		await expect(page.getByTestId('supplier-invoice-cancelled-info')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-settlement-entry')).toHaveCount(0);

		// Le règlement n'appartient plus à la facture : sa fiche offre la contre-passation.
		await page.goto(settlementHref!);
		await expect(page.getByTestId('reverse-entry')).toBeVisible();
		await expect(page.getByTestId('reverse-blocked-reason')).toHaveCount(0);
	});

	test('enregistre et règle (compte interne) une facture fournisseur', async ({ page }) => {
		await login(page);
		const { expenseAccountId, internalAccountId } = await ensureConfigAndAccounts(page);
		const supplierId = await createSupplierViaApi(page, uniq('Fournisseur'));
		const invoiceId = await createSupplierInvoiceViaApi(page, supplierId, expenseAccountId);

		// La facture apparaît dans la liste.
		await page.goto('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-table')).toBeVisible();

		// Détail → règlement par compte interne.
		await page.goto(`/supplier-invoices/${invoiceId}`);
		await expect(page.getByTestId('supplier-invoice-status')).toContainText(/Validée/i);
		await page.getByLabel(/Compte interne/i).check();
		await page.getByTestId('pay-internal-account').selectOption(String(internalAccountId));
		await page.getByTestId('supplier-invoice-pay-submit').click();

		// Statut → Payée.
		await expect(page.getByTestId('supplier-invoice-status')).toContainText(/Payée/i);

		// Vérif backend : statut paid + écriture de règlement liée.
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.get(`/api/v1/supplier-invoices/${invoiceId}`);
			expect(res.ok()).toBeTruthy();
			const inv = await res.json();
			expect(inv.status).toBe('paid');
			expect(inv.settlementType).toBe('internal_account');
			expect(inv.settlementJournalEntryId).not.toBeNull();
		} finally {
			await disposeContextSafe(ctx);
		}
	});
});
