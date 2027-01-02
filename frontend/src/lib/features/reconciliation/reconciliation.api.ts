// Story 8-4 — Client API réconciliation.

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	AcceptProposalInput,
	AcceptResponse,
	CancelReconciliationResponse,
	EntryCandidatesResponse,
	GetProposalsResponse,
	GroupCandidatesResponse,
	LinkEntryResponse,
	LinkCandidatesResponse,
	LinkResponse,
	ManualMatchResponse,
	ReconciliationTransactionResponse,
	RejectResponse,
	SplitProposalLine,
	SplitResponse,
} from './reconciliation.types';

/**
 * Story 29-9 (#649) — nombre de transactions en attente que `GET /reconciliation/proposals`
 * rend quand l'écran ne demande rien de plus : reflet de `DEFAULT_PROPOSALS_LIMIT`
 * (`crates/kesh-api/src/routes/reconciliation.rs`). Les deux valeurs se changent ensemble.
 */
export const PROPOSALS_DEFAULT_LIMIT = 100;

/**
 * Story 29-9 (#649) — le plafond que le serveur applique à `?limit=` : reflet de
 * `MAX_PROPOSALS_LIMIT` (`crates/kesh-api/src/routes/reconciliation.rs`). Au-delà, le
 * serveur rend ce plafond et non une erreur ; l'écran ne demande donc jamais plus.
 */
export const PROPOSALS_MAX_LIMIT = 500;

export async function getProposals(
	bankAccountId: number,
	limit = PROPOSALS_DEFAULT_LIMIT,
): Promise<GetProposalsResponse> {
	const qs = new URLSearchParams();
	qs.set('bankAccountId', bankAccountId.toString());
	qs.set('limit', limit.toString());
	return apiClient.get<GetProposalsResponse>(
		`/api/v1/reconciliation/proposals?${qs.toString()}`,
	);
}

export async function acceptProposals(
	bankAccountId: number,
	proposals: AcceptProposalInput[],
): Promise<AcceptResponse> {
	return apiClient.post<AcceptResponse>('/api/v1/reconciliation/accept', {
		bankAccountId,
		proposals,
	});
}

export async function rejectProposals(
	bankAccountId: number,
	bankTransactionIds: number[],
): Promise<RejectResponse> {
	return apiClient.post<RejectResponse>('/api/v1/reconciliation/reject', {
		bankAccountId,
		bankTransactionIds,
	});
}

/**
 * Story 8-5a-base FR45 — écriture manuelle (geste rebaptisé par la 34-3).
 *
 * Le compte ledger banque est résolu **serveur-side** via
 * `bank_account.journal_account_id` (foundation 8-5a-zero) — donc le
 * body NE contient PAS `bankLedgerAccountId`. Si le bank_account n'a
 * pas son journal_account_id configuré → 412 BANK_ACCOUNT_NOT_CONFIGURED
 * (le user doit configurer via la page `/bank-accounts`).
 *
 * #2370 (D2) — `acknowledgedEntryIds` : les écritures semblables que l'utilisateur a vues sur la
 * ligne ; omis si vide. Le serveur refuse d'écrire s'il en trouve une autre.
 */
export async function manualMatchTransaction(
	bankAccountId: number,
	bankTransactionId: number,
	counterpartyAccountId: number,
	description?: string,
	valueDate?: string,
	projectId?: number | null,
	acknowledgedEntryIds: number[] = [],
): Promise<ManualMatchResponse> {
	const body: Record<string, unknown> = {
		bankAccountId,
		bankTransactionId,
		counterpartyAccountId,
	};
	if (description !== undefined && description !== '') body.description = description;
	// P-L2 Pass 1 code review : filtrer `valueDate === ''` aussi (le
	// datepicker HTML retourne `''` quand vidé, et le backend ne sait
	// pas désérialiser `""` en `Option<NaiveDate>` → 422 ValidationError).
	if (valueDate !== undefined && valueDate !== '') body.valueDate = valueDate;
	// Story 19-5 — projet analytique document-level (recopié sur les 2 lignes).
	if (projectId !== undefined && projectId !== null) body.projectId = projectId;
	if (acknowledgedEntryIds.length > 0) body.acknowledgedEntryIds = acknowledgedEntryIds;
	return apiClient.post<ManualMatchResponse>(
		'/api/v1/reconciliation/manual',
		body,
	);
}

