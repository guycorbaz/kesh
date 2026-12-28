/**
 * Story 41-5 (#235) — les règles des pièces d'une écriture, sans composant : ce qu'un refus du serveur
 * entraîne, le contrôle local d'un fichier et l'origine d'une pièce à rattacher. Le bloc de l'écriture, le
 * bandeau et leurs deux dialogues les partagent.
 */

import { tick } from 'svelte';
import { isApiError } from '$lib/shared/utils/api-client';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { isolateName } from '$lib/shared/utils/isolate-name';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
import { freezeCauseLabel } from './edit-permission-messages';
import { ENTRY_PIECE_MAX_BYTES, type FormerEntry } from './entry-pieces.api';
import type { EditPermission } from './journal-entries.types';

/**
 * Ce que dit un refus, tous gestes confondus :
 *
 * - `unknown` : la réponse n'est jamais arrivée (délai, coupure, tout 5xx) — le geste a pu aboutir ;
 * - `frozen` : un gel de l'écriture ; `limit` : elle a déjà cinquante pièces ; `entryGone` : elle a disparu ;
 * - `pieceGone` : la pièce a disparu ; `alreadyAttached` : elle est déjà à une écriture ;
 * - `conflict` : la pièce a changé d'écriture au même moment ;
 * - `access` : session expirée ou droit manquant ;
 * - `other` : un refus propre à ce fichier ou à cette requête.
 */
export type PieceRefusal =
	| 'unknown'
	| 'frozen'
	| 'limit'
	| 'entryGone'
	| 'pieceGone'
	| 'alreadyAttached'
	| 'conflict'
	| 'access'
	| 'other';

/** Classe le refus d'un geste sur une pièce, par le **code** du serveur. */
export function pieceRefusalOf(err: unknown): PieceRefusal {
	if (isSettlementOutcomeUnknown(err) || !isApiError(err)) return 'unknown';
	switch (err.code) {
		case 'JOURNAL_ENTRY_DOCUMENT_FROZEN':
			return 'frozen';
		case 'JOURNAL_ENTRY_DOCUMENT_LIMIT':
			return 'limit';
		case 'JOURNAL_ENTRY_DOCUMENT_NOT_FOUND':
			return 'pieceGone';
		case 'JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED':
			return 'alreadyAttached';
		case 'NOT_FOUND':
			return 'entryGone';
		case 'OPTIMISTIC_LOCK_CONFLICT':
			return 'conflict';
		default:
			return err.status === 401 || err.status === 403 ? 'access' : 'other';
	}
}

/** Ce qu'il reste à vérifier ou à refaire après un geste resté sans réponse, ou un envoi arrêté. */
export interface PieceWarningContent {
	message: string;
	/** Les fichiers qui ne sont pas partis. */
	detail?: string;
}

/** Le contrôle local d'un fichier : vide, trop grand (**au-delà** de 10 Mio), ou bon à envoyer. */
export function checkPieceFile(file: { size: number }): 'ok' | 'empty' | 'tooLarge' {
	if (file.size === 0) return 'empty';
	return file.size > ENTRY_PIECE_MAX_BYTES ? 'tooLarge' : 'ok';
}

/** « « facture.pdf » n'est pas joint : … ». */
export function pieceFileRefusalText(file: { name: string }, reason: string): string {
	return i18nMsg('journal-entries-pieces-refused', '« { $file } » n’est pas joint : { $reason }', {
		file: isolateName(file.name),
		reason,
	});
}

/** Pourquoi l'écran refuse lui-même ce fichier (vide, trop grand) ; `null` s'il est bon à envoyer. */
export function pieceFileError(file: { name: string; size: number }): string | null {
	const check = checkPieceFile(file);
	if (check === 'ok') return null;
	return pieceFileRefusalText(
		file,
		check === 'empty'
			? i18nMsg('journal-entries-pieces-empty-file', 'le fichier est vide.')
			: i18nMsg('journal-entries-pieces-too-large', 'il dépasse la taille maximale de { $mib } Mio.', {
					mib: ENTRY_PIECE_MAX_BYTES / 1_048_576,
				}),
	);
}

/** Les phrases des deux verdicts d'une écriture sur ses pièces ; `null` : rien à dire. */
export interface PieceVerdictPhrases {
	/** Joindre ou rattacher est refusé, et pourquoi. */
	attach: string | null;
	/** Une pièce jointe là ne s'effacera pas, et pourquoi : se dit **avant** l'envoi. */
	remove: string | null;
}

/**
 * Ce que l'écran dit des gels avant de joindre ou de rattacher, d'après les **deux verdicts** du serveur, jamais
 * une liste de gels. Quand joindre est refusé aussi, l'effacement ne se dit que si l'écriture porte une pièce
 * (`hasPiece`). Un verdict absent (serveur plus ancien) ne donne aucune phrase.
 */
export function pieceVerdictPhrases(permission: EditPermission | undefined, hasPiece = false): PieceVerdictPhrases {
	const attach = permission?.attachDocument;
	const remove = permission?.deleteDocument;
	const canAttach = attach?.verdict === 'allowed';
	return {
		attach:
			attach && !canAttach && attach.cause
				? i18nMsg('journal-entries-pieces-attach-refused', 'On ne peut pas joindre de pièce : { $cause }', {
						cause: freezeCauseLabel(attach.cause),
					})
				: null,
		remove:
			remove && remove.verdict !== 'allowed' && remove.cause && (canAttach || hasPiece)
				? i18nMsg(
						'journal-entries-pieces-delete-refused',
						'Une pièce jointe à cette écriture ne peut pas être effacée : { $cause }',
						{ cause: freezeCauseLabel(remove.cause) },
					)
				: null,
	};
}

/** D'où vient une pièce à rattacher : « Écriture n° 142 du 15.03.2026, « Loyer mars » ». */
export function pieceOriginLabel(former: FormerEntry): string {
	return i18nMsg('journal-entries-pieces-origin', 'Écriture n° { $number } du { $date }, « { $description } »', {
		number: String(former.number),
		date: formatSwissDate(former.date),
		description: former.description,
	});
}

/** La pièce demandée n'existe plus : ce n'est pas un échec du geste. */
export function pieceGoneMessage(fileName: string): string {
	return i18nMsg('journal-entries-pieces-gone', '« { $file } » n’existe plus : la liste a été relue.', {
		file: isolateName(fileName),
	});
}

/**
 * Avant de changer une liste : retient si le focus est dans `container`. La fonction rendue, appelée après le
 * changement, le remet sur `fallback()` si l'élément qui le tenait a disparu — sinon il tomberait sur la page. Sans faire
 * défiler : l'utilisateur peut lire ailleurs entre-temps.
 */
export function keepFocus(
	container: HTMLElement | null | undefined,
	fallback: () => HTMLElement | null | undefined,
): () => Promise<void> {
	const inside = container?.contains(document.activeElement) ?? false;
	return async () => {
		if (!inside) return;
		await tick();
		if (document.activeElement === null || document.activeElement === document.body) fallback()?.focus({ preventScroll: true });
	};
}
