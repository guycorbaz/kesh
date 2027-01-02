import type { Page, Route } from '@playwright/test';

/**
 * Intercepte la PREMIÈRE requête vers `url`, et laisse passer les suivantes.
 *
 * À employer à la place de `page.route(url, handler, { times: 1 })`. Avec `times`, Playwright retire
 * la route après son usage ; si c'était la dernière de la page, il coupe l'interception sans
 * l'attendre (`playwright-core`, `client/page.js`, `_onRoute`). Une requête émise à cet instant peut
 * rester sans réponse jusqu'à la fin du test : c'est arrivé à la relecture qui suit un `504` simulé,
 * environ une fois sur cent. Ici, la route reste posée et l'interception n'est jamais coupée.
 */
export async function intercepterUneFois(
	page: Page,
	url: string | RegExp,
	handler: (route: Route) => Promise<void>,
): Promise<void> {
	let servie = false;
	await page.route(url, async (route) => {
		if (servie) return route.fallback();
		servie = true;
		await handler(route);
	});
}
