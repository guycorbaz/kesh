/**
 * Story 106-5 (#1369) — comptes analytiques : un conflit de version est relu et montré, le second
 * clic ne reboucle plus.
 *
 * Un seul parcours, en conflit **réel** (aucun `page.route`) : un compte est créé par l'API ; son
 * formulaire de modification est ouvert à l'écran ; le même compte est modifié par l'API (la
 * version monte) ; le nom changé à l'écran est enregistré → refus, relecture, avis « Enregistré
 * entre-temps » avec le nom posé par l'API ; le second clic réussit avec la version relue.
 *
 * Cibles par `data-testid`, jamais par un libellé traduit.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test('un conflit de version est relu et montré, le second clic enregistre', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const code = `CNF${Date.now() % 1_000_000}`;
		const created = await ctx.post('/api/v1/projects', { data: { code, name: 'Nom initial' } });
		expect(created.ok(), `création : ${created.status()}`).toBeTruthy();
		const project = (await created.json()) as { id: number; version: number };

		await page.goto('/settings/projects');
		const row = page.getByTestId('project-row').filter({ hasText: code });
		await row.getByTestId('project-edit').click();
		await expect(page.getByTestId('project-form')).toBeVisible();

		// Quelqu'un d'autre modifie le même compte : la version monte.
		const other = await ctx.put(`/api/v1/projects/${project.id}`, {
			data: { code, name: 'Nom posé par un autre', version: project.version },
		});
		expect(other.ok(), `modification concurrente : ${other.status()}`).toBeTruthy();

		await page.getByTestId('project-name').fill('Nom posé à l’écran');
		await page.getByTestId('project-submit').click();

		await expect(page.getByTestId('project-conflict-notice')).toBeVisible();
		await expect(page.getByTestId('project-conflict-changed-name')).toContainText(
			'Nom posé par un autre',
		);
		await expect(page.getByTestId('project-name')).toHaveValue('Nom posé à l’écran');
		// Rien n'est renvoyé tout seul : la base porte encore le nom de l'autre.
		const mid = (await (await ctx.get(`/api/v1/projects/${project.id}`)).json()) as {
			name: string;
			version: number;
		};
		expect(mid.name).toBe('Nom posé par un autre');
		expect(mid.version).toBe(project.version + 1);

		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-form')).toBeHidden();
		const end = (await (await ctx.get(`/api/v1/projects/${project.id}`)).json()) as {
			name: string;
			version: number;
		};
		expect(end.name).toBe('Nom posé à l’écran');
		expect(end.version).toBe(project.version + 2);
	} finally {
		await disposeContextSafe(ctx);
	}
});
