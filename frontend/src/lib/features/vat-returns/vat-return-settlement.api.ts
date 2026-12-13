/**
 * Story tva4b-5 (AC-1, AC-4, AC-5, AC-8, AC-9, AC-11) — le client de la comptabilisation (routes
 * `…/settlement` de tva4b-1) et du paiement (`…/payment`, `…/payment/proposal` de tva4b-3) d'un
 * décompte de TVA déposé.
 *
 * Module à part de `vat-returns.api.ts` (C-5-16, patron de `vat-return-documents.api.ts`) : les
 * tests des trois écrans hôtes le simulent d'un bloc, sans toucher aux réponses qu'ils servent par
 * `vat-returns.api`. Le `POST` part en `{ retry: false }` ; `PUT` et `DELETE` ne sont jamais rejoués
 * par le client (méthodes non idempotentes, `api-client.ts`).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { getVatReturn } from './vat-returns.api';
import type {
	VatPaymentProposal,
	VatPaymentRequest,
	VatReturnDetail,
	VatSettlement,
	VatSettlementCancelled,
	VatSettlementDone,
	VatSettlementPreview,
	VatSettlementRequest,
} from './vat-returns.types';

const BASE = '/api/v1/vat-returns';

/**
 * La proposition de l'écriture de décompte, ou l'écriture passée ; avec `preview`, l'aperçu d'un
 * choix (`?date=&roundingAccountId=`, C-5-9). Un choix `null` ou absent n'entre pas dans l'adresse.
 */
export function getVatSettlement(id: number, preview?: VatSettlementPreview): Promise<VatSettlement> {
	const q = new URLSearchParams();
	if (preview?.date) q.set('date', preview.date);
	if (preview?.roundingAccountId != null) q.set('roundingAccountId', String(preview.roundingAccountId));
	const s = q.toString();
	return apiClient.get<VatSettlement>(`${BASE}/${id}/settlement${s ? `?${s}` : ''}`);
}

/** Comptabilise le décompte (`POST …/settlement`), sans rejeu. */
export function settleVatReturn(id: number, body: VatSettlementRequest): Promise<VatSettlementDone> {
	return apiClient.post<VatSettlementDone>(`${BASE}/${id}/settlement`, body, { retry: false });
}

/** Annule la comptabilisation (`DELETE …/settlement`, corps `{ version }`, sans motif : C-5-10). */
export function cancelVatSettlement(id: number, version: number): Promise<VatSettlementCancelled> {
	return apiClient.delete<VatSettlementCancelled>(`${BASE}/${id}/settlement`, { version });
}

/** La référence RF et le montant proposés depuis le PDF du portail ; n'écrit rien (C-5-8). */
export function getVatPaymentProposal(id: number): Promise<VatPaymentProposal> {
	return apiClient.get<VatPaymentProposal>(`${BASE}/${id}/payment/proposal`);
}

/** Enregistre la référence RF et le montant confirmés : le détail et ses `notices`. */
export function setVatReturnPayment(id: number, body: VatPaymentRequest): Promise<VatReturnDetail> {
	return apiClient.put<VatReturnDetail>(`${BASE}/${id}/payment`, body);
}

/** Le détail du décompte lu par le panneau de paiement (sa `version`, ses champs de paiement). */
export function readVatReturnPayment(id: number): Promise<VatReturnDetail> {
	return getVatReturn(id);
}
