/**
 * Story v014-1 puis story 66-2 (#852, #959) — Tests E2E Playwright du menu latéral en
 * accordéon : un seul groupe déplié à la fois, boutons `nav-group-<clé>-toggle` avec
 * `aria-expanded`, choix mémorisé sous `kesh:sidebar:open`, groupe de la page ouvert d'office
 * sans rien écrire, et garde de #851 (le menu défile) rejouée groupe par groupe.
 */

import path from 'node:path';
import { expect, test, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { afficherLoyersEtBaux } from './helpers/menu';

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	await afficherLoyersEtBaux(browser);
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function loginAsAdmin(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

const OPEN_KEY = 'kesh:sidebar:open';
const LEGACY_PREFIX = 'kesh:sidebar:expanded:';
const TOGGLES = '[data-testid^="nav-group-"][data-testid$="-toggle"]';
/** Une page d'aucun groupe : sans entrée mère au menu, ouverte à l'Administrateur. */
const PAGE_HORS_GROUPE = '/admin/client-number-issues';

/** Le choix enregistré (`kesh:sidebar:open`) ; `null` s'il n'y en a aucun. */
function choixEnregistre(page: Page): Promise<string | null> {
	return page.evaluate((k) => localStorage.getItem(k), OPEN_KEY);
}

/** Le bouton d'en-tête d'un groupe (le conteneur reste `nav-group-<clé>`). */
function toggleOf(page: Page, cle: string) {
	return page.locator(`nav[aria-label="Navigation principale"] [data-testid="nav-group-${cle}-toggle"]`);
}

/** Les boutons de groupe actuellement dépliés (au plus un). */
function ouverts(page: Page) {
	return page.locator(`nav[aria-label="Navigation principale"] ${TOGGLES}[aria-expanded="true"]`);
}

/**
 * Compte, par `addInitScript` (rejoué à chaque chargement de document), les écritures de
 * `localStorage` sur les seules clés `kesh:sidebar:` : `mode.svelte.ts` écrit aussi au
 * chargement. Se déclare AVANT toute pose d'état faite par un `addInitScript` du test.
 */
async function compterEcritures(page: Page): Promise<void> {
	await page.addInitScript(() => {
		const w = window as unknown as { __sidebarWrites: string[] };
		w.__sidebarWrites = [];
		const orig = Storage.prototype.setItem;
		Storage.prototype.setItem = function (k: string, v: string) {
			if (k.startsWith('kesh:sidebar:')) w.__sidebarWrites.push(`${k}=${v}`);
			return orig.call(this, k, v);
		};
	});
}

function ecritures(page: Page): Promise<string[]> {
	return page.evaluate(() => (window as unknown as { __sidebarWrites: string[] }).__sidebarWrites);
}

/** Marqueur posé sur `window` : relu après une navigation, il prouve qu'il n'y a pas eu de rechargement. */
async function poserMarqueur(page: Page): Promise<void> {
	await page.evaluate(() => {
		(window as unknown as { __marqueur: number }).__marqueur = 42;
	});
}
async function marqueur(page: Page): Promise<number | undefined> {
	return page.evaluate(() => (window as unknown as { __marqueur?: number }).__marqueur);
}

/** Efface tout état de menu (nouvelle et anciennes clés) puis charge `url` (rechargement complet). */
async function partirDeZero(page: Page, url: string): Promise<void> {
	await page.evaluate(
		([open, legacy]) => {
			localStorage.removeItem(open);
			for (const k of ['quotidien', 'mensuel', 'administration']) localStorage.removeItem(legacy + k);
		},
		[OPEN_KEY, LEGACY_PREFIX],
	);
	await page.goto(url);
}

test.describe('Sidebar navigation v014-1', () => {
	// ⚠️ Le groupe se cible par `data-testid`, jamais par `has-text("Administration")`. Le
	// libellé est traduit depuis la story 23-3b : identique en français, en allemand et en
	// anglais — mais `Amministrazione` en italien. Un sélecteur qui passe dans trois langues
	// sur quatre est plus traître qu'un sélecteur cassé, puisque rien ne le signale.
	test('groupe Administration fermé par défaut, ouverture au clic', async ({ page }) => {
		await loginAsAdmin(page);

		const sidebar = page.locator('nav[aria-label="Navigation principale"]');
		const admin = toggleOf(page, 'administration');

		// Défaut fermé.
		await expect(admin).toHaveAttribute('aria-expanded', 'false');

		// Click pour ouvrir.
		await admin.click();
		await expect(admin).toHaveAttribute('aria-expanded', 'true');
		await expect(sidebar.getByTestId('nav-link-users')).toBeVisible();
	});

	test('navigue vers les 5 entrées Administration', async ({ page }) => {
		await loginAsAdmin(page);
		const sidebar = page.locator('nav[aria-label="Navigation principale"]');
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'false');
		await toggleOf(page, 'administration').click();

		const routes = [
			{ testid: 'nav-link-accounts', url: '/accounts' },
			{ testid: 'nav-link-settings-fiscal-years', url: '/settings/fiscal-years' },
			{ testid: 'nav-link-bank-accounts', url: '/bank-accounts' },
			{ testid: 'nav-link-bank-import-profiles', url: '/bank-import/profiles' },
			{ testid: 'nav-link-reconciliation-rules', url: '/reconciliation/rules' },
		];

		for (const { testid, url } of routes) {
			await sidebar.locator(`[data-testid="${testid}"]`).click();
			await expect(page).toHaveURL(url);
			// Le groupe de la page courante est ouvert d'office : il reste ouvert.
			await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		}
	});

	test('persistence localStorage : Administration ouvert puis reload (page hors groupe) reste ouvert (AC5 a)', async ({ page }) => {
		await loginAsAdmin(page);
		const admin = toggleOf(page, 'administration');

		// L'état de départ se pose : aucun choix enregistré, sur une page hors de tout groupe
		// (`PAGE_HORS_GROUPE`) : sur `/`, Quotidien s'ouvre d'office et le test ne prouverait rien.
		await partirDeZero(page, PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await expect(admin).toHaveAttribute('aria-expanded', 'false');

		// Ouvrir le groupe : une écriture, la clé du groupe.
		await admin.click();
		await expect(admin).toHaveAttribute('aria-expanded', 'true');
		await expect.poll(() => choixEnregistre(page), { timeout: 2000 }).toBe('administration');

		// Reload — le choix est restitué.
		await page.reload();
		await expect(admin).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);

		// Sens inverse : fermer le groupe ouvert écrit `none` ; tout reste fermé au rechargement.
		await admin.click();
		await expect(ouverts(page)).toHaveCount(0);
		await expect.poll(() => choixEnregistre(page), { timeout: 2000 }).toBe('none');
		await page.reload();
		await expect(admin).toHaveAttribute('aria-expanded', 'false');
		await expect(ouverts(page)).toHaveCount(0);
	});

	test('AC1 — accordéon : après chaque clic, au plus un groupe déplié', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, PAGE_HORS_GROUPE);
		const listes = page.locator('nav[aria-label="Navigation principale"] [id^="nav-group-"][id$="-list"]:visible');
		// États : Quotidien (départ) → Mensuel → Administration → tout fermé.
		await expect(ouverts(page)).toHaveCount(1);
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await expect(listes).toHaveCount(1);

		await toggleOf(page, 'mensuel').click();
		await expect(ouverts(page)).toHaveCount(1);
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'true');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'false');
		await expect(listes).toHaveCount(1);

		await toggleOf(page, 'administration').click();
		await expect(ouverts(page)).toHaveCount(1);
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'false');
		await expect(listes).toHaveCount(1);

		await toggleOf(page, 'administration').click();
		await expect(ouverts(page)).toHaveCount(0);
		await expect(listes).toHaveCount(0);
	});

	test('AC2 — défaut : sans clé, sur une page hors groupe, Quotidien seul est ouvert', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'false');
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'false');
		await expect(ouverts(page)).toHaveCount(1);
	});

	// AC3 — le groupe de la page courante s'ouvre, quel que soit le choix mémorisé, sans écrire.
	// Une page par groupe, avec un choix mémorisé différent à chaque fois (#424 reste vrai).
	for (const { cle, url, memorise } of [
		{ cle: 'quotidien', url: '/contacts', memorise: 'administration' },
		{ cle: 'mensuel', url: '/journal-entries', memorise: 'quotidien' },
		// Story 80-6, lot A — « Loyers et baux ».
		{ cle: 'loyers', url: '/leases', memorise: 'quotidien' },
		{ cle: 'administration', url: '/accounts', memorise: 'mensuel' },
	]) {
		test(`AC3 — ${cle} : l'arrivée sur ${url} l'ouvre d'office, le choix « ${memorise} » n'est pas touché`, async ({ page }) => {
			await compterEcritures(page);
			await loginAsAdmin(page);
			await page.evaluate(([k, v]) => localStorage.setItem(k, v), [OPEN_KEY, memorise]);

			await page.goto(url);
			await expect(toggleOf(page, cle)).toHaveAttribute('aria-expanded', 'true');
			await expect(ouverts(page)).toHaveCount(1);
			expect(await ecritures(page), 'le dépliage d’office n’écrit rien').toEqual([]);
			expect(await choixEnregistre(page)).toBe(memorise);
		});
	}

	test('AC3 — sans choix mémorisé, l’arrivée sur une page de groupe n’écrit rien non plus', async ({ page }) => {
		await compterEcritures(page);
		await loginAsAdmin(page);
		await partirDeZero(page, '/users');
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		expect(await ecritures(page)).toEqual([]);
		expect(await choixEnregistre(page), 'valeur absente avant comme après').toBeNull();
	});

	test('AC4 a — #959 : le groupe ouvert d’office se referme quand on quitte sa page (navigation par le logo)', async ({ page }) => {
		await compterEcritures(page);
		await loginAsAdmin(page);
		await partirDeZero(page, '/users');
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		await poserMarqueur(page);

		// Hors du menu : aucun clic de groupe (un clic sur Quotidien refermerait Administration
		// par l'accordéon seul et le test passerait aussi sans le correctif).
		await page.locator('header a[href="/"]').click();
		await expect(page).toHaveURL('/');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'false');
		await expect(ouverts(page)).toHaveCount(1);
		expect(await marqueur(page), 'navigation côté client, sans rechargement').toBe(42);
		expect(await ecritures(page)).toEqual([]);
	});

	test('AC4 b — page hors groupe : le choix mémorisé reprend la main, pas le groupe précédent (choix (a))', async ({ page }) => {
		await compterEcritures(page);
		await loginAsAdmin(page);
		await page.evaluate(([k, v]) => localStorage.setItem(k, v), [OPEN_KEY, 'mensuel']);
		// Le bandeau des numéros de client porte le lien vers la page hors groupe : une fiche à
		// corriger, simulée.
		await page.route('**/api/v1/admin/client-number-issues', (route) =>
			route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({ count: 1, collisions: [], overlong: [] }),
			}),
		);
		await page.goto('/invoices');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await poserMarqueur(page);

		await page.getByTestId('client-number-issues-banner-link').click();
		await expect(page).toHaveURL(PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);
		expect(await marqueur(page), 'navigation côté client').toBe(42);
		expect(await ecritures(page)).toEqual([]);
	});

	test('120-5a (#1881) — page fille : son groupe s’ouvre malgré un autre choix, et l’entrée mère est marquée', async ({ page }) => {
		await loginAsAdmin(page);
		await page.evaluate(([k, v]) => localStorage.setItem(k, v), [OPEN_KEY, 'mensuel']);
		await page.goto('/invoices/new');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);
		await expect(page.getByTestId('nav-link-invoices')).toHaveAttribute('aria-current', 'true');
		await expect(page.locator(`${SIDEBAR} [aria-current]`)).toHaveCount(1);
	});

	test('AC4 c et c bis — un repli à la main est oublié au changement de chemin, y compris au retour A → B → A', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, '/invoices');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await poserMarqueur(page);

		// A = /invoices : l'utilisateur replie à la main.
		await toggleOf(page, 'quotidien').click();
		await expect(ouverts(page)).toHaveCount(0);

		// (c) page du même groupe (B = `/`) : le groupe se rouvre.
		await page.locator('header a[href="/"]').click();
		await expect(page).toHaveURL('/');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');

		// (c bis) retour sur A : le repli d'avant est oublié, le groupe de A est ouvert.
		await page.goBack();
		await expect(page).toHaveURL(/\/invoices$/);
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await page.goForward();
		await expect(page).toHaveURL('/');
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		expect(await marqueur(page), 'aucune navigation par rechargement').toBe(42);
	});

	test('AC4 c ter — un changement de query côté client ne remet pas le repli à zéro', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, '/reports');
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'true');
		await poserMarqueur(page);

		await toggleOf(page, 'mensuel').click();
		await expect(ouverts(page)).toHaveCount(0);

		// `/reports` écrit `?tab=…` par `goto` à chaque changement d'onglet (client, sans rechargement).
		await page.locator('#reports-tab-trial-balance').click();
		await expect(page).toHaveURL(/\/reports\?.*tab=/);
		await expect(page.locator('#reports-tab-trial-balance')).toHaveAttribute('aria-selected', 'true');
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'false');
		await expect(ouverts(page)).toHaveCount(0);
		expect(await marqueur(page), 'changement de query côté client').toBe(42);
	});

	test('AC4 d — un repli à la main puis un rechargement : le groupe se rouvre d’office, une seule écriture', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, '/invoices');
		await toggleOf(page, 'quotidien').click();
		await expect(ouverts(page)).toHaveCount(0);
		await expect.poll(() => choixEnregistre(page), { timeout: 2000 }).toBe('none');

		await compterEcritures(page); // pris en compte au rechargement
		await page.reload();
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		expect(await ecritures(page), 'le rechargement n’écrit rien').toEqual([]);
		expect(await choixEnregistre(page), 'seule l’écriture du clic de repli a eu lieu').toBe('none');
	});

	test('AC5 — un clic ⇒ une seule écriture de kesh:sidebar:open, anciennes clés intactes (M7, M10)', async ({ page }) => {
		await loginAsAdmin(page);
		await page.evaluate(
			([legacy]) => {
				localStorage.setItem(legacy + 'quotidien', 'false');
				localStorage.setItem(legacy + 'mensuel', 'true');
				localStorage.setItem(legacy + 'administration', 'true');
			},
			[LEGACY_PREFIX],
		);
		await compterEcritures(page);
		await page.goto(PAGE_HORS_GROUPE);
		await expect(ouverts(page)).toHaveCount(1);

		await toggleOf(page, 'administration').click();
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		await expect.poll(() => ecritures(page)).toEqual([`${OPEN_KEY}=administration`]);
		// Point de synchronisation : un second geste, puis comptage exact. Une seconde écriture
		// différée du premier clic serait arrivée avant la fin du second ; le `poll` ci-dessus
		// aurait passé au premier instant d'égalité.
		await toggleOf(page, 'mensuel').click();
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'true');
		await expect.poll(() => ecritures(page)).toHaveLength(2);
		expect(await ecritures(page), 'un clic, une écriture').toEqual([
			`${OPEN_KEY}=administration`,
			`${OPEN_KEY}=mensuel`,
		]);
		const anciennes = await page.evaluate((legacy) => {
			return ['quotidien', 'mensuel', 'administration'].map((k) => localStorage.getItem(legacy + k));
		}, LEGACY_PREFIX);
		expect(anciennes, 'les trois anciennes clés ne bougent pas').toEqual(['false', 'true', 'true']);
	});

	test('AC5 b — l’ancien format est lu sans rien écrire', async ({ page }) => {
		await compterEcritures(page);
		await loginAsAdmin(page);
		await page.evaluate(
			([open, legacy]) => {
				localStorage.removeItem(open);
				localStorage.setItem(legacy + 'quotidien', 'false');
				localStorage.setItem(legacy + 'mensuel', 'false');
				localStorage.setItem(legacy + 'administration', 'true');
			},
			[OPEN_KEY, LEGACY_PREFIX],
		);
		await page.goto(PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);
		expect(await ecritures(page)).toEqual([]);
		expect(await choixEnregistre(page)).toBeNull();
	});

	test('AC5 c — une valeur inconnue de kesh:sidebar:open vaut une clé absente', async ({ page }) => {
		await loginAsAdmin(page);
		await page.evaluate(([k, v]) => localStorage.setItem(k, v), [OPEN_KEY, 'foo']);
		await page.goto(PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);
	});

	test('AC5 d — un localStorage qui lève ne casse ni le rendu ni les clics', async ({ page }) => {
		const erreurs: string[] = [];
		page.on('pageerror', (e) => erreurs.push(e.message));
		await loginAsAdmin(page);
		await page.addInitScript(() => {
			const getItem = Storage.prototype.getItem;
			const setItem = Storage.prototype.setItem;
			Storage.prototype.getItem = function (k: string) {
				if (k.startsWith('kesh:sidebar:')) throw new Error('SecurityError');
				return getItem.call(this, k);
			};
			Storage.prototype.setItem = function (k: string, v: string) {
				if (k.startsWith('kesh:sidebar:')) throw new Error('QuotaExceededError');
				return setItem.call(this, k, v);
			};
		});
		await page.goto(PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
		await toggleOf(page, 'mensuel').click();
		await expect(toggleOf(page, 'mensuel')).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);
		await toggleOf(page, 'mensuel').click();
		await expect(ouverts(page)).toHaveCount(0);
		expect(erreurs, 'aucune erreur de page').toEqual([]);
	});

	test('AC6 — clavier : Entrée et Espace, focus conservé, ordre de tabulation, groupe fermé non atteignable', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, PAGE_HORS_GROUPE);
		const q = toggleOf(page, 'quotidien');
		// Tabulation jusqu'au bouton : on part du menu du profil (dernier contrôle de l'en-tête)
		// et l'on tabule jusqu'au bouton Quotidien (au plus six crans, bannières comprises).
		await page.getByTestId('user-menu-trigger').focus();
		let atteint = false;
		for (let i = 0; i < 6 && !atteint; i++) {
			await page.keyboard.press('Tab');
			atteint = await q.evaluate((el) => el === document.activeElement);
		}
		expect(atteint, 'le bouton Quotidien est atteint par la tabulation').toBe(true);
		await expect(q).toBeFocused();
		await expect(q).toHaveAttribute('aria-expanded', 'true');

		await page.keyboard.press('Enter');
		await expect(q).toHaveAttribute('aria-expanded', 'false');
		await expect(q).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(q).toHaveAttribute('aria-expanded', 'true');
		await page.keyboard.press('Space');
		await expect(q).toHaveAttribute('aria-expanded', 'false');
		await expect(q).toBeFocused();
		await page.keyboard.press('Space');
		await expect(q).toHaveAttribute('aria-expanded', 'true');
		await expect(q).toBeFocused();

		// Ordre : bouton Quotidien, ses entrées, bouton Mensuel (replié : ses entrées sautées),
		// bouton Loyers et baux (replié), bouton Administration (replié).
		await page.keyboard.press('Tab');
		await expect(page.getByTestId('nav-link-home')).toBeFocused();
		for (let i = 1; i < QUOTIDIEN.length; i++) await page.keyboard.press('Tab');
		await expect(page.getByTestId(QUOTIDIEN[QUOTIDIEN.length - 1])).toBeFocused();
		await page.keyboard.press('Tab');
		await expect(toggleOf(page, 'mensuel')).toBeFocused();
		await page.keyboard.press('Tab');
		await expect(toggleOf(page, 'loyers')).toBeFocused();
		await page.keyboard.press('Tab');
		await expect(toggleOf(page, 'administration')).toBeFocused();
	});

	test('AC6 c — aria-expanded, aria-controls et hidden s’accordent, à chaque état', async ({ page }) => {
		await loginAsAdmin(page);
		await partirDeZero(page, PAGE_HORS_GROUPE);
		const accord = async (attendu: string | null) => {
			for (const cle of GROUP_KEYS) {
				const bouton = toggleOf(page, cle);
				await expect(bouton).toHaveAttribute('aria-expanded', cle === attendu ? 'true' : 'false');
				const cible = await bouton.getAttribute('aria-controls');
				expect(cible, `aria-controls de ${cle}`).toBe(`nav-group-${cle}-list`);
				const liste = page.locator(`#${cible}`);
				await expect(liste, `liste de ${cle} présente au DOM`).toHaveCount(1);
				if (cle === attendu) await expect(liste).not.toHaveAttribute('hidden', /.*/);
				else await expect(liste).toHaveAttribute('hidden', /.*/);
			}
		};
		await accord('quotidien');
		await toggleOf(page, 'mensuel').click();
		await accord('mensuel');
		await toggleOf(page, 'mensuel').click();
		await accord(null);
	});

	test('auto-expand : l’ancien format « Administration fermé » n’empêche pas l’ouverture d’office (#424)', async ({ page }) => {
		await compterEcritures(page);
		await loginAsAdmin(page);
		await page.evaluate(([legacy]) => localStorage.setItem(legacy + 'administration', 'false'), [LEGACY_PREFIX]);
		await page.goto('/accounts');
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		expect(await ecritures(page)).toEqual([]);
	});
});

