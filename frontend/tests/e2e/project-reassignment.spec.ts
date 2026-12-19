/**
 * Story 36-16a (#1167) — changer le compte analytique d'une facture client, même payée, depuis
 * sa fiche.
 *
 * Montage par l'API, en Administrateur (l'utilisateur de l'E2E) : deux comptes analytiques, une
 * facture de 100.— sans TVA au premier, validée et réglée entièrement. Puis, au navigateur : le
 * geste, le libellé changé, et — par `GET /journal-entries/{id}` — toutes les lignes de la vente et
 * du règlement au nouveau compte (la valeur qui traverse la frontière HTTP). Second scénario : le
 * même geste derrière un verrou des livres posé après la vente — avertissement, *Confirmer*,
 * succès.
 *
 * Nettoyage : le verrou est levé en `finally` (session Administrateur ; une clé est refusée), et
 * un `beforeAll` lève tout verrou résiduel d'un run interrompu, pour que la suite ne reste pas
 * verrouillée.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import path from 'node:path';
import { expect, test, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createManualCreditStatementViaApi,
	createUser,
	invoiceVersionViaApi,
	todayInZurich,
	USER_PASSWORD,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

type Ctx = Awaited<ReturnType<typeof authedApiContext>>;

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.screenshot({ path: capturePath(testInfo, `36-16a-${name}`), fullPage: true });
}

async function releaseBooksLock(ctx: Ctx): Promise<void> {
	await ctx.post('/api/v1/companies/current/books-lock/release', {
		data: { through: null, motif: 'Fin du test E2E 36-16a' },
	});
}

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	// Un verrou laissé par un run interrompu verrouillerait toute la suite.
	const page = await browser.newPage();
	try {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			await releaseBooksLock(ctx);
		} finally {
			await disposeContextSafe(ctx);
		}
	} finally {
		await page.close();
	}
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

function uniq(prefix: string): string {
	return `${prefix}${Date.now() % 1_000_000}${Math.floor(Math.random() * 100)}`;
}

async function createProject(ctx: Ctx, code: string): Promise<{ id: number; code: string }> {
	const res = await ctx.post('/api/v1/projects', { data: { code, name: `Compte ${code}` } });
	expect(res.ok(), `compte analytique ${code} : ${res.status()}`).toBeTruthy();
	return { id: (await res.json()).id as number, code };
}

/** Une facture de 100.— sans TVA au compte `projectId`, validée et réglée entièrement. */
async function paidInvoice(page: Page, ctx: Ctx, projectId: number, date: string): Promise<number> {
	const id = await validatedInvoice(page, ctx, projectId, date);
	const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as {
		id: number;
		number: string;
	}[];
	const caisse = accounts.find((a) => a.number === '1000');
	expect(caisse, 'compte 1000 du seed').toBeTruthy();
	const settled = await ctx.post(`/api/v1/invoices/${id}/settlements`, {
		data: {
			settlementType: 'internal_account',
			accountId: caisse!.id,
			amount: '100.00',
			settledOn: date,
			version: await invoiceVersionViaApi(ctx, id),
		},
	});
	expect(settled.ok(), `règlement : ${settled.status()} ${await settled.text()}`).toBeTruthy();
	return id;
}

/** Une facture de 100.— sans TVA au compte `projectId`, validée (Story 43-6 : extraite). */
async function validatedInvoice(
	page: Page,
	ctx: Ctx,
	projectId: number,
	date: string,
): Promise<number> {
	const contactId = await createContactWithAddressViaApi(page, uniq('Client Analytique '));
	const created = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: date,
			projectId,
			lines: [{ description: 'Prestation', quantity: '1', unitPrice: '100.00', vatRate: '0' }],
		},
	});
	expect(created.ok(), `facture : ${created.status()}`).toBeTruthy();
	const id = (await created.json()).id as number;
	const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
	expect(validated.ok(), `validation : ${validated.status()}`).toBeTruthy();
	return id;
}

