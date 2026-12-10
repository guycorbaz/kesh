// Story 70-1b-1 (AC-1) — le client API des prix datés et des types d'article.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { apiClient } from '$lib/shared/utils/api-client';
import {
	addProductPrice,
	getProduct,
	listProductPrices,
	listProductTypes,
	removeProductPrice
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
});
