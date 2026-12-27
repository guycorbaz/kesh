import fs from 'node:fs';
import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { ensurePrimaryBankAccountViaApi, todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type CodeTva, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 85-6b2 (AC-1, AC-2, AC-3, AC-6, AC-7) — la case « Autoliquidation par le preneur », côté
 * écran.
 *
 * Montage par l'API, sur celui de `invoice-vat-codes.spec.ts` (préréglage `with-company`) : jeu
 * suisse installé, inscription et année réglée en méthode effective, compte de TVA due désigné ;
 * le code à l'attribut retrouvé **par son attribut** (`codesDeRecette`, jamais par son nom), porté
 * par un article ; un client allemand avec numéro TVA créé par un `POST /api/v1/contacts` direct.
 *
 * 1. Brouillon à ce code pour ce client → case cochée « proposée » ; enregistré, la fiche dit
 *    « oui (proposée) » ; validé, « oui », et le `GET` rend `reverseCharge: true`.
 * 2. Second brouillon, case décochée → l'avertissement « la case n'est pas cochée » sur la fiche.
 * 3. Client suisse, case cochée à la main → l'avertissement « hors de l'Union européenne ».
 * 4. Dialogue d'un code TVA : case active (code à l'attribut), inactive (code imposable).
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé ; les PDF de la facture et de
 * l'avoir y sont aussi écrits, pour leurs captures (rendu de 85-6b1).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string, ext = 'png'): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.${ext}`) : testInfo.outputPath(`${name}.${ext}`);
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Le compte de TVA due désigné d'avant le cas, restauré à la fin. */
let tvaDueAvant: unknown = undefined;

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		if (tvaDueAvant !== undefined) {
			const actuels = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
			const put = await ctx.put('/api/v1/company/invoice-settings', {
				data: { ...actuels, defaultVatPayableAccountId: tvaDueAvant ?? null },
			});
			expect(put.ok(), `restauration du compte de TVA due désigné : ${put.status()}`).toBeTruthy();
			tvaDueAvant = undefined;
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

type Code = CodeTva & { code: string };

interface Montage {
	vente: Code;
	autoliquidation: Code;
	produit: Compte;
}

/** Inscription et année du jour en méthode effective, contre-prestations convenues. */
async function inscrire(ctx: APIRequestContext) {
	const annee = Number(todayInZurich().slice(0, 4));
	const r = await ctx.post('/api/v1/vat-settings/registrations', {
		data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
	});
	expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	const y = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
		data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
	});
	expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
}

async function monter(ctx: APIRequestContext, k: string): Promise<Montage> {
	await retirerInscriptions(ctx);
	const { vente, autoliquidation } = await codesDeRecette(ctx);
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	tvaDueAvant = reglages.defaultVatPayableAccountId ?? null;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: { ...reglages, defaultVatPayableAccountId: tvaDue.id },
	});
	expect(put.ok(), `compte de TVA due désigné : ${put.status()} ${await put.text()}`).toBeTruthy();
	const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Services à l’étranger', accountType: 'Revenue' });
	await inscrire(ctx);
	return { vente: vente as Code, autoliquidation: autoliquidation as Code, produit };
}

/** Un client créé par un `POST` direct (le helper des contacts ne crée que des contacts suisses). */
async function creerContact(ctx: APIRequestContext, nom: string, pays: string, vatNumber: string | null): Promise<number> {
	const r = await ctx.post('/api/v1/contacts', {
		data: {
			contactType: 'Entreprise',
			name: nom,
			isClient: true,
			isSupplier: false,
			addressStructured: { street: 'Hauptstrasse', building: '5', postalCode: '10115', city: 'Berlin', country: pays },
			vatNumber,
		},
	});
	expect(r.ok(), `contact : ${r.status()} ${await r.text()}`).toBeTruthy();
	return ((await r.json()) as { id: number }).id;
}

