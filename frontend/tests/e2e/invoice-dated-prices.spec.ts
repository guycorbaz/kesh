import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	addPriceViaApi,
	archiveProductViaApi,
	createContactWithAddressViaApi,
	createFiscalYearViaApi,
	createProductViaApi,
	ensurePrimaryBankAccountViaApi,
	todayInZurich,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

/**
 * Tests E2E — Story 70-1b-2 (#1832) : la ligne de facture reprise du catalogue prend le prix en
 * vigueur à la date de la facture ; changer la date ne change aucun prix ; une facture émise ou un
 * brouillon garde ses prix. Dates relatives au jour (J = `todayInZurich()`).
 * Articles et prix créés par l'API (indépendants de l'écran de la 70-1b-1) ; montants factices.
 *
 * Story 70-1b-3 : le troisième test joue le bouton « Prix du catalogue à cette date » (E2).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const suffix = () => `${Date.now()}-${Math.floor(Math.random() * 1e6)}`;

/** `AAAA-MM-JJ` -> `JJ.MM.AAAA`. */
const suisse = (iso: string) => iso.split('-').reverse().join('.');

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Le dialogue du sélecteur d'articles, ouvert par « Depuis catalogue ». */
async function ouvrirLeSelecteur(page: Page) {
	await page.getByRole('button', { name: /Depuis catalogue/ }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
}

/** L'entrée du sélecteur pour l'article `nom`. */
const entree = (page: Page, nom: string) =>
	page.getByRole('dialog').getByRole('button').filter({ hasText: nom }).first();

/** Le bouton de suppression de la ligne `n` (0 = première) : le dernier bouton de sa rangée. */
const supprimerLaLigne = (page: Page, n: number) =>
	page.locator('[data-testid="invoice-lines-table"] tbody tr').nth(n).locator('button').last();

/** Le bouton d'enregistrement du formulaire. */
const enregistrer = (page: Page) => page.getByTestId('create-invoice-button');

/** Le champ « prix » de la ligne `n` (0 = première) du formulaire de facture. */
const prixDeLaLigne = (page: Page, n: number) =>
	page
		.locator('[data-testid="invoice-lines-table"] tbody tr')
		.nth(n)
		.locator('input[inputmode="decimal"]')
		.nth(1);

/** Choisit le client, fixe la date de la facture. */
async function commencerUneFacture(page: Page, client: string, date: string) {
	await page.goto('/invoices/new');
	await page.locator('#invoice-contact').click();
	await page.locator('#invoice-contact').fill(client);
	await page.getByRole('option', { name: new RegExp(client) }).first().click();
	await page.locator('#invoice-date').fill(date);
}

/**
 * Une facture neuve par l'écran : une ligne reprise du catalogue (le prix de `date`), la ligne libre
 * d'origine retirée, enregistrée. Rend l'id de la facture.
 */
async function creerUneFactureParLEcran(
	page: Page,
	client: string,
	date: string,
	article: string,
	prixAttendu: string,
): Promise<number> {
	await commencerUneFacture(page, client, date);
	await ouvrirLeSelecteur(page);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue(prixAttendu);
	await supprimerLaLigne(page, 0).click();
	await expect(page.locator('[data-testid="invoice-lines-table"] tbody tr')).toHaveCount(1);
	await enregistrer(page).click();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	return Number(page.url().split('/').pop());
}

test('une facture émise et un brouillon gardent leurs prix quand le prix de l’article change', async ({
	page,
}) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const J = todayInZurich();
	const D = ajouterJoursIso(J, 20);
	const V = ajouterJoursIso(J, 10);
	const D1 = ajouterJoursIso(D, 1);
	await createFiscalYearViaApi(page, D.slice(0, 4), { tolerateExisting: true });
	await createFiscalYearViaApi(page, D1.slice(0, 4), { tolerateExisting: true });

	const client = `Client prix ${suffix()}`;
	await createContactWithAddressViaApi(page, client);
	const article = `Loyer émis ${suffix()}`;
	const produitId = await createProductViaApi(page, article, '1000.00');

	// Une facture à valider et un brouillon, datés de D, montés depuis l'article avant l'ajout du prix.
	const validee = await creerUneFactureParLEcran(page, client, D, article, '1000.00');
	const brouillon = await creerUneFactureParLEcran(page, client, D, article, '1000.00');
	const ctx = await authedApiContext(page);
	try {
		const v = await ctx.post(`/api/v1/invoices/${validee}/validate`);
		expect(v.ok(), `validation : ${v.status()} ${await v.text()}`).toBeTruthy();

		// Un prix de 1200.00 ajouté à V, indépendant de l'écran.
		await addPriceViaApi(page, produitId, V, '1200.00');

		// Non-vacuité : à D, l'article rend désormais 1200.00.
		const lu = await ctx.get(`/api/v1/products/${produitId}?priceDate=${D}`);
		expect(Number(((await lu.json()) as { unitPrice: string }).unitPrice)).toBe(1200);
	} finally {
		await disposeContextSafe(ctx);
	}

	// La facture validée garde 1’000.00 (cellule du prix de la ligne, non les totaux).
	await page.goto(`/invoices/${validee}`);
	const ligne = page.locator('tbody tr', { hasText: article });
	await expect(ligne.locator('td.font-mono').first()).toHaveText('1’000.00');

	// Le brouillon rouvert garde 1000.00 ; la date passe à D+1 sans aucune lecture du catalogue.
	await page.goto(`/invoices/${brouillon}/edit`);
	await expect(prixDeLaLigne(page, 0)).toHaveValue('1000.00');
	const requetes: string[] = [];
	page.on('request', (r) => {
		if (r.url().includes('/api/v1/products')) requetes.push(r.url());
	});
	await page.locator('#invoice-date').fill(D1);
	await page.waitForTimeout(1000);
	await page.waitForLoadState('networkidle');
	expect(requetes, 'changer la date ne lit pas le catalogue').toEqual([]);
	await expect(prixDeLaLigne(page, 0)).toHaveValue('1000.00');

	// Témoin positif : une ligne ajoutée depuis le catalogue lit le prix de D+1, en une requête.
	requetes.length = 0;
	await ouvrirLeSelecteur(page);
	await expect(entree(page, article)).toBeVisible();
	const listes = requetes.filter((u) => /\/api\/v1\/products\?/.test(u));
	expect(listes).toHaveLength(1);
	expect(new URL(listes[0]).searchParams.get('priceDate')).toBe(D1);
	await expect(entree(page, article)).toContainText(`prix au ${suisse(D1)}`);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1200.00');
	await expect(prixDeLaLigne(page, 0)).toHaveValue('1000.00');
});

