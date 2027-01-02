/**
 * Types TS miroir des DTOs de la fiche de bail (Stories 80-1b et 80-4c-bis).
 *
 * Noms JSON figés par les 80-1a et 80-4b (`docs/api-external.md` § *Fiches de bail*, serde
 * `rename_all = "camelCase"`). Les montants voyagent en **chaînes** décimales ; le code TVA est un identifiant (Story 80-1c).
 */

// `ListResponse<T>` (`items`, `total`, `limit`, `offset`) vient du domaine des contacts, que
// l'écran emploie déjà (`getContact`) : l'interface existe en sept copies, on n'en ajoute pas.
import type { ListResponse } from '$lib/features/contacts/contacts.types';
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';
import type { InvoiceStatus } from '$lib/features/invoices/invoices.types';

export type { ListResponse };

/** Les quatre états d'une fiche, tels que l'API les rend (`archived` prime). */
export type LeaseState = 'upcoming' | 'current' | 'ended' | 'archived';

/** Les quatre états, dans l'ordre de la vie d'un bail. */
export const LEASE_STATES: readonly LeaseState[] = ['upcoming', 'current', 'ended', 'archived'];

/**
 * L'avertissement du code TVA d'un bail (Story 80-1c), jugé par le serveur à la date du prochain
 * loyer ; `null` quand rien n'est à revoir (et toujours pour un bail archivé ou terminé).
 */
export type LeaseVatCodeIssue =
	| 'inactive'
	| 'not_registered'
	| 'year_not_set'
	| 'not_valid_for_method'
	| 'code_required';

/** Le locataire tel que la fiche le désigne (`contact`, au lieu de `contactId`). */
export interface LeaseContactRef {
	id: number;
	name: string;
}

/** L'objet loué et son immeuble, tels que la fiche et la liste les désignent. */
export interface LeaseUnitRef {
	id: number;
	label: string;
}
export interface LeaseBuildingRef {
	id: number;
	name: string;
	address: string | null;
}

/** Durée d'une période facturée, en mois. */
export const BILLING_MONTHS = [1, 3, 6, 12] as const;
export type BillingMonths = (typeof BILLING_MONTHS)[number];

/**
 * Le régime des charges d'une ligne. L'API en connaît quatre ; elle n'admet que les deux premiers
 * (forfait et acompte viendront avec leurs montants), et l'écran n'offre que ceux-là.
 */
export type ChargesRegime = 'included' | 'statement' | 'flat' | 'advance';
export const CHARGES_REGIMES_OFFERTS = ['included', 'statement'] as const satisfies readonly ChargesRegime[];

/** Une ligne de l'historique des montants. */
export interface LeaseAmount {
	/** Date ISO `AAAA-MM-JJ`. */
	validFrom: string;
	/** Le loyer d'**un mois**, chaîne décimale (« 1500.00 »), quelle que soit la périodicité. */
	rentAmount: string;
	chargesRegime: ChargesRegime;
}

/** Le rôle d'une personne du bail (Story 116-3) ; `tenant` : un cotitulaire. */
export const LEASE_PARTY_ROLES = ['tenant', 'spouse', 'guarantor', 'occupant'] as const;
export type LeasePartyRole = (typeof LEASE_PARTY_ROLES)[number];

/** Une personne du bail, telle que le détail la rend ; la liste ne la porte pas. */
export interface LeaseParty {
	contactId: number;
	name: string;
	role: LeasePartyRole;
	/** Faux : contact archivé depuis ; il reste admis sur la fiche. */
	active: boolean;
}

/** Une personne telle qu'elle s'écrit. */
export interface LeasePartyBody {
	contactId: number;
	role: LeasePartyRole;
}

/** Un élément de `GET /leases`. */
export interface LeaseListItem {
	id: number;
	contact: LeaseContactRef;
	unit: LeaseUnitRef;
	building: LeaseBuildingRef;
	startDate: string;
	endDate: string | null;
	billingMonths: BillingMonths;
	billingAnchorMonth: number;
	/** Le locataire paie par ordre permanent. */
	standingOrder: boolean;
	state: LeaseState;
	/** Le loyer d'un mois en vigueur, hors taxe ; `null` avant l'entrée seulement. */
	currentRent: string | null;
	rentAccountId: number;
	/** Le code TVA de la fiche ; `null` sans code. */
	vatCodeId: number | null;
	vatCodeIssue: LeaseVatCodeIssue | null;
	createdAt: string;
	active: boolean;
	version: number;
}

/** `GET /leases/{id}` : la fiche entière. */
export interface LeaseResponse {
	id: number;
	contact: LeaseContactRef;
	unit: LeaseUnitRef;
	building: LeaseBuildingRef;
	startDate: string;
	fixedTerm: boolean;
	endDate: string | null;
	dueTerms: string | null;
	noticeMonths: number | null;
	terminationTerms: string | null;
	referenceRate: string | null;
	cpiAtSignature: string | null;
	lastAdjustmentDate: string | null;
	depositHeld: boolean;
	depositAmount: string | null;
	depositBank: string | null;
	depositDate: string | null;
	remark: string | null;
	billingMonths: BillingMonths;
	billingAnchorMonth: number;
	standingOrder: boolean;
	rentAccountId: number;
	/** Le code TVA de la fiche ; `null` sans code. */
	vatCodeId: number | null;
	vatCodeIssue: LeaseVatCodeIssue | null;
	/** Les personnes du bail ; le destinataire des factures (`contact`) n'y figure pas. */
	parties: LeaseParty[];
	familyHome: boolean;
	/** Solidarité entre locataires ; `null` : non renseigné. */
	jointLiability: boolean | null;
	amounts: LeaseAmount[];
	state: LeaseState;
	currentRent: string | null;
	active: boolean;
	version: number;
	createdAt: string;
	updatedAt: string;
}

