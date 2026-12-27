import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { ensurePrimaryBankAccountViaApi, todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type CodeTva, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 85-4b (AC-17) — les factures client codées, côté écran.
 *
 * Montage par l'API, sur celui de `journal-entry-vat-codes.spec.ts` (préréglage `with-company`) :
 * jeu suisse installé, codes retrouvés par genre et chiffre (`codesDeRecette`, jamais par leur nom),
 * compte de TVA due au rôle `VatPayable` désigné, comptes de produit, inscription et année réglée en
 * méthode effective.
 *
 * 1. Client à adresse étrangère sans numéro TVA (aucun avertissement de pays) : ligne libre dont la
 *    proposition du compte (8,1 %) n'est pas appliquée à un taux de 2,6 %, puis dont l'utilisateur
 *    **choisit** le code d'exportation (chiffre 220, sans catégorie) ; ligne d'un article codé →
 *    « Selon l'article » ; pied par taux ; enregistrement, fiche, validation, écriture codée (deux
 *    codes).
 * 2. Ligne sans proposition possible (article sans code, comptes sans défaut) → validation refusée,
 *    le dialogue nomme la ligne, « Modifier la facture » ouvre l'édition.
 * 3. Client à pays étranger avec numéro TVA, ligne imposable → avertissement de pays sur la fiche ;
 *    validée : pays et numéro TVA figés affichés.
 * 4. Société non inscrite → ni colonne ni code, pied présent (« Total » seul à 0 %, Net/TVA/Brut à
 *    8,1 %).
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé ; les `figure-*` (données
 * synthétiques sans « E2E ») sont celles du manuel utilisateur.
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

interface Montage {
	vente: CodeTva;
	exportation: CodeTva;
	produit: Compte;
	sansCode: Compte;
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

/** Le montage commun : codes, comptes, compte de TVA due au rôle désigné. */
async function monter(ctx: APIRequestContext, k: string): Promise<Montage> {
	await retirerInscriptions(ctx);
	const { vente } = await codesDeRecette(ctx);
	const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as (CodeTva & { code: string })[];
	const exportation = codes.find(
		(c) => c.active && (c.jurisdiction ?? 'CH') === 'CH' && c.kind === 'sale' && c.formBox === 220 && c.rateCategory === null,
	)!;
	expect(exportation, 'code d’exportation retrouvé par genre et chiffre').toBeTruthy();
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	tvaDueAvant = reglages.defaultVatPayableAccountId ?? null;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: { ...reglages, defaultVatPayableAccountId: tvaDue.id },
	});
	expect(put.ok(), `compte de TVA due désigné : ${put.status()} ${await put.text()}`).toBeTruthy();
	const produit = await creerCompte(ctx, {
		number: `36${k}`,
		name: 'Ventes de services',
		accountType: 'Revenue',
		defaultVatCodeId: vente.id,
	});
	const sansCode = await creerCompte(ctx, { number: `37${k}`, name: 'Ventes diverses', accountType: 'Revenue' });
	return { vente, exportation, produit, sansCode };
}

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

async function creerArticle(
	ctx: APIRequestContext,
	nom: string,
	vatCodeId: number | null,
	compte: Compte,
): Promise<void> {
	const r = await ctx.post('/api/v1/products', {
		data: {
			name: nom,
			unitPrice: '100.00',
			vatRate: '8.10',
			defaultRevenueAccountId: compte.id,
			vatCodeId,
			priceType: 'net',
		},
	});
	expect(r.ok(), `article : ${r.status()} ${await r.text()}`).toBeTruthy();
}

/** Ouvre une facture neuve pour le client nommé. */
async function nouvelleFacture(page: Page, client: string) {
	await page.goto('/invoices/new');
	await page.locator('#invoice-contact').click();
	await page.locator('#invoice-contact').fill(client);
	await page.getByRole('option', { name: new RegExp(client) }).first().click();
}

const rangee = (page: Page, i: number) => page.locator('[data-testid="invoice-lines-table"] > tbody > tr').nth(i);
const champCode = (page: Page, i: number) => page.getByTestId(`invoice-line-${i}-vat-code`);

/** Remplit description, quantité et prix de la ligne `i`. */
async function remplirLigne(page: Page, i: number, description: string, prix: string) {
	const champs = rangee(page, i).locator('input');
	await champs.nth(0).fill(description);
	await champs.nth(1).fill('1');
	await champs.nth(2).fill(prix);
}

