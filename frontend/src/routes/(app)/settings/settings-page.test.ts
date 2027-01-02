// Story 26-2b (#622, AC9, site D9) — *Paramètres* nomme chaque compte bancaire
// avec sa description. La réponse simulée de `/api/v1/companies/current` est
// typée `CompanyCurrentResponse` : `description` y est obligatoire, `npm run
// check` refuse une simulation qui l'omet.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import type { CompanyCurrentResponse } from '$lib/features/settings/settings.types';
import { PENDING_FIELD_CLASS } from '$lib/features/settings/company-conflict';
import { pinTimeZone } from '$lib/shared/utils/pin-time-zone.test-helper';
import { malformedDefinitionListChildren } from '$lib/shared/utils/definition-list.test-helper';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (m, k: string) => (args && k in args ? String(args[k]) : m)),
}));
const notifySuccessMock = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: (...a: unknown[]) => notifySuccessMock(...a),
}));
const fetchCompanyCurrentMock = vi.fn<() => Promise<CompanyCurrentResponse>>();
const lockBooksMock = vi.fn();
const releaseBooksLockMock = vi.fn();
// Story v0172-session (AC-8) : la fabrique remplace le module entier — elle
// reçoit la lecture et l'enregistrement du réglage de la durée d'inactivité.
const fetchSessionSettingsMock = vi.fn();
const updateSessionSettingsMock = vi.fn();
const updateCompanyAddressMock = vi.fn();
const updateCompanyContactDetailsMock = vi.fn();
const updateCompanyEmailMock = vi.fn();
const updateCompanyNameMock = vi.fn();
const updateCompanyIdeMock = vi.fn();
vi.mock('$lib/features/settings/settings.api', () => ({
	updateCompanyIde: (...a: unknown[]) => updateCompanyIdeMock(...a),
	updateCompanyName: (...a: unknown[]) => updateCompanyNameMock(...a),
	fetchCompanyCurrent: () => fetchCompanyCurrentMock(),
	updateCompanyAddress: (...a: unknown[]) => updateCompanyAddressMock(...a),
	updateCompanyContactDetails: (...a: unknown[]) => updateCompanyContactDetailsMock(...a),
	updateCompanyEmail: (...a: unknown[]) => updateCompanyEmailMock(...a),
	lockBooks: (...a: unknown[]) => lockBooksMock(...a),
	releaseBooksLock: (...a: unknown[]) => releaseBooksLockMock(...a),
	fetchSessionSettings: (...a: unknown[]) => fetchSessionSettingsMock(...a),
	updateSessionSettings: (...a: unknown[]) => updateSessionSettingsMock(...a),
	updateCurrencySettings: (...a: unknown[]) => updateCurrencySettingsMock(...a),
	updateLeasesSettings: (...a: unknown[]) => updateLeasesSettingsMock(...a),
	sendTestEmail: (...a: unknown[]) => sendTestEmailMock(...a),
}));
const sendTestEmailMock = vi.fn();
// Story 37-1 (AC-7) : le bloc multi-devises lit le plan comptable pour ses sélecteurs
// (une liste vide ici ; ses cas sont dans `CurrencySettingsSection.test.ts`).
const updateCurrencySettingsMock = vi.fn();
const updateLeasesSettingsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: () => Promise.resolve([]),
}));

// Story 56-4 (AC-9) — la garde des modifications non enregistrées de toute la page : `beforeNavigate`
// capturé ; l'icône de S1 lit les exercices (aucun ici).
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: async () => {},
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: async () => [] }));

import Page from './+page.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';
import { companyIdentity } from '$lib/app/stores/company-identity.svelte';

// Story v0172-session (0.17.3, CR #891, AC-8) — la section « Session » n'est
// rendue que pour l'Administrateur ; les autres rôles ne lisent pas le réglage.
describe('page Paramètres — section Session (Story v0172-session)', () => {
	beforeEach(() => {
		// Revue P3 (P3-B3, E3-3, A3-3) : `resetAllMocks` vide aussi les files `…Once` et les
		// implémentations posées par un test, que `clearAllMocks` laissait au test suivant.
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({
			sessionIdleMinutes: 60,
			version: 0,
			min: 1,
			max: 1440,
			rememberDeviceEnabled: true,
			rememberDeviceDays: 30,
			rememberDaysMin: 1,
			rememberDaysMax: 30,
		});
	});

	it('Administrateur : la section est rendue et lit le réglage', async () => {
		authState.login(
			{ userId: '1', username: 'admin', role: 'Admin', expiresIn: 900 },
			{ broadcast: false },
		);
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId } = render(Page);
		await findByTestId('settings-session');
		expect(fetchSessionSettingsMock).toHaveBeenCalledTimes(1);
		authState.clearSession({ broadcast: false });
	});

	for (const role of ['Comptable', 'Consultation']) {
		it(`${role} : section absente, aucun GET du réglage`, async () => {
			authState.login({ userId: '2', username: 'u', role, expiresIn: 900 }, { broadcast: false });
			fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
			const { findByTestId, queryByTestId } = render(Page);
			await findByTestId('settings-books-lock');
			expect(queryByTestId('settings-session')).toBeNull();
			expect(fetchSessionSettingsMock).not.toHaveBeenCalled();
			authState.clearSession({ broadcast: false });
		});
	}
});

// Story 66-1b (#1771, AC15) — la section « E-mail d'essai » n'est rendue que pour
// l'Administrateur (la route rend 403 aux autres rôles).
describe("page Paramètres — section E-mail d'essai (Story 66-1b)", () => {
	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({
			sessionIdleMinutes: 60,
			version: 0,
			min: 1,
			max: 1440,
			rememberDeviceEnabled: true,
			rememberDeviceDays: 30,
			rememberDaysMin: 1,
			rememberDaysMax: 30,
		});
	});

	it("Administrateur : la section est rendue (sonde positive)", async () => {
		authState.login(
			{ userId: '1', username: 'admin', role: 'Admin', expiresIn: 900 },
			{ broadcast: false },
		);
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId } = render(Page);
		expect(await findByTestId('settings-email-test')).toBeTruthy();
		authState.clearSession({ broadcast: false });
	});

	for (const role of ['Comptable', 'Consultation']) {
		it(`${role} : section absente`, async () => {
			authState.login({ userId: '2', username: 'u', role, expiresIn: 900 }, { broadcast: false });
			fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
			const { findByTestId, queryByTestId } = render(Page);
			await findByTestId('settings-books-lock');
			expect(queryByTestId('settings-email-test')).toBeNull();
			authState.clearSession({ broadcast: false });
		});
	}
});

// Story tva1-1b (#394, AC-1) — la carte « Codes TVA » n'est montrée qu'à l'Administrateur
// (contrairement à celle des taux, montrée à tous les rôles).
describe('page Paramètres — carte Codes TVA (Story tva1-1b)', () => {
	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({
			sessionIdleMinutes: 60,
			version: 0,
			min: 1,
			max: 1440,
		});
	});

	it('Administrateur : la carte et son lien Gérer sont rendus', async () => {
		authState.login(
			{ userId: '1', username: 'admin', role: 'Admin', expiresIn: 900 },
			{ broadcast: false },
		);
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId } = render(Page);
		const lien = await findByTestId('settings-vat-codes-manage-link');
		expect(lien.getAttribute('href')).toBe('/settings/vat-codes');
		authState.clearSession({ broadcast: false });
	});

	for (const role of ['Comptable', 'Consultation']) {
		it(`${role} : carte absente`, async () => {
			authState.login({ userId: '2', username: 'u', role, expiresIn: 900 }, { broadcast: false });
			fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
			const { findByTestId, queryByTestId } = render(Page);
			await findByTestId('settings-books-lock');
			expect(queryByTestId('settings-vat-rates-manage-link')).not.toBeNull();
			expect(queryByTestId('settings-vat-codes-manage-link')).toBeNull();
			authState.clearSession({ broadcast: false });
		});
	}
});

function reponse(description: string | null): CompanyCurrentResponse {
	return {
		company: {
			id: 1,
			name: 'Test SA',
			address: 'Rue Test 1\n1000 Lausanne',
			ideNumber: null,
			orgType: 'Pme',
			accountingLanguage: 'FR',
			instanceLanguage: 'FR',
			version: 1,
		} as unknown as CompanyCurrentResponse['company'],
		bankAccounts: [
			{
				id: 7,
				bankName: 'UBS',
				description,
				iban: 'CH9300762011623852957',
				qrIban: null,
				isPrimary: true,
			},
		],
	};
}

describe('page Paramètres — nom des comptes bancaires (Story 26-2b, D9)', () => {
	beforeEach(() => {
		// Revue P3 (P3-B3, E3-3, A3-3) : `resetAllMocks` vide aussi les files `…Once` et les
		// implémentations posées par un test, que `clearAllMocks` laissait au test suivant.
		vi.resetAllMocks();
	});

	it('avec description : « UBS — Personnel »', async () => {
		fetchCompanyCurrentMock.mockResolvedValue(reponse('Personnel'));
		const { findByTestId } = render(Page);
		expect((await findByTestId('settings-bank-name-7')).textContent).toBe('UBS — Personnel');
	});

	it('sans description : la banque seule', async () => {
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId } = render(Page);
		expect((await findByTestId('settings-bank-name-7')).textContent).toBe('UBS');
	});
});

// Story 28-2 (#520, AC9 — A1/A2) — un refus du verrou de période s'affiche par
// son message, jamais « [object Object] » ; une panne imprévue par le générique.
describe('page Paramètres — erreurs du verrou de période (Story 28-2, A1/A2)', () => {
	const REFUS = {
		code: 'VALIDATION_ERROR',
		message: 'La date doit suivre le verrou actuel.',
		status: 400,
	};

	beforeEach(() => {
		// Revue P3 (P3-B3, E3-3, A3-3) : `resetAllMocks` vide aussi les files `…Once` et les
		// implémentations posées par un test, que `clearAllMocks` laissait au test suivant.
		vi.resetAllMocks();
		vi.spyOn(console, 'error').mockImplementation(() => {});
	});

	function verrouillee(): CompanyCurrentResponse {
		const r = reponse(null);
		(r.company as unknown as { booksLockedThrough: string }).booksLockedThrough = '2026-03-31';
		return r;
	}

	async function verrouiller(rejet: unknown): Promise<HTMLElement> {
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		lockBooksMock.mockRejectedValue(rejet);
		const { findByTestId, container } = render(Page);
		await findByTestId('settings-books-lock');
		const date = container.querySelector('#books-lock-through') as HTMLInputElement;
		await fireEvent.input(date, { target: { value: '2026-06-30' } });
		await fireEvent.click(await findByTestId('books-lock-submit'));
		const erreur = await findByTestId('books-lock-error');
		expect(lockBooksMock).toHaveBeenCalledTimes(1);
		return erreur;
	}

	async function deverrouiller(rejet: unknown): Promise<HTMLElement> {
		fetchCompanyCurrentMock.mockResolvedValue(verrouillee());
		releaseBooksLockMock.mockRejectedValue(rejet);
		const { findByTestId, container } = render(Page);
		await fireEvent.click(await findByTestId('books-lock-release-toggle'));
		// Le motif est saisi : sans lui, `submitUnlock` sort avant tout appel
		// et le test passerait sans exercer A2.
		const motif = container.querySelector('#books-unlock-motif') as HTMLInputElement;
		await fireEvent.input(motif, { target: { value: 'Correction' } });
		await fireEvent.click(await findByTestId('books-lock-release-submit'));
		const erreur = await findByTestId('books-lock-error');
		expect(releaseBooksLockMock).toHaveBeenCalledTimes(1);
		return erreur;
	}

	it('A1 — verrouillage refusé par une ApiError → son message', async () => {
		const erreur = await verrouiller(REFUS);
		expect(erreur.textContent).toBe(REFUS.message);
		expect(document.body.textContent).not.toContain('[object Object]');
	});

	it('A1 — verrouillage en échec imprévu → le générique, pas le message technique', async () => {
		const erreur = await verrouiller(new Error('boom'));
		expect(erreur.textContent).toBe('Erreur inattendue.');
		expect(erreur.textContent).not.toContain('boom');
	});

	it('A2 — déverrouillage refusé par une ApiError → son message', async () => {
		const erreur = await deverrouiller(REFUS);
		expect(erreur.textContent).toBe(REFUS.message);
		expect(document.body.textContent).not.toContain('[object Object]');
	});

	it('A2 — déverrouillage en échec imprévu → le générique', async () => {
		const erreur = await deverrouiller(new Error('boom'));
		expect(erreur.textContent).toBe('Erreur inattendue.');
	});

	it('#1789 — la date du verrou s’affiche au format suisse, jamais en ISO', async () => {
		fetchCompanyCurrentMock.mockResolvedValue(verrouillee());
		const { findByTestId } = render(Page);
		const section = await findByTestId('settings-books-lock');
		expect(section.textContent).toContain('Livres verrouillés jusqu\'au 31.03.2026 inclus.');
		expect(section.textContent).not.toContain('2026-03-31');
	});
});

// Story 35-5a (#907, AC4, D7) — la borne saisissable du verrou est la veille du jour **de
// Zurich**, celui que juge le serveur (`companies.rs`, `through >= aujourd_hui`), quel que
// soit le fuseau du poste (revue P1, E1 : la veille du jour du poste proposait, sur un poste à
// l'est de Zurich, une borne refusée). Fuseau épinglé (la CI tourne en UTC) ; faux minuteurs
// sur la seule `Date` (des minuteurs entièrement factices bloqueraient `findByTestId`).
async function borneDuVerrou(instant: string): Promise<string | null> {
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(new Date(instant));
	fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
	const { findByTestId, container } = render(Page);
	await findByTestId('settings-books-lock');
	const date = container.querySelector('#books-lock-through') as HTMLInputElement;
	return date.getAttribute('max');
}

