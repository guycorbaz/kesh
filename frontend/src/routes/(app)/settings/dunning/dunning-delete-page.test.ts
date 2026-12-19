// fix-2071 (#2071 ; AC7, AC10) — la suppression d'un niveau de rappel se refuse
// (`409 DUNNING_LEVEL_IN_USE`) tant qu'un modèle d'e-mail ou une facture en cours en dépend.
// Le refus reste visible dans le panneau de confirmation, qui ne se ferme pas ; seuls les
// nombres non nuls de `details` sont nommés ; *Supprimer* est désactivé dans cet état, qui ne
// survit pas à l'ouverture du panneau pour un autre niveau. Un autre échec garde le toast.
//
// Patron des `*-page.test.ts` : mocks hissés AVANT l'import du composant.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { DunningLevelResponse } from '$lib/features/dunning';
import { toast } from 'svelte-sonner';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const listMock = vi.fn();
const deleteMock = vi.fn();
vi.mock('$lib/features/dunning', () => ({
	listDunningLevels: () => listMock(),
	createDunningLevel: vi.fn(),
	updateDunningLevel: vi.fn(),
	deleteDunningLevel: (...a: unknown[]) => deleteMock(...a),
	getDunningSettings: vi.fn(async () => ({ gracePeriodDays: 5, seededAt: null, version: 1 })),
	updateDunningSettings: vi.fn(),
}));

import Page from './+page.svelte';

const niveau = (id: number, levelNumber: number): DunningLevelResponse =>
	({ id, levelNumber, delayDays: 10, feeAmount: '0.00', version: 0 }) as DunningLevelResponse;
const NIVEAUX = [niveau(11, 1), niveau(12, 2), niveau(13, 3)];

const MESSAGE = 'Ce niveau de rappel ne peut pas être supprimé : test.';

/** L'erreur structurée que l'api-client lève (`ApiError`). */
function refus(templateCount: number, invoiceCount: number) {
	return {
		code: 'DUNNING_LEVEL_IN_USE',
		message: MESSAGE,
		status: 409,
		details: { templateCount, invoiceCount },
	};
}

