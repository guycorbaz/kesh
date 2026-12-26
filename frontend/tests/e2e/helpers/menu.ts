/**
 * Le menu latéral en accordéon : un lien n'est visible que si son groupe est ouvert.
 */
import { expect, type Page } from '@playwright/test';

/**
 * Ouvre la liste des baux par le menu : déplie le groupe « Loyers et baux » s'il est fermé
 * (sur `/leases`, il l'est déjà : un clic le refermerait), puis clique sur « Baux ».
 *
 * Story 80-6, lot A (refs #223).
 */
export async function ouvrirLesBaux(page: Page): Promise<void> {
	const groupe = page.getByTestId('nav-group-loyers-toggle');
	await expect(groupe).toBeVisible();
	if ((await groupe.getAttribute('aria-expanded')) !== 'true') await groupe.click();
	await expect(groupe).toHaveAttribute('aria-expanded', 'true');
	await page.getByTestId('nav-link-leases').click();
}