test.describe('Menu — les pages de prestataires (120-5a, #1888)', () => {
	test('un compte PayPal créé à l’écran fait paraître l’entrée sans rechargement ; archivé, elle part', async ({ page }) => {
		await loginAsAdmin(page);
		const ctx = await authedApiContext(page);
		let journalAccountId: number;
		try {
			const res = await ctx.post('/api/v1/accounts', {
				data: { number: '1096', name: 'Solde PayPal (menu)', accountType: 'Asset' },
			});
			expect(res.ok(), `compte du plan : ${res.status()} ${await res.text()}`).toBeTruthy();
			journalAccountId = ((await res.json()) as { id: number }).id;
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.goto('/bank-accounts');
		await expect(page.getByTestId('create-bank-account-button')).toBeVisible();
		await toggleOf(page, 'mensuel').click();
		const entree = page.getByTestId('nav-link-reconciliation-paypal');
		await expect(entree).toHaveCount(0);
		await poserMarqueur(page);

		await page.getByTestId('create-bank-account-button').click();
		await page.getByTestId('form-bank-name').fill('PayPal menu');
		await page.getByTestId('form-is-paypal').check();
		await page.getByTestId('form-paypal-account').fill('PayPal menu');
		await page.getByTestId('form-journal-account').selectOption(String(journalAccountId));
		await page.getByTestId('form-submit').click();
		await expect(page.getByTestId('create-bank-account-form')).toHaveCount(0);
		await expect(entree).toBeVisible();
		await expect(page.getByTestId('nav-link-reconciliation-wise')).toHaveCount(0);

		await page
			.locator('[data-testid^="bank-account-row-"]')
			.filter({ hasText: 'PayPal menu' })
			.locator('[data-testid^="archive-button-"]')
			.click();
		await page.getByTestId('archive-confirm-button').click();
		await expect(entree).toHaveCount(0);
		expect(await marqueur(page), 'sans rechargement').toBe(42);
	});
});

// ===========================================================================
// v0172-correctifs (#851) — « des entrées du menu disparaissent ». La cause lue
// au code : la barre latérale a une hauteur fixe (`h-[calc(100vh-3.5rem)]`)
// sans défilement, alors que l'Administrateur y a 33 entrées. AC-B5 est
// l'ORACLE DU SYMPTÔME, joué avant tout correctif : son résultat décide du
// correctif (C-v0172b-8). AC-B5 bis garde le correctif, AC-B5 ter l'aspect de
// la barre, AC-B6 l'hypothèse (réfutée) du rôle nul.
// ===========================================================================

const SIDEBAR = 'nav[aria-label="Navigation principale"]';
/** Les entrées, recomptées depuis `navGroups` (`+layout.svelte`). */
const QUOTIDIEN = [
	'nav-link-home',
	'nav-link-contacts',
	'nav-link-products',
	'nav-link-invoices',
	'nav-link-invoices-due-dates',
	'nav-link-invoices-reminders',
	'nav-link-credit-notes',
	'nav-link-supplier-invoices',
	'nav-link-supplier-invoices-import',
	'nav-link-payment-batches',
	'nav-link-bank-import',
];
const MENSUEL = [
	'nav-link-journal-entries',
	'nav-link-reconciliation',
	'nav-link-open-items',
	'nav-link-reports',
	// Story 83-2b (AC-1) — le décompte TVA, tous rôles (relevé à l'intégration de fin d'epic de
	// l'Epic 83 : l'entrée n'avait pas été portée ici, la spec n'étant pas au partiel de la story).
	'nav-link-vat',
	// Story 87-4 (AC-13) — l'échéancier de la TVA, tous rôles.
	'nav-link-vat-calendar',
	// Comptable+ (réservés au Comptable) : PayPal, Wise, Stripe.
	'nav-link-reconciliation-paypal',
	'nav-link-reconciliation-wise',
	'nav-link-reconciliation-stripe',
];
/** Story 80-6, lot A — « Loyers et baux », tous rôles ; Story 80-4c — « Immeubles » ; Story 80-5c — « Loyers du mois ». */
const LOYERS = ['nav-link-leases', 'nav-link-leases-invoices', 'nav-link-leases-buildings'];
const ADMINISTRATION = [
	'nav-link-accounts',
	'nav-link-settings-fiscal-years',
	'nav-link-bank-accounts',
	'nav-link-bank-import-profiles',
	'nav-link-reconciliation-rules',
	'nav-link-settings-projects',
	'nav-link-export',
	'nav-link-settings',
	'nav-link-settings-opening-balances',
	'nav-link-audit-log',
	'nav-link-users',
	'nav-link-settings-invoicing',
	'nav-link-settings-email-templates',
	'nav-link-admin-backup',
	'nav-link-admin-restore',
	'nav-link-admin-mcp',
	'nav-link-admin-mcp-sends',
	'nav-link-admin-mcp-prompts',
];
const GROUP_KEYS = ['quotidien', 'mensuel', 'loyers', 'administration'];

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test (hors dépôt). */
function capture851(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	// `KESH_E2E_CAPTURE_PHASE` (« avant » / « apres ») distingue les deux jeux de captures.
	const phase = process.env.KESH_E2E_CAPTURE_PHASE ?? 'apres';
	const file = `v0172b-851-${phase}-${name}.png`;
	return dossier ? path.join(dossier, file) : testInfo.outputPath(file);
}

/** Vrai si le lien est dans la fenêtre et que le point au centre de sa boîte est le lien. */
async function reachableNow(page: Page, testid: string): Promise<boolean> {
	return page.evaluate((id) => {
		const a = document.querySelector(`[data-testid="${id}"]`);
		if (!(a instanceof HTMLElement)) return false;
		const r = a.getBoundingClientRect();
		if (r.width === 0 || r.height === 0) return false;
		const cx = r.left + r.width / 2;
		const cy = r.top + r.height / 2;
		if (cx < 0 || cy < 0 || cx >= window.innerWidth || cy >= window.innerHeight) return false;
		const hit = document.elementFromPoint(cx, cy);
		return hit !== null && (hit === a || a.contains(hit));
	}, testid);
}

async function scrollPositions(page: Page): Promise<string> {
	return page.evaluate(
		(sel) => `${window.scrollY}:${document.querySelector(sel)?.scrollTop ?? 0}`,
		SIDEBAR,
	);
}

/**
 * « Atteignable » (AC-B5) : depuis le haut de la page et de la barre, la souris
 * posée sur la barre, des crans de molette (au plus 20, jusqu'à stabilité),
 * jusqu'à ce que le lien soit visé par le point au centre de sa boîte.
 */
async function reachable(page: Page, testid: string): Promise<boolean> {
	await page.evaluate((sel) => {
		window.scrollTo(0, 0);
		const nav = document.querySelector(sel);
		if (nav) nav.scrollTop = 0;
	}, SIDEBAR);
	await page.mouse.move(110, 400);
	for (let i = 0; i < 20; i++) {
		if (await reachableNow(page, testid)) return true;
		const before = await scrollPositions(page);
		await page.mouse.wheel(0, 200);
		await page.waitForTimeout(60);
		if ((await scrollPositions(page)) === before) break;
	}
	return reachableNow(page, testid);
}

type Releve = Record<string, boolean>;

async function releve(page: Page, ids: string[]): Promise<Releve> {
	const out: Releve = {};
	for (const id of ids) out[id] = await reachable(page, id);
	return out;
}

/** Part de l'état par défaut du menu (aucune clé : Quotidien seul déplié, sur `/`). */
async function resetGroups(page: Page): Promise<void> {
	await page.evaluate(
		([open, legacy, keys]) => {
			localStorage.removeItem(open as string);
			for (const k of keys as string[]) localStorage.removeItem(`${legacy}${k}`);
		},
		[OPEN_KEY, LEGACY_PREFIX, GROUP_KEYS],
	);
	await page.reload();
	await expect(toggleOf(page, 'quotidien')).toHaveAttribute('aria-expanded', 'true');
	await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'false');
	const minHeight = await page
		.getByTestId('nav-link-home')
		.evaluate((a) => getComputedStyle(a).minHeight);
	expect(minHeight, 'montage : mode guidé (liens de 44 px)').toBe('44px');
}

