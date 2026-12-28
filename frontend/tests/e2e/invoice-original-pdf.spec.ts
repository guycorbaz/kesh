/**
 * Story 115-2b (#1609) — le PDF d'origine d'une facture, par l'écran : joindre un fichier, le relire octet pour
 * octet, le retrouver après une dévalidation, le perdre après une correction du montant, et joindre le bon.
 * Vitest tient les états et les refus ; ici, les octets traversent HTTP et le détachement est celui du serveur.
 */
import { readFile } from 'node:fs/promises';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createContactWithAddressViaApi, ensurePrimaryBankAccountViaApi } from './helpers/api-fixtures';
import { factureValidee, prixUnique } from './helpers/factures';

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

/** Un PDF reconnu à ses octets de tête, unique à chaque appel. */
const original = (nom: string) => ({
	name: `${nom}.pdf`,
	mimeType: 'application/pdf',
	buffer: Buffer.from(`%PDF-1.4\n% ${nom} ${Date.now()}\n%%EOF\n`),
});

async function joindre(page: Page, geste: 'attach' | 'replace', fichier: ReturnType<typeof original>) {
	await page.getByTestId(`invoice-original-pdf-${geste}`).click();
	await page.getByTestId('original-pdf-input').setInputFiles(fichier);
	await expect(page.getByTestId('original-pdf-file')).toHaveText(fichier.name);
	await page.getByTestId('original-pdf-confirm').click();
	await expect(page.getByTestId('original-pdf-dialog')).toBeHidden();
	await expect(page.getByTestId('invoice-original-pdf-joined-at')).toBeVisible();
}

/** Ce que *Télécharger* rend au navigateur. */
async function telecharger(page: Page): Promise<Buffer> {
	const attente = page.waitForEvent('download');
	await page.getByTestId('invoice-download-pdf').click();
	return readFile((await (await attente).path())!);
}

async function devalider(page: Page) {
	await page.getByTestId('invoice-unvalidate-button').click();
	await page.getByTestId('invoice-unvalidate-confirm').click();
	await expect(page.getByTestId('invoice-unvalidate-button')).toBeHidden();
}

async function valider(page: Page) {
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-dialog').getByRole('button', { name: /Valider/i }).click();
	await expect(page.getByTestId('invoice-unvalidate-button')).toBeVisible();
}

/** Change le prix de l'unique ligne du brouillon. */
async function changerLePrix(ctx: APIRequestContext, id: number, unitPrice: string) {
	const f = await (await ctx.get(`/api/v1/invoices/${id}`)).json();
	const put = await ctx.put(`/api/v1/invoices/${id}`, {
		data: {
			version: f.version,
			contactId: f.contactId,
			date: f.date,
			dueDate: f.dueDate,
			paymentTerms: f.paymentTerms,
			lines: [{ description: 'Prestation fictive', quantity: '1', unitPrice, vatRate: '0.00' }],
		},
	});
	expect(put.ok(), `modification : ${put.status()} ${await put.text()}`).toBeTruthy();
}

test('le PDF d’origine : joint, gardé par une dévalidation, détaché par une correction', async ({ page }) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contact = await createContactWithAddressViaApi(page, `Original ${Date.now()}`);
	const ctx = await authedApiContext(page);
	try {
		const facture = await factureValidee(ctx, contact, prixUnique());
		await page.goto(`/invoices/${facture.id}`);
		const premier = original('facture-emise-ailleurs');
		await joindre(page, 'attach', premier);
		expect((await telecharger(page)).equals(premier.buffer)).toBe(true);

		await devalider(page);
		await expect(page.getByTestId('invoice-original-pdf-draft-note')).toBeVisible();
		expect((await telecharger(page)).equals(premier.buffer)).toBe(true);
		await valider(page);
		expect((await telecharger(page)).equals(premier.buffer)).toBe(true);

		await devalider(page);
		await changerLePrix(ctx, facture.id, prixUnique(500));
		await page.reload();
		await expect(page.getByTestId('invoice-original-pdf-missing')).toBeVisible();
		await expect(page.getByTestId('invoice-download-pdf')).toHaveCount(0);
		await valider(page);
		await expect(page.getByTestId('send-email-button')).toBeDisabled();
		const corrige = original('facture-corrigee');
		await joindre(page, 'attach', corrige);
		expect((await telecharger(page)).equals(corrige.buffer)).toBe(true);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('remplacer le PDF de Kesh : l’ancien passe aux pièces de l’écriture', async ({ page }) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contact = await createContactWithAddressViaApi(page, `Remplacé ${Date.now()}`);
	const ctx = await authedApiContext(page);
	try {
		const facture = await factureValidee(ctx, contact, prixUnique(1000));
		await page.goto(`/invoices/${facture.id}`);
		const deKesh = await telecharger(page);
		// Le premier téléchargement fige le PDF : la fiche se relit d'elle-même.
		await expect(page.getByTestId('invoice-pdf-frozen-at')).toBeVisible();
		await joindre(page, 'replace', original('facture-du-client'));

		const pieces = (await (await ctx.get(`/api/v1/journal-entries/${facture.journalEntryId}/documents`)).json()) as {
			kind: string;
			id: number;
		}[];
		const attachees = pieces.filter((p) => p.kind === 'entryDocument');
		expect(attachees, JSON.stringify(pieces)).toHaveLength(1);
		const contenu = await ctx.get(`/api/v1/journal-entry-documents/${attachees[0].id}`);
		expect((await contenu.body()).equals(deKesh)).toBe(true);
	} finally {
		await disposeContextSafe(ctx);
	}
});
