/**
 * Story 67-1b (#401, H-P2-1, AC 4) — le champ « Frais de ce rappel » d'un rappel
 * unitaire (e-mail ou manuel) : de 0 aux frais du niveau, au centime.
 *
 * Lu comme le montant d'une écriture (`readCentimesEntry`, patron des frais de
 * `/settings/dunning`) : « 1'250 » et « 7,5 » se lisent, « 1'0 » (groupe de
 * moins de trois chiffres), « 12.505 », « 1e2 » et « -5 » sont illisibles ; comparé en `Big`, jamais en `Number`. Le serveur garde la défense
 * (`400 REMINDER_FEE_AMOUNT_INVALID`).
 */

import Big from 'big.js';
import { readCentimesEntry } from '$lib/features/journal-entries/amount-entry-centimes';
import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

export type ReminderFeeReading =
	| { kind: 'ok'; payload: string; value: Big }
	| { kind: 'empty' | 'ambiguous' | 'unreadable' | 'over' };

/** Lit la saisie des frais, bornée par les frais du niveau (`levelFee`). */
export function readReminderFee(raw: string, levelFee: string): ReminderFeeReading {
	const r = readCentimesEntry(raw);
	if (r.kind !== 'clear') return { kind: r.kind };
	let value: Big;
	let max: Big;
	try {
		value = new Big(r.payload);
		max = new Big(levelFee);
	} catch {
		return { kind: 'unreadable' };
	}
	if (value.lt(0)) return { kind: 'unreadable' };
	if (value.gt(max)) return { kind: 'over' };
	return { kind: 'ok', payload: r.payload, value };
}

/** Le message d'une saisie refusée ; vide quand elle est lue. */
export function reminderFeeMessage(reading: ReminderFeeReading, levelFee: string): string {
	switch (reading.kind) {
		case 'ok':
			return '';
		case 'empty':
			return i18nMsg('reminders-fee-required', 'Indiquez les frais de ce rappel (0 pour aucun).');
		case 'over':
			return i18nMsg(
				'reminders-fee-over',
				'Les frais de ce rappel vont de 0 aux frais du niveau, { $max }.',
				{ max: formatExactAmount(levelFee) },
			);
		default:
			return amountEntryMessage(reading.kind, 2);
	}
}
