import { expect, type Page } from '@playwright/test';

/** La largeur minimale du cadre de Kesh (`min-w-[1280px]`, `(app)/+layout.svelte`, voulue par le PRD). */
const CADRE = 1280;

/**
 * Story 98-4 (AC10) — une liste ne fait jamais défiler la page de côté. À 1280 px, ni la page ni le tableau
 * ne défilent. À 1024 px, la fenêtre défile sur la largeur du cadre, comme partout dans Kesh : la liste ne
 * l'élargit pas. Rend la fenêtre à sa taille de départ.
 */
export async function verifierLargeurDeListe(page: Page): Promise<void> {
	const depart = page.viewportSize();
	const largeur = (selecteur: string, mesure: 'scrollWidth' | 'clientWidth') =>
		page
			.locator(selecteur)
			.first()
			.evaluate((e, m) => e[m], mesure);
	for (const width of [1280, 1024]) {
		await page.setViewportSize({ width, height: 900 });
		await expect
			.poll(() => largeur('html', 'scrollWidth'), { message: `page à ${width} px` })
			.toBeLessThanOrEqual(CADRE);
		for (const zone of ['main', '[data-slot="table-container"]']) {
			const visible = await largeur(zone, 'clientWidth');
			await expect
				.poll(() => largeur(zone, 'scrollWidth'), { message: `${zone} à ${width} px` })
				.toBeLessThanOrEqual(visible);
		}
	}
	if (depart) await page.setViewportSize(depart);
}
