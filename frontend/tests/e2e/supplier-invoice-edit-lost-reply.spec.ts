/**
 * Story 73-1c (#986) — l'édition d'un brouillon de facture fournisseur dont la réponse
 * du `PUT` est perdue APRÈS l'écriture : le serveur a enregistré, le navigateur ne le sait
 * pas. L'utilisateur « reprend la saisie » sans recharger et enregistre de nouveau : le
 * serveur refuse (la version a bougé), et la page relit la facture. Elle dit que la
 * facture porte déjà ces valeurs, fige le formulaire et ne renvoie rien — au lieu de
 * « modifiée entre-temps : rechargez la page », faux quand la modification est la sienne.
 *
 * La coupure est réelle (patron de `supplier-invoice-unknown-outcome.spec.ts`) :
 * `route.fetch()` envoie la requête au serveur, puis `route.abort()` jette la réponse.
 *
 * Décor synthétique : le seed `with-company`, un fournisseur et un brouillon créés par
 * l'API. Les captures (thème clair) s'écrivent dans `KESH_E2E_CAPTURES_DIR`, sinon dans la
 * sortie du test.
 */
import path from 'node:path';
import { expect, test, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';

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

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	await page.screenshot({
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
		fullPage: true,
	});
}

type Account = { id: number; accountType: string; active: boolean; postable: boolean };

/** Un brouillon de 100.00 chez un fournisseur neuf ; rend son identifiant. */
async function draftInvoice(page: Page): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as Account[];
		const expense = accounts.find((a) => a.accountType === 'Expense' && a.active && a.postable);
		expect(expense, 'compte de charge du décor').toBeTruthy();
		const sup = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name: `Fournisseur réponse perdue ${Date.now()}`,
				isClient: false,
				isSupplier: true,
			},
		});
		expect(sup.ok(), `fournisseur : ${sup.status()}`).toBeTruthy();
		const draft = await ctx.post('/api/v1/supplier-invoices', {
			data: {
				contactId: (await sup.json()).id,
				supplierInvoiceNumber: `E73-${Date.now()}`,
				invoiceDate: todayInZurich(),
				lines: [
					{
						description: 'Fourniture',
						quantity: '1',
						unitPrice: '100.00',
						vatRate: '0',
						expenseAccountId: expense!.id,
					},
				],
			},
		});
		expect(draft.ok(), `brouillon : ${draft.status()} ${await draft.text()}`).toBeTruthy();
		return (await draft.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test('édition : réponse du PUT perdue puis reprise de la saisie, la page dit « déjà enregistrée » sans renvoyer', async ({
	page,
}, testInfo) => {
	await login(page);
	const id = await draftInvoice(page);
	let puts = 0;
	let firstPutStatus = 0;
	await page.route(`**/api/v1/supplier-invoices/${id}`, async (route) => {
		if (route.request().method() !== 'PUT') return route.fallback();
		puts += 1;
		if (puts > 1) return route.fallback(); // le second envoi va au serveur, qui refuse
		const response = await route.fetch();
		firstPutStatus = response.status();
		await route.abort('connectionreset');
	});
	await page.goto(`/supplier-invoices/${id}/edit`);
	await page.getByTestId('supplier-invoice-line-unit-price').fill('80.00');
	await page.getByTestId('supplier-invoice-submit').click();

	// Issue inconnue (E6) : l'avis, puis la reprise de la saisie sans recharger.
	await expect(page.getByTestId('supplier-invoice-unknown-outcome')).toBeVisible();
	await page.getByTestId('supplier-invoice-resume-entry').click();
	await page.getByTestId('supplier-invoice-submit').click();

	// Le serveur refuse la version d'avant ; la page relit et reconnaît sa propre écriture.
	const notice = page.getByTestId('supplier-invoice-edit-already-saved');
	await expect(notice).toBeVisible();
	await expect(page.getByTestId('supplier-invoice-edit-already-saved-text')).toHaveText(
		'La facture porte déjà ces valeurs : votre modification est enregistrée.',
	);
	await expect(page.getByTestId('supplier-invoice-edit-already-saved-link')).toHaveAttribute(
		'href',
		`/supplier-invoices/${id}`,
	);
	// Formulaire figé, aucun faux échec, saisie conservée.
	await expect(page.getByTestId('supplier-invoice-submit')).toBeDisabled();
	await expect(page.getByTestId('supplier-invoice-line-unit-price')).toBeDisabled();
	await expect(page.getByTestId('supplier-invoice-line-unit-price')).toHaveValue('80.00');
	await expect(page.getByTestId('supplier-invoice-form-error')).toHaveCount(0);
	expect(puts, 'deux PUT seulement : l’original et la reprise').toBe(2);
	expect(firstPutStatus, 'le serveur a bien enregistré').toBe(200);
	await capture(page, testInfo, 'e73-1c-deja-enregistree');
});