describe('page Paramètres — borne du verrou la nuit (Story 35-5a, AC4)', () => {
	pinTimeZone('Europe/Zurich');

	beforeEach(() => {
		vi.resetAllMocks();
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	const borne = borneDuVerrou;

	it('à 00 h 30 le 11 mars à Zurich (23 h 30 UTC le 10), la borne est le 10 mars (M9 : veille UTC → 9 mars)', async () => {
		expect(await borne('2026-03-10T23:30:00Z')).toBe('2026-03-10');
	});

	it('le jour, en été : la veille du jour local', async () => {
		expect(await borne('2026-06-15T10:00:00Z')).toBe('2026-06-14');
	});

	it('à 00 h 30 le 1er mars à Zurich : la veille est le 28 février (champs locaux)', async () => {
		expect(await borne('2026-02-28T23:30:00Z')).toBe('2026-02-28');
	});

	it('à 00 h 30 le 1er janvier à Zurich : la veille est le 31 décembre', async () => {
		expect(await borne('2025-12-31T23:30:00Z')).toBe('2025-12-31');
	});

	it('à 00 h 30 le 2 juillet à Zurich (heure d’été, 22 h 30 UTC le 1er) : le 1er juillet', async () => {
		expect(await borne('2026-07-01T22:30:00Z')).toBe('2026-07-01');
	});

	// Story 110-7 (#1129) — la borne se relit à l'entrée dans chacun des deux champs de date.
	it('#1129 — page ouverte à 23 h 50, champ pris à 00 h 30 : la borne passe du 9 au 10 mars (verrou et déverrouillage)', async () => {
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		try {
			fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
			vi.useFakeTimers({ toFake: ['Date'] });
			vi.setSystemTime(new Date('2026-03-10T22:50:00Z'));
			const base = reponse(null);
			fetchCompanyCurrentMock.mockResolvedValue({
				...base,
				company: { ...base.company, booksLockedThrough: '2026-01-31' } as CompanyCurrentResponse['company'],
			});
			const { findByTestId, container, getByTestId } = render(Page);
			await findByTestId('settings-books-lock');
			const lock = container.querySelector('#books-lock-through') as HTMLInputElement;
			expect(lock.getAttribute('max')).toBe('2026-03-09');
			vi.setSystemTime(new Date('2026-03-10T23:30:00Z'));
			await fireEvent.focus(lock);
			expect(lock.getAttribute('max')).toBe('2026-03-10');
			vi.setSystemTime(new Date('2026-03-11T23:30:00Z'));
			await fireEvent.click(getByTestId('books-lock-release-toggle'));
			const unlock = container.querySelector('#books-unlock-through') as HTMLInputElement;
			expect(unlock.getAttribute('max')).toBe('2026-03-10');
			await fireEvent.focus(unlock);
			expect(unlock.getAttribute('max')).toBe('2026-03-11');
		} finally {
			authState.clearSession({ broadcast: false });
		}
	});
});

describe('page Paramètres — borne du verrou, poste hors de Suisse (Story 35-5a, revue P1 E1)', () => {
	beforeEach(() => {
		vi.resetAllMocks();
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	describe('poste à New York', () => {
		pinTimeZone('America/New_York');
		it('18 h 30 le 10 mars à New York, 00 h 30 le 11 à Zurich : la borne est le 10 mars (jour du poste : 9)', async () => {
			expect(await borneDuVerrou('2026-03-10T23:30:00Z')).toBe('2026-03-10');
		});
	});

	describe('poste à Athènes', () => {
		pinTimeZone('Europe/Athens');
		it('00 h 30 le 11 mars à Athènes, 23 h 30 le 10 à Zurich : la borne est le 9 mars (jour du poste : 10, refusé par le serveur)', async () => {
			expect(await borneDuVerrou('2026-03-10T22:30:00Z')).toBe('2026-03-09');
		});
	});
});

// Story 33-5 (#909, AC-9) — corriger l'adresse de la société.
describe('page Paramètres — adresse de la société (Story 33-5)', () => {
	const structured = {
		street: 'Rue Test',
		building: '1',
		postalCode: '1000',
		city: 'Lausanne',
		country: 'SU',
	};

	function societe(overrides: Record<string, unknown> = {}): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				addressStructured: structured,
				addressCountryKnown: true,
				...overrides,
			} as CompanyCurrentResponse['company'],
		};
	}

	function connecter(role: string) {
		authState.login({ userId: '1', username: 'u', role, expiresIn: 900 }, { broadcast: false });
	}

	beforeEach(() => {
		// Revue P3 (P3-B3, E3-3, A3-3) : `resetAllMocks` vide aussi les files `…Once` et les
		// implémentations posées par un test, que `clearAllMocks` laissait au test suivant.
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({
			sessionIdleMinutes: 60,
			version: 0,
			min: 1,
			max: 1440,
			rememberDeviceEnabled: true,
			rememberDeviceDays: 30,
			rememberDaysMin: 1,
			rememberDaysMax: 30,
		});
	});

	it('Administrateur : préremplit depuis les composants et envoie la version', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		updateCompanyAddressMock.mockResolvedValue({
			...societe().company,
			address: 'Rue Test 1\n1000 Lausanne\nCH',
			version: 2,
		});
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));

		const postal = getByTestId('settings-company-address-postal-code-input') as HTMLInputElement;
		expect(postal.value).toBe('1000');
		const country = getByTestId('settings-company-address-country-input') as HTMLInputElement;
		expect(country.value).toBe('SU');
		await fireEvent.input(country, { target: { value: 'CH' } });
		await fireEvent.click(getByTestId('settings-company-address-save'));

		await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyAddressMock).toHaveBeenCalledWith({
			address: { ...structured, country: 'CH' },
			version: 1,
		});
		await vi.waitFor(() =>
			expect(queryByTestId('settings-company-address-country-input')).toBeNull(),
		);
		authState.clearSession({ broadcast: false });
	});

	it('une société sans composants part de CH, le serveur en décide', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(
			societe({
				addressStructured: { street: '', building: '', postalCode: '', city: '', country: '' },
			}),
		);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		const country = getByTestId('settings-company-address-country-input') as HTMLInputElement;
		expect(country.value).toBe('CH');
		authState.clearSession({ broadcast: false });
	});

	it('affiche le refus du serveur et garde le formulaire ouvert', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		updateCompanyAddressMock.mockRejectedValue({
			code: 'VALIDATION_ERROR',
			message: 'adresse : le pays « XX » est inconnu',
			status: 400,
		});
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		await fireEvent.click(getByTestId('settings-company-address-save'));
		const error = await findByTestId('settings-company-address-error');
		expect(error.textContent).toContain('XX');
		expect(getByTestId('settings-company-address-country-input')).toBeTruthy();
		authState.clearSession({ broadcast: false });
	});

	// Story 34-6 (#953, AC-1) — récrit : ce test affirmait le défaut (« le second essai
	// part avec la version rechargée » et réussit, sans rien montrer de l'écriture
	// concurrente). La ville relue est maintenant affichée sous son champ, la saisie
	// reste, et rien ne part avant le second clic.
	it('un conflit de version montre la valeur enregistrée entre-temps avant de la remplacer', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		fetchCompanyCurrentMock.mockResolvedValueOnce(
			societe({ version: 9, addressStructured: { ...structured, city: 'Nyon' } }),
		);
		updateCompanyAddressMock.mockRejectedValueOnce({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'conflit',
			status: 409,
		});
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		await fireEvent.input(getByTestId('settings-company-address-city-input'), {
			target: { value: 'Morges' },
		});
		await fireEvent.click(getByTestId('settings-company-address-save'));

		const relue = await findByTestId('settings-company-address-conflict-changed-city');
		expect(relue.textContent).toContain('Nyon');
		expect((await findByTestId('settings-company-address-conflict-notice')).textContent).toContain(
			'remplacera',
		);
		expect((getByTestId('settings-company-address-city-input') as HTMLInputElement).value).toBe('Morges');
		expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2);
		expect(updateCompanyAddressMock).toHaveBeenCalledTimes(1);

		// Second clic : la saisie part, avec la version relue.
		updateCompanyAddressMock.mockResolvedValue(societe({ version: 10 }).company);
		await fireEvent.click(getByTestId('settings-company-address-save'));
		await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(2));
		expect(updateCompanyAddressMock.mock.calls[1][0]).toEqual({
			address: { ...structured, city: 'Morges' },
			version: 9,
		});
		authState.clearSession({ broadcast: false });
	});

	for (const role of ['Comptable', 'Consultation']) {
		it(`${role} : lit l'adresse et l'avis, sans bouton Modifier`, async () => {
			connecter(role);
			fetchCompanyCurrentMock.mockResolvedValue(societe({ addressCountryKnown: false }));
			const { findByTestId, queryByTestId } = render(Page);
			await findByTestId('settings-company-address');
			expect(queryByTestId('settings-company-address-edit')).toBeNull();
			expect(queryByTestId('settings-company-address-country-unknown')).not.toBeNull();
			authState.clearSession({ broadcast: false });
		});
	}

	it("l'avis suit le jugement du serveur, et rien d'autre", async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ addressCountryKnown: true }));
		const { findByTestId, queryByTestId } = render(Page);
		await findByTestId('settings-company-address');
		expect(queryByTestId('settings-company-address-country-unknown')).toBeNull();
		authState.clearSession({ broadcast: false });
	});

	it("l'avis disparaît quand la correction est enregistrée", async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ addressCountryKnown: false }));
		updateCompanyAddressMock.mockResolvedValue(
			societe({ addressCountryKnown: true, version: 2 }).company,
		);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await findByTestId('settings-company-address-country-unknown');
		await fireEvent.click(getByTestId('settings-company-address-edit'));
		await fireEvent.click(getByTestId('settings-company-address-save'));
		await vi.waitFor(() =>
			expect(queryByTestId('settings-company-address-country-unknown')).toBeNull(),
		);
		authState.clearSession({ broadcast: false });
	});
});

// Revue P1 (E-L6) — Annuler referme sans envoyer, et Modifier repart de l'enregistré.
describe('page Paramètres — adresse : Annuler', () => {
	it('Annuler n’envoie rien et Modifier repart des valeurs enregistrées', async () => {
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		// Revue P3 (P3-B3, E3-3, A3-3) : `resetAllMocks` vide aussi les files `…Once` et les
		// implémentations posées par un test, que `clearAllMocks` laissait au test suivant.
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
		const base = reponse(null);
		fetchCompanyCurrentMock.mockResolvedValue({
			...base,
			company: {
				...base.company,
				addressStructured: { street: 'Rue Test', building: '1', postalCode: '1000', city: 'Lausanne', country: 'CH' },
				addressCountryKnown: true,
			} as CompanyCurrentResponse['company'],
		});
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		await fireEvent.input(getByTestId('settings-company-address-city-input'), {
			target: { value: 'Ailleurs' },
		});
		await fireEvent.click(getByTestId('settings-company-address-cancel'));
		expect(queryByTestId('settings-company-address-city-input')).toBeNull();
		expect(updateCompanyAddressMock).not.toHaveBeenCalled();
		await fireEvent.click(getByTestId('settings-company-address-edit'));
		const city = getByTestId('settings-company-address-city-input') as HTMLInputElement;
		expect(city.value).toBe('Lausanne');
		authState.clearSession({ broadcast: false });
	});
});

