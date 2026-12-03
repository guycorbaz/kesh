/**
 * Epic 56 — les liens de compte. Bloc `56-1` : le grand livre d'un compte ouvert sur une écriture (D4, D11).
 *
 * ⚠️ Ce que seul un E2E constate : que la ligne surlignée est réellement amenée dans la fenêtre après la fin
 * de la navigation de SvelteKit (son `scrollTo(0, 0)` ne défait pas le centrage), que le Retour du navigateur
 * la rétablit, et que la fenêtre de 500 lignes autour de l'écriture vient bien du serveur (`focusEntryId`).
 *
 * Données (preset `with-company`) : un compte de charge neuf, sans autre ligne, et **620 écritures** sur lui,
 * créées par l'API, toutes datées du premier jour de l'exercice (l'ordre des lignes est alors celui des
 * écritures) ; une écriture de plus sur deux autres comptes. Identifiants lus par l'API, jamais codés en dur.
 * Captures (thème clair) dans `KESH_CAPTURES_DIR` quand il est posé.
 */

import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createJournalEntryViaApi,
	createContactWithAddressViaApi,
	createInvoiceWithLinesViaApi,
	createAndValidateInvoiceViaApi,
	createCreditNoteViaApi,
	createJournalEntryWithLinesViaApi,
	// Story 56-3 (AC-5) — le décor d'un règlement groupé, extrait de `reconciliation-group.spec.ts`.
	clientScene,
	expenseAccount,
	setDesignatedAccountsViaApi,
	todayInZurich,
	wiredBankAccountViaApi,
	type DesignatedAccounts,
	type PlanAccount,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

const N = 620;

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

async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-1-${nom}.png`, fullPage: false });
}

interface Montage {
	accountId: number;
	from: string;
	to: string;
	/** L'écriture de la 401ᵉ ligne du compte (rang 400). */
	entry401: number;
	/** Une écriture sur deux autres comptes. */
	elsewhere: number;
}

/** Le compte de 620 lignes, et les écritures visées. */
async function monter(page: Page): Promise<Montage> {
	const ctx = await authedApiContext(page);
	try {
		const fys: Array<{ startDate: string; endDate: string }> = await (await ctx.get('/api/v1/fiscal-years')).json();
		const fy = fys.sort((x, y) => y.startDate.localeCompare(x.startDate))[0];
		const accounts: Array<{ id: number; number: string }> = await (
			await ctx.get('/api/v1/accounts?includeArchived=true')
		).json();
		const bank = accounts.find((a) => /^10[0-9]{2}$/.test(a.number))!;
		const used = new Set(accounts.map((a) => a.number));
		const number = Array.from({ length: 100 }, (_, i) => String(6900 + i)).find((n) => !used.has(n))!;
		const created = await ctx.post('/api/v1/accounts', {
			data: { number, name: 'Charge E2E 56-1', accountType: 'Expense' },
		});
		expect(created.ok(), `compte : ${created.status()}`).toBeTruthy();
		const accountId = ((await created.json()) as { id: number }).id;
		const t0 = Date.now();
		for (let i = 0; i < N; i += 10) {
			await Promise.all(
				Array.from({ length: Math.min(10, N - i) }, (_, k) =>
					ctx
						.post('/api/v1/journal-entries', {
							data: {
								entryDate: fy.startDate,
								journal: 'OD',
								description: `E2E 56-1 n° ${i + k + 1}`,
								lines: [
									{ accountId, debit: '1.00', credit: '0.00' },
									{ accountId: bank.id, debit: '0.00', credit: '1.00' },
								],
							},
						})
						.then((r) => expect(r.ok(), `écriture : ${r.status()}`).toBeTruthy()),
				),
			);
		}
		console.log(`56-1 : ${N} écritures créées en ${Date.now() - t0} ms`);
		// La 401ᵉ ligne, lue par l'API dans l'ordre du grand livre.
		const gl = await (
			await ctx.get(
				`/api/v1/reports/general-ledger?from=${fy.startDate}&to=${fy.endDate}&accountIds=${accountId}&offset=400&limit=1`,
			)
		).json();
		const entry401 = gl.sections[0].lines[0].entryId as number;
		const elsewhere = await createJournalEntryViaApi(page, 'E2E 56-1 — ailleurs', '3.00');
		return { accountId, from: fy.startDate, to: fy.endDate, entry401, elsewhere };
	} finally {
		await disposeContextSafe(ctx);
	}
}

const href = (m: Montage, entryId: number) =>
	`/reports?tab=general-ledger&accountId=${m.accountId}&from=${m.from}&to=${m.to}&entryId=${entryId}`;

test.describe('56-1', () => {
	test('l’écriture surlignée est amenée à l’écran ; la fenêtre autour d’elle ; Retour la rétablit', async ({ page }) => {
		test.setTimeout(180_000);
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
		const m = await monter(page);

		// 1. L'adresse d'une écriture : la ligne surlignée, dans la fenêtre, la page défilée.
		await page.goto(href(m, m.entry401));
		const ligne = page.getByTestId('ledger-line-highlighted').first();
		await expect(ligne).toHaveAttribute('aria-current', 'true', { timeout: 15000 });
		await expect(ligne).toBeInViewport();
		expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
		await expect(page.getByTestId(`ledger-window-range-${m.accountId}`)).toContainText(`Lignes 151 à ${N} sur ${N}`);
		await expect(page.getByTestId(`ledger-load-next-${m.accountId}`)).toHaveCount(0);
		await capture(page, '1-ligne-surlignee-au-centre');
		const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include('[data-testid="general-ledger"]').analyze();
		expect(axe.violations).toEqual([]);

		// 2. Rechargement : de nouveau surlignée et dans la fenêtre.
		await page.reload();
		await expect(page.getByTestId('ledger-line-highlighted').first()).toBeInViewport({ timeout: 15000 });

		// 3. Charger les 150 précédentes : le bouton disparaît, le focus va à la première ligne chargée.
		const precedentes = page.getByTestId(`ledger-load-previous-${m.accountId}`);
		await expect(precedentes).toContainText('Charger les 150 précédentes');
		await precedentes.scrollIntoViewIfNeeded();
		await capture(page, '2-bouton-precedentes');
		await precedentes.click();
		await expect(precedentes).toHaveCount(0);
		await expect(page.getByTestId(`ledger-window-range-${m.accountId}`)).toContainText(`Lignes 1 à ${N} sur ${N}`);
		await expect(page.locator('tr[data-line-id]:focus')).toHaveCount(1);
		// Revue de code P1, R1-9 — la ligne qui a le focus est la PREMIÈRE chargée (rang 0 du tableau).
		const premiere = await page.locator('[data-testid="general-ledger"] tr[data-line-id]').first().getAttribute('data-line-id');
		await expect(page.locator('tr[data-line-id]:focus')).toHaveAttribute('data-line-id', premiere!);
		await capture(page, '3-toutes-les-lignes-chargees');

		// 4. AC-8 — un lien de compte de la ligne surlignée, puis Retour : surlignée, dans la fenêtre.
		await page.goto(href(m, m.entry401));
		const surlignee = page.getByTestId('ledger-line-highlighted').first();
		await expect(surlignee).toBeInViewport({ timeout: 15000 });
		await surlignee.locator('[data-testid^="ledger-counterpart-"] a').first().click();
		await expect(page).not.toHaveURL(/entryId=/);
		await page.goBack();
		await expect(page).toHaveURL(/entryId=/);
		await expect(page.getByTestId('ledger-line-highlighted').first()).toHaveAttribute('aria-current', 'true', { timeout: 15000 });
		await expect(page.getByTestId('ledger-line-highlighted').first()).toBeInViewport();

		// 5. Une écriture sans ligne sur ce compte : l'avis « absente ».
		await page.goto(href(m, m.elsewhere));
		await expect(page.getByTestId('ledger-entry-not-shown')).toBeVisible({ timeout: 15000 });
		await capture(page, '4-avis-absente');
	});
});

/*
 * Bloc `56-2` (AC-7) — depuis une écriture, une facture ou la liste des écritures, le lien de compte ouvre le
 * grand livre, la ligne surlignée, et *Retour* rend la page à la même hauteur (module de *Retour*, D5).
 *
 * Fenêtre basse (1280 × 420, la mise en page imposant `min-w-[1280px]`) pour que les pages défilent ;
 * chaque page est défilée par le test avant le clic, et le clic se fait par `dispatchEvent('click')`,
 * dont l'absence de défilement automatique garde la position de référence (`window.scrollY`, lue juste
 * avant le clic). Après le *Retour*, la position est lue par `expect.poll` en moins de 2 s, avant le délai
 * de trois secondes du module.
 */
async function capture562(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-2-${nom}.png`, fullPage: false });
}

