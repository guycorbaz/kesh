/**
 * Story 105-2 (#2121) : la liste des utilisateurs qui ne se charge pas affiche un avis d'erreur avec
 * *Réessayer*, jamais « Aucun utilisateur trouvé » (motif de la 101-3).
 *
 * Le mock d'`i18nMsg` rend le **repli français** (et non `⟦clé⟧`) : l'AC2 ne se vérifie pas autrement.
 */
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$app/environment', () => ({ browser: true }));
const toastErrorMock = vi.hoisted(() => vi.fn());
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: toastErrorMock } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH',
	loadI18nMessages: vi.fn(),
}));
const auth = vi.hoisted(() => ({
	authState: {
		isAuthenticated: true,
		currentUser: { role: 'Admin', username: 'admin', userId: '1' },
	},
}));
vi.mock('$lib/app/stores/auth.svelte', () => auth);
const getMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => {
	const real = await importOriginal<typeof import('$lib/shared/utils/api-client')>();
	return {
		...real,
		apiClient: { ...real.apiClient, get: (url: string) => getMock(url), post: vi.fn(), put: vi.fn() },
	};
});

import Page from './+page.svelte';

const user = (id: number, username: string) => ({
	id,
	username,
	role: 'Comptable',
	active: true,
	email: null,
	version: 1,
	createdAt: '2026-11-04T10:00:00',
	updatedAt: '2026-11-04T10:00:00',
});
const liste = (noms: string[], total = noms.length, offset = 0) => ({
	items: noms.map((n, i) => user(offset + i + 1, n)),
	total,
	offset,
	limit: 50,
});
const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const vide = () => nom('Aucun utilisateur trouvé.');
const bouton = (re: RegExp) =>
	[...document.querySelectorAll('button')].find((b) => re.test(b.textContent ?? '')) as HTMLElement;
const settle = () => new Promise((r) => setTimeout(r, 30));
const urls = () => getMock.mock.calls.map(([u]) => u as string);

