/**
 * Story 85-7b (AC-19) — la facture fournisseur codée, par l'écran, de bout en bout.
 *
 * Montage par l'API, sur celui de `journal-entry-vat-codes.spec.ts` : préréglage `with-company`,
 * jeu suisse (`POST /vat-codes/swiss-set`), comptes de rôle de TVA (`VatPayable`,
 * `VatRecoverable`) désignés aux réglages de facturation, inscription et année réglée par l'API ;
 * les codes se **trouvent par genre, chiffre et catégorie**, jamais par leur nom (helper
 * `codesDeRecette`, puis filtre sur les mêmes attributs) ; un code d'achat à 50 % créé par l'API.
 *
 * 1. Année en TTC : deux lignes, l'une au code **choisi** différent de la proposition du compte,
 *    TVA facturée saisie ; l'autre au code à 50 % avec un « 0 » saisi (aucune déduction) →
 *    enregistrement → fiche → validation → écriture codée au journal (deux groupes).
 * 2. Ligne d'acquisition → validation → trois lignes de groupe, créancier = montant facturé.
 * 3. Ligne de TVA d'importation sans valeur déclarée → envoi bloqué, message ; avec → ligne `tax` à
 *    base déclarée au journal.
 * 4. Taux sans code hors de la liste de la date → refus, ligne marquée.
 * 5. Ligne sans code ni proposition en année effective → validation refusée, dialogue, *Modifier
 *    la facture*.
 *
 * Captures (thème clair) : dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de
 * sortie du test. Données synthétiques.
 */
import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type CodeTva, type Compte } from './helpers/vat-form-fixtures';
import { deposit, importViaApi, readFixture, token, uniqueCopy } from './helpers/inbox';

/** Attend la disparition des notifications : une capture n'en porte aucune (revue P1 M4). */
async function sansToast(page: Page) {
	await expect(page.locator('[data-sonner-toast]')).toHaveCount(0, { timeout: 15_000 });
}

const ANNEE = 2026;
const DATE = '2026-07-10';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

/**
 * Capture, thème clair. Revue P2 L4 : l'en-tête et le menu collants (`sticky`) se figent le temps de
 * la capture — sinon ils coupent le contenu d'une capture défilée ; sur une page de saisie, le
 * formulaire seul ; ailleurs, la page entière.
 */
