/**
 * Le menu latéral en accordéon : un lien n'est visible que si son groupe est ouvert.
 */
import { expect, type Page } from '@playwright/test';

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

/** Ouvre la liste des immeubles par le menu. Story 80-4c (refs #223). */
export async function ouvrirLesImmeubles(page: Page): Promise<void> {
	await ouvrirDansLoyers(page, 'nav-link-leases-buildings');
}
