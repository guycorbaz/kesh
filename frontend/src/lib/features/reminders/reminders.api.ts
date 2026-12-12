/**
 * Client API pour l'envoi des rappels débiteurs (Story 21-6b, #231).
 *
 * Endpoints livrés par 21-5a/21-5b, tous **Comptable+** :
 * - `GET  /api/v1/dunning/reminders` : factures à rappeler, groupées par contact.
 * - `GET  /api/v1/invoices/{id}/reminder-preview?level=N` : aperçu serveur.
 * - `POST /api/v1/invoices/{id}/reminders/send` : envoi unitaire (niveau ≤ prochain).
 * - `POST /api/v1/dunning/reminders/send-batch` : envoi lot (prochain niveau, cap 20).
 * - `POST /api/v1/invoices/{id}/reminders/manual` : rappel papier.
 *
 * Aucun payload d'envoi ne porte de champ `to` (destinataire = contacts.email
 * verrouillé serveur, anti-exfiltration).
 */

import {
	apiClient,
	EMAIL_SEND_BATCH_TIMEOUT_MS,
	EMAIL_SEND_TIMEOUT_MS,
} from '$lib/shared/utils/api-client';
import type {
	ReminderListResponse,
	ReminderPreviewResponse,
	SendReminderRequest,
	ReminderResponse,
	SendReminderBatchResponse,
	ManualReminderRequest,
	DunningPauseResponse,
	PauseDunningRequest,
	ResumeDunningRequest,
} from './reminders.types';

export type {
	ReminderCandidate,
	ContactGroup,
	ReminderListResponse,
	ReminderPreviewResponse,
	SendReminderRequest,
	ReminderResponse,
	AcceptedReminder,
	FailedReminder,
	SendReminderBatchResponse,
	ManualReminderRequest,
	DunningPauseResponse,
	PauseDunningRequest,
	ResumeDunningRequest,
} from './reminders.types';

/** Factures à rappeler, groupées par débiteur. Liste vide si dunning désactivé. */
export async function listReminders(): Promise<ReminderListResponse> {
	return apiClient.get<ReminderListResponse>('/api/v1/dunning/reminders');
}

/** Aperçu serveur d'un rappel de niveau `level`. `level` toujours fourni (backend: absent → 400). */
export async function getReminderPreview(
	invoiceId: number,
	level: number,
	feeAmount?: string,
): Promise<ReminderPreviewResponse> {
	// Story 67-1b (#401) : `feeAmount` facultatif, les frais de CE rappel.
	const fee = feeAmount === undefined ? '' : `&feeAmount=${encodeURIComponent(feeAmount)}`;
	return apiClient.get<ReminderPreviewResponse>(
		`/api/v1/invoices/${invoiceId}/reminder-preview?level=${level}${fee}`,
	);
}

/** Envoi unitaire d'un rappel par e-mail (subject/body édités, 201). */
export async function sendReminder(
	invoiceId: number,
	payload: SendReminderRequest,
): Promise<ReminderResponse> {
	return apiClient.post<ReminderResponse>(
		`/api/v1/invoices/${invoiceId}/reminders/send`,
		payload,
		{ timeoutMs: EMAIL_SEND_TIMEOUT_MS },
	);
}

/** Envoi par lot (prochain niveau de chaque facture). HTTP 200 en succès partiel. */
export async function sendReminderBatch(
	invoiceIds: number[],
): Promise<SendReminderBatchResponse> {
	return apiClient.post<SendReminderBatchResponse>(
		'/api/v1/dunning/reminders/send-batch',
		{ invoiceIds },
		{ timeoutMs: EMAIL_SEND_BATCH_TIMEOUT_MS },
	);
}

/** Enregistre un rappel papier (déjà envoyé hors Kesh). `sentAt` = NaiveDateTime (bug #249). */
export async function recordManualReminder(
	invoiceId: number,
	payload: ManualReminderRequest,
): Promise<ReminderResponse> {
	return apiClient.post<ReminderResponse>(
		`/api/v1/invoices/${invoiceId}/reminders/manual`,
		payload,
	);
}

/**
 * Historique des rappels d'une facture (Story 21-6c). Tri serveur `sentAt DESC`
 * (plus récent d'abord) — ne pas re-trier côté client. Endpoint tous-rôles-auth.
 */
export async function listReminderHistory(invoiceId: number): Promise<ReminderResponse[]> {
	return apiClient.get<ReminderResponse[]>(`/api/v1/invoices/${invoiceId}/reminders`);
}

/**
 * Story 67-1b (#401, D30) — annule un rappel (Administrateur, session web seulement :
 * la route est fermée aux clés d'API). Sans corps ni `version` ; idempotente (un rappel
 * déjà annulé rend 200). Refus : `409 REMINDER_FEE_COLLECTED` tant que des frais de
 * rappel de la facture sont encaissés, `404`, `403`. Aucune écriture comptable ; la
 * version de la facture monte quand le rappel portait des frais.
 */
export async function cancelReminder(
	invoiceId: number,
	reminderId: number,
): Promise<ReminderResponse> {
	return apiClient.post<ReminderResponse>(
		`/api/v1/invoices/${invoiceId}/reminders/${reminderId}/cancel`,
		{},
	);
}

/**
 * Suspend les rappels d'une facture (Comptable+). ⚠️ Renvoie un
 * `DunningPauseResponse` (version incrémentée), PAS la facture entière —
 * ré-appliquer `{ version, dunningPausedAt, dunningPausedNote }` à l'état local.
 */
export async function pauseDunning(
	invoiceId: number,
	payload: PauseDunningRequest,
): Promise<DunningPauseResponse> {
	return apiClient.put<DunningPauseResponse>(
		`/api/v1/invoices/${invoiceId}/dunning-pause`,
		payload,
	);
}

/** Reprend les rappels d'une facture (Comptable+). Même contrainte de version que `pauseDunning`. */
export async function resumeDunning(
	invoiceId: number,
	payload: ResumeDunningRequest,
): Promise<DunningPauseResponse> {
	return apiClient.put<DunningPauseResponse>(
		`/api/v1/invoices/${invoiceId}/dunning-resume`,
		payload,
	);
}
