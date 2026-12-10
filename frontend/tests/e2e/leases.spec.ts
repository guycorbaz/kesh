import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createContactWithAddressViaApi, createUser, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Tests E2E — Story 80-1b : l'écran de la fiche de bail (`/leases`, `/leases/new`, `/leases/{id}`).
 *
 * Sélecteurs : des `data-testid` et des `id` (`lease-f-<champ>`), jamais un libellé traduit
 * (`e2e-selecteurs-traduits.test.ts`). Le premier test s'exécute sur une liste VIDE : il reste en
 * tête du fichier (un seul worker, ordre du fichier).
 *
 * Le test du taux désactivé crée son propre taux (4,44) : il ne touche à aucun taux semé, pour ne
 * pas faire rougir les autres specs qui partagent la société (patron de
 * `products-vat-disabled.spec.ts`, qui prend 5,55). Il passe par le menu et par l'écran
 * *Taux de TVA* : le cache de session des taux n'est rempli que par un composant qui appelle
 * `getVatRates()` (#1933).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const uniq = () => `${Date.now().toString().slice(-7)}${Math.floor(Math.random() * 100)}`;

async function loginAdmin(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function revenueAccount(
	ctx: APIRequestContext,
	name: string,
): Promise<{ id: number; number: string; name: string }> {
	const number = `R${uniq()}`;
	const res = await ctx.post('/api/v1/accounts', { data: { number, name, accountType: 'Revenue' } });
	expect(res.ok(), `compte ${name} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return { ...((await res.json()) as { id: number }), number, name };
}

async function leaseViaApi(
	ctx: APIRequestContext,
	data: { contactId: number; objectLabel: string; rentAccountId: number } & Record<string, unknown>,
): Promise<{ id: number; version: number }> {
	const res = await ctx.post('/api/v1/leases', {
		data: {
			startDate: '2026-01-01',
			vatRate: '0.00',
			rents: [{ validFrom: '2026-01-01', rentAmount: '1000.00' }],
			...data,
		},
	});
	expect(res.ok(), `fiche de bail : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as { id: number; version: number };
}

async function pickContact(page: Page, name: string): Promise<void> {
	await page.locator('#lease-f-contactId').fill(name);
	await page.getByRole('listbox').getByRole('option').filter({ hasText: name }).first().click();
}

async function pickAccount(page: Page, number: string): Promise<void> {
	await page.locator('#lease-f-rentAccountId').fill(number);
	await page.getByRole('listbox').getByRole('option').filter({ hasText: number }).first().click();
}

/** La réponse d'erreur d'un serveur, au format de l'API. */
const apiError = (code: string, message: string, details: Record<string, unknown> = {}) =>
	JSON.stringify({ error: { code, message, details } });

test('liste vide, puis créer une fiche (deux lignes, échéance, garantie), la relire, la modifier, l’archiver et la réactiver', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire ${uniq()}`;
		await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Produits des loyers e2e');

		// 1. Par le menu : la liste est vide et l'explique.
		await page.getByTestId('nav-link-leases').click();
		await expect(page).toHaveURL(/\/leases$/);
		await expect(page.getByTestId('leases-empty')).toBeVisible();

		// 2. Nouvelle fiche : TVA à 0 % proposée ; champs saisis.
		await page.getByTestId('leases-new-button').click();
		await expect(page).toHaveURL(/\/leases\/new$/);
		await expect(page.locator('#lease-f-vatRate')).toHaveValue('0.00');
		await expect(page.getByTestId('lease-vat-exempt-help')).toBeVisible();
		await pickContact(page, name);
		await page.locator('#lease-f-objectLabel').fill('Appartement 3 pièces');
		await page.locator('#lease-f-startDate').fill('2026-01-01');
		await page.locator('#lease-f-rent-0-rentAmount').fill('1500.00');
		await page.getByTestId('lease-rent-add').click();
		await page.locator('#lease-f-rent-1-validFrom').fill('2026-07-01');
		await page.locator('#lease-f-rent-1-rentAmount').fill('1550.00');
		await page.locator('#lease-f-dueTerms').fill('payable d’avance le 1er du mois');
		await pickAccount(page, account.number);
		await page.locator('#lease-f-depositHeld').check();
		await page.locator('#lease-f-depositAmount').fill('4500.00');
		await page.locator('#lease-f-depositBank').fill('Banque cantonale');
		await page.getByTestId('lease-save').click();

		// 3. La fiche s'ouvre ; relue par l'API.
		await expect(page).toHaveURL(/\/leases\/\d+$/);
		const id = Number(page.url().split('/').pop());
		const got = await (await ctx.get(`/api/v1/leases/${id}`)).json();
		expect(got.rents.map((r: { rentAmount: string }) => r.rentAmount)).toEqual(['1500.00', '1550.00']);
		expect(got.depositHeld).toBe(true);
		expect(got.dueTerms).toBe('payable d’avance le 1er du mois');
		expect(got.rentAccountId).toBe(account.id);

		// 4. Modifier le loyer par une ligne neuve ; la plus ancienne n'a pas de bouton Retirer.
		await expect(page.getByTestId('lease-rent-remove-0')).toHaveCount(0);
		await expect(page.getByTestId('lease-rent-remove-1')).toBeVisible();
		await page.getByTestId('lease-rent-add').click();
		await page.locator('#lease-f-rent-2-validFrom').fill('2026-10-01');
		await page.locator('#lease-f-rent-2-rentAmount').fill('1600.00');
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).rents.length)
			.toBe(3);

		// 5. Archiver (avec confirmation), la fiche passe en lecture seule.
		await page.getByTestId('lease-archive').click();
		await expect(page.getByTestId('lease-archive-dialog')).toBeVisible();
		await page.getByTestId('lease-archive-confirm').click();
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
		await expect(page.getByTestId('lease-save')).toHaveCount(0);
		await expect(page.locator('#lease-f-objectLabel')).toBeDisabled();

		// 6. Liste : l'archivé n'y est qu'avec la case ; réactiver sans confirmation.
		await page.getByTestId('nav-link-leases').click();
		await expect(page.getByTestId(`lease-row-${id}`)).toHaveCount(0);
		await page.getByTestId('leases-include-archived').check();
		await expect(page.getByTestId(`lease-state-${id}`)).toHaveAttribute('data-state', 'archived');
		await page.getByTestId(`lease-link-${id}`).click();
		await page.getByTestId('lease-reactivate').click();
		await expect(page.getByTestId('lease-archive')).toBeVisible();
		const after = await (await ctx.get(`/api/v1/leases/${id}`)).json();
		expect(after.active).toBe(true);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('la liste s’ouvre au clavier : Tab jusqu’au lien du locataire, Entrée', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `AAA Clavier ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers clavier');
		const { id } = await leaseViaApi(ctx, { contactId, objectLabel: 'Studio', rentAccountId: account.id });

		await page.getByTestId('nav-link-leases').click();
		await expect(page.getByTestId(`lease-link-${id}`)).toBeVisible();
		// Depuis le haut de page, Tab traverserait la barre latérale : on part d'un voisin du tableau.
		await page.getByTestId('leases-include-archived').focus();
		await page.keyboard.press('Tab');
		await expect(page.locator(':focus')).toHaveAttribute('data-testid', /^lease-link-\d+$/);
		const href = await page.locator(':focus').getAttribute('href');
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(new RegExp(`${href}$`));
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('fin avant l’entrée : refus du serveur près du champ ; enregistrer verrouillé pendant l’envoi', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire fin ${uniq()}`;
		await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers fin');
		await page.getByTestId('nav-link-leases').click();
		await page.getByTestId('leases-new-button').click();
		await pickContact(page, name);
		await page.locator('#lease-f-objectLabel').fill('Bureau');
		await page.locator('#lease-f-startDate').fill('2026-03-01');
		await page.locator('#lease-f-endDate').fill('2026-01-01');
		await page.locator('#lease-f-rent-0-rentAmount').fill('800.00');
		await pickAccount(page, account.number);

		// Réponse retardée : le bouton se verrouille, puis le refus du serveur s'affiche près de « Fin ».
		await page.route('**/api/v1/leases', async (route) => {
			if (route.request().method() === 'POST') await new Promise((r) => setTimeout(r, 1200));
			await route.continue();
		});
		await page.getByTestId('lease-save').click();
		await expect(page.getByTestId('lease-save')).toBeDisabled();
		const erreur = page.getByTestId('lease-error-endDate');
		await expect(erreur).toBeVisible();
		await expect(erreur).toHaveAttribute('role', 'alert');
		await expect(page.locator('#lease-f-endDate')).toHaveAttribute('aria-invalid', 'true');
		await expect(page.getByTestId('lease-save')).toBeEnabled();
		// L'erreur s'efface dès que la valeur du champ change.
		await page.locator('#lease-f-endDate').fill('2026-12-31');
		await expect(erreur).toHaveCount(0);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('le dialogue d’archivage se verrouille pendant l’envoi ; l’erreur d’archivage reste dans le dialogue', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire dialogue ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers dialogue');
		const { id } = await leaseViaApi(ctx, { contactId, objectLabel: 'Local', rentAccountId: account.id });
		await page.getByTestId('nav-link-leases').click();
		await page.getByTestId(`lease-link-${id}`).click();

		// Erreur (500 simulé) : dans le dialogue, qui reste ouvert.
		let fail = true;
		await page.route(`**/api/v1/leases/${id}/archive`, async (route) => {
			if (fail) {
				await new Promise((r) => setTimeout(r, 800));
				await route.fulfill({
					status: 500,
					contentType: 'application/json',
					body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
				});
			} else {
				await new Promise((r) => setTimeout(r, 800));
				await route.continue();
			}
		});
		await page.getByTestId('lease-archive').click();
		const dialog = page.getByTestId('lease-archive-dialog');
		await expect(dialog).toBeVisible();
		await page.getByTestId('lease-archive-confirm').click();

		// Pendant l'envoi : Échap et clic extérieur sans effet, croix absente, « Annuler » désactivé.
		await expect(page.getByTestId('lease-archive-cancel')).toBeDisabled();
		await expect(page.getByTestId('lease-archive-confirm')).toBeDisabled();
		await expect(dialog.locator('[data-slot="dialog-close"]')).toHaveCount(0);
		await page.keyboard.press('Escape');
		await expect(dialog).toBeVisible();
		await page.mouse.click(4, 4);
		await expect(dialog).toBeVisible();

		const err = dialog.getByTestId('lease-archive-error');
		await expect(err).toBeVisible();
		await expect(err).toHaveAttribute('role', 'alert');
		await expect(dialog).toBeVisible();

		// Une fois l'envoi terminé, le dialogue se ferme à nouveau (Échap).
		await page.keyboard.press('Escape');
		await expect(dialog).toHaveCount(0);

		// Réussite : le dialogue se ferme et la fiche passe en lecture seule.
		fail = false;
		await page.getByTestId('lease-archive').click();
		await page.getByTestId('lease-archive-confirm').click();
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('réactivation refusée : bandeau de la fiche, relue d’office (409) ou non (500)', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire reactiv ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers réactivation');
		const { id, version } = await leaseViaApi(ctx, {
			contactId,
			objectLabel: 'Cave',
			rentAccountId: account.id,
		});
		const arch = await ctx.put(`/api/v1/leases/${id}/archive`, { data: { version } });
		expect(arch.ok()).toBeTruthy();

		let gets = 0;
		page.on('request', (req) => {
			if (req.method() === 'GET' && new RegExp(`/api/v1/leases/${id}$`).test(req.url())) gets += 1;
		});
		let mode: '409' | '500' = '409';
		await page.route(`**/api/v1/leases/${id}/reactivate`, async (route) => {
			await route.fulfill(
				mode === '409'
					? {
							status: 409,
							contentType: 'application/json',
							body: apiError('LEASE_NOT_ARCHIVED', 'Cette fiche de bail est active.'),
						}
					: {
							status: 500,
							contentType: 'application/json',
							body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
						},
			);
		});

		await page.getByTestId('nav-link-leases').click();
		await page.getByTestId('leases-include-archived').check();
		await page.getByTestId(`lease-link-${id}`).click();
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
		const avant = gets;

		// 409 LEASE_NOT_ARCHIVED : bandeau, fiche relue d'office, aucun dialogue.
		await page.getByTestId('lease-reactivate').click();
		await expect(page.getByTestId('lease-banner')).toBeVisible();
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await expect.poll(() => gets).toBeGreaterThan(avant);

		// 500 : bandeau, fiche NON relue.
		mode = '500';
		await page.getByTestId('lease-reactivate').click();
		await expect(page.getByTestId('lease-banner')).toBeVisible();
		const apres500 = gets;
		await page.waitForTimeout(600);
		expect(gets).toBe(apres500);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('modification concurrente : le bandeau propose de recharger, rien n’est relu avant le clic', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire verrou ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers verrou');
		const { id } = await leaseViaApi(ctx, { contactId, objectLabel: 'Garage', rentAccountId: account.id });
		await page.getByTestId('nav-link-leases').click();
		await page.getByTestId(`lease-link-${id}`).click();
		await expect(page.locator('#lease-f-objectLabel')).toHaveValue('Garage');

		let gets = 0;
		page.on('request', (req) => {
			if (req.method() === 'GET' && new RegExp(`/api/v1/leases/${id}$`).test(req.url())) gets += 1;
		});
		await page.route(`**/api/v1/leases/${id}`, async (route) => {
			if (route.request().method() === 'PUT') {
				await route.fulfill({
					status: 409,
					contentType: 'application/json',
					body: apiError('OPTIMISTIC_LOCK_CONFLICT', 'Modifiée entre-temps.'),
				});
			} else {
				await route.continue();
			}
		});
		await page.locator('#lease-f-remark').fill('une remarque');
		await page.getByTestId('lease-save').click();
		await expect(page.getByTestId('lease-banner')).toBeVisible();
		const reload = page.getByTestId('lease-banner-reload');
		await expect(reload).toBeVisible();
		const avant = gets;
		await page.waitForTimeout(600);
		expect(gets).toBe(avant);
		await reload.click();
		await expect.poll(() => gets).toBeGreaterThan(avant);
		await expect(page.locator('#lease-f-remark')).toHaveValue('');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('seconde fiche : le compte de la première est repris (F7), le doublon signalé (F16), la TVA à 0 % proposée', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire doublon ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers doublon');
		await leaseViaApi(ctx, { contactId, objectLabel: 'Appartement D', rentAccountId: account.id });

		await page.getByTestId('nav-link-leases').click();
		await page.getByTestId('leases-new-button').click();
		await expect(page.locator('#lease-f-rentAccountId')).toHaveValue(new RegExp(account.number));
		await expect(page.locator('#lease-f-vatRate')).toHaveValue('0.00');
		await pickContact(page, name);
		await expect(page.getByTestId('lease-duplicate-warning')).toHaveCount(0);
		await page.locator('#lease-f-objectLabel').fill('  appartement d ');
		const warn = page.getByTestId('lease-duplicate-warning');
		await expect(warn).toBeVisible();
		await expect(warn).toHaveAttribute('role', 'status');
		// L'avertissement ne bloque pas : l'enregistrement reste possible.
		await expect(page.getByTestId('lease-save')).toBeEnabled();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('modifier une fiche dont le contact a été archivé : le locataire reste affiché et la fiche s’enregistre', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire archivé ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers contact archivé');
		const { id } = await leaseViaApi(ctx, { contactId, objectLabel: 'Villa', rentAccountId: account.id });
		const got = await (await ctx.get(`/api/v1/contacts/${contactId}`)).json();
		const arch = await ctx.put(`/api/v1/contacts/${contactId}/archive`, { data: { version: got.version } });
		expect(arch.ok(), `archivage du contact : ${arch.status()}`).toBeTruthy();

		await page.goto(`/leases/${id}`);
		// Le sélecteur écrit le nom d'affichage du contact (prénom compris) : le nom y figure.
		await expect(page.locator('#lease-f-contactId')).toHaveValue(new RegExp(name));
		await page.locator('#lease-f-remark').fill('contact archivé depuis');
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).remark)
			.toBe('contact archivé depuis');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('taux de TVA désactivé : marque dans la liste, champ vide et avis, choix obligatoire (H1)', async ({
	page,
}) => {
	await loginAdmin(page);
	const RATE = '4.44';
	const ctx = await authedApiContext(page);
	try {
		const rateResp = await ctx.post('/api/v1/vat-rates', {
			data: { category: 'e2e-80-1b', label: 'e2e-80-1b', rate: RATE, validFrom: '2024-01-01' },
		});
		expect(rateResp.ok(), `création du taux : ${rateResp.status()}`).toBe(true);
		const name = `Locataire taux ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers taux');
		const { id } = await leaseViaApi(ctx, {
			contactId,
			objectLabel: 'Local taux',
			rentAccountId: account.id,
			vatRate: RATE,
		});

		// La liste par le menu : le cache des taux se remplit, 4.44 compris.
		await page.getByTestId('nav-link-leases').click();
		await expect(page.getByTestId(`lease-row-${id}`)).toBeVisible();
		await expect(page.getByTestId(`lease-vat-disabled-${id}`)).toHaveCount(0);

		// Désactiver le taux par l'écran Taux de TVA.
		await page.getByTestId('nav-group-administration-toggle').click();
		await page.getByTestId('nav-link-settings').click();
		await page.getByTestId('settings-vat-rates-manage-link').click();
		const rateRow = page.getByTestId('vat-rate-row').filter({ hasText: `${RATE} %` });
		await rateRow.getByTestId('vat-rate-deactivate').click();
		await page.getByTestId('vat-deactivate-confirm').click();
		await expect(rateRow.getByTestId('vat-rate-deactivate')).toHaveCount(0);

		// Retour à la liste, sans rechargement : la marque.
		await page.getByTestId('nav-group-quotidien-toggle').click();
		await page.getByTestId('nav-link-leases').click();
		await expect(page.getByTestId(`lease-vat-disabled-${id}`)).toContainText('Taux désactivé');

		// La fiche s'ouvre avec le champ vide, l'avis ; l'enregistrement exige un choix.
		await page.getByTestId(`lease-link-${id}`).click();
		const select = page.locator('#lease-f-vatRate');
		await expect(select).toHaveValue('');
		await expect(page.getByTestId('lease-vat-disabled-notice')).toContainText(RATE);
		await expect(select.locator(`option[value="${RATE}"]`)).toHaveCount(0);
		await page.getByTestId('lease-save').click();
		await expect(page.getByTestId('lease-error-vatRate')).toBeVisible();

		await select.selectOption('2.60');
		await expect(page.getByTestId('lease-vat-disabled-notice')).toHaveCount(0);
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).vatRate)
			.toBe('2.60');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('accessibilité (axe) : la liste peuplée et la fiche', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire axe ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers axe');
		const { id } = await leaseViaApi(ctx, { contactId, objectLabel: 'Axe', rentAccountId: account.id });
		await page.getByTestId('nav-link-leases').click();
		await expect(page.getByTestId(`lease-row-${id}`)).toBeVisible();
		const liste = await new AxeBuilder({ page }).include('main').analyze();
		expect(liste.violations).toEqual([]);

		await page.getByTestId(`lease-link-${id}`).click();
		await expect(page.locator('#lease-f-objectLabel')).toHaveValue('Axe');
		// `#lease-f-rentAccountId` (AccountAutocomplete, `aria-expanded` sur un `<input>`) est exclu :
		// violation `aria-allowed-attr` antérieure, étrangère à cette story (tracée : #1935).
		const fiche = await new AxeBuilder({ page })
			.include('main')
			.exclude('#lease-f-rentAccountId')
			.analyze();
		expect(fiche.violations).toEqual([]);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('Consultation : liste et fiche en lecture seule, /leases/new renvoie à la liste', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	let id: number;
	try {
		const name = `Locataire lecture ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers lecture');
		id = (await leaseViaApi(ctx, { contactId, objectLabel: 'Lecture', rentAccountId: account.id })).id;
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);

	const lecteur = await createUser(page, 'Consultation');
	await page.goto('/login');
	await page.fill('#username', lecteur);
	await page.fill('#password', USER_PASSWORD);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');

	await page.getByTestId('nav-link-leases').click();
	await expect(page.getByTestId(`lease-row-${id}`)).toBeVisible();
	await expect(page.getByTestId('leases-new-button')).toHaveCount(0);
	await page.getByTestId(`lease-link-${id}`).click();
	await expect(page.locator('#lease-f-objectLabel')).toBeDisabled();
	await expect(page.getByTestId('lease-save')).toHaveCount(0);
	await expect(page.getByTestId('lease-archive')).toHaveCount(0);
	await expect(page.getByTestId('lease-reactivate')).toHaveCount(0);

	await page.goto('/leases/new');
	await expect(page).toHaveURL(/\/leases$/);
});

test('pagination de la liste : vingt par page, Précédent et Suivant, éteints aux extrémités (Q-5)', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire pages ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers pages');
		// Au moins 21 fiches actives : deux pages.
		let total = (await (await ctx.get('/api/v1/leases?limit=1')).json()).total as number;
		for (let i = 0; total + i < 21; i += 1) {
			await leaseViaApi(ctx, { contactId, objectLabel: `Objet page ${i}`, rentAccountId: account.id });
		}
		total = (await (await ctx.get('/api/v1/leases?limit=1')).json()).total as number;
		expect(total).toBeGreaterThan(20);
		const lastCount = total - Math.floor((total - 1) / 20) * 20;

		await page.getByTestId('nav-link-leases').click();
		const rows = page.locator('[data-testid^="lease-row-"]');
		await expect(rows).toHaveCount(20);
		// Première page : Précédent éteint, Suivant actif.
		await expect(page.getByTestId('leases-pagination-prev')).toBeDisabled();
		await expect(page.getByTestId('leases-pagination-next')).toBeEnabled();

		// Jusqu'à la dernière page.
		while (await page.getByTestId('leases-pagination-next').isEnabled()) {
			await page.getByTestId('leases-pagination-next').click();
			await expect(page.getByTestId('leases-pagination-prev')).toBeEnabled();
		}
		await expect(rows).toHaveCount(lastCount);
		await expect(page.getByTestId('leases-pagination-next')).toBeDisabled();

		// Retour à la première page.
		while (await page.getByTestId('leases-pagination-prev').isEnabled()) {
			await page.getByTestId('leases-pagination-prev').click();
		}
		await expect(rows).toHaveCount(20);
		await expect(page.getByTestId('leases-pagination-prev')).toBeDisabled();
	} finally {
		await disposeContextSafe(ctx);
	}
});

const ERROR_TOAST = '[data-sonner-toast][data-type="error"]';

test('taux de TVA illisibles : un avis, un refus qui le dit ; préavis non entier refusé près du champ (M-2, M-3)', async ({
	page,
}) => {
	await loginAdmin(page);
	await page.route('**/api/v1/vat-rates**', (route) =>
		route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
		}),
	);
	await page.goto('/leases/new');
	await expect(page.locator(ERROR_TOAST)).toHaveCount(1);
	await expect(page.locator('#lease-f-vatRate')).toBeDisabled();

	await page.locator('#lease-f-noticeMonths').fill('3 mois');
	await page.getByTestId('lease-save').click();
	await expect(page.getByTestId('lease-error-noticeMonths')).toBeVisible();
	await expect(page.getByTestId('lease-error-vatRate')).toBeVisible();
	await expect(page.getByTestId('lease-error-vatRate')).not.toContainText('Choisissez');
	// Une saisie corrigée efface son refus.
	await page.locator('#lease-f-noticeMonths').fill('3');
	await expect(page.getByTestId('lease-error-noticeMonths')).toHaveCount(0);
});

test('lecture de la liste ou des taux en échec : un avis, jamais « Aucun bail » (L-6) ; /leases/abc : fiche introuvable (L-9)', async ({
	page,
}) => {
	await loginAdmin(page);
	await page.route('**/api/v1/vat-rates**', (route) =>
		route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
		}),
	);
	await page.route('**/api/v1/leases?**', (route) =>
		route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
		}),
	);
	await page.goto('/leases');
	await expect(page.getByTestId('leases-load-error')).toBeVisible();
	await expect(page.getByTestId('leases-empty')).toHaveCount(0);
	// Un seul avis quand la liste et les taux échouent ensemble (L-2).
	await expect(page.locator(ERROR_TOAST)).toHaveCount(1);

	await page.goto('/leases/abc');
	await expect(page.getByTestId('lease-notfound')).toBeVisible();
});