/** Le compte analytique de chaque ligne des écritures de la facture (vente et règlement). */
async function lineProjects(ctx: Ctx, invoiceId: number): Promise<(number | null)[]> {
	const invoice = await (await ctx.get(`/api/v1/invoices/${invoiceId}`)).json();
	const settlements = (await (
		await ctx.get(`/api/v1/invoices/${invoiceId}/settlements`)
	).json()) as { journalEntryId: number }[];
	const ids = [invoice.journalEntryId as number, ...settlements.map((s) => s.journalEntryId)];
	expect(ids).toHaveLength(2);
	const out: (number | null)[] = [];
	for (const id of ids) {
		const res = await ctx.get(`/api/v1/journal-entries/${id}`);
		expect(res.ok(), `écriture ${id} : ${res.status()}`).toBeTruthy();
		const entry = await res.json();
		for (const line of entry.lines as { projectId: number | null }[]) out.push(line.projectId);
	}
	return out;
}

async function chooseAndSave(page: Page, invoiceId: number, projectId: number): Promise<void> {
	await page.getByTestId('invoice-reassign-project-button').click();
	const select = page.getByTestId(`project-reassign-select-${invoiceId}`);
	await expect(page.getByTestId('project-reassign-save')).toBeDisabled();
	await select.selectOption(String(projectId));
	await page.getByTestId('project-reassign-save').click();
}

test('une facture payée change de compte analytique, toutes ses écritures avec elle', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const p = await createProject(ctx, uniq('P'));
		const q = await createProject(ctx, uniq('Q'));
		const id = await paidInvoice(page, ctx, p.id, ajouterJoursIso(todayInZurich(), -10));
		expect(await lineProjects(ctx, id)).toEqual([p.id, p.id, p.id, p.id]);

		await page.goto(`/invoices/${id}`);
		await expect(page.getByTestId('invoice-project')).toContainText(p.code);
		await page.getByTestId('invoice-reassign-project-button').click();
		await capture(page, testInfo, 'dialogue');
		await page.getByTestId(`project-reassign-select-${id}`).selectOption(String(q.id));
		await page.getByTestId('project-reassign-save').click();

		await expect(page.getByTestId('invoice-project')).toContainText(q.code);
		await expect(page.getByTestId('project-reassign-save')).toHaveCount(0);
		await capture(page, testInfo, 'succes');
		expect(await lineProjects(ctx, id)).toEqual([q.id, q.id, q.id, q.id]);
	} finally {
		await disposeContextSafe(ctx);
	}
});

// Revue P1 (A-6) — la variante « Exercice clos : <nom> » de l'avertissement, pour la capture. ⚠️ La
// réponse `409` est SIMULÉE dans le navigateur (`page.route`) : clore un exercice par la route
// demande un exercice suivant et un bilan, sur une base partagée entre specs. Le `409` réel, ses
// `details` et le nom de l'exercice clos en cause sont éprouvés par les tests Rust
// (`a_closed_fiscal_year_is_for_the_admin_in_session_only`,
// `an_open_year_followed_by_a_closed_one_is_exposed`) ; ici, seul le rendu.
test('capture — avertissement d’exercice clos (409 simulé dans le navigateur)', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id = 0;
	let q = { id: 0, code: '' };
	try {
		const p = await createProject(ctx, uniq('P'));
		q = await createProject(ctx, uniq('Q'));
		id = await paidInvoice(page, ctx, p.id, ajouterJoursIso(todayInZurich(), -10));
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.route('**/api/v1/invoices/*/reassign-project', (route) =>
		route.fulfill({
			status: 409,
			contentType: 'application/json',
			body: JSON.stringify({
				error: {
					code: 'PROJECT_REASSIGNMENT_CLOSED_PERIOD',
					message: 'Confirmez pour continuer.',
					details: { entryCount: 1, fiscalYears: ['Exercice 2025'], lockedThrough: null },
				},
			}),
		}),
	);
	await page.goto(`/invoices/${id}`);
	await chooseAndSave(page, id, q.id);
	await expect(page.getByTestId('project-reassign-warning-fiscal-years')).toContainText(
		'Exercice 2025',
	);
	await expect(page.getByTestId('project-reassign-warning-entries')).toContainText('Une écriture');
	await capture(page, testInfo, 'avertissement-exercice-clos');
});

test('rôle Lecture : la fiche d’une facture payée n’a pas le bouton', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id = 0;
	try {
		const p = await createProject(ctx, uniq('P'));
		id = await paidInvoice(page, ctx, p.id, ajouterJoursIso(todayInZurich(), -10));
	} finally {
		await disposeContextSafe(ctx);
	}
	const lecteur = await createUser(page, 'Consultation');
	await page.goto('/login');
	await page.fill('#username', lecteur);
	await page.fill('#password', USER_PASSWORD);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	await page.goto(`/invoices/${id}`);
	await expect(page.getByTestId('invoice-project')).toBeVisible();
	await expect(page.getByTestId('invoice-reassign-project-button')).toHaveCount(0);
	await capture(page, testInfo, 'lecture-sans-bouton');
});

