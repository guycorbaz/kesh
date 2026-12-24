/**
 * Types DTO des avoirs (notes de crédit) — Story 12.1.
 * Miroir camelCase des réponses backend (kesh-api routes/credit_notes.rs).
 */

import type { InvoiceLineType } from '$lib/features/invoices/invoices.types';
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';

export type CreditNoteStatus = 'draft' | 'issued' | 'cancelled';

export interface CreditNoteLineResponse {
	position: number;
	/**
	 * Type de la ligne, recopié de la ligne de facture (Story 49-1a ; lu par
	 * l'écran depuis la Story 49-1c, D6). Optionnel ici : **absent vaut
	 * `priced`**, comme pour une ligne de facture.
	 */
	lineType?: InvoiceLineType;
	description: string;
	quantity: string;
	unitPrice: string;
	vatRate: string;
	lineTotal: string;
	/**
	 * Compte de produit extourné par cette ligne d'avoir (Story 16-1a D5).
	 *
	 * **Lecture seule** : recopié depuis la ligne de facture au moment de
	 * l'émission, jamais choisi par le client — `CreateCreditNoteRequest` ne le
	 * porte pas.
	 *
	 * `null` quand la ligne de facture d'origine l'était elle-même. Depuis le
	 * backfill de 16-1a-bis, ce cas se limite aux pièces dont l'écriture a été
	 * retouchée à la main. ⚠️ Ne PAS afficher « (défaut) » sur un avoir : aucun
	 * repli n'aura lieu, l'écriture est déjà passée — afficher un tiret.
	 */
	revenueAccountId: number | null;
	/**
	 * Story 85-5 (AC-10 c) — le code TVA recopié de la ligne de facture (lecture seule), `null`
	 * sans code. Optionnel : absent d'un serveur antérieur.
	 */
	vatCodeId?: number | null;
	/** Story 85-5 (AC-10 c) — le type du prix recopié (`net`). */
	priceType?: string;
}

export interface CreditNoteResponse {
	id: number;
	contactId: number;
	invoiceId: number;
	creditNoteNumber: string | null;
	status: CreditNoteStatus;
	date: string;
	/** HT (Σ des lignes). */
	totalAmount: string;
	/** Total TVA comprise, arrondi recopié de la facture compris (Story 90-1, #1874). */
	totalTtc: string;
	journalEntryId: number | null;
	version: number;
	createdAt: string;
	lines: CreditNoteLineResponse[];
	/**
	 * Story 85-5 (AC-1) — les avertissements de la création (réponse du `POST` seule), `[]` si
	 * rien ; absents du `GET`.
	 */
	warnings?: DocumentWarning[];
}

export interface CreditNoteListItemResponse {
	id: number;
	contactId: number;
	invoiceId: number;
	creditNoteNumber: string | null;
	status: CreditNoteStatus;
	date: string;
	/** HT (Σ des lignes). */
	totalAmount: string;
	/** Total TVA comprise, arrondi recopié compris — la colonne de la liste (Story 90-1). */
	totalTtc: string;
}

export interface CreateCreditNoteRequest {
	invoiceId: number;
	date: string;
}

export interface ListCreditNotesQuery {
	limit?: number;
	offset?: number;
}

export interface ListResponse<T> {
	items: T[];
	total: number;
	offset: number;
	limit: number;
}
