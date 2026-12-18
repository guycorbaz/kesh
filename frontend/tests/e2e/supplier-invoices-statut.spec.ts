/**
 * Story 99-3 (#1584) — la liste des factures fournisseurs se filtre à l'écran par quatre cases à cocher
 * (Brouillon, Validée, Payée, Annulée), plusieurs à la fois ; l'adresse est la source de vérité.
 *
 * Décor : un fournisseur et quatre factures, une par statut, toutes marquées d'un même jeton ; chaque
 * parcours ouvre la liste avec `?q=<jeton>` pour ne voir que celles-là, quoi que les autres specs aient laissé.
 * Sélecteurs par `data-testid` ou par rôle, jamais par un libellé traduit (garde KF-043).
 */
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich, wiredBankAccountViaApi } from './helpers/api-fixtures';
import { token } from './helpers/inbox';

const TEST_IBAN = 'CH9300762011623852957';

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

type Account = { id: number; number: string; accountType: string; active: boolean; postable: boolean };

/** Quatre factures (une par statut), numéros `<jeton>-BRO|VAL|PAY|ANN` ; rend le jeton. */
async function jeu(page: Page, ctx: APIRequestContext): Promise<string> {
	const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as Account[];
	const charge = accounts.find((a) => a.accountType === 'Expense' && a.active && a.postable)!;
	const payable = accounts.find((a) => a.number === '2000');
	const settings = await (await ctx.get('/api/v1/company/invoice-settings')).json();
	if (settings.defaultPayableAccountId == null) {
		const put = await ctx.put('/api/v1/company/invoice-settings', {
			data: { ...settings, defaultPayableAccountId: payable!.id },
		});
		expect(put.ok(), `compte créanciers : ${put.status()}`).toBeTruthy();
	}
	const tok = `E993${token()}`;
	const sup = await ctx.post('/api/v1/contacts', {
		data: { contactType: 'Entreprise', name: `Fournisseur ${tok}`, isClient: false, isSupplier: true },
	});
	expect(sup.ok(), `fournisseur : ${sup.status()}`).toBeTruthy();
	const supplierId = (await sup.json()).id as number;
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);

	const creer = async (suffixe: string) => {
		const res = await ctx.post('/api/v1/supplier-invoices', {
			data: {
				contactId: supplierId,
				supplierInvoiceNumber: `${tok}-${suffixe}`,
				invoiceDate: '2026-05-10',
				dueDate: null,
				lines: [
					{ description: 'Fourniture', quantity: '1', unitPrice: '10.00', vatRate: '0', expenseAccountId: charge.id },
				],
			},
		});
		expect(res.status(), await res.text()).toBe(201);
		return (await res.json()) as { id: number; version: number };
	};
	const valider = async (f: { id: number; version: number }) => {
		const res = await ctx.post(`/api/v1/supplier-invoices/${f.id}/validate`, { data: { version: f.version } });
		expect(res.status(), await res.text()).toBe(200);
	};
	await creer('BRO');
	await valider(await creer('VAL'));
	const payee = await creer('PAY');
	await valider(payee);
	const pay = await ctx.post(`/api/v1/supplier-invoices/${payee.id}/pay`, {
		data: { settlementType: 'bank_transfer', bankAccountId, paymentDate: todayInZurich() },
	});
	expect(pay.status(), await pay.text()).toBe(200);
	const annulee = await creer('ANN');
	await valider(annulee);
	const ann = await ctx.post(`/api/v1/supplier-invoices/${annulee.id}/cancel`);
	expect(ann.status(), await ann.text()).toBe(200);
	return tok;
}

const box = (page: Page, s: string) => page.getByTestId(`supplier-invoices-status-${s}`);
const rows = (page: Page) => page.getByTestId('supplier-invoice-row');

