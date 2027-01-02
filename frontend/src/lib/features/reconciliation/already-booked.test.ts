/**
 * Story 71-2b (#1020) — `describeTransaction`, la désignation d'une transaction dans le bilan d'un
 * lot et dans la confirmation « déjà comptabilisée » : le montant s'écrit en notation suisse, deux
 * décimales (le serveur normalise `-1450`, `-612.3`). Fichier neuf : la fonction n'avait pas de
 * test direct.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

// Story 74-2 (#1596) : le repli, variables `{ $x }` interpolées, et la clé lue relevée.
const calls: string[] = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		calls.push(key);
		return args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? ''))
			: fallback;
	},
}));

import {
	acknowledgment,
	alreadyBookedWarning,
	describeTransaction,
	isAlreadyBooked,
	isPostedByProvider,
	postedByProviderNotice,
	seenEntryIds,
} from './already-booked';
import type { ReconciliationProposal, TransactionSummary } from './reconciliation.types';

function tx(amount: string, counterpartyName: string | null = 'ACME SA'): TransactionSummary {
	return {
		bookingDate: '2026-05-15',
		valueDate: '2026-05-15',
		amount,
		currency: 'CHF',
		counterpartyName,
		details: '',
	};
}

describe('describeTransaction — montant à deux décimales (#1020)', () => {
	it('-1450 → -1’450.00 CHF (apostrophe typographique U+2019)', () => {
		expect(describeTransaction(tx('-1450'))).toBe('15.05.2026 · -1’450.00 CHF · ACME SA');
	});

	it('-612.3 → -612.30 CHF', () => {
		expect(describeTransaction(tx('-612.3'))).toContain('-612.30 CHF');
	});

	it('une fraction de centime reste à quatre décimales', () => {
		expect(describeTransaction(tx('0.0050'))).toContain('0.0050 CHF');
	});

	it('une chaîne illisible est rendue telle quelle', () => {
		expect(describeTransaction(tx('abc'))).toContain('abc CHF');
	});

	it('une contrepartie absente n’est pas nommée', () => {
		expect(describeTransaction(tx('600', null))).toBe('15.05.2026 · 600.00 CHF');
	});
});

/**
 * Story 74-2 (#1596, D6, AC10) — la réception d'un versement de prestataire déjà comptabilisée :
 * `providerPostedCount > 0` ⇔ le serveur refuse les gestes d'écriture. L'avertissement prend
 * alors la forme « versement » à la place des formes (b′) et (c′) ; la phrase (a) des écritures
 * non rapprochées la précède s'il en reste.
 */
