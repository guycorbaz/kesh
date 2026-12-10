import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 81-5a (AC-13) — la ligne d'écriture codée TVA, côté saisie.
 *
 * Montage par l'API (préréglage `with-company`, qui n'a ni rôle de TVA ni code) : jeu suisse
 * installé (`POST /vat-codes/swiss-set`), comptes de rôle `VatPayable` et `VatRecoverable`
 * créés, compte de produit dont le défaut est `TVA` (81-4a), compte de charge sans défaut,
 * code d'achat de fixture déductible à 50 % (le jeu est entièrement à 100 %).
 *
 * 1. Société **non inscrite**, jeu installé : le formulaire n'a ni colonne ni avis.
 * 2. Inscription et année réglée en méthode effective (81-3), puis : vente au compte de
 *    produit → « Selon compte : Ventes au taux normal, 8.1 % (TVA · 303) », clic sur
 *    « Ajouter la ligne de TVA » → 8.10 au crédit de la TVA due, enregistrée ; fiche : `TVA` ;
 *    modification du seul libellé → codes gardés, aucune ligne ajoutée.
 * 3. Charge : code choisi dans le sélecteur par la recherche « 405 » → `IPI`.
 * 4. Achat au code à 50 % : clic → scission.
 * 5. TVA retouchée d'un franc : écart à l'écran, puis avertissement après l'enregistrement.
 * 6. Refus sous une ligne, TDFN, Assistant TVA aux lignes codées (82-1b) (captures).
 *
 * Captures (thème clair) : dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le
 * dossier de sortie du test. Les trois `figure-tva-saisie-*` (champs du formulaire seuls,
 * données synthétiques sans « E2E ») sont celles du manuel utilisateur.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Compte {
	id: number;
	number: string;
}

/**
 * Figure du manuel : les seuls champs du formulaire (ni menu ni en-tête de la société),
 * à côté de la capture pleine page (revue de code P1, L-6).
 */
async function figure(page: Page, testInfo: TestInfo, name: string) {
	await page.getByTestId('journal-entry-fields').screenshot({ path: capturePath(testInfo, `figure-${name}`) });
}

/** Choisit le journal des ventes (nom de l'option en regex : garde KF-043). */
async function journalDesVentes(page: Page) {
	await page.locator('#entry-journal').click();
	await page.getByRole('option', { name: /^Ventes$/ }).click();
}

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

