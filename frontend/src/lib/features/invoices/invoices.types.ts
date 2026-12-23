/**
 * Types TS miroir des DTOs API pour les factures brouillon (Story 5.1).
 *
 * Shape identique au backend `crates/kesh-api/src/routes/invoices.rs`
 * (serde `rename_all = "camelCase"`). Montants (`quantity`, `unitPrice`,
 * `vatRate`, `lineTotal`, `totalAmount`) transportés en **string décimale**
 * via `rust_decimal::serde-str`. Ne JAMAIS convertir en `number`.
 */

import type { InvoiceSettlementCancelCode } from './settlement-cancel';

/**
 * Valeurs de tri acceptées par l'API. `TotalTtc` (Story 90-1, #1874) trie sur le
 * total TVA comprise, arrondi compris — ce que montrent la liste et l'Échéancier ;
 * `TotalAmount` (le HT) reste accepté par l'API, mais aucune page ne l'emploie plus.
 */
export type InvoiceSortBy =
	| 'Date'
	| 'DueDate'
	| 'TotalAmount'
	| 'TotalTtc'
	| 'ContactName'
	| 'CreatedAt';
export type SortDirection = 'Asc' | 'Desc';
export type InvoiceStatus = 'draft' | 'validated' | 'cancelled';

/**
 * Type d'une ligne de facture ou d'avoir (Story 49-1a, #1242) : `priced` (ligne
 * chiffrée, la seule forme d'avant la 0.20.0), `comment` (texte seul, ouvert à
 * l'API par la Story 49-1c), `heading` (titre de section, refusé par l'API
 * jusqu'à la Story 49-3). Une ligne non chiffrée porte des valeurs neutres
 * (quantité, prix, taux et total à zéro, aucun compte).
 */
export type InvoiceLineType = 'priced' | 'comment' | 'heading';

export interface InvoiceLineResponse {
	id: number;
	invoiceId: number;
	position: number;
	/**
	 * Type de la ligne (Story 49-1c, D6). L'API le renvoie toujours depuis la
	 * 0.20.0 ; il est **optionnel** ici, et **absent vaut `priced`**
	 * (`estChiffree`, `invoice-line-type.ts`) — la règle des données d'avant la
	 * 0.20.0 et des fixtures de test qui ne le portent pas.
	 */
	lineType?: InvoiceLineType;
	description: string;
	quantity: string;
	unitPrice: string;
	vatRate: string;
	lineTotal: string;
	/**
	 * Compte de produit effectif de la ligne (Story 16-1a, #152 / CR #265).
	 *
	 * `null` = la ligne suit le **compte de produit par défaut de la société**
	 * (réglages de facturation). Ce n'est PAS « aucune imputation » : l'écriture
	 * crédite alors le défaut tel qu'il est au moment de la validation.
	 *
	 * Sur une facture **validée**, la valeur est matérialisée (16-1a D2) : elle
	 * ne bouge plus, même si le défaut société change ensuite. Restent à `null`
	 * les brouillons, et les pièces dont l'écriture a été retouchée à la main
	 * que le backfill de 16-1a-bis refuse délibérément de reprendre.
	 */
	revenueAccountId: number | null;
	createdAt: string;
}

/** Une ligne du récapitulatif TVA par taux (#151). Montants string décimale. */
export interface VatBreakdownLine {
	/** Taux en pourcent (ex. `"8.10"`). */
	ratePercent: string;
	/** Base HT cumulée à ce taux. */
	baseHt: string;
	/** Montant de TVA (arrondi par ligne) cumulé à ce taux. */
	vatAmount: string;
}