// Story 34-6 (#953) — après un 409, chaque édition de la société montre l'écriture
// concurrente avant de l'écraser. Les trois blocs suivent la même règle
// (`companyEditConflict`), et ce bloc-ci les exerce par l'écran.
describe('page Paramètres — conflit de version des trois éditions (Story 34-6)', () => {
	const ADRESSE = { street: 'Rue Test', building: '1', postalCode: '1000', city: 'Lausanne', country: 'CH' };
	const CONFLIT = { code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'conflit', status: 409 };

	function societe(overrides: Record<string, unknown> = {}): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				addressStructured: ADRESSE,
				addressCountryKnown: true,
				email: 'info@test.ch',
				phone: '+41 21 000 00 00',
				website: 'https://test.ch',
				...overrides,
			} as CompanyCurrentResponse['company'],
		};
	}

	/** Relu après le 409 : la version a bougé, plus ce que l'autre a écrit. */
	function relue(overrides: Record<string, unknown> = {}): CompanyCurrentResponse {
		return societe({ version: 9, ...overrides });
	}

	beforeEach(() => {
		// Revue P3 (P3-B3, E3-3, A3-3) : `resetAllMocks` vide aussi les files `…Once` et les
		// implémentations posées par un test, que `clearAllMocks` laissait au test suivant.
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
	});

	async function saisir(getByTestId: (id: string) => HTMLElement, id: string, value: string) {
		await fireEvent.input(getByTestId(id), { target: { value } });
	}

	// ---------------------------------------------------------------- nom
	describe('nom', () => {
		it('accents décomposés relus composés : déjà enregistré, l’édition se ferme (câblage de la page)', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ name: 'Genève SA'.normalize('NFC') }));
			updateCompanyNameMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-name-edit'));
			await saisir(getByTestId, 'settings-company-name-input', 'Genève SA'.normalize('NFD'));
			await fireEvent.click(getByTestId('settings-company-name-save'));
			await vi.waitFor(() => expect(queryByTestId('settings-company-name-input')).toBeNull());
			expect(notifySuccessMock).toHaveBeenCalledWith(expect.stringContaining('déjà enregistr'));
			expect(updateCompanyNameMock).toHaveBeenCalledTimes(1);
		});
	});

	// ---------------------------------------------------------------- adresse
	describe('adresse', () => {
		async function ouvrir(apres409: CompanyCurrentResponse) {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(apres409);
			updateCompanyAddressMock.mockRejectedValueOnce(CONFLIT);
			const r = render(Page);
			await fireEvent.click(await r.findByTestId('settings-company-address-edit'));
			return r;
		}

		it('AC-2 — aucun champ du bloc n’a changé : le message actuel, sans valeur, et l’essai suivant aboutit', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(relue({ phone: '+41 22 999 99 99' }));
			await saisir(getByTestId, 'settings-company-address-postal-code-input', '1003');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			expect((await findByTestId('settings-company-address-error')).textContent).toContain('rechargées');
			expect(queryByTestId('settings-company-address-conflict-notice')).toBeNull();
			expect(queryByTestId('settings-company-address-conflict-changed-postal-code')).toBeNull();

			updateCompanyAddressMock.mockResolvedValue(societe({ version: 10 }).company);
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(2));
			expect(updateCompanyAddressMock.mock.calls[1][0]).toEqual({
				address: { ...ADRESSE, postalCode: '1003' },
				version: 9,
			});
		});

		it('le NPA en conflit se nomme en kebab-case, comme les autres testids (revue P1, B-3)', async () => {
			const { getByTestId, findByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, postalCode: '1004' } }),
			);
			await saisir(getByTestId, 'settings-company-address-postal-code-input', '1003');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			expect(
				(await findByTestId('settings-company-address-conflict-changed-postal-code')).textContent,
			).toContain('1004');
		});

		// Story 110-7 (#997) — chaque champ désigne sa ligne d'avis tant qu'elle est affichée.
		it('#997 — le champ en conflit a aria-describedby égal à l’id de sa ligne ; sans conflit, aucun', async () => {
			const { getByTestId, findByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, postalCode: '1004' } }),
			);
			const npa = getByTestId('settings-company-address-postal-code-input');
			expect(npa.getAttribute('aria-describedby')).toBeNull();
			await saisir(getByTestId, 'settings-company-address-postal-code-input', '1003');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			const ligne = await findByTestId('settings-company-address-conflict-changed-postal-code');
			expect(ligne.id).not.toBe('');
			await vi.waitFor(() => expect(npa.getAttribute('aria-describedby')).toBe(ligne.id));
			expect(document.getElementById(ligne.id)).toBe(ligne);
			expect(getByTestId('settings-company-address-city-input').getAttribute('aria-describedby')).toBeNull();
		});

		// Story 110-7 (#991) — « Repris… » décrit le champ ; « Enregistré entre-temps » décrit la
		// valeur de l'autre, que le prochain envoi remplace : elle reste tant que le champ ne la porte pas.
		it('#991 — la ligne « Repris » suit la saisie ; la ligne « Enregistré » reste jusqu’à la valeur enregistrée', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, street: 'Avenue Neuve', city: 'Nyon' } }),
			);
			await saisir(getByTestId, 'settings-company-address-street-input', 'Ma rue');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await findByTestId('settings-company-address-conflict-changed-street');
			await findByTestId('settings-company-address-conflict-merged-city');
			// Retoucher le champ repris : sa ligne disparaît ; le rétablir : elle revient.
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			expect(queryByTestId('settings-company-address-conflict-merged-city')).toBeNull();
			await saisir(getByTestId, 'settings-company-address-city-input', 'Nyon');
			expect(queryByTestId('settings-company-address-conflict-merged-city')).not.toBeNull();
			// Retoucher le champ en conflit vers une autre valeur : sa ligne et l'avis « remplacera » restent.
			await saisir(getByTestId, 'settings-company-address-street-input', 'Une troisième');
			expect(queryByTestId('settings-company-address-conflict-changed-street')).not.toBeNull();
			expect(queryByTestId('settings-company-address-conflict-notice')?.textContent).toContain('remplacera');
			// Y retaper la valeur enregistrée : la ligne disparaît, et l'avis « remplacera » avec elle.
			await saisir(getByTestId, 'settings-company-address-street-input', 'Avenue Neuve');
			expect(queryByTestId('settings-company-address-conflict-changed-street')).toBeNull();
			expect(queryByTestId('settings-company-address-conflict-notice')?.textContent ?? '').not.toContain('remplacera');
			// Le champ resté « repris » garde son avis de bloc.
			expect(queryByTestId('settings-company-address-conflict-notice')?.textContent).toContain('repris la valeur');
		});

		it('AC-3 — déjà enregistré : l’édition se ferme, la notification le dit, aucun second envoi (M3)', async () => {
			const { getByTestId, queryByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, city: 'Morges' } }),
			);
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await vi.waitFor(() => expect(queryByTestId('settings-company-address-city-input')).toBeNull());
			expect(notifySuccessMock).toHaveBeenCalledWith(expect.stringContaining('déjà enregistr'));
			expect(updateCompanyAddressMock).toHaveBeenCalledTimes(1);
		});

		// Story 58-5 (#1015) — l'avis « Repris de l'enregistrement entre-temps » se coupe aussi dans son
		// cadre (`wrap-anywhere`, `CompanyConflictNotice.svelte:43`). Mutation : le retirer de la seule
		// ligne 43. Garde de classe : la preuve de l'effet est la mesure du navigateur (recette).
		it('#1015 — l’avis de fusion se coupe dans son cadre (wrap-anywhere)', async () => {
			const { getByTestId, findByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, street: 'x'.repeat(200) } }),
			);
			await saisir(getByTestId, 'settings-company-address-postal-code-input', '1003');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			const avis = await findByTestId('settings-company-address-conflict-merged-street');
			expect(avis.classList.contains('wrap-anywhere')).toBe(true);
		});

		it('AC-5 ter — fusion : la rue de l’autre est reprise, le NPA saisi reste, le second clic écrit les deux (M6)', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, street: 'Avenue Neuve' } }),
			);
			await saisir(getByTestId, 'settings-company-address-postal-code-input', '1003');
			await fireEvent.click(getByTestId('settings-company-address-save'));

			expect((await findByTestId('settings-company-address-conflict-merged-street')).textContent).toContain(
				'Avenue Neuve',
			);
			expect(queryByTestId('settings-company-address-conflict-notice')).not.toBeNull();
			expect(queryByTestId('settings-company-address-error')).toBeNull();
			expect((getByTestId('settings-company-address-street-input') as HTMLInputElement).value).toBe('Avenue Neuve');
			expect((getByTestId('settings-company-address-postal-code-input') as HTMLInputElement).value).toBe('1003');

			updateCompanyAddressMock.mockResolvedValue(societe({ version: 10 }).company);
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(2));
			expect(updateCompanyAddressMock.mock.calls[1][0].address).toEqual({
				...ADRESSE,
				street: 'Avenue Neuve',
				postalCode: '1003',
			});
		});

		it('AC-5 — second conflit : la rue reprise, et la ville n’est plus en conflit (M2)', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, city: 'Nyon' } }),
			);
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await findByTestId('settings-company-address-conflict-changed-city');

			// Troisième écriture, sur la rue seule.
			fetchCompanyCurrentMock.mockResolvedValueOnce(
				societe({ version: 11, addressStructured: { ...ADRESSE, city: 'Nyon', street: 'Avenue Neuve' } }),
			);
			updateCompanyAddressMock.mockRejectedValueOnce(CONFLIT);
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await findByTestId('settings-company-address-conflict-merged-street');
			expect(queryByTestId('settings-company-address-conflict-changed-city')).toBeNull();
			expect((getByTestId('settings-company-address-city-input') as HTMLInputElement).value).toBe('Morges');
		});

		it('AC-6 — relecture impossible : le message reste, la saisie aussi, aucun avis de valeur', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockRejectedValueOnce(new Error('réseau'));
			updateCompanyAddressMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-address-edit'));
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			expect((await findByTestId('settings-company-address-error')).textContent).toContain(
				'rechargement impossible',
			);
			expect((getByTestId('settings-company-address-city-input') as HTMLInputElement).value).toBe('Morges');
			expect(queryByTestId('settings-company-address-conflict-notice')).toBeNull();
		});

		it('AC-6 bis — Annuler puis Modifier : l’avis est remis à zéro', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, city: 'Nyon' } }),
			);
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await findByTestId('settings-company-address-conflict-notice');
			await fireEvent.click(getByTestId('settings-company-address-cancel'));
			await fireEvent.click(getByTestId('settings-company-address-edit'));
			expect(queryByTestId('settings-company-address-conflict-notice')).toBeNull();
			expect(queryByTestId('settings-company-address-conflict-changed-city')).toBeNull();
			expect((getByTestId('settings-company-address-city-input') as HTMLInputElement).value).toBe('Nyon');
		});

		it('AC-6 bis — un enregistrement réussi remet l’avis à zéro', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(
				relue({ addressStructured: { ...ADRESSE, city: 'Nyon' } }),
			);
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await findByTestId('settings-company-address-conflict-notice');
			updateCompanyAddressMock.mockResolvedValue(
				societe({ version: 10, addressStructured: { ...ADRESSE, city: 'Morges' } }).company,
			);
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await vi.waitFor(() => expect(queryByTestId('settings-company-address-city-input')).toBeNull());
			await fireEvent.click(getByTestId('settings-company-address-edit'));
			expect(queryByTestId('settings-company-address-conflict-notice')).toBeNull();
		});
	});

	// ----------------------------------------------------------------- e-mail
	describe('e-mail (un champ)', () => {
		async function ouvrir(apres409: CompanyCurrentResponse) {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(apres409);
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			const r = render(Page);
			await fireEvent.click(await r.findByTestId('settings-company-email-edit'));
			return r;
		}

		it('AC-1 — la valeur relue est montrée, la saisie gardée, puis le second clic la remplace', async () => {
			const { getByTestId, findByTestId } = await ouvrir(relue({ email: 'autre@test.ch' }));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			expect((await findByTestId('settings-company-email-conflict-changed-email')).textContent).toContain(
				'autre@test.ch',
			);
			expect((getByTestId('settings-company-email-input') as HTMLInputElement).value).toBe('moi@test.ch');
			expect(updateCompanyEmailMock).toHaveBeenCalledTimes(1);
			updateCompanyEmailMock.mockResolvedValue(societe({ version: 10, email: 'moi@test.ch' }).company);
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(updateCompanyEmailMock).toHaveBeenCalledTimes(2));
			expect(updateCompanyEmailMock.mock.calls[1][0]).toEqual({ email: 'moi@test.ch', version: 9 });
		});

		// Story 58-5 (#1015) — l'avis « Enregistré entre-temps » d'une adresse e-mail de 320 caractères
		// sans espace se coupe dans son cadre (`wrap-anywhere`, `CompanyConflictNotice.svelte:37`) :
		// sans lui, le `flex-1` qui le porte s'élargit au mot. Mutation : le retirer de la seule
		// ligne 37. Garde de classe : la preuve de l'effet est la mesure du navigateur (recette).
		it('#1015 — l’avis « Enregistré entre-temps » d’une valeur de 320 caractères se coupe (wrap-anywhere)', async () => {
			const longue = `${'x'.repeat(300)}@${'d'.repeat(14)}.ch`;
			const { getByTestId, findByTestId } = await ouvrir(relue({ email: longue }));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			const avis = await findByTestId('settings-company-email-conflict-changed-email');
			expect(avis.textContent).toContain(longue);
			expect(avis.classList.contains('wrap-anywhere')).toBe(true);
		});

		it('la valeur vidée ailleurs se dit « (vide) »', async () => {
			const { getByTestId, findByTestId } = await ouvrir(relue({ email: null }));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			expect((await findByTestId('settings-company-email-conflict-changed-email')).textContent).toContain('(vide)');
		});

		it('AC-2 — rien n’a changé dans le bloc : le message actuel', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(relue({ phone: '+41 22 999 99 99' }));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			expect((await findByTestId('settings-company-email-error')).textContent).toContain('rechargées');
			expect(queryByTestId('settings-company-email-conflict-notice')).toBeNull();
			// Revue P1 (A-7) : l'essai suivant aboutit, avec la version relue.
			updateCompanyEmailMock.mockResolvedValue(societe({ version: 10, email: 'moi@test.ch' }).company);
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(updateCompanyEmailMock).toHaveBeenCalledTimes(2));
			expect(updateCompanyEmailMock.mock.calls[1][0]).toEqual({ email: 'moi@test.ch', version: 9 });
		});

		it('AC-3 — déjà enregistré : l’édition se ferme sans second envoi', async () => {
			const { getByTestId, queryByTestId } = await ouvrir(relue({ email: 'moi@test.ch' }));
			await saisir(getByTestId, 'settings-company-email-input', '  moi@test.ch ');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(queryByTestId('settings-company-email-input')).toBeNull());
			expect(updateCompanyEmailMock).toHaveBeenCalledTimes(1);
			expect(notifySuccessMock).toHaveBeenCalledWith(expect.stringContaining('déjà enregistr'));
		});
	});

	// ------------------------------------------------------------ coordonnées
	describe('coordonnées (deux champs)', () => {
		async function ouvrir(apres409: CompanyCurrentResponse) {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(apres409);
			updateCompanyContactDetailsMock.mockRejectedValueOnce(CONFLIT);
			const r = render(Page);
			await fireEvent.click(await r.findByTestId('settings-company-contact-edit'));
			return r;
		}

		it('AC-4 — un seul des deux champs a changé : lui seul est nommé (M5)', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(relue({ website: 'https://autre.ch' }));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			expect((await findByTestId('settings-company-contact-conflict-changed-website')).textContent).toContain(
				'https://autre.ch',
			);
			expect(queryByTestId('settings-company-contact-conflict-changed-phone')).toBeNull();
			expect((getByTestId('settings-company-website-input') as HTMLInputElement).value).toBe('https://moi.ch');
		});

		it('AC-5 bis a) — le site écrit ailleurs à la valeur saisie : aucun champ nommé', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(relue({ website: 'X' }));
			await saisir(getByTestId, 'settings-company-phone-input', 'T');
			await saisir(getByTestId, 'settings-company-website-input', 'X');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			expect((await findByTestId('settings-company-contact-error')).textContent).toContain('rechargées');
			expect(queryByTestId('settings-company-contact-conflict-changed-website')).toBeNull();
			expect(queryByTestId('settings-company-contact-conflict-changed-phone')).toBeNull();
		});

		it('AC-5 bis b) — le site à la valeur saisie, le téléphone ailleurs : seul le téléphone est nommé', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(relue({ website: 'X', phone: 'U' }));
			await saisir(getByTestId, 'settings-company-phone-input', 'T');
			await saisir(getByTestId, 'settings-company-website-input', 'X');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			expect((await findByTestId('settings-company-contact-conflict-changed-phone')).textContent).toContain('U');
			expect(queryByTestId('settings-company-contact-conflict-changed-website')).toBeNull();
		});

		it('fusion seule, sans modification : l’avis de fusion, l’édition reste ouverte', async () => {
			const { getByTestId, findByTestId, queryByTestId } = await ouvrir(relue({ phone: 'U' }));
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			expect((await findByTestId('settings-company-contact-conflict-merged-phone')).textContent).toContain('U');
			expect(queryByTestId('settings-company-contact-conflict-notice')).not.toBeNull();
			expect((getByTestId('settings-company-phone-input') as HTMLInputElement).value).toBe('U');
			expect(notifySuccessMock).not.toHaveBeenCalled();
		});

		// Revue P1 (A-1) : l'AC-3 vaut aussi pour les coordonnées (AC-4).
		it('AC-3 — déjà enregistré : l’édition se ferme sans second envoi', async () => {
			const { getByTestId, queryByTestId } = await ouvrir(relue({ website: 'https://moi.ch' }));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await vi.waitFor(() => expect(queryByTestId('settings-company-website-input')).toBeNull());
			expect(updateCompanyContactDetailsMock).toHaveBeenCalledTimes(1);
			expect(notifySuccessMock).toHaveBeenCalledWith(expect.stringContaining('déjà enregistr'));
		});
	});

	// ------------------------------------------- revue P1 : copie, avis, annulation
	// E1-2, A-2, A-6 : la mise à jour de la copie, l'effacement de l'avis quand la relecture
	// échoue, et la remise à zéro par l'annulation, bloc par bloc (chaque bloc a ses lignes).
	describe('copie et avis, par bloc (revue P1)', () => {
		const BLOCS = [
			{
				nom: 'e-mail',
				edit: 'settings-company-email-edit',
				save: 'settings-company-email-save',
				input: 'settings-company-email-input',
				saisie: 'moi@test.ch',
				autre: { email: 'autre@test.ch' },
				changed: 'settings-company-email-conflict-changed-email',
				notice: 'settings-company-email-conflict-notice',
				error: 'settings-company-email-error',
				mock: () => updateCompanyEmailMock,
				annuler: (getAllByText: (t: string) => HTMLElement[]) => getAllByText('Annuler')[0],
			},
			{
				nom: 'coordonnées',
				edit: 'settings-company-contact-edit',
				save: 'settings-company-contact-save',
				input: 'settings-company-website-input',
				saisie: 'https://moi.ch',
				autre: { website: 'https://autre.ch' },
				changed: 'settings-company-contact-conflict-changed-website',
				notice: 'settings-company-contact-conflict-notice',
				error: 'settings-company-contact-error',
				mock: () => updateCompanyContactDetailsMock,
				annuler: (getAllByText: (t: string) => HTMLElement[]) => getAllByText('Annuler')[0],
			},
		] as const;

		for (const b of BLOCS) {
			async function premierConflit() {
				fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
				fetchCompanyCurrentMock.mockResolvedValueOnce(relue(b.autre));
				b.mock().mockRejectedValueOnce(CONFLIT);
				const r = render(Page);
				await fireEvent.click(await r.findByTestId(b.edit));
				await saisir(r.getByTestId, b.input, b.saisie);
				await fireEvent.click(r.getByTestId(b.save));
				await r.findByTestId(b.changed);
				return r;
			}

			it(`${b.nom} — second conflit : la copie a pris la valeur relue, le champ n’est plus en conflit (E1-2)`, async () => {
				const { getByTestId, findByTestId, queryByTestId } = await premierConflit();
				fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ version: 11, ...b.autre }));
				b.mock().mockRejectedValueOnce(CONFLIT);
				await fireEvent.click(getByTestId(b.save));
				expect((await findByTestId(b.error)).textContent).toContain('rechargées');
				expect(queryByTestId(b.changed)).toBeNull();
				expect((getByTestId(b.input) as HTMLInputElement).value).toBe(b.saisie);
			});

			it(`${b.nom} — relecture impossible après un premier avis : l’avis s’efface, la saisie reste (A-2)`, async () => {
				const { getByTestId, findByTestId, queryByTestId } = await premierConflit();
				fetchCompanyCurrentMock.mockRejectedValueOnce(new Error('réseau'));
				b.mock().mockRejectedValueOnce(CONFLIT);
				await fireEvent.click(getByTestId(b.save));
				expect((await findByTestId(b.error)).textContent).toContain('rechargement impossible');
				expect(queryByTestId(b.notice)).toBeNull();
				expect(queryByTestId(b.changed)).toBeNull();
				expect((getByTestId(b.input) as HTMLInputElement).value).toBe(b.saisie);
			});

			it(`${b.nom} — Annuler puis Modifier : l’avis est remis à zéro (A-6)`, async () => {
				const { getByTestId, getAllByText, queryByTestId } = await premierConflit();
				await fireEvent.click(b.annuler(getAllByText));
				await fireEvent.click(getByTestId(b.edit));
				expect(queryByTestId(b.notice)).toBeNull();
				expect(queryByTestId(b.changed)).toBeNull();
			});
		}
	});

	// -------------------------------------- revue P1 (B-1, E1-1) : deux éditions ouvertes
	// Un bloc resté ouvert ne doit jamais envoyer une version plus récente que les valeurs
	// qu'il a montrées (C-e346-8).
	describe('deux éditions ouvertes (revue P1, B-1)', () => {
		it('la relecture d’un bloc ne fait pas partir l’autre avec la version relue si ses champs ont bougé', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			// Relue au 409 de l'e-mail : le téléphone a été changé par un autre.
			fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ phone: '+41 22 999 99 99' }));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-contact-edit'));
			await fireEvent.click(getByTestId('settings-company-email-edit'));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await findByTestId('settings-company-email-error');

			updateCompanyContactDetailsMock.mockRejectedValueOnce(CONFLIT);
			fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ phone: '+41 22 999 99 99' }));
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await vi.waitFor(() => expect(updateCompanyContactDetailsMock).toHaveBeenCalledTimes(1));
			// La version des valeurs montrées (1), non la version relue par l'e-mail (9).
			expect(updateCompanyContactDetailsMock.mock.calls[0][0].version).toBe(1);
			// Son propre 409 montre alors la reprise du téléphone de l'autre.
			expect(
				(await findByTestId('settings-company-contact-conflict-merged-phone')).textContent,
			).toContain('+41 22 999 99 99');
		});

		it('un autre bloc enregistré sur la page ne provoque pas de conflit parasite', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			updateCompanyContactDetailsMock.mockResolvedValueOnce(
				societe({ version: 2, website: 'https://moi.ch' }).company,
			);
			updateCompanyEmailMock.mockResolvedValueOnce(societe({ version: 3, email: 'moi@test.ch' }).company);
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			await fireEvent.click(getByTestId('settings-company-contact-edit'));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await vi.waitFor(() => expect(updateCompanyContactDetailsMock).toHaveBeenCalledTimes(1));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(updateCompanyEmailMock).toHaveBeenCalledTimes(1));
			expect(updateCompanyEmailMock.mock.calls[0][0]).toEqual({ email: 'moi@test.ch', version: 2 });
		});

		// Revue P2 (B2) : en lecture seule et non désactivés, les champs gardent le focus.
		// Revue P3 (B7) : le titre ne promet plus la relecture, que le corps n'exerce pas.
		it('les champs sont en lecture seule pendant l’envoi, sans perdre le focus (E1-3, B2)', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let release: (v: unknown) => void = () => {};
			updateCompanyEmailMock.mockReturnValueOnce(new Promise((r) => (release = r)));
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			await fireEvent.click(getByTestId('settings-company-email-save'));
			const input = getByTestId('settings-company-email-input') as HTMLInputElement;
			await vi.waitFor(() => expect(input.readOnly).toBe(true));
			expect(input.disabled).toBe(false);
			release(societe({ version: 2 }).company);
		});

		// Revue P2 (P2-B1 = E2-1 = A2-5 ; C-e346-10) : une relecture partie avant le succès
		// d'un autre bloc et revenue après ne fait reculer ni `data` ni la version d'une
		// édition ouverte. Le bloc adresse est celui qui adopte (A2-4).
		it('une relecture plus ancienne que le succès d’un autre bloc ne fait rien reculer', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let relire: (v: CompanyCurrentResponse) => void = () => {};
			fetchCompanyCurrentMock.mockReturnValueOnce(new Promise((r) => (relire = r)));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			updateCompanyContactDetailsMock.mockResolvedValueOnce(
				societe({ version: 10, website: 'https://moi.ch' }).company,
			);
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-address-edit'));
			await fireEvent.click(getByTestId('settings-company-email-edit'));
			await fireEvent.click(getByTestId('settings-company-contact-edit'));
			// 1. L'e-mail reçoit un 409 : sa relecture part, et reste en vol.
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2));
			// 2. Les coordonnées réussissent (version 10) : l'adresse, inchangée, adopte 10.
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await vi.waitFor(() => expect(getByTestId('settings-company-website').textContent).toBe('https://moi.ch'));
			// 3. La relecture de l'e-mail revient, servie avant le succès : version 9.
			relire(societe({ version: 9 }));
			await findByTestId('settings-company-email-error');
			// L'affichage ne revient pas à l'ancienne valeur, et l'adresse part avec 10.
			expect(getByTestId('settings-company-website').textContent).toBe('https://moi.ch');
			updateCompanyAddressMock.mockResolvedValueOnce(societe({ version: 11 }).company);
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(1));
			expect(updateCompanyAddressMock.mock.calls[0][0].version).toBe(10);
		});

		it('adresse ouverte : une relecture où ses champs ont bougé ne lui fait pas adopter la version (A2-4)', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(
				relue({ addressStructured: { ...ADRESSE, street: 'Avenue Neuve' } }),
			);
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-address-edit'));
			await fireEvent.click(getByTestId('settings-company-email-edit'));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await findByTestId('settings-company-email-error');
			updateCompanyAddressMock.mockRejectedValueOnce(CONFLIT);
			fetchCompanyCurrentMock.mockResolvedValueOnce(
				relue({ addressStructured: { ...ADRESSE, street: 'Avenue Neuve' } }),
			);
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(1));
			expect(updateCompanyAddressMock.mock.calls[0][0].version).toBe(1);
			expect(
				(await findByTestId('settings-company-address-conflict-merged-street')).textContent,
			).toContain('Avenue Neuve');
		});

		// Revue P3 (P3-B4, A3-1) : `lock_books` ne change pas la version. La version 5 rendue
		// ici est celle d'une écriture d'un AUTRE (sur un autre bloc) faite entre l'ouverture et
		// le verrou : le verrou rend la société la plus récente. Le cas du verrou seul, à
		// version égale, est le test suivant.
		it('le verrou de période fait adopter la société rendue, écrite entre-temps par un autre, aux éditions inchangées (E2-3)', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			lockBooksMock.mockResolvedValueOnce(
				societe({ version: 5, phone: '+41 22 999 99 99', booksLockedThrough: '2026-01-31' }).company,
			);
			updateCompanyEmailMock.mockResolvedValueOnce(societe({ version: 6, email: 'moi@test.ch' }).company);
			const { findByTestId, getByTestId, container } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			const date = container.querySelector('#books-lock-through') as HTMLInputElement;
			await fireEvent.input(date, { target: { value: '2026-01-31' } });
			await fireEvent.click(getByTestId('books-lock-submit'));
			await vi.waitFor(() => expect(lockBooksMock).toHaveBeenCalledTimes(1));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await vi.waitFor(() =>
				expect((getByTestId('books-lock-submit') as HTMLButtonElement).disabled).toBe(true),
			);
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(updateCompanyEmailMock).toHaveBeenCalledTimes(1));
			expect(updateCompanyEmailMock.mock.calls[0][0].version).toBe(5);
		});

		// Revue P3 (P3-B1 = A3-1 ; C-e346-11) : le vrai comportement du serveur, un verrou qui
		// rend la MÊME version. L'écran montre la borne (la mutation `<` → `<=` d'`adoptCompany`
		// ferait ignorer la réponse), et l'édition ouverte garde sa version.
		it('verrouillage à version égale : l’écran montre la borne, l’édition ouverte garde sa version', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			lockBooksMock.mockResolvedValueOnce(societe({ booksLockedThrough: '2026-01-31' }).company);
			updateCompanyEmailMock.mockResolvedValueOnce(societe({ version: 2, email: 'moi@test.ch' }).company);
			const { findByTestId, getByTestId, queryByTestId, container } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			expect(queryByTestId('books-lock-release-toggle')).toBeNull();
			const date = container.querySelector('#books-lock-through') as HTMLInputElement;
			await fireEvent.input(date, { target: { value: '2026-01-31' } });
			await fireEvent.click(getByTestId('books-lock-submit'));
			await findByTestId('books-lock-release-toggle');
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(updateCompanyEmailMock).toHaveBeenCalledTimes(1));
			expect(updateCompanyEmailMock.mock.calls[0][0].version).toBe(1);
		});

		// Revue P3 (P3-B1, E3-1, A3-2 ; C-e346-11) : à version égale, une relecture partie
		// AVANT le verrou et revenue après ne fait pas reculer l'affichage du verrou.
		it('une relecture partie avant le verrou et revenue après ne réaffiche pas l’ancienne borne', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let relire: (v: CompanyCurrentResponse) => void = () => {};
			fetchCompanyCurrentMock.mockReturnValueOnce(new Promise((r) => (relire = r)));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			lockBooksMock.mockResolvedValueOnce(societe({ booksLockedThrough: '2026-01-31' }).company);
			const { findByTestId, getByTestId, queryByTestId, container } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			// 1. L'e-mail reçoit un 409 : sa relecture part (version 1, sans verrou).
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2));
			// 2. L'Administrateur verrouille : même version, la borne est posée.
			const date = container.querySelector('#books-lock-through') as HTMLInputElement;
			await fireEvent.input(date, { target: { value: '2026-01-31' } });
			await fireEvent.click(getByTestId('books-lock-submit'));
			await findByTestId('books-lock-release-toggle');
			// 3. La relecture revient, servie avant le verrou.
			relire(societe());
			await findByTestId('settings-company-email-error');
			expect(queryByTestId('books-lock-release-toggle')).not.toBeNull();
		});

		// Revue P3 (P3-B2 ; C-e346-11) : une relecture plus ancienne que `data` ne juge pas le
		// bloc. Il est jugé contre la société la plus récente, et ne se ferme pas sur « déjà
		// enregistrées » quand un autre a changé la valeur depuis.
		it('une relecture plus ancienne ne ferme pas l’édition sur « déjà enregistrées » à tort', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let relireEmail: (v: CompanyCurrentResponse) => void = () => {};
			fetchCompanyCurrentMock.mockReturnValueOnce(new Promise((r) => (relireEmail = r)));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			updateCompanyContactDetailsMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			await fireEvent.click(getByTestId('settings-company-contact-edit'));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			// 1. L'e-mail reçoit un 409 : sa relecture part.
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2));
			// 2. Les coordonnées reçoivent un 409 : leur relecture rend la version 7, où un autre
			//    a mis l'e-mail à « autre@test.ch ».
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ version: 7, email: 'autre@test.ch' }));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await findByTestId('settings-company-contact-error');
			// 3. La relecture de l'e-mail revient, plus ancienne (version 6), où l'e-mail valait
			//    la saisie.
			relireEmail(societe({ version: 6, email: 'moi@test.ch' }));
			expect((await findByTestId('settings-company-email-conflict-changed-email')).textContent).toContain(
				'autre@test.ch',
			);
			expect(queryByTestId('settings-company-email-input')).not.toBeNull();
			expect(notifySuccessMock).not.toHaveBeenCalled();
		});

		// Story 110-7 (#1014) — la liste des comptes bancaires suit sa propre séquence : une
		// relecture refusée pour sa version de société met quand même la liste à jour.
		const COMPTE_B = { id: 8, bankName: 'PostFinance', description: null, iban: 'CH5604835012345678009', qrIban: null, isPrimary: false };
		function avecComptes(r: CompanyCurrentResponse, comptes: boolean): CompanyCurrentResponse {
			return { ...r, bankAccounts: comptes ? [...r.bankAccounts, COMPTE_B as never] : r.bankAccounts };
		}

		it('#1014 — une relecture refusée pour sa version met quand même à jour la liste des comptes', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let relire: (v: CompanyCurrentResponse) => void = () => {};
			fetchCompanyCurrentMock.mockReturnValueOnce(new Promise((r) => (relire = r)));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			updateCompanyContactDetailsMock.mockResolvedValueOnce(
				societe({ version: 10, website: 'https://moi.ch' }).company,
			);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			await fireEvent.click(getByTestId('settings-company-contact-edit'));
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await vi.waitFor(() => expect(getByTestId('settings-company-website').textContent).toBe('https://moi.ch'));
			expect(queryByTestId('settings-bank-name-8')).toBeNull();
			// La relecture revient, version 9 (refusée), avec un compte de plus.
			relire(avecComptes(societe({ version: 9 }), true));
			await findByTestId('settings-company-email-error');
			await vi.waitFor(() => expect(queryByTestId('settings-bank-name-8')).not.toBeNull());
			expect(queryByTestId('settings-bank-name-7')).not.toBeNull();
		});

		it('#1014 — une relecture plus ancienne n’écrase pas une liste plus fraîche', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let relireAncienne: (v: CompanyCurrentResponse) => void = () => {};
			let relireRecente: (v: CompanyCurrentResponse) => void = () => {};
			fetchCompanyCurrentMock.mockReturnValueOnce(new Promise((r) => (relireAncienne = r)));
			fetchCompanyCurrentMock.mockReturnValueOnce(new Promise((r) => (relireRecente = r)));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			updateCompanyContactDetailsMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			await fireEvent.click(getByTestId('settings-company-contact-edit'));
			// Deux 409, deux relectures en vol : l'ancienne (e-mail) puis la récente (coordonnées).
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(3));
			// La plus récente se résout d'abord (A + B), la plus ancienne ensuite (A seul).
			relireRecente(avecComptes(societe({ version: 9 }), true));
			await vi.waitFor(() => expect(queryByTestId('settings-bank-name-8')).not.toBeNull());
			relireAncienne(avecComptes(societe({ version: 9 }), false));
			await findByTestId('settings-company-email-error');
			expect(queryByTestId('settings-bank-name-8')).not.toBeNull();
		});

		// Revue P3 (P3-B6, E3-4) : l'avis est effacé au départ de l'envoi. Un refus d'une autre
		// nature ne laisse pas un avis périmé, et un second conflit identique refait l'avis.
		it('l’avis est effacé au départ du nouvel envoi', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ email: 'autre@test.ch' }));
			updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-email-edit'));
			await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
			await fireEvent.click(getByTestId('settings-company-email-save'));
			await findByTestId('settings-company-email-conflict-notice');
			updateCompanyEmailMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', message: 'refus', status: 400 });
			await fireEvent.click(getByTestId('settings-company-email-save'));
			expect((await findByTestId('settings-company-email-error')).textContent).toBe('refus');
			expect(queryByTestId('settings-company-email-conflict-notice')).toBeNull();
		});

		// Revue P4 (A4-5) : la même remise à zéro, pour les coordonnées et pour l'adresse.
		it('coordonnées : l’avis est effacé au départ du nouvel envoi', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ website: 'https://autre.ch' }));
			updateCompanyContactDetailsMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-contact-edit'));
			await saisir(getByTestId, 'settings-company-website-input', 'https://moi.ch');
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			await findByTestId('settings-company-contact-conflict-notice');
			updateCompanyContactDetailsMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', message: 'refus', status: 400 });
			await fireEvent.click(getByTestId('settings-company-contact-save'));
			expect((await findByTestId('settings-company-contact-error')).textContent).toBe('refus');
			expect(queryByTestId('settings-company-contact-conflict-notice')).toBeNull();
		});

		it('adresse : l’avis est effacé au départ du nouvel envoi', async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ addressStructured: { ...ADRESSE, city: 'Nyon' } }));
			updateCompanyAddressMock.mockRejectedValueOnce(CONFLIT);
			const { findByTestId, getByTestId, queryByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-address-edit'));
			await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
			await fireEvent.click(getByTestId('settings-company-address-save'));
			await findByTestId('settings-company-address-conflict-notice');
			updateCompanyAddressMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', message: 'refus', status: 400 });
			await fireEvent.click(getByTestId('settings-company-address-save'));
			expect((await findByTestId('settings-company-address-error')).textContent).toBe('refus');
			expect(queryByTestId('settings-company-address-conflict-notice')).toBeNull();
		});
	});

	// Revue P2 (E2-2) : l'adresse retirée ailleurs pendant l'édition.
	it('adresse relue absente : les champs non touchés sont repris vides, le pays reste CH', async () => {
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ addressStructured: null }));
		updateCompanyAddressMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		await saisir(getByTestId, 'settings-company-address-city-input', 'Morges');
		await fireEvent.click(getByTestId('settings-company-address-save'));
		expect((await findByTestId('settings-company-address-conflict-changed-city')).textContent).toContain('(vide)');
		expect((await findByTestId('settings-company-address-conflict-merged-street')).textContent).toContain('(vide)');
		expect((getByTestId('settings-company-address-street-input') as HTMLInputElement).value).toBe('');
		expect((getByTestId('settings-company-address-city-input') as HTMLInputElement).value).toBe('Morges');
		expect((getByTestId('settings-company-address-country-input') as HTMLInputElement).value).toBe('CH');
		expect(queryByTestId('settings-company-address-conflict-merged-country')).toBeNull();
	});

	// Revue P2 (B3, E2-4) : la région vive existe avant le conflit, vide ; l'avis s'y insère.
	it('la région vive de l’avis est présente dès l’ouverture, et l’avis y entre au conflit', async () => {
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		fetchCompanyCurrentMock.mockResolvedValueOnce(relue({ email: 'autre@test.ch' }));
		updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId, getAllByRole } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-email-edit'));
		const regions = getAllByRole('status');
		expect(regions.length).toBeGreaterThan(0);
		await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
		await fireEvent.click(getByTestId('settings-company-email-save'));
		const avis = await findByTestId('settings-company-email-conflict-notice');
		expect(regions.some((r) => r.contains(avis))).toBe(true);
	});

	// Revue P5 (E5-5) : la classe du champ en vol est posée sur les huit champs, et la lecture
	// seule vaut aussi pour les coordonnées et l'adresse (seul l'e-mail était exercé).
	const CHAMPS_DES_BLOCS = {
		email: ['settings-company-email-input'],
		contact: ['settings-company-phone-input', 'settings-company-website-input'],
		address: [
			'settings-company-address-street-input',
			'settings-company-address-building-input',
			'settings-company-address-postal-code-input',
			'settings-company-address-city-input',
			'settings-company-address-country-input',
		],
	} as const;

	it('les huit champs portent la classe du champ en vol', async () => {
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-email-edit'));
		await fireEvent.click(getByTestId('settings-company-contact-edit'));
		await fireEvent.click(getByTestId('settings-company-address-edit'));
		for (const id of Object.values(CHAMPS_DES_BLOCS).flat()) {
			const champ = getByTestId(id);
			for (const classe of PENDING_FIELD_CLASS.split(' ')) {
				expect(champ.classList.contains(classe), `${id} : ${classe}`).toBe(true);
			}
		}
	});

	for (const [bloc, mock] of [
		['contact', () => updateCompanyContactDetailsMock],
		['address', () => updateCompanyAddressMock],
	] as const) {
		it(`${bloc} : les champs sont en lecture seule pendant l’envoi`, async () => {
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
			let release: (v: unknown) => void = () => {};
			mock().mockReturnValueOnce(new Promise((r) => (release = r)));
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId(`settings-company-${bloc}-edit`));
			await fireEvent.click(getByTestId(`settings-company-${bloc}-save`));
			for (const id of CHAMPS_DES_BLOCS[bloc]) {
				await vi.waitFor(() => expect((getByTestId(id) as HTMLInputElement).readOnly).toBe(true));
			}
			release(societe({ version: 2 }).company);
		});
	}
});

