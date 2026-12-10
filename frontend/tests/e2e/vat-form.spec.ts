import path from 'node:path';
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 83-2b (AC-14, AC-15) — l'écran *Mensuel → Décompte TVA*.
 *
 * Mise en place par l'API (préréglage `with-company`) : jeu suisse, comptes de rôle de TVA,
 * exercice de l'année précédente, inscription dès le 1er janvier de l'année précédente,
 * années précédente et du jour en méthode effective, trimestrielle, convenue ; l'année
 * **suivante** en TDFN (périodes indisponibles : l'API refuse une année non couverte, et la
 * spec de saisie emploie déjà l'année suivante). Les codes se retrouvent **par genre, chiffre
 * et catégorie** (`GET /vat-codes`), jamais par leur nom.
 *
 * Écritures codées du 2e trimestre de l'année précédente : une vente au taux normal avec sa
 * ligne de TVA, une diminution (code de chiffre 235), un achat avec impôt préalable. Au 1er
 * trimestre, une vente codée, puis l'inscription reportée au lendemain de son écriture →
 * `VAT_FORM_LINE_OUTSIDE_REGISTRATION` (bloquant).
 *
 * Un seul test séquentiel, état partagé. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR`
 * s'il est posé, sinon dans le dossier de sortie du test.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

/** Capture pleine page, prise en haut de page : l'en-tête collant ne se peint pas au milieu après un défilement. */
async function capturer(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
}

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Compte {
	id: number;
	number: string;
}
interface Code {
	id: number;
	kind: string;
	formBox: number | null;
	rateCategory: string | null;
	deductiblePct: string;
	active: boolean;
	jurisdiction?: string;
}
interface Periode {
	number: number;
	calendarFrom: string;
	provisional: boolean;
	available: boolean;
}
interface Formulaire {
	figures: { box: number; amount: string }[];
	suppliesPerRate: { box: number; rate: string; base: string; tax: string }[];
	totals: { taxDue: string; inputTax: string };
	lines: { lineId: number; entryId: number; contributions: unknown[] }[];
}

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

async function compteDeRole(ctx: APIRequestContext, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { role: string | null })[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

async function saisir(ctx: APIRequestContext, data: Record<string, unknown>): Promise<number> {
	const r = await ctx.post('/api/v1/journal-entries', { data });
	expect(r.status(), `écriture : ${await r.text()}`).toBe(201);
	return ((await r.json()) as { id: number }).id;
}

/** Un montant suisse comme l'écran l'affiche (`formatReportAmount`) : deux décimales, apostrophe. */
function suisse(v: string): string {
	const [e, f = ''] = Number(v).toFixed(2).split('.');
	const neg = e.startsWith('-');
	const groupe = (neg ? e.slice(1) : e).replace(/\B(?=(\d{3})+(?!\d))/g, '’');
	return `${neg ? '-' : ''}${groupe}.${f}`;
}

/** La règle de la période par défaut (AC-3), calculée dans le test depuis les listes de l'API. */
function periodeParDefaut(listes: { year: number; periods: Periode[] }[], aujourdhui: string): { year: number; period: number } {
	const plusRecente = (ps: Periode[]) => ps.reduce<Periode | undefined>((a, p) => (!a || p.number > a.number ? p : a), undefined);
	let repli: { year: number; period: number } | null = null;
	for (const l of listes) {
		const close = plusRecente(l.periods.filter((p) => p.available && !p.provisional));
		if (close) return { year: l.year, period: close.number };
		const prov = plusRecente(l.periods.filter((p) => p.available && p.calendarFrom <= aujourdhui));
		if (!repli && prov) repli = { year: l.year, period: prov.number };
	}
	if (repli) return repli;
	throw new Error('aucune période disponible');
}

async function axeSansViolation(page: Page, selector: string): Promise<void> {
	const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include(selector).analyze();
	expect(axe.violations.map((v) => ({ id: v.id, cibles: v.nodes.map((n) => n.target.join(' ')) }))).toEqual([]);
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

test('décompte TVA : défaut, chiffres, détail, provisoire, avertissement, exports, indisponible, vide, rôles', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const aujourdhui = todayInZurich();
	const annee = Number(aujourdhui.slice(0, 4));
	const prec = annee - 1;
	const suiv = annee + 1;
	const k = Date.now().toString().slice(-5);

	// (0) Avant toute mise en place : aucune année réglée, lien vers les réglages (Administrateur).
	const ctx0 = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx0);
	} finally {
		await disposeContextSafe(ctx0);
	}
	await page.goto('/vat');
	const vide = page.getByTestId('vat-form-no-year');
	await expect(vide).toBeVisible();
	await expect(vide.getByRole('link')).toHaveAttribute('href', '/settings/vat');
	await capturer(page, testInfo, '05-aucune-annee-reglee');

	// Mise en place.
	let inscription: { id: number };
	let venteHors = 0;
	const ctx = await authedApiContext(page);
	try {
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok() || jeu.status() === 409, `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as Code[];
		const ch = (c: Code) => c.active && (c.jurisdiction ?? 'CH') === 'CH';
		const vente = codes.find((c) => ch(c) && c.kind === 'sale' && c.formBox === null && c.rateCategory === 'normal')!;
		const diminution = codes.find((c) => ch(c) && c.kind === 'sale' && c.formBox === 235 && c.rateCategory === 'normal')!;
		const achat = codes.find(
			(c) => ch(c) && c.kind === 'purchase' && c.formBox === 400 && c.rateCategory === 'normal' && Number(c.deductiblePct) === 100,
		)!;
		expect(vente && diminution && achat, 'codes du jeu suisse retrouvés par genre et chiffre').toBeTruthy();
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes de marchandises', accountType: 'Revenue' });
		const charge = await creerCompte(ctx, { number: `48${k}`, name: 'Achats de marchandises', accountType: 'Expense' });
		const tresorerie = await creerCompte(ctx, { number: `10${k}`, name: 'Banque de recette', accountType: 'Asset' });
		// L'exercice de l'année précédente, créé s'il manque (le préréglage peut déjà le porter).
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { startDate: string; endDate: string }[];
		if (!exercices.some((e) => e.startDate <= `${prec}-01-01` && `${prec}-12-31` <= e.endDate)) {
			const fy = await ctx.post('/api/v1/fiscal-years', {
				data: { name: `Exercice ${prec}`, startDate: `${prec}-01-01`, endDate: `${prec}-12-31` },
			});
			expect(fy.ok(), `exercice ${prec} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${prec}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		inscription = (await r.json()) as { id: number };
		for (const y of [prec, annee]) {
			const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
			});
			expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
		}
		const t = await ctx.put(`/api/v1/vat-settings/years/${suiv}`, {
			data: { method: 'net_tax_rate', periodicity: 'half_yearly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(t.ok(), `année TDFN ${suiv} : ${t.status()} ${await t.text()}`).toBeTruthy();

		const vat = (codeId: number, role: string) => ({ codeId, role, group: 1 });
		// 2e trimestre : vente, diminution, achat.
		await saisir(ctx, {
			entryDate: `${prec}-05-10`,
			journal: 'Ventes',
			description: 'Vente de marchandises',
			lines: [
				{ accountId: tresorerie.id, debit: '1081.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat(vente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(vente.id, 'tax') },
			],
		});
		await saisir(ctx, {
			entryDate: `${prec}-05-20`,
			journal: 'Ventes',
			description: 'Rabais accordé sur une vente',
			lines: [
				{ accountId: produit.id, debit: '100.00', credit: '0.00', vat: vat(diminution.id, 'base') },
				{ accountId: tvaDue.id, debit: '8.10', credit: '0.00', vat: vat(diminution.id, 'tax') },
				{ accountId: tresorerie.id, debit: '0.00', credit: '108.10' },
			],
		});
		await saisir(ctx, {
			entryDate: `${prec}-06-05`,
			journal: 'Achats',
			description: 'Achat de marchandises',
			lines: [
				{ accountId: charge.id, debit: '200.00', credit: '0.00', vat: vat(achat.id, 'base') },
				{ accountId: prealable.id, debit: '16.20', credit: '0.00', vat: vat(achat.id, 'tax') },
				{ accountId: tresorerie.id, debit: '0.00', credit: '216.20' },
			],
		});
		// 1er trimestre : une vente, puis l'inscription reportée au lendemain.
		venteHors = await saisir(ctx, {
			entryDate: `${prec}-01-15`,
			journal: 'Ventes',
			description: 'Vente avant l’inscription au registre',
			lines: [
				{ accountId: tresorerie.id, debit: '108.10', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '100.00', vat: vat(vente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '8.10', vat: vat(vente.id, 'tax') },
			],
		});
		// Story 83-5b : 4e trimestre, une vente à base déclarée de quatre décimales — le fichier
		// XML la refuse (`422 VAT_XML_REJECTED`, `KESH_AMOUNT_NOT_IN_CENTS`).
		await saisir(ctx, {
			entryDate: `${prec}-11-10`,
			journal: 'Ventes',
			description: 'Vente à base déclarée',
			lines: [
				{ accountId: tresorerie.id, debit: '8.10', credit: '0.00' },
				{ accountId: tvaDue.id, debit: '0.00', credit: '8.10', vat: { ...vat(vente.id, 'tax'), baseAmount: '100.0050' } },
			],
		});
		const reglages = (await (await ctx.get('/api/v1/vat-settings')).json()) as {
			registrations: { id: number; version: number }[];
		};
		const version = reglages.registrations.find((x) => x.id === inscription.id)!.version;
		const p = await ctx.put(`/api/v1/vat-settings/registrations/${inscription.id}`, {
			data: {
				registeredFrom: `${prec}-01-16`,
				registeredTo: null,
				vatNumber: 'CHE-109.322.551',
				version,
				reason: 'Recette E2E : inscription reportée',
			},
		});
		expect(p.ok(), `inscription reportée : ${p.status()} ${await p.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}

	// (1) La navigation mène à /vat, période par défaut calculée depuis les listes de l'API.
	const lecture = await authedApiContext(page);
	let attendu: { year: number; period: number };
	let form: Formulaire;
	let nomPdf: string | null;
	let nomCsv: string | null;
	try {
		const listes = [];
		for (const y of [suiv, annee, prec]) {
			listes.push({ year: y, periods: ((await (await lecture.get(`/api/v1/vat-periods/${y}`)).json()) as { periods: Periode[] }).periods });
		}
		attendu = periodeParDefaut(listes, aujourdhui);
		form = (await (await lecture.get(`/api/v1/vat-periods/${prec}/2/form`)).json()) as Formulaire;
		const cd = async (f: string) =>
			(await lecture.get(`/api/v1/vat-periods/${prec}/2/form/export?format=${f}`)).headers()['content-disposition'] ?? null;
		nomPdf = await cd('pdf');
		nomCsv = await cd('csv');
	} finally {
		await disposeContextSafe(lecture);
	}
	await page.goto('/');
	const mensuel = page.locator('nav[aria-label="Navigation principale"] [data-testid="nav-group-mensuel-toggle"]');
	if ((await mensuel.getAttribute('aria-expanded')) === 'false') await mensuel.click();
	const lien = page.locator('nav[aria-label="Navigation principale"] [data-testid="nav-link-vat"]');
	await expect(lien).toHaveText(/Décompte TVA/);
	await lien.click();
	await expect(page).toHaveURL(new RegExp(`/vat\\?year=${attendu.year}&period=${attendu.period}$`));
	await capturer(page, testInfo, '08-navigation-mensuel');

	// (2) Le 2e trimestre de l'année précédente : 200, 3xx, 400, 500 égaux au JSON.
	await page.goto(`/vat?year=${prec}&period=2`);
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	const chiffre = (box: number) => form.figures.find((f) => f.box === box)!.amount;
	await expect(page.getByTestId('vat-form-box-button-200')).toHaveText(suisse(chiffre(200)));
	const l3xx = form.suppliesPerRate[0];
	expect(l3xx, 'une ligne 3xx').toBeTruthy();
	const bouton3xx = page.getByTestId(`vat-form-box-button-${l3xx.box}-${l3xx.rate}`);
	await expect(bouton3xx).toHaveText(suisse(l3xx.tax));
	await expect(page.getByTestId('vat-form-box-button-400')).toHaveText(suisse(chiffre(400)));
	await expect(page.getByTestId('vat-form-row-payable')).toContainText(suisse(chiffre(500)));
	await capturer(page, testInfo, '01-formulaire-periode-close');
	// (9) Axe à zéro violation, état peuplé.
	await axeSansViolation(page, 'main');

	// (3) Détail du 3xx : totaux base et impôt = ligne du chiffre ; lien d'écriture ; Retour.
	await bouton3xx.click();
	const detail = page.getByTestId('vat-form-detail');
	await expect(detail).toBeVisible();
	await expect(page).toHaveURL(new RegExp(`box=${l3xx.box}&rate=`));
	expect(Number(await page.getByTestId('vat-form-detail-total-base').getAttribute('data-value'))).toBe(Number(l3xx.base));
	expect(Number(await page.getByTestId('vat-form-detail-total-tax').getAttribute('data-value'))).toBe(Number(l3xx.tax));
	await capturer(page, testInfo, '02-detail-chiffre-3xx');
	const adresseDetail = page.url();
	const lienEcriture = detail.locator('a[data-testid^="vat-form-line-entry-"]').first();
	await lienEcriture.scrollIntoViewIfNeeded();
	const defilement = await page.evaluate(() => window.scrollY);
	await lienEcriture.click();
	await expect(page).toHaveURL(/\/journal-entries\/\d+\?lineId=\d+/);
	await expect(page.getByTestId('entry-line-highlighted')).toBeVisible();
	await page.goBack();
	await expect(page).toHaveURL(adresseDetail);
	await expect(page.getByTestId('vat-form-detail')).toBeVisible();
	// Le Retour restitue le défilement (AC-2) : au plus quelques pixels d'écart avec celui d'avant le lien.
	await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThanOrEqual(defilement - 5);

	// (6) PDF et CSV : nom du serveur, CSV commençant par le BOM et l'en-tête de 83-2a.
	const nom = (cd: string | null) => /filename\*=UTF-8''([^;]+)/.exec(cd ?? '')?.[1] ?? /filename="([^"]+)"/.exec(cd ?? '')?.[1];
	const pdf = page.waitForEvent('download');
	await page.getByTestId('vat-form-export-pdf').click();
	expect((await pdf).suggestedFilename()).toBe(decodeURIComponent(nom(nomPdf)!));
	const csv = page.waitForEvent('download');
	await page.getByTestId('vat-form-export-csv').click();
	const fichierCsv = await csv;
	expect(fichierCsv.suggestedFilename()).toBe(decodeURIComponent(nom(nomCsv)!));
	const contenu = readFileSync((await fichierCsv.path())!, 'utf8');
	expect(contenu.startsWith('﻿Chiffre;Taux;Partie;Montant')).toBe(true);

	// (6 bis) Story 83-5b — XML : téléchargement sous un nom en .xml, compte rendu avec la remarque
	// du portail sur 500/510 ; puis un trimestre refusé (422), la liste des refus.
	const boutonXml = page.getByTestId('vat-form-export-xml');
	await expect(boutonXml).toBeEnabled();
	await capturer(page, testInfo, '09-xml-bouton-au-repos');
	const xml = page.waitForEvent('download');
	await boutonXml.click();
	const fichierXml = await xml;
	expect(fichierXml.suggestedFilename()).toMatch(/\.xml$/);
	expect(readFileSync((await fichierXml.path())!, 'utf8')).toContain('VATDeclaration');
	await expect(page.getByTestId('vat-form-xml-report')).toBeVisible();
	await expect(page.getByTestId('vat-form-xml-notice')).toContainText('connu et faux');
	await page.screenshot({ path: capturePath(testInfo, '10-xml-compte-rendu'), fullPage: true });
	await page.goto(`/vat?year=${prec}&period=4`);
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	await page.getByTestId('vat-form-export-xml').click();
	const refus = page.getByTestId('vat-form-xml-rejected');
	await expect(refus).toBeVisible();
	await expect(refus.getByTestId('vat-form-xml-rejection').first()).toContainText('totalConsideration');
	await page.screenshot({ path: capturePath(testInfo, '11-xml-refus-422'), fullPage: true });

	// (4) Période en cours de l'année du jour : bandeau provisoire.
	const trimestre = Math.floor((Number(aujourdhui.slice(5, 7)) - 1) / 3) + 1;
	await page.goto(`/vat?year=${annee}&period=${trimestre}`);
	await expect(page.getByTestId('vat-form-provisional')).toBeVisible();
	await expect(page.getByTestId('vat-form-period-title')).toContainText('(provisoire)');
	await capturer(page, testInfo, '03-periode-provisoire');

	// (5) Le 1er trimestre de l'année précédente : avertissement bloquant, lignes non comptées.
	await page.goto(`/vat?year=${prec}&period=1`);
	const avert = page.getByTestId('vat-form-warnings');
	await expect(avert).toHaveAttribute('role', 'alert');
	await page.getByTestId('vat-form-warning-show-uncounted-VAT_FORM_LINE_OUTSIDE_REGISTRATION').click();
	const nonComptees = page.getByTestId('vat-form-uncounted');
	await expect(nonComptees).toHaveAttribute('open', '');
	await expect(nonComptees.locator(`a[href^="/journal-entries/${venteHors}?"]`).first()).toBeVisible();
	await capturer(page, testInfo, '04-avertissement-bloquant-et-lignes-non-comptees');
	// Story 83-5b : non déposable — le bouton XML est inactif, sa raison en infobulle accessible.
	await expect(page.getByTestId('vat-form-export-xml')).toBeDisabled();
	await expect(page.getByTestId('vat-form-xml-blocked-reason')).toContainText('non comptées');
	await capturer(page, testInfo, '12-xml-non-deposable');

	// (7) L'année TDFN : option désactivée, motif ; adresse forcée → même motif.
	await page.getByTestId('vat-form-year-select').selectOption(String(suiv));
	await expect(page).toHaveURL(new RegExp(`year=${suiv}&period=\\d`));
	const motif = page.getByTestId('vat-form-unavailable');
	await expect(motif).toHaveAttribute('data-reason', 'method_not_served');
	await expect(page.getByTestId('vat-form-period-select').locator('option').first()).toBeDisabled();
	await expect(page.getByTestId('vat-form-export-pdf')).toBeDisabled();
	await capturer(page, testInfo, '06-periode-indisponible');
	await page.goto(`/vat?year=${suiv}&period=1`);
	await expect(page.getByTestId('vat-form-unavailable')).toHaveAttribute('data-reason', 'method_not_served');

	// (8) Un trimestre sans écriture : formulaire à zéro, phrase.
	await page.goto(`/vat?year=${prec}&period=3`);
	await expect(page.getByTestId('vat-form-no-coded-line')).toBeVisible();
	await expect(page.getByTestId('vat-form-row-payable')).toContainText('0.00');
	await capturer(page, testInfo, '07-periode-sans-ligne-codee');

	// (10) Rôle Consultation : l'écran s'ouvre ; sans lien vers les réglages dans l'état vide.
	const ctx2 = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx2);
	} finally {
		await disposeContextSafe(ctx2);
	}
	await clearAuthStorage(page);
	const consultation = await createUser(page, 'Consultation');
	await login(page, consultation, USER_PASSWORD);
	await page.goto('/vat');
	const videConsultation = page.getByTestId('vat-form-no-year');
	await expect(videConsultation).toBeVisible();
	await expect(videConsultation.getByRole('link')).toHaveCount(0);
	await expect(videConsultation).toContainText('Demandez à l’administrateur');
});