/** Amène `testId` au milieu de la fenêtre, attend son lien, rend `window.scrollY`. */
async function defiler(page: Page, testId: string): Promise<number> {
	const lien = page.getByTestId(testId);
	// Le repli d'`AccountLink` porte le même `data-testid` sur du texte : attendre le lien.
	await expect(lien).toHaveAttribute('href', /./, { timeout: 15000 });
	await lien.evaluate((el) => el.scrollIntoView({ block: 'center' }));
	await page.waitForTimeout(200);
	const y = await page.evaluate(() => window.scrollY);
	expect(y, 'la page a défilé').toBeGreaterThan(100);
	return y;
}

async function positionRendue(page: Page, y: number): Promise<void> {
	await expect
		.poll(async () => Math.abs((await page.evaluate(() => window.scrollY)) - y), { timeout: 2000 })
		.toBeLessThanOrEqual(2);
}

async function axeSansViolation(page: Page): Promise<void> {
	const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include('main').analyze();
	expect(axe.violations).toEqual([]);
}

test.describe('56-2', () => {
	test.beforeEach(async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
	});

	test('écriture de 24 lignes : le compte de la ligne 20 ouvre le grand livre surligné ; Retour rend la hauteur', async ({ page }) => {
		test.setTimeout(90_000);
		const e = await createJournalEntryWithLinesViaApi(page, 'E2E 56-2 — vingt-quatre lignes', 24);
		await page.goto(`/journal-entries/${e.id}`);
		const testId = `journal-entry-line-account-${e.lineIds[19]}`;
		await expect(page.getByTestId(testId)).toHaveAttribute('href', new RegExp(`entryId=${e.id}$`), { timeout: 15000 });
		await axeSansViolation(page);
		const y = await defiler(page, testId);
		await capture562(page, '1-vue-ecriture');
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger.*entryId=${e.id}`));
		await expect(page.getByTestId('ledger-line-highlighted').first()).toHaveAttribute('aria-current', 'true', {
			timeout: 15000,
		});
		await capture562(page, '5-grand-livre-arrivee');
		await page.goBack();
		await expect(page).toHaveURL(new RegExp(`/journal-entries/${e.id}$`));
		await positionRendue(page, y);
	});

	test('facture validée de six lignes : le compte de produit de la dernière ouvre le grand livre ; Retour rend la hauteur', async ({ page }) => {
		test.setTimeout(90_000);
		const contactId = await createContactWithAddressViaApi(page, `Client 56-2 ${Date.now()}`);
		const invoiceId = await createInvoiceWithLinesViaApi(page, contactId, 6);
		await page.goto(`/invoices/${invoiceId}`);
		const testId = 'invoice-line-revenue-account-link-5';
		await expect(page.getByTestId(testId)).toHaveAttribute('href', /entryId=/, { timeout: 15000 });
		await axeSansViolation(page);
		const y = await defiler(page, testId);
		await capture562(page, '2-facture-validee');
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(/\/reports\?tab=general-ledger.*entryId=/);
		await expect(page.getByTestId('ledger-line-highlighted').first()).toHaveAttribute('aria-current', 'true', {
			timeout: 15000,
		});
		await page.goBack();
		await expect(page).toHaveURL(new RegExp(`/invoices/${invoiceId}$`));
		await positionRendue(page, y);

		// Recette visuelle : un brouillon au compte par défaut (« (défaut) » dans le lien), et un avoir.
		const draftId = await createInvoiceWithLinesViaApi(page, contactId, 1, 'draft');
		await page.goto(`/invoices/${draftId}`);
		await expect(page.getByTestId('invoice-line-revenue-account-link-0')).toContainText('(défaut)', { timeout: 15000 });
		await expect(page.getByTestId('invoice-line-revenue-account-link-0')).toHaveAttribute('href', /accountId=/);
		await page.getByTestId('invoice-line-revenue-account-link-0').scrollIntoViewIfNeeded();
		await capture562(page, '3-facture-brouillon-defaut');
	});

	test('avoir émis : le compte de produit est un lien vers le grand livre, l’écriture surlignée ; axe', async ({ page }) => {
		const contactId = await createContactWithAddressViaApi(page, `Client avoir 56-2 ${Date.now()}`);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		const creditNoteId = await createCreditNoteViaApi(page, invoiceId);
		await page.goto(`/credit-notes/${creditNoteId}`);
		await expect(page.getByTestId('credit-note-line-revenue-account-link-0')).toHaveAttribute('href', /entryId=/, {
			timeout: 15000,
		});
		await page.getByTestId('credit-note-line-revenue-account-link-0').scrollIntoViewIfNeeded();
		await capture562(page, '4-avoir');
		await axeSansViolation(page);
	});

	test('liste des écritures filtrée (40) : chevron d’une écriture basse, Retour ; le filtre et la hauteur sont rendus', async ({ page }) => {
		test.setTimeout(120_000);
		const ctx = await authedApiContext(page);
		const fys: Array<{ startDate: string; endDate: string }> = await (await ctx.get('/api/v1/fiscal-years')).json();
		await disposeContextSafe(ctx);
		const fy = fys.sort((a, b) => b.startDate.localeCompare(a.startDate))[0];
		// Un jour propre à ce test (le bloc 56-1 date ses écritures du premier jour de l'exercice).
		const jour = ajouterJoursIso(fy.startDate, 3);
		for (let i = 0; i < 40; i += 10) {
			await Promise.all(
				Array.from({ length: 10 }, (_, k) =>
					createJournalEntryWithLinesViaApi(page, `E2E 56-2 liste n° ${i + k + 1}`, 2, jour),
				),
			);
		}
		await page.goto(`/journal-entries?dateFrom=${jour}&dateTo=${jour}`);
		const chevrons = page.getByTestId('journal-entry-open');
		await expect(chevrons).toHaveCount(40, { timeout: 15000 });
		const cible = chevrons.nth(35);
		await cible.evaluate((el) => el.scrollIntoView({ block: 'center' }));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		expect(y, 'la liste a défilé').toBeGreaterThan(100);
		const href = await cible.getAttribute('href');
		await cible.dispatchEvent('click');
		// Revue P1 (R8) : comparée telle quelle, l'adresse n'est pas lue comme une expression régulière.
		await expect(page).toHaveURL((u) => u.pathname + u.search === href);
		await page.goBack();
		await expect(page).toHaveURL(new RegExp(`dateFrom=${jour}`));
		await expect(page).toHaveURL(new RegExp(`dateTo=${jour}`));
		await positionRendue(page, y);
	});
});

/**
 * Bloc `56-3` (AC-5, AC-9, AC-10) — banque et rapprochement : le compte de l'écart d'un rapprochement à annuler,
 * le compte d'un groupe de lettrage, le compte lié d'un compte bancaire, la contrepartie d'une règle et celle
 * d'une proposition par règle ouvrent le grand livre ; *Retour* rend la page (adresse, bascules des comptes
 * bancaires, hauteur). Puis la garde des modifications non enregistrées sur `/bank-accounts`.
 *
 * Même fenêtre basse que le bloc `56-2` ; les données sont créées par l'API, à des valeurs uniques.
 */
async function capture563(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-3-${nom}.png`, fullPage: false });
}