// Story 37-1 (AC-7) — le bloc multi-devises vit dans la section Comptabilité ;
// éditable par l'Administrateur seul (ses cas détaillés : `CurrencySettingsSection.test.ts`).
describe('page Paramètres — Comptabilité multi-devises (Story 37-1)', () => {
	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
	});

	it('Administrateur : la case est rendue, active, avec le bouton Enregistrer', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId, getByTestId } = render(Page);
		const box = (await findByTestId('settings-currency-enabled')) as HTMLInputElement;
		expect(box.disabled).toBe(false);
		expect(getByTestId('settings-currency-save')).toBeTruthy();
		authState.clearSession({ broadcast: false });
	});

	it('Comptable : lecture seule — case désactivée, aucun bouton', async () => {
		authState.login({ userId: '2', username: 'u', role: 'Comptable', expiresIn: 900 }, { broadcast: false });
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId, queryByTestId } = render(Page);
		const box = (await findByTestId('settings-currency-enabled')) as HTMLInputElement;
		expect(box.disabled).toBe(true);
		expect(queryByTestId('settings-currency-save')).toBeNull();
		expect(updateCurrencySettingsMock).not.toHaveBeenCalled();
		authState.clearSession({ broadcast: false });
	});
});

// Story 37-2 (AC-6) — la carte « Cours de change », visible en multi-devises seulement.
describe('page Paramètres — carte Cours de change (Story 37-2)', () => {
	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
	});

	it('multi-devises : la carte mène à /settings/exchange-rates', async () => {
		const r = reponse(null);
		r.company = { ...r.company, multiCurrencyEnabled: true };
		fetchCompanyCurrentMock.mockResolvedValue(r);
		const { findByTestId } = render(Page);
		expect(await findByTestId('settings-exchange-rates')).toBeTruthy();
		expect((await findByTestId('settings-exchange-rates-manage-link')).getAttribute('href')).toBe(
			'/settings/exchange-rates',
		);
	});

	it('mono-devise : pas de carte', async () => {
		fetchCompanyCurrentMock.mockResolvedValue(reponse(null));
		const { findByTestId, queryByTestId } = render(Page);
		await findByTestId('settings-currency-enabled');
		expect(queryByTestId('settings-exchange-rates')).toBeNull();
	});
});

