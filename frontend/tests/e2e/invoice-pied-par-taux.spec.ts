/**
 * Story 85-3 (AC-14) — le pied d'une facture neuve, arrondi par taux.
 *
 * Une facture neuve à deux lignes de 4.995 au même taux (8.1 %) : la TVA par taux
 * (9.99 × 8.1 % = 0.80919 → 0.81) diffère de la somme par ligne (0.40 + 0.40). La
 * pièce prend la règle `per_rate` ; son `footer`, le total imprimé sur le PDF (la
 * QR-facture), le reste dû, l'échéancier et la balance âgée disent tous 10.80.
 * Seul un E2E voit la valeur traverser la frontière HTTP jusqu'au papier.
 *
 * Total déjà rond (10.80) : aucun compte d'arrondi requis.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	todayInZurich,
} from './helpers/api-fixtures';
import { contenuDuPdf, tjDe } from './helpers/pdf';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test('une facture neuve arrondit sa TVA par taux, partout le même total', async ({ page }) => {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');

	await ensurePrimaryBankAccountViaApi(page);
	const nom = `Pied ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
	const contactId = await createContactWithAddressViaApi(page, nom);
	const today = todayInZurich();

	const ctx = await authedApiContext(page);
	try {
		const ligne = { description: 'Demi-centime', quantity: '1', unitPrice: '4.995', vatRate: '8.10' };
		const created = await ctx.post('/api/v1/invoices', {
			data: { contactId, date: today, dueDate: today, lines: [ligne, ligne] },
		});
		expect(created.status(), await created.text()).toBe(201);
		const brouillon = await created.json();
		expect(brouillon.vatRounding).toBe('per_rate');
		expect(brouillon.footer.vatByRate).toHaveLength(1);
		expect(Number(brouillon.footer.vatByRate[0].vat)).toBe(0.81);
		expect(Number(brouillon.footer.gross)).toBe(10.8);

		const validated = await ctx.post(`/api/v1/invoices/${brouillon.id}/validate`);
		expect(validated.status(), await validated.text()).toBe(200);
		const facture = await validated.json();
		expect(Number(facture.footer.total)).toBe(10.8);
		expect(Number(facture.totalTtc)).toBe(10.8);

		// Le reste dû (forme scalaire du détail).
		const detail = await (await ctx.get(`/api/v1/invoices/${brouillon.id}`)).json();
		expect(Number(detail.amountDue)).toBe(10.8);
		expect(detail.footer).toEqual(facture.footer);

		// La balance âgée (forme jointe du reste dû).
		const agee = await (await ctx.get('/api/v1/reports/aged-receivables')).json();
		const rangee = agee.rows.find((r: { contactId: number }) => r.contactId === contactId);
		expect(rangee, 'le client figure à la balance âgée').toBeTruthy();
		expect(Number(rangee.total)).toBe(10.8);

		// Le PDF et sa QR-facture : le total imprimé.
		const pdf = await ctx.get(`/api/v1/invoices/${brouillon.id}/pdf`);
		expect(pdf.status(), await pdf.text()).toBe(200);
		const contenu = contenuDuPdf(await pdf.body());
		// Le récapitulatif : la TVA du taux (0.81, non 0.80), puis le total.
		expect(contenu).toContain(tjDe('CHF 0.81'));
		expect(contenu).toContain(tjDe('CHF 10.80'));
		// La QR-facture : le montant seul, écrit deux fois (section de paiement et
		// récépissé) — `tjDe('10.80')` ne reconnaît pas « CHF 10.80 », chaîne distincte.
		expect(contenu.split(tjDe('10.80')).length - 1).toBe(2);
	} finally {
		await disposeContextSafe(ctx);
	}
});