/** Amène `testId` en bas de la fenêtre (la page défile au plus), attend son lien, rend `window.scrollY`. */
async function defilerBas(page: Page, testId: string): Promise<number> {
	const lien = page.getByTestId(testId);
	await expect(lien).toHaveAttribute('href', /./, { timeout: 15000 });
	await lien.evaluate((el) => el.scrollIntoView({ block: 'end' }));
	await page.waitForTimeout(200);
	const y = await page.evaluate(() => window.scrollY);
	console.log(`56-3 : ${testId} — scrollY ${y}`);
	expect(y, 'la page a défilé').toBeGreaterThan(0);
	return y;
}

const uniq = () => `${Date.now().toString().slice(-6)}${Math.floor(Math.random() * 10)}`;

/** Six IBAN suisses valides, propres à ce bloc. */
const IBANS_563 = [
	'CH4100762000000560300',
	'CH1400762000000560301',
	'CH8400762000000560302',
	'CH5700762000000560303',
	'CH3000762000000560304',
	'CH0300762000000560305',
];

/** Six comptes bancaires, chacun lié à son compte de liquidités ; le dernier est clos. Rend leurs ids. */
async function sixComptesBancaires(page: Page): Promise<number[]> {
	const ctx = await authedApiContext(page);
	try {
		const existants = (await (await ctx.get('/api/v1/bank-accounts?includeClosed=true&includeArchived=true')).json()) as Array<{
			id: number;
			iban: string | null;
			version: number;
			closedOn: string | null;
		}>;
		// Déjà créés par un test précédent du bloc (même base pour toute la spec) : repris tels quels.
		if (IBANS_563.every((iban) => existants.some((b) => b.iban === iban))) {
			return IBANS_563.map((iban) => existants.find((b) => b.iban === iban)!.id);
		}
		const ids: number[] = [];
		for (const [i, iban] of IBANS_563.entries()) {
			const number = `L${uniq()}${i}`.slice(0, 10);
			const acc = await ctx.post('/api/v1/accounts', {
				data: { number, name: `Banque 56-3 n° ${i + 1}`, accountType: 'Asset', postable: true, role: null },
			});
			expect(acc.ok(), `compte ${number} : ${acc.status()} ${await acc.text()}`).toBeTruthy();
			const ledger = ((await acc.json()) as { id: number }).id;
			const ba = await ctx.post('/api/v1/bank-accounts', {
				data: { bankName: `Banque 56-3 n° ${i + 1}`, iban, isPrimary: false, journalAccountId: ledger },
			});
			expect(ba.ok(), `compte bancaire ${i + 1} : ${ba.status()} ${await ba.text()}`).toBeTruthy();
			ids.push(((await ba.json()) as { id: number }).id);
		}
		const last = ids[ids.length - 1];
		const liste = (await (await ctx.get('/api/v1/bank-accounts?includeClosed=true')).json()) as Array<{
			id: number;
			version: number;
		}>;
		const v = liste.find((b) => b.id === last)!.version;
		const closed = await ctx.post(`/api/v1/bank-accounts/${last}/close`, {
			data: { version: v, closedOn: todayInZurich() },
		});
		expect(closed.ok(), `clôture : ${closed.status()} ${await closed.text()}`).toBeTruthy();
		return ids;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Un relevé saisi à la main de `n` débits, chacun nommant `contrepartie`, sur `bankAccountId`. Rend les ids. */
async function releveDeDebits(page: Page, bankAccountId: number, contrepartie: string, n: number): Promise<number[]> {
	const ctx = await authedApiContext(page);
	try {
		const today = todayInZurich();
		const [y, m] = today.split('-');
		const lastDay = new Date(Date.UTC(Number(y), Number(m), 0)).getUTCDate();
		const lines = Array.from({ length: n }, (_, i) => ({
			bookingDate: today,
			details: `Abonnement 56-3 n° ${i + 1}`,
			counterpartyName: `${contrepartie} SA`,
			amount: `${(17 + i).toFixed(0)}.${String(i).padStart(2, '0')}`,
			direction: 'debit',
		}));
		const total = lines.reduce((s, l) => s + Math.round(Number(l.amount) * 100), 0);
		const res = await ctx.post('/api/v1/bank-imports/manual', {
			data: {
				bankAccountId,
				periodFrom: `${y}-${m}-01`,
				periodTo: `${y}-${m}-${String(lastDay).padStart(2, '0')}`,
				openingBalance: '0.00',
				closingBalance: (-total / 100).toFixed(2),
				lines,
				confirmDuplicateFile: true,
				confirmDuplicateLines: true,
				confirmOpeningBalanceGap: true,
			},
		});
		expect(res.status(), `relevé : ${await res.text()}`).toBe(201);
		const importId = ((await res.json()) as { id: number }).id;
		const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
			transactions: Array<{ id: number }>;
		};
		return detail.transactions.map((t) => t.id);
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function axe563(page: Page, selector = 'main', exclude: string[] = []): Promise<void> {
	let b = new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include(selector);
	for (const e of exclude) b = b.exclude(e);
	const axe = await b.analyze();
	expect(axe.violations).toEqual([]);
}

test.describe('56-3', () => {
	test.beforeEach(async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
	});

	test('proposition par règle : la contrepartie ouvre le grand livre de l’exercice de la transaction ; Retour', async ({ page }) => {
		test.setTimeout(90_000);
		const ctx = await authedApiContext(page);
		const company = (await (await ctx.get('/api/v1/companies/current')).json()) as {
			bankAccounts: Array<{ id: number; iban: string | null }>;
		};
		// La page de réconciliation choisit le premier compte bancaire : le relevé y est saisi, pour que
		// *Retour* retrouve les mêmes lignes.
		const premier = company.bankAccounts[0] ?? null;
		const bankAccountId = premier?.iban
			? await wiredBankAccountViaApi(page, premier.iban)
			: await wiredBankAccountViaApi(page, 'CH4431999123000889012');
		const charge = await expenseAccount(ctx, 'Abonnements 56-3');
		const valeur = `Regle563${uniq()}`;
		const rule = await ctx.post('/api/v1/reconciliation/rules', {
			data: { label: `E2E 56-3 ${valeur}`, matchType: 'counterparty_contains', matchValue: valeur, counterpartyAccountId: charge.id },
		});
		expect(rule.status(), await rule.text()).toBe(201);
		await disposeContextSafe(ctx);
		const txIds = await releveDeDebits(page, bankAccountId, valeur, 15);

		await page.goto('/reconciliation');
		await expect(page.getByTestId('bank-account-select')).toHaveValue(String(bankAccountId));
		// La ligne affichée la plus bas (l'ordre de la liste n'est pas celui de la saisie).
		const lignes = page.locator('[data-testid="reconciliation-row"]');
		await expect(lignes.locator(`[data-testid="candidate-rule-counterparty-link-${txIds[0]}"]`)).toHaveCount(1, { timeout: 15000 });
		const dernier = Number(await lignes.last().getAttribute('data-tx-id'));
		expect(txIds).toContain(dernier);
		const testId = `candidate-rule-counterparty-link-${dernier}`;
		await expect(page.getByTestId(testId)).toHaveAttribute('href', new RegExp(`accountId=${charge.id}&from=`), {
			timeout: 15000,
		});
		await expect(page.getByTestId(testId)).not.toHaveAttribute('href', /entryId=/);
		const y = await defilerBas(page, testId);
		await capture563(page, '6-proposition-par-regle');
		const origine = page.url();
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger&accountId=${charge.id}&`));
		await page.goBack();
		await expect(page).toHaveURL(origine);
		await expect(page.getByTestId(testId)).toHaveAttribute('href', /./, { timeout: 15000 });
		await positionRendue(page, y);
	});

	test('règles d’affectation : la contrepartie de la dernière ouvre le grand livre ; Retour rend la hauteur ; axe', async ({ page }) => {
		test.setTimeout(90_000);
		const ctx = await authedApiContext(page);
		const charge = await expenseAccount(ctx, 'Loyers 56-3');
		const ids: number[] = [];
		for (let i = 0; i < 12; i++) {
			const r = await ctx.post('/api/v1/reconciliation/rules', {
				data: {
					label: `Règle 56-3 n° ${i + 1}`,
					matchType: 'counterparty_contains',
					matchValue: `R563-${uniq()}-${i}`,
					counterpartyAccountId: charge.id,
					priority: 900 + i,
				},
			});
			expect(r.status(), await r.text()).toBe(201);
			ids.push(((await r.json()) as { id: number }).id);
		}
		await disposeContextSafe(ctx);
		await page.goto('/reconciliation/rules');
		const testId = `rule-counterparty-link-${ids[ids.length - 1]}`;
		await expect(page.getByTestId(testId)).toHaveAttribute('href', new RegExp(`accountId=${charge.id}&`), { timeout: 15000 });
		await axe563(page);
		const y = await defilerBas(page, testId);
		await capture563(page, '4-regles');
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger&accountId=${charge.id}&`));
		await page.goBack();
		await expect(page).toHaveURL(/\/reconciliation\/rules$/);
		await positionRendue(page, y);
	});

	test('postes ouverts : le compte du groupe ouvre le grand livre, la dernière écriture surlignée ; Retour', async ({ page }) => {
		test.setTimeout(90_000);
		const ctx = await authedApiContext(page);
		const number = `T${uniq()}`.slice(0, 10);
		const accRes = await ctx.post('/api/v1/accounts', { data: { number, name: `Passage 56-3 ${number}`, accountType: 'Asset' } });
		expect(accRes.ok(), `compte : ${accRes.status()}`).toBeTruthy();
		const accountId = ((await accRes.json()) as { id: number }).id;
		const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as Array<{ id: number; number: string }>;
		const caisse = accounts.find((a) => a.number === '1000')!;
		const ecrire = async (debit: number, credit: number, value: string, label: string) => {
			const res = await ctx.post('/api/v1/journal-entries', {
				data: {
					entryDate: todayInZurich(),
					journal: 'OD',
					description: label,
					lines: [
						{ accountId: debit, debit: value, credit: '0.00' },
						{ accountId: credit, debit: '0.00', credit: value },
					],
				},
			});
			expect(res.ok(), `écriture : ${res.status()}`).toBeTruthy();
			const e = (await res.json()) as { id: number; lines: Array<{ id: number; accountId: number }> };
			return { entry: e.id, line: e.lines.find((l) => l.accountId === accountId)!.id };
		};
		const a = await ecrire(accountId, caisse.id, '563.10', `Avance ${number}`);
		const b = await ecrire(caisse.id, accountId, '563.10', `Remboursement ${number}`);
		// Des postes ouverts de plus, pour que la page défile.
		for (let i = 0; i < 14; i++) await ecrire(accountId, caisse.id, `${10 + i}.00`, `Ouvert ${number} n° ${i + 1}`);
		const lettered = await ctx.post('/api/v1/letterings', { data: { lineIds: [a.line, b.line] } });
		expect(lettered.ok(), `lettrage : ${lettered.status()}`).toBeTruthy();
		const code = ((await lettered.json()) as { code: string }).code;
		await disposeContextSafe(ctx);

		await page.goto(`/open-items?accountId=${accountId}&group=${code}`);
		await expect(page.getByTestId('lettering-group-panel')).toBeVisible({ timeout: 15000 });
		const testId = 'lettering-group-account-link';
		await expect(page.getByTestId(testId)).toHaveAttribute('href', new RegExp(`accountId=${accountId}&.*entryId=${b.entry}$`), {
			timeout: 15000,
		});
		// Le pied de la liste (`<dl>` qui contient un `<p>`, règle `definition-list`) est un défaut antérieur à
		// la story, hors de ce qu'elle touche : exclu, tracé en issue (Dev Agent Record de la 56-3).
		await axe563(page, 'main', ['[data-testid="open-items-footer"]']);
		await capture563(page, '2-groupe-de-lettrage');
		// Le panneau du groupe est en tête de page : la page est défilée jusqu'en bas (le lien sort de la fenêtre,
		// le clic est envoyé tel quel), pour que *Retour* ait une hauteur à rendre.
		await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		console.log(`56-3 : /open-items — scrollY ${y}`);
		expect(y, 'la page a défilé').toBeGreaterThan(0);
		const origine = page.url();
		expect(origine).toMatch(/asOf=/);
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger.*entryId=${b.entry}`));
		await expect(page.getByTestId('ledger-line-highlighted').first()).toHaveAttribute('aria-current', 'true', { timeout: 15000 });
		await capture563(page, '5-grand-livre-depuis-le-lettrage');
		await page.goBack();
		await expect(page).toHaveURL(origine);
		await expect(page.getByTestId('lettering-group-panel')).toBeVisible();
		await positionRendue(page, y);
	});

	test.describe('annulation d’un rapprochement', () => {
		let before: DesignatedAccounts | null = null;
		test.afterEach(async ({ page }) => {
			if (before) {
				await login(page);
				await setDesignatedAccountsViaApi(page, before);
				before = null;
			}
		});

		test('le compte de l’écart ouvre le grand livre de l’exercice de l’écriture, surlignée ; Retour, dialogue fermé', async ({ page }) => {
			test.setTimeout(90_000);
			const ctx0 = await authedApiContext(page);
			const fees = await expenseAccount(ctx0, 'Frais bancaires 56-3');
			const rounding = await expenseAccount(ctx0, 'Différences d’arrondi 56-3');
			await disposeContextSafe(ctx0);
			before = await setDesignatedAccountsViaApi(page, {
				defaultRoundingAccountId: rounding.id,
				defaultBankFeesAccountId: fees.id,
				roundTo5Centimes: false,
			});
			const s = await clientScene(page, 'CH4431999123000889012', '56-3', -40);
			try {
				const accepted = await s.ctx.post('/api/v1/reconciliation/accept', {
					data: {
						bankAccountId: s.bankAccountId,
						proposals: [
							{ type: 'invoice_group', bankTransactionId: s.txId, invoiceIds: [s.fa.id, s.fb.id], differenceAccountId: fees.id },
						],
					},
				});
				const body = await accepted.json();
				expect(body.failed, JSON.stringify(body)).toEqual([]);
				const view = (await (await s.ctx.get(`/api/v1/reconciliation/transactions/${s.txId}`)).json()) as {
					matchedEntryId: number;
				};

				await page.goto(`/bank-import/${s.importId}`);
				const row = page.locator(`[data-testid="detail-tx-row"][data-tx-id="${s.txId}"]`);
				await row.getByTestId('detail-tx-cancel-reconciliation').scrollIntoViewIfNeeded();
				const y = await page.evaluate(() => window.scrollY);
				console.log(`56-3 : /bank-import — scrollY ${y}`);
				await row.getByTestId('detail-tx-cancel-reconciliation').click();
				const dialog = page.getByTestId('reconciliation-cancel-dialog');
				const lien = dialog.getByTestId('reconciliation-cancel-group-gap-account-link');
				await expect(lien).toHaveAttribute('href', new RegExp(`accountId=${fees.id}&.*entryId=${view.matchedEntryId}$`), {
					timeout: 15000,
				});
				await expect(dialog.getByTestId('reconciliation-cancel-group-gap')).toContainText(`${fees.number} ${fees.name}`);
				// Le dialogue bloque le défilement du `body` sans changer la position (bits-ui).
				expect(await page.evaluate(() => window.scrollY)).toBe(y);
				await axe563(page, '[data-testid="reconciliation-cancel-dialog"]');
				await capture563(page, '1-dialogue-annulation');
				await lien.click();
				await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger.*entryId=${view.matchedEntryId}`));
				await expect(page.getByTestId('ledger-line-highlighted').first()).toHaveAttribute('aria-current', 'true', {
					timeout: 15000,
				});
				await page.goBack();
				await expect(page).toHaveURL(new RegExp(`/bank-import/${s.importId}$`));
				await expect(row).toBeVisible({ timeout: 15000 });
				await expect(page.getByTestId('reconciliation-cancel-dialog')).toHaveCount(0);
				await positionRendue(page, y);
			} finally {
				await s.ctx.post(`/api/v1/reconciliation/transactions/${s.txId}/cancel`, { data: {} });
				await disposeContextSafe(s.ctx);
			}
		});
	});

	test('comptes bancaires : bascule des clos, compte lié d’une ligne close ; Retour garde la bascule et la hauteur ; rechargement', async ({ page }) => {
		test.setTimeout(90_000);
		const ids = await sixComptesBancaires(page);
		const clos = ids[ids.length - 1];
		await page.goto('/bank-accounts');
		await expect(page.getByTestId('bank-accounts-list')).toBeVisible({ timeout: 15000 });
		await page.getByTestId('toggle-closed').click();
		await expect(page.getByTestId(`closed-badge-${clos}`)).toBeVisible({ timeout: 15000 });
		const testId = `journal-account-link-${clos}`;
		// Le contraste de la ligne close atténuée (`opacity-50` des cellules, 28-4b) échoue (3.04 pour 4.5) :
		// défaut de l'atténuation existante, le texte d'avant la story l'étant aussi (AC-3) ; la ligne est exclue
		// du contrôle, et le défaut tracé en issue (Dev Agent Record de la 56-3).
		await axe563(page, 'main', [`[data-testid="bank-account-row-${clos}"]`]);
		const y = await defilerBas(page, testId);
		await capture563(page, '3-comptes-bancaires-ligne-close');
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(/\/reports\?tab=general-ledger&accountId=/);
		await page.goBack();
		await expect(page).toHaveURL(/\/bank-accounts$/);
		await expect(page.getByTestId(`closed-badge-${clos}`)).toBeVisible({ timeout: 15000 });
		await expect(page.getByTestId('toggle-closed')).toHaveText(/Masquer les comptes clos/);
		await positionRendue(page, y);
		await page.reload();
		await expect(page.getByTestId(`closed-badge-${clos}`)).toBeVisible({ timeout: 15000 });
	});

	test('garde : un formulaire modifié retient le lien et Retour ; Rester garde la saisie, Quitter part ; axe du dialogue', async ({ page }) => {
		test.setTimeout(90_000);
		const ids = await sixComptesBancaires(page);
		const lie = `journal-account-link-${ids[0]}`;
		// Arrivée par le menu : *Retour* est alors une navigation de la page (`popstate`), non un rechargement.
		await page.goto('/journal-entries');
		// Le lien du menu est dans un groupe replié : le clic est envoyé tel quel, SvelteKit le prend en charge.
		await page.getByTestId('nav-link-bank-accounts').dispatchEvent('click');
		await expect(page).toHaveURL(/\/bank-accounts$/);
		await expect(page.getByTestId(lie)).toHaveAttribute('href', /./, { timeout: 15000 });
		await page.getByTestId('create-bank-account-button').click();
		await page.getByTestId('form-bank-name').fill('Banque en cours de saisie');
		await page.getByTestId(lie).click();
		const dialog = page.getByTestId('unsaved-changes-dialog');
		await expect(dialog).toBeVisible();
		await expect(page).toHaveURL(/\/bank-accounts$/);
		await expect(page.getByTestId('unsaved-changes-stay')).toBeFocused();
		await axe563(page, '[data-testid="unsaved-changes-dialog"]');
		await capture563(page, '7-dialogue-modifications-non-enregistrees');
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(dialog).toHaveCount(0);
		// AC-9 (revue P1, R1-3) : *Rester* rend le focus au lien cliqué.
		await expect(page.getByTestId(lie)).toBeFocused();
		await expect(page.getByTestId('form-bank-name')).toHaveValue('Banque en cours de saisie');
		await page.getByTestId(lie).click();
		await page.getByTestId('unsaved-changes-leave').click();
		await expect(page).toHaveURL(/\/reports\?tab=general-ledger&accountId=/);
		await page.goBack();
		await expect(page).toHaveURL(/\/bank-accounts$/);

		// Second parcours : *Retour* du navigateur, saisie modifiée.
		await page.getByTestId('create-bank-account-button').click();
		await page.getByTestId('form-bank-name').fill('Autre saisie');
		await page.evaluate(() => history.back());
		await expect(dialog).toBeVisible();
		await expect(page).toHaveURL(/\/bank-accounts$/);
		await page.getByTestId('unsaved-changes-leave').click();
		await expect(page).toHaveURL(/\/journal-entries$/);
	});
});

