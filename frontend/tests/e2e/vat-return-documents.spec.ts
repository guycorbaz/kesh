import path from 'node:path';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

/**
 * Story 84-6b (AC-1 à AC-15) — les pièces d'un décompte de TVA déposé, depuis l'écran *Mensuel →
 * Décompte TVA* : joindre le PDF du portail (ligne, empreinte égale à celle du tampon envoyé), le même
 * fichier sous un autre genre (avertissement, toujours une ligne), télécharger (nom et octets),
 * joindre le XML de l'instantané (« identique ») puis le même à un octet près (avertissement sur la
 * ligne), les refus réels du serveur (un PNG en « PDF du portail ») et de l'écran (10 Mio + 1, aucune
 * requête), l'issue inconnue (requête coupée : message sous le formulaire, liste relue), la
 * Consultation (liste et téléchargement, pas de formulaire), le brouillon (phrase) et la concordance
 * annuelle déposée (son panneau).
 *
 * Mise en place par l'API (préréglage `with-company`), patron de `vat-return-correction.spec.ts` :
 * jeu suisse, inscription, année précédente (`todayInZurich`, aucune date en dur) en méthode
 * effective, trimestrielle, convenue ; une vente codée au 1er trimestre ; dépôt par l'aide partagée
 * `fileVatReturnViaApi` (84-3b). Fichiers synthétiques produits dans le test (aucune pièce réelle).
 *
 * `seedTestState` remet toute la base à zéro : aucun nettoyage. Un seul fichier, tests en série,
 * état partagé. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le
 * dossier de sortie du test.
 */

test.describe.configure({ mode: 'serial' });

let prec = 0;
let id1 = 0;
/** Une vente codée au taux normal (comptes et code retrouvés au montage). */
let vendre: (ctx: APIRequestContext, date: string, base: string, tva: string) => Promise<number> = async () => 0;

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function capturer(page: Page, testInfo: TestInfo, name: string, testId = 'vat-return-documents'): Promise<void> {
	try {
		await page.getByTestId(testId).first().screenshot({ path: capturePath(testInfo, name) });
	} catch {
		await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
	}
}

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Piece {
	id: number;
	kind: string;
	originalFilename: string;
	sha256: string;
	xmlMatchesSnapshot: boolean | null;
}

async function pieces(ctx: APIRequestContext, id: number): Promise<Piece[]> {
	const r = await ctx.get(`/api/v1/vat-returns/${id}/documents`);
	expect(r.status(), `pièces du décompte ${id} : ${await r.text()}`).toBe(200);
	return (await r.json()) as Piece[];
}

/** Dépose un brouillon lu ; avec l'accusé d'écart seulement si le serveur le demande (patron de `fileVatReturnViaApi`). */
async function deposer(ctx: APIRequestContext, d: { id: number; version: number }, extra: Record<string, unknown>): Promise<void> {
	let f = await ctx.post(`/api/v1/vat-returns/${d.id}/file`, { data: { version: d.version, ...extra } });
	if (f.status() === 409 && ((await f.json()) as { error?: { code?: string } }).error?.code === 'VAT_RETURN_STALE') {
		f = await ctx.post(`/api/v1/vat-returns/${d.id}/file`, { data: { version: d.version, acknowledgeStale: true, ...extra } });
	}
	expect(f.status(), `dépôt du décompte ${d.id} : ${await f.text()}`).toBe(200);
}

const sha256 = (b: Buffer) => createHash('sha256').update(b).digest('hex');

/** Un PDF synthétique (octets de tête `%PDF-1.4`), jamais une pièce réelle. */
const PDF = Buffer.from('%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n% quittance synthétique de recette\n%%EOF\n');
/** Un PNG synthétique : la signature et quelques octets. */
const PNG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0]);

