import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 87-2b (AC-9, AC-17) — le paiement d'une facture fournisseur en contre-prestations reçues,
 * côté écran.
 *
 * Montage par l'API (patron de `vat-received-settlement.spec.ts`) : jeu suisse installé, code
 * d'achat retrouvé par genre et chiffre (jamais par son nom), compte d'impôt préalable au rôle
 * `VatRecoverable` désigné, compte différé au rôle `VatRecoverableDeferred`, inscription et année du
 * jour en méthode effective **selon les contre-prestations reçues** ; facture fournisseur codée
 * (100.— à 8,1 %) validée puis payée depuis la fiche.
 *
 * 1. La fiche de la facture payée : le bouton « Annuler la facture » est remplacé par le motif
 *    `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (annuler d'abord le paiement).
 * 2. Le détail de l'écriture de paiement : les lignes du transfert (compte différé, compte d'impôt
 *    préalable), à la fin de l'écriture.
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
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

/** Les réglages de facturation d'avant le cas, restaurés à la fin. */
let reglagesAvant: Record<string, unknown> | null = null;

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
					defaultPayableAccountId: reglagesAvant.defaultPayableAccountId ?? null,
					defaultVatRecoverableAccountId: reglagesAvant.defaultVatRecoverableAccountId ?? null,
				},
			});
			expect(put.ok(), `restauration des réglages : ${put.status()}`).toBeTruthy();
			reglagesAvant = null;
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

/** Monte le cas et rend `(facture, écriture de paiement)`. */
interface Montage {
	id: number;
	paiement: number;
	impotPrealable: string;
	differe: string;
}

async function factureRecuePayee(ctx: APIRequestContext): Promise<Montage> {
	await retirerInscriptions(ctx);
	const { achat } = await codesDeRecette(ctx);
	const impotPrealable = await compteDeRole(ctx, 'VatRecoverable', {
		number: '1170',
		name: 'Impôt préalable',
		accountType: 'Asset',
	});
	const differe = await compteDeRole(ctx, 'VatRecoverableDeferred', {
		number: '1175',
		name: 'Impôt préalable sur dettes ouvertes',
		accountType: 'Asset',
	});
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { accountType: string })[];
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	reglagesAvant = reglages;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: {
			...reglages,
			defaultPayableAccountId: reglages.defaultPayableAccountId ?? plan.find((a) => a.number === '2000')!.id,
			defaultVatRecoverableAccountId: impotPrealable.id,
		},
	});
	expect(put.ok(), `réglages : ${put.status()} ${await put.text()}`).toBeTruthy();
	const today = todayInZurich();
	const annee = Number(today.slice(0, 4));
	const r = await ctx.post('/api/v1/vat-settings/registrations', {
		data: { registeredFrom: `${annee - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
	});
	expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	const y = await ctx.put(`/api/v1/vat-settings/years/${annee}`, {
		data: {
			method: 'effective',
			periodicity: 'quarterly',
			consideration: 'received',
			receivedAuthorizedOn: `${annee - 1}-12-01`,
			afcReference: 'Décision fictive',
		},
	});
	expect(y.ok(), `année : ${y.status()} ${await y.text()}`).toBeTruthy();
	const c = await ctx.post('/api/v1/contacts', {
		data: { contactType: 'Entreprise', name: 'Fournitures Keller SA', isClient: false, isSupplier: true },
	});
	expect(c.ok(), `contact : ${c.status()}`).toBeTruthy();
	const charge =
		plan.find((a) => a.accountType === 'Expense' && a.number === '4792') ??
		(await creerCompte(ctx, { number: '4792', name: 'Fournitures de bureau', accountType: 'Expense' }));
	const caisse = plan.find((a) => a.number === '1000')!;
	expect(caisse, 'compte de caisse').toBeTruthy();
	const cr = await ctx.post('/api/v1/supplier-invoices', {
		data: {
			contactId: ((await c.json()) as { id: number }).id,
			supplierInvoiceNumber: `R-87-2b-${Date.now()}`,
			invoiceDate: today,
			dueDate: null,
			lines: [
				{
					description: 'Fournitures de bureau',
					quantity: '1',
					unitPrice: '100.00',
					vatRate: '8.1',
					expenseAccountId: charge.id,
					vatCodeId: achat.id,
				},
			],
		},
	});
	expect(cr.ok(), `facture : ${cr.status()} ${await cr.text()}`).toBeTruthy();
	const brouillon = (await cr.json()) as { id: number; version: number };
	const v = await ctx.post(`/api/v1/supplier-invoices/${brouillon.id}/validate`, {
		data: { version: brouillon.version },
	});
	expect(v.ok(), `validation : ${v.status()} ${await v.text()}`).toBeTruthy();
	const p = await ctx.post(`/api/v1/supplier-invoices/${brouillon.id}/pay`, {
		data: { settlementType: 'internal_account', accountId: caisse.id, paymentDate: today },
	});
	expect(p.ok(), `paiement : ${p.status()} ${await p.text()}`).toBeTruthy();
	const vue = (await (await ctx.get(`/api/v1/supplier-invoices/${brouillon.id}`)).json()) as {
		settlementJournalEntryId: number;
		cancelBlockedBy: string | null;
	};
	expect(vue.cancelBlockedBy).toBe('SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER');
	return {
		id: brouillon.id,
		paiement: vue.settlementJournalEntryId,
		impotPrealable: impotPrealable.number,
		differe: differe.number,
	};
}

test('facture fournisseur payée en reçu : le motif remplace l’annulation, l’écriture montre le transfert', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let montage: Montage;
	try {
		montage = await factureRecuePayee(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/supplier-invoices/${montage.id}`);
	const motif = page.getByTestId('supplier-invoice-cancel-blocked');
	await expect(motif).toContainText("Cette facture payée porte de l'impôt préalable déduit par son paiement");
	await expect(page.getByTestId('supplier-invoice-cancel')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '01-facture-payee-recu-motif'), fullPage: true });
	await page.goto(`/journal-entries/${montage.paiement}`);
	await expect(page.getByText(montage.differe).first()).toBeVisible();
	await expect(page.getByText(montage.impotPrealable).first()).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '02-ecriture-paiement-transfert'), fullPage: true });
});
