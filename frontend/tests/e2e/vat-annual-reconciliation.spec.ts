import path from 'node:path';
import { readFileSync } from 'node:fs';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

/**
 * Story 84-5 (AC-21 à AC-24) — la concordance annuelle depuis l'écran *Mensuel → Décompte TVA* :
 * section non prête (période manquante), prête (différence au chiffre 200, notice de période
 * rouverte), *Préparer la concordance annuelle* → brouillon, XML de type 3, dialogue
 * d'irréversibilité (case requise), brouillon périmé par un rectificatif de T1 déposé entre la
 * préparation et le dépôt (étape « périmé », case, avertissement, dépôt accepté), bandeau
 * « Concordance déposée », regel du T2 rouvert, écritures gelées, T2 rouvert de nouveau, Lecteur.
 * Story 84-7 (AC-12, AC-13) : un brouillon rectificatif du T2 en attente au dépôt devient sans
 * objet — notice et lien au dépôt, refus qui nomme la concordance au dépôt du brouillon.
 *
 * Mise en place par l'API (préréglage `with-company`), patron de `vat-returns.spec.ts` : jeu suisse,
 * inscription, année **précédente** (passée à l'horloge du serveur) en méthode effective,
 * trimestrielle, convenue ; exercice de l'année ; codes retrouvés par genre, chiffre et catégorie.
 * Décomptes déposés par `fileVatReturnViaApi` (seule aide « décompte déposé » de l'epic) ;
 * réouvertures et rectificatif par l'API (`…/reopen`, `…/corrections`).
 *
 * ⚠️ Aucun nettoyage des réglages TVA en fin de spec : un décompte déposé les fige ; la spec suivante
 * repart de `seedTestState`. Le panneau des pièces de la concordance déposée (84-6b) se vérifie dans
 * `vat-return-documents.spec.ts` (test 6), non ici.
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
	const section = page.getByTestId('vat-returns-annual');
	try {
		await section.screenshot({ path: capturePath(testInfo, name) });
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

/** Un montant suisse comme l'écran l'affiche (`formatReportAmount`). */
function suisse(v: string): string {
	const [e, f = ''] = Number(v).toFixed(2).split('.');
	const neg = e.startsWith('-');
	const groupe = (neg ? e.slice(1) : e).replace(/\B(?=(\d{3})+(?!\d))/g, '’');
	return `${neg ? '-' : ''}${groupe}.${f}`;
}

/** La version courante d'un décompte. */
async function versionDe(ctx: APIRequestContext, id: number): Promise<number> {
	const r = await ctx.get(`/api/v1/vat-returns/${id}`);
	expect(r.ok(), `décompte ${id} : ${r.status()}`).toBeTruthy();
	return ((await r.json()) as { version: number }).version;
}

/** Le décompte courant d'une période (liste de l'année). */
async function courantDe(ctx: APIRequestContext, year: number, period: number): Promise<number> {
	const liste = (await (await ctx.get(`/api/v1/vat-returns?year=${year}`)).json()) as {
		periods: { number: number; filing: { currentReturnId: number | null } }[];
	};
	const id = liste.periods.find((p) => p.number === period)?.filing.currentReturnId;
	expect(id, `décompte courant de ${year}/${period}`).toBeTruthy();
	return id!;
}

/** Rouvre la dernière version déposée d'une période par l'API ; rend sa nouvelle version. */
async function rouvrir(ctx: APIRequestContext, id: number): Promise<number> {
	const r = await ctx.post(`/api/v1/vat-returns/${id}/reopen`, {
		data: { version: await versionDe(ctx, id), motif: 'Recette E2E de la concordance annuelle' },
	});
	expect(r.status(), `réouverture ${id} : ${await r.text()}`).toBe(200);
	return ((await r.json()) as { version: number }).version;
}

