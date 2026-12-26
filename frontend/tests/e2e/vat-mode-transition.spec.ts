import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createManualCreditStatementViaApi, todayInZurich, wiredBankAccountViaApi } from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, type CodeTva, type Compte } from './helpers/vat-form-fixtures';

/**
 * Story 87-3b (AC-2 à AC-10, C-3b-8) — la transition convenu ↔ reçu (art. 106 OTVA), à l'écran.
 *
 * Montage par l'API, sur une société remise à neuf avant **chaque** cas : N = l'année courante de
 * Zurich (la confirmation est refusée avant le 1.1.N) ; jeu suisse, codes retrouvés par genre et
 * catégorie (jamais par leur nom) ; comptes de TVA due, d'impôt préalable et leurs comptes différés ;
 * N − 1 en méthode effective selon les contre-prestations convenues, N selon les reçues. Trois
 * pièces de N − 1 restent ouvertes : une facture **non codée** (validée avant l'inscription), une
 * facture client codée et une facture fournisseur codée. L'exercice du seed couvre 2020 à 2030.
 *
 * L'isolation entre sociétés (AC-16) n'a pas d'E2E ici : l'installation est mono-société.
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé.
 */

const annee = Number(todayInZurich().slice(0, 4));

test.beforeEach(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	// Revue P2 (L-4) : défilement remis en haut, sans quoi l'en-tête collant se peint au milieu de la
	// capture pleine page.
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
		fullPage: true,
	});
}

