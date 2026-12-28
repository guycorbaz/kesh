/**
 * Story 115-4 (#1609) — enregistrer par l'écran une facture émise ailleurs : le nom du fichier propose le numéro et le
 * total, un écart de total est refusé, le PDF se relit octet pour octet ; une réponse coupée après l'écriture se
 * répète sans seconde facture ; la même saisie retrouve la facture ; une correction détache le PDF ; la Consultation
 * lit sans aucun geste.
 *
 * Vitest tient les états et les phrases ; ici, les valeurs traversent HTTP et la reconnaissance du doublon est celle
 * du serveur. Numéros et noms inventés. Captures (thème clair) : `KESH_CAPTURES_DIR`.
 */
import { readFile } from 'node:fs/promises';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createUser,
	ensurePrimaryBankAccountViaApi,
	USER_PASSWORD,
} from './helpers/api-fixtures';

test.beforeAll(async () => {
	await seedTestState('with-company');
});
test.beforeEach(({ page }) => {
	page.setDefaultTimeout(15_000);
});
test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, user = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', user);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** La phrase française ; dans une autre langue (`KESH_LANG`, pour les captures), l'élément seul est vérifié. */
async function dit(element: Locator, phrase: string) {
	if ((process.env.KESH_LANG ?? 'fr') === 'fr') await expect(element).toContainText(phrase);
	else await expect(element).toBeVisible();
}

/** La dernière notification de succès. */
const succes = (page: Page) => page.locator('[data-sonner-toast][data-type="success"]').first();

async function capture(page: Page, nom: string) {
	const dossier = process.env.KESH_CAPTURES_DIR;
	if (dossier) await page.screenshot({ path: `${dossier}/${nom}.png`, fullPage: true });
}

/**
 * Le bloc à 390 px de large, en une colonne : rien n'en dépasse. La page garde sa largeur minimale de 1280 px
 * (`+layout.svelte`) et défile de côté ; `coche` vérifie que le bloc ne l'élargit pas.
 */
async function captureEtroite(page: Page, bloc: Locator, nom: string, coche?: Locator) {
	const large = page.viewportSize()!;
	await page.setViewportSize({ width: 390, height: 844 });
	if (coche) {
		const largeur = () => page.evaluate(() => document.documentElement.scrollWidth);
		await coche.uncheck();
		await expect(bloc).toHaveCount(0);
		const sans = await largeur();
		await coche.check();
		await expect(bloc).toBeVisible();
		expect(await largeur(), 'le bloc n’élargit pas la page').toBeLessThanOrEqual(sans);
	}
	const debords = await bloc.evaluate((el) => {
		const bord = el.getBoundingClientRect().right;
		return [...el.querySelectorAll('*')]
			.filter((e) => !e.closest('.sr-only') && e.getBoundingClientRect().right > bord)
			.map((e) => e.outerHTML.slice(0, 120));
	});
	expect(debords, 'rien ne dépasse du bloc à 390 px').toEqual([]);
	await capture(page, nom);
	await page.setViewportSize(large);
}

/** Un numéro inventé, propre à chaque test : le numéro d'une facture émise ailleurs est unique dans la société. */
const numeroNeuf = () => `RE-${Date.now()}`;

const pdf = (name: string) => ({
	name,
	mimeType: 'application/pdf',
	buffer: Buffer.from(`%PDF-1.4\n% ${name}\n%%EOF\n`),
});

/** L'administrateur connecté, et un client neuf. */
async function decor(page: Page): Promise<{ id: number; name: string }> {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const name = `Client ailleurs ${Date.now()}`;
	return { id: await createContactWithAddressViaApi(page, name), name };
}

/** Client, une ligne de 100.00 à 8,1 % (TVA 8.10, total 108.10), la case cochée ; l'original reste à saisir. */
async function ouvrirLaSaisie(page: Page, client: string) {
	await page.goto('/invoices/new');
	await expect(page.getByTestId('create-invoice-button')).toBeVisible();
	const contact = page.locator('#invoice-contact');
	await contact.click();
	await contact.fill(client);
	await page.getByRole('option', { name: new RegExp(client) }).first().click();
	const ligne = page.getByTestId('invoice-lines-table').locator('tbody tr').first();
	await ligne.locator('input[type="text"]').first().fill('Prestation fictive');
	await ligne.locator('input[inputmode="decimal"]').nth(0).fill('1');
	await ligne.locator('input[inputmode="decimal"]').nth(1).fill('100.00');
	await ligne.getByTestId('invoice-line-vat-rate').selectOption('8.10');
	await page.getByTestId('invoice-external').check();
}

async function saisirOriginal(page: Page, numero: string, total = '108.10') {
	await page.locator('#invoice-external-number').fill(numero);
	await page.locator('#invoice-external-total').fill(total);
	await page.locator('#invoice-external-vat').fill('8.10');
}

