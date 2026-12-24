import path from 'node:path';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

/**
 * Story 84-4b (AC-19, AC-20) — corriger un décompte de TVA déposé depuis l'écran *Mensuel →
 * Décompte TVA* : la fiche d'écriture mène au décompte, l'Administrateur rouvre (motif contrôlé,
 * audit), l'écriture se corrige, le rectificatif se prépare (écart égal à celui du serveur, XML de
 * type 2), se dépose (la version 1 passe « Remplacée »), la version 1 se relit (chiffres et XML de son
 * instantané), un refus `already_reopened` après une réouverture dans le dos de l'écran, un
 * rectificatif sans correction (« Aucun écart »), le Comptable et la Consultation.
 *
 * Mise en place par l'API (préréglage `with-company`) : jeu suisse, inscription, année précédente
 * (`todayInZurich`, aucune date en dur) en méthode effective, trimestrielle, convenue ; codes
 * retrouvés par genre, chiffre et catégorie ; une vente codée au taux normal avec sa ligne de TVA au
 * 1er trimestre ; dépôt des 1er et 2e trimestres par l'aide partagée `fileVatReturnViaApi` (84-3b).
 * La correction de l'écriture passe par l'API (C-4b-6). La réouverture après une concordance
 * déposée n'est pas atteignable avant 84-5 (D-5) : testée en Vitest.
 *
 * ⚠️ Aucun nettoyage des réglages TVA en fin de spec (un décompte déposé les fige) ; la spec suivante
 * repart de `seedTestState`. Un seul test séquentiel, état partagé. Captures (thème clair) dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de sortie du test.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function capturer(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.evaluate(() => window.scrollTo(0, 0));
	try {
		await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
	} catch {
		await page.screenshot({ path: capturePath(testInfo, name) });
	}
}

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function axeSansViolation(page: Page, selector: string): Promise<void> {
	const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include(selector).analyze();
	expect(axe.violations.map((v) => ({ id: v.id, cibles: v.nodes.map((n) => n.target.join(' ')) }))).toEqual([]);
}

/** Un montant suisse comme l'écran l'affiche (`formatReportAmount`). */
function suisse(v: string): string {
	const [e, f = ''] = Number(v).toFixed(2).split('.');
	const neg = e.startsWith('-');
	const groupe = (neg ? e.slice(1) : e).replace(/\B(?=(\d{3})+(?!\d))/g, '’');
	return `${neg ? '-' : ''}${groupe}.${f}`;
}

/** Un écart signé comme l'écran l'affiche (`formatSignedAmount`). */
function signe(v: string): string {
	if (Number(v) === 0) return suisse('0');
	return Number(v) > 0 ? `+${suisse(v)}` : suisse(v);
}

interface Ecriture {
	id: number;
	entryDate: string;
	journal: string;
	description: string;
	version: number;
	lines: { accountId: number; debit: string; credit: string; vat?: Record<string, unknown> | null }[];
}

/** Le corps d'un `PUT` depuis une écriture relue ; `changer` transforme ses lignes. */
async function corpsDeModification(
	ctx: APIRequestContext,
	id: number,
	changer: (e: Ecriture) => Partial<Ecriture>,
): Promise<Record<string, unknown>> {
	const e = (await (await ctx.get(`/api/v1/journal-entries/${id}`)).json()) as Ecriture;
	const c = { ...e, ...changer(e) };
	return {
		entryDate: c.entryDate,
		journal: c.journal,
		description: c.description,
		version: c.version,
		lines: c.lines.map((l) => ({ accountId: l.accountId, debit: l.debit, credit: l.credit, ...(l.vat ? { vat: l.vat } : {}) })),
	};
}

interface Detail {
	id: number;
	version: number;
	revision: number;
	status: string;
	xmlSha256: string | null;
	figures: { box: number; amount: string }[];
	delta: { figures: { box: number; delta: string }[] } | null;
}

