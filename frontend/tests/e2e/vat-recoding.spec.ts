import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createInvoiceWithLinesViaApi,
	createUser,
	todayInZurich,
	USER_PASSWORD,
} from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 82-3c (AC-9) — l'écran « Recoder la TVA des écritures » de bout en bout.
 *
 * Parcours : société de démonstration assujettie (inscription et années réglées **par l'API**),
 * jeu suisse, défauts posés sur 4000 (achat de matériel au taux normal) et 3000 (vente au taux
 * normal) par l'API des défauts (82-3a) ; trois écritures d'achat et une facture validée sans
 * code ; un exercice antérieur clôturé, avec une écriture. L'écran montre les propositions et
 * l'écriture de l'exercice clos grisée avec sa cause ; l'utilisateur corrige un code — retrouvé
 * par l'API du catalogue (genre, catégorie, chiffre à la date), **jamais par un nom écrit en
 * dur** —, recode la sélection ; la fiche montre le code, montants inchangés ; la liste relue ne
 * montre plus ces lignes. Puis période verrouillée : le code TVA y est figé (décision du
 * mainteneur, Epic 84) — l'Administrateur comme le Comptable voient l'écriture grisée, la cause
 * et le remède, et les cases désactivées.
 *
 * Sélecteurs par `data-testid` seulement. Captures (thème clair) : dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de sortie du test.
 */

type Ctx = APIRequestContext;

interface Compte {
	id: number;
	number: string;
	accountType: string;
	version: number;
}

interface Code {
	id: number;
	code: string;
	kind: string;
	rateCategory: string | null;
	active: boolean;
	jurisdiction?: string;
	formBox: number | null;
	atDate?: { formBox: number | null };
}

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `82-3c-${name}.png`) : testInfo.outputPath(`82-3c-${name}.png`);
}

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
}

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function releaseBooksLock(ctx: Ctx): Promise<void> {
	await ctx.post('/api/v1/companies/current/books-lock/release', {
		data: { through: null, motif: 'Fin du test E2E 82-3c' },
	});
}

/** Le code actif suisse de ces attributs à la date (chiffre lu dans `atDate`) — jamais par son nom. */
function codePar(codes: Code[], kind: string, rateCategory: string | null, formBox: number | null): Code {
	const c = codes
		.filter(
			(x) =>
				x.active &&
				(x.jurisdiction ?? 'CH') === 'CH' &&
				x.kind === kind &&
				x.rateCategory === rateCategory &&
				(x.atDate?.formBox ?? x.formBox) === formBox,
		)
		.sort((a, b) => a.id - b.id)[0];
	expect(c, `un code ${kind} ${rateCategory} ${formBox}`).toBeTruthy();
	return c!;
}

