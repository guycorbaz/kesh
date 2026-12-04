/**
 * Story 67-1b (#401, D31, D34) — ce que la fiche d'une facture dit des frais de
 * rappel non encaissés.
 *
 * Le montant est `unpaidReminderFees` du **détail** de la facture, jamais
 * recalculé. Le serveur ne rend ni niveau ni date : le **détail par niveau** se tire
 * de l'historique des rappels — pour chaque niveau, le rappel **non annulé** de plus
 * grand `id` (le dernier enregistré, D28), jamais la première ligne de l'historique,
 * trié par `sentAt` (un rappel manuel peut être antidaté). Les frais se cumulent d'un
 * niveau à l'autre (Project Lead, 2026-12-01).
 */

import Big from 'big.js';
import type { ReminderResponse } from '$lib/features/reminders/reminders.types';
import { dueToCentime } from './invoice-helpers';

/** Les frais du rappel qui fait foi pour un niveau. */
export interface ReminderFeeLevel {
	levelNumber: number;
	feeAmount: Big;
	sentAt: string;
}

/** Ce que la fiche montre ; `null` quand il n'y a rien à montrer. */
export interface UnpaidReminderFeesView {
	/** `unpaidReminderFees` tel que le serveur le rend. */
	amount: Big;
	/**
	 * D34 — la facture ne doit plus rien (`amountDue` rendu et ≤ 0) : les frais sont
	 * « réclamés, non payés », sans total réclamé.
	 */
	invoiceSettled: boolean;
	/**
	 * Le détail par niveau (numéro croissant), ou `null` : historique illisible, vide,
	 * ou incohérent (somme des niveaux inférieure au montant — jamais de part encaissée
	 * négative).
	 */
	levels: ReminderFeeLevel[] | null;
	/** La part déjà encaissée (`Σ niveaux − montant`), quand elle est positive. */
	collected: Big | null;
	/** Reste dû au centime + montant ; `null` sur une facture soldée ou sans reste connu. */
	totalClaimed: Big | null;
}

function readAmount(raw: string | null | undefined): Big | null {
	if (raw === null || raw === undefined) return null;
	try {
		return new Big(raw);
	} catch {
		return null;
	}
}

/**
 * Le rappel qui fait foi pour chaque niveau : non annulé, de plus grand `id`. Les
 * niveaux dont les frais sont nuls ne s'affichent pas (ils n'ajoutent rien).
 */
export function reminderFeeLevels(reminders: ReminderResponse[]): ReminderFeeLevel[] {
	const byLevel = new Map<number, ReminderResponse>();
	for (const r of reminders) {
		if (r.cancelledAt !== null) continue;
		const current = byLevel.get(r.levelNumber);
		if (!current || r.id > current.id) byLevel.set(r.levelNumber, r);
	}
	const levels: ReminderFeeLevel[] = [];
	for (const r of byLevel.values()) {
		const fee = readAmount(r.feeAmount);
		if (fee === null || !fee.gt(0)) continue;
		levels.push({ levelNumber: r.levelNumber, feeAmount: fee, sentAt: r.sentAt });
	}
	return levels.sort((a, b) => a.levelNumber - b.levelNumber);
}

/**
 * La vue des frais non encaissés d'une facture.
 *
 * @param reminders l'historique **relu avec la facture** ; `null` quand il n'est pas
 *   à jour avec elle (échec de lecture) : le montant et le total seuls.
 */
export function unpaidReminderFeesView(
	invoice: { amountDue: string | null; unpaidReminderFees?: string | null },
	reminders: ReminderResponse[] | null,
): UnpaidReminderFeesView | null {
	const amount = readAmount(invoice.unpaidReminderFees);
	if (amount === null || !amount.gt(0)) return null;
	const due = readAmount(invoice.amountDue);
	const invoiceSettled = due !== null && !due.gt(0);
	const totalClaimed =
		due !== null && !invoiceSettled ? dueToCentime(invoice.amountDue as string).plus(amount) : null;

	let levels: ReminderFeeLevel[] | null = reminders === null ? null : reminderFeeLevels(reminders);
	let collected: Big | null = null;
	if (levels !== null) {
		const sum = levels.reduce((s, l) => s.plus(l.feeAmount), new Big(0));
		if (levels.length === 0 || sum.lt(amount)) {
			// Historique vide ou périmé : aucun détail, jamais une part encaissée négative.
			levels = null;
		} else if (sum.gt(amount)) {
			collected = sum.minus(amount);
		}
	}
	return { amount, invoiceSettled, levels, collected, totalClaimed };
}
