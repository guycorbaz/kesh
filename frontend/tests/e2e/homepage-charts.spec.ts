/**
 * Story 33-3b (#918) — les deux graphiques de l'accueil : les valeurs traversent la
 * frontière HTTP, le clic de souris et le clavier mènent au même détail.
 *
 * Montage : `with-company-no-fy`, puis un exercice civil de douze mois créé ici — le
 * preset `with-company` en sème un de 132 mois. ⚠️ La route lit `Utc::now()` : dans la
 * première ou les deux premières heures du 1er janvier à Zurich, elle lit encore l'an
 * passé et cette spec rougit (`noOpenFiscalYear`). Ce rouge relève de l'issue de la date
 * UTC, non de cette spec.
 *
 * Sélecteurs `data-testid` seulement (garde `e2e-selecteurs-traduits`, #326).
 */
import { expect, test } from '@playwright/test';
import type { Locator, Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	authedApiContext,
	clearAuthStorage,
	disposeContextSafe,
	seedTestState,
} from './helpers/test-state';
import {
	createExpenseEntryViaApi,
	createFiscalYearViaApi,
	ensurePrimaryBankAccountViaApi,
	createJournalEntryViaApi,
	todayInZurich,
} from './helpers/api-fixtures';

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

/** Tabule jusqu'à `target`, avec une borne : un élément hors de l'ordre échoue au lieu de boucler. */
async function tabTo(page: Page, target: Locator) {
	const handle = await target.elementHandle();
	for (let i = 0; i < 200; i++) {
		await page.keyboard.press('Tab');
		const reached = await page.evaluate((el) => document.activeElement === el, handle);
		if (reached) return;
	}
	throw new Error('élément jamais atteint au clavier');
}

const currentMonth = () => todayInZurich().slice(0, 7);

/**
 * Clique un point de l'anneau des postes (Story 34-10, AC-8) : à l'angle donné (radians,
 * sens horaire depuis midi), à 80 % du rayon extérieur, au milieu de l'anneau dont le trou
 * va jusqu'à 60 % et porte le total. Géométrie de `PIE_GEOMETRY` : `viewBox` de 200,
 * centre (100, 100), rayon 96.
 */
async function clickRing(page: Page, angle: number) {
	const svg = page.getByTestId('homepage-card-expense-pie').locator('svg[role="img"]');
	// Empilées sous 1440 px, l'anneau peut tomber sous le pli : `mouse.click` ne vise que la fenêtre.
	await svg.scrollIntoViewIfNeeded();
	const box = (await svg.boundingBox())!;
	const scale = box.width / 200;
	const radius = 96 * 0.8 * scale;
	const x = box.x + 100 * scale + radius * Math.sin(angle);
	const y = box.y + 100 * scale - radius * Math.cos(angle);
	await page.mouse.click(x, y);
}