export interface InvoiceResponse {
	id: number;
	companyId: number;
	contactId: number;
	invoiceNumber: string | null;
	status: InvoiceStatus;
	date: string;
	dueDate: string | null;
	paymentTerms: string | null;
	totalAmount: string;
	/**
	 * TTC canonique (#246, Story 21-2a) — le montant réellement dû (QR, PDF,
	 * e-mail). `totalAmount` reste le HT comptable. String décimale, jamais
	 * Number (convention en tête de fichier).
	 */
	totalTtc: string;
	/**
	 * Récapitulatif TVA par taux (#151), pour l'affichage « Sous-total HT →
	 * TVA {taux}% → Total TTC ». Vide si aucune ligne taxée. Montants string
	 * décimale (jamais Number).
	 */
	vatBreakdown: VatBreakdownLine[];
	/**
	 * Story 25-4-c4-b (#494) — l'écart d'arrondi à 5 centimes, string décimale.
	 * Figé pour une facture émise (déjà compris dans `totalTtc`) ; pour un
	 * brouillon, un APERÇU (`roundingIsPreview`) que `totalTtc` n'inclut pas.
	 */
	roundingAmount: string;
	roundingIsPreview: boolean;
	journalEntryId: number | null;
	paidAt: string | null;
	/** Dernier envoi par e-mail (Story 20-3b2). `null` = jamais envoyée. */
	emailedAt: string | null;
	/** Destinataire du dernier envoi (snapshot `contacts.email` à l'envoi). */
	emailedTo: string | null;
	/** Projet analytique document-level (Epic 19). `null` = non taguée. */
	projectId: number | null;
	/** Story 21-6a (D10) — rappels suspendus. `null` = rappels actifs. */
	dunningPausedAt: string | null;
	dunningPausedNote: string | null;
	/**
	 * Story 25-6-b (#387) — instant et langue (`FR`/`DE`/`IT`/`EN`) du PDF
	 * émis, figé au premier téléchargement ou envoi. `null` = jamais rendue
	 * depuis sa validation.
	 */
	pdfFrozenAt: string | null;
	pdfLanguage: string | null;
	/** Calculé backend (P6 review pass 2). Source unique de vérité pour le badge « en retard ». */
	isOverdue: boolean;
	/**
	 * Story 24-2 (#371) — ce qui a été réglé, et ce qui reste dû.
	 *
	 * ⚠️ **`null` veut dire « non calculé », jamais « zéro ».** Seule la fiche
	 * facture les renseigne : ailleurs, le backend ne lit pas les règlements, et
	 * rendre `0` affirmerait qu'aucun règlement n'existe. L'absence se lit, le
	 * zéro ment.
	 */
	amountSettled: string | null;
	amountDue: string | null;
	/**
	 * Story 67-1b (#401) — les frais de rappel non encaissés (deux décimales,
	 * `"0.00"` sans rappel), rendus par le **détail** de la facture seulement
	 * (`GET /api/v1/invoices/{id}`) : absents des réponses des gestes. Cumul, par
	 * niveau, des frais du dernier rappel non annulé, moins ce qui est encaissé.
	 * Jamais recalculés côté client ; absents ou `null` valent zéro.
	 */
	unpaidReminderFees?: string | null;
	/**
	 * Story 72-6b — présent dans la **seule** réponse de `POST /invoices/{id}/validate` :
	 * `true` si la validation a coché la case « Client » du contact. Absent ailleurs.
	 */
	contactMarkedClient?: boolean;
	version: number;
	createdAt: string;
	updatedAt: string;
	lines: InvoiceLineResponse[];
}

// Story 5.2 — Configuration facturation
export type JournalCode = 'Achats' | 'Ventes' | 'Banque' | 'Caisse' | 'OD';

export interface InvoiceSettingsResponse {
	companyId: number;
	invoiceNumberFormat: string;
	/** Format du numéro des avoirs (Story 35-1, #932 : lu et affiché à l'écran). */
	creditNoteNumberFormat: string;
	/** Format du numéro interne des factures fournisseur (Story 33-1a, #926). */
	supplierInternalNumberFormat: string;
	defaultReceivableAccountId: number | null;
	defaultRevenueAccountId: number | null;
	defaultVatPayableAccountId: number | null;
	defaultVatRecoverableAccountId: number | null;
	defaultVatDecompteAccountId: number | null;
	/**
	 * Compte créanciers (dette fournisseurs, passif) — crédité par la saisie d'une
	 * facture fournisseur (Story 15-5d, choix C34). `null` : non désigné ; un compte
	 * désigné peut être devenu non imputable depuis, et l'écran le montre en place.
	 */
	defaultPayableAccountId: number | null;
	defaultSalesJournal: JournalCode;
	journalEntryDescriptionTemplate: string;
	/** Compte de différences d'arrondi — charge ou produit (Story 25-4-c3-a1). */
	defaultRoundingAccountId: number | null;
	/** Arrondir à 5 centimes le total des pièces émises (Story 25-4-c4-b). */
	roundTo5Centimes: boolean;
	/** Montant minimum d'une facture, string décimale ; `null` = aucun seuil (Story 25-4-e). */
	minimumInvoiceAmount: string | null;
	/** Comptes des natures d'écart soldé — charge ou produit (Story 25-4-d1). */
	defaultDiscountAccountId: number | null;
	defaultBankFeesAccountId: number | null;
	defaultBadDebtAccountId: number | null;
	/** Écart admis dans un règlement de plusieurs factures, deux décimales (Story 43-7, #823). */
	groupSettlementMaxDifference: string;
	/**
	 * Seuil du compte d'arrondi, deux décimales, `"0.05"` par défaut (Story 101-9a, #2050) : il
	 * choisit le compte que l'écran propose pour l'écart d'un règlement ; le serveur ne le lit pas.
	 */
	differenceRoundingThreshold: string;
	version: number;
}

