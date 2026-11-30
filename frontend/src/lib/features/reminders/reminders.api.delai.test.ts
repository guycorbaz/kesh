// Story 71-1a (#1784, AC5, H1) — l'écran n'annonce pas d'échec pendant que le serveur
// envoie encore : `sendReminder` et `sendReminderBatch` passent un `timeoutMs` explicite.
// Horloge simulée contre le **vrai** `apiClient` (le fichier voisin `reminders.api.test.ts`
// le simule, il ne peut pas voir le délai).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

vi.mock('$lib/shared/utils/api-health.svelte', () => ({
	apiHealth: { isDegraded: false, setDegraded: vi.fn(), clearDegraded: vi.fn() },
	HEALTH_POLL_INTERVAL_MS: 5000,
}));

import {
	EMAIL_SEND_BATCH_TIMEOUT_MS,
	EMAIL_SEND_TIMEOUT_MS,
} from '$lib/shared/utils/api-client';
import { authState } from '$lib/app/stores/auth.svelte';
import { sendReminder, sendReminderBatch } from './reminders.api';

/** L'échéance de Kesh côté serveur (`ECHEANCE_ENVOI_COMPLET`, `mail/echeance.rs`). */
const ECHEANCE_SERVEUR_MS = 45_000;
/** Le budget d'un lot (`ECHEANCE_LOT`, `mail/echeance.rs`). */
const BUDGET_LOT_MS = 60_000;
const MARGE_MS = 15_000;

function fetchQuiPend(): ReturnType<typeof vi.fn> {
	return vi.fn(
		(_url: string, init: RequestInit) =>
			new Promise<Response>((_resolve, reject) => {
				init.signal?.addEventListener('abort', () =>
					reject(new DOMException('The operation was aborted.', 'AbortError')),
				);
			}),
	);
}

function suivre<T>(p: Promise<T>): { etat: () => 'pending' | 'rejected' | 'resolved'; erreur: () => unknown } {
	let etat: 'pending' | 'rejected' | 'resolved' = 'pending';
	let erreur: unknown;
	p.then(
		() => {
			etat = 'resolved';
		},
		(e) => {
			etat = 'rejected';
			erreur = e;
		},
	);
	return { etat: () => etat, erreur: () => erreur };
}

describe('envoi de rappels — délai du client (Story 71-1a, H1)', () => {
	let mockFetch: ReturnType<typeof vi.fn>;

	beforeEach(() => {
		vi.useFakeTimers();
		authState.clearSession();
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 900 });
		mockFetch = fetchQuiPend();
		vi.stubGlobal('fetch', mockFetch);
	});

	afterEach(() => {
		vi.useRealTimers();
		vi.unstubAllGlobals();
		authState.clearSession();
	});

	it('les constantes dépassent les échéances du serveur d’au moins la marge', () => {
		expect(EMAIL_SEND_TIMEOUT_MS).toBeGreaterThanOrEqual(ECHEANCE_SERVEUR_MS + MARGE_MS);
		// Lot : budget + dernière échéance d'envoi + marge (rendu compris dans le budget).
		expect(EMAIL_SEND_BATCH_TIMEOUT_MS).toBeGreaterThanOrEqual(
			BUDGET_LOT_MS + ECHEANCE_SERVEUR_MS + MARGE_MS,
		);
	});

	it('sendReminder : pas de rejet à 31 s ni à 44 s, rejet au-delà du délai', async () => {
		const appel = suivre(sendReminder(7, { levelNumber: 1, subject: 'R', body: 'B' }));
		await vi.advanceTimersByTimeAsync(31_000);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(13_000);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(EMAIL_SEND_TIMEOUT_MS - 44_000 - 1);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(1);
		expect(appel.erreur()).toMatchObject({ code: 'TIMEOUT' });
		expect(mockFetch).toHaveBeenCalledTimes(1);
	});

	it('sendReminderBatch : pas de rejet à 31 s, 44 s ni 100 s, rejet au-delà du délai du lot', async () => {
		const appel = suivre(sendReminderBatch([1, 2, 3]));
		await vi.advanceTimersByTimeAsync(31_000);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(13_000);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(100_000 - 44_000);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(EMAIL_SEND_BATCH_TIMEOUT_MS - 100_000 - 1);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(1);
		expect(appel.erreur()).toMatchObject({ code: 'TIMEOUT' });
		expect(mockFetch).toHaveBeenCalledTimes(1);
	});
});
