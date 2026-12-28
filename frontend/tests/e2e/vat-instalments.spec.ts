/**
 * Story 87-5b (T-20 à T-24, AC-1 à AC-14) — l'écran des acomptes du décompte annuel, de bout en bout.
 *
 * ⚠️ C'est le seul test qui voit les corps de l'écran traverser la frontière HTTP : `POST`, `PUT` et
 * `DELETE /api/v1/vat-instalments` (87-5a), la cible `{ kind: 'vat_instalment', id }` de
 * `POST /reconciliation/accept`, et le champ `instalments` du détail d'un décompte (`CLAUDE.md`, § *E2E*).
 *
 * Mise en place par l'API (préréglage `with-company-no-fy`) : exercices Y−1 et Y, inscription depuis
 * le 01.01 de Y−1, années Y−1, Y et Y+1 au **décompte annuel**, méthode effective ; comptes de rôle
 * (TVA due, décompte TVA) ; un compte bancaire lié au compte 1000. Chaque parcours ouvre l'écran avec
 * `?year=` explicite (l'année par défaut vient de l'horloge du navigateur, non du serveur).
 *
 * **Indépendant de la date du jour** : les acomptes saisis « Ouvert » le sont en Y+1, échéances toutes
 * futures ; l'acompte « En retard » reçoit une échéance du 15.01 de Y−1, toujours passée (le statut
 * se lit, il n'est pas calculé ici ; le 15.01 de Y ne l'était pas du 1.1 au 15.1, story 87-6b). Le
 * décompte annuel déposé est celui de Y−1, année terminée.
 *
 * 1. T-20 — saisir trois acomptes par l'écran (le troisième avec une RF invalide d'abord, puis une
 *    échéance inattendue : sa notice sous la ligne) ; modifier le montant du deuxième ; supprimer le
 *    troisième.
 * 2. T-21 — un relevé saisi à la main (débit égal au premier acompte) : la candidate « acompte » au
 *    rapprochement, *Accepter*, l'acompte « Payé » et le lien vers son écriture, la suppression
 *    retirée, la note seule modifiable ; *Annuler le rapprochement* → « Ouvert ».
 * 3. T-22 — le décompte annuel déposé de Y−1 : le panneau des acomptes, le reste à payer, le lien
 *    « Gérer les acomptes », l'avertissement de révocation.
 * 4. T-23 — l'échéancier de Y : le lien « Saisir les acomptes » ouvre l'écran à la bonne année.
 * 5. T-24 — un Lecteur : l’écran sans aucun geste.
 * 6. Story 87-6a2 — T-25 : le bouton *Enregistrer* qui ne bouge pas quand le refus d'échéance part (AC-2 b),
 *    la notice d'écart d'un acompte payé pour un autre montant, sous la ligne et au bilan (AC-7) ; à la fin
 *    de T-22 : l'initiale remplacée par un rectificatif dit que la différence se paie à part (AC-6).
 *
 * Captures (thème clair, AC-13) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier
 * de sortie du test.
 */

import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, authedApiContext, disposeContextSafe, clearAuthStorage } from './helpers/test-state';
import {
	createManualDebitStatementViaApi,
	createUser,
	todayInZurich,
	USER_PASSWORD,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';
import { codesDeRecette, compteDeRole, creerCompte, fileVatReturnViaApi, saisir } from './helpers/vat-form-fixtures';

const TEST_IBAN = 'CH4431999123000889012';
const ANNEE = Number(todayInZurich().slice(0, 4));
const PREC = ANNEE - 1;
const SUIV = ANNEE + 1;

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company-no-fy');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function capturer(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.evaluate(() => window.scrollTo(0, 0));
	await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
}

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Une référence RF (ISO 11649) valide : `RF` + deux chiffres de contrôle + la référence. */
function referenceRf(corps: string): string {
	const enChiffres = `${corps}RF00`.replace(/[A-Z]/g, (c) => String(c.charCodeAt(0) - 55));
	let reste = 0;
	for (const ch of enChiffres) reste = (reste * 10 + Number(ch)) % 97;
	return `RF${String(98 - reste).padStart(2, '0')}${corps}`;
}

type Acompte = { id: number; sequence: number; status: string; amount: string; version: number; paymentEntryId: number | null };

