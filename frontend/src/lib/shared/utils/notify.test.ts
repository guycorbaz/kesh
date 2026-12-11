import { beforeEach, describe, expect, it, vi } from 'vitest';

// Toasts « actifs » simulés : `getActiveToasts` lit ce tableau (AC5).
const actifs: Array<{ id: string | number }> = [];

vi.mock('svelte-sonner', () => ({
	toast: {
		success: vi.fn(),
		info: vi.fn(),
		warning: vi.fn(),
		error: vi.fn(),
		getActiveToasts: () => actifs
	}
}));

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { toast } from 'svelte-sonner';
import type { ApiError } from '$lib/shared/types/api';
import {
	configurerToastErreur,
	notifyError,
	notifyInfo,
	notifyMissingFiscalYearOrFallback,
	notifySuccess,
	notifyWarning
} from './notify';

// La fonction de la « bibliothèque » (le simulacre), avant toute enveloppe.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
const erreurBibliotheque = toast.error as any;

describe('notify helpers', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		actifs.length = 0;
		toast.error = erreurBibliotheque; // retire l'enveloppe posée par un test précédent
	});

	describe('notifySuccess', () => {
		it('appelle toast.success avec durée 4000ms', () => {
			notifySuccess('Opération réussie');
			expect(toast.success).toHaveBeenCalledWith('Opération réussie', {
				description: undefined,
				duration: 4000
			});
		});

		it('passe description optionnelle', () => {
			notifySuccess('Titre', 'Détails');
			expect(toast.success).toHaveBeenCalledWith('Titre', {
				description: 'Détails',
				duration: 4000
			});
		});
	});

	describe('notifyInfo', () => {
		it('appelle toast.info avec durée 4000ms', () => {
			notifyInfo('Information');
			expect(toast.info).toHaveBeenCalledWith('Information', {
				description: undefined,
				duration: 4000
			});
		});
	});

	describe('notifyWarning', () => {
		it('appelle toast.warning avec durée 6000ms (plus visible)', () => {
			notifyWarning('Avertissement');
			expect(toast.warning).toHaveBeenCalledWith('Avertissement', {
				description: undefined,
				duration: 6000
			});
		});

		it('passe description optionnelle', () => {
			notifyWarning('Import partiel', '3 lignes ignorées');
			expect(toast.warning).toHaveBeenCalledWith('Import partiel', {
				description: '3 lignes ignorées',
				duration: 6000
			});
		});
	});

	describe('notifyError', () => {
		it('sans enveloppe, passe le texte sans durée propre', () => {
			notifyError('Erreur');
			expect(erreurBibliotheque).toHaveBeenCalledWith('Erreur', { description: undefined });
		});

		it('AC1 : enveloppée, durée infinie, bouton de fermeture, assertive, id', () => {
			configurerToastErreur();
			notifyError('Erreur API', 'Connexion refusée');
			expect(erreurBibliotheque).toHaveBeenCalledWith('Erreur API', {
				description: 'Connexion refusée',
				duration: Number.POSITIVE_INFINITY,
				closeButton: true,
				important: true,
				id: expect.stringMatching(/^erreur-/)
			});
		});
	});

	describe('configurerToastErreur (Story 98-7, #1893)', () => {
		it('AC1 : un appel direct à toast.error est couvert', () => {
			configurerToastErreur();
			toast.error('Direct');
			const options = erreurBibliotheque.mock.calls[0][1];
			expect(options.duration).toBe(Number.POSITIVE_INFINITY);
			expect(options.closeButton).toBe(true);
		});

		it('AC1 : notifyMissingFiscalYearOrFallback est durable et garde son bouton d’action', () => {
			configurerToastErreur();
			const err = { code: 'NO_FISCAL_YEAR', message: 'x', status: 400 } as ApiError;
			expect(notifyMissingFiscalYearOrFallback(err)).toBe(true);
			const options = erreurBibliotheque.mock.calls[0][1];
			expect(options.duration).toBe(Number.POSITIVE_INFINITY);
			expect(options.action.label).toBeTruthy();
		});

		it('AC4 : réussite et info 4000, avertissement 6000 ; le toast.warning direct n’est pas touché', () => {
			configurerToastErreur();
			notifySuccess('a');
			notifyInfo('b');
			notifyWarning('c');
			expect(toast.success).toHaveBeenCalledWith('a', { description: undefined, duration: 4000 });
			expect(toast.info).toHaveBeenCalledWith('b', { description: undefined, duration: 4000 });
			expect(toast.warning).toHaveBeenCalledWith('c', { description: undefined, duration: 6000 });
		});

		it('AC5 : un toast actif de même id n’est pas redéclenché ; un autre texte l’est', () => {
			configurerToastErreur();
			toast.error('Même');
			const id = erreurBibliotheque.mock.calls[0][1].id;
			actifs.push({ id });
			toast.error('Même');
			expect(erreurBibliotheque).toHaveBeenCalledTimes(1);
			toast.error('Autre');
			expect(erreurBibliotheque).toHaveBeenCalledTimes(2);
			expect(erreurBibliotheque.mock.calls[1][1].id).not.toBe(id);
		});

		it('AC6 : durée, bouton, important et id de l’appelant sont respectés', () => {
			configurerToastErreur();
			toast.error('Propre', { duration: 1234, closeButton: false, important: false, id: 'mon-id' });
			expect(erreurBibliotheque).toHaveBeenCalledWith('Propre', {
				duration: 1234,
				closeButton: false,
				important: false,
				id: 'mon-id'
			});
		});

		it('AC7 : idempotente, un seul niveau d’enveloppe et id non recalculé', () => {
			configurerToastErreur();
			const premiere = toast.error;
			configurerToastErreur();
			expect(toast.error).toBe(premiere);
			toast.error('Une fois');
			expect(erreurBibliotheque).toHaveBeenCalledTimes(1);
			const id = erreurBibliotheque.mock.calls[0][1].id;
			expect(id).toMatch(/^erreur-/);
		});
	});
});
