/** Adresse structurée de la société, telle que le serveur la rend et la reçoit. */
export interface StructuredAddress {
	street: string;
	building: string;
	postalCode: string;
	city: string;
	country: string | null;
}

export interface CompanyJson {
	id: number;
	name: string;
	address: string;
	/** Composants de l'adresse (#213), source du formulaire de correction (Story 33-5, #909). */
	addressStructured: StructuredAddress;
	/**
	 * Faux si le pays enregistré n'est pas un code ISO connu (Story 33-5, #909) :
	 * la QR-facture ne se produit pas. Jugé par le serveur, l'écran ne recopie pas la liste.
	 */
	addressCountryKnown: boolean;
	ideNumber: string | null;
	orgType: string;
	accountingLanguage: string;
	instanceLanguage: string;
	/** E-mail de contact (Story 20-3b2) — Reply-To des factures envoyées. `null` = non renseigné. */
	email: string | null;
	/**
	 * Téléphone et site web (Story 16-3a, #151) — rendus sur le PDF de facture.
	 *
	 * ⚠️ Cette interface est un miroir **écrit à la main** du DTO Rust : rien ne
	 * la vérifie contre le backend, et `npm run check` la valide contre
	 * elle-même. Un champ oublié ici est stocké, rendu sur le PDF, et invisible
	 * dans cet écran — sans qu'aucun gate ne le signale.
	 */
	phone: string | null;
	website: string | null;
	/** Borne **inclusive** du verrou de période (Story 24-4c, #380). `null` = aucun verrou. */
	booksLockedThrough: string | null;
	/**
	 * Story 37-1 (AC-2) — comptabilité multi-devises activée. **Irréversible** :
	 * passe de `false` à `true`, jamais l'inverse (CR-7). Toujours présent.
	 */
	multiCurrencyEnabled: boolean;
	/** Story 37-1 (AC-3) — compte de gains de change de la société, `null` en mono-devise. */
	fxGainAccountId: number | null;
	/** Story 37-1 (AC-3) — compte de pertes de change de la société, `null` en mono-devise. */
	fxLossAccountId: number | null;
	/**
	 * Story 37-1 (AC-3, R7) — compte de conversion (compte de bilan en CHF par
	 * lequel passe une conversion entre deux devises), `null` en mono-devise.
	 */
	fxTransitAccountId: number | null;
	/** Story 80-6 — « Gérer des loyers et des baux » : montre ou cache le groupe du menu, rien d'autre. */
	managesLeases: boolean;
	/** Story 37-1 (AC-2) — devise principale, constante : toujours `"CHF"`. */
	baseCurrency: string;
	/** Verrou optimiste — requis par les routes `PUT /companies/current/*`. */
	version: number;
}

/**
 * Story 37-1 (AC-3) — corps de `PUT /api/v1/companies/current/currency-settings`
 * (Administrateur en session seul ; une clé d'API reçoit `API_KEY_ADMIN_FORBIDDEN`).
 *
 * Activer exige les trois comptes ; une fois actif, `multiCurrencyEnabled: false`
 * est refusé (409 `MULTI_CURRENCY_IRREVERSIBLE`) et aucun compte ne peut être vidé
 * (400 `FX_ACCOUNT_INVALID`, `reason: "missing"`).
 */
export interface UpdateCurrencySettingsRequest {
	multiCurrencyEnabled: boolean;
	fxGainAccountId: number | null;
	fxLossAccountId: number | null;
	fxTransitAccountId: number | null;
	version: number;
}

/** Story 80-6 (AC-8) — corps de `PUT /api/v1/companies/current/leases-settings` (Administrateur seul). */
export interface UpdateLeasesSettingsRequest {
	managesLeases: boolean;
	version: number;
}

/** Payload de `PUT /api/v1/companies/current/email` (Admin-only, Story 20-3b2). */
export interface UpdateCompanyEmailRequest {
	/** `null` = effacer (Reply-To omis à l'envoi). */
	email: string | null;
	version: number;
}

/** Payload de `PUT /companies/current/contact-details` (Story 16-3a, #151). */
export interface UpdateCompanyContactDetailsRequest {
	/** `null` ou vide = effacer (la ligne disparaît du PDF). */
	phone: string | null;
	website: string | null;
	version: number;
}

/** Payload de `PUT /companies/current/address` (Admin-only, Story 33-5, #909). */
export interface UpdateCompanyAddressRequest {
	address: StructuredAddress;
	version: number;
}

/**
 * Payload de `PUT /companies/current/name` (Admin-only, Story v0190-nom-societe, #1097).
 * Le serveur rogne et refuse un nom vide, de plus de 70 caractères ou hors du jeu de la
 * QR-facture.
 */
