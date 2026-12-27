import { readFileSync } from 'node:fs';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createUser,
	ensurePrimaryBankAccountViaApi,
	todayInZurich,
	USER_PASSWORD,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { ouvrirLoyersDuMois, reglerLoyersEtBaux } from './helpers/menu';
import { contenuDuPdf, nombreDePages, tjDe } from './helpers/pdf';

/**
 * Tests E2E — Story 80-5c (refs #223) : l'écran « Loyers du mois » (`/leases/invoices`), du mois à
 * l'imprimé, et le brouillon verrouillé qui en naît.
 *
 * Chaque test repart d'une base remise à zéro : l'écran montre **tous** les baux du mois, ses nombres
 * et ses totaux ne se lisent que si le test connaît chacun d'eux. Le mois est le mois courant (D8).
 *
 * Sélecteurs : des `data-testid` et des `id`. Montants attendus à la forme suisse.
 */

const MOIS = todayInZurich().slice(0, 7);
const PREMIER = `${MOIS}-01`;
const MOIS_AVANT = ajouterJoursIso(PREMIER, -1).slice(0, 7);

let suite = 0;
const uniq = () => `${Date.now().toString().slice(-7)}${(suite += 1)}`;

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

let ctx: APIRequestContext;

test.beforeEach(async ({ page }) => {
	await seedTestState('with-company');
	await login(page);
	ctx = await authedApiContext(page);
	await reglerLoyersEtBaux(ctx, true);
	await ensurePrimaryBankAccountViaApi(page);
	// La case ne se relit qu'au chargement : l'écran repart d'une page neuve.
	await page.goto('/');
});

test.afterEach(async ({ page }) => {
	await disposeContextSafe(ctx);
	await clearAuthStorage(page);
});

