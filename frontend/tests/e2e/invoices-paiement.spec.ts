import { expect, test } from '@playwright/test';
import type { APIRequestContext, Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createCreditNoteViaApi,
	ensurePrimaryBankAccountViaApi,
	invoiceVersionViaApi,
	settleByApi,
	todayInZurich,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

/**
 * Story 99-4 (#1984) — le filtre de paiement de la liste des factures clients, sur de vraies
 * factures (un client inventé, six factures aux états distincts).
 *
 * Sélecteurs par `data-testid`, rôle ou `href` (jamais un libellé traduit, garde KF-043).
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

/** Une facture de 100.00 (sans TVA), datée de `date`, à l'échéance `due`, validée ou laissée brouillon. */
async function facture(
	ctx: APIRequestContext,
	contactId: number,
	date: string,
	due: string,
	valider = true,
): Promise<number> {
	const res = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: due,
			paymentTerms: '30 jours net',
			lines: [{ description: 'Prestation', quantity: '1', unitPrice: '100.00', vatRate: '0.00' }],
		},
	});
	expect(res.ok(), `création : ${res.status()}`).toBeTruthy();
	const id = ((await res.json()) as { id: number }).id;
	if (valider) {
		const v = await ctx.post(`/api/v1/invoices/${id}/validate`);
		expect(v.ok(), `validation : ${v.status()}`).toBeTruthy();
	}
	return id;
}

interface Jeu {
	contactId: number;
	brouillon: number;
	annulee: number;
	nonEchue: number;
	echue: number;
	partielle: number;
	soldee: number;
}

/** Un brouillon, une annulée par avoir, une non échue, une échue, une échue réglée en partie, une soldée. */
async function monterJeu(page: Page): Promise<Jeu> {
	await ensurePrimaryBankAccountViaApi(page);
	const contactId = await createContactWithAddressViaApi(page, uniq('Paiement SA'));
	const aujourdhui = todayInZurich();
	const ancien = ajouterJoursIso(aujourdhui, -40);
	const hier = ajouterJoursIso(aujourdhui, -1);
	const plusTard = ajouterJoursIso(aujourdhui, 30);
	const ctx = await authedApiContext(page);
	try {
		const brouillon = await facture(ctx, contactId, aujourdhui, plusTard, false);
		const aAnnuler = await facture(ctx, contactId, aujourdhui, plusTard);
		const nonEchue = await facture(ctx, contactId, aujourdhui, plusTard);
		const echue = await facture(ctx, contactId, ancien, hier);
		const partielle = await facture(ctx, contactId, ancien, hier);
		const soldee = await facture(ctx, contactId, ancien, hier);
		const r1 = await settleByApi(ctx, partielle, '40.00', await invoiceVersionViaApi(ctx, partielle));
		expect(r1.ok(), `règlement partiel : ${r1.status()}`).toBeTruthy();
		const r2 = await settleByApi(ctx, soldee, '100.00', await invoiceVersionViaApi(ctx, soldee));
		expect(r2.ok(), `règlement complet : ${r2.status()}`).toBeTruthy();
		await createCreditNoteViaApi(page, aAnnuler);
		return { contactId, brouillon, annulee: aAnnuler, nonEchue, echue, partielle, soldee };
	} finally {
		await disposeContextSafe(ctx);
	}
}

const ligne = (page: Page, id: number) => page.locator(`tbody a[href="/invoices/${id}"]`);

/** Les factures du jeu présentes dans la liste, après avoir attendu la ligne `attendue` (sonde positive). */
async function presentes(page: Page, j: Jeu, attendue: number): Promise<number[]> {
	await expect(ligne(page, attendue)).toBeVisible();
	const tous = [j.brouillon, j.annulee, j.nonEchue, j.echue, j.partielle, j.soldee];
	const trouvees: number[] = [];
	for (const id of tous) if ((await ligne(page, id).count()) > 0) trouvees.push(id);
	return trouvees.sort((a, b) => a - b);
}

const ids = (...v: number[]) => [...v].sort((a, b) => a - b);

