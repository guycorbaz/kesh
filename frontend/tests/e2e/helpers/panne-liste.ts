import type { Page, Route } from '@playwright/test';

/** La lecture de la liste (et non une fiche ni une sous-ressource) : le chemin exact, sans la requête. */
export const estLaListe = (chemin: string) => (url: URL) => url.pathname === chemin;

/**
 * La première lecture de `chemin` rend 500 (que `api-client` ne reprend pas : seuls 503, réseau et délai le
 * sont), les suivantes passent (`route.continue()`). Rend le nombre de lectures vues.
 *
 * Stories 101-3 et 105-2 : l'erreur se provoque par interception de route, jamais en arrêtant le backend.
 */
export async function pannePuisReprise(
	page: Page,
	chemin: string,
	message: string,
): Promise<() => number> {
	let lectures = 0;
	await page.route(estLaListe(chemin), async (route: Route) => {
		lectures += 1;
		if (lectures === 1) {
			await route.fulfill({
				status: 500,
				contentType: 'application/json',
				body: JSON.stringify({ error: { code: 'INTERNAL_ERROR', message } }),
			});
			return;
		}
		await route.continue();
	});
	return () => lectures;
}
