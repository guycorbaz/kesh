/**
 * Story tva1-1b (#394, AC-1, AC-4) — l'écran *Paramètres → Codes TVA* : liste groupée par
 * genre, case des inactifs (filtre côté client sur une lecture unique), désactivation par
 * un `PUT` plein (clé de libellé brute), suppression avec la version, *Supprimer* absent
 * d'un code employé, *Installer le jeu suisse* et son compte rendu, catégories proposées
 * sans `exempt`.
 *
 * Le nom n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
 */
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		if (k === 'vat-code-std-tva') return 'Ventes au taux normal';
		if (k === 'vat-code-std-tva-description') return 'Livraisons et prestations au taux normal';
		return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a])) : fallback;
	},
	// Story 81-1d — le sélecteur de code des équivalences lit la locale.
	i18nLocale: () => 'fr-CH',
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
const listMock = vi.fn();
const updateMock = vi.fn();
const deleteMock = vi.fn();
const installMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', async (orig) => {
	const vrai = await orig<typeof import('$lib/features/vat-codes/vat-codes.api')>();
	return {
		...vrai,
		listVatCodes: (...a: unknown[]) => listMock(...a),
		createVatCode: vi.fn(),
		updateVatCode: (...a: unknown[]) => updateMock(...a),
		deleteVatCode: (...a: unknown[]) => deleteMock(...a),
		installSwissSet: () => installMock(),
	};
});
const ratesMock = vi.fn();
vi.mock('$lib/features/vat-rates/vat-rates.api', () => ({
	listVatRates: (h: boolean) => ratesMock(h),
}));
// Story tva1-2b (#395, AC-1, C-2-11) — l'installation du jeu suisse vide le cache des taux
// des formulaires, quelle qu'en soit l'issue.
const resetCacheMock = vi.fn();
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	resetVatRatesCache: () => resetCacheMock(),
}));

import { toast } from 'svelte-sonner';
import Page from './+page.svelte';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

function code(over: Partial<VatCodeResponse>): VatCodeResponse {
	return {
		id: 1,
		code: 'TVA',
		label: 'vat-code-std-tva',
		kind: 'sale',
		formBox: null,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active: true,
		version: 2,
		inUse: false,
		equivalences: [{ method: 'flat_rate', equivalentCodeId: 2 }],
		...over,
	};
}

const CODES = [
	// Story 81-1c (AC-12, AC-13) : le chiffre déduit du taux, à la date du jour.
	code({ atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 } }),
	code({
		id: 2,
		code: 'EXPORT',
		label: 'vat-code-std-export',
		formBox: 220,
		rateCategory: null,
		methods: ['effective', 'net_tax_rate', 'flat_rate'],
		inUse: true,
		equivalences: [],
	}),
	code({
		id: 3,
		code: 'IPM',
		label: 'Mon impôt préalable',
		kind: 'purchase',
		formBox: 400,
		deductiblePct: '50.00',
		equivalences: [],
	}),
	code({ id: 4, code: 'OLD', label: 'Ancien', active: false, equivalences: [] }),
];

const q = (id: string) => document.querySelector(`[data-testid="${id}"]`) as HTMLElement | null;

beforeEach(() => {
	vi.resetAllMocks();
	listMock.mockResolvedValue(CODES);
	ratesMock.mockResolvedValue([
		{ category: 'normal' },
		{ category: 'normal' },
		{ category: 'Exempt' },
		{ category: 'reduced' },
	]);
});
afterEach(() => cleanup());

