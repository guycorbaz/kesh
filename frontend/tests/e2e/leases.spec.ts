import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createContactWithAddressViaApi, createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { aucunToast } from './helpers/toasts';
import { afficherLoyersEtBaux, ouvrirLesBaux } from './helpers/menu';

/**
 * Tests E2E — Story 80-1b : l'écran de la fiche de bail (`/leases`, `/leases/new`, `/leases/{id}`).
 *
 * Sélecteurs : des `data-testid` et des `id` (`lease-f-<champ>`), jamais un libellé traduit
 * (`e2e-selecteurs-traduits.test.ts`). Le premier test s'exécute sur une liste VIDE : il reste en
 * tête du fichier (un seul worker, ordre du fichier).
 *
 * Story 80-1c — le code TVA du bail. `seedTestState('with-company')` ne pose ni le jeu suisse ni
 * inscription : jusqu'au dernier test, la société est **sans inscription** et le champ *Code TVA*
 * est masqué. Le dernier test du fichier installe le jeu suisse, inscrit la société et règle ses
 * années par l'API (patron de `journal-entry-line-attributes.spec.ts`), puis retire l'inscription.
 * Il reste en fin de fichier : les tests qui le précèdent comptent sur la société sans inscription.
 *
 * Story 80-1d — les écrans à la charte : les champs dans `FormField` (l'erreur d'un champ a l'`id`
 * `lease-f-<champ>-error`), les dates par `DateInput` (forme suisse, lue à la sortie du champ ou à
 * Entrée), 50 baux par page et la vue dans l'adresse, l'archivage direct, les avis par `Notice`,
 * la garde de sortie d'une fiche modifiée.
 *
 * Story 80-4c-bis — un bail porte un objet d'un immeuble, choisi dans deux listes. Tout test qui remplit
 * `/leases/new` crée son objet lui-même : sans objet disponible, l'écran n'a pas de formulaire.
 *
 * Story 80-3 — le premier test part du bouton de la liste vide, crée le bail par Ctrl+S et revient à la
 * liste par le lien de retour de la fiche ; les montants prennent la forme « 1’500.00 » à la sortie du champ.
 */

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	await afficherLoyersEtBaux(browser);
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

/** Un immeuble neuf et son objet ; `building` se nomme de façon unique. */
async function unitViaApi(
	ctx: APIRequestContext,
	label: string,
): Promise<{ id: number; label: string; buildingId: number; building: string }> {
	rang += 1;
	const building = `Immeuble ${uniq()}-${rang}`;
	const b = await ctx.post('/api/v1/buildings', { data: { name: building, address: null } });
	expect(b.ok(), `immeuble : ${b.status()} ${await b.text()}`).toBeTruthy();
	const buildingId = ((await b.json()) as { id: number }).id;
	const u = await ctx.post(`/api/v1/buildings/${buildingId}/units`, { data: { label, usage: 'dwelling' } });
	expect(u.ok(), `objet : ${u.status()} ${await u.text()}`).toBeTruthy();
	return { id: ((await u.json()) as { id: number }).id, label, buildingId, building };
}
let rang = 0;

