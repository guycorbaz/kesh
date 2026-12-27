// Story 102-3 (#1961) — le refus de réinitialiser une démonstration nomme le réglage
// du serveur qui manque. Le 403 se distingue par son CODE, non par son statut.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';

const { resetDemo, notifyError, toastError, goto } = vi.hoisted(() => ({
	resetDemo: vi.fn(),
	notifyError: vi.fn(),
	toastError: vi.fn(),
	goto: vi.fn()
}));

vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	// Rend « clé::repli » : le test tient la clé ET le repli français.
	i18nMsg: (key: string, fallback: string) => `${key}::${fallback}`,
	onboardingState: { resetDemo }
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Admin' } }
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError }));
vi.mock('svelte-sonner', () => ({ toast: { error: toastError } }));
vi.mock('$app/navigation', () => ({ goto }));

import DemoBanner from './DemoBanner.svelte';

async function cliquerReinitialiser() {
	const { getByRole, findByText } = render(DemoBanner);
	await fireEvent.click(getByRole('button', { name: /demo-banner-reset/ }));
	await fireEvent.click(await findByText(/demo-reset-confirm-ok/));
}

describe('DemoBanner — refus de réinitialiser (#1961)', () => {
	beforeEach(() => {
		resetDemo.mockReset();
		notifyError.mockReset();
		toastError.mockReset();
		goto.mockReset();
	});

	it("drapeau absent (ONBOARDING_RESET_FORBIDDEN) : message du réglage, par notifyError", async () => {
		resetDemo.mockRejectedValue({
			code: 'ONBOARDING_RESET_FORBIDDEN',
			status: 403,
			message: 'refusé'
		});
		await cliquerReinitialiser();
		await vi.waitFor(() => expect(notifyError).toHaveBeenCalledTimes(1));
		// Story 114-6 (#1199) — après un refus, aucune navigation vers l'assistant.
		expect(goto).not.toHaveBeenCalled();
		expect(notifyError).toHaveBeenCalledWith(
			"demo-reset-not-enabled::La réinitialisation n'est pas activée sur ce serveur (réglage KESH_PRODUCTION_RESET). Demandez à la personne qui gère le serveur ; voir le manuel d'administration, Premier démarrage."
		);
		expect(toastError).not.toHaveBeenCalled();
	});

	it('403 FORBIDDEN (rôle) : message du rôle, inchangé', async () => {
		resetDemo.mockRejectedValue({ code: 'FORBIDDEN', status: 403, message: 'refusé' });
		await cliquerReinitialiser();
		await vi.waitFor(() => expect(notifyError).toHaveBeenCalledTimes(1));
		// Story 114-6 (#1199) — après un refus, aucune navigation vers l'assistant.
		expect(goto).not.toHaveBeenCalled();
		expect(notifyError).toHaveBeenCalledWith(
			'demo-reset-forbidden::Seul un administrateur peut réinitialiser cette instance'
		);
	});

	it('500 : message générique, inchangé', async () => {
		resetDemo.mockRejectedValue({ code: 'INTERNAL_SERVER_ERROR', status: 500, message: 'x' });
		await cliquerReinitialiser();
		await vi.waitFor(() => expect(notifyError).toHaveBeenCalledTimes(1));
		// Story 114-6 (#1199) — après un refus, aucune navigation vers l'assistant.
		expect(goto).not.toHaveBeenCalled();
		expect(notifyError).toHaveBeenCalledWith(
			'demo-reset-error::Erreur lors de la réinitialisation'
		);
	});
});

// Story 114-6 (#1199) — la navigation vers l'assistant suit la seule réinitialisation réussie,
// attendue hors du `try` des refus.
describe('DemoBanner — réinitialisation réussie (#1199)', () => {
	beforeEach(() => {
		resetDemo.mockReset();
		notifyError.mockReset();
		goto.mockReset();
	});

	it("succès : `goto('/onboarding')` une fois, aucun message d'erreur", async () => {
		resetDemo.mockResolvedValue(undefined);
		goto.mockResolvedValue(undefined);
		await cliquerReinitialiser();
		await vi.waitFor(() => expect(goto).toHaveBeenCalledTimes(1));
		expect(goto).toHaveBeenCalledWith('/onboarding');
		expect(notifyError).not.toHaveBeenCalled();
	});
});
