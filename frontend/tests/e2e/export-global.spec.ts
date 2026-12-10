/**
 * Story 9-2b — Test Playwright E2E : export global ZIP via UI.
 *
 * Scénario AC #32 :
 *   1. Login admin.
 *   2. Navigation `/export`.
 *   3. Assert page contient titre `export-global-title` + bouton « Lancer
 *      l'export » visible.
 *   4. Cliquer « Lancer l'export ».
 *   5. Pendant la génération, assert bouton `disabled` avec libellé
 *      « Génération de l'export… » (AC #25 état UX).
 *   6. `await page.waitForEvent('download')` → `await download.saveAs(...)`.
 *   7. `fs.readFile(filepath)` → assert byte signature `PK\x03\x04` + filename
 *      pattern `kesh-export-.+-YYYY-MM-DD.zip` (AC #28).
 *   8. Assert bouton redevient `enabled` post-download.
 *
 * Pattern download : `download.saveAs(...)` puis `fs.readFile()` — PAS
 * `download.path()` qui peut retourner `null` (cohérent Story 9-2a Pass 1
 * ECH-M5).
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true + seed `with-company` +
 * Playwright browsers (Ubuntu 26.04+ : PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64).
 *
 * Pas exécuté par la CI principale (cf. CLAUDE.md — Test Locally First, run
 * manuel pré-push).
 */

import { expect, test, type Page } from '@playwright/test';
import * as fs from 'node:fs';
import * as path from 'node:path';
import * as os from 'node:os';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

// Pass 1 code-review H7 (C4-ECH-H3) — variable partagée pour cleanup robuste
// même si le test fail entre `saveAs` et la fin de la suite.
let savedZipPath: string | null = null;

test.afterEach(async ({ page }) => {
	// Cleanup ZIP éphémère sauvegardé pendant le test (n'importe l'issue).
	if (savedZipPath && fs.existsSync(savedZipPath)) {
		fs.unlinkSync(savedZipPath);
	}
	savedZipPath = null;
	await clearAuthStorage(page);
});

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test('export global ZIP via UI (AC #32)', async ({ page }) => {
	// Pass 1 code-review M7 (C4 Blind F08 + C4-ECH-M3 + C4-AA-MEDIUM-01) —
	// intercepter la requête API pour ralentir la réponse de ~500ms, rendant
	// l'état `disabled` + libellé "Génération de l'export…" observable de
	// manière fiable (sans `.catch(() => {})` qui swallowait les vrais bugs).
	await page.route('**/api/v1/exports/global.zip', async (route) => {
		await new Promise((r) => setTimeout(r, 500));
		await route.continue();
	});

	await login(page);
	await page.goto('/export');
	await page.waitForLoadState('networkidle');

	// AC #2 — assert UI elements présents
	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	const startButton = page.getByTestId('export-global-start');
	await expect(startButton).toBeVisible();
	await expect(startButton).toBeEnabled();

	const downloadPromise = page.waitForEvent('download');
	await startButton.click();

	// AC #25 — pendant la génération, bouton disabled + libellé "Génération de l'export…"
	// observable maintenant grâce au délai backend ci-dessus.
	await expect(startButton).toBeDisabled({ timeout: 2000 });
	await expect(startButton).toContainText(/G[ée]n[ée]ration/i, { timeout: 2000 });

	const download = await downloadPromise;

	// AC #32 — saveAs avec chemin unique par run pour éviter collision parallèle
	// (Pass 1 code-review C4 Blind F13 — `/tmp/kesh-test-9-2b.zip` hardcodé pouvait
	// causer faux positifs si runs parallèles utilisent même chemin).
	savedZipPath = path.join(os.tmpdir(), `kesh-test-9-2b-${Date.now()}.zip`);
	await download.saveAs(savedZipPath);
	const bytes = fs.readFileSync(savedZipPath);

	// AC #4 — byte signature ZIP `PK\x03\x04`
	expect(bytes.length).toBeGreaterThan(4);
	expect(bytes[0]).toBe(0x50);
	expect(bytes[1]).toBe(0x4b);
	expect(bytes[2]).toBe(0x03);
	expect(bytes[3]).toBe(0x04);

	// AC #28 — filename pattern `kesh-export-.+-YYYY-MM-DD.zip`
	const suggested = download.suggestedFilename();
	expect(suggested).toMatch(/^kesh-export-.+-\d{4}-\d{2}-\d{2}\.zip$/);

	// AC #25 — bouton redevient enabled post-download
	await expect(startButton).toBeEnabled({ timeout: 5000 });
	// Cleanup délégué à `test.afterEach` via `savedZipPath`.
});

// Story 96-7 (#1982) — l'export contient tout le journal d'audit : réservé au
// Comptable et à l'Administrateur. Le test d'Administrateur ci-dessus garde l'AC 6 a.
test("un Comptable voit l'entrée de menu Export global et ouvre l'écran", async ({ page }) => {
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);

	await page.getByTestId('nav-group-administration-toggle').click();
	await expect(page.getByTestId('nav-link-export')).toHaveCount(1);
	await page.goto('/export');
	await expect(page).toHaveURL('/export');
	await expect(page.getByTestId('export-global-start')).toBeVisible();
});

test("un Consultation ne voit pas l'entrée de menu, et /export le redirige", async ({ page }) => {
	const lecteur = await createUser(page, 'Consultation');
	await login(page, lecteur, USER_PASSWORD);

	await page.getByTestId('nav-group-administration-toggle').click();
	// Anti-vacuité : une entrée du même groupe, visible de tous, est rendue
	// AVANT qu'on constate l'absence.
	await expect(page.getByTestId('nav-link-settings')).toHaveCount(1);
	await expect(page.getByTestId('nav-link-export')).toHaveCount(0);

	// La redirection porte à elle seule la preuve : rien d'autre que la garde
	// ne mène un Consultation sur `/` depuis `/export`.
	await page.goto('/export');
	await expect(page).toHaveURL('/');
	await expect(page.getByTestId('homepage-card-open-invoices')).toBeVisible();
});