test('derrière le verrou des livres : avertissement, Confirmer, succès', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	const today = todayInZurich();
	const lockedThrough = ajouterJoursIso(today, -1);
	try {
		const p = await createProject(ctx, uniq('P'));
		const q = await createProject(ctx, uniq('Q'));
		const id = await paidInvoice(page, ctx, p.id, ajouterJoursIso(today, -10));
		const lock = await ctx.post('/api/v1/companies/current/books-lock', {
			data: { through: lockedThrough },
		});
		expect(lock.ok(), `verrou : ${lock.status()} ${await lock.text()}`).toBeTruthy();

		await page.goto(`/invoices/${id}`);
		await chooseAndSave(page, id, q.id);
		const warning = page.getByTestId('project-reassign-warning');
		await expect(warning).toBeVisible();
		const [y, m, d] = lockedThrough.split('-');
		await expect(page.getByTestId('project-reassign-warning-locked')).toContainText(
			`${d}.${m}.${y}`,
		);
		// Le décompte se lit dans sa ligne : tout l'avertissement porte aussi la date du verrou.
		await expect(page.getByTestId('project-reassign-warning-entries')).toHaveText(/^2 écritures/);
		await capture(page, testInfo, 'avertissement');
		await page.getByTestId('project-reassign-confirm').click();

		await expect(page.getByTestId('invoice-project')).toContainText(q.code);
		expect(await lineProjects(ctx, id)).toEqual([q.id, q.id, q.id, q.id]);
	} finally {
		await releaseBooksLock(ctx);
		await disposeContextSafe(ctx);
	}
});

// Story 43-6 (#823, #1167) — une facture réglée par un règlement groupé (une ou plusieurs factures
// par un même virement, Story 101-9b) : le geste est refusé (`409 PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`) et le dialogue affiche le message de
// l'API, sans avertissement ni *Confirmer* ; aucune ligne ne change. C'est la valeur réelle du
// serveur qui traverse la frontière (aucune simulation). Capture : `43-6-refus-groupe`.
test('une facture réglée en groupe : le refus s’affiche, rien ne change', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	const today = todayInZurich();
	let txId = 0;
	let importId = 0;
	try {
		const p = await createProject(ctx, uniq('P'));
		const q = await createProject(ctx, uniq('Q'));
		const a = await validatedInvoice(page, ctx, p.id, today);
		const b = await validatedInvoice(page, ctx, p.id, today);
		const bankAccountId = await wiredBankAccountViaApi(page, 'CH4431999123000889012');
		({ importId, txId } = await createManualCreditStatementViaApi(ctx, {
			bankAccountId,
			bookingDate: today,
			amount: '200.00',
			counterpartyName: uniq('Client groupe '),
			details: uniq('Règlement groupé 43-6 '),
		}));
		const accepted = await ctx.post('/api/v1/reconciliation/accept', {
			data: {
				bankAccountId,
				proposals: [{ type: 'invoice_group', bankTransactionId: txId, invoiceIds: [a, b] }],
			},
		});
		const body = await accepted.json();
		expect(body.failed, `groupe : ${JSON.stringify(body)}`).toEqual([]);
		const before = await lineProjects(ctx, a);

		await page.goto(`/invoices/${a}`);
		await chooseAndSave(page, a, q.id);
		const error = page.getByTestId('project-reassign-error');
		await expect(error).toContainText('réglée par un règlement groupé');
		await expect(page.getByTestId('project-reassign-warning')).toHaveCount(0);
		await expect(page.getByTestId('project-reassign-confirm')).toHaveCount(0);
		await page.screenshot({ path: capturePath(testInfo, '43-6-refus-groupe'), fullPage: true });

		expect(await lineProjects(ctx, a)).toEqual(before);
		const fiche = await (await ctx.get(`/api/v1/invoices/${a}`)).json();
		expect(fiche.projectId).toBe(p.id);
	} finally {
		if (txId) await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
		if (importId) await ctx.delete(`/api/v1/bank-imports/${importId}`);
		await disposeContextSafe(ctx);
	}
});
