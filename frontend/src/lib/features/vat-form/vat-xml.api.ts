/**
 * Story 83-5b (AC-13) — le fichier XML du décompte pour le portail de l'AFC (eCH-0217).
 *
 * `GET /api/v1/vat-periods/{year}/{period}/xml?submissionType=1|2` : le corps est le fichier,
 * enregistré sous le nom que donne le serveur ; son compte rendu voyage dans l'en-tête
 * `Kesh-Vat-Xml-Report` (JSON encodé en pourcent). L'appel passe `{ retry: false }` : un `GET`
 * est sinon rejoué sur une coupure, et chaque succès écrit une trace.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';

const BASE = '/api/v1/vat-periods';

/** L'en-tête du compte rendu. */
export const VAT_XML_REPORT_HEADER = 'Kesh-Vat-Xml-Report';

/** Repli du nom de fichier si l'en-tête manque. */
export const VAT_XML_FALLBACK_FILENAME = 'kesh-vat-form.xml';

/** Le code de l'écart entre le 500 du grand livre et celui du fichier : affiché en tête. */
export const VAT_XML_PAYABLE_DIFFERS = 'VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER';

/** Une constatation du compte rendu ou d'un refus (message rendu par le serveur). */
export interface VatXmlFinding {
	code: string;
	/** Omis par le serveur quand le compte rendu dépasse sa borne. */
	message?: string;
	params: Record<string, string>;
}

/** Le compte rendu d'un téléchargement réussi. */
export interface VatXmlReport {
	submissionType: number;
	rounding: string;
	payableTax: string;
	ledgerPayable: string;
	warnings: VatXmlFinding[];
	notices: VatXmlFinding[];
	formWarnings: Record<string, number>;
	/**
	 * Story 84-3b (AC-6, D-7) — rendu par le XML d'un **décompte** (84-3a C-3a-17) : `false` quand le
	 * fichier relu n'a plus l'empreinte du dépôt, `null` pour un brouillon ; absent pour le XML du
	 * formulaire (le décodage tolère les champs inconnus).
	 */
	matchesFiledSha256?: boolean | null;
}

/** Décode la valeur de l'en-tête ; `null` si elle manque ou est illisible. */
export function decodeVatXmlReport(raw: string | null): VatXmlReport | null {
	if (!raw) return null;
	try {
		const v = JSON.parse(decodeURIComponent(raw)) as VatXmlReport;
		return v && Array.isArray(v.warnings) && Array.isArray(v.notices) ? v : null;
	} catch {
		return null;
	}
}

/** L'adresse du fichier XML d'une période. */
export function vatXmlUrl(year: number, period: number, corrective: boolean, acknowledgeLinesNotCounted = false): string {
	const accuse = acknowledgeLinesNotCounted ? '&acknowledgeLinesNotCounted=true' : '';
	return `${BASE}/${year}/${period}/xml?submissionType=${corrective ? 2 : 1}${accuse}`;
}

/**
 * Télécharge le fichier XML sous le nom du serveur ; rend son compte rendu. Story 86-9 (revue Pt2p2, L1) :
 * `acknowledgeLinesNotCounted` confirme les lignes que Kesh ne compte pas (`409 VAT_RETURN_LINES_NOT_COUNTED`).
 */
export async function downloadVatXml(
	year: number,
	period: number,
	corrective: boolean,
	acknowledgeLinesNotCounted = false,
): Promise<VatXmlReport | null> {
	const response = await apiClient.getBlob(vatXmlUrl(year, period, corrective, acknowledgeLinesNotCounted), { retry: false });
	const blob = await response.blob();
	const filename =
		parseContentDispositionFilename(response.headers.get('Content-Disposition')) ?? VAT_XML_FALLBACK_FILENAME;
	triggerDownload(blob, filename);
	return decodeVatXmlReport(response.headers.get(VAT_XML_REPORT_HEADER));
}
