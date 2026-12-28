/**
 * Story 55-3b (#1607), partagées en 115-2a (#1713) — une facture client validée par l'API, et son PDF figé.
 * Un compte bancaire principal est requis pour figer (`wiredBankAccountViaApi`).
 */
import { expect, type APIRequestContext } from '@playwright/test';
import { todayInZurich } from './api-fixtures';

export type Facture = { id: number; number: string; total: string; journalEntryId: number };

/** Une facture client validée, sans TVA, à un prix unique ; rend son écriture de vente. */
export async function factureValidee(ctx: APIRequestContext, contactId: number, unitPrice: string): Promise<Facture> {
	const date = todayInZurich();
	const created = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: date,
			paymentTerms: '30 jours net',
			lines: [{ description: 'Prestation fictive', quantity: '1', unitPrice, vatRate: '0.00' }],
		},
	});
	expect(created.ok(), `facture : ${created.status()} ${await created.text()}`).toBeTruthy();
	const { id } = (await created.json()) as { id: number };
	const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
	expect(validated.ok(), `validation : ${validated.status()} ${await validated.text()}`).toBeTruthy();
	const fiche = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as {
		invoiceNumber: string;
		amountDue: string;
		journalEntryId: number;
	};
	return { id, number: fiche.invoiceNumber, total: fiche.amountDue, journalEntryId: fiche.journalEntryId };
}

/** Le geste de la fiche : le premier téléchargement fige le PDF. */
export async function figer(ctx: APIRequestContext, invoiceId: number): Promise<void> {
	const res = await ctx.get(`/api/v1/invoices/${invoiceId}/pdf`);
	expect(res.status(), `PDF de la facture ${invoiceId} : ${res.status() === 200 ? '' : await res.text()}`).toBe(200);
}

/**
 * Prix unique en francs, multiple de 5 centimes (sans quoi la validation exige un compte d'arrondi, que le
 * seed ne désigne pas) ; `decalage` en centimes, multiple de 5.
 */
export function prixUnique(decalage = 0): string {
	return ((10000 + 5 * (Date.now() % 4000) + decalage) / 100).toFixed(2);
}
