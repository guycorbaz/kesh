import path from 'node:path';
import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { retirerInscriptions } from './helpers/vat-settings';
import { createContactWithAddressViaApi, ensurePrimaryBankAccountViaApi } from './helpers/api-fixtures';

/**
 * Tests E2E — Story 87-8 (#2255) : une facture dont la TVA sort des réglages se confirme avant
 * d'être validée. Société non inscrite et ligne à 8,1 %, puis société inscrite dont l'année n'est
 * pas réglée : l'avis dans la fenêtre, *Valider quand même*, l'avis d'après au bandeau.
 *
 * Aucun texte français : la spec sert aussi aux captures en allemand (`KESH_LANG=de`), dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

const DATE = '2026-06-15';

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function brouillon(ctx: APIRequestContext, contactId: number): Promise<number> {
	const r = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date: DATE,
			dueDate: '2026-07-15',
			lines: [{ description: 'Conseil', quantity: '1', unitPrice: '1000.00', vatRate: '8.10' }],
		},
	});
	expect(r.ok(), `brouillon : ${r.status()} ${await r.text()}`).toBeTruthy();
	return (await r.json()).id as number;
}

for (const [cas, inscrite, attendu] of [
	['non-inscrite', false, 'CHF 81.00'],
	['annee-non-reglee', true, '2026'],
] as const) {
	test(`${cas} : l'avis, l'accord, l'avis d'après`, async ({ page }, testInfo) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(page, `Client avis TVA ${Date.now()}`);
		const ctx = await authedApiContext(page);
		let id: number;
		try {
			await retirerInscriptions(ctx);
			if (inscrite) {
				const r = await ctx.post('/api/v1/vat-settings/registrations', {
					data: { registeredFrom: '2026-01-01', registeredTo: null, vatNumber: 'CHE-109.322.551' },
				});
				expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
			}
			id = await brouillon(ctx, contactId);

			await page.goto(`/invoices/${id}`);
			await page.getByTestId('invoice-validate-button').click();
			await page.getByTestId('invoice-validate-confirm').click();
			const avis = page.getByTestId('invoice-validate-vat-status');
			await expect(avis).toContainText(attendu);
			await expect(page.getByTestId('invoice-validate-vat-settings')).toHaveAttribute('href', '/settings/vat');
			const avant = await (await ctx.get(`/api/v1/invoices/${id}`)).json();
			expect([avant.status, avant.invoiceNumber]).toEqual(['draft', null]);
			await page.screenshot({ path: capturePath(testInfo, `87-8-${cas}-1-avant`) });

			await page.getByTestId('invoice-validate-confirm').click();
			await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
			await expect(page.getByTestId('invoice-warning-VAT_STATUS_TO_CONFIRM')).toContainText(attendu);
			const apres = await (await ctx.get(`/api/v1/invoices/${id}`)).json();
			expect(apres.status).toBe('validated');
			await page.screenshot({ path: capturePath(testInfo, `87-8-${cas}-2-apres`) });
		} finally {
			await disposeContextSafe(ctx);
		}
	});
}

test("clavier : une Entrée maintenue ou répétée ne confirme pas l'avis ; Tab puis Entrée, si", async ({ page }) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contactId = await createContactWithAddressViaApi(page, `Client clavier TVA ${Date.now()}`);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		const id = await brouillon(ctx, contactId);
		const statut = async () => (await (await ctx.get(`/api/v1/invoices/${id}`)).json()).status;
		await page.goto(`/invoices/${id}`);
		await page.getByTestId('invoice-validate-button').click();
		const bouton = page.getByTestId('invoice-validate-confirm');
		await bouton.focus();
		// `down` répété sans `up` : la répétition automatique d'une touche maintenue.
		await page.keyboard.down('Enter');
		const avis = page.getByTestId('invoice-validate-vat-status');
		await expect(avis).toBeFocused();
		for (let i = 0; i < 5; i++) await page.keyboard.down('Enter');
		await page.keyboard.up('Enter');
		await page.keyboard.press('Enter');
		await page.keyboard.press('Space');
		await expect(avis).toBeVisible();
		await expect(bouton).toBeEnabled();
		expect(await statut()).toBe('draft');

		// Tab : le lien, Annuler, puis le bouton — un geste voulu.
		for (let i = 0; i < 3; i++) await page.keyboard.press('Tab');
		await expect(bouton).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
		expect(await statut()).toBe('validated');
	} finally {
		await disposeContextSafe(ctx);
	}
});
