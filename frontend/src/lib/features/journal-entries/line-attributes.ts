/**
 * Story 82-2b (AC-1) — le dialogue *Modifier les attributs* : fonctions pures.
 *
 * - `linesOfEntry` : les lignes de l'écriture, dans l'ordre (`lineOrder`), présentées comme
 *   des lignes de formulaire (`LineDraft`, `uid` = `id` de la ligne), pour réemployer
 *   `applyCode` / `groupFor` et `vatToPayload` de `vat-lines.ts` (81-5a) sans les recopier ;
 * - `lineAttributesRequest` : le corps du `PATCH`, **seulement ce qui a changé** (diff local),
 *   `null` sans changement (82-2a refuse en `400` une requête sans libellé ni ligne) ;
 * - `refusedLineIndex` : la ligne affichée sous laquelle va un refus du serveur — le rang
 *   `details.line` a deux sens (82-2a, AC-1 et AC-6), que le **code** départage.
 */

import Big from 'big.js';
import { lineResponseToDraft, type LineDraft } from './form-helpers';
import type {
	JournalEntryLineResponse,
	LineAttributesLineRequest,
	LineAttributesRequest,
	VatLineRequest,
	VatLineResponse
} from './journal-entries.types';
import { vatToPayload } from './vat-lines';
import { isVatRefusalCode } from './vat-refusals';

/** Les lignes de l'écriture, triées par `lineOrder`, en lignes de formulaire (`uid` = `id`). */
export function linesOfEntry(lines: readonly JournalEntryLineResponse[]): LineDraft[] {
	return lines
		.slice()
		.sort((a, b) => a.lineOrder - b.lineOrder)
		.map((l) => ({ ...lineResponseToDraft(l), uid: l.id }));
}

/** Deux montants décimaux égaux en valeur (`"1.0"` égale `"1.00"`) ; texte illisible : égalité stricte. */
function sameAmount(a: string | undefined, b: string | undefined): boolean {
	if (a === undefined || b === undefined) return a === b;
	try {
		return new Big(a).eq(new Big(b));
	} catch {
		return a === b;
	}
}

/** Vrai si le `vat` envoyable égale celui de la ligne relue (en valeur pour la base déclarée). */
export function sameVat(before: VatLineResponse | undefined, after: VatLineRequest | undefined): boolean {
	if (before === undefined || after === undefined) return before === after;
	return (
		before.codeId === after.codeId &&
		before.role === after.role &&
		before.group === after.group &&
		sameAmount(before.baseAmount, after.baseAmount) &&
		// Story 86-3b : l'activité d'une ligne d'exportation compte au « rien à faire ».
		(before.activityId ?? null) === (after.activityId ?? null)
	);
}

/**
 * Le corps du geste : `version` de la fiche, libellé s'il a changé (comparé après retrait des
 * espaces), les seules lignes changées (`vat` entier, ou `null` pour le retirer ; `projectId`
 * changé) ; `null` si rien n'a changé.
 */
export function lineAttributesRequest(
	entry: { version: number; description: string; lines: readonly JournalEntryLineResponse[] },
	drafts: readonly LineDraft[],
	description: string
): LineAttributesRequest | null {
	const out: LineAttributesRequest = { version: entry.version };
	const trimmed = description.trim();
	if (trimmed !== entry.description.trim()) out.description = trimmed;
	const items: LineAttributesLineRequest[] = [];
	for (const draft of drafts) {
		const before = entry.lines.find((l) => l.id === draft.uid);
		if (!before) continue;
		const item: LineAttributesLineRequest = { lineId: before.id };
		const vat = vatToPayload(draft);
		if (!sameVat(before.vat, vat)) item.vat = vat ?? null;
		if (draft.projectId !== before.projectId) item.projectId = draft.projectId;
		if ('vat' in item || 'projectId' in item) items.push(item);
	}
	if (items.length > 0) out.lines = items;
	return out.description === undefined && out.lines === undefined ? null : out;
}

/**
 * Les refus de **forme** du geste, dont `details.line` est le rang (1-based) dans `lines` de
 * la requête ; les autres refus de TVA (`isVatRefusalCode`) donnent le rang dans l'écriture.
 */
const REQUEST_RANK_CODES: ReadonlySet<string> = new Set(['VALIDATION_ERROR', 'VAT_ROLE_DEFERRED_NOT_SUPPORTED']);

/**
 * L'indice de la ligne **affichée** sous laquelle va un refus du serveur, ou `null` (région
 * d'alerte) :
 *
 * - refus de forme (`VALIDATION_ERROR` portant `details.line`, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`) :
 *   rang de la requête → `lineId` de l'élément envoyé (`sentLineIds`) → ligne affichée ;
 * - refus de contrôle de la TVA (les autres codes de `vat-refusals.ts`) : rang de l'écriture
 *   (`lineOrder`), soit la position de la ligne affichée, le dialogue les montrant toutes ;
 * - sans rang, rang hors bornes, ou autre code : `null`.
 */
export function refusedLineIndex(
	code: string,
	line: unknown,
	sentLineIds: readonly number[],
	displayedLineIds: readonly number[]
): number | null {
	if (typeof line !== 'number' || !Number.isInteger(line) || line < 1) return null;
	if (REQUEST_RANK_CODES.has(code)) {
		const lineId = sentLineIds[line - 1];
		if (lineId === undefined) return null;
		const i = displayedLineIds.indexOf(lineId);
		return i >= 0 ? i : null;
	}
	if (isVatRefusalCode(code)) return line <= displayedLineIds.length ? line - 1 : null;
	return null;
}
