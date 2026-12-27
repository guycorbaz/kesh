// Story tva1-3 (AC-15) — l'écran *Paramètres → TVA* : statut du jour, listes, dialogue
// d'année (périodicités filtrées par méthode, taux forfaitaire non offert hors
// association, champs du reçu), simulation puis avertissements groupés avec motif
// exigé, refus traduit par son code.
//
// ⛔ `isApiError` n'est pas mocké : une erreur simulée porte `code` ET `status`.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import type { VatSettingsResponse, VatStatusResponse } from './vat-settings.types';

const { api, settings } = vi.hoisted(() => ({
	api: {
		getVatSettings: vi.fn(),
		getVatStatus: vi.fn(),
		createRegistration: vi.fn(),
		updateRegistration: vi.fn(),
		deleteRegistration: vi.fn(),
		putYear: vi.fn(),
		deleteYear: vi.fn(),
	},
	settings: { fetchCompanyCurrent: vi.fn() },
}));

vi.mock('./vat-settings.api', () => api);
vi.mock('$lib/features/settings/settings.api', () => settings);

import VatSettingsScreen from './VatSettingsScreen.svelte';

function donnees(flatRateAllowed = false): VatSettingsResponse {
	return {
		registrations: [
			{
				id: 1,
				registeredFrom: '2031-01-01',
				registeredTo: null,
				vatNumber: 'CHE109322551',
				vatNumberFormatted: 'CHE-109.322.551',
				version: 0,
			},
		],
		years: [
			{
				year: 2031,
				method: 'effective',
				periodicity: 'quarterly',
				consideration: 'agreed',
				receivedAuthorizedOn: null,
				afcReference: null,
				pricesIncludeVat: false,
				roundPayableTo5ct: true,
				version: 0,
				registration: 'full',
			},
		],
		rules: {
			periodicitiesByMethod: {
				effective: ['monthly', 'quarterly', 'yearly'],
				net_tax_rate: ['half_yearly', 'yearly'],
				flat_rate: ['monthly', 'quarterly', 'half_yearly', 'yearly'],
			},
			flatRateAllowed,
		},
	};
}

const assujettie: VatStatusResponse = {
	date: '2031-06-15',
	subject: true,
	reason: null,
	registration: { id: 1, registeredFrom: '2031-01-01', registeredTo: null },
	setting: {
		year: 2031,
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'agreed',
		receivedAuthorizedOn: null,
		afcReference: null,
		pricesIncludeVat: false,
		roundPayableTo5ct: false,
	},
};

beforeEach(() => {
	for (const f of Object.values(api)) f.mockReset();
	api.getVatSettings.mockResolvedValue(donnees());
	api.getVatStatus.mockResolvedValue(assujettie);
	settings.fetchCompanyCurrent.mockResolvedValue({ company: { ideNumber: 'CHE109322551' } });
});

function options(testid: string): string[] {
	const select = screen.getByTestId(testid) as HTMLSelectElement;
	return [...select.options].map((o) => o.value);
}

