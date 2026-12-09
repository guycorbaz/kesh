// Story 9-2b — API frontend pour l'export global ZIP de souveraineté.
//
// Le téléchargement et la lecture du nom de fichier passent par le module
// partagé `lib/shared/utils/download.ts` (#438).

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';

const GLOBAL_EXPORT_URL = '/api/v1/exports/global.zip';
const FALLBACK_FILENAME = 'kesh-export.zip';

/**
 * Télécharge l'export global ZIP via `fetch` + Blob + lien `<a download>` éphémère.
 *
 * Le filename est extrait du header `Content-Disposition` retourné par le
 * backend (Story 9-2b §filename + AC #28) — le frontend ne le calcule pas.
 *
 * `apiClient.getBlob` jette déjà une `ApiError` sur HTTP non-2xx via
 * `parseErrorResponse` (Pass 3 ECH3-M2 — pas de `response.ok` redondant ici).
 * L'exception remonte à `+page.svelte` qui formate l'`errorMsg` (Pass 1 M13).
 *
 * Pass 1 ECH-H2 + AC #25/26 : le caller (`+page.svelte`) gère le flag
 * `exporting` + guard re-entrancy first-line.
 */
export async function downloadGlobalExport(): Promise<void> {
	const response = await apiClient.getBlob(GLOBAL_EXPORT_URL);
	const blob = await response.blob();
	const filename =
		parseContentDispositionFilename(response.headers.get('Content-Disposition')) ??
		FALLBACK_FILENAME;
	triggerDownload(blob, filename);
}
