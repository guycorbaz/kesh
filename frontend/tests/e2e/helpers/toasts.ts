import { expect, type Locator, type Page } from '@playwright/test';

/**
 * Prouve qu'un élément n'est PAS rendu, après un événement déjà attendu par l'appelant.
 *
 * Deux images d'animation (le rendu d'un événement vu est alors fait), puis **une lecture
 * unique** du compte. `expect(…).toHaveCount(0)` réessaie jusqu'au délai de l'assertion (5 s) :
 * un toast de succès ou d'information (4 s) qui paraît puis disparaît le satisfait (#1989).
 * Jamais seul : poser ce contrôle APRÈS l'événement, sans quoi « zéro » est vrai pendant la
 * lecture (modèle : `company-name-header.spec.ts`, #1588).
 */
export async function aucunElement(page: Page, locator: Locator, message: string): Promise<void> {
	await page.evaluate(
		() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))),
	);
	expect(await locator.count(), message).toBe(0);
}

/**
 * Prouve qu'aucun toast n'est rendu (voir {@link aucunElement}).
 *
 * @param options.type  restreint au type `success`, `warning`, `error`… (`data-type`, sans libellé traduit)
 * @param options.texte restreint aux toasts dont le texte correspond : un autre toast peut être présent
 */
export async function aucunToast(
	page: Page,
	options: { type?: string; texte?: string | RegExp } = {},
): Promise<void> {
	const selecteur = options.type
		? `[data-sonner-toast][data-type="${options.type}"]`
		: '[data-sonner-toast]';
	let locator = page.locator(selecteur);
	if (options.texte !== undefined) locator = locator.filter({ hasText: options.texte });
	const filtre = options.texte !== undefined ? `, texte ${options.texte}` : '';
	await aucunElement(page, locator, `aucun toast attendu (${selecteur}${filtre})`);
}