/** Le contenu d'un tableau tient dans son cadre : ni colonne ni bouton coupé à droite. */
async function tientDansSonCadre(page: Page, selecteur: string): Promise<void> {
	const depassement = await page.locator(selecteur).evaluate((el) => {
		const cadre = el.tagName === 'TABLE' ? el.parentElement! : el;
		return cadre.scrollWidth - cadre.clientWidth;
	});
	expect(depassement, `dépassement de ${selecteur}, en pixels`).toBeLessThanOrEqual(0);
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function avecApi<T>(page: Page, f: (ctx: APIRequestContext) => Promise<T>): Promise<T> {
	const ctx = await authedApiContext(page);
	try {
		return await f(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function poster<T>(ctx: APIRequestContext, url: string, data: Record<string, unknown> = {}): Promise<T> {
	const r = await ctx.post(url, { data });
	expect(r.ok(), `POST ${url} : ${r.status()} ${await r.text()}`).toBeTruthy();
	return (await r.json()) as T;
}

async function reglerAnnee(ctx: APIRequestContext, year: number, data: Record<string, unknown>): Promise<void> {
	const r = await ctx.put(`/api/v1/vat-settings/years/${year}`, {
		data: { method: 'effective', periodicity: 'quarterly', reason: 'Montage E2E', ...data },
	});
	expect(r.ok(), `année ${year} : ${r.status()} ${await r.text()}`).toBeTruthy();
}

const RECU = { consideration: 'received', receivedAuthorizedOn: `${annee - 1}-11-01`, afcReference: 'Décision fictive' };

/**
 * Le texte de l'avertissement du différé remis après la transition de N − 1 (clé
 * `invoices-warning-deferred-restored-after-transition`, fr-CH), pour `tax`.
 */
const texteDuDiffereRemis = (tax: string) =>
	`Cette opération porte ${tax} de TVA au compte différé après la transition vers les contre-prestations convenues de ${annee - 1} : cette TVA sera déclarée à la période de son règlement, et non à la période 1 de ${annee - 1}. N'écrivez aucune correction à la main, le règlement la compterait une seconde fois ; faites vérifier ce point (manuel utilisateur, § « Limites connues des contre-prestations reçues »). Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la première période de ${annee - 1} : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon, faites vérifier ce point.`;

interface Montage {
	facture: number;
	/** La facture sans code, que la transition ne corrige pas. */
	nonCodee: number;
	fournisseur: number;
	differe: Compte;
	produit: Compte;
}

/** Les codes, les comptes, les réglages de facturation et le contact d'un montage (sans année ni pièce). */
interface Base {
	vente: CodeTva;
	achat: CodeTva;
	tvaDue: Compte;
	impotPrealable: Compte;
	differe: Compte;
	produit: Compte;
	charge: Compte;
	client: { id: number };
}

async function preparer(ctx: APIRequestContext): Promise<Base> {
	const { vente, achat } = await codesDeRecette(ctx);
	const compte = (role: string, number: string, name: string, accountType: string) =>
		compteDeRole(ctx, role, { number, name, accountType });
	const tvaDue = await compte('VatPayable', '2200', 'TVA due', 'Liability');
	const impotPrealable = await compte('VatRecoverable', '1170', 'Impôt préalable', 'Asset');
	const differe = await compte('VatPayableDeferred', '2205', 'TVA due sur créances ouvertes', 'Liability');
	await compte('VatRecoverableDeferred', '1175', 'Impôt préalable sur dettes ouvertes', 'Asset');
	const creanciers = await creerCompte(ctx, { number: '2001', name: 'Créanciers', accountType: 'Liability' });
	const produit = await creerCompte(ctx, { number: '3683', name: 'Prestations', accountType: 'Revenue' });
	const charge = await creerCompte(ctx, { number: '4792', name: 'Fournitures', accountType: 'Expense' });
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	const put = await ctx.put('/api/v1/company/invoice-settings', {
		data: {
			...reglages,
			defaultVatPayableAccountId: tvaDue.id,
			defaultVatRecoverableAccountId: impotPrealable.id,
			defaultPayableAccountId: creanciers.id,
		},
	});
	expect(put.ok(), `réglages : ${put.status()} ${await put.text()}`).toBeTruthy();
	const client = await poster<{ id: number }>(ctx, '/api/v1/contacts', {
		contactType: 'Entreprise',
		name: 'Atelier du Lac',
		isClient: true,
		isSupplier: true,
		addressStructured: { street: 'Marktgasse', building: '28', postalCode: '9400', city: 'Rorschach', country: 'CH' },
	});
	return { vente, achat, tvaDue, impotPrealable, differe, produit, charge, client };
}

async function monter(ctx: APIRequestContext): Promise<Montage> {
	const { vente, achat, differe, produit, charge, client } = await preparer(ctx);
	const date = `${annee - 1}-12-15`;
	const facturer = async (vatCodeId?: number): Promise<number> => {
		const { id } = await poster<{ id: number }>(ctx, '/api/v1/invoices', {
			contactId: client.id,
			date,
			dueDate: date,
			lines: [
				{ description: 'Révision', quantity: '1', unitPrice: '100.00', vatRate: '8.1', vatCodeId, revenueAccountId: produit.id },
			],
		});
		await poster(ctx, `/api/v1/invoices/${id}/validate`);
		return id;
	};
	// Avant l'inscription : une facture sans code, que la transition ne corrige pas (`not_coded`).
	const nonCodee = await facturer();
	await poster(ctx, '/api/v1/vat-settings/registrations', {
		registeredFrom: `${annee - 1}-01-01`,
		registeredTo: null,
		vatNumber: 'CHE-109.322.551',
	});
	await reglerAnnee(ctx, annee - 1, { consideration: 'agreed' });
	await reglerAnnee(ctx, annee, RECU);
	const facture = await facturer(vente.id);
	const achatCree = await poster<{ id: number; version: number }>(ctx, '/api/v1/supplier-invoices', {
		contactId: client.id,
		supplierInvoiceNumber: 'R-87-3b',
		invoiceDate: date,
		dueDate: null,
		lines: [
			{ description: 'Fournitures', quantity: '1', unitPrice: '100.00', vatRate: '8.1', expenseAccountId: charge.id, vatCodeId: achat.id },
		],
	});
	await poster(ctx, `/api/v1/supplier-invoices/${achatCree.id}/validate`, { version: achatCree.version });
	return { facture, nonCodee, fournisseur: achatCree.id, differe, produit };
}

interface Vue {
	proposal: { fingerprint: string } | null;
	posted: { entries: { journalEntryId: number; pieceKind: string; pieceId: number }[] } | null;
}

const lireVue = async (ctx: APIRequestContext) =>
	(await (await ctx.get(`/api/v1/vat-transitions/${annee}`)).json()) as Vue;

const panneau = (page: Page) => page.getByTestId('vat-mode-transition-panel');

test('aux réglages : aperçu, confirmation, écritures ; rejouée par l’API → 409 ; signal puis bloc de la concordance', async ({
	page,
}, testInfo) => {
	await login(page);
	const m = await avecApi(page, monter);

	// Avant : la première période montre la transition au-dessus du dépôt, et la concordance la signale.
	await page.goto(`/vat?year=${annee}&period=1`);
	await expect(panneau(page)).toHaveAttribute('data-state', 'proposed');
	const hautPanneau = (await panneau(page).boundingBox())!.y;
	expect(hautPanneau).toBeLessThan((await page.getByTestId('vat-returns-section').boundingBox())!.y);
	await expect(page.getByTestId('vat-concordance-deferred-transition')).toBeVisible();
	await capture(page, testInfo, '01-decompte-periode-1-proposee-et-signal');
	// Depuis une autre période, le lien du signal mène au panneau de la première.
	await page.goto(`/vat?year=${annee}&period=2`);
	await expect(page.getByTestId('vat-concordance-deferred')).toBeVisible();
	await expect(panneau(page)).toHaveCount(0);
	await page.getByTestId('vat-concordance-deferred-transition-link').click();
	await expect(panneau(page)).toHaveAttribute('data-state', 'proposed');

	await page.goto('/settings/vat');
	await page.getByTestId(`vat-mode-transition-open-${annee}`).click();
	await expect(panneau(page)).toHaveAttribute('data-state', 'proposed');
	await expect(page.getByTestId('vat-mode-transition-piece')).toHaveCount(2);
	await expect(page.getByTestId('vat-mode-transition-ignored-item')).toHaveCount(1);
	await expect(page.getByTestId('vat-mode-transition-total-tax-due')).toContainText('8.10');
	await tientDansSonCadre(page, '[data-testid="vat-settings-years-table"]');
	await tientDansSonCadre(page, '[data-testid="vat-mode-transition-table"]');
	await capture(page, testInfo, '02-reglages-proposee-avec-piece-non-corrigee');

	const avant = await avecApi(page, lireVue);
	await page.getByTestId('vat-mode-transition-confirm').click();
	await expect(page.getByTestId('vat-mode-transition-dialog-pieces')).toContainText('2 pièces corrigées');
	await expect(page.getByTestId('vat-mode-transition-dialog-payments-first')).toContainText(
		`tous les paiements de ${annee - 1}`,
	);
	await capture(page, testInfo, '03-dialogue-de-confirmation');
	await page.getByTestId('vat-mode-transition-dialog-confirm').click();
	await expect(panneau(page)).toHaveAttribute('data-state', 'posted');
	await expect(page.getByTestId('vat-mode-transition-entry')).toHaveCount(2);
	// Les numéros des pièces, non leurs identifiants (revue P1, M-1).
	await expect(page.getByTestId('vat-mode-transition-entry-piece').first()).toHaveText(/^F-\d{4}-\d+$/);
	await expect(page.getByTestId('vat-mode-transition-entry-piece').last()).toHaveText(/^FF-\d{4}-\d+$/);
	await capture(page, testInfo, '04-transition-passee');

	const rejeu = await avecApi(page, async (ctx) => {
		const r = await ctx.post(`/api/v1/vat-transitions/${annee}`, {
			data: { proposalFingerprint: avant.proposal!.fingerprint },
		});
		return { status: r.status(), code: ((await r.json()) as { error: { code: string } }).error.code };
	});
	expect(rejeu).toEqual({ status: 409, code: 'VAT_TRANSITION_ALREADY_POSTED' });

	// Rechargé : toujours passée, sans bouton ; le lien mène à l'écriture du 1er janvier.
	await page.reload();
	await page.getByTestId(`vat-mode-transition-open-${annee}`).click();
	await expect(panneau(page)).toHaveAttribute('data-state', 'posted');
	await expect(page.getByTestId('vat-mode-transition-confirm')).toHaveCount(0);
	await page.getByTestId('vat-mode-transition-entry').first().locator('a').first().click();
	await expect(page).toHaveURL(/\/journal-entries\/\d+/);
	await expect(page.getByText(`01.01.${annee}`).first()).toBeVisible();
	// L'écriture de transition ne se modifie pas, et sa fiche dit pourquoi (AC-5, site 11).
	await expect(page.getByTestId('modification-blocked-reason')).toContainText('appartient à une transition TVA');
	await capture(page, testInfo, '05-ecriture-de-transition-verrouillee');
	// Ses codes TVA sont fermés dans « Modifier les attributs », avec le motif (revue P1, L-1).
	await page.getByTestId('line-attributes-open').click();
	const attributs = page.getByTestId('line-attributes-dialog');
	await expect(attributs).toContainText('Le code TVA d’une écriture de transition TVA');
	await expect(attributs).not.toContainText('ne se modifie ni ne se supprime');
	await expect(attributs.locator('[data-testid^="line-attributes-"][data-testid$="-vat-code"]').first()).toBeDisabled();
	await capture(page, testInfo, '14-attributs-codes-tva-fermes');

	await page.goto(`/vat?year=${annee}&period=1`);
	await expect(page.getByTestId('vat-concordance-deferred')).toHaveAttribute('data-status', 'balanced');
	await expect(page.getByTestId('vat-concordance-deferred-transition')).toHaveCount(0);
	await capture(page, testInfo, '06-concordance-equilibree-sans-signal');

	// Une écriture saisie sur un compte différé n'appartient à aucune pièce : un écart, listé.
	await avecApi(page, (ctx) =>
		poster(ctx, '/api/v1/journal-entries', {
			entryDate: `${annee}-01-20`,
			journal: 'OD',
			description: 'Saisie sur le compte différé',
			lines: [
				{ accountId: m.produit.id, debit: '5.00', credit: '0' },
				{ accountId: m.differe.id, debit: '0', credit: '5.00' },
			],
		}),
	);
	await page.reload();
	await expect(page.getByTestId('vat-concordance-deferred')).toHaveAttribute('data-status', 'discrepancies');
	await expect(page.getByTestId('vat-concordance-deferred-discrepancy')).toHaveCount(1);
	await expect(page.getByTestId('vat-concordance-deferred-entry-0')).toHaveText(/^n° \d+ \(.+\)$/);
	await capture(page, testInfo, '07-concordance-avec-ecart');

	// Revue P2 (L-3) — un écart qui nomme des pièces : elles se lisent par leur genre et leur numéro. Aucun
	// montage simple ne produit cet écart à l'écran ; la réponse réelle est complétée au réseau des deux
	// pièces de la transition, avec les numéros que sert le serveur (forme éprouvée par
	// `numeros_des_pieces_et_des_ecritures`, côté serveur).
	const numeros = await avecApi(page, async (ctx) => {
		const lire = async (url: string, cle: string) =>
			((await (await ctx.get(url)).json()) as Record<string, string>)[cle];
		return {
			client: await lire(`/api/v1/invoices/${m.facture}`, 'invoiceNumber'),
			fournisseur: await lire(`/api/v1/supplier-invoices/${m.fournisseur}`, 'internalNumber'),
		};
	});
	await page.route(/\/api\/v1\/vat-periods\/\d+\/1\/concordance$/, async (route) => {
		const reponse = await route.fetch();
		const corps = (await reponse.json()) as { deferredAccounts: { discrepancies: Record<string, unknown>[] } };
		corps.deferredAccounts.discrepancies[0].pieces = [
			{ kind: 'invoice', id: m.facture, label: numeros.client },
			{ kind: 'supplierInvoice', id: m.fournisseur, label: numeros.fournisseur },
		];
		await route.fulfill({ response: reponse, json: corps });
	});
	await page.reload();
	await expect(page.getByTestId('vat-concordance-deferred-discrepancy')).toContainText(
		`Facture client ${numeros.client}, Facture fournisseur ${numeros.fournisseur}`,
	);
	await tientDansSonCadre(page, '[data-testid="vat-concordance-deferred-discrepancies"]');
	await capture(page, testInfo, '15-ecart-nommant-ses-pieces');
	await page.unroute(/\/api\/v1\/vat-periods\/\d+\/1\/concordance$/);
});

test('fiche fournisseur : transition passée, l’annulation et le repassage disent pourquoi ; contre-passée, ils sont admis', async ({
	page,
}, testInfo) => {
	await login(page);
	const m = await avecApi(page, monter);
	const ecriture = await avecApi(page, async (ctx) => {
		const vue = await lireVue(ctx);
		const passee = await poster<Vue>(ctx, `/api/v1/vat-transitions/${annee}`, {
			proposalFingerprint: vue.proposal!.fingerprint,
		});
		return passee.posted!.entries.find((e) => e.pieceKind === 'supplierInvoice')!.journalEntryId;
	});

	const verifier = async (annulation: string, repassage: string, nom: string) => {
		await page.goto(`/supplier-invoices/${m.fournisseur}`);
		await expect(page.getByTestId('supplier-invoice-cancel-blocked')).toContainText(annulation);
		await page.getByTestId('supplier-invoice-unvalidate').click();
		await page.getByTestId('supplier-invoice-unvalidate-confirm').click();
		await expect(page.getByTestId('supplier-invoice-unvalidate-error')).toContainText(repassage);
		await expect(page.locator('body')).not.toContainText('VAT_TRANSITION_');
		await capture(page, testInfo, nom);
	};
	await verifier('contre-passez-la d', 'contre-passez-la d', '08-fournisseur-transition-passee');

	await avecApi(page, (ctx) => poster(ctx, `/api/v1/journal-entries/${ecriture}/reverse`));
	// Story 87-7a (AC-3) : contre-passée, la transition n'empêche plus rien.
	await page.goto(`/supplier-invoices/${m.fournisseur}`);
	await expect(page.getByTestId('supplier-invoice-unvalidate')).toBeVisible();
	await expect(page.getByTestId('supplier-invoice-cancel-blocked')).toHaveCount(0);
	await capture(page, testInfo, '09-fournisseur-transition-contre-passee');
	await page.getByTestId('supplier-invoice-unvalidate').click();
	await page.getByTestId('supplier-invoice-unvalidate-confirm').click();
	await expect(page.getByTestId('supplier-invoice-unvalidate-confirm')).toHaveCount(0);
	const statut = await avecApi(page, async (ctx) =>
		((await (await ctx.get(`/api/v1/supplier-invoices/${m.fournisseur}`)).json()) as { status: string }).status,
	);
	expect(statut).toBe('draft');
});

/** Passe la transition de N ; rend l'écriture de la pièce `(genre, id)`. */
async function passerLaTransition(ctx: APIRequestContext, genre: string, id: number): Promise<number> {
	const vue = await lireVue(ctx);
	const passee = await poster<Vue>(ctx, `/api/v1/vat-transitions/${annee}`, {
		proposalFingerprint: vue.proposal!.fingerprint,
	});
	return passee.posted!.entries.find((e) => e.pieceKind === genre && e.pieceId === id)!.journalEntryId;
}

const versionDe = async (ctx: APIRequestContext, id: number) =>
	((await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { version: number }).version;

test('contre-passer une transition : la date, puis l’avis d’une facture réglée et d’un achat payé, et la confirmation', async ({
	page,
}, testInfo) => {
	await login(page);
	const e = await avecApi(page, async (ctx) => {
		const m = await monter(ctx);
		const vente = await passerLaTransition(ctx, 'invoice', m.facture);
		const achat = (await lireVue(ctx)).posted!.entries.find((x) => x.pieceKind === 'supplierInvoice')!.journalEntryId;
		const caisse = await creerCompte(ctx, { number: '1021', name: 'Compte courant fictif', accountType: 'Asset' });
		return { ...m, vente, achat, caisse: caisse.id };
	});
	// Sans geste depuis : la fenêtre dit la date de la transition, aucun avis.
	await page.goto(`/journal-entries/${e.vente}`);
	await expect(page.getByTestId('reverse-entry-next-year')).toHaveCount(0);
	await page.getByTestId('reverse-entry').click();
	await expect(page.locator('#reverse-confirm-desc')).toContainText(`01.01.${annee}`);
	await expect(page.getByTestId('reverse-settled-transition')).toHaveCount(0);
	await capture(page, testInfo, '30-contre-passer-a-la-date-de-la-transition');

	await avecApi(page, async (ctx) => {
		await poster(ctx, `/api/v1/invoices/${e.facture}/settlements`, {
			settlementType: 'internal_account',
			accountId: e.caisse,
			amount: '108.10',
			settledOn: `${annee}-01-10`,
			version: await versionDe(ctx, e.facture),
		});
		await poster(ctx, `/api/v1/supplier-invoices/${e.fournisseur}/pay`, {
			settlementType: 'internal_account',
			accountId: e.caisse,
			paymentDate: `${annee}-01-12`,
		});
	});
	const avis = page.getByTestId('reverse-settled-transition');
	const jusquALAvis = async (ecriture: number) => {
		await page.goto(`/journal-entries/${ecriture}`);
		await page.getByTestId('reverse-entry').click();
		await page.getByTestId('reverse-entry-confirm').click();
		await expect(avis).toContainText('a été réglée, soldée, annulée ou reprise');
		await expect(avis).toContainText('TVA retirée du décompte par cette transition : 8.10');
		await expect(avis).toContainText(`Période : du 01.01.${annee} au 31.03.${annee}`);
	};
	await jusquALAvis(e.achat);
	await expect(page.getByTestId('reverse-settled-transition-since')).toContainText(`Paiement du 12.01.${annee}`);
	await capture(page, testInfo, '31-avis-achat-paye');

	await jusquALAvis(e.vente);
	await expect(page.getByTestId('reverse-settled-transition-since')).toContainText(`Encaissement du 10.01.${annee}`);
	await capture(page, testInfo, '32-avis-facture-reglee');
	const confirmer = page.getByTestId('reverse-entry-confirm');
	await expect(confirmer).toHaveText(/Contre-passer quand même/);
	const reponse = page.waitForResponse((r) => r.url().endsWith(`/journal-entries/${e.vente}/reverse`));
	await confirmer.click();
	expect((await reponse).status()).toBe(201);
	await expect(avis).toHaveCount(0);
});

test('avoir d’une facture transitionnée : refusé avant la transition, émis depuis la fiche, puis l’avis de la contre-passation', async ({
	page,
}, testInfo) => {
	await login(page);
	const e = await avecApi(page, async (ctx) => {
		const m = await monter(ctx);
		return { ...m, vente: await passerLaTransition(ctx, 'invoice', m.facture) };
	});
	await page.goto(`/invoices/${e.facture}`);
	await page.getByTestId('invoice-credit-note-button').click();
	// L'écran date l'avoir du jour ; la date d'avant la transition se pose sur la requête.
	const route = '**/api/v1/credit-notes';
	await page.route(route, (r) =>
		r.continue({ postData: { ...(r.request().postDataJSON() as object), date: `${annee - 1}-12-20` } }),
	);
	const emettre = page.getByTestId('invoice-credit-note-confirm');
	await emettre.click();
	await expect(page.getByTestId('invoice-credit-note-error')).toHaveText(
		`Une transition TVA du 01.01.${annee} porte sur cette facture : datez l'avoir de ce jour au plus tôt.`,
	);
	await capture(page, testInfo, '87-7b2-01-avoir-refus-de-date');
	await page.unroute(route);
	await emettre.click();
	await expect(page).toHaveURL(/\/credit-notes\/\d+$/);
	await capture(page, testInfo, '87-7b2-02-avoir-emis');

	await page.goto(`/journal-entries/${e.vente}`);
	await page.getByTestId('reverse-entry').click();
	await page.getByTestId('reverse-entry-confirm').click();
	await expect(page.getByTestId('reverse-settled-transition')).toContainText('a été réglée, soldée, annulée ou reprise');
	await expect(page.getByTestId('reverse-settled-transition-since')).toContainText('Avoir du');
	await capture(page, testInfo, '87-7b2-03-avis-apres-un-avoir');
});

test('facture sous deux transitions : l’avis nomme l’autre transition', async ({ page }, testInfo) => {
	await login(page);
	const premiere = await avecApi(page, async (ctx) => {
		const b = await preparer(ctx);
		await poster(ctx, '/api/v1/vat-settings/registrations', {
			registeredFrom: `${annee - 2}-01-01`,
			registeredTo: null,
			vatNumber: 'CHE-109.322.551',
		});
		await reglerAnnee(ctx, annee - 2, { consideration: 'agreed' });
		await reglerAnnee(ctx, annee - 1, { ...RECU, receivedAuthorizedOn: `${annee - 2}-11-01` });
		const date = `${annee - 2}-05-10`;
		const { id } = await poster<{ id: number }>(ctx, '/api/v1/invoices', {
			contactId: b.client.id,
			date,
			dueDate: date,
			lines: [{ description: 'Révision', quantity: '1', unitPrice: '100.00', vatRate: '8.1', vatCodeId: b.vente.id, revenueAccountId: b.produit.id }],
		});
		await poster(ctx, `/api/v1/invoices/${id}/validate`);
		const vue = (await (await ctx.get(`/api/v1/vat-transitions/${annee - 1}`)).json()) as Vue;
		const passee = await poster<Vue>(ctx, `/api/v1/vat-transitions/${annee - 1}`, {
			proposalFingerprint: vue.proposal!.fingerprint,
		});
		return passee.posted!.entries[0].journalEntryId;
	});
	await avecApi(page, async (ctx) => {
		await reglerAnnee(ctx, annee, { consideration: 'agreed' });
		const vue = await lireVue(ctx);
		await poster(ctx, `/api/v1/vat-transitions/${annee}`, { proposalFingerprint: vue.proposal!.fingerprint });
	});
	await page.goto(`/journal-entries/${premiere}`);
	await page.getByTestId('reverse-entry').click();
	await page.getByTestId('reverse-entry-confirm').click();
	await expect(page.getByTestId('reverse-settled-transition-since')).toContainText(`Autre transition du 01.01.${annee}`);
	await expect(page.getByTestId('reverse-settled-transition')).toContainText('TVA retirée du décompte');
	await capture(page, testInfo, '33-avis-deux-transitions');
});

/** Story 87-7c (AC-2, E-1) — un paiement daté d'avant la transition, à l'encaissement puis au rapprochement. */
test('paiement daté d’avant la transition : refusé à l’encaissement et au rapprochement, la facture nommée', async ({
	page,
}, testInfo) => {
	await login(page);
	const banque = await wiredBankAccountViaApi(page, 'CH9300762011623852957');
	const e = await avecApi(page, async (ctx) => {
		const m = await monter(ctx);
		// La facture sans code, de même montant et de même client, est réglée : une seule proposition.
		const caisse = await creerCompte(ctx, { number: '1021', name: 'Compte courant fictif', accountType: 'Asset' });
		await poster(ctx, `/api/v1/invoices/${m.nonCodee}/settlements`, {
			settlementType: 'internal_account',
			accountId: caisse.id,
			amount: '108.10',
			settledOn: `${annee - 1}-12-18`,
			version: await versionDe(ctx, m.nonCodee),
		});
		await passerLaTransition(ctx, 'invoice', m.facture);
		const { txId } = await createManualCreditStatementViaApi(ctx, {
			bankAccountId: banque,
			bookingDate: `${annee - 1}-12-20`,
			amount: '108.10',
			counterpartyName: 'Atelier du Lac',
			details: 'Paiement de décembre',
		});
		const { invoiceNumber } = (await (await ctx.get(`/api/v1/invoices/${m.facture}`)).json()) as { invoiceNumber: string };
		return { ...m, txId, invoiceNumber };
	});
	const texte = `La facture ${e.invoiceNumber} a été reprise par la transition TVA du 01.01.${annee}, et cette opération est datée d'avant.`;

	await page.goto(`/invoices/${e.facture}`);
	await page.getByTestId('settle-open').click();
	await page.locator('#settle-date').fill(`${annee - 1}-12-20`);
	await page.getByTestId('settle-type').selectOption('internal_account');
	await page.getByTestId('settle-account').selectOption({ index: 1 });
	await page.getByTestId('settle-confirm').click();
	await expect(page.getByTestId('settle-error')).toContainText(texte);
	await capture(page, testInfo, '40-refus-a-l-encaissement');

	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(banque.toString());
	const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${e.txId}"]`);
	await expect(ligne.getByTestId('candidate-top-1')).toHaveAttribute('data-invoice-id', e.facture.toString());
	await ligne.getByTestId('tx-checkbox').check();
	await page.getByTestId('reconciliation-accept-btn').click();
	await expect(page.getByTestId('reconciliation-failed-item')).toContainText(texte);
	await expect(page.locator('body')).not.toContainText('VAT_TRANSITION_');
	await capture(page, testInfo, '41-refus-au-rapprochement');
});

// Story 87-6b (AC-12 a1) : montage propre à ce cas, une année plus tôt que `monter` (qui ne change pas).
// La période déposée doit être finie : la période 1 de l'année du jour ne l'est pas du 1.1 au 31.3
// (`409 VAT_RETURN_PERIOD_NOT_ENDED`) ; celle de N − 1 l'est toujours. N − 2 en reçu, N − 1 au convenu,
// une pièce codée de N − 2 restée ouverte : la transition de N − 1 a quelque chose à confirmer.
test('période déposée entre l’aperçu et la confirmation : le refus reste affiché, le blocage relu dit le remède', async ({
	page,
}, testInfo) => {
	await login(page);
	await avecApi(page, async (ctx) => {
		const b = await preparer(ctx);
		await poster(ctx, '/api/v1/vat-settings/registrations', {
			registeredFrom: `${annee - 2}-01-01`,
			registeredTo: null,
			vatNumber: 'CHE-109.322.551',
		});
		await reglerAnnee(ctx, annee - 2, {
			consideration: 'received',
			receivedAuthorizedOn: `${annee - 3}-11-01`,
			afcReference: 'Décision fictive',
		});
		await reglerAnnee(ctx, annee - 1, { consideration: 'agreed' });
		const date = `${annee - 2}-05-10`;
		const { id } = await poster<{ id: number }>(ctx, '/api/v1/invoices', {
			contactId: b.client.id,
			date,
			dueDate: date,
			lines: [{ description: 'Révision', quantity: '1', unitPrice: '100.00', vatRate: '8.1', vatCodeId: b.vente.id, revenueAccountId: b.produit.id }],
		});
		await poster(ctx, `/api/v1/invoices/${id}/validate`);
	});
	await page.goto('/settings/vat');
	await page.getByTestId(`vat-mode-transition-open-${annee - 1}`).click();
	await page.getByTestId('vat-mode-transition-confirm').click();
	await avecApi(page, (ctx) => fileVatReturnViaApi(ctx, annee - 1, 1));
	await page.getByTestId('vat-mode-transition-dialog-confirm').click();
	await expect(page.getByTestId('vat-mode-transition-refusal')).toBeVisible();
	await expect(page.getByTestId('vat-mode-transition-blocker-period_filed')).toBeVisible();
	await expect(page.getByTestId('vat-mode-transition-confirm')).toBeDisabled();
	await capture(page, testInfo, '10-refus-periode-deposee');
});

test('année à venir, méthode non servie et première période refusée', async ({ page }, testInfo) => {
	await login(page);
	await avecApi(page, async (ctx) => {
		await monter(ctx);
		await reglerAnnee(ctx, annee + 1, { consideration: 'agreed' });
	});
	await page.goto('/settings/vat');
	await page.getByTestId(`vat-mode-transition-open-${annee + 1}`).click();
	await expect(page.getByTestId('vat-mode-transition-blocker-year_not_started')).toContainText(`01.01.${annee + 1}`);
	await capture(page, testInfo, '11-annee-non-commencee');

	await avecApi(page, async (ctx) => {
		const { years } = (await (await ctx.get('/api/v1/vat-settings')).json()) as { years: { year: number; version: number }[] };
		await reglerAnnee(ctx, annee + 1, {
			method: 'net_tax_rate',
			periodicity: 'half_yearly',
			consideration: 'agreed',
			version: years.find((y) => y.year === annee + 1)!.version,
		});
	});
	await page.reload();
	await page.getByTestId(`vat-mode-transition-open-${annee + 1}`).click();
	await expect(page.getByTestId('vat-mode-transition-not-applicable')).toHaveAttribute('data-reason', 'method_not_served');
	await tientDansSonCadre(page, '[data-testid="vat-settings-years-table"]');
	await capture(page, testInfo, '12-non-applicable-aux-reglages');

	// Inscription repoussée au 1er avril : la première période est refusée, le panneau reste.
	await avecApi(page, async (ctx) => {
		const { registrations } = (await (await ctx.get('/api/v1/vat-settings')).json()) as {
			registrations: { id: number; version: number }[];
		};
		const r = await ctx.put(`/api/v1/vat-settings/registrations/${registrations[0].id}`, {
			data: {
				registeredFrom: `${annee}-04-01`,
				registeredTo: null,
				vatNumber: 'CHE-109.322.551',
				version: registrations[0].version,
				reason: 'Montage E2E',
			},
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	});
	await page.goto(`/vat?year=${annee}&period=1`);
	await expect(page.getByTestId('vat-form-unavailable')).toBeVisible();
	await expect(page.getByTestId('vat-mode-transition-blocker-not_registered_at_date')).toBeVisible();
	await capture(page, testInfo, '13-premiere-periode-refusee');
});

/**
 * Story 87-6a2, puis 87-7b1 (V-1) — la facture déjà transitionnée, **de bout en bout sur le
 * serveur réel** : N − 2 en reçu, N − 1 au convenu (transition passée, pièces encore ouvertes), N de
 * nouveau en reçu. Le cas M-3 de 87-6a1 en plus : un encaissement de N − 2 annulé après la transition de
 * N − 1, avec l'avertissement à l'annulation, l'écart de la concordance, puis la reprise de
 * la seule part déclarée par la transition.
 */
test('facture déjà transitionnée : annulation après la transition, concordance, reprise à la transition suivante', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const m = await avecApi(page, async (ctx) => {
		const b = await preparer(ctx);
		const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as CodeTva[];
		const ch = (c: CodeTva) => c.active && (c.jurisdiction ?? 'CH') === 'CH';
		const export_ = codes.find((c) => ch(c) && c.kind === 'sale' && c.formBox === 220)!;
		const acquisition = codes.find((c) => ch(c) && c.kind === 'acquisition' && c.rateCategory === 'normal')!;
		expect(export_ && acquisition, 'codes d’exportation et d’acquisition retrouvés par genre').toBeTruthy();
		const caisse = await creerCompte(ctx, { number: '1021', name: 'Compte courant fictif', accountType: 'Asset' });
		await poster(ctx, '/api/v1/vat-settings/registrations', {
			registeredFrom: `${annee - 2}-01-01`,
			registeredTo: null,
			vatNumber: 'CHE-109.322.551',
		});
		await reglerAnnee(ctx, annee - 2, {
			consideration: 'received',
			receivedAuthorizedOn: `${annee - 3}-11-01`,
			afcReference: 'Décision fictive',
		});
		await reglerAnnee(ctx, annee - 1, { consideration: 'agreed' });
		await reglerAnnee(ctx, annee, RECU);
		const facturer = async (date: string, prix: string, taux: string, vatCodeId: number): Promise<number> => {
			const { id } = await poster<{ id: number }>(ctx, '/api/v1/invoices', {
				contactId: b.client.id,
				date,
				dueDate: date,
				lines: [{ description: 'Révision', quantity: '1', unitPrice: prix, vatRate: taux, vatCodeId, revenueAccountId: b.produit.id }],
			});
			await poster(ctx, `/api/v1/invoices/${id}/validate`);
			return id;
		};
		const sans = await facturer(`${annee - 2}-03-10`, '1000.00', '8.1', b.vente.id);
		const annulee = await facturer(`${annee - 2}-03-11`, '1000.00', '8.1', b.vente.id);
		const exportee = await facturer(`${annee - 2}-03-12`, '500.00', '0', export_.id);
		const version = ((await (await ctx.get(`/api/v1/invoices/${annulee}`)).json()) as { version: number }).version;
		await poster(ctx, `/api/v1/invoices/${annulee}/settlements`, {
			settlementType: 'internal_account',
			accountId: caisse.id,
			amount: '540.50',
			settledOn: `${annee - 2}-04-10`,
			version,
		});
		const achat = await poster<{ id: number; version: number }>(ctx, '/api/v1/supplier-invoices', {
			contactId: b.client.id,
			supplierInvoiceNumber: 'R-87-6a2',
			invoiceDate: `${annee - 2}-04-03`,
			dueDate: null,
			lines: [
				{ description: 'Prestation étrangère', quantity: '1', unitPrice: '1000.00', vatRate: '0', expenseAccountId: b.charge.id, vatCodeId: acquisition.id },
			],
		});
		await poster(ctx, `/api/v1/supplier-invoices/${achat.id}/validate`, { version: achat.version });
		// La transition reçu → convenu de N − 1, confirmée.
		const precedente = (await (await ctx.get(`/api/v1/vat-transitions/${annee - 1}`)).json()) as Vue;
		const r = await ctx.post(`/api/v1/vat-transitions/${annee - 1}`, {
			data: { proposalFingerprint: precedente.proposal!.fingerprint },
		});
		expect(r.status(), `transition de ${annee - 1} : ${await r.text()}`).toBe(201);
		const numero = async (id: number) =>
			((await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { invoiceNumber: string }).invoiceNumber;
		return { ...b, export_, acquisition, sans, annulee, exportee, achat: achat.id, numeroAnnulee: await numero(annulee) };
	});

	// (M-3) L'encaissement de N − 2 annulé après la transition, à l'écran : l'annulation est admise et avertit.
	await page.goto(`/invoices/${m.annulee}`);
	await page.getByTestId('invoice-settlement-cancel').click();
	await page.getByTestId('invoice-settlement-cancel-confirm').click();
	const avis = page.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION');
	await expect(avis).toHaveText(texteDuDiffereRemis('40.50'));
	await capture(page, testInfo, '87-6a2-16-annulation-avertissement');

	// La concordance de N − 1 (période de la transition) nomme l'écart et sa pièce.
	await page.goto(`/vat?year=${annee - 1}&period=1`);
	const ecart = page.locator('[data-testid="vat-concordance-deferred-discrepancy"][data-kind="remaining_after_transition"]');
	await expect(ecart).toHaveCount(1, { timeout: 15000 });
	await expect(ecart.getByTestId('vat-concordance-deferred-kind')).toHaveText(
		'TVA restée au compte différé dans une année en contre-prestations convenues, que le décompte ne compte qu’au règlement de la pièce',
	);
	await expect(ecart).toContainText(m.numeroAnnulee);
	await capture(page, testInfo, '87-6a2-17-concordance-reste-apres-transition');

	// N : les quatre pièces déjà transitionnées sont reprises, chacune pour sa part encore due.
	type Ligne = { accountId: number | null; debit: string; credit: string; vat: { role: string } | null };
	const apercu = await avecApi(page, async (ctx) =>
		(await (await ctx.get(`/api/v1/vat-transitions/${annee}`)).json()) as {
			proposal: { pieces: { kind: string; id: number; lines: Ligne[] }[]; ignored: unknown[]; totals: { taxDue: string; inputTax: string } };
		},
	);
	expect(apercu.proposal.ignored).toEqual([]);
	expect(apercu.proposal.pieces).toHaveLength(4);
	const tvaDe = (kind: string, id: number) =>
		apercu.proposal.pieces
			.find((x) => x.kind === kind && x.id === id)!
			.lines.filter((l) => l.vat?.role === 'tax')
			.map((l) => [l.accountId, Number(l.debit), Number(l.credit)]);
	expect(tvaDe('invoice', m.sans)).toEqual([[m.tvaDue.id, 81, 0]]);
	// L'encaissement annulé après la transition : la moitié est déjà au compte différé.
	expect(tvaDe('invoice', m.annulee)).toEqual([[m.tvaDue.id, 40.5, 0]]);
	expect(tvaDe('invoice', m.exportee)).toEqual([]);
	expect(tvaDe('supplierInvoice', m.achat)).toEqual([
		[m.tvaDue.id, 81, 0],
		[m.impotPrealable.id, 0, 81],
	]);
	expect(apercu.proposal.totals).toEqual({ taxDue: '-202.50', inputTax: '-81.00' });

	await page.goto(`/vat?year=${annee}&period=1`);
	await expect(panneau(page)).toBeVisible({ timeout: 15000 });
	await expect(panneau(page)).toContainText(m.numeroAnnulee);
	await expect(panneau(page).getByTestId('vat-mode-transition-ignored')).toHaveCount(0);
	await capture(page, testInfo, '87-7b1-01-facture-reprise');

	await panneau(page).getByTestId('vat-mode-transition-confirm').click();
	await page.getByTestId('vat-mode-transition-dialog-confirm').click();
	await expect(panneau(page)).toHaveAttribute('data-state', 'posted');
	await expect(panneau(page).getByTestId('vat-mode-transition-entry')).toHaveCount(4);
	await expect(page.locator('[data-testid="vat-concordance-deferred-discrepancy"]')).toHaveCount(0);
	await capture(page, testInfo, '87-7b1-02-transition-passee');
});

// Story 87-6a2 (reprise du contrat de 87-6a1, revue P2 M-1) : valider, après la transition vers le
// convenu, une pièce datée d'une année en reçu porte sa TVA au différé ; les deux fiches le disent.
test('validation après la transition : la fiche client et la fiche fournisseur affichent l’avertissement', async ({
	page,
}, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const m = await avecApi(page, async (ctx) => {
		const b = await preparer(ctx);
		await poster(ctx, '/api/v1/vat-settings/registrations', {
			registeredFrom: `${annee - 2}-01-01`,
			registeredTo: null,
			vatNumber: 'CHE-109.322.551',
		});
		await reglerAnnee(ctx, annee - 2, {
			consideration: 'received',
			receivedAuthorizedOn: `${annee - 3}-11-01`,
			afcReference: 'Décision fictive',
		});
		await reglerAnnee(ctx, annee - 1, { consideration: 'agreed' });
		const date = `${annee - 2}-05-10`;
		const facture = async () =>
			poster<{ id: number }>(ctx, '/api/v1/invoices', {
				contactId: b.client.id,
				date,
				dueDate: date,
				lines: [{ description: 'Révision', quantity: '1', unitPrice: '100.00', vatRate: '8.1', vatCodeId: b.vente.id, revenueAccountId: b.produit.id }],
			});
		// Une pièce ouverte de N − 2, pour que la transition de N − 1 ait quelque chose à corriger.
		const ouverte = await facture();
		await poster(ctx, `/api/v1/invoices/${ouverte.id}/validate`);
		const vue = (await (await ctx.get(`/api/v1/vat-transitions/${annee - 1}`)).json()) as Vue;
		const r = await ctx.post(`/api/v1/vat-transitions/${annee - 1}`, {
			data: { proposalFingerprint: vue.proposal!.fingerprint },
		});
		expect(r.status(), `transition de ${annee - 1} : ${await r.text()}`).toBe(201);
		// Deux brouillons de N − 2, validés ensuite à l'écran.
		const brouillon = await facture();
		const achat = await poster<{ id: number }>(ctx, '/api/v1/supplier-invoices', {
			contactId: b.client.id,
			supplierInvoiceNumber: 'R-87-6a2-v',
			invoiceDate: date,
			dueDate: null,
			lines: [
				{ description: 'Fournitures', quantity: '1', unitPrice: '100.00', vatRate: '8.1', expenseAccountId: b.charge.id, vatCodeId: b.achat.id },
			],
		});
		return { brouillon: brouillon.id, achat: achat.id };
	});
	const texte = texteDuDiffereRemis('8.10');

	await page.goto(`/invoices/${m.brouillon}`);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
	await expect(page.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveText(texte);
	await capture(page, testInfo, '87-6a2-21-validation-client-avertissement');

	await page.goto(`/supplier-invoices/${m.achat}`);
	await page.getByTestId('supplier-invoice-validate').click();
	await page.getByTestId('supplier-invoice-validate-confirm').click();
	// Story 87-6c (AC-11) : sur la fiche fournisseur, le côté se nomme devant le texte.
	await expect(page.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveText(
		`Impôt préalable — ${texte}`,
	);
	await capture(page, testInfo, '87-6a2-22-validation-fournisseur-avertissement');
});

// ---------------------------------------------------------------------------------------------------
// Story 87-6c — l'avertissement du différé remis au dé-rapprochement et à l'annulation d'un paiement
// fournisseur (AC-9), et la transition passée vide (AC-0 (2)). N − 2 en reçu, N − 1 au convenu.
// ---------------------------------------------------------------------------------------------------

/** N − 2 en reçu, N − 1 au convenu, la société inscrite dès N − 2 ; rend la base du montage. */
async function recuPuisConvenu(ctx: APIRequestContext): Promise<Base> {
	const b = await preparer(ctx);
	await poster(ctx, '/api/v1/vat-settings/registrations', {
		registeredFrom: `${annee - 2}-01-01`,
		registeredTo: null,
		vatNumber: 'CHE-109.322.551',
	});
	await reglerAnnee(ctx, annee - 2, {
		consideration: 'received',
		receivedAuthorizedOn: `${annee - 3}-11-01`,
		afcReference: 'Décision fictive',
	});
	await reglerAnnee(ctx, annee - 1, { consideration: 'agreed' });
	return b;
}

/** Une facture client validée de 1 000 + 8,1 % (1 081), datée `date` ; rend son identifiant. */
async function facture1081(ctx: APIRequestContext, b: Base, date: string): Promise<number> {
	const { id } = await poster<{ id: number }>(ctx, '/api/v1/invoices', {
		contactId: b.client.id,
		date,
		dueDate: date,
		lines: [{ description: 'Révision', quantity: '1', unitPrice: '1000.00', vatRate: '8.1', vatCodeId: b.vente.id, revenueAccountId: b.produit.id }],
	});
	await poster(ctx, `/api/v1/invoices/${id}/validate`);
	return id;
}

/** Le total `champ` (`taxDue`, `inputTax`) du formulaire vivant de `year`/`period`, au centime (sans arrondi). */
async function totalDeLaPeriode(ctx: APIRequestContext, year: number, period: number, champ: string): Promise<string> {
	const r = await ctx.get(`/api/v1/vat-periods/${year}/${period}/form`);
	expect(r.ok(), `formulaire ${year}/${period} : ${r.status()} ${await r.text()}`).toBeTruthy();
	const total = ((await r.json()) as { totals: Record<string, string> }).totals[champ];
	expect(total, `${champ} de ${year}/${period} au centime`).toMatch(/^-?\d+(\.\d{1,2}0*)?$/);
	return Number(total).toFixed(2);
}

/** Confirme la transition de N − 1 par l'API ; rend le statut. */
async function confirmerTransition(ctx: APIRequestContext): Promise<number> {
	const vue = (await (await ctx.get(`/api/v1/vat-transitions/${annee - 1}`)).json()) as Vue;
	const r = await ctx.post(`/api/v1/vat-transitions/${annee - 1}`, {
		data: { proposalFingerprint: vue.proposal!.fingerprint },
	});
	expect([200, 201], `transition de ${annee - 1} : ${await r.text()}`).toContain(r.status());
	return r.status();
}

test('dé-rapprochement et paiement fournisseur annulés après la transition : l’avertissement, puis l’écart de la concordance', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const banque = await wiredBankAccountViaApi(page, 'CH9300762011623852957');
	const m = await avecApi(page, async (ctx) => {
		const b = await recuPuisConvenu(ctx);
		const caisse = await creerCompte(ctx, { number: '1022', name: 'Compte courant fictif', accountType: 'Asset' });
		// Une pièce témoin ouverte : la transition de N − 1 a quelque chose à passer.
		await facture1081(ctx, b, `${annee - 2}-03-09`);
		// Deux encaissements de 540,50 nés d'un rapprochement : l'un se défait depuis l'import, l'autre
		// depuis la fiche client.
		const rapprocher = async (date: string, jour: string) => {
			const f = await facture1081(ctx, b, date);
			const { importId, txId } = await createManualCreditStatementViaApi(ctx, {
				bankAccountId: banque,
				bookingDate: jour,
				amount: '540.50',
				counterpartyName: 'Atelier du Lac',
				details: `Encaissement ${f}`,
			});
			const r = await poster<{ accepted: unknown[] }>(ctx, '/api/v1/reconciliation/accept', {
				bankAccountId: banque,
				proposals: [{ type: 'invoice', bankTransactionId: txId, invoiceId: f }],
			});
			expect(r.accepted, 'rapprochement accepté').toHaveLength(1);
			return { f, importId, txId };
		};
		// (Moins de 30 jours entre la facture et le mouvement : la fenêtre du rapprochement client.)
		const parImport = await rapprocher(`${annee - 2}-03-20`, `${annee - 2}-04-10`);
		const parFiche = await rapprocher(`${annee - 2}-03-21`, `${annee - 2}-04-11`);
		// Un achat de 1 081 payé par compte interne en N − 2.
		const achat = await poster<{ id: number; version: number }>(ctx, '/api/v1/supplier-invoices', {
			contactId: b.client.id,
			supplierInvoiceNumber: 'R-87-6c',
			invoiceDate: `${annee - 2}-03-12`,
			dueDate: null,
			lines: [
				{ description: 'Fournitures', quantity: '1', unitPrice: '1000.00', vatRate: '8.1', expenseAccountId: b.charge.id, vatCodeId: b.achat.id },
			],
		});
		await poster(ctx, `/api/v1/supplier-invoices/${achat.id}/validate`, { version: achat.version });
		await poster(ctx, `/api/v1/supplier-invoices/${achat.id}/pay`, {
			settlementType: 'internal_account',
			accountId: caisse.id,
			paymentDate: `${annee - 2}-04-12`,
		});
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'taxDue')).toBe('81.00');
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'inputTax')).toBe('81.00');
		await confirmerTransition(ctx);
		// N − 1 / 1 : le reste des deux factures rapprochées (2 × 40,50) et la pièce témoin (81).
		expect(await totalDeLaPeriode(ctx, annee - 1, 1, 'taxDue')).toBe('162.00');
		const numero = async (url: string, cle: string) =>
			((await (await ctx.get(url)).json()) as Record<string, string>)[cle];
		return {
			...b,
			parImport,
			parFiche,
			achat: achat.id,
			numeroImport: await numero(`/api/v1/invoices/${parImport.f}`, 'invoiceNumber'),
			numeroFiche: await numero(`/api/v1/invoices/${parFiche.f}`, 'invoiceNumber'),
			numeroAchat: await numero(`/api/v1/supplier-invoices/${achat.id}`, 'internalNumber'),
		};
	});
	const ecarts = page.locator('[data-testid="vat-concordance-deferred-discrepancy"][data-kind="remaining_after_transition"]');
	const concordance = async () => {
		await page.goto(`/vat?year=${annee - 1}&period=1`);
		await expect(page.getByTestId('vat-concordance-deferred')).toHaveAttribute('data-status', 'discrepancies', {
			timeout: 15000,
		});
	};

	// (i) Depuis l'écran de la réconciliation (le détail de l'import) : la notice, persistante.
	await page.goto(`/bank-import/${m.parImport.importId}`);
	const rangee = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${m.parImport.txId}"]`);
	await rangee.getByTestId('detail-tx-cancel-reconciliation').click();
	await page.getByTestId('reconciliation-cancel-dialog').getByTestId('reconciliation-cancel-submit').click();
	const notice = page.getByTestId('reconciliation-cancel-warnings');
	await expect(notice.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveText(
		texteDuDiffereRemis('40.50'),
	);
	await expect(rangee.getByTestId('detail-tx-status')).toHaveText('À rapprocher');
	await expect(notice).toBeVisible();
	await capture(page, testInfo, '87-6c-01-derapprochement-notice');
	await avecApi(page, async (ctx) => {
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'taxDue')).toBe('40.50');
		expect(await totalDeLaPeriode(ctx, annee - 1, 1, 'taxDue')).toBe('162.00');
	});
	await concordance();
	await expect(ecarts.filter({ hasText: m.numeroImport })).toHaveCount(1);
	await capture(page, testInfo, '87-6c-02-concordance-apres-derapprochement');

	// (ii) L'annulation du paiement depuis la fiche fournisseur : le bandeau, côté nommé.
	await page.goto(`/supplier-invoices/${m.achat}`);
	page.once('dialog', (d) => void d.accept());
	await page.getByTestId('supplier-invoice-settlement-cancel').click();
	await expect(page.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveText(
		`Impôt préalable — ${texteDuDiffereRemis('81.00')}`,
	);
	await capture(page, testInfo, '87-6c-03-paiement-fournisseur-annule-bandeau');
	await avecApi(page, async (ctx) => {
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'inputTax')).toBe('0.00');
	});
	await concordance();
	await expect(ecarts.filter({ hasText: m.numeroAchat })).toHaveCount(1);
	await capture(page, testInfo, '87-6c-04-concordance-apres-paiement-annule');

	// L'état « groupe fournisseur, deux côtés », sur une réponse **simulée** (le serveur n'est pas touché ;
	// ses montants sont ceux des tests Rust) : les côtés nommés, les pièces listées dessous.
	const annulation = `**/api/v1/reconciliation/transactions/${m.parFiche.txId}/cancel`;
	const remis = (tax: string, side: string) => ({
		code: 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION',
		details: { tax, year: annee - 1, period: 1, side },
	});
	await page.route(annulation, (r) =>
		r.fulfill({
			json: {
				bankTransaction: { id: m.parFiche.txId, status: 'pending', matchedEntryId: null },
				reversalJournalEntryId: 1,
				invoiceId: null,
				supplierInvoiceId: null,
				kind: 'grouped_settlement',
				cancelledInvoices: [{ kind: 'supplier_invoice', id: m.achat, number: m.numeroAchat }],
				vatLiability: null,
				warnings: [remis('81.00', 'sale'), remis('121.50', 'purchase')],
			},
		}),
	);
	await page.goto(`/bank-import/${m.parFiche.importId}`);
	await page.getByTestId('detail-tx-cancel-reconciliation').click();
	await page.getByTestId('reconciliation-cancel-dialog').getByTestId('reconciliation-cancel-submit').click();
	await expect(notice.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveText([
		`Impôt sur les acquisitions — ${texteDuDiffereRemis('81.00')}`,
		`Impôt préalable — ${texteDuDiffereRemis('121.50')}`,
	]);
	await expect(notice.getByTestId('reconciliation-cancel-warning-piece')).toHaveText([m.numeroAchat]);
	await capture(page, testInfo, '87-6c-08-groupe-fournisseur-deux-cotes');
	await page.unroute(annulation);

	// (iii) Le dé-rapprochement depuis la fiche client : le bandeau de la fiche.
	await page.goto(`/invoices/${m.parFiche.f}`);
	await page.getByTestId('invoice-settlement-cancel-reconciliation').click();
	await page.getByTestId('reconciliation-cancel-dialog').getByTestId('reconciliation-cancel-submit').click();
	await expect(page.getByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveText(
		texteDuDiffereRemis('40.50'),
	);
	await capture(page, testInfo, '87-6c-05-derapprochement-fiche-client-bandeau');
	await avecApi(page, async (ctx) => {
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'taxDue')).toBe('0.00');
		expect(await totalDeLaPeriode(ctx, annee - 1, 1, 'taxDue')).toBe('162.00');
	});
	await concordance();
	await expect(ecarts.filter({ hasText: m.numeroFiche })).toHaveCount(1);
});

test('transition passée vide, période déposée : « rouvrez-la d’abord », réouverture, reconfirmation, montants justes (AC-0)', async ({
	page,
}, testInfo) => {
	test.setTimeout(240_000);
	await login(page);
	const m = await avecApi(page, async (ctx) => {
		const b = await recuPuisConvenu(ctx);
		const caisse = await creerCompte(ctx, { number: '1022', name: 'Compte courant fictif', accountType: 'Asset' });
		const f = await facture1081(ctx, b, `${annee - 2}-03-10`);
		const version = ((await (await ctx.get(`/api/v1/invoices/${f}`)).json()) as { version: number }).version;
		const reglement = await poster<{ journalEntryId: number }>(ctx, `/api/v1/invoices/${f}/settlements`, {
			settlementType: 'internal_account',
			accountId: caisse.id,
			amount: '1081.00',
			settledOn: `${annee - 2}-04-10`,
			version,
		});
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'taxDue')).toBe('81.00');
		// La transition de N − 1, vide (aucune pièce ouverte), confirmée : rien d'écrit.
		const vue = (await (await ctx.get(`/api/v1/vat-transitions/${annee - 1}`)).json()) as {
			proposal: { pieces: unknown[] };
		};
		expect(vue.proposal.pieces).toEqual([]);
		expect(await confirmerTransition(ctx)).toBe(200);
		const depot = await fileVatReturnViaApi(ctx, annee - 1, 1);
		// L'annulation de l'encaissement, contre-passée en N − 2 (non déposée) : aucun avertissement.
		const liste = (await (await ctx.get(`/api/v1/invoices/${f}/settlements`)).json()) as {
			id: number;
			journalEntryId: number;
		}[];
		const sid = liste.find((s) => s.journalEntryId === reglement.journalEntryId)!.id;
		const annulee = await poster<{ warnings: unknown[] }>(ctx, `/api/v1/invoices/${f}/settlements/${sid}/cancel`);
		expect(annulee.warnings).toEqual([]);
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'taxDue')).toBe('0.00');
		return { f, depot };
	});

	// Le signal « non passée » et le panneau, qui dit de rouvrir la période déposée.
	await page.goto(`/vat?year=${annee - 1}&period=1`);
	await expect(panneau(page)).toHaveAttribute('data-state', 'proposed', { timeout: 15000 });
	await expect(page.getByTestId('vat-concordance-deferred-transition')).toBeVisible();
	await expect(page.getByTestId('vat-mode-transition-blocker-period_filed')).toContainText('rouvrez-la d’abord');
	await capture(page, testInfo, '87-6c-06-transition-vide-periode-deposee');

	// La réouverture par l'Administrateur, puis la reconfirmation.
	await avecApi(page, async (ctx) => {
		const lu = (await (await ctx.get(`/api/v1/vat-returns/${m.depot}`)).json()) as { version: number };
		const r = await ctx.post(`/api/v1/vat-returns/${m.depot}/reopen`, { data: { version: lu.version, motif: 'Transition à passer' } });
		expect(r.ok(), `réouverture : ${r.status()} ${await r.text()}`).toBeTruthy();
	});
	await page.reload();
	await expect(panneau(page)).toHaveAttribute('data-state', 'proposed', { timeout: 15000 });
	await panneau(page).getByTestId('vat-mode-transition-confirm').click();
	await page.getByTestId('vat-mode-transition-dialog-confirm').click();
	await expect(panneau(page)).toHaveAttribute('data-state', 'posted');
	await capture(page, testInfo, '87-6c-07-transition-reconfirmee');
	// Les montants justes, sur le calcul vivant de la période (non la version rouverte).
	await avecApi(page, async (ctx) => {
		expect(await totalDeLaPeriode(ctx, annee - 1, 1, 'taxDue')).toBe('81.00');
		expect(await totalDeLaPeriode(ctx, annee - 2, 2, 'taxDue')).toBe('0.00');
	});
});
