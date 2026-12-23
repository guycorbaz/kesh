import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createAndValidateInvoiceViaApi,
	createContactWithAddressViaApi,
	createUser,
	ensurePrimaryBankAccountViaApi,
	todayInZurich,
	USER_PASSWORD,
} from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 83-3b (AC-13, AC-15) — la concordance, les corrections de l'impôt préalable et la part non
 * déductible à l'écran du décompte de TVA.
 *
 * Mise en place par l'API (préréglage `with-company`, patron de `vat-form.spec.ts`) : jeu suisse,
 * comptes de rôle de TVA, exercice de l'année précédente, inscription dès son 1er janvier, années
 * précédente et du jour en méthode effective, trimestrielle, convenue. Les codes se retrouvent
 * **par genre, chiffre, catégorie et juridiction**, ou se créent (`POST /vat-codes`, le code
 * d'achat à 50 %) — jamais par leur nom. Le compte désigné pour la TVA due est d'abord le compte
 * de rôle (la TVA de la facture tombe sur lui), puis un autre (avis des comptes désignés), et la
 * valeur d'avant est restaurée.
 *
 * Trimestres de l'année précédente : T1, une correction 415 et un achat à 50 % non scindé
 * (écarts base × taux seulement) ; T2, une facture validée (TVA sans code) et une vente codée
 * (écarts) ; T3, une vente codée juste (concordance).
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de
 * sortie du test.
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
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
}

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Compte {
	id: number;
	number: string;
}
interface Code {
	id: number;
	kind: string;
	formBox: number | null;
	rateCategory: string | null;
	deductiblePct: string;
	active: boolean;
	jurisdiction?: string;
}

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

