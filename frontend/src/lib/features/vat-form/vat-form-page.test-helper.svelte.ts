/**
 * Story 83-2b — un `page` de `$app/state` dont l'`url` est **réactive**, un historique simulé et
 * un `goto` qui l'écrit, pour les seuls tests de l'écran *Décompte TVA*
 * (`VatFormScreen.test.ts`). Patron de `routes/(app)/reports/page-url.test-helper.svelte.ts`.
 *
 * ⚠️ Module de test.
 */

/** L'état réactif lu par l'écran à la place de `page` de `$app/state`. */
export const pageState = $state({ url: new URL('http://localhost/vat') });

/** L'historique du navigateur simulé : les entrées et la position courante. */
export const historique = { entrees: [] as string[], position: 0 };

/** Remet l'historique à une seule entrée, l'adresse d'arrivée. */
export function arriverSur(href: string): void {
	const url = new URL(href, 'http://localhost');
	historique.entrees = [url.href];
	historique.position = 0;
	pageState.url = url;
}

/** Une navigation : empile une entrée ou remplace la courante (`goto` simulé). */
export function naviguer(href: string, remplacer = false): void {
	const url = new URL(href, pageState.url);
	if (remplacer) {
		historique.entrees[historique.position] = url.href;
	} else {
		historique.entrees = historique.entrees.slice(0, historique.position + 1);
		historique.entrees.push(url.href);
		historique.position += 1;
	}
	pageState.url = url;
}

/** *Retour* du navigateur. */
export function retour(): void {
	historique.position -= 1;
	pageState.url = new URL(historique.entrees[historique.position]);
}

/** La recherche courante, sans le `?`. */
export function rechercheCourante(): string {
	return pageState.url.search.replace(/^\?/, '');
}
