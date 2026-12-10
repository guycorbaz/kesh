/**
 * Story 83-2b — client API de l'écran *Décompte TVA* (tous rôles).
 *
 * - `GET /api/v1/vat-periods/{year}` : les périodes de l'année (sans trace) ;
 * - `GET /api/v1/vat-periods/{year}/{period}/form` : le formulaire (trace
 *   `report.generated` : l'écran ne le relit qu'au changement de période) ;
 * - `GET …/form/export?format=pdf|csv` : le fichier, enregistré sous le nom que donne
 *   le serveur (`Content-Disposition`), jamais construit ici.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';
import type { VatForm, VatFormExportFormat, VatPeriodsResponse } from './vat-form.types';

const BASE = '/api/v1/vat-periods';

/** Repli du nom de fichier si l'en-tête manque (jamais affiché en temps normal). */
export const VAT_FORM_FALLBACK_FILENAME = 'kesh-vat-form';

/** Les périodes d'une année réglée. */
export function getVatPeriods(year: number): Promise<VatPeriodsResponse> {
	return apiClient.get<VatPeriodsResponse>(`${BASE}/${year}`);
}

/** Le formulaire d'une période. */
export function getVatForm(year: number, period: number): Promise<VatForm> {
	return apiClient.get<VatForm>(`${BASE}/${year}/${period}/form`);
}

/** Télécharge l'export du formulaire, sous le nom que donne le serveur. */
export async function downloadVatForm(
	year: number,
	period: number,
	format: VatFormExportFormat,
): Promise<void> {
	const response = await apiClient.getBlob(`${BASE}/${year}/${period}/form/export?format=${format}`);
	const blob = await response.blob();
	const filename =
		parseContentDispositionFilename(response.headers.get('Content-Disposition')) ??
		`${VAT_FORM_FALLBACK_FILENAME}.${format}`;
	triggerDownload(blob, filename);
}
