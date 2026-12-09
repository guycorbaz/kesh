import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 81-5b (AC-5) — le code TVA par défaut d'un compte, et le code de la ligne au grand
 * livre et au journal.
 *
 * Parcours : jeu suisse installé (idempotent : l'onboarding l'a déjà posé) ; le champ
 * « Code TVA par défaut » est **masqué** tant que la société n'a aucune inscription TVA ;
 * inscription créée par l'API, puis le défaut d'un compte de produit posé **par l'écran** ;
 * grand livre et journal **avant** l'écriture codée : ni colonne ni cellule ; écriture
 * codée posée par l'API (`vat` de 81-4a) ; grand livre et journal ensuite : en-tête
 * « Code TVA » et cellule `journal-line-vat-code`, avec le code. Enfin, un compte de
 * **passif** (tout rôle autre que *Produit par défaut* exige l'actif ou le passif) créé par
 * l'API avec un défaut reçoit à l'écran un rôle de TVA différé : champ vidé et désactivé,
 * enregistrement accepté, le compte relu n'a plus de défaut — la preuve de bout en bout du
 * `PUT` combiné rôle + `null`.
 *
 * Le journal se lit sur un seul jour, propre à ce passage (`JOUR`), pour que le « avant »
 * ne voie aucune écriture codée d'une autre spec. Les inscriptions sont retirées en tête et
 * en fin de test.
 *
 * Captures (thème clair) : dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le
 * dossier de sortie du test.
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

async function lireCompte(ctx: APIRequestContext, id: number): Promise<Compte> {
	const list = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	return list.find((a) => a.id === id)!;
}

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

/** L'identifiant d'une écriture créée (réponse à plat, ou enveloppée sous `entry`). */
function idEcriture(body: { id?: number; entry?: { id: number } }): number {
	const id = body.id ?? body.entry?.id;
	expect(id, 'identifiant de l’écriture créée').toBeTruthy();
	return id!;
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

test('code TVA par défaut à l’écran, code de la ligne au grand livre et au journal', async ({ page }, testInfo) => {
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let produit: Compte;
	let passif: Compte;
	let charge: Compte;
	let ipiId: number;
	let code: { id: number; code: string };
	let jour: string;
	let fyId: number;
	let debiteurs: number;
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as {
			id: number;
			code: string;
			kind: string;
			active: boolean;
		}[];
		const vente = codes.find((c) => c.active && c.kind === 'sale');
		expect(vente, 'un code de vente actif du jeu suisse').toBeTruthy();
		code = vente!;
		ipiId = codes.find((c) => c.code === 'IPI')!.id;
		produit = await creerCompte(ctx, { number: `39${k}`, name: `Ventes TVA E2E ${k}`, accountType: 'Revenue' });
		charge = await creerCompte(ctx, { number: `49${k}`, name: `Charges TVA E2E ${k}`, accountType: 'Expense' });
		passif = await creerCompte(ctx, {
			number: `29${k}`,
			name: `Passif TVA E2E ${k}`,
			accountType: 'Liability',
			defaultVatCodeId: code.id,
		});
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		debiteurs = plan.find((a) => a.number === '1100')!.id;
		// Un jour propre à ce passage, dans l'exercice du jour (au plus tard aujourd'hui).
		const fys = (await (await ctx.get('/api/v1/fiscal-years')).json()) as {
			id: number;
			startDate: string;
			endDate: string;
		}[];
		const today = todayInZurich();
		const fy = fys.find((f) => f.startDate <= today && today <= f.endDate)!;
		fyId = fy.id;
		// Jusqu'à 27 jours avant aujourd'hui, jamais avant le début de l'exercice.
		const recule = ajouterJoursIso(today, -(Number(k) % 28));
		jour = recule < fy.startDate ? today : recule;
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. Société sans inscription : le champ est masqué (le jeu suisse est pourtant installé).
	await page.goto('/accounts');
	await page.getByTestId(`account-row-${produit.number}-edit-button`).click();
	await expect(page.getByTestId('account-edit-dialog-submit')).toBeVisible();
	// Story 81-1d : l'identifiant du sélecteur (la preuve positive suit à l'étape 2).
	await expect(page.getByTestId('account-edit-dialog-vat-default-vat-code')).toHaveCount(0);
	await page.getByTestId('account-edit-dialog-submit').scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '01-champ-masque-societe-non-inscrite') });
	await page.getByTestId('account-edit-dialog-cancel').click();

	// 2. Inscription par l'API, puis le défaut posé par l'écran.
	const api = await authedApiContext(page);
	try {
		const annee = Number(todayInZurich().slice(0, 4));
		const r = await api.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		// L'année du jour de l'écriture se règle aussi (méthode effective) : depuis les contrôles
		// de fond de la ligne codée (81-4b), un code imposable est refusé à une date dont l'année
		// n'est pas réglée (`VAT_CODE_NOT_REGISTERED`, `year_not_set`) ; le premier code de vente
		// du jeu (`DIMCP` depuis 81-1c, `205` avant) porte une catégorie de taux.
		const y = await api.put(`/api/v1/vat-settings/years/${jour.slice(0, 4)}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
		});
		expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(api);
	}
	await page.goto('/accounts');
	await page.getByTestId(`account-row-${produit.number}-edit-button`).click();
	// Story 81-1d (AC-5) : le champ est le sélecteur de code TVA ; un compte de produit a les
	// ventes parmi les principales, sans dépliage.
	const champ = page.getByTestId('account-edit-dialog-vat-default-vat-code');
	await expect(champ).toBeVisible();
	await expect(champ).toBeEnabled();
	await champ.click();
	await page.getByTestId(`account-edit-dialog-vat-default-vat-code-option-${code.code}`).click();
	await expect(champ).toHaveValue(new RegExp(`\\(${code.code}\\b`));
	await champ.scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '02-champ-actif-apres-inscription') });
	await page.getByTestId('account-edit-dialog-submit').click();
	await expect(page.getByTestId('account-edit-dialog-submit')).toHaveCount(0);

	// 2 bis (Story 81-1d, AC-8). Un compte de charge : les principales sont l'impôt préalable,
	// les acquisitions et les corrections ; les ventes attendent sous « Autres codes… ».
	await page.getByTestId(`account-row-${charge.number}-edit-button`).click();
	const champCharge = page.getByTestId('account-edit-dialog-vat-default-vat-code');
	await champCharge.click();
	const opt = (c: string) => page.getByTestId(`account-edit-dialog-vat-default-vat-code-option-${c}`);
	for (const c of ['IPI', 'IPM', 'APSETRM', 'APSETRI', 'COR']) await expect(opt(c)).toBeVisible();
	await expect(opt('TVA')).toHaveCount(0);
	await expect(page.getByTestId('account-edit-dialog-vat-default-vat-code-others')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '02b-selecteur-compte-de-charge') });
	await opt('IPI').click();
	// Le taux à la date est dans le libellé (revue P1, M-1) : sans catégorie de taux au semis,
	// `atDate.rate` valait `null` et ce libellé n'avait pas de taux.
	await expect(champCharge).toHaveValue(/8\.1\s%\s\(IPI · 405\)/);
	const putCharge = page.waitForResponse(
		(r) => r.request().method() === 'PUT' && r.url().endsWith(`/api/v1/accounts/${charge.id}`),
	);
	await page.getByTestId('account-edit-dialog-submit').click();
	expect((await putCharge).status()).toBe(200);
	const apiCharge = await authedApiContext(page);
	try {
		expect((await lireCompte(apiCharge, charge.id)).defaultVatCodeId).toBe(ipiId);
	} finally {
		await disposeContextSafe(apiCharge);
	}

	let sansId = 0;
	let codeeId = 0;
	const ledgerUrl =`/reports?tab=general-ledger&accountId=${produit.id}&from=${jour}&to=${jour}`;
	const journalUrl = `/reports?tab=journals&fy=${fyId}&from=${jour}&to=${jour}`;
	const api2 = await authedApiContext(page);
	try {
		expect((await lireCompte(api2, produit.id)).defaultVatCodeId).toBe(code.id);
		// Une écriture sans code d'abord : le journal du jour n'est pas vide.
		const sans = await api2.post('/api/v1/journal-entries', {
			data: {
				entryDate: jour,
				journal: 'Ventes',
				description: `Vente sans code E2E ${k}`,
				lines: [
					{ accountId: debiteurs, debit: '17.35', credit: '0.00' },
					{ accountId: produit.id, debit: '0.00', credit: '17.35' },
				],
			},
		});
		expect(sans.ok(), `écriture sans code : ${sans.status()} ${await sans.text()}`).toBeTruthy();
		sansId = idEcriture(await sans.json());
	} finally {
		await disposeContextSafe(api2);
	}

	// 3. Avant l'écriture codée : ni colonne au grand livre, ni cellule au journal.
	await page.goto(ledgerUrl);
	const section = page.getByTestId(`ledger-section-${produit.number}`);
	await expect(section).toBeVisible({ timeout: 10000 });
	await expect(section.getByTestId('ledger-column-vat')).toHaveCount(0);
	await page.goto(journalUrl);
	await expect(page.getByTestId(`journal-entry-number-${sansId}`)).toBeVisible({ timeout: 10000 });
	await expect(page.getByTestId('journal-line-vat-code')).toHaveCount(0);

	// 4. L'écriture codée, posée par l'API.
	const api3 = await authedApiContext(page);
	try {
		const codee = await api3.post('/api/v1/journal-entries', {
			data: {
				entryDate: jour,
				journal: 'Ventes',
				description: `Vente codée E2E ${k}`,
				lines: [
					{ accountId: debiteurs, debit: '23.45', credit: '0.00' },
					{
						accountId: produit.id,
						debit: '0.00',
						credit: '23.45',
						vat: { codeId: code.id, role: 'base', group: 1 },
					},
				],
			},
		});
		expect(codee.ok(), `écriture codée : ${codee.status()} ${await codee.text()}`).toBeTruthy();
		codeeId = idEcriture(await codee.json());
	} finally {
		await disposeContextSafe(api3);
	}

	// 5. Après : l'en-tête « Code TVA » et le code, au grand livre et au journal.
	await page.goto(ledgerUrl);
	await expect(section).toBeVisible({ timeout: 10000 });
	await expect(section.getByTestId('ledger-column-vat')).toHaveCount(1);
	await expect(section.locator('[data-testid^="ledger-vat-code-"]', { hasText: code.code })).toHaveCount(1);
	await page.screenshot({ path: capturePath(testInfo, '03-grand-livre-colonne-code-tva'), fullPage: true });
	await page.goto(journalUrl);
	await expect(page.getByTestId(`journal-entry-number-${codeeId}`)).toBeVisible({ timeout: 10000 });
	const cellule = page.getByTestId('journal-line-vat-code').filter({ hasText: code.code });
	await expect(cellule).toHaveCount(1);
	await expect(cellule).toContainText(code.code);
	await expect(cellule).toHaveAttribute('title', new RegExp(code.code));
	await page.screenshot({ path: capturePath(testInfo, '04-journal-cellule-code-tva'), fullPage: true });

	// 6. Compte de passif portant un défaut : un rôle de TVA différé vide et désactive le
	//    champ ; l'enregistrement retire le défaut (rôle et `null` dans le même `PUT`).
	await page.goto('/accounts');
	await page.getByTestId(`account-row-${passif.number}-edit-button`).click();
	const champPassif = page.getByTestId('account-edit-dialog-vat-default-vat-code');
	// Story 81-1d : le champ fermé montre le libellé du code (la valeur liée reste l'identifiant).
	const libelleDuCode = new RegExp(`\\(${code.code}\\b`);
	await expect(champPassif).toHaveValue(libelleDuCode);
	await page.getByTestId('account-edit-dialog-role').click();
	// Par la valeur de l'entrée, non par son libellé traduit (garde e2e-selecteurs-traduits).
	await page.locator('[role="option"][data-value="VatPayableDeferred"]').click();
	await expect(champPassif).toBeDisabled();
	await expect(champPassif).not.toHaveValue(libelleDuCode);
	await expect(page.getByTestId('account-edit-dialog-vat-default-vat-code-hint')).toBeVisible();
	await page.getByTestId('account-edit-dialog-vat-default-vat-code-hint').scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '05-champ-desactive-role-tva') });
	const put = page.waitForResponse(
		(r) => r.request().method() === 'PUT' && r.url().endsWith(`/api/v1/accounts/${passif.id}`),
	);
	await page.getByTestId('account-edit-dialog-submit').click();
	expect((await put).status()).toBe(200);
	const api4 = await authedApiContext(page);
	try {
		const relu = await lireCompte(api4, passif.id);
		expect(relu.role).toBe('VatPayableDeferred');
		expect(relu.defaultVatCodeId).toBeUndefined();
	} finally {
		await disposeContextSafe(api4);
	}
});