// Story v0190-nom-societe (#1097, AC4) — le nom de la société se corrige dans
// Organisation, sur le patron du bloc e-mail.
describe('page Paramètres — nom de la société (Story v0190-nom-societe)', () => {
	const CONFLIT = { code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'conflit', status: 409 };

	function societe(overrides: Record<string, unknown> = {}): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				addressStructured: {
					street: 'Rue Test',
					building: '1',
					postalCode: '1000',
					city: 'Lausanne',
					country: 'CH',
				},
				addressCountryKnown: true,
				email: 'info@test.ch',
				...overrides,
			} as CompanyCurrentResponse['company'],
		};
	}

	function connecter(role: string) {
		authState.login({ userId: '1', username: 'u', role, expiresIn: 900 }, { broadcast: false });
	}

	async function saisir(getByTestId: (id: string) => HTMLElement, id: string, value: string) {
		await fireEvent.input(getByTestId(id), { target: { value } });
	}

	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
	});

	afterEach(() => {
		authState.clearSession({ broadcast: false });
	});

	it('Administrateur : Modifier préremplit le nom, Enregistrer envoie nom et version, affiche le nom reçu', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		updateCompanyNameMock.mockResolvedValue(societe({ name: 'Démo SA', version: 2 }).company);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		expect((await findByTestId('settings-company-name')).textContent).toBe('Test SA');
		await fireEvent.click(getByTestId('settings-company-name-edit'));
		const input = getByTestId('settings-company-name-input') as HTMLInputElement;
		expect(input.value).toBe('Test SA');
		// Revue P1 (E3, C-v0190c-25) : aucun `maxlength`, qui tronquait en silence un nom collé.
		expect(input.hasAttribute('maxlength')).toBe(false);
		await saisir(getByTestId, 'settings-company-name-input', ' Démo SA ');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(updateCompanyNameMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyNameMock).toHaveBeenCalledWith({ name: 'Démo SA', version: 1 });
		await vi.waitFor(() => expect(queryByTestId('settings-company-name-input')).toBeNull());
		expect(getByTestId('settings-company-name').textContent).toBe('Démo SA');
		expect(notifySuccessMock).toHaveBeenCalledWith('Nom de la société enregistré');
	});

	for (const role of ['Comptable', 'Consultation']) {
		it(`${role} : lit le nom, sans bouton Modifier`, async () => {
			connecter(role);
			fetchCompanyCurrentMock.mockResolvedValue(societe());
			const { findByTestId, queryByTestId } = render(Page);
			expect((await findByTestId('settings-company-name')).textContent).toBe('Test SA');
			expect(queryByTestId('settings-company-name-edit')).toBeNull();
		});
	}

	it('vide (ou blanc) : refus local, aucun appel', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', '   ');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		expect((await findByTestId('settings-company-name-error')).textContent).toContain('obligatoire');
		expect(updateCompanyNameMock).not.toHaveBeenCalled();
	});

	// Revue P1 (E3, C-v0190c-25) : la longueur se refuse ici, sans appel ; la saisie reste.
	// Le mock d'`i18nMsg` interpole le repli (story 71-1c) ; les nombres du message se
	// vérifient aussi dans l'E2E (`company-name.spec.ts`), où la vraie fonction les pose.
	it('71 caractères (un nom collé) : refus local, aucun appel, la saisie reste entière', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		const long = 'N'.repeat(71);
		await saisir(getByTestId, 'settings-company-name-input', ` ${long} `);
		await fireEvent.click(getByTestId('settings-company-name-save'));
		expect((await findByTestId('settings-company-name-error')).textContent).toContain('dépasse');
		expect((getByTestId('settings-company-name-input') as HTMLInputElement).value).toBe(` ${long} `);
		expect(updateCompanyNameMock).not.toHaveBeenCalled();
	});

	it('70 caractères après rognage, et 70 caractères hors du plan de base (comptés en points de code) : envoyés', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		updateCompanyNameMock.mockResolvedValue(societe({ version: 2 }).company);
		const { findByTestId, getByTestId } = render(Page);
		for (const nom of ['N'.repeat(70), '𝒜'.repeat(70)]) {
			await fireEvent.click(await findByTestId('settings-company-name-edit'));
			await saisir(getByTestId, 'settings-company-name-input', `  ${nom} `);
			await fireEvent.click(getByTestId('settings-company-name-save'));
			await vi.waitFor(() =>
				expect(updateCompanyNameMock).toHaveBeenLastCalledWith({ name: nom, version: expect.any(Number) }),
			);
		}
		expect(updateCompanyNameMock).toHaveBeenCalledTimes(2);
	});

	it('nom stocké trop long : Modifier le préremplit tel quel, l’envoi inchangé est refusé ici, le raccourcir l’enregistre (V2-N3)', async () => {
		connecter('Admin');
		const stocke = 'S'.repeat(71);
		fetchCompanyCurrentMock.mockResolvedValue(societe({ name: stocke }));
		updateCompanyNameMock.mockResolvedValueOnce(societe({ name: 'S'.repeat(70), version: 2 }).company);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		expect((getByTestId('settings-company-name-input') as HTMLInputElement).value).toBe(stocke);
		await fireEvent.click(getByTestId('settings-company-name-save'));
		expect((await findByTestId('settings-company-name-error')).textContent).toContain('dépasse');
		expect(updateCompanyNameMock).not.toHaveBeenCalled();
		await saisir(getByTestId, 'settings-company-name-input', 'S'.repeat(70));
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(queryByTestId('settings-company-name-input')).toBeNull());
		expect(updateCompanyNameMock.mock.calls[0][0]).toEqual({ name: 'S'.repeat(70), version: 1 });
	});

	it('nom stocké hors du jeu de la QR-facture : l’envoi inchangé rend le refus du serveur, la saisie reste (V2-N3)', async () => {
		connecter('Admin');
		const stocke = 'Démo 张 SA';
		fetchCompanyCurrentMock.mockResolvedValue(societe({ name: stocke }));
		updateCompanyNameMock.mockRejectedValueOnce({
			code: 'VALIDATION_ERROR',
			message: 'Le nom de la société contient un caractère que la QR-facture n’admet pas : « 张 » (U+5F20)',
			status: 400,
		});
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await fireEvent.click(getByTestId('settings-company-name-save'));
		expect((await findByTestId('settings-company-name-error')).textContent).toContain('U+5F20');
		expect((getByTestId('settings-company-name-input') as HTMLInputElement).value).toBe(stocke);
		expect(updateCompanyNameMock).toHaveBeenCalledWith({ name: stocke, version: 1 });
	});

	it('conflit de version : la valeur relue est montrée, la saisie gardée, le second clic part avec la version relue', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ name: 'Autre SA', version: 9 }));
		updateCompanyNameMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		expect((await findByTestId('settings-company-name-conflict-changed-name')).textContent).toContain('Autre SA');
		expect((getByTestId('settings-company-name-input') as HTMLInputElement).value).toBe('Moi SA');
		updateCompanyNameMock.mockResolvedValue(societe({ name: 'Moi SA', version: 10 }).company);
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(updateCompanyNameMock).toHaveBeenCalledTimes(2));
		expect(updateCompanyNameMock.mock.calls[1][0]).toEqual({ name: 'Moi SA', version: 9 });
	});

	it('relecture impossible après un conflit : le message le dit, la saisie reste', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		fetchCompanyCurrentMock.mockRejectedValueOnce(new Error('réseau'));
		updateCompanyNameMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		expect((await findByTestId('settings-company-name-error')).textContent).toContain('rechargez la page');
		expect((getByTestId('settings-company-name-input') as HTMLInputElement).value).toBe('Moi SA');
	});

	it('« Nom␠ » égal au nom relu après rognage : « déjà enregistré », non « conflit » (non-régression, V2-N4 b)', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ name: 'Moi SA', version: 9 }));
		updateCompanyNameMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA ');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(queryByTestId('settings-company-name-input')).toBeNull());
		expect(updateCompanyNameMock).toHaveBeenCalledTimes(1);
		expect(notifySuccessMock).toHaveBeenCalledWith(expect.stringContaining('déjà enregistr'));
	});

	it('nom en cours d’édition, e-mail enregistré : le nom part avec la version neuve, sans conflit (C-v0190c-14)', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		updateCompanyEmailMock.mockResolvedValueOnce(societe({ version: 2, email: 'moi@test.ch' }).company);
		updateCompanyNameMock.mockResolvedValueOnce(societe({ version: 3, name: 'Moi SA' }).company);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await fireEvent.click(getByTestId('settings-company-email-edit'));
		await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
		await fireEvent.click(getByTestId('settings-company-email-save'));
		await vi.waitFor(() => expect(updateCompanyEmailMock).toHaveBeenCalledTimes(1));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(updateCompanyNameMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyNameMock.mock.calls[0][0]).toEqual({ name: 'Moi SA', version: 2 });
	});

	it('nom en cours d’édition, adresse enregistrée : idem', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		updateCompanyAddressMock.mockResolvedValueOnce(societe({ version: 2 }).company);
		updateCompanyNameMock.mockResolvedValueOnce(societe({ version: 3, name: 'Moi SA' }).company);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await fireEvent.click(getByTestId('settings-company-address-edit'));
		await fireEvent.click(getByTestId('settings-company-address-save'));
		await vi.waitFor(() => expect(updateCompanyAddressMock).toHaveBeenCalledTimes(1));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(updateCompanyNameMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyNameMock.mock.calls[0][0]).toEqual({ name: 'Moi SA', version: 2 });
	});

	// Story 1582 (D8) — le nom corrigé suit dans l'en-tête, sans rechargement.
	it('Story 1582 : le nom enregistré met le store de l’en-tête à jour ; une réponse périmée, non', async () => {
		companyIdentity.clear();
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		updateCompanyNameMock.mockResolvedValueOnce(societe({ name: 'Démo SA', version: 2 }).company);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', 'Démo SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(companyIdentity.name).toBe('Démo SA'));

		// Réponse périmée (version 1 < 2) d'un nom DIFFÉRENT : refusée par adoptionDecision.
		updateCompanyNameMock.mockRejectedValueOnce(CONFLIT);
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ name: 'Périmé SA', version: 1 }));
		await fireEvent.click(getByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', 'Autre SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2));
		await vi.waitFor(() => expect(queryByTestId('settings-company-name-save')).not.toBeNull());
		await new Promise((r) => setTimeout(r, 30));
		expect(companyIdentity.name).toBe('Démo SA');
		companyIdentity.clear();
	});

	// Story 80-6, lot B (AC-14) — le menu suit la société, sans rechargement.
	it('la lecture initiale met le menu à jour : la case et le menu disent la même chose', async () => {
		companyIdentity.clear();
		connecter('Comptable');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ managesLeases: true }));
		const { findByTestId } = render(Page);
		expect(((await findByTestId('settings-leases-enabled')) as HTMLInputElement).checked).toBe(true);
		expect(companyIdentity.managesLeases).toBe(true);
		companyIdentity.clear();
	});

	it('la société adoptée met le menu à jour', async () => {
		companyIdentity.clear();
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ managesLeases: false }));
		updateLeasesSettingsMock.mockResolvedValueOnce(societe({ managesLeases: true, version: 2 }).company);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-leases-enabled'));
		expect(companyIdentity.managesLeases, 'cocher ne suffit pas').toBe(false);
		await fireEvent.click(getByTestId('settings-leases-save'));
		await vi.waitFor(() => expect(companyIdentity.managesLeases).toBe(true));
		await vi.waitFor(() =>
			expect((getByTestId('settings-leases-save') as HTMLButtonElement).disabled).toBe(true),
		);
		companyIdentity.clear();
	});

	it('le nom porte la classe du champ en vol et passe en lecture seule pendant l’envoi', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		let release: (v: unknown) => void = () => {};
		updateCompanyNameMock.mockReturnValueOnce(new Promise((r) => (release = r)));
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		const champ = getByTestId('settings-company-name-input') as HTMLInputElement;
		for (const classe of PENDING_FIELD_CLASS.split(' ')) {
			expect(champ.classList.contains(classe), classe).toBe(true);
		}
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(champ.readOnly).toBe(true));
		release(societe({ version: 2 }).company);
	});
});

