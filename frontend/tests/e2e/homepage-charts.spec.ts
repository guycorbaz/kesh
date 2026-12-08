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
		await expect(others).toContainText('3');

		// La première part va de midi à 31,9 % du tour : son milieu, dans l'anneau (le centre
		// de sa boîte peut tomber dans le trou ou sur le total).
		await clickRing(page, 0.319 * Math.PI);
		await expect(page).toHaveURL(new RegExp(`/reports\\?tab=general-ledger&accountId=${largest}&`));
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
