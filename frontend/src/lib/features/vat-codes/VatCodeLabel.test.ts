/**
 * Story 86-2 (AC-11, Q-2-8, test A4, M11) — le libellé en lecture seule d'un code TVA nomme
 * l'activité d'un code d'activité, lue dans le magasin des activités ; le magasin n'est lu que si
 * le code porte une activité ; le taux montré est le taux légal à la date, jamais le taux net.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

const { activitesApi } = vi.hoisted(() => ({
	activitesApi: { listVatActivities: vi.fn(), listNetRates: vi.fn() },
}));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => activitesApi);

import VatCodeLabel from './VatCodeLabel.svelte';
import { reinitialiserActivites } from '$lib/features/vat-activities/vat-activities-store.svelte';
import { codeDeFixture } from './jeu-suisse.test-helper';

const ACT = codeDeFixture({
	id: 77,
	code: 'XYZ',
	label: 'Ventes — Conseil',
	rateCategory: 'normal',
	methods: ['net_tax_rate', 'flat_rate'],
	activityId: 123,
	atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
});
const TVA = codeDeFixture({
	id: 1,
	code: 'TVA',
	label: 'Ventes au taux normal',
	rateCategory: 'normal',
	atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
});

const texte = () => screen.getByTestId('lbl').textContent ?? '';
const unTour = () => new Promise((r) => setTimeout(r, 0));

beforeEach(() => {
	reinitialiserActivites();
	vi.clearAllMocks();
	activitesApi.listVatActivities.mockResolvedValue([
		{
			id: 123,
			activityNumber: '123',
			label: 'Conseil',
			active: true,
			inUse: true,
			version: 1,
			createdAt: '2026-01-01T00:00:00',
			updatedAt: '2026-01-01T00:00:00',
		},
	]);
	activitesApi.listNetRates.mockResolvedValue([{ year: 2026, rate: '6.20', method: 'net_tax_rate', warnings: [] }]);
});

describe('VatCodeLabel — code d’activité', () => {
	it('A4 : l’activité nommée, taux légal « 8,1 % », jamais « 6,2 » ; listNetRates jamais appelé (M11)', async () => {
		render(VatCodeLabel, { codeId: 77, codes: [TVA, ACT], testid: 'lbl' });
		await waitFor(() => expect(texte()).toContain('act. 123'));
		await tick();
		await unTour();
		expect(texte()).toBe('Ventes — Conseil, 8,1 % (XYZ · act. 123 Conseil)');
		expect(texte()).not.toContain('6,2');
		expect(activitesApi.listNetRates).not.toHaveBeenCalled();
	});

	// Revue de code P1 (L6) : un échec du chargement des activités se signale, au lieu de montrer le
	// code d'activité sans rien dire.
	it('chargement des activités en échec : le libellé le signale', async () => {
		activitesApi.listVatActivities.mockRejectedValue({ code: 'X', status: 500, message: 'panne' });
		render(VatCodeLabel, { codeId: 77, codes: [TVA, ACT], testid: 'lbl' });
		await waitFor(() => expect(texte()).toContain('(activité non chargée)'));
		expect(texte()).toContain('Ventes — Conseil, 8,1 % (XYZ)');
	});

	it('code sans activité : le magasin n’est pas lu', async () => {
		render(VatCodeLabel, { codeId: 1, codes: [TVA], testid: 'lbl' });
		await tick();
		await unTour();
		expect(texte()).toBe('Ventes au taux normal, 8,1 % (TVA · 303)');
		expect(activitesApi.listVatActivities).not.toHaveBeenCalled();
	});
});
