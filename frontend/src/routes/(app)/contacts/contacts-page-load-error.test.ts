/**
 * Story 105-2 (#2122) : une liste de contacts qui ne se charge pas affiche un avis d'erreur avec
 * *Réessayer*, jamais « Aucun contact » (motif de la 101-3, sur le modèle de `invoices-list-page.test.ts`).
 *
 * Le mock d'`i18nMsg` rend le **repli français** : l'AC2 (texte de repli) ne se vérifie pas autrement.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2109) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/contacts') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));

const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: vi.fn()
}));

const listContactsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	createContact: vi.fn(),
	updateContact: vi.fn(),
	archiveContact: vi.fn()
}));

import Page from './+page.svelte';

function c(id: number, name: string): ContactResponse {
	return {
		id,
		name,
		companyId: 1,
		contactType: 'Entreprise',
		isClient: true,
		isSupplier: false,
		active: true,
		version: 1
	} as unknown as ContactResponse;
}

const page = (items: ContactResponse[], total = items.length, offset = 0) => ({
	items,
	total,
	limit: 20,
	offset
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
/** Le message de liste vide (aucun `data-testid` : `contact-empty-list` n'est que sa clé i18n). */
const vide = () => nom('Aucun contact.');
const bouton = (re: RegExp) =>
	[...document.querySelectorAll('button')].find((b) => re.test(b.textContent ?? '')) as HTMLElement;
/** Laisse passer les `$effect` et les promesses résolues. */
const settle = () => new Promise((r) => setTimeout(r, 30));

beforeEach(() => {
	vi.clearAllMocks();
});
afterEach(() => cleanup());

