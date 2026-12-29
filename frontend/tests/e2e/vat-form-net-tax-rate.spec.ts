import path from 'node:path';
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { contenuDuPdf, hexWinAnsi, tjDe } from './helpers/pdf';
import {
	creerActiviteAvecTaux,
	creerCompte,
	fileVatReturnViaApi,
	poserTauxNet,
	reglerAnneeSimple,
	saisir,
} from './helpers/vat-form-fixtures';

/**
 * Story 86-5b (AC-20, AC-21) — l'écran *Décompte TVA* d'une année en méthode des taux de la dette
 * fiscale nette (TDFN).
 *
 * Mise en place par l'API (préréglage `with-company`) : exercice et inscription de l'année
 * **précédente**, réglée en TDFN, semestrielle, convenue ; l'année du jour en méthode effective
 * (période effective de la capture 10). Trois activités par les aides de `vat-form-fixtures.ts` —
 * A et B à **taux propre**, au **même** taux net, C sans taux propre — avec leur code d'activité
 * (retrouvé par `activityId`, jamais par nom), et une activité D **sans taux net** pour l'année.
 * Écritures de vente codées en rôle `base`, TVA comprise, sans ligne de TVA : au semestre 1, A, B
 * et C ; au semestre 2, D.
 *
 * ⚠️ **Écart à la fiche (C-5b-27)** : les trois années civiles closes du dépassement régulier ne
 * sont pas montées par écritures — exercices passés et codes employés que le nettoyage ne
 * retirerait plus, comme `vat-tdfn-saisie.spec.ts` (86-3) l'a déjà tranché : la réponse de la route
 * des parts est **substituée** (`page.route`), l'écran ne recalcule rien ; la route et son calcul
 * sont gardés par `vat_activity_shares_e2e.rs`.
 *
 * Un seul test séquentiel, état partagé. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il
 * est posé, sinon dans le dossier de sortie du test.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

/** Capture pleine page, prise en haut de page (en-tête collant). */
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

/** Un montant suisse comme l'écran l'affiche (`formatReportAmount`) : deux décimales, apostrophe. */
function suisse(v: string): string {
	const [e, f = ''] = Number(v).toFixed(2).split('.');
	const neg = e.startsWith('-');
	const groupe = (neg ? e.slice(1) : e).replace(/\B(?=(\d{3})+(?!\d))/g, '’');
	return `${neg ? '-' : ''}${groupe}.${f}`;
}

/** Un taux comme l'écran l'écrit en `fr-CH` (règle unique, AC-26) : « 7,8 % » pour `"7.80"`. */
function tauxFr(v: string): string {
	return `${String(Number(v)).replace('.', ',')} %`;
}

async function axeSansViolation(page: Page, selector: string): Promise<void> {
	const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include(selector).analyze();
	expect(axe.violations.map((v) => ({ id: v.id, cibles: v.nodes.map((n) => n.target.join(' ')) }))).toEqual([]);
}

interface LigneParActivite {
	box: number;
	activityId: number;
	activityNumber: string;
	rate: string | null;
	base: string;
	tax: string | null;
}
interface Formulaire {
	figures: { box: number; amount: string }[];
	suppliesPerActivity?: LigneParActivite[];
	totals: { taxDue: string; inputTax: string; payable: string };
}

async function lireFormulaire(ctx: APIRequestContext, year: number, period: number): Promise<Formulaire> {
	const r = await ctx.get(`/api/v1/vat-periods/${year}/${period}/form`);
	expect(r.status(), `formulaire ${year}/${period} : ${await r.text()}`).toBe(200);
	return (await r.json()) as Formulaire;
}

// Aucun nettoyage après le test : des décomptes déposés empêchent de retirer les années réglées
// (comme `vat-returns.spec.ts`) ; le préréglage de la spec suivante remet la base à zéro.

