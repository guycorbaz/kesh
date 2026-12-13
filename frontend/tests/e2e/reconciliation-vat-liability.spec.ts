/**
 * Story tva4b-6 (AC-1 à AC-21, T9) — le paiement d'un décompte de TVA au rapprochement, l'écriture de
 * décompte sur sa fiche, la concordance et les postes ouverts, de bout en bout.
 *
 * ⚠️ C'est le seul test qui voit la cible `{ kind, id }` traverser la frontière HTTP, de la
 * proposition (`candidateType: 'vat_liability'`) à `POST /reconciliation/accept` (le corps de
 * l'écran) et à l'annulation (`CLAUDE.md`, § *E2E*).
 *
 * Mise en place par l'API (préréglage `with-company`, patron de `vat-return-settlement.spec.ts`) :
 * jeu suisse, inscription, année précédente en méthode effective, trimestrielle, convenue ; comptes
 * de rôle (TVA due, impôt préalable, décompte TVA). Les périodes de la spec — le **2e** et le **3e
 * trimestre de l'année précédente** — ne sont employées ni par `vat-returns.spec.ts` ni par
 * `vat-return-correction.spec.ts` ni par `vat-return-settlement.spec.ts` (4e trimestre). Un décompte
 * déposé ne se supprime pas (`VAT_RETURN_IMMUTABLE`) : la spec ne défait que ce qui se défait
 * (rapprochement, import).
 *
 * 1. Le parcours : décompte du T2 déposé, PDF du portail joint, comptabilisé (`settleVatReturnViaApi`
 *    de tva4b-5), référence RF et montant confirmés ; un relevé CAMT synthétique
 *    (`camt053_v04_minimal.xml` réécrite en `DBIT`, la référence RF du décompte dans
 *    `<Strd><CdtrRefInf><Ref>`) ; *Réconciliation* → la ligne proposée → *Accepter* → bilan, décompte
 *    payé, `vat_return.paid` ; la fiche de l'écriture de décompte (bandeau, lien, motif,
 *    *Voir les justificatifs* → le PDF du portail, choisi d'office parmi les deux pièces) ; le bloc des écritures écartées de la concordance du T2 ;
 *    la ligne du compte de décompte aux postes ouverts ; *Annuler le rapprochement* → le décompte de
 *    nouveau à payer, `vat_return.payment_cancelled`, la ligne revient ; la comptabilisation annulée
 *    (revue de code P1, Q-0-5) : la ligne et le panneau de paiement avertissent que le décompte n'est
 *    pas encore comptabilisé.
 * 2. Une écriture de décompte datée hors de sa période (C-0-8) : la concordance de la période de la
 *    date liste l'écart, avec le lien vers son décompte (AC-13).
 *
 * Les états que le parcours n'atteint pas (écart, montant seul, remboursement) sont rendus pour leur
 * seule capture par une réponse du serveur modifiée dans le test (`page.route`) ; rien n'y est
 * accepté. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier
 * de sortie du test.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import AxeBuilder from '@axe-core/playwright';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, authedApiContext, disposeContextSafe, clearAuthStorage } from './helpers/test-state';
import { todayInZurich, wiredBankAccountViaApi } from './helpers/api-fixtures';
import {
	codesDeRecette,
	compteDeRole,
	creerCompte,
	fileVatReturnViaApi,
	saisir,
	settleVatReturnViaApi,
} from './helpers/vat-form-fixtures';

const FIXTURE = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fixtures', 'camt053_v04_minimal.xml');
const TEST_IBAN = 'CH4431999123000889012';
/** Le PDF du portail joint au dépôt (synthétique, patron de `vat-return-documents.spec.ts`). */
const PDF = Buffer.from('%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n% confirmation du portail, recette\n%%EOF\n');

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/**
 * Une référence RF (ISO 11649) valide et unique : `RF` + deux chiffres de contrôle + la référence.
 * Le contrôle : la référence suivie de `RF00` (lettres en nombres, A = 10), modulo 97, et 98 moins le reste.
 */
function referenceRf(corps: string): string {
	const enChiffres = `${corps}RF00`.replace(/[A-Z]/g, (c) => String(c.charCodeAt(0) - 55));
	let reste = 0;
	for (const ch of enChiffres) reste = (reste * 10 + Number(ch)) % 97;
	return `RF${String(98 - reste).padStart(2, '0')}${corps}`;
}

