/**
 * Story 82-2b (AC-1) — « Modifier les attributs » sur la fiche d'une écriture, E2E partiel.
 *
 * Montage par l'API (préréglage `with-company`) : jeu suisse installé (`POST
 * /vat-codes/swiss-set`), société inscrite et années réglées en méthode effective (81-3), compte de
 * la TVA due, compte de produit. Les codes se retrouvent **par genre et catégorie** dans le
 * catalogue daté (`GET /vat-codes?date=`), jamais par un nom écrit en dur. Une écriture de vente
 * codée (base et TVA), une facture validée sans TVA (écriture de pièce), une écriture de dix
 * lignes.
 *
 * 1. Pièce d'une période ouverte : le bouton s'offre (TVA seule), dialogue « sans gel ».
 * 2. Gel des montants du compte de produit : le bouton à côté de *Modifier*, dialogue ;
 *    l'Administrateur recode la base et la ligne de TVA ; la fiche montre le nouveau code, et le
 *    `GET` relit une `version` augmentée d'une unité et des montants inchangés (la valeur qui
 *    traverse la frontière HTTP). Capture de la liste ouverte sur la dernière ligne de
 *    l'écriture de dix lignes.
 * 3. Verrou des livres posé (le code TVA y est figé, même accusé — décision du mainteneur,
 *    Epic 84) : fiche de la pièce en lecture seule, sans bouton ; sur la vente, le code TVA
 *    désactivé avec la cause du verrou, le libellé corrigé avec l'accusé ; le serveur refuse
 *    le code TVA accusé (`400 PERIOD_LOCKED`).
 * 4. Un Comptable voit la phrase, des champs désactivés, et ne peut pas envoyer.
 * 5. Capture : exercice clos (réponse du `GET` simulée dans le navigateur, comme la 36-16a :
 *    clore un exercice demande un bilan, sur une base partagée entre specs) — TVA désactivée.
 *
 * Nettoyage : verrou levé et gel levé en `finally`, inscriptions retirées (`afterAll` et
 * `beforeAll`, la société d'essai étant partagée). Captures (thème clair) dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du test — hors dépôt.
 */

import path from 'node:path';
import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createContactWithAddressViaApi, createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { retirerInscriptions } from './helpers/vat-settings';

type Ctx = APIRequestContext;

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.screenshot({ path: capturePath(testInfo, `82-2b-${name}`), fullPage: true });
}

async function releaseBooksLock(ctx: Ctx): Promise<void> {
	await ctx.post('/api/v1/companies/current/books-lock/release', {
		data: { through: null, motif: 'Fin du test E2E 82-2b' },
	});
}

async function nettoyer(page: Page): Promise<void> {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await releaseBooksLock(ctx);
		await retirerInscriptions(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
}

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	const page = await browser.newPage();
	try {
		await nettoyer(page);
	} finally {
		await page.close();
	}
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test.afterAll(async ({ browser }) => {
	const page = await browser.newPage();
	try {
		await nettoyer(page);
	} finally {
		await page.close();
	}
});

interface Compte {
	id: number;
	number: string;
	role?: string | null;
}

interface Code {
	id: number;
	code: string;
	kind: string;
	rateCategory: string | null;
	formBox: number | null;
	active: boolean;
}

interface Ligne {
	id: number;
	accountId: number;
	lineOrder: number;
	debit: string;
	credit: string;
	vat?: { codeId: number; role: string; group: number };
}

async function creerCompte(ctx: Ctx, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

/** Le compte de ce rôle, créé s'il manque (rôles singletons). */
async function compteDeRole(ctx: Ctx, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

/** Le code actif de vente sans chiffre posé, à cette catégorie de taux (par genre et catégorie). */
function venteSansChiffre(codes: Code[], categorie: string): Code {
	const c = codes.find((x) => x.active && x.kind === 'sale' && x.rateCategory === categorie && x.formBox === null);
	expect(c, `code de vente ${categorie} du jeu suisse`).toBeTruthy();
	return c!;
}

async function lireEcriture(ctx: Ctx, id: number): Promise<{ version: number; description: string; lines: Ligne[] }> {
	const res = await ctx.get(`/api/v1/journal-entries/${id}`);
	expect(res.ok(), `écriture ${id} : ${res.status()}`).toBeTruthy();
	const e = (await res.json()) as { version: number; description: string; lines: Ligne[] };
	e.lines.sort((a, b) => a.lineOrder - b.lineOrder);
	return e;
}

async function creerEcriture(ctx: Ctx, date: string, description: string, lines: unknown[]): Promise<number> {
	const res = await ctx.post('/api/v1/journal-entries', {
		data: { entryDate: date, journal: 'Ventes', description, lines },
	});
	expect(res.status(), await res.text()).toBe(201);
	return ((await res.json()) as { id: number }).id;
}

/**
 * Un code actif de vente non soumise (sans catégorie de taux, chiffre 220 : exportation ou prestation
 * exonérée), choisi par ses attributs, jamais par son nom.
 */
function venteNonSoumise(codes: Code[]): Code {
	const c = codes.find((x) => x.active && x.kind === 'sale' && x.rateCategory === null && x.formBox === 220);
	expect(c, 'code de vente non soumise du jeu suisse').toBeTruthy();
	return c!;
}

/**
 * Une facture de 100.— sans TVA, validée : son écriture est une écriture de pièce. Story 85-4b (revue
 * P2, M-1) : la société étant inscrite à une année servie, sa ligne chiffrée porte un code (85-4a :
 * `VAT_CODE_REQUIRED` sinon) — un code de vente non soumise, à 0 %.
 */
async function ecritureDeFacture(page: Page, ctx: Ctx, date: string, vatCodeId: number): Promise<number> {
	const contactId = await createContactWithAddressViaApi(page, `Client attributs ${Date.now() % 100000}`);
	const created = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: date,
			lines: [{ description: 'Prestation', quantity: '1', unitPrice: '100.00', vatRate: '0', vatCodeId }],
		},
	});
	expect(created.ok(), `facture : ${created.status()} ${await created.text()}`).toBeTruthy();
	const id = (await created.json()).id as number;
	const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
	expect(validated.ok(), `validation : ${validated.status()} ${await validated.text()}`).toBeTruthy();
	const invoice = await (await ctx.get(`/api/v1/invoices/${id}`)).json();
	return invoice.journalEntryId as number;
}

