import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

/**
 * Tests E2E — gel d'un compte au plan comptable (Story 88-1a, AC-9).
 *
 * Poser un gel (les deux bornes), le voir dans la liste en forme suisse, voir un refus du
 * serveur affiché dans le dialogue, puis lever une borne avec un motif. Le compte est créé
 * par l'API à numéro unique ; la borne restante est levée en `finally`.
 *
 * Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du
 * test — hors dépôt.
 */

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

interface Compte {
	id: number;
	number: string;
	version: number;
	frozenFullThrough?: string;
	frozenAmountsThrough?: string;
}

/** `AAAA-MM-JJ` → `JJ.MM.AAAA`, la forme suisse de l'écran. */
function suisse(iso: string): string {
	const [a, m, j] = iso.split('-');
	return `${j}.${m}.${a}`;
}

async function loginAndGoToAccounts(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	await page.goto('/accounts');
	await expect(page).toHaveURL('/accounts');
}

async function lire(ctx: APIRequestContext, id: number): Promise<Compte> {
	const res = await ctx.get('/api/v1/accounts?includeArchived=true');
	const list = (await res.json()) as Compte[];
	return list.find((a) => a.id === id)!;
}

test('poser un gel, le voir dans la liste, lever une borne avec motif', async ({ page }, testInfo) => {
	await loginAndGoToAccounts(page);
	const ctx = await authedApiContext(page);
	const jour = todayInZurich();
	const complet = ajouterJoursIso(jour, -60);
	const montants = ajouterJoursIso(jour, -30);
	let compte: Compte | undefined;
	try {
		const res = await ctx.post('/api/v1/accounts', {
			data: {
				number: `G${Date.now().toString().slice(-5)}`,
				name: 'Banque gel E2E',
				accountType: 'Asset',
				postable: true,
			},
		});
		expect(res.ok(), `création du compte : ${res.status()}`).toBeTruthy();
		compte = (await res.json()) as Compte;
		await page.reload();
		const ligne = page.getByTestId(`account-row-${compte.number}`);
		await expect(ligne).toBeVisible();
		await expect(page.getByTestId(`account-row-${compte.number}-freeze-full`)).toHaveCount(0);

		// Poser les deux bornes.
		await page.getByTestId(`account-row-${compte.number}-freeze-button`).click();
		await page.getByTestId('account-freeze-full').fill(complet);
		await page.getByTestId('account-freeze-amounts').fill(montants);
		await page.screenshot({ path: capturePath(testInfo, '1a-dialogue-pose') });
		await page.getByTestId('account-freeze-confirm').click();
		await expect(page.getByTestId('account-freeze-confirm')).toHaveCount(0);

		// Les marques, en forme suisse.
		await expect(page.getByTestId(`account-row-${compte.number}-freeze-full`)).toContainText(
			suisse(complet),
		);
		await expect(page.getByTestId(`account-row-${compte.number}-freeze-amounts`)).toContainText(
			suisse(montants),
		);
		await ligne.screenshot({ path: capturePath(testInfo, '1a-liste-marques') });
		const gele = await lire(ctx, compte.id);
		expect(gele.frozenFullThrough).toBe(complet);
		expect(gele.frozenAmountsThrough).toBe(montants);

		// Une date hors des limites est prévenue à l'écran : phrase, confirmation désactivée.
		await page.getByTestId(`account-row-${compte.number}-freeze-button`).click();
		await page.getByTestId('account-freeze-full').fill(jour);
		await expect(page.getByTestId('account-freeze-full-out-of-range')).toBeVisible();
		await expect(page.getByTestId('account-freeze-confirm')).toBeDisabled();
		await page.screenshot({ path: capturePath(testInfo, '1a-date-hors-limites') });
		// La borne courante elle-même est hors limites ; le lendemain d'elle est dans les limites.
		await page.getByTestId('account-freeze-full').fill(complet);
		await expect(page.getByTestId('account-freeze-full-out-of-range')).toBeVisible();
		await page.getByTestId('account-freeze-full').fill(ajouterJoursIso(complet, 1));
		await expect(page.getByTestId('account-freeze-full-out-of-range')).toHaveCount(0);
		await expect(page.getByTestId('account-freeze-confirm')).toBeEnabled();
		await page.keyboard.press('Escape');
		await expect(page.getByTestId('account-freeze-confirm')).toHaveCount(0);

		// Le serveur reste l'autorité : la même borne au jour même, envoyée par l'API, est refusée.
		const refus = await ctx.post(`/api/v1/accounts/${compte.id}/freeze`, {
			data: { fullThrough: jour },
		});
		expect(refus.status()).toBe(400);
		expect(await refus.text()).toMatch(/antérieure à aujourd/);

		// Lever le gel complet, garder celui des montants.
		await page.getByTestId(`account-row-${compte.number}-unfreeze-button`).click();
		await page.getByTestId('account-unfreeze-full-remove').check();
		await page.getByTestId('account-unfreeze-motif').fill('Relevé corrigé');
		await page.screenshot({ path: capturePath(testInfo, '1a-dialogue-levee') });
		await page.getByTestId('account-unfreeze-confirm').click();
		await expect(page.getByTestId('account-unfreeze-confirm')).toHaveCount(0);
		await expect(page.getByTestId(`account-row-${compte.number}-freeze-full`)).toHaveCount(0);
		await expect(page.getByTestId(`account-row-${compte.number}-freeze-amounts`)).toContainText(
			suisse(montants),
		);
		const leve = await lire(ctx, compte.id);
		expect(leve.frozenFullThrough).toBeUndefined();
		expect(leve.frozenAmountsThrough).toBe(montants);
	} finally {
		if (compte) {
			const a = await lire(ctx, compte.id);
			// Seules les bornes posées se lèvent (lever une borne absente est refusé).
			const data: Record<string, unknown> = { motif: 'Nettoyage du test' };
			if (a.frozenFullThrough !== undefined) data.fullThrough = null;
			if (a.frozenAmountsThrough !== undefined) data.amountsThrough = null;
			if (Object.keys(data).length > 1) {
				await ctx.post(`/api/v1/accounts/${compte.id}/freeze/release`, { data });
			}
		}
		await disposeContextSafe(ctx);
	}
});