const SANS_COLLANT = '.sticky { position: static !important; }';
async function capture(page: Page, testInfo: TestInfo, name: string) {
	const path = capturePath(testInfo, `85-7b-${name}`);
	if (/\/supplier-invoices\/(new|\d+\/edit)/.test(new URL(page.url()).pathname)) {
		await page.getByTestId('supplier-invoice-form').screenshot({ path, style: SANS_COLLANT });
	} else {
		await page.screenshot({ path, fullPage: true, style: SANS_COLLANT });
	}
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Decor {
	fournisseur: number;
	charge: Compte;
	chargeSansDefaut: Compte;
	ipm: CodeTva & { code: string };
	ipi: CodeTva & { code: string };
	demi: CodeTva & { code: string };
	acquisition: CodeTva & { code: string };
}

/** Le décor de la recette ; `inscrite` : inscription et année réglée (méthode effective). */
async function decor(ctx: APIRequestContext, k: string, opts: { inscrite: boolean; ttc: boolean }): Promise<Decor> {
	await retirerInscriptions(ctx);
	await codesDeRecette(ctx);
	const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as (CodeTva & { code: string })[];
	const ch = (c: CodeTva) => c.active && (c.jurisdiction ?? 'CH') === 'CH';
	const achat = (box: number) =>
		codes.find((c) => ch(c) && c.kind === 'purchase' && c.formBox === box && c.rateCategory === 'normal' && Number(c.deductiblePct) === 100)!;
	const ipm = achat(400);
	const ipi = achat(405);
	const acquisition = codes.find((c) => ch(c) && c.kind === 'acquisition' && c.formBox === 400 && c.rateCategory === 'normal')!;
	expect(ipm && ipi && acquisition, 'codes retrouvés par genre, chiffre et catégorie').toBeTruthy();
	let demi = codes.find((c) => ch(c) && c.kind === 'purchase' && c.formBox === 400 && Number(c.deductiblePct) === 50);
	if (!demi) {
		const r = await ctx.post('/api/v1/vat-codes', {
			data: {
				code: `D${k}`,
				label: 'Achat à moitié déductible',
				kind: 'purchase',
				formBox: 400,
				rateCategory: 'normal',
				methods: ['effective'],
				deductiblePct: '50.00',
				active: true,
				equivalences: [],
			},
		});
		expect(r.ok(), `code à 50 % : ${r.status()} ${await r.text()}`).toBeTruthy();
		demi = (await r.json()) as CodeTva & { code: string };
	}
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { role: string | null })[];
	const settings = await (await ctx.get('/api/v1/company/invoice-settings')).json();
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: {
			...settings,
			defaultPayableAccountId: settings.defaultPayableAccountId ?? plan.find((a) => a.number === '2000')!.id,
			defaultVatRecoverableAccountId: prealable.id,
			defaultVatPayableAccountId: tvaDue.id,
		},
	});
	expect(put.ok(), `réglages de facturation : ${put.status()} ${await put.text()}`).toBeTruthy();
	const charge = await creerCompte(ctx, { number: `47${k}`, name: 'Achats de matériel', accountType: 'Expense', defaultVatCodeId: ipm.id });
	const chargeSansDefaut = await creerCompte(ctx, { number: `46${k}`, name: 'Frais divers', accountType: 'Expense' });
	const f = await ctx.post('/api/v1/contacts', {
		data: { contactType: 'Entreprise', name: `Fournisseur TVA ${k}`, isClient: false, isSupplier: true },
	});
	expect(f.ok(), `fournisseur : ${f.status()}`).toBeTruthy();
	if (opts.inscrite) {
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${ANNEE - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		const y = await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', pricesIncludeVat: opts.ttc },
		});
		expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
	}
	return { fournisseur: ((await f.json()) as { id: number }).id, charge, chargeSansDefaut, ipm, ipi, demi, acquisition };
}

const ligne = (page: Page, i: number) => page.getByTestId('supplier-invoice-line').nth(i);

/** Choisit le code `code` (son identifiant de code, lu de l'API) dans le sélecteur de la ligne. */
async function choisirCode(page: Page, i: number, code: string) {
	const champ = page.getByTestId(`supplier-invoice-line-${i}-vat-code`);
	await champ.click();
	await champ.fill(code);
	await page.getByTestId(`supplier-invoice-line-${i}-vat-code-option-${code}`).click();
}

async function entete(page: Page, d: Decor) {
	await page.goto('/supplier-invoices/new');
	await page.getByTestId('supplier-invoice-supplier').selectOption(String(d.fournisseur));
	await page.getByTestId('supplier-invoice-date').fill(DATE);
}

async function remplir(page: Page, i: number, description: string, prix: string, compte: Compte) {
	const l = ligne(page, i);
	await l.getByTestId('supplier-invoice-line-desc').fill(description);
	await l.getByTestId('supplier-invoice-line-unit-price').fill(prix);
	await l.getByTestId('supplier-invoice-line-account').selectOption(String(compte.id));
}

async function enregistrer(page: Page): Promise<number> {
	await page.getByTestId('supplier-invoice-submit').click();
	await expect(page).toHaveURL(/\/supplier-invoices\/\d+$/);
	return Number(new URL(page.url()).pathname.split('/').pop());
}

async function valider(page: Page) {
	await page.getByTestId('supplier-invoice-validate').click();
	await page.getByTestId('supplier-invoice-validate-confirm').click();
}

type LigneEcriture = { accountId: number; debit: string; credit: string; vat?: { codeId: number; role: string; group: number; baseAmount?: string } };

