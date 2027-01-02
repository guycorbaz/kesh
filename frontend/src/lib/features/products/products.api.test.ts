// Story 70-1b-1 (AC-1) — le client API des prix datés et des types d'article.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { apiClient } from '$lib/shared/utils/api-client';
import {
	addProductPrice,
	getProduct,
	listProductPrices,
	listProducts,
	listProductTypes,
	removeProductPrice,
	replaceProductPrice
} from './products.api';

describe('products.api — prix datés (Story 70-1b-1)', () => {
	let get: ReturnType<typeof vi.spyOn>;
	let post: ReturnType<typeof vi.spyOn>;
	let del: ReturnType<typeof vi.spyOn>;

	beforeEach(() => {
		get = vi.spyOn(apiClient, 'get').mockResolvedValue({} as never);
		post = vi.spyOn(apiClient, 'post').mockResolvedValue({} as never);
		del = vi.spyOn(apiClient, 'delete').mockResolvedValue({} as never);
	});
	afterEach(() => vi.restoreAllMocks());

	it('getProduct sans date : aucune chaîne de requête', async () => {
		await getProduct(7);
		expect(get).toHaveBeenCalledWith('/api/v1/products/7');
	});

	it('getProduct avec priceDate : la date est dans la requête', async () => {
		await getProduct(7, '2027-01-01');
		expect(get).toHaveBeenCalledWith('/api/v1/products/7?priceDate=2027-01-01');
	});

	it('getProduct avec { retry: false } : l’option est transmise à apiClient.get (70-1b-3, N53)', async () => {
		await getProduct(7, '2027-01-15', { retry: false });
		expect(get).toHaveBeenCalledWith('/api/v1/products/7?priceDate=2027-01-15', { retry: false });
	});

	it('getProduct sans option : apiClient.get reçoit un seul argument (70-1b-3, les autres appelants)', async () => {
		await getProduct(7, '2027-01-15');
		expect(get.mock.calls[0]).toHaveLength(1);
		get.mockClear();
		await getProduct(7);
		expect(get.mock.calls[0]).toHaveLength(1);
	});

	it('listProducts avec priceDate : la date est dans la requête (70-1b-2, AC-1)', async () => {
		await listProducts({ search: 'loyer', includeArchived: false, limit: 50, priceDate: '2027-01-15' });
		const url = get.mock.calls[0][0] as string;
		expect(new URLSearchParams(url.split('?')[1]).get('priceDate')).toBe('2027-01-15');
	});

	it('listProducts sans priceDate : aucun priceDate dans la requête (70-1b-2, AC-1)', async () => {
		await listProducts({ search: 'loyer', limit: 50 });
		expect(get.mock.calls[0][0] as string).not.toContain('priceDate');
	});

	it("listProductPrices et listProductTypes lisent leurs routes", async () => {
		await listProductPrices(7);
		await listProductTypes();
		expect(get).toHaveBeenCalledWith('/api/v1/products/7/prices');
		expect(get).toHaveBeenCalledWith('/api/v1/product-types');
	});

	it('addProductPrice poste validFrom, unitPrice et version', async () => {
		await addProductPrice(7, { validFrom: '2027-01-01', unitPrice: '1250.50', version: 3 });
		expect(post).toHaveBeenCalledWith('/api/v1/products/7/prices', {
			validFrom: '2027-01-01',
			unitPrice: '1250.50',
			version: 3
		});
	});

	it("removeProductPrice : DELETE avec l'id de l'entrée et la version en requête", async () => {
		await removeProductPrice(7, 21, 5);
		expect(del).toHaveBeenCalledWith('/api/v1/products/7/prices/21?version=5');
	});

	it("replaceProductPrice : PUT sur l'entrée, montant et version dans le corps (70-1b-4)", async () => {
		const put = vi.spyOn(apiClient, 'put').mockResolvedValue({} as never);
		await replaceProductPrice(7, 21, { unitPrice: '1250.50', version: 5 });
		expect(put).toHaveBeenCalledWith('/api/v1/products/7/prices/21', {
			unitPrice: '1250.50',
			version: 5
		});
	});
});
