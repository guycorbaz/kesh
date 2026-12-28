/**
 * Story 82-1b (#396 b, c) — les fonctions pures de l'**Assistant TVA** (`VatAssistant.svelte`) :
 * lecture des montants, convention de prix de l'année (libellé du montant), codes offerts par
 * le sélecteur, corps de la requête, conversion de la réponse de la route en lignes du
 * formulaire (CHF et devise), libellé proposé et avertissements.
 *
 * ⚠️ **Aucun calcul de TVA ici** : montants, TVA et scission viennent de la route de 82-1a
 * (`POST /api/v1/journal-entries/vat-assistant`). L'écran ne fait que convertir les devises,
 * au cours de l'assistant (C-82-1-5), ligne par ligne selon la devise du compte de la ligne.
 *
 * ⚠️ **Aucun nom de code écrit en dur** : les codes se filtrent par genre, méthode et
 * juridiction (81-1c).
 *
 * ⚠️ Clés i18n `journal-entries-vat-assistant-*` : `lint-i18n-ownership` n'admet, dans le
 * dossier `journal-entries`, que les clés de ce préfixe (ou d'un espace global).
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { accountCurrency, type AccountResponse } from '$lib/features/accounts/accounts.types';
import { JURIDICTION_SUISSE, optionsDuSelecteur } from '$lib/features/vat-codes/vat-code-select';
import type { VatCodeKind, VatCodeResponse, VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import { readJournalAmount, type JournalAmountKind } from './balance';
import type { LineDraft } from './form-helpers';
import { computeChf, readRate, type FxErrorCode } from './fx';
import { foreignChf, syncDerivedChf, type LineForeign } from './fx-lines';
import type {
	Journal,
	VatAssistantKind,
	VatAssistantRequest,
	VatAssistantResponse,
	VatEntryWarning
} from './journal-entries.types';
import {
	vatWarningSegments,
	type ResolveurDActiviteDAvertissement,
	type SegmentDAvertissement
} from './vat-entry-warnings';
import type { LineVatDraft } from './vat-lines';

/**
 * La juridiction des codes que l'assistant offre : celle du seul compte de TVA désigné que la
 * route sait employer. Un code étranger rendrait le refus de 81-4b avec son rang de ligne.
 * Story 85-4b (AC-1) : la juridiction suisse du sélecteur, réemployée (aucun littéral de plus).
 */
export const ASSISTANT_JURISDICTION = JURIDICTION_SUISSE;

// ---------------------------------------------------------------------------
// Convention de prix de l'année (AC-2)
// ---------------------------------------------------------------------------

/**
 * Le genre du libellé du montant : `plain` « Montant » (non assujettie ou statut inconnu),
 * `net` « Montant HT », `gross` « Montant TTC », `vatIncluded` « Montant TVA comprise » (TDFN,
 * taux forfaitaire).
 */
export type AmountLabelKind = 'plain' | 'net' | 'gross' | 'vatIncluded';

/**
 * Le genre du libellé du montant, appliqué au statut du formulaire comme à la réponse de la
 * route : `subject` faux l'emporte ; hors méthode effective, « TVA comprise » ; en effective,
 * la convention de l'année.
 */
export function amountLabelKind(
	subject: boolean,
	method: VatMethod | null,
	pricesIncludeVat: boolean | null
): AmountLabelKind {
	if (!subject || method === null) return 'plain';
	if (method !== 'effective') return 'vatIncluded';
	return pricesIncludeVat ? 'gross' : 'net';
}

/**
 * Le statut **connu** : lu, et de la date de l'écriture (`date`). Pendant la lecture d'une
 * nouvelle date, le formulaire garde celui de la précédente, que l'assistant tient pour
 * inconnu.
 */
export function knownStatus(status: VatStatusResponse | null, entryDate: string): VatStatusResponse | null {
	return status !== null && status.date === entryDate ? status : null;
}

/** Le genre du libellé tiré du statut connu ; `plain` à statut inconnu. */
export function statusLabelKind(known: VatStatusResponse | null): AmountLabelKind {
	if (known === null) return 'plain';
	return amountLabelKind(known.subject, known.setting?.method ?? null, known.setting?.pricesIncludeVat ?? null);
}