const periode = (page: Page) => page.getByTestId('vat-returns-panel').getByTestId('vat-return-documents');
const toast = (page: Page, texte: string | RegExp) => page.locator('[data-sonner-toast]').filter({ hasText: texte });

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	const page = await browser.newPage();
	await login(page);
	prec = Number(todayInZurich().slice(0, 4)) - 1;
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const { vente: codeVente } = await codesDeRecette(ctx);
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes des pièces', accountType: 'Revenue' });
		const tresorerie = await creerCompte(ctx, { number: `12${k}`, name: 'Banque des pièces', accountType: 'Asset' });
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { startDate: string; endDate: string }[];
		if (!exercices.some((e) => e.startDate <= `${prec}-01-01` && `${prec}-12-31` <= e.endDate)) {
			const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${prec}`, startDate: `${prec}-01-01`, endDate: `${prec}-12-31` } });
			expect(fy.ok(), `exercice : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${prec}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		const a = await ctx.put(`/api/v1/vat-settings/years/${prec}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(a.ok(), `année : ${a.status()} ${await a.text()}`).toBeTruthy();
		const vat = (codeId: number, role: string) => ({ codeId, role, group: 1 });
		vendre = (c, date, base, tva) =>
			saisir(c, {
				entryDate: date,
				journal: 'Ventes',
				description: `Vente du ${date}`,
				lines: [
					{ accountId: tresorerie.id, debit: (Number(base) + Number(tva)).toFixed(2), credit: '0.00' },
					{ accountId: produit.id, debit: '0.00', credit: base, vat: vat(codeVente.id, 'base') },
					{ accountId: tvaDue.id, debit: '0.00', credit: tva, vat: vat(codeVente.id, 'tax') },
				],
			});
		await vendre(ctx, `${prec}-02-10`, '1000.00', '81.00');
		id1 = await fileVatReturnViaApi(ctx, prec, 1);
	} finally {
		await disposeContextSafe(ctx);
		await page.close();
	}
});

test('1 — joindre le PDF du portail, puis le même fichier sous un autre genre', async ({ page }, testInfo) => {
	await login(page);
	await page.goto(`/vat?year=${prec}&period=1`);
	const panneau = periode(page);
	await expect(panneau.getByTestId('vat-return-documents-none')).toBeVisible();
	await expect(panneau.getByTestId('vat-return-documents-form')).toBeVisible();
	await capturer(page, testInfo, 'b-depose-sans-piece');

	await panneau.getByTestId('vat-return-documents-kind-portal_pdf').check();
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({ name: 'quittance-portail.pdf', mimeType: 'application/pdf', buffer: PDF });
	await expect(panneau.getByTestId('vat-return-documents-file-name')).toContainText('quittance-portail.pdf');
	await capturer(page, testInfo, 'c-genre-et-fichier-choisis');
	await panneau.getByTestId('vat-return-documents-submit').click();
	await expect(toast(page, 'Pièce jointe.')).toBeVisible();

	const ctx = await authedApiContext(page);
	let doc: Piece;
	try {
		const liste = await pieces(ctx, id1);
		expect(liste).toHaveLength(1);
		doc = liste[0];
		expect(doc.sha256).toBe(sha256(PDF));
		expect(doc.kind).toBe('portal_pdf');
	} finally {
		await disposeContextSafe(ctx);
	}
	const ligne = panneau.getByTestId(`vat-return-documents-row-${doc.id}`);
	await expect(ligne).toContainText('PDF du portail');
	await expect(ligne).toContainText('quittance-portail.pdf');
	await expect(ligne).toContainText('admin');
	await expect(ligne.getByTestId('vat-return-documents-sha')).toHaveText(`${doc.sha256.slice(0, 12)}…`);
	await expect(ligne.getByTestId('vat-return-documents-sha')).toHaveAttribute('title', doc.sha256);

	// Le même fichier sous « Autre pièce » : avertissement, toujours une seule ligne.
	await panneau.getByTestId('vat-return-documents-kind-other').check();
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({ name: 'autre-nom.pdf', mimeType: 'application/pdf', buffer: PDF });
	await panneau.getByTestId('vat-return-documents-submit').click();
	await expect(toast(page, 'Ce fichier était déjà joint comme PDF du portail')).toBeVisible();
	await capturer(page, testInfo, 'g-deja-joint-autre-genre', 'vat-returns-panel');
	await expect(panneau.getByTestId(/^vat-return-documents-row-/)).toHaveCount(1);
	const ctx2 = await authedApiContext(page);
	try {
		expect(await pieces(ctx2, id1)).toHaveLength(1);
	} finally {
		await disposeContextSafe(ctx2);
	}
});

test('2 — télécharger : nom d’origine et octets', async ({ page }) => {
	await login(page);
	await page.goto(`/vat?year=${prec}&period=1`);
	const panneau = periode(page);
	const bouton = panneau.getByTestId(/^vat-return-documents-download-/).first();
	await expect(bouton).toBeVisible();
	const [telechargement] = await Promise.all([page.waitForEvent('download'), bouton.click()]);
	expect(telechargement.suggestedFilename()).toBe('quittance-portail.pdf');
	const chemin = await telechargement.path();
	expect(readFileSync(chemin!).equals(PDF)).toBe(true);
});

test('3 — Consultation : liste et Télécharger, pas de formulaire d’ajout', async ({ page }, testInfo) => {
	const lecteur = await createUser(page, 'Consultation');
	await login(page, lecteur, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=1`);
	const panneau = periode(page);
	await expect(panneau.getByTestId(/^vat-return-documents-row-/)).toHaveCount(1);
	await expect(panneau.getByTestId(/^vat-return-documents-download-/)).toBeVisible();
	await expect(panneau.getByTestId('vat-return-documents-form')).toHaveCount(0);
	await capturer(page, testInfo, 'i-consultation');
	await clearAuthStorage(page);
});