/** Les réglages communs : exercices, inscription, années, comptes de rôle, codes ; rend les comptes. */
async function reglages(ctx: APIRequestContext, prec: number, annee: number, k: string) {
	const { vente, achat } = await codesDeRecette(ctx);
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const prealable = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
	const decompte = await compteDeRole(ctx, 'VatSettlement', { number: '2201', name: 'Décompte TVA', accountType: 'Liability' });
	const produit = await creerCompte(ctx, { number: `36${k}`, name: 'Ventes de la recette TVA', accountType: 'Revenue' });
	const charge = await creerCompte(ctx, { number: `46${k}`, name: 'Charges de la recette TVA', accountType: 'Expense' });
	const tresorerie = await creerCompte(ctx, { number: `16${k}`, name: 'Caisse de la recette TVA', accountType: 'Asset' });
	const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { startDate: string; endDate: string }[];
	for (const y of [prec, annee]) {
		if (!exercices.some((e) => e.startDate <= `${y}-01-01` && `${y}-12-31` <= e.endDate)) {
			const fy = await ctx.post('/api/v1/fiscal-years', { data: { name: `Exercice ${y}`, startDate: `${y}-01-01`, endDate: `${y}-12-31` } });
			expect(fy.ok(), `exercice ${y} : ${fy.status()} ${await fy.text()}`).toBeTruthy();
		}
	}
	// Les réglages déjà posés (second test de la spec) ne se reposent pas : une année réglée se modifie
	// sous sa version, et une année dont une période est déposée ne se modifie plus.
	const inscriptions = (await (await ctx.get('/api/v1/vat-settings')).json()) as {
		registrations?: unknown[];
		years?: { year: number }[];
	};
	const anneesReglees = new Set((inscriptions.years ?? []).map((y) => y.year));
	if (!inscriptions.registrations || inscriptions.registrations.length === 0) {
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${prec}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
	}
	for (const y of [prec, annee].filter((an) => !anneesReglees.has(an))) {
		const a = await ctx.put(`/api/v1/vat-settings/years/${y}`, {
			data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed', reason: 'Recette E2E' },
		});
		expect(a.ok(), `année ${y} : ${a.status()} ${await a.text()}`).toBeTruthy();
	}
	return { vente, achat, tvaDue, prealable, decompte, produit, charge, tresorerie };
}

/** Une vente de 1000 + 81 et un achat de 200 + 16.20, datés dans le mois donné : TVA nette 64.80. */
async function operations(ctx: APIRequestContext, c: Awaited<ReturnType<typeof reglages>>, mois: string): Promise<void> {
	const vat = (codeId: number, role: string) => ({ codeId, role, group: 1 });
	await saisir(ctx, {
		entryDate: `${mois}-10`,
		journal: 'Ventes',
		description: 'Vente de la recette TVA',
		lines: [
			{ accountId: c.tresorerie.id, debit: '1081.00', credit: '0.00' },
			{ accountId: c.produit.id, debit: '0.00', credit: '1000.00', vat: vat(c.vente.id, 'base') },
			{ accountId: c.tvaDue.id, debit: '0.00', credit: '81.00', vat: vat(c.vente.id, 'tax') },
		],
	});
	await saisir(ctx, {
		entryDate: `${mois}-20`,
		journal: 'Achats',
		description: 'Achat de la recette TVA',
		lines: [
			{ accountId: c.charge.id, debit: '200.00', credit: '0.00', vat: vat(c.achat.id, 'base') },
			{ accountId: c.prealable.id, debit: '16.20', credit: '0.00', vat: vat(c.achat.id, 'tax') },
			{ accountId: c.tresorerie.id, debit: '0.00', credit: '216.20' },
		],
	});
}

/** Le décompte, lu par l'API. */
async function decompteLu(ctx: APIRequestContext, id: number): Promise<{ version: number; paymentEntryId: number | null }> {
	const r = await ctx.get(`/api/v1/vat-returns/${id}`);
	expect(r.ok(), `décompte ${id} : ${r.status()}`).toBeTruthy();
	const b = (await r.json()) as { version: number; paymentEntryId?: number | null };
	return { version: b.version, paymentEntryId: b.paymentEntryId ?? null };
}