/**
 * Story 8-5a-bis FR48 — éclatement de transaction agrégée en N lignes
 * contreparties + 1 ligne banque.
 *
 * Le compte ledger banque est résolu **serveur-side** via
 * `bank_account.journal_account_id` (foundation 8-5a-zero) — donc le
 * body NE contient PAS `bankLedgerAccountId`. Si NULL → 412
 * BANK_ACCOUNT_NOT_CONFIGURED.
 *
 * #2370 (D2) — `acknowledgedEntryIds` : comme pour `manualMatchTransaction`.
 */
export async function splitTransaction(
	bankAccountId: number,
	bankTransactionId: number,
	splits: SplitProposalLine[],
	valueDate?: string,
	acknowledgedEntryIds: number[] = [],
): Promise<SplitResponse> {
	const body: Record<string, unknown> = {
		bankAccountId,
		bankTransactionId,
		splits,
	};
	if (valueDate !== undefined && valueDate !== '') body.valueDate = valueDate;
	if (acknowledgedEntryIds.length > 0) body.acknowledgedEntryIds = acknowledgedEntryIds;
	return apiClient.post<SplitResponse>('/api/v1/reconciliation/split', body);
}

/**
 * Story 25-3-b (#418) — la transaction et ce qui empêche d'annuler son
 * rapprochement. Lu **au clic**, pour une seule transaction : calculé pour
 * chaque ligne d'un import, il coûterait des milliers de requêtes.
 */
export async function getReconciliationTransaction(
	bankTransactionId: number,
): Promise<ReconciliationTransactionResponse> {
	return apiClient.get<ReconciliationTransactionResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}`,
	);
}

/**
 * Story 25-3-b (#418) — annule un rapprochement : l'écriture est
 * contre-passée (datée de l'écriture, dans son exercice — Story 53-6a), la transaction redevient à rapprocher, et le
 * règlement d'une facture est retiré.
 *
 * Story 34-11b (#972, revue P1 E1-1) — `expectUnlinkOnly` : la décision que la confirmation a
 * montrée (`unlinkOnly` de la vue). Si elle ne vaut plus au geste — l'autre côté du virement a
 * été rattaché ou annulé entre-temps —, le serveur refuse `409 RECONCILIATION_CANCEL_CHANGED`
 * et n'écrit rien.
 */
export async function cancelReconciliation(
	bankTransactionId: number,
	expectUnlinkOnly?: boolean,
): Promise<CancelReconciliationResponse> {
	return apiClient.post<CancelReconciliationResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/cancel`,
		expectUnlinkOnly === undefined ? {} : { expectUnlinkOnly },
	);
}

/**
 * Story 28-5 (#526) — annule le rejet d'une transaction : elle redevient
 * proposable à la réconciliation. Aucune écriture comptable ; le geste est
 * tracé au journal d'audit. Réponse `204` sans corps. Refus : `404`
 * (introuvable), `409 RECONCILIATION_TRANSACTION_NOT_REJECTED` (non rejetée
 * ou rapprochée), `409 RECONCILIATION_ACCOUNT_LOCKED`.
 */
export async function unrejectTransaction(bankTransactionId: number): Promise<void> {
	return apiClient.post<void>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/unreject`,
		{},
	);
}

/**
 * Story 29-8 (#670) — les règlements clients par virement, déjà saisis depuis la fiche de la
 * facture, auxquels la transaction se rattache : même compte bancaire, montant égal ou
 * dépassé de 5 centimes au plus, règlement pas encore rapproché. Triés par écart puis par
 * proximité de date ; rien n'est présélectionné.
 */
export async function getLinkCandidates(
	bankTransactionId: number,
): Promise<LinkCandidatesResponse> {
	return apiClient.get<LinkCandidatesResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/link-candidates`,
	);
}

