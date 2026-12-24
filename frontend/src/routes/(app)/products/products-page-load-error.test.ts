/**
 * Story 105-2 (#2123) : une liste de produits qui ne se charge pas affiche un avis d'erreur avec
 * *Réessayer*, jamais « Aucun produit » (motif de la 101-3, sur le modèle de `invoices-list-page.test.ts`).
 *
 * Le mock d'`i18nMsg` rend le **repli français** : l'AC2 (texte de repli) ne se vérifie pas autrement.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { ProductResponse } from '$lib/features/products/products.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2110) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/products') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));

const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: vi.fn()
}));

const listProductsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: (q?: unknown) => listProductsMock(q),
	createProduct: vi.fn(),
	updateProduct: vi.fn(),
	archiveProduct: vi.fn()
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: () => Promise.resolve([]) }));
vi.mock('$lib/features/vat-rates', () => ({ getVatRates: () => Promise.resolve([]) }));

import Page from './+page.svelte';

function c(id: number, name: string): ProductResponse {
	return {
		id,
		name,
		companyId: 1,
		// Reprise de `main` dans l'Epic 85 : la colonne du taux passe par `libelleTaux` (big.js), qui
		// refuse un taux absent ; un produit de l'API porte toujours son taux.
		vatRate: '8.10',
		active: true,
		version: 1
	} as unknown as ProductResponse;
}

const page = (items: ProductResponse[], total = items.length, offset = 0) => ({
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
/** Le message de liste vide (aucun `data-testid` : `product-empty-list` n'est que sa clé i18n). */
const vide = () => nom('Aucun produit.');
const bouton = (re: RegExp) =>
	[...document.querySelectorAll('button')].find((b) => re.test(b.textContent ?? '')) as HTMLElement;
/** Laisse passer les `$effect` et les promesses résolues. */
const settle = () => new Promise((r) => setTimeout(r, 30));

beforeEach(() => {
	vi.clearAllMocks();
});
afterEach(() => cleanup());

