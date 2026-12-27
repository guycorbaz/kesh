import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 85-8a1 (AC-5, AC-6, AC-10) — un code d'achat sur un compte de produit est **signalé**,
 * jamais refusé : à l'enregistrement d'une écriture manuelle, au recodage (vérification à blanc)
 * et au décompte de la période.
 *
 * Montage par l'API (préréglage `with-company`) : jeu suisse installé, société inscrite et année
 * réglée en méthode effective, compte de produit sans défaut. Le code d'achat est retrouvé par son
 * **genre** (`purchase`, sans catégorie de taux ni chiffre : aucun avertissement base × taux),
 * jamais par son nom.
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
}

interface Code {
	id: number;
	code: string;
	kind: string;
	rateCategory: string | null;
	formBox: number | null;
}

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

const champsCompte = (page: Page) =>
	page.getByTestId('journal-entry-fields').locator('table input[aria-autocomplete="list"]:not([role="combobox"])');

async function compte(page: Page, i: number, number: string) {
	const champ = champsCompte(page).nth(i);
	await champ.fill(number);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${number}`) }).first().click();
}

const montant = (page: Page, sens: 'debit' | 'credit', i: number) => page.getByTestId(`journal-entry-line-${sens}-${i}`);
const champCode = (page: Page, i: number) => page.getByTestId(`journal-entry-line-${i}-vat-code`);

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

test('code d’achat sur un compte de produit : signalé à la saisie, au recodage et au décompte', async ({
	page,
}, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const jour = todayInZurich();
	const annee = Number(jour.slice(0, 4));
	const trimestre = Math.floor((Number(jour.slice(5, 7)) - 1) / 3) + 1;
	const ctx = await authedApiContext(page);
	let produit: Compte;
	let produitRecode: Compte;
	let achat: Code;
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as Code[];
		achat = codes.find((c) => c.kind === 'purchase' && c.rateCategory === null && c.formBox === null)!;
		expect(achat, 'code d’achat sans impôt préalable du jeu').toBeTruthy();
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		const y = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
		});
		expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
		produit = await creerCompte(ctx, { number: `37${k}`, name: 'Ventes diverses', accountType: 'Revenue' });
		produitRecode = await creerCompte(ctx, {
			number: `36${k}`,
			name: 'Ventes à recoder',
			accountType: 'Revenue',
			defaultVatCodeId: achat.id,
		});
		// Une écriture sans code sur le produit au défaut d'achat : proposée au recodage.
		const e = await ctx.post('/api/v1/journal-entries', {
			data: {
				entryDate: jour,
				journal: 'OD',
				description: `Vente à recoder ${k}`,
				lines: [
					{ accountId: produitRecode.id, debit: '0', credit: '50.00' },
					{ accountId: (await compteNumero(ctx, '1100')).id, debit: '50.00', credit: '0' },
				],
			},
		});
		expect(e.ok(), `écriture à recoder : ${e.status()} ${await e.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. Saisie : vente au crédit du produit, codée du code d'achat → enregistrée (201), et
	//    l'avertissement dit l'effet au chiffre 200.
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
	await page.fill('#entry-description', `Vente codée d’achat ${k}`);
	await compte(page, 0, produit.number);
	await champCode(page, 0).fill(achat.code);
	await page.getByTestId(`journal-entry-line-0-vat-code-option-${achat.code}`).click();
	await montant(page, 'credit', 0).fill('100.00');
	await compte(page, 1, '1100');
	await montant(page, 'debit', 1).fill('100.00');
	const reponse = page.waitForResponse(
		(r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries'),
	);
	await page.getByTestId('journal-entry-submit').click();
	const r = await reponse;
	expect(r.status(), 'jamais un refus').toBe(201);
	const corps = (await r.json()) as { warnings?: { code: string }[] };
	expect(corps.warnings?.map((w) => w.code)).toEqual(['VAT_PURCHASE_CODE_ON_REVENUE']);
	await expect(page.locator('[data-sonner-toast][data-type="warning"]').first()).toContainText(
		'ce montant ne sera pas pris en compte au chiffre 200',
	);
	await page.screenshot({ path: capturePath(testInfo, '01-saisie-avertissement'), fullPage: true });

	// 2. Recodage : la vérification à blanc de l'écriture au défaut d'achat le signale.
	await page.goto('/journal-entries/vat-recoding');
	await page.getByTestId('vat-recoding-from').fill(`${annee}-01-01`);
	await page.getByTestId('vat-recoding-to').fill(`${annee}-12-31`);
	await page.getByTestId('vat-recoding-show').click();
	await expect(page.getByTestId('vat-recoding-total')).toBeVisible();
	const avertissement = page.locator('[data-testid^="vat-recoding-entry-warning-"]').first();
	await expect(avertissement).toContainText('ce montant ne sera pas pris en compte au chiffre 200');
	await avertissement.scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '02-recodage-avertissement'), fullPage: true });

	// 3. Décompte de la période : l'avertissement non bloquant.
	await page.goto(`/vat?year=${annee}&period=${trimestre}`);
	const groupe = page.getByTestId('vat-form-warning-group-VAT_FORM_PURCHASE_CODE_ON_REVENUE');
	await expect(groupe).toContainText('ce montant ne sera pas pris en compte au chiffre 200');
	await expect(page.getByTestId('vat-form-warnings')).toHaveAttribute('role', 'status');
	await page.screenshot({ path: capturePath(testInfo, '03-decompte-avertissement'), fullPage: true });
});

async function compteNumero(ctx: APIRequestContext, numero: string): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	const c = plan.find((a) => a.number === numero);
	expect(c, `compte ${numero}`).toBeTruthy();
	return c!;
}