test('préparer en décembre la facture de janvier : le prix de la date, la date qui change, le geste explicite', async ({
	page,
}) => {
	await login(page);
	const J = todayInZurich();
	const V = ajouterJoursIso(J, 30);
	const D_tot = ajouterJoursIso(J, 10);
	const D_tard = ajouterJoursIso(J, 40);
	await createFiscalYearViaApi(page, D_tot.slice(0, 4), { tolerateExisting: true });
	await createFiscalYearViaApi(page, D_tard.slice(0, 4), { tolerateExisting: true });

	const client = `Client janvier ${suffix()}`;
	await createContactWithAddressViaApi(page, client);
	const article = `Loyer, objet A ${suffix()}`;
	const produitId = await createProductViaApi(page, article, '1000.00');
	await addPriceViaApi(page, produitId, V, '1100.00');

	// Facture datée de D_tard : 1100.00 et l'étiquette « prix au <D_tard> ».
	await commencerUneFacture(page, client, D_tard);
	await ouvrirLeSelecteur(page);
	await expect(entree(page, article)).toContainText(`prix au ${suisse(D_tard)}`);
	const axeSelecteur = await new AxeBuilder({ page }).include('[role="dialog"]').analyze();
	expect(axeSelecteur.violations).toEqual([]);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1100.00');
	// Le formulaire, sans le tableau des lignes : ses champs de ligne n'ont pas d'étiquette accessible
	// (défaut d'avant cette story, hors de son périmètre, tracé par l'issue #2047 : retirer `exclude`
	// en la fermant). `withTags` écarte une seule règle de bonne pratique d'axe, constatée en jouant
	// l'analyse sans `withTags` le 2026-12-10 : `heading-order` (1 nœud, le `h3` « Lignes » dans le
	// formulaire). Défaut tracé par l'issue #2048 ; retirer `withTags` en la fermant.
	const axeFormulaire = await new AxeBuilder({ page })
		.include('form')
		.exclude('[data-testid="invoice-lines-table"]')
		.withTags(['wcag2a', 'wcag2aa'])
		.analyze();
	expect(axeFormulaire.violations).toEqual([]);

	// Facture datée de D_tôt : 1000.00 ; la date passe à D_tard, la ligne reste à 1000.00.
	await commencerUneFacture(page, client, D_tot);
	await ouvrirLeSelecteur(page);
	await expect(entree(page, article)).toContainText(`prix au ${suisse(D_tot)}`);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1000.00');
	await page.locator('#invoice-date').fill(D_tard);
	await page.waitForTimeout(500);
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1000.00');

	// Le geste explicite : retirer la ligne puis reprendre l'article lit la date affichée.
	await supprimerLaLigne(page, 1).click();
	await expect(page.locator('[data-testid="invoice-lines-table"] tbody tr')).toHaveCount(1);
	await ouvrirLeSelecteur(page);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1100.00');
});