async function plan(ctx: Ctx): Promise<Compte[]> {
	return (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
}

async function ecriture(ctx: Ctx, date: string, debit: number, credit: number, description: string): Promise<number> {
	const res = await ctx.post('/api/v1/journal-entries', {
		data: {
			entryDate: date,
			journal: 'Achats',
			description,
			lines: [
				{ accountId: debit, debit: '100.00', credit: '0.00' },
				{ accountId: credit, debit: '0.00', credit: '100.00' },
			],
		},
	});
	expect(res.ok(), `écriture ${description} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

/** Les lignes d'une écriture (id, compte, montants, code). */
async function lignes(ctx: Ctx, id: number) {
	const d = (await (await ctx.get(`/api/v1/journal-entries/${id}`)).json()) as {
		lines: { id: number; accountId: number; debit: string; credit: string; vat?: { codeId: number } }[];
	};
	return d.lines;
}

/**
 * L'exercice civil de l'année : celui qui existe déjà avec ces bornes, sinon créé. Le préréglage
 * `with-company` porte un exercice 2020-2030 qui chevaucherait tout exercice annuel (et ne se
 * clôture pas sans clore l'année en cours) : la spec part donc de `with-company-no-fy`.
 */
async function exerciceCivil(ctx: Ctx, an: number): Promise<number> {
	const debut = `${an}-01-01`;
	const fin = `${an}-12-31`;
	const liste = await ctx.get('/api/v1/fiscal-years');
	expect(liste.ok(), `exercices : ${liste.status()}`).toBeTruthy();
	const existants = (await liste.json()) as { id: number; startDate: string; endDate: string }[];
	const meme = existants.find((f) => f.startDate === debut && f.endDate === fin);
	if (meme) return meme.id;
	const chevauche = existants.find((f) => f.startDate <= fin && f.endDate >= debut);
	expect(chevauche, `un exercice chevauche ${an} : ${JSON.stringify(chevauche)}`).toBeUndefined();
	const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${an}`, startDate: debut, endDate: fin } });
	expect(fy.ok(), `exercice ${an} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
	return ((await fy.json()) as { id: number }).id;
}

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company-no-fy');
	const page = await browser.newPage();
	try {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			await releaseBooksLock(ctx);
		} finally {
			await disposeContextSafe(ctx);
		}
	} finally {
		await page.close();
	}
});

test.afterAll(async () => {
	// Les specs suivantes attendent la société du préréglage commun.
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await releaseBooksLock(ctx);
		await retirerInscriptions(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

test('proposer, corriger, recoder par lots ; exercice clos grisé ; période verrouillée figée ; Comptable bloqué', async ({
	page,
}, testInfo) => {
	const aujourdhui = todayInZurich();
	const annee = Number(aujourdhui.slice(0, 4));
	const debutAnnee = `${annee}-01-02`;
	await login(page);
	let ctx = await authedApiContext(page);
	let materiel: Code, investissement: Code;
	let achatA: number, achatB: number, achatC: number, verrouD: number, verrouE: number, ancienne: number;
	let c4000: Compte;
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get(`/api/v1/vat-codes?date=${aujourdhui}`)).json()) as Code[];
		materiel = codePar(codes, 'purchase', 'normal', 400);
		investissement = codePar(codes, 'purchase', 'normal', 405);
		// La vente imposable au taux normal : chiffre non posé (déduit du taux à la date).
		const vente = codes
			.filter((c) => c.active && (c.jurisdiction ?? 'CH') === 'CH' && c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null)
			.sort((a, b) => a.id - b.id)[0];
		expect(vente, 'la vente au taux normal').toBeTruthy();

		// La facture validée sans code. Story 85-4b (revue P2, M-1) : validée AVANT l'inscription —
		// une facture d'une année servie exige un code (85-4a, `VAT_CODE_REQUIRED`) ; l'exercice de
		// l'année est donc ouvert d'abord.
		await exerciceCivil(ctx, annee);
		const contact = await createContactWithAddressViaApi(page, 'Client recodage E2E');
		await createInvoiceWithLinesViaApi(page, contact, 1);

		// Assujettie depuis l'an passé : inscription et deux années réglées.
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const an of [annee - 1, annee]) {
			const y = await ctx.put(`/api/v1/vat-settings/years/${an}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
			});
			expect(y.ok(), `année ${an} : ${y.status()} ${await y.text()}`).toBeTruthy();
		}

		// Défauts posés par l'API des défauts (82-3a).
		const tous = await plan(ctx);
		c4000 = tous.find((a) => a.number === '4000')!;
		const c3000 = tous.find((a) => a.number === '3000')!;
		// La banque du préréglage (`with-company-no-fy` : 1000, 1100, 2000, 3000, 4000).
		const banque = tous.find((a) => a.number === '1100');
		expect(banque, 'le compte 1100 du préréglage').toBeTruthy();
		const defauts = await ctx.post('/api/v1/accounts/vat-defaults', {
			data: {
				accounts: [
					{ accountId: c4000.id, version: c4000.version, vatCodeId: materiel.id },
					{ accountId: c3000.id, version: c3000.version, vatCodeId: vente!.id },
				],
			},
		});
		expect(defauts.ok(), `défauts : ${defauts.status()} ${await defauts.text()}`).toBeTruthy();
		// Le lot répond 200 même quand un défaut est refusé (`failed[]`, par ex. déjà posé).
		const poses = (await defauts.json()) as { accepted: unknown[]; failed: unknown[] };
		expect(poses.failed, `défauts refusés : ${JSON.stringify(poses.failed)}`).toEqual([]);
		expect(poses.accepted).toHaveLength(2);

		// Un exercice antérieur (celui de l'année est ouvert plus haut), une écriture, puis clôturé.
		const fyId = await exerciceCivil(ctx, annee - 1);
		ancienne = await ecriture(ctx, `${annee - 1}-06-15`, c4000.id, banque!.id, 'Achat de l’an passé');
		const close = await ctx.post(`/api/v1/fiscal-years/${fyId}/close`);
		expect(close.ok(), `clôture : ${close.status()} ${await close.text()}`).toBeTruthy();

		// Trois achats du jour, deux achats en début d'année (pour le verrou) ; la facture plus haut.
		achatA = await ecriture(ctx, aujourdhui, c4000.id, banque!.id, 'Achat A');
		achatB = await ecriture(ctx, aujourdhui, c4000.id, banque!.id, 'Achat B');
		achatC = await ecriture(ctx, aujourdhui, c4000.id, banque!.id, 'Achat C');
		verrouD = await ecriture(ctx, debutAnnee, c4000.id, banque!.id, 'Achat D (période verrouillée)');
		verrouE = await ecriture(ctx, debutAnnee, c4000.id, banque!.id, 'Achat E (période verrouillée)');
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. Le bouton de la liste des écritures.
	await page.goto('/journal-entries');
	const bouton = page.getByTestId('journal-entries-vat-recoding');
	await expect(bouton).toBeVisible();
	await capture(page, testInfo, '01-bouton-liste-des-ecritures');
	await bouton.click();
	await expect(page).toHaveURL('/journal-entries/vat-recoding');

	// 2. Les filtres : de l'an passé à la fin de l'année.
	await page.getByTestId('vat-recoding-from').fill(`${annee - 1}-01-01`);
	await page.getByTestId('vat-recoding-to').fill(`${annee}-12-31`);
	await capture(page, testInfo, '02-filtres');
	await page.getByTestId('vat-recoding-show').click();
	await expect(page.getByTestId('vat-recoding-total')).toBeVisible();

	// 3. L'écriture de l'exercice clos, grisée avec sa cause ; les achats proposés, décochés.
	await expect(page.getByTestId(`vat-recoding-entry-${ancienne}`)).toHaveAttribute('data-state', 'refused');
	await expect(page.getByTestId(`vat-recoding-entry-cause-${ancienne}`)).toBeVisible();
	const ligneA = (await (async () => {
		const c = await authedApiContext(page);
		try {
			// `await` : sans lui, le `finally` ferme le contexte avant la réponse (« Request context
			// disposed », observé au rejeu de la revue P2 de 85-4b).
			return await lignes(c, achatA);
		} finally {
			await disposeContextSafe(c);
		}
	})()).find((l) => l.accountId === c4000.id)!;
	const champA = page.getByTestId(`vat-recoding-${ligneA.id}-vat-code`);
	await expect(champA).toBeEnabled();
	await expect(champA).toHaveValue(new RegExp(`\\(${materiel.code} · 400\\)`));
	await expect(page.getByTestId(`vat-recoding-line-check-${ligneA.id}`)).not.toBeChecked();
	await capture(page, testInfo, '03-apercu');

	// 4. Corriger A vers l'investissement (le choix coche la ligne), cocher B et C, recoder.
	await champA.click();
	await capture(page, testInfo, '04-selecteur-ouvert');
	await page.getByTestId(`vat-recoding-${ligneA.id}-vat-code-option-${investissement.code}`).click();
	await expect(page.getByTestId(`vat-recoding-line-check-${ligneA.id}`)).toBeChecked();
	ctx = await authedApiContext(page);
	let lignesB: Awaited<ReturnType<typeof lignes>>;
	let lignesC: Awaited<ReturnType<typeof lignes>>;
	try {
		lignesB = await lignes(ctx, achatB);
		lignesC = await lignes(ctx, achatC);
	} finally {
		await disposeContextSafe(ctx);
	}
	const idB = lignesB.find((l) => l.accountId === c4000.id)!.id;
	const idC = lignesC.find((l) => l.accountId === c4000.id)!.id;
	await page.getByTestId(`vat-recoding-line-check-${idB}`).check();
	await page.getByTestId(`vat-recoding-line-check-${idC}`).check();
	// Textes entiers : « 3 » se retrouverait dans « 13 », « 1 » dans « refusées : 1 ».
	await expect(page.getByTestId('vat-recoding-counter')).toHaveText(
		/^Lignes sélectionnées : 3 · écritures : 3 · dont avec avertissement : \d+$/,
	);
	await page.getByTestId('vat-recoding-apply').click();
	await expect(page.getByTestId('vat-recoding-report-summary')).toHaveText('Écritures recodées : 3 · refusées : 0');
	await capture(page, testInfo, '05-compte-rendu');

	// 5. La liste relue ne montre plus ces écritures ; la fiche montre le code, montants inchangés.
	await expect(page.getByTestId(`vat-recoding-entry-${achatA}`)).toHaveCount(0);
	await expect(page.getByTestId(`vat-recoding-entry-${achatB}`)).toHaveCount(0);
	ctx = await authedApiContext(page);
	try {
		const apres = (await lignes(ctx, achatA)).find((l) => l.id === ligneA.id)!;
		expect(apres.vat?.codeId).toBe(investissement.id);
		expect(apres.debit).toBe(ligneA.debit);
		expect(apres.credit).toBe(ligneA.credit);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/journal-entries/${achatA}`);
	await expect(page.getByTestId(`entry-line-vat-${ligneA.id}`)).toContainText(investissement.code);

	// 6. Période verrouillée jusqu'au 2 janvier : le code TVA de D et E est figé, même pour
	//    l'Administrateur (décision du mainteneur, Epic 84) — grisées, la cause et le remède écrits.
	ctx = await authedApiContext(page);
	let idD: number, idE: number;
	try {
		const lock = await ctx.post('/api/v1/companies/current/books-lock', { data: { through: debutAnnee } });
		expect(lock.ok(), `verrou : ${lock.status()} ${await lock.text()}`).toBeTruthy();
		idD = (await lignes(ctx, verrouD)).find((l) => l.accountId === c4000.id)!.id;
		idE = (await lignes(ctx, verrouE)).find((l) => l.accountId === c4000.id)!.id;
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto('/journal-entries/vat-recoding');
	await page.getByTestId('vat-recoding-from').fill(`${annee}-01-01`);
	await page.getByTestId('vat-recoding-to').fill(`${annee}-12-31`);
	await page.getByTestId('vat-recoding-show').click();
	await expect(page.getByTestId(`vat-recoding-entry-cause-${verrouD}`)).toContainText('La période est verrouillée');
	await expect(page.getByTestId(`vat-recoding-entry-cause-${verrouD}`)).toContainText('lever le verrou de période');
	await expect(page.getByTestId(`vat-recoding-entry-locked-${verrouD}`)).toHaveCount(0);
	await expect(page.getByTestId(`vat-recoding-line-check-${idD}`)).toBeDisabled();
	await capture(page, testInfo, '06-periode-verrouillee-code-fige');

	// 7. Un Comptable : la phrase, la case de E désactivée.
	await clearAuthStorage(page);
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);
	await page.goto('/journal-entries/vat-recoding');
	await page.getByTestId('vat-recoding-from').fill(`${annee}-01-01`);
	await page.getByTestId('vat-recoding-to').fill(`${annee}-12-31`);
	await page.getByTestId('vat-recoding-show').click();
	await expect(page.getByTestId(`vat-recoding-entry-cause-${verrouE}`)).toBeVisible();
	await expect(page.getByTestId(`vat-recoding-line-check-${idE}`)).toBeDisabled();
	await capture(page, testInfo, '07-comptable-periode-verrouillee');
});