test('4 — le XML de l’instantané (identique), puis le même à un octet près (avertissement)', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let xml: Buffer;
	try {
		const r = await ctx.get(`/api/v1/vat-returns/${id1}/xml`);
		expect(r.status(), `XML de l'instantané : ${r.status()}`).toBe(200);
		xml = Buffer.from(await r.body());
	} finally {
		await disposeContextSafe(ctx);
	}
	const texte = xml.toString('utf8');
	const m = /> *(\d)/.exec(texte);
	expect(m, 'un chiffre dans un texte du XML').toBeTruthy();
	const pos = m!.index + m![0].length - 1;
	const change = Buffer.from(texte.slice(0, pos) + (m![1] === '9' ? '8' : String(Number(m![1]) + 1)) + texte.slice(pos + 1), 'utf8');
	expect(change.length).toBe(xml.length);

	await page.goto(`/vat?year=${prec}&period=1`);
	const panneau = periode(page);
	await panneau.getByTestId('vat-return-documents-kind-xml_sent').check();
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({ name: 'decompte-envoye.xml', mimeType: 'application/xml', buffer: xml });
	await panneau.getByTestId('vat-return-documents-submit').click();
	await expect(toast(page, 'Pièce jointe.')).toBeVisible();
	const identique = panneau.locator('[data-testid^="vat-return-documents-row-"]').filter({ hasText: 'decompte-envoye.xml' });
	await expect(identique.getByTestId('vat-return-documents-xml-matches')).toHaveText('Identique au XML du dépôt');

	await panneau.getByTestId('vat-return-documents-kind-xml_sent').check();
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({ name: 'decompte-retouche.xml', mimeType: 'application/xml', buffer: change });
	await panneau.getByTestId('vat-return-documents-submit').click();
	await expect(toast(page, 'Ce XML n’est pas celui que Kesh a figé au dépôt').first()).toBeVisible();
	const different = panneau.locator('[data-testid^="vat-return-documents-row-"]').filter({ hasText: 'decompte-retouche.xml' });
	await expect(different.getByTestId('vat-return-documents-xml-differs')).toBeVisible();
	await expect(panneau.getByTestId(/^vat-return-documents-row-/)).toHaveCount(3);
	await capturer(page, testInfo, 'f-liste-xml-identique-different-pdf');
});

test('5 — refus réels : PNG en « PDF du portail » (serveur), 10 Mio + 1 (écran, aucune requête), issue inconnue', async ({ page }, testInfo) => {
	await login(page);
	await page.goto(`/vat?year=${prec}&period=1`);
	const panneau = periode(page);
	await expect(panneau.getByTestId(/^vat-return-documents-row-/)).toHaveCount(3);

	// Le serveur juge le type au contenu.
	await panneau.getByTestId('vat-return-documents-kind-portal_pdf').check();
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({ name: 'photo.pdf', mimeType: 'application/pdf', buffer: PNG });
	const refus = page.waitForResponse((r) => r.url().endsWith(`/api/v1/vat-returns/${id1}/documents`) && r.request().method() === 'POST');
	await panneau.getByTestId('vat-return-documents-submit').click();
	expect((await refus).status()).toBe(400);
	await expect(panneau.getByTestId('vat-return-documents-form-error')).toBeVisible();
	await expect(panneau.getByTestId('vat-return-documents-invalid-type-hint')).toContainText('Vérifiez le genre choisi');
	await expect(panneau.getByTestId('vat-return-documents-file-name')).toContainText('photo.pdf');
	await capturer(page, testInfo, 'e-refus-de-type-serveur');
	await expect(panneau.getByTestId(/^vat-return-documents-row-/)).toHaveCount(3);

	// L'écran refuse au-delà de la borne, sans requête.
	let envois = 0;
	page.on('request', (r) => {
		if (r.method() === 'POST' && r.url().includes('/documents')) envois += 1;
	});
	await panneau.getByTestId('vat-return-documents-kind-other').check();
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({
		name: 'trop-grand.pdf',
		mimeType: 'application/pdf',
		buffer: Buffer.alloc(10 * 1024 * 1024 + 1, 0x25),
	});
	await expect(panneau.getByTestId('vat-return-documents-form-error')).toContainText('Ce fichier dépasse');
	await expect(panneau.getByTestId('vat-return-documents-submit')).toBeDisabled();
	await capturer(page, testInfo, 'd-refus-de-taille-ecran');
	expect(envois).toBe(0);

	// Issue inconnue : la requête coupée, le message sous le formulaire, la liste relue.
	await page.route(`**/api/v1/vat-returns/${id1}/documents`, (route) =>
		route.request().method() === 'POST' ? route.abort('connectionreset') : route.continue(),
	);
	await panneau.getByTestId('vat-return-documents-file-input').setInputFiles({ name: 'coupure.pdf', mimeType: 'application/pdf', buffer: Buffer.concat([PDF, Buffer.from('% coupure\n')]) });
	const relecture = page.waitForResponse((r) => r.url().endsWith(`/api/v1/vat-returns/${id1}/documents`) && r.request().method() === 'GET');
	await panneau.getByTestId('vat-return-documents-submit').click();
	await expect(panneau.getByTestId('vat-return-documents-form-error')).toContainText('La réponse n’est pas arrivée');
	await relecture;
	await expect(panneau.getByTestId('vat-return-documents-file-name')).toContainText('coupure.pdf');
	await capturer(page, testInfo, 'h-issue-inconnue');
	await page.unroute(`**/api/v1/vat-returns/${id1}/documents`);
});

