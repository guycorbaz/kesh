// Story 80-6, lot B (AC-12, AC-13) — la section « Loyers et baux » des Paramètres : la case, son
// enregistrement, le conflit de version, la lecture seule hors Administrateur.
//
// `isApiError` n'est pas mocké : une erreur simulée porte `code` ET `status`.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { CompanyJson } from './settings.types';

const updateMock = vi.fn();
const fetchCompanyMock = vi.fn();
vi.mock('./settings.api', () => ({
	updateLeasesSettings: (...a: unknown[]) => updateMock(...a),
	fetchCompanyCurrent: (...a: unknown[]) => fetchCompanyMock(...a),
}));
const notifySuccessMock = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: (...a: unknown[]) => notifySuccessMock(...a),
}));
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: async () => {},
}));

import LeasesSettingsSection from './LeasesSettingsSection.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

const societe = (managesLeases: boolean, version: number): CompanyJson =>
	({ id: 1, name: 'Test SA', managesLeases, version }) as unknown as CompanyJson;

const CONFLIT = { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' };
const REPONSE_PERDUE = { code: 'NETWORK_ERROR', status: 0, message: 'Serveur injoignable.' };

/** Monte la section ; `onSaved` rend la société au composant, comme la page (`adoptCompany`). */
function monter(company: CompanyJson, isAdmin = true) {
	const onSaved = vi.fn();
	const r = render(LeasesSettingsSection, { company, isAdmin, onSaved });
	onSaved.mockImplementation((c: CompanyJson) => void r.rerender({ company: c, isAdmin, onSaved }));
	return { ...r, onSaved };
}
type Montee = ReturnType<typeof monter>;

const laCase = (r: Montee) => r.getByTestId('settings-leases-enabled') as HTMLInputElement;
const bouton = (r: Montee) => r.getByTestId('settings-leases-save') as HTMLButtonElement;

/** Une navigation simulée ; vrai si la garde l'a retenue. */
function retenue(): boolean {
	const n = { type: 'link', to: { url: new URL('http://localhost/invoices') }, cancel: vi.fn() };
	for (const fn of [...nav.before]) fn(n);
	return n.cancel.mock.calls.length > 0;
}

describe('LeasesSettingsSection (Story 80-6, lot B)', () => {
	beforeEach(() => {
		vi.resetAllMocks();
		resetUnsavedChangesForTests();
		nav.before.length = 0;
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
	});

	it('la case dit la société ; ses deux aides lui sont reliées ; Enregistrer est éteint sans modification', async () => {
		const r = monter(societe(false, 3));
		expect(laCase(r).checked).toBe(false);
		expect(laCase(r).disabled).toBe(false);
		expect(bouton(r).disabled).toBe(true);
		const aides = (laCase(r).getAttribute('aria-describedby') ?? '')
			.split(' ')
			.map((id) => document.getElementById(id)?.textContent?.trim() ?? '');
		expect(aides).toHaveLength(2);
		expect(aides[0]).toContain('vos baux et vos factures restent');
		expect(aides[1]).toContain('aucune facture de loyer sans votre demande');

		await fireEvent.click(laCase(r));
		expect(bouton(r).disabled).toBe(false);
		await fireEvent.click(laCase(r));
		expect(bouton(r).disabled, 'revenue à la valeur enregistrée').toBe(true);
	});

	it('enregistre et rend la société', async () => {
		const apres = societe(true, 4);
		updateMock.mockResolvedValue(apres);
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		await waitFor(() => expect(r.onSaved).toHaveBeenCalledWith(apres));
		expect(updateMock.mock.calls).toEqual([[{ managesLeases: true, version: 3 }]]);
		expect(notifySuccessMock.mock.calls).toEqual([['Réglage des loyers et des baux enregistré']]);
		await waitFor(() => expect(laCase(r).disabled).toBe(false));
		expect(laCase(r).checked).toBe(true);
		expect(bouton(r).disabled).toBe(true);
		expect(r.queryByTestId('settings-leases-error')).toBeNull();
	});

	it('pendant l’envoi, la case et le bouton sont éteints : un seul envoi', async () => {
		let rendre!: (c: CompanyJson) => void;
		updateMock.mockReturnValue(new Promise<CompanyJson>((ok) => (rendre = ok)));
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		expect(laCase(r).disabled).toBe(true);
		expect(bouton(r).disabled).toBe(true);
		await fireEvent.click(bouton(r));
		rendre(societe(true, 4));
		await waitFor(() => expect(laCase(r).disabled).toBe(false));
		expect(updateMock).toHaveBeenCalledTimes(1);
	});

	it.each([true, false])('Comptable : case désactivée, sans bouton (case à %s)', (valeur) => {
		const r = monter(societe(valeur, 3), false);
		expect(laCase(r).checked).toBe(valeur);
		expect(laCase(r).disabled).toBe(true);
		expect(r.queryByTestId('settings-leases-save')).toBeNull();
		expect(r.getByTestId('settings-leases-admin-only').textContent?.trim()).toBe(
			'Seul un administrateur peut modifier ce réglage.',
		);
	});

	it('409 : relue, choix gardé ; le second envoi porte la version relue', async () => {
		updateMock.mockRejectedValueOnce(CONFLIT).mockResolvedValueOnce(societe(true, 10));
		fetchCompanyMock.mockResolvedValue({ company: societe(false, 9), bankAccounts: [] });
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		expect((await r.findByTestId('settings-leases-error')).textContent?.trim()).toBe(
			'Conflit de version — les données ont été rechargées, réessayez.',
		);
		expect(r.onSaved).toHaveBeenCalledWith(societe(false, 9));
		expect(laCase(r).checked, 'le choix de l’utilisateur').toBe(true);
		expect(notifySuccessMock).not.toHaveBeenCalled();
		await waitFor(() => expect(bouton(r).disabled).toBe(false));
		await fireEvent.click(bouton(r));
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
		expect(updateMock.mock.calls[1]).toEqual([{ managesLeases: true, version: 9 }]);
		await waitFor(() => expect(r.queryByTestId('settings-leases-error')).toBeNull());
	});

	it('409, valeur relue déjà voulue : avis de succès, pas de conflit', async () => {
		updateMock.mockRejectedValueOnce(CONFLIT);
		fetchCompanyMock.mockResolvedValue({ company: societe(true, 9), bankAccounts: [] });
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		await waitFor(() =>
			expect(notifySuccessMock.mock.calls).toEqual([['Ces valeurs étaient déjà enregistrées.']]),
		);
		expect(r.queryByTestId('settings-leases-error')).toBeNull();
		await waitFor(() => expect(laCase(r).disabled).toBe(false));
		expect(laCase(r).checked).toBe(true);
		expect(bouton(r).disabled, 'plus rien à enregistrer').toBe(true);
		expect(retenue()).toBe(false);
	});

	it('409 et relecture en échec : l’avis invite à recharger la page, choix gardé', async () => {
		updateMock.mockRejectedValueOnce(CONFLIT);
		fetchCompanyMock.mockRejectedValue(new Error('500'));
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		expect((await r.findByTestId('settings-leases-error')).textContent?.trim()).toBe(
			'Conflit de version et rechargement impossible — rechargez la page.',
		);
		expect(laCase(r).checked).toBe(true);
		expect(r.onSaved).not.toHaveBeenCalled();
	});

	it('réponse perdue, réglage relu en place : succès, jamais un échec', async () => {
		updateMock.mockRejectedValueOnce(REPONSE_PERDUE);
		fetchCompanyMock.mockResolvedValue({ company: societe(true, 4), bankAccounts: [] });
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		await waitFor(() =>
			expect(notifySuccessMock.mock.calls).toEqual([['Réglage des loyers et des baux enregistré']]),
		);
		expect(r.onSaved).toHaveBeenCalledWith(societe(true, 4));
		expect(r.queryByTestId('settings-leases-error')).toBeNull();
	});

	it('réponse perdue, réglage relu inchangé : le message de l’erreur, choix gardé', async () => {
		updateMock.mockRejectedValueOnce(REPONSE_PERDUE);
		fetchCompanyMock.mockResolvedValue({ company: societe(false, 3), bankAccounts: [] });
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		expect((await r.findByTestId('settings-leases-error')).textContent?.trim()).toBe('Serveur injoignable.');
		expect(laCase(r).checked).toBe(true);
		expect(notifySuccessMock).not.toHaveBeenCalled();
	});

	it('un autre refus : le message du serveur, sans relecture', async () => {
		updateMock.mockRejectedValueOnce({ code: 'FORBIDDEN', status: 403, message: 'Accès refusé.' });
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await fireEvent.click(bouton(r));
		expect((await r.findByTestId('settings-leases-error')).textContent?.trim()).toBe('Accès refusé.');
		expect(fetchCompanyMock).not.toHaveBeenCalled();
		expect(laCase(r).checked).toBe(true);
	});

	it('une autre section enregistrée : choix non enregistré gardé, envoyé avec la version neuve', async () => {
		updateMock.mockResolvedValue(societe(true, 5));
		const r = monter(societe(false, 3));
		await fireEvent.click(laCase(r));
		await r.rerender({ company: societe(false, 4), isAdmin: true, onSaved: r.onSaved });
		expect(laCase(r).checked).toBe(true);
		await fireEvent.click(bouton(r));
		await waitFor(() => expect(updateMock.mock.calls).toEqual([[{ managesLeases: true, version: 4 }]]));
	});

	it('valeur changée ailleurs, case non modifiée : elle suit', async () => {
		const r = monter(societe(false, 3));
		await r.rerender({ company: societe(true, 4), isAdmin: true, onSaved: r.onSaved });
		expect(laCase(r).checked).toBe(true);
		expect(bouton(r).disabled).toBe(true);
	});

	it('garde : un choix non enregistré retient un départ ; défait, il ne le retient plus', async () => {
		const r = monter(societe(false, 3));
		expect(retenue()).toBe(false);
		await fireEvent.click(laCase(r));
		expect(retenue()).toBe(true);
		resetUnsavedChangesForTests();
		await fireEvent.click(laCase(r));
		expect(retenue()).toBe(false);
	});
});
