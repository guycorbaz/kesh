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
// Story 86-2 : le bouchon du client des activités (section montée par l'écran).
const { activitesApi } = vi.hoisted(() => ({
	activitesApi: { listVatActivities: vi.fn(), listNetRates: vi.fn() },
}));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => activitesApi);
// Story 87-1b : le bloc des comptes différés lit la liste des comptes et la période des liens.
const { accounts } = vi.hoisted(() => ({ accounts: { fetchAccounts: vi.fn(async () => []) } }));
vi.mock('$lib/features/accounts/accounts.api', () => accounts);
vi.mock('$lib/features/reports/link-period', () => ({
	resolveLinkPeriod: vi.fn(async () => ({ from: '2031-01-01', to: '2031-12-31' })),
}));

// Story 87-3b (AC-5, sites 1 et 2) — le panneau de transition lit sa vue et les codes TVA.
const { transition } = vi.hoisted(() => ({
	transition: { getVatModeTransition: vi.fn(), postVatModeTransition: vi.fn() },
}));
vi.mock('$lib/features/vat-mode-transition/vat-mode-transition.api', () => transition);
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(async () => []) }));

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

	// Story 86-2 (AC-1) — la section des activités, montée après les années ; son échec de
	// chargement laisse les sections *Inscriptions* et *Années* rendues.
	it('section des activités montée après les années ; son échec ne masque rien', async () => {
		activitesApi.listVatActivities.mockRejectedValue({ code: 'X', status: 500, message: 'panne' });
		render(VatSettingsScreen);
		await screen.findByTestId('vat-activities-load-error');
		expect(screen.getByTestId('vat-settings-registration-row')).toBeTruthy();
		expect(screen.getByTestId('vat-settings-year-row')).toBeTruthy();
		const annees = screen.getByTestId('vat-settings-year-row').closest('section') as HTMLElement;
		const activites = screen.getByTestId('vat-activities-section');
		expect(annees.compareDocumentPosition(activites) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});
});

