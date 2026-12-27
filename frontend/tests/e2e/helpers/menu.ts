/**
 * Le menu latéral en accordéon : un lien n'est visible que si son groupe est ouvert.
 */
import { expect, type APIRequestContext, type Browser, type Page } from '@playwright/test';
import { authedApiContext, disposeContextSafe } from './test-state';

/** Déplie le groupe « Loyers et baux » s'il est fermé (sur ses pages, il est déjà ouvert), puis clique. */
async function ouvrirDansLoyers(page: Page, lien: string): Promise<void> {
	const groupe = page.getByTestId('nav-group-loyers-toggle');
	await expect(groupe).toBeVisible();
	if ((await groupe.getAttribute('aria-expanded')) !== 'true') await groupe.click();
	await expect(groupe).toHaveAttribute('aria-expanded', 'true');
	await page.getByTestId(lien).click();
}

/** Ouvre la liste des baux par le menu. Story 80-6, lot A (refs #223). */
export async function ouvrirLesBaux(page: Page): Promise<void> {
	await ouvrirDansLoyers(page, 'nav-link-leases');
}

/** Ouvre les loyers du mois par le menu. Story 80-5c (refs #223). */
export async function ouvrirLoyersDuMois(page: Page): Promise<void> {
	await ouvrirDansLoyers(page, 'nav-link-leases-invoices');
}

/** Ouvre la liste des immeubles par le menu. Story 80-4c (refs #223). */
export async function ouvrirLesImmeubles(page: Page): Promise<void> {
	await ouvrirDansLoyers(page, 'nav-link-leases-buildings');
}

/**
 * Règle la case « Gérer des loyers et des baux » de la société (Story 80-6, lot B). Sans elle, le groupe
 * « Loyers et baux » est absent du menu. `ctx` est celui d'un administrateur.
 */
export async function reglerLoyersEtBaux(ctx: APIRequestContext, valeur: boolean): Promise<void> {
	const lue = await ctx.get('/api/v1/companies/current');
	expect(lue.ok(), `lecture de la société : ${lue.status()}`).toBeTruthy();
	const { version } = ((await lue.json()) as { company: { version: number } }).company;
	const res = await ctx.put('/api/v1/companies/current/leases-settings', {
		data: { managesLeases: valeur, version },
	});
	expect(res.ok(), `case des loyers : ${res.status()} ${await res.text()}`).toBeTruthy();
}

/**
 * Le montage d'un `beforeAll`, **après** `seedTestState` qui remet la case à zéro : ouvre une page,
 * s'y connecte en administrateur, coche la case, referme.
 */
export async function afficherLoyersEtBaux(browser: Browser): Promise<void> {
	const page = await browser.newPage();
	try {
		await page.goto('/login');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');
		const ctx = await authedApiContext(page);
		try {
			await reglerLoyersEtBaux(ctx, true);
		} finally {
			await disposeContextSafe(ctx);
		}
	} finally {
		await page.close();
	}
}