beforeEach(() => {
	auth.authState.isAuthenticated = true;
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('utilisateurs — erreur de chargement (105-2, #2121)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer, ni liste vide, ni tableau, ni toast', async () => {
		getMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('users-load-error')).not.toBeNull());
		expect(tid('users-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('users-load-error')!.textContent).toContain('Service indisponible');
		expect(tid('users-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(tid('user-table')).toBeNull();
		expect(toastErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		getMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('users-load-error')).not.toBeNull());
		expect(tid('users-load-error')!.textContent).toContain("Les utilisateurs n'ont pas pu être chargés.");
		expect(tid('users-load-error')!.textContent).not.toContain('boom');
		cleanup();
		getMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('users-load-error')).not.toBeNull());
		expect(tid('users-load-error')!.textContent).toContain("Les utilisateurs n'ont pas pu être chargés.");
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois, avec le même offset (page 2), et lève l’avis', async () => {
		getMock.mockResolvedValue(liste(['alpha'], 120));
		render(Page);
		await waitFor(() => expect(nom('alpha')).toBe(true));
		getMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('users-load-error')).not.toBeNull());
		const avant = getMock.mock.calls.length;
		expect(urls()[avant - 1]).toBe('/api/v1/users?limit=50&offset=50');

		getMock.mockResolvedValueOnce(liste(['beta'], 120, 50));
		await fireEvent.click(tid('users-retry')!);
		await waitFor(() => expect(nom('beta')).toBe(true));
		expect(getMock.mock.calls.length).toBe(avant + 1);
		expect(urls()[avant]).toBe('/api/v1/users?limit=50&offset=50');
		expect(tid('users-load-error')).toBeNull();
	});

	it('AC4 : un clic sur Suivant puis Précédent fait UNE lecture chacun', async () => {
		getMock.mockImplementation(async (u: string) =>
			u.includes('offset=50') ? liste(['beta'], 120, 50) : liste(['alpha'], 120)
		);
		render(Page);
		await waitFor(() => expect(nom('alpha')).toBe(true));
		await settle();
		const n0 = getMock.mock.calls.length;
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(nom('beta')).toBe(true));
		await settle();
		expect(getMock.mock.calls.length).toBe(n0 + 1);
		await fireEvent.click(bouton(/Précédent/));
		await waitFor(() => expect(nom('alpha')).toBe(true));
		await settle();
		expect(getMock.mock.calls.length).toBe(n0 + 2);
	});

	it('AC4 : une relecture en attente montre « Chargement… », ni tableau, ni vide, ni avis', async () => {
		getMock.mockResolvedValue(liste(['alpha'], 120));
		render(Page);
		await waitFor(() => expect(nom('alpha')).toBe(true));
		getMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('users-load-error')).not.toBeNull());

		const d = deferred<unknown>();
		getMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('users-retry')!);
		await waitFor(() => expect(tid('users-load-error')).toBeNull());
		expect(nom('Chargement…')).toBe(true);
		expect(tid('user-table')).toBeNull();
		expect(vide()).toBe(false);
		expect(nom('alpha')).toBe(false);
		d.resolve(liste(['beta'], 120, 50));
		await waitFor(() => expect(nom('beta')).toBe(true));
	});

	describe('AC4 — réponses périmées (jeton de séquence)', () => {
		async function deuxLectures() {
			const d1 = deferred<unknown>();
			const d2 = deferred<unknown>();
			// Lecture 1 : initiale. Lecture 2 : un clic sur Suivant (la liste de départ doit être
			// affichée pour que le bouton existe), d'où une première lecture rendue tout de suite.
			getMock.mockResolvedValueOnce(liste(['premier'], 120));
			render(Page);
			await waitFor(() => expect(nom('premier')).toBe(true));
			getMock.mockReturnValueOnce(d1.promise).mockReturnValueOnce(d2.promise);
			await fireEvent.click(bouton(/Suivant/));
			await settle();
			await fireEvent.click(bouton(/Suivant/));
			await settle();
			return { d1, d2 };
		}

		it('la plus ancienne rejette après la plus récente réussie : ni avis, ni liste vidée', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(liste(['recent'], 200, 100));
			await waitFor(() => expect(nom('recent')).toBe(true));
			d1.reject(apiError('Vieille panne'));
			await settle();
			expect(tid('users-load-error')).toBeNull();
			expect(nom('recent')).toBe(true);
		});

		it('la plus ancienne réussit après la plus récente réussie : la liste récente reste (M11)', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(liste(['recent'], 200, 100));
			await waitFor(() => expect(nom('recent')).toBe(true));
			d1.resolve(liste(['ancien'], 200, 50));
			await settle();
			expect(nom('recent')).toBe(true);
			expect(nom('ancien')).toBe(false);
		});

		it('la plus ancienne réussit après la plus récente en échec : l’avis reste, la liste reste vide', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.reject(apiError('Panne récente'));
			await waitFor(() => expect(tid('users-load-error')).not.toBeNull());
			d1.resolve(liste(['ancien'], 200, 50));
			await settle();
			expect(tid('users-load-error')).not.toBeNull();
			expect(nom('ancien')).toBe(false);
		});

		// Liste affichée : la garde du `finally` (M12) n'a pas d'effet visible ici ; elle se prouve par le test
		// de la création pendant le chargement initial. Celui-ci fige : la réponse périmée ne remplace rien.
		it('la plus ancienne résolue, la plus récente en attente : la liste affichée reste, rien de périmé', async () => {
			const { d1 } = await deuxLectures();
			d1.resolve(liste(['ancien'], 200, 50));
			await settle();
			expect(nom('ancien')).toBe(false);
			expect(nom('premier')).toBe(true);
			expect(vide()).toBe(false);
			expect(tid('users-load-error')).toBeNull();
		});
	});

	// M12 : la lecture de l'ouverture est encore en vol quand une création en lance une seconde (le bouton
	// « Nouvel utilisateur » reste affiché pendant « Chargement… »). Si l'ancienne finit la première, l'écran
	// reste en chargement : il ne dit pas « Aucun utilisateur trouvé. » tant que la récente attend.
	it('la plus ancienne résolue, la plus récente en attente, liste vide : toujours « Chargement… » (M12)', async () => {
		const d1 = deferred<unknown>();
		const d2 = deferred<unknown>();
		getMock.mockReturnValueOnce(d1.promise).mockReturnValueOnce(d2.promise);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('user-create-button'));
		await waitFor(() => expect(document.querySelector('#create-password')).not.toBeNull());
		const pw = 'Mot2passe-assez-long-12';
		await fireEvent.input(document.querySelector('#create-username')!, { target: { value: 'nouveau' } });
		await fireEvent.input(document.querySelector('#create-password')!, { target: { value: pw } });
		await fireEvent.input(document.querySelector('#create-confirm')!, { target: { value: pw } });
		await fireEvent.click(await findByTestId('user-create-dialog-submit'));
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
		d1.resolve(liste([]));
		await settle();
		expect(vide()).toBe(false);
		expect(nom('Chargement…')).toBe(true);
		d2.resolve(liste(['nouveau']));
		await waitFor(() => expect(nom('nouveau')).toBe(true));
	});

	it('AC5 : une réponse sans élément reste « Aucun utilisateur trouvé. »', async () => {
		getMock.mockResolvedValue(liste([]));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(tid('users-load-error')).toBeNull();
		expect(tid('user-table')).not.toBeNull();
	});

	it('AC10 : avant toute lecture (non authentifié), « Chargement… » et non « Aucun utilisateur trouvé. »', () => {
		auth.authState.isAuthenticated = false;
		render(Page);
		expect(nom('Chargement…')).toBe(true);
		expect(vide()).toBe(false);
		expect(tid('user-table')).toBeNull();
		expect(getMock).not.toHaveBeenCalled();
	});
});