/** Affiche le bandeau de sauvegarde automatique (réponse de l'API simulée). */
async function showBackupBanner(page: Page): Promise<void> {
	await page.route('**/api/v1/admin/backup-schedule', (route) =>
		route.fulfill({
			status: 200,
			contentType: 'application/json',
			body: JSON.stringify({
				enabled: true,
				intervalHours: 24,
				retentionCount: 7,
				version: 1,
				lastAttemptAt: '2026-11-01T02:00:00Z',
				lastSuccessAt: null,
				lastSuccessFile: null,
				lastSuccessBytes: null,
				lastStatus: 'failed',
				lastFilesNotIncluded: null,
				lastCompleteFile: null,
				nextDueAt: '2026-11-05T02:00:00Z',
				overdue: false,
				lastSuccessInFuture: false,
			}),
		}),
	);
}

/**
 * Un compte chez chacun des trois prestataires : la société de test n'en a aucun, et leurs entrées
 * ne paraissent qu'avec un compte (Story 120-5a, #1888). Seule la lecture du menu est simulée.
 */
async function simulerPrestataires(page: Page): Promise<void> {
	const comptes = ['paypal', 'wise', 'stripe'].map((provider, i) => ({
		id: 9000 + i,
		bankName: provider,
		description: null,
		iban: null,
		qrIban: null,
		accountKind: 'bank',
		cardLast4: null,
		provider,
		paypal: null,
		wise: null,
		stripe: null,
		isPrimary: false,
		journalAccountId: null,
		version: 1,
		archived: false,
		closedOn: null,
		currentBalance: null,
		lastTransactionDate: null,
		statementClosingBalance: null,
		statementDate: null,
		ledgerBalanceAtStatement: null,
		statementGap: null,
	}));
	await page.route('**/api/v1/bank-accounts?includeClosed=true', (route) =>
		route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(comptes) }),
	);
}