test('rectificatif d’un décompte TVA : rouvrir, corriger, écart, déposer, historique, refus, rôles', async ({ page, browser }, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	const prec = Number(todayInZurich().slice(0, 4)) - 1;
	const k = Date.now().toString().slice(-5);

	// ---------------------------------------------------------------- mise en place (API)
	let vente = 0;
	let produitId = 0;
	let tvaDueId = 0;
	let tresorerieId = 0;
	let id1 = 0;
	const ctx = await authedApiContext(page);
	try {
		const { vente: codeVente } = await codesDeRecette(ctx);
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes rectifiées', accountType: 'Revenue' });
		const tresorerie = await creerCompte(ctx, { number: `12${k}`, name: 'Banque du rectificatif', accountType: 'Asset' });
		produitId = produit.id;
		tvaDueId = tvaDue.id;
		tresorerieId = tresorerie.id;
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
		vente = await saisir(ctx, {
			entryDate: `${prec}-02-10`,
			journal: 'Ventes',
			description: 'Vente du premier trimestre',
			lines: [
				{ accountId: tresorerie.id, debit: '1081.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat(codeVente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(codeVente.id, 'tax') },
			],
		});
		id1 = await fileVatReturnViaApi(ctx, prec, 1);
		await fileVatReturnViaApi(ctx, prec, 2);
		// Avant la réouverture, le montant de l'écriture comptée est refusé par le gel.
		const montant = await corpsDeModification(ctx, vente, (e) => ({
			lines: e.lines.map((l) =>
				l.accountId === produitId ? { ...l, credit: '1200.00' } : l.accountId === tresorerieId ? { ...l, debit: '1281.00' } : l,
			),
		}));
		const refus = await ctx.put(`/api/v1/journal-entries/${vente}`, { data: montant });
		expect(refus.status()).toBe(409);
		expect(((await refus.json()) as { error: { code: string } }).error.code).toBe('VAT_RETURN_FROZEN');
	} finally {
		await disposeContextSafe(ctx);
	}

	const panneau = page.getByTestId('vat-returns-panel');
	const statut = (n: number) => page.getByTestId(`vat-returns-overview-status-${n}`);

	// (1) La période déposée : Rouvrir (Administrateur) ; la fiche de l'écriture mène au décompte.
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(statut(1)).toContainText('Déposée');
	await expect(page.getByTestId('vat-return-reopen')).toBeVisible();
	await capturer(page, testInfo, '01-periode-deposee-bouton-rouvrir');
	await page.goto(`/journal-entries/${vente}`);
	const lien = page.getByTestId('edit-permission-vat-return-link');
	await expect(lien).toBeVisible();
	await expect(page.getByTestId('edit-permission-vat-return-remedy')).toContainText('rouvre le décompte déposé de cette période');
	await capturer(page, testInfo, '12-fiche-ecriture-lien-decompte');
	await lien.click();
	// Version courante : la vue de la période, `returnId` retiré de l'adresse.
	await expect(page).toHaveURL(new RegExp(`/vat\\?year=${prec}&period=1$`));
	await expect(page.getByTestId('vat-return-reopen')).toBeVisible();

	// (2) Rouvrir : motif vide, trop long, puis valide.
	await page.getByTestId('vat-return-reopen').click();
	const motif = page.getByTestId('vat-return-reopen-motif');
	const confirmer = page.getByTestId('vat-return-reopen-confirm');
	await expect(motif).toBeEnabled();
	await expect(confirmer).toBeDisabled();
	await page.getByTestId('vat-return-reopen-dialog').screenshot({ path: capturePath(testInfo, '02-dialogue-reouverture-motif-vide') });
	// Revue de code P1 (L6) : axe à zéro violation sur le dialogue ouvert.
	await axeSansViolation(page, '[data-testid="vat-return-reopen-dialog"]');
	await motif.fill('a'.repeat(501));
	await expect(confirmer).toBeDisabled();
	await motif.fill('   Vente au mauvais montant   ');
	await expect(confirmer).toBeEnabled();
	await confirmer.click();
	await expect(page.getByTestId('vat-return-reopen-dialog')).toBeHidden();
	await expect(statut(1)).toContainText('Rouverte');
	await expect(page.getByTestId('vat-returns-reopened-by')).toContainText('par admin : Vente au mauvais montant');
	await capturer(page, testInfo, '04-periode-rouverte-avec-avertissements');
	const ctx2 = await authedApiContext(page);
	try {
		const lu = await ctx2.get(`/api/v1/audit-log?entityType=vat_return&entityId=${id1}`);
		expect(lu.ok(), `journal d'audit : ${lu.status()}`).toBeTruthy();
		const items = (await lu.json()).items as { action: string; details: { motif?: string } }[];
		const e = items.find((i) => i.action === 'vat_return.reopened');
		expect(e?.details.motif).toBe('Vente au mauvais montant');

		// (3) Corriger l'écriture (C-4b-6) : le PUT passe maintenant.
		const corps = await corpsDeModification(ctx2, vente, (en) => ({
			lines: en.lines.map((l) =>
				l.accountId === produitId
					? { ...l, credit: '1200.00' }
					: l.accountId === tvaDueId
						? { ...l, credit: '97.20' }
						: l.accountId === tresorerieId
							? { ...l, debit: '1297.20' }
							: l,
			),
		}));
		const p = await ctx2.put(`/api/v1/journal-entries/${vente}`, { data: corps });
		expect(p.status(), `correction de la vente : ${await p.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.goto(`/journal-entries/${vente}`);
	await expect(page.getByRole('heading').first()).toBeVisible();
	await expect(page.getByTestId('edit-permission-vat-return-link')).toHaveCount(0);

	// (4) Préparer le rectificatif : brouillon v2, écart égal à celui du serveur, XML de type 2.
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(page.getByTestId('vat-returns-prepare-correction-hint')).toBeVisible();
	await page.getByTestId('vat-return-prepare-correction').click();
	const brouillon = page.getByTestId('vat-returns-draft');
	await expect(brouillon).toBeVisible();
	await expect(page.getByTestId('vat-returns-draft-title')).toContainText('Brouillon du rectificatif — version 2');
	await expect(page.getByTestId('vat-returns-correction-replaces')).toContainText('remplace la version 1');
	let id2 = 0;
	let detail2: Detail;
	const ctx4 = await authedApiContext(page);
	try {
		const liste = (await (await ctx4.get(`/api/v1/vat-returns?year=${prec}`)).json()) as {
			periods: { number: number; filing: { draftId: number | null } }[];
		};
		id2 = liste.periods.find((p) => p.number === 1)!.filing.draftId!;
		detail2 = (await (await ctx4.get(`/api/v1/vat-returns/${id2}`)).json()) as Detail;
	} finally {
		await disposeContextSafe(ctx4);
	}
	const nonNuls = detail2.delta!.figures.filter((f) => Number(f.delta) !== 0);
	expect(nonNuls.map((f) => f.box)).toContain(200);
	for (const f of nonNuls) {
		await expect(page.locator(`[data-testid="vat-return-delta-row"][data-box="${f.box}"]`).getByTestId('vat-return-delta-amount')).toHaveText(
			signe(f.delta),
		);
	}
	await capturer(page, testInfo, '05-brouillon-rectificatif-et-ecart');
	const dl2 = page.waitForEvent('download');
	await brouillon.getByTestId('vat-returns-download-xml').click();
	const fichier2 = await dl2;
	expect(fichier2.suggestedFilename()).toMatch(/-rectificatif/);
	expect(readFileSync((await fichier2.path())!).toString('utf8')).toMatch(/typeOfSubmission>\s*2\s*</);

	// (5) Déposer : avertissement du remplacement, puis v1 « Remplacée », v2 « Déposée — fait foi ».
	await page.getByTestId('vat-returns-file').click();
	await expect(page.getByTestId('vat-returns-file-correction-warning')).toContainText('La version 1 sera remplacée');
	await page.getByTestId('vat-returns-file-dialog').screenshot({ path: capturePath(testInfo, '06-confirmation-depot-rectificatif') });
	await page.getByTestId('vat-returns-file-confirm-button').click();
	const ignorer = page.getByTestId('vat-returns-lock-skip');
	const fermer = page.getByTestId('vat-returns-file-close');
	await expect(ignorer.or(fermer).or(page.getByTestId('vat-returns-filed-view')).first()).toBeVisible();
	if (await ignorer.isVisible()) await ignorer.click();
	else if (await fermer.isVisible()) await fermer.click();
	await expect(page.getByTestId('vat-returns-file-dialog')).toBeHidden();
	await expect(statut(1)).toContainText('Déposée');
	const historique = page.getByTestId('vat-return-history');
	await expect(historique.locator(`[data-testid="vat-return-history-row"][data-id="${id1}"]`)).toContainText('Remplacée');
	const ligne2 = historique.locator(`[data-testid="vat-return-history-row"][data-id="${id2}"]`);
	await expect(ligne2).toContainText('Déposée');
	await expect(ligne2.getByTestId('vat-return-history-authoritative')).toContainText('fait foi');
	await capturer(page, testInfo, '07-historique-apres-depot');

	// (6) Lire v1 : chiffres de son instantané, XML de type 1 à l'empreinte déposée ; Retour.
	let detail1: Detail;
	const ctx6 = await authedApiContext(page);
	try {
		detail1 = (await (await ctx6.get(`/api/v1/vat-returns/${id1}`)).json()) as Detail;
	} finally {
		await disposeContextSafe(ctx6);
	}
	await page.getByTestId(`vat-return-history-open-${id1}`).click();
	await expect(page).toHaveURL(new RegExp(`returnId=${id1}`));
	const version = page.getByTestId('vat-return-version');
	await expect(version).toContainText('Version 1 — Remplacée');
	const c200v1 = detail1.figures.find((f) => f.box === 200)!.amount;
	const c200v2 = detail2.figures.find((f) => f.box === 200)!.amount;
	expect(c200v1).not.toBe(c200v2);
	await expect(version.getByTestId('vat-returns-filed-figures-row-200')).toContainText(suisse(c200v1));
	for (const t of ['vat-return-reopen', 'vat-returns-file', 'vat-returns-delete', 'vat-return-prepare-correction']) {
		await expect(page.getByTestId(t)).toHaveCount(0);
	}
	const dl1 = page.waitForEvent('download');
	await version.getByTestId('vat-returns-download-xml').click();
	const octets1 = readFileSync((await (await dl1).path())!);
	expect(octets1.toString('utf8')).toMatch(/typeOfSubmission>\s*1\s*</);
	expect(createHash('sha256').update(octets1).digest('hex')).toBe(detail1.xmlSha256);
	await capturer(page, testInfo, '08-lecture-version-remplacee');
	await page.goBack();
	await expect(page.getByTestId('vat-return-version')).toHaveCount(0);
	await expect(panneau).toBeVisible();

	// (7) Refus : dialogue ouvert sur v2, réouverture de v2 dans le dos de l'écran, confirmation.
	await page.getByTestId('vat-return-reopen').click();
	await expect(page.getByTestId('vat-return-reopen-motif')).toBeEnabled();
	await page.getByTestId('vat-return-reopen-motif').fill('Seconde erreur');
	const ctx7 = await authedApiContext(page);
	try {
		const v2 = (await (await ctx7.get(`/api/v1/vat-returns/${id2}`)).json()) as Detail;
		const r = await ctx7.post(`/api/v1/vat-returns/${id2}/reopen`, { data: { version: v2.version, motif: 'Réouverture ailleurs' } });
		expect(r.status(), `réouverture par l'API : ${await r.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx7);
	}
	await page.getByTestId('vat-return-reopen-confirm').click();
	await expect(page.getByTestId('vat-returns-message')).toBeVisible();
	await expect(statut(1)).toContainText('Rouverte');
	await capturer(page, testInfo, '03-dialogue-reouverture-refus');
	// Un rectificatif préparé sans correction : « Aucun écart », puis supprimé (la période reste rouverte).
	await page.getByTestId('vat-return-prepare-correction').click();
	await expect(page.getByTestId('vat-return-delta-none')).toBeVisible();
	await capturer(page, testInfo, '09-ecart-aucun');
	await page.getByTestId('vat-returns-delete').click();
	await page.getByTestId('vat-returns-delete-confirm').click();
	await expect(page.getByTestId('vat-returns-draft')).toHaveCount(0);
	await expect(statut(1)).toContainText('Rouverte');
	await expect(page.getByTestId('vat-return-prepare-correction')).toBeVisible();

	// (9) Axe à zéro violation sur l'état peuplé (panneau et historique).
	await axeSansViolation(page, '[data-testid="vat-returns-section"]');

	// (8) Le Comptable : pas de Rouvrir (T2 déposé), la phrase ; Préparer offert sur T1 rouvert.
	await clearAuthStorage(page);
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=2`);
	await expect(statut(2)).toContainText('Déposée');
	await expect(page.getByTestId('vat-return-reopen')).toHaveCount(0);
	await expect(page.getByTestId('vat-returns-reopen-ask-admin')).toContainText('un administrateur doit le rouvrir');
	await capturer(page, testInfo, '10-comptable-sans-rouvrir');
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(page.getByTestId('vat-return-prepare-correction')).toBeVisible();

	// La Consultation : historique et lecture, aucun geste. Dans une page neuve : après trois
	// téléchargements et quatre connexions, la page du test épuisait ses ressources
	// (`net::ERR_INSUFFICIENT_RESOURCES` au chargement de /login, constaté deux fois).
	await clearAuthStorage(page);
	const neuve = await browser.newPage({ baseURL: testInfo.project.use.baseURL });
	try {
		const consultation = await createUser(neuve, 'Consultation');
		await login(neuve, consultation, USER_PASSWORD);
		await neuve.goto(`/vat?year=${prec}&period=1`);
		await expect(neuve.getByTestId('vat-return-history')).toBeVisible();
		for (const t of ['vat-return-reopen', 'vat-return-prepare-correction', 'vat-returns-file', 'vat-returns-delete']) {
			await expect(neuve.getByTestId(t)).toHaveCount(0);
		}
		await neuve.getByTestId(`vat-return-history-open-${id1}`).click();
		await expect(neuve.getByTestId('vat-return-version')).toContainText('Version 1');
		await capturer(neuve, testInfo, '11-consultation-historique');
	} finally {
		await neuve.close();
	}
});
