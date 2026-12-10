import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';

/**
 * Story 82-3a (AC-7) — la page « Codes TVA par défaut » de bout en bout.
 *
 * Parcours : société de démonstration (plan des indépendants), jeu suisse et **inscription TVA
 * posée par l'API** (sans elle, le bouton est masqué) ; quatre comptes créés par l'API — 1500
 * « Machines et appareils » et 5000 « Salaires », tels que le plan livré les pose (l'indication
 * du plan s'y reconnaît), 3200 et 6500, un produit et une charge. Les codes attendus se
 * retrouvent par l'API du catalogue (genre, chiffre posé, catégorie), **jamais par un nom écrit
 * en dur**. La page propose la vente au taux normal pour 3000, l'investissement pour 1500,
 * rien pour 5000 ; l'utilisateur corrige 3200 vers la vente au taux réduit, laisse 6500 vide,
 * applique ; un compte changé entre l'affichage et l'envoi est refusé (`failed[]`) et dit. Le
 * plan comptable montre ensuite le défaut posé (champ de 81-5b, sélecteur de 81-1d).
 *
 * Sélecteurs par `data-testid` seulement. Captures (thème clair) : dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de sortie du test.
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
	name: string;
	accountType: string;
	role: string | null;
	postable: boolean;
	version: number;
	defaultVatCodeId?: number;
}

interface Code {
	id: number;
	code: string;
	kind: string;
	formBox: number | null;
	rateCategory: string | null;
	active: boolean;
	jurisdiction?: string;
}

async function retirerInscriptions(ctx: APIRequestContext) {
	const lire = async () =>
		(await (await ctx.get('/api/v1/vat-settings')).json()) as {
			registrations: { id: number; version: number }[];
			years: { year: number; version: number }[];
		};
	const avant = await lire();
	for (const y of avant.years) {
		await ctx.delete(`/api/v1/vat-settings/years/${y.year}`, { data: { version: y.version, reason: 'Nettoyage E2E' } });
	}
	for (const i of avant.registrations) {
		await ctx.delete(`/api/v1/vat-settings/registrations/${i.id}`, {
			data: { version: i.version, reason: 'Nettoyage E2E' },
		});
	}
}

async function plan(ctx: APIRequestContext): Promise<Compte[]> {
	return (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
}

async function compte(ctx: APIRequestContext, number: string, name: string, accountType: string): Promise<Compte> {
	const existant = (await plan(ctx)).find((a) => a.number === number);
	if (existant) return existant;
	const res = await ctx.post('/api/v1/accounts', { data: { number, name, accountType } });
	expect(res.ok(), `création du compte ${number} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

/** Le code actif suisse de ces attributs (le plus petit identifiant) — jamais par son nom. */
function codePar(codes: Code[], kind: string, formBox: number | null, rateCategory: string | null): Code {
	const c = codes
		.filter(
			(x) =>
				x.active &&
				(x.jurisdiction ?? 'CH') === 'CH' &&
				x.kind === kind &&
				x.formBox === formBox &&
				x.rateCategory === rateCategory,
		)
		.sort((a, b) => a.id - b.id)[0];
	expect(c, `un code ${kind} ${formBox} ${rateCategory}`).toBeTruthy();
	return c!;
}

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

