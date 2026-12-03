/**
 * Client API typé pour l'import de factures fournisseurs depuis un dossier — Story 12.5d (#194).
 *
 * Consomme les 6 endpoints livrés par 12-5c, plus `supplier-candidates` (Story 30-2b)
 * et le rattachement / détachement d'un document (Story 30-2c) — aucune logique
 * transactionnelle ici.
 * Les downloads utilisent le **Pattern A** (`apiClient.getBlob` → blob → ancre
 * éphémère) qui gère le 401-refresh (cookie httpOnly), contrairement à une ancre
 * `<a download>` directe.
 */

import { apiClient, type CallOptions } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename } from '$lib/features/export/exports.api';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';
import type {
	CreateSupplierInvoiceRequest,
	SupplierInvoiceResponse,
} from '$lib/features/supplier-invoices/supplier-invoices.types';
import type {
	CompleteImportResponse,
	ImportedStatus,
	ImportedSupplierInvoice,
	InboxImportReport,
} from './imported-supplier-invoices.types';

/**
 * Délai de l'écran pour un import du dossier (Story v017-5, #854, C-v017-5-14) : cinq
 * minutes, aligné sur `proxy_read_timeout 300s` du proxy nginx documenté au manuel
 * d'administration. L'import traite tout le dossier en une seule requête, et un document
 * scanné sans QR-facture lisible coûte deux rendus par page : le délai par défaut du
 * client (30 s) abandonnerait un import qui se poursuit côté serveur.
 */
export const INBOX_IMPORT_TIMEOUT_MS = 300_000;

/**
 * Déclenche un run d'import du dossier inbox. HTTP 200 `{accepted, failed, skipped, truncatedAt,
 * warnings}` (Story 34-9) ; 409 si
 * déjà en cours. Délai de cinq minutes, aucun rejeu : un import abandonné s'arrête au fichier en
 * cours, et le relancer aussitôt pourrait trouver son verrou pas encore rendu.
 */
export async function triggerInboxImport(): Promise<InboxImportReport> {
	return apiClient.post(
		'/api/v1/inbox-import',
		{},
		{ timeoutMs: INBOX_IMPORT_TIMEOUT_MS, retry: false },
	);
}

/**
 * Liste les factures importées filtrées par statut (status obligatoire côté API).
 * Story 48-12b (D2) — `call` : la relecture d'une complétion passe `{ retry: false }`.
 */
export async function listImported(
	status: ImportedStatus,
	call?: CallOptions,
): Promise<ImportedSupplierInvoice[]> {
	return apiClient.get(
		`/api/v1/imported-supplier-invoices?status=${encodeURIComponent(status)}`,
		call,
	);
}

/**
 * Lit UN document par identifiant (Story 73-1b, #1404) — même forme qu'un élément de
 * la liste. `404 IMPORTED_INVOICE_NOT_FOUND` pour un identifiant inconnu **ou d'une
 * autre société** (indistinguables, voulu). Toute erreur se propage : l'appelant juge.
 * `call` : la relecture d'une complétion passe `{ retry: false }`.
 */
export async function getImported(
	id: number,
	call?: CallOptions,
): Promise<ImportedSupplierInvoice> {
	return apiClient.get(`/api/v1/imported-supplier-invoices/${id}`, call);
}

/**
 * Crée la facture d'un document à traiter (atomique DC6). Story 30-2b (AC13) : le corps
 * est celui de `POST /supplier-invoices` ; avec QR, sans coordonnées de paiement.
 */
export async function completeImport(
	id: number,
	req: CreateSupplierInvoiceRequest,
): Promise<CompleteImportResponse> {
	return apiClient.post(`/api/v1/imported-supplier-invoices/${id}/complete`, req);
}

/**
 * Fournisseurs proposés par l'IBAN du document (Story 30-2b, AC14) : ceux dont une
 * facture passée porte cet IBAN, trois au plus. Liste vide pour un document sans QR.
 * L'IBAN est lu par le serveur sur le document — il ne passe pas dans l'URL.
 */
export async function getSupplierCandidates(id: number): Promise<{ candidates: ContactResponse[] }> {
	return apiClient.get(`/api/v1/imported-supplier-invoices/${id}/supplier-candidates`);
}