/*
 * Bloc `56-5` (AC-4, AC-5, AC-8, AC-10) — le numéro d'une écriture ouvre l'écriture (Journal, Grand livre, liste),
 * la référence d'un poste ouvert l'ouvre sur sa ligne surlignée, toujours en vue ; la pièce du Grand livre
 * remplace d'abord l'adresse, si bien que *Retour* ramène à sa ligne, surlignée, le focus sur la pièce ; l'icône
 * « Grand livre » d'un filtre ouvre le grand livre du compte. *Retour* rend chaque page à sa hauteur.
 *
 * Même fenêtre basse que les blocs `56-2` et `56-3` ; données créées par l'API, à des valeurs uniques, datées du
 * jour (Zurich), dans l'exercice qui le contient.
 */
async function capture565(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-5-${nom}.png`, fullPage: false });
}

/** L'exercice qui contient le jour (Zurich). */
async function exerciceDuJour(page: Page): Promise<{ id: number; startDate: string; endDate: string }> {
	const ctx = await authedApiContext(page);
	try {
		const fys: Array<{ id: number; startDate: string; endDate: string }> = await (await ctx.get('/api/v1/fiscal-years')).json();
		const jour = todayInZurich();
		const fy = fys.find((f) => f.startDate <= jour && jour <= f.endDate);
		expect(fy, 'un exercice contient le jour').toBeTruthy();
		return fy!;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Un compte d'actif neuf (lettrable : jamais lié à un compte bancaire) et `n` écritures sur lui contre la caisse
 * `1000`, datées du jour, au débit du compte, à des montants distincts. Rend le compte et, dans l'ordre de
 * création, chaque écriture et sa ligne sur le compte.
 */
async function compteEtEcritures(
	page: Page,
	prefixe: string,
	n: number,
	projectId: number | null = null,
): Promise<{ accountId: number; number: string; lignes: Array<{ entryId: number; lineId: number }> }> {
	const ctx = await authedApiContext(page);
	try {
		const number = `${prefixe}${uniq()}`.slice(0, 10);
		const accRes = await ctx.post('/api/v1/accounts', {
			data: { number, name: `E2E 56-5 ${number}`, accountType: projectId === null ? 'Asset' : 'Expense' },
		});
		expect(accRes.ok(), `compte : ${accRes.status()}`).toBeTruthy();
		const accountId = ((await accRes.json()) as { id: number }).id;
		const accounts: Array<{ id: number; number: string }> = await (await ctx.get('/api/v1/accounts')).json();
		const caisse = accounts.find((a) => a.number === '1000')!;
		const lignes: Array<{ entryId: number; lineId: number }> = [];
		for (let i = 0; i < n; i++) {
			const montant = `${10 + i}.${String((Date.now() + i) % 97).padStart(2, '0')}`;
			const res = await ctx.post('/api/v1/journal-entries', {
				data: {
					entryDate: todayInZurich(),
					journal: 'OD',
					description: `E2E 56-5 ${number} n° ${i + 1}`,
					lines: [
						{ accountId, debit: montant, credit: '0.00', projectId },
						{ accountId: caisse.id, debit: '0.00', credit: montant },
					],
				},
			});
			expect(res.ok(), `écriture : ${res.status()}`).toBeTruthy();
			const e = (await res.json()) as { id: number; lines: Array<{ id: number; accountId: number }> };
			lignes.push({ entryId: e.id, lineId: e.lines.find((l) => l.accountId === accountId)!.id });
		}
		return { accountId, number, lignes };
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('56-5', () => {
	test.beforeEach(async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
	});

	test('Journaux : le numéro d’une écriture basse ouvre l’écriture ; Retour rend le rapport, sans Générer, à sa hauteur', async ({ page }) => {
		test.setTimeout(120_000);
		const fy = await exerciceDuJour(page);
		const { lignes } = await compteEtEcritures(page, 'J', 12);
		const derniere = lignes[11].entryId;
		const url = `/reports?tab=journals&fy=${fy.id}&from=${fy.startDate}&to=${fy.endDate}`;
		await page.goto(url);
		const testId = `journal-entry-link-${derniere}`;
		await expect(page.getByTestId(testId)).toHaveAttribute('href', `/journal-entries/${derniere}`, { timeout: 30000 });
		const y = await defiler(page, testId);
		await capture565(page, '1-journal');
		// AC-5 (revue de code P1, R1-1) — `axe` sur le Journal : le lien de la 56-5 à côté de l'icône de la 55-3b.
		await axeSansViolation(page);
		const rapport = page.url();
		await page.getByTestId(testId).dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/journal-entries/${derniere}$`));
		// Toujours la vue (D13) : le bouton « Modifier » d'un administrateur, aucun formulaire.
		await expect(page.getByTestId('edit-entry')).toBeVisible({ timeout: 15000 });
		await page.goBack();
		await expect(page).toHaveURL(rapport);
		await expect(page.getByTestId(testId)).toBeVisible({ timeout: 15000 });
		await positionRendue(page, y);
	});

	test('Postes ouverts : la référence d’un poste bas ouvre l’écriture, sa ligne surlignée ; Retour rend la liste à sa hauteur ; icône du compte', async ({ page }) => {
		test.setTimeout(120_000);
		const { accountId, lignes } = await compteEtEcritures(page, 'P', 15);
		const cible = lignes[12];
		const url = `/open-items?accountId=${accountId}&asOf=${todayInZurich()}`;
		await page.goto(url);
		const lien = page.getByTestId(`open-item-row-${cible.lineId}`).locator('a[href^="/journal-entries/"]');
		await expect(lien).toHaveAttribute('href', `/journal-entries/${cible.entryId}?lineId=${cible.lineId}`, { timeout: 15000 });
		// Le pied (`<p>` dans un `<dl>`, violation antérieure à l'epic) est exclu, comme au bloc `56-3`.
		await axe563(page, 'main', ['[data-testid="open-items-footer"]']);
		// L1 — l'icône « Grand livre » du compte choisi, et son focus clavier.
		const icone = page.getByTestId('open-items-account-ledger');
		await expect(icone).toHaveAttribute('href', new RegExp(`tab=general-ledger&accountId=${accountId}&from=`));
		await icone.focus();
		await capture565(page, '7-icone-postes-ouverts-focus');
		await lien.evaluate((el) => el.scrollIntoView({ block: 'center' }));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		expect(y, 'la liste a défilé').toBeGreaterThan(0);
		await lien.dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/journal-entries/${cible.entryId}\\?lineId=${cible.lineId}$`));
		// Preuve du rouge : sans le correctif, aucune ligne surlignée.
		const surlignee = page.getByTestId('entry-line-highlighted');
		await expect(surlignee).toHaveCount(1, { timeout: 15000 });
		await expect(surlignee).toHaveAttribute('aria-current', 'true');
		await expect(surlignee.getByTestId(`journal-entry-line-account-${cible.lineId}`)).toHaveCount(1);
		await expect(page.getByTestId('edit-entry')).toBeVisible();
		await axeSansViolation(page);
		await capture565(page, '5-ecriture-ligne-surlignee');
		await page.goBack();
		await expect(page).toHaveURL(url);
		await positionRendue(page, y);
	});

	test('Bilan → Grand livre → pièce → écriture ; Retour : la ligne surlignée, focus sur sa pièce ; Retour : le Bilan', async ({ page }) => {
		test.setTimeout(120_000);
		const fy = await exerciceDuJour(page);
		const { accountId, lignes } = await compteEtEcritures(page, 'G', 30);
		const cible = lignes[24];
		const bilan = `/reports?tab=balance-sheet&fy=${fy.id}&from=${fy.startDate}&to=${fy.endDate}`;
		await page.goto(bilan);
		const lienCompte = page.locator(`[data-testid="report-content"] a[href*="accountId=${accountId}&"]`).first();
		await expect(lienCompte).toBeVisible({ timeout: 30000 });
		// L'adresse normalisée du Bilan (présentation comprise, 55-1b), celle que le second *Retour* doit rendre.
		const bilanUrl = page.url();
		await lienCompte.click();
		await expect(page).toHaveURL(new RegExp(`tab=general-ledger&accountId=${accountId}&`));
		const piece = page.getByTestId(`ledger-piece-link-${cible.lineId}`);
		await expect(piece).toHaveAttribute('href', `/journal-entries/${cible.entryId}?lineId=${cible.lineId}`, { timeout: 15000 });
		await axeSansViolation(page);
		await capture565(page, '2-grand-livre');
		const avant = await page.evaluate(() => history.length);
		const livre = page.url();
		await piece.click();
		await expect(page).toHaveURL(new RegExp(`/journal-entries/${cible.entryId}\\?lineId=${cible.lineId}$`));
		await expect(page.getByTestId('entry-line-highlighted')).toHaveCount(1, { timeout: 15000 });
		// Une seule entrée d'historique pour l'ouverture de la pièce (le remplacement n'en ajoute pas).
		expect(await page.evaluate(() => history.length)).toBe(avant + 1);
		await page.goBack();
		// Rouge sans le correctif : l'adresse du Grand livre sans `entryId`, rien de surligné.
		await expect(page).toHaveURL(`${livre}&entryId=${cible.entryId}`);
		const ligne = page.getByTestId('ledger-line-highlighted');
		await expect(ligne).toHaveCount(1, { timeout: 15000 });
		await expect(ligne).toHaveAttribute('aria-current', 'true');
		await expect(ligne).toHaveAttribute('data-line-id', String(cible.lineId));
		await expect(ligne).toBeInViewport();
		await expect(page.getByTestId(`ledger-piece-link-${cible.lineId}`)).toBeFocused();
		await page.goBack();
		await expect(page).toHaveURL(bilanUrl);
	});

	// Suite de la validation (V7-1) — la ligne de `?lineId=` d'une longue écriture est amenée à l'écran, à
	// l'ouverture de la page comme après une navigation dans l'application (le défilement en haut de page de
	// SvelteKit passé). Rouge sans le correctif : la ligne 20 reste sous le bord de la fenêtre de 420 px.
	test('écriture de 24 lignes : la ligne 20 de `?lineId=` amenée à l’écran, à l’ouverture et depuis la pièce du Grand livre', async ({ page }) => {
		test.setTimeout(90_000);
		const e = await createJournalEntryWithLinesViaApi(page, 'E2E 56-5 — ligne basse', 24);
		const cible = e.lineIds[19];
		await page.goto(`/journal-entries/${e.id}?lineId=${cible}`);
		const surlignee = page.getByTestId('entry-line-highlighted');
		await expect(surlignee).toHaveCount(1, { timeout: 15000 });
		await expect(surlignee.getByTestId(`journal-entry-line-account-${cible}`)).toHaveCount(1);
		await expect(surlignee).toBeInViewport();
		await capture565(page, '8-longue-ecriture-ligne-centree');
		// Le compte de la ligne ouvre le Grand livre, la pièce de la même ligne rouvre l'écriture.
		const compte = page.getByTestId(`journal-entry-line-account-${cible}`);
		await expect(compte).toHaveAttribute('href', new RegExp(`entryId=${e.id}$`));
		await compte.dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger.*entryId=${e.id}`));
		const piece = page.getByTestId(`ledger-piece-link-${cible}`);
		await expect(piece).toHaveAttribute('href', `/journal-entries/${e.id}?lineId=${cible}`, { timeout: 15000 });
		await piece.dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`/journal-entries/${e.id}\\?lineId=${cible}$`));
		await expect(surlignee).toHaveCount(1, { timeout: 15000 });
		await expect(surlignee).toBeInViewport();
	});

	test('liste filtrée sur un compte : le numéro ouvre l’écriture ; l’icône du filtre ouvre le grand livre ; Retour rend le filtre et la hauteur', async ({ page }) => {
		test.setTimeout(120_000);
		const { accountId, lignes } = await compteEtEcritures(page, 'L', 30);
		const jour = todayInZurich();
		const url = `/journal-entries?dateFrom=${jour}&dateTo=${jour}&accountId=${accountId}`;
		await page.goto(url);
		const premiere = lignes[0].entryId;
		await expect(page.getByTestId(`journal-entries-number-link-${premiere}`)).toHaveAttribute(
			'href',
			`/journal-entries/${premiere}`,
			{ timeout: 15000 },
		);
		const icone = page.getByTestId('journal-entries-account-filter-ledger');
		await expect(icone).toHaveAttribute('href', `/reports?tab=general-ledger&accountId=${accountId}&from=${jour}&to=${jour}`);
		await axeSansViolation(page);
		await capture565(page, '4-liste-des-ecritures');
		await icone.focus();
		await capture565(page, '6-icone-filtre-compte-focus');
		// Défilée à la main, puis le clic sur l'icône, sans défilement automatique.
		await page.evaluate(() => window.scrollTo(0, 400));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		expect(y, 'la liste a défilé').toBeGreaterThan(100);
		await icone.dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`tab=general-ledger&accountId=${accountId}&from=${jour}&to=${jour}`));
		await page.goBack();
		await expect(page).toHaveURL(new RegExp(`accountId=${accountId}`));
		await expect(page).toHaveURL(new RegExp(`dateFrom=${jour}`));
		await positionRendue(page, y);
	});

	test('dépenses par compte analytique : « #n » ouvre l’écriture ; l’icône du compte, sur la période du rapport', async ({ page }) => {
		test.setTimeout(120_000);
		const ctx = await authedApiContext(page);
		const code = `P565${uniq()}`.slice(0, 10);
		const projet = (await (
			await ctx.post('/api/v1/projects', {
				data: { parentId: null, code, name: 'Projet E2E 56-5', description: null, startDate: null, endDate: null },
			})
		).json()) as { id: number };
		await disposeContextSafe(ctx);
		const { accountId, lignes } = await compteEtEcritures(page, '6', 3, projet.id);
		await page.goto(`/reports?tab=project-expenses`);
		await page.getByTestId('project-report-project').selectOption(String(projet.id));
		await page.getByTestId('project-report-generate').click();
		const ligne = page.getByTestId(`project-expenses-row-${projet.id}-${accountId}`);
		await expect(ligne).toBeVisible({ timeout: 15000 });
		const icone = page.getByTestId(`project-expenses-ledger-${projet.id}-${accountId}`);
		// La période du rapport affiché (l'exercice choisi par défaut, qui contient les écritures du jour).
		await expect(icone).toHaveAttribute(
			'href',
			new RegExp(`^/reports\\?tab=general-ledger&accountId=${accountId}&from=\\d{4}-\\d{2}-\\d{2}&to=\\d{4}-\\d{2}-\\d{2}$`),
		);
		await ligne.click();
		const lien = page.getByTestId(`project-expenses-entry-link-${lignes[0].entryId}`);
		await expect(lien).toHaveAttribute('href', `/journal-entries/${lignes[0].entryId}`);
		await icone.focus();
		await capture565(page, '3-depenses-par-compte-analytique');
		await lien.click();
		await expect(page).toHaveURL(new RegExp(`/journal-entries/${lignes[0].entryId}$`));
	});
});