describe('VatSettingsScreen', () => {
	it('statut du jour, inscription et année', async () => {
		render(VatSettingsScreen);
		const statut = await screen.findByTestId('vat-settings-status');
		expect(statut.dataset.subject).toBe('true');
		expect(statut.textContent).toContain('Assujettie — Méthode effective, Trimestriel');
		expect(statut.textContent).toContain('15.06.2031');
		expect(screen.getByTestId('vat-settings-registration-row').textContent).toContain(
			'CHE-109.322.551 TVA',
		);
		expect(screen.getByTestId('vat-settings-registration-row').textContent).toContain('en cours');
		expect(screen.getByTestId('vat-settings-year-row').textContent).toContain('Entière');
	});

	it('non assujettie, listes vides', async () => {
		api.getVatSettings.mockResolvedValue({ ...donnees(), registrations: [], years: [] });
		api.getVatStatus.mockResolvedValue({
			...assujettie,
			subject: false,
			reason: 'not_registered',
			registration: null,
			setting: null,
		});
		render(VatSettingsScreen);
		const statut = await screen.findByTestId('vat-settings-status');
		expect(statut.textContent).toContain('Non assujettie (aucune inscription)');
		expect(screen.getByTestId('vat-settings-registrations-empty')).toBeTruthy();
		expect(screen.getByTestId('vat-settings-years-empty')).toBeTruthy();
	});

	it('le dialogue filtre les périodicités et n’offre pas le taux forfaitaire hors association', async () => {
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		expect(options('vat-settings-year-method-select')).toEqual(['effective', 'net_tax_rate']);
		expect(screen.getByTestId('vat-settings-flat-rate-hint')).toBeTruthy();
		expect(options('vat-settings-year-periodicity-select')).toEqual(['monthly', 'quarterly', 'yearly']);
		await fireEvent.change(screen.getByTestId('vat-settings-year-method-select'), {
			target: { value: 'net_tax_rate' },
		});
		expect(options('vat-settings-year-periodicity-select')).toEqual(['half_yearly', 'yearly']);
		// Les champs d'autorisation n'apparaissent qu'en mode reçu.
		expect(screen.queryByTestId('vat-settings-year-authorized-on')).toBeNull();
		await fireEvent.change(screen.getByTestId('vat-settings-year-consideration-select'), {
			target: { value: 'received' },
		});
		expect(screen.getByTestId('vat-settings-year-authorized-on')).toBeTruthy();
	});

	it('une association se voit offrir le taux forfaitaire', async () => {
		api.getVatSettings.mockResolvedValue(donnees(true));
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		expect(options('vat-settings-year-method-select')).toContain('flat_rate');
		expect(screen.queryByTestId('vat-settings-flat-rate-hint')).toBeNull();
	});

	it('simulation, avertissements groupés, motif exigé, puis enregistrement réel', async () => {
		api.putYear
			.mockResolvedValueOnce({
				warnings: [
					{ code: 'MID_YEAR_CHANGE', nature: 'exception', params: { year: 2031 } },
					{ code: 'NET_TAX_RATE_THRESHOLDS', nature: 'to_verify', params: { year: 2031 } },
				],
			})
			.mockResolvedValueOnce({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		await fireEvent.change(screen.getByTestId('vat-settings-year-method-select'), {
			target: { value: 'net_tax_rate' },
		});
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await screen.findByTestId('vat-settings-warnings');
		expect(api.putYear).toHaveBeenCalledWith(
			2031,
			expect.objectContaining({ method: 'net_tax_rate', periodicity: 'half_yearly', version: 0 }),
			true,
		);
		expect(screen.getByTestId('vat-settings-warnings-exception').textContent).toContain(
			'Exception — un motif est exigé',
		);
		expect(screen.getByTestId('vat-settings-warnings-to_verify')).toBeTruthy();
		// Sans motif : refusé avant l'envoi.
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		expect(screen.getByTestId('vat-settings-error').textContent).toContain('motif');
		expect(api.putYear).toHaveBeenCalledTimes(1);
		await fireEvent.input(screen.getByTestId('vat-settings-reason'), {
			target: { value: "Décision de l'AFC" },
		});
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
		expect(api.putYear).toHaveBeenLastCalledWith(
			2031,
			expect.objectContaining({ reason: "Décision de l'AFC" }),
			false,
		);
	});

	it('sans avertissement, la simulation enchaîne sur l’enregistrement', async () => {
		api.createRegistration.mockResolvedValue({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-registration-new'));
		expect((screen.getByTestId('vat-settings-registration-number') as HTMLInputElement).value).toBe(
			'CHE109322551',
		);
		await fireEvent.input(screen.getByTestId('vat-settings-registration-from'), {
			target: { value: '2040-01-01' },
		});
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.createRegistration).toHaveBeenCalledTimes(2));
		expect(api.createRegistration.mock.calls[0][1]).toBe(true);
		expect(api.createRegistration.mock.calls[1][1]).toBe(false);
	});

	it('un refus VAT_* est traduit par son code ; un conflit de version recharge', async () => {
		api.createRegistration.mockRejectedValue({
			code: 'VAT_REGISTRATION_OVERLAP',
			status: 409,
			message: 'texte du serveur',
		});
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-registration-new'));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		const erreur = await screen.findByTestId('vat-settings-error');
		expect(erreur.textContent).toBe('Cette inscription chevauche une autre inscription.');

		api.putYear.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'Version périmée.',
		});
		const avant = api.getVatSettings.mock.calls.length;
		await fireEvent.click(screen.getByTestId('vat-settings-cancel'));
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() =>
			expect(screen.getByTestId('vat-settings-error').textContent).toBe('Version périmée.'),
		);
		expect(api.getVatSettings.mock.calls.length).toBeGreaterThan(avant);
	});

	it('après un conflit de version, le nouvel essai porte la version à jour (revue P1, L2)', async () => {
		const aJour = donnees();
		aJour.years[0].version = 3;
		api.getVatSettings.mockResolvedValueOnce(donnees()).mockResolvedValue(aJour);
		api.putYear
			.mockRejectedValueOnce({
				code: 'OPTIMISTIC_LOCK_CONFLICT',
				status: 409,
				message: 'Version périmée.',
			})
			.mockResolvedValue({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() =>
			expect(screen.getByTestId('vat-settings-error').textContent).toBe('Version périmée.'),
		);
		expect(api.putYear).toHaveBeenLastCalledWith(2031, expect.objectContaining({ version: 0 }), true);
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(3));
		expect(api.putYear.mock.calls[1]).toEqual([2031, expect.objectContaining({ version: 3 }), true]);
		expect(api.putYear.mock.calls[2]).toEqual([2031, expect.objectContaining({ version: 3 }), false]);
	});

	it("une année en taux forfaitaire d'une société qui n'est plus Association garde sa méthode (revue P1, L3)", async () => {
		const d = donnees(false);
		d.years[0].method = 'flat_rate';
		d.years[0].periodicity = 'yearly';
		api.getVatSettings.mockResolvedValue(d);
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		expect(options('vat-settings-year-method-select')).toContain('flat_rate');
		expect((screen.getByTestId('vat-settings-year-method-select') as HTMLSelectElement).value).toBe(
			'flat_rate',
		);
		// revue P2, L-1 : pas d'aide « n'est pas offert » à côté d'un taux forfaitaire offert
		expect(screen.queryByTestId('vat-settings-flat-rate-hint')).toBeNull();
	});
});

