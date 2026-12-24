/**
 * Story 82-4b — types de l'onglet « Lignes de TVA à apparier » : représentation camelCase de
 * `GET /api/v1/vat-recoding/pairings` et de `POST /api/v1/vat-recoding/pairings/apply`
 * (Story 82-4a, `crates/kesh-api/src/routes/vat_recoding.rs`). L'onglet n'ajoute aucune règle :
 * il montre les paires que le serveur propose, les lignes qu'il laisse à rattacher et leur
 * raison, et envoie les paires confirmées telles que lues.
 */

import type { Journal, VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
import type { EcritureJugee, EcritureRefusee, VatLigneActuelle } from './vat-recoding.types';

/**
 * Les neuf raisons « à rattacher » (`RaisonARattacher::ALL`, `kesh-core`) : trois partagées
 * avec 82-3b (mêmes chaînes JSON), six propres à l'appariement.
 */
export type RaisonARattacher =
	| 'RECEIVED_MODE'
	| 'NET_RATE_VAT_LINE'
	| 'NOT_ASSESSED'
	| 'DEFERRED_VAT_ACCOUNT'
	| 'AMBIGUOUS'
	| 'RATE_MISSING'
	| 'SEVERAL_CODES'
	| 'NO_BASE'
	| 'NO_MATCH';

/** Une paire proposée : la ligne de TVA, son code, le groupe et les bases. */
export interface PaireProposee {
	taxLineId: number;
	vatCodeId: number;
	group: number;
	/** Toutes les bases du groupe, déjà codées comprises. */
	baseLineIds: number[];
	/** Les bases qui recevront le code (sans code à la lecture). */
	newBaseLineIds: number[];
}

/** Une ligne de TVA laissée à rattacher, et pourquoi. */
export interface LigneARattacher {
	lineId: number;
	reason: RaisonARattacher | string;
}

/** L'appariement d'une écriture. */
export interface Appariement {
	/** Raison d'écriture : toutes ses lignes de TVA sont alors dans `toAttach`. */
	reason: RaisonARattacher | string | null;
	pairs: PaireProposee[];
	toAttach: LigneARattacher[];
}

/** Une ligne d'une écriture listée (projection commune de 82-3b, sans candidate ni proposition). */
export interface LigneAppariement {
	lineId: number;
	/** Rang 1-based de la ligne dans l'écriture. */
	lineOrder: number;
	accountId: number;
	accountNumber: string;
	debit: string;
	credit: string;
	vat?: VatLigneActuelle;
}

/** Une écriture de la page d'appariement. */
export interface EcritureAppariement extends EcritureJugee {
	entryNumber: number;
	entryDate: string;
	journal: Journal;
	description: string;
	reversesEntryNumber: number | null;
	reversedByEntryNumber: number | null;
	lines: LigneAppariement[];
	pairing: Appariement;
}

/** Réponse de `GET /vat-recoding/pairings`. */
export interface PageAppariement {
	firstAssessedYear: number | null;
	totals: { vatLinesToPair: number };
	entries: EcritureAppariement[];
	nextCursor: string | null;
}

/** Paramètres de `GET /vat-recoding/pairings`. */
export interface RequeteAppariement {
	from: string;
	to: string;
	cursor?: string | null;
	limit?: number;
}

/** Une paire confirmée du corps. */
export interface PaireConfirmee {
	taxLineId: number;
	vatCodeId: number;
	baseLineIds: number[];
}

/** Une écriture du corps de `POST /vat-recoding/pairings/apply`. */
export interface EcritureAApparier {
	entryId: number;
	version: number;
	pairs: PaireConfirmee[];
}

/** Corps de `POST /vat-recoding/pairings/apply`. */
export interface CorpsAppariement {
	entries: EcritureAApparier[];
	acknowledgeClosedPeriods: boolean;
}

/** Une écriture appariée : paires posées (groupes relus) et avertissements. */
export interface EcritureAppariee {
	entryId: number;
	version: number;
	pairs: { taxLineId: number; vatCodeId: number; group: number; baseLineIds: number[] }[];
	warnings?: VatEntryWarning[];
}

/** Réponse `200` du lot d'appariement. */
export interface ReponseAppariement {
	accepted: EcritureAppariee[];
	failed: EcritureRefusee[];
}
