import { expect, type Locator, type Page } from '@playwright/test';

/**
 * Story 98-8 (revue P1, L2) — atteint un élément en pressant réellement `Tab`, depuis le début de la page.
 * `locator.focus()` réussit aussi sur un élément à `tabindex="-1"` : il ne prouve pas que l'élément est dans
 * l'ordre de tabulation. Échoue si l'élément n'est pas atteint en `maxTabs` appuis.
 */
export async function tabJusqua(page: Page, cible: Locator, maxTabs = 120): Promise<void> {
	await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
	for (let i = 0; i < maxTabs; i++) {
		await page.keyboard.press('Tab');
		const atteint = await cible.evaluate((el) => el === document.activeElement);
		if (atteint) {
			await expect(cible).toBeFocused();
			return;
		}
	}
	throw new Error(`L'élément n'est pas atteint par Tab en ${maxTabs} appuis`);
}
