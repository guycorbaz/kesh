/**
 * Types TS miroir des DTOs API pour les factures brouillon (Story 5.1).
 *
 * Shape identique au backend `crates/kesh-api/src/routes/invoices.rs`
 * (serde `rename_all = "camelCase"`). Montants (`quantity`, `unitPrice`,
 * `vatRate`, `lineTotal`, `totalAmount`) transportés en **string décimale**
 * via `rust_decimal::serde-str`. Ne JAMAIS convertir en `number`.
 */

import type { InvoiceSettlementCancelCode } from './settlement-cancel';
import type { TypeDePrix } from '$lib/features/products/price-type';
import type { DocumentWarning } from './invoice-warnings';

/**
 * Story 85-3 / 85-4b (AC-6, AC-7) — la règle d'arrondi de la TVA **figée sur la pièce** :
 * `per_line` (pièces d'avant l'Epic 85), `per_rate` (pièce neuve).
 */
export type VatRounding = 'per_line' | 'per_rate';

/** Une ligne de TVA du pied, par taux **strictement positif** (85-3, `footer.vatByRate`). */
export interface FooterVatRate {
	/** Taux à deux décimales (`"8.10"`). */
	rate: string;
	net: string;
	vat: string;
	gross: string;
}

/**
 * Story 85-3 / 85-4b (AC-6) — **le pied d'un document** : la structure que le composant
 * `DocumentFooter` lit, servie par le serveur (`footer` de `GET /invoices/{id}`) ou calculée par
 * le miroir frontal pendant la saisie (`document-footer.ts`). Montants en chaînes décimales.
 */
export interface DocumentFooterData {
	net: string;
	vatByRate: FooterVatRate[];
	gross: string;
	/** Arrondi aux 5 centimes : figé pour une pièce émise, aperçu pour un brouillon. */
	rounding: string;
	total: string;
}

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
	/** Story 85-4b (AC-5) — le code TVA de la ligne (85-4a), `null` sans code. */
	vatCodeId?: number | null;
	/** Story 85-4b (AC-5) — le type de prix de la ligne ; absent vaut `net`. */
	priceType?: TypeDePrix;
	/**
	 * Story 85-4a — d'où vient le code d'une ligne, sur la réponse d'une **écriture** seulement
	 * (`entered`, `article`, `account`, `equivalence`) ; jamais rendu par un `GET`.
	 */
	vatCodeSource?: 'entered' | 'article' | 'account' | 'equivalence';
	/**
	 * Story 80-5c (AC-16) — ce que la ligne d'une facture de bail représente (`rent` ; d'autres natures
	 * sont réservées) ; `null` sur toute autre facture. Facultative pour les réponses simulées.
	 */
	leaseNature?: string | null;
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
	/** Story 115-4 (#1609) — présent sur une facture créée comme émise ailleurs. */
	external?: ExternalInvoiceResponse;
	/** Story 115-4 (#1609) — la création demandée avait déjà eu lieu : voici la facture d'alors. */
	alreadyRecorded?: boolean;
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
	 * TVA {taux} % → Total TTC ». Vide si aucune ligne taxée. Montants string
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
	/**
	 * Story 115-1 (#1609) — d'où vient le PDF : `kesh` le produit ; `external`, la facture a été émise hors de
	 * Kesh, et son PDF est celui que le client a reçu. Absent, il se lit `kesh`.
	 */
	pdfOrigin?: 'kesh' | 'external';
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
	/**
	 * Story 80-5c (AC-16) — le bail dont vient la facture, et la période qu'elle facture ; tous `null`
	 * sur une autre facture, **absents de la liste** des factures. Lus par l'écran, jamais envoyés.
	 */
	leaseId?: number | null;
	leaseKind?: string | null;
	leasePeriodStart?: string | null;
	leasePeriodEnd?: string | null;
	/**
	 * Story 116-1 (AC-9) — le premier jour où un règlement est admis avant la date de la facture
	 * (un loyer sans TVA, validé et non soldé) ; `null` sinon. Calculé par la lecture seule,
	 * absent de la réponse d'un geste.
	 */
	settlementAllowedFrom?: string | null;
	version: number;
	createdAt: string;
	updatedAt: string;
	lines: InvoiceLineResponse[];
	/**
	 * Story 85-3 / 85-4b (AC-6) — le pied (net, TVA par taux positif, brut, arrondi, total) ;
	 * l'écran ne lit plus `vatBreakdown`, `totalTtc` ni `roundingAmount` pour le pied. Facultatif
	 * ici pour les réponses simulées antérieures.
	 */
	footer?: DocumentFooterData;
	/** Story 85-3 (AC-7) — la règle d'arrondi de la TVA, figée sur la pièce. */
	vatRounding?: VatRounding;
	/** Story 85-4a (AC-12) — le pays du client figé à la validation ; `null` s'il est inconnu. */
	supplyCountry?: string | null;
	/** Story 85-4a (AC-12) — le numéro TVA du client figé à la validation. */
	customerVatNumber?: string | null;
	/**
	 * Story 85-6b1 / 85-6b2 (AC-1, AC-2) — la case « autoliquidation par le preneur » : au
	 * brouillon, `null` = suivre la proposition, `true`/`false` = choix de l'utilisateur ; après la
	 * validation, la valeur figée (`null` pour une facture validée avant 85-6b1). Facultative ici
	 * pour les réponses simulées antérieures.
	 */
	reverseCharge?: boolean | null;
	/**
	 * Story 85-6b1 (AC-6) — la proposition du serveur, rendue **seulement** par les `POST`, `PUT`
	 * et `GET` d'un brouillon : **absente** ailleurs (facture validée, dévalidation), jamais `null`.
	 * L'absence se lit : l'écran n'affirme pas une proposition qu'il n'a pas reçue.
	 */
	reverseChargeProposed?: boolean;
	/**
	 * Story 86-4a (AC-22), 86-4c (AC-20) — la forme de la vente, lue sur l'écriture d'une facture
	 * **validée** (`GET`) : `tdfn` (base codée, aucune ligne de TVA) ou `separate_vat` ;
	 * `saleHasActivityCode` (une base porte un code d'activité) et `saleVatIncluded` (une base est
	 * TVA comprise), même présence. Absents d'un brouillon et d'un serveur plus ancien. L'écran
	 * (dialogues d'avoir et de solde, 86-4b) les lit tels quels, sans rien déduire de la date.
	 */
	saleForm?: 'tdfn' | 'separate_vat' | null;
	saleHasActivityCode?: boolean | null;
	saleVatIncluded?: boolean | null;
	/**
	 * Story 85-4a (AC-6) — les avertissements d'une **écriture** (`POST`, `PUT`, `validate`) ;
	 * jamais rendus par un `GET`.
	 */
	warnings?: DocumentWarning[];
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
	 * Story 85-4b (AC-12) — le type de prix des articles neufs (85-4a). L'écran le **lit** et ne
	 * l'envoie pas tant qu'un seul type est servi (absent du corps : préservé par le serveur).
	 * Facultatif ici pour les réponses simulées antérieures.
	 */
	defaultProductPriceType?: TypeDePrix;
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

