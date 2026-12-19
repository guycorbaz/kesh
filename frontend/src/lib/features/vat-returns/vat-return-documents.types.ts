/**
 * Story 84-6b (AC-3, AC-9) — les types des pièces d'un décompte de TVA déposé, tels que les routes
 * de 84-6a les rendent (`/api/v1/vat-returns/{id}/documents`, arbitrage A6 : le `POST` enveloppe la
 * pièce sous `document`, le `GET` rend un tableau nu).
 */

/** Le genre d'une pièce : le XML envoyé, le PDF rendu par le portail, toute autre pièce. */
export type VatReturnDocumentKind = 'xml_sent' | 'portal_pdf' | 'other';

/** Une pièce d'un dépôt (`VatReturnDocument`, 84-6a AC-9) ; jamais de chemin de stockage. */
export interface VatReturnDocument {
	id: number;
	kind: VatReturnDocumentKind | string;
	/** Nom d'origine, pour l'affichage et le téléchargement seulement. */
	originalFilename: string;
	/** Type détecté au contenu par le serveur. */
	mimeType: string;
	sizeBytes: number;
	sha256: string;
	/** Instant d'ajout (UTC, sans décalage). */
	uploadedAt: string;
	uploadedBy: { id: number; username: string | null };
	/** Pour un `xml_sent` : son empreinte est-elle celle du XML de l'instantané ? `null` sinon. */
	xmlMatchesSnapshot: boolean | null;
}

/** Un avertissement de la réponse d'un ajout : signalé, jamais refusé. */
export interface VatReturnWarning {
	code: string;
	/** Message traduit par le serveur, repli de l'écran pour un code inconnu. */
	message: string;
	details?: Record<string, unknown>;
}

/** La réponse du `POST …/documents` : `201`, ou `200` pour une pièce déjà jointe. */
export interface AddVatReturnDocumentResponse {
	document: VatReturnDocument;
	duplicate: boolean;
	xmlMatchesSnapshot: boolean | null;
	warnings: VatReturnWarning[];
}
