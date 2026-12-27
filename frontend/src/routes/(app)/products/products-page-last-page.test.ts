/**
 * Story 119-3 (#1988) : la page affichée d'une liste de produits s'est vidée (dernière ligne archivée) :
 * la liste revient à la dernière page qui reste, sans dire « Aucun produit. ».
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { ProductResponse } from '$lib/features/products/products.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2110) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/products?offset=20') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));

vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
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

function deferred<T>() {
	let resolve!: (v: T) => void;
	const promise = new Promise<T>((res) => {
		resolve = res;
	});
	return { promise, resolve };
}

const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
/** Le message de liste vide (aucun `data-testid` : `product-empty-list` n'est que sa clé i18n). */
const vide = () => nom('Aucun produit.');

beforeEach(() => {
	vi.clearAllMocks();
});
afterEach(() => cleanup());

describe('produits — la dernière page vidée (119-3, #1988)', () => {
	// MUTATION : retirer le repli ; éteindre `loading` pendant le repli.
	it('page 2 vide, total 20 : la page 1 est relue, sans jamais dire « Aucun produit. »', async () => {
		const d = deferred<ReturnType<typeof page>>();
		listProductsMock.mockResolvedValueOnce(page([], 20, 20));
		listProductsMock.mockReturnValueOnce(d.promise);
		render(Page);
		await waitFor(() => expect(listProductsMock).toHaveBeenCalledTimes(2));
		expect(listProductsMock).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 0 }));
		await new Promise((ok) => setTimeout(ok, 0));
		expect(vide()).toBe(false);
		d.resolve(page([c(1, 'Conseil horaire')], 20));
		await waitFor(() => expect(nom('Conseil horaire')).toBe(true));
		expect(listProductsMock).toHaveBeenCalledTimes(2);
	});

	// Contre-preuve : une page vide qui EST la dernière ne se relit pas sans fin.
	it('page vide à son propre rang : une seule lecture', async () => {
		listProductsMock.mockResolvedValueOnce(page([], 21, 20));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(listProductsMock).toHaveBeenCalledTimes(1);
	});
});