/** Un article de services, au code à l'attribut, taux 0. */
async function creerArticle(ctx: APIRequestContext, nom: string, m: Montage): Promise<void> {
	const r = await ctx.post('/api/v1/products', {
		data: {
			name: nom,
			unitPrice: '1200.00',
			vatRate: '0.00',
			defaultRevenueAccountId: m.produit.id,
			vatCodeId: m.autoliquidation.id,
			priceType: 'net',
		},
	});
	expect(r.ok(), `article : ${r.status()} ${await r.text()}`).toBeTruthy();
}

/** Une facture neuve pour le client nommé, une seule ligne : l'article. */
async function factureDeLArticle(page: Page, client: string, article: string) {
	await page.goto('/invoices/new');
	await page.locator('#invoice-contact').click();
	await page.locator('#invoice-contact').fill(client);
	await page.getByRole('option', { name: new RegExp(client) }).first().click();
	await page.getByRole('button', { name: /Depuis catalogue/ }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.getByPlaceholder(/Rechercher un produit/).fill(article);
	await page.getByRole('dialog').getByRole('button').filter({ hasText: article }).first().click();
	await page.getByTestId('invoice-line-remove-0').click();
}

async function enregistrer(page: Page): Promise<number> {
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	return Number(page.url().split('/').pop());
}

/** Écrit un PDF rendu par l'API dans le dossier des captures (pour sa capture, hors du test). */
async function ecrirePdf(ctx: APIRequestContext, url: string, fichier: string) {
	const r = await ctx.get(url);
	expect(r.ok(), `PDF ${url} : ${r.status()}`).toBeTruthy();
	fs.writeFileSync(fichier, await r.body());
}

test('code dédié, client allemand avec numéro : case proposée, fiche, validation, PDF et avoir', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const client = `Beratung Nord ${k}`;
	const article = `Conseil à distance ${k}`;
	const ctx = await authedApiContext(page);
	try {
		const m = await monter(ctx, k);
		await creerContact(ctx, client, 'DE', 'DE123456789');
		await creerArticle(ctx, article, m);
	} finally {
		await disposeContextSafe(ctx);
	}

	await factureDeLArticle(page, client, article);
	const caseRc = page.getByTestId('invoice-reverse-charge');
	await expect(caseRc).toBeChecked();
	await expect(page.getByTestId('invoice-reverse-charge-proposed')).toContainText('Proposée d’après le code et le client');
	await expect(page.getByTestId('invoice-reverse-charge-reset')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '01-formulaire-case-proposee'), fullPage: true });

	const id = await enregistrer(page);
	await expect(page.getByTestId('invoice-detail-reverse-charge')).toContainText('oui (proposée)');
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
	await expect(page.getByTestId('invoice-detail-reverse-charge-value')).toHaveText('oui');
	await page.screenshot({ path: capturePath(testInfo, '04-fiche-validee-oui'), fullPage: true });

	const relu = await authedApiContext(page);
	try {
		const facture = (await (await relu.get(`/api/v1/invoices/${id}`)).json()) as {
			reverseCharge: boolean | null;
			reverseChargeProposed?: boolean;
			date: string;
		};
		expect(facture.reverseCharge).toBe(true);
		// Facture validée : la proposition n'est pas rendue (85-6b1, AC-6).
		expect(facture).not.toHaveProperty('reverseChargeProposed');
		await ecrirePdf(relu, `/api/v1/invoices/${id}/pdf`, capturePath(testInfo, '07-facture-pdf-fr', 'pdf'));
		// L'avoir de la facture porte la mention (rendu de 85-6b1).
		const av = await relu.post('/api/v1/credit-notes', { data: { invoiceId: id, date: facture.date } });
		expect(av.ok(), `avoir : ${av.status()} ${await av.text()}`).toBeTruthy();
		const avoir = (await av.json()) as { id: number };
		await ecrirePdf(relu, `/api/v1/credit-notes/${avoir.id}/pdf`, capturePath(testInfo, '08-avoir-pdf-fr', 'pdf'));
	} finally {
		await disposeContextSafe(relu);
	}
});