/** Une fiche de bail ; sans `unitId`, sur un immeuble et un objet neufs, nommé `unitLabel`. */
async function leaseViaApi(
	ctx: APIRequestContext,
	{ unitLabel = 'Objet', ...data }: { contactId: number; unitLabel?: string; rentAccountId: number } & Record<string, unknown>,
): Promise<{ id: number; version: number; unit: { id: number }; building: { id: number } }> {
	const res = await ctx.post('/api/v1/leases', {
		data: {
			startDate: '2026-01-01',
			amounts: [{ validFrom: '2026-01-01', rentAmount: '1000.00' }],
			unitId: data.unitId ?? (await unitViaApi(ctx, unitLabel)).id,
			...data,
		},
	});
	expect(res.ok(), `fiche de bail : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as { id: number; version: number; unit: { id: number }; building: { id: number } };
}

/** Choisit l'immeuble, puis l'objet, dans les deux listes du formulaire. */
async function pickUnit(page: Page, unit: { building: string; label: string }): Promise<void> {
	await page.locator('#lease-f-building').selectOption({ label: unit.building });
	await page.locator('#lease-f-unitId').selectOption({ label: unit.label });
}

async function pickContact(page: Page, name: string): Promise<void> {
	await page.locator('#lease-f-contactId').fill(name);
	await page.getByRole('listbox').getByRole('option').filter({ hasText: name }).first().click();
}

/** Choisit le contact de la ligne `i` des personnes du bail (116-3). */
async function pickParty(page: Page, i: number, name: string): Promise<void> {
	await page.locator(`#lease-f-party-${i}-contact`).fill(name);
	await page.getByRole('listbox').getByRole('option').filter({ hasText: name }).first().click();
}

async function pickAccount(page: Page, number: string): Promise<void> {
	await page.locator('#lease-f-rentAccountId').fill(number);
	await page.getByRole('listbox').getByRole('option').filter({ hasText: number }).first().click();
}

/** La réponse d'erreur d'un serveur, au format de l'API. */
const apiError = (code: string, message: string, details: Record<string, unknown> = {}) =>
	JSON.stringify({ error: { code, message, details } });

test('liste vide, puis créer une fiche par son bouton et Ctrl+S (deux lignes, échéance, garantie), la relire, la modifier, l’archiver et la réactiver', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire ${uniq()}`;
		await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Produits des loyers e2e');
		const unit = await unitViaApi(ctx, 'Appartement 3 pièces');

		// 1. Par le menu : la liste est vide et l'explique.
		await ouvrirLesBaux(page);
		await expect(page).toHaveURL(/\/leases$/);
		await expect(page.getByTestId('leases-empty')).toBeVisible();

		// 2. Nouvelle fiche, par le bouton de la liste vide (80-3) ; société sans inscription : le champ du
		// code TVA est masqué (80-1c).
		await page.getByTestId('leases-empty').getByTestId('leases-empty-new').click();
		await expect(page).toHaveURL(/\/leases\/new$/);
		await expect(page.locator('#lease-f-rent-0-rentAmount')).toBeVisible();
		await expect(page.locator('#lease-f-vat-code')).toHaveCount(0);
		await pickContact(page, name);
		await pickUnit(page, unit);
		// Dates à la forme suisse (80-1d, `DateInput`) : relues et réécrites à la sortie du champ.
		await page.locator('#lease-f-startDate').fill('1.1.2026');
		await page.locator('#lease-f-rent-0-rentAmount').fill('1500');
		await expect(page.locator('#lease-f-startDate')).toHaveValue('01.01.2026');
		await expect(page.locator('#lease-f-rent-0-validFrom')).toHaveValue('01.01.2026');
		await page.getByTestId('lease-rent-add').click();
		await expect(page.locator('#lease-f-rent-0-rentAmount')).toHaveValue('1’500.00');
		await page.locator('#lease-f-rent-1-validFrom').fill('01.07.2026');
		await page.locator('#lease-f-rent-1-rentAmount').fill('1550.00');
		await page.locator('#lease-f-rent-1-chargesRegime').selectOption('statement');
		await expect(page.locator('#lease-f-rent-1-validFrom')).toHaveValue('01.07.2026');
		await page.locator('#lease-f-dueTerms').fill('payable d’avance le 1er du mois');
		await pickAccount(page, account.number);
		await page.locator('#lease-f-depositHeld').check();
		await page.locator('#lease-f-depositAmount').fill('4500.00');
		await page.locator('#lease-f-depositBank').fill('Banque cantonale');
		// Ctrl+S depuis un champ, touche maintenue comprise (80-3) : un seul bail.
		let posts = 0;
		page.on('request', (req) => {
			if (req.method() === 'POST' && /\/api\/v1\/leases$/.test(req.url())) posts += 1;
		});
		await page.keyboard.down('Control');
		await page.keyboard.down('s');
		await page.keyboard.down('s'); // `repeat` : la touche n'a pas été relâchée
		await page.keyboard.up('s');
		await page.keyboard.up('Control');

		// 3. La fiche s'ouvre ; relue par l'API.
		await expect(page).toHaveURL(/\/leases\/\d+$/);
		// Le toast nomme le bail (80-3) : des noms saisis, non un libellé traduit.
		await expect(page.locator('[data-sonner-toast]').filter({ hasText: name })).toContainText('Appartement 3 pièces');
		expect(posts).toBe(1);
		await expect(page.locator('#lease-f-depositAmount')).toHaveValue('4’500.00');
		await expect(page.getByTestId('lease-state')).toHaveAttribute('data-state', /^(current|upcoming)$/);
		const id = Number(page.url().split('/').pop());
		const got = await (await ctx.get(`/api/v1/leases/${id}`)).json();
		expect(got.unit.id).toBe(unit.id);
		expect(got.amounts.map((r: { chargesRegime: string }) => r.chargesRegime)).toEqual(['included', 'statement']);
		expect(got.amounts.map((r: { rentAmount: string }) => r.rentAmount)).toEqual(['1500.00', '1550.00']);
		expect(got.amounts.map((r: { validFrom: string }) => r.validFrom)).toEqual(['2026-01-01', '2026-07-01']);
		await expect(page.locator('#lease-f-rent-1-validFrom')).toHaveValue('01.07.2026');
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
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).amounts.length)
			.toBe(3);

		// 5. Archiver, sans fenêtre (80-1d, Q1) : la fiche passe en lecture seule.
		await page.getByTestId('lease-archive').click();
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await expect(page.getByTestId('lease-save')).toHaveCount(0);
		await expect(page.locator('#lease-f-remark')).toBeDisabled();
		await expect(page.getByTestId('lease-state')).toHaveAttribute('data-state', 'archived');

		// 6. Liste, par le lien de retour de la fiche (80-3) : l'archivé n'y est qu'avec la case ; réactiver
		// sans confirmation. La liste vide offre le bouton, même si tous les baux sont archivés.
		await page.getByTestId('lease-back').click();
		await expect(page).toHaveURL(/\/leases$/);
		await expect(page.getByTestId('leases-empty-new')).toBeVisible();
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
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Studio', rentAccountId: account.id });

		await ouvrirLesBaux(page);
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
		const unit = await unitViaApi(ctx, 'Bureau');
		await ouvrirLesBaux(page);
		await page.getByTestId('leases-new-button').click();
		await pickContact(page, name);
		await pickUnit(page, unit);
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
		// `FormField` (80-1d) : l'erreur sous le champ porte l'`id` `<champ>-error`, reliée au champ.
		const erreur = page.locator('#lease-f-endDate-error');
		await expect(erreur).toBeVisible();
		await expect(page.locator('#lease-f-endDate')).toHaveAttribute('aria-invalid', 'true');
		await expect(page.locator('#lease-f-endDate')).toHaveAttribute('aria-describedby', /lease-f-endDate-error/);
		await expect(page.getByTestId('lease-save')).toBeEnabled();
		// L'erreur s'efface dès que la valeur du champ change.
		// `DateInput` lit la date à la sortie du champ ou à Entrée (80-1d).
		await page.locator('#lease-f-endDate').fill('31.12.2026');
		await page.locator('#lease-f-endDate').press('Enter');
		await expect(page.locator('#lease-f-endDate')).toHaveValue('31.12.2026');
		await expect(erreur).toHaveCount(0);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('archivage direct (80-1d) : verrouillé pendant l’envoi ; un refus s’affiche dans l’avis de la fiche ; désactivé tant que la fiche est modifiée', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire archivage ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers archivage');
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Local', rentAccountId: account.id });
		await ouvrirLesBaux(page);
		await page.getByTestId(`lease-link-${id}`).click();

		// Fiche modifiée : *Archiver* est désactivé ; remise à sa valeur, il revient.
		const remarque = page.locator('#lease-f-remark');
		await remarque.fill('Local à repeindre');
		await expect(page.getByTestId('lease-archive')).toBeDisabled();
		await expect(page.getByTestId('lease-archive-dirty-wrapper')).toBeVisible();
		await remarque.fill('');
		await expect(page.getByTestId('lease-archive')).toBeEnabled();

		// Erreur (500 simulé) : aucune fenêtre ; le bouton se verrouille, puis l'avis de la fiche.
		let fail = true;
		await page.route(`**/api/v1/leases/${id}/archive`, async (route) => {
			await new Promise((r) => setTimeout(r, 800));
			if (fail) {
				await route.fulfill({
					status: 500,
					contentType: 'application/json',
					body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
				});
			} else {
				await route.continue();
			}
		});
		await page.getByTestId('lease-archive').click();
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await expect(page.getByTestId('lease-archive')).toBeDisabled();
		const banner = page.getByTestId('lease-banner');
		await expect(banner).toBeVisible();
		await expect(banner).toHaveAttribute('role', 'alert');
		await expect(page.getByTestId('lease-archive')).toBeEnabled();
		await expect(page.getByTestId('lease-reactivate')).toHaveCount(0);

		// Réussite : la fiche passe en lecture seule.
		fail = false;
		await page.getByTestId('lease-archive').click();
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
		await expect(remarque).toBeDisabled();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('garde de sortie (80-1d) : une fiche modifiée retient Annuler ; Rester garde la saisie, Quitter sans enregistrer revient à la liste', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire garde ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers garde');
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Atelier', rentAccountId: account.id });
		await ouvrirLesBaux(page);
		await page.getByTestId(`lease-link-${id}`).click();

		// Ouverte sans rien changer : *Annuler* part sans confirmation.
		await page.getByTestId('lease-cancel').click();
		await expect(page).toHaveURL(/\/leases$/);
		await expect(page.getByTestId('unsaved-changes-dialog')).toHaveCount(0);

		await page.getByTestId(`lease-link-${id}`).click();
		const remarque = page.locator('#lease-f-remark');
		await remarque.fill('Atelier agrandi');
		const confirmation = page.getByTestId('unsaved-changes-dialog');
		await page.getByTestId('lease-cancel').click();
		await expect(confirmation).toBeVisible();
		await expect(page).toHaveURL(new RegExp(`/leases/${id}$`));
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(confirmation).toHaveCount(0);
		await expect(remarque).toHaveValue('Atelier agrandi');

		await page.getByTestId('lease-cancel').click();
		await page.getByTestId('unsaved-changes-leave').click();
		await expect(page).toHaveURL(/\/leases$/);
		const got = await (await ctx.get(`/api/v1/leases/${id}`)).json();
		expect(got.remark).toBeNull();

		// Enregistrée : plus rien ne retient.
		await page.getByTestId(`lease-link-${id}`).click();
		await remarque.fill('Atelier rénové');
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).remark)
			.toBe('Atelier rénové');
		await page.getByTestId('lease-cancel').click();
		await expect(page).toHaveURL(/\/leases$/);
		await expect(confirmation).toHaveCount(0);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('montants, retour et Ctrl+S sur une fiche (80-3) : traverser un montant ne modifie rien ; modifiée, le retour la retient ; Ctrl+S sous la fenêtre n’envoie rien, puis enregistre', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const contactId = await createContactWithAddressViaApi(page, `Locataire raccourci ${uniq()}`);
		const account = await revenueAccount(ctx, 'Loyers raccourci');
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Studio', rentAccountId: account.id });
		let puts = 0;
		page.on('request', (req) => {
			if (req.method() === 'PUT' && new RegExp(`/api/v1/leases/${id}$`).test(req.url())) puts += 1;
		});
		await page.goto(`/leases/${id}`);
		const loyer = page.locator('#lease-f-rent-0-rentAmount');
		await expect(loyer).toHaveValue('1’000.00');
		await loyer.focus();
		await page.keyboard.press('Tab');
		await expect(page.getByTestId('lease-archive')).toBeEnabled();

		// « 1.250 » reste tel quel ; « 1250.5 » se réécrit.
		await loyer.fill('1.250');
		await loyer.blur();
		await expect(loyer).toHaveValue('1.250');
		await loyer.fill('1250.5');
		await loyer.blur();
		await expect(loyer).toHaveValue('1’250.50');

		// Le retour est retenu ; sous la fenêtre, Ctrl+S n'envoie rien.
		await page.getByTestId('lease-back').click();
		await expect(page.getByTestId('unsaved-changes-dialog')).toBeVisible();
		await page.keyboard.press('Control+s');
		await page.waitForTimeout(500);
		expect(puts).toBe(0);
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(page.getByTestId('unsaved-changes-dialog')).toHaveCount(0);
		await expect(page).toHaveURL(new RegExp(`/leases/${id}$`));

		await loyer.focus();
		await page.keyboard.press('Control+s');
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).amounts[0].rentAmount)
			.toBe('1250.50');
		expect(puts).toBe(1);
		await expect(page.getByTestId('lease-archive')).toBeEnabled();
		await page.getByTestId('lease-back').click();
		await expect(page).toHaveURL(/\/leases$/);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('date illisible (80-1d) : refusée sous le champ, rien n’est envoyé ; corrigée, le refus s’efface', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	const name = `Locataire date ${uniq()}`;
	let unit: Awaited<ReturnType<typeof unitViaApi>>;
	let account: Awaited<ReturnType<typeof revenueAccount>>;
	try {
		await createContactWithAddressViaApi(page, name);
		account = await revenueAccount(ctx, 'Loyers date');
		unit = await unitViaApi(ctx, 'Cave');
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto('/leases/new');
	// Tout le reste est bon : seule la date retient l'envoi.
	await pickContact(page, name);
	await pickUnit(page, unit);
	await pickAccount(page, account.number);
	await page.locator('#lease-f-rent-0-rentAmount').fill('100.00');
	let posts = 0;
	page.on('request', (req) => {
		if (req.method() === 'POST' && /\/api\/v1\/leases$/.test(req.url())) posts += 1;
	});
	await page.locator('#lease-f-startDate').fill('31.04.2026');
	// Clic direct sur le bouton : la date tapée est lue à l'envoi.
	await page.getByTestId('lease-save').click();
	const erreur = page.locator('#lease-f-startDate-error');
	await expect(erreur).toBeVisible();
	await expect(page.locator('#lease-f-startDate')).toHaveAttribute('aria-invalid', 'true');
	await expect(page.locator('#lease-f-startDate')).toHaveValue('31.04.2026');
	expect(posts).toBe(0);
	await page.locator('#lease-f-startDate').fill('30.04.2026');
	await page.locator('#lease-f-startDate').blur();
	await expect(page.locator('#lease-f-startDate')).toHaveValue('30.04.2026');
	await expect(erreur).toHaveCount(0);
	// La même fiche, date corrigée, part : le compteur ci-dessus comptait bien.
	await page.getByTestId('lease-save').click();
	await expect(page).toHaveURL(/\/leases\/\d+$/);
	expect(posts).toBe(1);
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
			unitLabel: 'Cave',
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

		await ouvrirLesBaux(page);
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
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Garage', rentAccountId: account.id });
		await ouvrirLesBaux(page);
		await page.getByTestId(`lease-link-${id}`).click();
		await expect(page.getByTestId('lease-unit')).toContainText('Garage');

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

test('seconde fiche : le compte de la première est repris (F7) ; le même objet aux mêmes dates est refusé, avec un lien vers l’autre bail', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire suivant ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers suivants');
		const unit = await unitViaApi(ctx, 'Appartement D');
		const premier = await leaseViaApi(ctx, { contactId, unitId: unit.id, rentAccountId: account.id });

		await page.goto(`/leases/new?unitId=${unit.id}`);
		await expect(page.locator('#lease-f-rentAccountId')).toHaveValue(new RegExp(account.number));
		await expect(page.locator('#lease-f-unitId option:checked')).toHaveText('Appartement D');
		await pickContact(page, name);
		await page.locator('#lease-f-startDate').fill('01.06.2026');
		await page.locator('#lease-f-rent-0-rentAmount').fill('900.00');
		await page.getByTestId('lease-save').click();
		await expect(page.locator('#lease-f-unitId-error')).toContainText(name);
		await expect(page.locator('#lease-f-unitId')).toBeFocused();
		const [onglet] = await Promise.all([
			page.context().waitForEvent('page'),
			page.getByTestId('lease-overlap-link').click(),
		]);
		await expect(onglet).toHaveURL(new RegExp(`/leases/${premier.id}$`));
		await onglet.close();
		// La saisie est restée.
		await expect(page.locator('#lease-f-rent-0-rentAmount')).toHaveValue('900.00');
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
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Villa', rentAccountId: account.id });
		const got = await (await ctx.get(`/api/v1/contacts/${contactId}`)).json();
		const arch = await ctx.put(`/api/v1/contacts/${contactId}/archive`, { data: { version: got.version } });
		expect(arch.ok(), `archivage du contact : ${arch.status()}`).toBeTruthy();

		await page.goto(`/leases/${id}`);
		await expect(page.getByTestId('lease-tenant')).toContainText(name);
		await page.locator('#lease-f-remark').fill('contact archivé depuis');
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${id}`)).json()).remark)
			.toBe('contact archivé depuis');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('personnes du bail (116-3) : ajouter, relire, essuyer un refus sur sa ligne, retirer, archiver', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const u = uniq();
		const destinataire = `Destinataire ${u}`;
		const conjoint = `Conjoint ${u}`;
		const garant = `Garant ${u}`;
		const contactId = await createContactWithAddressViaApi(page, destinataire);
		const conjointId = await createContactWithAddressViaApi(page, conjoint);
		const garantId = await createContactWithAddressViaApi(page, garant);
		const account = await revenueAccount(ctx, 'Loyers personnes');
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Personnes', rentAccountId: account.id });
		const lire = async () => (await ctx.get(`/api/v1/leases/${id}`)).json();

		// 1. Deux personnes et les deux aide-mémoire ; relus par l'API et à l'écran.
		await page.goto(`/leases/${id}`);
		await expect(page.getByTestId('lease-party-recipient')).toContainText(destinataire);
		await page.getByTestId('lease-party-add').click();
		await pickParty(page, 0, conjoint);
		await page.locator('#lease-f-party-0-role').selectOption('spouse');
		await page.getByTestId('lease-party-add').click();
		await pickParty(page, 1, garant);
		await page.locator('#lease-f-party-1-role').selectOption('guarantor');
		await page.locator('#lease-f-familyHome').check();
		await page.locator('#lease-f-jointLiability').selectOption({ index: 1 });
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await lire()).parties.map((p: { contactId: number; role: string }) => [p.contactId, p.role]))
			.toEqual([
				[conjointId, 'spouse'],
				[garantId, 'guarantor'],
			]);
		expect(await lire()).toMatchObject({ familyHome: true, jointLiability: true });
		await page.reload();
		await expect(page.locator('#lease-f-party-1-contact')).toHaveValue(new RegExp(garant));

		// 2. Le destinataire parmi les personnes : refusé par le serveur, sur sa ligne ; rien n'est écrit.
		await page.getByTestId('lease-party-add').click();
		await pickParty(page, 2, destinataire);
		await page.getByTestId('lease-save').click();
		await expect(page.locator('#lease-f-party-2-contact-error')).toBeVisible();
		await expect(page.locator('#lease-f-party-2-contact')).toBeFocused();
		// La liste des contacts reste fermée : ouverte, elle couvrirait le message.
		await expect(page.getByRole('listbox')).toHaveCount(0);
		await expect(page.locator('#lease-f-party-0-contact-error')).toHaveCount(0);
		expect((await lire()).parties).toHaveLength(2);

		// 3. La ligne fautive et la première retirées : il reste le garant.
		await page.getByTestId('lease-party-remove-2').click();
		await page.getByTestId('lease-party-remove-0').click();
		await expect(page.locator('#lease-f-party-0-contact')).toHaveValue(new RegExp(garant));
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await lire()).parties.map((p: { contactId: number }) => p.contactId))
			.toEqual([garantId]);

		// 4. Le garant archivé au carnet d'adresses reste sur la fiche, avec sa pastille.
		const got = await (await ctx.get(`/api/v1/contacts/${garantId}`)).json();
		const arch = await ctx.put(`/api/v1/contacts/${garantId}/archive`, { data: { version: got.version } });
		expect(arch.ok(), `archivage du contact : ${arch.status()}`).toBeTruthy();
		await page.reload();
		await expect(page.getByTestId('lease-party-archived-0')).toBeVisible();
		const axe = await new AxeBuilder({ page }).include('[data-testid="lease-parties"]').analyze();
		expect(axe.violations).toEqual([]);
		await page.locator('#lease-f-remark').fill('garant archivé');
		await page.getByTestId('lease-save').click();
		await expect.poll(async () => (await lire()).remark).toBe('garant archivé');
		expect((await lire()).parties).toHaveLength(1);

		// 5. Fiche archivée : les personnes se lisent, sans geste.
		await page.getByTestId('lease-archive').click();
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
		await expect(page.locator('#lease-f-party-0-contact')).toBeDisabled();
		await expect(page.getByTestId('lease-party-add')).toHaveCount(0);
		await expect(page.getByTestId('lease-party-remove-0')).toHaveCount(0);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('accessibilité (axe) : la liste peuplée, la fiche et la création', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire axe ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers axe');
		const { id } = await leaseViaApi(ctx, { contactId, unitLabel: 'Axe', rentAccountId: account.id });
		await ouvrirLesBaux(page);
		await expect(page.getByTestId(`lease-row-${id}`)).toBeVisible();
		const liste = await new AxeBuilder({ page }).include('main').analyze();
		expect(liste.violations).toEqual([]);

		await page.getByTestId(`lease-link-${id}`).click();
		await expect(page.getByTestId('lease-unit')).toContainText('Axe');
		// `#lease-f-rentAccountId` (AccountAutocomplete, `aria-expanded` sur un `<input>`) est exclu :
		// violation `aria-allowed-attr` antérieure, étrangère à cette story (tracée : #1935).
		const fiche = await new AxeBuilder({ page })
			.include('main')
			.exclude('#lease-f-rentAccountId')
			.analyze();
		expect(fiche.violations).toEqual([]);

		// La création, périodicité trimestrielle et les deux régimes affichés (revue P1, L4).
		await page.goto('/leases/new');
		await expect(page.locator('#lease-f-building')).toBeVisible();
		await page.locator('#lease-f-billingMonths').selectOption({ index: 1 });
		await page.getByTestId('lease-rent-add').click();
		await page.locator('#lease-f-rent-1-chargesRegime').selectOption('statement');
		await expect(page.locator('#lease-f-billingAnchorMonth')).toBeVisible();
		const creation = await new AxeBuilder({ page }).include('main').exclude('#lease-f-rentAccountId').analyze();
		expect(creation.violations).toEqual([]);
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
		const autre = await createContactWithAddressViaApi(page, `Cotitulaire lecture ${uniq()}`);
		id = (
			await leaseViaApi(ctx, {
				contactId,
				unitLabel: 'Lecture',
				rentAccountId: account.id,
				parties: [{ contactId: autre, role: 'tenant' }],
			})
		).id;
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

	await ouvrirLesBaux(page);
	await expect(page.getByTestId(`lease-row-${id}`)).toBeVisible();
	await expect(page.getByTestId('leases-new-button')).toHaveCount(0);
	await page.getByTestId(`lease-link-${id}`).click();
	await expect(page.locator('#lease-f-remark')).toBeDisabled();
	// Les personnes du bail se lisent, sans geste (116-3).
	await expect(page.locator('#lease-f-party-0-contact')).toHaveValue(/Cotitulaire lecture/);
	await expect(page.locator('#lease-f-party-0-contact')).toBeDisabled();
	await expect(page.getByTestId('lease-party-add')).toHaveCount(0);
	await expect(page.getByTestId('lease-party-remove-0')).toHaveCount(0);
	await expect(page.getByTestId('lease-save')).toHaveCount(0);
	await expect(page.getByTestId('lease-archive')).toHaveCount(0);
	await expect(page.getByTestId('lease-reactivate')).toHaveCount(0);
	await page.getByTestId('lease-back').click();
	await expect(page).toHaveURL(/\/leases$/);

	await page.goto('/leases/new');
	await expect(page).toHaveURL(/\/leases$/);
});