async function ecriture(ctx: APIRequestContext, factureId: number): Promise<LigneEcriture[]> {
	const f = (await (await ctx.get(`/api/v1/supplier-invoices/${factureId}`)).json()) as { purchaseJournalEntryId: number | null };
	expect(f.purchaseJournalEntryId, 'écriture d’achat').not.toBeNull();
	const e = (await (await ctx.get(`/api/v1/journal-entries/${f.purchaseJournalEntryId}`)).json()) as { lines: LigneEcriture[] };
	return e.lines;
}

test.afterEach(async ({ page }) => {
	// Quitter l'application d'abord : une page encore en chargement (l'édition ouverte par le test 5)
	// reçoit sinon un 401 dès les cookies effacés, et sa redirection interrompt le `goto('/login')`.
	await page.goto('about:blank');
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

test('(1) année en TTC : code choisi, TVA facturée, « 0 » saisi, écriture codée à deux groupes', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: true, ttc: true });
		await entete(page, d);
		await expect(page.getByTestId('supplier-invoice-prices-gross')).toBeChecked();
		await remplir(page, 0, 'Matériel informatique', '108.10', d.charge);
		// La proposition du compte (impôt préalable sur le matériel) se place sur la ligne neuve, au
		// taux de son code (revue P1 M3) ; l'utilisateur choisit un autre code.
		await expect(page.getByTestId('supplier-invoice-line-0-vat-code')).toHaveValue(/^Selon compte : /);
		await choisirCode(page, 0, d.ipi.code);
		await ligne(page, 0).getByTestId('supplier-invoice-line-vat-amount').fill('8.10');
		await page.getByTestId('supplier-invoice-add-line').click();
		await remplir(page, 1, 'Repas d’affaires', '50.00', d.chargeSansDefaut);
		await choisirCode(page, 1, d.demi.code);
		// Code à 50 % : la part déductible et la part portée à la charge, sur l'attendue.
		await expect(ligne(page, 1).getByTestId('supplier-line-non-deductible')).toContainText('1.87');
		await capture(page, testInfo, 'part-non-deductible');
		await ligne(page, 1).getByTestId('supplier-invoice-line-vat-amount').fill('0');
		await expect(ligne(page, 1).getByTestId('supplier-invoice-line-vat-amount-note')).toContainText('attendue 3.75');
		await capture(page, testInfo, 'piece-ttc-tva-facturee-ecart');
		const id = await enregistrer(page);
		await expect(page.getByTestId('supplier-invoice-detail-prices')).toContainText('TTC');
		await valider(page);
		await expect(page.getByTestId('supplier-invoice-status')).toHaveText('Validée');
		await sansToast(page);
		await capture(page, testInfo, 'fiche-validee');
		const lignes = await ecriture(ctx, id);
		const bases = lignes.filter((l) => l.vat?.role === 'base');
		expect(new Set(bases.map((l) => l.vat!.group)).size, 'deux groupes').toBe(2);
		expect(bases.find((l) => l.vat!.codeId === d.ipi.id)?.debit).toMatch(/^100\.00/);
		// Le « 0 » saisi : aucune ligne de TVA pour le code à 50 %, la charge au brut.
		expect(lignes.filter((l) => l.vat?.role === 'tax' && l.vat.codeId === d.demi.id)).toHaveLength(0);
		expect(bases.find((l) => l.vat!.codeId === d.demi.id)?.debit).toMatch(/^50\.00/);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('(2) acquisition : trois lignes de groupe, créancier au montant facturé', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: true, ttc: false });
		await entete(page, d);
		await remplir(page, 0, 'Prestation de l’étranger', '1000.00', d.chargeSansDefaut);
		await choisirCode(page, 0, d.acquisition.code);
		await expect(ligne(page, 0).getByTestId('supplier-invoice-line-vat-amount')).toHaveCount(0);
		await expect(ligne(page, 0).getByTestId('supplier-line-acquisition-tax')).toContainText('81.00');
		await capture(page, testInfo, 'acquisition');
		const id = await enregistrer(page);
		await valider(page);
		await expect(page.getByTestId('supplier-invoice-status')).toHaveText('Validée');
		const lignes = await ecriture(ctx, id);
		expect(lignes.filter((l) => l.vat !== undefined && l.vat.codeId === d.acquisition.id)).toHaveLength(3);
		const credits = lignes.filter((l) => l.vat === undefined && Number(l.credit) > 0);
		expect(credits[0].credit).toMatch(/^1000\.00/);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('(3) TVA d’importation : garde de la valeur déclarée, puis ligne `tax` à base déclarée', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: true, ttc: false });
		await entete(page, d);
		await remplir(page, 0, 'Marchandise', '1000.00', d.chargeSansDefaut);
		await choisirCode(page, 0, d.ipm.code);
		await page.getByTestId('supplier-invoice-add-vat-only-line').click();
		await remplir(page, 1, 'Décision de taxation 2026-123', '81.00', d.chargeSansDefaut);
		await choisirCode(page, 1, d.ipm.code);
		await page.getByTestId('supplier-invoice-submit').click();
		await expect(ligne(page, 1).getByTestId('supplier-invoice-line-declared-base-error')).toBeVisible();
		await expect(page).toHaveURL(/\/supplier-invoices\/new/);
		await capture(page, testInfo, 'tva-importation-garde');
		await ligne(page, 1).getByTestId('supplier-invoice-line-declared-base').fill('1000.00');
		const id = await enregistrer(page);
		await valider(page);
		await expect(page.getByTestId('supplier-invoice-status')).toHaveText('Validée');
		const lignes = await ecriture(ctx, id);
		const tax = lignes.filter((l) => l.vat?.role === 'tax' && l.vat.baseAmount !== undefined && Number(l.vat.baseAmount) === 1000);
		expect(tax.length, 'ligne `tax` à base déclarée').toBeGreaterThan(0);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('(4) taux sans code hors de la liste de la date : refus, ligne marquée', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: false, ttc: false });
		await page.goto('/supplier-invoices/new');
		await page.getByTestId('supplier-invoice-supplier').selectOption(String(d.fournisseur));
		// Un taux de 2023 (liste de cette date), puis la date ramenée en 2026 : la ligne le garde.
		await page.getByTestId('supplier-invoice-date').fill('2023-06-15');
		const taux = ligne(page, 0).getByTestId('supplier-invoice-line-vat');
		await expect(taux.locator('option[value="7.70"]')).toHaveCount(1);
		await taux.selectOption('7.70');
		await page.getByTestId('supplier-invoice-date').fill(DATE);
		await remplir(page, 0, 'Fourniture', '100.00', d.chargeSansDefaut);
		// Société non assujettie, avant l'envoi : ni colonne *Code* ni parts déductible / non
		// déductible au pied (revue P1 M4, M5).
		await expect(page.getByTestId('supplier-invoice-line').locator('[role="combobox"]')).toHaveCount(0);
		await expect(page.getByTestId('supplier-total-deductible')).toHaveCount(0);
		await capture(page, testInfo, 'societe-non-assujettie');
		await page.getByTestId('supplier-invoice-submit').click();
		await expect(ligne(page, 0).getByTestId('supplier-invoice-line-rate-not-valid')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-form-error')).toBeVisible();
		await capture(page, testInfo, 'refus-taux-a-la-date');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('(5) ligne sans code ni proposition : validation refusée, dialogue, « Modifier la facture »', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: true, ttc: false });
		await entete(page, d);
		await remplir(page, 0, 'Fourniture sans code', '100.00', d.chargeSansDefaut);
		await expect(page.getByTestId('supplier-invoice-line-0-vat-code')).toHaveValue('Aucune');
		const id = await enregistrer(page);
		await page.getByTestId('supplier-invoice-validate').click();
		await page.getByTestId('supplier-invoice-validate-confirm').click();
		await expect(page.getByTestId('supplier-invoice-validate-missing-codes')).toContainText('Fourniture sans code');
		await expect(page.getByTestId('supplier-invoice-validate-dialog')).toBeVisible();
		await capture(page, testInfo, 'dialogue-code-requis');
		await page.getByTestId('supplier-invoice-validate-edit').click();
		await expect(page).toHaveURL(new RegExp(`/supplier-invoices/${id}/edit$`));
		await expect(page.getByTestId('supplier-invoice-form')).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('(6) fournisseur étranger, ligne « sans impôt préalable » : avertissement, fiche au numéro TVA du fournisseur', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: true, ttc: false });
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as (CodeTva & { code: string })[];
		const sansImpot = codes.find(
			(c) => c.active && (c.jurisdiction ?? 'CH') === 'CH' && c.kind === 'purchase' && c.rateCategory === null && c.formBox === null,
		)!;
		expect(sansImpot, 'code sans impôt préalable retrouvé par ses attributs').toBeTruthy();
		const f = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name: `Fournisseur étranger ${k}`,
				isClient: false,
				isSupplier: true,
				addressStructured: { street: 'Hauptstrasse', building: '5', postalCode: '10115', city: 'Berlin', country: 'DE' },
				vatNumber: 'DE123456789',
			},
		});
		expect(f.ok(), `fournisseur étranger : ${f.status()} ${await f.text()}`).toBeTruthy();
		const etranger = ((await f.json()) as { id: number }).id;
		await page.goto('/supplier-invoices/new');
		await page.getByTestId('supplier-invoice-supplier').selectOption(String(etranger));
		await page.getByTestId('supplier-invoice-date').fill(DATE);
		await remplir(page, 0, 'Licence logicielle', '200.00', d.chargeSansDefaut);
		await choisirCode(page, 0, sansImpot.code);
		await expect(ligne(page, 0).getByTestId('supplier-invoice-line-vat-amount')).toHaveCount(0);
		await capture(page, testInfo, 'ligne-sans-impot-prealable');
		await enregistrer(page);
		await expect(page.getByTestId('invoice-warning-VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-detail-supplier-vat-number')).toContainText('DE123456789');
		await sansToast(page);
		await capture(page, testInfo, 'avertissement-fournisseur-etranger');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('(7) complétion d’une pièce importée : le même formulaire codé', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	try {
		const d = await decor(ctx, k, { inscrite: true, ttc: false });
		const name = `e2e-85-7b-${token()}.png`;
		await deposit(name, uniqueCopy(await readFixture('spc_e2e_invoice.png'), 'png'));
		const report = await importViaApi(page);
		const entry = report.accepted.find((a) => a.fileName === name);
		expect(entry, `${name} importé`).toBeTruthy();
		await page.goto(`/supplier-invoices/new?document=${entry!.importedSupplierInvoiceId}`);
		await page.getByTestId('supplier-invoice-supplier').selectOption(String(d.fournisseur));
		await page.getByTestId('supplier-invoice-date').fill(DATE);
		// Revue P2 L4 : un cas juste — 92.51 HT à 8,1 % (TVA 7.49) = 100.00, le montant du QR.
		await remplir(page, 0, 'Prestation selon pièce', '92.51', d.charge);
		await expect(page.getByTestId('supplier-invoice-line-0-vat-code')).toHaveValue(/^Selon compte : /);
		await expect(page.getByTestId('supplier-invoice-prices-net')).toBeChecked();
		await expect(page.getByTestId('supplier-total-gross')).toContainText('100.00');
		await expect(page.getByTestId('supplier-invoice-mismatch')).toHaveCount(0);
		await capture(page, testInfo, 'completion-piece-importee');
	} finally {
		await disposeContextSafe(ctx);
	}
});