test('le bouton « Prix du catalogue à cette date » relit les prix : au clic, article archivé compris, brouillon rouvert, formulaire gelé', async ({
	page,
}) => {
	await login(page);
	const J = todayInZurich();
	const V = ajouterJoursIso(J, 30);
	const D_tot = ajouterJoursIso(J, 10);
	const D_tard = ajouterJoursIso(J, 40);
	await createFiscalYearViaApi(page, D_tot.slice(0, 4), { tolerateExisting: true });
	await createFiscalYearViaApi(page, D_tard.slice(0, 4), { tolerateExisting: true });

	const client = `Client bouton ${suffix()}`;
	await createContactWithAddressViaApi(page, client);
	const bouton = page.getByTestId('invoice-catalog-prices-button');
	const zone = page.getByTestId('invoice-catalog-prices-status');
	const article = `Loyer bouton A ${suffix()}`;
	const articleId = await createProductViaApi(page, article, '1000.00');
	await addPriceViaApi(page, articleId, V, '1100.00');

	// Facture datée de D_tôt : 1000.00. Le bouton est actif (une ligne prise au catalogue).
	await commencerUneFacture(page, client, D_tot);
	await ouvrirLeSelecteur(page);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1000.00');
	await expect(bouton).toBeEnabled();
	await expect(zone).toHaveText('');

	// La date passe à D_tard : rien ne change tant qu'on ne clique pas.
	await page.locator('#invoice-date').fill(D_tard);
	await expect(page.locator('#invoice-date')).toHaveValue(D_tard);
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1000.00');
	await expect(zone).toHaveText('');

	// Le clic : 1100.00 et le message, avec le dictionnaire RÉEL du serveur (singulier, N30).
	await bouton.click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1100.00');
	await expect(zone).toHaveText(`1 ligne mise à jour au ${suisse(D_tard)}`);
	await expect(bouton).toBeFocused();

	// Un article ARCHIVÉ depuis sa prise au catalogue : le bouton relit quand même son prix.
	await commencerUneFacture(page, client, D_tot);
	await ouvrirLeSelecteur(page);
	await entree(page, article).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1000.00');
	await archiveProductViaApi(page, articleId);
	await page.locator('#invoice-date').fill(D_tard);
	await bouton.click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1100.00');
	await expect(zone).toHaveText(`1 ligne mise à jour au ${suisse(D_tard)}`);
	await expect(zone).not.toContainText('Impossible');

	// Un brouillon rouvert : ses lignes enregistrées ne portent aucun lien, le bouton est inactif.
	const articleB = `Loyer bouton B ${suffix()}`;
	const articleBId = await createProductViaApi(page, articleB, '1000.00');
	await addPriceViaApi(page, articleBId, V, '1100.00');
	const brouillon = await creerUneFactureParLEcran(page, client, D_tot, articleB, '1000.00');
	await page.goto(`/invoices/${brouillon}/edit`);
	await expect(prixDeLaLigne(page, 0)).toHaveValue('1000.00');
	await expect(bouton).toBeDisabled();

	// Une ligne prise au catalogue APRÈS la réouverture est concernée : une seule requête de lecture.
	await ouvrirLeSelecteur(page);
	await entree(page, articleB).click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1000.00');
	await page.locator('#invoice-date').fill(D_tard);
	await expect(bouton).toBeEnabled();
	const lectures: string[] = [];
	page.on('request', (r) => {
		if (new RegExp(`/api/v1/products/${articleBId}\\?priceDate=`).test(r.url())) lectures.push(r.url());
	});
	await bouton.click();
	await expect(prixDeLaLigne(page, 1)).toHaveValue('1100.00');
	await expect(prixDeLaLigne(page, 0)).toHaveValue('1000.00');
	expect(lectures).toHaveLength(1);
	expect(new URL(lectures[0]).searchParams.get('priceDate')).toBe(D_tard);

	// Le formulaire gelé pendant la lecture (ralentie), lu à `axe` : bouton, zone, champs grisés.
	// Mêmes exclusions que le test précédent (tableau des lignes : #2047 ; `heading-order` : #2048),
	// à retirer quand ces issues se ferment.
	// La lecture reste suspendue jusqu'à ce que le test la libère, après l'analyse d'`axe`.
	let libererLecture: () => void = () => {};
	const lectureRetenue = new Promise<void>((fin) => {
		libererLecture = fin;
	});
	await page.route(/\/api\/v1\/products\/\d+\?priceDate=/, async (route) => {
		await lectureRetenue;
		await route.continue();
	});
	await bouton.click();
	await expect(page.getByTestId('invoice-catalog-prices-reading')).toBeVisible();
	// Playwright ne tient pas le `fieldset` pour un contrôle qu'on désactive : on lit l'attribut, puis un
	// contrôle du `fieldset` (le champ date) et le bouton d'enregistrement, hors du `fieldset`.
	await expect(page.getByTestId('invoice-fields')).toHaveAttribute('disabled', '');
	await expect(page.locator('#invoice-date')).toBeDisabled();
	await expect(enregistrer(page)).toBeDisabled();
	await expect(page.getByTestId('invoice-form-cancel')).toBeEnabled();
	const axeGele = await new AxeBuilder({ page })
		.include('form')
		.exclude('[data-testid="invoice-lines-table"]')
		.withTags(['wcag2a', 'wcag2aa'])
		.analyze();
	expect(axeGele.violations).toEqual([]);
	// Le formulaire était encore gelé pendant l'analyse, et la lecture n'est libérée qu'ici.
	await expect(page.getByTestId('invoice-fields')).toHaveAttribute('disabled', '');
	libererLecture();
	await expect(page.getByTestId('invoice-catalog-prices-reading')).toBeHidden();
	await expect(zone).toHaveText('Aucune ligne à mettre à jour');
	await expect(page.getByTestId('invoice-fields')).not.toHaveAttribute('disabled');
	await expect(page.locator('#invoice-date')).toBeEnabled();
});
