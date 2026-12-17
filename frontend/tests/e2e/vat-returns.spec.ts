import path from 'node:path';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

/**
 * Story 84-3b (AC-14, AC-15) — le dépôt d'un décompte de TVA depuis l'écran *Mensuel → Décompte
 * TVA* : vue d'ensemble de l'année, *Préparer le dépôt*, XML du brouillon, « J'ai déposé ce
 * décompte » avec un brouillon devenu différent du grand livre (accusé), verrou proposé puis
 * ignoré, décompte déposé en lecture seule, écriture comptée gelée (montants et TVA), suppression
 * d'un brouillon, verrou avancé, Lecteur.
 *
 * Mise en place par l'API (préréglage `with-company`) : jeu suisse, inscription, années précédente
 * (périodes terminées) et du jour (période en cours) en méthode effective, trimestrielle, convenue ;
 * exercices des deux années ; codes retrouvés par genre, chiffre et catégorie. Écritures du 4e
 * trimestre de l'année précédente : une vente codée au taux normal avec sa ligne de TVA, un achat
 * avec impôt préalable, une écriture sans code ; au 3e trimestre, une vente codée.
 *
 * ⚠️ **Aucun nettoyage des réglages TVA en fin de spec** : un décompte déposé les fige
 * (`409 VAT_YEAR_FILED`) ; la spec suivante repart de `seedTestState`. **Ordre imposé** : le verrou
 * de période ne s'avance qu'après les gestes sur les écritures du 4e trimestre (sinon le `PUT` du
 * libellé serait refusé par le verrou, non par le gel du décompte), et jusqu'à la fin du 3e.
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

async function capturer(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.evaluate(() => window.scrollTo(0, 0));
	try {
		await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
	} catch {
		// Page trop haute pour une capture entière (formulaire et chiffres déposés) : la fenêtre seule.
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

function nomDuServeur(cd: string | null | undefined): string | undefined {
	const etoile = /filename\*=UTF-8''([^;]+)/.exec(cd ?? '')?.[1];
	return etoile ? decodeURIComponent(etoile) : /filename="([^"]+)"/.exec(cd ?? '')?.[1];
}

interface Ecriture {
	id: number;
	entryDate: string;
	journal: string;
	description: string;
	version: number;
	lines: { accountId: number; debit: string; credit: string; vat?: Record<string, unknown> | null }[];
}

/** Le corps d'un `PUT` depuis une écriture relue ; `lignes` transforme ses lignes. */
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
		lines: c.lines.map((l) => ({
			accountId: l.accountId,
			debit: l.debit,
			credit: l.credit,
			...(l.vat ? { vat: l.vat } : {}),
		})),
	};
}

