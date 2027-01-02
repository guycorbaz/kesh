/**
 * Story 49-4a (#1364, AC5), réduite par fix-1374 (#1374, AC-11) — le PDF d'une facture a autant de
 * pages qu'il en faut ; la validation ne refuse plus qu'une ligne plus haute qu'une page.
 *
 * (a) Un brouillon de neuf lignes chiffrées (refusé avant fix-1374) → *Valider* → la validation
 * réussit et le PDF se télécharge (`200`), sur deux pages.
 * (b) Un brouillon dont la deuxième ligne est un commentaire de 45 lignes imprimées (« Début », des
 * lignes vides, « Fin ») → *Valider* → le refus est visible dans le dialogue : rang de la ligne,
 * début de son texte, lignes demandées et offertes ; la facture reste un brouillon, sans numéro.
 * (c) Le commentaire raccourci, la validation réussit.
 * (d) 106-2 (#1363) — une ligne chiffrée à désignation de 200 caractères se valide par l'écran, et son
 * PDF se rend (`200`, `%PDF-` en tête). Le contenu du PDF (la désignation entière, rangées jointes)
 * se prouve côté Rust (`empreinte::textes`, `invoice_pdf_e2e.rs`) : Playwright n'a pas d'extracteur
 * de texte de PDF.
 *
 * Aucun fichier de `frontend/src` ne change pour ce parcours : l'écran affiche le message du
 * serveur.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	todayInZurich,
} from './helpers/api-fixtures';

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

/** `n` lignes chiffrées de 100.00 sans TVA. */
function lignes(n: number) {
	return Array.from({ length: n }, (_, i) => ({
		description: `Prestation ${i + 1}`,
		quantity: '1',
		unitPrice: '100.00',
		vatRate: '0',
	}));
}

/** Un commentaire de `rangees` lignes imprimées : « Début », des lignes vides, « Fin ». */
function commentaireHaut(rangees: number) {
	return { lineType: 'comment', description: `Début${'\n'.repeat(rangees - 1)}Fin` };
}

/** Valide la facture par l'écran et rend le statut de la réponse de la route. */
async function validerParLEcran(page: Page, invoiceId: number): Promise<number> {
	await page.goto(`/invoices/${invoiceId}`);
	await page.getByTestId('invoice-validate-button').click();
	const reponse = page.waitForResponse((r) =>
		r.url().endsWith(`/api/v1/invoices/${invoiceId}/validate`),
	);
	await page.getByTestId('invoice-validate-confirm').click();
	return (await reponse).status();
}

async function pdfRendu(ctx: APIRequestContext, invoiceId: number): Promise<void> {
	const pdf = await ctx.get(`/api/v1/invoices/${invoiceId}/pdf`);
	expect(pdf.status()).toBe(200);
	expect((await pdf.body()).subarray(0, 7).toString('utf8')).toMatch(/^%PDF-1\./);
}

test('une facture de plusieurs pages se valide ; une ligne plus haute qu’une page est refusée', async ({
	page,
}) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contactId = await createContactWithAddressViaApi(
		page,
		`Client Pages ${Date.now()}-${Math.floor(Math.random() * 1e6)}`,
	);
	const today = todayInZurich();
	const ctx = await authedApiContext(page);
	try {
		// (a) Neuf lignes : validées, PDF rendu.
		const neuf = await ctx.post('/api/v1/invoices', {
			data: { contactId, date: today, dueDate: today, lines: lignes(9) },
		});
		expect(neuf.ok(), `création : ${neuf.status()}`).toBeTruthy();
		const neufId = (await neuf.json()).id;
		expect(await validerParLEcran(page, neufId)).toBe(200);
		await expect(page.getByTestId('invoice-validate-dialog')).toBeHidden();
		await pdfRendu(ctx, neufId);

		// (b) Une ligne plus haute qu'une page : le refus, visible dans le dialogue.
		const haute = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: today,
				dueDate: today,
				lines: [...lignes(1), commentaireHaut(45)],
			},
		});
		expect(haute.ok(), `création : ${haute.status()}`).toBeTruthy();
		const hauteId = (await haute.json()).id;
		expect(await validerParLEcran(page, hauteId)).toBe(400);
		const error = page.getByTestId('invoice-validate-error');
		await expect(error).toBeVisible();
		await expect(error).toContainText('La ligne 2 de cette facture (« Début »)');
		await expect(error).toContainText('elle demande 45 lignes imprimées, une page en offre 44');
		await expect(error).toContainText('La facture reste un brouillon.');

		const brouillon = await (await ctx.get(`/api/v1/invoices/${hauteId}`)).json();
		expect(brouillon.status).toBe('draft');
		expect(brouillon.invoiceNumber ?? null).toBeNull();
		expect(brouillon.journalEntryId ?? null).toBeNull();
		// #1496 — l'écran le dit aussi : la fiche reste un brouillon.
		await expect(page.getByTestId('invoice-detail').locator('h1 + p')).toHaveText('Brouillon');
		await expect(page.getByTestId('invoice-detail')).not.toContainText('Validée');
		await expect(page.getByTestId('invoice-validate-button')).toBeVisible();

		// (c) Le commentaire raccourci à une page, la validation passe et le PDF se rend.
		const modifie = await ctx.put(`/api/v1/invoices/${hauteId}`, {
			data: {
				contactId,
				date: today,
				dueDate: today,
				lines: [...lignes(1), commentaireHaut(44)],
				version: brouillon.version,
			},
		});
		expect(modifie.ok(), `modification : ${modifie.status()}`).toBeTruthy();
		expect(await validerParLEcran(page, hauteId)).toBe(200);
		await expect(page.getByTestId('invoice-validate-dialog')).toBeHidden();
		await pdfRendu(ctx, hauteId);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('une désignation de 200 caractères se valide par l’écran et son PDF se rend', async ({ page }) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const contactId = await createContactWithAddressViaApi(
		page,
		`Client Désignation ${Date.now()}-${Math.floor(Math.random() * 1e6)}`,
	);
	const today = todayInZurich();
	const ctx = await authedApiContext(page);
	try {
		const description = 'Entretien annuel de la chaudière et des radiateurs du bâtiment B, '
			.repeat(4)
			.slice(0, 200);
		const creation = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: today,
				dueDate: today,
				lines: [{ description, quantity: '1', unitPrice: '100.00', vatRate: '0' }],
			},
		});
		expect(creation.ok(), `création : ${creation.status()}`).toBeTruthy();
		const id = (await creation.json()).id;
		expect(await validerParLEcran(page, id)).toBe(200);
		await expect(page.getByTestId('invoice-validate-dialog')).toBeHidden();
		await pdfRendu(ctx, id);
	} finally {
		await disposeContextSafe(ctx);
	}
});