/** Le genre du libellé tiré de la réponse de la route. */
export function responseLabelKind(r: VatAssistantResponse): AmountLabelKind {
	return amountLabelKind(r.subject, r.method, r.pricesIncludeVat);
}

/**
 * Revue de code P1 (L-4) — le statut **tenu** après l'avis « convention changée » : celui du
 * formulaire (`known`), corrigé par la réponse de la route (`subject`, `reason`, `method`,
 * `consideration`, `pricesIncludeVat`). Le sélecteur de code, la TVA facturée et le libellé du
 * montant suivent alors la convention rendue, et non le statut périmé : le second clic n'envoie
 * pas un code ou une TVA facturée qu'il cacherait. L'assistant ne lit de `setting` que `method`
 * et `pricesIncludeVat` ; les autres champs, s'il n'y avait pas de réglage, prennent des valeurs
 * neutres qui ne servent à rien d'autre.
 */
export function statusFromResponse(known: VatStatusResponse, r: VatAssistantResponse): VatStatusResponse {
	if (!r.subject || r.method === null) return { ...known, subject: r.subject, reason: r.reason, setting: null };
	const base = known.setting ?? {
		year: Number(known.date.slice(0, 4)),
		method: r.method,
		periodicity: 'quarterly' as const,
		consideration: 'agreed' as const,
		receivedAuthorizedOn: null,
		afcReference: null,
		pricesIncludeVat: false,
		roundPayableTo5ct: false
	};
	return {
		...known,
		subject: true,
		reason: r.reason,
		setting: {
			...base,
			method: r.method,
			consideration: r.consideration ?? base.consideration,
			pricesIncludeVat: r.pricesIncludeVat ?? false
		}
	};
}

/** Le libellé du montant : une clé littérale par genre (aucun gabarit). */
export function amountLabel(kind: AmountLabelKind): string {
	switch (kind) {
		case 'net':
			return i18nMsg('journal-entries-vat-assistant-amount-net', 'Montant HT');
		case 'gross':
			return i18nMsg('journal-entries-vat-assistant-amount-gross', 'Montant TTC');
		case 'vatIncluded':
			return i18nMsg('journal-entries-vat-assistant-amount-vat-included', 'Montant TVA comprise');
		default:
			return i18nMsg('journal-entries-vat-assistant-amount', 'Montant');
	}
}

/** La méthode du statut connu et assujetti, sinon `null` (toutes méthodes : la route juge). */
export function assistantMethod(known: VatStatusResponse | null): VatMethod | null {
	return known !== null && known.subject ? (known.setting?.method ?? null) : null;
}

// ---------------------------------------------------------------------------
// Lecture des montants (AC-2, règles de la 36-3)
// ---------------------------------------------------------------------------

/** La lecture d'un montant de l'assistant. */
export interface AssistantAmountReading {
	kind: JournalAmountKind;
	/** Montant normalisé (point décimal, sans apostrophe) d'une saisie claire ; `null` sinon. */
	payload: string | null;
	/** Claire et `> 0` une fois arrondie au centime. */
	usable: boolean;
}

/**
 * Le montant de la pièce, lu par la lecture du journal (`readJournalAmount`) : apostrophe des
 * milliers admise, « 1.234 » ambigu ; un montant qui s'arrondit à 0.00 au centime n'est pas
 * utilisable (la ligne de base serait nulle).
 */
export function readAssistantAmount(raw: string): AssistantAmountReading {
	const r = readJournalAmount(raw);
	if (r.kind !== 'clear') return { kind: r.kind, payload: null, usable: false };
	return { kind: 'clear', payload: r.payload, usable: r.value.round(2, Big.roundHalfUp).gt(0) };
}

/** Le refus à afficher sous le montant, ou `null` (vide ou utilisable). */
export function amountProblem(r: AssistantAmountReading): 'ambiguous' | 'unreadable' | 'below-centime' | null {
	if (r.kind === 'ambiguous' || r.kind === 'unreadable') return r.kind;
	if (r.kind === 'clear' && !r.usable) return 'below-centime';
	return null;
}

