/**
 * Story 86-2 (C-2-4, M9) — le magasin des activités : un seul `GET` partagé, relecture
 * forcée, activité introuvable, remise à zéro (cache vidé, chargement en vol invalidé).
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const { listVatActivities } = vi.hoisted(() => ({ listVatActivities: vi.fn() }));
vi.mock('./vat-activities.api', () => ({ listVatActivities }));

import { ActivitesDeLaSociete, reinitialiserActivites } from './vat-activities-store.svelte';
import type { VatActivity } from './vat-activities.types';

function activite(id: number, label = 'Conseil'): VatActivity {
	return {
		id,
		activityNumber: String(12340 + id),
		label,
		active: true,
		inUse: false,
		version: 0,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	};
}

beforeEach(() => {
	reinitialiserActivites();
	vi.clearAllMocks();
});

describe('ActivitesDeLaSociete', () => {
	it('un seul GET partagé entre deux appels simultanés, puis le cache', async () => {
		listVatActivities.mockResolvedValue([activite(1)]);
		const [a, b] = await Promise.all([ActivitesDeLaSociete.charger(), ActivitesDeLaSociete.charger()]);
		expect(a).toEqual(b);
		await ActivitesDeLaSociete.charger();
		expect(listVatActivities).toHaveBeenCalledTimes(1);
		expect(ActivitesDeLaSociete.parId(1)?.label).toBe('Conseil');
	});

	it('recharger() force la relecture (M9)', async () => {
		listVatActivities.mockResolvedValueOnce([activite(1)]).mockResolvedValueOnce([activite(1, 'Renommée')]);
		await ActivitesDeLaSociete.charger();
		await ActivitesDeLaSociete.recharger();
		expect(listVatActivities).toHaveBeenCalledTimes(2);
		expect(ActivitesDeLaSociete.parId(1)?.label).toBe('Renommée');
	});

	it('activité introuvable, ou magasin non chargé : undefined, sans erreur', async () => {
		expect(ActivitesDeLaSociete.parId(9)).toBeUndefined();
		listVatActivities.mockResolvedValue([activite(1)]);
		await ActivitesDeLaSociete.charger();
		expect(ActivitesDeLaSociete.parId(9)).toBeUndefined();
	});

	it('échec du chargement : rien en cache, un appel suivant relit', async () => {
		listVatActivities.mockRejectedValueOnce(new Error('réseau')).mockResolvedValueOnce([activite(1)]);
		await expect(ActivitesDeLaSociete.charger()).rejects.toThrow();
		expect(ActivitesDeLaSociete.parId(1)).toBeUndefined();
		await ActivitesDeLaSociete.charger();
		expect(ActivitesDeLaSociete.parId(1)?.id).toBe(1);
	});

	it('reinitialiserActivites() vide le cache : la lecture suivante relit', async () => {
		listVatActivities.mockResolvedValue([activite(1)]);
		await ActivitesDeLaSociete.charger();
		reinitialiserActivites();
		expect(ActivitesDeLaSociete.parId(1)).toBeUndefined();
		await ActivitesDeLaSociete.charger();
		expect(listVatActivities).toHaveBeenCalledTimes(2);
	});

	// Revue de code P2 (L1) : l'échec d'une lecture dépassée par une plus récente ne compte pas.
	it('échec d’une lecture plus ancienne, après le succès d’une plus récente : pas en échec', async () => {
		let rejeter: (e: unknown) => void = () => {};
		listVatActivities
			.mockImplementationOnce(() => new Promise((_r, j) => (rejeter = j)))
			.mockResolvedValueOnce([activite(1)]);
		const ancienne = ActivitesDeLaSociete.recharger();
		await ActivitesDeLaSociete.recharger();
		rejeter(new Error('réseau'));
		await expect(ancienne).rejects.toThrow();
		expect(ActivitesDeLaSociete.enEchec()).toBe(false);
		expect(ActivitesDeLaSociete.parId(1)?.id).toBe(1);
	});

	it('un chargement en vol pendant la remise à zéro ne remplit pas le cache', async () => {
		let resoudre: (v: VatActivity[]) => void = () => {};
		listVatActivities.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		const enVol = ActivitesDeLaSociete.charger();
		reinitialiserActivites();
		resoudre([activite(1, 'Autre société')]);
		await enVol;
		expect(ActivitesDeLaSociete.parId(1)).toBeUndefined();
		listVatActivities.mockResolvedValueOnce([activite(2)]);
		await ActivitesDeLaSociete.charger();
		expect(listVatActivities).toHaveBeenCalledTimes(2);
		expect(ActivitesDeLaSociete.parId(2)?.id).toBe(2);
	});
});
