import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';
import { codesDeRecette, compteDeRole, creerCompte, type CodeTva, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 87-1b (AC-1 à AC-8, AC-12) — les écrans du mode « contre-prestations reçues », sur un
 * parcours réel, l'année courante (jour de Zurich) réglée en reçu et la précédente en convenu.
 *
 * 1. Aucun compte ne porte les rôles différés : le bloc *Comptes différés* de *Paramètres → TVA*
 *    avertit pour les deux rôles ; le panneau d'année en reçu montre la variante compacte.
 * 2. Une facture brouillon de l'année porte la mention ; une facture de l'année précédente
 *    (convenu), aucune. Sa validation est refusée (`VAT_DEFERRED_ACCOUNT_MISSING`) avec les liens.
 * 3. Un compte reçoit le rôle de la TVA due : l'avertissement de ce rôle disparaît, l'autre reste.
 *    La facture se valide ; le dialogue de l'avoir porte la mention, la fiche de l'avoir aussi.
 * 4. Une facture fournisseur codée de l'année : la mention « impôt préalable », et la validation
 *    refusée faute de compte d'impôt préalable différé, liens sous le bouton.
 *
 * Les rôles différés posés avant le test (par d'autres specs) sont retirés au début et rendus à la
 * fin. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */

const AUJOURDHUI = todayInZurich();
const ANNEE = Number(AUJOURDHUI.slice(0, 4));
const ROLES_DIFFERES = ['VatPayableDeferred', 'VatRecoverableDeferred'];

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

interface CompteComplet {
	id: number;
	number: string;
	name: string;
	accountType: string;
	role: string | null;
	postable: boolean;
	version: number;
}

/** Pose `role` sur un compte (relu pour sa version). */
async function poserRole(ctx: APIRequestContext, id: number, role: string | null): Promise<void> {
	const plan = (await (await ctx.get('/api/v1/accounts?includeArchived=true')).json()) as CompteComplet[];
	const a = plan.find((x) => x.id === id)!;
	const r = await ctx.put(`/api/v1/accounts/${id}`, {
		data: { name: a.name, accountType: a.accountType, role, postable: a.postable, version: a.version },
	});
	expect(r.ok(), `rôle du compte ${a.number} : ${r.status()} ${await r.text()}`).toBeTruthy();
}

/** Les comptes qui portaient un rôle différé avant le test, rendus à la fin. */
let rolesAvant: { id: number; role: string }[] = [];
/** Le compte de TVA due différée créé par le test, dont le rôle est retiré à la fin. */
let compteCree: number | null = null;

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		if (compteCree !== null) await poserRole(ctx, compteCree, null);
		compteCree = null;
		for (const r of rolesAvant) await poserRole(ctx, r.id, r.role);
		rolesAvant = [];
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

interface Montage {
	vente: CodeTva;
	achat: CodeTva;
	produit: Compte;
	charge: Compte;
	client: number;
	fournisseur: number;
}

async function monter(ctx: APIRequestContext, k: string): Promise<Montage> {
	await retirerInscriptions(ctx);
	// Aucun compte ne porte les rôles différés au départ.
	const plan = (await (await ctx.get('/api/v1/accounts?includeArchived=true')).json()) as CompteComplet[];
	rolesAvant = plan.filter((a) => a.role !== null && ROLES_DIFFERES.includes(a.role)).map((a) => ({ id: a.id, role: a.role! }));
	for (const r of rolesAvant) await poserRole(ctx, r.id, null);

	const { vente, achat } = await codesDeRecette(ctx);
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: {
			...reglages,
			defaultPayableAccountId: reglages.defaultPayableAccountId ?? plan.find((a) => a.number === '2000')!.id,
			defaultVatPayableAccountId: tvaDue.id,
			defaultVatRecoverableAccountId: prealable.id,
		},
	});
	expect(put.ok(), `réglages : ${put.status()} ${await put.text()}`).toBeTruthy();
	const produit = await creerCompte(ctx, { number: `36${k}`, name: 'Prestations reçues', accountType: 'Revenue' });
	const charge = await creerCompte(ctx, { number: `48${k}`, name: 'Achats reçus', accountType: 'Expense' });

	const r = await ctx.post('/api/v1/vat-settings/registrations', {
		data: { registeredFrom: `${ANNEE - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551', reason: 'E2E' },
	});
	expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	const precedente = await ctx.put(`/api/v1/vat-settings/years/${ANNEE - 1}`, {
		data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'E2E' },
	});
	expect(precedente.ok(), `année précédente : ${precedente.status()} ${await precedente.text()}`).toBeTruthy();
	const courante = await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
		data: {
			method: 'effective',
			periodicity: 'quarterly',
			consideration: 'received',
			receivedAuthorizedOn: `${ANNEE - 1}-12-01`,
			reason: 'E2E',
		},
	});
	expect(courante.ok(), `année courante : ${courante.status()} ${await courante.text()}`).toBeTruthy();

	const c = await ctx.post('/api/v1/contacts', {
		data: {
			contactType: 'Entreprise',
			name: `Client reçu ${k}`,
			isClient: true,
			isSupplier: false,
			addressStructured: { street: 'Marktgasse', building: '28', postalCode: '9400', city: 'Rorschach', country: 'CH' },
		},
	});
	expect(c.ok(), `client : ${c.status()}`).toBeTruthy();
	const f = await ctx.post('/api/v1/contacts', {
		data: { contactType: 'Entreprise', name: `Fournisseur reçu ${k}`, isClient: false, isSupplier: true },
	});
	expect(f.ok(), `fournisseur : ${f.status()}`).toBeTruthy();
	return {
		vente,
		achat,
		produit,
		charge,
		client: ((await c.json()) as { id: number }).id,
		fournisseur: ((await f.json()) as { id: number }).id,
	};
}

/** Une facture codée en brouillon (100.— à 8,1 %), datée `date` ; rend son identifiant. */
async function factureBrouillon(ctx: APIRequestContext, m: Montage, date: string): Promise<number> {
	const r = await ctx.post('/api/v1/invoices', {
		data: {
			contactId: m.client,
			date,
			dueDate: date,
			lines: [
				{
					description: 'Révision annuelle',
					quantity: '1',
					unitPrice: '100.00',
					vatRate: '8.1',
					vatCodeId: m.vente.id,
					revenueAccountId: m.produit.id,
				},
			],
		},
	});
	expect(r.ok(), `facture : ${r.status()} ${await r.text()}`).toBeTruthy();
	return ((await r.json()) as { id: number }).id;
}

test('reçu : comptes différés, mention sur les pièces, refus de validation et ses liens', async ({ page }, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const k = Date.now().toString().slice(-5);
	const ctx = await authedApiContext(page);
	let m: Montage;
	let enRecu: number;
	let enConvenu: number;
	try {
		m = await monter(ctx, k);
		enRecu = await factureBrouillon(ctx, m, AUJOURDHUI);
		enConvenu = await factureBrouillon(ctx, m, `${ANNEE - 1}-12-15`);
	} finally {
		await disposeContextSafe(ctx);
	}

	// 1. Les comptes différés : les deux rôles avertissent.
	await page.goto('/settings/vat');
	const bloc = page.getByTestId('vat-deferred-accounts');
	await expect(bloc).toBeVisible();
	await expect(page.getByTestId('vat-deferred-accounts-payable')).toHaveAttribute('data-status', 'missing');
	await expect(page.getByTestId('vat-deferred-accounts-recoverable')).toHaveAttribute('data-status', 'missing');
	// Le code est porté par `data-code`, jamais dans la phrase (charte ME6).
	const avertissement = page.getByTestId('vat-deferred-accounts-payable').getByRole('status');
	await expect(avertissement).toHaveAttribute('data-code', 'VAT_DEFERRED_ACCOUNT_MISSING');
	await expect(avertissement).toContainText('Aucun compte actif');
	await expect(avertissement).not.toContainText('VAT_DEFERRED');
	await bloc.scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '87-1b-01-reglages-aucun-compte'), fullPage: true });

	// Le panneau d'année en reçu : la variante compacte, liens en nouvel onglet.
	await page.locator(`[data-testid="vat-settings-year-row"][data-year="${ANNEE}"]`).getByTestId('vat-settings-year-edit').click();
	const panneau = page.getByTestId('vat-settings-year-panel');
	await expect(panneau).toBeVisible();
	await expect(page.getByTestId('vat-settings-dialog')).toHaveCount(0);
	const compact = panneau.getByTestId('vat-deferred-accounts');
	await expect(compact).toHaveAttribute('data-compact', 'true');
	await expect(compact.getByTestId('vat-deferred-accounts-chart-link').first()).toHaveAttribute('target', '_blank');
	await page.screenshot({ path: capturePath(testInfo, '87-1b-02-panneau-annee-recu'), fullPage: true });
	// L'étape des avertissements de la simulation, dans le panneau.
	await page.getByTestId('vat-settings-year-authorized-on').fill('');
	await page.getByTestId('vat-settings-submit').click();
	await expect(panneau.locator('[data-testid="vat-settings-warning"][data-code="RECEIVED_NOT_AUTHORIZED"]')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '87-1b-03-panneau-avertissements'), fullPage: true });
	await page.getByTestId('vat-settings-cancel').click();
	await expect(panneau).toHaveCount(0);

	// 2. La mention : présente en reçu, absente en convenu.
	await page.goto(`/invoices/${enConvenu}`);
	await expect(page.getByTestId('invoice-detail-date')).toBeVisible();
	await expect(page.getByTestId('invoice-validate-button')).toBeVisible();
	await expect(page.getByTestId('vat-received-notice')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '87-1b-04-facture-convenu-sans-mention'), fullPage: true });

	await page.goto(`/invoices/${enRecu}`);
	const mention = page.getByTestId('vat-received-notice');
	await expect(mention).toBeVisible();
	await expect(mention).toHaveAttribute('data-piece', 'sale');
	await expect(mention).toContainText('TVA due au paiement');
	await page.screenshot({ path: capturePath(testInfo, '87-1b-05-facture-mention'), fullPage: true });

	// La validation refusée faute de compte différé : message et liens (V1).
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-validate-error')).toBeVisible();
	const liens = page.getByTestId('invoice-validate-dialog').getByTestId('vat-deferred-refusal-links');
	await expect(liens).toBeVisible();
	await expect(liens.getByTestId('vat-deferred-refusal-chart')).toHaveAttribute('href', '/accounts');
	await expect(liens.getByTestId('vat-deferred-refusal-settings')).toHaveAttribute('href', '/settings/vat');
	await page.screenshot({ path: capturePath(testInfo, '87-1b-06-refus-validation-facture') });
	await page.keyboard.press('Escape');

	// 3. Un compte de TVA due différée : l'avertissement de ce rôle disparaît, l'autre reste.
	const ctx2 = await authedApiContext(page);
	try {
		const differe = await creerCompte(ctx2, {
			number: `22${k}`,
			name: 'TVA due sur créances ouvertes',
			accountType: 'Liability',
			role: 'VatPayableDeferred',
		});
		compteCree = differe.id;
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.goto('/settings/vat');
	await expect(page.getByTestId('vat-deferred-accounts-payable')).toHaveAttribute('data-status', 'ok');
	await expect(page.getByTestId('vat-deferred-accounts-payable-account')).toHaveText(`22${k}`);
	await expect(page.getByTestId('vat-deferred-accounts-recoverable')).toHaveAttribute('data-status', 'missing');
	await page.getByTestId('vat-deferred-accounts').scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '87-1b-07-reglages-un-compte'), fullPage: true });

	// La facture se valide ; l'avoir : la mention dans le dialogue, puis sur sa fiche.
	await page.goto(`/invoices/${enRecu}`);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
	await expect(page.getByTestId('invoice-credit-note-button')).toBeVisible();
	await page.getByTestId('invoice-credit-note-button').click();
	await expect(page.locator('[data-testid="vat-received-notice"][data-piece="credit_note"]')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '87-1b-08-dialogue-avoir-mention') });
	await page.getByTestId('invoice-credit-note-confirm').click();
	await expect(page).toHaveURL(/\/credit-notes\/\d+$/);
	const mentionAvoir = page.getByTestId('vat-received-notice');
	await expect(mentionAvoir).toHaveAttribute('data-piece', 'credit_note');
	await expect(mentionAvoir).toContainText('TVA due au paiement');
	await page.screenshot({ path: capturePath(testInfo, '87-1b-09-avoir-mention'), fullPage: true });

	// 4. Une facture fournisseur codée de l'année : la mention, puis le refus (V3).
	const ctx3 = await authedApiContext(page);
	let achat: number;
	try {
		const r = await ctx3.post('/api/v1/supplier-invoices', {
			data: {
				contactId: m.fournisseur,
				supplierInvoiceNumber: `R-${k}`,
				invoiceDate: AUJOURDHUI,
				dueDate: AUJOURDHUI,
				pricesIncludeVat: false,
				lines: [
					{
						description: 'Matériel',
						quantity: '1',
						unitPrice: '100.00',
						vatRate: '8.1',
						vatCodeId: m.achat.id,
						expenseAccountId: m.charge.id,
					},
				],
			},
		});
		expect(r.ok(), `facture fournisseur : ${r.status()} ${await r.text()}`).toBeTruthy();
		achat = ((await r.json()) as { id: number }).id;
	} finally {
		await disposeContextSafe(ctx3);
	}
	await page.goto(`/supplier-invoices/${achat}`);
	const mentionAchat = page.getByTestId('vat-received-notice');
	await expect(mentionAchat).toHaveAttribute('data-piece', 'purchase');
	await expect(mentionAchat).toContainText('impôt préalable déduit au paiement');
	await page.screenshot({ path: capturePath(testInfo, '87-1b-10-facture-fournisseur-mention'), fullPage: true });
	await page.getByTestId('supplier-invoice-validate').click();
	await page.getByTestId('supplier-invoice-validate-confirm').click();
	await expect(page.getByTestId('supplier-invoice-validate-error')).toBeVisible();
	await expect(page.getByTestId('vat-deferred-refusal-chart')).toBeVisible();
	await expect(page.getByTestId('vat-deferred-refusal-settings')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '87-1b-11-refus-validation-fournisseur'), fullPage: true });
});