/** La TVA facturée : même lecture, `0.00` admis ; vide = absente (TVA calculée par Kesh). */
export function readInvoicedVat(raw: string): { kind: JournalAmountKind; payload: string | null } {
	const r = readJournalAmount(raw.trim() === '' ? '' : raw);
	return r.kind === 'clear' ? { kind: 'clear', payload: r.payload } : { kind: r.kind, payload: null };
}

/** Le refus à afficher sous la TVA facturée, ou `null`. */
export function invoicedVatProblem(kind: JournalAmountKind): 'ambiguous' | 'unreadable' | null {
	return kind === 'ambiguous' || kind === 'unreadable' ? kind : null;
}

// ---------------------------------------------------------------------------
// Codes offerts (AC-1, C-82-1b-11, C-82-1b-12)
// ---------------------------------------------------------------------------

/** Le genre opposé, refusé dans tous les statuts (règle 0 de 82-1a). */
function opposite(kind: VatAssistantKind): VatCodeKind {
	return kind === 'purchase' ? 'sale' : 'purchase';
}

/**
 * Les codes que la route accepte, à passer au sélecteur : juridiction `CH` ; jamais le genre
 * opposé (règle 0) ; en méthode effective connue, le seul genre exact (règle 3).
 */
export function assistantCodes(
	codes: readonly VatCodeResponse[],
	kind: VatAssistantKind,
	known: VatStatusResponse | null
): VatCodeResponse[] {
	const effective = assistantMethod(known) === 'effective';
	return codes.filter(
		(c) =>
			(c.jurisdiction ?? ASSISTANT_JURISDICTION) === ASSISTANT_JURISDICTION &&
			c.kind !== opposite(kind) &&
			(!effective || c.kind === kind)
	);
}

/**
 * Le sélecteur est-il affiché ? Masqué quand le statut connu est « non assujettie », et quand
 * aucun code du genre de l'assistant n'est valable pour la méthode (achat en TDFN ou au taux
 * forfaitaire, liste vide).
 */
export function codeSelectorShown(
	reduced: readonly VatCodeResponse[],
	kind: VatAssistantKind,
	known: VatStatusResponse | null
): boolean {
	if (known !== null && !known.subject) return false;
	const { principales } = optionsDuSelecteur(reduced, {
		kind,
		method: assistantMethod(known),
		accountType: null,
		jurisdiction: ASSISTANT_JURISDICTION,
		stored: null,
		value: null,
		exclude: null
	});
	return principales.length > 0;
}

/** Pourquoi la TVA facturée n'est pas offerte : la méthode du statut lu, ou le code affiché. */
export type InvoicedVatHiddenCause = 'method' | 'code';

/**
 * La cause qui masque la TVA facturée, ou `null` si elle est offerte (story 82-6, AC-3) :
 * `'method'` quand le statut est lu et que la méthode n'est pas effective (autre méthode, société
 * non assujettie ou année non réglée, `assistantMethod`) ; `'code'` pour un code **affiché** —
 * choisi, ou proposé par le compte (revue de code P1, L-3) — sans catégorie de taux (par exemple
 * une vente exonérée ou exportée, ou un code hors champ), que la route refuserait
 * (`VAT_ASSISTANT_NO_TAX_LINE`). Sans code affiché (« Aucune ») et statut inconnu ou effectif :
 * offerte, la route juge. La méthode se teste d'abord.
 */
export function invoicedVatHiddenCause(
	known: VatStatusResponse | null,
	shownCode: VatCodeResponse | null
): InvoicedVatHiddenCause | null {
	if (known !== null && assistantMethod(known) !== 'effective') return 'method';
	if (shownCode !== null && shownCode.rateCategory === null) return 'code';
	return null;
}

// ---------------------------------------------------------------------------
// Requête (AC-3)
// ---------------------------------------------------------------------------

/** Le résultat remis au formulaire par `onApply` (AC-1, AC-3). */
export interface VatAssistantResult {
	lines: LineDraft[];
	description: string;
	/** « Achats » à l'achat, « Ventes » à la vente. */
	journal: Journal;
	/**
	 * Rappel facultatif : les lignes sont-elles entrées dans le brouillon ? Le formulaire
	 * l'appelle une fois (`true` à l'insertion, `false` à l'abandon) ; un second appel est ignoré.
	 */
	settled?: (applied: boolean) => void;
}

