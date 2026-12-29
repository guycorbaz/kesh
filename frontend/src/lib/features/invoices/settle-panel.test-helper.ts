/**
 * Story 116-4a (#2277) — les gestes des tests sur le panneau « Enregistrer un règlement ».
 * *Compte* n'est plus une liste native : on tape le numéro, puis on choisit l'option.
 */
import { fireEvent, waitFor } from '@testing-library/svelte';

/** Le champ *Compte*, `null` tant que le mode n'est pas « Espèces ou autre compte ». */
export const champCompte = () => document.getElementById('settle-account') as HTMLInputElement | null;

/** Tape `numero` dans *Compte* et choisit la première proposition. */
export async function choisirCompte(numero = '1000'): Promise<void> {
	await waitFor(() => {
		if (champCompte() === null) throw new Error('champ Compte absent');
	});
	await fireEvent.input(champCompte()!, { target: { value: numero } });
	const option = await waitFor(() => {
		const o = document.querySelector('[data-testid="settle-account"] [role="option"]');
		if (o === null) throw new Error(`aucun compte proposé pour ${numero}`);
		return o;
	});
	await fireEvent.mouseDown(option);
}

/** Passe au mode « Espèces ou autre compte » et choisit le compte. */
export async function reglerParCompte(numero = '1000'): Promise<void> {
	const mode = await waitFor(() => {
		const m = document.querySelector('[data-testid="settle-type"]');
		if (m === null) throw new Error('panneau de règlement absent');
		return m;
	});
	await fireEvent.change(mode, { target: { value: 'internal_account' } });
	await choisirCompte(numero);
}

/** Les numéros proposés par *Compte*, champ vide. */
export async function comptesProposes(): Promise<string[]> {
	await fireEvent.focus(champCompte()!);
	return [...document.querySelectorAll('[data-testid="settle-account"] [role="option"]')].map(
		(o) => o.querySelector('span')?.textContent ?? '',
	);
}
