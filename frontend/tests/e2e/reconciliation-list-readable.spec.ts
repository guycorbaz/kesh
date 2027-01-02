/**
 * Story 116-4b (#2278) — la liste des propositions se lit : ce que jsdom ne mesure pas.
 *
 * 1. **AC 10** : le panneau d'écart ouvert sur la dernière ligne, la liste de ses comptes se voit en entier en
 *    faisant défiler la page ; le tableau ne la coupe pas. Vraies données. La page défile, jamais le conteneur du
 *    tableau : le test fait défiler lui-même `main` puis le document (le cadre est en `min-h-screen` : un contenu plus
 *    haut que l'écran fait défiler le document) ; `scrollIntoView` ferait aussi défiler un conteneur qui coupe, et
 *    passerait à tort.
 * 2. **AC 2** : à 1280 px, des phrases longues n'élargissent pas la page, panneaux ouverts compris.
 * 3. **Recette visuelle** : chaque état touché, à 1280 px, en thème clair.
 *
 * Les tests 2 et 3 interceptent la lecture des propositions et l'acceptation : ils jugent un affichage, dont les
 * données sont inventées. Les parcours réels sont dans les autres specs `reconciliation-*`.
 *
 * Captures dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du test ; `KESH_CAPTURES_PREFIXE`
 * (défaut `apres`) distingue la série prise sur l'ancien écran, que le test 3 accepte aussi.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type Page, type TestInfo } from '@playwright/test';
import path from 'path';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	clientInvoice,
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
	expenseAccount,
	setDesignatedAccountsViaApi,
	sumCents,
	todayInZurich,
	wiredBankAccountViaApi,
	type DesignatedAccounts,
} from './helpers/api-fixtures';

const PROPOSITIONS = '/api/v1/reconciliation/proposals';
const ACCEPTER = '/api/v1/reconciliation/accept';

let bankAccountId: number;

/**
 * Fait défiler la page jusqu'en bas, sans toucher au conteneur du tableau : `main` d'abord (débordement de la
 * liste), puis le document (le cadre est en `min-h-screen`, un contenu plus haut que l'écran le fait défiler).
 */
async function defilerEnBas(page: Page): Promise<void> {
	await page.locator('main').evaluate((m) => m.scrollTo(0, m.scrollHeight));
	await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
}

