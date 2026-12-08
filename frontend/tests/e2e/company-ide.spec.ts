import { expect, test } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';

/**
 * Tests E2E — ajouter, corriger ou effacer le numéro IDE de la société dans les réglages
 * (Story 96-6, #1959).
 *
 * Vitest simule l'API, les tests Rust construisent leur propre URL : seul ce fichier vérifie
 * qu'un numéro saisi à l'écran traverse la frontière HTTP et que le refus de la clé de contrôle,
 * que seul le serveur juge, revient à l'écran. Les numéros sont des numéros de démonstration.
 * La société est partagée entre les tests : chacun la rend telle qu'il l'a trouvée.
 */

const IDE_A = 'CHE-109.322.551';
const IDE_B = 'CHE-100.000.006';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

type Company = { ideNumber: string | null; version: number };
type Ctx = import('@playwright/test').APIRequestContext;

async function login(page: import('@playwright/test').Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function readCompany(ctx: Ctx): Promise<Company> {
	const res = await ctx.get('/api/v1/companies/current');
	expect(res.ok()).toBeTruthy();
	return ((await res.json()) as { company: Company }).company;
}

/** Rend l'IDE tel qu'on l'a trouvé (la clé `ideNumber` est toujours envoyée). */
async function restoreIde(ctx: Ctx, ide: string | null) {
	const actuel = await readCompany(ctx);
	if (actuel.ideNumber === ide) return;
	const res = await ctx.put('/api/v1/companies/current/ide', {
		data: { ideNumber: ide, version: actuel.version },
	});
	expect(res.ok(), `restauration échouée: ${res.status()}`).toBeTruthy();
}

/** Pose un IDE de départ connu, par l'API. */
async function setIde(ctx: Ctx, ide: string | null) {
	const actuel = await readCompany(ctx);
	const res = await ctx.put('/api/v1/companies/current/ide', {
		data: { ideNumber: ide, version: actuel.version },
	});
	expect(res.ok(), `pose échouée: ${res.status()}`).toBeTruthy();
}

async function capture(page: import('@playwright/test').Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/96-6-${nom}.png`, fullPage: false });
}

test('ajouter, corriger puis effacer l’IDE : chaque geste traverse la frontière HTTP et survit au rechargement', async ({
	page,
}) => {
	await login(page);
	const ctx = await authedApiContext(page);
	const initial = (await readCompany(ctx)).ideNumber;
	try {
		await setIde(ctx, null);
		await page.goto('/settings');
		await expect(page.getByTestId('settings-company-ide')).toHaveText('—');
		await capture(page, 'e2e-1-sans-ide');

		// Ajout : une écriture à séparateurs et suffixe, normalisée par le serveur.
		await page.getByTestId('settings-company-ide-edit').click();
		await expect(page.getByTestId('settings-company-ide-input')).toHaveValue('');
		await page.getByTestId('settings-company-ide-input').fill(`${IDE_A} MWST`);
		await page.getByTestId('settings-company-ide-save').click();
		await expect(page.getByTestId('settings-company-ide')).toHaveText(IDE_A);
		await expect(page.getByTestId('settings-company-ide-input')).toHaveCount(0);
		expect((await readCompany(ctx)).ideNumber).toBe('CHE109322551');

		// Correction.
		await page.getByTestId('settings-company-ide-edit').click();
		await expect(page.getByTestId('settings-company-ide-input')).toHaveValue(IDE_A);
		await page.getByTestId('settings-company-ide-input').fill(IDE_B);
		await page.getByTestId('settings-company-ide-save').click();
		await expect(page.getByTestId('settings-company-ide')).toHaveText(IDE_B);
		await page.reload();
		await expect(page.getByTestId('settings-company-ide')).toHaveText(IDE_B);
		await capture(page, 'e2e-2-avec-ide');

		// Effacement : le champ vidé.
		await page.getByTestId('settings-company-ide-edit').click();
		await page.getByTestId('settings-company-ide-input').fill('');
		await page.getByTestId('settings-company-ide-save').click();
		await expect(page.getByTestId('settings-company-ide')).toHaveText('—');
		expect((await readCompany(ctx)).ideNumber).toBeNull();
	} finally {
		await restoreIde(ctx, initial);
		await disposeContextSafe(ctx);
	}
});

test('une clé de contrôle fausse est refusée par le serveur, le message s’affiche, la saisie reste, rien n’est écrit', async ({
	page,
}) => {
	await login(page);
	const ctx = await authedApiContext(page);
	const initial = (await readCompany(ctx)).ideNumber;
	try {
		await setIde(ctx, null);
		const avant = await readCompany(ctx);
		await page.goto('/settings');
		await page.getByTestId('settings-company-ide-edit').click();
		await page.getByTestId('settings-company-ide-input').fill('CHE-123.456.789');
		await page.getByTestId('settings-company-ide-save').click();

		const erreur = page.getByTestId('settings-company-ide-error');
		await expect(erreur).toContainText('Numéro IDE invalide');
		await expect(page.getByTestId('settings-company-ide-input')).toHaveValue('CHE-123.456.789');
		await capture(page, 'e2e-3-refus-cle-fausse');

		const apres = await readCompany(ctx);
		expect(apres.version).toBe(avant.version);
		expect(apres.ideNumber).toBeNull();
	} finally {
		await restoreIde(ctx, initial);
		await disposeContextSafe(ctx);
	}
});

test('écriture concurrente : le numéro enregistré entre-temps est montré avant d’être remplacé', async ({
	page,
}) => {
	await login(page);
	const ctx = await authedApiContext(page);
	const initial = (await readCompany(ctx)).ideNumber;
	try {
		await setIde(ctx, null);
		await page.goto('/settings');
		await page.getByTestId('settings-company-ide-edit').click();

		const { version } = await readCompany(ctx);
		const concurrente = await ctx.put('/api/v1/companies/current/ide', {
			data: { ideNumber: IDE_B, version },
		});
		expect(concurrente.ok(), 'l’écriture concurrente doit réussir').toBeTruthy();

		await page.getByTestId('settings-company-ide-input').fill(IDE_A);
		await page.getByTestId('settings-company-ide-save').click();

		await expect(page.getByTestId('settings-company-ide-conflict-changed-ide-number')).toContainText(
			'CHE100000006',
		);
		await expect(page.getByTestId('settings-company-ide-input')).toHaveValue(IDE_A);
		await capture(page, 'e2e-4-conflit');
		// Rien n'est écrit tant que l'Administrateur n'a pas cliqué de nouveau.
		expect((await readCompany(ctx)).ideNumber).toBe('CHE100000006');

		await page.getByTestId('settings-company-ide-save').click();
		await expect(page.getByTestId('settings-company-ide')).toHaveText(IDE_A);
		expect((await readCompany(ctx)).ideNumber).toBe('CHE109322551');
	} finally {
		await restoreIde(ctx, initial);
		await disposeContextSafe(ctx);
	}
});

test('un Comptable lit la ligne IDE, sans bouton de modification', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	const initial = (await readCompany(ctx)).ideNumber;
	const comptable = `comptable-ide-${Date.now().toString(36)}`;
	try {
		await setIde(ctx, 'CHE109322551');
		const cree = await ctx.post('/api/v1/users', {
			data: { username: comptable, password: 'MotDePasse12345', role: 'Comptable' },
		});
		expect(cree.ok(), `création du comptable échouée: ${cree.status()}`).toBeTruthy();

		await clearAuthStorage(page);
		await login(page, comptable, 'MotDePasse12345');
		await page.goto('/settings');
		await expect(page.getByTestId('settings-company-ide')).toHaveText(IDE_A);
		await expect(page.getByTestId('settings-company-ide-edit')).toHaveCount(0);
		await capture(page, 'e2e-5-comptable');
	} finally {
		await restoreIde(ctx, initial);
		await disposeContextSafe(ctx);
	}
});
