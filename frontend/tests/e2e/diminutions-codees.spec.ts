import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type CodeTva, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 85-5 (AC-11, AC-13 « Écran ») — l'avoir et le solde d'une facture codée, côté écran.
 *
 * Montage par l'API (patron de `invoice-vat-codes.spec.ts`) : jeu suisse installé, code de vente
 * au taux normal retrouvé par genre et catégorie (jamais par son nom), compte de TVA due au rôle
 * `VatPayable` désigné, compte de produit propre au cas, inscription et année du jour en méthode
 * effective, facture codée validée par l'API.
 *
 * 1. Avoir : la phrase du dialogue (`invoice-credit-note-vat-note`), la fiche de l'avoir avec sa
 *    colonne *Code TVA* et le taux « 8,1 % », aucun bandeau (avoir codé).
 * 2. Avoir replié (compte de produit retypé en charge depuis la vente) : le bandeau
 *    `code_unusable` sur la fiche de l'avoir, puis plus rien après un rechargement.
 * 3. Solde : la phrase du dialogue pour l'escompte, absente pour les frais bancaires ; le détail du
 *    solde montre la TVA corrigée par code, « 8,1 % ».
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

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

/** Les réglages de facturation d'avant le cas, restaurés à la fin. */
let reglagesAvant: Record<string, unknown> | null = null;

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		if (reglagesAvant !== null) {
			const actuels = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
			const put = await ctx.put('/api/v1/company/invoice-settings', {
				data: {
					...actuels,
					defaultVatPayableAccountId: reglagesAvant.defaultVatPayableAccountId ?? null,
					defaultDiscountAccountId: reglagesAvant.defaultDiscountAccountId ?? null,
				},
			});
			expect(put.ok(), `restauration des réglages : ${put.status()}`).toBeTruthy();
			reglagesAvant = null;
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

interface Montage {
	vente: CodeTva;
	exportation: CodeTva;
	produit: Compte;
	client: number;
}

async function monter(ctx: APIRequestContext, k: string): Promise<Montage> {
	await retirerInscriptions(ctx);
	const { vente } = await codesDeRecette(ctx);
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { accountType: string })[];
	const charge = plan.find((a) => a.number === '4000')!;
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	reglagesAvant = reglages;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: { ...reglages, defaultVatPayableAccountId: tvaDue.id, defaultDiscountAccountId: charge.id },
	});
	expect(put.ok(), `réglages : ${put.status()} ${await put.text()}`).toBeTruthy();
	const produit = await creerCompte(ctx, { number: `35${k}`, name: 'Prestations', accountType: 'Revenue' });
	const annee = Number(todayInZurich().slice(0, 4));
	const r = await ctx.post('/api/v1/vat-settings/registrations', {
		data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
	});
	expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	const y = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
		data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
	});
	expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
	const c = await ctx.post('/api/v1/contacts', {
		data: {
			contactType: 'Entreprise',
			name: `Atelier Dubois ${k}`,
			isClient: true,
			isSupplier: false,
			addressStructured: { street: 'Marktgasse', building: '28', postalCode: '9400', city: 'Rorschach', country: 'CH' },
		},
	});
	expect(c.ok(), `contact : ${c.status()}`).toBeTruthy();
	const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as CodeTva[];
	const exportation = codes.find(
		(x) => x.active && (x.jurisdiction ?? 'CH') === 'CH' && x.kind === 'sale' && x.formBox === 220 && x.rateCategory === null,
	)!;
	expect(exportation, 'code d’exportation retrouvé par genre et chiffre').toBeTruthy();
	return { vente, exportation, produit, client: ((await c.json()) as { id: number }).id };
}

/**
 * Une facture codée validée par l'API ; rend son identifiant. Lignes : 100.— à 8,1 % (`vente`),
 * et/ou 50.— d'exportation (`exportation`).
 */
async function factureCodee(
	ctx: APIRequestContext,
	m: Montage,
	lignes: { vente: boolean; exportation: boolean } = { vente: true, exportation: false },
): Promise<number> {
	const today = todayInZurich();
	const cr = await ctx.post('/api/v1/invoices', {
		data: {
			contactId: m.client,
			date: today,
			dueDate: today,
			lines: [
				...(lignes.vente
					? [
							{
								description: 'Révision annuelle',
								quantity: '1',
								unitPrice: '100.00',
								vatRate: '8.1',
								vatCodeId: m.vente.id,
								revenueAccountId: m.produit.id,
							},
						]
					: []),
				...(lignes.exportation
					? [
							{
								description: 'Livraison à l’étranger',
								quantity: '1',
								unitPrice: '50.00',
								vatRate: '0',
								vatCodeId: m.exportation.id,
								revenueAccountId: m.produit.id,
							},
						]
					: []),
			],
		},
	});
	expect(cr.ok(), `facture : ${cr.status()} ${await cr.text()}`).toBeTruthy();
	const id = ((await cr.json()) as { id: number }).id;
	const v = await ctx.post(`/api/v1/invoices/${id}/validate`, { data: {} });
	expect(v.ok(), `validation : ${v.status()} ${await v.text()}`).toBeTruthy();
	return id;
}