// Story 87-1b — le formulaire d'année en panneau de la page (AC-3 bis), les comptes différés
// (AC-1, AC-2, AC-3) et l'avertissement de l'autorisation de l'AFC, inchangé (AC-4).
describe('VatSettingsScreen — reçu (87-1b)', () => {
	function enRecu(): VatSettingsResponse {
		const d = donnees();
		d.years[0].consideration = 'received';
		d.deferredAccounts = {
			payable: { status: 'missing', accountIds: [] },
			recoverable: { status: 'ambiguous', accountIds: [12, 13] },
		};
		return d;
	}

	it('création et modification d’une année ouvrent le panneau de la page, jamais la fenêtre (mutation 9)', async () => {
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		const panneau = screen.getByTestId('vat-settings-year-panel');
		expect(panneau.contains(screen.getByTestId('vat-settings-year-method-select'))).toBe(true);
		expect(screen.queryByTestId('vat-settings-dialog')).toBeNull();
		// Le tableau des années reste visible dessous.
		expect(screen.getByTestId('vat-settings-year-row')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('vat-settings-cancel'));
		expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-settings-year-edit'));
		expect(screen.getByTestId('vat-settings-year-panel')).toBeTruthy();
		expect(screen.queryByTestId('vat-settings-dialog')).toBeNull();
		expect(api.putYear).not.toHaveBeenCalled();
	});

	it('l’inscription et les suppressions restent des fenêtres', async () => {
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-registration-new'));
		expect(await screen.findByTestId('vat-settings-dialog')).toBeTruthy();
		expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-settings-cancel'));
		await fireEvent.click(screen.getByTestId('vat-settings-year-delete'));
		expect(await screen.findByTestId('vat-settings-dialog')).toBeTruthy();
		expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull();
	});

	it('le panneau garde ses deux étapes : simulation, avertissements, puis enregistrement et fermeture', async () => {
		api.putYear
			.mockResolvedValueOnce({ warnings: [{ code: 'MID_YEAR_CHANGE', nature: 'information', params: { year: 2031 } }] })
			.mockResolvedValueOnce({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		const panneau = screen.getByTestId('vat-settings-year-panel');
		await waitFor(() => expect(panneau.contains(screen.getByTestId('vat-settings-warnings'))).toBe(true));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
		expect(api.putYear.mock.calls[1][2]).toBe(false);
		await waitFor(() => expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull());
	});

	it('(d) le bloc des comptes différés paraît avec une année en reçu, et pas sans', async () => {
		const sans = donnees();
		sans.deferredAccounts = enRecu().deferredAccounts;
		api.getVatSettings.mockResolvedValue(sans);
		const { unmount } = render(VatSettingsScreen);
		await screen.findByTestId('vat-settings-year-row');
		expect(screen.queryByTestId('vat-deferred-accounts')).toBeNull();
		unmount();

		api.getVatSettings.mockResolvedValue(enRecu());
		render(VatSettingsScreen);
		const bloc = await screen.findByTestId('vat-deferred-accounts');
		expect(bloc.dataset.compact).toBe('false');
		expect(screen.getByTestId('vat-deferred-accounts-payable').dataset.status).toBe('missing');
		expect(screen.getByTestId('vat-deferred-accounts-recoverable').dataset.status).toBe('ambiguous');
	});

	it.each(['net_tax_rate', 'flat_rate'] as const)('une année en reçu en %s seule : aucun bloc, Kesh n’y écrit pas de TVA différée', async (method) => {
		const d = enRecu();
		d.years[0].method = method;
		api.getVatSettings.mockResolvedValue(d);
		render(VatSettingsScreen);
		await screen.findByTestId('vat-settings-year-row');
		expect(screen.queryByTestId('vat-deferred-accounts')).toBeNull();
	});

	it('un serveur sans `deferredAccounts` : aucun bloc, aucune erreur (AC-1)', async () => {
		const d = enRecu();
		delete d.deferredAccounts;
		api.getVatSettings.mockResolvedValue(d);
		render(VatSettingsScreen);
		await screen.findByTestId('vat-settings-year-row');
		expect(screen.queryByTestId('vat-deferred-accounts')).toBeNull();
		expect(screen.queryByTestId('vat-settings-load-error')).toBeNull();
	});

	it('le panneau en reçu montre la variante compacte ; en convenu, rien', async () => {
		const d = donnees();
		d.deferredAccounts = enRecu().deferredAccounts;
		api.getVatSettings.mockResolvedValue(d);
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		expect(screen.queryByTestId('vat-deferred-accounts')).toBeNull();
		await fireEvent.change(screen.getByTestId('vat-settings-year-consideration-select'), {
			target: { value: 'received' },
		});
		const compact = screen.getByTestId('vat-deferred-accounts');
		expect(compact.dataset.compact).toBe('true');
		expect(screen.getByTestId('vat-settings-year-panel').contains(compact)).toBe(true);
		// En TDFN, Kesh n'écrit pas de TVA différée : la variante compacte disparaît.
		await fireEvent.change(screen.getByTestId('vat-settings-year-method-select'), { target: { value: 'net_tax_rate' } });
		expect(screen.queryByTestId('vat-deferred-accounts')).toBeNull();
	});

	it('(g) un état « aucun » ou « plusieurs » ne désactive jamais l’enregistrement', async () => {
		api.getVatSettings.mockResolvedValue(enRecu());
		api.putYear.mockResolvedValue({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		expect(screen.getByTestId('vat-settings-year-panel').querySelector('[data-testid="vat-deferred-accounts"]')).not.toBeNull();
		const bouton = screen.getByTestId('vat-settings-submit') as HTMLButtonElement;
		expect(bouton.disabled).toBe(false);
		await fireEvent.click(bouton);
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
	});

	it('AC-4 : une simulation en reçu sans date d’autorisation rend RECEIVED_NOT_AUTHORIZED ; avec une date, rien (mutation 10)', async () => {
		api.putYear.mockImplementation(async (_y: number, body: { receivedAuthorizedOn: string | null }, dryRun: boolean) =>
			dryRun && body.receivedAuthorizedOn === null
				? { warnings: [{ code: 'RECEIVED_NOT_AUTHORIZED', nature: 'to_verify', params: { year: 2031 } }] }
				: { warnings: [] },
		);
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		await fireEvent.change(screen.getByTestId('vat-settings-year-consideration-select'), {
			target: { value: 'received' },
		});
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		const ligne = await screen.findByTestId('vat-settings-warning');
		expect(ligne.dataset.code).toBe('RECEIVED_NOT_AUTHORIZED');
		expect(screen.getByTestId('vat-settings-year-panel').contains(ligne)).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-settings-cancel'));

		api.putYear.mockClear();
		await fireEvent.click(screen.getByTestId('vat-settings-year-edit'));
		await fireEvent.change(screen.getByTestId('vat-settings-year-consideration-select'), {
			target: { value: 'received' },
		});
		await fireEvent.input(screen.getByTestId('vat-settings-year-authorized-on'), {
			target: { value: '2030-12-01' },
		});
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
		expect(screen.queryByTestId('vat-settings-warning')).toBeNull();
	});
});

// Story 87-3b (AC-5, sites 1 et 2) — la transition d'une année dont le mode diffère de N − 1.
describe('VatSettingsScreen — la transition du mode de décompte (Story 87-3b)', () => {
	const annee = (year: number, consideration: 'agreed' | 'received') => ({
		...donnees().years[0],
		year,
		consideration,
		receivedAuthorizedOn: consideration === 'received' ? '2031-11-01' : null,
	});
	const vueProposee = {
		year: 2032,
		direction: 'agreed_to_received',
		reason: null,
		entryDate: '2032-01-01',
		posted: null,
		proposal: { fingerprint: 'f', pieces: [], ignored: [], totals: { taxDue: '0.00', inputTax: '0.00' } },
		blockers: [],
		blockingYear: null,
		filedPeriods: [],
		blockingPieces: [],
		pendingYears: [],
		missingFiscalYearDates: [],
	};

	beforeEach(() => {
		transition.getVatModeTransition.mockReset();
		transition.getVatModeTransition.mockResolvedValue(vueProposee);
	});

	it('bouton *Transition* sur la ligne dont le mode diffère de N − 1 ; absent sinon, et sans ligne N − 1', async () => {
		api.getVatSettings.mockResolvedValue({
			...donnees(),
			years: [annee(2033, 'received'), annee(2032, 'received'), annee(2031, 'agreed'), annee(2029, 'received')],
		});
		render(VatSettingsScreen);
		await screen.findByTestId('vat-mode-transition-open-2032');
		expect(screen.queryByTestId('vat-mode-transition-open-2033')).toBeNull();
		expect(screen.queryByTestId('vat-mode-transition-open-2031')).toBeNull();
		expect(screen.queryByTestId('vat-mode-transition-open-2029')).toBeNull();
		expect(screen.queryByTestId('vat-mode-transition-panel')).toBeNull();
	});

	it('le clic ouvre le panneau de cette année dans la page, et le fait défiler dans la vue', async () => {
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2032, 'received'), annee(2031, 'agreed')] });
		const defile = vi.fn();
		Element.prototype.scrollIntoView = defile;
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-mode-transition-open-2032'));
		const panneau = await screen.findByTestId('vat-mode-transition-panel');
		expect(panneau.dataset.context).toBe('settings');
		expect(transition.getVatModeTransition).toHaveBeenCalledWith(2032);
		await waitFor(() => expect(defile).toHaveBeenCalled());
		// Non-régression : le tableau des années reste en place.
		expect(screen.getAllByTestId('vat-settings-year-row')).toHaveLength(2);
	});

	it('après l’enregistrement réel d’un mode changé, le panneau s’ouvre de lui-même ; rien après une simulation', async () => {
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2031, 'agreed')] });
		api.putYear
			.mockResolvedValueOnce({
				warnings: [{ code: 'RECEIVED_NOT_AUTHORIZED', nature: 'to_verify', params: { year: 2032 } }],
			})
			.mockResolvedValueOnce({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-new'));
		await fireEvent.change(screen.getByTestId('vat-settings-year-consideration-select'), {
			target: { value: 'received' },
		});
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await screen.findByTestId('vat-settings-warnings');
		// La simulation seule : aucun panneau de transition.
		expect(screen.queryByTestId('vat-mode-transition-panel')).toBeNull();
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2032, 'received'), annee(2031, 'agreed')] });
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		const panneau = await screen.findByTestId('vat-mode-transition-panel');
		expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull();
		expect(transition.getVatModeTransition).toHaveBeenCalledWith(2032);
		expect(panneau.querySelector('[data-testid="vat-mode-transition-message"]')?.textContent).toContain(
			'Le mode change',
		);
	});

	it('l’enregistrement d’une année dont le mode ne change pas n’ouvre rien', async () => {
		api.putYear.mockResolvedValue({ warnings: [] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-year-edit'));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull());
		expect(screen.queryByTestId('vat-mode-transition-panel')).toBeNull();
	});

	// Revue P1 (M-2) — le panneau ouvert n'est pas périmé : il se relit après un enregistrement, et
	// se ferme quand son année est supprimée. Aucun bouton de confirmation ne reste sur un état périmé.
	it('panneau ouvert, puis enregistrement d’une année → relu ; plus de bouton si la transition n’est plus due', async () => {
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2032, 'received'), annee(2031, 'agreed')] });
		transition.getVatModeTransition.mockResolvedValueOnce({
			...vueProposee,
			proposal: {
				...vueProposee.proposal,
				pieces: [{ kind: 'invoice', id: 1, label: 'F-1', due: '10.00', lines: [] }],
			},
		});
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-mode-transition-open-2032'));
		await screen.findByTestId('vat-mode-transition-table');
		transition.getVatModeTransition.mockResolvedValue({
			...vueProposee,
			direction: null,
			reason: 'same_consideration',
			proposal: null,
		});
		api.putYear.mockResolvedValue({ warnings: [] });
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2032, 'agreed'), annee(2031, 'agreed')] });
		const edits = screen.getAllByTestId('vat-settings-year-edit');
		await fireEvent.click(edits[0]);
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(transition.getVatModeTransition).toHaveBeenCalledTimes(2));
		await waitFor(() =>
			expect(screen.getByTestId('vat-mode-transition-panel').dataset.state).toBe('not_applicable'),
		);
		expect(screen.queryByTestId('vat-mode-transition-table')).toBeNull();
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
	});

	it('panneau ouvert, puis suppression de son année → le panneau se ferme', async () => {
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2032, 'received'), annee(2031, 'agreed')] });
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-mode-transition-open-2032'));
		await screen.findByTestId('vat-mode-transition-panel');
		api.deleteYear.mockResolvedValue({ warnings: [] });
		api.getVatSettings.mockResolvedValue({ ...donnees(), years: [annee(2031, 'agreed')] });
		await fireEvent.click(screen.getAllByTestId('vat-settings-year-delete')[0]);
		await fireEvent.click(await screen.findByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.deleteYear).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(screen.queryByTestId('vat-mode-transition-panel')).toBeNull());
	});
});

// Story 111-10 (#2200) — année vidée ou non entière : refus à l'écran, avis sous le champ (motif de
// la 111-6). Le formulaire d'année (un panneau de la page depuis 87-1b) n'est pas un `<form>` : le
// vidé comme le non entier atteignent le code.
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