/** Le compte de ce rôle, créé s'il manque (rôles singletons). */
async function compteDeRole(ctx: APIRequestContext, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { role: string | null })[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

/** Ouvre le formulaire de nouvelle écriture. */
async function nouvelleEcriture(page: Page) {
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
}

/**
 * Les champs de compte des lignes : les champs à liste du tableau qui ne sont pas le sélecteur
 * de code TVA (combobox) — sans libellé traduit (garde KF-043).
 */
const champsCompte = (page: Page) =>
	page.getByTestId('journal-entry-fields').locator('table input[aria-autocomplete="list"]:not([role="combobox"])');

/** Choisit le compte `number` à la ligne `i`. */
async function compte(page: Page, i: number, number: string) {
	const champ = champsCompte(page).nth(i);
	await champ.fill(number);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${number}`) }).first().click();
}

const montant = (page: Page, sens: 'debit' | 'credit', i: number) => page.getByTestId(`journal-entry-line-${sens}-${i}`);
const champCode = (page: Page, i: number) => page.getByTestId(`journal-entry-line-${i}-vat-code`);

/** Valide, et rend l'identifiant de l'écriture créée. */
async function enregistrer(page: Page): Promise<{ id: number; warnings?: unknown[] }> {
	const reponse = page.waitForResponse(
		(r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries'),
	);
	await page.getByTestId('journal-entry-submit').click();
	const r = await reponse;
	expect(r.status(), await r.text()).toBe(201);
	return (await r.json()) as { id: number; warnings?: unknown[] };
}

/**
 * Story 82-1b, revue de code P1 (L-10) : le compte d'impôt préalable désigné d'avant le passage
 * de l'Assistant TVA (`undefined` tant que le cas ne l'a pas changé), restauré ici, que le cas
 * réussisse ou échoue.
 */
let compteImpotAvant: unknown = undefined;

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		if (compteImpotAvant !== undefined) {
			const actuels = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
			const put = await ctx.put('/api/v1/company/invoice-settings', {
				data: { ...actuels, defaultVatRecoverableAccountId: compteImpotAvant ?? null },
			});
			expect(put.ok(), `restauration du compte d'impôt préalable désigné : ${put.status()}`).toBeTruthy();
			compteImpotAvant = undefined;
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

test('ligne codée TVA : proposition, bouton, scission, écart, fiche, modification', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const annee = Number(todayInZurich().slice(0, 4));
	const ctx = await authedApiContext(page);
	let produit: Compte;
	let charge: Compte;
	let tvaDue: Compte;
	let impotPrealable: Compte;
	let demi: { id: number; code: string };
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as { id: number; code: string }[];
		const tva = codes.find((c) => c.code === 'TVA')!;
		tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		impotPrealable = await compteDeRole(ctx, 'VatRecoverable', {
			number: '1170',
			name: 'Impôt préalable',
			accountType: 'Asset',
		});
		produit = await creerCompte(ctx, {
			number: `38${k}`,
			name: 'Ventes de marchandises',
			accountType: 'Revenue',
			defaultVatCodeId: tva.id,
		});
		charge = await creerCompte(ctx, { number: `48${k}`, name: 'Achats de fournitures', accountType: 'Expense' });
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
		demi = (await r.json()) as { id: number; code: string };
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. Société non inscrite, jeu installé : ni colonne, ni avis (preuve positive : l'en-tête
	//    montant de la même ligne).
	await nouvelleEcriture(page);
	await compte(page, 0, produit.number);
	await expect(montant(page, 'debit', 0)).toBeVisible();
	await expect(champCode(page, 0)).toHaveCount(0);
	await expect(page.getByTestId('journal-entries-vat-notices')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '01-sans-colonne-societe-non-inscrite'), fullPage: true });

	// 2. Inscription et année réglée en méthode effective.
	const api = await authedApiContext(page);
	try {
		const r = await api.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		const y = await api.put(`/api/v1/vat-settings/years/${annee}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
		});
		expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(api);
	}

	// Vente : code proposé, bouton, ligne de TVA, enregistrée.
	await nouvelleEcriture(page);
	await page.fill('#entry-description', 'Vente de marchandises');
	await journalDesVentes(page);
	await compte(page, 0, produit.number);
	await expect(champCode(page, 0)).toHaveValue(/^Selon compte : Ventes au taux normal, 8\.1\s%\s\(TVA · 303\)$/);
	await montant(page, 'credit', 0).fill('100.00');
	await compte(page, 1, '1100');
	await montant(page, 'debit', 1).fill('108.10');
	await page.screenshot({ path: capturePath(testInfo, '02-code-propose'), fullPage: true });
	// Aucune ligne sans clic.
	await expect(champsCompte(page)).toHaveCount(2);
	await expect(page.getByTestId('journal-entries-vat-missing-0')).toContainText('TVA attendue 8.10');
	await page.getByTestId('journal-entries-vat-add-tax-line-0').click();
	await expect(champsCompte(page)).toHaveCount(3);
	await expect(montant(page, 'credit', 1)).toHaveValue('8.10');
	await expect(champsCompte(page).nth(1)).toHaveValue(new RegExp(`^${tvaDue.number}`));
	await page.screenshot({ path: capturePath(testInfo, '03-ligne-de-tva-ajoutee'), fullPage: true });
	await figure(page, testInfo, 'tva-saisie-colonne');
	const vente = await enregistrer(page);

	// Fiche : le code affiché.
	await page.goto(`/journal-entries/${vente.id}`);
	await expect(page.locator('[data-testid^="entry-line-vat-"]').filter({ hasText: 'TVA' }).first()).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '04-fiche-de-l-ecriture'), fullPage: true });

	// Modification du seul libellé : codes gardés, aucune ligne ajoutée.
	await page.getByTestId('edit-entry').click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
	await page.fill('#entry-description', 'Vente de marchandises, corrigée');
	const put = page.waitForResponse((r) => r.request().method() === 'PUT' && r.url().endsWith(`/journal-entries/${vente.id}`));
	await page.getByTestId('journal-entry-submit').click();
	expect((await put).status()).toBe(200);
	const relu = await authedApiContext(page);
	try {
		const e = (await (await relu.get(`/api/v1/journal-entries/${vente.id}`)).json()) as {
			lines: { accountId: number; vat?: { codeId: number; role: string; group: number } }[];
		};
		expect(e.lines).toHaveLength(3);
		expect(e.lines.filter((l) => l.vat).map((l) => l.vat!.role).sort()).toEqual(['base', 'tax']);
	} finally {
		await disposeContextSafe(relu);
	}

	// 3. Charge : code choisi par la recherche « 405 » → IPI, sous les principales.
	await nouvelleEcriture(page);
	await page.fill('#entry-description', `Achat IPI E2E ${k}`);
	await compte(page, 0, charge.number);
	await expect(champCode(page, 0)).toHaveValue('Aucune');
	await champCode(page, 0).click();
	await page.screenshot({ path: capturePath(testInfo, '05-selecteur-ouvert'), fullPage: true });
	await champCode(page, 0).fill('405');
	await page.getByTestId('journal-entry-line-0-vat-code-option-IPI').click();
	await expect(champCode(page, 0)).toHaveValue(/\(IPI · 405\)$/);
	await montant(page, 'debit', 0).fill('100.00');
	await compte(page, 1, '1100');
	await montant(page, 'credit', 1).fill('108.10');
	await page.getByTestId('journal-entries-vat-add-tax-line-0').click();
	await expect(montant(page, 'debit', 1)).toHaveValue('8.10');
	await expect(champsCompte(page).nth(1)).toHaveValue(new RegExp(`^${impotPrealable.number}`));
	await enregistrer(page);

	// 3 bis. Story 83-4a (AC-15, revue de code P1, M2) : un compte de charge au défaut `IPM`
	//    (déduction au 400) : la famille `APSETRM` se met en tête du groupe des acquisitions
	//    (l'ordre reçu s'ouvre sur `APSETRI`), sans que rien soit choisi.
	const ctxFamille = await authedApiContext(page);
	let chargeIpm: Compte;
	try {
		const codes = (await (await ctxFamille.get('/api/v1/vat-codes')).json()) as { id: number; code: string }[];
		chargeIpm = await creerCompte(ctxFamille, {
			number: `49${k}`,
			name: 'Charges au défaut IPM',
			accountType: 'Expense',
			defaultVatCodeId: codes.find((c) => c.code === 'IPM')!.id,
		});
	} finally {
		await disposeContextSafe(ctxFamille);
	}
	await nouvelleEcriture(page);
	await compte(page, 0, chargeIpm.number);
	await expect(champCode(page, 0)).toHaveValue(/^Selon compte : /);
	await champCode(page, 0).click();
	const acquisitions = page.locator('[data-testid^="journal-entry-line-0-vat-code-option-APSET"]');
	await expect(acquisitions.first()).toHaveAttribute('data-testid', 'journal-entry-line-0-vat-code-option-APSETRM');
	// La capture montre le groupe des acquisitions, plus bas dans la liste.
	await acquisitions.first().scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '05b-famille-d-acquisition-en-tete'), fullPage: true });
	await page.keyboard.press('Escape');

	// 4. Achat au code à 50 % : clic → scission.
	await nouvelleEcriture(page);
	await page.fill('#entry-description', 'Achat de fournitures');
	await compte(page, 0, charge.number);
	await champCode(page, 0).fill(demi.code);
	await page.getByTestId(`journal-entry-line-0-vat-code-option-${demi.code}`).click();
	await montant(page, 'debit', 0).fill('1000.00');
	await page.getByTestId('journal-entries-vat-add-tax-line-0').click();
	await expect(montant(page, 'debit', 1)).toHaveValue('40.50');
	await expect(montant(page, 'debit', 2)).toHaveValue('40.50');
	await compte(page, 3, '1100');
	await montant(page, 'credit', 3).fill('1081.00');
	await page.screenshot({ path: capturePath(testInfo, '06-achat-scinde'), fullPage: true });
	await figure(page, testInfo, 'tva-saisie-scission');
	await enregistrer(page);

	// 5. TVA retouchée d'un franc : écart à l'écran, puis avertissement après l'enregistrement.
	await nouvelleEcriture(page);
	await page.fill('#entry-description', 'Vente de marchandises');
	await journalDesVentes(page);
	await compte(page, 0, produit.number);
	await montant(page, 'credit', 0).fill('100.00');
	await compte(page, 1, '1100');
	await montant(page, 'debit', 1).fill('109.10');
	await page.getByTestId('journal-entries-vat-add-tax-line-0').click();
	await montant(page, 'credit', 1).fill('9.10');
	await expect(page.getByTestId('journal-entries-vat-deviation-1')).toContainText('TVA attendue 8.10, saisie 9.10');
	await page.screenshot({ path: capturePath(testInfo, '07-ecart-sous-la-ligne'), fullPage: true });
	await figure(page, testInfo, 'tva-saisie-ecart');
	const ecart = await enregistrer(page);
	expect(ecart.warnings?.length).toBe(1);
	await expect(page.locator('[data-sonner-toast][data-type="warning"]').first()).toContainText(
		'Ligne 2 : TVA attendue 8.10, saisie 9.10',
	);
	await page.screenshot({ path: capturePath(testInfo, '08-avertissement-apres-enregistrement'), fullPage: true });

	// 6. Refus sous une ligne : code de vente au débit d'une charge.
	await nouvelleEcriture(page);
	await page.fill('#entry-description', `Refus E2E ${k}`);
	await compte(page, 0, charge.number);
	await champCode(page, 0).fill('Ventes au taux normal');
	await page.getByTestId('journal-entry-line-0-vat-code-option-TVA').click();
	await montant(page, 'debit', 0).fill('100.00');
	await compte(page, 1, '1100');
	await montant(page, 'credit', 1).fill('100.00');
	const refus = page.waitForResponse((r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries'));
	await page.getByTestId('journal-entry-submit').click();
	expect((await refus).status()).toBe(400);
	await expect(page.getByTestId('journal-entry-line-refusal-0')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '09-refus-sous-la-ligne'), fullPage: true });

	// Story 82-1b (remplace l'AC-9 de 81-5a) : l'Assistant TVA insère des lignes **codées** par
	// la route de 82-1a — compte d'impôt préalable désigné portant son rôle ; code choisi par la
	// recherche du chiffre « 400 » (aucun nom de code en dur) ; ni bouton ni avis ensuite.
	const api2b = await authedApiContext(page);
	try {
		const reglages = (await (await api2b.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
		compteImpotAvant = reglages.defaultVatRecoverableAccountId ?? null;
		const put = await api2b.put('/api/v1/company/invoice-settings', {
			data: { ...reglages, defaultVatRecoverableAccountId: impotPrealable.id },
		});
		expect(put.ok(), `compte d'impôt préalable désigné : ${put.status()} ${await put.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(api2b);
	}
	await nouvelleEcriture(page);
	const panel = page.getByTestId('vat-assistant');
	await panel.getByRole('button', { name: /Assistant TVA/ }).click();
	const champsAssistant = panel.locator('input[aria-autocomplete="list"]:not([role="combobox"])');
	await champsAssistant.nth(0).fill(charge.number);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${charge.number}`) }).first().click();
	await panel.getByTestId('vat-assistant-vat-code').fill('400');
	await panel.locator('[data-testid^="vat-assistant-vat-code-option-"]').first().click();
	await panel.getByTestId('vat-assistant-amount').fill('1000');
	await champsAssistant.nth(1).fill('1100');
	await page.getByRole('listbox').getByRole('option', { name: /^1100/ }).first().click();
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(champCode(page, 0)).not.toHaveValue('Aucune');
	await expect(champCode(page, 1)).not.toHaveValue('Aucune');
	await expect(page.getByTestId('journal-entries-vat-add-tax-line-0')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '10-assistant-lignes-codees'), fullPage: true });

	// TDFN : l'année suivante réglée en TDFN, date de l'écriture dans cette année → phrase
	// « TVA comprise », pas de bouton.
	const api3 = await authedApiContext(page);
	try {
		const y = await api3.put(`/api/v1/vat-settings/years/${annee + 1}`, {
			data: { method: 'net_tax_rate', periodicity: 'half_yearly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(y.ok(), `année TDFN : ${y.status()} ${await y.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(api3);
	}
	await nouvelleEcriture(page);
	await page.fill('#entry-date', `${annee + 1}-02-15`);
	await compte(page, 0, produit.number);
	await montant(page, 'credit', 0).fill('108.10');
	await expect(page.getByTestId('journal-entries-vat-notice-net-tax-rate')).toBeVisible();
	await expect(page.getByTestId('journal-entries-vat-add-tax-line-0')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '11-tdfn-tva-comprise'), fullPage: true });

	// 12. Largeur à 1280 px, sans puis avec la colonne du compte analytique : le compte reste
	//     lisible, et son libellé complet se lit au survol (revue de code P2, M-2).
	await page.setViewportSize({ width: 1280, height: 800 });
	await nouvelleEcriture(page);
	await page.fill('#entry-date', `${annee}-06-15`);
	await compte(page, 0, produit.number);
	await expect(champCode(page, 0)).toHaveValue(/^Selon compte/);
	await expect(champsCompte(page).nth(0)).toHaveAttribute('title', new RegExp(`^${produit.number} — Ventes`));
	// Revue de code P3, L-1 : chaque capture prouve sa colonne (code de la ligne présent, compte
	// analytique absent ici, présent en 12b).
	await expect(champCode(page, 0)).toBeVisible();
	await expect(page.getByTestId('journal-entry-line-project-0')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '12a-1280-sans-projet'), fullPage: true });
	const apiP = await authedApiContext(page);
	try {
		const p = await apiP.post('/api/v1/projects', {
			data: { parentId: null, code: `P${k}`, name: 'Projet de recette', description: null, startDate: null, endDate: null },
		});
		expect(p.ok(), `projet : ${p.status()} ${await p.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(apiP);
	}
	await nouvelleEcriture(page);
	await page.fill('#entry-date', `${annee}-06-15`);
	await compte(page, 0, produit.number);
	await expect(champCode(page, 0)).toHaveValue(/^Selon compte/);
	await expect(page.getByTestId('journal-entry-line-project-0')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '12b-1280-avec-projet'), fullPage: true });
});
