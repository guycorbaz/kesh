/**
 * Types TS miroir des DTOs API pour le catalogue produits (Story 4.2).
 *
 * Shape identique au backend `crates/kesh-api/src/routes/products.rs`
 * (serde `rename_all = "camelCase"`). Les montants décimaux (`unitPrice`,
 * `vatRate`) sont transportés en **string** grâce à la feature `serde-str`
 * de `rust_decimal` — ne pas convertir en `number` côté frontend (perte
 * de précision au-delà de `Number.MAX_SAFE_INTEGER`).
 */

import type { TypeDePrix } from './price-type';
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';

export type ProductSortBy ='Name' | 'UnitPrice' | 'VatRate' | 'CreatedAt';

export type SortDirection = 'Asc' | 'Desc';

export interface ProductResponse {
	id: number;
	companyId: number;
	name: string;
	description: string | null;
	/** Montant en string décimal (ex: `"1500.0000"`). Formater via `formatPrice`. */
	unitPrice: string;
	/** Pourcentage en string décimal (ex: `"8.10"`). */
	vatRate: string;
	/**
	 * Compte de produit de l'article (Story 16-2a, #144).
	 *
	 * `null` = l'article n'impose rien : la ligne de facture montée depuis lui
	 * reste à `null` et suit le compte de produit par défaut de la société.
	 * Toujours **présent** dans la réponse, jamais omis.
	 */
	defaultRevenueAccountId: number | null;
	/**
	 * Story 85-4b (AC-12) — le code TVA de l'article (85-4a), `null` sans code. Il **propose** le
	 * code d'une ligne de facture (rang « article »), jamais recopié par l'écran.
	 */
	vatCodeId: number | null;
	/** Story 85-4b (AC-12) — le type de prix de l'article (`net` seul servi, C-0-7). */
	priceType: TypeDePrix;
	active: boolean;
	version: number;
	createdAt: string;
	updatedAt: string;
	/**
	 * Story 85-4b (AC-12) — les avertissements de l'écriture (`POST`, `PUT`) : `VAT_RATE_FROM_CODE`,
	 * `VAT_RATE_MISSING_AT_DATE`. Absent d'un `GET`.
	 */
	warnings?: DocumentWarning[];
}

export interface CreateProductRequest {
	name: string;
	description?: string | null;
	/** String décimal. Le backend parse via `Decimal::from_str`. */
	unitPrice: string;
	vatRate: string;
	/**
	 * ⚠️ **Non optionnel — pas de `?`**, contrairement à `description`.
	 *
	 * Le `PUT` est full-replace : omettre la clé **efface** le compte, sans
	 * erreur (décision D5 de 16-2a, CR #278). Rendre le champ obligatoire fait
	 * porter par **le compilateur** l'obligation « toujours envoyé, jamais
	 * omis » — plutôt que par la forme actuelle du code, où un littéral unique
	 * sert création et modification et masquerait un oubli.
	 */
	defaultRevenueAccountId: number | null;
	/**
	 * Story 85-4b (AC-12) — ⚠️ **non optionnel**, sur le modèle de `defaultRevenueAccountId` : le
	 * `PUT` remplace tout, et omettre la clé **efface** le code (85-4a, AC-1).
	 */
	vatCodeId: number | null;
	/** Story 85-4b (AC-12) — le type de prix (`TYPES_DE_PRIX_SERVIS`). */
	priceType: TypeDePrix;
}

export interface UpdateProductRequest {
	name: string;
	description?: string | null;
	unitPrice: string;
	vatRate: string;
	/** Cf. `CreateProductRequest` — non optionnel, et pour la même raison. */
	defaultRevenueAccountId: number | null;
	/** Cf. `CreateProductRequest` — non optionnel (remplacement complet). */
	vatCodeId: number | null;
	priceType: TypeDePrix;
	version: number;
}

export interface ArchiveProductRequest {
	version: number;
}

export interface ListProductsQuery {
	search?: string;
	includeArchived?: boolean;
	sortBy?: ProductSortBy;
	sortDirection?: SortDirection;
	limit?: number;
	offset?: number;
}

/** Enveloppe paginée générique (miroir backend `ListResponse<T>`). */
export interface ListResponse<T> {
	items: T[];
	total: number;
	limit: number;
	offset: number;
}