test('pagination de la liste (80-1d) : cinquante par page, la page dans l’adresse, gardée au Retour depuis une fiche ; Précédent et Suivant éteints aux extrémités', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire pages ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers pages');
		// Au moins 51 fiches actives : deux pages.
		let total = (await (await ctx.get('/api/v1/leases?limit=1')).json()).total as number;
		for (let i = 0; total + i < 51; i += 1) {
			await leaseViaApi(ctx, { contactId, unitLabel: `Objet page ${i}`, rentAccountId: account.id });
		}
		total = (await (await ctx.get('/api/v1/leases?limit=1')).json()).total as number;
		expect(total).toBeGreaterThan(50);
		const lastOffset = Math.floor((total - 1) / 50) * 50;
		const lastCount = total - lastOffset;

		await ouvrirLesBaux(page);
		const rows = page.locator('[data-testid^="lease-row-"]');
		await expect(rows).toHaveCount(50);
		await expect(page).toHaveURL(/\/leases$/);
		// Première page : Précédent éteint, Suivant actif.
		await expect(page.getByTestId('leases-pagination-prev')).toBeDisabled();
		await expect(page.getByTestId('leases-pagination-next')).toBeEnabled();

		// Page suivante : l'adresse porte la page.
		await page.getByTestId('leases-pagination-next').click();
		await expect(page).toHaveURL(/\/leases\?offset=50$/);
		await expect(page.getByTestId('leases-pagination-prev')).toBeEnabled();

		// Une fiche, puis Retour : la même page.
		const firstOnPage2 = await rows.first().getAttribute('data-testid');
		await rows.first().locator('a').first().click();
		await expect(page).toHaveURL(/\/leases\/\d+$/);
		await page.goBack();
		await expect(page).toHaveURL(/\/leases\?offset=50$/);
		await expect(rows.first()).toHaveAttribute('data-testid', firstOnPage2 as string);

		// Jusqu'à la dernière page.
		while (await page.getByTestId('leases-pagination-next').isEnabled()) {
			await page.getByTestId('leases-pagination-next').click();
			await expect(page.getByTestId('leases-pagination-prev')).toBeEnabled();
		}
		await expect(page).toHaveURL(new RegExp(`offset=${lastOffset}$`));
		await expect(rows).toHaveCount(lastCount);
		await expect(page.getByTestId('leases-pagination-next')).toBeDisabled();

		// Retour à la première page : l'adresse perd la page.
		while (await page.getByTestId('leases-pagination-prev').isEnabled()) {
			await page.getByTestId('leases-pagination-prev').click();
		}
		await expect(rows).toHaveCount(50);
		await expect(page).toHaveURL(/\/leases$/);
		await expect(page.getByTestId('leases-pagination-prev')).toBeDisabled();

		// La case des archivés vit aussi dans l'adresse, et ramène à la première page.
		await page.getByTestId('leases-include-archived').check();
		await expect(page).toHaveURL(/\/leases\?includeArchived=true$/);
	} finally {
		await disposeContextSafe(ctx);
	}
});

