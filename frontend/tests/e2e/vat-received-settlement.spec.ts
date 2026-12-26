import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type CodeTva, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 87-2a (AC-20) — le règlement d'une facture en contre-prestations reçues, côté écran.
 *
 * Montage par l'API (patron de `diminutions-codees.spec.ts`) : jeu suisse installé, codes retrouvés
 * par genre et chiffre (jamais par leur nom), compte de TVA due au rôle `VatPayable` désigné, compte
 * de TVA différée au rôle `VatPayableDeferred`, inscription et année du jour en méthode effective
 * **selon les contre-prestations reçues**, facture codée (un code imposé, une exportation) validée.
 *
 * 1. Le détail de l'écriture d'un règlement partiel : le transfert (`tax_deferred` → `tax`, base
 *    déclarée) et le reclassement de la base d'exportation, à la fin de l'écriture.
 * 2. Le refus `VAT_DEFERRED_BALANCE_INCONSISTENT` dans le dialogue de règlement : le compte différé
 *    a perdu son rôle depuis la validation ; le message du serveur nomme le code.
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
				data: { ...actuels, defaultVatPayableAccountId: reglagesAvant.defaultVatPayableAccountId ?? null },
			});
			expect(put.ok(), `restauration des réglages : ${put.status()}`).toBeTruthy();
			reglagesAvant = null;
		}
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

interface Montage {
	vente: CodeTva;
	exportation: CodeTva;
	produit: Compte;
	differe: Compte;
	client: number;
}

async function monter(ctx: APIRequestContext, k: string): Promise<Montage> {
	await retirerInscriptions(ctx);
	const { vente } = await codesDeRecette(ctx);
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const differe = await compteDeRole(ctx, 'VatPayableDeferred', {
		number: '2205',
		name: 'TVA due sur créances ouvertes',
		accountType: 'Liability',
	});
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	reglagesAvant = reglages;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: { ...reglages, defaultVatPayableAccountId: tvaDue.id },
	});
	expect(put.ok(), `réglages : ${put.status()} ${await put.text()}`).toBeTruthy();
	const produit = await creerCompte(ctx, { number: `36${k}`, name: 'Prestations', accountType: 'Revenue' });
	const annee = Number(todayInZurich().slice(0, 4));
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
		data: {
			contactType: 'Entreprise',
			name: `Atelier Brunner ${k}`,
			isClient: true,
			isSupplier: false,
			addressStructured: { street: 'Marktgasse', building: '28', postalCode: '9400', city: 'Rorschach', country: 'CH' },
		},
	});
	expect(c.ok(), `contact : ${c.status()}`).toBeTruthy();
	const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as CodeTva[];
	const exportation = codes.find(
		(x) => x.active && (x.jurisdiction ?? 'CH') === 'CH' && x.kind === 'sale' && x.formBox === 220 && x.rateCategory === null,
	)!;
	expect(exportation, 'code d’exportation retrouvé par genre et chiffre').toBeTruthy();
	return { vente, exportation, produit, differe, client: ((await c.json()) as { id: number }).id };
}

/** Une facture codée (100.— à 8,1 %, 50.— d'exportation) validée en reçu ; rend son identifiant. */
async function factureRecue(ctx: APIRequestContext, m: Montage): Promise<number> {
	const today = todayInZurich();
	const cr = await ctx.post('/api/v1/invoices', {
		data: {
			contactId: m.client,
			date: today,
			dueDate: today,
			lines: [
				{
					description: 'Révision annuelle',
					quantity: '1',
					unitPrice: '100.00',
					vatRate: '8.1',
					vatCodeId: m.vente.id,
					revenueAccountId: m.produit.id,
				},
				{
					description: 'Livraison à l’étranger',
					quantity: '1',
					unitPrice: '50.00',
					vatRate: '0',
					vatCodeId: m.exportation.id,
					revenueAccountId: m.produit.id,
				},
			],
		},
	});
	expect(cr.ok(), `facture : ${cr.status()} ${await cr.text()}`).toBeTruthy();
	const id = ((await cr.json()) as { id: number }).id;
	const v = await ctx.post(`/api/v1/invoices/${id}/validate`, { data: {} });
	expect(v.ok(), `validation : ${v.status()} ${await v.text()}`).toBeTruthy();
	return id;
}

/** Le rôle d'un compte, changé par l'API. */
async function changerRole(ctx: APIRequestContext, id: number, role: string | null): Promise<void> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & {
		name: string;
		accountType: string;
		postable: boolean;
		version: number;
	})[];
	const a = plan.find((x) => x.id === id)!;
	const r = await ctx.put(`/api/v1/accounts/${id}`, {
		data: { name: a.name, accountType: a.accountType, role, postable: a.postable, version: a.version },
	});
	expect(r.ok(), `rôle du compte : ${r.status()} ${await r.text()}`).toBeTruthy();
}

test('règlement partiel en reçu : le détail de l’écriture montre le transfert et le reclassement', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let entree: number;
	try {
		const m = await monter(ctx, '71');
		const id = await factureRecue(ctx, m);
		const inv = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { version: number };
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		const caisse = plan.find((a) => a.number === '1000')!;
		const s = await ctx.post(`/api/v1/invoices/${id}/settlements`, {
			data: {
				settlementType: 'internal_account',
				accountId: caisse.id,
				amount: '79.05',
				settledOn: todayInZurich(),
				version: inv.version,
			},
		});
		expect(s.ok(), `règlement : ${s.status()} ${await s.text()}`).toBeTruthy();
		entree = ((await s.json()) as { journalEntryId: number }).journalEntryId;
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/journal-entries/${entree}`);
	await expect(page.getByText('2205').first()).toBeVisible();
	await expect(page.getByText('2200').first()).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '01-ecriture-reglement-recu'), fullPage: true });
});

test('différé incohérent : le dialogue de règlement affiche le refus du serveur, qui nomme le code', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id: number;
	let differe: number;
	let code: string;
	try {
		const m = await monter(ctx, '72');
		code = m.vente.code;
		id = await factureRecue(ctx, m);
		differe = m.differe.id;
		// Le compte différé perd son rôle depuis la validation : le reste n'est plus du côté de
		// la vente (`wrong_side`).
		await changerRole(ctx, differe, null);
	} finally {
		await disposeContextSafe(ctx);
	}
	try {
		await page.goto(`/invoices/${id}`);
		await page.getByTestId('settle-open').click();
		await page.locator('#settle-amount').fill('10.00');
		await page.getByTestId('settle-type').selectOption('internal_account');
		await page.getByTestId('settle-account').selectOption({ index: 1 });
		await page.getByTestId('settle-confirm').click();
		// Le message du serveur s'affiche dans le dialogue (et dans la notification).
		// Il nomme le code de la ligne, le rôle perdu et le geste qui le rend.
		const refus = page.getByTestId('settle-error');
		expect(code, 'code lisible de la vente').toBeTruthy();
		await expect(refus).toContainText(`(code ${code})`);
		await expect(refus).toContainText('n\'a plus le rôle « TVA due sur créances ouvertes »');
		await expect(refus).toContainText('Rendez ce rôle au compte dans le Plan comptable');
		await page.screenshot({ path: capturePath(testInfo, '02-refus-differe-incoherent'), fullPage: true });
	} finally {
		const ctx2 = await authedApiContext(page);
		try {
			await changerRole(ctx2, differe, 'VatPayableDeferred');
		} finally {
			await disposeContextSafe(ctx2);
		}
	}
});