async function compteDeRole(ctx: APIRequestContext, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { role: string | null })[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

async function saisir(ctx: APIRequestContext, data: Record<string, unknown>): Promise<number> {
	const r = await ctx.post('/api/v1/journal-entries', { data });
	expect(r.status(), `écriture : ${await r.text()}`).toBe(201);
	return ((await r.json()) as { id: number }).id;
}

/** Pose les comptes désignés de TVA (réglages de facturation), rend les valeurs d'avant. */
async function designer(ctx: APIRequestContext, champs: Record<string, number | null>): Promise<Record<string, number | null>> {
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	const avant: Record<string, number | null> = {};
	for (const k of Object.keys(champs)) avant[k] = (reglages[k] as number | null | undefined) ?? null;
	const put = await ctx.put('/api/v1/company/invoice-settings', { data: { ...reglages, ...champs } });
	expect(put.ok(), `comptes désignés : ${put.status()} ${await put.text()}`).toBeTruthy();
	return avant;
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

test('concordance, corrections et part non déductible ; Consultation', async ({ page }, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const aujourdhui = todayInZurich();
	const prec = Number(aujourdhui.slice(0, 4)) - 1;
	const annee = prec + 1;
	const k = Date.now().toString().slice(-5);

	const motif415 = 'Part privée du véhicule, art. 31 LTVA';
	let avantDesignation: Record<string, number | null> = {};
	let autreTvaDue: Compte;
	let tvaDue: Compte;
	let nonScinde = 0;

	await ensurePrimaryBankAccountViaApi(page);
	const contact = await createContactWithAddressViaApi(page, `Client concordance ${k}`);
	const ctx = await authedApiContext(page);
	try {
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok() || jeu.status() === 409, `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as Code[];
		const ch = (c: Code) => c.active && (c.jurisdiction ?? 'CH') === 'CH';
		const vente = codes.find((c) => ch(c) && c.kind === 'sale' && c.formBox === null && c.rateCategory === 'normal')!;
		const correction = codes.find((c) => ch(c) && c.kind === 'correction' && c.formBox === 415)!;
		expect(vente && correction, 'codes du jeu suisse retrouvés par genre et chiffre').toBeTruthy();
		const r50 = await ctx.post('/api/v1/vat-codes', {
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
		expect(r50.ok(), `code à 50 % : ${r50.status()} ${await r50.text()}`).toBeTruthy();
		const demi = (await r50.json()) as { id: number };

		tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
		autreTvaDue = await creerCompte(ctx, { number: `22${k}`, name: 'TVA due (ancien compte)', accountType: 'Liability' });
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes de marchandises', accountType: 'Revenue' });
		const charge = await creerCompte(ctx, { number: `48${k}`, name: 'Achats de marchandises', accountType: 'Expense' });
		const tresorerie = await creerCompte(ctx, { number: `10${k}`, name: 'Banque de recette', accountType: 'Asset' });
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { startDate: string; endDate: string }[];
		if (!exercices.some((e) => e.startDate <= `${prec}-01-01` && `${prec}-12-31` <= e.endDate)) {
			const fy = await ctx.post('/api/v1/fiscal-years', {
				data: { name: `Exercice ${prec}`, startDate: `${prec}-01-01`, endDate: `${prec}-12-31` },
			});
			expect(fy.ok(), `exercice ${prec} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
		avantDesignation = await designer(ctx, { defaultVatPayableAccountId: tvaDue.id, defaultVatRecoverableAccountId: prealable.id });
		// T2 : une facture validée (TVA sans code). Story 85-4b (revue P2, M-1) : validée AVANT
		// l'inscription — une facture d'une année servie exige un code (85-4a, `VAT_CODE_REQUIRED`) ;
		// celle-ci reste la pièce non codée d'avant l'inscription, que la concordance relève.
		await createAndValidateInvoiceViaApi(page, contact, `${prec}-05-12`);
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${prec}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const y of [prec, annee]) {
			const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
			});
			expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
		}

		const vat = (codeId: number, role: string, extra: Record<string, unknown> = {}) => ({ codeId, role, group: 1, ...extra });
		// T1 : une correction 415 (contrepartie sans code) et un achat à 50 % non scindé.
		await saisir(ctx, {
			entryDate: `${prec}-02-10`,
			journal: 'OD',
			description: motif415,
			lines: [
				{ accountId: prealable.id, debit: '0.00', credit: '8.10', vat: vat(correction.id, 'tax', { baseAmount: '100.00' }) },
				{ accountId: charge.id, debit: '8.10', credit: '0.00' },
			],
		});
		nonScinde = await saisir(ctx, {
			entryDate: `${prec}-02-20`,
			journal: 'Achats',
			description: 'Achat de fournitures, non scindé',
			lines: [
				{ accountId: charge.id, debit: '1000.00', credit: '0.00', vat: vat(demi.id, 'base') },
				{ accountId: prealable.id, debit: '81.00', credit: '0.00', vat: vat(demi.id, 'tax') },
				{ accountId: tresorerie.id, debit: '0.00', credit: '1081.00' },
			],
		});
		// T2 : la vente codée (la facture sans code est validée avant l'inscription, plus haut).
		await saisir(ctx, {
			entryDate: `${prec}-05-20`,
			journal: 'Ventes',
			description: 'Vente de marchandises',
			lines: [
				{ accountId: tresorerie.id, debit: '1081.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat(vente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(vente.id, 'tax') },
			],
		});
		// T3 : une vente codée juste.
		await saisir(ctx, {
			entryDate: `${prec}-08-05`,
			journal: 'Ventes',
			description: 'Vente de marchandises (T3)',
			lines: [
				{ accountId: tresorerie.id, debit: '540.50', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '500.00', vat: vat(vente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '40.50', vat: vat(vente.id, 'tax') },
			],
		});
	} finally {
		await disposeContextSafe(ctx);
	}

	try {
		// (1) T2 : écarts — la TVA sans code de la facture, pied = différence, lien d'écriture.
		await page.goto(`/vat?year=${prec}&period=2`);
		const section = page.getByTestId('vat-concordance');
		await expect(section.getByTestId('vat-concordance-status')).toHaveAttribute('data-status', 'discrepancies');
		const sansCode = section.locator('[data-testid="vat-concordance-discrepancy"][data-kind="UNCODED_LINE_ON_VAT_ACCOUNT"]');
		await expect(sansCode).toHaveCount(1);
		await expect(sansCode.getByTestId('vat-concordance-kind')).toContainText('TVA sans code');
		const pied = await section.getByTestId('vat-concordance-total-taxDue').getAttribute('data-value');
		const difference = await section.getByTestId('vat-concordance-difference-taxDue').getAttribute('data-value');
		expect(Number(pied)).toBe(Number(difference));
		expect(Number(difference)).not.toBe(0);
		await expect(section.getByTestId('vat-concordance-uncoded-help')).toBeVisible();
		await section.screenshot({ path: capturePath(testInfo, '01-concordance-ecarts') });
		await sansCode.locator('a').first().click();
		await expect(page).toHaveURL(/\/journal-entries\/\d+\?lineId=\d+/);
		await expect(page.getByTestId('entry-line-highlighted')).toBeVisible();

		// (2) T3 : concordance.
		await page.goto(`/vat?year=${prec}&period=3`);
		await expect(page.getByTestId('vat-concordance-status')).toHaveAttribute('data-status', 'balanced');
		await expect(page.getByTestId('vat-concordance-status')).toContainText('concordent');
		await page.getByTestId('vat-concordance').screenshot({ path: capturePath(testInfo, '02-concordance-equilibree') });

		// (3) T1 : écarts base × taux seulement ; correction 415 et son motif ; part non déductible ;
		//     avertissement de la part non scindée, message détaillé et lien.
		await page.goto(`/vat?year=${prec}&period=1`);
		await expect(page.getByTestId('vat-concordance-status')).toHaveAttribute('data-status', 'amount_deviations_only');
		await page.getByTestId('vat-concordance').screenshot({ path: capturePath(testInfo, '03-concordance-ecarts-base-fois-taux') });
		const groupe = page.getByTestId('vat-form-warning-group-VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT');
		await expect(groupe).toBeVisible();
		await expect(groupe.getByTestId('vat-form-warning-detail')).toContainText('dépasse la part déductible attendue');
		await expect(groupe.locator(`a[href^="/journal-entries/${nonScinde}?lineId="]`)).toBeVisible();
		const nd = page.getByTestId('vat-form-non-deductible');
		await expect(nd).toBeVisible();
		await expect(nd).toContainText('aujourd’hui');
		await capturer(page, testInfo, '04-part-non-deductible-et-avertissement');
		await page.getByTestId('vat-form-box-button-415').click();
		const corrections = page.getByTestId('vat-form-corrections');
		await expect(corrections).toBeVisible();
		await expect(corrections.getByTestId('vat-form-correction-reason')).toHaveText(motif415);
		await page.getByTestId('vat-form-detail').screenshot({ path: capturePath(testInfo, '05-detail-correction-415') });
		const pdf = page.waitForEvent('download');
		await page.getByTestId('vat-form-export-pdf').click();
		const fichierPdf = await pdf;
		expect(fichierPdf.suggestedFilename()).toMatch(/\.pdf$/);
		// Le PDF (sections corrections et part non déductible) rejoint les captures de la recette.
		await fichierPdf.saveAs(capturePath(testInfo, '07-pdf-corrections-part-non-deductible').replace(/\.png$/, '.pdf'));

		// (4) Compte désigné différent du compte de rôle : l'avis, avec ses numéros.
		const ctx2 = await authedApiContext(page);
		try {
			await designer(ctx2, { defaultVatPayableAccountId: autreTvaDue.id });
		} finally {
			await disposeContextSafe(ctx2);
		}
		await page.goto(`/vat?year=${prec}&period=3`);
		const avis = page.getByTestId('vat-concordance-designated-taxDue');
		await expect(avis).toContainText(`n° ${autreTvaDue.number}`);
		await expect(avis).toContainText(`n° ${tvaDue.number}`);
		await expect(page.getByTestId('vat-concordance-designated-link')).toHaveAttribute('href', '/settings/invoicing');
		await page.getByTestId('vat-concordance').screenshot({ path: capturePath(testInfo, '06-avis-comptes-designes') });
	} finally {
		const ctx3 = await authedApiContext(page);
		try {
			await designer(ctx3, avantDesignation);
		} finally {
			await disposeContextSafe(ctx3);
		}
	}

	// (5) Rôle Consultation : la concordance et la part non déductible s'affichent.
	await clearAuthStorage(page);
	const consultation = await createUser(page, 'Consultation');
	await login(page, consultation, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=1`);
	await expect(page.getByTestId('vat-concordance-status')).toBeVisible();
	await expect(page.getByTestId('vat-form-non-deductible')).toBeVisible();
});
