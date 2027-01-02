/**
 * Correctif 1828 — la modification d'un brouillon de facture client dont la réponse du `PUT` est perdue APRÈS
 * l'écriture : la page dit que la modification est peut-être enregistrée ; renvoyée, elle dit que la facture porte
 * déjà ces valeurs. Puis la facture modifiée par un autre : enregistrer, même deux fois de suite, n'écrase rien.
 *
 * La coupure est réelle (patron de `supplier-invoice-edit-lost-reply.spec.ts`) : `route.fetch()` envoie la requête
 * au serveur, puis `route.abort()` jette la réponse. L'autre écrivant passe par l'API.
 *
 * Décor synthétique : le seed `with-company`, un client et un brouillon créés par l'API. Les captures (thème clair)
 * s'écrivent dans `KESH_E2E_CAPTURES_DIR`, sinon dans la sortie du test.
 */
import path from 'node:path';
import { expect, test, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createInvoiceWithLinesViaApi,
	ensurePrimaryBankAccountViaApi,
} from './helpers/api-fixtures';
import { aucunToast } from './helpers/toasts';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	await page.screenshot({
		path: dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`),
		fullPage: true,
	});
}

type Stored = {
	id: number;
	version: number;
	status: string;
	contactId: number;
	date: string;
	dueDate: string | null;
	paymentTerms: string | null;
	projectId: number | null;
	reverseCharge: boolean | null;
	lines: Record<string, unknown>[];
};

async function read(page: Page, id: number): Promise<Stored> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get(`/api/v1/invoices/${id}`);
		expect(res.ok(), `lecture : ${res.status()}`).toBeTruthy();
		return (await res.json()) as Stored;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Un brouillon de deux lignes, conditions « 30 jours net » ; rend son identifiant. */
async function draftInvoice(page: Page): Promise<number> {
	const contactId = await createContactWithAddressViaApi(page, `Client modification ${Date.now()}`);
	return createInvoiceWithLinesViaApi(page, contactId, 2, 'draft');
}

/** L'autre écrivant : la facture relue, `changes` posées par-dessus, enregistrée à sa version. */
async function changeByApi(page: Page, id: number, changes: (s: Stored) => Partial<Stored>): Promise<Stored> {
	const s = await read(page, id);
	const ctx = await authedApiContext(page);
	try {
		const { version, contactId, date, dueDate, paymentTerms, projectId, reverseCharge, lines } = s;
		const res = await ctx.put(`/api/v1/invoices/${id}`, {
			data: { version, contactId, date, dueDate, paymentTerms, projectId, reverseCharge, lines, ...changes(s) },
		});
		expect(res.ok(), `modification par l'API : ${res.status()} ${await res.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	return read(page, id);
}

async function openEdit(page: Page, id: number): Promise<void> {
	await page.goto(`/invoices/${id}/edit`);
	await expect(page.locator('#invoice-contact')).toHaveValue(/Client modification/);
	await expect(page.getByTestId('create-invoice-button')).toBeEnabled();
}

const terms = (page: Page) => page.locator('#invoice-payment-terms');
const save = (page: Page) => page.getByTestId('create-invoice-button').click();

test('réponse perdue après l’écriture : l’avis, puis « déjà enregistrée » sans fenêtre de conflit (AC 1, 2)', async ({
	page,
}, testInfo) => {
	await login(page);
	const id = await draftInvoice(page);
	const puts: number[] = [];
	await page.route(`**/api/v1/invoices/${id}`, async (route) => {
		if (route.request().method() !== 'PUT') return route.fallback();
		const response = await route.fetch();
		puts.push(response.status());
		if (puts.length === 1) return route.abort('connectionreset');
		return route.fulfill({ response });
	});
	await openEdit(page, id);
	await terms(page).fill('10 jours');
	await save(page);

	await expect(page.getByTestId('invoice-edit-lost-reply-text')).toHaveText(
		'La réponse de Kesh n’est pas arrivée. Votre modification est peut-être enregistrée. Enregistrez de nouveau, avant de changer autre chose : Kesh vous dira si elle l’est.',
	);
	await expect(page.getByTestId('invoice-form-error')).toHaveCount(0);
	await aucunToast(page);
	await expect(terms(page)).toBeEnabled();
	await expect(terms(page)).toHaveValue('10 jours');
	await expect(page.getByTestId('create-invoice-button')).toBeEnabled();
	await capture(page, testInfo, '1828-1-reponse-perdue');

	await save(page);
	await expect(page.getByTestId('invoice-edit-already-saved-text')).toHaveText(
		'La facture porte déjà ces valeurs : votre modification est enregistrée.',
	);
	const link = page.getByTestId('invoice-edit-already-saved-link');
	await expect(link).toHaveAttribute('href', `/invoices/${id}`);
	await expect(link).toHaveAttribute('target', '_blank');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(terms(page)).toBeDisabled();
	await expect(page.getByTestId('create-invoice-button')).toBeDisabled();
	expect(puts, 'écrite une fois, puis refusée').toEqual([200, 409]);
	expect((await read(page, id)).paymentTerms).toBe('10 jours');
	await capture(page, testInfo, '1828-2-deja-enregistree');
});

test('modifiée par un autre : deux *Enregistrer* de suite n’écrasent rien ; seul *Recharger* en sort (AC 5)', async ({
	page,
}, testInfo) => {
	await login(page);
	const id = await draftInvoice(page);
	await openEdit(page, id);
	await terms(page).fill('10 jours');
	const autre = await changeByApi(page, id, (s) => ({
		paymentTerms: '60 jours',
		lines: s.lines.map((l) => ({ ...l, description: `${l.description} (relu)` })),
	}));

	const dialog = page.getByRole('dialog');
	for (const tour of [1, 2]) {
		await save(page);
		await expect(dialog, `tour ${tour}`).toBeVisible();
		await expect(page.getByTestId('invoice-conflict-fields')).toHaveText(
			'Champs qui diffèrent de votre saisie : Conditions de paiement, Lignes 1 et 2.',
		);
		if (tour === 1) await capture(page, testInfo, '1828-3-fenetre-champs-et-rangs');
		await page.getByTestId('invoice-conflict-cancel').click();
		await expect(dialog).toHaveCount(0);
		await expect(terms(page)).toHaveValue('10 jours');
		expect(await read(page, id), 'la modification de l’autre est toujours là').toEqual(autre);
	}

	await save(page);
	await page.getByTestId('invoice-conflict-reload').click();
	await expect(dialog).toHaveCount(0);
	await expect(terms(page)).toHaveValue('60 jours');
	await save(page);
	await expect(page).toHaveURL(`/invoices/${id}`);
	expect((await read(page, id)).paymentTerms).toBe('60 jours');
});

test('relecture en échec : la fenêtre sans noms, la saisie reste (AC 8)', async ({ page }, testInfo) => {
	await login(page);
	const id = await draftInvoice(page);
	await openEdit(page, id);
	await terms(page).fill('10 jours');
	await changeByApi(page, id, () => ({ paymentTerms: '60 jours' }));
	await page.route(`**/api/v1/invoices/${id}`, (route) =>
		route.request().method() === 'GET' ? route.abort('connectionreset') : route.fallback(),
	);
	await save(page);
	const dialog = page.getByRole('dialog');
	await expect(dialog).toBeVisible();
	await expect(page.getByTestId('invoice-conflict-fields')).toHaveCount(0);
	await capture(page, testInfo, '1828-4-fenetre-sans-noms');
	await page.getByTestId('invoice-conflict-cancel').click();
	await expect(terms(page)).toHaveValue('10 jours');
	await expect(terms(page)).toBeEnabled();
});

test('validée entre-temps : « n’est plus un brouillon », formulaire figé (AC 6)', async ({ page }, testInfo) => {
	await login(page);
	await ensurePrimaryBankAccountViaApi(page);
	const id = await draftInvoice(page);
	await openEdit(page, id);
	await terms(page).fill('10 jours');
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post(`/api/v1/invoices/${id}/validate`);
		expect(res.ok(), `validation : ${res.status()} ${await res.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await save(page);
	await expect(page.getByTestId('invoice-edit-not-draft-text')).toHaveText(
		'Cette facture n’est plus un brouillon : elle ne se modifie plus ici.',
	);
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(terms(page)).toBeDisabled();
	await expect(page.getByTestId('create-invoice-button')).toBeDisabled();
	await capture(page, testInfo, '1828-5-plus-un-brouillon');
});
