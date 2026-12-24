/**
 * Story tva1-2b (#395, AC-1, C-2-16) — le chargeur daté, une fois pour les deux formulaires
 * datés (facture, facture fournisseur ; Story 82-1b : l'Assistant TVA n'en est plus) : date invalide sans appel,
 * réponse périmée ignorée, échec initial, échec d'un rechargement qui garde la liste, liste
 * vide reçue, liste par défaut au seul premier chargement.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const getMock = vi.fn();
vi.mock('./vat-rates.store.svelte', () => ({
	getVatRates: (date?: string) => getMock(date),
}));

import { TauxALaDate, libelleTaux, libelleTauxHorsDate } from './vat-rates-at-date.svelte';

const R = (rate: string, id = 1) => ({ id, category: 'normal', label: 'n', rate, validFrom: '2018-01-01', validTo: null, active: true, version: 1 });

/** Promesse résolue à la main : l'ordre des réponses est celui du test. */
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
	getMock.mockReset();
});

describe('chargeur daté (tva1-2b, AC-1)', () => {
	it('état initial : en chargement, aucune liste, aucune date', () => {
		const c = new TauxALaDate();
		expect(c.etat).toBe('loading');
		expect(c.liste).toEqual([]);
		expect(c.date).toBeNull();
	});

	it('date invalide (vide, incomplète, année < 1000, jour inexistant) : aucun appel', () => {
		const c = new TauxALaDate();
		for (const d of ['', '0202-01-01', '2023-02-30', '2023-1-1', null, undefined]) c.charger(d);
		expect(getMock).not.toHaveBeenCalled();
		expect(c.etat).toBe('loading');
	});

	it('date valide : un appel avec la date, la liste et sa date posées', async () => {
		getMock.mockResolvedValue([R('7.70'), R('7.70', 2), R('2.50', 3)]);
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		expect(getMock).toHaveBeenCalledWith('2023-05-01');
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.date).toBe('2023-05-01');
		expect(c.liste).toHaveLength(3);
		// Une valeur une fois (`distinctVatRates`).
		expect(c.valeurs).toEqual(['7.70', '2.50']);
	});

	it('une date invalide après une liste reçue : rien ne change, la liste reste à sa date', async () => {
		getMock.mockResolvedValue([R('7.70')]);
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		await attendre();
		c.charger('');
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(c.date).toBe('2023-05-01');
		expect(c.valeurs).toEqual(['7.70']);
	});

	it('réponse périmée ignorée : la plus ancienne revient après la plus récente', async () => {
		const a = differe<unknown>();
		const b = differe<unknown>();
		getMock.mockReturnValueOnce(a.promesse).mockReturnValueOnce(b.promesse);
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		c.charger('2026-05-01');
		b.resoudre([R('8.10')]);
		await attendre();
		a.resoudre([R('7.70')]);
		await attendre();
		expect(c.date).toBe('2026-05-01');
		expect(c.valeurs).toEqual(['8.10']);
	});

	it('échec initial : état `error`, aucune liste', async () => {
		getMock.mockRejectedValue(new Error('réseau'));
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		await attendre();
		expect(c.etat).toBe('error');
		expect(c.liste).toEqual([]);
		expect(c.date).toBeNull();
	});

	it('échec d’un rechargement : la liste affichée et sa date restent, l’échec est signalé', async () => {
		getMock.mockResolvedValueOnce([R('7.70')]).mockRejectedValueOnce(new Error('réseau'));
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		await attendre();
		c.charger('2026-05-01');
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.date).toBe('2023-05-01');
		expect(c.valeurs).toEqual(['7.70']);
		expect(c.dernierEchec).toBe(true);
	});

	it('liste vide reçue : état `loaded`, liste vide, à sa date', async () => {
		getMock.mockResolvedValue([]);
		const c = new TauxALaDate();
		c.charger('1990-05-01');
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.liste).toEqual([]);
		expect(c.date).toBe('1990-05-01');
	});

	it('liste initiale fournie par l’appelant : posée avec sa date, sans appel', () => {
		const c = new TauxALaDate({ liste: [R('8.10')], date: '2026-05-01' });
		expect(getMock).not.toHaveBeenCalled();
		expect(c.etat).toBe('loaded');
		expect(c.date).toBe('2026-05-01');
		expect(c.valeurs).toEqual(['8.10']);
	});

	it('chargerParDefaut : un appel `undefined` écrit, la liste sans date', async () => {
		getMock.mockResolvedValue([R('8.10')]);
		const c = new TauxALaDate();
		c.chargerParDefaut();
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(getMock).toHaveBeenCalledWith(undefined);
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(c.date).toBeNull();
	});

	it('chargerParDefaut ne remplace jamais une liste reçue, datée ou non', async () => {
		getMock.mockResolvedValue([R('7.70')]);
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		await attendre();
		c.chargerParDefaut();
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(c.date).toBe('2023-05-01');
	});

	it('chargerParDefaut ne part pas pendant un chargement daté en vol', async () => {
		const a = differe<unknown>();
		getMock.mockReturnValueOnce(a.promesse);
		const c = new TauxALaDate();
		c.charger('2023-05-01');
		c.chargerParDefaut();
		expect(getMock).toHaveBeenCalledTimes(1);
		a.resoudre([R('7.70')]);
		await attendre();
		expect(c.date).toBe('2023-05-01');
	});

	it('chargerParDefaut relance après un échec initial (aucune liste reçue)', async () => {
		getMock.mockRejectedValueOnce(new Error('réseau')).mockResolvedValueOnce([R('8.10')]);
		const c = new TauxALaDate();
		c.chargerParDefaut();
		await attendre();
		expect(c.etat).toBe('error');
		c.chargerParDefaut();
		await attendre();
		expect(c.etat).toBe('loaded');
		expect(getMock).toHaveBeenCalledTimes(2);
	});
});

describe('libellé d’un taux hors de la date (tva1-2b, AC-5, un seul site)', () => {
	// Story 85-4b (AC-18) : le nombre par `formatSwissRate`, le « % » du gabarit (français ici :
	// le repli), un seul `%` ; la branche sans date passe par `common-vat-rate`.
	it('le taux suivi de « (non valide au JJ.MM.AAAA) », écrit par la locale', () => {
		expect(libelleTauxHorsDate('8.10', '2023-05-01', 'fr-CH')).toBe('8,1 % (non valide au 01.05.2023)');
		expect(libelleTauxHorsDate('7.7000', '2023-05-01', 'de-CH')).toBe('7.7 % (non valide au 01.05.2023)');
	});

	it('sans date : le taux seul, par `common-vat-rate`, un seul « % »', () => {
		expect(libelleTauxHorsDate('8.10', null, 'fr-CH')).toBe('8,1 %');
		expect(libelleTauxHorsDate('8.10', null, 'fr-CH').match(/%/g)).toHaveLength(1);
	});
});

describe('libelleTaux — le taux seul (85-4b, AC-18, clé `common-vat-rate`)', () => {
	it('sans zéro final, virgule en français, point ailleurs ; entier et zéro sans décimale', () => {
		expect(libelleTaux('8.10', 'fr-CH')).toBe('8,1 %');
		expect(libelleTaux('8.10', 'de-CH')).toBe('8.1 %');
		expect(libelleTaux('8.00', 'fr-CH')).toBe('8 %');
		expect(libelleTaux('0.00', 'fr-CH')).toBe('0 %');
	});
});
