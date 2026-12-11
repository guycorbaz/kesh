import { tick } from 'svelte';

/**
 * Place le curseur sur le premier champ à corriger d'un formulaire refusé (Story 98-5, #1977, C-6) :
 * le premier `[aria-invalid="true"]` dans l'ordre du DOM — donc dans l'ordre de l'écran —, sinon le
 * message de formulaire (`[data-form-alert]`, `tabindex="-1"`). Un seul élément est focalisé, jamais
 * plusieurs. Attend `tick()` : les messages et `aria-invalid` doivent d'abord être dans le DOM.
 * Ne fait rien si la racine n'existe plus (panneau fermé) ou si rien n'est à focaliser.
 */
export async function focusFirstInvalid(racine: HTMLElement | null | undefined): Promise<void> {
	await tick();
	if (!racine?.isConnected) return;
	const cible =
		racine.querySelector<HTMLElement>('[aria-invalid="true"]') ??
		racine.querySelector<HTMLElement>('[data-form-alert]');
	cible?.focus();
}
