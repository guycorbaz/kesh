import { describe, expect, it } from 'vitest';
import {
	addDaysIso,
	computeInvoiceTotal,
	computeLineTotal,
	formatInvoiceTotal,
	paymentStatusOf
} from './invoice-helpers';

describe('computeLineTotal', () => {
	it('multiplies quantity by unit price with 4 decimals', () => {
		expect(computeLineTotal('4.5', '200.00')).toBe('900.0000');
	});
	it('preserves precision across small decimals', () => {
		// Classic float trap: 0.1 + 0.2 != 0.3 — Big handles it.
		expect(computeLineTotal('0.1', '0.2')).toBe('0.0200');
	});
	it('returns 0.0000 on invalid input', () => {
		expect(computeLineTotal('abc', '10')).toBe('0.0000');
	});
});

// Story 111-7 (#1443), AC4 : table des cas du total de ligne, copiée à
// l'identique dans `crates/kesh-db/src/repositories/invoices.rs` (module de tests,
// `TABLE_TOTAL_DE_LIGNE`), qui fige l'arrondi du serveur (`round_dp(4)`, au pair).
// Changer l'arrondi de l'écran fait rougir ce test ; changer celui du serveur fait
// rougir le test Rust. Angle mort assumé : une dérive entre les deux copies ne
// rougit rien — toute modification se reporte dans les deux.
const TABLE_TOTAL_DE_LIGNE: [string, string, string][] = [
	// Égalités exactes au dix-millième : arrondi au pair.
	['0.5', '0.0001', '0.0000'],
	['1.5', '0.0003', '0.0004'],
	['0.5', '0.0003', '0.0002'], // non discriminant : demi au pair et demi vers le haut donnent 0.0002
	['2.5', '0.0001', '0.0002'],
	// Produits non équidistants : inchangés.
	['4.5', '200.00', '900.0000'],
	['0.1', '0.2', '0.0200'],
	['1', '10.0049', '10.0049'],
];

describe('111-7 — total de ligne arrondi au pair, comme le serveur', () => {
	it.each(TABLE_TOTAL_DE_LIGNE)('computeLineTotal(%s, %s) = %s', (qty, prix, attendu) => {
		expect(computeLineTotal(qty, prix)).toBe(attendu);
	});
	it.each(TABLE_TOTAL_DE_LIGNE)(
		'computeInvoiceTotal d\'une seule ligne (%s, %s) = %s',
		(qty, prix, attendu) => {
			expect(computeInvoiceTotal([{ quantity: qty, unitPrice: prix }])).toBe(attendu);
		},
	);
	it('le total somme les lignes arrondies une à une (1 × 10.0049 + 0.5 × 0.0001)', () => {
		const lines = [
			{ quantity: '1', unitPrice: '10.0049' },
			{ quantity: '0.5', unitPrice: '0.0001' },
		];
		// Serveur : 10.0049 + 0.0000 = 10.0049 (affiché 10.00) ; demi loin de zéro
		// donnerait 10.0050 (affiché 10.01).
		expect(computeInvoiceTotal(lines)).toBe('10.0049');
		expect(formatInvoiceTotal(computeInvoiceTotal(lines))).toContain('10.00');
	});
});

describe('computeInvoiceTotal', () => {
	it('sums line totals', () => {
		const lines = [
			{ quantity: '4.5', unitPrice: '200.00' },
			{ quantity: '1', unitPrice: '500.00' },
			{ quantity: '3', unitPrice: '10.00' },
		];
		expect(computeInvoiceTotal(lines)).toBe('1430.0000');
	});
	it('returns 0.0000 for empty lines', () => {
		expect(computeInvoiceTotal([])).toBe('0.0000');
	});
	// Story 49-1c (D6, T7) — une ligne de texte n'entre jamais dans le total, même si
	// elle portait des montants ; une ligne sans `lineType` est chiffrée.
	it('49-1c — ignore les lignes de texte, compte une ligne sans type', () => {
		const lines = [
			{ quantity: '1', unitPrice: '100.00' },
			{ lineType: 'comment' as const, quantity: '5', unitPrice: '999.00' },
			{ lineType: 'heading' as const, quantity: '2', unitPrice: '50.00' },
			{ lineType: 'priced' as const, quantity: '2', unitPrice: '10.00' },
		];
		expect(computeInvoiceTotal(lines)).toBe('120.0000');
	});
});

describe('formatInvoiceTotal', () => {
	it('formats with Swiss apostrophe thousand separator', () => {
		expect(formatInvoiceTotal('1500.0000')).toContain('500');
	});
	it('returns empty string on null/undefined', () => {
		expect(formatInvoiceTotal(null)).toBe('');
		expect(formatInvoiceTotal(undefined)).toBe('');
	});
});

describe('addDaysIso (#245)', () => {
	it('adds days within a month', () => {
		expect(addDaysIso('2026-07-01', 30)).toBe('2026-07-31');
	});
	it('rolls over month and year boundaries', () => {
		expect(addDaysIso('2026-12-15', 30)).toBe('2027-01-14');
	});
	it('handles leap years', () => {
		expect(addDaysIso('2028-02-28', 1)).toBe('2028-02-29');
		expect(addDaysIso('2027-02-28', 1)).toBe('2027-03-01');
	});
	it('returns the same date for 0 days (comptant)', () => {
		expect(addDaysIso('2026-07-01', 0)).toBe('2026-07-01');
	});
	it('returns input unchanged on invalid iso or non-integer days', () => {
		expect(addDaysIso('', 30)).toBe('');
		expect(addDaysIso('not-a-date', 30)).toBe('not-a-date');
		expect(addDaysIso('2026-07-01', 1.5)).toBe('2026-07-01');
	});
});

describe('paymentStatusOf — une règle pour la fiche et l’échéancier (Story 25-4-b1)', () => {
	it('payée dès que `paidAt` est posé, même avec un règlement', () => {
		expect(paymentStatusOf({ paidAt: '2026-03-05', amountSettled: '108.10' })).toBe('paid');
	});
	it('partiellement payée : un règlement, pas de `paidAt`', () => {
		expect(paymentStatusOf({ paidAt: null, amountSettled: '0.01', isOverdue: true })).toBe(
			'partial',
		);
	});
	it('`amountSettled` nul (non calculé) ne se lit pas comme un règlement', () => {
		expect(paymentStatusOf({ paidAt: null, amountSettled: null })).toBe('unpaid');
	});
	it('en retard seulement si le serveur le dit, strictement', () => {
		expect(paymentStatusOf({ paidAt: null, amountSettled: '0.00', isOverdue: true })).toBe(
			'overdue',
		);
		expect(paymentStatusOf({ paidAt: null, amountSettled: '0.00' })).toBe('unpaid');
	});
});
