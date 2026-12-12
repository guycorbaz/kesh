import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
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
 * `fileVatReturnViaApi`. *Proposer depuis le PDF du portail* n'est pas joué ici : aucune pièce de
 * fixture lisible n'est livrée (D-2 (d)) ; Vitest le couvre.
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
	let ctx = await authedApiContext(page);
	try {
		const { vente: codeVente, achat } = await codesDeRecette(ctx);
		codeVenteId = codeVente.id;
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
		await compteDeRole(ctx, 'VatSettlement', { number: '2201', name: 'Décompte TVA', accountType: 'Liability' });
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
	ctx = await authedApiContext(page);
	try {
		const e = (await (await ctx.get(`/api/v1/journal-entries/${entryId}`)).json()) as { lines: unknown[] };
		expect(e.lines).toHaveLength(3);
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

	// (c) Référence RF invalide → message sous le champ, rien d'enregistré.
	await paiement.getByTestId('vat-return-payment-edit').click();
	await paiement.getByTestId('vat-return-payment-rf').fill('RF19539007547034');
	await paiement.getByTestId('vat-return-payment-amount').fill('64.85');
	await paiement.getByTestId('vat-return-payment-save').click();
	await expect(paiement.getByTestId('vat-return-payment-rf-error')).toBeVisible();
	await paiement.screenshot({ path: capturePath(testInfo, '13-rf-refusee') });

	// (d) Référence valide (normalisée par le serveur) et montant : écart signalé, statut servi.
	await paiement.getByTestId('vat-return-payment-rf').fill('RF18 5390 0754 7034');
	await paiement.getByTestId('vat-return-payment-save').click();
	await expect(paiement.getByTestId('vat-return-payment-form')).toHaveCount(0);
	await expect(paiement.getByTestId('vat-return-payment-notices')).toBeVisible();
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toHaveAttribute('data-value', 'RF18539007547034');
	await expect(paiement.getByTestId('vat-return-payment-rf-value')).toContainText('RF18 5390 0754 7034');
	await expect(paiement.getByTestId('vat-return-payment-status')).toHaveAttribute('data-status', /^(open|overdue)$/);
	await paiement.screenshot({ path: capturePath(testInfo, '12-ecart-signale') });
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
});