export interface UpdateCompanyNameRequest {
	name: string;
	version: number;
}

/**
 * Payload de `PUT /companies/current/ide` (Admin-only, Story 96-6, #1959). La clé `ideNumber`
 * n'est jamais omise : `null` ou vide efface le numéro, absente elle serait refusée.
 */
export interface UpdateCompanyIdeRequest {
	ideNumber: string | null;
	version: number;
}

export interface BankAccountJson {
	id: number;
	bankName: string;
	/**
	 * Story 26-2b (#622) — description optionnelle, `null` si absente.
	 * **Obligatoire** : `npm run check` refuse une réponse simulée qui l'omet.
	 */
	description: string | null;
	/** Story 34-11a1 (#972) — `null` pour un compte sans IBAN (carte de crédit). */
	iban: string | null;
	qrIban: string | null;
	/**
	 * Story 34-11a1 (#972) — type et quatre chiffres d'une carte ; facultatifs
	 * dans le type (absents d'un serveur antérieur à la 0.17.6).
	 */
	accountKind?: 'bank' | 'credit_card';
	cardLast4?: string | null;
	/**
	 * Story 38-11d (AC-1) — prestataire dont le compte est le solde
	 * (`'paypal'`, `'stripe'` ou `'wise'`), `null` pour un compte ordinaire ; absent d'un serveur
	 * antérieur à la 38-11d. Les écrans d'import et de réconciliation écartent
	 * ces comptes (`withoutProviders`).
	 */
	provider?: string | null;
	isPrimary: boolean;
	/**
	 * Story 119-2 (#1004) — compte du plan lié, `null` pour « Non configuré » : lu par
	 * l'étape bancaire de l'assistant ; facultatif dans le type, les autres écrans ne le
	 * lisent pas.
	 */
	journalAccountId?: number | null;
}

export interface CompanyCurrentResponse {
	company: CompanyJson;
	bankAccounts: BankAccountJson[];
}

/**
 * Story v0172-session (0.17.3, CR #891) — la durée d'inactivité de la session,
 * `GET /api/v1/admin/session-settings` (Administrateur seul). `version` vaut 0
 * tant que rien n'est enregistré (défaut 60 minutes).
 */
export interface SessionSettings {
	sessionIdleMinutes: number;
	version: number;
	min: number;
	max: number;
	/** Story 2067a — la fonction « rester connecté » est-elle activée ? */
	rememberDeviceEnabled: boolean;
	/** Story 2067a — durée maximale (jours) d'une session « rester connecté ». */
	rememberDeviceDays: number;
	rememberDaysMin: number;
	rememberDaysMax: number;
}

/**
 * Corps de `PUT /api/v1/admin/session-settings`. Story 2067a : les deux champs
 * « rester connecté » sont facultatifs (absents = inchangés côté serveur).
 */
export interface UpdateSessionSettingsRequest {
	sessionIdleMinutes: number;
	version: number;
	rememberDeviceEnabled?: boolean;
	rememberDeviceDays?: number;
}

/**
 * Story 66-1b (#1771) — l'e-mail d'essai de l'Administrateur,
 * `POST /api/v1/admin/email-test` (contrat de la 66-1a, F2 et F11).
 *
 * ⚠️ Miroir écrit à la main du DTO Rust (`routes/email_test.rs`), que rien ne
 * vérifie : l'écran traite un `kind` ou un `status` inconnu par un repli.
 */
export type EmailTestLanguage = 'FR' | 'DE' | 'IT' | 'EN';

/** Les sept genres d'échec du transport (F11 de la 66-1a). */
export type SmtpFailureKind =
	| 'unreachable'
	| 'timeout'
	| 'tls'
	| 'authRejected'
	| 'serverRejected'
	| 'sendRejected'
	| 'other';

/** Corps de `POST /api/v1/admin/email-test` : une adresse, la langue facultative. */
export interface EmailTestRequest {
	to: string;
	language?: EmailTestLanguage;
}

/** L'échec d'un essai : `serverReply` est la réponse du serveur, assainie, non traduite. */
export interface EmailTestFailure {
	kind: SmtpFailureKind;
	smtpCode: number | null;
	temporary: boolean;
	serverReply: string | null;
}

/** Réponse `200` : `delivered` ou `failed` (alors `failure` est présent). */
export interface EmailTestResponse {
	status: 'delivered' | 'failed';
	to: string;
	language: EmailTestLanguage;
	attachmentFilename?: string;
	failure?: EmailTestFailure;
}
