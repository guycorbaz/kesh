/**
 * Story 41-8 (#235) — les pièces d'une écriture dans une période de TVA déposée, à l'écran : joindre et effacer
 * restent offerts, sur une écriture comptée au décompte comme sur une écriture sans code TVA, et le décompte déposé
 * ne change pas. Le détail de la règle est éprouvé par l'API (`journal_entry_attachments_e2e.rs`).
 *
 * Mise en place par l'API, patron de `vat-return-documents.spec.ts` ; année précédente, aucune date en dur.
 * Fichiers et libellés fictifs.
 */

import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

const PDF = Buffer.from('%PDF-1.4\n1 0 obj<</Type/Catalog>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n');

let decompte = 0;
const ecritures: { cas: string; id: number; gel: string }[] = [];

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Le décompte déposé tel que l'API le rend : son détail, son instantané et son XML. */
async function depose(ctx: APIRequestContext): Promise<string[]> {
	const corps: string[] = [];
	for (const suite of ['', '/lines', '/xml']) {
		const r = await ctx.get(`/api/v1/vat-returns/${decompte}${suite}`);
		expect(r.status(), `décompte${suite}`).toBe(200);
		corps.push(await r.text());
	}
	return corps;
}

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	const page = await browser.newPage();
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const prec = Number(todayInZurich().slice(0, 4)) - 1;
		const k = Date.now().toString().slice(-5);
		const { vente } = await codesDeRecette(ctx);
		const due = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes fictives', accountType: 'Revenue' });
		const banque = await creerCompte(ctx, { number: `12${k}`, name: 'Banque fictive', accountType: 'Asset' });
		const annee = { startDate: `${prec}-01-01`, endDate: `${prec}-12-31` };
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as (typeof annee)[];
		if (!exercices.some((e) => e.startDate <= annee.startDate && annee.endDate <= e.endDate)) {
			const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${prec}`, ...annee } });
			expect(fy.ok(), `exercice : ${await fy.text()}`).toBeTruthy();
		}
		const inscription = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: annee.startDate, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(inscription.ok(), `inscription : ${await inscription.text()}`).toBeTruthy();
		const reglage = await ctx.put(`/api/v1/vat-settings/years/${prec}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(reglage.ok(), `année : ${await reglage.text()}`).toBeTruthy();

		const vat = (role: string) => ({ codeId: vente.id, role, group: 1 });
		const comptee = await saisir(ctx, {
			entryDate: `${prec}-02-10`,
			journal: 'Ventes',
			description: 'Vente comptée',
			lines: [
				{ accountId: banque.id, debit: '1081.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat('base') },
				{ accountId: due.id, debit: '0.00', credit: '81.00', vat: vat('tax') },
			],
		});
		const sansTva = await saisir(ctx, {
			entryDate: `${prec}-02-20`,
			journal: 'OD',
			description: 'Écriture sans code TVA',
			lines: [
				{ accountId: banque.id, debit: '70.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '70.00' },
			],
		});
		decompte = await fileVatReturnViaApi(ctx, prec, 1);
		ecritures.push(
			{ cas: 'comptée', id: comptee, gel: 'VAT_RETURN_FROZEN' },
			{ cas: 'sans code TVA', id: sansTva, gel: 'VAT_PERIOD_FILED' },
		);
	} finally {
		await disposeContextSafe(ctx);
		await page.close();
	}
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test('période de TVA déposée : joindre puis effacer, le décompte ne change pas', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const avant = await depose(ctx);
		for (const { cas, id, gel } of ecritures) {
			const detail = (await (await ctx.get(`/api/v1/journal-entries/${id}`)).json()) as {
				editPermission: { freezes: { code: string }[] };
			};
			expect(detail.editPermission.freezes[0]?.code, `montage, ${cas}`).toBe(gel);

			await page.goto(`/journal-entries/${id}`);
			await expect(page.getByTestId('entry-pieces-none')).toBeVisible();
			await page.getByTestId('entry-pieces-input').setInputFiles({ name: 'recu.pdf', mimeType: 'application/pdf', buffer: PDF });
			const rang = page.getByTestId('entry-pieces-list').locator('li').filter({ hasText: 'recu.pdf' });
			await expect(rang).toBeVisible();
			// La notification de succès vient couvrir *Effacer*, au bas de la fenêtre : un clic appuyé sur le bouton et
			// relâché sur elle n'ouvre rien. Relire la page l'ôte, et prouve que la pièce est au serveur.
			await page.reload();
			await expect(rang).toBeVisible();
			// Aucun gel ne pèse sur les pièces : le bloc n'annonce pas de refus.
			await expect(page.getByTestId('entry-pieces-delete-refused')).toHaveCount(0);

			await rang.locator('[data-testid^="entry-pieces-delete-entryDocument-"]').click();
			await page.getByTestId('entry-piece-delete-confirm').click();
			await expect(page.getByTestId('entry-pieces-none')).toBeVisible();
		}
		expect(await depose(ctx)).toEqual(avant);
	} finally {
		await disposeContextSafe(ctx);
	}
});
