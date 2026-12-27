/**
 * Story 119-5 (#1714) — la page où revenir après la connexion, lue du paramètre `next` de `/login`.
 *
 * ⛔ Une redirection vers un autre site serait une faille : au moindre doute, l'accueil. Ce qui est rendu
 * est tiré de l'adresse RÉSOLUE par le navigateur, jamais du texte reçu.
 */

const HOME = '/';

/**
 * Le chemin et la recherche de `raw` s'il désigne une page de Kesh (`origin`), sinon `/`. Jamais d'exception.
 *
 * Refusés : une adresse vide ou qui ne commence pas par `/` (`https:site` se résoudrait en page de Kesh) ;
 * une autre origine ; un chemin résolu en `//…` (`/.//site` reste sur l'origine, mais `//site`, une fois
 * rendu, sortirait de Kesh) ; et, chemin décodé, la page de connexion, l'API, `/health` (du JSON
 * du serveur), `//` et toute contre-oblique.
 */
export function returnPath(raw: string | null, origin: string): string {
	if (!raw || !raw.startsWith('/')) return HOME;
	let url: URL;
	let decoded: string;
	try {
		url = new URL(raw, origin);
		decoded = decodeURIComponent(url.pathname);
	} catch {
		return HOME;
	}
	if (url.origin !== origin || url.pathname.startsWith('//')) return HOME;
	if (
		decoded === '/login' ||
		decoded.startsWith('/login/') ||
		decoded === '/api' ||
		decoded.startsWith('/api/') ||
		decoded === '/health' ||
		decoded.startsWith('//') ||
		decoded.includes('\\')
	) {
		return HOME;
	}
	return url.pathname + url.search;
}