describe('isPostedByProvider et la forme « versement » (Story 74-2, #1596)', () => {
	const VERSEMENT_UNE =
		'La réception de ce versement est déjà comptabilisée : l’écriture du versement, passée par la revue de son prestataire, est rapprochée de son côté prestataire. Kesh refuse d’en passer une seconde : rattachez cette transaction à cette écriture (« Rattacher à une écriture existante »).';
	const versementDes = (n: number) =>
		`La réception de ce versement est déjà comptabilisée : ${n} écritures de versement, passées par la revue de leur prestataire, sont rapprochées de leur côté prestataire. Kesh refuse d’en passer une autre : rattachez cette transaction à celle de son versement (« Rattacher à une écriture existante »).`;
	const NON_RAPPROCHEE_UNE =
		'Cette transaction semble déjà comptabilisée : une écriture non rapprochée du compte de la banque lui correspond. Rattachez-la (« Rattacher à une écriture existante ») plutôt que de passer une écriture : elle serait comptée deux fois.';

	/** Une proposition aux quatre nombres `[règlements, écritures, ailleurs, prestataire]`. */
	function prop(
		compte: [number, number, number, number] | null,
		journalEntryIds: number[] = [],
	): ReconciliationProposal {
		return {
			bankTransactionId: 1,
			transaction: tx('600'),
			candidates: [],
			notice: null,
			alreadyBooked: compte
				? {
						settlementCount: compte[0],
						entryCount: compte[1],
						matchedElsewhereCount: compte[2],
						providerPostedCount: compte[3],
						journalEntryIds,
					}
				: null,
		};
	}

	beforeEach(() => {
		calls.length = 0;
	});

	it('isPostedByProvider : vrai si et seulement si providerPostedCount > 0', () => {
		expect(isPostedByProvider(prop(null))).toBe(false);
		expect(isPostedByProvider(prop([0, 0, 0, 0]))).toBe(false);
		expect(isPostedByProvider(prop([0, 1, 1, 0]))).toBe(false);
		expect(isPostedByProvider(prop([0, 1, 1, 1]))).toBe(true);
		expect(isPostedByProvider(prop([0, 3, 3, 2]))).toBe(true);
	});

	it('une écriture de versement seule ⇒ la forme « versement » au singulier, à la place de (b′)', () => {
		expect(alreadyBookedWarning(prop([0, 1, 1, 1]))).toBe(VERSEMENT_UNE);
		expect(calls).toEqual(['reconciliation-labels-already-booked-provider']);
		expect(alreadyBookedWarning(prop([0, 1, 1, 1]))).not.toContain('virement');
	});

	it('deux écritures de versement ⇒ la forme au pluriel, avec leur nombre', () => {
		expect(alreadyBookedWarning(prop([0, 2, 2, 2]))).toBe(versementDes(2));
		expect(calls).toEqual(['reconciliation-labels-already-booked-provider-other']);
	});

	it('une écriture de virement ordinaire à côté d’une écriture de versement ⇒ la forme « versement » seule (D6)', () => {
		expect(alreadyBookedWarning(prop([0, 2, 2, 1]))).toBe(VERSEMENT_UNE);
		expect(calls).not.toContain('reconciliation-labels-already-booked-transfer-among-one');
	});

	it('une écriture non rapprochée de plus ⇒ la phrase (a) précède la forme « versement », à la place de (c′)', () => {
		expect(alreadyBookedWarning(prop([0, 2, 1, 1]))).toBe(`${NON_RAPPROCHEE_UNE} ${VERSEMENT_UNE}`);
		expect(calls).toEqual([
			'reconciliation-labels-already-booked-one',
			'reconciliation-labels-already-booked-provider',
		]);
	});

	it('la ligne « versement » est signalée (isAlreadyBooked)', () => {
		expect(isAlreadyBooked(prop([0, 1, 1, 1]))).toBe(true);
	});

	// #2370 (D2) — ce que la ligne a montré, et le champ du corps, omis s'il n'y a rien.
	it('seenEntryIds et acknowledgment : la liste de la ligne, omise si vide', () => {
		expect(seenEntryIds(prop([1, 1, 0, 0], [12, 7]))).toEqual([12, 7]);
		expect(acknowledgment(prop([1, 1, 0, 0], [12, 7]))).toEqual({ acknowledgedEntryIds: [12, 7] });
		for (const p of [prop(null), prop([0, 0, 0, 0])]) {
			expect(seenEntryIds(p)).toEqual([]);
			expect(acknowledgment(p)).toEqual({});
		}
	});

	it('seenEntryIds : rien pour un versement de prestataire, qui n’entre pas dans la confirmation', () => {
		expect(seenEntryIds(prop([0, 2, 1, 1], [9, 8]))).toEqual([]);
		expect(acknowledgment(prop([0, 2, 1, 1], [9, 8]))).toEqual({});
	});

	it('postedByProviderNotice : la phrase « versement » seule, ou null', () => {
		expect(postedByProviderNotice(prop([0, 2, 1, 1]))).toBe(VERSEMENT_UNE);
		expect(postedByProviderNotice(prop([0, 3, 3, 3]))).toBe(versementDes(3));
		expect(postedByProviderNotice(prop([0, 1, 1, 0]))).toBeNull();
		expect(postedByProviderNotice(prop(null))).toBeNull();
	});

	it('sonde : providerPostedCount = 0 garde la forme (b′) du virement', () => {
		expect(alreadyBookedWarning(prop([0, 1, 1, 0]))).toContain('virement');
		expect(calls).toEqual(['reconciliation-labels-already-booked-transfer']);
	});
});