const ERROR_TOAST = '[data-sonner-toast][data-type="error"]';

test('codes TVA illisibles : un avis, le champ masqué ; préavis non entier refusé près du champ (M-2)', async ({
	page,
}) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		await unitViaApi(ctx, 'Studio');
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.route('**/api/v1/vat-codes**', (route) =>
		route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
		}),
	);
	await page.goto('/leases/new');
	await expect(page.locator(ERROR_TOAST)).toHaveCount(1);
	await expect(page.locator('#lease-f-vat-code')).toHaveCount(0);

	await page.locator('#lease-f-noticeMonths').fill('3 mois');
	await page.getByTestId('lease-save').click();
	await expect(page.locator('#lease-f-noticeMonths-error')).toBeVisible();
	// Le code TVA est facultatif : son échec de lecture ne fait refuser aucun champ.
	await expect(page.getByTestId('lease-error-vat-code')).toHaveCount(0);
	// Une saisie corrigée efface son refus.
	await page.locator('#lease-f-noticeMonths').fill('3');
	await expect(page.locator('#lease-f-noticeMonths-error')).toHaveCount(0);
});

test('lecture de la liste en échec : un avis avec Réessayer, jamais « Aucun bail » (L-6) ; /leases/abc : fiche introuvable (L-9)', async ({
	page,
}) => {
	await loginAdmin(page);
	let fail = true;
	let reads = 0;
	await page.route('**/api/v1/leases?**', (route) => {
		reads += 1;
		if (!fail) return route.continue();
		return route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: apiError('INTERNAL_ERROR', 'Erreur interne simulée.'),
		});
	});
	await page.goto('/leases');
	const avis = page.getByTestId('leases-load-error');
	await expect(avis).toBeVisible();
	await expect(avis).toHaveAttribute('role', 'alert');
	await expect(page.getByTestId('leases-empty')).toHaveCount(0);
	// Un seul message : l'avis de la liste, sans toast d'erreur (80-1d, patron de la liste des factures) ;
	// lu une fois, après l'avis (docs/testing.md, « Prouver qu'un message n'a pas paru »).
	await aucunToast(page, { type: 'error' });
	// *Réessayer* relit la liste (80-1d) ; réussie, l'avis disparaît.
	const avant = reads;
	fail = false;
	await page.getByTestId('leases-list-retry').click();
	await expect(avis).toHaveCount(0);
	expect(reads).toBeGreaterThan(avant);
	await expect(page.getByTestId('leases-results')).toBeVisible();

	await page.goto('/leases/abc');
	await expect(page.getByTestId('lease-notfound')).toBeVisible();
});

