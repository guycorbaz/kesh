// Story 87-3b — fabriques de vues de la transition pour les tests (formes de 87-3a, AC-6).
import type {
	VatModeTransition,
	VatTransitionLine,
	VatTransitionPiece,
	VatTransitionPosted,
	VatTransitionProposal,
	VatTransitionRedeferral,
	VatTransitionToReverse,
} from './vat-mode-transition.types';

export function ligne(over: Partial<VatTransitionLine> = {}): VatTransitionLine {
	return {
		accountId: 30,
		accountNumber: '2200',
		debit: '8.10',
		credit: '0.00',
		vat: { codeId: 7, role: 'tax', group: 1, baseAmount: '100.00' },
		...over,
	};
}

export function piece(over: Partial<VatTransitionPiece> = {}): VatTransitionPiece {
	return { kind: 'invoice', id: 11, label: 'F-2026-001', due: '108.10', lines: [ligne()], ...over };
}

export function proposal(over: Partial<VatTransitionProposal> = {}): VatTransitionProposal {
	return {
		fingerprint: 'abc',
		pieces: [piece()],
		ignored: [],
		totals: { taxDue: '-8.10', inputTax: '0.00' },
		...over,
	};
}

export function posted(over: Partial<VatTransitionPosted> = {}): VatTransitionPosted {
	return {
		postedAt: '2027-01-05T09:30:00',
		postedBy: 'admin',
		entries: [
			{ journalEntryId: 501, entryNumber: 1, pieceKind: 'invoice', pieceId: 11, pieceLabel: 'F-2026-014' },
			{ journalEntryId: 502, entryNumber: 2, pieceKind: 'supplierInvoice', pieceId: 21 },
		],
		...over,
	};
}

/** Story 87-6a2 (AC-3) — une entrée de `toReverse` (87-6a1, AC-10). */
export function aReprendre(over: Partial<VatTransitionToReverse> = {}): VatTransitionToReverse {
	return { side: 'sale', vatCodeId: 7, vatAccountId: 30, base: '100.00', tax: '8.10', ...over };
}

/** Story 87-6a2 (AC-3) — une pièce que Kesh ne re-diffère pas (`redeferral_required`). */
export function signalee(over: Partial<VatTransitionRedeferral> = {}): VatTransitionRedeferral {
	return { kind: 'invoice', id: 31, label: 'F-2025-031', reason: 'redeferral_required', toReverse: [aReprendre()], ...over };
}

export function vue(over: Partial<VatModeTransition> = {}): VatModeTransition {
	return {
		year: 2027,
		direction: 'agreed_to_received',
		reason: null,
		entryDate: '2027-01-01',
		posted: null,
		proposal: proposal(),
		blockers: [],
		...over,
	};
}
