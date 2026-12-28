/** Aperçu PDF (Story 41-7) — les niveaux de zoom et la taille d'un canevas. Pur, sans pdf.js. */

/** Les zooms, en part de la largeur du cadre. */
export const ZOOMS: readonly number[] = [1, 1.25, 1.5, 2, 3];

/** Les bornes d'un canevas : au-delà, un navigateur rend un canevas vide ou épuise la mémoire. */
export const MAX_PIXELS = 2 ** 24;
export const MAX_SIDE = 16384;

export interface PageSize {
	width: number;
	height: number;
}

/** La taille présumée quand la première page ne se lit pas (points). */
export const A4: PageSize = { width: 595, height: 842 };

/**
 * Le facteur entre une page (en points) et son canevas (en pixels), pour l'afficher sur `cssWidth` à la
 * densité `density` de l'écran, dans les bornes ci-dessus.
 */
export function canvasScale(page: PageSize, cssWidth: number, density: number): number {
	return Math.min(
		(cssWidth / page.width) * density,
		Math.sqrt(MAX_PIXELS / (page.width * page.height)),
		MAX_SIDE / Math.max(page.width, page.height),
	);
}