/** Les entrées de chaque groupe, avec le nombre attendu (recomptées dans `navGroups`). */
const ENTREES: Record<string, { ids: string[]; attendu: number }> = {
	quotidien: { ids: QUOTIDIEN, attendu: 11 },
	mensuel: { ids: MENSUEL, attendu: 9 },
	loyers: { ids: LOYERS, attendu: 3 },
	administration: { ids: ADMINISTRATION, attendu: 18 },
};

/**
 * Le scénario de l'issue, rejoué groupe par groupe (l'accordéon n'en ouvre qu'un) : (1) pour
 * chaque groupe ouvert seul, toutes ses entrées sont atteignables par défilement ; (2)
 * Administration ouvert, cliquer Serveur MCP puis relever de nouveau ses 18 entrées.
 * Les relevés sont rendus par clé : celle de chaque groupe, puis `/admin/mcp`. Jamais par position :
 * un groupe de plus décalerait la lecture, et l'oracle comparerait deux relevés sans entrée commune.
 */
async function scenario851(
	page: Page,
	testInfo: TestInfo,
	variant: 'sans-bandeau' | 'avec-bandeau',
): Promise<Record<string, Releve>> {
	if (variant === 'avec-bandeau') await showBackupBanner(page);
	await simulerPrestataires(page);
	await loginAsAdmin(page);
	await resetGroups(page);
	if (variant === 'avec-bandeau') {
		await expect(page.getByTestId('backup-schedule-banner')).toBeVisible();
	} else {
		await expect(page.getByTestId('backup-schedule-banner')).toHaveCount(0);
	}
	const releves: Record<string, Releve> = {};
	for (const cle of GROUP_KEYS) {
		if ((await toggleOf(page, cle).getAttribute('aria-expanded')) !== 'true') {
			await toggleOf(page, cle).click();
		}
		await expect(toggleOf(page, cle)).toHaveAttribute('aria-expanded', 'true');
		await expect(ouverts(page)).toHaveCount(1);
		const { ids, attendu } = ENTREES[cle];
		await expect(
			page.locator(`${SIDEBAR} [data-testid="nav-group-${cle}"] a[data-testid^="nav-link-"]`),
			`entrées de ${cle} dans le DOM`,
		).toHaveCount(attendu);
		releves[cle] = await releve(page, ids);
	}
	await page.getByTestId('nav-link-admin-mcp').click();
	await expect(page).toHaveURL('/admin/mcp');
	await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
	const r4 = await releve(page, ADMINISTRATION);
	// Capture : la barre défilée jusqu'en bas, sur `/admin/mcp`, cadrée sur la fenêtre.
	await reachable(page, 'nav-link-admin-mcp-prompts');
	await page.screenshot({ path: capture851(testInfo, `admin-mcp-${variant}`) });
	releves['/admin/mcp'] = r4;
	await testInfo.attach(`releves-851-${variant}.json`, {
		body: JSON.stringify(releves, null, 2),
		contentType: 'application/json',
	});
	if (process.env.KESH_E2E_CAPTURES_DIR) {
		const fs = await import('node:fs');
		fs.writeFileSync(
			path.join(
				process.env.KESH_E2E_CAPTURES_DIR,
				`v0172b-851-${process.env.KESH_E2E_CAPTURE_PHASE ?? 'apres'}-releves-${variant}.json`,
			),
			JSON.stringify(releves, null, 2),
		);
	}
	return releves;
}