/** Choisit le compte de produit de la ligne `i` (champ à liste qui n'est pas le sélecteur de code). */
async function compteDeLigne(page: Page, i: number, compte: Compte) {
	const champ = rangee(page, i).locator('input[aria-autocomplete="list"]:not([role="combobox"])');
	await champ.click();
	await champ.fill(compte.number);
	await page.getByRole('option').filter({ hasText: compte.number }).first().click();
}

/** Ajoute une ligne depuis le catalogue. */
async function depuisCatalogue(page: Page, article: string) {
	await page.getByRole('button', { name: /Depuis catalogue/ }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.getByPlaceholder(/Rechercher un produit/).fill(article);
	await page.getByRole('dialog').getByRole('button').filter({ hasText: article }).first().click();
}

/** Enregistre, et rend l'identifiant de la facture (la page passe à la fiche). */
async function enregistrer(page: Page): Promise<number> {
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	return Number(page.url().split('/').pop());
}

test('facture codée : proposition, code choisi, non appliqué, pied, validation, écriture codée', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const client = `Atelier Nord ${k}`;
	const article = `Conseil ${k}`;
	const ctx = await authedApiContext(page);
	let m: Montage;
	try {
		m = await monter(ctx, k);
		await inscrire(ctx);
		await creerContact(ctx, client, 'DE', null);
		await creerArticle(ctx, article, m.vente.id, m.produit);
	} finally {
		await disposeContextSafe(ctx);
	}

	await nouvelleFacture(page, client);
	// Ligne 1 : libre, au taux de 2,6 % ; le compte de produit propose son code (8,1 %) : non appliqué.
	await remplirLigne(page, 0, 'Livraison à l’étranger', '200.00');
	await rangee(page, 0).getByTestId('invoice-line-vat-rate').selectOption('2.60');
	await compteDeLigne(page, 0, m.produit);
	const nonApplique = page.getByTestId('invoice-line-vat-proposal-not-applied-0');
	await expect(nonApplique).toContainText('8,1 %');
	await expect(nonApplique).toContainText('non appliqué');
	await expect(champCode(page, 0)).toHaveValue('Aucune');
	await page.screenshot({ path: capturePath(testInfo, '01-proposition-non-appliquee'), fullPage: true });
	// L'utilisateur choisit un code de vente non soumise (chiffre 220, sans catégorie : exportation ou
	// prestation exonérée, qui partagent le chiffre ; jamais choisi par son nom), autre que celui du
	// compte — la légende du manuel le dit (revue P1, L4).
	await champCode(page, 0).click();
	await champCode(page, 0).fill('220');
	await page.getByTestId(`invoice-line-0-vat-code-option-${(m.exportation as CodeTva & { code: string }).code}`).click();
	await expect(nonApplique).toHaveCount(0);
	// Ligne 2 : depuis l'article codé → « Selon l'article ».
	await depuisCatalogue(page, article);
	await expect(champCode(page, 1)).toHaveValue(/^Selon l’article : .*8,1\s%/);
	// Le pied : Net 300, TVA 8,1 % = 8.10, Brut 308.10.
	await expect(page.getByTestId('invoices-footer-net')).toContainText('300.00');
	await expect(page.getByTestId('invoices-footer-vat-8.10')).toContainText('TVA 8,1 %');
	await expect(page.getByTestId('invoices-footer-vat-8.10')).toContainText('8.10');
	await expect(page.getByTestId('invoices-footer-gross')).toContainText('308.10');
	await page.screenshot({ path: capturePath(testInfo, '02-saisie-codes-et-pied'), fullPage: true });
	await page.getByTestId('invoice-fields').screenshot({ path: capturePath(testInfo, 'figure-facture-codes-tva') });

	const id = await enregistrer(page);
	await expect(page.getByTestId('invoice-line-vat-code-0')).toContainText((m.exportation as CodeTva & { code: string }).code);
	await expect(page.getByTestId('invoices-footer-total')).toBeVisible();
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '03-fiche-validee'), fullPage: true });

	// L'écriture porte les deux codes (celui choisi n'a pas été remplacé par celui du compte).
	const relu = await authedApiContext(page);
	try {
		const facture = (await (await relu.get(`/api/v1/invoices/${id}`)).json()) as {
			journalEntryId: number;
			lines: { vatCodeId: number | null }[];
		};
		expect(facture.lines.map((l) => l.vatCodeId)).toEqual([m.exportation.id, m.vente.id]);
		const ecriture = (await (await relu.get(`/api/v1/journal-entries/${facture.journalEntryId}`)).json()) as {
			lines: { vat?: { codeId: number } | null }[];
		};
		const codes = new Set(ecriture.lines.filter((l) => l.vat).map((l) => l.vat!.codeId));
		expect([...codes].sort()).toEqual([m.exportation.id, m.vente.id].sort());
	} finally {
		await disposeContextSafe(relu);
	}
});