test('6 — brouillon (phrase), puis la concordance annuelle déposée et son panneau', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let brouillon: { id: number; version: number };
	try {
		const c = await ctx.post('/api/v1/vat-returns', { data: { year: prec, period: 2 } });
		expect(c.status(), `brouillon T2 : ${await c.text()}`).toBe(201);
		brouillon = (await c.json()) as { id: number; version: number };
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/vat?year=${prec}&period=2`);
	await expect(periode(page).getByTestId('vat-return-documents-after-filing')).toHaveText(
		'Les pièces se joignent une fois le décompte déposé.',
	);
	await expect(periode(page).getByTestId('vat-return-documents-form')).toHaveCount(0);
	await capturer(page, testInfo, 'a-brouillon');

	const ctx2 = await authedApiContext(page);
	let annualId = 0;
	try {
		await deposer(ctx2, brouillon, {});
		await fileVatReturnViaApi(ctx2, prec, 3);
		await fileVatReturnViaApi(ctx2, prec, 4);
		// Une concordance sans différence ne se dépose pas : T2 rouvert, une vente oubliée ajoutée.
		const v = (await (await ctx2.get(`/api/v1/vat-returns/${brouillon.id}`)).json()) as { version: number };
		const ro = await ctx2.post(`/api/v1/vat-returns/${brouillon.id}/reopen`, { data: { version: v.version, motif: 'Recette E2E des pièces' } });
		expect(ro.status(), `réouverture T2 : ${await ro.text()}`).toBe(200);
		await vendre(ctx2, `${prec}-05-15`, '200.00', '16.20');
		const a = await ctx2.post('/api/v1/vat-returns', { data: { year: prec, period: 0, kind: 'annual' } });
		expect(a.status(), `concordance : ${await a.text()}`).toBe(201);
		const annuel = (await a.json()) as { id: number; version: number };
		await deposer(ctx2, annuel, { acknowledgeIrreversible: true });
		annualId = annuel.id;
	} finally {
		await disposeContextSafe(ctx2);
	}

	await page.goto(`/vat?year=${prec}&period=1`);
	const concordance = page.getByTestId('vat-returns-annual-filed').getByTestId('vat-return-documents');
	await expect(concordance.getByTestId('vat-return-documents-none')).toBeVisible();
	await concordance.getByTestId('vat-return-documents-kind-portal_pdf').check();
	await concordance
		.getByTestId('vat-return-documents-file-input')
		.setInputFiles({ name: 'confirmation-concordance.pdf', mimeType: 'application/pdf', buffer: Buffer.concat([PDF, Buffer.from('% concordance\n')]) });
	await concordance.getByTestId('vat-return-documents-submit').click();
	await expect(concordance.getByTestId(/^vat-return-documents-row-/)).toHaveCount(1);
	const ctx3 = await authedApiContext(page);
	try {
		expect(await pieces(ctx3, annualId)).toHaveLength(1);
	} finally {
		await disposeContextSafe(ctx3);
	}
	await capturer(page, testInfo, 'j-concordance-deposee', 'vat-returns-annual-filed');
});