/**
 * Corps de `PUT /leases/{id}`, qui remplace la fiche entière : ni le locataire ni l'objet, qui ne se
 * changent pas.
 */
export interface LeaseUpdateBody extends LeaseFieldsBody {
	version: number;
}

/** Corps de `POST /leases`. */
export interface LeaseCreateBody extends LeaseFieldsBody {
	contactId: number;
	unitId: number;
}

/** Les champs communs aux deux corps. */
export interface LeaseFieldsBody {
	startDate: string;
	fixedTerm: boolean;
	endDate: string | null;
	dueTerms: string | null;
	noticeMonths: number | null;
	terminationTerms: string | null;
	referenceRate: string | null;
	cpiAtSignature: string | null;
	lastAdjustmentDate: string | null;
	depositHeld: boolean;
	depositAmount: string | null;
	depositBank: string | null;
	depositDate: string | null;
	remark: string | null;
	billingMonths: BillingMonths;
	billingAnchorMonth: number;
	standingOrder: boolean;
	rentAccountId: number;
	/** Toujours envoyé : absent ou `null` au `PUT`, le code s'efface (remplacement complet). */
	vatCodeId: number | null;
	/** Les trois champs partent toujours : le `PUT` refuse leur absence. */
	parties: LeasePartyBody[];
	familyHome: boolean;
	jointLiability: boolean | null;
	amounts: LeaseAmount[];
}

export interface ListLeasesQuery {
	includeArchived?: boolean;
	/** Seulement les baux des objets de cet immeuble, ou de cet objet. */
	buildingId?: number | null;
	unitId?: number | null;
	limit?: number;
	offset?: number;
}

// ---------------------------------------------------------------------------------------------
// Les loyers d'un mois (Story 80-5c) — `docs/api-external.md` § *L'état des loyers d'un mois*,
// § *Valider les factures de loyer*, § *Le PDF des loyers d'un mois*
// ---------------------------------------------------------------------------------------------

/** La facture de loyer dont la période couvre le mois, annulée comprise. */
export interface MonthInvoice {
	id: number;
	/** Se renvoie à la validation, telle qu'affichée. */
	version: number;
	status: InvoiceStatus;
	invoiceNumber: string | null;
	periodStart: string;
	periodEnd: string;
	/** Hors taxe, chaîne décimale. */
	totalNet: string;
}

/** Une facture faite à la main qui semble payer la même période. */
export interface MonthOtherInvoice {
	id: number;
	invoiceNumber: string | null;
	status: InvoiceStatus;
}

/** Un bail dans l'état d'un mois. */
export interface MonthLease {
	leaseId: number;
	unitLabel: string;
	buildingName: string;
	contact: { id: number; name: string };
	/** Une période du bail commence ce mois-là, facturée ou non. */
	due: boolean;
	periodStart: string | null;
	periodEnd: string | null;
	nextPeriodStart: string | null;
	/** Ce que la préparation facturerait, hors taxe ; `null` si rien ne se prépare. */
	netAmount: string | null;
	standingOrder: boolean;
	archived: boolean;
	tenantAddressIncomplete: boolean;
	invoice: MonthInvoice | null;
	otherInvoices: MonthOtherInvoice[];
	vatCodeIssue: LeaseVatCodeIssue | null;
}

/** `GET /api/v1/leases/invoices?month=`. */
export interface LeaseMonthResponse {
	month: string;
	vatYearNotSet: boolean;
	leases: MonthLease[];
}

/** Un refus du lot : `message` est traduit, ou `null` pour les codes qui n'en ont pas. */
export interface LeaseBatchRefusal {
	errorCode: string;
	message: string | null;
	details: Record<string, unknown> | null;
}

/** `POST /api/v1/leases/invoices/prepare`. */
export interface PrepareLeaseInvoicesResponse {
	month: string;
	accepted: {
		leaseId: number;
		invoiceId: number;
		periodStart: string;
		periodEnd: string;
		totalNet: string;
		standingOrder: boolean;
		warnings: DocumentWarning[];
	}[];
	failed: ({ leaseId: number } & LeaseBatchRefusal)[];
	notDue: { leaseId: number; nextPeriodStart: string | null }[];
}

/** `POST /api/v1/leases/invoices/validate`. */
export interface ValidateLeaseInvoicesResponse {
	accepted: {
		invoiceId: number;
		invoiceNumber: string;
		contactMarkedClient: boolean;
		warnings: DocumentWarning[];
	}[];
	failed: ({ invoiceId: number } & LeaseBatchRefusal)[];
}

/** Une facture validée du mois qui n'est pas dans le fichier. */
export interface LeasePdfAbsent {
	invoiceId: number;
	invoiceNumber: string;
	leaseId: number;
	reason: 'standingOrder' | 'notPrintable';
	errorCode: string | null;
	message: string | null;
}

/** `GET /api/v1/leases/invoices/pdf/contents?month=`. */
export interface LeasePdfContents {
	month: string;
	/** Faux dès qu'une absente est `notPrintable` ; un ordre permanent ne le rend pas faux. */
	complete: boolean;
	printable: { invoiceId: number; invoiceNumber: string }[];
	absent: LeasePdfAbsent[];
}