test.describe.serial('Graphiques de l’accueil, exercice ouvert (33-3b)', () => {
	const expenseLabel = uniq('Charge graphiques');
	let expenseAccountId = 0;
	let expenseAccountNumber = '';
	let fiscalYear = '';

	test.beforeAll(async () => {
		await seedTestState('with-company-no-fy');
	});

	test.afterEach(async ({ page }) => {
		await clearAuthStorage(page);
	});

	test('1. les valeurs traversent : tableau au bon mois, au bon poste, sur douze mois', async ({ page }) => {
		await login(page);
		fiscalYear = await createFiscalYearViaApi(page);
		const posted = await createExpenseEntryViaApi(page, expenseLabel, '123.45');
		expenseAccountId = posted.accountId;
		expenseAccountNumber = posted.accountNumber;
		await createJournalEntryViaApi(page, uniq('Produit graphiques'), '321.40');
		await page.goto('/');

		await expect(page.getByTestId('homepage-chart-month-mark')).toHaveCount(12);
		await page.getByTestId('homepage-chart-months-details').locator('summary').click();
		const row = page.locator(`tr[data-month="${currentMonth()}"]`);
		expect(Number(await row.getAttribute('data-revenues'))).toBe(321.4);
		expect(Number(await row.getAttribute('data-expenses'))).toBe(123.45);
		const post = page.locator(`tr[data-account-id="${expenseAccountId}"]`);
		expect(Number(await post.getAttribute('data-amount'))).toBe(123.45);
		expect(await post.getAttribute('data-share')).toBe('100.0');
	});

	test('2. clic de souris sur la marque d’un mois : ses écritures, et elles seules', async ({ page }) => {
		await login(page);
		// Une écriture d'un autre mois du même exercice : janvier, ou décembre en janvier.
		const month = currentMonth();
		const other = month.endsWith('-01') ? `${fiscalYear}-12-15` : `${fiscalYear}-01-15`;
		const otherLabel = uniq('Charge autre mois');
		await createExpenseEntryViaApi(page, otherLabel, '1.00', { number: '6990', date: other });
		await page.goto('/');

		const mark = page.locator(`[data-testid="homepage-chart-month-mark"][data-month="${month}"]`);
		await mark.click();
		const [y, m] = month.split('-').map(Number);
		const lastDay = String(new Date(Date.UTC(y, m, 0)).getUTCDate()).padStart(2, '0');
		await expect(page).toHaveURL(new RegExp(`/journal-entries\\?dateFrom=${month}-01&dateTo=${month}-${lastDay}$`));
		await expect(page.locator('tr').filter({ hasText: expenseLabel })).toHaveCount(1);
		await expect(page.locator('tr').filter({ hasText: otherLabel })).toHaveCount(0);
	});

	test('3. clic de souris sur une part dessinée en arc : le grand livre du compte, généré', async ({ page }) => {
		await login(page);
		const mark = page.getByTestId('homepage-chart-post-mark').first();
		await expect(mark.locator('path'), 'le navigateur clique un secteur d’anneau, non un cercle').toHaveCount(1);
		// La part fait presque le tour depuis midi, et le centre de l'anneau est un trou qui
		// porte le total : le point à neuf heures, dans l'épaisseur de l'anneau, est dans la part.
		await clickRing(page, (3 * Math.PI) / 2);
		await expect(page).toHaveURL(
			new RegExp(`/reports\\?tab=general-ledger&accountId=${expenseAccountId}&from=${fiscalYear}-01-01&to=${fiscalYear}-12-31`),
		);
		await expect(page.locator('tr').filter({ hasText: expenseLabel })).toHaveCount(1);
	});

	test('4a. au clavier : le lien du poste, même destination', async ({ page }) => {
		await login(page);
		const link = page.getByTestId('homepage-chart-post-link').first();
		await expect(link).toBeVisible();
		await expect(link).toContainText(expenseAccountNumber);
		await tabTo(page, link);
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(
			new RegExp(`/reports\\?tab=general-ledger&accountId=${expenseAccountId}&from=${fiscalYear}-01-01&to=${fiscalYear}-12-31`),
		);
	});

	test('4b. au clavier : le résumé s’ouvre, puis le lien du mois', async ({ page }) => {
		await login(page);
		const summary = page.getByTestId('homepage-chart-months-details').locator('summary');
		await expect(summary).toBeVisible();
		await tabTo(page, summary);
		await page.keyboard.press('Enter');
		const link = page.locator(`tr[data-month="${currentMonth()}"]`).getByTestId('homepage-chart-month-link');
		await expect(link).toBeVisible();
		await tabTo(page, link);
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(new RegExp(`/journal-entries\\?dateFrom=${currentMonth()}-01&dateTo=`));
	});

	test('5. une contre-passation dans l’exercice : le poste et le mois reviennent', async ({ page }) => {
		await login(page);
		const extra = await createExpenseEntryViaApi(page, uniq('Charge corrigée'), '77.77');
		await page.goto('/');
		const post = page.locator(`tr[data-account-id="${expenseAccountId}"]`);
		await expect(post).toBeVisible();
		expect(Number(await post.getAttribute('data-amount'))).toBe(201.22);

		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post(`/api/v1/journal-entries/${extra.id}/reverse`);
			expect(res.ok(), `reverse: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/');
		await expect(post).toBeVisible();
		expect(Number(await post.getAttribute('data-amount'))).toBe(123.45);
		const row = page.locator(`tr[data-month="${currentMonth()}"]`);
		expect(Number(await row.getAttribute('data-expenses'))).toBe(123.45);
	});

	test('6. un rôle Consultation voit les mêmes graphiques et les mêmes liens', async ({ page }) => {
		await login(page);
		const username = `consult-charts-${Date.now()}`;
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post('/api/v1/users', {
				data: { username, password: 'MotDePasse12345', role: 'Consultation' },
			});
			expect(res.ok(), `create user: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);
		await login(page, username, 'MotDePasse12345');
		await expect(page.getByTestId('homepage-chart-month-mark')).toHaveCount(12);
		await expect(page.getByTestId('homepage-chart-post-link')).toHaveCount(2);
		await expect(page.getByTestId('homepage-chart-month-link')).toHaveCount(12);
	});

	test('6b. six parts depuis l’API : cinq comptes et « Autres », et le clic sur un arc', async ({ page }) => {
		await login(page);
		let largest = 0;
		for (const [number, amount] of [
			['6100', '900.00'],
			['6200', '700.00'],
			['6300', '500.00'],
			['6400', '300.00'],
			['6500', '200.00'],
			['6600', '100.00'],
		]) {
			const posted = await createExpenseEntryViaApi(page, uniq(`Charge ${number}`), amount, { number });
			if (number === '6100') largest = posted.accountId;
		}
		await page.goto('/');

		// Base : 2'700, plus 123.45 (le compte du scénario 1) et 1.00 (celui du scénario 2).
		const marks = page.getByTestId('homepage-chart-post-mark');
		await expect(marks).toHaveCount(5);
		await expect(page.getByTestId('homepage-chart-others-mark')).toHaveCount(1);
		await expect(
			page.getByTestId('homepage-card-expense-pie').locator('svg[role="img"] path'),
			'six secteurs d’anneau réellement rendus, aucun cercle ; le centre n’est pas un path',
		).toHaveCount(6);
		const first = page.locator(`tr[data-account-id="${largest}"]`);
		expect(await first.getAttribute('data-share')).toBe('31.9');
		const others = page.getByTestId('homepage-chart-others-row');
		expect(Number(await others.getAttribute('data-amount'))).toBe(224.45);
		await expect(others.getByRole('rowheader')).toHaveText('Autres (3)');

		// La première part va de midi à 31,9 % du tour : son milieu, dans l'anneau (le centre
		// de sa boîte peut tomber dans le trou ou sur le total).
		await clickRing(page, 0.319 * Math.PI);
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger&accountId=${largest}&`));
	});

	test('14. au survol d’une demi-zone, même au-dessus d’une barre basse : la barre visée et son montant ; un clic ouvre le mois (95-6)', async ({ page }) => {
		await login(page);
		const month = currentMonth();
		const mark = page.locator(`[data-testid="homepage-chart-month-mark"][data-month="${month}"]`);
		await page.getByTestId('homepage-chart-months-details').locator('summary').click();
		const row = page.locator(`tr[data-month="${month}"]`);
		const expenseText = (await row.locator('td').nth(1).innerText()).trim();
		const revenueText = (await row.locator('td').nth(0).innerText()).trim();

		// Le centre de la demi-zone est à mi-hauteur du graphique : au-dessus des barres du mois.
		const zone = mark.locator('[data-zone="expense"]');
		const bar = mark.locator('[data-bar="expense"]');
		const zoneBox = (await zone.boundingBox())!;
		const barBox = (await bar.boundingBox())!;
		expect(zoneBox.height, 'la zone couvre toute la hauteur, au-delà de la barre').toBeGreaterThan(barBox.height);
		await zone.hover();
		await expect(bar).toHaveAttribute('data-highlighted', 'true');
		await expect(page.locator('[data-bar][data-highlighted="true"]')).toHaveCount(1);
		await expect(page.locator('[data-bar][data-dimmed="true"]').first()).toBeAttached();
		await expect(page.getByTestId('homepage-chart-hover-amount')).toContainText(`dépenses ${expenseText}`);

		await mark.locator('[data-zone="revenue"]').hover();
		await expect(mark.locator('[data-bar="revenue"]')).toHaveAttribute('data-highlighted', 'true');
		await expect(page.getByTestId('homepage-chart-hover-amount')).toContainText(`revenus ${revenueText}`);

		await page.mouse.move(2, 2);
		await expect(page.locator('[data-highlighted]')).toHaveCount(0);
		await expect(page.getByTestId('homepage-chart-hover-amount')).toHaveText('');

		await zone.click();
		await expect(page).toHaveURL(new RegExp(`/journal-entries\\?dateFrom=${month}-01&dateTo=`));
	});

	test('14b. un mois sans mouvement : le survol écrit 0.00, sans barre à accentuer (95-6)', async ({ page }) => {
		await login(page);
		const empty = page.locator('[data-testid="homepage-chart-month-mark"]').filter({
			hasNot: page.locator('[data-bar]'),
		});
		await expect(empty.first()).toBeAttached();
		await empty.first().locator('[data-zone="revenue"]').hover();
		await expect(page.getByTestId('homepage-chart-hover-amount')).toContainText('revenus 0.00');
		await expect(page.locator('[data-highlighted]')).toHaveCount(0);
	});

	test.describe('au doigt (95-6)', () => {
		test.use({ hasTouch: true });
		test('15. un toucher sur un mois ouvre ses écritures', async ({ page }) => {
			await login(page);
			const month = currentMonth();
			await page.locator(`[data-testid="homepage-chart-month-mark"][data-month="${month}"] [data-zone="revenue"]`).tap();
			await expect(page).toHaveURL(new RegExp(`/journal-entries\\?dateFrom=${month}-01&dateTo=`));
		});
	});

	test('16. le total de l’exercice égale la somme des mois du tableau, ces deux montants seulement (95-6)', async ({ page }) => {
		await login(page);
		await page.getByTestId('homepage-chart-months-details').locator('summary').click();
		const rows = page.locator('tbody tr[data-month]');
		let revenues = 0;
		let expenses = 0;
		for (const r of await rows.all()) {
			revenues += Number(await r.getAttribute('data-revenues'));
			expenses += Number(await r.getAttribute('data-expenses'));
		}
		const num = async (id: string) => Number(((await page.getByTestId(id).textContent()) ?? '').replace(/[’'\s]/g, ''));
		expect(await num('homepage-total-amount-revenue')).toBeCloseTo(revenues, 2);
		expect(await num('homepage-total-amount-expense')).toBeCloseTo(expenses, 2);
		await expect(page.getByTestId('homepage-total-summary').locator('text')).toHaveCount(2);
		await expect(page.getByTestId('homepage-total-summary')).toHaveAttribute('role', 'img');
	});

	test('8a. axe-core sans violation, tableau des mois fermé puis ouvert', async ({ page }) => {
		await login(page);
		await expect(page.getByTestId('homepage-chart-post-mark').first()).toBeVisible();
		await expect(page.getByTestId('homepage-card-recent-entries').locator('ul, p').first()).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		await page.getByTestId('homepage-chart-months-details').locator('summary').click();
		await expect(page.getByTestId('homepage-chart-month-link').first()).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
});

test.describe('Graphiques de l’accueil, sans exercice (33-3b)', () => {
	test.beforeAll(async () => {
		await seedTestState('with-company-no-fy');
	});

	test.afterEach(async ({ page }) => {
		await clearAuthStorage(page);
	});

	test('7. aucun exercice : la phrase, aucune liste, aucun graphique', async ({ page }) => {
		await login(page);
		await expect(page.getByTestId('homepage-charts-no-fiscal-year')).toBeVisible();
		await expect(page.getByTestId('homepage-fiscal-year-select')).toHaveCount(0);
		await expect(page.getByTestId('homepage-card-monthly-bars')).toHaveCount(0);
		await expect(page.getByTestId('homepage-card-expense-pie')).toHaveCount(0);
	});

	test('8b. axe-core sans violation', async ({ page }) => {
		await login(page);
		await expect(page.getByTestId('homepage-charts-no-fiscal-year')).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
});

/** Un exercice civil de l'année `year`, créé par l'API ; renvoie son identifiant. */
async function createYear(page: Page, year: number): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/fiscal-years', {
			data: { name: `Exercice ${year}`, startDate: `${year}-01-01`, endDate: `${year}-12-31` },
		});
		expect(res.ok(), `create fiscal year ${year}: ${res.status()}`).toBeTruthy();
		return ((await res.json()) as { id: number }).id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Le texte de l'option choisie de la liste des exercices de l'accueil. */
async function shownYear(page: Page): Promise<string> {
	return (await page.getByTestId('homepage-fiscal-year-select').locator('option:checked').innerText()).trim();
}

test.describe.serial('Choix de l’exercice affiché (95-5, #1950, #1951)', () => {
	const year = Number(todayInZurich().slice(0, 4));
	const previous = year - 1;
	let previousId = 0;

	test.beforeAll(async () => {
		await seedTestState('with-company-no-fy');
	});

	test.afterEach(async ({ page }) => {
		await clearAuthStorage(page);
	});

	test('9. l’exercice du jour n’existe pas encore : l’exercice précédent s’affiche, sans message', async ({ page }) => {
		await login(page);
		previousId = await createYear(page, previous);
		await createExpenseEntryViaApi(page, uniq('Charge exercice précédent'), '88.00', {
			date: `${previous}-06-15`,
		});
		// Un compte bancaire (inventé) : la troisième tuile se place aussi (scénario 12).
		await ensurePrimaryBankAccountViaApi(page);
		await page.goto('/');

		await expect(page.getByTestId('homepage-card-monthly-bars')).toBeVisible();
		await expect(page.getByTestId('homepage-charts-no-fiscal-year')).toHaveCount(0);
		expect(await shownYear(page)).toBe(`${previous}`);
		await expect(page.getByTestId('homepage-card-monthly-bars')).toContainText(`${previous}`);
		await page.getByTestId('homepage-chart-months-details').locator('summary').click();
		const row = page.locator(`tr[data-month="${previous}-06"]`);
		expect(Number(await row.getAttribute('data-expenses'))).toBe(88);
	});

	test('10. l’exercice du jour est créé : il devient le défaut ; un exercice clos se choisit, les liens le suivent, rien n’est retenu', async ({ page }) => {
		await login(page);
		await createYear(page, year);
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post(`/api/v1/fiscal-years/${previousId}/close`, { data: {} });
			expect(res.ok(), `close: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/');
		await expect(page.getByTestId('homepage-card-monthly-bars')).toBeVisible();
		expect(await shownYear(page)).toBe(`${year}`);
		const options = await page.getByTestId('homepage-fiscal-year-select').locator('option').allInnerTexts();
		expect(options.map((o) => o.trim())).toEqual([`${year}`, `${previous} (Clôturé)`]);

		// Les trois tuiles ne rechargent rien quand on choisit.
		const tileCalls: string[] = [];
		page.on('request', (r) => {
			const u = r.url();
			if (u.includes('/api/v1/journal-entries') || u.includes('/api/v1/invoices/due-dates') || u.includes('/api/v1/bank-accounts')) {
				tileCalls.push(u);
			}
		});
		await page.getByTestId('homepage-fiscal-year-select').selectOption({ label: `${previous} (Clôturé)` });
		await expect(page.getByTestId('homepage-card-monthly-bars')).toContainText(`${previous} (Clôturé)`);
		await expect(page.getByTestId('homepage-card-expense-pie')).toContainText(`${previous} (Clôturé)`);
		expect(tileCalls, 'les tuiles ne dépendent pas du choix').toEqual([]);

		// Une part ouvre le grand livre du compte sur les bornes de l'exercice affiché (AC5).
		await expect(page.getByTestId('homepage-chart-post-link').first()).toHaveAttribute(
			'href',
			new RegExp(`from=${previous}-01-01&to=${previous}-12-31`),
		);

		// Un mois ouvre ses écritures, borné à ce mois de l'exercice affiché.
		await page.locator(`[data-testid="homepage-chart-month-mark"][data-month="${previous}-06"]`).click();
		await expect(page).toHaveURL(
			new RegExp(`/journal-entries\\?dateFrom=${previous}-06-01&dateTo=${previous}-06-30$`),
		);

		// Le choix n'est pas retenu : au retour, le défaut.
		await page.goto('/');
		await expect(page.getByTestId('homepage-card-monthly-bars')).toBeVisible();
		expect(await shownYear(page)).toBe(`${year}`);
	});

	test('11. un rôle Consultation voit la même liste', async ({ page }) => {
		await login(page);
		const username = `consult-95-5-${Date.now()}`;
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post('/api/v1/users', {
				data: { username, password: 'MotDePasse12345', role: 'Consultation' },
			});
			expect(res.ok(), `create user: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);
		await login(page, username, 'MotDePasse12345');
		await expect(page.getByTestId('homepage-card-monthly-bars')).toBeVisible();
		const options = await page.getByTestId('homepage-fiscal-year-select').locator('option').allInnerTexts();
		expect(options.map((o) => o.trim())).toEqual([`${year}`, `${previous} (Clôturé)`]);
	});

	for (const width of [1440, 1280, 900]) {
		test(`12. à ${width} px : le titre, la liste, les graphiques, puis les tuiles`, async ({ page }) => {
			await page.setViewportSize({ width, height: 900 });
			await login(page);
			await expect(page.getByTestId('homepage-card-monthly-bars')).toBeVisible();
			await expect(page.getByTestId('homepage-card-recent-entries')).toBeVisible();
			await expect(page.getByTestId('homepage-card-bank-accounts')).toBeVisible();
			const tops: number[] = [];
			for (const loc of [
				page.locator('h1'),
				page.getByTestId('homepage-fiscal-year-select'),
				page.getByTestId('homepage-card-monthly-bars'),
				page.getByTestId('homepage-card-expense-pie'),
				page.getByTestId('homepage-card-recent-entries'),
				page.getByTestId('homepage-card-open-invoices'),
				page.getByTestId('homepage-card-bank-accounts'),
			]) {
				tops.push((await loc.boundingBox())!.y);
			}
			for (let i = 0; i < tops.length - 1; i++) {
				expect(tops[i], `élément ${i} au-dessus de ${i + 1} : ${tops}`).toBeLessThanOrEqual(tops[i + 1]);
			}
			// Au clavier : de la liste, la touche Tab entre dans les graphiques, non dans une tuile.
			await page.getByTestId('homepage-fiscal-year-select').focus();
			await page.keyboard.press('Tab');
			await expect(page.getByTestId('homepage-card-monthly-bars').locator(':focus')).toHaveCount(1);
		});
	}

	test('13. axe-core sans violation avec la liste', async ({ page }) => {
		await login(page);
		await expect(page.getByTestId('homepage-fiscal-year-select')).toBeVisible();
		await expect(page.getByTestId('homepage-card-recent-entries').locator('ul, p').first()).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
});

test.describe.serial('Graphiques de l’accueil, grands montants et disposition (95-6, #1273, #1155)', () => {
	test.beforeAll(async () => {
		await seedTestState('with-company-no-fy');
	});

	test.afterEach(async ({ page }) => {
		await clearAuthStorage(page);
	});

	test('17. des montants à sept chiffres sont semés', async ({ page }) => {
		await login(page);
		await createFiscalYearViaApi(page);
		await createExpenseEntryViaApi(page, uniq('Charge sept chiffres'), '1234567.00');
		await createJournalEntryViaApi(page, uniq('Produit sept chiffres'), '1234567.00');
		await ensurePrimaryBankAccountViaApi(page);
		await page.goto('/');
		await expect(page.getByTestId('homepage-total-amount-revenue')).toHaveText('1’234’567.00');
		await expect(page.getByTestId('homepage-total-amount-expense')).toHaveText('1’234’567.00');
	});

	for (const width of [1440, 1280, 900]) {
		test(`18. à ${width} px : disposition des deux cartes et du résumé`, async ({ page }) => {
			await page.setViewportSize({ width, height: 900 });
			await login(page);
			const monthly = page.getByTestId('homepage-card-monthly-bars');
			const pie = page.getByTestId('homepage-card-expense-pie');
			await expect(monthly).toBeVisible();
			const m = (await monthly.boundingBox())!;
			const p = (await pie.boundingBox())!;
			if (width >= 1440) {
				expect(p.x, 'l’anneau à droite de la carte mensuelle').toBeGreaterThan(m.x + m.width - 1);
				expect(Math.abs(p.y - m.y)).toBeLessThan(2);
				const ratio = m.width / p.width;
				expect(ratio, `deux tiers et un tiers : ${ratio}`).toBeGreaterThan(1.9);
				expect(ratio).toBeLessThan(2.2);
			} else {
				expect(p.y, 'cartes empilées').toBeGreaterThanOrEqual(m.y + m.height - 1);
				expect(Math.abs(p.x - m.x)).toBeLessThan(2);
				expect(Math.abs(p.width - m.width)).toBeLessThan(2);
			}
			const chart = (await monthly.locator('svg[role="img"]').first().boundingBox())!;
			const total = (await page.getByTestId('homepage-total-summary').boundingBox())!;
			// M1 : l'intitulé visible est au-dessus des deux barres, dans la largeur du résumé.
			const heading = page.getByTestId('homepage-total-heading');
			await expect(heading).toBeVisible();
			await expect(heading).toHaveText('Total de l’exercice');
			const h = (await heading.boundingBox())!;
			expect(h.y + h.height, 'l’intitulé au-dessus du dessin du résumé').toBeLessThanOrEqual(total.y + 1);
			expect(h.x).toBeGreaterThanOrEqual(total.x - 1);
			expect(h.x + h.width).toBeLessThanOrEqual(total.x + total.width + 1);
			if (width >= 1024) {
				expect(total.x, 'le résumé à droite du graphique').toBeGreaterThanOrEqual(chart.x + chart.width - 1);
			} else {
				expect(total.y, 'le résumé sous le graphique').toBeGreaterThanOrEqual(chart.y + chart.height - 1);
			}
		});
	}

	for (const width of [1440, 1280]) {
		test(`19. à ${width} px : texte d’au moins 10 px rendus, sept chiffres sans débordement`, async ({ page }) => {
			await page.setViewportSize({ width, height: 900 });
			await login(page);
			const monthly = page.getByTestId('homepage-card-monthly-bars');
			await expect(monthly).toBeVisible();

			// Taille rendue = corps en unités du viewBox × échelle du dessin.
			const rendered = async (svgSel: string, textSel: string) =>
				page.evaluate(
					([a, b]) => {
						const svg = document.querySelector(a) as SVGSVGElement;
						const text = svg.querySelector(b) as SVGTextElement;
						const vb = svg.viewBox.baseVal;
						return parseFloat(getComputedStyle(text).fontSize) * (svg.getBoundingClientRect().width / vb.width);
					},
					[svgSel, textSel],
				);
			const axis = await rendered('[data-testid="homepage-card-monthly-bars"] svg.chart', 'text.axis');
			const amount = await rendered('[data-testid="homepage-total-summary"]', 'text.total-amount');
			expect(axis, `étiquettes d’axe : ${axis}px`).toBeGreaterThanOrEqual(10);
			expect(amount, `montants du résumé : ${amount}px`).toBeGreaterThanOrEqual(10);

			// Aucun débordement : les cartes, les deux montants entre eux, les étiquettes d'axe, le tableau des postes.
			for (const id of ['homepage-card-monthly-bars', 'homepage-card-expense-pie']) {
				const overflow = await page.getByTestId(id).evaluate((el) => el.scrollWidth - el.clientWidth);
				expect(overflow, `${id} déborde`).toBeLessThanOrEqual(1);
			}
			const r = (await page.getByTestId('homepage-total-amount-revenue').boundingBox())!;
			const e = (await page.getByTestId('homepage-total-amount-expense').boundingBox())!;
			expect(r.x + r.width, 'les deux montants du résumé ne se chevauchent pas').toBeLessThanOrEqual(e.x);
			const svgBox = (await page.getByTestId('homepage-total-summary').boundingBox())!;
			expect(r.x).toBeGreaterThanOrEqual(svgBox.x - 0.5);
			expect(e.x + e.width).toBeLessThanOrEqual(svgBox.x + svgBox.width + 0.5);
			const cardBox = (await monthly.boundingBox())!;
			const chartSvg = (await monthly.locator('svg.chart').boundingBox())!;
			for (const t of await monthly.locator('svg.chart text.axis').all()) {
				const b = (await t.boundingBox())!;
				expect(b.x).toBeGreaterThanOrEqual(chartSvg.x - 0.5);
				expect(b.x + b.width).toBeLessThanOrEqual(chartSvg.x + chartSvg.width + 0.5);
			}
			expect(chartSvg.x + chartSvg.width).toBeLessThanOrEqual(cardBox.x + cardBox.width);
			const pieBox = (await page.getByTestId('homepage-card-expense-pie').boundingBox())!;
			for (const cell of await page.getByTestId('homepage-card-expense-pie').locator('td').all()) {
				const b = (await cell.boundingBox())!;
				expect(b.x + b.width, 'cellule du tableau des postes dans sa carte').toBeLessThanOrEqual(pieBox.x + pieBox.width);
			}
		});
	}

	for (const width of [1440, 1280]) {
		test(`19b. à ${width} px, plus de douze mois : étiquettes d’axe d’au moins 10 px rendus (95-6, L1)`, async ({ page }) => {
			await page.setViewportSize({ width, height: 900 });
			// Le résumé réel, prolongé de trois mois : la carte passe en pleine largeur (dessin de 1200).
			await page.route('**/api/v1/reports/homepage-summary*', async (route) => {
				const response = await route.fetch();
				const body = await response.json();
				if (body.state === 'open') {
					const last = body.months[body.months.length - 1];
					const year = Number(String(last.month).slice(0, 4)) + 1;
					for (const m of ['01', '02', '03']) {
						body.months.push({ month: `${year}-${m}`, from: `${year}-${m}-01`, to: `${year}-${m}-28`, revenues: '1000.00', expenses: '500.00' });
					}
				}
				await route.fulfill({ response, json: body });
			});
			await login(page);
			const svg = page.getByTestId('homepage-card-monthly-bars').locator('svg.chart');
			await expect(svg).toHaveClass(/wide/);
			const axis = await svg.evaluate((el) => {
				const text = el.querySelector('text.axis') as SVGTextElement;
				const vb = (el as unknown as SVGSVGElement).viewBox.baseVal;
				return parseFloat(getComputedStyle(text).fontSize) * (el.getBoundingClientRect().width / vb.width);
			});
			expect(axis, `étiquettes d’axe au-delà de douze mois : ${axis}px`).toBeGreaterThanOrEqual(10);
			// L'intitulé du total reste visible sur la carte pleine largeur.
			await expect(page.getByTestId('homepage-total-heading')).toBeVisible();
		});
	}

	test('20. axe-core sans violation avec le résumé', async ({ page }) => {
		await login(page);
		await expect(page.getByTestId('homepage-total-summary')).toBeVisible();
		await expect(page.getByTestId('homepage-card-recent-entries').locator('ul, p').first()).toBeVisible();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
});