test('concordance annuelle : non prête, prête, brouillon, XML type 3, périmé, déposée, regel, gel, Lecteur', async ({ page }, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	const prec = Number(todayInZurich().slice(0, 4)) - 1;
	const k = Date.now().toString().slice(-5);

	const ids: number[] = [];
	let venteT1 = 0;
	let venteT2 = 0;
	let brouillonT2 = 0;
	/** Saisit une vente codée au taux normal par le contexte donné (comptes et code posés à la mise en place). */
	let vente: (c: APIRequestContext, date: string, base: string, tva: string, libelle: string) => Promise<number> = async () => 0;

	// Mise en place : réglages, une vente au 1er trimestre, T1 à T3 déposés (T4 manque).
	const ctx = await authedApiContext(page);
	try {
		const { vente: codeVente } = await codesDeRecette(ctx);
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes de la concordance', accountType: 'Revenue' });
		const tresorerie = await creerCompte(ctx, { number: `12${k}`, name: 'Banque de la concordance', accountType: 'Asset' });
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
		const a = await ctx.put(`/api/v1/vat-settings/years/${prec}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(a.ok(), `année ${prec} : ${a.status()} ${await a.text()}`).toBeTruthy();
		const vat = (role: string) => ({ codeId: codeVente.id, role, group: 1 });
		vente = (c, date, base, tva, libelle) => {
			const brut = (Number(base) + Number(tva)).toFixed(2);
			return saisir(c, {
				entryDate: date,
				journal: 'Ventes',
				description: libelle,
				lines: [
					{ accountId: tresorerie.id, debit: brut, credit: '0.00' },
					{ accountId: produit.id, debit: '0.00', credit: base, vat: vat('base') },
					{ accountId: tvaDue.id, debit: '0.00', credit: tva, vat: vat('tax') },
				],
			});
		};
		venteT1 = await vente(ctx, `${prec}-02-10`, '1000.00', '81.00', 'Vente du premier trimestre');
		for (const p of [1, 2, 3]) ids.push(await fileVatReturnViaApi(ctx, prec, p));
	} finally {
		await disposeContextSafe(ctx);
	}

	const section = page.getByTestId('vat-returns-annual');
	const statut = (n: number) => page.getByTestId(`vat-returns-overview-status-${n}`);

	// (1) Non prête : T4 manque — la phrase, le lien vers la période, Préparer désactivé.
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(section).toBeVisible();
	const manque = section.locator('[data-testid="vat-returns-annual-blocking"][data-code="period_not_filed"]');
	await expect(manque).toContainText('aucun décompte déposé');
	await expect(section.getByTestId('vat-returns-annual-blocking-link-4')).toHaveText('Préparer le dépôt');
	await expect(section.getByTestId('vat-returns-annual-prepare')).toBeDisabled();
	await expect(section.getByTestId('vat-returns-annual-provisional')).toBeVisible();
	await capturer(page, testInfo, '01-concordance-non-prete');

	// T4 déposé, T2 rouvert par l'API, une vente ajoutée dans T2.
	const ctx2 = await authedApiContext(page);
	try {
		ids.push(await fileVatReturnViaApi(ctx2, prec, 4));
		await rouvrir(ctx2, ids[1]);
		venteT2 = await vente(ctx2, `${prec}-05-15`, '200.00', '16.20', 'Vente oubliée du deuxième trimestre');
	} finally {
		await disposeContextSafe(ctx2);
	}

	// (2) Prête : la différence au chiffre 200, la notice de période rouverte, les lignes du delta.
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(section).toBeVisible();
	await expect(section.getByTestId('vat-returns-annual-figures-table').getByTestId('vat-returns-annual-figure-200')).toContainText(
		suisse('200.00'),
	);
	await expect(section.locator('[data-testid="vat-returns-annual-notice"][data-code="PERIOD_REOPENED"]')).toBeVisible();
	await expect(section.getByTestId('vat-returns-annual-deadline')).toBeVisible();
	await capturer(page, testInfo, '02-concordance-prete');
	await section.getByTestId('vat-returns-annual-periods').locator('summary').click();
	await expect(section.getByTestId('vat-returns-annual-period-2')).toContainText('Rouverte');
	await capturer(page, testInfo, '03-differences-par-periode');
	await section.getByTestId('vat-returns-annual-lines').locator('summary').click();
	await expect(section.getByTestId(`vat-returns-annual-line-entry-${venteT2}`).first()).toBeVisible();
	await capturer(page, testInfo, '04-lignes-du-delta');

	// (3) Préparer la concordance annuelle → brouillon.
	const preparer = section.getByTestId('vat-returns-annual-prepare');
	await expect(preparer).toBeEnabled();
	await preparer.click();
	await expect(section.getByTestId('vat-returns-annual-draft')).toBeVisible();

	// (4) Le XML du brouillon : type 3.
	const telechargement = page.waitForEvent('download');
	await section.getByTestId('vat-returns-download-xml').click();
	const fichier = await telechargement;
	const octets = readFileSync((await fichier.path())!).toString('utf8');
	expect(octets).toMatch(/typeOfSubmission>3</);

	// (5) Un rectificatif de T1 déposé par l'API entre la préparation et le dépôt.
	const ctx5 = await authedApiContext(page);
	try {
		const version = await rouvrir(ctx5, ids[0]);
		await vente(ctx5, `${prec}-03-10`, '100.00', '8.10', 'Vente corrigée du premier trimestre');
		const c = await ctx5.post(`/api/v1/vat-returns/${ids[0]}/corrections`, { data: { version } });
		expect(c.status(), `rectificatif T1 : ${await c.text()}`).toBe(201);
		const cr = (await c.json()) as { id: number; version: number };
		const f = await ctx5.post(`/api/v1/vat-returns/${cr.id}/file`, { data: { version: cr.version, acknowledgeStale: true } });
		expect(f.status(), `dépôt du rectificatif T1 : ${await f.text()}`).toBe(200);
		// Story 84-7 (AC-12) : un brouillon rectificatif du T2 rouvert, en attente au dépôt de la
		// concordance, qui le rendra sans objet.
		const c2 = await ctx5.post(`/api/v1/vat-returns/${ids[1]}/corrections`, { data: { version: await versionDe(ctx5, ids[1]) } });
		expect(c2.status(), `rectificatif T2 : ${await c2.text()}`).toBe(201);
		brouillonT2 = ((await c2.json()) as { id: number }).id;
	} finally {
		await disposeContextSafe(ctx5);
	}

	// (6) Le dialogue : sans la case, Confirmer inactif ; avec, l'envoi ; puis l'étape « périmé ».
	await section.getByTestId('vat-returns-annual-file').click();
	const dialogue = page.getByTestId('vat-returns-file-dialog');
	await expect(dialogue).toBeVisible();
	await expect(page.getByTestId('vat-returns-annual-file-irreversible')).toContainText('ne se corrige plus, ni à l’AFC ni dans Kesh');
	const confirmer = page.getByTestId('vat-returns-file-confirm-button');
	await expect(confirmer).toBeDisabled();
	await dialogue.screenshot({ path: capturePath(testInfo, '05-dialogue-irreversible') });
	await page.getByTestId('vat-returns-file-confirm-ack').check();
	await expect(confirmer).toBeEnabled();
	await confirmer.click();
	await expect(page.getByTestId('vat-returns-stale')).toBeVisible();
	await expect(page.getByTestId('vat-returns-stale-basis-changed')).toBeVisible();
	await expect(page.getByTestId('vat-returns-stale-rectificatif-probable')).toContainText('Une concordance ne se corrige plus');
	const enregistrer = page.getByTestId('vat-returns-stale-submit');
	await expect(enregistrer).toBeDisabled();
	await dialogue.screenshot({ path: capturePath(testInfo, '09-concordance-perimee') });
	await page.getByTestId('vat-returns-stale-ack').check();
	const reponseDepot = page.waitForResponse((r) => /\/api\/v1\/vat-returns\/\d+\/file$/.test(r.url()) && r.request().method() === 'POST');
	await enregistrer.click();
	const depot = await reponseDepot;
	expect(depot.status()).toBe(200);
	expect(depot.request().postDataJSON()).toMatchObject({ acknowledgeStale: true, acknowledgeIrreversible: true });
	await expect(page.getByTestId('vat-returns-file-after')).toBeVisible();
	// Revue de code P1 (M1) : les notices de la concordance lues par leur phrase propre, jamais la
	// phrase générique d'une notice inconnue.
	const noticePortail = page.locator('[data-testid="vat-returns-file-notice"][data-code="PORTAL_IMPORT_UNCONFIRMED"]');
	await expect(noticePortail).toContainText('n’est confirmé par aucune page de l’AFC');
	await expect(page.getByTestId('vat-returns-file-after')).not.toContainText('point à vérifier');
	// Story 84-7 (AC-12, AC-13) : le brouillon rectificatif du T2, devenu sans objet, signalé avec
	// son lien (un seul brouillon).
	const orphelin = page.locator('[data-testid="vat-returns-file-notice"][data-code="CORRECTION_DRAFT_ORPHANED"]');
	await expect(orphelin).toContainText('devenus sans objet (périodes 2)');
	await expect(orphelin.getByTestId('vat-return-notice-link')).toHaveAttribute('href', `/vat?returnId=${brouillonT2}`);
	await dialogue.screenshot({ path: capturePath(testInfo, '10-brouillon-rectificatif-sans-objet') });
	if (await page.getByTestId('vat-returns-lock-skip').isVisible()) await page.getByTestId('vat-returns-lock-skip').click();
	else await page.getByTestId('vat-returns-file-close').click();
	await expect(dialogue).toBeHidden();

	// (7) Déposée : le bandeau, la colonne Déclaré, aucun geste d'écriture ; T2 regelé.
	await expect(section.getByTestId('vat-returns-annual-filed-banner')).toContainText(`une période de ${prec} peut encore être rouverte`);
	await expect(section.getByTestId('vat-returns-annual-col-declared').first()).toBeVisible();
	for (const t of ['vat-returns-annual-prepare', 'vat-returns-annual-file', 'vat-returns-annual-delete']) {
		await expect(section.getByTestId(t)).toHaveCount(0);
	}
	await expect(statut(2)).toContainText('Déposée');
	await capturer(page, testInfo, '06-concordance-deposee');

	// (7 bis) Story 84-7 (AC-10, AC-13) : le dépôt du brouillon sans objet est refusé, le message
	// nomme la concordance.
	await page.goto(`/vat?year=${prec}&period=2`);
	await page.getByTestId('vat-returns-file').click();
	await page.getByTestId('vat-returns-file-confirm-button').click();
	await expect(page.getByTestId('vat-returns-file-error')).toContainText(`La concordance annuelle ${prec} a déclaré les corrections`);
	await dialogue.screenshot({ path: capturePath(testInfo, '11-brouillon-sans-objet-refuse') });
	await page.keyboard.press('Escape');
	await expect(dialogue).toBeHidden();

	// (8) Une écriture d'une période non rouverte (T1), puis du T2 regelé : lecture seule, décompte déposé.
	for (const id of [venteT1, venteT2]) {
		await page.goto(`/journal-entries/${id}`);
		await page.getByTestId('edit-entry').click();
		await expect(page.getByTestId('journal-entry-vat-frozen')).toContainText('décompte de TVA déposé');
		await expect(page.getByTestId('journal-entry-line-credit-1')).toBeDisabled();
	}

	// (9) T2 rouvert de nouveau par l'API : son écriture redevient modifiable.
	const ctx9 = await authedApiContext(page);
	try {
		await rouvrir(ctx9, await courantDe(ctx9, prec, 2));
	} finally {
		await disposeContextSafe(ctx9);
	}
	await page.goto(`/journal-entries/${venteT2}`);
	await page.getByTestId('edit-entry').click();
	await expect(page.getByTestId('journal-entry-line-credit-1')).toBeEnabled();

	// (10) Le Lecteur : la section et le bandeau, le XML, aucun geste.
	await clearAuthStorage(page);
	const consultation = await createUser(page, 'Consultation');
	await login(page, consultation, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(section).toBeVisible();
	await expect(section.getByTestId('vat-returns-annual-filed-banner')).toBeVisible();
	await expect(section.getByTestId('vat-returns-download-xml')).toBeVisible();
	for (const t of ['vat-returns-annual-prepare', 'vat-returns-annual-file', 'vat-returns-annual-delete']) {
		await expect(section.getByTestId(t)).toHaveCount(0);
	}
});
