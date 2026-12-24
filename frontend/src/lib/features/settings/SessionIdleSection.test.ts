// Story v0172-session (0.17.3, CR #891, AC-8) — la section « Session » de
// Administration → Paramètres : lecture, saisie hors bornes refusée sans
// appel, enregistrement, conflit de version, durée appliquée aussitôt à la
// session de l'Administrateur.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';

const fetchMock = vi.fn();
const updateMock = vi.fn();
vi.mock('./settings.api', () => ({
	fetchSessionSettings: (...a: unknown[]) => fetchMock(...a),
	updateSessionSettings: (...a: unknown[]) => updateMock(...a),
}));
const setMinutesMock = vi.fn();
vi.mock('$lib/app/stores/session-idle.svelte', () => ({
	sessionIdle: { setMinutes: (...a: unknown[]) => setMinutesMock(...a) },
}));
const notifySuccessMock = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: (...a: unknown[]) => notifySuccessMock(...a),
}));

// Story 56-4 (AC-9, hôte 7) — la garde des modifications non enregistrées : `beforeNavigate` capturé.
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: async () => {},
}));

import SessionIdleSection from './SessionIdleSection.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

const ETAT = {
	sessionIdleMinutes: 60,
	version: 0,
	min: 1,
	max: 1440,
	rememberDeviceEnabled: true,
	rememberDeviceDays: 30,
	rememberDaysMin: 1,
	rememberDaysMax: 30,
};

async function monter() {
	const r = render(SessionIdleSection);
	const input = (await r.findByTestId('settings-session-idle-input')) as HTMLInputElement;
	return { ...r, input };
}

describe('SessionIdleSection (Story v0172-session, AC-8)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		fetchMock.mockResolvedValue(ETAT);
	});

	it('rend la valeur lue et les bornes', async () => {
		const { input, getByTestId } = await monter();
		expect(input.value).toBe('60');
		expect(getByTestId('settings-session-idle-help').textContent).toContain('De 1 à 1440 minutes');
	});

	for (const saisie of ['0', '1441', 'abc', '1.5', '']) {
		it(`« ${saisie} » ⇒ erreur de saisie, aucun PUT`, async () => {
			const { input, getByTestId, findByTestId } = await monter();
			await fireEvent.input(input, { target: { value: saisie } });
			await fireEvent.click(getByTestId('settings-session-save'));
			const err = await findByTestId('settings-session-idle-error');
			expect(err.textContent).toContain('de 1 à 1440 minutes');
			expect(updateMock).not.toHaveBeenCalled();
		});
	}

	it('45 ⇒ PUT, succès, durée appliquée à la session de l’Administrateur', async () => {
		updateMock.mockResolvedValue({ ...ETAT, sessionIdleMinutes: 45, version: 1 });
		const { input, getByTestId } = await monter();
		await fireEvent.input(input, { target: { value: '45' } });
		await fireEvent.click(getByTestId('settings-session-save'));
		await vi.waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		expect(updateMock).toHaveBeenCalledWith({ sessionIdleMinutes: 45, version: 0 });
		expect(setMinutesMock).toHaveBeenCalledWith(45);
		expect(input.value).toBe('45');
	});

	it('409 ⇒ rechargement et message de conflit', async () => {
		updateMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'x', status: 409 });
		fetchMock
			.mockResolvedValueOnce(ETAT)
			.mockResolvedValueOnce({ ...ETAT, sessionIdleMinutes: 30, version: 2 });
		const { input, getByTestId, findByTestId } = await monter();
		await fireEvent.input(input, { target: { value: '45' } });
		await fireEvent.click(getByTestId('settings-session-save'));
		const err = await findByTestId('settings-session-form-error');
		expect(err.textContent).toContain('Conflit de version');
		expect(fetchMock).toHaveBeenCalledTimes(2);
		expect(input.value).toBe('30');
		expect(setMinutesMock).not.toHaveBeenCalled();
	});
});