/** Les acomptes d'une année, lus par l'API. */
async function acomptesLus(ctx: APIRequestContext, year: number): Promise<Acompte[]> {
	const r = await ctx.get(`/api/v1/vat-instalments?year=${year}`);
	expect(r.ok(), `acomptes ${year} : ${r.status()}`).toBeTruthy();
	return ((await r.json()) as { instalments: Acompte[] }).instalments;
}

/** Les réglages : exercices, inscription, trois années au décompte annuel, comptes de rôle. */
async function reglages(page: Page) {
	const ctx = await authedApiContext(page);
	try {
		const { vente } = await codesDeRecette(ctx);
		const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
		await compteDeRole(ctx, 'VatSettlement', { number: '2201', name: 'Décompte TVA', accountType: 'Liability' });
		const k = Date.now().toString().slice(-4);
		const produit = await creerCompte(ctx, { number: `36${k}`, name: 'Ventes de la recette des acomptes', accountType: 'Revenue' });
		const tresorerie = await creerCompte(ctx, { number: `16${k}`, name: 'Caisse de la recette des acomptes', accountType: 'Asset' });
		for (const y of [PREC, ANNEE]) {
			const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${y}`, startDate: `${y}-01-01`, endDate: `${y}-12-31` } });
			expect(fy.ok(), `exercice ${y} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${PREC}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const y of [PREC, ANNEE, SUIV]) {
			const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
				data: { method: 'effective', periodicity: 'yearly', consideration: 'agreed', reason: 'Recette E2E' },
			});
			expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
		}
		// Y−1 : une vente de 100'000 + 8'100 de TVA, pour le décompte annuel de T-22.
		await saisir(ctx, {
			entryDate: `${PREC}-03-10`,
			journal: 'Ventes',
			description: 'Vente de la recette des acomptes',
			lines: [
				{ accountId: tresorerie.id, debit: '108100.00', credit: '0.00' },
				{ accountId: produit.id, debit: '0.00', credit: '100000.00', vat: { codeId: vente.id, role: 'base', group: 1 } },
				{ accountId: tvaDue.id, debit: '0.00', credit: '8100.00', vat: { codeId: vente.id, role: 'tax', group: 1 } },
			],
		});
	} finally {
		await disposeContextSafe(ctx);
	}
}

const ligne = (page: Page, sequence: number) => page.locator(`[data-testid="vat-instalment-row"][data-sequence="${sequence}"]`);

/** Saisit un acompte par le panneau : séquence, échéance, montant, RF (vide : aucune). */
async function saisirParLEcran(page: Page, sequence: number, dueDate: string, amount: string, rf = ''): Promise<void> {
	await page.getByTestId('vat-instalments-create').click();
	const panneau = page.getByTestId('vat-instalment-panel');
	await expect(panneau).toBeVisible();
	await panneau.getByTestId('vat-instalment-sequence').selectOption(String(sequence));
	// `DateInput` (charte FO6) : l'échéance se tape à la forme suisse ; elle se lit à la sortie du champ.
	const [a, mo, j] = dueDate.split('-');
	await panneau.getByTestId('vat-instalment-due-date').fill(`${j}.${mo}.${a}`);
	await panneau.getByTestId('vat-instalment-amount').fill(amount);
	if (rf) await panneau.getByTestId('vat-instalment-rf').fill(rf);
}

