// Story 71-1a (#1784, AC5, H1) — l'écran n'annonce pas d'échec pendant que le serveur
// envoie encore : `sendInvoiceEmail` passe un `timeoutMs` explicite, au-delà de l'échéance
// de 45 s du serveur. Horloge simulée contre le **vrai** `apiClient` (le fichier voisin
// `invoices.api.test.ts` le simule, il ne peut pas voir le délai).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

vi.mock('$lib/shared/utils/api-health.svelte', () => ({
	apiHealth: { isDegraded: false, setDegraded: vi.fn(), clearDegraded: vi.fn() },
	HEALTH_POLL_INTERVAL_MS: 5000,
}));

import { EMAIL_SEND_TIMEOUT_MS } from '$lib/shared/utils/api-client';
import { authState } from '$lib/app/stores/auth.svelte';
import { sendInvoiceEmail } from './invoices.api';

/** L'échéance de Kesh côté serveur (`ECHEANCE_ENVOI_COMPLET`, `mail/echeance.rs`). */
const ECHEANCE_SERVEUR_MS = 45_000;
/** Marge minimale pour le rendu du PDF, l'audit et le réseau. */
const MARGE_MS = 15_000;

/** `fetch` qui ne répond jamais et rejette en `AbortError` à l'abandon. */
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

describe('sendInvoiceEmail — délai du client (Story 71-1a, H1)', () => {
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

	it('la constante dépasse l’échéance du serveur d’au moins la marge', () => {
		expect(EMAIL_SEND_TIMEOUT_MS).toBeGreaterThanOrEqual(ECHEANCE_SERVEUR_MS + MARGE_MS);
	});

	it('ne rejette ni à 31 s ni à 44 s, et rejette au-delà du délai (un seul fetch)', async () => {
		const appel = suivre(sendInvoiceEmail(42, { subject: 'F-1', body: 'Bonjour' }));
		await vi.advanceTimersByTimeAsync(31_000);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(13_000); // 44 s
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(EMAIL_SEND_TIMEOUT_MS - 44_000 - 1);
		expect(appel.etat()).toBe('pending');
		await vi.advanceTimersByTimeAsync(1);
		expect(appel.etat()).toBe('rejected');
		expect(appel.erreur()).toMatchObject({ code: 'TIMEOUT' });
		expect(mockFetch).toHaveBeenCalledTimes(1);
	});
});
