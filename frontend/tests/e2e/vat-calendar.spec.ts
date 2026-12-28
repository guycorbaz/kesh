import path from 'node:path';
import { test, expect, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

/**
 * Story 87-4 (T-40, AC-13, AC-14, AC-20) — l'écran *Mensuel → Échéancier TVA* : l'entrée de menu
 * mène à la page ; une année trimestrielle passée avec un décompte déposé (la ligne T1 dit « Déposé »,
 * son paiement en retard, le lien de la période ouvre le décompte) ; le changement d'année par le
 * sélecteur (adresse mise à jour) ; un rectificatif sans changement (« Rien à payer ») ; une année
 * annuelle et ses trois acomptes légaux ; une année non inscrite au-delà du seuil de libération.
 *
 * **Indépendante de la date du jour** (revue de code P1, M7 ; P2, N1) : seules des années passées
 * sont déposées (Y−1 et Y−2), si bien qu'aucune période n'est en cours. Toutes les échéances ne sont
 * pas passées pour autant : celle du T4 de Y−1 tombe le 01.03 de Y (29.02 en année bissextile) ; la
 * spec n'asserte donc le retard que des T2 et T3 de Y−1 (échéances au 29.08 et au 29.11 de Y−1), et
 * du T4 seulement qu'il n'est ni déposé ni à venir.
 * Préréglage `with-company-no-fy` : les exercices sont créés année par année, pour que les délais de
 * correction ne tombent pas dans une année non réglée (aucune notice de la base de test sur les
 * captures, M6). Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company-no-fy');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function capturer(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test('échéancier TVA : menu, période déposée, lien, sélecteur d’année, acomptes, seuil, rectificatif', async ({ page }, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const annee = Number(todayInZurich().slice(0, 4));
	const prec = annee - 1;
	const rect = annee - 2;
	const avant = annee - 3;
	const libre = annee - 4;
	const k = Date.now().toString().slice(-5);

	const ctx = await authedApiContext(page);
	try {
		const { vente } = await codesDeRecette(ctx);
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const produit = await creerCompte(ctx, { number: `39${k}`, name: 'Ventes de services', accountType: 'Revenue' });
		const tresorerie = await creerCompte(ctx, { number: `11${k}`, name: 'Banque', accountType: 'Asset' });
		for (const y of [libre, avant, rect, prec]) {
			const fy = await ctx.post('/api/v1/fiscal-years', {
				data: { name: `Exercice ${y}`, startDate: `${y}-01-01`, endDate: `${y}-12-31` },
			});
			expect(fy.ok(), `exercice ${y} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
		// L'année non inscrite : des produits sans code au-delà du seuil de libération.
		await saisir(ctx, {
			entryDate: `${libre}-06-10`,
			journal: 'OD',
			description: 'Produits de l’année',
			lines: [
				{ accountId: tresorerie.id, debit: '120000.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '120000.00' },
			],
		});
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${avant}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const [y, periodicity] of [
			[avant, 'yearly'],
			[rect, 'quarterly'],
			[prec, 'quarterly'],
			[annee, 'quarterly'],
		] as const) {
			const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity, consideration: 'agreed', reason: 'Recette E2E' },
			});
			expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
		}
		const vat = (codeId: number, role: string) => ({ codeId, role, group: 1 });
		for (const y of [rect, prec]) {
			await saisir(ctx, {
				entryDate: `${y}-02-10`,
				journal: 'Ventes',
				description: 'Vente de services',
				lines: [
					{ accountId: tresorerie.id, debit: '1081.00', credit: '0.00' },
					{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat(vente.id, 'base') },
					{ accountId: tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(vente.id, 'tax') },
				],
			});
			await fileVatReturnViaApi(ctx, y, 1);
		}
		// Un rectificatif sans changement du T1 de l'année Y−2 : rien à payer.
		const liste = (await (await ctx.get(`/api/v1/vat-returns?year=${rect}`)).json()) as {
			periods: { number: number; filing: { currentReturnId: number } }[];
		};
		const id = liste.periods.find((p) => p.number === 1)!.filing.currentReturnId;
		const lu = (await (await ctx.get(`/api/v1/vat-returns/${id}`)).json()) as { version: number };
		const ro = await ctx.post(`/api/v1/vat-returns/${id}/reopen`, { data: { version: lu.version, motif: 'Vérification' } });
		expect(ro.ok(), `réouverture : ${ro.status()} ${await ro.text()}`).toBeTruthy();
		const co = await ctx.post(`/api/v1/vat-returns/${id}/corrections`, {
			data: { version: ((await ro.json()) as { version: number }).version },
		});
		expect(co.status(), `rectificatif : ${await co.text()}`).toBe(201);
		const rc = (await co.json()) as { id: number; version: number };
		const fi = await ctx.post(`/api/v1/vat-returns/${rc.id}/file`, { data: { version: rc.version, acknowledgeStale: true } });
		expect(fi.ok(), `dépôt du rectificatif : ${fi.status()} ${await fi.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}

	// L'entrée de menu mène à la page (année du jour).
	const nav = page.locator('nav[aria-label="Navigation principale"]');
	const mensuel = nav.locator('[data-testid="nav-group-mensuel-toggle"]');
	if ((await mensuel.getAttribute('aria-expanded')) !== 'true') await mensuel.click();
	await nav.getByTestId('nav-link-vat-calendar').click();
	await expect(page).toHaveURL(/\/vat\/calendar$/);
	await expect(page.getByTestId('vat-calendar-year-select')).toBeVisible();
	await expect(page.getByTestId('vat-calendar-today')).toBeVisible();

	// Changement d'année par le sélecteur : l'adresse suit. Année Y−1 : T1 déposé, paiement en retard.
	const ligne = (n: number) => page.locator(`[data-testid="vat-calendar-period"][data-period="${n}"]`);
	await page.getByTestId('vat-calendar-year-select').selectOption(String(prec));
	await expect(page).toHaveURL(new RegExp(`/vat/calendar\\?year=${prec}$`));
	await expect(ligne(1)).toHaveAttribute('data-deadline-status', 'filed');
	await expect(ligne(1).getByTestId('vat-calendar-deadline-status')).toHaveText('Déposé');
	await expect(ligne(1)).toHaveAttribute('data-payment-status', 'overdue');
	await expect(ligne(1).getByTestId('vat-calendar-payment-interest')).toBeVisible();
	for (const n of [2, 3]) await expect(ligne(n)).toHaveAttribute('data-deadline-status', 'overdue');
	await expect(ligne(4)).toHaveAttribute('data-deadline-status', /^(to_file|overdue)$/);
	// Aucune périodicité supposée : les exercices sont annuels et l'année suivante est réglée. Les
	// avis attendus : l'échéance à 60 jours, et la baisse sous le seuil (année terminée, 1'000 CHF).
	await expect(page.locator('[data-testid="vat-calendar-notice"][data-code="VAT_CALENDAR_PERIODICITY_ASSUMED"]')).toHaveCount(0);
	await expect(page.locator('[data-testid="vat-calendar-notice"][data-code="VAT_CALENDAR_BELOW_THRESHOLD"]')).toHaveCount(1);
	await expect(page.locator('[data-testid="vat-calendar-notice"][data-code="VAT_CALENDAR_DUE_DATE_UNCONFIRMED"]')).toHaveCount(1);
	await capturer(page, testInfo, '87-4-a-trimestrielle');
	await ligne(1).screenshot({ path: capturePath(testInfo, '87-4-d-paiement-en-retard') });

	// Le lien de la période ouvre le décompte.
	await ligne(1).getByTestId('vat-calendar-period-link').click();
	await expect(page).toHaveURL(new RegExp(`/vat\\?year=${prec}&period=1$`));

	// Année Y−2 : le rectificatif sans changement, « Rien à payer ».
	await page.goto(`/vat/calendar?year=${rect}`);
	await expect(ligne(1)).toHaveAttribute('data-payment-status', 'nothing_due');
	await expect(ligne(1).getByTestId('vat-calendar-payment-status')).toHaveText('Rien à payer');
	await capturer(page, testInfo, '87-4-e-rectificatif-rien-a-payer');

	// Année annuelle : trois acomptes légaux.
	await page.goto(`/vat/calendar?year=${avant}`);
	const acomptes = page.getByTestId('vat-calendar-instalments');
	await expect(acomptes).toHaveAttribute('data-source', 'legal');
	await expect(acomptes.getByTestId('vat-calendar-instalment')).toHaveCount(3);
	await expect(acomptes.getByTestId('vat-calendar-instalments-legal')).toBeVisible();
	await capturer(page, testInfo, '87-4-b-annuelle-acomptes');

	// Année non inscrite : la phrase propre et l'avis du seuil atteint, sans délai de correction.
	await page.goto(`/vat/calendar?year=${libre}`);
	await expect(page.getByTestId('vat-calendar-not-registered')).toBeVisible();
	await expect(page.getByTestId('vat-calendar-corrections')).toHaveCount(0);
	await expect(page.locator('[data-testid="vat-calendar-notice"][data-code="VAT_CALENDAR_THRESHOLD_REACHED"]')).toBeVisible();
	await capturer(page, testInfo, '87-4-c-non-reglee-seuil');
});