// Story 96-6 (#1959) — le numéro IDE de la société : cinquième bloc d'édition en ligne de la page,
// sur le patron du nom. Le serveur seul juge la forme : l'écran n'applique aucun contrôle et envoie
// la saisie rognée, ou `null` si elle est vide (effacement).
describe('page Paramètres — numéro IDE de la société (Story 96-6)', () => {
	const CONFLIT = { code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'conflit', status: 409 };
	const IDE = 'CHE109322551';
	const IDE_FORMATE = 'CHE-109.322.551';
	const AUTRE_IDE = 'CHE100000006';
	const AUTRE_IDE_FORMATE = 'CHE-100.000.006';

	function societe(overrides: Record<string, unknown> = {}): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				addressStructured: {
					street: 'Rue Test',
					building: '1',
					postalCode: '1000',
					city: 'Lausanne',
					country: 'CH',
				},
				addressCountryKnown: true,
				email: 'info@test.ch',
				...overrides,
			} as CompanyCurrentResponse['company'],
		};
	}

	function connecter(role: string) {
		authState.login({ userId: '1', username: 'u', role, expiresIn: 900 }, { broadcast: false });
	}

	async function saisir(getByTestId: (id: string) => HTMLElement, id: string, value: string) {
		await fireEvent.input(getByTestId(id), { target: { value } });
	}

	beforeEach(() => {
		vi.resetAllMocks();
		nav.before.length = 0;
		resetUnsavedChangesForTests();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
	});

	afterEach(() => {
		authState.clearSession({ broadcast: false });
	});

	/** Navigation simulée : retenue ? */
	function retenue(): boolean {
		const cancel = vi.fn();
		const n = { type: 'link', to: { url: new URL('http://localhost/reports') }, cancel };
		for (const fn of [...nav.before]) fn(n);
		resetUnsavedChangesForTests();
		return cancel.mock.calls.length > 0;
	}

	it('la ligne IDE s’affiche toujours : valeur formatée, ou « — » ; l’administrateur voit Modifier', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: IDE }));
		const a = render(Page);
		expect((await a.findByTestId('settings-company-ide')).textContent).toBe(IDE_FORMATE);
		expect(a.getByTestId('settings-company-ide-edit')).toBeTruthy();
		a.unmount();

		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		const b = render(Page);
		expect((await b.findByTestId('settings-company-ide')).textContent).toBe('—');
		expect(b.getByTestId('settings-company-ide-edit')).toBeTruthy();
	});

	for (const role of ['Comptable', 'Consultation']) {
		it(`${role} : lit la ligne IDE (valeur et « — »), sans bouton Modifier`, async () => {
			connecter(role);
			fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: IDE }));
			const a = render(Page);
			expect((await a.findByTestId('settings-company-ide')).textContent).toBe(IDE_FORMATE);
			expect(a.queryByTestId('settings-company-ide-edit')).toBeNull();
			a.unmount();

			fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
			const b = render(Page);
			expect((await b.findByTestId('settings-company-ide')).textContent).toBe('—');
			expect(b.queryByTestId('settings-company-ide-edit')).toBeNull();
		});
	}

	it('Modifier préremplit la valeur formatée, sans maxlength ; l’aide dit qu’un PDF figé ne change pas', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: IDE }));
		const { findByTestId, getByTestId, container } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		const input = getByTestId('settings-company-ide-input') as HTMLInputElement;
		expect(input.value).toBe(IDE_FORMATE);
		expect(input.hasAttribute('maxlength')).toBe(false);
		expect(container.textContent).toContain('Un PDF déjà figé ne change pas');
	});

	it('Enregistrer envoie la saisie rognée et la version, sans contrôle de forme local ; affiche le numéro reçu', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: null }));
		updateCompanyIdeMock.mockResolvedValue(societe({ ideNumber: IDE, version: 2 }).company);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		expect((getByTestId('settings-company-ide-input') as HTMLInputElement).value).toBe('');
		await saisir(getByTestId, 'settings-company-ide-input', '  CHE-109.322.551 MWST  ');
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyIdeMock).toHaveBeenCalledWith({ ideNumber: 'CHE-109.322.551 MWST', version: 1 });
		await vi.waitFor(() => expect(queryByTestId('settings-company-ide-input')).toBeNull());
		expect(getByTestId('settings-company-ide').textContent).toBe(IDE_FORMATE);
		expect(notifySuccessMock).toHaveBeenCalledWith('Numéro IDE de la société enregistré');
	});

	// Le serveur seul juge : TVA, IVA, espace insécable et « - » seul partent tels quels.
	for (const saisie of ['CHE-109.322.551 TVA', 'CHE-109.322.551 IVA', 'CHE-109.322 551', '-']) {
		it(`la saisie ${JSON.stringify(saisie)} part telle quelle (aucun contrôle à l’écran)`, async () => {
			connecter('Admin');
			fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: null }));
			updateCompanyIdeMock.mockResolvedValue(societe({ ideNumber: IDE, version: 2 }).company);
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-ide-edit'));
			await saisir(getByTestId, 'settings-company-ide-input', saisie);
			await fireEvent.click(getByTestId('settings-company-ide-save'));
			await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1));
			expect(updateCompanyIdeMock.mock.calls[0][0]).toEqual({ ideNumber: saisie.trim(), version: 1 });
		});
	}

	it('un champ vidé (ou blanc) envoie null : l’effacement ; la ligne montre « — »', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: IDE }));
		updateCompanyIdeMock.mockResolvedValue(societe({ ideNumber: null, version: 2 }).company);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', '   ');
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyIdeMock).toHaveBeenCalledWith({ ideNumber: null, version: 1 });
		await vi.waitFor(() => expect(queryByTestId('settings-company-ide-input')).toBeNull());
		expect(getByTestId('settings-company-ide').textContent).toBe('—');
	});

	it('un refus du serveur s’affiche sous le champ, la saisie reste', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: null }));
		updateCompanyIdeMock.mockRejectedValueOnce({
			code: 'VALIDATION_ERROR',
			message: 'Numéro IDE invalide : checksum invalide',
			status: 400,
		});
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', 'CHE-123.456.789');
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		expect((await findByTestId('settings-company-ide-error')).textContent).toBe(
			'Numéro IDE invalide : checksum invalide',
		);
		expect((getByTestId('settings-company-ide-input') as HTMLInputElement).value).toBe('CHE-123.456.789');
		expect(notifySuccessMock).not.toHaveBeenCalled();
	});

	it('une erreur imprévue affiche le message générique, la saisie reste', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: null }));
		updateCompanyIdeMock.mockRejectedValueOnce(new Error('réseau'));
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		expect((await findByTestId('settings-company-ide-error')).textContent).toBe('Erreur inattendue');
		expect((getByTestId('settings-company-ide-input') as HTMLInputElement).value).toBe(IDE);
	});

	it('conflit de version : la valeur relue est montrée, la saisie gardée, le second envoi part avec la version relue', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: AUTRE_IDE, version: 9 }));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', IDE_FORMATE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		expect(
			(await findByTestId('settings-company-ide-conflict-changed-ide-number')).textContent,
		).toContain(AUTRE_IDE_FORMATE);
		expect((getByTestId('settings-company-ide-input') as HTMLInputElement).value).toBe(IDE_FORMATE);
		updateCompanyIdeMock.mockResolvedValue(societe({ ideNumber: IDE, version: 10 }).company);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(2));
		expect(updateCompanyIdeMock.mock.calls[1][0]).toEqual({ ideNumber: IDE_FORMATE, version: 9 });
	});

	it('l’IDE effacé ailleurs se dit « (vide) » dans l’avis', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: IDE }));
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null, version: 9 }));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', AUTRE_IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		expect(
			(await findByTestId('settings-company-ide-conflict-changed-ide-number')).textContent,
		).toContain('(vide)');
	});

	it('valeur relue égale à la saisie à l’écriture près : « déjà enregistré », l’édition se ferme, un seul envoi', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: IDE, version: 9 }));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', `${IDE} MWST`);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(queryByTestId('settings-company-ide-input')).toBeNull());
		expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1);
		expect(notifySuccessMock).toHaveBeenCalledWith(expect.stringContaining('déjà enregistr'));
	});

	it('« - » saisi quand l’IDE a été effacé ailleurs : conflit, jamais « déjà enregistré »', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: IDE }));
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null, version: 9 }));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', '-');
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await findByTestId('settings-company-ide-conflict-changed-ide-number');
		expect(getByTestId('settings-company-ide-input')).toBeTruthy();
		expect(notifySuccessMock).not.toHaveBeenCalled();
	});

	it('relecture impossible après un conflit : le message le dit, la saisie reste', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		fetchCompanyCurrentMock.mockRejectedValueOnce(new Error('réseau'));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		expect((await findByTestId('settings-company-ide-error')).textContent).toContain('rechargez la page');
		expect((getByTestId('settings-company-ide-input') as HTMLInputElement).value).toBe(IDE);
	});

	it('Annuler n’envoie rien ; Modifier repart de la valeur enregistrée, sans avis ni erreur', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: IDE }));
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: AUTRE_IDE, version: 9 }));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId, queryByTestId, container } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', 'CHE-100.000.012');
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await findByTestId('settings-company-ide-conflict-changed-ide-number');
		const cancel = Array.from(container.querySelectorAll('button')).find((b) => b.textContent?.trim() === 'Annuler');
		await fireEvent.click(cancel!);
		expect(queryByTestId('settings-company-ide-input')).toBeNull();
		await fireEvent.click(getByTestId('settings-company-ide-edit'));
		expect((getByTestId('settings-company-ide-input') as HTMLInputElement).value).toBe(AUTRE_IDE_FORMATE);
		expect(queryByTestId('settings-company-ide-conflict-changed-ide-number')).toBeNull();
		expect(queryByTestId('settings-company-ide-error')).toBeNull();
	});

	it('l’avis est effacé au départ du nouvel envoi', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: AUTRE_IDE, version: 9 }));
		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await findByTestId('settings-company-ide-conflict-changed-ide-number');
		let release: (v: unknown) => void = () => {};
		updateCompanyIdeMock.mockReturnValueOnce(new Promise((r) => (release = r)));
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(2));
		expect(queryByTestId('settings-company-ide-conflict-changed-ide-number')).toBeNull();
		release(societe({ ideNumber: IDE, version: 10 }).company);
	});

	it('le champ porte la classe du champ en vol et passe en lecture seule pendant l’envoi, boutons désactivés', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		let release: (v: unknown) => void = () => {};
		updateCompanyIdeMock.mockReturnValueOnce(new Promise((r) => (release = r)));
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		const champ = getByTestId('settings-company-ide-input') as HTMLInputElement;
		for (const classe of PENDING_FIELD_CLASS.split(' ')) {
			expect(champ.classList.contains(classe), classe).toBe(true);
		}
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(champ.readOnly).toBe(true));
		expect((getByTestId('settings-company-ide-save') as HTMLButtonElement).disabled).toBe(true);
		release(societe({ ideNumber: IDE, version: 2 }).company);
	});

	// Un autre bloc enregistré pendant l'édition ne provoque pas de conflit parasite (dans les deux sens).
	it('IDE ouvert, nom enregistré : l’IDE part avec la version neuve, sans conflit', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		updateCompanyNameMock.mockResolvedValueOnce(societe({ ideNumber: null, version: 2, name: 'Moi SA' }).company);
		updateCompanyIdeMock.mockResolvedValueOnce(societe({ ideNumber: IDE, version: 3 }).company);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await fireEvent.click(getByTestId('settings-company-name-edit'));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(updateCompanyNameMock).toHaveBeenCalledTimes(1));
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyIdeMock.mock.calls[0][0]).toEqual({ ideNumber: IDE, version: 2 });
	});

	it('nom ouvert, IDE enregistré : le nom part avec la version neuve, sans conflit', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		updateCompanyIdeMock.mockResolvedValueOnce(societe({ ideNumber: IDE, version: 2 }).company);
		updateCompanyNameMock.mockResolvedValueOnce(societe({ ideNumber: IDE, version: 3, name: 'Moi SA' }).company);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-name-edit'));
		await fireEvent.click(getByTestId('settings-company-ide-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1));
		await saisir(getByTestId, 'settings-company-name-input', 'Moi SA');
		await fireEvent.click(getByTestId('settings-company-name-save'));
		await vi.waitFor(() => expect(updateCompanyNameMock).toHaveBeenCalledTimes(1));
		expect(updateCompanyNameMock.mock.calls[0][0]).toEqual({ name: 'Moi SA', version: 2 });
	});

	it('IDE changé ailleurs, révélé par la relecture d’un autre bloc : l’IDE n’adopte pas la version, son envoi reçoit son propre 409', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: null }));
		// Relue au 409 de l'e-mail : l'IDE a été saisi par un autre.
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: AUTRE_IDE, version: 9 }));
		updateCompanyEmailMock.mockRejectedValueOnce(CONFLIT);
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await fireEvent.click(getByTestId('settings-company-email-edit'));
		await saisir(getByTestId, 'settings-company-ide-input', IDE);
		await saisir(getByTestId, 'settings-company-email-input', 'moi@test.ch');
		await fireEvent.click(getByTestId('settings-company-email-save'));
		await findByTestId('settings-company-email-error');

		updateCompanyIdeMock.mockRejectedValueOnce(CONFLIT);
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe({ ideNumber: AUTRE_IDE, version: 9 }));
		await fireEvent.click(getByTestId('settings-company-ide-save'));
		await vi.waitFor(() => expect(updateCompanyIdeMock).toHaveBeenCalledTimes(1));
		// La version des valeurs montrées (1), non la version relue par l'e-mail (9).
		expect(updateCompanyIdeMock.mock.calls[0][0].version).toBe(1);
		expect(
			(await findByTestId('settings-company-ide-conflict-changed-ide-number')).textContent,
		).toContain(AUTRE_IDE_FORMATE);
	});

	// La garde de navigation de la page (hôte de plus).
	it('garde de navigation : modifié retient ; remis (même sous une autre écriture) ne retient plus ; Annuler lève', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: IDE }));
		const { findByTestId, getByTestId, container } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		expect(retenue()).toBe(false);
		const champ = getByTestId('settings-company-ide-input');
		await fireEvent.input(champ, { target: { value: AUTRE_IDE } });
		expect(retenue()).toBe(true);
		await fireEvent.input(champ, { target: { value: 'che109322551 mwst' } });
		expect(retenue()).toBe(false);
		await fireEvent.input(champ, { target: { value: AUTRE_IDE } });
		const cancel = Array.from(container.querySelectorAll('button')).find((b) => b.textContent?.trim() === 'Annuler');
		await fireEvent.click(cancel!);
		expect(retenue()).toBe(false);
	});

	it('garde de navigation : « - » saisi sur un IDE vide retient', async () => {
		connecter('Admin');
		fetchCompanyCurrentMock.mockResolvedValue(societe({ ideNumber: null }));
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-ide-edit'));
		await fireEvent.input(getByTestId('settings-company-ide-input'), { target: { value: '-' } });
		expect(retenue()).toBe(true);
	});
});