/**
 * Story 29-8 (#670) — rattache la transaction au règlement : elle passe rapprochée en
 * pointant l'écriture du règlement, **sans aucune écriture**. Refus notable :
 * `409 RECONCILIATION_SETTLEMENT_NOT_LINKABLE` (la liste a changé — la relire).
 */
export async function linkTransaction(
	bankTransactionId: number,
	settlementId: number,
): Promise<LinkResponse> {
	return apiClient.post<LinkResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/link`,
		{ settlementId },
	);
}

/**
 * Story v017-3a (#671) — les écritures déjà passées auxquelles la transaction se rattache :
 * mouvement sur le compte du grand livre de la banque égal au montant (signé), écriture
 * non rapprochée, ni contre-passée ni contre-passation. Triées par proximité de date ; rien
 * n'est présélectionné. Chacune porte le motif qui empêcherait AUJOURD'HUI d'annuler le
 * rattachement (`cancelBlockedBy`), un instantané.
 */
export async function getEntryCandidates(
	bankTransactionId: number,
): Promise<EntryCandidatesResponse> {
	return apiClient.get<EntryCandidatesResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/entry-candidates`,
	);
}

/** Story 43-3 (#823) — les paramètres de la recherche des factures d'un règlement groupé. */
export interface GroupCandidatesQuery {
	/** Le terme cherché (nom du tiers, numéro, référence) ; vide : aucun filtre. */
	q?: string;
	/** Les factures déjà imputées, que la liste ne rend plus (50 au plus). */
	exclude?: readonly number[];
	/** Le nombre de factures rendues (50 par défaut, 100 au plus, côté serveur). */
	limit?: number;
}

/**
 * Story 43-3 (#823) — les factures qu'une transaction peut régler ensemble (Story 43-2) :
 * clients `validated` pour un crédit, fournisseur `open` pour un débit, tous tiers, datées au
 * plus tard à la borne du `POST`. Une transaction de montant nul ou hors CHF rend
 * `direction: null` et une liste vide. Refus : `404 NOT_FOUND` (transaction supprimée),
 * `404 RECONCILIATION_TRANSACTION_NOT_PENDING`, `409 BANK_ACCOUNT_CLOSED`,
 * `412 BANK_ACCOUNT_NOT_CONFIGURED`.
 *
 * `retry: false` : la recherche se relance à chaque frappe ; un échec est affiché, non rejoué.
 */
export async function getGroupCandidates(
	bankTransactionId: number,
	query: GroupCandidatesQuery = {},
): Promise<GroupCandidatesResponse> {
	const qs = new URLSearchParams();
	const q = query.q?.trim() ?? '';
	if (q !== '') qs.set('q', q);
	if (query.exclude && query.exclude.length > 0) qs.set('exclude', query.exclude.join(','));
	if (query.limit !== undefined) qs.set('limit', query.limit.toString());
	const suffix = qs.toString() === '' ? '' : `?${qs.toString()}`;
	return apiClient.get<GroupCandidatesResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/group-candidates${suffix}`,
		{ retry: false },
	);
}

/**
 * Story v017-3a (#671) — rattache la transaction à l'écriture : elle passe rapprochée en la
 * pointant, **sans aucune écriture**. Refus notable :
 * `409 RECONCILIATION_ENTRY_NOT_LINKABLE` (la liste a changé — la relire).
 */
export async function linkEntry(
	bankTransactionId: number,
	journalEntryId: number,
): Promise<LinkEntryResponse> {
	return apiClient.post<LinkEntryResponse>(
		`/api/v1/reconciliation/transactions/${bankTransactionId}/link-entry`,
		{ journalEntryId },
	);
}
