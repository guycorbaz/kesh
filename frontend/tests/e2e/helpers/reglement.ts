/**
 * Story 116-4a (#2277) — les gestes du panneau « Enregistrer un règlement » (fiche facture et échéancier).
 * *Compte* n'est plus une liste native : on tape le numéro, puis on choisit la proposition.
 */
import type { Page } from '@playwright/test';

/** Passe au mode « Espèces ou autre compte » et choisit le premier compte proposé pour `numero`. */
export async function reglerParCompte(page: Page, numero = '1000'): Promise<void> {
	await page.getByTestId('settle-type').selectOption('internal_account');
	await page.locator('#settle-account').fill(numero);
	await page.getByTestId('settle-account').getByRole('option').first().click();
}
