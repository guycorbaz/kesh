/**
 * Story 41-5 (#235) — client des pièces jointes à une écriture (routes de la 41-4a).
 *
 * L'envoi se fait **sans rejeu** et avec un délai de cinq minutes : 10 Mio sur une ligne lente dépassent
 * les 30 s par défaut alors que le serveur peut les écrire. Renvoyer le même fichier à la même écriture
 * est sans danger : le serveur rend la pièce existante (`duplicate: true`).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';

/** La taille maximale d'une pièce, celle du serveur : 10 Mio, bornes comprises. */
export const ENTRY_PIECE_MAX_BYTES = 10 * 1024 * 1024;

/** Le délai d'un envoi : cinq minutes. */
export const ENTRY_PIECE_UPLOAD_TIMEOUT_MS = 5 * 60_000;

/** Ce que portait l'écriture disparue d'une pièce à rattacher. */
export interface FormerEntry {
	number: number;
	/** `AAAA-MM-JJ`. */
	date: string;
	description: string;
}

/** Une pièce : jointe à une écriture (`journalEntryId`), ou à rattacher (`formerEntry`). */
export interface EntryPiece {
	id: number;
	journalEntryId: number | null;
	fileName: string;
	sizeBytes: number;
	contentType: string;
	sha256: string;
	uploadedAt: string;
	formerEntry: FormerEntry | null;
}

/** La réponse d'un envoi ou d'un rattachement ; `duplicate` : l'écriture portait déjà ce contenu. */
export interface EntryPieceResponse {
	document: EntryPiece;
	duplicate: boolean;
}

const PIECES_URL = '/api/v1/journal-entry-documents';

/** Joint un fichier à l'écriture `entryId`. Rejette l'`ApiError` du serveur. */
export function addEntryPiece(entryId: number, file: File): Promise<EntryPieceResponse> {
	const form = new FormData();
	form.append('file', file, file.name);
	return apiClient.postFormData<EntryPieceResponse>(`/api/v1/journal-entries/${entryId}/documents`, form, {
		retry: false,
		timeoutMs: ENTRY_PIECE_UPLOAD_TIMEOUT_MS,
	});
}

/** Les pièces à rattacher : celles dont l'écriture a disparu, par identifiant. */
export function listUnattachedPieces(): Promise<EntryPiece[]> {
	return apiClient.get<EntryPiece[]>(PIECES_URL);
}

/** Les octets d'une pièce, attachée ou à rattacher. */
export async function fetchEntryPiece(id: number): Promise<Blob> {
	const res = await apiClient.getBlob(`${PIECES_URL}/${id}`);
	return res.blob();
}

/** Télécharge une pièce sous le nom que rend le serveur, à défaut son nom d'origine. */
export async function downloadEntryPiece(piece: Pick<EntryPiece, 'id' | 'fileName'>): Promise<void> {
	const res = await apiClient.getBlob(`${PIECES_URL}/${piece.id}`);
	const blob = await res.blob();
	triggerDownload(blob, parseContentDispositionFilename(res.headers.get('Content-Disposition')) ?? piece.fileName);
}

/** Rattache une pièce à l'écriture `journalEntryId`. */
export function attachEntryPiece(id: number, journalEntryId: number): Promise<EntryPieceResponse> {
	return apiClient.post<EntryPieceResponse>(`${PIECES_URL}/${id}/attach`, { journalEntryId });
}

/** Efface une pièce de Kesh ; son fichier reste sur le disque du serveur. */
export function deleteEntryPiece(id: number): Promise<void> {
	return apiClient.delete(`${PIECES_URL}/${id}`);
}