test('ligne sans proposition possible : validation refusée, la ligne nommée, « Modifier la facture »', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const client = `Boutique Sud ${k}`;
	const article = `Service libre ${k}`;
	const ctx = await authedApiContext(page);
	let m: Montage;
	let produitAvant: unknown = null;
	try {
		m = await monter(ctx, k);
		// Le compte de produit des réglages, lui non plus, ne porte pas de code par défaut.
		const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
		produitAvant = reglages.defaultRevenueAccountId ?? null;
		const r = await ctx.put('/api/v1/company/invoice-settings', {
			data: { ...reglages, defaultRevenueAccountId: m.sansCode.id },
		});
		expect(r.ok(), `compte de produit désigné : ${r.status()} ${await r.text()}`).toBeTruthy();
		await inscrire(ctx);
		await creerContact(ctx, client, 'CH', null);
		await creerArticle(ctx, article, null, m.sansCode);
	} finally {
		await disposeContextSafe(ctx);
	}
	const remettre = async () => {
		const c = await authedApiContext(page);
		try {
			const reglages = (await (await c.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
			const r = await c.put('/api/v1/company/invoice-settings', {
				data: { ...reglages, defaultRevenueAccountId: produitAvant },
			});
			expect(r.ok(), `restauration du compte de produit désigné : ${r.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(c);
		}
	};
	try {
		await nouvelleFacture(page, client);
		// La ligne vide initiale est retirée : seule la ligne de l'article reste.
		await depuisCatalogue(page, article);
		await page.getByTestId('invoice-line-remove-0').click();
		await expect(champCode(page, 0)).toHaveValue('Aucune');
		const id = await enregistrer(page);
		await page.getByTestId('invoice-validate-button').click();
		await page.getByTestId('invoice-validate-confirm').click();
		const ligne = page.getByTestId('invoice-validate-missing-code-1');
		await expect(ligne).toContainText('Ligne 1');
		await expect(ligne).toContainText(article);
		await page.screenshot({ path: capturePath(testInfo, '04-refus-code-requis'), fullPage: true });
		await page.getByTestId('invoice-validate-dialog').screenshot({ path: capturePath(testInfo, 'figure-facture-code-requis') });
		await page.getByTestId('invoice-validate-edit').click();
		await expect(page).toHaveURL(new RegExp(`/invoices/${id}/edit$`));
	} finally {
		await remettre();
	}
});

test('client étranger avec numéro TVA, ligne imposable : avertissement de pays ; validée, pays et numéro figés', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const client = `Handel Ost ${k}`;
	const article = `Abonnement ${k}`;
	const ctx = await authedApiContext(page);
	try {
		const m = await monter(ctx, k);
		await inscrire(ctx);
		await creerContact(ctx, client, 'DE', 'DE123456789');
		await creerArticle(ctx, article, m.vente.id, m.produit);
	} finally {
		await disposeContextSafe(ctx);
	}

	await nouvelleFacture(page, client);
	await depuisCatalogue(page, article);
	await page.getByTestId('invoice-line-remove-0').click();
	await expect(champCode(page, 0)).toHaveValue(/^Selon l’article/);
	await enregistrer(page);
	const bandeau = page.getByTestId('invoice-warnings');
	await expect(bandeau).toContainText('Ligne 1');
	await expect(bandeau).toContainText('DE');
	await page.screenshot({ path: capturePath(testInfo, '05-avertissement-pays'), fullPage: true });
	await bandeau.screenshot({ path: capturePath(testInfo, 'figure-facture-avertissement-pays') });

	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
	await expect(page.getByTestId('invoice-detail-supply-country')).toHaveText('DE');
	await expect(page.getByTestId('invoice-detail-customer-vat-number')).toHaveText('DE123456789');
	await page.screenshot({ path: capturePath(testInfo, '06-fiche-validee-pays-et-numero'), fullPage: true });
});

test('société non inscrite : ni colonne ni code, le pied présent', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const client = `Client sans TVA ${k}`;
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		await creerContact(ctx, client, 'CH', null);
	} finally {
		await disposeContextSafe(ctx);
	}

	await nouvelleFacture(page, client);
	await remplirLigne(page, 0, 'Prestation', '100.00');
	await rangee(page, 0).getByTestId('invoice-line-vat-rate').selectOption('0.00');
	await expect(champCode(page, 0)).toHaveCount(0);
	await expect(page.locator('[data-testid="invoice-lines-table"] thead th')).toHaveCount(7);
	// Sans taux positif ni arrondi : « Total » seul.
	await expect(page.getByTestId('invoices-footer-total')).toContainText('Total');
	await expect(page.getByTestId('invoices-footer-net')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '07-non-inscrite-total-seul'), fullPage: true });
	// Avec un taux positif : Net, TVA, Brut.
	await rangee(page, 0).getByTestId('invoice-line-vat-rate').selectOption('8.10');
	await expect(page.getByTestId('invoices-footer-net')).toContainText('100.00');
	await expect(page.getByTestId('invoices-footer-vat-8.10')).toContainText('TVA 8,1 %');
	await expect(page.getByTestId('invoices-footer-gross')).toContainText('108.10');
	await expect(champCode(page, 0)).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '08-non-inscrite-taux-positif'), fullPage: true });
});

test('captures : article codé, contact avec numéro TVA, réglage du type de prix', async ({ page }, testInfo) => {
	test.setTimeout(120_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let m: Montage;
	try {
		m = await monter(ctx, k);
		await inscrire(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}

	// Article : panneau ouvert, la liste visible ; le code posé met le taux en lecture.
	await page.goto('/products');
	await page.getByRole('button', { name: /Nouveau produit/ }).click();
	const panneau = page.getByTestId('product-form-panel');
	await expect(panneau).toBeVisible();
	await expect(page.locator('#form-name')).toBeFocused();
	await page.fill('#form-name', 'Révision annuelle');
	await page.fill('#form-price', '480.00');
	const code = page.getByTestId('product-form-vat-code');
	await code.click();
	await code.fill('303');
	await page.getByTestId(`product-form-vat-code-option-${(m.vente as CodeTva & { code: string }).code}`).click();
	await expect(page.getByTestId('product-form-vat-rate-from-code')).toHaveValue('8,1 %');
	await expect(page.getByTestId('product-form-price-type')).toHaveText('Prix saisis hors taxe (HT)');
	await page.screenshot({ path: capturePath(testInfo, '09-article-panneau'), fullPage: true });
	await page.screenshot({ path: capturePath(testInfo, 'figure-produit-nouveau') });
	await page.keyboard.press('Escape');
	await expect(panneau).toHaveCount(0);

	// Contact : panneau ouvert, numéro TVA, la liste visible derrière.
	await page.goto('/contacts');
	await page.getByRole('button', { name: /Nouveau contact/ }).click();
	await expect(page.getByTestId('contact-form-panel')).toBeVisible();
	await page.fill('#form-name', 'Studio Lumière Sàrl');
	await page.fill('#form-ide', 'CHE-109.322.551');
	await page.fill('#form-vat-number', 'CHE-109.322.551 TVA');
	await page.screenshot({ path: capturePath(testInfo, '10-contact-panneau'), fullPage: true });
	// La figure : le panneau entier, titre et champ *Numéro TVA* compris (revue P1, L4) — en page
	// entière découpée sur le panneau, pour que l'en-tête collant ne le recouvre pas.
	await page.evaluate(() => window.scrollTo(0, 0));
	const cadre = await page.getByTestId('contact-form-panel').boundingBox();
	expect(cadre, 'panneau du contact mesuré').toBeTruthy();
	await page.screenshot({ path: capturePath(testInfo, 'figure-contact-nouveau'), fullPage: true, clip: cadre! });
	// Échap ferme le panneau sans rien enregistrer (charte, TE5).
	await page.keyboard.press('Escape');
	await expect(page.getByTestId('contact-form-panel')).toHaveCount(0);

	// Réglage du type de prix des articles neufs : texte seul.
	await page.goto('/settings/invoicing');
	const type = page.getByTestId('settings-price-type');
	await expect(type).toHaveText('Prix saisis hors taxe (HT)');
	await type.scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '11-reglage-type-de-prix'), fullPage: true });
	await type.locator('xpath=ancestor::section[1]').screenshot({ path: capturePath(testInfo, 'figure-reglage-type-de-prix') });
});