async function creer(chemin: string, data: Record<string, unknown>): Promise<number> {
	const res = await ctx.post(chemin, { data });
	expect(res.ok(), `${chemin} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

type Bail = { id: number; contactId: number; compte: number; nom: string };

/** Un bail sur un objet neuf, au locataire neuf ; `sansAdresse` : un contact que la QR-facture refuse. */
async function bail(
	page: Page,
	loyer: string,
	{ sansAdresse = false, ...data }: { sansAdresse?: boolean } & Record<string, unknown> = {},
): Promise<Bail> {
	const nom = `Locataire ${uniq()}`;
	const contactId = sansAdresse
		? await creer('/api/v1/contacts', {
				contactType: 'Personne',
				name: nom,
				firstName: 'Pia',
				lastName: nom,
				isClient: true,
				isSupplier: false,
			})
		: await createContactWithAddressViaApi(page, nom);
	const compte = await creer('/api/v1/accounts', {
		number: `R${uniq()}`,
		name: 'Produits des loyers',
		accountType: 'Revenue',
	});
	const immeuble = await creer('/api/v1/buildings', { name: `Immeuble ${uniq()}`, address: null });
	const unitId = await creer(`/api/v1/buildings/${immeuble}/units`, { label: 'Studio', usage: 'dwelling' });
	const startDate = (data.startDate as string | undefined) ?? PREMIER;
	const id = await creer('/api/v1/leases', {
		contactId,
		unitId,
		rentAccountId: compte,
		startDate,
		amounts: [{ validFrom: startDate, rentAmount: loyer }],
		...data,
	});
	return { id, contactId, compte, nom };
}

const facture = async (id: number) =>
	(await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as {
		id: number;
		invoiceNumber: string | null;
		status: string;
		version: number;
		contactId: number;
		date: string;
		dueDate: string | null;
		lines: Record<string, unknown>[];
	};

/** L'`id` de la facture du mois d'un bail, lu à son lien dans le tableau. */
async function factureDuBail(page: Page, b: Bail): Promise<number> {
	const href = await page.getByTestId(`month-invoice-${b.id}`).getAttribute('href');
	return Number(href?.split('/').pop());
}

const etatDe = (page: Page, b: Bail) => page.getByTestId(`month-state-${b.id}`);

async function preparer(page: Page): Promise<void> {
	await page.getByTestId('month-prepare').click();
	await expect(page.getByTestId('month-report-success')).toBeVisible();
}

/** Après un geste, le focus est au titre du compte rendu, visible, et le haut de la page aussi. */
async function focusAuCompteRendu(page: Page): Promise<void> {
	await expect(page.locator('#month-report-title')).toBeFocused();
	await expect(page.locator('#month-report-title')).toBeInViewport({ ratio: 1 });
	await expect(page.getByRole('heading', { level: 1 })).toBeInViewport({ ratio: 1 });
}

async function valider(page: Page): Promise<void> {
	await page.getByTestId('month-validate').click();
	await page.getByTestId('month-validate-confirm').click();
	await expect(page.getByTestId('month-report-success')).toBeVisible();
	await expect(page.getByTestId('month-validate')).toHaveCount(0);
}

test('du mois à l’imprimé : aperçu, préparer, valider, PDF des deux factures', async ({ page }) => {
	const a = await bail(page, '1500.00');
	const b = await bail(page, '1200.50');
	await ouvrirLoyersDuMois(page);
	await expect(page).toHaveURL(/\/leases\/invoices/);

	// L'aperçu : deux loyers à préparer, leurs montants et leur total. Ouvrir n'a rien écrit.
	for (const x of [a, b]) await expect(etatDe(page, x)).toHaveAttribute('data-state', 'due');
	await expect(page.getByTestId(`month-net-${b.id}`)).toHaveText(/1.200\.50/);
	await expect(page.getByTestId('month-total')).toContainText(/2.700\.50/);
	expect((await (await ctx.get('/api/v1/invoices')).json()).total).toBe(0);

	await page.getByTestId('month-prepare').focus();
	await page.keyboard.press('Enter');
	await expect(page.getByTestId('month-report-success')).toContainText(/\b2\b/);
	await focusAuCompteRendu(page);
	// Au clavier, un anneau montre où est le focus (revue 80-5c, passe 3, L2).
	await expect(page.locator('#month-report-title')).toHaveCSS('box-shadow', /0px 0px 0px 2px/);
	for (const x of [a, b]) await expect(etatDe(page, x)).toHaveAttribute('data-state', 'draft');
	await expect(page.getByTestId('month-total'), 'préparer ne change pas le total').toContainText(/2.700\.50/);

	await page.getByTestId('month-validate').click();
	await expect(page.getByTestId('month-validate-body')).toContainText(/2.700\.50/);
	await page.getByTestId('month-validate-cancel').click();
	for (const x of [a, b]) await expect(etatDe(page, x)).toHaveAttribute('data-state', 'draft');
	await valider(page);
	await focusAuCompteRendu(page);
	for (const x of [a, b]) await expect(etatDe(page, x)).toHaveAttribute('data-state', 'validated');

	const numeros = [];
	for (const x of [a, b]) numeros.push((await facture(await factureDuBail(page, x))).invoiceNumber as string);
	const attendu = page.waitForEvent('download');
	await page.getByTestId('month-pdf').click();
	const fichier = await attendu;
	expect(fichier.suggestedFilename()).toContain(MOIS);
	expect(fichier.suggestedFilename()).not.toContain('incomplet');
	const contenu = contenuDuPdf(readFileSync(await fichier.path()));
	// Les deux numéros traversent jusqu'au papier. Le `Tj` peut porter un libellé avec le numéro.
	for (const n of numeros) {
		expect(contenu.includes(tjDe(n)) || contenu.includes(Buffer.from(n, 'latin1').toString('hex')), n).toBe(true);
	}
	await expect(page.getByTestId('month-pdf-incomplete')).toHaveCount(0);
	await expect(page.getByTestId('month-pdf-absent')).toHaveCount(0);
});

test('recto verso : coché au clavier, le fichier porte sa page blanche ; rechargé, la case est décochée', async ({
	page,
}) => {
	await bail(page, '1500.00');
	await bail(page, '1200.50');
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	await valider(page);

	const telecharger = async () => {
		const attendu = page.waitForEvent('download');
		await page.getByTestId('month-pdf').click();
		return nombreDePages(readFileSync(await (await attendu).path()));
	};
	const rectoVerso = page.getByLabel('Recto verso');
	await expect(rectoVerso).not.toBeChecked();
	expect(await telecharger()).toBe(2);

	await rectoVerso.focus();
	await page.keyboard.press('Space');
	await expect(rectoVerso).toBeChecked();
	await expect(page.getByTestId('month-step-help')).toContainText('recto verso');
	expect(await telecharger()).toBe(3);

	await page.reload();
	await expect(rectoVerso).not.toBeChecked();
});

test('relancer ne refait rien : seul le bail qui manquait est préparé', async ({ page }) => {
	const a = await bail(page, '900.00');
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	const premiere = await factureDuBail(page, a);
	await expect(page.getByTestId('month-prepare')).toHaveCount(0);

	const b = await bail(page, '800.00');
	await page.reload();
	await preparer(page);
	await expect(page.getByTestId('month-report-success')).toContainText(/\b1\b/);
	await expect(page.getByTestId('month-report-already')).toBeVisible();
	await expect(page.getByTestId('month-report-refused')).toHaveCount(0);
	await expect(etatDe(page, b)).toHaveAttribute('data-state', 'draft');
	expect(await factureDuBail(page, a)).toBe(premiere);
	expect((await (await ctx.get('/api/v1/invoices')).json()).total).toBe(2);
});

test('loyer déjà facturé à la main : signalé après rechargement, laissé de côté, puis validé depuis sa facture', async ({
	page,
}) => {
	const double = await bail(page, '1000.00');
	const seul = await bail(page, '700.00');
	const aLaMain = await creer('/api/v1/invoices', {
		contactId: double.contactId,
		date: PREMIER,
		dueDate: PREMIER,
		lines: [
			{ description: 'Loyer', quantity: '1', unitPrice: '1000.00', vatRate: '0.00', revenueAccountId: double.compte },
		],
	});
	expect((await ctx.post(`/api/v1/invoices/${aLaMain}/validate`)).ok()).toBeTruthy();
	const numero = (await facture(aLaMain)).invoiceNumber ?? 'sans numéro';
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	await expect(page.getByTestId('month-report-warnings')).toBeVisible();
	await page.reload();
	await expect(page.getByTestId(`month-other-invoice-${double.id}`)).toBeVisible();
	await expect(page.getByTestId(`month-other-invoice-${seul.id}`)).toHaveCount(0);

	// Une seule part ; l'autre est nommée, hors du total annoncé.
	await page.getByTestId('month-validate').click();
	await expect(page.getByTestId('month-validate-body')).toContainText('700.00');
	await expect(page.getByTestId('month-validate-aside')).toContainText(double.nom);
	await page.getByTestId('month-validate-confirm').click();
	await expect(page.getByTestId('month-report-aside')).toContainText(double.nom);
	await expect(etatDe(page, seul)).toHaveAttribute('data-state', 'validated');
	await expect(etatDe(page, double)).toHaveAttribute('data-state', 'draft');
	await expect(page.getByTestId('month-validate')).toBeDisabled();

	// Depuis sa facture : la remarque se voit sur la page et dans la fenêtre, et ne bloque rien.
	const brouillon = await factureDuBail(page, double);
	await page.goto(`/invoices/${brouillon}`);
	// Suivre le lien ouvre l'autre facture, d'un endroit comme de l'autre : même route, autre fiche.
	const enTete = page.getByTestId('invoice-detail').locator('h1 + p');
	await page.getByTestId(`invoice-lease-other-invoice-${aLaMain}`).click();
	await expect(enTete).toContainText(numero);
	await expect(page).toHaveURL(new RegExp(`/invoices/${aLaMain}$`));
	await page.goBack();
	await expect(enTete).toContainText('Brouillon');
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId(`invoice-validate-lease-other-invoice-${aLaMain}`).click();
	await expect(enTete).toContainText(numero);

	await page.goto(`/invoices/${brouillon}`);
	await page.getByTestId('invoice-validate-button').click();
	await expect(page.getByTestId('invoice-validate-lease-other-invoice')).toBeVisible();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect.poll(async () => (await facture(brouillon)).status).toBe('validated');
	await expect(page.getByTestId('invoice-lease-other-invoice')).toHaveCount(0);
});

test('trimestre non dû : dans les factures de son premier mois, par un lien, hors du total', async ({ page }) => {
	const trimestre = await bail(page, '1500.00', {
		startDate: `${MOIS_AVANT}-01`,
		billingMonths: 3,
		billingAnchorMonth: Number(MOIS_AVANT.slice(5)),
	});
	const mensuel = await bail(page, '600.00');
	const res = await ctx.post('/api/v1/leases/invoices/prepare', { data: { month: MOIS_AVANT } });
	expect(res.ok(), `${res.status()} ${await res.text()}`).toBeTruthy();

	await ouvrirLoyersDuMois(page);
	const lien = page.getByTestId(`month-other-month-${trimestre.id}`);
	await expect(lien).toBeVisible();
	await expect(page.getByTestId('month-total')).toContainText('600.00');
	await expect(page.getByTestId('month-total')).not.toContainText(/4.500/);
	await expect(etatDe(page, mensuel)).toHaveAttribute('data-state', 'due');
	await lien.click();
	await expect(page).toHaveURL(new RegExp(`month=${MOIS_AVANT}`));
	await expect(etatDe(page, trimestre)).toHaveAttribute('data-state', 'draft');
	await expect(page.getByTestId('month-total')).toContainText(/4.500\.00/);
});

test('brouillon changé dans un autre onglet : refusé, montant neuf affiché', async ({ page }) => {
	const b = await bail(page, '1000.00');
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	const id = await factureDuBail(page, b);
	const f = await facture(id);
	const res = await ctx.put(`/api/v1/invoices/${id}`, {
		data: {
			contactId: f.contactId,
			date: f.date,
			dueDate: f.dueDate,
			paymentTerms: null,
			projectId: null,
			version: f.version,
			lines: f.lines.map((l) => ({ ...l, unitPrice: '950.00' })),
		},
	});
	expect(res.ok(), `${res.status()} ${await res.text()}`).toBeTruthy();

	await page.getByTestId('month-validate').click();
	await page.getByTestId('month-validate-confirm').click();
	await expect(page.getByTestId('month-report-refused')).toContainText(b.nom);
	await expect(page.getByTestId(`month-net-${b.id}`)).toHaveText('950.00');
	expect((await facture(id)).status).toBe('draft');
});

test('adresse incomplète et ordre permanent absents du PDF, nommés à l’écran', async ({ page }) => {
	const complet = await bail(page, '1000.00');
	const incomplet = await bail(page, '900.00', { sansAdresse: true });
	const permanent = await bail(page, '800.00', { standingOrder: true });
	await ouvrirLoyersDuMois(page);
	await expect(page.getByTestId(`month-address-${incomplet.id}`)).toBeVisible();
	await preparer(page);
	await valider(page);
	const absentes = page.getByTestId('month-pdf-absent');
	await expect(absentes).toContainText(incomplet.nom);
	await expect(absentes).toContainText(permanent.nom);
	await expect(absentes).not.toContainText(complet.nom);

	const attendu = page.waitForEvent('download');
	await page.getByTestId('month-pdf').click();
	expect((await attendu).suggestedFilename(), 'le nom dit le fichier incomplet').toContain('incomplet');
	await expect(page.getByTestId('month-pdf-incomplete')).toBeVisible();
	await expect(absentes).toContainText(incomplet.nom);
	await expect(absentes).toContainText(permanent.nom);
});

test('ordre permanent seul absent : le fichier est complet', async ({ page }) => {
	await bail(page, '1000.00');
	const permanent = await bail(page, '800.00', { standingOrder: true });
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	await valider(page);
	const attendu = page.waitForEvent('download');
	await page.getByTestId('month-pdf').click();
	expect((await attendu).suggestedFilename()).not.toContain('incomplet');
	await expect(page.getByTestId('month-pdf-incomplete')).toHaveCount(0);
	await expect(page.getByTestId('month-pdf-absent')).toContainText(permanent.nom);
});

test('brouillon d’une facture de loyer : enregistrer sans rien changer, puis prix modifié, reste éteint', async ({
	page,
}) => {
	const b = await bail(page, '1000.00');
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	const id = await factureDuBail(page, b);
	const avant = await facture(id);

	await page.goto(`/invoices/${id}/edit`);
	await expect(page.getByTestId('invoice-lease-note')).toBeVisible();
	for (const champ of ['invoice-contact', 'invoice-date', 'invoice-due-date', 'invoice-payment-terms']) {
		await expect(page.locator(`#${champ}`), champ).toBeDisabled();
	}
	await expect(page.getByTestId('invoice-line-remove-0')).toHaveCount(0);
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(new RegExp(`/invoices/${id}$`));
	const apres = await facture(id);
	expect([apres.date, apres.dueDate, apres.contactId, apres.lines[0].unitPrice, apres.lines[0].vatRate]).toEqual([
		avant.date,
		avant.dueDate,
		avant.contactId,
		avant.lines[0].unitPrice,
		avant.lines[0].vatRate,
	]);

	await page.goto(`/invoices/${id}/edit`);
	await expect(page.getByTestId('invoice-lease-note')).toBeVisible();
	// La désignation, la quantité (éteinte), puis le prix.
	const ligne = page.getByTestId('invoice-lines-table').locator('tbody > tr.align-top').first();
	const entrees = ligne.locator('input[type="text"]:not([role="combobox"])');
	await expect(entrees.nth(1)).toBeDisabled();
	await entrees.nth(2).fill('980.00');
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(new RegExp(`/invoices/${id}$`));
	await ouvrirLoyersDuMois(page);
	await expect(page.getByTestId(`month-net-${b.id}`)).toHaveText('980.00');
});