test('second brouillon, case décochée : avertissement « la case n’est pas cochée » sur la fiche', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const client = `Software Süd ${k}`;
	const article = `Développement ${k}`;
	const ctx = await authedApiContext(page);
	try {
		const m = await monter(ctx, k);
		await creerContact(ctx, client, 'DE', 'DE987654321');
		await creerArticle(ctx, article, m);
	} finally {
		await disposeContextSafe(ctx);
	}

	await factureDeLArticle(page, client, article);
	const caseRc = page.getByTestId('invoice-reverse-charge');
	await expect(caseRc).toBeChecked();
	await caseRc.uncheck();
	await expect(caseRc).not.toBeChecked();
	await expect(page.getByTestId('invoice-reverse-charge-reset')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '02a-formulaire-case-decochee'), fullPage: true });
	await enregistrer(page);
	const bandeau = page.getByTestId('invoice-warnings');
	await expect(bandeau).toContainText('la case n’est pas cochée');
	await expect(page.getByTestId('invoice-detail-reverse-charge-value')).toHaveText('non');
	await page.screenshot({ path: capturePath(testInfo, '02b-avertissement-case-non-cochee'), fullPage: true });
});

test('client suisse, case cochée à la main : avertissement « hors de l’Union européenne »', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const client = `Fiduciaire Lac ${k}`;
	const article = `Mandat ${k}`;
	const ctx = await authedApiContext(page);
	try {
		const m = await monter(ctx, k);
		await creerContact(ctx, client, 'CH', 'CHE-109.322.551');
		await creerArticle(ctx, article, m);
	} finally {
		await disposeContextSafe(ctx);
	}

	await factureDeLArticle(page, client, article);
	const caseRc = page.getByTestId('invoice-reverse-charge');
	await expect(caseRc).not.toBeChecked();
	await expect(page.getByTestId('invoice-reverse-charge-proposed')).toHaveCount(0);
	await caseRc.check();
	await enregistrer(page);
	await expect(page.getByTestId('invoice-warnings')).toContainText('hors de l’Union européenne');
	await page.screenshot({ path: capturePath(testInfo, '03-avertissement-client-hors-ue'), fullPage: true });
});

test('dialogue d’un code TVA : case active pour le code à l’attribut, inactive pour un code imposable', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	const ctx = await authedApiContext(page);
	let codes: { vente: CodeTva; autoliquidation: CodeTva };
	try {
		codes = await codesDeRecette(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	const rc = codes.autoliquidation as Code;
	const vente = codes.vente as Code;
	await page.goto('/settings/vat-codes');
	await expect(page.getByTestId(`vat-codes-reverse-charge-${rc.code}`)).toContainText('Autoliquidation par le preneur');
	await expect(page.getByTestId(`vat-codes-reverse-charge-${vente.code}`)).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '05a-liste-des-codes'), fullPage: true });

	await page.getByTestId(`vat-codes-edit-${rc.code}`).click();
	const caseRc = page.getByTestId('vat-codes-field-reverse-charge');
	await expect(caseRc).toBeEnabled();
	await expect(caseRc).toBeChecked();
	await page.getByTestId('vat-codes-dialog').screenshot({ path: capturePath(testInfo, '05b-dialogue-case-active') });
	await page.keyboard.press('Escape');

	await page.getByTestId(`vat-codes-edit-${vente.code}`).click();
	await expect(page.getByTestId('vat-codes-field-reverse-charge')).toBeDisabled();
	await expect(page.getByTestId('vat-codes-reverse-charge-hint')).toContainText('220 et 221');
	await page.getByTestId('vat-codes-dialog').screenshot({ path: capturePath(testInfo, '06-dialogue-case-inactive') });
	await page.keyboard.press('Escape');
});