// Story 48-13 (#1243, D4) — l'adresse, le téléphone et le site web de la société ne
// tronquent plus un texte trop long : sans `maxlength`, le texte part entier, le serveur
// le refuse (il nomme le champ et le nombre pour l'adresse, le maximum pour le téléphone
// et le site), l'écran affiche son message et garde la saisie. L'e-mail a perdu le sien
// à la 48-15 (#1333), qui l'a borné côté serveur : son bloc de test suit celui-ci.
//
// ⚠️ Dans jsdom, un `maxlength` ne contraint pas une valeur posée par programme : les cas
// « part entier » passent AVEC l'attribut (filets, sans preuve du rouge). Le rouge est
// porté par l'assertion d'absence de l'attribut (mutation M4).
describe('page Paramètres — un texte trop long n’est plus coupé (Story 48-13, #1243)', () => {
	const ADRESSE = { street: 'Rue Test', building: '1', postalCode: '1000', city: 'Lausanne', country: 'CH' };
	const RUE_71 = `Rue ${'r'.repeat(67)}`;

	function societe(): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				addressStructured: ADRESSE,
				addressCountryKnown: true,
				email: 'info@test.ch',
				phone: '+41 21 000 00 00',
				website: 'https://test.ch',
			} as CompanyCurrentResponse['company'],
		};
	}

	async function saisir(getByTestId: (id: string) => HTMLElement, id: string, value: string) {
		await fireEvent.input(getByTestId(id), { target: { value } });
	}

	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		fetchCompanyCurrentMock.mockResolvedValue(societe());
	});

	afterEach(() => {
		authState.clearSession({ broadcast: false });
	});

	// Story 48-15 (#1333) : l'e-mail a perdu son `maxlength` à son tour ; son assertion
	// (présence, ici à la 48-13) est devenue une assertion d'absence, au bloc de la 48-15.
	it('AC4 — aucun des cinq champs de l’adresse, ni le téléphone ni le site web n’a de `maxlength` (M4)', async () => {
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		for (const champ of ['street', 'building', 'postal-code', 'city', 'country']) {
			const el = getByTestId(`settings-company-address-${champ}-input`);
			expect(el.hasAttribute('maxlength'), champ).toBe(false);
		}
		await fireEvent.click(getByTestId('settings-company-contact-edit'));
		for (const champ of ['phone', 'website']) {
			expect(getByTestId(`settings-company-${champ}-input`).hasAttribute('maxlength'), champ).toBe(false);
		}
	});

	it('AC4 — une rue de 71 caractères part entière ; le refus du serveur s’affiche, la saisie reste ; raccourcie, elle s’enregistre', async () => {
		updateCompanyAddressMock.mockRejectedValueOnce({
			code: 'VALIDATION_ERROR',
			message: 'adresse : le champ rue dépasse 70 caractères (71)',
			status: 400,
		});
		updateCompanyAddressMock.mockResolvedValueOnce({ ...societe().company, version: 2 });
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		await saisir(getByTestId, 'settings-company-address-street-input', RUE_71);
		await fireEvent.click(getByTestId('settings-company-address-save'));

		const erreur = await findByTestId('settings-company-address-error');
		expect(erreur.textContent).toContain('rue dépasse 70 caractères (71)');
		expect(updateCompanyAddressMock).toHaveBeenCalledWith({
			address: { ...ADRESSE, street: RUE_71 },
			version: 1,
		});
		expect((getByTestId('settings-company-address-street-input') as HTMLInputElement).value).toBe(RUE_71);
		expect(notifySuccessMock).not.toHaveBeenCalled();

		await saisir(getByTestId, 'settings-company-address-street-input', RUE_71.slice(0, 70));
		await fireEvent.click(getByTestId('settings-company-address-save'));
		await vi.waitFor(() => expect(queryByTestId('settings-company-address-street-input')).toBeNull());
		expect(updateCompanyAddressMock).toHaveBeenLastCalledWith({
			address: { ...ADRESSE, street: RUE_71.slice(0, 70) },
			version: 1,
		});
	});

	it('AC4 — un pays « Suisse » part entier et revient refusé, la saisie reste', async () => {
		updateCompanyAddressMock.mockRejectedValueOnce({
			code: 'VALIDATION_ERROR',
			message: 'adresse : le pays doit être un code ISO à 2 lettres (ex. CH)',
			status: 400,
		});
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-address-edit'));
		await saisir(getByTestId, 'settings-company-address-country-input', 'Suisse');
		await fireEvent.click(getByTestId('settings-company-address-save'));

		expect((await findByTestId('settings-company-address-error')).textContent).toContain('code ISO');
		expect(updateCompanyAddressMock).toHaveBeenCalledWith({
			address: { ...ADRESSE, country: 'Suisse' },
			version: 1,
		});
		expect((getByTestId('settings-company-address-country-input') as HTMLInputElement).value).toBe('Suisse');
	});

	// Revue P1 (A3, B3) : les messages simulés sont ceux que le serveur rend
	// (`error-company-phone-too-long`, `error-company-website-too-long`,
	// `crates/kesh-i18n/locales/fr-CH/messages.ftl`) : ils disent le maximum.
	const CAS_CONTACT = [
		{
			champ: 'phone',
			valeur: `+41 ${'1'.repeat(60)}`,
			message: 'Le numéro de téléphone de la société est trop long (50 caractères au plus).',
		},
		{
			champ: 'website',
			valeur: `https://${'w'.repeat(250)}.ch`,
			message: "L'adresse du site web de la société est trop longue (255 caractères au plus).",
		},
	] as const;

	for (const { champ, valeur, message } of CAS_CONTACT) {
		it(`AC4 — ${champ} trop long : part entier ; le refus du serveur (avec le maximum) s’affiche, la saisie reste`, async () => {
			updateCompanyContactDetailsMock.mockRejectedValueOnce({
				code: 'VALIDATION_ERROR',
				message,
				status: 400,
			});
			const { findByTestId, getByTestId } = render(Page);
			await fireEvent.click(await findByTestId('settings-company-contact-edit'));
			await saisir(getByTestId, `settings-company-${champ}-input`, valeur);
			await fireEvent.click(getByTestId('settings-company-contact-save'));

			expect((await findByTestId('settings-company-contact-error')).textContent?.trim()).toBe(message);
			expect(updateCompanyContactDetailsMock).toHaveBeenCalledWith(
				expect.objectContaining({ [champ]: valeur }),
			);
			expect((getByTestId(`settings-company-${champ}-input`) as HTMLInputElement).value).toBe(valeur);
		});
	}
});