test('décompte TVA en TDFN : activités, détail, parts, exports, taux manquant, dépôt, rectificatif, concordances, rôles', async ({
	page,
}, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	const aujourdhui = todayInZurich();
	const annee = Number(aujourdhui.slice(0, 4));
	const prec = annee - 1;
	const k = Date.now().toString().slice(-5);
	const numero = (n: number) => String(((Date.now() + n * 7919) % 80000) + 10000);

	// Mise en place.
	type Act = { id: number; numero: string; code: number };
	let A: Act, B: Act, C: Act, D: Act;
	let venteA = 0;
	let produitId = 0;
	let tresorerieId = 0;
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok() || jeu.status() === 409, `jeu suisse : ${jeu.status()}`).toBeTruthy();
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
		await reglerAnneeSimple(ctx, prec, 'net_tax_rate', 'half_yearly');
		const eff = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(eff.ok(), `année ${annee} effective : ${eff.status()} ${await eff.text()}`).toBeTruthy();

		// A et B à taux propre, au même taux net ; C sans taux propre ; D sans taux net de l'année.
		A = await creerActiviteAvecTaux(ctx, { numero: numero(1), label: `Conseil ${k}`, year: prec, method: 'net_tax_rate', rate: '7.80', ownRate: true });
		B = await creerActiviteAvecTaux(ctx, { numero: numero(2), label: `Formation ${k}`, year: prec, method: 'net_tax_rate', rate: '7.80', ownRate: true });
		C = await creerActiviteAvecTaux(ctx, { numero: numero(3), label: `Atelier ${k}`, year: prec, method: 'net_tax_rate', rate: '6.20', ownRate: false });
		D = await creerActiviteAvecTaux(ctx, { numero: numero(4), label: `Location ${k}`, year: prec, method: 'net_tax_rate', rate: null });

		const produit = await creerCompte(ctx, { number: `39${k}`, name: 'Prestations TDFN', accountType: 'Revenue' });
		const tresorerie = await creerCompte(ctx, { number: `11${k}`, name: 'Banque TDFN', accountType: 'Asset' });
		produitId = produit.id;
		tresorerieId = tresorerie.id;
		const vente = (date: string, a: Act, montant: string, description: string) =>
			saisir(ctx, {
				entryDate: date,
				journal: 'Ventes',
				description,
				lines: [
					{ accountId: tresorerie.id, debit: montant, credit: '0.00' },
					{ accountId: produit.id, debit: '0.00', credit: montant, vat: { codeId: a.code, role: 'base', group: 1 } },
				],
			});
		venteA = await vente(`${prec}-03-10`, A, '1000.00', 'Mandat de conseil');
		await vente(`${prec}-04-20`, B, '500.00', 'Cours de formation');
		await vente(`${prec}-05-15`, C, '300.00', 'Travaux d’atelier');
		await vente(`${prec}-09-12`, D, '200.00', 'Location de matériel');
	} finally {
		await disposeContextSafe(ctx);
	}

	// (1) Le formulaire du semestre 1 : une ligne par activité au chiffre 323, égale à l'API.
	let form: Formulaire;
	const ctx1 = await authedApiContext(page);
	try {
		form = await lireFormulaire(ctx1, prec, 1);
	} finally {
		await disposeContextSafe(ctx1);
	}
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	await expect(page.getByTestId('vat-form-header')).toContainText('Taux de la dette fiscale nette');
	await expect(page.getByTestId('vat-form-column-rate')).toHaveText('Taux net');
	await expect(page.getByTestId('vat-form-column-base')).toHaveText('Chiffre d’affaires TVA comprise');
	const activites = form.suppliesPerActivity ?? [];
	expect(activites.map((a) => a.activityId).sort()).toEqual([A.id, B.id, C.id].sort());
	for (const a of activites) {
		const ligne = page.getByTestId(`vat-form-row-activity-${a.activityId}`);
		await expect(ligne).toContainText(String(a.box));
		await expect(ligne).toContainText(suisse(a.base));
		await expect(ligne).toContainText(suisse(a.tax!));
		// La chaîne exacte du taux (règle unique, espace ordinaire ; jamais de point en fr-CH).
		expect(await page.getByTestId(`vat-form-activity-rate-${a.activityId}`).textContent()).toBe(tauxFr(a.rate!));
	}
	const section1 = page.getByTestId('vat-form-section-turnover');
	for (const b of [415, 500, 510]) await expect(section1.locator(`[data-box="${b}"]`)).toHaveCount(0);
	await expect(page.getByTestId('vat-form-row-479')).toContainText('Total du crédit d’impôt');
	await expect(page.getByTestId('vat-form-row-479')).toContainText('0.00');
	await expect(page.getByTestId('vat-form-view')).not.toContainText('Total de l’impôt préalable');
	await expect(page.getByTestId('vat-form-row-200')).toContainText(suisse(form.figures.find((f) => f.box === 200)!.amount));
	await expect(page.getByTestId('vat-form-row-payable')).toContainText(suisse(form.totals.payable));
	// Revue P2 (M1, M2) : la concordance annuelle dit l'année entière, le formulaire sa période ; en TDFN,
	// ses totaux parlent de crédit d'impôt, jamais d'impôt préalable.
	await expect(page.getByTestId('vat-returns-annual-span')).toContainText(`du 01.01.${prec} au 31.12.${prec}`);
	await expect(page.getByTestId('vat-form-period-dates')).toContainText(`Période du 01.01.${prec} au 30.06.${prec}`);
	await expect(page.getByTestId('vat-returns-annual-total-input-tax')).toContainText('Total du crédit d’impôt');
	await expect(page.getByTestId('vat-returns-annual-total-payable')).not.toContainText('préalable');
	await capturer(page, testInfo, '01-tdfn-formulaire-par-activite');

	// (2) Le détail de A : titre de l'activité, lignes de A seules, total égal à la base ; Retour le ferme.
	const ligneA = activites.find((a) => a.activityId === A.id)!;
	await page.getByTestId(`vat-form-box-button-activity-${A.id}`).click();
	await expect(page).toHaveURL(new RegExp(`box=323&activity=${A.id}`));
	const detail = page.getByTestId('vat-form-detail');
	await expect(detail).toContainText(`Détail de l’activité ${A.numero} — Conseil`);
	await expect(detail).not.toContainText('Détail de l’activité Activité');
	await expect(page.getByTestId('vat-form-detail-activity-summary')).toContainText(tauxFr(ligneA.rate!));
	await expect(page.getByTestId('vat-form-detail-table')).toContainText('Mandat de conseil');
	await expect(page.getByTestId('vat-form-detail-table')).not.toContainText('Cours de formation');
	await expect(page.getByTestId('vat-form-detail-table')).toContainText(suisse(ligneA.base));
	await capturer(page, testInfo, '02-tdfn-detail-activite');
	await page.goBack();
	await expect(page.getByTestId('vat-form-detail')).toBeHidden();

	// (3) Le bloc des parts : le dépassement régulier de C, seul avertissement (réponse substituée).
	const parts = (y: number) => ({
		year: y,
		method: 'net_tax_rate',
		provisional: false,
		thresholdPct: '10.00',
		periodsBeforeLapse: 3,
		years: [],
		activities: [{ activityId: C.id, activityNumber: C.numero, label: `Atelier ${k}`, active: true, netRate: null, shares: [] }],
		warnings: [{ code: 'VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD', activityId: C.id, firstYear: y - 2, lastYear: y, rateRequiredFrom: y + 1 }],
	});
	let appelsDesParts = 0;
	await page.route('**/api/v1/vat-activities/shares?*', async (route) => {
		appelsDesParts += 1;
		const y = Number(new URL(route.request().url()).searchParams.get('year'));
		await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(parts(y)) });
	});
	await page.reload();
	const blocParts = page.getByTestId('vat-form-activity-shares');
	await expect(blocParts).toContainText(`Parts des activités en ${prec}`);
	await expect(page.getByTestId('vat-form-activity-share-warning')).toHaveCount(1);
	await expect(page.getByTestId('vat-form-activity-share-warning')).toContainText(C.numero);
	await capturer(page, testInfo, '03-tdfn-depassement-regulier');
	// Une période d'une année effective : ni bloc, ni appel.
	appelsDesParts = 0;
	await page.goto(`/vat?year=${annee}&period=1`);
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	await expect(page.getByTestId('vat-form-column-rate')).toHaveText('Taux');
	await expect(page.getByTestId('vat-form-activity-shares')).toHaveCount(0);
	expect(appelsDesParts).toBe(0);
	await capturer(page, testInfo, '10-effectif-inchange');
	await page.unroute('**/api/v1/vat-activities/shares?*');

	// (4) PDF et CSV du semestre 1.
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	const pdf = page.waitForEvent('download');
	await page.getByTestId('vat-form-export-pdf').click();
	const texte = contenuDuPdf(readFileSync((await (await pdf).path())!));
	// L'en-tête « Chiffre d'affaires TVA comprise » passe à la ligne dans sa colonne (Story 86-9, revue Pt2p4).
	expect(texte, 'PDF : seconde ligne de l’en-tête').toContain(tjDe('comprise'));
	for (const t of ['taux de la dette fiscale nette', 'affaires TVA', `Activit\u00e9 ${A.numero}`, 'Total du cr\u00e9dit d', '323']) {
		expect(texte, `PDF : ${t}`).toContain(hexWinAnsi(t).toLowerCase());
	}
	expect(texte).not.toContain(hexWinAnsi('imp\u00f4t pr\u00e9alable').toLowerCase());
	const csv = page.waitForEvent('download');
	await page.getByTestId('vat-form-export-csv').click();
	const lignesCsv = readFileSync((await (await csv).path())!, 'utf8').replace(/^\ufeff/, '').trim().split('\r\n');
	const entete = lignesCsv[0].split(';');
	expect(entete).toHaveLength(20);
	expect(entete[19]).toBe('Activité');
	const deA = lignesCsv.slice(1).filter((l) => l.split(';')[0] === '323' && l.split(';')[19] === A.numero);
	expect(deA.length).toBeGreaterThan(0);

	// (5) Le semestre 2 : le taux net de D manque — bandeau, lien, boutons inactifs et leurs raisons.
	await page.goto(`/vat?year=${prec}&period=2`);
	await expect(page.getByTestId('vat-form-warnings-net-rate-missing')).toBeVisible();
	await expect(page.getByTestId('vat-form-warnings-not-fileable')).toHaveCount(0);
	const lienTaux = page.getByTestId('vat-form-warnings-set-net-rate').first();
	await expect(lienTaux).toHaveAttribute('href', `/settings/vat?activity=${D.id}&year=${prec}#vat-activities`);
	await expect(page.getByTestId('vat-form-warning-show-uncounted-VAT_NET_RATE_MISSING')).toHaveCount(0);
	await expect(page.getByTestId('vat-form-export-xml')).toBeDisabled();
	await expect(page.getByTestId('vat-form-xml-blocked-reason')).toContainText('Le taux net d’une activité manque');
	await expect(page.getByTestId('vat-returns-prepare')).toBeDisabled();
	await expect(page.getByTestId('vat-returns-prepare-reason')).toContainText('Le taux net d’une activité manque');
	await expect(page.getByTestId('vat-returns-prepare-show-uncounted')).toHaveCount(0);
	await capturer(page, testInfo, '04-tdfn-taux-net-manquant-admin');

	// (9) Comptable : la phrase, sans lien ; Consultation : le formulaire et le détail, aucun geste.
	await clearAuthStorage(page);
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=2`);
	await expect(page.getByTestId('vat-form-warnings-ask-admin-net-rate').first()).toBeVisible();
	await expect(page.getByTestId('vat-form-warnings-set-net-rate')).toHaveCount(0);
	await capturer(page, testInfo, '09-tdfn-taux-net-manquant-comptable');
	await clearAuthStorage(page);
	const consultation = await createUser(page, 'Consultation');
	await login(page, consultation, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(page.getByTestId(`vat-form-row-activity-${A.id}`)).toBeVisible();
	await page.getByTestId(`vat-form-box-button-activity-${A.id}`).click();
	await expect(page.getByTestId('vat-form-detail')).toBeVisible();
	await expect(page.getByTestId('vat-returns-prepare')).toHaveCount(0);
	await clearAuthStorage(page);
	await login(page);

	// Le taux net de D posé par l'API : le bloquant disparaît.
	const ctx5 = await authedApiContext(page);
	try {
		await poserTauxNet(ctx5, D.id, prec, 'net_tax_rate', '4.30', true);
	} finally {
		await disposeContextSafe(ctx5);
	}
	await page.goto(`/vat?year=${prec}&period=2`);
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	await expect(page.getByTestId('vat-form-warnings-net-rate-missing')).toHaveCount(0);
	await expect(page.getByTestId(`vat-form-row-activity-${D.id}`)).toContainText('4,3 %');

	// (6) Semestre 1 : préparer le dépôt, brouillon par activité ; « J'ai déposé ce décompte ».
	await page.goto(`/vat?year=${prec}&period=1`);
	await page.getByTestId('vat-returns-prepare').click();
	await expect(page.getByTestId('vat-returns-draft')).toBeVisible();
	await page.getByTestId('vat-returns-draft-figures-details').locator('summary').click();
	await expect(page.getByTestId(`vat-returns-draft-figures-row-activity-${A.id}`)).toContainText(suisse(ligneA.base));
	await capturer(page, testInfo, '05-tdfn-brouillon-par-activite');
	await page.getByTestId('vat-returns-file').click();
	await page.getByTestId('vat-returns-file-confirm-button').click();
	// Le verrou proposé (fin du semestre 1) : « Pas maintenant », rien d'écrit.
	await expect(page.getByTestId('vat-returns-lock-proposal')).toContainText(`30.06.${prec}`);
	await page.getByTestId('vat-returns-lock-skip').click();
	await expect(page.getByTestId('vat-returns-file-dialog')).toBeHidden();
	await expect(page.getByTestId('vat-returns-filed-view')).toBeVisible();
	await expect(page.getByTestId(`vat-returns-filed-figures-row-activity-${A.id}`)).toContainText(suisse(ligneA.base));
	await expect(page.getByTestId('vat-returns-filed-figures-row-479')).toContainText('Total du crédit d’impôt');
	await capturer(page, testInfo, '06-tdfn-depose-par-activite');

	// (7) Réouverture par l'API, vente de A modifiée, rectificatif préparé à l'écran : le delta par activité.
	let id1 = 0;
	const ctx7 = await authedApiContext(page);
	try {
		const liste = (await (await ctx7.get(`/api/v1/vat-returns?year=${prec}`)).json()) as {
			periods: { number: number; filing: { currentReturnId: number | null } }[];
		};
		id1 = liste.periods.find((p) => p.number === 1)!.filing.currentReturnId!;
		const v = (await (await ctx7.get(`/api/v1/vat-returns/${id1}`)).json()) as { version: number };
		const ro = await ctx7.post(`/api/v1/vat-returns/${id1}/reopen`, { data: { version: v.version, motif: 'Mandat au mauvais montant' } });
		expect(ro.ok(), `réouverture : ${ro.status()} ${await ro.text()}`).toBeTruthy();
		const e = (await (await ctx7.get(`/api/v1/journal-entries/${venteA}`)).json()) as {
			entryDate: string;
			journal: string;
			description: string;
			version: number;
			lines: { accountId: number; debit: string; credit: string; vat?: unknown }[];
		};
		const corps = {
			entryDate: e.entryDate,
			journal: e.journal,
			description: e.description,
			version: e.version,
			lines: e.lines.map((l) => ({
				accountId: l.accountId,
				debit: l.accountId === tresorerieId ? '1200.00' : l.debit,
				credit: l.accountId === produitId ? '1200.00' : l.credit,
				...(l.vat ? { vat: l.vat } : {}),
			})),
		};
		const p = await ctx7.put(`/api/v1/journal-entries/${venteA}`, { data: corps });
		expect(p.status(), `vente de A : ${await p.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx7);
	}
	await page.goto(`/vat?year=${prec}&period=1`);
	await page.getByTestId('vat-return-prepare-correction').click();
	await expect(page.getByTestId('vat-returns-draft')).toBeVisible();
	const deltaA = page.locator(`[data-testid="vat-return-delta-activity"][data-activity="${A.id}"]`);
	await expect(deltaA).toContainText('+200.00');
	await expect(page.getByTestId('vat-return-delta-activity')).toHaveCount(1);
	const ctx7b = await authedApiContext(page);
	try {
		const liste = (await (await ctx7b.get(`/api/v1/vat-returns?year=${prec}`)).json()) as {
			periods: { number: number; filing: { draftId: number | null } }[];
		};
		const id2 = liste.periods.find((p) => p.number === 1)!.filing.draftId!;
		const d = (await (await ctx7b.get(`/api/v1/vat-returns/${id2}`)).json()) as {
			delta: { suppliesPerActivity?: { activityId: number; deltaBase: string }[] };
		};
		const servi = d.delta.suppliesPerActivity!.filter((a) => Number(a.deltaBase) !== 0);
		expect(servi.map((a) => a.activityId)).toEqual([A.id]);
	} finally {
		await disposeContextSafe(ctx7b);
	}
	await capturer(page, testInfo, '07-tdfn-rectificatif-delta');

	// (8) Semestre 2 déposé par l'API ; la concordance annuelle s'affiche ; la concordance du
	// semestre 1 montre l'impôt calculé, égal à `computedTotals.taxDue` de l'API.
	const ctx8 = await authedApiContext(page);
	let calcule = '';
	try {
		await fileVatReturnViaApi(ctx8, prec, 2);
		const c = (await (await ctx8.get(`/api/v1/vat-periods/${prec}/1/concordance`)).json()) as {
			computedTotals?: { taxDue: string };
		};
		calcule = c.computedTotals!.taxDue;
	} finally {
		await disposeContextSafe(ctx8);
	}
	await page.goto(`/vat?year=${prec}&period=2`);
	const annuelle = page.getByTestId('vat-returns-annual');
	await expect(annuelle).toBeVisible();
	await expect(page.getByTestId('vat-returns-annual-error')).toHaveCount(0);
	await capturer(page, testInfo, '08-tdfn-concordance-annuelle');
	await page.goto(`/vat?year=${prec}&period=1`);
	const impot = page.getByTestId('vat-form-concordance-computed-tax');
	await expect(impot).toContainText(suisse(calcule));
	// Revue P3 (M1, L1) : aucun impôt préalable sur les comptes en TDFN — la ligne de leur solde ne
	// s'affiche pas ; le 479 reste au formulaire.
	// Passe P4 (M1) : la base de démonstration désigne un compte de TVA due sans le rôle — son avis
	// paraît, au texte de la méthode ; celui du compte d'impôt préalable ne paraît jamais en TDFN.
	await expect(page.getByTestId('vat-concordance-row-inputTax')).toHaveCount(0);
	await expect(page.getByTestId('vat-concordance-designated-taxDue')).toContainText(
		'l’avoir ou le solde d’une vente à TVA séparée',
	);
	await expect(page.getByTestId('vat-concordance-designated-inputTax')).toHaveCount(0);
	// Revue P5 (M1) : ni l'écart du rectificatif ni le panneau de la version rouverte ne promettent une
	// comptabilisation que Kesh refuse en TDFN.
	// Passe P6 (M1) : une seule phrase de l'écriture, comptes nommés, à l'écart comme au panneau.
	// Revue P7 (L1) : la phrase n'est écrite qu'au panneau ; il dit « seulement l'écart » pour la version rouverte.
	await expect(page.getByTestId('vat-return-delta-not-booked')).toContainText('il se passe comme l’écriture du décompte');
	await expect(page.getByTestId('vat-return-settlement-manual-entry-delta')).toContainText('passez seulement l’écart');
	await expect(page.getByTestId('vat-return-settlement-manual-entry')).toContainText(
		'l’impôt sur les acquisitions au débit du compte de charge de l’achat',
	);
	await expect(page.getByTestId('vat-return-settlement-not-served')).toContainText('ni ce décompte ni son rectificatif');
	await expect(page.getByTestId('vat-form-row-479')).toContainText('Total du crédit d’impôt');
	// Revue P2 (L2) : capture prise en haut de page, l'en-tête collant ne se recopie pas au milieu.
	await capturer(page, testInfo, '11-tdfn-concordance-calculee');

	// (10) Axe à zéro violation sur l'état peuplé.
	await axeSansViolation(page, '[data-testid="vat-form-view"]');
});