test('avoir d’une facture codée : la phrase du dialogue, le code et le taux sur la fiche', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id: number;
	try {
		const m = await monter(ctx, '51');
		// Revue de code P1 (L8) : une facture à deux codes (vente imposable, exportation).
		id = await factureCodee(ctx, m, { vente: true, exportation: true });
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('invoice-credit-note-button').click();
	const phrase = page.getByTestId('invoice-credit-note-vat-note');
	await expect(phrase).toContainText('reprend la vente à l’identique');
	await page.screenshot({ path: capturePath(testInfo, '01-avoir-dialogue'), fullPage: true });
	await page.getByTestId('invoice-credit-note-confirm').click();
	await expect(page).toHaveURL(/\/credit-notes\/\d+$/);
	await expect(page.getByTestId('credit-note-line-vat-rate-0')).toHaveText('8,1 %');
	await expect(page.getByTestId('credit-note-line-vat-code-0')).not.toHaveText('—');
	await expect(page.getByTestId('credit-note-line-vat-rate-1')).toHaveText('0 %');
	await expect(page.getByTestId('credit-note-line-vat-code-1')).not.toHaveText('—');
	await expect(page.getByTestId('invoice-warnings')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '02-avoir-code-fiche'), fullPage: true });
});

test('avoir replié : le bandeau sur la fiche de l’avoir, effacé par un rechargement', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id: number;
	try {
		const m = await monter(ctx, '52');
		id = await factureCodee(ctx, m);
		// Le compte de produit devient une charge depuis la vente : le code de vente au débit
		// d'une charge est refusé par l'Epic 81, l'avoir se replie.
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & {
			name: string;
			role: string | null;
			postable: boolean;
			version: number;
		})[];
		const p = plan.find((a) => a.id === m.produit.id)!;
		const r = await ctx.put(`/api/v1/accounts/${p.id}`, {
			data: {
				name: p.name,
				accountType: 'Expense',
				role: p.role,
				postable: p.postable,
				version: p.version,
				confirmAccountRetype: true,
			},
		});
		expect(r.ok(), `retypage : ${r.status()} ${await r.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('invoice-credit-note-button').click();
	await page.getByTestId('invoice-credit-note-confirm').click();
	await expect(page).toHaveURL(/\/credit-notes\/\d+$/);
	const bandeau = page.getByTestId('invoice-warnings');
	await expect(bandeau).toContainText('devenu un compte de charge');
	await expect(bandeau).not.toContainText('VAT_');
	await page.screenshot({ path: capturePath(testInfo, '03-avoir-replie-bandeau'), fullPage: true });
	await page.reload();
	await expect(page.getByTestId('credit-note-line-vat-rate-0')).toBeVisible();
	await expect(page.getByTestId('invoice-warnings')).toHaveCount(0);
});

test('solde par escompte d’une facture codée : la phrase et la TVA corrigée par code', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id: number;
	try {
		const m = await monter(ctx, '53');
		id = await factureCodee(ctx, m);
		const inv = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { version: number };
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		const caisse = plan.find((a) => a.number === '1000')!;
		const s = await ctx.post(`/api/v1/invoices/${id}/settlements`, {
			data: {
				settlementType: 'internal_account',
				accountId: caisse.id,
				amount: '90.00',
				settledOn: todayInZurich(),
				version: inv.version,
			},
		});
		expect(s.ok(), `règlement : ${s.status()} ${await s.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('write-off-open').click();
	await page.getByTestId('write-off-nature-bank_fees').check();
	await expect(page.getByTestId('write-off-vat-note')).toHaveCount(0);
	await page.getByTestId('write-off-nature-discount').check();
	await expect(page.getByTestId('write-off-vat-note')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '04-solde-dialogue'), fullPage: true });
	await page.getByTestId('write-off-confirm').click();
	const part = page.getByTestId('invoice-settlement-vat-share');
	await expect(part).toBeVisible();
	// Revue de code P1 (L1) : le taux, une fois, dans le libellé du code.
	await expect(page.getByTestId('invoice-settlement-vat-share-code')).toContainText('8,1 %');
	await expect(page.getByTestId('invoice-settlement-vat-share-amount')).toContainText('1.36');
	await page.screenshot({ path: capturePath(testInfo, '05-solde-tva-par-code'), fullPage: true });
});

// Revue de code P1 (L8) — le bandeau d'un solde sur la fiche de la facture : une exportation soldée
// en escompte sur un compte de charge (`untaxed_part`, la base ne peut pas s'y écrire codée).
test('solde d’une exportation sur un compte de charge : le bandeau sur la fiche de la facture', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id: number;
	try {
		const m = await monter(ctx, '54');
		id = await factureCodee(ctx, m, { vente: false, exportation: true });
		const inv = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { version: number };
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		const caisse = plan.find((a) => a.number === '1000')!;
		const s = await ctx.post(`/api/v1/invoices/${id}/settlements`, {
			data: {
				settlementType: 'internal_account',
				accountId: caisse.id,
				amount: '40.00',
				settledOn: todayInZurich(),
				version: inv.version,
			},
		});
		expect(s.ok(), `règlement : ${s.status()} ${await s.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('write-off-open').click();
	await page.getByTestId('write-off-nature-discount').check();
	await page.getByTestId('write-off-confirm').click();
	const bandeau = page.getByTestId('invoice-warnings');
	await expect(bandeau).toContainText('compte de charge');
	await expect(bandeau).not.toContainText('VAT_');
	await page.screenshot({ path: capturePath(testInfo, '06-solde-bandeau'), fullPage: true });
});