// Story 48-15 (#1333, AC8) — l'e-mail de la société n'est plus coupé à 320 par un
// `maxlength` : il part entier, le serveur le refuse en le disant
// (`error-company-email-too-long`), la saisie reste.
describe('page Paramètres — l’e-mail de la société ne coupe pas un texte collé (Story 48-15, #1333)', () => {
	// Le message que rend le serveur (`error-company-email-too-long`, fr-CH).
	const REFUS = "L'adresse e-mail de la société est trop longue (320 caractères au plus).";

	function societe(): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: { ...base.company, email: 'info@test.ch' } as CompanyCurrentResponse['company'],
		};
	}

	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		fetchCompanyCurrentMock.mockResolvedValue(societe());
	});

	afterEach(() => {
		authState.clearSession({ broadcast: false });
	});

	// Rouge par M19 (`maxlength={320}` remis). Sonde positive : le champ est trouvé
	// (`getByTestId` lève sinon) avant l'assertion d'absence.
	it('e-mail de la société : aucun maxlength', async () => {
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-email-edit'));
		const champ = getByTestId('settings-company-email-input');
		expect(champ.tagName).toBe('INPUT');
		expect(champ.hasAttribute('maxlength')).toBe(false);
	});

	it('321 caractères : part entier ; le refus du serveur s’affiche, la saisie reste', async () => {
		const valeur = `${'a'.repeat(310)}@example.ch`;
		updateCompanyEmailMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', message: REFUS, status: 400 });
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('settings-company-email-edit'));
		await fireEvent.input(getByTestId('settings-company-email-input'), { target: { value: valeur } });
		await fireEvent.click(getByTestId('settings-company-email-save'));

		expect((await findByTestId('settings-company-email-error')).textContent?.trim()).toBe(REFUS);
		expect(updateCompanyEmailMock).toHaveBeenCalledWith({ email: valeur, version: 1 });
		expect((getByTestId('settings-company-email-input') as HTMLInputElement).value).toBe(valeur);
	});
});

describe('page Paramètres — la garde des huit hôtes (Story 56-4, AC-9 ; l’IDE, Story 96-6)', () => {
	/** Une navigation simulée (l'icône de S1), passée à tous les rappels ; rend son `cancel`. */
	function naviguer() {
		const n = {
			type: 'link',
			to: { url: new URL('http://localhost/reports?tab=general-ledger&accountId=68') },
			cancel: vi.fn(),
		};
		for (const fn of [...nav.before]) fn(n);
		return n.cancel;
	}

	/** Retenue ? Le dialogue retenu est oublié aussitôt, pour la vérification suivante. */
	function retenue(): boolean {
		const cancel = naviguer();
		resetUnsavedChangesForTests();
		return cancel.mock.calls.length > 0;
	}

	function societe(): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				name: 'Test SA',
				email: null,
				phone: null,
				website: null,
				addressStructured: { street: 'Rue Test', building: '1', postalCode: '1000', city: 'Lausanne', country: 'CH' },
				addressCountryKnown: true,
				booksLockedThrough: '2026-03-31',
				multiCurrencyEnabled: false,
				fxGainAccountId: null,
				fxLossAccountId: null,
				fxTransitAccountId: null,
			} as CompanyCurrentResponse['company'],
		};
	}

	async function monter() {
		const r = render(Page);
		await r.findByTestId('settings-books-lock');
		await r.findByTestId('settings-session-idle-input');
		expect(retenue()).toBe(false);
		return r;
	}

	async function saisir(el: Element, value: string) {
		await fireEvent.input(el, { target: { value } });
	}

	beforeEach(() => {
		vi.resetAllMocks();
		nav.before.length = 0;
		resetUnsavedChangesForTests();
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
	});

	it('hôte 1, le nom : modifié retient, remis ne retient plus (mutation : garde du nom retirée)', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('settings-company-name-edit'));
		expect(retenue()).toBe(false);
		const champ = await r.findByTestId('settings-company-name-input');
		await saisir(champ, 'Autre SA');
		expect(retenue()).toBe(true);
		await saisir(champ, 'Test SA');
		expect(retenue()).toBe(false);
	});

	it('hôte 8, le numéro IDE (96-6) : modifié retient, remis ne retient plus (mutation : l’IDE hors de la garde)', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('settings-company-ide-edit'));
		expect(retenue()).toBe(false);
		const champ = await r.findByTestId('settings-company-ide-input');
		await saisir(champ, 'CHE-109.322.551');
		expect(retenue()).toBe(true);
		await saisir(champ, '');
		expect(retenue()).toBe(false);
	});

	it('hôte 2, le courriel : modifié retient, remis ne retient plus', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('settings-company-email-edit'));
		const champ = await r.findByTestId('settings-company-email-input');
		await saisir(champ, 'compta@example.invalid');
		expect(retenue()).toBe(true);
		await saisir(champ, '');
		expect(retenue()).toBe(false);
	});

	it('hôte 3, le contact : modifié retient, remis ne retient plus', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('settings-company-contact-edit'));
		const champ = await r.findByTestId('settings-company-website-input');
		await saisir(champ, 'https://example.invalid');
		expect(retenue()).toBe(true);
		await saisir(champ, '');
		expect(retenue()).toBe(false);
	});

	it('hôte 4, l’adresse : modifiée retient, remise ne retient plus ; Annuler lève la garde', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('settings-company-address-edit'));
		const champ = await r.findByTestId('settings-company-address-street-input');
		await saisir(champ, 'Autre rue');
		expect(retenue()).toBe(true);
		await saisir(champ, 'Rue Test');
		expect(retenue()).toBe(false);
		await saisir(champ, 'Autre rue');
		await fireEvent.click(r.getByTestId('settings-company-address-cancel'));
		expect(retenue()).toBe(false);
	});

	it('hôte 5, les devises (S1) : la case cochée retient, décochée ne retient plus', async () => {
		const r = await monter();
		const box = r.getByTestId('settings-currency-enabled');
		await fireEvent.click(box);
		expect(retenue()).toBe(true);
		await fireEvent.click(box);
		expect(retenue()).toBe(false);
	});

	it('hôte 6, le verrou : une date à verrouiller retient, vidée ne retient plus', async () => {
		const r = await monter();
		const date = r.container.querySelector('#books-lock-through') as HTMLInputElement;
		await saisir(date, '2026-06-30');
		expect(retenue()).toBe(true);
		await saisir(date, '');
		expect(retenue()).toBe(false);
	});

	it('hôte 6, le verrou : panneau ouvert, une date de déverrouillage seule retient ; replié, plus (mutation : `unlockThrough` hors de la garde)', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('books-lock-release-toggle'));
		expect(retenue()).toBe(false);
		const date = r.container.querySelector('#books-unlock-through') as HTMLInputElement;
		await saisir(date, '2026-01-31');
		expect(retenue()).toBe(true);
		// Replier le panneau ne laisse pas de garde sur un champ caché.
		await fireEvent.click(r.getByTestId('books-lock-release-toggle'));
		expect(retenue()).toBe(false);
	});

	it('hôte 6, le verrou : un motif de déverrouillage seul retient', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('books-lock-release-toggle'));
		const motif = r.container.querySelector('#books-unlock-motif') as HTMLInputElement;
		await saisir(motif, 'Correction');
		expect(retenue()).toBe(true);
	});

	it('hôte 6, le verrou : la pose réussie lève la garde de la date', async () => {
		lockBooksMock.mockResolvedValue({ ...societe().company, booksLockedThrough: '2026-06-30', version: 2 });
		const r = await monter();
		const date = r.container.querySelector('#books-lock-through') as HTMLInputElement;
		await saisir(date, '2026-06-30');
		await fireEvent.click(r.getByTestId('books-lock-submit'));
		await vi.waitFor(() => expect(lockBooksMock).toHaveBeenCalled());
		await vi.waitFor(() => expect(date.value).toBe(''));
		expect(retenue()).toBe(false);
	});

	it('hôte 7, la durée de session : modifiée retient, remise ne retient plus', async () => {
		const r = await monter();
		const champ = r.getByTestId('settings-session-idle-input');
		await saisir(champ, '45');
		expect(retenue()).toBe(true);
		await saisir(champ, '60');
		expect(retenue()).toBe(false);
	});
});

// Story 114-6 (#1945, #2194) — la section Organisation : listes de définitions bien formées
// dans tous les modes, et chaque champ de la société nommé par son intitulé.
describe('page Paramètres — section Organisation accessible (Story 114-6)', () => {
	function societe(): CompanyCurrentResponse {
		const base = reponse(null);
		return {
			...base,
			company: {
				...base.company,
				addressStructured: { street: 'Rue Test', building: '1', postalCode: '1000', city: 'Lausanne', country: 'SU' },
				addressCountryKnown: false,
				email: 'info@test.ch',
				phone: '+41 21 000 00 00',
				website: 'https://test.ch',
			} as CompanyCurrentResponse['company'],
		};
	}

	const EDITS = ['name', 'address', 'ide', 'email', 'contact'] as const;

	beforeEach(() => {
		vi.resetAllMocks();
		fetchSessionSettingsMock.mockResolvedValue({ sessionIdleMinutes: 60, version: 0, min: 1, max: 1440, rememberDeviceEnabled: true, rememberDeviceDays: 30, rememberDaysMin: 1, rememberDaysMax: 30 });
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		fetchCompanyCurrentMock.mockResolvedValue(societe());
	});

	afterEach(() => {
		authState.clearSession({ broadcast: false });
	});

	it('#1945 — les `<dl>` de la page sont bien formés en lecture et dans chaque mode édition', async () => {
		const { container, findByTestId, getByTestId } = render(Page);
		await findByTestId('settings-company-address-country-unknown');
		expect(malformedDefinitionListChildren(container), 'lecture').toEqual([]);
		for (const edit of EDITS) {
			await fireEvent.click(getByTestId(`settings-company-${edit}-edit`));
			expect(malformedDefinitionListChildren(container), edit).toEqual([]);
		}
	});

	it('#2194 — les cinq champs de la société se retrouvent par leur intitulé', async () => {
		const { findByTestId, getByTestId, getByLabelText } = render(Page);
		await findByTestId('settings-company-name-edit');
		for (const edit of EDITS) await fireEvent.click(getByTestId(`settings-company-${edit}-edit`));
		const attendus = [
			['Nom', 'name'],
			['IDE', 'ide'],
			['E-mail (adresse de réponse)', 'email'],
			['Téléphone', 'phone'],
			['Site web', 'website'],
		] as const;
		for (const [intitule, champ] of attendus) {
			expect(getByLabelText(intitule).getAttribute('data-testid'), intitule).toBe(`settings-company-${champ}-input`);
		}
	});
});
