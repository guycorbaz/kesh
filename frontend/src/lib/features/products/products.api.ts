/**
 * Client API typé pour le catalogue produits (Story 4.2).
 */

import { apiClient, type CallOptions } from '$lib/shared/utils/api-client';
import type {
	AddProductPriceRequest,
	ArchiveProductRequest,
	CreateProductRequest,
	ListProductsQuery,
	ListResponse,
	ProductPriceEntry,
	ProductResponse,
	ProductTypeInfo,
	ReplaceProductPriceRequest,
	UpdateProductRequest
} from './products.types';

function buildQueryString(q: ListProductsQuery): string {
	const params = new URLSearchParams();
	if (q.search) params.set('search', q.search);
	if (q.includeArchived) params.set('includeArchived', 'true');
	if (q.sortBy) params.set('sortBy', q.sortBy);
	if (q.sortDirection) params.set('sortDirection', q.sortDirection);
	if (q.limit !== undefined) params.set('limit', String(q.limit));
	if (q.offset !== undefined) params.set('offset', String(q.offset));
	if (q.priceDate) params.set('priceDate', q.priceDate);
	const s = params.toString();
	return s ? `?${s}` : '';
}

export async function listProducts(
	query: ListProductsQuery = {}
): Promise<ListResponse<ProductResponse>> {
	return apiClient.get<ListResponse<ProductResponse>>(
		`/api/v1/products${buildQueryString(query)}`
	);
}

/**
 * Lit un article (archivé compris). `priceDate` (`AAAA-MM-JJ`) : la date à laquelle `unitPrice`
 * est lu ; absent, le serveur prend le jour de Zurich.
 *
 * `call` (Story 70-1b-3) : les options d'appel du client API ; le bouton « Prix du catalogue à cette
 * date » lit sans relance (`{ retry: false }`) pour ne pas figer le formulaire pendant les rejeux
 * d'un GET. Transmis **seulement s'il est défini** : sans lui, `apiClient.get` reste appelé à un seul
 * argument, comme pour les autres appelants.
 */
export async function getProduct(
	id: number,
	priceDate?: string,
	call?: CallOptions
): Promise<ProductResponse> {
	const qs = priceDate ? `?priceDate=${encodeURIComponent(priceDate)}` : '';
	const url = `/api/v1/products/${id}${qs}`;
	return call ? apiClient.get<ProductResponse>(url, call) : apiClient.get<ProductResponse>(url);
}

/** L'historique des prix d'un article, par date croissante. */
export async function listProductPrices(id: number): Promise<ProductPriceEntry[]> {
	return apiClient.get<ProductPriceEntry[]>(`/api/v1/products/${id}/prices`);
}

/** Ajoute un prix daté ; rend l'article (nouvelle `version`, prix du jour). */
export async function addProductPrice(
	id: number,
	req: AddProductPriceRequest
): Promise<ProductResponse> {
	return apiClient.post<ProductResponse>(`/api/v1/products/${id}/prices`, req);
}

/** Retire une entrée de l'historique (administrateur) ; rend l'article. */
export async function removeProductPrice(
	id: number,
	priceId: number,
	version: number
): Promise<ProductResponse> {
	return apiClient.delete<ProductResponse>(
		`/api/v1/products/${id}/prices/${priceId}?version=${version}`
	);
}

/** Remplace le montant du prix daté d'aujourd'hui ; rend l'article. */
export async function replaceProductPrice(
	id: number,
	priceId: number,
	req: ReplaceProductPriceRequest
): Promise<ProductResponse> {
	return apiClient.put<ProductResponse>(`/api/v1/products/${id}/prices/${priceId}`, req);
}

/** Les types d'article et le taux de TVA que le serveur propose pour chacun. */
export async function listProductTypes(): Promise<ProductTypeInfo[]> {
	return apiClient.get<ProductTypeInfo[]>('/api/v1/product-types');
}

export async function createProduct(req: CreateProductRequest): Promise<ProductResponse> {
	return apiClient.post<ProductResponse>('/api/v1/products', req);
}

export async function updateProduct(
	id: number,
	req: UpdateProductRequest
): Promise<ProductResponse> {
	return apiClient.put<ProductResponse>(`/api/v1/products/${id}`, req);
}

export async function archiveProduct(
	id: number,
	req: ArchiveProductRequest
): Promise<ProductResponse> {
	return apiClient.put<ProductResponse>(`/api/v1/products/${id}/archive`, req);
}
