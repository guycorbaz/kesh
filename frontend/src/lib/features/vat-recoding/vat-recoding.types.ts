/**
 * Story 82-3c — types de l'écran « Recoder la TVA des écritures » : représentation camelCase
 * de `GET /api/v1/vat-recoding/lines` et de `POST /api/v1/vat-recoding/apply` (Story 82-3b,
 * `crates/kesh-api/src/routes/vat_recoding.rs`). L'écran n'ajoute aucune règle : il lit ces
 * réponses, montre la proposition et les verdicts, et envoie le choix.
 */

import type { GestureVerdict, Journal, VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';

/**
 * Bornes d'un appel du lot — **recopiées une fois** de `MAX_RECODING_ENTRIES` et
 * `MAX_RECODING_LINES` (`crates/kesh-db/src/repositories/vat_recoding.rs`, Story 82-3b,
 * documentées au § « Recoder les écritures sans code TVA » de `docs/api-external.md`). Le
 * serveur reste la seule garde (C-82-3c-5) : l'écran découpe pour ne jamais les dépasser.
 */
export const MAX_ECRITURES_PAR_LOT = 200;
/** Lignes au plus dans un appel du lot (voir `MAX_ECRITURES_PAR_LOT`). */
export const MAX_LIGNES_PAR_LOT = 1000;
/** Comptes au plus dans `accountIds` (`MAX_RECODING_ACCOUNT_IDS`, Story 82-3b). */
export const MAX_COMPTES_FILTRE = 200;
/** Écritures par page offertes (`limit`, 1 à 200 côté serveur ; défaut 50). */
export const TAILLES_DE_PAGE = [50, 100, 200] as const;

/** Source d'une proposition (`account` : défaut du compte ; `equivalence` : son équivalent). */
export type SourceProposition = 'account' | 'equivalence';

/** Les sept raisons sans proposition (`RaisonSansProposition::ALL`, `kesh-core`). */
export type RaisonSansProposition =
	| 'NO_DEFAULT'
	| 'NOT_ASSESSED'
	| 'DEFAULT_NOT_VALID'
	| 'RECEIVED_MODE'
	| 'NET_RATE_VAT_LINE'
	| 'VAT_LINE_TO_PAIR'
	| 'ENTRY_PARTLY_CODED';

/** La proposition d'une ligne candidate : un code, ou `null` et une raison. */
export type Proposition =
	| { vatCodeId: number; source: SourceProposition; group: number }
	| { vatCodeId: null; reason: RaisonSansProposition | string };

/** L'attribut TVA actuel d'une ligne (forme de `JournalEntryLineResponse.vat`), omis sans code. */
export interface VatLigneActuelle {
	codeId: number;
	role: string;
	group: number;
	baseAmount?: string;
}

/** Une ligne d'une écriture listée. */
export interface LigneRecodage {
	lineId: number;
	/** Rang 1-based de la ligne dans l'écriture (celui de `check.refusal.line`). */
	lineOrder: number;
	accountId: number;
	accountNumber: string;
	debit: string;
	credit: string;
	vat?: VatLigneActuelle;
	/** La ligne fait partie du filtre (sans code, sur un compte retenu). */
	candidate: boolean;
	/** Candidates seulement. */
	proposal?: Proposition;
}

/** Refus à blanc de la proposition (`check.refusal`) : des codes, jamais une phrase. */
export interface RefusABlanc {
	code: string;
	/** `lineOrder` de la ligne refusée. */
	line: number;
	group: number | null;
	/** `not_registered` | `year_not_set`, au refus de rang 3 seulement. */
	reason?: string;
}

/** `check` : avertissements ou refus de la proposition jouée à blanc. */
export type ControleABlanc = { warnings: VatEntryWarning[]; refusal?: undefined } | { refusal: RefusABlanc; warnings?: undefined };

/**
 * **`EcritureJugee`** — le type structurel commun aux projections de 82-3b et de 82-4a (AC-1
 * bis) : ce dont `etatEcriture` a besoin, sans `candidate` ni `proposal`.
 */
export interface EcritureJugee {
	entryId: number;
	version: number;
	vatAttributes: GestureVerdict;
	fxRevaluation: boolean;
	check: ControleABlanc;
	reversesEntryId: number | null;
	reversedByEntryId: number | null;
}

/** Une écriture de la liste du recodage. */
export interface EcritureRecodage extends EcritureJugee {
	entryNumber: number;
	entryDate: string;
	journal: Journal;
	description: string;
	reversesEntryNumber: number | null;
	reversedByEntryNumber: number | null;
	lines: LigneRecodage[];
}

/** Réponse de `GET /vat-recoding/lines`. */
export interface PageRecodage {
	/** Première année de TVA réglée couverte par une inscription ; `null` sans année couverte. */
	firstAssessedYear: number | null;
	totals: { linesWithoutCode: number };
	entries: EcritureRecodage[];
	nextCursor: string | null;
}

/** Paramètres de `GET /vat-recoding/lines`. */
export interface RequeteLignes {
	from: string;
	to: string;
	accountIds?: number[];
	cursor?: string | null;
	limit?: number;
}

/** Une écriture du corps de `POST /vat-recoding/apply`. */
export interface EcritureAEnvoyer {
	entryId: number;
	version: number;
	lines: { lineId: number; vatCodeId: number }[];
}

/** Corps de `POST /vat-recoding/apply`. */
export interface CorpsApplication {
	entries: EcritureAEnvoyer[];
	acknowledgeClosedPeriods: boolean;
}

/** Une écriture recodée. */
export interface EcritureRecodee {
	entryId: number;
	version: number;
	lines: { lineId: number; vatCodeId: number; group: number }[];
	warnings?: VatEntryWarning[];
}

/** Un élément refusé : code constant et `details`, jamais un message (C-82-3b-14). */
export interface EcritureRefusee {
	entryId: number;
	errorCode: string;
	details: Record<string, unknown> | null;
}

/** Réponse `200` du lot. */
export interface ReponseApplication {
	accepted: EcritureRecodee[];
	failed: EcritureRefusee[];
}