describe('contacts — erreur de chargement (105-2, #2122)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer, ni liste vide, ni tableau, ni pagination, ni toast', async () => {
		listContactsMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		const avis = tid('contact-list-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('contact-list-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(document.querySelector('table')).toBeNull();
		expect(bouton(/Suivant/)).toBeUndefined();
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		listContactsMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		expect(tid('contact-list-load-error')!.textContent).toContain("Les contacts n'ont pas pu être chargés.");
		expect(tid('contact-list-load-error')!.textContent).not.toContain('boom');
		cleanup();
		listContactsMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		expect(tid('contact-list-load-error')!.textContent).toContain("Les contacts n'ont pas pu être chargés.");
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois, avec les mêmes paramètres (page 2), et lève l’avis', async () => {
		listContactsMock.mockResolvedValue(page([c(1, 'Alpha SA')], 45));
		render(Page);
		await waitFor(() => expect(nom('Alpha SA')).toBe(true));
		listContactsMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		const avant = listContactsMock.mock.calls.length;
		const requete = listContactsMock.mock.calls[avant - 1][0];
		expect(requete).toMatchObject({ offset: 20, limit: 20 });

		listContactsMock.mockResolvedValueOnce(page([c(2, 'Beta SA')], 45, 20));
		await fireEvent.click(tid('contact-list-retry')!);
		await waitFor(() => expect(nom('Beta SA')).toBe(true));
		expect(listContactsMock.mock.calls.length).toBe(avant + 1);
		expect(listContactsMock).toHaveBeenLastCalledWith(requete);
		expect(tid('contact-list-load-error')).toBeNull();

		// Un échec rend l'avis.
		listContactsMock.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(bouton(/Précédent/));
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		listContactsMock.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(tid('contact-list-retry')!);
		await waitFor(() => expect(tid('contact-list-load-error')?.textContent).toContain('Encore'));
	});

	it('AC4 : changer un filtre après une erreur relit la liste et lève l’avis', async () => {
		listContactsMock.mockRejectedValueOnce(apiError('Panne'));
		listContactsMock.mockResolvedValue(page([c(1, 'Alpha SA')]));
		const { getByLabelText } = render(Page);
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		await fireEvent.click(getByLabelText('Inclure archivés'));
		await waitFor(() => expect(nom('Alpha SA')).toBe(true));
		expect(tid('contact-list-load-error')).toBeNull();
		expect(listContactsMock).toHaveBeenLastCalledWith(expect.objectContaining({ includeArchived: true }));
	});

	it('AC4 : une relecture en attente montre l’en-tête et la ligne « … » seule (jamais un vide, jamais l’ancienne liste)', async () => {
		listContactsMock.mockResolvedValue(page([c(1, 'Alpha SA')], 45));
		render(Page);
		await waitFor(() => expect(nom('Alpha SA')).toBe(true));
		listContactsMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());

		const d = deferred<unknown>();
		listContactsMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('contact-list-retry')!);
		await waitFor(() => expect(tid('contact-list-load-error')).toBeNull());
		expect(document.querySelector('thead')).not.toBeNull();
		const lignes = [...document.querySelectorAll('tbody tr')];
		expect(lignes.length).toBe(1);
		expect(lignes[0].textContent?.trim()).toBe('…');
		expect(nom('Alpha SA')).toBe(false);
		expect(vide()).toBe(false);
		d.resolve(page([c(2, 'Beta SA')], 45, 20));
		await waitFor(() => expect(nom('Beta SA')).toBe(true));
	});

	describe('AC4 — réponses périmées (jeton de séquence)', () => {
		async function deuxLectures() {
			const d1 = deferred<unknown>();
			const d2 = deferred<unknown>();
			listContactsMock.mockReturnValueOnce(d1.promise).mockReturnValueOnce(d2.promise);
			const { getByLabelText } = render(Page);
			await settle();
			await fireEvent.click(getByLabelText('Inclure archivés'));
			await settle();
			expect(listContactsMock).toHaveBeenCalledTimes(2);
			return { d1, d2 };
		}

		it('la plus ancienne rejette après la plus récente réussie : ni avis, ni liste vidée', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(page([c(1, 'Alpha SA')]));
			await waitFor(() => expect(nom('Alpha SA')).toBe(true));
			d1.reject(apiError('Vieille panne'));
			await settle();
			expect(tid('contact-list-load-error')).toBeNull();
			expect(nom('Alpha SA')).toBe(true);
		});

		it('la plus ancienne réussit après la plus récente réussie : la liste récente reste (M11)', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(page([c(1, 'Alpha SA')]));
			await waitFor(() => expect(nom('Alpha SA')).toBe(true));
			d1.resolve(page([c(9, 'Ancien SA')]));
			await settle();
			expect(nom('Alpha SA')).toBe(true);
			expect(nom('Ancien SA')).toBe(false);
		});

		it('la plus ancienne réussit après la plus récente en échec : l’avis reste, la liste reste vide', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.reject(apiError('Panne récente'));
			await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
			d1.resolve(page([c(9, 'Ancien SA')]));
			await settle();
			expect(tid('contact-list-load-error')).not.toBeNull();
			expect(nom('Ancien SA')).toBe(false);
		});

		it('la plus ancienne résolue, la plus récente en attente : l’écran reste en chargement', async () => {
			const { d1 } = await deuxLectures();
			d1.resolve(page([c(9, 'Ancien SA')]));
			await settle();
			expect(nom('Ancien SA')).toBe(false);
			expect(vide()).toBe(false);
			expect(document.querySelector('tbody')?.textContent?.trim()).toBe('…');
		});
	});

	it('AC5 : une réponse sans élément reste « Aucun contact… », à l’octet', async () => {
		listContactsMock.mockResolvedValue(page([]));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(
			[...document.querySelectorAll('td')].find((td) => td.textContent?.includes('Aucun contact.'))
				?.textContent?.trim()
		).toBe('Aucun contact. Créez votre premier contact avec le bouton « Nouveau contact ».');
		expect(tid('contact-list-load-error')).toBeNull();
	});

	it('AC10 (précaution, M7 survit : état initial non observable ici) : à l’ouverture, avant toute réponse, l’écran ne dit pas « Aucun contact »', () => {
		listContactsMock.mockReturnValue(new Promise(() => {}));
		render(Page);
		// Assertion synchrone, avant tout `await`.
		expect(vide()).toBe(false);
		expect(tid('contact-list-load-error')).toBeNull();
	});
});