/** Les actions d'audit d'un décompte, lues par l'API. */
async function actionsAuditees(ctx: APIRequestContext, id: number): Promise<string[]> {
	const r = await ctx.get(`/api/v1/audit-log?entityType=vat_return&entityId=${id}`);
	expect(r.ok(), `journal d’audit : ${r.status()}`).toBeTruthy();
	return ((await r.json()).items as { action: string }[]).map((i) => i.action);
}

/** Importe un relevé d'un débit de `montant` portant la référence `rf` ; rend l'import et la transaction. */
async function importerReleve(ctx: APIRequestContext, bankAccountId: number, montant: string, rf: string, unique: string) {
	let xml = fs.readFileSync(FIXTURE, 'utf8');
	const remplacements: [string, string][] = [
		['STMT-2026-05-001', `STMT-TVA4B6-${unique}`],
		['BANK-TX-42', `BANK-TX-TVA4B6-${unique}`],
		['E2E-2026-05-001', `E2E-TVA4B6-${unique}`],
		[
			'<Amt Ccy="CHF">1234.56</Amt>\n        <CdtDbtInd>CRDT</CdtDbtInd>',
			`<Amt Ccy="CHF">${montant}</Amt>\n        <CdtDbtInd>DBIT</CdtDbtInd>`,
		],
		['<Nm>Acme SA</Nm>', `<Nm>Administration fédérale des contributions ${unique}</Nm>`],
		['<Dbtr>', '<Cdtr>'],
		['</Dbtr>', '</Cdtr>'],
		['<DbtrAcct>', '<CdtrAcct>'],
		['</DbtrAcct>', '</CdtrAcct>'],
		['<Ref>RF18539007547034</Ref>', `<Ref>${rf}</Ref>`],
	];
	for (const [de, vers] of remplacements) {
		expect(xml.includes(de), `fixture : « ${de} » introuvable`).toBeTruthy();
		xml = xml.replace(de, vers);
	}
	const imported = await ctx.post('/api/v1/bank-imports', {
		multipart: {
			bankAccountId: bankAccountId.toString(),
			file: { name: `tva-${unique}.xml`, mimeType: 'application/xml', buffer: Buffer.from(xml, 'utf8') },
			confirmBalanceMismatch: 'true',
			confirmDuplicateFile: 'true',
		},
	});
	expect(imported.status(), await imported.text()).toBe(201);
	const importId = ((await imported.json()) as { id: number }).id;
	const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
		transactions: Array<{ id: number; amount: string }>;
	};
	expect(detail.transactions).toHaveLength(1);
	return { importId, txId: detail.transactions[0].id };
}

