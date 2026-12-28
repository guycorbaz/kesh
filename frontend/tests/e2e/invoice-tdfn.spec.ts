import path from 'node:path';
import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import { ensurePrimaryBankAccountViaApi, todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { creerCompte, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 86-4b — les factures client d'une année en TDFN (contre-prestations convenues), à l'écran.
 *
 * Montage par l'API (86-1b) : inscription dès l'an dernier, l'année en cours au taux de la dette
 * fiscale nette, une activité **sans taux net** pour l'année, un code d'activité (TDFN) et le code de
 * vente de la méthode effective dont il est l'équivalent, un compte de produit au code de vente, un
 * article à ce code, un client suisse.
 *
 * (a) l'article ajouté à la facture → la ligne propose le **code d'activité** (« Selon l'article »,
 *     l'activité nommée) ; l'avis `sale` est affiché ;
 * (b) une ligne sans code possible (compte sans défaut, article sans code) → validation refusée, la
 *     ligne nommée (`VAT_CODE_REQUIRED`) ;
 * (c)(d) validation → bandeau `VAT_NET_RATE_MISSING` (Administrateur : le chemin lié) ; l'écriture n'a
 *     aucune ligne de TVA, sa base TVA comprise ; le PDF se télécharge ; l'avoir montre l'avis
 *     `credit-note` ; le solde d'escompte d'une seconde facture dit « Aucune ligne de TVA… » ;
 * (e) sondes négatives : même formulaire en année effective, en TDFN reçue, société non assujettie →
 *     aucun avis (c'est ce qui tient `parTdfn` d'accord avec la règle du serveur) ;
 * (f) refus « code sans activité » (AC-8) : la réponse du serveur est **substituée** (`page.route`) —
 *     la route des codes refuse de créer une vente imposable sans activité valide en TDFN
 *     (`ActivityRequired`) et ne tolère son absence que sur un code qui l'était déjà ; le refus
 *     lui-même est gardé par `documents_tdfn_e2e.rs` ; ici, le rendu par rôle ;
 * (g) refus de l'option (AC-9) : un code de vente au chiffre de l'option, valide en TDFN, créé par la
 *     route des codes → validation refusée, la phrase de l'AC-9, aucun lien.
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */

const ANNEE = Number(todayInZurich().slice(0, 4));

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page, user = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', user);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Les réglages de facturation d'avant le cas, restaurés à la fin. */
let reglagesAvant: Record<string, unknown> | null = null;

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		if (reglagesAvant !== null) {
			const actuels = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
			const put = await ctx.put('/api/v1/company/invoice-settings', {
				data: { ...actuels, defaultRevenueAccountId: reglagesAvant.defaultRevenueAccountId ?? null },
			});
			expect(put.ok(), `restauration des réglages : ${put.status()}`).toBeTruthy();
			reglagesAvant = null;
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

async function poster<T>(ctx: APIRequestContext, url: string, data: unknown, quoi: string): Promise<T> {
	const r = await ctx.post(url, { data });
	expect(r.ok(), `${quoi} : ${r.status()} ${await r.text()}`).toBeTruthy();
	return (await r.json()) as T;
}

type Reglage = { method: 'net_tax_rate' | 'effective'; consideration: 'agreed' | 'received' };

/** Inscription dès l'an dernier ; l'année en cours au réglage donné. */
async function inscrire(ctx: APIRequestContext, r: Reglage) {
	await retirerInscriptions(ctx);
	await poster(
		ctx,
		'/api/v1/vat-settings/registrations',
		{ registeredFrom: `${ANNEE - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		'inscription',
	);
	const y = await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
		data: {
			method: r.method,
			periodicity: 'yearly',
			consideration: r.consideration,
			reason: 'Mise en place E2E',
		},
	});
	expect(y.ok(), `année ${ANNEE} : ${y.status()} ${await y.text()}`).toBeTruthy();
}

interface Montage {
	activite: { id: number; numero: string };
	codeActivite: { id: number; code: string };
	vente: { id: number; code: string };
	produit: Compte;
	sansCode: Compte;
	client: number;
	nomClient: string;
	article: string;
}

/** Jeu suisse, activité sans taux net, code d'activité et son code de vente, comptes, client, article. */
async function monter(ctx: APIRequestContext, k: string): Promise<Montage> {
	const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
	expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
	await inscrire(ctx, { method: 'net_tax_rate', consideration: 'agreed' });
	const numero = String((Date.now() % 90000) + 10000);
	const a = await poster<{ activity: { id: number } }>(
		ctx,
		'/api/v1/vat-activities',
		{ activityNumber: numero, label: `Conseil ${k}` },
		'activité',
	);
	const codeActivite = await poster<{ id: number; code: string }>(
		ctx,
		'/api/v1/vat-codes',
		{
			code: `A${k}`,
			label: 'Ventes de conseil',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['net_tax_rate'],
			deductiblePct: '100.00',
			active: true,
			equivalences: [],
			activityId: a.activity.id,
		},
		'code d’activité',
	);
	const vente = await poster<{ id: number; code: string }>(
		ctx,
		'/api/v1/vat-codes',
		{
			code: `V${k}`,
			label: 'Ventes au taux normal',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: true,
			equivalences: [{ method: 'net_tax_rate', equivalentCodeId: codeActivite.id }],
		},
		'code de vente',
	);
	const produit = await creerCompte(ctx, {
		number: `36${k}`,
		name: 'Prestations de conseil',
		accountType: 'Revenue',
		defaultVatCodeId: vente.id,
	});
	const sansCode = await creerCompte(ctx, { number: `37${k}`, name: 'Ventes diverses', accountType: 'Revenue' });
	const nomClient = `Atelier Lac ${k}`;
	const c = await poster<{ id: number }>(
		ctx,
		'/api/v1/contacts',
		{
			contactType: 'Entreprise',
			name: nomClient,
			isClient: true,
			isSupplier: false,
			addressStructured: { street: 'Rue du Lac', building: '4', postalCode: '1003', city: 'Lausanne', country: 'CH' },
		},
		'contact',
	);
	const article = `Mandat ${k}`;
	await poster(
		ctx,
		'/api/v1/products',
		{
			name: article,
			unitPrice: '100.00',
			vatRate: '8.10',
			defaultRevenueAccountId: produit.id,
			vatCodeId: vente.id,
			priceType: 'net',
		},
		'article',
	);
	return {
		activite: { id: a.activity.id, numero },
		codeActivite,
		vente,
		produit,
		sansCode,
		client: c.id,
		nomClient,
		article,
	};
}

/** Une facture au code donné, créée par l'API (brouillon) ; validée si `valider`. */
async function factureParApi(ctx: APIRequestContext, m: Montage, vatCodeId: number, valider: boolean): Promise<number> {
	const today = todayInZurich();
	const f = await poster<{ id: number }>(
		ctx,
		'/api/v1/invoices',
		{
			contactId: m.client,
			date: today,
			dueDate: today,
			reverseCharge: null,
			lines: [
				{
					description: 'Mandat de conseil',
					quantity: '1',
					unitPrice: '100.00',
					vatRate: '8.1',
					vatCodeId,
					revenueAccountId: m.produit.id,
				},
			],
		},
		'facture',
	);
	if (valider) await poster(ctx, `/api/v1/invoices/${f.id}/validate`, {}, 'validation');
	return f.id;
}

async function nouvelleFacture(page: Page, client: string) {
	await page.goto('/invoices/new');
	await page.locator('#invoice-contact').click();
	await page.locator('#invoice-contact').fill(client);
	await page.getByRole('option', { name: new RegExp(client) }).first().click();
}

async function depuisCatalogue(page: Page, article: string) {
	await page.getByRole('button', { name: /Depuis catalogue/ }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.getByPlaceholder(/Rechercher un produit/).fill(article);
	await page.getByRole('dialog').getByRole('button').filter({ hasText: article }).first().click();
}

async function enregistrer(page: Page): Promise<number> {
	await page.getByTestId('create-invoice-button').click();
	await expect(page).toHaveURL(/\/invoices\/\d+$/);
	return Number(page.url().split('/').pop());
}

const champCode = (page: Page, i: number) => page.getByTestId(`invoice-line-${i}-vat-code`);

test('(a) (c) (d) TDFN : code d’activité proposé, avis, taux net manquant, écriture sans TVA, PDF, avoir, solde', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let m: Montage;
	try {
		m = await monter(ctx, k);
	} finally {
		await disposeContextSafe(ctx);
	}

	// (a) l'avis et le code d'activité proposé « Selon l'article ».
	await nouvelleFacture(page, m.nomClient);
	await expect(page.getByTestId('vat-method-notice-sale')).toBeVisible();
	await expect(page.getByTestId('vat-method-notice-sale')).toContainText('Taux de la dette fiscale nette (TDFN)');
	await depuisCatalogue(page, m.article);
	await page.getByTestId('invoice-line-remove-0').click();
	await expect(champCode(page, 0)).toHaveValue(new RegExp(`^Selon l’article : .*8,1 % \\(${m.codeActivite.code} · act\\. ${m.activite.numero} `));
	await page.screenshot({ path: capturePath(testInfo, '01-facture-tdfn-avis-code-activite'), fullPage: true });

	// (c) validation : le taux net manque, l'avertissement le dit — l'Administrateur a le chemin lié.
	const id = await enregistrer(page);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
	const avert = page.getByTestId('invoice-warning-VAT_NET_RATE_MISSING');
	await expect(avert).toContainText('Ligne 1');
	await expect(avert).toContainText(String(ANNEE));
	await expect(avert.getByTestId('invoice-warning-path-link')).toHaveCount(3);
	await page.screenshot({ path: capturePath(testInfo, '02-validation-taux-net-manquant'), fullPage: true });

	// (d) l'écriture : aucune ligne de TVA, base TVA comprise ; le PDF ; les champs de la fiche.
	const relu = await authedApiContext(page);
	let seconde: number;
	try {
		const facture = (await (await relu.get(`/api/v1/invoices/${id}`)).json()) as {
			journalEntryId: number;
			saleForm?: string;
			saleHasActivityCode?: boolean;
		};
		expect(facture.saleForm).toBe('tdfn');
		expect(facture.saleHasActivityCode).toBe(true);
		const ecriture = (await (await relu.get(`/api/v1/journal-entries/${facture.journalEntryId}`)).json()) as {
			lines: { credit: string; vat?: { codeId: number; role: string } | null }[];
		};
		const codees = ecriture.lines.filter((l) => l.vat);
		expect(codees.map((l) => l.vat!.role)).toEqual(['base']);
		expect(codees[0].vat!.codeId).toBe(m.codeActivite.id);
		expect(Number(codees[0].credit)).toBeCloseTo(108.1, 2);
		const pdf = await relu.get(`/api/v1/invoices/${id}/pdf`);
		expect(pdf.ok(), `PDF : ${pdf.status()}`).toBeTruthy();
		expect(pdf.headers()['content-type']).toContain('application/pdf');
		seconde = await factureParApi(relu, m, m.codeActivite.id, true);
	} finally {
		await disposeContextSafe(relu);
	}

	// L'avoir : l'avis `credit-note`, sous la phrase de 85-5.
	await page.reload();
	await page.getByTestId('invoice-credit-note-button').click();
	await expect(page.getByTestId('invoice-credit-note-vat-note')).toBeVisible();
	await expect(page.getByTestId('vat-method-notice-credit-note')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '03-avoir-avis'), fullPage: true });
	await page.getByTestId('invoice-credit-note-close').click();

	// Le solde d'escompte d'une seconde facture : « Aucune ligne de TVA… », aide de l'escompte.
	await page.goto(`/invoices/${seconde}`);
	await page.getByTestId('write-off-open').click();
	await page.getByTestId('write-off-nature-discount').check();
	await expect(page.getByTestId('write-off-vat-note')).toHaveText(
		'Aucune ligne de TVA : la vente a été comptabilisée TVA comprise, le solde l’est de même.',
	);
	await expect(page.getByTestId('write-off-nature-discount').locator('xpath=ancestor::label')).toContainText(
		'L’écart diminue la contre-prestation ; aucune ligne de TVA.',
	);
	await page.screenshot({ path: capturePath(testInfo, '04-solde-tdfn'), fullPage: true });
});

test('(b) ligne sans code possible : validation refusée, la ligne nommée', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let m: Montage;
	const article = `Service libre ${k}`;
	try {
		m = await monter(ctx, k);
		const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
		reglagesAvant = reglages;
		const r = await ctx.put('/api/v1/company/invoice-settings', {
			data: { ...reglages, defaultRevenueAccountId: m.sansCode.id },
		});
		expect(r.ok(), `compte de produit désigné : ${r.status()} ${await r.text()}`).toBeTruthy();
		await poster(
			ctx,
			'/api/v1/products',
			{ name: article, unitPrice: '50.00', vatRate: '8.10', defaultRevenueAccountId: m.sansCode.id, vatCodeId: null, priceType: 'net' },
			'article sans code',
		);
	} finally {
		await disposeContextSafe(ctx);
	}
	await nouvelleFacture(page, m.nomClient);
	await depuisCatalogue(page, article);
	await page.getByTestId('invoice-line-remove-0').click();
	await expect(champCode(page, 0)).toHaveValue('Aucune');
	await enregistrer(page);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	const ligne = page.getByTestId('invoice-validate-missing-code-1');
	await expect(ligne).toContainText('Ligne 1');
	await expect(ligne).toContainText(article);
	await page.screenshot({ path: capturePath(testInfo, '05-refus-code-requis-tdfn'), fullPage: true });
});

test('(e) sondes négatives : effective, TDFN reçue, non assujettie → aucun avis', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const lireStatut = async () => {
		const attendu = page.waitForResponse((r) => r.url().includes('/api/v1/vat-settings/status') && r.ok());
		await page.goto('/invoices/new');
		await attendu;
		await expect(page.getByTestId('invoice-fields')).toBeVisible();
	};
	const reglages: { nom: string; r: Reglage | null }[] = [
		{ nom: 'tdfn-convenue', r: { method: 'net_tax_rate', consideration: 'agreed' } },
		{ nom: 'effective', r: { method: 'effective', consideration: 'agreed' } },
		{ nom: 'tdfn-recue', r: { method: 'net_tax_rate', consideration: 'received' } },
		{ nom: 'non-assujettie', r: null },
	];
	for (const { nom, r } of reglages) {
		const ctx = await authedApiContext(page);
		try {
			if (r) await inscrire(ctx, r);
			else await retirerInscriptions(ctx);
		} finally {
			await disposeContextSafe(ctx);
		}
		await lireStatut();
		if (nom === 'tdfn-convenue') {
			// Sonde positive : le même formulaire, l'avis lu au DOM.
			await expect(page.getByTestId('vat-method-notice-sale')).toBeVisible();
		} else {
			await expect(page.getByTestId('vat-method-notice-sale')).toHaveCount(0);
			if (nom === 'tdfn-recue') {
				await page.screenshot({ path: capturePath(testInfo, '06-facture-recue-sans-avis'), fullPage: true });
			}
			if (nom === 'effective') {
				await page.screenshot({ path: capturePath(testInfo, '07-facture-effective-sans-avis'), fullPage: true });
			}
		}
	}
});

/** Le refus `activity_missing` de 86-4c, substitué à la réponse de la validation. */
function refusActivite(code: string) {
	return {
		status: 400,
		contentType: 'application/json',
		body: JSON.stringify({
			error: {
				code: 'VAT_CODE_NOT_VALID_FOR_METHOD',
				message: `Ligne 1 : le code TVA « ${code} » est une vente imposable sans activité.`,
				details: { line: 1, vatCodeId: 1, vatCode: code, reason: 'activity_missing' },
			},
		}),
	};
}

test('(f) refus « code sans activité » : Administrateur avec les liens, Comptable sans lien', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const comptable = `comptable-tdfn-${Date.now().toString(36)}`;
	const ctx = await authedApiContext(page);
	let id: number;
	try {
		const m = await monter(ctx, k);
		id = await factureParApi(ctx, m, m.codeActivite.id, false);
		await poster(ctx, '/api/v1/users', { username: comptable, password: 'MotDePasse12345', role: 'Comptable' }, 'comptable');
	} finally {
		await disposeContextSafe(ctx);
	}
	const code = `TVA${k}`;
	await page.route(`**/api/v1/invoices/${id}/validate`, (route) => route.fulfill(refusActivite(code)));

	// Administrateur : la phrase, le code nommé, deux liens ; *Codes TVA* mène à l'écran des codes.
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	const erreur = page.getByTestId('invoice-validate-error');
	await expect(erreur).toContainText(`« ${code} »`);
	const liens = erreur.getByTestId('invoice-validate-refusal-link');
	await expect(liens).toHaveCount(2);
	await expect(liens.nth(0)).toHaveAttribute('href', '/settings');
	await expect(liens.nth(1)).toHaveAttribute('href', '/settings/vat-codes');
	await page.getByTestId('invoice-validate-dialog').screenshot({ path: capturePath(testInfo, '08-refus-activite-admin') });
	await liens.nth(1).click();
	await expect(page).toHaveURL(/\/settings\/vat-codes$/);

	// Comptable : choisir un autre code, ou le demander à l'administrateur ; aucun lien dans le dialogue.
	await clearAuthStorage(page);
	await login(page, comptable, 'MotDePasse12345');
	await page.route(`**/api/v1/invoices/${id}/validate`, (route) => route.fulfill(refusActivite(code)));
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	const erreurC = page.getByTestId('invoice-validate-error');
	await expect(erreurC).toHaveText(
		`Le code TVA « ${code} » n’a pas d’activité. Choisissez sur la ligne un code d’activité ; s’il manque, demandez à l’administrateur de le créer.`,
	);
	await expect(page.getByTestId('invoice-validate-dialog').locator('a')).toHaveCount(0);
	await page.getByTestId('invoice-validate-dialog').screenshot({ path: capturePath(testInfo, '09-refus-activite-comptable') });
});

test('(g) refus de l’option : la phrase de l’AC-9, aucun lien, la facture reste en brouillon', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let id: number;
	const codeOption = `O${k}`;
	try {
		const m = await monter(ctx, k);
		const option = await poster<{ id: number }>(
			ctx,
			'/api/v1/vat-codes',
			{
				code: codeOption,
				label: 'Prestations imposées par option',
				kind: 'sale',
				formBox: 205,
				rateCategory: 'normal',
				methods: ['effective', 'net_tax_rate'],
				deductiblePct: '100.00',
				active: true,
				equivalences: [],
			},
			'code à option valide en TDFN',
		);
		id = await factureParApi(ctx, m, option.id, false);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/invoices/${id}`);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	const erreur = page.getByTestId('invoice-validate-error');
	await expect(erreur).toHaveText(
		`Le code TVA « ${codeOption} » est une vente imposée par option, que Kesh n’admet pas sous la méthode de l’année ; choisissez un code sans option.`,
	);
	await expect(page.getByTestId('invoice-validate-dialog').locator('a')).toHaveCount(0);
	await page.getByTestId('invoice-validate-dialog').screenshot({ path: capturePath(testInfo, '10-refus-option') });
	const ctx2 = await authedApiContext(page);
	try {
		const f = (await (await ctx2.get(`/api/v1/invoices/${id}`)).json()) as { status: string };
		expect(f.status).toBe('draft');
	} finally {
		await disposeContextSafe(ctx2);
	}
});
