/**
 * Story 86-4b (AC-1, AC-7) — la facture fournisseur d'une année en TDFN (contre-prestations
 * convenues), par l'écran : l'avis `purchase`, les totaux sans part déductible (« TVA facturée
 * (informative) », « Charge (brut) »), la validation, la fiche sans part déductible, l'écriture sans
 * impôt préalable ; puis la même pièce en année effective (sonde négative) : la part déductible
 * visible, aucun avis.
 *
 * Montage par l'API (celui de `supplier-invoice-vat-codes.spec.ts`) : préréglage `with-company`,
 * jeu suisse, fournisseur, compte de charge sans code par défaut, inscription et année réglée.
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */
import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type Compte } from './helpers/vat-form-fixtures';

const ANNEE = 2026;
const DATE = '2026-07-10';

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

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

interface Decor {
	fournisseur: number;
	charge: Compte;
}

/** Jeu suisse, comptes de rôle, fournisseur, compte de charge sans défaut ; l'année à la méthode donnée. */
async function decor(ctx: APIRequestContext, k: string, method: 'net_tax_rate' | 'effective'): Promise<Decor> {
	await retirerInscriptions(ctx);
	await codesDeRecette(ctx);
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	const settings = await (await ctx.get('/api/v1/company/invoice-settings')).json();
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: {
			...settings,
			defaultPayableAccountId: settings.defaultPayableAccountId ?? plan.find((a) => a.number === '2000')!.id,
			defaultVatRecoverableAccountId: prealable.id,
			defaultVatPayableAccountId: tvaDue.id,
		},
	});
	expect(put.ok(), `réglages de facturation : ${put.status()} ${await put.text()}`).toBeTruthy();
	const charge = await creerCompte(ctx, { number: `48${k}`, name: 'Fournitures de bureau', accountType: 'Expense' });
	const f = await ctx.post('/api/v1/contacts', {
		data: { contactType: 'Entreprise', name: `Papeterie ${k}`, isClient: false, isSupplier: true },
	});
	expect(f.ok(), `fournisseur : ${f.status()}`).toBeTruthy();
	const r = await ctx.post('/api/v1/vat-settings/registrations', {
		data: { registeredFrom: `${ANNEE - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
	});
	expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	const y = await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
		data: { method, periodicity: method === 'effective' ? 'quarterly' : 'half_yearly', consideration: 'agreed', pricesIncludeVat: false },
	});
	expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
	return { fournisseur: ((await f.json()) as { id: number }).id, charge };
}

/**
 * Revue de code P1 (temps A, LOW-2) : l'en-tête collant (`sticky`) se fige le temps de la capture,
 * comme dans `supplier-invoice-vat-codes.spec.ts` ; la page entière, avis de méthode compris.
 */
const SANS_COLLANT = '.sticky { position: static !important; }';

const ligne = (page: Page, i: number) => page.getByTestId('supplier-invoice-line').nth(i);

/** En-tête et une ligne de 100.— HT à 8,1 %, sans code. */
async function saisir(page: Page, d: Decor) {
	await page.goto('/supplier-invoices/new');
	await page.getByTestId('supplier-invoice-supplier').selectOption(String(d.fournisseur));
	await page.getByTestId('supplier-invoice-date').fill(DATE);
	const l = ligne(page, 0);
	await l.getByTestId('supplier-invoice-line-desc').fill('Papier et toner');
	await l.getByTestId('supplier-invoice-line-unit-price').fill('100.00');
	await l.getByTestId('supplier-invoice-line-account').selectOption(String(d.charge.id));
	await l.getByTestId('supplier-invoice-line-vat').selectOption('8.10');
	await expect(page.getByTestId('supplier-total-gross')).toContainText('108.10');
}

async function enregistrerEtValider(page: Page): Promise<number> {
	await page.getByTestId('supplier-invoice-submit').click();
	await expect(page).toHaveURL(/\/supplier-invoices\/\d+$/);
	const id = Number(new URL(page.url()).pathname.split('/').pop());
	await page.getByTestId('supplier-invoice-validate').click();
	await page.getByTestId('supplier-invoice-validate-confirm').click();
	await expect(page.getByTestId('supplier-invoice-status')).toHaveText('Validée');
	return id;
}

type LigneEcriture = { accountId: number; debit: string; credit: string; vat?: { role: string } };

async function ecriture(ctx: APIRequestContext, id: number): Promise<LigneEcriture[]> {
	const f = (await (await ctx.get(`/api/v1/supplier-invoices/${id}`)).json()) as { purchaseJournalEntryId: number | null };
	expect(f.purchaseJournalEntryId, 'écriture d’achat').not.toBeNull();
	return ((await (await ctx.get(`/api/v1/journal-entries/${f.purchaseJournalEntryId}`)).json()) as { lines: LigneEcriture[] }).lines;
}

test('année en TDFN : avis, totaux et fiche sans part déductible, écriture sans impôt préalable', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let d: Decor;
	try {
		d = await decor(ctx, k, 'net_tax_rate');
	} finally {
		await disposeContextSafe(ctx);
	}
	await saisir(page, d);
	await expect(page.getByTestId('vat-method-notice-purchase')).toBeVisible();
	await expect(page.getByTestId('supplier-total-deductible')).toHaveCount(0);
	await expect(page.getByTestId('supplier-total-non-deductible')).toHaveCount(0);
	await expect(page.getByTestId('supplier-total-vat')).toContainText('TVA facturée (informative)');
	await expect(page.getByTestId('supplier-invoice-sum-ttc')).toContainText('Charge (brut)');
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({ path: capturePath(testInfo, '11-facture-fournisseur-tdfn'), fullPage: true, style: SANS_COLLANT });

	const id = await enregistrerEtValider(page);
	await expect(page.getByTestId('supplier-total-deductible')).toHaveCount(0);
	await expect(page.getByTestId('supplier-total-gross')).toContainText('108.10');
	await expect(page.getByTestId('supplier-invoice-detail-lines')).toContainText('Charge (brut)');
	await page.screenshot({ path: capturePath(testInfo, '12-fiche-fournisseur-tdfn'), fullPage: true });

	const relu = await authedApiContext(page);
	try {
		const lignes = await ecriture(relu, id);
		// Aucun impôt préalable : aucune ligne `tax`, la charge au brut.
		expect(lignes.some((l) => l.vat?.role === 'tax')).toBe(false);
		const charge = lignes.find((l) => l.accountId === d.charge.id)!;
		expect(Number(charge.debit)).toBeCloseTo(108.1, 2);
	} finally {
		await disposeContextSafe(relu);
	}
});

test('sonde négative — année effective : part déductible visible, aucun avis', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let d: Decor;
	try {
		d = await decor(ctx, k, 'effective');
	} finally {
		await disposeContextSafe(ctx);
	}
	await saisir(page, d);
	await expect(page.getByTestId('supplier-total-deductible')).toBeVisible();
	await expect(page.getByTestId('vat-method-notice-purchase')).toHaveCount(0);
	await expect(page.getByTestId('supplier-invoice-sum-ttc')).not.toContainText('Charge (brut)');
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({ path: capturePath(testInfo, '13-facture-fournisseur-effective'), fullPage: true, style: SANS_COLLANT });
});