export interface UpdateInvoiceSettingsRequest {
	invoiceNumberFormat: string;
	/**
	 * Format du numéro des avoirs — l'écran l'envoie depuis la Story 35-1 (#932). Le serveur
	 * accepte une requête qui l'omet et le préserve alors (#216), forme que l'écran ne
	 * produit plus.
	 */
	creditNoteNumberFormat: string;
	supplierInternalNumberFormat: string;
	defaultReceivableAccountId: number | null;
	defaultRevenueAccountId: number | null;
	defaultVatPayableAccountId: number | null;
	defaultVatRecoverableAccountId: number | null;
	defaultVatDecompteAccountId: number | null;
	/**
	 * Compte créanciers (dette fournisseurs, passif) — l'écran l'envoie toujours
	 * (Story 15-5d, choix C34) ; `null` l'efface. Le serveur accepte aussi une
	 * requête qui l'omet et le préserve alors (Story 15-5b, AC19), forme que ce
	 * type ne produit pas.
	 */
	defaultPayableAccountId: number | null;
	defaultSalesJournal: JournalCode;
	journalEntryDescriptionTemplate: string;
	/** Compte de différences d'arrondi — charge ou produit (Story 25-4-c3-a1). */
	defaultRoundingAccountId: number | null;
	/** Arrondir à 5 centimes le total des pièces émises (Story 25-4-c4-b). */
	roundTo5Centimes: boolean;
	/** Montant minimum d'une facture, string décimale ; `null` = aucun seuil (Story 25-4-e). */
	minimumInvoiceAmount: string | null;
	/** Comptes des natures d'écart soldé — charge ou produit (Story 25-4-d1). */
	defaultDiscountAccountId: number | null;
	defaultBankFeesAccountId: number | null;
	defaultBadDebtAccountId: number | null;
	/**
	 * Écart admis dans un règlement de plusieurs factures, de 0 à 100.00 (Story 43-7, #823).
	 * Facultatif : l'écran ne l'envoie que modifié ; absent, le serveur le préserve.
	 */
	groupSettlementMaxDifference?: string;
	/**
	 * Seuil du compte d'arrondi, de 0 à 1.00 au centime (Story 101-9a, #2050). Facultatif :
	 * l'écran ne l'envoie que modifié ; absent, le serveur le préserve.
	 */
	differenceRoundingThreshold?: string;
	version: number;
}

export interface InvoiceListItemResponse {
	id: number;
	companyId: number;
	contactId: number;
	contactName: string;
	invoiceNumber: string | null;
	status: InvoiceStatus;
	date: string;
	dueDate: string | null;
	paymentTerms: string | null;
	totalAmount: string;
	/** TTC canonique (#246). String décimale, jamais Number. */
	totalTtc: string;
	/**
	 * Story 25-4-b1 (#416) — total réglé et **reste dû**. Toujours calculés dans
	 * une liste (jamais `null`, à la différence de la fiche). Le reste dû peut
	 * être négatif (trop-perçu hérité) : ne pas l'écrêter.
	 */
	amountSettled: string;
	amountDue: string;
	paidAt: string | null;
	/** Story 21-6a (D10) — rappels suspendus. `null` = rappels actifs. */
	dunningPausedAt: string | null;
	dunningPausedNote: string | null;
	version: number;
	createdAt: string;
	updatedAt: string;
}

// Story 5.4 — Échéancier
export type PaymentStatusFilter = 'all' | 'paid' | 'unpaid' | 'overdue';

