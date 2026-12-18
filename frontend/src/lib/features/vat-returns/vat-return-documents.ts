/**
 * Story 84-6b (AC-3, AC-7, AC-8, AC-9) — les règles pures des pièces d'un dépôt : la borne de
 * taille (égale à celle du serveur, gardée par `vat-return-documents.test.ts`), le délai de l'envoi,
 * le genre présélectionné, l'aide `accept` et les libellés des genres et des avertissements.
 *
 * L'écran ne contrôle que le vide et la taille ; le type se juge au contenu, par le serveur
 * (C-6b-3).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { VatReturnDocument, VatReturnDocumentKind, VatReturnWarning } from './vat-return-documents.types';

/**
 * Taille maximale d'une pièce : 10 Mio, comme `VAT_DOCUMENT_MAX_BYTES` de
 * `crates/kesh-api/src/routes/vat_return_documents.rs` (84-6a).
 */
export const VAT_DOCUMENT_MAX_BYTES = 10 * 1024 * 1024;

/** Délai de l'envoi d'une pièce : cinq minutes (C-6b-9). */
export const VAT_DOCUMENT_UPLOAD_TIMEOUT_MS = 5 * 60_000;

/** Les genres, dans l'ordre de la présélection (C-6b-6). */
export const VAT_RETURN_DOCUMENT_KINDS: readonly VatReturnDocumentKind[] = ['xml_sent', 'portal_pdf', 'other'];

/**
 * Genre → `[suffixe de clé, repli français]` (`vat-returns-documents-kind-<suffixe>`).
 * ⚠️ Exportée pour être lue par `i18n-keys.test.ts` (`MOTIFS_DYNAMIQUES`).
 */
export const VAT_RETURN_DOCUMENT_KIND_LABELS: Record<VatReturnDocumentKind, [string, string]> = {
	xml_sent: ['xml-sent', 'XML envoyé'],
	portal_pdf: ['portal-pdf', 'PDF du portail'],
	other: ['other', 'Autre pièce'],
};

/** Le libellé d'un genre ; le genre brut s'il est inconnu. */
export function vatReturnDocumentKindLabel(kind: string): string {
	const entry = VAT_RETURN_DOCUMENT_KIND_LABELS[kind as VatReturnDocumentKind];
	if (!entry) return kind;
	return i18nMsg(`vat-returns-documents-kind-${entry[0]}`, entry[1]);
}

/**
 * Code d'avertissement du serveur (84-6a) → `[suffixe de clé, repli français]`
 * (`vat-returns-documents-<suffixe>`).
 * ⚠️ Exportée pour être lue par `i18n-keys.test.ts` (`MOTIFS_DYNAMIQUES`).
 */
export const VAT_DOCUMENT_WARNING_LABELS: Record<string, [string, string]> = {
	VAT_DOCUMENT_ALREADY_ATTACHED: ['already-attached', 'Ce fichier était déjà joint comme { $existing } : il y reste sous ce genre.'],
	VAT_XML_SENT_DIFFERS: [
		'xml-differs',
		'Ce XML n’est pas celui que Kesh a figé au dépôt : vérifiez que c’est bien le fichier envoyé.',
	],
};

/** Le texte d'un avertissement : celui de l'écran pour un code connu, le message du serveur sinon. */
export function vatDocumentWarningLabel(w: VatReturnWarning): string {
	const entry = VAT_DOCUMENT_WARNING_LABELS[w.code];
	if (!entry) return w.message;
	const existingKind = w.details?.existingKind;
	// Revue de code P1 (L5) : sans le genre existant, la phrase de l'écran serait trouée ; le
	// message du serveur la remplace.
	if (w.code === 'VAT_DOCUMENT_ALREADY_ATTACHED' && typeof existingKind !== 'string') return w.message;
	const existing = typeof existingKind === 'string' ? vatReturnDocumentKindLabel(existingKind) : '';
	return i18nMsg(`vat-returns-documents-${entry[0]}`, entry[1], { existing });
}

/** Le verdict de l'écran sur un fichier choisi, avant tout envoi (AC-8). */
export type DocumentFileCheck = 'ok' | 'empty' | 'tooLarge';

/** Vide ou plus grand que la borne : refusé par l'écran ; exactement la borne : envoyé. */
export function checkDocumentFile(file: { size: number }): DocumentFileCheck {
	if (file.size === 0) return 'empty';
	if (file.size > VAT_DOCUMENT_MAX_BYTES) return 'tooLarge';
	return 'ok';
}

/**
 * Le genre présélectionné (AC-7, C-6b-6) : aucun sans pièce ; sinon le premier genre que le décompte
 * n'a pas encore, dans l'ordre XML, PDF, autre — « autre » quand les trois sont là.
 */
export function defaultKind(documents: readonly Pick<VatReturnDocument, 'kind'>[]): VatReturnDocumentKind | null {
	if (documents.length === 0) return null;
	const presents = new Set(documents.map((d) => d.kind));
	return VAT_RETURN_DOCUMENT_KINDS.find((k) => !presents.has(k)) ?? 'other';
}

/** L'aide `accept` du sélecteur de fichier selon le genre (une aide, non un contrôle). */
export function acceptFor(kind: VatReturnDocumentKind | null): string {
	if (kind === 'xml_sent') return '.xml,application/xml,text/xml';
	if (kind === 'portal_pdf') return '.pdf,application/pdf';
	return '.pdf,.png,.jpg,.jpeg,.xml';
}