test('Consultation : l’état et le PDF, sans préparer ni valider', async ({ page }) => {
	const b = await bail(page, '1000.00');
	const autre = await bail(page, '500.00');
	await ouvrirLoyersDuMois(page);
	await preparer(page);
	await page.getByTestId('month-validate').click();
	await page.getByTestId('month-validate-confirm').click();
	await expect(etatDe(page, b)).toHaveAttribute('data-state', 'validated');
	await expect(etatDe(page, autre)).toHaveAttribute('data-state', 'validated');
	await bail(page, '300.00');

	const username = await createUser(page, 'Consultation');
	await clearAuthStorage(page);
	await login(page, username, USER_PASSWORD);
	await ouvrirLoyersDuMois(page);
	await expect(page.getByTestId('month-table')).toBeVisible();
	await expect(page.getByTestId('month-prepare')).toHaveCount(0);
	await expect(page.getByTestId('month-validate')).toHaveCount(0);
	const attendu = page.waitForEvent('download');
	await page.getByTestId('month-pdf').click();
	await attendu;
});

test('axe : le mois à préparer, la confirmation, le brouillon verrouillé, le mois validé', async ({ page }) => {
	const b = await bail(page, '1000.00');
	await bail(page, '900.00', { sansAdresse: true });
	await ouvrirLoyersDuMois(page);
	await expect(page.getByTestId('month-table')).toBeVisible();
	const sain = async (ou: string, sauf: string[] = []) => {
		await page.waitForLoadState('networkidle');
		const axe = sauf.reduce((a, s) => a.exclude(s), new AxeBuilder({ page }));
		expect((await axe.analyze()).violations, ou).toEqual([]);
	};
	await sain('à préparer');
	await preparer(page);
	await page.goto(`/invoices/${await factureDuBail(page, b)}/edit`);
	await expect(page.getByTestId('invoice-lease-note')).toBeVisible();
	// Sans le tableau des lignes : ses défauts sont ceux de toute facture, antérieurs (#2047, #1935).
	await sain('brouillon verrouillé', ['[data-testid="invoice-lines-table"]']);
	await ouvrirLoyersDuMois(page);
	await page.getByTestId('month-validate').click();
	await expect(page.getByTestId('month-validate-dialog')).toBeVisible();
	await page.waitForTimeout(400); // la fin de l'ouverture : axe lit la couleur composée
	await sain('confirmation');
	await page.getByTestId('month-validate-confirm').click();
	await expect(page.getByTestId('month-report-success')).toBeVisible();
	await sain('validé');
});