test.describe('factures fournisseurs — le filtre de statut (99-3, #1584)', () => {
	test.beforeEach(async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 900 });
	});

	test('plusieurs statuts, écriture canonique, défaut, quatre cases, requête réseau (AC3, AC4, AC13)', async ({ page }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			const tok = await jeu(page, ctx);
			await page.goto(`/supplier-invoices?q=${tok}`);
			// Défaut : trois cases cochées, l'annulée absente (sonde positive : les trois autres y sont).
			await expect(page.getByTestId('supplier-invoices-status-filter')).toBeVisible();
			await expect(rows(page)).toHaveCount(3);
			await expect(rows(page).filter({ hasText: `${tok}-ANN` })).toHaveCount(0);
			await expect(page.getByTestId('supplier-invoices-status-reset')).toHaveCount(0);
			for (const s of ['draft', 'open', 'paid']) await expect(box(page, s)).toBeChecked();
			await expect(box(page, 'cancelled')).not.toBeChecked();

			// Décocher Payée : Brouillon + Validée ; la requête réseau porte exactement ces deux statuts.
			const requete = page.waitForRequest(
				(r) => r.url().includes('/api/v1/supplier-invoices?') && r.url().includes('status=draft%2Copen') && !r.url().includes('paid'),
			);
			await box(page, 'paid').uncheck();
			await requete;
			await expect(page).toHaveURL(/status=draft,open(&|$)/);
			await expect(rows(page)).toHaveCount(2);
			await expect(page.getByTestId('supplier-invoices-count')).toHaveText('2 factures');
			await expect(page.getByTestId('supplier-invoices-status-reset')).toBeVisible();

			// Cocher Annulée : l'ordre d'écriture reste canonique.
			await box(page, 'cancelled').check();
			await expect(page).toHaveURL(/status=draft,open,cancelled(&|$)/);
			await expect(rows(page)).toHaveCount(3);
			await expect(rows(page).filter({ hasText: `${tok}-ANN` })).toHaveCount(1);

			// Les quatre : écrites en entier, la facture annulée est là.
			await box(page, 'paid').check();
			await expect(page).toHaveURL(/status=draft,open,paid,cancelled(&|$)/);
			await expect(rows(page)).toHaveCount(4);

			// Retour au défaut par les cases : adresse sans `status`, l'annulée disparaît.
			await box(page, 'cancelled').uncheck();
			await expect(page).not.toHaveURL(/status=/);
			await expect(rows(page)).toHaveCount(3);
			await expect(rows(page).filter({ hasText: `${tok}-ANN` })).toHaveCount(0);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('la dernière case cochée est désactivée ; clavier, Espace et Tab (AC5, AC12)', async ({ page }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			const tok = await jeu(page, ctx);
			await page.goto(`/supplier-invoices?q=${tok}&status=draft,open`);
			const groupe = page.getByRole('group', { name: /.+/ }).filter({ has: box(page, 'draft') });
			await expect(groupe).toHaveCount(1);
			await expect(rows(page)).toHaveCount(2);
			await expect(box(page, 'open')).toBeEnabled();
			// Espace sur l'avant-dernière case cochée la décoche ; le focus reste sur elle.
			await box(page, 'draft').focus();
			await page.keyboard.press('Space');
			await expect(page).toHaveURL(/status=open(&|$)/);
			await expect(box(page, 'draft')).not.toBeChecked();
			await expect(box(page, 'draft')).toBeFocused();
			await expect(box(page, 'open')).toBeDisabled();
			await expect(page.getByRole('checkbox', { name: /.+/, checked: true, disabled: true })).toHaveCount(1);
			await expect(rows(page)).toHaveCount(1);
			// Tab saute la case désactivée.
			await page.keyboard.press('Tab');
			await expect(box(page, 'paid')).toBeFocused();
			// Une autre case cochée réactive la première.
			await page.keyboard.press('Space');
			await expect(box(page, 'open')).toBeEnabled();
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('l’adresse est la source de vérité : rechargement, retour arrière, lien partagé, ancien lien (AC9)', async ({ page, context }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			const tok = await jeu(page, ctx);
			await page.goto(`/supplier-invoices?q=${tok}`);
			await expect(rows(page)).toHaveCount(3);
			await box(page, 'paid').uncheck();
			await expect(page).toHaveURL(/status=draft,open(&|$)/);
			await expect(rows(page)).toHaveCount(2);

			await page.reload();
			await expect(box(page, 'draft')).toBeChecked();
			await expect(box(page, 'open')).toBeChecked();
			await expect(box(page, 'paid')).not.toBeChecked();
			await expect(rows(page)).toHaveCount(2);

			await page.goBack();
			await expect(page).not.toHaveURL(/status=/);
			await expect(box(page, 'paid')).toBeChecked();
			await expect(rows(page)).toHaveCount(3);

			// Un lien copié, ouvert dans un autre onglet : même résultat.
			const autre = await context.newPage();
			await autre.goto(`/supplier-invoices?q=${tok}&status=draft,open`);
			await expect(autre.getByTestId(`supplier-invoices-status-paid`)).not.toBeChecked();
			await expect(autre.getByTestId('supplier-invoice-row')).toHaveCount(2);
			await autre.close();

			// Les anciens liens : `?status=draft` (contrôle de clôture) et `?cancelled=1`.
			await page.goto(`/supplier-invoices?q=${tok}&status=draft`);
			await expect(box(page, 'draft')).toBeChecked();
			for (const s of ['open', 'paid', 'cancelled']) await expect(box(page, s)).not.toBeChecked();
			await expect(rows(page)).toHaveCount(1);
			await page.goto(`/supplier-invoices?q=${tok}&cancelled=1`);
			for (const s of ['draft', 'open', 'paid', 'cancelled']) await expect(box(page, s)).toBeChecked();
			await expect(rows(page)).toHaveCount(4);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('« Statuts par défaut » garde la recherche et le tri, et retire le choix (AC8)', async ({ page }) => {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			const tok = await jeu(page, ctx);
			// Le serveur annonce 120 factures : l'adresse garde `offset=50` (sinon la page ramènerait à la dernière page).
			await page.route('**/api/v1/supplier-invoices?**', async (route) => {
				// Une page 2 simulée : la réponse de la page 1, annoncée sur 120 factures.
				const res = await route.fetch({ url: route.request().url().replace('offset=50', 'offset=0') });
				await route.fulfill({ response: res, json: { ...(await res.json()), total: 120 } });
			});
			await page.goto(`/supplier-invoices?q=${tok}&sort=internalNumber&order=desc&status=cancelled&offset=50`);
			await expect(page).toHaveURL(/offset=50/);
			await expect(rows(page)).toHaveCount(1);
			await expect(box(page, 'cancelled')).toBeDisabled();
			await page.getByTestId('supplier-invoices-status-reset').click();
			await expect(box(page, 'draft')).toBeChecked();
			await expect(page.getByTestId('supplier-invoices-status-reset')).toHaveCount(0);
			await expect(page).not.toHaveURL(/status=/);
			await expect(page).not.toHaveURL(/offset=/);
			await expect(page).toHaveURL(new RegExp(`q=${tok}`));
			await expect(page).toHaveURL(/sort=internalNumber/);
			await expect(page).toHaveURL(/order=desc/);
			await page.unroute('**/api/v1/supplier-invoices?**');
			await page.reload();
			await expect(rows(page)).toHaveCount(3);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	// Les messages de liste vide (AC11) se prouvent en Vitest ; ici, seulement que le contrôle reste monté sur une liste vide.
	test('liste vide : le contrôle reste affiché et coché comme l’adresse (le texte du message est tenu en Vitest, AC11)', async ({ page }) => {
		await login(page);
		await page.goto('/supplier-invoices?q=ZZZ-aucune-facture-ainsi&status=draft,open');
		await expect(page.getByTestId('supplier-invoices-empty')).toBeVisible();
		await expect(page.getByTestId('supplier-invoices-status-filter')).toBeVisible();
		await expect(box(page, 'draft')).toBeChecked();
		await expect(box(page, 'paid')).not.toBeChecked();
	});
});