/** Écarte une facture importée (to_complete → discarded). 204 No Content. */
export async function discardImport(id: number): Promise<void> {
	return apiClient.post(`/api/v1/imported-supplier-invoices/${id}/discard`, {});
}

/**
 * Lit le document d'une importée en `Blob` (Story 30-2a, aperçu). Même chemin que le
 * téléchargement — `apiClient.getBlob`, qui gère le 401-refresh —, sans l'enregistrer :
 * l'aperçu en fait une URL `blob:` (C-30-2-6). Le type du blob vient du `Content-Type`
 * de la réponse, lui-même dérivé de l'extension à l'import, jamais du contenu.
 */
export async function fetchImportedSourceDocument(id: number): Promise<Blob> {
	const response = await apiClient.getBlob(
		`/api/v1/imported-supplier-invoices/${id}/source-document`,
	);
	return response.blob();
}

/** Télécharge le justificatif d'une importée (avant complétion). Pattern A (gère 401-refresh). */
export async function downloadImportedSourceDocument(id: number): Promise<void> {
	const response = await apiClient.getBlob(
		`/api/v1/imported-supplier-invoices/${id}/source-document`,
	);
	await saveBlobResponse(response, `justificatif-import-${id}`);
}

/** Télécharge le document d'une facture fournisseur. */
export async function downloadSupplierInvoiceSourceDocument(id: number): Promise<void> {
	const response = await apiClient.getBlob(`/api/v1/supplier-invoices/${id}/source-document`);
	await saveBlobResponse(response, `justificatif-${id}`);
}

/**
 * Lit le document d'une facture fournisseur en `Blob`, pour l'aperçu de la fiche et
 * du détail de l'écriture (Story 30-2c, AC18, AC21). Lecture ouverte à tout rôle
 * authentifié (AC22).
 */
export async function fetchSupplierInvoiceSourceDocument(id: number): Promise<Blob> {
	const response = await apiClient.getBlob(`/api/v1/supplier-invoices/${id}/source-document`);
	return response.blob();
}

/**
 * Joint le document à traiter `importedSupplierInvoiceId` à la facture `invoiceId`
 * (Story 30-2c, AC19, Comptable+). Rend la facture telle que le geste l'a écrite
 * (Story 34-8), `sourceDocument` calculé.
 * Refus : `404 IMPORTED_INVOICE_NOT_FOUND`, `404 NOT_FOUND`,
 * `409 IMPORT_NOT_PENDING_COMPLETION`, `409 SOURCE_DOCUMENT_ALREADY_ATTACHED`.
 */
export async function attachSourceDocument(
	invoiceId: number,
	importedSupplierInvoiceId: number,
): Promise<SupplierInvoiceResponse> {
	return apiClient.post(`/api/v1/supplier-invoices/${invoiceId}/source-document`, {
		importedSupplierInvoiceId,
	});
}

/**
 * Détache le document de la facture (Story 30-2c, AC24, Comptable+) : il revient dans
 * « Documents à traiter ». Rend la facture telle que le geste l'a laissée,
 * `sourceDocument: null`.
 */
export async function detachSourceDocument(invoiceId: number): Promise<SupplierInvoiceResponse> {
	return apiClient.delete<SupplierInvoiceResponse>(
		`/api/v1/supplier-invoices/${invoiceId}/source-document`,
	);
}

/** Lit le blob + filename du header `Content-Disposition` et déclenche le download. */
async function saveBlobResponse(response: Response, fallbackBase: string): Promise<void> {
	const blob = await response.blob();
	const filename =
		parseContentDispositionFilename(response.headers.get('Content-Disposition')) ?? fallbackBase;
	triggerDownload(blob, filename);
}

/**
 * Déclenche le download navigateur via une ancre `<a download>` éphémère.
 * Duplication locale (~10 lignes), antérieure au module partagé
 * `lib/shared/utils/download.ts` (Story 25-1c-b1) — sa migration est suivie par
 * l'issue #438. try/finally pour le cleanup même si `a.click()` jette.
 */
function triggerDownload(blob: Blob, filename: string): void {
	const objectUrl = URL.createObjectURL(blob);
	const a = document.createElement('a');
	a.href = objectUrl;
	a.download = filename;
	try {
		document.body.appendChild(a);
		a.click();
	} finally {
		if (a.parentNode) a.parentNode.removeChild(a);
		URL.revokeObjectURL(objectUrl);
	}
}