test('bail trimestriel et ordre permanent (80-4c-bis) : enregistrés, relus, pastille dans la liste', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const name = `Locataire trimestre ${uniq()}`;
		await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers trimestriels');
		const unit = await unitViaApi(ctx, 'Local');
		await page.goto(`/leases/new?unitId=${unit.id}`);
		await pickContact(page, name);
		await page.locator('#lease-f-startDate').fill('01.01.2026');
		await page.locator('#lease-f-rent-0-rentAmount').fill('700.00');
		await expect(page.locator('#lease-f-billingAnchorMonth')).toHaveCount(0);
		await page.locator('#lease-f-billingMonths').selectOption({ index: 1 });
		await page.locator('#lease-f-billingAnchorMonth').selectOption({ index: 1 });
		await page.locator('#lease-f-standingOrder').check();
		await pickAccount(page, account.number);
		await page.getByTestId('lease-save').click();
		await expect(page).toHaveURL(/\/leases\/\d+$/);
		const id = Number(page.url().split('/').pop());
		const lu = await (await ctx.get(`/api/v1/leases/${id}`)).json();
		expect([lu.billingMonths, lu.billingAnchorMonth, lu.standingOrder]).toEqual([3, 2, true]);

		await page.goto(`/leases?unitId=${unit.id}`);
		await expect(page.getByTestId(`lease-standing-${id}`)).toBeVisible();
		// Le loyer d'un mois, même pour un bail trimestriel.
		await expect(page.getByTestId(`lease-rent-${id}`)).toHaveText('700.00');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('filtres par immeuble et par objet (80-4c-bis) : dans l’adresse, gardés au Retour, effacés d’un clic', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const contactId = await createContactWithAddressViaApi(page, `Locataire filtres ${uniq()}`);
		const account = await revenueAccount(ctx, 'Loyers filtres');
		const a = await unitViaApi(ctx, 'Logement 1');
		const b = await unitViaApi(ctx, 'Logement 1');
		const bailA = await leaseViaApi(ctx, { contactId, unitId: a.id, rentAccountId: account.id });
		const bailB = await leaseViaApi(ctx, { contactId, unitId: b.id, rentAccountId: account.id });
		const rows = page.locator('[data-testid^="lease-row-"]');

		await page.goto('/leases');
		await expect(page.getByTestId('leases-filter-unit')).toBeDisabled();
		await page.getByTestId('leases-filter-building').selectOption({ label: a.building });
		await expect(page).toHaveURL(new RegExp(`buildingId=${a.buildingId}$`));
		await expect(rows).toHaveCount(1);
		await page.getByTestId('leases-filter-unit').selectOption({ label: 'Logement 1' });
		await expect(page).toHaveURL(new RegExp(`buildingId=${a.buildingId}&unitId=${a.id}$`));
		await page.getByTestId(`lease-link-${bailA.id}`).click();
		await expect(page.getByTestId('lease-unit')).toContainText(a.building);
		await page.goBack();
		await expect(rows).toHaveCount(1);
		await expect(page.getByTestId('leases-filter-unit')).toHaveValue(String(a.id));

		// L'autre immeuble : son bail, et lui seul.
		await page.getByTestId('leases-filter-building').selectOption({ label: b.building });
		await expect(page.getByTestId(`lease-row-${bailB.id}`)).toBeVisible();
		await expect(rows).toHaveCount(1);
		await page.getByTestId('leases-filter-clear').click();
		await expect(page).toHaveURL(/\/leases$/);
		await expect(page.getByTestId('leases-filter-clear')).toHaveCount(0);

		await page.goto('/leases?unitId=99999999');
		await expect(page.getByTestId('leases-empty-filtered')).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('réactivation refusée pour chevauchement (80-4c-bis) : dans l’avis de la fiche, avec un lien vers l’autre bail', async ({ page }) => {
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		const contactId = await createContactWithAddressViaApi(page, `Locataire chevauche ${uniq()}`);
		const account = await revenueAccount(ctx, 'Loyers chevauchement');
		const unit = await unitViaApi(ctx, 'Rez');
		const ancien = await leaseViaApi(ctx, { contactId, unitId: unit.id, rentAccountId: account.id });
		const arch = await ctx.put(`/api/v1/leases/${ancien.id}/archive`, { data: { version: ancien.version } });
		expect(arch.ok()).toBeTruthy();
		const neuf = await leaseViaApi(ctx, { contactId, unitId: unit.id, rentAccountId: account.id });

		await page.goto(`/leases/${ancien.id}`);
		await page.getByTestId('lease-reactivate').click();
		const lien = page.getByTestId('lease-banner').getByTestId('lease-overlap-link');
		await expect(lien).toHaveAttribute('href', `/leases/${neuf.id}`);
		await expect(lien).toHaveAttribute('target', '_blank');
		await expect(page.getByTestId('lease-reactivate')).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

// ⚠️ Dernier test du fichier : il inscrit la société (voir l'en-tête).
test('code TVA (80-1c) : proposition du code des loyers exclus et son aide ; loyer TVA comprise au code de l’option, absent au code exclu ; bail sans code à revoir ; code désactivé : marque, avis, enregistrement, puis autre code', async ({
	page,
}) => {
	test.setTimeout(180_000);
	await loginAdmin(page);
	const ctx = await authedApiContext(page);
	try {
		// --- Montage : jeu suisse, inscription, années réglées (celle du jour et la suivante, où
		// tombe le prochain loyer en décembre).
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const annee = Number(todayInZurich().slice(0, 4));
		const inscription = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(inscription.ok(), `inscription : ${inscription.status()} ${await inscription.text()}`).toBeTruthy();
		for (const y of [annee, annee + 1]) {
			const reglage = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
			});
			expect(reglage.ok(), `année ${y} : ${reglage.status()} ${await reglage.text()}`).toBeTruthy();
		}
		type Code = { id: number; kind: string; formBox: number | null; active: boolean; code: string };
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as Code[];
		const auChiffre = (n: number) => {
			const trouves = codes.filter((c) => c.kind === 'sale' && c.formBox === n && c.active);
			expect(trouves.length, `un seul code de vente actif au chiffre ${n}`).toBe(1);
			return trouves[0];
		};
		const exclu = auChiffre(230);
		const option = auChiffre(205);

		const name = `Locataire code ${uniq()}`;
		const contactId = await createContactWithAddressViaApi(page, name);
		const account = await revenueAccount(ctx, 'Loyers code TVA');

		// --- Création : le champ s'affiche, le code des loyers exclus est proposé avec son aide.
		const unit = await unitViaApi(ctx, 'Appartement code');
		await ouvrirLesBaux(page);
		await page.getByTestId('leases-new-button').click();
		const champ = page.locator('#lease-f-vat-code');
		await expect(champ).toBeVisible();
		await expect(champ).toHaveValue(new RegExp(exclu.code));
		await expect(page.getByTestId('lease-f-vat-code-hint')).toContainText('art. 21');
		await pickContact(page, name);
		await pickUnit(page, unit);
		await page.locator('#lease-f-startDate').fill('2026-01-01');
		await page.locator('#lease-f-rent-0-rentAmount').fill('1000.00');
		await pickAccount(page, account.number);
		await page.getByTestId('lease-save').click();
		await expect(page).toHaveURL(/\/leases\/\d+$/);
		const idExclu = Number(page.url().split('/').pop());
		const lu = await (await ctx.get(`/api/v1/leases/${idExclu}`)).json();
		expect(lu.vatCodeId).toBe(exclu.id);
		expect(lu.vatCodeIssue).toBeNull();
		// Code exclu : pas de loyer TVA comprise.
		await expect(page.locator('#lease-f-vat-code')).toHaveValue(new RegExp(exclu.code));
		await expect(page.getByTestId('lease-rent-with-vat')).toHaveCount(0);

		// --- Bail au code de l'option : la ligne du loyer TVA comprise (1000.00 à 8,1 %).
		const { id: idOption } = await leaseViaApi(ctx, {
			contactId,
			unitLabel: 'Local commercial code',
			rentAccountId: account.id,
			vatCodeId: option.id,
		});
		await ouvrirLesBaux(page);
		await page.getByTestId(`lease-link-${idOption}`).click();
		await expect(page.locator('#lease-f-vat-code')).toHaveValue(new RegExp(option.code));
		await expect(page.getByTestId('lease-f-vat-code-hint')).toContainText('art. 22');
		await expect(page.getByTestId('lease-rent-with-vat')).toContainText('1’081.00');
		await expect(page.getByTestId('lease-vat-code-issue')).toHaveCount(0);

		// --- Bail sans code, compte du loyer sans code par défaut : la marque de la liste, l'avis
		// de la fiche ; un code choisi et enregistré, l'avis disparaît.
		const { id: idSansCode } = await leaseViaApi(ctx, {
			contactId,
			unitLabel: 'Dépôt sans code',
			rentAccountId: account.id,
		});
		await ouvrirLesBaux(page);
		await expect(page.getByTestId(`lease-vat-issue-${idSansCode}`)).toHaveText('Code TVA à revoir');
		await expect(page.getByTestId(`lease-vat-issue-${idOption}`)).toHaveCount(0);
		await page.getByTestId(`lease-link-${idSansCode}`).click();
		await expect(page.getByTestId('lease-vat-code-issue')).toContainText('Ce bail n’a pas de code TVA');
		await page.locator('#lease-f-vat-code').click();
		await page.getByTestId(`lease-f-vat-code-option-${exclu.code}`).click();
		await page.getByTestId('lease-save').click();
		await expect(page.getByTestId('lease-vat-code-issue')).toHaveCount(0);
		const relu = await (await ctx.get(`/api/v1/leases/${idSansCode}`)).json();
		expect(relu.vatCodeId).toBe(exclu.id);
		expect(relu.vatCodeIssue).toBeNull();

		// --- Bail codé dont le code est désactivé après coup (T7). Le test crée et désactive son
		// propre code, qui ne porte pas le chiffre 230 : aucun code semé n'est touché, et la
		// proposition du code des loyers exclus reste unique.
		const corpsDuCode = {
			code: `LOY${uniq().slice(-6)}`,
			label: 'Loyer commercial imposable',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: null,
			active: true,
			equivalences: [],
		};
		const cree = await ctx.post('/api/v1/vat-codes', { data: corpsDuCode });
		expect(cree.ok(), `code propre : ${cree.status()} ${await cree.text()}`).toBeTruthy();
		const propre = (await cree.json()) as { id: number; version: number };
		const { id: idPropre } = await leaseViaApi(ctx, {
			contactId,
			unitLabel: 'Atelier au code désactivé',
			rentAccountId: account.id,
			vatCodeId: propre.id,
		});
		// Code actif : ni marque, ni avis ; le loyer TVA comprise s'affiche.
		await ouvrirLesBaux(page);
		await expect(page.getByTestId(`lease-link-${idPropre}`)).toBeVisible();
		await expect(page.getByTestId(`lease-vat-issue-${idPropre}`)).toHaveCount(0);
		await page.getByTestId(`lease-link-${idPropre}`).click();
		await expect(page.getByTestId('lease-rent-with-vat')).toContainText('1’081.00');
		await expect(page.getByTestId('lease-vat-code-issue')).toHaveCount(0);

		const off = await ctx.put(`/api/v1/vat-codes/${propre.id}`, {
			data: { ...corpsDuCode, active: false, version: propre.version },
		});
		expect(off.ok(), `désactivation : ${off.status()} ${await off.text()}`).toBeTruthy();

		// La marque dans la liste ; sur la fiche, l'avis, et plus de loyer TVA comprise.
		await ouvrirLesBaux(page);
		await expect(page.getByTestId(`lease-vat-issue-${idPropre}`)).toHaveText('Code TVA à revoir');
		await page.getByTestId(`lease-link-${idPropre}`).click();
		await expect(page.getByTestId('lease-vat-code-issue')).toContainText('est désactivé');
		await expect(page.locator('#lease-f-vat-code')).toHaveValue(new RegExp(corpsDuCode.code));
		await expect(page.getByTestId('lease-rent-with-vat')).toHaveCount(0);

		// L'enregistrement reste possible avec le code désactivé (il n'est contrôlé que s'il
		// change) : la remarque est enregistrée, le code gardé, l'avis toujours là.
		await page.locator('#lease-f-remark').fill('Remarque enregistrée avec un code désactivé');
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => (await (await ctx.get(`/api/v1/leases/${idPropre}`)).json()).remark)
			.toBe('Remarque enregistrée avec un code désactivé');
		const garde = await (await ctx.get(`/api/v1/leases/${idPropre}`)).json();
		expect(garde.vatCodeId).toBe(propre.id);
		expect(garde.vatCodeIssue).toBe('inactive');
		await expect(page.getByTestId('lease-vat-code-issue')).toContainText('est désactivé');

		// Un autre code choisi et enregistré : l'avis disparaît.
		await page.locator('#lease-f-vat-code').click();
		await page.locator('#lease-f-vat-code').fill(exclu.code);
		await page.getByTestId(`lease-f-vat-code-option-${exclu.code}`).click();
		await page.getByTestId('lease-save').click();
		await expect(page.getByTestId('lease-vat-code-issue')).toHaveCount(0);
		const change = await (await ctx.get(`/api/v1/leases/${idPropre}`)).json();
		expect(change.vatCodeId).toBe(exclu.id);
		expect(change.vatCodeIssue).toBeNull();
		await ouvrirLesBaux(page);
		await expect(page.getByTestId(`lease-link-${idPropre}`)).toBeVisible();
		await expect(page.getByTestId(`lease-vat-issue-${idPropre}`)).toHaveCount(0);

		// Fiche archivée, en lecture seule : le libellé du code, sous un titre qui n'est pas un
		// `<label>` (aucun champ à nommer).
		const archive = await ctx.put(`/api/v1/leases/${idPropre}/archive`, { data: { version: change.version } });
		expect(archive.ok(), `archivage : ${archive.status()} ${await archive.text()}`).toBeTruthy();
		await page.goto(`/leases/${idPropre}`);
		await expect(page.getByTestId('lease-vat-code-label')).toContainText(exclu.code);
		await expect(page.getByTestId('lease-vat-code-title')).toHaveJSProperty('tagName', 'SPAN');
		await expect(page.locator('label[for="lease-f-vat-code"]')).toHaveCount(0);
	} finally {
		await retirerInscriptions(ctx);
		await disposeContextSafe(ctx);
	}
});
