import path from 'node:path';
import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 82-1b (AC-9) — l'Assistant TVA (anciennement « assistant TVA achat », Story 18-1c) :
 * achat ou vente, code TVA (sélecteur partagé de 81-1d, proposé par le compte), montant selon la
 * convention de l'année, TVA facturée ; les lignes codées viennent de la route de 82-1a.
 *
 * Montage par l'API, **dans chaque cas** (les specs partagent une base, `workers: 1`, et cette
 * spec n'est pas `serial`) : jeu suisse installé, comptes de rôle `VatPayable` et
 * `VatRecoverable` désignés dans les paramètres de facturation (restaurés après chaque cas),
 * inscription et année de la date du jour réglées par l'API de 81-3. **Aucun nom de code écrit
 * en dur** : le code voulu se retrouve par `GET /vat-codes?date=` (genre, catégorie, chiffre).
 *
 * Captures (thème clair) : dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de
 * sortie du test.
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
	role?: string | null;
}
interface Code {
	id: number;
	code: string;
	kind: string;
	rateCategory: string | null;
	jurisdiction?: string;
	atDate?: { formBox: number | null };
}

const AUJOURDHUI = todayInZurich();
const ANNEE = Number(AUJOURDHUI.slice(0, 4));

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

async function compteDeRole(ctx: APIRequestContext, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

/** Le premier code suisse de ce genre et de cette catégorie à la date (jamais par son nom). */
async function codeDe(
	ctx: APIRequestContext,
	kind: string,
	rateCategory: string | null,
	formBox?: number
): Promise<Code> {
	const codes = (await (await ctx.get(`/api/v1/vat-codes?date=${AUJOURDHUI}`)).json()) as Code[];
	const c = codes.find(
		(x) =>
			x.kind === kind &&
			x.rateCategory === rateCategory &&
			(x.jurisdiction ?? 'CH') === 'CH' &&
			(formBox === undefined || x.atDate?.formBox === formBox)
	);
	expect(c, `code ${kind}/${rateCategory}/${formBox ?? '-'}`).toBeTruthy();
	return c!;
}

interface Montage {
	tvaDue: Compte;
	impot: Compte;
	produit: Compte;
	charge: Compte;
	achat: Code;
	vente: Code;
}

let reglagesAvant: Record<string, unknown> | null = null;

/**
 * Le montage d'un cas : jeu suisse, comptes de TVA désignés, compte de produit au code de vente
 * par défaut (proposition), compte de charge sans défaut, et le statut TVA demandé.
 */
async function monter(
	page: Page,
	statut: { subject: boolean; method?: 'effective' | 'net_tax_rate'; ttc?: boolean; designerImpot?: boolean }
): Promise<Montage> {
	await login(page);
	const ctx = await authedApiContext(page);
	const k = `${Date.now()}`.slice(-5);
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const impot = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
		const achat = await codeDe(ctx, 'purchase', 'normal', 400);
		const vente = await codeDe(ctx, 'sale', 'normal');
		const produit = await creerCompte(ctx, {
			number: `39${k}`,
			name: 'Ventes de prestations',
			accountType: 'Revenue',
			defaultVatCodeId: vente.id
		});
		const charge = await creerCompte(ctx, { number: `49${k}`, name: 'Achats de matériel', accountType: 'Expense' });
		const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
		reglagesAvant ??= reglages;
		const put = await ctx.put('/api/v1/company/invoice-settings', {
			data: {
				...reglages,
				defaultVatPayableAccountId: tvaDue.id,
				defaultVatRecoverableAccountId: statut.designerImpot === false ? null : impot.id
			}
		});
		expect(put.ok(), `comptes désignés : ${put.status()} ${await put.text()}`).toBeTruthy();
		if (statut.subject) {
			const r = await ctx.post('/api/v1/vat-settings/registrations', {
				data: { registeredFrom: `${ANNEE - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' }
			});
			expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
			const method = statut.method ?? 'effective';
			const y = await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
				data: {
					method,
					periodicity: method === 'effective' ? 'quarterly' : 'half_yearly',
					consideration: 'agreed',
					pricesIncludeVat: statut.ttc ?? false,
					reason: 'Recette E2E'
				}
			});
			expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
		}
		return { tvaDue, impot, produit, charge, achat, vente };
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		if (reglagesAvant !== null) {
			const actuels = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
			const put = await ctx.put('/api/v1/company/invoice-settings', {
				data: {
					...actuels,
					defaultVatPayableAccountId: reglagesAvant.defaultVatPayableAccountId ?? null,
					defaultVatRecoverableAccountId: reglagesAvant.defaultVatRecoverableAccountId ?? null
				}
			});
			expect(put.ok(), `restauration des comptes désignés : ${put.status()}`).toBeTruthy();
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

async function nouvelleEcriture(page: Page) {
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
}

/** Ouvre l'assistant et rend son panneau. */
async function ouvrir(page: Page) {
	await nouvelleEcriture(page);
	const panel = page.getByTestId('vat-assistant');
	await panel.getByRole('button', { name: /Assistant TVA/ }).click();
	await expect(panel.getByTestId('vat-assistant-insert')).toBeVisible();
	return panel;
}

/** Les deux champs de compte de l'assistant (le sélecteur de code est un combobox). */
const comptes = (panel: ReturnType<Page['getByTestId']>) =>
	panel.locator('input[aria-autocomplete="list"]:not([role="combobox"])');

async function compte(page: Page, panel: ReturnType<Page['getByTestId']>, i: number, number: string) {
	await comptes(panel).nth(i).fill(number);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${number}`) }).first().click();
}

async function choisirCode(panel: ReturnType<Page['getByTestId']>, code: string) {
	await panel.getByTestId('vat-assistant-vat-code').click();
	await panel.getByTestId(`vat-assistant-vat-code-option-${code}`).click();
}

/** Valide, et rend le corps de l'écriture créée. */
async function enregistrer(page: Page): Promise<{ id: number; journal: string; lines: { vat?: { codeId: number; role: string } }[] }> {
	const reponse = page.waitForResponse((r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries'));
	await page.getByRole('button', { name: 'Valider' }).click();
	const r = await reponse;
	expect(r.status(), await r.text()).toBe(201);
	return (await r.json()) as { id: number; journal: string; lines: { vat?: { codeId: number; role: string } }[] };
}

const lignesMontant = (page: Page) => page.locator('table input[inputmode="decimal"]');
/** Le libellé du champ du montant (assertion de contenu, jamais un sélecteur par texte). */
const libelleMontant = (panel: ReturnType<Page['getByTestId']>) => panel.locator('label[for$="-amount"]');

test('achat en méthode effective, HT : code choisi, trois lignes codées, enregistrée', async ({ page }, testInfo) => {
	const m = await monter(page, { subject: true });
	const panel = await ouvrir(page);
	await expect(libelleMontant(panel)).toHaveText('Montant HT');
	await compte(page, panel, 0, m.charge.number);
	await choisirCode(panel, m.achat.code);
	await panel.getByTestId('vat-assistant-amount').fill('1000');
	await compte(page, panel, 1, '1100');
	await page.screenshot({ path: capturePath(testInfo, '01-achat-ht'), fullPage: true });
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	await expect(lignesMontant(page).nth(0)).toHaveValue('1000.00');
	await expect(page.locator('#entry-description')).toHaveValue(new RegExp(`Achat.*${m.achat.code}`));
	await expect(page.locator('#entry-journal')).toContainText('Achats');
	await expect(page.getByTestId('journal-entry-line-0-vat-code')).toHaveValue(new RegExp(m.achat.code));
	const e = await enregistrer(page);
	expect(e.lines.filter((l) => l.vat?.codeId === m.achat.id).map((l) => l.vat!.role).sort()).toEqual(['base', 'tax']);
});

test('achat TTC avec TVA facturée à 5 centimes d’écart : avertissement, ligne au montant facturé', async ({ page }, testInfo) => {
	const m = await monter(page, { subject: true, ttc: true });
	const panel = await ouvrir(page);
	await expect(libelleMontant(panel)).toHaveText('Montant TTC');
	await compte(page, panel, 0, m.charge.number);
	await choisirCode(panel, m.achat.code);
	await panel.getByTestId('vat-assistant-amount').fill('108.15');
	await panel.getByTestId('vat-assistant-invoiced-vat').fill('8.15');
	await compte(page, panel, 1, '1100');
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(panel.getByTestId('vat-assistant-warning')).toContainText('TVA attendue 8.10, saisie 8.15');
	await expect(lignesMontant(page).nth(0)).toHaveValue('100.00');
	await expect(lignesMontant(page).nth(2)).toHaveValue('8.15');
	await page.screenshot({ path: capturePath(testInfo, '02-achat-ttc-tva-facturee-ecart'), fullPage: true });
	await enregistrer(page);
});

test('vente : code proposé par le compte, trois lignes, journal « Ventes »', async ({ page }, testInfo) => {
	const m = await monter(page, { subject: true });
	const panel = await ouvrir(page);
	await panel.getByTestId('vat-assistant-kind-sale').check();
	await compte(page, panel, 0, m.produit.number);
	await expect(panel.getByTestId('vat-assistant-vat-code')).toHaveValue(new RegExp(`^Selon compte : .*${m.vente.code}`));
	await panel.getByTestId('vat-assistant-amount').fill('500');
	await compte(page, panel, 1, '1100');
	await page.screenshot({ path: capturePath(testInfo, '03-vente-code-propose'), fullPage: true });
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	await expect(page.locator('#entry-journal')).toContainText('Ventes');
	await expect(panel.getByTestId('vat-assistant-retained-code')).toContainText('Selon compte');
	const e = await enregistrer(page);
	expect(e.lines).toHaveLength(3);
	expect(e.lines.filter((l) => l.vat?.codeId === m.vente.id)).toHaveLength(2);
});

test('« 1.234 » refusé comme ambigu', async ({ page }) => {
	const m = await monter(page, { subject: true });
	const panel = await ouvrir(page);
	await compte(page, panel, 0, m.charge.number);
	await compte(page, panel, 1, '1100');
	await panel.getByTestId('vat-assistant-amount').fill('1.234');
	await expect(panel.getByTestId('vat-assistant-amount-ambiguous')).toBeVisible();
	await expect(panel.getByTestId('vat-assistant-insert')).toBeDisabled();
	await panel.getByTestId('vat-assistant-amount').fill("1'234.50");
	await expect(panel.getByTestId('vat-assistant-amount-ambiguous')).toHaveCount(0);
	await choisirCode(panel, m.achat.code);
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(lignesMontant(page).nth(0)).toHaveValue('1234.50');
});

test('compte d’impôt préalable non désigné : refus affiché, rien d’inséré, focus sur « Insérer les lignes »', async ({ page }, testInfo) => {
	const m = await monter(page, { subject: true, designerImpot: false });
	const panel = await ouvrir(page);
	await compte(page, panel, 0, m.charge.number);
	await choisirCode(panel, m.achat.code);
	await panel.getByTestId('vat-assistant-amount').fill('100');
	await compte(page, panel, 1, '1100');
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(panel.getByTestId('vat-assistant-error')).toContainText('impôt préalable');
	await expect(panel.getByTestId('vat-assistant-insert')).toBeFocused();
	await expect(lignesMontant(page).nth(0)).toHaveValue('');
	await page.screenshot({ path: capturePath(testInfo, '04-refus-compte-non-designe'), fullPage: true });
});

test('société non assujettie : deux lignes, aucun sélecteur de code, libellé « Montant »', async ({ page }) => {
	const m = await monter(page, { subject: false });
	const panel = await ouvrir(page);
	await expect(libelleMontant(panel)).toHaveText('Montant');
	await compte(page, panel, 0, m.charge.number);
	await expect(panel.getByTestId('vat-assistant-vat-code')).toHaveCount(0);
	await expect(panel.getByTestId('vat-assistant-invoiced-vat')).toHaveCount(0);
	await panel.getByTestId('vat-assistant-amount').fill('80');
	await compte(page, panel, 1, '1100');
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	const e = await enregistrer(page);
	expect(e.lines).toHaveLength(2);
});

test('vente exonérée (code sans TVA) : deux lignes, TVA facturée masquée', async ({ page }) => {
	const m = await monter(page, { subject: true });
	const ctx = await authedApiContext(page);
	let exonere: Code;
	try {
		// Revue de code P1 de la 82-6 (L7) : par genre et catégorie de taux seulement — le chiffre du
		// formulaire devient daté (81-1c) ; tout code de vente sans catégorie de taux convient.
		exonere = await codeDe(ctx, 'sale', null);
	} finally {
		await disposeContextSafe(ctx);
	}
	const panel = await ouvrir(page);
	await panel.getByTestId('vat-assistant-kind-sale').check();
	await compte(page, panel, 0, m.produit.number);
	await choisirCode(panel, exonere.code);
	await expect(panel.getByTestId('vat-assistant-invoiced-vat')).toHaveCount(0);
	await panel.getByTestId('vat-assistant-amount').fill('300');
	await compte(page, panel, 1, '1100');
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	const e = await enregistrer(page);
	expect(e.lines).toHaveLength(2);
});

// Story 82-6 (AC-3) : une TVA facturée saisie que le code choisi masque est annoncée, et revient
// avec le champ.
test('TVA facturée saisie puis code sans taux choisi : avis « non reprise », valeur revenue avec le code imposable', async ({ page }, testInfo) => {
	const m = await monter(page, { subject: true });
	const ctx = await authedApiContext(page);
	let exonere: Code;
	try {
		// Revue de code P1 (L7) : par genre et catégorie de taux, sans chiffre de formulaire ni nom de code.
		exonere = await codeDe(ctx, 'sale', null);
	} finally {
		await disposeContextSafe(ctx);
	}
	const panel = await ouvrir(page);
	await panel.getByTestId('vat-assistant-kind-sale').check();
	await compte(page, panel, 0, m.produit.number);
	// Revue de code P1 (L5) : la région d'annonce est montée vide avant l'avis, qui s'y insère.
	const region = panel.getByTestId('vat-assistant-invoiced-vat-status');
	await expect(region).toHaveAttribute('role', 'status');
	await expect(region).toHaveText('');
	await panel.getByTestId('vat-assistant-invoiced-vat').fill('8.15');
	await choisirCode(panel, exonere.code);
	await expect(panel.getByTestId('vat-assistant-invoiced-vat')).toHaveCount(0);
	const avis = region.getByTestId('vat-assistant-invoiced-vat-dropped');
	await expect(avis).toContainText('le code affiché n’a pas de taux');
	await page.screenshot({ path: capturePath(testInfo, '82-6-assistant-tva-facturee-non-reprise'), fullPage: true });
	await choisirCode(panel, m.vente.code);
	await expect(avis).toHaveCount(0);
	await expect(panel.getByTestId('vat-assistant-invoiced-vat')).toHaveValue('8.15');
});

test('achat en TDFN : « Montant TVA comprise », aucun sélecteur, deux lignes', async ({ page }) => {
	const m = await monter(page, { subject: true, method: 'net_tax_rate' });
	const panel = await ouvrir(page);
	await expect(libelleMontant(panel)).toHaveText('Montant TVA comprise');
	await compte(page, panel, 0, m.charge.number);
	await expect(panel.getByTestId('vat-assistant-vat-code')).toHaveCount(0);
	await panel.getByTestId('vat-assistant-amount').fill('216.20');
	await compte(page, panel, 1, '1100');
	await panel.getByTestId('vat-assistant-insert').click();
	await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	const e = await enregistrer(page);
	expect(e.lines).toHaveLength(2);
});

// Story 78-3 (#1655, #1787), repris : « Remplacer le brouillon ? » garde le focus et le rend à
// « Insérer les lignes » ; Annuler n'annonce rien (82-1b, C-82-1b-8).
test('la confirmation de remplacement garde le focus ; Annuler n’annonce rien (78-3, 82-1b)', async ({ page }) => {
	const m = await monter(page, { subject: true });
	const panel = await ouvrir(page);
	await compte(page, panel, 0, m.charge.number);
	await choisirCode(panel, m.achat.code);
	await panel.getByTestId('vat-assistant-amount').fill('500');
	await compte(page, panel, 1, '1100');
	const insert = panel.getByTestId('vat-assistant-insert');
	await insert.click();
	await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
	await page.fill('#entry-description', 'Brouillon E2E 82-1b');
	const premiereLigne = lignesMontant(page).nth(0);
	await expect(premiereLigne).toHaveValue('500.00');

	await panel.getByTestId('vat-assistant-amount').fill('1000');
	let envois = 0;
	page.on('request', (req) => {
		if (req.method() === 'POST' && req.url().endsWith('/api/v1/journal-entries')) envois++;
	});
	const dialog = page.getByRole('dialog');
	const annuler = dialog.getByRole('button').first();
	const remplacer = dialog.getByRole('button').last();

	await insert.click();
	await expect(dialog).toBeVisible();
	await expect(annuler).toBeFocused();
	for (let i = 0; i < 4; i++) {
		await page.keyboard.press('Tab');
		expect(await page.evaluate(() => Boolean(document.activeElement?.closest('[data-slot="dialog-content"]')))).toBe(true);
	}
	await annuler.focus();
	await page.keyboard.press('Enter');
	await expect(dialog).toHaveCount(0);
	await expect(premiereLigne).toHaveValue('500.00');
	await expect(insert).toBeFocused();
	await expect(panel.getByTestId('vat-assistant-status')).toHaveText('');
	expect(envois).toBe(0);

	await insert.click();
	await expect(dialog).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(dialog).toHaveCount(0);
	await expect(insert).toBeFocused();
	await expect(panel.getByTestId('vat-assistant-status')).toHaveText('');

	await insert.click();
	await remplacer.click();
	await expect(dialog).toHaveCount(0);
	await expect(premiereLigne).toHaveValue('1000.00');
	await expect(panel.getByTestId('vat-assistant-retained-code')).toBeVisible();
});