/**
 * Story 115-4 (#1609) — l'original d'une facture créée comme émise ailleurs, et ce qui le sépare du calcul de
 * Kesh (original moins Kesh). Montants en chaînes décimales.
 */
export interface ExternalInvoiceResponse {
	totalInclVat: string;
	vatTotal: string;
	paymentReference: string | null;
	totalDifference: string;
	vatDifference: string;
}

/** Story 115-4 (#1609) — l'objet `external` d'une création : l'original, tel qu'il est imprimé. */
export interface ExternalInvoiceRequest {
	number: string;
	totalInclVat: string;
	vatTotal: string;
	vatRounding: VatRounding;
	paymentReference?: string;
}

export interface InvoiceListItemResponse {
	/** Story 115-4 (#1609) — présent, à `true`, sur une facture créée comme émise ailleurs. */
	createdAsExternal?: boolean;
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
	/** Story 116-1 (AC-9) — comme sur la fiche. */
	settlementAllowedFrom?: string | null;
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
	/**
	 * Story 85-5 (AC-10 a) — la ventilation figée d'un solde, par code depuis 85-5 (par taux
	 * avant : `vatCodeId` nul) ; `[]` pour un règlement. Optionnel : absent d'un serveur antérieur.
	 */
	vatShares?: VatShare[];
}

/** Une part de TVA d'un solde (Story 85-5, AC-10 a). */
export interface VatShare {
	ratePercent: string;
	baseHt: string;
	vatAmount: string;
	vatCodeId: number | null;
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
	/**
	 * Story 85-5 (AC-1, AC-7) — les avertissements du solde (`VAT_DOCUMENT_NOT_CODED` : repli ou
	 * parts sans TVA), `[]` si rien.
	 */
	warnings?: DocumentWarning[];
}

export interface CancelSettlementResponse {
	invoice: InvoiceResponse;
	reversalJournalEntryId: number;
	/**
	 * Story 87-6a1 (revue P1, M-3), affiché par 87-6a2 — tableau vide si rien :
	 * `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, `details { tax, year, period }`. Facultatif pour un
	 * serveur antérieur.
	 */
	warnings?: DocumentWarning[];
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
	/**
	 * Story 85-4b (AC-4, AC-5, C-4b-10) — le code TVA affiché dans la colonne (proposé et placé, ou
	 * choisi), `null` pour une colonne vide : le serveur propose alors à l'enregistrement. Toujours
	 * envoyé par l'écran (`ligneAEnvoyer`) ; facultatif pour l'API.
	 */
	vatCodeId?: number | null;
	/** Story 85-4b (AC-5) — le type de prix de la ligne (`TYPES_DE_PRIX_SERVIS`). */
	priceType?: TypeDePrix;
	/**
	 * Story 85-4b (AC-4) — l'article dont vient la ligne, **transitoire** (jamais enregistré) : le
	 * rang « article » de la proposition et le type de prix. Jamais `_productId`.
	 */
	productId?: number;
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
	/** Story 115-4 (#1609) — la facture a été émise ailleurs ; à la création seulement. */
	external?: ExternalInvoiceRequest;
	contactId: number;
	date: string;
	dueDate?: string | null;
	paymentTerms?: string | null;
	/** Projet analytique optionnel (Epic 19, Story 19-4). */
	projectId?: number | null;
	lines: CreateInvoiceLineRequest[];
	/**
	 * Story 85-6b2 (AC-1, C-6b-1) — la case « autoliquidation par le preneur » : `null` tant que
	 * l'utilisateur ne l'a pas touchée (suivre la proposition), `true` ou `false` ensuite ; envoyée
	 * à la création comme à chaque modification (remplacement complet, C-6b-7).
	 */
	reverseCharge: boolean | null;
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

/** La réponse de `PUT /api/v1/invoices/{id}/original-pdf` (Story 115-1). */
export interface OriginalPdfResponse {
	invoiceId: number;
	sha256: string;
	sizeBytes: number;
	/** La facture portait déjà ce PDF ; un fichier perdu a été rétabli. */
	duplicate: boolean;
	/** Un autre PDF a cédé la place. */
	replaced: boolean;
	/** La pièce de l'écriture qui garde l'ancien PDF ; `null` si son fichier manquait ou était altéré. */
	replacedDocumentId: number | null;
}