/*
 * Bloc `56-4` (AC-1, AC-2, AC-4, AC-5, AC-6, AC-9) — un compte du plan comptable ouvre son grand livre de l'exercice
 * courant, et *Retour* rend la page, case « archivés » cochée, à sa hauteur, rechargement compris ; le poste de
 * charge de l'accueil porte le titre du lien ; l'icône « Grand livre » du compte de TVA due de la facturation ouvre
 * son grand livre, et un réglage modifié la retient par le dialogue de confirmation. Le contrôle K9, la réévaluation
 * et la section des devises, qui demandent une société multi-devises (irréversible), sont dans
 * `account-links-k9.spec.ts`.
 *
 * Même fenêtre basse que les blocs précédents ; données créées par l'API, à des valeurs uniques.
 */
async function capture564(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-4-${nom}.png`, fullPage: false });
}

test.describe('56-4', () => {
	test.beforeEach(async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
	});

	test('plan comptable : un compte archivé ouvre le grand livre de l’exercice courant ; Retour rend la case et la hauteur ; rechargement ; axe', async ({ page }) => {
		test.setTimeout(90_000);
		const fy = await exerciceDuJour(page);
		const ctx = await authedApiContext(page);
		let compte: PlanAccount;
		try {
			// Un numéro en « 99… » : la ligne est au bas de la liste.
			const cree = await expenseAccount(ctx, 'E2E 56-4 archivé', '99');
			const res = await ctx.put(`/api/v1/accounts/${cree.id}/archive`, { data: { version: cree.version } });
			compte = cree;
			expect(res.ok(), `archivage : ${res.status()} ${await res.text()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/accounts');
		await expect(page.getByTestId('account-table')).toBeVisible({ timeout: 15000 });
		await expect(page.getByTestId(`account-row-${compte.number}`)).toHaveCount(0);
		// Le nom accessible du lien sépare le numéro du nom (revue P1, R1-5) : un compte actif du preset.
		const premier = page.getByTestId('account-table').locator('a').first();
		await expect(premier).toHaveAttribute('href', /./, { timeout: 15000 });
		const numero = (await premier.locator('[data-testid$="-number"]').textContent())!.trim();
		const nom = (await premier.locator('[data-testid$="-name"]').textContent())!.trim();
		await expect(premier).toHaveAccessibleName(`${numero} ${nom}`);
		// axe avant la case : une ligne archivée est atténuée (`opacity-50`, antérieur à la story).
		await axeSansViolation(page);
		await page.getByTestId('account-show-archived-toggle').check();
		const lien = page.getByTestId(`account-row-${compte.number}`).locator('a');
		await expect(lien).toHaveAttribute(
			'href',
			`/reports?tab=general-ledger&accountId=${compte.id}&from=${fy.startDate}&to=${fy.endDate}`,
			{ timeout: 15000 },
		);
		await lien.evaluate((el) => el.scrollIntoView({ block: 'end' }));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		// Le plan du preset est court : la page défile peu, mais défile (comme `defilerBas` du bloc 56-3).
		expect(y, 'la page a défilé').toBeGreaterThan(0);
		await lien.hover();
		await capture564(page, '1-plan-comptable-compte-archive');
		await lien.dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`tab=general-ledger&accountId=${compte.id}&from=${fy.startDate}&to=${fy.endDate}`));
		await page.goBack();
		await expect(page).toHaveURL(/\/accounts$/);
		await expect(page.getByTestId('account-show-archived-toggle')).toBeChecked();
		await expect(page.getByTestId(`account-row-${compte.number}`)).toBeVisible({ timeout: 15000 });
		await positionRendue(page, y);
		await page.reload();
		await expect(page.getByTestId('account-show-archived-toggle')).toBeChecked();
		await expect(page.getByTestId(`account-row-${compte.number}`)).toBeVisible({ timeout: 15000 });
	});

	test('accueil : le poste de charge garde son texte et gagne le titre du lien', async ({ page }) => {
		test.setTimeout(60_000);
		const ctx = await authedApiContext(page);
		let compte: PlanAccount;
		try {
			compte = await expenseAccount(ctx, 'E2E 56-4 charge', '68');
			const accounts: Array<{ id: number; number: string }> = await (await ctx.get('/api/v1/accounts')).json();
			const caisse = accounts.find((a) => a.number === '1000')!;
			const res = await ctx.post('/api/v1/journal-entries', {
				data: {
					entryDate: todayInZurich(),
					journal: 'OD',
					description: `E2E 56-4 charge ${compte.number}`,
					lines: [
						{ accountId: compte.id, debit: '987654.00', credit: '0.00' },
						{ accountId: caisse.id, debit: '0.00', credit: '987654.00' },
					],
				},
			});
			expect(res.ok(), `écriture : ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/');
		const poste = page.getByTestId('homepage-chart-post-link').filter({ hasText: compte.number });
		await expect(poste).toHaveAttribute('title', 'Voir le détail dans le grand livre', { timeout: 15000 });
		await expect(poste).toHaveText(`${compte.number} ${compte.name}`);
		await poste.scrollIntoViewIfNeeded();
		await poste.hover();
		await capture564(page, '2-accueil-poste-titre');
	});

	test('facturation : l’icône du compte de TVA due ouvre son grand livre ; Retour rend la hauteur ; un réglage modifié la retient ; axe', async ({ page }) => {
		test.setTimeout(90_000);
		const fy = await exerciceDuJour(page);
		const ctx = await authedApiContext(page);
		let tvaDue: number;
		try {
			const settings = await (await ctx.get('/api/v1/company/invoice-settings')).json();
			tvaDue = settings.defaultVatPayableAccountId;
			if (tvaDue == null) {
				const accounts: Array<{ id: number; number: string }> = await (await ctx.get('/api/v1/accounts')).json();
				tvaDue = accounts.find((a) => a.number === '2200')!.id;
			}
		} finally {
			await disposeContextSafe(ctx);
		}
		// Le compte de TVA due désigné (inchangé s'il l'était déjà).
		await setDesignatedAccountsViaApi(page, { defaultVatPayableAccountId: tvaDue });
		await page.goto('/settings/invoicing');
		const icone = page.getByTestId('settings-invoicing-vat-payable-ledger');
		await expect(icone).toHaveAttribute(
			'href',
			`/reports?tab=general-ledger&accountId=${tvaDue}&from=${fy.startDate}&to=${fy.endDate}`,
			{ timeout: 15000 },
		);
		await axeSansViolation(page);
		await icone.evaluate((el) => el.scrollIntoView({ block: 'center' }));
		await page.waitForTimeout(200);
		const y = await page.evaluate(() => window.scrollY);
		expect(y, 'la page a défilé').toBeGreaterThan(100);
		await icone.focus();
		await capture564(page, '3-facturation-icone-tva-due');
		await icone.dispatchEvent('click');
		await expect(page).toHaveURL(new RegExp(`tab=general-ledger&accountId=${tvaDue}&from=${fy.startDate}`));
		await page.goBack();
		await expect(page).toHaveURL(/\/settings\/invoicing$/);
		await expect(icone).toBeVisible({ timeout: 15000 });
		await positionRendue(page, y);

		// Un réglage modifié retient l'icône : le dialogue de confirmation, Rester garde la saisie.
		await page.getByTestId('settings-minimum-invoice-amount').fill('12.50');
		await icone.click();
		const dialog = page.getByTestId('unsaved-changes-dialog');
		await expect(dialog).toBeVisible();
		await expect(page).toHaveURL(/\/settings\/invoicing$/);
		await expect(page.getByTestId('unsaved-changes-stay')).toBeFocused();
		await capture564(page, '4-facturation-dialogue-modifications');
		await page.getByTestId('unsaved-changes-stay').click();
		await expect(dialog).toHaveCount(0);
		await expect(page.getByTestId('settings-minimum-invoice-amount')).toHaveValue('12.50');
		await expect(icone).toBeFocused();
	});
});