/**
 * Story 21-6a (D10) — filtre « rappels suspendus » de la liste des factures.
 * `all` est le défaut et ne filtre rien.
 */
export type PausedFilter = 'all' | 'paused' | 'not-paused';

export interface DueDateItem extends InvoiceListItemResponse {
	isOverdue: boolean;
}

export interface DueDatesSummary {
	unpaidCount: number;
	unpaidTotal: string;
	overdueCount: number;
	overdueTotal: string;
}

export interface DueDatesResponse {
	items: DueDateItem[];
	total: number;
	offset: number;
	limit: number;
	summary: DueDatesSummary;
}

export interface DueDatesQuery {
	search?: string;
	contactId?: number;
	dateFrom?: string;
	dateTo?: string;
	dueBefore?: string;
	paymentStatus?: PaymentStatusFilter;
	sortBy?: InvoiceSortBy;
	sortDirection?: SortDirection;
	limit?: number;
	offset?: number;
}

/**
 * Enregistrer un règlement — Story 24-3 (#372).
 *
 * ⛔ Remplace `MarkPaidRequest` / `UnmarkPaidRequest`, supprimés avec leurs
 * routes. Un marquage ne demandait qu'une date parce qu'il n'écrivait rien ; un
 * règlement produit son écriture, il lui faut donc une contrepartie et un
 * montant.
 *
 * ⚠️ **Forme PLATE, et non un objet imbriqué** : c'est le contrat du backend
 * (`SettleInvoiceRequest`), lui-même calqué sur `PaySupplierInvoiceRequest`.
 * Exactement l'une des deux références de contrepartie est renseignée.
 *
 * ⛔ **`version` est exigée** (Story 34-5, #951) : celle de la facture telle que
 * l'écran l'a lue, ou rendue par le geste précédent. Un serveur qui ne la reçoit
 * pas rend 422 ; une version périmée, 409 — rien n'est écrit.
 */
export interface SettleInvoiceRequest {
	settlementType: 'bank_transfer' | 'internal_account';
	bankAccountId?: number;
	accountId?: number;
	amount: string;
	settledOn: string;
	version: number;
}

export interface SettleInvoiceResponse {
	invoice: InvoiceResponse;
	journalEntryId: number;
	amountDueAfter: string;
	fullySettled: boolean;
}

/**
 * Un règlement d'une facture, tel que la fiche le liste — Story 25-3-a-1 (#414).
 *
 * ⛔ `cancellable` et ses compagnons sont calculés par la fonction même qui
 * refuse l'annulation : l'écran masque le bouton **avant** le clic.
 */
export interface InvoiceSettlementResponse {
	id: number;
	journalEntryId: number;
	amount: string;
	settledOn: string;
	/** Story 25-4-d2a — `write_off` : un solde du reste. */
	settlementType: 'bank_transfer' | 'internal_account' | 'write_off';
	/** La nature d'un solde ; `null` pour un règlement. */
	writeOffNature: WriteOffNature | null;
	/**
	 * Story 111-8 (#1826) — la part de frais de rappel encaissée par ce règlement,
	 * au centime (`"0.00"` sans frais). Un règlement > 0 empêche d'annuler le rappel.
	 */
	feeAmount: string;
	cancellable: boolean;
	cancelBlockedBy: InvoiceSettlementCancelCode | null;
	/** Le numéro du compte archivé, quand c'est le motif. */
	cancelBlockedLabel: string | null;
	/** L'identifiant de la transaction bancaire rapprochée, quand c'est le motif. */
	cancelBlockedDocumentId: number | null;
}

/** La nature d'un solde — Story 25-4-d2a (#384, #490). */
export type WriteOffNature = 'discount' | 'bank_fees' | 'bad_debt' | 'rounding';

/**
 * `POST /api/v1/invoices/{id}/write-off` — Story 25-4-d2a. **Sans montant** : le
 * serveur solde le reste exact ; la `version` garde d'un écran périmé.
 */
export interface WriteOffInvoiceRequest {
	nature: WriteOffNature;
	settledOn: string;
	version: number;
}

export interface WriteOffInvoiceResponse {
	invoice: InvoiceResponse;
	journalEntryId: number;
	/** Le montant soldé : le reste exact, quatre décimales possibles. */
	amount: string;
}

export interface CancelSettlementResponse {
	invoice: InvoiceResponse;
	reversalJournalEntryId: number;
}