/** Envoie, et rend l'identifiant de la facture dont la fiche s'ouvre. */
async function creer(page: Page): Promise<number> {
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	// Le bouton qui portait le curseur n'est plus là : le titre de la facture le reçoit.
	await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
	return Number(page.url().split('/').pop());
}

async function lireFacture(page: Page, id: number) {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get(`/api/v1/invoices/${id}`);
		expect(res.ok(), `facture : ${res.status()}`).toBeTruthy();
		return await res.json();
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function facturesDuClient(page: Page, contactId: number): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get(`/api/v1/invoices?contactId=${contactId}`);
		expect(res.ok(), `liste : ${res.status()}`).toBeTruthy();
		return ((await res.json()) as { total: number }).total;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test('le nom du fichier propose, un écart de total est refusé, puis la facture est validée avec son PDF', async ({ page }) => {
	const client = await decor(page);
	const numero = numeroNeuf();
	const long = `${numero}-${'A'.repeat(64)}`;
	const fichier = pdf(`${numero}-108.10-CHF.pdf`);
	await ouvrirLaSaisie(page, client.name);
	await capture(page, '1-bloc-vide');
	await page.getByTestId('invoice-external').uncheck();
	await expect(page.getByTestId('invoice-external-fields')).toHaveCount(0);
	await capture(page, '0-case-decochee');
	await page.getByTestId('invoice-external').check();

	await page.getByTestId('invoice-external-pdf-input').setInputFiles(fichier);
	await expect(page.locator('#invoice-external-number')).toHaveValue(numero);
	await expect(page.locator('#invoice-external-total')).toHaveValue('108.10');
	await expect(page.locator('#invoice-external-vat')).toHaveValue('');
	await page.locator('#invoice-external-vat').fill('8.10');
	await expect(page.getByTestId('invoice-external-compare-total-difference')).toHaveText('0.00');
	await capture(page, '2-propose-par-le-nom');

	// Un numéro collé trop long reste entier : la limite se dit sous le champ, et rien ne part.
	await page.locator('#invoice-external-number').fill(long);
	await dit(page.locator('#invoice-external-number-error'), 'dépasse la limite de 64 caractères');
	await page.getByTestId('create-invoice-button').click();
	await expect(page.locator('#invoice-external-number')).toBeFocused();
	await expect(page.locator('#invoice-external-number')).toHaveValue(long);
	await capture(page, '16-numero-trop-long');
	// Un tiret long, que la QR-facture refuse : le serveur le nomme, sous le champ.
	await page.locator('#invoice-external-number').fill(`${numero}–A`);
	await expect(page.locator('#invoice-external-number-error')).toHaveCount(0);
	await page.getByTestId('create-invoice-button').click();
	await expect(page.locator('#invoice-external-number-error')).toContainText('U+2013');
	await expect(page.locator('#invoice-external-number')).toBeFocused();
	await capture(page, '19-signe-refuse');
	await page.locator('#invoice-external-number').fill(numero);
	await expect(page.locator('#invoice-external-number-error')).toHaveCount(0);

	await page.locator('#invoice-external-total').fill('110.00');
	await page.getByTestId('create-invoice-button').click();
	await expect(page.getByTestId('invoice-form-error')).toContainText('110.00');
	await expect(page.getByTestId('invoice-form-error')).toContainText('108.10');
	await expect(page.locator('#invoice-external-total')).toBeFocused();
	await capture(page, '3-ecart-refuse');
	await captureEtroite(page, page.getByTestId('invoice-external-fields'), '13-etroit-saisie', page.getByTestId('invoice-external'));
	expect(await facturesDuClient(page, client.id)).toBe(0);

	await page.locator('#invoice-external-total').fill('108.10');
	const id = await creer(page);
	await expect(page.getByTestId('invoice-external-summary')).toContainText(numero);
	await expect(page.getByTestId('invoice-original-pdf-joined-at')).toBeVisible();
	await capture(page, '4-fiche-brouillon');

	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	// La société du décor n'est pas inscrite à la TVA : l'avis se confirme (87-8, `invoice-vat-status.spec.ts`).
	await expect(page.getByTestId('invoice-validate-vat-status')).toBeVisible();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-unvalidate-button')).toBeVisible();
	await expect(page.getByTestId('invoice-external-summary')).toContainText(numero);
	const validee = await lireFacture(page, id);
	expect(validee.status).toBe('validated');
	expect(validee.invoiceNumber).toBe(numero);
	expect(Number(validee.external.totalInclVat)).toBe(108.1);
	expect(Number(validee.totalTtc)).toBe(108.1);
	await capture(page, '5-fiche-validee');
	const attente = page.waitForEvent('download');
	await page.getByTestId('invoice-download-pdf').click();
	expect((await readFile((await (await attente).path())!)).equals(fichier.buffer)).toBe(true);
	expect(await facturesDuClient(page, client.id)).toBe(1);
});

test('réponse coupée après l’écriture : « Réessayer » retrouve la facture et joint le PDF', async ({ page }) => {
	const client = await decor(page);
	const numero = numeroNeuf();
	await ouvrirLaSaisie(page, client.name);
	await saisirOriginal(page, numero);
	await page.getByTestId('invoice-external-pdf-input').setInputFiles(pdf('original.pdf'));
	await expect(page.getByTestId('invoice-external-pdf-name')).toHaveText('original.pdf');

	// Le serveur écrit, la première réponse est jetée ; la suivante passe.
	const envois: (string | null)[] = [];
	await page.route('**/api/v1/invoices', async (route) => {
		if (route.request().method() !== 'POST') return route.fallback();
		envois.push(route.request().postData());
		const reponse = await route.fetch();
		if (envois.length > 1) return route.fulfill({ response: reponse });
		expect(reponse.status(), 'le serveur a bien écrit').toBe(201);
		await route.abort('connectionreset');
	});
	await page.getByTestId('create-invoice-button').click();
	await expect(page.getByTestId('invoice-external-unknown-outcome')).toBeVisible();
	await expect(page.locator('#invoice-external-number')).toBeDisabled();
	await expect(page.getByTestId('invoice-external-retry')).toBeFocused();
	await expect(page.getByTestId('invoice-form-cancel')).toBeEnabled();
	await capture(page, '6-reponse-perdue');

	await page.getByTestId('invoice-external-retry').click();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	await dit(succes(page), 'Cette facture était déjà enregistrée.');
	await expect(page.getByTestId('invoice-original-pdf-joined-at')).toBeVisible();
	expect(envois).toHaveLength(2);
	expect(envois[1]).toBe(envois[0]);
	expect(await facturesDuClient(page, client.id)).toBe(1);
});

test('le PDF refusé après la création : la facture existe, et c’est dit ; la Consultation lit qu’il manque', async ({ page }) => {
	const consultation = await createUser(page, 'Consultation');
	const client = await decor(page);
	const numero = numeroNeuf();
	await ouvrirLaSaisie(page, client.name);
	await saisirOriginal(page, numero);
	await page.getByTestId('invoice-external-pdf-input').setInputFiles(pdf('original.pdf'));
	await expect(page.getByTestId('invoice-external-pdf-name')).toHaveText('original.pdf');

	// L'envoi du PDF attend, puis il est refusé.
	let refuser!: () => void;
	const attente = new Promise<void>((r) => (refuser = r));
	await page.route('**/api/v1/invoices/*/original-pdf', async (route) => {
		await attente;
		await route.fulfill({ status: 413, json: { error: { code: 'PAYLOAD_TOO_LARGE', message: '413' } } });
	});
	await page.getByTestId('create-invoice-button').click();
	await dit(page.getByTestId('create-invoice-button'), 'Envoi du PDF…');
	await expect(page.getByTestId('create-invoice-button')).toBeFocused();
	await expect(page.getByTestId('invoice-form-sending-status')).not.toBeEmpty();
	await expect(page.locator('#invoice-external-number')).toBeDisabled();
	await capture(page, '11-envoi-du-pdf');
	refuser();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	await dit(page.locator('[data-sonner-toast][data-type="error"]').first(), 'son PDF n’a pas été joint');
	await expect(page.getByTestId('invoice-original-pdf-attach')).toBeVisible();
	await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
	await capture(page, '12-pdf-pas-joint');
	expect(await facturesDuClient(page, client.id)).toBe(1);

	const fiche = page.url();
	await clearAuthStorage(page);
	await login(page, consultation, USER_PASSWORD);
	await page.goto(fiche);
	await dit(page.getByTestId('invoice-original-pdf-missing'), 'Original manquant');
	await expect(page.getByTestId('invoice-original-pdf-attach')).toHaveCount(0);
	await capture(page, '17-consultation-original-manquant');
});

test('la même saisie une seconde fois : la facture existante, son PDF gardé ; autre chose sous ce numéro : refusé', async ({ page }) => {
	const client = await decor(page);
	const numero = numeroNeuf();
	const saisir = async (fichier: ReturnType<typeof pdf>) => {
		await ouvrirLaSaisie(page, client.name);
		await saisirOriginal(page, numero);
		await page.getByTestId('invoice-external-pdf-input').setInputFiles(fichier);
		await expect(page.getByTestId('invoice-external-pdf-name')).toHaveText(fichier.name);
	};
	await saisir(pdf('premier.pdf'));
	const id = await creer(page);
	await expect(page.getByTestId('invoice-original-pdf-joined-at')).toBeVisible();

	await saisir(pdf('second.pdf'));
	expect(await creer(page)).toBe(id);
	await dit(succes(page), 'Cette facture était déjà enregistrée.');
	await dit(succes(page), 'celui que vous avez choisi n’a pas été envoyé');

	await ouvrirLaSaisie(page, client.name);
	await saisirOriginal(page, numero);
	await page.locator('#invoice-external-reference').fill('REF-AUTRE-1');
	await page.getByTestId('create-invoice-button').click();
	await expect(page.getByTestId('invoice-external-taken-link')).toHaveAttribute('href', `/invoices/${id}`);
	await expect(page.locator('#invoice-external-number')).toBeFocused();
	await expect(page.locator('#invoice-external-number-error')).toBeVisible();
	await capture(page, '7-numero-pris');
	expect(await facturesDuClient(page, client.id)).toBe(1);
});

test('modifier le brouillon détache le PDF, qui se rejoint ; la Consultation lit sans aucun geste', async ({ page }) => {
	const consultation = await createUser(page, 'Consultation');
	const client = await decor(page);
	const numero = numeroNeuf();
	await ouvrirLaSaisie(page, client.name);
	await saisirOriginal(page, numero);
	await page.getByTestId('invoice-external-pdf-input').setInputFiles(pdf('original.pdf'));
	await expect(page.getByTestId('invoice-external-pdf-name')).toHaveText('original.pdf');
	const id = await creer(page);
	await dit(page.getByTestId('invoice-original-pdf-draft-note'), 'joignez alors le bon');

	// L'original est en lecture ; un prix qui garde l'écart sous la borne détache le PDF.
	await page.goto(`/invoices/${id}/edit`);
	await expect(page.getByTestId('invoice-external-readonly')).toContainText(numero);
	await expect(page.getByTestId('invoice-external')).toHaveCount(0);
	await expect(page.getByTestId('invoice-external-detach-warning')).toBeVisible();
	await capture(page, '8-modification');
	await captureEtroite(page, page.getByTestId('invoice-external-readonly'), '14-etroit-modification');
	const prix = page.getByTestId('invoice-lines-table').locator('tbody tr').first().locator('input[inputmode="decimal"]').nth(1);
	await prix.fill('100.01');
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(new RegExp(`/invoices/${id}$`));
	await dit(succes(page), 'Facture modifiée');
	if ((process.env.KESH_LANG ?? 'fr') !== 'fr') await expect(succes(page)).not.toContainText('Facture');
	await dit(page.getByTestId('invoice-original-pdf-missing'), 'Original manquant');
	await dit(page.getByTestId('invoice-external-summary'), 'différence avec le calcul de Kesh');
	await capture(page, '9-fiche-sans-original');
	await captureEtroite(page, page.getByTestId('invoice-external-summary'), '15-etroit-fiche');

	await page.getByTestId('invoice-original-pdf-attach').click();
	await dit(page.getByTestId('original-pdf-dialog'), 'avant la validation, il ne se remplace pas');
	await page.getByTestId('original-pdf-input').setInputFiles(pdf('corrige.pdf'));
	// L'envoi attend : le bouton le dit et garde le curseur ; joint, le bouton d'origine a disparu, le titre le reçoit.
	let envoyer!: () => void;
	const envoi = new Promise<void>((r) => (envoyer = r));
	await page.route('**/api/v1/invoices/*/original-pdf', async (route) => {
		await envoi;
		await route.fallback();
	});
	await page.getByTestId('original-pdf-confirm').click();
	await dit(page.getByTestId('original-pdf-confirm'), 'Envoi du PDF…');
	await expect(page.getByTestId('original-pdf-confirm')).toBeFocused();
	await capture(page, '18-dialogue-envoi');
	envoyer();
	await expect(page.getByTestId('invoice-original-pdf-joined-at')).toBeVisible();
	await expect(page.getByRole('heading', { level: 1 })).toBeFocused();

	// La suppression annonce un numéro libre, non un trou ; on n'y va pas jusqu'au bout.
	await page.getByTestId('invoice-delete-button').click();
	await expect(page.getByTestId('invoice-external-number-freed')).toBeVisible();
	await capture(page, '10-suppression');
	await page.getByTestId('invoice-delete-cancel').click();

	await clearAuthStorage(page);
	await login(page, consultation, USER_PASSWORD);
	await page.goto(`/invoices/${id}`);
	await expect(page.getByTestId('invoice-external-summary')).toContainText(numero);
	await expect(page.getByTestId('invoice-download-pdf')).toBeVisible();
	for (const geste of ['invoice-edit-button', 'invoice-validate-button', 'invoice-delete-button', 'invoice-original-pdf-attach']) {
		await expect(page.getByTestId(geste)).toHaveCount(0);
	}
	await page.goto('/invoices/new');
	await expect(page).toHaveURL(/\/invoices$/);
	await expect(page.getByTestId('invoice-external')).toHaveCount(0);
});