test('T-20 et T-21 — saisir, modifier, supprimer, payer au rapprochement, annuler', async ({ page }, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	await reglages(page);
	const rf1 = referenceRf(`ACOMPTE${Date.now().toString().slice(-6)}`);

	// T-20 — l'écran de Y+1 : trois échéances légales attendues, rien de saisi.
	await page.goto(`/vat/instalments?year=${SUIV}`);
	await expect(page.getByTestId('vat-instalment-expected-row')).toHaveCount(3);
	await expect(page.getByTestId('vat-instalments-not-yearly')).toHaveCount(0);
	await capturer(page, testInfo, 'a0-attendus-non-saisis');

	// Premier acompte : proposé par l'échéance légale ; le POST porte le corps de l'écran.
	await page.getByTestId('vat-instalment-expected-create').first().click();
	const panneau = page.getByTestId('vat-instalment-panel');
	await expect(panneau.getByTestId('vat-instalment-due-date')).toHaveValue(`30.05.${SUIV}`);
	await panneau.getByTestId('vat-instalment-amount').fill('1’500');
	await panneau.getByTestId('vat-instalment-rf').fill(rf1);
	const post = page.waitForRequest((r) => r.url().endsWith('/api/v1/vat-instalments') && r.method() === 'POST');
	await panneau.getByTestId('vat-instalment-save').click();
	expect((await post).postDataJSON()).toEqual({
		year: SUIV,
		sequence: 1,
		dueDate: `${SUIV}-05-30`,
		amount: '1500',
		rfReference: rf1,
		note: null,
	});
	await expect(panneau).toHaveCount(0);
	await expect(ligne(page, 1)).toHaveAttribute('data-status', 'open');
	await expect(ligne(page, 1)).toHaveAttribute('data-highlighted', 'true');
	await expect(ligne(page, 1).getByTestId('vat-instalment-status')).toHaveText('Ouvert');

	await saisirParLEcran(page, 2, `${SUIV}-08-30`, '1500');
	await page.getByTestId('vat-instalment-save').click();
	await expect(ligne(page, 2)).toHaveAttribute('data-status', 'open');

	// Le troisième : une RF invalide refusée sous son champ, puis corrigée ; une échéance inattendue.
	await saisirParLEcran(page, 3, `${SUIV}-12-15`, '1500', 'RF00INVALIDE');
	await page.getByTestId('vat-instalment-save').click();
	await expect(page.getByTestId('vat-instalment-rf-error')).toBeVisible();
	await capturer(page, testInfo, 'b1-panneau-refus-rf');
	await page.getByTestId('vat-instalment-rf').fill('');
	await page.getByTestId('vat-instalment-save').click();
	await expect(page.getByTestId('vat-instalment-panel')).toHaveCount(0);
	const notice = page.locator('[data-testid="vat-instalment-notices-row"][data-sequence="3"]');
	await expect(notice.getByTestId('vat-instalment-notice')).toHaveAttribute('data-code', 'VAT_INSTALMENT_DUE_DATE_UNEXPECTED');
	await capturer(page, testInfo, 'b2-ligne-enregistree-notice');
	await expect(page.getByTestId('vat-instalment-expected-row')).toHaveCount(0);

	// Modifier le montant du deuxième : le PUT porte le corps complet.
	await ligne(page, 2).getByTestId('vat-instalment-edit').click();
	await page.getByTestId('vat-instalment-amount').fill('1600');
	const put = page.waitForRequest((r) => /\/api\/v1\/vat-instalments\/\d+$/.test(r.url()) && r.method() === 'PUT');
	await page.getByTestId('vat-instalment-save').click();
	const corpsPut = (await put).postDataJSON() as Record<string, unknown>;
	expect(Object.keys(corpsPut).sort()).toEqual(['amount', 'dueDate', 'note', 'rfReference', 'version']);
	expect(corpsPut.amount).toBe('1600');
	await expect(ligne(page, 2)).toContainText('1’600.00');

	// Supprimer le troisième : l'échéance légale revient.
	await ligne(page, 3).getByTestId('vat-instalment-delete').click();
	await page.getByTestId('vat-instalment-dialog-confirm').click();
	await expect(ligne(page, 3)).toHaveCount(0);
	await expect(page.locator('[data-testid="vat-instalment-expected-row"][data-sequence="3"]')).toBeVisible();

	// T-21 — le paiement du premier acompte au rapprochement.
	const bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const importId = await createManualDebitStatementViaApi(page, {
		bankAccountId,
		bookingDate: todayInZurich(),
		amount: '1500.00',
		counterpartyName: 'Administration fédérale des contributions',
		details: `Acompte TVA ${rf1}`,
	});
	let ctx = await authedApiContext(page);
	let acompte1: Acompte;
	let txId = 0;
	try {
		acompte1 = (await acomptesLus(ctx, SUIV)).find((a) => a.sequence === 1)!;
		const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as { transactions: { id: number }[] };
		txId = detail.transactions[0].id;
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	const rang = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
	await expect(rang).toBeVisible({ timeout: 10000 });
	const candidate = rang.getByTestId('candidate-top-1');
	await expect(candidate).toHaveAttribute('data-candidate-type', 'vat_liability');
	await expect(candidate).toHaveAttribute('data-target-kind', 'vat_instalment');
	await expect(candidate).toHaveAttribute('data-target-id', String(acompte1.id));
	await expect(candidate).toContainText(`Paiement de l’acompte TVA ${SUIV} n° 1 — échéance 30.05.${SUIV}`);
	await expect(candidate).not.toContainText('décompte');
	await expect(candidate.getByTestId('candidate-vat-liability-link')).toHaveAttribute(
		'href',
		`/vat/instalments?year=${SUIV}&highlight=${acompte1.id}`,
	);
	await rang.screenshot({ path: capturePath(testInfo, 'e-candidate-acompte') });
	const accept = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept') && r.method() === 'POST');
	await rang.getByTestId('tx-checkbox').check();
	await page.getByTestId('reconciliation-accept-btn').click();
	const envoye = (await accept).postDataJSON() as { proposals?: unknown[] } | unknown[];
	const items = Array.isArray(envoye) ? envoye : (envoye.proposals ?? []);
	expect(items).toContainEqual({ type: 'vat_liability', bankTransactionId: txId, target: { kind: 'vat_instalment', id: acompte1.id } });
	await expect(page.getByTestId('reconciliation-vat-liability-accepted')).toContainText(
		`Acompte TVA ${SUIV} n° 1 — échéance 30.05.${SUIV} : paiement rapproché.`,
	);

	// L'acompte payé : statut, lien vers l'écriture banque ↔ décompte, aucune suppression.
	ctx = await authedApiContext(page);
	let paiement = 0;
	try {
		const a = (await acomptesLus(ctx, SUIV)).find((x) => x.sequence === 1)!;
		expect(a.status).toBe('paid');
		paiement = a.paymentEntryId!;
		// Le deuxième en retard (une échéance passée, posée par l'API), pour la capture (a). Story 87-6b
		// (AC-12 a2) : en Y−1, toujours passée ; le 15.01 de Y ne l'est pas du 1.1 au 15.1.
		const a2 = (await acomptesLus(ctx, SUIV)).find((x) => x.sequence === 2)!;
		const m = await ctx.put(`/api/v1/vat-instalments/${a2.id}`, {
			data: { version: a2.version, dueDate: `${PREC}-01-15`, amount: '1600.00' },
		});
		expect(m.ok(), `retard : ${m.status()} ${await m.text()}`).toBeTruthy();
		// Un troisième ouvert (échéance future), pour que la capture (a) montre les trois statuts.
		const c = await ctx.post('/api/v1/vat-instalments', {
			data: { year: SUIV, sequence: 3, dueDate: `${SUIV}-11-30`, amount: '1500.00' },
		});
		expect(c.status(), `troisième : ${await c.text()}`).toBe(201);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/vat/instalments?year=${SUIV}`);
	await expect(ligne(page, 1)).toHaveAttribute('data-status', 'paid');
	await expect(ligne(page, 1).getByTestId('vat-instalment-status')).toHaveText('Payé');
	await expect(ligne(page, 1).getByTestId('vat-instalment-payment-entry')).toHaveAttribute('href', `/journal-entries/${paiement}`);
	await expect(ligne(page, 1).getByTestId('vat-instalment-delete')).toHaveCount(0);
	await expect(ligne(page, 2)).toHaveAttribute('data-status', 'overdue');
	await expect(ligne(page, 2).getByTestId('vat-instalment-interest')).toContainText(`L’échéance du 15.01.${PREC} est passée`);
	await expect(ligne(page, 3)).toHaveAttribute('data-status', 'open');
	await capturer(page, testInfo, 'a-liste-paye-retard-ouvert');

	// (c) L'acompte payé en modification : la note seule.
	await ligne(page, 1).getByTestId('vat-instalment-edit').click();
	await expect(page.getByTestId('vat-instalment-paid-readonly')).toBeVisible();
	await expect(page.getByTestId('vat-instalment-amount')).toHaveCount(0);
	await page.getByTestId('vat-instalment-note').fill('Payé par l’e-banking');
	await capturer(page, testInfo, 'c-acompte-paye-note');
	const putPaye = page.waitForRequest((r) => /\/api\/v1\/vat-instalments\/\d+$/.test(r.url()) && r.method() === 'PUT');
	await page.getByTestId('vat-instalment-save').click();
	expect((await putPaye).postDataJSON()).toMatchObject({ dueDate: `${SUIV}-05-30`, amount: '1500.00', rfReference: rf1, note: 'Payé par l’e-banking' });
	await expect(ligne(page, 1)).toContainText('Payé par l’e-banking');

	// L'écriture de paiement : banque ↔ compte de décompte.
	await ligne(page, 1).getByTestId('vat-instalment-payment-entry').click();
	await expect(page).toHaveURL(new RegExp(`/journal-entries/${paiement}$`));
	await expect(page.locator('body')).toContainText('2201');

	// Annuler le rapprochement : l'acompte redevient ouvert.
	await page.goto(`/bank-import/${importId}`);
	const tx = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${txId}"]`);
	await tx.getByTestId('detail-tx-cancel-reconciliation').click();
	const dialog = page.getByTestId('reconciliation-cancel-dialog');
	await expect(dialog.getByTestId('reconciliation-cancel-confirm-text')).toContainText(
		`le paiement de l’acompte TVA ${SUIV} n° 1 — échéance 30.05.${SUIV} sera retiré et l’acompte redeviendra à payer`,
	);
	await dialog.screenshot({ path: capturePath(testInfo, 'f-confirmation-annulation') });
	await dialog.getByTestId('reconciliation-cancel-submit').click();
	await expect(dialog).toBeHidden();
	await page.goto(`/vat/instalments?year=${SUIV}`);
	await expect(ligne(page, 1)).toHaveAttribute('data-status', 'open');
	await expect(ligne(page, 1).getByTestId('vat-instalment-delete')).toBeVisible();
});

// Story 87-6a2 (AC-2 b) — le bouton *Enregistrer* ne se déplace pas quand le refus d'échéance disparaît à
// la sortie du champ (place du refus réservée) : mesuré avant et après, sur l'acompte n° 3 de Y+1 (T-20).
// (AC-7) — un paiement d'acompte d'un autre montant : la notice servie `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS`
// sous la ligne proposée et au bilan, en plus de la phrase d'écart.
test('T-25 (87-6a2) — le bouton qui ne bouge pas, et la notice d’écart d’un acompte au rapprochement', async ({ page }, testInfo) => {
	test.setTimeout(240_000);
	await login(page);

	// AC-2 (b) : vider l'échéance, envoyer → refus ; la remplir et quitter le champ → le refus part, le
	// bouton reste où il était.
	await page.goto(`/vat/instalments?year=${SUIV}`);
	await ligne(page, 3).getByTestId('vat-instalment-edit').click();
	const panneau = page.getByTestId('vat-instalment-panel');
	const echeance = panneau.getByTestId('vat-instalment-due-date');
	const enregistrer = panneau.getByTestId('vat-instalment-save');
	// À l'ouverture, `PagePanel` défile en douceur jusqu'au panneau : cette mesure se compare donc au haut du
	// panneau, non à la fenêtre, et les deux positions se lisent dans la même évaluation.
	const dansLePanneau = () =>
		panneau.evaluate((p) => {
			const bouton = p.querySelector('[data-testid="vat-instalment-save"]')!;
			return bouton.getBoundingClientRect().top - p.getBoundingClientRect().top;
		});
	const sansRefus = await dansLePanneau();
	await echeance.fill('');
	await enregistrer.click();
	await expect(panneau.getByTestId('vat-instalment-due-date-error')).toBeVisible();
	await capturer(page, testInfo, '87-6a2-acompte-refus-echeance');
	const avecRefus = await enregistrer.boundingBox();
	const avecRefusDansLePanneau = await dansLePanneau();
	await echeance.fill(`30.11.${SUIV}`);
	await echeance.blur();
	await expect(panneau.getByTestId('vat-instalment-due-date-error')).toHaveCount(0);
	await capturer(page, testInfo, '87-6a2-acompte-refus-parti');
	const apres = await enregistrer.boundingBox();
	expect(avecRefus).not.toBeNull();
	expect(apres!.y).toBe(avecRefus!.y);
	expect(apres!.x).toBe(avecRefus!.x);
	expect(avecRefusDansLePanneau).toBeCloseTo(sansRefus, 0);
	// Revue P1 (L-8) : l'échéance a retrouvé sa valeur d'origine, la saisie n'est donc pas modifiée ;
	// *Annuler* ferme le panneau sans fenêtre de garde, ce que l'on attend ici explicitement.
	await panneau.getByTestId('vat-instalment-cancel').click();
	await expect(panneau).toHaveCount(0);
	await expect(page.getByTestId('unsaved-changes-dialog')).toHaveCount(0);

	// AC-7 : l'acompte n° 1 (RF de T-20, ouvert après l'annulation de T-21) payé 1'550 au lieu de 1'500.
	const ctx = await authedApiContext(page);
	let acompte1: Acompte & { rfReference: string | null };
	let txId = 0;
	let bankAccountId = 0;
	try {
		acompte1 = (await acomptesLus(ctx, SUIV)).find((a) => a.sequence === 1) as Acompte & { rfReference: string | null };
		expect(acompte1.rfReference).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	const importId = await createManualDebitStatementViaApi(page, {
		bankAccountId,
		bookingDate: todayInZurich(),
		amount: '1550.00',
		counterpartyName: 'Administration fédérale des contributions',
		details: `Acompte TVA ${acompte1.rfReference}`,
	});
	const ctx2 = await authedApiContext(page);
	try {
		const detail = (await (await ctx2.get(`/api/v1/bank-imports/${importId}`)).json()) as { transactions: { id: number }[] };
		txId = detail.transactions[0].id;
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	const rang = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
	await expect(rang).toBeVisible({ timeout: 10000 });
	const candidate = rang.getByTestId('candidate-top-1');
	await expect(candidate).toHaveAttribute('data-target-kind', 'vat_instalment');
	await expect(candidate).toHaveAttribute('data-target-id', String(acompte1.id));
	await expect(rang.getByTestId('candidate-vat-liability-gap')).toBeVisible();
	const notice = rang.getByTestId('candidate-vat-liability-notice');
	await expect(notice).toHaveAttribute('data-code', 'VAT_INSTALMENT_PAID_AMOUNT_DIFFERS');
	await expect(notice).not.toHaveText('VAT_INSTALMENT_PAID_AMOUNT_DIFFERS');
	await rang.screenshot({ path: capturePath(testInfo, '87-6a2-candidate-acompte-notice') });
	await rang.getByTestId('tx-checkbox').check();
	await page.getByTestId('reconciliation-accept-btn').click();
	const bilan = page.locator(`[data-testid="reconciliation-vat-liability-accepted-notice"][data-tx-id="${txId}"]`);
	await expect(bilan).toHaveAttribute('data-code', 'VAT_INSTALMENT_PAID_AMOUNT_DIFFERS');
	await capturer(page, testInfo, '87-6a2-bilan-acompte-notice');
});

test('T-22 — le décompte annuel déposé : le panneau des acomptes et la révocation', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const ctx = await authedApiContext(page);
	let returnId = 0;
	try {
		// Un seul acompte de 1'000 pour un impôt de 8'100 : moins de la moitié, l'avertissement.
		const c = await ctx.post('/api/v1/vat-instalments', { data: { year: PREC, sequence: 1, dueDate: `${PREC}-05-30`, amount: '1000.00' } });
		expect(c.status(), `acompte : ${await c.text()}`).toBe(201);
		returnId = await fileVatReturnViaApi(ctx, PREC, 1);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/vat?year=${PREC}&period=1`);
	const panneau = page.getByTestId('vat-return-instalments');
	await expect(panneau).toBeVisible({ timeout: 15000 });
	await expect(panneau.getByTestId('vat-return-instalments-count')).toHaveText('1');
	await expect(panneau.getByTestId('vat-return-instalments-remaining')).toContainText('à payer à l’AFC');
	await expect(panneau.getByTestId('vat-return-instalments-notice')).toHaveAttribute('data-code', 'VAT_INSTALMENTS_TOO_LOW');
	await panneau.scrollIntoViewIfNeeded();
	await panneau.screenshot({ path: capturePath(testInfo, 'g-panneau-decompte-annuel') });
	await panneau.getByTestId('vat-return-instalments-link').click();
	await expect(page).toHaveURL(new RegExp(`/vat/instalments\\?year=${PREC}$`));
	const resume = page.getByTestId('vat-instalments-summary');
	await expect(resume.getByTestId('vat-instalments-annual-return-link')).toHaveAttribute('href', `/vat?returnId=${returnId}`);
	await expect(resume.getByTestId('vat-instalments-notice')).toHaveAttribute('data-code', 'VAT_INSTALMENTS_TOO_LOW');
	await capturer(page, testInfo, 'd-resume-revocation');

	// Story 87-6a2 (AC-6) — un rectificatif déposé : l'initiale remplacée, lue par `?returnId=`, dit que la
	// différence du rectificatif se paie à part ; le rectificatif courant ne le dit pas (aucun panneau des
	// acomptes : `instalments` n'est servi que pour l'initiale).
	const ctx2 = await authedApiContext(page);
	try {
		const lu = await ctx2.get(`/api/v1/vat-returns/${returnId}`);
		const ouverture = await ctx2.post(`/api/v1/vat-returns/${returnId}/reopen`, {
			data: { version: ((await lu.json()) as { version: number }).version, motif: 'Recette E2E du rectificatif (87-6a2)' },
		});
		expect(ouverture.status(), `réouverture : ${await ouverture.text()}`).toBe(200);
		const c = await ctx2.post(`/api/v1/vat-returns/${returnId}/corrections`, {
			data: { version: ((await ouverture.json()) as { version: number }).version },
		});
		expect(c.status(), `rectificatif : ${await c.text()}`).toBe(201);
		const cr = (await c.json()) as { id: number; version: number };
		const f = await ctx2.post(`/api/v1/vat-returns/${cr.id}/file`, { data: { version: cr.version, acknowledgeStale: true } });
		expect(f.status(), `dépôt du rectificatif : ${await f.text()}`).toBe(200);
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.goto(`/vat?returnId=${returnId}`);
	const remplace = page.getByTestId('vat-return-instalments');
	await expect(remplace).toBeVisible({ timeout: 15000 });
	await expect(remplace.getByTestId('vat-return-instalments-superseded-note')).toContainText(
		'la différence du rectificatif se paie à part',
	);
	await remplace.scrollIntoViewIfNeeded();
	await remplace.screenshot({ path: capturePath(testInfo, '87-6a2-initiale-remplacee-mention') });
	await page.goto(`/vat?year=${PREC}&period=1`);
	await expect(page.getByTestId('vat-returns-filed-ledger-note')).toBeVisible({ timeout: 15000 });
	// Revue P1 (L-7) : le rectificatif courant n'a pas de panneau des acomptes (`instalments` n'est servi
	// que pour l'initiale) ; l'absence de la mention seule serait vraie à vide.
	await expect(page.getByTestId('vat-return-instalments')).toHaveCount(0);
	await expect(page.getByTestId('vat-return-instalments-superseded-note')).toHaveCount(0);
});

test('T-23 — l’échéancier mène à l’écran des acomptes de l’année', async ({ page }) => {
	await login(page);
	await page.goto(`/vat/calendar?year=${ANNEE}`);
	const lien = page.getByTestId('vat-calendar-instalments-link');
	await expect(lien).toHaveText('Saisir les acomptes');
	await lien.click();
	await expect(page).toHaveURL(new RegExp(`/vat/instalments\\?year=${ANNEE}$`));
	await expect(page.getByTestId('vat-instalments-year-select')).toHaveValue(String(ANNEE));
});

test('T-24 — un Lecteur : l’écran sans aucun geste', async ({ page }, testInfo) => {
	const lecteur = await createUser(page, 'Consultation');
	await login(page, lecteur, USER_PASSWORD);
	await page.goto(`/vat/instalments?year=${SUIV}`);
	await expect(page.getByTestId('vat-instalments-table')).toBeVisible();
	await expect(page.getByTestId('vat-instalments-create')).toHaveCount(0);
	await expect(page.getByTestId('vat-instalment-edit')).toHaveCount(0);
	await expect(page.getByTestId('vat-instalment-delete')).toHaveCount(0);
	await expect(page.getByTestId('vat-instalment-expected-create')).toHaveCount(0);
	await capturer(page, testInfo, 'h-lecteur');
});
