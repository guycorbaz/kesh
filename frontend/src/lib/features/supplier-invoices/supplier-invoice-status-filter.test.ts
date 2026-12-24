/**
 * Story 99-3 (#1584) — le filtre de statut de la liste des factures fournisseurs : fonctions pures.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape (T6 de la fiche).
 */
import { describe, it, expect } from 'vitest';
import {
	STATUSES,
	DEFAULT_SELECTION,
	parseStatusFilter,
	statusFilterParam,
	statusesToRequest,
	toggleStatus,
	isDefaultSelection,
	isEverySelection,
	isLastChecked,
} from './supplier-invoice-status-filter';

describe('parseStatusFilter — lecture de l’adresse (AC6)', () => {
	const cas: [string | null, string | null, string[]][] = [
		[null, null, ['draft', 'open', 'paid']],
		['draft', null, ['draft']],
		['draft,open', null, ['draft', 'open']],
		['paid, draft,draft', null, ['draft', 'paid']],
		['open,bogus', null, ['open']],
		['bogus', null, ['draft', 'open', 'paid']],
		['', null, ['draft', 'open', 'paid']],
		[',', null, ['draft', 'open', 'paid']],
		['DRAFT', null, ['draft', 'open', 'paid']],
		['bogus', '1', ['draft', 'open', 'paid', 'cancelled']],
		[null, '1', ['draft', 'open', 'paid', 'cancelled']],
		['draft', '1', ['draft']],
		[null, '0', ['draft', 'open', 'paid']],
		['cancelled,draft', null, ['draft', 'cancelled']],
	];
	for (const [status, cancelled, attendu] of cas) {
		it(`status=${JSON.stringify(status)} cancelled=${JSON.stringify(cancelled)} → ${attendu.join(',')} (M1, M7)`, () => {
			expect(parseStatusFilter(status, cancelled)).toEqual(attendu);
		});
	}
});

describe('statusFilterParam — écriture canonique (AC3, AC4)', () => {
	it('le défaut ne s’écrit pas (M3)', () => {
		expect(statusFilterParam(['draft', 'open', 'paid'])).toBeNull();
	});
	it('l’ordre est canonique quel que soit l’ordre reçu (M2)', () => {
		expect(statusFilterParam(['cancelled', 'open', 'draft'])).toBe('draft,open,cancelled');
	});
	it('les quatre s’écrivent en entier', () => {
		expect(statusFilterParam([...STATUSES])).toBe('draft,open,paid,cancelled');
	});
});

describe('statusesToRequest — ce qui part au serveur (AC4, AC6)', () => {
	it('le défaut envoie les trois statuts (M4)', () => {
		expect(statusesToRequest(DEFAULT_SELECTION)).toEqual(['draft', 'open', 'paid']);
	});
	it('les quatre n’envoient aucun statut (M4)', () => {
		expect(statusesToRequest([...STATUSES])).toBeUndefined();
	});
	it('un choix partiel envoie exactement ces statuts, jamais une valeur inconnue (M8)', () => {
		expect(statusesToRequest(['open', 'cancelled'])).toEqual(['open', 'cancelled']);
	});
});

describe('toggleStatus, isLastChecked (AC3, AC5)', () => {
	it('décocher Payée du défaut', () => {
		expect(toggleStatus(['draft', 'open', 'paid'], 'paid')).toEqual(['draft', 'open']);
	});
	it('cocher Annulée en plus, dans l’ordre canonique (M2)', () => {
		expect(toggleStatus(['open', 'draft'], 'cancelled')).toEqual(['draft', 'open', 'cancelled']);
	});
	it('la dernière case cochée ne se décoche pas (M6)', () => {
		expect(toggleStatus(['paid'], 'paid')).toEqual(['paid']);
		expect(isLastChecked(['paid'])).toBe(true);
		expect(isLastChecked(['paid', 'open'])).toBe(false);
	});
});

describe('isDefaultSelection, isEverySelection', () => {
	it('reconnaissent le défaut et les quatre, quel que soit l’ordre', () => {
		expect(isDefaultSelection(['paid', 'draft', 'open'])).toBe(true);
		expect(isDefaultSelection(['draft', 'open'])).toBe(false);
		expect(isEverySelection([...STATUSES])).toBe(true);
		expect(isEverySelection(['draft', 'open', 'paid'])).toBe(false);
	});
});