test.describe('Factures — filtre de paiement (99-4)', () => {
	test('les quatre choix filtrent la liste, le nombre suit, l’adresse garde le choix', async ({ page }) => {
		await login(page);
		await page.setViewportSize({ width: 1280, height: 900 });
		const j = await monterJeu(page);
		await page.goto(`/invoices?contactId=${j.contactId}`);
		const filtre = page.getByTestId('invoice-payment-filter');
		await expect(filtre).toHaveValue('all');
		expect(await presentes(page, j, j.soldee)).toEqual(
			ids(j.brouillon, j.annulee, j.nonEchue, j.echue, j.partielle, j.soldee),
		);
		await expect(page.getByTestId('invoice-pagination-count')).toContainText(/^6\b/);
		await expect(page).not.toHaveURL(/paymentStatus=/);

		await filtre.selectOption('unpaid');
		await expect(page).toHaveURL(/paymentStatus=unpaid/);
		expect(await presentes(page, j, j.nonEchue)).toEqual(ids(j.nonEchue, j.echue, j.partielle));
		await expect(page.getByTestId('invoice-pagination-count')).toContainText(/^3\b/);

		await filtre.selectOption('overdue');
		expect(await presentes(page, j, j.echue)).toEqual(ids(j.echue, j.partielle));
		await expect(page.getByTestId('invoice-pagination-count')).toContainText(/^2\b/);

		await filtre.selectOption('paid');
		expect(await presentes(page, j, j.soldee)).toEqual(ids(j.soldee));
		await expect(page.getByTestId('invoice-pagination-count')).toContainText(/^1\b/);

		await filtre.selectOption('all');
		expect(await presentes(page, j, j.brouillon)).toEqual(
			ids(j.brouillon, j.annulee, j.nonEchue, j.echue, j.partielle, j.soldee),
		);
		await expect(page).not.toHaveURL(/paymentStatus=/);
	});

	test('rechargement et lien copié ouvert à neuf : même choix, même liste', async ({ page }) => {
		await login(page);
		const j = await monterJeu(page);
		await page.goto(`/invoices?contactId=${j.contactId}&paymentStatus=overdue`);
		await expect(page.getByTestId('invoice-payment-filter')).toHaveValue('overdue');
		expect(await presentes(page, j, j.echue)).toEqual(ids(j.echue, j.partielle));
		await page.reload();
		await expect(page.getByTestId('invoice-payment-filter')).toHaveValue('overdue');
		expect(await presentes(page, j, j.echue)).toEqual(ids(j.echue, j.partielle));
		const lien = page.url();
		const autre = await page.context().newPage();
		await autre.goto(lien);
		await expect(autre.getByTestId('invoice-payment-filter')).toHaveValue('overdue');
		expect(await presentes(autre, j, j.echue)).toEqual(ids(j.echue, j.partielle));
		await autre.close();
	});

	test('?status=draft&paymentStatus=paid : Tous les statuts et Payées, adresse réécrite', async ({ page }) => {
		await login(page);
		const j = await monterJeu(page);
		await page.goto(`/invoices?contactId=${j.contactId}&status=draft&paymentStatus=paid`);
		await expect(page.getByTestId('invoice-payment-filter')).toHaveValue('paid');
		await expect(page.locator('#invoice-status-filter')).toHaveValue('');
		expect(await presentes(page, j, j.soldee)).toEqual(ids(j.soldee));
		await expect(page).not.toHaveURL(/status=draft/);
		await expect(page).toHaveURL(/paymentStatus=paid/);
	});

	test('le lien du contrôle de clôture (?status=draft) reste valable : Brouillon, Paiement Toutes', async ({
		page,
	}) => {
		await login(page);
		const j = await monterJeu(page);
		await page.goto(`/invoices?contactId=${j.contactId}&status=draft`);
		await expect(page.locator('#invoice-status-filter')).toHaveValue('draft');
		await expect(page.getByTestId('invoice-payment-filter')).toHaveValue('all');
		expect(await presentes(page, j, j.brouillon)).toEqual(ids(j.brouillon));
	});

	test('Statut et Paiement ne se contredisent pas : les options incompatibles sont grisées', async ({
		page,
	}) => {
		await login(page);
		await page.goto('/invoices');
		const filtre = page.getByTestId('invoice-payment-filter');
		await expect(filtre).toBeVisible();
		const statut = (v: string) => page.locator(`#invoice-status-filter option[value="${v}"]`);
		const paiement = (v: string) => page.locator(`#invoice-payment-filter option[value="${v}"]`);

		await filtre.selectOption('paid');
		await expect(statut('draft')).toBeDisabled();
		await expect(statut('cancelled')).toBeDisabled();
		await expect(statut('validated')).toBeEnabled();
		await expect(statut('')).toBeEnabled();

		await filtre.selectOption('all');
		await page.locator('#invoice-status-filter').selectOption('draft');
		for (const v of ['unpaid', 'overdue', 'paid']) await expect(paiement(v)).toBeDisabled();
		await expect(paiement('all')).toBeEnabled();
		await page.locator('#invoice-status-filter').selectOption('validated');
		for (const v of ['all', 'unpaid', 'overdue', 'paid']) await expect(paiement(v)).toBeEnabled();
	});

	test('un contact choisi et « En retard » ne montrent que ses factures échues', async ({ page }) => {
		await login(page);
		const j = await monterJeu(page);
		const autre = await createContactWithAddressViaApi(page, uniq('Autre SA'));
		const ctx = await authedApiContext(page);
		let autreEchue: number;
		try {
			autreEchue = await facture(
				ctx,
				autre,
				ajouterJoursIso(todayInZurich(), -40),
				ajouterJoursIso(todayInZurich(), -1),
			);
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/invoices?paymentStatus=overdue');
		await expect(ligne(page, autreEchue)).toBeVisible();
		await expect(ligne(page, j.echue)).toBeVisible();
		await page.goto(`/invoices?paymentStatus=overdue&contactId=${autre}`);
		await expect(ligne(page, autreEchue)).toBeVisible();
		await expect(ligne(page, j.echue)).toHaveCount(0);
	});

	test('AC14 — à 768 px : le contrôle Paiement est visible, dans l’écran, utilisable, aucun <label> débordant', async ({ page }) => {
		await login(page);
		// La mise en page de l'application garde une largeur minimale (document de 1280 px, défilement
		// horizontal à 768 px), avant comme après la 99-4 : le contrôle doit rester dans les 768 px visibles.
		await page.setViewportSize({ width: 768, height: 900 });
		await page.goto('/invoices');
		const filtre = page.getByTestId('invoice-payment-filter');
		await expect(filtre).toBeVisible();
		const boite = await filtre.boundingBox();
		expect(boite).not.toBeNull();
		expect(boite!.x).toBeGreaterThanOrEqual(0);
		expect(boite!.x + boite!.width).toBeLessThanOrEqual(768);
		// Aucun <label> de la page ne déborde de son bloc (texte plus large que lui). Mesure limitée aux
		// <label> : le texte d'un <select> fermé et un `text-overflow` ne se voient qu'aux captures (T7).
		const coupes = await page.evaluate(() =>
			[...document.querySelectorAll('label')]
				.filter((l) => l.scrollWidth > l.clientWidth + 1)
				.map((l) => l.textContent?.trim()),
		);
		expect(coupes).toEqual([]);
		// Utilisable : un choix se fait et se lit dans l'adresse (clavier : `selectOption` passe par l'élément).
		await filtre.selectOption('overdue');
		await expect(page).toHaveURL(/paymentStatus=overdue/);
		await expect(filtre).toHaveValue('overdue');
	});

	test('choisir un paiement depuis la page 2 revient à la page 1', async ({ page }) => {
		await login(page);
		await page.route(
			(url) => url.pathname === '/api/v1/invoices',
			async (route) => {
				const url = new URL(route.request().url());
				const offset = Number(url.searchParams.get('offset') ?? '0');
				url.searchParams.set('offset', '0');
				const res = await route.fetch({ url: url.toString() });
				await route.fulfill({ response: res, json: { ...(await res.json()), offset, total: 45 } });
			},
		);
		await page.goto('/invoices?offset=20');
		await expect(page.getByTestId('invoice-pagination-prev')).toBeEnabled();
		const relue = page.waitForResponse((r) => {
			const url = new URL(r.url());
			return url.pathname === '/api/v1/invoices' && url.searchParams.has('paymentStatus');
		});
		await page.getByTestId('invoice-payment-filter').selectOption('unpaid');
		await expect(page).not.toHaveURL(/offset=/);
		const q = new URL((await relue).url()).searchParams;
		expect(q.get('offset') ?? '0').toBe('0');
		expect(q.get('paymentStatus')).toBe('unpaid');
		await expect(page.getByTestId('invoice-pagination-prev')).toBeDisabled();
	});

	test('liste vide sous un filtre : « Aucune facture. » et le contrôle reste là', async ({ page }) => {
		await login(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Vide SA'));
		await page.goto(`/invoices?contactId=${contact}&paymentStatus=paid`);
		await expect(page.getByTestId('invoice-empty-list')).toBeVisible();
		await expect(page.getByTestId('invoice-payment-filter')).toHaveValue('paid');
	});
});