describe('produits — erreur de chargement (105-2, #2123)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer, ni liste vide, ni tableau, ni pagination, ni toast', async () => {
		listProductsMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
		const avis = tid('product-list-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('product-list-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(document.querySelector('table')).toBeNull();
		expect(bouton(/Suivant/)).toBeUndefined();
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		listProductsMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
		expect(tid('product-list-load-error')!.textContent).toContain("Les produits n'ont pas pu être chargés.");
		expect(tid('product-list-load-error')!.textContent).not.toContain('boom');
		cleanup();
		listProductsMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
		expect(tid('product-list-load-error')!.textContent).toContain("Les produits n'ont pas pu être chargés.");
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois, avec les mêmes paramètres (page 2), et lève l’avis', async () => {
		listProductsMock.mockResolvedValue(page([c(1, 'Alpha')], 45));
		render(Page);
		await waitFor(() => expect(nom('Alpha')).toBe(true));
		listProductsMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
		const avant = listProductsMock.mock.calls.length;
		const requete = listProductsMock.mock.calls[avant - 1][0];
		expect(requete).toMatchObject({ offset: 20, limit: 20 });

		listProductsMock.mockResolvedValueOnce(page([c(2, 'Beta')], 45, 20));
		await fireEvent.click(tid('product-list-retry')!);
		await waitFor(() => expect(nom('Beta')).toBe(true));
		expect(listProductsMock.mock.calls.length).toBe(avant + 1);
		expect(listProductsMock).toHaveBeenLastCalledWith(requete);
		expect(tid('product-list-load-error')).toBeNull();

		// Un échec rend l'avis.
		listProductsMock.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(bouton(/Précédent/));
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
		listProductsMock.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(tid('product-list-retry')!);
		await waitFor(() => expect(tid('product-list-load-error')?.textContent).toContain('Encore'));
	});

	it('AC4 : changer un filtre après une erreur relit la liste et lève l’avis', async () => {
		listProductsMock.mockRejectedValueOnce(apiError('Panne'));
		listProductsMock.mockResolvedValue(page([c(1, 'Alpha')]));
		const { getByLabelText } = render(Page);
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
		await fireEvent.click(getByLabelText('Inclure archivés'));
		await waitFor(() => expect(nom('Alpha')).toBe(true));
		expect(tid('product-list-load-error')).toBeNull();
		expect(listProductsMock).toHaveBeenLastCalledWith(expect.objectContaining({ includeArchived: true }));
	});

	it('AC4 : une relecture en attente montre l’en-tête et la ligne « … » seule (jamais un vide, jamais l’ancienne liste)', async () => {
		listProductsMock.mockResolvedValue(page([c(1, 'Alpha')], 45));
		render(Page);
		await waitFor(() => expect(nom('Alpha')).toBe(true));
		listProductsMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());

		const d = deferred<unknown>();
		listProductsMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('product-list-retry')!);
		await waitFor(() => expect(tid('product-list-load-error')).toBeNull());
		expect(document.querySelector('thead')).not.toBeNull();
		const lignes = [...document.querySelectorAll('tbody tr')];
		expect(lignes.length).toBe(1);
		expect(lignes[0].textContent?.trim()).toBe('…');
		expect(nom('Alpha')).toBe(false);
		expect(vide()).toBe(false);
		d.resolve(page([c(2, 'Beta')], 45, 20));
		await waitFor(() => expect(nom('Beta')).toBe(true));
	});

	describe('AC4 — réponses périmées (jeton de séquence)', () => {
		async function deuxLectures() {
			const d1 = deferred<unknown>();
			const d2 = deferred<unknown>();
			listProductsMock.mockReturnValueOnce(d1.promise).mockReturnValueOnce(d2.promise);
			const { getByLabelText } = render(Page);
			await settle();
			await fireEvent.click(getByLabelText('Inclure archivés'));
			await settle();
			expect(listProductsMock).toHaveBeenCalledTimes(2);
			return { d1, d2 };
		}

		it('la plus ancienne rejette après la plus récente réussie : ni avis, ni liste vidée', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(page([c(1, 'Alpha')]));
			await waitFor(() => expect(nom('Alpha')).toBe(true));
			d1.reject(apiError('Vieille panne'));
			await settle();
			expect(tid('product-list-load-error')).toBeNull();
			expect(nom('Alpha')).toBe(true);
		});

		it('la plus ancienne réussit après la plus récente réussie : la liste récente reste (M11)', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(page([c(1, 'Alpha')]));
			await waitFor(() => expect(nom('Alpha')).toBe(true));
			d1.resolve(page([c(9, 'Ancien')]));
			await settle();
			expect(nom('Alpha')).toBe(true);
			expect(nom('Ancien')).toBe(false);
		});

		it('la plus ancienne réussit après la plus récente en échec : l’avis reste, la liste reste vide', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.reject(apiError('Panne récente'));
			await waitFor(() => expect(tid('product-list-load-error')).not.toBeNull());
			d1.resolve(page([c(9, 'Ancien')]));
			await settle();
			expect(tid('product-list-load-error')).not.toBeNull();
			expect(nom('Ancien')).toBe(false);
		});

		it('la plus ancienne résolue, la plus récente en attente : l’écran reste en chargement', async () => {
			const { d1 } = await deuxLectures();
			d1.resolve(page([c(9, 'Ancien')]));
			await settle();
			expect(nom('Ancien')).toBe(false);
			expect(vide()).toBe(false);
			expect(document.querySelector('tbody')?.textContent?.trim()).toBe('…');
		});
	});

	it('AC5 : une réponse sans élément reste « Aucun produit… », à l’octet', async () => {
		listProductsMock.mockResolvedValue(page([]));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(
			[...document.querySelectorAll('td')].find((td) => td.textContent?.includes('Aucun produit.'))
				?.textContent?.trim()
		).toBe('Aucun produit. Créez votre premier produit avec le bouton « Nouveau produit ».');
		expect(tid('product-list-load-error')).toBeNull();
	});

	it('AC10 (précaution, M7 survit : état initial non observable ici) : à l’ouverture, avant toute réponse, l’écran ne dit pas « Aucun produit »', () => {
		listProductsMock.mockReturnValue(new Promise(() => {}));
		render(Page);
		// Assertion synchrone, avant tout `await`.
		expect(vide()).toBe(false);
		expect(tid('product-list-load-error')).toBeNull();
	});
});