/** La saisie de l'assistant, telle qu'elle part. */
export interface AssistantInput {
	kind: VatAssistantKind;
	date: string;
	accountId: number;
	counterpartyAccountId: number;
	/** Le code choisi **et affiché** ; `null` : proposé par le compte (omis). */
	vatCodeId: number | null;
	/** Montant normalisé. */
	amount: string;
	/** TVA facturée normalisée, **affichée** ; `null` : omise. */
	invoicedVat: string | null;
}

/** Le corps de la requête : `vatCodeId` et `invoicedVat` omis s'ils sont `null`. */
export function buildAssistantRequest(i: AssistantInput): VatAssistantRequest {
	const body: VatAssistantRequest = {
		kind: i.kind,
		date: i.date,
		accountId: i.accountId,
		counterpartyAccountId: i.counterpartyAccountId,
		amount: i.amount
	};
	if (i.vatCodeId !== null) body.vatCodeId = i.vatCodeId;
	if (i.invoicedVat !== null) body.invoicedVat = i.invoicedVat;
	return body;
}

// ---------------------------------------------------------------------------
// Conversion de la réponse (AC-3, AC-5)
// ---------------------------------------------------------------------------

/** Refus de la conversion : une ligne rendue sur un compte d'une autre devise. */
export type AssistantConversionError = 'TWO_CURRENCIES' | FxErrorCode;

/** `"0.00"` (ou zéro) devient `''` : le côté vide d'une ligne du formulaire. */
function field(v: string): string {
	try {
		return new Big(v).eq(0) ? '' : v;
	} catch {
		return v;
	}
}

/** Le `vat` d'une ligne insérée : code **choisi** (C-82-1b-7), provenance tirée de `codeSource`. */
function vatDraft(r: VatAssistantResponse, l: VatAssistantResponse['lines'][number]): LineVatDraft | undefined {
	if (!l.vat) return undefined;
	return {
		codeId: l.vat.codeId,
		role: l.vat.role,
		group: l.vat.group,
		baseAmount: '',
		source: 'chosen',
		provenance: r.codeSource === 'account' || r.codeSource === 'equivalence' ? r.codeSource : null,
		storedCodeId: null,
		activityId: null
	};
}

/**
 * Les lignes du formulaire tirées de la réponse, **sans `uid`** (le formulaire les attribue).
 *
 * - En CHF (`fx` nul) : montants tels quels, le côté `0.00` vidé.
 * - En devise : les montants rendus sont dans la devise de la pièce ; une ligne sur un compte
 *   en devise porte `foreign { amount, side, rate }` et son CHF `syncDerivedChf` ; une ligne
 *   sur un compte CHF (la ligne de TVA toujours) reçoit `computeChf(montant, cours)` marquée
 *   `chfFromForeign`. Une ligne sur un compte d'une **autre** devise : `TWO_CURRENCIES` ; une
 *   ligne CHF qui s'arrondit à 0.00 : `FX_LINE_ROUNDS_TO_ZERO`. Rien n'est inséré alors.
 */