test('dépôt d’un décompte TVA : statuts, brouillon, XML, périmé, verrou, gel, suppression, Lecteur', async ({ page }, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	const aujourdhui = todayInZurich();
	const annee = Number(aujourdhui.slice(0, 4));
	const prec = annee - 1;
	const trimestreDuJour = Math.floor((Number(aujourdhui.slice(5, 7)) - 1) / 3) + 1;
	const k = Date.now().toString().slice(-5);

	// Mise en place.
	let vente = 0;
	let tvaDueId = 0;
	let produitId = 0;
	let tresorerieId = 0;
	const ctx = await authedApiContext(page);
	try {
		const { vente: codeVente, achat } = await codesDeRecette(ctx);
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
		const produit = await creerCompte(ctx, { number: `39${k}`, name: 'Ventes de services', accountType: 'Revenue' });
		const charge = await creerCompte(ctx, { number: `49${k}`, name: 'Charges de services', accountType: 'Expense' });
		const tresorerie = await creerCompte(ctx, { number: `11${k}`, name: 'Banque de dépôt', accountType: 'Asset' });
		tvaDueId = tvaDue.id;
		produitId = produit.id;
		tresorerieId = tresorerie.id;
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { startDate: string; endDate: string }[];
		for (const y of [prec, annee]) {
			if (!exercices.some((e) => e.startDate <= `${y}-01-01` && `${y}-12-31` <= e.endDate)) {
				const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${y}`, startDate: `${y}-01-01`, endDate: `${y}-12-31` } });
				expect(fy.ok(), `exercice ${y} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
			}
		}
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${prec}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const y of [prec, annee]) {
			const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
			});
			expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
		}
		const vat = (codeId: number, role: string) => ({ codeId, role, group: 1 });
		// 4e trimestre : vente codée, achat, écriture sans code.
		vente = await saisir(ctx, {
			entryDate: `${prec}-11-10`,
			journal: 'Ventes',
			description: 'Vente de services',
			lines: [
				{ accountId: tresorerie.id, debit: '1081.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat(codeVente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(codeVente.id, 'tax') },
			],
		});
		await saisir(ctx, {
			entryDate: `${prec}-11-20`,
			journal: 'Achats',
			description: 'Achat de services',
			lines: [
				{ accountId: charge.id, debit: '200.00', credit: '0.00', vat: vat(achat.id, 'base') },
				{ accountId: prealable.id, debit: '16.20', credit: '0.00', vat: vat(achat.id, 'tax') },
				{ accountId: tresorerie.id, debit: '0.00', credit: '216.20' },
			],
		});
		await saisir(ctx, {
			entryDate: `${prec}-12-05`,
			journal: 'OD',
			description: 'Virement interne sans TVA',
			lines: [
				{ accountId: charge.id, debit: '50.00', credit: '0.00' },
				{ accountId: tresorerie.id, debit: '0.00', credit: '50.00' },
			],
		});
		// 3e trimestre : une vente codée.
		await saisir(ctx, {
			entryDate: `${prec}-08-15`,
			journal: 'Ventes',
			description: 'Vente du troisième trimestre',
			lines: [
				{ accountId: tresorerie.id, debit: '540.50', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '500.00', vat: vat(codeVente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '40.50', vat: vat(codeVente.id, 'tax') },
			],
		});
	} finally {
		await disposeContextSafe(ctx);
	}

	const overview = page.getByTestId('vat-returns-overview');
	const statut = (n: number) => page.getByTestId(`vat-returns-overview-status-${n}`);

	// (1) Le 4e trimestre de l'année précédente : « Non déposée », Préparer actif.
	await page.goto(`/vat?year=${prec}&period=4`);
	await expect(overview).toBeVisible();
	await expect(page.getByTestId('vat-form-view')).toBeVisible();
	await expect(statut(4)).toContainText('Non déposée');
	const preparer = page.getByTestId('vat-returns-prepare');
	await expect(preparer).toBeEnabled();
	await capturer(page, testInfo, '01-statuts-de-l-annee');
	await page.getByTestId('vat-returns-panel').screenshot({ path: capturePath(testInfo, '02-periode-a-deposer') });
	// La période en cours de l'année du jour : Préparer désactivé, sa raison.
	await page.goto(`/vat?year=${annee}&period=${trimestreDuJour}`);
	await expect(page.getByTestId('vat-form-provisional')).toBeVisible();
	await expect(page.getByTestId('vat-returns-prepare')).toBeDisabled();
	await expect(page.getByTestId('vat-returns-prepare-reason')).toContainText('La période n’est pas terminée');
	await capturer(page, testInfo, '03-preparer-desactive-periode-en-cours');

	// (2) Préparer le dépôt → brouillon.
	await page.goto(`/vat?year=${prec}&period=4`);
	await page.getByTestId('vat-returns-prepare').click();
	await expect(page.getByTestId('vat-returns-draft')).toBeVisible();
	await expect(statut(4)).toContainText('Brouillon');
	await capturer(page, testInfo, '04-brouillon');

	// (3) Télécharger le XML du brouillon : nom du serveur.
	const lecture = await authedApiContext(page);
	let brouillonId = 0;
	let nomAttendu: string | undefined;
	try {
		const liste = (await (await lecture.get(`/api/v1/vat-returns?year=${prec}`)).json()) as {
			periods: { number: number; filing: { draftId: number | null } }[];
		};
		brouillonId = liste.periods.find((p) => p.number === 4)!.filing.draftId!;
		nomAttendu = nomDuServeur((await lecture.get(`/api/v1/vat-returns/${brouillonId}/xml`)).headers()['content-disposition']);
	} finally {
		await disposeContextSafe(lecture);
	}
	const telechargement = page.waitForEvent('download');
	await page.getByTestId('vat-returns-download-xml').click();
	const fichier = await telechargement;
	expect(fichier.suggestedFilename()).toBe(nomAttendu);
	const octets = readFileSync((await fichier.path())!);
	expect(octets.toString('utf8')).toContain('VATDeclaration');
	await expect(page.getByTestId('vat-returns-xml-report')).toBeVisible();

	// (4) Le grand livre change (montant de la vente comptée, permis avant le dépôt).
	const ctx4 = await authedApiContext(page);
	try {
		const corps = await corpsDeModification(ctx4, vente, (e) => ({
			lines: e.lines.map((l) =>
				l.accountId === produitId
					? { ...l, credit: '1200.00' }
					: l.accountId === tvaDueId
						? { ...l, credit: '97.20' }
						: l.accountId === tresorerieId
							? { ...l, debit: '1297.20' }
							: l,
			),
		}));
		const p = await ctx4.put(`/api/v1/journal-entries/${vente}`, { data: corps });
		expect(p.status(), `modification de la vente : ${await p.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx4);
	}
	await page.getByTestId('vat-returns-file').click();
	const dialogue = page.getByTestId('vat-returns-file-dialog');
	await expect(dialogue).toBeVisible();
	await expect(page.getByTestId('vat-returns-file-freezes')).toContainText('quelle que soit leur date');
	await expect(page.getByTestId('vat-returns-file-allowed')).toContainText('le lettrage');
	// Revue P1 (L8) : le dialogue seul — le formulaire du dessous n'est pas relu après le changement par l'API.
	await dialogue.screenshot({ path: capturePath(testInfo, '05-confirmation-du-depot') });
	// (10) Axe à zéro violation sur le dialogue de l'étape 1.
	await axeSansViolation(page, '[data-testid="vat-returns-file-dialog"]');
	await page.getByTestId('vat-returns-file-confirm-button').click();
	await expect(page.getByTestId('vat-returns-stale')).toBeVisible();
	await expect(page.locator('[data-testid="vat-returns-stale-figure"][data-box="200"]')).toBeVisible();
	const enregistrer = page.getByTestId('vat-returns-stale-submit');
	await expect(enregistrer).toBeDisabled();
	await expect(page.getByTestId('vat-returns-stale-rectificatif-probable')).toBeVisible();
	await dialogue.screenshot({ path: capturePath(testInfo, '06-brouillon-perime') });
	await page.getByTestId('vat-returns-stale-ack').check();
	await expect(enregistrer).toBeEnabled();
	const reponseDepot = page.waitForResponse((r) => r.url().endsWith(`/api/v1/vat-returns/${brouillonId}/file`) && r.status() === 200);
	await enregistrer.click();
	expect(((await (await reponseDepot).json()) as { staleAcknowledged: boolean }).staleAcknowledged).toBe(true);
	await expect(page.getByTestId('vat-returns-file-after').getByTestId('vat-returns-stale-rectificatif-probable')).toBeVisible();

	// (5) Le verrou proposé : la fin du 4e trimestre ; Pas maintenant → rien d'écrit.
	const proposition = page.getByTestId('vat-returns-lock-proposal');
	await expect(proposition).toContainText(`31.12.${prec}`);
	await dialogue.screenshot({ path: capturePath(testInfo, '07-verrou-propose') });
	await page.getByTestId('vat-returns-lock-skip').click();
	await expect(dialogue).toBeHidden();
	const ctx5 = await authedApiContext(page);
	let detail: { figures: { box: number; amount: string }[]; xmlSha256: string };
	try {
		const societe = (await (await ctx5.get('/api/v1/companies/current')).json()) as { company: { booksLockedThrough: string | null } };
		expect(societe.company.booksLockedThrough).toBeNull();
		detail = (await (await ctx5.get(`/api/v1/vat-returns/${brouillonId}`)).json()) as typeof detail;
	} finally {
		await disposeContextSafe(ctx5);
	}

	// (6) Le décompte déposé : date, auteur, chiffres de l'instantané, empreinte du fichier téléchargé.
	const vue = page.getByTestId('vat-returns-filed-view');
	await expect(vue).toBeVisible();
	await expect(page.getByTestId('vat-returns-filed-by')).toContainText('par admin');
	const chiffre200 = detail.figures.find((f) => f.box === 200)!.amount;
	await expect(page.getByTestId('vat-returns-filed-figures-row-200')).toContainText(suisse(chiffre200));
	expect(createHash('sha256').update(octets).digest('hex')).toBe(detail.xmlSha256);
	await expect(statut(4)).toContainText('Déposée');
	await capturer(page, testInfo, '08-decompte-depose');
	// (10) Axe à zéro violation sur le panneau déposé.
	await axeSansViolation(page, '[data-testid="vat-returns-panel"]');

	// (7) La vente comptée : formulaire gelé (montants et TVA), PUT d'un montant refusé, du libellé accepté.
	await page.goto(`/journal-entries/${vente}`);
	await page.getByTestId('edit-entry').click();
	const avis = page.getByTestId('journal-entry-vat-frozen');
	await expect(avis).toContainText('ne se modifient pas');
	await expect(avis).toContainText('compte cette écriture');
	await expect(page.getByTestId('journal-entry-line-1-vat-code')).toBeDisabled();
	await expect(page.getByTestId('journal-entry-line-credit-1')).toBeDisabled();
	await capturer(page, testInfo, '09-ecriture-comptee-formulaire');
	const ctx7 = await authedApiContext(page);
	try {
		const montant = await corpsDeModification(ctx7, vente, (e) => ({
			lines: e.lines.map((l) => (l.accountId === tresorerieId ? { ...l, debit: '1300.00' } : l.accountId === produitId ? { ...l, credit: '1202.80' } : l)),
		}));
		const refus = await ctx7.put(`/api/v1/journal-entries/${vente}`, { data: montant });
		expect(refus.status()).toBe(409);
		expect(((await refus.json()) as { error: { code: string } }).error.code).toBe('VAT_RETURN_FROZEN');
		const libelle = await corpsDeModification(ctx7, vente, () => ({ description: 'Vente de services (libellé corrigé)' }));
		const ok = await ctx7.put(`/api/v1/journal-entries/${vente}`, { data: libelle });
		expect(ok.status(), `libellé : ${await ok.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx7);
	}

	// Revue P1 (L7) : l'aide partagée « décompte déposé » (84-4b, 84-5, 84-6b) exercée une fois — le 1er
	// trimestre, sans écriture, préparé et déposé par l'API, se lit « Déposée » à l'écran.
	const ctxApi = await authedApiContext(page);
	try {
		expect(await fileVatReturnViaApi(ctxApi, prec, 1)).toBeGreaterThan(0);
	} finally {
		await disposeContextSafe(ctxApi);
	}

	// (8) Le 3e trimestre : brouillon supprimé, puis préparé de nouveau, déposé, verrou avancé.
	await page.goto(`/vat?year=${prec}&period=3`);
	await page.getByTestId('vat-returns-prepare').click();
	await expect(page.getByTestId('vat-returns-draft')).toBeVisible();
	await page.getByTestId('vat-returns-delete').click();
	await page.getByTestId('vat-returns-delete-confirm').click();
	await expect(statut(3)).toContainText('Non déposée');
	await expect(statut(1)).toContainText('Déposée');
	await page.getByTestId('vat-returns-prepare').click();
	await expect(page.getByTestId('vat-returns-draft')).toBeVisible();
	await page.getByTestId('vat-returns-file').click();
	await page.getByTestId('vat-returns-file-confirm-button').click();
	await expect(page.getByTestId('vat-returns-lock-proposal')).toContainText(`30.09.${prec}`);
	await page.getByTestId('vat-returns-lock-advance').click();
	await expect(page.getByTestId('vat-returns-file-dialog')).toBeHidden();
	await expect(statut(3)).toContainText('Déposée');
	const ctx8 = await authedApiContext(page);
	try {
		const societe = (await (await ctx8.get('/api/v1/companies/current')).json()) as { company: { booksLockedThrough: string | null } };
		expect(societe.company.booksLockedThrough).toBe(`${prec}-09-30`);
	} finally {
		await disposeContextSafe(ctx8);
	}

	// (9) Le Lecteur : la vue d'ensemble et le décompte déposé, le téléchargement, aucun geste d'écriture.
	await clearAuthStorage(page);
	const consultation = await createUser(page, 'Consultation');
	await login(page, consultation, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=4`);
	await expect(overview).toBeVisible();
	await expect(page.getByTestId('vat-returns-filed-view')).toBeVisible();
	await expect(page.getByTestId('vat-returns-download-xml')).toBeVisible();
	for (const t of ['vat-returns-prepare', 'vat-returns-file', 'vat-returns-delete']) {
		await expect(page.getByTestId(t)).toHaveCount(0);
	}
	await capturer(page, testInfo, '10-lecteur-decompte-depose');
});