/** Les types d'une ligne de texte, sans montant (Story 49-5, #1464). */
export type InvoiceTextLineType = Exclude<InvoiceLineType, 'priced'>;

/**
 * Charge d'une ligne **chiffrée** (`priced`) : quantité, prix unitaire et taux
 * sont obligatoires, comme l'exige le serveur (Story 49-5, #1464).
 *
 * `lineType` est toujours envoyé par l'écran (Story 49-1c, D5) ; l'API accepte
 * son absence (elle vaut `priced`, contrat de la 0.19.0) : ce type décrit ce que
 * l'écran envoie, non tout ce que l'API accepte.
 */
export interface CreatePricedInvoiceLineRequest {
	lineType: 'priced';
	description: string;
	quantity: string;
	unitPrice: string;
	vatRate: string;
	/**
	 * Compte de produit de la ligne (Story 16-1a, #152). Optionnel : omettre la
	 * clé ou envoyer `null` fait suivre le compte par défaut de la société — le
	 * backend traite les deux de façon identique.
	 *
	 * ⚠️ `PUT` **remplace** l'intégralité des lignes : un client qui relit une
	 * facture puis la réécrit SANS cette clé remet les lignes concernées sur le
	 * défaut, sans erreur. Toujours renvoyer le champ tel qu'il a été lu
	 * (durcissement du contrat suivi dans l'issue #278).
	 */
	revenueAccountId?: number | null;
}

/**
 * Charge d'une ligne de **texte** (`comment`, `heading`) : `{ lineType,
 * description }` seulement, aucun montant ne part (`ligneAEnvoyer`, Story 49-1c,
 * D3 ; le serveur refuserait une quantité non nulle).
 *
 * `heading` fait partie du type, mais le serveur le refuse encore (« le type de ligne
 * heading n'est pas encore disponible », `invoices.rs:626`) : l'écran n'en crée pas
 * avant la Story 49-3.
 */
export interface CreateTextInvoiceLineRequest {
	lineType: InvoiceTextLineType;
	description: string;
}

/** Charge d'une ligne : typée par son `lineType` (union discriminée, #1464). */
export type CreateInvoiceLineRequest =
	| CreatePricedInvoiceLineRequest
	| CreateTextInvoiceLineRequest;

export interface CreateInvoiceRequest {
	contactId: number;
	date: string;
	dueDate?: string | null;
	paymentTerms?: string | null;
	/** Projet analytique optionnel (Epic 19, Story 19-4). */
	projectId?: number | null;
	lines: CreateInvoiceLineRequest[];
}

export interface UpdateInvoiceRequest extends CreateInvoiceRequest {
	version: number;
}

export interface ListInvoicesQuery {
	search?: string;
	status?: InvoiceStatus;
	contactId?: number;
	dateFrom?: string;
	dateTo?: string;
	/** Story 21-6a (D10). `all` (défaut) n'est pas sérialisé. */
	paused?: PausedFilter;
	/**
	 * Story 99-4 (#1984) — paiement : `unpaid`, `overdue`, `paid` ne gardent que
	 * des factures validées ; `all` (défaut) n'est pas sérialisé. Le serveur refuse
	 * l'association avec `status` = `draft` ou `cancelled`.
	 */
	paymentStatus?: PaymentStatusFilter;
	sortBy?: InvoiceSortBy;
	sortDirection?: SortDirection;
	limit?: number;
	offset?: number;
}

export interface ListResponse<T> {
	items: T[];
	total: number;
	limit: number;
	offset: number;
}

// Story 20-3b2 — Envoi de facture par e-mail (#224)

/** Langue de correspondance résolue par le backend (contact sinon instance). */
export type EmailLanguage = 'FR' | 'DE' | 'IT' | 'EN';

/** Réponse de `GET /api/v1/invoices/{id}/email-preview`. */
export interface EmailPreviewResponse {
	/** Destinataire verrouillé (`contacts.email`). `null` = contact sans e-mail → envoi désactivé. */
	to: string | null;
	language: EmailLanguage;
	subject: string;
	body: string;
}

/** Payload de `POST /api/v1/invoices/{id}/send-email`. Pas de champ `to` (destinataire verrouillé serveur). */
export interface SendInvoiceEmailRequest {
	subject: string;
	body: string;
}