// Story 2067a (AC 10) — l'interrupteur « rester connecté » et la durée maximale D, lus de
// l'API avec leurs bornes ; hors bornes refusé sans appel ; seuls les champs modifiés partent
// (les absents restent inchangés côté serveur) ; conflit de version ⇒ message existant.
describe('SessionIdleSection — « rester connecté » (Story 2067a, AC 10)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		fetchMock.mockResolvedValue(ETAT);
	});

	it("rend l'interrupteur et la durée lus, avec leurs bornes", async () => {
		const { getByTestId } = await monter();
		expect((getByTestId('settings-session-remember-enabled') as HTMLInputElement).checked).toBe(
			true,
		);
		expect((getByTestId('settings-session-remember-days-input') as HTMLInputElement).value).toBe(
			'30',
		);
		expect(getByTestId('settings-session-remember-help').textContent).toContain('De 1 à 30 jours');
	});

	for (const saisie of ['0', '31', 'abc', '1.5', '']) {
		it(`durée « ${saisie} » ⇒ erreur de saisie, aucun PUT`, async () => {
			const { getByTestId, findByTestId } = await monter();
			await fireEvent.input(getByTestId('settings-session-remember-days-input'), {
				target: { value: saisie },
			});
			await fireEvent.click(getByTestId('settings-session-save'));
			const err = await findByTestId('settings-session-remember-days-error');
			expect(err.textContent).toContain('de 1 à 30 jours');
			expect(updateMock).not.toHaveBeenCalled();
		});
	}

	it("l'erreur de durée s'efface à la saisie suivante ; le succès dit « Paramètres de session enregistrés »", async () => {
		updateMock.mockResolvedValue({ ...ETAT, rememberDeviceDays: 7, version: 1 });
		const { getByTestId, findByTestId, queryByTestId } = await monter();
		const champ = getByTestId('settings-session-remember-days-input');
		await fireEvent.input(champ, { target: { value: '99' } });
		await fireEvent.click(getByTestId('settings-session-save'));
		await findByTestId('settings-session-remember-days-error');
		await fireEvent.input(champ, { target: { value: '7' } });
		expect(queryByTestId('settings-session-remember-days-error')).toBeNull();
		await fireEvent.click(getByTestId('settings-session-save'));
		await vi.waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		expect(notifySuccessMock.mock.calls[0][0]).toBe('Paramètres de session enregistrés');
	});

	it('durée 7 ⇒ PUT avec la durée seule, interrupteur inchangé donc absent', async () => {
		updateMock.mockResolvedValue({ ...ETAT, rememberDeviceDays: 7, version: 1 });
		const { getByTestId } = await monter();
		await fireEvent.input(getByTestId('settings-session-remember-days-input'), {
			target: { value: '7' },
		});
		await fireEvent.click(getByTestId('settings-session-save'));
		await vi.waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		expect(updateMock).toHaveBeenCalledWith({
			sessionIdleMinutes: 60,
			version: 0,
			rememberDeviceDays: 7,
		});
	});

	it("décocher l'interrupteur ⇒ PUT rememberDeviceEnabled: false", async () => {
		updateMock.mockResolvedValue({ ...ETAT, rememberDeviceEnabled: false, version: 1 });
		const { getByTestId } = await monter();
		await fireEvent.click(getByTestId('settings-session-remember-enabled'));
		await fireEvent.click(getByTestId('settings-session-save'));
		await vi.waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		expect(updateMock).toHaveBeenCalledWith({
			sessionIdleMinutes: 60,
			version: 0,
			rememberDeviceEnabled: false,
		});
		expect(
			(getByTestId('settings-session-remember-enabled') as HTMLInputElement).checked,
		).toBe(false);
	});

	it('409 ⇒ rechargement et message de conflit (message existant)', async () => {
		updateMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'x', status: 409 });
		fetchMock
			.mockResolvedValueOnce(ETAT)
			.mockResolvedValueOnce({ ...ETAT, rememberDeviceDays: 12, version: 2 });
		const { getByTestId, findByTestId, queryByTestId } = await monter();
		await fireEvent.click(getByTestId('settings-session-remember-enabled'));
		await fireEvent.click(getByTestId('settings-session-save'));
		const err = await findByTestId('settings-session-form-error');
		expect(err.textContent).toContain('Conflit de version');
		// Le conflit est celui du formulaire : la durée d'inactivité n'y est pour rien.
		expect(queryByTestId('settings-session-idle-error')).toBeNull();
		expect(getByTestId('settings-session-idle-input').getAttribute('aria-invalid')).toBeNull();
		expect((getByTestId('settings-session-remember-days-input') as HTMLInputElement).value).toBe(
			'12',
		);
		// Cocher la case efface le message du formulaire.
		await fireEvent.click(getByTestId('settings-session-remember-enabled'));
		expect(queryByTestId('settings-session-form-error')).toBeNull();
	});
});

describe('SessionIdleSection — la garde (Story 56-4, AC-9, hôte 7)', () => {
	/** Une navigation simulée, passée à tous les rappels ; rend son `cancel`. */
	function naviguer() {
		const n = { type: 'link', to: { url: new URL('http://localhost/reports') }, cancel: vi.fn() };
		for (const fn of [...nav.before]) fn(n);
		return n.cancel;
	}

	beforeEach(() => {
		vi.clearAllMocks();
		fetchMock.mockResolvedValue(ETAT);
		nav.before.length = 0;
		resetUnsavedChangesForTests();
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
	});

	it('valeur lue : le lien part ; changée, retenu ; remise, le lien part (mutation : garde absente)', async () => {
		const { input } = await monter();
		expect(naviguer()).not.toHaveBeenCalled();
		await fireEvent.input(input, { target: { value: '45' } });
		expect(naviguer()).toHaveBeenCalled();
		resetUnsavedChangesForTests();
		await fireEvent.input(input, { target: { value: '60' } });
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('après l’enregistrement, le lien part', async () => {
		updateMock.mockResolvedValue({ ...ETAT, sessionIdleMinutes: 45, version: 1 });
		const { input, getByTestId } = await monter();
		await fireEvent.input(input, { target: { value: '45' } });
		await fireEvent.click(getByTestId('settings-session-save'));
		await vi.waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		expect(naviguer()).not.toHaveBeenCalled();
	});
});