describe('écran des codes TVA', () => {
	it('lit la liste complète une fois, à la date du jour, et les taux avec l’historique', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-TVA')).not.toBeNull());
		expect(listMock).toHaveBeenCalledTimes(1);
		// Story 81-1c (AC-12) : la date du jour de Zurich, pour le chiffre déduit du taux.
		expect(listMock.mock.calls[0][0]).toMatch(/^\d{4}-\d{2}-\d{2}$/);
		expect(ratesMock).toHaveBeenCalledWith(true);
	});

	it('groupe par genre, libellé du jeu résolu, chiffre déduit du taux et description', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-TVA')).not.toBeNull());
		expect(q('vat-codes-group-sale')).not.toBeNull();
		expect(q('vat-codes-group-purchase')).not.toBeNull();
		expect(q('vat-codes-group-outside')).toBeNull();
		const tva = q('vat-codes-row-TVA')!.textContent!;
		expect(tva).toContain('Ventes au taux normal');
		// Story 81-1c (AC-13) : « déduit du taux (303 aujourd'hui) » et la description du jeu.
		expect(q('vat-codes-form-box-TVA')!.textContent).toContain('déduit du taux (303 aujourd’hui)');
		expect(q('vat-codes-description-TVA')!.textContent).toContain(
			'Livraisons et prestations au taux normal',
		);
		expect(q('vat-codes-row-IPM')!.textContent).toContain('Mon impôt préalable');
		// Un texte libre n'a pas de description ; un chiffre posé se lit tel quel.
		expect(q('vat-codes-description-IPM')).toBeNull();
		expect(q('vat-codes-form-box-IPM')!.textContent).toContain('400 —');
		// Sans valeur à la date : le chiffre déduit sans nombre.
		expect(q('vat-codes-form-box-OLD')).toBeNull();
	});

	it('les inactifs ne s’affichent qu’à la demande', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-TVA')).not.toBeNull());
		expect(q('vat-codes-row-OLD')).toBeNull();
		await fireEvent.click(q('vat-codes-show-inactive')!);
		expect(q('vat-codes-row-OLD')).not.toBeNull();
		expect(listMock).toHaveBeenCalledTimes(1);
		// Sans `atDate`, un chiffre déduit se dit sans valeur.
		expect(q('vat-codes-form-box-OLD')!.textContent).toContain('chiffre déduit du taux à la date');
	});

	it('un code employé n’offre pas Supprimer', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-EXPORT')).not.toBeNull());
		expect(q('vat-codes-delete-EXPORT')).toBeNull();
		expect(q('vat-codes-delete-TVA')).not.toBeNull();
	});

	it('désactiver : PUT plein, clé de libellé brute, équivalences et version reçues', async () => {
		updateMock.mockResolvedValue(code({ active: false }));
		render(Page);
		await waitFor(() => expect(q('vat-codes-toggle-TVA')).not.toBeNull());
		await fireEvent.click(q('vat-codes-toggle-TVA')!);
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		// `atDate` et `jurisdiction` ne sont jamais renvoyés (Story 81-1c, AC-4, AC-12).
		expect(updateMock).toHaveBeenCalledWith(1, {
			code: 'TVA',
			label: 'vat-code-std-tva',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: false,
			equivalences: [{ method: 'flat_rate', equivalentCodeId: 2 }],
			// Story 85-6b2 (AC-3) : l'attribut recopié dans le corps plein (`payloadOf`).
			reverseCharge: false,
			version: 2,
		});
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
	});

	// Story 85-6b2 (AC-3, M12) — l'attribut d'autoliquidation : une ligne de texte sous le libellé,
	// et recopié dans le corps plein d'une activation ou d'une désactivation (`payloadOf`).
	it('autoliquidation : ligne de la liste, et attribut recopié au PUT plein de la désactivation', async () => {
		const UE = code({
			id: 5,
			code: 'UE',
			label: 'Services UE',
			formBox: 221,
			rateCategory: null,
			methods: ['effective', 'net_tax_rate', 'flat_rate'],
			equivalences: [],
			reverseCharge: true,
		});
		listMock.mockResolvedValue([...CODES, UE]);
		updateMock.mockResolvedValue(UE);
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-UE')).not.toBeNull());
		expect(q('vat-codes-reverse-charge-UE')!.textContent).toContain('Autoliquidation par le preneur');
		expect(q('vat-codes-reverse-charge-TVA')).toBeNull();
		expect(q('vat-codes-reverse-charge-EXPORT')).toBeNull();
		await fireEvent.click(q('vat-codes-toggle-UE')!);
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock).toHaveBeenCalledWith(5, expect.objectContaining({ active: false, reverseCharge: true }));
	});

	it('supprimer : confirmation, puis DELETE avec la version', async () => {
		deleteMock.mockResolvedValue(undefined);
		render(Page);
		await waitFor(() => expect(q('vat-codes-delete-TVA')).not.toBeNull());
		await fireEvent.click(q('vat-codes-delete-TVA')!);
		await waitFor(() => expect(q('vat-codes-delete-confirm')).not.toBeNull());
		await fireEvent.click(q('vat-codes-delete-confirm')!);
		await waitFor(() => expect(deleteMock).toHaveBeenCalledWith(1, 2));
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
	});

	it('installer le jeu suisse : confirmation, compte rendu détaillé, rechargement', async () => {
		installMock.mockResolvedValue({
			codesInstalled: ['TVA'],
			codesSkipped: ['EXPORT', 'TVARED'],
			codesRetired: [],
			ratesInstalled: [],
			ratesSkipped: [
				{ category: 'normal', validFrom: '2018-01-01', reason: 'exists' },
				{ category: 'reduced', validFrom: '2018-01-01', reason: 'overlap' },
			],
		});
		render(Page);
		await waitFor(() => expect(q('vat-codes-install')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install')!);
		await waitFor(() => expect(q('vat-codes-install-confirm')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install-confirm')!);
		await waitFor(() => expect(q('vat-codes-install-report')).not.toBeNull());
		expect(q('vat-codes-report-codes-installed')!.textContent).toContain('TVA');
		expect(q('vat-codes-report-codes-skipped')!.textContent).toContain('TVARED');
		expect(q('vat-codes-report-rates-installed')!.textContent).toContain('aucun');
		const skipped = q('vat-codes-report-rates-skipped')!.textContent!;
		expect(skipped).toContain('déjà présent');
		expect(skipped).toContain('un taux actif de la catégorie couvre déjà la période');
		expect(skipped).toContain('01.01.2018');
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		// tva1-2b (AC-1) : les formulaires rechargent leurs listes de taux.
		expect(resetCacheMock).toHaveBeenCalled();
	});

	it('installation refusée : le cache des taux est vidé aussi (tva1-2b, AC-1)', async () => {
		installMock.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'Coupure.' });
		render(Page);
		await waitFor(() => expect(q('vat-codes-install')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install')!);
		await waitFor(() => expect(q('vat-codes-install-confirm')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install-confirm')!);
		await waitFor(() => expect(toast.error).toHaveBeenCalled());
		expect(resetCacheMock).toHaveBeenCalled();
	});

	it('catégories proposées au dialogue : sans doublon ni exempt', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-new')).not.toBeNull());
		await fireEvent.click(q('vat-codes-new')!);
		await waitFor(() => expect(q('vat-codes-field-category')).not.toBeNull());
		const values = Array.from((q('vat-codes-field-category') as HTMLSelectElement).options).map(
			(o) => o.value,
		);
		expect(values).toEqual(['normal', 'reduced']);
	});

	it('échec de lecture des catégories : dit la cause au lieu de se taire (L-3)', async () => {
		ratesMock.mockRejectedValue({ code: 'X', message: 'taux illisibles', status: 500 });
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-TVA')).not.toBeNull());
		await waitFor(() => expect(toast.error).toHaveBeenCalledWith('taux illisibles'));
	});

	it('erreur de chargement montrée', async () => {
		listMock.mockRejectedValue({ code: 'X', message: 'panne', status: 500 });
		render(Page);
		await waitFor(() => expect(q('vat-codes-load-error')?.textContent).toContain('panne'));
	});
});
