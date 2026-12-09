/**
 * Story 81-1d (#394, AC-2) — le chargeur daté des codes TVA, `CodesALaDate` (patron de
 * `TauxALaDate`) : date non stockable ignorée, un seul appel par date, réponse périmée
 * ignorée, échec qui garde la liste, `chargerParDefaut` à la date de Zurich, `recharger()`.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

const listMock = vi.fn();
vi.mock('./vat-codes.api', () => ({
	listVatCodes: (date?: string) => listMock(date),
}));

import { CodesALaDate } from './vat-codes-at-date.svelte';
import { codeDeFixture } from './jeu-suisse.test-helper';

const C = (id: number, date: string) =>
	codeDeFixture({ id, code: `C${id}`, atDate: { date, rate: '8.10', formBox: 303 } });

function differe<T>() {
	let resoudre!: (v: T) => void;
	let rejeter!: (e: unknown) => void;
	const promesse = new Promise<T>((a, b) => {
		resoudre = a;
		rejeter = b;
	});
	return { promesse, resoudre, rejeter };
}

const attendre = () => new Promise((r) => setTimeout(r, 0));

beforeEach(() => {
	listMock.mockReset();
});

describe('CodesALaDate (81-1d, AC-2)', () => {
	it('état initial : en chargement, aucune liste, aucune date', () => {
		const c = new CodesALaDate();
		expect(c.etat).toBe('loading');
		expect(c.liste).toEqual([]);
		expect(c.date).toBeNull();
		expect(c.dernierEchec).toBe(false);
	});

	it('date non stockable : aucun appel', () => {
		const c = new CodesALaDate();
		for (const d of ['', '0202-01-01', '2023-02-30', '2023-1-1', null, undefined]) c.charger(d);
		expect(listMock).not.toHaveBeenCalled();
	});

	it('date valide : un appel avec la date ; la liste (avec atDate) et sa date posées', async () => {
		listMock.mockResolvedValue([C(1, '2024-03-01')]);
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		expect(listMock).toHaveBeenCalledWith('2024-03-01');
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.date).toBe('2024-03-01');
		expect(c.liste[0].atDate?.formBox).toBe(303);
	});

	it('un seul appel par date : la date chargée, ou en vol, ne relance rien', async () => {
		listMock.mockResolvedValue([C(1, '2024-03-01')]);
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		c.charger('2024-03-01');
		await attendre();
		c.charger('2024-03-01');
		expect(listMock).toHaveBeenCalledTimes(1);
		c.charger('2023-03-01');
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it('réponse périmée ignorée : la plus ancienne revient après la plus récente', async () => {
		const a = differe<unknown>();
		const b = differe<unknown>();
		listMock.mockReturnValueOnce(a.promesse).mockReturnValueOnce(b.promesse);
		const c = new CodesALaDate();
		c.charger('2023-05-01');
		c.charger('2026-05-01');
		b.resoudre([C(2, '2026-05-01')]);
		await attendre();
		a.resoudre([C(1, '2023-05-01')]);
		await attendre();
		expect(c.date).toBe('2026-05-01');
		expect(c.liste.map((x) => x.id)).toEqual([2]);
	});

	it('échec initial : état `error`', async () => {
		listMock.mockRejectedValue(new Error('réseau'));
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		await attendre();
		expect(c.etat).toBe('error');
		expect(c.dernierEchec).toBe(false);
	});

	it('échec d’un rechargement : la liste et sa date restent, `dernierEchec` posé', async () => {
		listMock.mockResolvedValueOnce([C(1, '2024-03-01')]).mockRejectedValueOnce(new Error('réseau'));
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		await attendre();
		c.charger('2023-03-01');
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.date).toBe('2024-03-01');
		expect(c.liste.map((x) => x.id)).toEqual([1]);
		expect(c.dernierEchec).toBe(true);
	});

	describe('chargerParDefaut — horloge épinglée', () => {
		pinClock();

		it('charge à la date du jour de Zurich (5 novembre, non la veille UTC)', async () => {
			listMock.mockResolvedValue([C(1, '2026-11-05')]);
			const c = new CodesALaDate();
			c.chargerParDefaut();
			expect(listMock).toHaveBeenCalledWith('2026-11-05');
			await attendre();
			expect(c.date).toBe('2026-11-05');
		});

		it('une liste reçue, ou un chargement en vol : rien', async () => {
			listMock.mockResolvedValue([C(1, '2026-11-05')]);
			const c = new CodesALaDate();
			c.charger('2024-03-01');
			c.chargerParDefaut();
			expect(listMock).toHaveBeenCalledTimes(1);
			await attendre();
			c.chargerParDefaut();
			expect(listMock).toHaveBeenCalledTimes(1);
		});

		it('recharger() sans liste reçue : à la date de Zurich', () => {
			listMock.mockResolvedValue([]);
			new CodesALaDate().recharger();
			expect(listMock).toHaveBeenCalledWith('2026-11-05');
		});
	});

	it('recharger() relance à la date de la liste affichée, même déjà chargée', async () => {
		listMock.mockResolvedValueOnce([C(1, '2024-03-01')]).mockResolvedValueOnce([C(1, '2024-03-01'), C(2, '2024-03-01')]);
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		await attendre();
		c.recharger();
		expect(listMock).toHaveBeenLastCalledWith('2024-03-01');
		expect(listMock).toHaveBeenCalledTimes(2);
		await attendre();
		expect(c.liste.map((x) => x.id)).toEqual([1, 2]);
	});

	it('recharger() pendant un chargement en vol à D2 : la liste finit à D2, non à la date affichée D1 (L-2)', async () => {
		const d2 = differe<ReturnType<typeof C>[]>();
		listMock.mockResolvedValueOnce([C(1, '2024-03-01')]).mockReturnValue(d2.promesse);
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		await attendre();
		c.charger('2025-03-01');
		c.recharger();
		expect(listMock).toHaveBeenLastCalledWith('2025-03-01');
		d2.resoudre([C(2, '2025-03-01')]);
		await attendre();
		expect(c.date).toBe('2025-03-01');
		expect(c.liste.map((x) => x.id)).toEqual([2]);
	});

	it('recharger() en échec garde la liste et pose `dernierEchec`', async () => {
		listMock.mockResolvedValueOnce([C(1, '2024-03-01')]).mockRejectedValueOnce(new Error('réseau'));
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		await attendre();
		c.recharger();
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.liste.map((x) => x.id)).toEqual([1]);
		expect(c.dernierEchec).toBe(true);
	});

	it('un rechargement réussi efface `dernierEchec`', async () => {
		listMock
			.mockResolvedValueOnce([C(1, '2024-03-01')])
			.mockRejectedValueOnce(new Error('réseau'))
			.mockResolvedValueOnce([C(1, '2024-03-01')]);
		const c = new CodesALaDate();
		c.charger('2024-03-01');
		await attendre();
		c.recharger();
		await attendre();
		c.recharger();
		await attendre();
		expect(c.dernierEchec).toBe(false);
	});
});