// Story 82-3c (AC-1) — le lien vers l'écran du recodage, sous le tableau des années.
describe('VatSettingsScreen — lien « Recoder la TVA des écritures » (82-3c)', () => {
	it('visible quand au moins une année est réglée', async () => {
		render(VatSettingsScreen);
		const lien = await screen.findByTestId('vat-settings-recoding-link');
		expect(lien.getAttribute('href')).toBe('/journal-entries/vat-recoding');
	});

	it('absent sans année réglée', async () => {
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [] });
		render(VatSettingsScreen);
		await screen.findByTestId('vat-settings-years-empty');
		expect(screen.queryByTestId('vat-settings-recoding-link')).toBeNull();
	});
});

// Story 111-10 (#2200) — année vidée ou non entière : refus à l'écran, avis sous le champ (motif de
// la 111-6). Le dialogue n'est pas un `<form>` : le vidé comme le non entier atteignent le code.
describe('VatSettingsScreen — année vidée ou non entière (Story 111-10, #2200)', () => {
	async function ouvrirAnnee() {
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		return screen.getByTestId('vat-settings-year-year') as HTMLInputElement;
	}

	// M14 (garde d'enregistrer retirée)
	it('(l) année vidée : ni simulation ni enregistrement, avis sous le champ', async () => {
		const champ = await ouvrirAnnee();
		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		expect(api.putYear).not.toHaveBeenCalled();
		const avis = await screen.findByTestId('vat-settings-year-error');
		expect(avis.id).toBe('vat-settings-year-error');
		expect(avis.closest('label')).toBeNull();
		expect(champ.getAttribute('aria-invalid')).toBe('true');
		expect(champ.getAttribute('aria-describedby')).toBe('vat-settings-year-error');
	});

	it('(l) année non entière (1.5) : même refus', async () => {
		const champ = await ouvrirAnnee();
		await fireEvent.input(champ, { target: { value: '1.5' } });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		expect(api.putYear).not.toHaveBeenCalled();
		expect(screen.getByTestId('vat-settings-year-error')).toBeTruthy();
	});

	it('(m) 2027 : simulation puis enregistrement réel', async () => {
		api.putYear.mockResolvedValue({ warnings: [] });
		const champ = await ouvrirAnnee();
		await fireEvent.input(champ, { target: { value: '2027' } });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
		expect(api.putYear.mock.calls[0][0]).toBe(2027);
		expect(api.putYear.mock.calls[0][2]).toBe(true);
		expect(api.putYear.mock.calls[1][0]).toBe(2027);
		expect(api.putYear.mock.calls[1][2]).toBe(false);
	});

	// M15 (oninput retiré), M4c (aria-describedby permanent), M17 (aria-invalid dérivé de formError)
	it("(n) la saisie retire l'avis ; un refus du serveur ne signale pas l'année", async () => {
		const champ = await ouvrirAnnee();
		expect(champ.hasAttribute('aria-describedby')).toBe(false);
		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await screen.findByTestId('vat-settings-year-error');
		await fireEvent.input(champ, { target: { value: '2027' } });
		expect(screen.queryByTestId('vat-settings-year-error')).toBeNull();
		expect(champ.hasAttribute('aria-invalid')).toBe(false);
		expect(champ.hasAttribute('aria-describedby')).toBe(false);
		api.putYear.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus.' });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		expect((await screen.findByTestId('vat-settings-error')).textContent).toBe('Refus.');
		expect(champ.hasAttribute('aria-invalid')).toBe(false);
		expect(screen.queryByTestId('vat-settings-year-error')).toBeNull();
	});

	// M16 (remise à zéro d'ouvrir() retirée)
	it("(o) l'avis ne survit pas à la fermeture du dialogue", async () => {
		const champ = await ouvrirAnnee();
		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await screen.findByTestId('vat-settings-year-error');
		await fireEvent.click(screen.getByTestId('vat-settings-cancel'));
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		expect(screen.queryByTestId('vat-settings-year-error')).toBeNull();
	});
});