test.beforeEach(async ({ page }) => {
	await seedTestState('with-company');
	await page.setViewportSize({ width: 1280, height: 900 });
	await page.emulateMedia({ colorScheme: 'light' });
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	bankAccountId = await wiredBankAccountViaApi(page, 'CH4431999123000889012');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function capture(page: Page, testInfo: TestInfo, nom: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	const fichier = `116-4b-${process.env.KESH_CAPTURES_PREFIXE ?? 'apres'}-${nom}.png`;
	await page.screenshot({ path: dossier ? path.join(dossier, fichier) : testInfo.outputPath(fichier) });
}

const ligne = (page: Page, tx: number) => page.locator(`[data-testid="reconciliation-row"][data-tx-id="${tx}"]`);

async function ouvrirListe(page: Page): Promise<void> {
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
}

/** Ouvre la liste des comptes du panneau d'écart, réduite aux comptes de ce test. */
async function ouvrirComptes(page: Page) {
	await page.getByTestId('gap-panel').locator('input[aria-autocomplete="list"]').fill('Écart 116-4b');
	const liste = page.getByRole('listbox');
	await expect(liste).toBeVisible();
	return liste;
}

/** Dix comptes de charge : plus que la liste n'en montre à la fois, pour qu'elle ait toute sa hauteur. */
async function dixComptes(page: Page): Promise<{ id: number; number: string; name: string }[]> {
	const ctx = await authedApiContext(page);
	try {
		const comptes = [];
		for (let i = 0; i < 10; i += 1) comptes.push(await expenseAccount(ctx, `Écart 116-4b n° ${i}`, `G${i}`));
		return comptes;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test('AC 10 — la liste des comptes du panneau d’écart n’est pas coupée, sur la dernière ligne', async ({ page }) => {
	const comptes = await dixComptes(page);
	const avant: DesignatedAccounts = await setDesignatedAccountsViaApi(page, { differenceRoundingThreshold: '0.05' });
	const ctx = await authedApiContext(page);
	try {
		const contactId = await createContactWithAddressViaApi(page, 'Menuiserie Exemple');
		const facture = await clientInvoice(ctx, contactId, '412.35', todayInZurich());
		const { txId } = await createManualCreditStatementViaApi(ctx, {
			bankAccountId,
			bookingDate: todayInZurich(),
			amount: ((sumCents(facture.total) - 3) / 100).toFixed(2),
			counterpartyName: 'Menuiserie Exemple',
			details: `Facture ${facture.number}`,
		});
		await ouvrirListe(page);
		await expect(page.getByTestId('reconciliation-row').last()).toHaveAttribute('data-tx-id', String(txId));
		await ligne(page, txId).getByTestId('proposal-gap-treat').click();

		const liste = await ouvrirComptes(page);
		await defilerEnBas(page);
		await expect(liste).toBeInViewport({ ratio: 1 });
		// Et la dernière option se choisit.
		const dernier = comptes[comptes.length - 1];
		await liste.getByRole('option').filter({ hasText: dernier.name }).click();
		await expect(page.getByTestId('gap-panel').locator('input[aria-autocomplete="list"]')).toHaveValue(
			`${dernier.number} — ${dernier.name}`,
		);
		await expect(page.getByTestId('gap-panel-confirm')).toBeEnabled();
	} finally {
		await disposeContextSafe(ctx);
		await setDesignatedAccountsViaApi(page, avant);
	}
});

// ── Données inventées des tests d'affichage ─────────────────────────────────────────────────────────────

type Forme = Record<string, unknown>;

function candidate(over: Forme = {}, total = 1): Forme {
	return {
		candidateType: 'invoice',
		invoiceId: 1,
		supplierInvoiceId: null,
		contactId: 1,
		contactName: 'Menuiserie Exemple',
		invoiceNumber: 'F-2026-0001',
		internalNumber: null,
		invoiceAmount: '100.00',
		invoiceTotalTtc: null,
		invoiceDate: '2026-05-10',
		dueDate: '2026-06-09',
		unpaidReminderFees: '0.00',
		ruleId: null,
		ruleLabel: null,
		ruleMatchType: null,
		counterpartyAccountId: null,
		counterpartyAccountName: null,
		score: { total, amountScore: 1, referenceScore: 0, contactScore: 0 },
		...over,
	};
}

function proposition(tx: number, candidates: Forme[], over: Forme = {}, transaction: Forme = {}): Forme {
	return {
		bankTransactionId: tx,
		transaction: {
			bookingDate: '2026-05-15',
			valueDate: '2026-05-15',
			amount: '100.00',
			currency: 'CHF',
			counterpartyName: 'Menuiserie Exemple',
			details: '',
			...transaction,
		},
		candidates,
		notice: null,
		review: null,
		alreadyBooked: null,
		...over,
	};
}

const MOIS = ['01', '02', '03', '04'];
const LOYERS = MOIS.map((m, i) => ({
	invoiceId: 20 + i,
	invoiceNumber: `F-2026-002${i}`,
	leaseId: 1,
	unitLabel: 'Appartement 3',
	buildingName: 'Résidence des Tilleuls',
	periodStart: `2026-${m}-01`,
	periodEnd: `2026-${m}-28`,
	amountDue: '1500.00',
	dueDate: `2026-${m}-01`,
}));

const loyer = (i: number): Forme =>
	candidate(
		{
			invoiceId: LOYERS[i].invoiceId,
			invoiceNumber: LOYERS[i].invoiceNumber,
			invoiceAmount: '1500.00',
			invoiceDate: LOYERS[i].periodStart,
			dueDate: LOYERS[i].dueDate,
			contactName: 'Alix Perret',
			leaseId: 1,
			leaseKind: 'rent',
			leasePeriodStart: LOYERS[i].periodStart,
			leasePeriodEnd: LOYERS[i].periodEnd,
			openRents: LOYERS,
		},
		0.6,
	);

const REGLE = candidate({
	candidateType: 'rule',
	invoiceId: null,
	contactId: null,
	contactName: null,
	invoiceNumber: null,
	invoiceAmount: null,
	invoiceDate: null,
	dueDate: null,
	unpaidReminderFees: null,
	ruleId: 7,
	ruleLabel: 'Abonnement mensuel de téléphonie et d’accès au réseau',
	ruleMatchType: 'counterparty_contains',
	counterpartyAccountId: 999999,
	counterpartyAccountName: '6510 Téléphone et télécommunications',
	vat: {
		status: 'coded',
		vatCodeId: 999999,
		code: 'EXEMPLE',
		label: 'Impôt préalable sur les charges d’exploitation, taux normal',
		source: 'account',
		method: 'effective',
		taxLine: { accountId: 999999, amount: '7.50', computed: true },
		baseAmount: '92.50',
		category: 'normal',
		role: 'VatRecoverable',
	},
});

const FOURNISSEUR = candidate({
	candidateType: 'supplier_invoice',
	invoiceId: null,
	contactId: null,
	supplierInvoiceId: 5,
	contactName: 'Papeterie Exemple',
	invoiceNumber: 'ABC-123',
	internalNumber: 'FF-2026-001',
	dueDate: null,
	unpaidReminderFees: null,
});

const DEJA = { settlementCount: 0, entryCount: 1, matchedElsewhereCount: 1, providerPostedCount: 1, journalEntryIds: [30] };

/** Une ligne par forme : règle, fournisseur, loyer à choisir, loyers restants, versement déjà comptabilisé. */
const FORMES = [
	proposition(1, [REGLE], {}, { amount: '-100.00', counterpartyName: 'Télécom Exemple' }),
	proposition(2, [FOURNISSEUR], {}, { amount: '-100.00', counterpartyName: 'Papeterie Exemple' }),
	proposition(
		3,
		[loyer(0), candidate({ invoiceId: 90, invoiceNumber: 'F-2026-0090', invoiceAmount: '1500.00' }, 0.6)],
		{ review: { kind: 'choose', reason: 'rent_uncertain' } },
		{ amount: '1500.00', counterpartyName: 'Fondation Exemple', details: 'Loyer, sans autre indication' },
	),
	proposition(4, [loyer(0), loyer(1), loyer(2)], {}, { amount: '1500.00', counterpartyName: 'Alix Perret' }),
	proposition(5, [candidate()], { alreadyBooked: DEJA }),
];

/** Vert, jaune, rouge ; la dernière porte un écart de 0.03. */
const SCORES = [
	proposition(11, [candidate({ invoiceId: 31, invoiceNumber: 'F-2026-0031' }, 0.9)]),
	proposition(12, [candidate({ invoiceId: 32, invoiceNumber: 'F-2026-0032' }, 0.89)]),
	proposition(13, [candidate({ invoiceId: 33, invoiceNumber: 'F-2026-0033' }, 0.69)]),
	proposition(14, [candidate({ invoiceId: 34, invoiceNumber: 'F-2026-0034' }, 0.95)], {}, { amount: '99.97' }),
];

/** Sert `reponse` à toute lecture des propositions ; la fonction rendue change la réponse des suivantes. */
async function servir(page: Page, reponse: Forme[] | 'panne'): Promise<(suivante: Forme[]) => void> {
	let r = reponse;
	await page.route(
		(url) => url.pathname === PROPOSITIONS,
		async (route) => {
			await route.fulfill(
				r === 'panne'
					? { status: 500, json: { error: { code: 'INTERNAL_ERROR', message: 'Erreur interne du serveur' } } }
					: { status: 200, json: { proposals: r, hasMore: false } },
			);
		},
	);
	return (suivante) => {
		r = suivante;
	};
}

/** Ce dont `main` déborde de côté : de côté, c'est lui qui défile, jamais le document (`min-w-[1280px]` du cadre). */
const debord = (page: Page) => page.locator('main').evaluate((m) => m.scrollWidth - m.clientWidth);

test('AC 2 — à 1280 px, les phrases longues passent à la ligne et n’élargissent pas la page', async ({ page }) => {
	const insecable = 'Associationintercommunaledesproprietairesexemple';
	await servir(page, [
		...FORMES,
		proposition(6, [candidate({ contactName: insecable, invoiceAmount: '1234567.89' })], {}, {
			counterpartyName: insecable,
			amount: '1234567.89',
		}),
		proposition(
			7,
			// Quatre fois le mot : plus large que le panneau, il doit s'y couper.
			[71, 72].map((invoiceId) => candidate({ invoiceId, contactName: insecable.repeat(4) })),
			{ review: { kind: 'choose', reason: 'several_customers' } },
		),
		...SCORES,
	]);
	await ouvrirListe(page);
	await expect(page.getByTestId('reconciliation-row')).toHaveCount(11);
	await expect(ligne(page, 1).getByTestId('reconciliation-vat-1-vat')).toBeVisible();
	await expect.poll(() => debord(page), { message: 'la liste' }).toBeLessThanOrEqual(0);

	// Le nom insécable aussi, dans les options du panneau.
	await ligne(page, 7).getByTestId('proposal-review-choose').click();
	await expect(page.getByTestId('invoice-choice-panel')).toContainText(insecable.repeat(4));
	await expect.poll(() => debord(page), { message: 'le panneau de choix' }).toBeLessThanOrEqual(0);

	await ligne(page, 14).getByTestId('proposal-gap-treat').click();
	await expect(page.getByTestId('gap-panel')).toBeVisible();
	await expect.poll(() => debord(page), { message: 'le panneau d’écart' }).toBeLessThanOrEqual(0);
});

test('recette visuelle — chaque état touché, à 1280 px', async ({ page }, testInfo) => {
	await dixComptes(page);

	// Règle et code TVA, facture fournisseur, loyer à choisir, loyers restants, déjà comptabilisée.
	await servir(page, FORMES);
	await ouvrirListe(page);
	await expect(page.getByTestId('reconciliation-row')).toHaveCount(5);
	await capture(page, testInfo, '1-regle-fournisseur-loyer');
	await page.getByTestId('already-booked-warning').scrollIntoViewIfNeeded();
	await capture(page, testInfo, '2-deja-comptabilisee');

	// Les trois scores, le panneau d'écart, puis sa liste de comptes ouverte sur la dernière ligne.
	await page.unrouteAll({ behavior: 'wait' });
	const relire = await servir(page, SCORES);
	await ouvrirListe(page);
	await expect(page.getByTestId('score-badge')).toHaveText(['90%', '89%', '69%', '95%']);
	// Densité : une ligne simple tient sur deux rangs de gestes au plus (l'ancien écran en mesurait 40 px).
	for (const tx of [11, 12, 13]) {
		const boite = await ligne(page, tx).boundingBox();
		expect(boite!.height, `ligne ${tx}`).toBeLessThanOrEqual(60);
	}
	await capture(page, testInfo, '3-scores');
	await ligne(page, 14).getByTestId('proposal-gap-treat').click();
	await expect(page.getByTestId('gap-panel')).toBeVisible();
	await capture(page, testInfo, '4-panneau-ecart');
	await ouvrirComptes(page);
	await defilerEnBas(page);
	await capture(page, testInfo, '5-comptes-derniere-ligne');
	// La liste ouverte couvre *Annuler* : quitter le champ la ferme.
	await page.getByTestId('gap-panel').locator('input[aria-autocomplete="list"]').blur();
	await expect(page.getByRole('listbox')).toHaveCount(0);
	await page.getByTestId('gap-panel-cancel').click();

	// Un lot : une réussite, un échec.
	await page.route(
		(url) => url.pathname === ACCEPTER,
		(route) =>
			route.fulfill({
				status: 200,
				json: {
					accepted: [
						{
							bankTransactionId: 11,
							invoiceId: 31,
							supplierInvoiceId: null,
							journalEntryId: 1,
							score: { total: 0.9, amountScore: 1, referenceScore: 1, contactScore: 0 },
						},
					],
					failed: [{ bankTransactionId: 12, errorCode: 'FISCAL_YEAR_INVALID', details: null }],
				},
			}),
	);
	for (const tx of [11, 12]) await ligne(page, tx).getByTestId('tx-checkbox').check();
	relire([SCORES[1]]);
	await page.getByTestId('reconciliation-accept-btn').click();
	await expect(page.getByTestId('reconciliation-success')).toBeVisible();
	await expect(page.getByTestId('reconciliation-failed')).toBeVisible();
	await capture(page, testInfo, '6-reussite-et-echec');

	await page.unrouteAll({ behavior: 'wait' });
	await servir(page, []);
	await ouvrirListe(page);
	await expect(page.getByTestId('reconciliation-empty')).toBeVisible();
	await capture(page, testInfo, '7-liste-vide');

	await page.unrouteAll({ behavior: 'wait' });
	await servir(page, 'panne');
	await ouvrirListe(page);
	await expect(page.getByTestId('reconciliation-error')).toBeVisible();
	await capture(page, testInfo, '8-liste-illisible');
});
