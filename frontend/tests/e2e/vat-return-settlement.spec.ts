import path from 'node:path';
import { test, expect, type APIRequestContext, type Locator, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import {
	codesDeRecette,
	compteDeRole,
	creerCompte,
	fileVatReturnViaApi,
	saisir,
	settleVatReturnViaApi,
} from './helpers/vat-form-fixtures';

/**
 * Story tva4b-5 (AC-18, AC-19, C-5-12) — comptabiliser et payer un décompte de TVA depuis l'écran
 * *Mensuel → Décompte TVA* : *Comptabiliser…* (aperçu, date hors période, confirmation, lien vers
 * l'écriture de décompte), *Annuler la comptabilisation…* (contre-passation), la référence RF
 * refusée puis enregistrée avec un écart signalé, le statut servi, le delta d'un rectificatif, et la
 * vue du Lecteur. Les traces d'audit de chaque geste se lisent par l'API.
 *
 * Mise en place par l'API (préréglage `with-company`) : jeu suisse, inscription, année précédente
 * en méthode effective, trimestrielle, convenue ; comptes de rôle (TVA due, impôt préalable,
 * décompte TVA) ; au 4e trimestre de l'année précédente, une vente et un achat codés ; dépôt par
 * `fileVatReturnViaApi`. *Proposer depuis le PDF du portail* n'est pas joué contre une pièce : aucune
 * pièce de fixture lisible n'est livrée (D-2 (d)) ; Vitest le couvre. Deux états que le parcours
 * n'atteint pas sont rendus pour leur seule capture (AC-18, (4) et (11)) par une réponse du serveur
 * modifiée dans le test (`page.route`), le reste de la page étant réel : un écart d'arrondi sans
 * compte, et une proposition trouvée dans le PDF ; rien n'y est enregistré.
 *
 * Un seul test séquentiel, état partagé ; aucun nettoyage (un décompte déposé fige l'année).
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de
 * sortie du test.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/**
 * Capture d'un panneau centré dans la fenêtre : sans cela, la barre de recherche fixe du haut de
 * page recouvre son titre (revue de code P1, L-8).
 */
async function captureCentree(cible: Locator, chemin: string): Promise<void> {
	await cible.evaluate((el) => el.scrollIntoView({ block: 'center' }));
	await cible.screenshot({ path: chemin });
}

/** Les lignes d'une écriture, lues par l'API : compte, débit et crédit en nombres. */
async function lignesDeLEcriture(ctx: APIRequestContext, id: number) {
	const r = await ctx.get(`/api/v1/journal-entries/${id}`);
	expect(r.ok(), `écriture ${id} : ${r.status()}`).toBeTruthy();
	const e = (await r.json()) as {
		reversesEntryId: number | null;
		reversedByEntryId: number | null;
		lines: { accountId: number; debit: string; credit: string }[];
	};
	const lignes = e.lines
		.map((l) => ({ accountId: l.accountId, debit: Number(l.debit), credit: Number(l.credit) }))
		.sort((a, b) => a.accountId - b.accountId);
	return { reversesEntryId: e.reversesEntryId, reversedByEntryId: e.reversedByEntryId, lignes };
}

/** Les actions d'audit d'un décompte, lues par l'API. */
async function actionsAuditees(ctx: APIRequestContext, id: number): Promise<string[]> {
	const r = await ctx.get(`/api/v1/audit-log?entityType=vat_return&entityId=${id}`);
	expect(r.ok(), `journal d’audit : ${r.status()}`).toBeTruthy();
	return ((await r.json()).items as { action: string }[]).map((i) => i.action);
}

test('comptabiliser et payer un décompte TVA : aperçu, écriture, annulation, référence RF, rectificatif, Lecteur', async ({ page }, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	const annee = Number(todayInZurich().slice(0, 4));
	const prec = annee - 1;
	const k = Date.now().toString().slice(-5);

	let returnId = 0;
	let produitId = 0;
	let tresorerieId = 0;
	let tvaDueId = 0;
	let codeVenteId = 0;
	let prealableId = 0;
	let decompteId = 0;
	let ctx = await authedApiContext(page);
	try {
		const { vente: codeVente, achat } = await codesDeRecette(ctx);
		codeVenteId = codeVente.id;
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
		const decompte = await compteDeRole(ctx, 'VatSettlement', { number: '2201', name: 'Décompte TVA', accountType: 'Liability' });
		prealableId = prealable.id;
		decompteId = decompte.id;
		const produit = await creerCompte(ctx, { number: `38${k}`, name: 'Ventes de conseils', accountType: 'Revenue' });
		const charge = await creerCompte(ctx, { number: `48${k}`, name: 'Charges de conseils', accountType: 'Expense' });
		const tresorerie = await creerCompte(ctx, { number: `12${k}`, name: 'Banque du décompte', accountType: 'Asset' });
		produitId = produit.id;
		tresorerieId = tresorerie.id;
		tvaDueId = tvaDue.id;
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { startDate: string; endDate: string }[];
		for (const y of [prec, annee]) {
			if (!exercices.some((e) => e.startDate <= `${y}-01-01` && `${y}-12-31` <= e.endDate)) {
				const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${y}`, startDate: `${y}-01-01`, endDate: `${y}-12-31` } });
				expect(fy.ok(), `exercice ${y} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
			}
		}
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${prec}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const y of [prec, annee]) {
			const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
			});
			expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
		}
		const vat = (codeId: number, role: string) => ({ codeId, role, group: 1 });
		await saisir(ctx, {
			entryDate: `${prec}-11-10`,
			journal: 'Ventes',
			description: 'Vente de conseils',
			lines: [
				{ accountId: tresorerie.id, debit: '1081.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '1000.00', vat: vat(codeVente.id, 'base') },
				{ accountId: tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(codeVente.id, 'tax') },
			],
		});
		await saisir(ctx, {
			entryDate: `${prec}-11-20`,
			journal: 'Achats',
			description: 'Achat de conseils',
			lines: [
				{ accountId: charge.id, debit: '200.00', credit: '0.00', vat: vat(achat.id, 'base') },
				{ accountId: prealable.id, debit: '16.20', credit: '0.00', vat: vat(achat.id, 'tax') },
				{ accountId: tresorerie.id, debit: '0.00', credit: '216.20' },
			],
		});
		returnId = await fileVatReturnViaApi(ctx, prec, 4);
	} finally {
		await disposeContextSafe(ctx);
	}

	const panneau = page.getByTestId('vat-return-settlement');
	const paiement = page.getByTestId('vat-return-payment');
	const dialogue = page.getByTestId('vat-return-settle-dialog');

	// (1) Non comptabilisé ; (10) paiement vide.
	await page.goto(`/vat?year=${prec}&period=4`);
	await expect(page.getByTestId('vat-return-settlement-pending')).toBeVisible();
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toContainText('non saisie');
	await panneau.screenshot({ path: capturePath(testInfo, '01-non-comptabilise') });
	await paiement.screenshot({ path: capturePath(testInfo, '10-paiement-vide') });

	// (4) Compte d'arrondi manquant, pour sa seule capture : la proposition servie, à laquelle le
	// test ajoute un écart d'arrondi sans compte et son blocage (message du catalogue fr-CH).
	const routeDuDecompte = `**/api/v1/vat-returns/${returnId}/settlement*`;
	await page.route(routeDuDecompte, async (route) => {
		if (route.request().method() !== 'GET') return route.fallback();
		const reponse = await route.fetch();
		const vue = await reponse.json();
		vue.proposal.rounding = { amount: '0.01', accountId: null, proposedAccountId: null };
		// Revue de code P2 (L-1) : ce que le vrai serveur rend quand le compte d'arrondi manque — la table
		// de l'écriture est vide (`decompte_ecriture.rs`, `CompteDArrondiManquant` → table vide).
		vue.proposal.lines = [];
		vue.proposal.totals = { debit: '0.00', credit: '0.00' };
		vue.proposal.settlementAmount = '0.00';
		vue.proposal.blockers = [
			...vue.proposal.blockers,
			{
				code: 'VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING',
				params: {},
				message:
					'L’arrondi aux 5 centimes laisse un écart : choisissez le compte où le passer, ou demandez à un administrateur de désigner le compte de différences d’arrondi dans Administration → Facturation.',
			},
		];
		await route.fulfill({ response: reponse, json: vue });
	});
	await page.getByTestId('vat-return-settle').click();
	await expect(dialogue.getByTestId('vat-return-settle-rounding')).toBeVisible();
	await expect(dialogue.getByTestId('vat-return-settle-blockers')).toContainText('L’arrondi aux 5 centimes laisse un écart');
	await expect(dialogue.getByTestId('vat-return-settle-confirm')).toBeDisabled();
	await dialogue.screenshot({ path: capturePath(testInfo, '04-arrondi-manquant') });
	await dialogue.getByTestId('vat-return-settle-close').click();
	await expect(dialogue).toBeHidden();
	await page.unroute(routeDuDecompte);

	// (a) Comptabiliser… → aperçu : une ligne par compte de TVA et le compte de décompte.
	await page.getByTestId('vat-return-settle').click();
	await expect(dialogue).toBeVisible();
	const lignes = dialogue.getByTestId('vat-return-settle-line');
	await expect(lignes).toHaveCount(3);
	await expect(dialogue.locator('[data-testid="vat-return-settle-line"][data-kind="settlement"]')).toHaveCount(1);
	await expect(dialogue.getByTestId('vat-return-settle-amount')).toContainText('64.80 à payer à l’AFC');
	await expect(dialogue.getByTestId('vat-return-settle-date')).toHaveValue(`${prec}-12-31`);
	await dialogue.screenshot({ path: capturePath(testInfo, '02-apercu') });

	// (3) Date hors période : l'avertissement du serveur, puis retour à la fin de la période.
	await dialogue.getByTestId('vat-return-settle-date').fill(`${annee}-01-15`);
	await dialogue.getByTestId('vat-return-settle-date').blur();
	await expect(dialogue.getByTestId('vat-return-settle-warnings')).toBeVisible();
	await dialogue.screenshot({ path: capturePath(testInfo, '03-date-hors-periode') });
	await dialogue.getByTestId('vat-return-settle-date').fill(`${prec}-12-31`);
	await dialogue.getByTestId('vat-return-settle-date').blur();
	await expect(dialogue.getByTestId('vat-return-settle-warnings')).toHaveCount(0);
	await expect(dialogue.getByTestId('vat-return-settle-confirm')).toBeEnabled();
	await dialogue.getByTestId('vat-return-settle-confirm').click();
	await expect(dialogue).toBeHidden();

	// (6) Comptabilisé, avec le lien ; l'écriture porte les lignes de l'aperçu.
	const lien = page.getByTestId('vat-return-settlement-entry');
	await expect(lien).toBeVisible();
	await panneau.screenshot({ path: capturePath(testInfo, '06-comptabilise') });
	const href = (await lien.getAttribute('href')) ?? '';
	const entryId = Number(href.split('/').pop());
	expect(entryId).toBeGreaterThan(0);
	// Les lignes de l'aperçu : la TVA due soldée au débit, l'impôt préalable au crédit, le solde au
	// compte de décompte.
	const lignesAttendues = [
		{ accountId: tvaDueId, debit: 81, credit: 0 },
		{ accountId: prealableId, debit: 0, credit: 16.2 },
		{ accountId: decompteId, debit: 0, credit: 64.8 },
	].sort((a, b) => a.accountId - b.accountId);
	ctx = await authedApiContext(page);
	try {
		const e = await lignesDeLEcriture(ctx, entryId);
		expect(e.lignes).toEqual(lignesAttendues);
	} finally {
		await disposeContextSafe(ctx);
	}
	await lien.click();
	await expect(page).toHaveURL(new RegExp(`/journal-entries/${entryId}$`));

	// (b) Annuler la comptabilisation… → confirmation sans champ → Comptabiliser… revient.
	await page.goto(`/vat?year=${prec}&period=4`);
	await page.getByTestId('vat-return-settlement-cancel').click();
	const annulation = page.getByTestId('vat-return-settlement-cancel-dialog');
	await expect(annulation).toBeVisible();
	await expect(annulation.locator('input, textarea')).toHaveCount(0);
	await annulation.screenshot({ path: capturePath(testInfo, '07-confirmation-annulation') });
	await page.getByTestId('vat-return-settlement-cancel-confirm').click();
	await expect(page.getByTestId('vat-return-settle')).toBeVisible();
	await expect(page.getByTestId('vat-return-settlement-entry')).toHaveCount(0);
	// L'écriture inverse existe au journal : elle contre-passe l'écriture de décompte, ligne à ligne.
	ctx = await authedApiContext(page);
	try {
		const origine = await lignesDeLEcriture(ctx, entryId);
		expect(origine.reversedByEntryId, 'écriture de décompte contre-passée').toBeTruthy();
		const inverse = await lignesDeLEcriture(ctx, origine.reversedByEntryId!);
		expect(inverse.reversesEntryId).toBe(entryId);
		expect(inverse.lignes).toEqual(lignesAttendues.map((l) => ({ accountId: l.accountId, debit: l.credit, credit: l.debit })));
	} finally {
		await disposeContextSafe(ctx);
	}

	// (11) Proposition du PDF du portail, pour sa seule capture : la réponse servie, à laquelle le
	// test ajoute une référence et un montant trouvés ; Annuler referme sans rien enregistrer.
	const routeDeLaProposition = `**/api/v1/vat-returns/${returnId}/payment/proposal`;
	await page.route(routeDeLaProposition, async (route) => {
		const reponse = await route.fetch();
		const p = await reponse.json();
		p.rfReference = { status: 'proposed', value: 'RF18539007547034', formatted: 'RF18 5390 0754 7034', source: 'text', documentId: 1, candidates: [] };
		p.amountDue = { status: 'proposed', value: '64.80', direction: 'payment', source: 'qr_bill', documentId: 1, matchesComputed: true, candidates: [] };
		p.notices = [];
		await route.fulfill({ response: reponse, json: p });
	});
	await paiement.getByTestId('vat-return-payment-edit').click();
	await paiement.getByTestId('vat-return-payment-propose').click();
	await expect(paiement.getByTestId('vat-return-payment-proposed')).toBeVisible();
	await expect(paiement.getByTestId('vat-return-payment-rf')).toHaveValue('RF18539007547034');
	await expect(paiement.getByTestId('vat-return-payment-amount')).toHaveValue('64.80');
	await captureCentree(paiement, capturePath(testInfo, '11-proposition-pdf'));
	await paiement.getByTestId('vat-return-payment-cancel').click();
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toContainText('non saisie');
	await page.unroute(routeDeLaProposition);

	// (c) Référence RF invalide → message sous le champ, rien d'enregistré.
	await paiement.getByTestId('vat-return-payment-edit').click();
	await paiement.getByTestId('vat-return-payment-rf').fill('RF19539007547034');
	await paiement.getByTestId('vat-return-payment-amount').fill('64.85');
	await paiement.getByTestId('vat-return-payment-save').click();
	await expect(paiement.getByTestId('vat-return-payment-rf-error')).toBeVisible();
	await captureCentree(paiement, capturePath(testInfo, '13-rf-refusee'));

	// (d) Référence vide : acceptée, avec l'avertissement du serveur ; rien n'est bloqué.
	await paiement.getByTestId('vat-return-payment-rf').fill('');
	await paiement.getByTestId('vat-return-payment-save').click();
	await expect(paiement.getByTestId('vat-return-payment-form')).toHaveCount(0);
	await expect(paiement.locator('[data-testid="vat-return-payment-notice"][data-code="VAT_RF_REFERENCE_MISSING"]')).toBeVisible();
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toContainText('non saisie');
	await expect(paiement.getByTestId('vat-return-payment-amount-value')).toContainText('64.85 à payer à l’AFC');

	// (d) Référence valide (normalisée par le serveur) et montant : écart signalé, statut servi.
	await paiement.getByTestId('vat-return-payment-edit').click();
	// Prérempli du montant confirmé tel que servi (« 64.8500 », quatre décimales) : sa valeur seule compte.
	expect(Number(await paiement.getByTestId('vat-return-payment-amount').inputValue())).toBe(64.85);
	await paiement.getByTestId('vat-return-payment-rf').fill('RF18 5390 0754 7034');
	await paiement.getByTestId('vat-return-payment-save').click();
	await expect(paiement.getByTestId('vat-return-payment-form')).toHaveCount(0);
	await expect(paiement.getByTestId('vat-return-payment-notices')).toBeVisible();
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toHaveAttribute('data-value', 'RF18539007547034');
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toContainText('RF18 5390 0754 7034');
	await expect(paiement.getByTestId('vat-return-payment-status')).toHaveAttribute('data-status', /^(open|overdue)$/);
	await captureCentree(paiement, capturePath(testInfo, '12-ecart-signale'));
	await page.reload();
	await expect(paiement.getByTestId('vat-return-payment-amount-value')).toContainText('64.85 à payer à l’AFC');
	await paiement.screenshot({ path: capturePath(testInfo, '14-statut-paiement') });

	// Traces d'audit de chaque geste.
	ctx = await authedApiContext(page);
	try {
		const actions = await actionsAuditees(ctx, returnId);
		for (const a of ['vat_return.settled', 'vat_return.settlement_cancelled', 'vat_return.payment_set']) {
			expect(actions, `trace ${a}`).toContain(a);
		}
		// Le décompte comptabilisé de nouveau, puis rouvert : un rectificatif qui ajoute une vente.
		await settleVatReturnViaApi(ctx, returnId);
		const v = (await (await ctx.get(`/api/v1/vat-returns/${returnId}`)).json()) as { version: number };
		const ro = await ctx.post(`/api/v1/vat-returns/${returnId}/reopen`, { data: { version: v.version, motif: 'Vente oubliée' } });
		expect(ro.ok(), `réouverture : ${ro.status()} ${await ro.text()}`).toBeTruthy();
		await saisir(ctx, {
			entryDate: `${prec}-12-10`,
			journal: 'Ventes',
			description: 'Vente oubliée',
			lines: [
				{ accountId: tresorerieId, debit: '108.10', credit: '0.00' },
				{ accountId: produitId, debit: '0.00', credit: '100.00', vat: { codeId: codeVenteId, role: 'base', group: 1 } },
				{ accountId: tvaDueId, debit: '0.00', credit: '8.10', vat: { codeId: codeVenteId, role: 'tax', group: 1 } },
			],
		});
		const v2 = (await (await ctx.get(`/api/v1/vat-returns/${returnId}`)).json()) as { version: number };
		const c = await ctx.post(`/api/v1/vat-returns/${returnId}/corrections`, { data: { version: v2.version } });
		expect(c.status(), `rectificatif : ${await c.text()}`).toBe(201);
		const brouillon = (await c.json()) as { id: number; version: number };
		const f = await ctx.post(`/api/v1/vat-returns/${brouillon.id}/file`, { data: { version: brouillon.version } });
		expect(f.status(), `dépôt du rectificatif : ${await f.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx);
	}

	// (5) Le delta du rectificatif : seule la différence, l'écriture de la version 1 citée.
	await page.goto(`/vat?year=${prec}&period=4`);
	await page.getByTestId('vat-return-settle').click();
	await expect(dialogue).toBeVisible();
	await expect(dialogue.getByTestId('vat-return-settle-delta')).toContainText('la version 1 a déjà été comptabilisée');
	await expect(dialogue.getByTestId('vat-return-settle-amount')).toContainText('8.10 à payer à l’AFC');
	await dialogue.screenshot({ path: capturePath(testInfo, '05-delta-rectificatif') });
	await dialogue.getByTestId('vat-return-settle-confirm').click();
	await expect(page.getByTestId('vat-return-settlement-entry')).toBeVisible();

	// (e) Lecteur : aucun bouton d'écriture ; le lien et le paiement se lisent.
	const consultation = await createUser(page, 'Consultation');
	await login(page, consultation, USER_PASSWORD);
	await page.goto(`/vat?year=${prec}&period=4`);
	await expect(page.getByTestId('vat-return-settlement-entry')).toBeVisible();
	await expect(paiement.getByTestId('vat-return-payment-status')).toBeVisible();
	for (const t of ['vat-return-settle', 'vat-return-settlement-cancel', 'vat-return-payment-edit']) {
		await expect(page.getByTestId(t)).toHaveCount(0);
	}
	await page.screenshot({ path: capturePath(testInfo, '15-lecteur'), fullPage: true });

	// (16) Story tva4b-7 (solde, entrée 13 du relevé de la dette) : un décompte déposé puis rouvert,
	// jamais comptabilisé, dit qu'il est rouvert — non « pas déposé » ; le texte est celui du
	// catalogue servi (`error-vat-return-not-filed-settlement-reopened`), jamais recopié ici.
	await login(page);
	ctx = await authedApiContext(page);
	let rouvert = '';
	try {
		const cat = await ctx.get('/api/v1/i18n/messages');
		expect(cat.ok()).toBeTruthy();
		const { messages } = (await cat.json()) as { messages: Record<string, string> };
		rouvert = messages['error-vat-return-not-filed-settlement-reopened'];
		expect(rouvert, 'la clé du décompte rouvert doit être servie par le catalogue').toBeTruthy();
		const t3 = await fileVatReturnViaApi(ctx, prec, 3);
		const v3 = (await (await ctx.get(`/api/v1/vat-returns/${t3}`)).json()) as { version: number };
		const ro3 = await ctx.post(`/api/v1/vat-returns/${t3}/reopen`, { data: { version: v3.version, motif: 'Recette E2E' } });
		expect(ro3.ok(), `réouverture T3 : ${ro3.status()} ${await ro3.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/vat?year=${prec}&period=3`);
	const avis = page.getByTestId('vat-return-settlement-not-filed');
	await expect(avis).toHaveText(rouvert);
	await expect(avis).not.toContainText('pas déposé');
	await captureCentree(panneau, capturePath(testInfo, '16-rouvert-non-comptabilise'));
});
