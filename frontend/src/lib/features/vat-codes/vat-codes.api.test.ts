/**
 * Story tva1-1b (#394, AC-4) — client API des codes TVA : routes, corps, et le `PUT`
 * d'un code reçu qui renvoie ses valeurs telles quelles (clé de libellé brute, part
 * déductible en chaîne, équivalences, version).
 *
 * Story 81-1c (AC-12, AC-18) : codes du jeu définitif ; `?date=` sur la liste ; `jurisdiction`
 * et `atDate` reçus ne sont jamais renvoyés.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const get = vi.fn();
const post = vi.fn();
const put = vi.fn();
const del = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: {
		get: (...a: unknown[]) => get(...a),
		post: (...a: unknown[]) => post(...a),
		put: (...a: unknown[]) => put(...a),
		delete: (...a: unknown[]) => del(...a),
	},
}));

import {
	listVatCodes,
	createVatCode,
	updateVatCode,
	deleteVatCode,
	installSwissSet,
	payloadOf,
	proposeVatCode,
} from './vat-codes.api';
import type { VatCodeResponse } from './vat-codes.types';

const TVA: VatCodeResponse = {
	id: 7,
	code: 'TVA',
	label: 'vat-code-std-tva',
	kind: 'sale',
	formBox: null,
	rateCategory: 'normal',
	methods: ['effective'],
	deductiblePct: '100.00',
	active: true,
	version: 3,
	inUse: true,
	equivalences: [{ method: 'flat_rate', equivalentCodeId: 12 }],
	jurisdiction: 'CH',
	atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
};

beforeEach(() => {
	vi.resetAllMocks();
});

describe('client API des codes TVA', () => {
	it('liste tous les codes, inactifs compris, en une lecture', async () => {
		get.mockResolvedValue([]);
		await listVatCodes();
		expect(get).toHaveBeenCalledWith('/api/v1/vat-codes?includeInactive=true');
	});

	it('liste à une date : `atDate` demandé par `?date=` (Story 81-1c, AC-12)', async () => {
		get.mockResolvedValue([]);
		await listVatCodes('2026-06-15');
		expect(get).toHaveBeenCalledWith('/api/v1/vat-codes?includeInactive=true&date=2026-06-15');
	});

	it('crée par POST et modifie par PUT avec la version', async () => {
		const p = payloadOf(TVA);
		await createVatCode(p);
		expect(post).toHaveBeenCalledWith('/api/v1/vat-codes', p);
		await updateVatCode(7, { ...p, version: 3 });
		expect(put).toHaveBeenCalledWith('/api/v1/vat-codes/7', { ...p, version: 3 });
	});

	it('supprime par DELETE avec le corps { version }', async () => {
		await deleteVatCode(7, 3);
		expect(del).toHaveBeenCalledWith('/api/v1/vat-codes/7', { version: 3 });
	});

	it('installe le jeu suisse par POST sans corps', async () => {
		await installSwissSet();
		expect(post).toHaveBeenCalledWith('/api/v1/vat-codes/swiss-set');
	});

	it('payloadOf renvoie les valeurs reçues telles quelles — label brut, part en chaîne', () => {
		expect(payloadOf(TVA)).toEqual({
			code: 'TVA',
			label: 'vat-code-std-tva',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: true,
			equivalences: [{ method: 'flat_rate', equivalentCodeId: 12 }],
		});
	});

	it('désactiver : PUT plein, label brut (jamais traduit), équivalences et version reçues', async () => {
		put.mockResolvedValue({ ...TVA, active: false, version: 4 });
		await updateVatCode(TVA.id, { ...payloadOf(TVA), active: false, version: TVA.version });
		expect(put).toHaveBeenCalledWith('/api/v1/vat-codes/7', {
			code: 'TVA',
			label: 'vat-code-std-tva',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: false,
			equivalences: [{ method: 'flat_rate', equivalentCodeId: 12 }],
			version: 3,
		});
	});
});

// Story 81-5a (AC-3) — la proposition du code d'un compte à une date (81-4b).
describe('proposeVatCode', () => {
	beforeEach(() => get.mockReset());
	it('GET /vat-codes/proposal avec le compte et la date, réponse telle quelle', async () => {
		get.mockResolvedValueOnce({ vatCodeId: 7, source: 'account', method: 'effective' });
		const r = await proposeVatCode(12, '2026-03-10');
		expect(get).toHaveBeenCalledWith('/api/v1/vat-codes/proposal?accountId=12&date=2026-03-10');
		expect(r).toEqual({ vatCodeId: 7, source: 'account', method: 'effective' });
	});
});