test('proposer, corriger, laisser vide, appliquer ; un refus par compte', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let vente: Code, investissement: Code, venteReduite: Code, materiel: Code;
	let c3000: Compte, c1500: Compte, c3200: Compte, c5000: Compte, c6500: Compte, c4000: Compte;
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as Code[];
		vente = codePar(codes, 'sale', null, 'normal');
		venteReduite = codePar(codes, 'sale', null, 'reduced');
		investissement = codePar(codes, 'purchase', 405, 'normal');
		materiel = codePar(codes, 'purchase', 400, 'normal');
		const annee = Number(todayInZurich().slice(0, 4));
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		c1500 = await compte(ctx, '1500', 'Machines et appareils', 'Asset');
		c5000 = await compte(ctx, '5000', 'Salaires', 'Expense');
		c3200 = await compte(ctx, '3200', 'Prestations E2E', 'Revenue');
		c6500 = await compte(ctx, '6500', 'Frais de bureau E2E', 'Expense');
		const tous = await plan(ctx);
		c3000 = tous.find((a) => a.number === '3000')!;
		c4000 = tous.find((a) => a.number === '4000')!;
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. Le bouton, dans l'en-tête du plan comptable (société inscrite).
	await page.goto('/accounts');
	const bouton = page.getByTestId('account-vat-defaults-button');
	await expect(bouton).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '01-bouton-plan-comptable') });
	await bouton.click();
	await expect(page).toHaveURL('/accounts/vat-defaults');

	// 2. Les propositions : 3000 vente au taux normal, 1500 investissement (indication du plan) ;
	// 5000 sans proposition, masqué par défaut.
	await expect(page.getByTestId(`account-vat-defaults-proposal-${c3000.id}`)).toContainText(`(${vente.code}`);
	await expect(page.getByTestId(`account-vat-defaults-proposal-${c1500.id}`)).toContainText(
		`(${investissement.code}`,
	);
	await expect(page.getByTestId('account-vat-defaults-row-5000')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '02-page-propositions'), fullPage: true });

	// 3. Le filtre : 5000 apparaît, sans code, décoché.
	await page.getByTestId('account-vat-defaults-show-all').check();
	await expect(page.getByTestId('account-vat-defaults-row-5000')).toBeVisible();
	await expect(page.getByTestId(`account-vat-defaults-apply-${c5000.id}`)).toBeDisabled();
	await page.screenshot({ path: capturePath(testInfo, '03-filtre-ouvert'), fullPage: true });

	// 3 (revue de code P2, M-1). Une ligne sans code n'est pas atténuée : son champ est plein, et
	// la liste s'y ouvre pleine.
	const champ5000 = page.getByTestId(`vat-defaults-${c5000.id}-vat-code`);
	await expect(page.getByTestId(`account-vat-defaults-code-cell-${c5000.id}`)).toHaveAttribute(
		'data-attenue',
		'false',
	);
	await expect.poll(() => champ5000.evaluate((el) => getComputedStyle(el).opacity)).toBe('1');
	await champ5000.click();
	await expect(page.getByRole('listbox')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '03a-liste-ouverte-ligne-sans-code'), fullPage: true });

	// 3 bis (revue de code P1, L-2). Un code choisi pour 5000 filtre ouvert : le filtre refermé,
	// la ligne reste affichée, cochée — ce qu'« Appliquer » enverra reste sous les yeux. Puis
	// « Aucune » la rend au filtre (5000 reste ainsi sans défaut, comme le parcours l'attend).
	await page.getByTestId(`vat-defaults-${c5000.id}-vat-code-option-${materiel.code}`).click();
	await page.getByTestId('account-vat-defaults-show-all').uncheck();
	await expect(page.getByTestId('account-vat-defaults-row-5000')).toBeVisible();
	await expect(page.getByTestId(`account-vat-defaults-apply-${c5000.id}`)).toBeChecked();
	await page.screenshot({ path: capturePath(testInfo, '03b-filtre-referme-choix-garde'), fullPage: true });
	await champ5000.click();
	await page.getByTestId(`vat-defaults-${c5000.id}-vat-code-none`).click();
	await expect(page.getByTestId('account-vat-defaults-row-5000')).toHaveCount(0);

	// 4. Corriger 3200 vers la vente au taux réduit ; laisser 6500 vide.
	const champ = page.getByTestId(`vat-defaults-${c3200.id}-vat-code`);
	await champ.click();
	await page.getByTestId(`vat-defaults-${c3200.id}-vat-code-option-${venteReduite.code}`).click();
	await expect(champ).toHaveValue(new RegExp(`\\(${venteReduite.code}\\b`));
	// Revue de code P1, L-1 : le libellé entier du code retenu tient dans le champ.
	await expect.poll(() => champ.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
	await page.getByTestId(`account-vat-defaults-apply-${c6500.id}`).uncheck();
	// Revue de code P1, L-4 : décochée, la ligne garde son code, atténué.
	await expect(page.getByTestId(`account-vat-defaults-code-cell-${c6500.id}`)).toHaveAttribute(
		'data-applied',
		'false',
	);
	// Revue de code P2, M-1 : le champ s'atténue, non la cellule.
	await expect
		.poll(() => page.getByTestId(`vat-defaults-${c6500.id}-vat-code`).evaluate((el) => getComputedStyle(el).opacity))
		.toBe('0.5');
	await expect
		.poll(() =>
			page.getByTestId(`account-vat-defaults-code-cell-${c6500.id}`).evaluate((el) => getComputedStyle(el).opacity),
		)
		.toBe('1');
	await page.screenshot({ path: capturePath(testInfo, '04-correction'), fullPage: true });

	// 5. Un compte changé entre l'affichage et l'envoi : 4000, renommé par l'API.
	const api = await authedApiContext(page);
	try {
		const avant = (await plan(api)).find((a) => a.id === c4000.id)!;
		const put = await api.put(`/api/v1/accounts/${c4000.id}`, {
			data: {
				name: `${avant.name} (modifié)`,
				accountType: avant.accountType,
				role: avant.role,
				postable: avant.postable,
				version: avant.version,
			},
		});
		expect(put.ok(), `renommage : ${put.status()} ${await put.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(api);
	}

	// 6. Appliquer : les posés, et le refus de 4000.
	await page.getByTestId('account-vat-defaults-apply').click();
	await expect(page.getByTestId('account-vat-defaults-result-applied')).toBeVisible();
	await expect(page.getByTestId(`account-vat-defaults-refusal-${c4000.id}`)).toHaveAttribute(
		'data-code',
		'OPTIMISTIC_LOCK_CONFLICT',
	);
	await page.screenshot({ path: capturePath(testInfo, '05-resultat-avec-refus'), fullPage: true });

	const verif = await authedApiContext(page);
	try {
		const apres = await plan(verif);
		const defaut = (id: number) => apres.find((a) => a.id === id)!.defaultVatCodeId ?? null;
		expect(defaut(c3000.id)).toBe(vente.id);
		expect(defaut(c1500.id)).toBe(investissement.id);
		expect(defaut(c3200.id)).toBe(venteReduite.id);
		expect(defaut(c6500.id)).toBeNull();
		expect(defaut(c5000.id)).toBeNull();
		expect(defaut(c4000.id)).toBeNull();
	} finally {
		await disposeContextSafe(verif);
	}

	// 7. Le plan comptable montre le défaut posé (champ de 81-5b, sélecteur de 81-1d).
	await page.goto('/accounts');
	await page.getByTestId('account-row-3200-edit-button').click();
	await expect(page.getByTestId('account-edit-dialog-vat-default-vat-code')).toHaveValue(
		new RegExp(`\\(${venteReduite.code}\\b`),
	);
	await page.getByTestId('account-edit-dialog-cancel').click();
	await page.getByTestId('account-row-6500-edit-button').click();
	await expect(page.getByTestId('account-edit-dialog-vat-default-vat-code')).not.toHaveValue(/\(/);
});
