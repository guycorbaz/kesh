// Story 88-1a (AC-9) — le gel de compte à l'écran : marques, droits, bornes des
// champs et corps envoyés.

import { describe, it, expect } from 'vitest';
import type { AccountResponse } from './accounts.types';
import {
	buildFreezeRequest,
	buildUnfreezeRequest,
	canFreeze,
	canUnfreeze,
	dateOutOfRange,
	freezeFieldBounds,
	freezeMarks,
	moveBackMax,
} from './freeze';

function account(o: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id: 7,
		companyId: 1,
		number: '1020',
		name: 'Banque',
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 3,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...o,
	};
}

describe('freezeMarks — les marques de la liste', () => {
	it('aucune marque pour un compte non gelé', () => {
		expect(freezeMarks(account())).toEqual([]);
	});

	it('une marque par borne posée, gel complet d’abord', () => {
		expect(
			freezeMarks(account({ frozenFullThrough: '2025-12-31', frozenAmountsThrough: '2026-03-31' })),
		).toEqual([
			{ kind: 'full', through: '2025-12-31' },
			{ kind: 'amounts', through: '2026-03-31' },
		]);
		expect(freezeMarks(account({ frozenAmountsThrough: '2026-03-31' }))).toEqual([
			{ kind: 'amounts', through: '2026-03-31' },
		]);
	});
});

describe('canFreeze / canUnfreeze — les rôles', () => {
	it('Administrateur et Comptable posent, sur un compte imputable seulement', () => {
		expect(canFreeze('Admin', account())).toBe(true);
		expect(canFreeze('Comptable', account())).toBe(true);
		expect(canFreeze('Consultation', account())).toBe(false);
		expect(canFreeze(undefined, account())).toBe(false);
		expect(canFreeze('Admin', account({ postable: false }))).toBe(false);
	});

	it('l’Administrateur seul lève, et seulement un compte gelé', () => {
		const gele = account({ frozenFullThrough: '2025-12-31' });
		expect(canUnfreeze('Admin', gele)).toBe(true);
		expect(canUnfreeze('Comptable', gele)).toBe(false);
		expect(canUnfreeze('Admin', account())).toBe(false);
		expect(canUnfreeze('Admin', account({ frozenAmountsThrough: '2026-01-31' }))).toBe(true);
	});
});

describe('freezeFieldBounds — min, max et désactivation', () => {
	it('sans borne courante : max à la veille du jour, aucun min', () => {
		expect(freezeFieldBounds(undefined, '2026-06-15')).toEqual({
			min: undefined,
			max: '2026-06-14',
			disabled: false,
		});
	});

	it('avec une borne courante : min au lendemain', () => {
		expect(freezeFieldBounds('2026-02-28', '2026-06-15')).toEqual({
			min: '2026-03-01',
			max: '2026-06-14',
			disabled: false,
		});
	});

	it('borne courante à la veille du jour : plus rien à avancer, champ désactivé', () => {
		expect(freezeFieldBounds('2026-06-14', '2026-06-15').disabled).toBe(true);
	});
});

describe('buildFreezeRequest — seuls les champs saisis', () => {
	it('n’envoie que ce qui est rempli', () => {
		expect(buildFreezeRequest({ fullThrough: '2025-12-31', amountsThrough: '' })).toEqual({
			fullThrough: '2025-12-31',
		});
		expect(buildFreezeRequest({ fullThrough: '', amountsThrough: '2026-03-31' })).toEqual({
			amountsThrough: '2026-03-31',
		});
		expect(buildFreezeRequest({ fullThrough: '', amountsThrough: '' })).toEqual({});
	});
});

describe('buildUnfreezeRequest — garder, reculer, retirer', () => {
	it('garder = absent, retirer = null, reculer = la date', () => {
		expect(
			buildUnfreezeRequest(
				{ mode: 'remove', date: '' },
				{ mode: 'moveBack', date: '2026-01-31' },
				'  Relevé corrigé ',
			),
		).toEqual({ fullThrough: null, amountsThrough: '2026-01-31', motif: 'Relevé corrigé' });
		expect(
			buildUnfreezeRequest({ mode: 'keep', date: '' }, { mode: 'remove', date: '' }, 'm'),
		).toEqual({ amountsThrough: null, motif: 'm' });
	});
});

describe('moveBackMax — au plus tard la veille de la borne et du jour', () => {
	it('la veille de la borne courante', () => {
		expect(moveBackMax('2026-03-31', '2026-06-15')).toBe('2026-03-30');
	});
	it('la veille du jour si la borne est plus tardive', () => {
		expect(moveBackMax('2026-12-31', '2026-06-15')).toBe('2026-06-14');
	});
});

describe('dateOutOfRange — la date saisie contre ses limites', () => {
	const bounds = freezeFieldBounds('2026-02-28', '2026-06-15'); // min 2026-03-01, max 2026-06-14

	it('un champ vide n’est jamais hors limites', () => {
		expect(dateOutOfRange('', bounds.min, bounds.max)).toBe(false);
	});

	it('pose : les limites sont incluses, le lendemain-moins-un et le jour même sont exclus', () => {
		expect(dateOutOfRange('2026-03-01', bounds.min, bounds.max)).toBe(false);
		expect(dateOutOfRange('2026-06-14', bounds.min, bounds.max)).toBe(false);
		expect(dateOutOfRange('2026-02-28', bounds.min, bounds.max)).toBe(true); // la borne courante
		expect(dateOutOfRange('2026-06-15', bounds.min, bounds.max)).toBe(true); // aujourd'hui
	});

	it('pose sans borne courante : seul le max compte', () => {
		const b = freezeFieldBounds(undefined, '2026-06-15');
		expect(dateOutOfRange('2000-01-01', b.min, b.max)).toBe(false);
		expect(dateOutOfRange('2026-06-15', b.min, b.max)).toBe(true);
	});

	it('recul : au plus la veille de la borne et du jour', () => {
		const max = moveBackMax('2026-03-31', '2026-06-15'); // 2026-03-30
		expect(dateOutOfRange('2026-03-30', undefined, max)).toBe(false);
		expect(dateOutOfRange('2026-03-31', undefined, max)).toBe(true); // la borne courante
		const max2 = moveBackMax('2026-12-31', '2026-06-15'); // 2026-06-14
		expect(dateOutOfRange('2026-06-14', undefined, max2)).toBe(false);
		expect(dateOutOfRange('2026-06-15', undefined, max2)).toBe(true); // aujourd'hui
	});
});
