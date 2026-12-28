/**
 * Story 105-4 (#2129) : la liste des avoirs qui ne se charge pas affiche un avis d'erreur avec
 * *Réessayer*, jamais « Aucun avoir… ». Le mock d'`i18nMsg` rend le **repli français** (AC2).
 * Chaque test nomme la mutation de la fiche qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
const listMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/credit-notes/credit-notes.api', () => ({
	listCreditNotes: (q: unknown) => listMock(q)
}));

import Page from './+page.svelte';

const UN_AVOIR = {
	id: 3,
	contactId: 1,
	invoiceId: 5,
	creditNoteNumber: 'AV-2026-003',
	status: 'issued',
	date: '2026-03-02',
	totalAmount: '1000.00',
	totalTtc: '1081.00'
};
const liste = (items: unknown[] = [UN_AVOIR]) => ({ items, total: items.length, offset: 0, limit: 50 });
const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
function deferred<T>() {
	let resolve!: (v: T) => void;
	const promise = new Promise<T>((res) => {
		resolve = res;
	});
	return { promise, resolve };
}
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const vide = () => nom('Aucun avoir.');

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

describe('avoirs — erreur de chargement (105-4, #2129)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer ; ni vide, ni tableau (M2)', async () => {
		listMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('credit-notes-load-error')).not.toBeNull());
		expect(tid('credit-notes-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('credit-notes-load-error')!.textContent).toContain('Service indisponible');
		expect(tid('credit-notes-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(tid('credit-notes-table')).toBeNull();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli (M11)', async () => {
		listMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('credit-notes-load-error')).not.toBeNull());
		expect(tid('credit-notes-load-error')!.textContent).toContain("Les avoirs n'ont pas pu être chargés.");
		expect(tid('credit-notes-load-error')!.textContent).not.toContain('boom');
		expect(vide()).toBe(false);
		cleanup();
		listMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('credit-notes-load-error')).not.toBeNull());
		expect(tid('credit-notes-load-error')!.textContent).toContain("Les avoirs n'ont pas pu être chargés.");
	});

	it('AC3 : Réessayer relit UNE fois avec { limit: 50, offset: 0 } ; succès : la liste, l’avis disparaît (M1)', async () => {
		listMock.mockRejectedValueOnce(apiError('Panne'));
		listMock.mockResolvedValue(liste());
		render(Page);
		await waitFor(() => expect(tid('credit-notes-load-error')).not.toBeNull());
		expect(listMock).toHaveBeenCalledTimes(1);
		await fireEvent.click(tid('credit-notes-retry')!);
		await waitFor(() => expect(tid('credit-notes-table')).not.toBeNull());
		expect(listMock).toHaveBeenCalledTimes(2);
		expect(listMock).toHaveBeenLastCalledWith({ limit: 50, offset: 0 });
		expect(tid('credit-notes-load-error')).toBeNull();
	});

	it('AC3 : un nouvel échec rend l’avis ; AC3/AC4 : un double clic ne relit qu’une fois', async () => {
		listMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('credit-notes-load-error')).not.toBeNull());
		const d = deferred<ReturnType<typeof liste>>();
		listMock.mockReturnValueOnce(d.promise);
		const bouton = tid('credit-notes-retry')!;
		await fireEvent.click(bouton);
		await fireEvent.click(bouton);
		expect(listMock).toHaveBeenCalledTimes(2);
		d.resolve(liste());
		await waitFor(() => expect(tid('credit-notes-table')).not.toBeNull());
	});

	it('AC4 : Réessayer en attente montre « Chargement… » seul, ni avis ni « Aucun avoir » (M19)', async () => {
		listMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('credit-notes-load-error')).not.toBeNull());
		const d = deferred<ReturnType<typeof liste>>();
		listMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('credit-notes-retry')!);
		await waitFor(() => expect(tid('credit-notes-load-error')).toBeNull());
		expect(nom('Chargement…')).toBe(true);
		expect(vide()).toBe(false);
		expect(tid('credit-notes-table')).toBeNull();
		d.resolve(liste([]));
		await waitFor(() => expect(vide()).toBe(true));
	});

	it('AC5 : une réponse sans avoir reste « Aucun avoir. Créez un avoir… », à l’octet', async () => {
		listMock.mockResolvedValue(liste([]));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(document.body.textContent).toContain(
			'Aucun avoir. Créez un avoir depuis une facture validée pour l’annuler.'
		);
		expect(tid('credit-notes-load-error')).toBeNull();
	});
});
