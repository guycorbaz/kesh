/**
 * Story 84-6b (AC-2, AC-6, AC-9) — client des pièces d'un décompte de TVA déposé (routes de 84-6a).
 *
 * Le seul appel qui écrit est l'ajout d'une pièce, envoyé **sans rejeu** et avec un délai de cinq
 * minutes (C-6b-9) : un envoi de 10 Mio sur une ligne lente dépasse les 30 s par défaut alors que le
 * serveur peut l'écrire. Aucune route de suppression n'existe (C-6a-4) et aucune n'est appelée ici.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';
import { VAT_DOCUMENT_UPLOAD_TIMEOUT_MS } from './vat-return-documents';
import type {
	AddVatReturnDocumentResponse,
	VatReturnDocument,
	VatReturnDocumentKind,
} from './vat-return-documents.types';

/** L'adresse des pièces d'un décompte. */
function documentsUrl(returnId: number): string {
	return `/api/v1/vat-returns/${returnId}/documents`;
}

/** Les pièces d'un décompte, dans l'ordre du serveur (`uploadedAt`, puis `id`). */
export function listVatReturnDocuments(returnId: number): Promise<VatReturnDocument[]> {
	return apiClient.get<VatReturnDocument[]>(documentsUrl(returnId));
}

/**
 * Joint une pièce : `FormData` à deux champs, `kind` et `file` (nom d'origine conservé), rien
 * d'autre. Rejette l'`ApiError` du serveur ; une issue inconnue (délai, coupure, 5xx) se reconnaît
 * par `isSettlementOutcomeUnknown`.
 */
export function addVatReturnDocument(
	returnId: number,
	kind: VatReturnDocumentKind,
	file: File,
): Promise<AddVatReturnDocumentResponse> {
	const form = new FormData();
	form.append('kind', kind);
	form.append('file', file, file.name);
	return apiClient.postFormData<AddVatReturnDocumentResponse>(documentsUrl(returnId), form, {
		retry: false,
		timeoutMs: VAT_DOCUMENT_UPLOAD_TIMEOUT_MS,
	});
}

/**
 * Télécharge une pièce et la remet au navigateur, sous le nom de l'en-tête `Content-Disposition`
 * et, à défaut, sous son nom d'origine. Rejette l'`ApiError` du serveur
 * (`410 VAT_RETURN_DOCUMENT_GONE`, `404 VAT_RETURN_DOCUMENT_NOT_FOUND`).
 */
export async function downloadVatReturnDocument(returnId: number, doc: VatReturnDocument): Promise<void> {
	const res = await apiClient.getBlob(`${documentsUrl(returnId)}/${doc.id}`);
	const blob = await res.blob();
	const filename = parseContentDispositionFilename(res.headers.get('Content-Disposition')) ?? doc.originalFilename;
	triggerDownload(blob, filename);
}