test('payer un décompte de TVA au rapprochement : proposition, acceptation, fiche, justificatifs, concordance, postes ouverts, annulation', async ({
	page,
}, testInfo) => {
	test.setTimeout(300_000);
	await login(page);
	const annee = Number(todayInZurich().slice(0, 4));
	const prec = annee - 1;
	const unique = `${Date.now()}`.slice(-8);
	const k = unique.slice(-4);
	const rf = referenceRf(`TVA${unique}`);

	let returnId = 0;
	let settlementEntryId = 0;
	let decompteCompteId = 0;
	let bankAccountId = 0;
	let importId = 0;
	let txId = 0;
	let ctx = await authedApiContext(page);
	try {
		const c = await reglages(ctx, prec, annee, k);
		decompteCompteId = c.decompte.id;
		await operations(ctx, c, `${prec}-05`);
		returnId = await fileVatReturnViaApi(ctx, prec, 2);
		// Revue de code P1 (L2) — le XML envoyé d'abord, le PDF du portail ensuite : la liste des
		// justificatifs les montre dans l'ordre du serveur, et le PDF y est sélectionné d'office (C-6-9).
		const xmlDepot = await ctx.get(`/api/v1/vat-returns/${returnId}/xml`);
		expect(xmlDepot.status(), `XML du dépôt : ${xmlDepot.status()}`).toBe(200);
		const pieceXml = await ctx.post(`/api/v1/vat-returns/${returnId}/documents`, {
			multipart: {
				kind: 'xml_sent',
				file: { name: `depot-t2-${unique}.xml`, mimeType: 'application/xml', buffer: Buffer.from(await xmlDepot.body()) },
			},
		});
		expect(pieceXml.status(), `pièce XML : ${await pieceXml.text()}`).toBe(201);
		const piece = await ctx.post(`/api/v1/vat-returns/${returnId}/documents`, {
			multipart: {
				kind: 'portal_pdf',
				file: { name: `portail-t2-${unique}.pdf`, mimeType: 'application/pdf', buffer: PDF },
			},
		});
		expect(piece.status(), `pièce : ${await piece.text()}`).toBe(201);
		settlementEntryId = await settleVatReturnViaApi(ctx, returnId);
		const { version } = await decompteLu(ctx, returnId);
		const p = await ctx.put(`/api/v1/vat-returns/${returnId}/payment`, {
			data: { version, rfReference: rf, amountDue: '64.80' },
		});
		expect(p.ok(), `paiement : ${p.status()} ${await p.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	bankAccountId = await wiredBankAccountViaApi(page, TEST_IBAN);
	ctx = await authedApiContext(page);
	try {
		({ importId, txId } = await importerReleve(ctx, bankAccountId, '64.80', rf, unique));
	} finally {
		await disposeContextSafe(ctx);
	}
	const periode = `Trimestre 2 de ${prec}`;

	try {
		// (1) La ligne proposée : badge, libellé, lien vers le décompte, montant, RF.
		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
		await expect(ligne).toBeVisible({ timeout: 10000 });
		const candidate = ligne.getByTestId('candidate-top-1');
		await expect(candidate).toHaveAttribute('data-candidate-type', 'vat_liability');
		await expect(candidate).toHaveAttribute('data-target-kind', 'vat_return');
		await expect(candidate).toHaveAttribute('data-target-id', String(returnId));
		await expect(candidate).toContainText(`Paiement du décompte TVA ${periode}`);
		await expect(candidate).toContainText('64.80');
		await expect(candidate.getByTestId('candidate-vat-liability-link')).toHaveAttribute('href', `/vat?returnId=${returnId}`);
		await expect(ligne.getByTestId('candidate-vat-liability-badge')).toHaveText('TVA');
		await expect(ligne.getByTestId('candidate-vat-liability-gap')).toHaveCount(0);
		await expect(ligne.getByTestId('candidate-vat-liability-amount-only')).toHaveCount(0);
		const contraste = await new AxeBuilder({ page })
			.withRules(['color-contrast'])
			.include(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`)
			.analyze();
		expect(contraste.violations).toEqual([]);
		await ligne.screenshot({ path: capturePath(testInfo, '01-ligne-proposee') });

		// (2) à (4) Les états que le parcours n'atteint pas, pour leur seule capture : la réponse des
		// propositions modifiée dans le test (écart, montant seul, remboursement). Revue de code P1 (L1) :
		// chaque variante est un état que le serveur produit — le score suit la note (référence 0,60,
		// montant 0,40), l'écart suit le montant confirmé, et un remboursement se propose contre un
		// crédit, sans référence RF (donc au montant seul).
		type Prop = { transaction: { amount: string }; candidates: { score: Record<string, number>; vatLiability: Record<string, unknown> }[] };
		const note = (reference: number, montant: number) => ({
			total: reference * 0.6 + montant * 0.4,
			amountScore: montant,
			referenceScore: reference,
			contactScore: 0,
		});
		const variantes: [string, (p: Prop) => void][] = [
			[
				'02-ligne-ecart',
				(p) => ((p.candidates[0].vatLiability.amountDue = '69.80'), (p.candidates[0].vatLiability.amountGap = '-5.00'), (p.candidates[0].score = note(1, 0))),
			],
			['03-ligne-montant-seul', (p) => ((p.candidates[0].vatLiability.referenceMatched = false), (p.candidates[0].score = note(0, 1)))],
			[
				'04-ligne-remboursement',
				(p) => {
					const v = p.candidates[0].vatLiability;
					((v.amountDue = '-64.80'), (v.direction = 'refund'), (v.rfReference = null), (v.referenceMatched = false));
					p.candidates[0].score = note(0, 1);
					p.transaction.amount = '64.80';
				},
			],
		];
		for (const [nom, modifier] of variantes) {
			await page.route('**/api/v1/reconciliation/proposals*', async (route) => {
				const reponse = await route.fetch();
				const corps = await reponse.json();
				for (const prop of corps.proposals) {
					if (prop.bankTransactionId === txId && prop.candidates?.[0]?.vatLiability) modifier(prop as Prop);
				}
				await route.fulfill({ response: reponse, json: corps });
			});
			await page.reload();
			await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
			await expect(ligne).toBeVisible({ timeout: 10000 });
			if (nom === '02-ligne-ecart') {
				await expect(ligne.getByTestId('candidate-vat-liability-gap')).toContainText('est inférieur de 5.00');
				await expect(ligne.getByTestId('score-badge')).toHaveText('60%');
			} else if (nom === '03-ligne-montant-seul') {
				await expect(ligne.getByTestId('candidate-vat-liability-amount-only')).toContainText('aucune référence RF correspondante');
				await expect(ligne.getByTestId('score-badge')).toHaveText('40%');
			} else {
				await expect(ligne.getByTestId('score-badge')).toHaveText('40%');
				await expect(ligne.getByTestId('candidate-top-1')).toContainText(`Remboursement du décompte TVA ${periode}`);
				await expect(ligne.getByTestId('candidate-vat-liability-amount-only')).toContainText('aucune référence RF n’a été confirmée');
			}
			await ligne.screenshot({ path: capturePath(testInfo, nom) });
			await page.unroute('**/api/v1/reconciliation/proposals*');
		}
		await page.reload();
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		await expect(ligne).toBeVisible({ timeout: 10000 });

		// (5) Accepter : le corps porte la cible ; le bilan nomme le décompte ; le décompte est payé.
		const corps = page.waitForRequest((r) => r.url().includes('/api/v1/reconciliation/accept') && r.method() === 'POST');
		await ligne.getByTestId('tx-checkbox').check();
		await page.getByTestId('reconciliation-accept-btn').click();
		const envoye = (await corps).postDataJSON() as { proposals?: unknown[] } | unknown[];
		const items = Array.isArray(envoye) ? envoye : (envoye.proposals ?? []);
		expect(items).toContainEqual({ type: 'vat_liability', bankTransactionId: txId, target: { kind: 'vat_return', id: returnId } });
		await expect(page.getByTestId('reconciliation-success')).toHaveText(/^\s*1\s+opération\(s\) réussie\(s\)\.\s*$/);
		const bilan = page.getByTestId('reconciliation-vat-liability-accepted');
		await expect(bilan).toContainText(`Décompte TVA ${periode} : paiement rapproché.`);
		await expect(ligne).toHaveCount(0);
		await page.getByTestId('reconciliation-proposals').screenshot({ path: capturePath(testInfo, '05-bilan') });
		ctx = await authedApiContext(page);
		try {
			expect((await decompteLu(ctx, returnId)).paymentEntryId).not.toBeNull();
			expect(await actionsAuditees(ctx, returnId)).toContain('vat_return.paid');
		} finally {
			await disposeContextSafe(ctx);
		}

		// (7) La fiche de l'écriture de décompte : bandeau, lien, motif ; (8) les justificatifs.
		await page.goto(`/journal-entries/${settlementEntryId}`);
		const bandeau = page.getByTestId('entry-vat-settlement');
		await expect(bandeau).toContainText(`Écriture de décompte de la TVA — ${periode}`);
		await expect(page.getByTestId('entry-vat-settlement-link')).toHaveAttribute('href', `/vat?returnId=${returnId}`);
		await expect(page.getByTestId('reverse-blocked-reason')).toContainText("l'écriture de décompte d'un décompte de TVA");
		await expect(page.getByTestId('edit-entry')).toHaveCount(0);
		await expect(page.getByTestId('reverse-entry')).toHaveCount(0);
		await expect(page.getByTestId('line-attributes-open')).toHaveCount(0);
		// Revue de code P1 (M2) — datée de la période déposée, elle porte le lien du gel de TVA, sans
		// la phrase « … sinon, passez une écriture correctrice » (le motif dit le seul remède).
		await expect(page.getByTestId('edit-permission-vat-return-link')).toHaveAttribute('href', `/vat?returnId=${returnId}`);
		await expect(page.getByTestId('edit-permission-vat-return-remedy')).toHaveCount(0);
		await expect(page.locator('body')).not.toContainText('écriture correctrice');
		await page.screenshot({ path: capturePath(testInfo, '07-fiche-ecriture-de-decompte'), fullPage: true });
		await expect(page.getByTestId('entry-documents-open')).toHaveText('Voir les justificatifs');
		await page.getByTestId('entry-documents-open').click();
		const frame = page.getByTestId('document-preview-frame');
		await expect(frame).toHaveAttribute('title', `portail-t2-${unique}.pdf`);
		// Revue de code P1 (L2) — les deux pièces du dépôt listées, dans l'ordre du serveur (le XML
		// d'abord), le PDF du portail sélectionné d'office et libellé précisément (C-6-9, C-6-21).
		// ⚠️ Limite de la capture : le navigateur sans tête ne rend pas le PDF dans le cadre (cadre
		// blanc) ; le `title` du cadre et la sélection de la liste sont ce qui se vérifie.
		const liste = page.getByTestId('entry-documents-list');
		await expect(liste.getByRole('button')).toHaveCount(2);
		await expect(liste.getByRole('button').nth(0)).toContainText(`Pièce du décompte TVA (XML envoyé) — depot-t2-${unique}.xml`);
		const choisie = liste.locator('[aria-current="true"]');
		await expect(choisie).toHaveCount(1);
		await expect(choisie).toContainText(`Pièce du décompte TVA (PDF du portail) — portail-t2-${unique}.pdf`);
		await page.getByRole('dialog').screenshot({ path: capturePath(testInfo, '08-justificatifs') });
		await page.keyboard.press('Escape');
		await expect(page.getByRole('dialog')).toBeHidden();

		// (10) La concordance du T2 : l'écriture de décompte, datée dans sa période, est écartée et nommée.
		await page.goto(`/vat?year=${prec}&period=2`);
		const bloc = page.getByTestId('vat-concordance-settlement-entries');
		await expect(bloc).toBeVisible({ timeout: 15000 });
		const ecartee = bloc.getByTestId('vat-concordance-settlement-entry');
		await expect(ecartee).toHaveCount(1);
		await expect(ecartee).toContainText('en vigueur');
		await expect(ecartee.locator(`a[href="/vat?returnId=${returnId}"]`)).toContainText(periode);
		await bloc.evaluate((el) => el.scrollIntoView({ block: 'center' }));
		await bloc.screenshot({ path: capturePath(testInfo, '10-concordance-ecritures-ecartees') });

		// (11) Les postes ouverts du compte de décompte : la pièce d'une ligne mène au décompte.
		await page.goto(`/open-items?accountId=${decompteCompteId}`);
		const lienPiece = page.locator(`[data-testid="open-items-document-link"][href="/vat?returnId=${returnId}"]`).first();
		await expect(lienPiece).toBeVisible({ timeout: 15000 });
		await expect(lienPiece).toContainText('décompte TVA');
		await lienPiece.locator('xpath=ancestor::tr').screenshot({ path: capturePath(testInfo, '11-poste-ouvert-decompte') });

		// (6) Annuler le rapprochement, depuis le détail de l'import.
		await page.goto(`/bank-import/${importId}`);
		const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${txId}"]`);
		await expect(row.getByTestId('detail-tx-status')).toHaveText('Rapprochée');
		await row.getByTestId('detail-tx-cancel-reconciliation').click();
		const dialog = page.getByTestId('reconciliation-cancel-dialog');
		const texte = dialog.getByTestId('reconciliation-cancel-confirm-text');
		await expect(texte).toContainText(`le paiement du décompte TVA ${periode} sera retiré et le décompte redeviendra à payer`);
		await expect(dialog.getByTestId('reconciliation-cancel-vat')).toHaveCount(0);
		const contrasteDialogue = await new AxeBuilder({ page })
			.withRules(['color-contrast'])
			.include('[data-testid="reconciliation-cancel-dialog"]')
			.analyze();
		expect(contrasteDialogue.violations).toEqual([]);
		await dialog.screenshot({ path: capturePath(testInfo, '06-dialogue-annulation') });
		await dialog.getByTestId('reconciliation-cancel-submit').click();
		await expect(dialog).toBeHidden();
		await expect(row.getByTestId('detail-tx-status')).toHaveText('À rapprocher');
		ctx = await authedApiContext(page);
		try {
			expect((await decompteLu(ctx, returnId)).paymentEntryId).toBeNull();
			expect(await actionsAuditees(ctx, returnId)).toContain('vat_return.payment_cancelled');
		} finally {
			await disposeContextSafe(ctx);
		}

		// La ligne revient, le même décompte proposé.
		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		await expect(page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`).getByTestId('candidate-top-1')).toHaveAttribute(
			'data-target-id',
			String(returnId),
			{ timeout: 10000 },
		);
		await expect(ligne.getByTestId('candidate-vat-liability-not-settled')).toHaveCount(0);

		// Revue de code P1 (Q-0-5) — la comptabilisation annulée (par l'API) : le décompte déposé non
		// comptabilisé reste proposé, sans refus ; la ligne et le panneau de paiement l'avertissent et
		// renvoient à *Comptabiliser*.
		ctx = await authedApiContext(page);
		try {
			const { version } = await decompteLu(ctx, returnId);
			const annule = await ctx.delete(`/api/v1/vat-returns/${returnId}/settlement`, { data: { version } });
			expect(annule.status(), `annulation de la comptabilisation : ${await annule.text()}`).toBe(200);
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.reload();
		await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
		await expect(ligne.getByTestId('candidate-top-1')).toHaveAttribute('data-target-id', String(returnId), { timeout: 10000 });
		const avis = ligne.getByTestId('candidate-vat-liability-not-settled');
		await expect(avis).toContainText('Ce décompte n’est pas encore comptabilisé');
		await expect(avis.getByTestId('candidate-vat-liability-settle-link')).toHaveAttribute('href', `/vat?returnId=${returnId}`);
		const contrasteAvis = await new AxeBuilder({ page })
			.withRules(['color-contrast'])
			.include(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`)
			.analyze();
		expect(contrasteAvis.violations).toEqual([]);
		await ligne.screenshot({ path: capturePath(testInfo, '12-ligne-decompte-non-comptabilise') });
		await page.goto(`/vat?returnId=${returnId}`);
		const avisPanneau = page.getByTestId('vat-return-payment-not-settled').first();
		await expect(avisPanneau).toBeVisible({ timeout: 15000 });
		await expect(avisPanneau).toContainText('Ce décompte n’est pas encore comptabilisé');
		await expect(avisPanneau.getByTestId('vat-return-payment-settle-link')).toHaveText('Comptabiliser');
		await expect(page.getByTestId('vat-return-settle').first()).toBeVisible();
		await avisPanneau
			.locator('xpath=ancestor::section[1]')
			.screenshot({ path: capturePath(testInfo, '13-panneau-paiement-non-comptabilise') });
	} finally {
		ctx = await authedApiContext(page);
		try {
			await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
			await ctx.delete(`/api/v1/bank-imports/${importId}`);
		} finally {
			await disposeContextSafe(ctx);
		}
	}
});

