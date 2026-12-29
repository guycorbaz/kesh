/**
 * Le message d'un refus de téléchargement de PDF — facture ou avoir.
 *
 * Partagé par les deux fiches (`invoices/[id]`, `credit-notes/[id]`), qui
 * portaient chacune leur table : la même correction devait y être faite deux
 * fois (Story 25-6-b, revue P2).
 */
import { isApiError } from '$lib/shared/utils/api-client';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/**
 * Codes de refus → clé FTL. Explicite et non construite depuis `err.code`,
 * pour qu'un code inconnu du backend ne fabrique pas une clé inexistante — le
 * mismatch serait silencieux.
 */
const PDF_ERROR_KEYS: Record<string, string> = {
	INVOICE_NOT_VALIDATED: 'invoice-pdf-error-invoice-not-validated',
	INVOICE_NOT_PDF_READY: 'invoice-pdf-error-invoice-not-pdf-ready',
	// Story 16-3a (#151) — sans cette entrée, le message retombe sur le
	// générique et l'utilisateur ne sait pas QUOI raccourcir.
	INVOICE_PDF_HEADER_OVERFLOW: 'error-invoice-pdf-header-overflow',
	PDF_GENERATION_FAILED: 'invoice-pdf-error-pdf-generation-failed',
	NOT_FOUND: 'invoice-pdf-error-not-found',
	// Story 25-6-b (#387) — le PDF figé.
	INVOICE_CHANGED: 'error-invoice-changed',
	INVOICE_CANCELLED: 'error-invoice-cancelled',
};

/**
 * ⛔ Codes dont **le message du serveur est repris tel quel** : c'est la règle de ces codes.
 * `INVOICE_PDF_GONE` porte une variable (`{ $sha256 }`), que le catalogue servi au frontend,
 * résolu SANS arguments, rendrait brute ; le serveur la résout dans la même langue
 * d'installation. `INVOICE_TOO_MANY_LINES_FOR_PDF` — le refus du rendu d'une ligne plus
 * haute qu'une page (fix-1374) — n'a plus de variable : sa phrase est neutre ; il reste ici
 * parce que la règle est de reprendre le message du serveur, et non parce qu'il en aurait
 * besoin. Ce module ne traite que les refus de téléchargement, jamais le message de la
 * validation.
 */
const SERVER_RESOLVED_CODES = new Set([
	'INVOICE_TOO_MANY_LINES_FOR_PDF',
	'INVOICE_PDF_GONE',
	// Story 115-2b (#1609) — la facture émise hors de Kesh n'a pas (ou plus) son original.
	'INVOICE_ORIGINAL_PDF_MISSING',
]);

/**
 * Le texte à afficher pour un échec de téléchargement de PDF.
 *
 * `generic` (Story 74-5, #1725) : le texte de repli, **déjà résolu** par l'appelant (un appel littéral, que
 * les gardes i18n relèvent), pour une erreur sans message propre — code inconnu, ou erreur qui n'est pas
 * de l'API. Sans lui, « Erreur lors du téléchargement du PDF » (les fiches facture et avoir, qui
 * téléchargent) ; la visionneuse des justificatifs, qui affiche, passe le sien. Les codes nommés gardent
 * leur message.
 */
export function pdfErrorMessage(err: unknown, generic?: string): string {
	if (!isApiError(err)) {
		return generic ?? i18nMsg('invoice-pdf-error-generic', 'Erreur lors du téléchargement du PDF');
	}
	if (SERVER_RESOLVED_CODES.has(err.code)) return err.message;
	// Story 35-2a (#955, D1) — le refus « pas prête » est résolu par le serveur,
	// dans la langue de l'installation : il nomme le champ et le caractère à
	// corriger, ce que la phrase fixe taisait. Un message vide ou blanc (que
	// `parseErrorResponse` ne remplace pas) retombe sur la clé fixe.
	if (err.code === 'INVOICE_NOT_PDF_READY' && err.message.trim() !== '') return err.message;
	const key = PDF_ERROR_KEYS[err.code];
	if (key === undefined && generic !== undefined) return generic;
	return i18nMsg(key ?? 'invoice-pdf-error-generic', err.message);
}