/** Les entrées atteignables au relevé `prev` qui ne le sont plus à `next`. */
function lost(prev: Releve, next: Releve): string[] {
	return Object.keys(prev).filter((id) => prev[id] && id in next && !next[id]);
}

test.describe('Menu latéral — #851 (v0172-correctifs)', () => {
	test.use({ viewport: { width: 1280, height: 720 } });

	for (const variant of ['sans-bandeau', 'avec-bandeau'] as const) {
		test(`AC-B5 — oracle du symptôme (${variant}) : aucune entrée atteignable ne cesse de l’être`, async ({
			page,
		}, testInfo) => {
			test.setTimeout(180_000);
			const releves = await scenario851(page, testInfo, variant);
			const avant = releves['administration'];
			const apres = releves['/admin/mcp'];
			// Sans cette garde, un départ où rien n'est atteignable rendrait l'oracle vert sans rien comparer.
			expect(Object.values(avant).filter(Boolean), 'entrées atteignables au départ').toHaveLength(ADMINISTRATION.length);
			expect(lost(avant, apres), 'entrées d’Administration perdues sur /admin/mcp').toEqual([]);
		});

		test(`AC-B5 bis — garde du correctif (${variant}) : toutes les entrées sont atteignables`, async ({
			page,
		}, testInfo) => {
			test.setTimeout(180_000);
			const releves = await scenario851(page, testInfo, variant);
			expect(Object.keys(releves)).toEqual([...GROUP_KEYS, '/admin/mcp']);
			const unreachable = Object.entries(releves).flatMap(([nom, r]) =>
				Object.entries(r)
					.filter(([, ok]) => !ok)
					.map(([id]) => `relevé ${nom} : ${id}`),
			);
			expect(unreachable).toEqual([]);
			if (variant === 'sans-bandeau') {
				const m = await page.evaluate((sel) => {
					window.scrollTo(0, 0);
					const nav = document.querySelector(sel) as HTMLElement;
					return {
						scrollY: window.scrollY,
						overflows: nav.scrollHeight > nav.clientHeight,
						overflowY: getComputedStyle(nav).overflowY,
					};
				}, SIDEBAR);
				expect(m).toEqual({ scrollY: 0, overflows: true, overflowY: 'auto' });
			}
		});
	}

	/** Mesure la boîte qui porte le fond et le filet de la barre, et le pied de page. */
	async function barBox(page: Page) {
		return page.evaluate((sel) => {
			window.scrollTo(0, 0);
			const nav = document.querySelector(sel) as HTMLElement;
			const bar = nav.closest('.bg-surface-alt') as HTMLElement;
			const r = bar.getBoundingClientRect();
			return {
				innerHeight: window.innerHeight,
				bottom: r.bottom,
				height: r.height,
				footerTop: document.querySelector('footer')!.getBoundingClientRect().top,
				borderRightWidth: getComputedStyle(bar).borderRightWidth,
			};
		}, SIDEBAR);
	}

	function expectBarAspect(m: Awaited<ReturnType<typeof barBox>>): void {
		expect(m.bottom, `fond et filet jusqu'au bas de la fenêtre : ${JSON.stringify(m)}`).toBeGreaterThanOrEqual(
			m.innerHeight - 1,
		);
		expect(m.height, JSON.stringify(m)).toBeGreaterThanOrEqual(m.innerHeight - 56 - 1);
		expect(m.footerTop, `pied de page sous le pli : ${JSON.stringify(m)}`).toBeGreaterThanOrEqual(
			m.innerHeight - 1,
		);
		expect(m.borderRightWidth).toBe('1px');
	}

	test('AC-B5 ter — l’aspect de la barre : Comptable tous groupes repliés, Administrateur Administration déplié', async ({
		page,
	}, testInfo) => {
		test.setTimeout(120_000);
		// Comptable : pas de bloc `adminOnly`.
		await loginAsAdmin(page);
		const comptable = `comptable-851-${Date.now()}`;
		const ctx = await authedApiContext(page);
		try {
			const cree = await ctx.post('/api/v1/users', {
				data: { username: comptable, password: 'MotDePasse12345', role: 'Comptable' },
			});
			expect(cree.ok(), `création du comptable : ${cree.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);
		await page.goto('/login');
		await page.fill('#username', comptable);
		await page.fill('#password', 'MotDePasse12345');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');
		await page.reload();
		// Sur `/`, le groupe Quotidien s'ouvre d'office (groupe de la page courante, règle 2) :
		// seul un clic le replie (`none` mémorisé ne suffirait pas).
		const quotidien = toggleOf(page, 'quotidien');
		await expect(quotidien).toHaveAttribute('aria-expanded', 'true');
		await quotidien.click();
		for (const k of GROUP_KEYS) {
			await expect(toggleOf(page, k)).toHaveAttribute('aria-expanded', 'false');
		}
		expectBarAspect(await barBox(page));
		await page.screenshot({ path: capture851(testInfo, 'aspect-comptable-replie') });

		// Administrateur, Administration déplié (le seul groupe qui l'est). Sur `/`, Quotidien
		// s'ouvrirait d'office : on charge une page hors groupe où le choix mémorisé s'applique.
		await clearAuthStorage(page);
		await loginAsAdmin(page);
		await page.evaluate(([k, v]) => localStorage.setItem(k, v), [OPEN_KEY, 'administration']);
		await page.goto(PAGE_HORS_GROUPE);
		await expect(toggleOf(page, 'administration')).toHaveAttribute('aria-expanded', 'true');
		expectBarAspect(await barBox(page));
		await page.screenshot({ path: capture851(testInfo, 'aspect-admin-deplie') });
	});

	test('AC-B6 — le groupe Administration compte 18 entrées sur chaque page', async ({ page }) => {
		await loginAsAdmin(page);
		for (const url of ['/admin/mcp', '/admin/mcp/sends', '/admin/mcp/prompts', '/users', '/']) {
			await page.goto(url);
			await expect(
				page.locator(`${SIDEBAR} [data-testid="nav-group-administration"] a[data-testid^="nav-link-"]`),
				url,
			).toHaveCount(18);
		}
	});
});