/** Ouvre la liste du sélecteur de la ligne `lineId` et choisit le code. */
async function choisirCode(page: Page, lineId: number, code: Code): Promise<void> {
	const champ = page.getByTestId(`line-attributes-${lineId}-vat-code`);
	await expect(champ).toBeEnabled();
	await champ.click();
	await page.getByTestId(`line-attributes-${lineId}-vat-code-option-${code.code}`).click();
}

test('attributs de ligne : sans gel, gel des montants, verrou et accusé, Comptable, exercice clos', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	const jour = todayInZurich();
	const borne = ajouterJoursIso(jour, -1);
	const date = ajouterJoursIso(jour, -3);
	test.skip(
		date.slice(0, 4) !== jour.slice(0, 4),
		'du 1er au 3 janvier, l’écriture d’avant la borne tomberait hors de l’exercice semé',
	);
	const annee = Number(jour.slice(0, 4));
	const k = Date.now().toString().slice(-5);

	await login(page);
	const ctx = await authedApiContext(page);
	let produit: Compte | undefined;
	try {
		// --- Montage ---------------------------------------------------------------------
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const inscription = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(inscription.ok(), `inscription : ${inscription.status()} ${await inscription.text()}`).toBeTruthy();
		const reglage = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
		});
		expect(reglage.ok(), `année : ${reglage.status()} ${await reglage.text()}`).toBeTruthy();
		const codes = (await (await ctx.get(`/api/v1/vat-codes?date=${date}`)).json()) as Code[];
		const normal = venteSansChiffre(codes, 'normal');
		const reduit = venteSansChiffre(codes, 'reduced');
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		produit = await creerCompte(ctx, { number: `37${k}`, name: 'Ventes de services', accountType: 'Revenue' });
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		const debiteurs = plan.find((a) => a.number === '1100');
		expect(debiteurs, 'compte 1100 du seed').toBeTruthy();

		const vente = await creerEcriture(ctx, date, `Vente codée ${k}`, [
			{ accountId: debiteurs!.id, debit: '108.10', credit: '0.00' },
			{ accountId: produit.id, debit: '0.00', credit: '100.00', vat: { codeId: normal.id, role: 'base', group: 1 } },
			{ accountId: tvaDue.id, debit: '0.00', credit: '8.10', vat: { codeId: normal.id, role: 'tax', group: 1 } },
		]);
		const dixLignes = await creerEcriture(
			ctx,
			date,
			`Ventes du mois ${k}`,
			Array.from({ length: 10 }, (_, i) =>
				i < 5
					? { accountId: debiteurs!.id, debit: '10.00', credit: '0.00' }
					: { accountId: produit!.id, debit: '0.00', credit: '10.00', vat: { codeId: normal.id, role: 'base', group: 1 } },
			),
		);
		const piece = await ecritureDeFacture(page, ctx, date, venteNonSoumise(codes).id);
		const avant = await lireEcriture(ctx, vente);
		const [, baseLine, taxLine] = avant.lines;

		// --- 1. Pièce d'une période ouverte : TVA seule -----------------------------------
		await page.goto(`/journal-entries/${piece}`);
		await page.getByTestId('line-attributes-open').click();
		await expect(page.getByTestId('line-attributes-dialog')).toBeVisible();
		await expect(page.getByTestId('line-attributes-description')).toBeDisabled();
		await capture(page, testInfo, '1-dialogue-sans-gel-piece');
		await page.keyboard.press('Escape');
		await expect(page.getByTestId('line-attributes-dialog')).toHaveCount(0);

		// --- 2. Gel des montants du compte de produit : à côté de « Modifier » -------------
		const gel = await ctx.post(`/api/v1/accounts/${produit.id}/freeze`, { data: { amountsThrough: borne } });
		expect(gel.status(), await gel.text()).toBe(200);
		try {
			await page.goto(`/journal-entries/${vente}`);
			await expect(page.getByTestId('edit-entry')).toBeVisible();
			await page.getByTestId('line-attributes-open').click();
			await expect(page.getByTestId(`line-attributes-${baseLine.id}-vat-code`)).toBeEnabled();
			await capture(page, testInfo, '2-dialogue-gel-des-montants');
			// Sous gel des montants, les codes TVA se recodent sans accusé.
			await choisirCode(page, baseLine.id, reduit);
			await choisirCode(page, taxLine.id, reduit);
			await page.getByTestId('line-attributes-save').click();
			await expect(page.getByTestId('line-attributes-dialog')).toHaveCount(0);
			await expect(page.getByTestId(`entry-line-vat-${baseLine.id}`)).toContainText(reduit.code);

			const apres = await lireEcriture(ctx, vente);
			expect(apres.version).toBe(avant.version + 1);
			expect(apres.lines.map((l) => [l.id, l.accountId, l.debit, l.credit])).toEqual(
				avant.lines.map((l) => [l.id, l.accountId, l.debit, l.credit]),
			);
			expect(apres.lines.map((l) => l.vat?.codeId ?? null)).toEqual([null, reduit.id, reduit.id]);

			// Dix lignes : la liste ouverte sur la dernière, dans le dialogue qui défile.
			const dix = await lireEcriture(ctx, dixLignes);
			const derniere = dix.lines[dix.lines.length - 1];
			await page.goto(`/journal-entries/${dixLignes}`);
			await page.getByTestId('line-attributes-open').click();
			const champ = page.getByTestId(`line-attributes-${derniere.id}-vat-code`);
			await expect(champ).toBeEnabled();
			await champ.scrollIntoViewIfNeeded();
			await champ.click();
			await expect(page.getByTestId(`line-attributes-${derniere.id}-vat-code-option-${reduit.code}`)).toBeVisible();
			await capture(page, testInfo, '2-dix-lignes-liste-ouverte-derniere-ligne');
			await page.keyboard.press('Escape');
			await page.keyboard.press('Escape');
		} finally {
			await ctx.post(`/api/v1/accounts/${produit.id}/freeze/release`, {
				data: { amountsThrough: null, motif: 'Fin du test E2E 82-2b' },
			});
		}

		// --- 3. Verrou des livres : le code TVA figé (décision du mainteneur, Epic 84) ----
		const lock = await ctx.post('/api/v1/companies/current/books-lock', { data: { through: borne } });
		expect(lock.ok(), `verrou : ${lock.status()} ${await lock.text()}`).toBeTruthy();

		// La pièce : TVA figée par le verrou, libellé gardé par la pièce — rien à offrir.
		await page.goto(`/journal-entries/${piece}`);
		await expect(page.getByTestId('edit-permission-notice')).toContainText('L’écriture est en lecture seule.');
		await expect(page.getByTestId('line-attributes-open')).toHaveCount(0);
		await capture(page, testInfo, '3-fiche-piece-verrou-lecture-seule');

		// La vente : le code TVA désactivé avec la cause du verrou, le libellé avec l'accusé.
		const avantVerrou = await lireEcriture(ctx, vente);
		await page.goto(`/journal-entries/${vente}`);
		await expect(page.getByTestId('modification-blocked-reason')).toContainText('restent figés');
		await expect(page.getByTestId('modification-blocked-reason')).toContainText('codes TVA');
		await page.getByTestId('line-attributes-open').click();
		await expect(page.getByTestId(`line-attributes-${baseLine.id}-vat-code`)).toBeDisabled();
		await expect(page.getByTestId(`line-attributes-${baseLine.id}-vat-code-hint`)).toContainText('La période est verrouillée');
		await page.getByTestId('line-attributes-description').fill(`Vente codée ${k}, corrigée`);
		await page.getByTestId('line-attributes-save').click();
		await expect(page.getByTestId('line-attributes-warning')).toBeVisible();
		const [y, m, d] = borne.split('-');
		await expect(page.getByTestId('line-attributes-warning-locked')).toContainText(`${d}.${m}.${y}`);
		await capture(page, testInfo, '3-confirmation-accuse-libelle');
		await page.getByTestId('line-attributes-confirm').click();
		await expect(page.getByTestId('line-attributes-dialog')).toHaveCount(0);

		const apresVerrou = await lireEcriture(ctx, vente);
		expect(apresVerrou.version).toBe(avantVerrou.version + 1);
		expect(apresVerrou.description).toBe(`Vente codée ${k}, corrigée`);
		expect(apresVerrou.lines.map((l) => [l.id, l.accountId, l.debit, l.credit, l.vat?.codeId ?? null])).toEqual(
			avantVerrou.lines.map((l) => [l.id, l.accountId, l.debit, l.credit, l.vat?.codeId ?? null]),
		);

		// Le serveur refuse le code TVA sous verrou, même accusé : `400 PERIOD_LOCKED`.
		const refus = await ctx.patch(`/api/v1/journal-entries/${vente}/line-attributes`, {
			data: {
				version: apresVerrou.version,
				lines: [{ lineId: baseLine.id, vat: { codeId: normal.id, role: 'base', group: 1 } }],
				acknowledgeClosedPeriods: true,
			},
		});
		expect(refus.status(), await refus.text()).toBe(400);
		expect((await refus.json()).error.code).toBe('PERIOD_LOCKED');

		// --- 5. Exercice clos (réponse du GET simulée) : TVA désactivée --------------------
		await page.route(`**/api/v1/journal-entries/${vente}`, async (route) => {
			if (route.request().method() !== 'GET') return route.continue();
			const res = await route.fetch();
			const body = await res.json();
			const cause = { code: 'FISCAL_YEAR_CLOSED', label: 'Exercice 2025', details: { fiscalYearName: 'Exercice 2025' } };
			body.modificationBlockedBy = 'FISCAL_YEAR_CLOSED';
			body.modificationBlockedLabel = null;
			body.editPermission = {
				amounts: { verdict: 'refused', cause },
				vatAttributes: { verdict: 'refused', cause },
				otherAttributes: { verdict: 'needsAcknowledgement', cause },
				attachDocument: { verdict: 'allowed', cause: null },
				deleteDocument: { verdict: 'refused', cause },
				freezes: [cause],
			};
			await route.fulfill({ response: res, json: body });
		});
		await page.goto(`/journal-entries/${vente}`);
		await page.getByTestId('line-attributes-open').click();
		await expect(page.getByTestId(`line-attributes-${baseLine.id}-vat-code`)).toBeDisabled();
		await expect(page.getByTestId('line-attributes-description')).toBeEnabled();
		await capture(page, testInfo, '5-dialogue-exercice-clos-simule');
		await page.unroute(`**/api/v1/journal-entries/${vente}`);
		await page.keyboard.press('Escape');

		// --- 4. Comptable : dialogue informatif -------------------------------------------
		const comptable = await createUser(page, 'Comptable');
		await login(page, comptable, USER_PASSWORD);
		await page.goto(`/journal-entries/${vente}`);
		await page.getByTestId('line-attributes-open').click();
		await expect(page.getByTestId('line-attributes-admin-only')).toContainText('Seul un Administrateur');
		await expect(page.getByTestId(`line-attributes-${baseLine.id}-vat-code`)).toBeDisabled();
		await expect(page.getByTestId('line-attributes-description')).toBeDisabled();
		await expect(page.getByTestId('line-attributes-save')).toBeDisabled();
		await capture(page, testInfo, '4-comptable-dialogue-informatif');
	} finally {
		await releaseBooksLock(ctx);
		if (produit) {
			await ctx.post(`/api/v1/accounts/${produit.id}/freeze/release`, {
				data: { amountsThrough: null, motif: 'Fin du test E2E 82-2b' },
			});
		}
		await disposeContextSafe(ctx);
	}
});