beforeEach(() => {
	listMock.mockResolvedValue(NIVEAUX);
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

const panneau = () => document.querySelector('[data-testid="dunning-level-delete-confirm"]');
const blocage = () => document.querySelector('[data-testid="dunning-level-delete-blocked"]');
const boutonSupprimer = () =>
	document.querySelector<HTMLButtonElement>('[data-testid="dunning-level-delete-submit"]')!;
const flush = () => new Promise((r) => setTimeout(r, 0));

/** Ouvre le panneau de suppression du niveau d'indice `i` (0 = niveau 1). */
async function ouvrirSuppression(i: number, findAllByText: (t: string) => Promise<HTMLElement[]>) {
	const boutons = await findAllByText('Supprimer');
	await fireEvent.click(boutons[i]);
	if (!panneau()) throw new Error('panneau de suppression introuvable');
}

describe('niveaux de rappel — suppression refusée (fix-2071, #2071)', () => {
	it('refus : le panneau reste ouvert, message et nombres non nuls, *Supprimer* désactivé, pas de rechargement', async () => {
		deleteMock.mockRejectedValue(refus(1, 2));
		const { findAllByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		const chargements = listMock.mock.calls.length;
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(blocage()).not.toBeNull());

		expect(deleteMock).toHaveBeenCalledWith(12, 0);
		expect(panneau()).not.toBeNull();
		// Le bloc est une alerte : tout le message, causes comprises, est annoncé.
		expect(blocage()!.getAttribute('role')).toBe('alert');
		expect(blocage()!.hasAttribute('aria-labelledby')).toBe(false);
		expect(blocage()!.textContent).toContain(MESSAGE);
		expect(blocage()!.textContent).toContain('Modèle(s) d’e-mail en cause : 1.');
		expect(blocage()!.textContent).toContain('Facture(s) impayée(s) en cause : 2.');
		expect(boutonSupprimer().disabled).toBe(true);
		// Le focus passe au message de refus (le bouton qu'on vient d'activer est désactivé).
		await waitFor(() => expect(document.activeElement).toBe(blocage()));
		expect(toast.error).not.toHaveBeenCalled();
		expect(listMock.mock.calls.length).toBe(chargements);
		// Le panneau n'a que son bouton *Annuler* en plus de *Supprimer* (pas de *Fermer*).
		expect(panneau()!.querySelectorAll('button').length).toBe(2);
	});

	it('un compteur à zéro n’est pas nommé (templateCount = 0, invoiceCount = 2)', async () => {
		deleteMock.mockRejectedValue(refus(0, 2));
		const { findAllByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(blocage()).not.toBeNull());
		expect(blocage()!.textContent).not.toContain('Modèle');
		expect(blocage()!.textContent).toContain('Facture(s) impayée(s) en cause : 2.');
	});

	it('l’état refusé ne survit pas à l’ouverture du panneau pour un autre niveau', async () => {
		deleteMock.mockRejectedValue(refus(1, 0));
		const { findAllByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(blocage()).not.toBeNull());
		expect(boutonSupprimer().disabled).toBe(true);

		// Suppression du niveau 3, sans fermer le panneau.
		await ouvrirSuppression(2, findAllByText);
		await flush();
		expect(blocage()).toBeNull();
		expect(boutonSupprimer().disabled).toBe(false);
	});

	it('l’état refusé ne survit pas à la réouverture du panneau après *Annuler*', async () => {
		deleteMock.mockRejectedValue(refus(1, 0));
		const { findAllByText, getByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(blocage()).not.toBeNull());
		await fireEvent.click(getByText('Annuler'));
		expect(panneau()).toBeNull();

		await ouvrirSuppression(1, findAllByText);
		expect(blocage()).toBeNull();
		expect(boutonSupprimer().disabled).toBe(false);
	});

	it('l’état refusé ne survit pas à la réouverture du même niveau, sans passer par *Annuler*', async () => {
		deleteMock.mockRejectedValue(refus(1, 0));
		const { findAllByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(blocage()).not.toBeNull());
		expect(boutonSupprimer().disabled).toBe(true);

		// Même niveau 2, panneau resté ouvert : le refus se remet à zéro (`openDelete`).
		await ouvrirSuppression(1, findAllByText);
		await flush();
		expect(blocage()).toBeNull();
		expect(boutonSupprimer().disabled).toBe(false);
	});

	it('*Annuler* rend le focus au bouton *Supprimer* de la ligne qui a ouvert le panneau', async () => {
		const { findAllByText, getByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		const boutons = await findAllByText('Supprimer');
		const ouvreur = boutons[1];
		await fireEvent.click(getByText('Annuler'));
		await waitFor(() => expect(panneau()).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(ouvreur));
	});

	it('suppression réussie : le focus revient au tableau des niveaux (la ligne a disparu)', async () => {
		deleteMock.mockResolvedValue(undefined);
		listMock.mockResolvedValueOnce(NIVEAUX).mockResolvedValue([NIVEAUX[0], NIVEAUX[2]]);
		const { findAllByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(panneau()).toBeNull());
		await waitFor(() => expect(document.activeElement?.tagName).toBe('TABLE'));
	});

	it('autre échec : toast, rechargement, panneau fermé', async () => {
		deleteMock.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'Panne', status: 500 });
		const { findAllByText } = render(Page);
		await ouvrirSuppression(1, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Panne'));
		await waitFor(() => expect(panneau()).toBeNull());
		expect(blocage()).toBeNull();
	});

	it('suppression réussie : panneau fermé', async () => {
		deleteMock.mockResolvedValue(undefined);
		const { findAllByText } = render(Page);
		await ouvrirSuppression(2, findAllByText);
		await fireEvent.click(boutonSupprimer());
		await waitFor(() => expect(toast.success).toHaveBeenCalled());
		await waitFor(() => expect(panneau()).toBeNull());
	});
});