test('une écriture de décompte datée hors de sa période : l’écart de la concordance mène à son décompte', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const annee = Number(todayInZurich().slice(0, 4));
	const prec = annee - 1;
	const k = `${Date.now()}`.slice(-4);
	let returnId = 0;
	const ctx = await authedApiContext(page);
	try {
		const c = await reglages(ctx, prec, annee, k);
		await operations(ctx, c, `${prec}-08`);
		returnId = await fileVatReturnViaApi(ctx, prec, 3);
		// La comptabilisation datée du 4e trimestre (C-0-8 : permise, avec un avertissement).
		const lu = await ctx.get(`/api/v1/vat-returns/${returnId}/settlement?date=${prec}-11-15`);
		expect(lu.status(), await lu.text()).toBe(200);
		const vue = (await lu.json()) as { version: number; proposal: { date: string; fingerprint: string } };
		expect(vue.proposal.date).toBe(`${prec}-11-15`);
		const r = await ctx.post(`/api/v1/vat-returns/${returnId}/settlement`, {
			data: { version: vue.version, date: vue.proposal.date, fingerprint: vue.proposal.fingerprint },
		});
		expect(r.status(), await r.text()).toBe(200);
	} finally {
		await disposeContextSafe(ctx);
	}

	await page.goto(`/vat?year=${prec}&period=4`);
	const ecart = page.locator('[data-testid="vat-concordance-discrepancy"][data-kind="SETTLEMENT_ENTRY_OF_OTHER_PERIOD"]').first();
	await expect(ecart).toBeVisible({ timeout: 15000 });
	await expect(ecart).toContainText('Écriture de décompte d’une autre période');
	const lien = ecart.getByTestId('vat-concordance-settlement-link');
	await expect(lien).toHaveAttribute('href', `/vat?returnId=${returnId}`);
	await expect(lien).toContainText(`Trimestre 3 de ${prec}`);
	await ecart.evaluate((el) => el.scrollIntoView({ block: 'center' }));
	await page.getByTestId('vat-concordance-table').screenshot({ path: capturePath(testInfo, '09-concordance-ecart-autre-periode') });
});
