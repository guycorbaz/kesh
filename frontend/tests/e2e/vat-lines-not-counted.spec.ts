import path from 'node:path';
import AxeBuilder from '@axe-core/playwright';
import { test, expect, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import {
	codesDeRecette,
	compteDeRole,
	creerActiviteAvecTaux,
	creerCompte,
	poserTauxNet,
	reglerAnneeSimple,
	saisir,
} from './helpers/vat-form-fixtures';

/**
 * Story 86-9 — une ligne que la méthode de l'année ne compte pas, de la saisie au dépôt.
 *
 * L'année précédente est réglée en méthode effective, un achat y est saisi avec son impôt préalable, puis l'année
 * passe en TDFN (aucun décompte déposé) :
 *
 * 1. la saisie d'une diminution au chiffre 235 sans activité avertit (`VAT_LINE_NOT_SERVED_BY_METHOD`) ;
 * 2. le formulaire dit la raison et le geste, et refuse le dépôt ;
 * 3. l'exercice clos, Kesh ne permet plus de corriger : le PDF imprime les lignes, le fichier XML et le dépôt
 *    demandent une confirmation chiffrée, puis la version déposée montre les lignes confirmées.
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de sortie du test. Aucun
 * nettoyage : un décompte déposé retient l'année ; le préréglage de la spec suivante remet la base à zéro.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

async function capturer(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	await page.screenshot({
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
		fullPage: true,
	});
}

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test('une ligne non comptée : avertie à la saisie, geste au formulaire, confirmée au dépôt d’un exercice clos', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const annee = Number(todayInZurich().slice(0, 4)) - 1;
	const k = Date.now().toString().slice(-5);
	let exercice = 0;
	let produit = '';
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		const { achat } = await codesDeRecette(ctx);
		const lister = async () =>
			(await (await ctx.get('/api/v1/fiscal-years')).json()) as { id: number; startDate: string; endDate: string }[];
		const couvre = (e: { startDate: string; endDate: string }) =>
			e.startDate <= `${annee}-01-01` && `${annee}-12-31` <= e.endDate;
		if (!(await lister()).some(couvre)) {
			const fy = await ctx.post('/api/v1/fiscal-years', {
				data: { name: `Exercice ${annee}`, startDate: `${annee}-01-01`, endDate: `${annee}-12-31` },
			});
			expect(fy.ok(), `exercice ${annee} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
		exercice = (await lister()).find(couvre)!.id;
		const ins = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${annee}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(ins.ok(), `inscription : ${ins.status()} ${await ins.text()}`).toBeTruthy();
		const eff = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(eff.ok(), `année ${annee} effective : ${eff.status()} ${await eff.text()}`).toBeTruthy();
		const impot = await compteDeRole(ctx, 'VatRecoverable', { number: `117${k}`, name: 'Impôt préalable', accountType: 'Asset' });
		const charge = await creerCompte(ctx, { number: `65${k}`, name: 'Fournitures', accountType: 'Expense' });
		const banque = await creerCompte(ctx, { number: `10${k}`, name: 'Banque de recette', accountType: 'Asset' });
		await saisir(ctx, {
			entryDate: `${annee}-03-10`,
			journal: 'Achats',
			description: 'Achat de fournitures',
			lines: [
				{ accountId: charge.id, debit: '100.00', credit: '0.00', vat: { codeId: achat.id, role: 'base', group: 1 } },
				{ accountId: impot.id, debit: '8.10', credit: '0.00', vat: { codeId: achat.id, role: 'tax', group: 1 } },
				{ accountId: banque.id, debit: '0.00', credit: '108.10' },
			],
		});
		await reglerAnneeSimple(ctx, annee, 'net_tax_rate', 'half_yearly');
		const act = await creerActiviteAvecTaux(ctx, {
			numero: String((Date.now() % 80000) + 10000),
			label: `Conseil ${k}`,
			year: annee,
			method: 'net_tax_rate',
			rate: null,
		});
		await poserTauxNet(ctx, act.id, annee, 'net_tax_rate', '6.20', true);
		const ventes = await creerCompte(ctx, { number: `36${k}`, name: 'Prestations', accountType: 'Revenue' });
		await saisir(ctx, {
			entryDate: `${annee}-04-20`,
			journal: 'Ventes',
			description: 'Mandat de conseil',
			lines: [
				{ accountId: banque.id, debit: '1000.00', credit: '0.00' },
				{ accountId: ventes.id, debit: '0.00', credit: '1000.00', vat: { codeId: act.code, role: 'base', group: 1 } },
			],
		});
		// Une diminution au chiffre 235 sans activité, valide en TDFN : le code par défaut d'un compte de produit.
		const dim = await ctx.post('/api/v1/vat-codes', {
			data: {
				code: `D${k}`,
				label: 'Rabais accordés',
				kind: 'sale',
				formBox: 235,
				rateCategory: 'normal',
				methods: ['net_tax_rate'],
				deductiblePct: '100.00',
				active: true,
				equivalences: [],
				activityId: null,
			},
		});
		expect(dim.ok(), `code de diminution : ${dim.status()} ${await dim.text()}`).toBeTruthy();
		const rabais = await creerCompte(ctx, {
			number: `38${k}`,
			name: 'Rabais accordés',
			accountType: 'Revenue',
			defaultVatCodeId: ((await dim.json()) as { id: number }).id,
		});
		produit = rabais.number;
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. La saisie avertit, dans les mots de l'écran, et l'écriture s'enregistre.
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await page.fill('#entry-date', `${annee}-05-15`);
	const champs = page
		.getByTestId('journal-entry-fields')
		.locator('table input[aria-autocomplete="list"]:not([role="combobox"])');
	await champs.nth(0).fill(produit);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${produit}`) }).first().click();
	await page.getByTestId('journal-entry-line-debit-0').fill('54.05');
	await champs.nth(1).fill('1100');
	await page.getByRole('listbox').getByRole('option', { name: /^1100/ }).first().click();
	await page.getByTestId('journal-entry-line-credit-1').fill('54.05');
	await page.fill('#entry-description', 'Rabais accordé après coup');
	const reponse = page.waitForResponse(
		(r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries'),
	);
	await page.getByTestId('journal-entry-submit').click();
	const r = await reponse;
	expect(r.status(), await r.text()).toBe(201);
	const toast = page.locator('[data-sonner-toast]').filter({ hasText: 'Cette diminution de la contre-prestation' });
	await expect(toast).toContainText('Donnez-lui le code de son activité');
	await expect(toast).not.toContainText('VAT_LINE_NOT_SERVED_BY_METHOD');
	await capturer(page, testInfo, '01-saisie-diminution-sans-activite');

	// 2. Le formulaire : ce qu'est chaque ligne, le geste de modification, et le dépôt refusé.
	await page.goto(`/vat?year=${annee}&period=1`);
	const groupe = page.getByTestId('vat-form-warning-group-VAT_FORM_LINE_NOT_SERVED_BY_METHOD');
	await expect(groupe).toContainText('Cette ligne d’impôt préalable ne se compte pas');
	await expect(groupe).toContainText('Cette diminution de la contre-prestation n’a pas d’activité');
	await expect(groupe).toContainText('Modifiez l’écriture');
	await expect(page.getByTestId('vat-returns-prepare')).toBeDisabled();
	await capturer(page, testInfo, '02-formulaire-geste-et-depot-refuse');

	// 3. L'exercice clos : plus aucun geste, le dépôt se confirme.
	const ctx3 = await authedApiContext(page);
	try {
		const clos = await ctx3.post(`/api/v1/fiscal-years/${exercice}/close`);
		expect(clos.ok(), `clôture : ${clos.status()} ${await clos.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx3);
	}
	await page.goto(`/vat?year=${annee}&period=1`);
	await expect(groupe).toContainText('En l’état, Kesh ne permet pas de corriger cette ligne.');
	await expect(groupe).toContainText('L’exercice de l’écriture, ou un exercice postérieur, est clos.');
	await expect(groupe).toContainText('Sans elle, le chiffre d’affaires déclaré ne sera pas réduit de 54.05 CHF.');
	await expect(groupe).not.toContainText('Modifiez l’écriture');
	await capturer(page, testInfo, '03-formulaire-exercice-clos');

	// La concordance nomme la ligne d'impôt préalable par l'avertissement qui se confirme, sans le dire bloquant.
	const ecart = page.getByTestId('vat-concordance').getByTestId('vat-concordance-kind').first();
	await expect(ecart).toContainText('ligne nommée par un avertissement du formulaire');
	await expect(ecart).not.toContainText('bloquant');
	await ecart.scrollIntoViewIfNeeded();
	await page.getByTestId('vat-concordance').screenshot({
		path: process.env.KESH_E2E_CAPTURES_DIR
			? path.join(process.env.KESH_E2E_CAPTURES_DIR, '08-concordance-ligne-a-confirmer.png')
			: testInfo.outputPath('08-concordance-ligne-a-confirmer.png'),
	});

	// Le PDF de la période, gardé à côté des captures : ses lignes non comptées se contrôlent au rendu.
	const attendPdf = page.waitForEvent('download');
	await page.getByTestId('vat-form-export-pdf').click();
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	const pdf = dossier ? path.join(dossier, '06-pdf-de-la-periode.pdf') : testInfo.outputPath('periode.pdf');
	await (await attendPdf).saveAs(pdf);

	// Le fichier XML de la période : la même confirmation, chiffrée, avant de produire le fichier.
	await page.getByTestId('vat-form-export-xml').click();
	const panneau = page.getByTestId('vat-form-xml-lines-not-counted');
	await expect(panneau.getByTestId('vat-returns-line-not-counted')).toHaveCount(2);
	await expect(panneau.getByTestId('vat-returns-lines-not-counted-total')).toHaveText(
		'Sans ces lignes, le chiffre d’affaires déclaré ne sera pas réduit de 54.05 CHF, TVA comprise.',
	);
	const produire = page.getByTestId('vat-form-xml-lines-not-counted-submit');
	await expect(produire).toBeDisabled();
	await capturer(page, testInfo, '07-xml-confirmation-des-lignes');
	const attendXml = page.waitForEvent('download');
	await page.getByTestId('vat-form-xml-lines-not-counted-ack').check();
	await produire.click();
	expect((await attendXml).suggestedFilename()).toMatch(/\.xml$/);
	await expect(panneau).toBeHidden();
	await page.getByTestId('vat-returns-prepare').click();
	await expect(page.getByTestId('vat-returns-draft')).toBeVisible();
	await page.getByTestId('vat-returns-file').click();
	await page.getByTestId('vat-returns-file-confirm-button').click();
	const etape = page.getByTestId('vat-returns-lines-not-counted');
	await expect(etape).toBeVisible();
	await expect(etape.getByTestId('vat-returns-line-not-counted')).toHaveCount(2);
	await expect(etape).toContainText('8.10');
	await expect(etape.getByTestId('vat-returns-lines-not-counted-total')).toHaveText(
		'Sans ces lignes, le chiffre d’affaires déclaré ne sera pas réduit de 54.05 CHF, TVA comprise.',
	);
	const envoyer = page.getByTestId('vat-returns-lines-not-counted-submit');
	await expect(envoyer).toBeDisabled();
	const axe = await new AxeBuilder({ page })
		.withTags(['wcag2a', 'wcag2aa'])
		.include('[data-testid="vat-returns-file-dialog"]')
		.analyze();
	expect(axe.violations.map((v) => v.id)).toEqual([]);
	await capturer(page, testInfo, '04-depot-confirmation-des-lignes');
	await page.getByTestId('vat-returns-lines-not-counted-ack').check();
	await envoyer.click();
	await expect(etape).toBeHidden();
	const plusTard = page.getByTestId('vat-returns-lock-skip');
	if (await plusTard.isVisible()) await plusTard.click();
	else await page.getByTestId('vat-returns-file-close').click();

	const gardees = page.getByTestId('vat-returns-filed-lines-not-counted');
	await expect(gardees.getByTestId('vat-returns-line-not-counted')).toHaveCount(2);
	await expect(gardees).toContainText('ne sera pas réduit de 54.05 CHF, TVA comprise.');
	await expect(gardees).toContainText('Cette ligne d’impôt préalable ne se compte pas');
	await capturer(page, testInfo, '05-version-deposee-lignes-confirmees');
});