export function responseToDrafts(
	r: VatAssistantResponse,
	accounts: readonly AccountResponse[],
	fx: { template: LineForeign } | null
): { lines: LineDraft[] } | { error: AssistantConversionError } {
	const out: LineDraft[] = [];
	const rate = fx === null ? null : readRate(fx.template.rate);
	if (fx !== null && (rate === null || rate === 'empty')) return { error: 'FX_VALUE_OUT_OF_RANGE' };
	for (const l of r.lines) {
		const vat = vatDraft(r, l);
		const base: LineDraft = { accountId: l.accountId, debit: '', credit: '', projectId: null };
		if (vat) base.vat = vat;
		if (fx === null || rate === null || rate === 'empty') {
			out.push({ ...base, debit: field(l.debit), credit: field(l.credit) });
			continue;
		}
		const side: 'debit' | 'credit' = field(l.debit) !== '' ? 'debit' : 'credit';
		const amount = side === 'debit' ? l.debit : l.credit;
		const account = accounts.find((a) => a.id === l.accountId);
		const currency = account ? accountCurrency(account) : null;
		const rateStr = rate.toFixed();
		if (currency !== null && currency !== fx.template.currency) return { error: 'TWO_CURRENCIES' };
		if (currency !== null) {
			const draft: LineDraft = { ...base, foreign: { ...fx.template, amount, side, rate: rateStr } };
			const chf = draft.foreign ? foreignChf(draft.foreign) : null;
			if (chf === null || !chf.ok) return { error: chf?.ok === false ? chf.error : 'FX_VALUE_OUT_OF_RANGE' };
			out.push(syncDerivedChf(draft));
			continue;
		}
		const chf = computeChf(amount, rate);
		if (!chf.ok) return { error: chf.error };
		const value = chf.value.toFixed(2);
		out.push({
			...base,
			debit: side === 'debit' ? value : '',
			credit: side === 'credit' ? value : '',
			chfFromForeign: { rate: rateStr }
		});
	}
	return { lines: out };
}

// ---------------------------------------------------------------------------
// Libellé proposé et avertissements (AC-3)
// ---------------------------------------------------------------------------

/** « Achat » / « Vente » : le nom du genre (choix et libellé sans code). */
export function kindLabel(kind: VatAssistantKind): string {
	return kind === 'purchase'
		? i18nMsg('journal-entries-vat-assistant-kind-purchase', 'Achat')
		: i18nMsg('journal-entries-vat-assistant-kind-sale', 'Vente');
}

/**
 * Le libellé proposé : « Achat — {code} » / « Vente — {code} », `code` = le code court du code
 * retenu (`#id` s'il n'est pas dans la liste) ; sans code, « Achat » / « Vente ».
 */
export function assistantDescription(
	kind: VatAssistantKind,
	vatCodeId: number | null,
	codes: readonly VatCodeResponse[]
): string {
	if (vatCodeId === null) return kindLabel(kind);
	const code = codes.find((c) => c.id === vatCodeId)?.code ?? `#${vatCodeId}`;
	return kind === 'purchase'
		? i18nMsg('journal-entries-vat-assistant-description-purchase', 'Achat — { $code }', { code })
		: i18nMsg('journal-entries-vat-assistant-description-sale', 'Vente — { $code }', { code });
}

/**
 * Les avertissements de la réponse, par la table de 81-5a (`vatWarningText`) : les lignes de la
 * réponse remplacent celles du brouillon dans leur ordre, si bien que le rang rendu est celui
 * du formulaire (identité). En devise, les montants sont ceux de la pièce : la phrase est
 * suivie du code ISO entre parenthèses (C-82-1b-10). `warnings` absent vaut liste vide.
 */
export function assistantWarningTexts(
	warnings: readonly VatEntryWarning[] | undefined,
	lineCount: number,
	currency: string | null,
	parId?: ResolveurDActiviteDAvertissement,
	peutAllerAuxActivites = false
): string[] {
	return assistantWarningSegments(warnings, lineCount, currency, parId, peutAllerAuxActivites).map(
		(segments) => segments.map((s) => s.texte).join('')
	);
}

/**
 * Story 86-3 (AC-14, règle VO7) — les mêmes avertissements en morceaux (`vatWarningSegments`) :
 * la liste de l'assistant, seule ligne de texte de la saisie, lie les noms du chemin
 * *Paramètres → TVA → Activités* pour l'Administrateur. La devise suit, comme au texte.
 */
export function assistantWarningSegments(
	warnings: readonly VatEntryWarning[] | undefined,
	lineCount: number,
	currency: string | null,
	parId?: ResolveurDActiviteDAvertissement,
	peutAllerAuxActivites = false
): SegmentDAvertissement[][] {
	const identity = Array.from({ length: lineCount }, (_, i) => i);
	return (warnings ?? []).map((w) => {
		const segments = vatWarningSegments(w, identity, parId, peutAllerAuxActivites);
		return currency === null ? segments : [...segments, { texte: ` (${currency})` }];
	});
}
