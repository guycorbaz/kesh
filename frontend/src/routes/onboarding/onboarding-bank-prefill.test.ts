/**
 * Story 119-2 (#1004) — l'étape bancaire montre le compte principal déjà enregistré.
 *
 * Elle s'ouvrait vide et présélectionnait le 1020 : l'envoi effaçait la description et le
 * QR-IBAN, et remplaçait le lien. La présélection ne vaut plus que pour un compte neuf ; un
 * lien que l'écran ne peut pas montrer (compte archivé, liste en échec) est omis du corps,
 * donc inchangé au serveur ; et rien ne part tant que le compte enregistré n'est pas lu.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountJson } from '$lib/features/settings/settings.types';

const { toastError, fetchAccountsMock, companyMock } = vi.hoisted(() => ({
	toastError: vi.fn(),
	fetchAccountsMock: vi.fn(),
	companyMock: vi.fn(),
}));

vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Admin' }, isAuthenticated: true },
}));
vi.mock('$lib/features/onboarding/onboarding.api', () => ({
	fetchState: vi.fn(),
	setBankAccount: vi.fn(),
	skipBank: vi.fn(),
	finalize: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: () => fetchAccountsMock() }));
vi.mock('$lib/features/settings/settings.api', () => ({ fetchCompanyCurrent: () => companyMock() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: vi.fn(() => new Promise(() => {})),
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
	loadI18nMessages: vi.fn(),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: toastError } }));

import * as api from '$lib/features/onboarding/onboarding.api';
import { onboardingState } from '$lib/features/onboarding/onboarding.svelte';
import Page from './+page.svelte';

const etat = (stepCompleted: number) => ({ stepCompleted, isDemo: false, uiMode: null, isStub: false });

function account(id: number, number: string, overrides: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	};
}

/** 1020 (présélection d'un compte neuf), 1021, et un compte devenu groupe, 1022. */
const PLAN = [account(12, '1020'), account(13, '1021'), account(14, '1022', { postable: false })];

const ENREGISTRE: BankAccountJson = {
	id: 1,
	bankName: 'Banque Exemple',
	description: 'Compte courant',
	iban: 'CH9300762011623852957',
	qrIban: 'CH4431999123000889012',
	isPrimary: true,
	journalAccountId: 13,
};

const avec = (...bankAccounts: BankAccountJson[]) => companyMock.mockResolvedValue({ bankAccounts });

const champ = (id: string) => document.getElementById(id) as HTMLInputElement;
const lien = () => document.getElementById('bank-journal-account') as HTMLSelectElement;
const lienAffiche = () => lien().selectedOptions[0]?.textContent?.trim();
const bouton = (motif: RegExp) =>
	Array.from(document.querySelectorAll('button')).find((b) => motif.test(b.textContent ?? '')) as HTMLButtonElement;
/** La phrase d'un lien enregistré que l'écran ne peut pas montrer. */
const garde = () => document.querySelector('[data-testid="onboarding-bank-ledger-kept"]');
const envoyer = () => fireEvent.submit(document.querySelector('form') as HTMLFormElement);
const corps = () => vi.mocked(api.setBankAccount).mock.calls[0][0];

/** Monte l'étape 6 et attend que *Enregistrer* soit actif (les deux lectures finies). */
async function etapePrete() {
	render(Page);
	await waitFor(() => expect(bouton(/Enregistrer/).disabled).toBe(false));
}

beforeEach(async () => {
	vi.clearAllMocks();
	fetchAccountsMock.mockResolvedValue(PLAN);
	vi.mocked(api.fetchState).mockResolvedValue(etat(6));
	vi.mocked(api.setBankAccount).mockResolvedValue(etat(7));
	vi.mocked(api.finalize).mockResolvedValue(etat(8));
	await onboardingState.fetchState();
});

describe('étape bancaire — le compte principal enregistré (Story 119-2, #1004)', () => {
	it('envoyée sans rien toucher, les cinq valeurs repartent à l’identique', async () => {
		avec({ ...ENREGISTRE, id: 9, bankName: 'Autre banque', isPrimary: false }, ENREGISTRE);
		await etapePrete();
		expect(champ('bank-name').value).toBe('Banque Exemple');
		expect(champ('bank-description').value).toBe('Compte courant');
		expect(garde()).toBeNull();
		await envoyer();
		await waitFor(() => expect(api.setBankAccount).toHaveBeenCalledTimes(1));
		expect(corps()).toEqual({
			bankName: 'Banque Exemple',
			iban: 'CH9300762011623852957',
			qrIban: 'CH4431999123000889012',
			description: 'Compte courant',
			journalAccountId: 13,
		});
	});

	it('compte enregistré sans lien : « Non configuré », et null envoyé, pas le 1020', async () => {
		avec({ ...ENREGISTRE, journalAccountId: null });
		await etapePrete();
		expect(lienAffiche()).toBe('Non configuré');
		await envoyer();
		await waitFor(() => expect(api.setBankAccount).toHaveBeenCalledTimes(1));
		expect(corps()).toHaveProperty('journalAccountId', null);
	});

	it('aucun compte enregistré : le 1020 est présélectionné, dans les deux ordres de réponse', async () => {
		for (const dernier of ['comptes', 'société']) {
			let finir: (v: unknown) => void = () => {};
			const tardif = new Promise((r) => (finir = r));
			if (dernier === 'comptes') {
				fetchAccountsMock.mockReturnValue(tardif);
				avec();
			} else {
				fetchAccountsMock.mockResolvedValue(PLAN);
				companyMock.mockReturnValue(tardif);
			}
			const { unmount } = render(Page);
			await new Promise((r) => setTimeout(r));
			expect(bouton(/Enregistrer/).disabled, dernier).toBe(true);
			finir(dernier === 'comptes' ? PLAN : { bankAccounts: [] });
			await waitFor(() => expect(lien().value, dernier).toBe('12'));
			expect(bouton(/Enregistrer/).disabled, dernier).toBe(false);
			unmount();
		}
	});

	it('lien vers un compte devenu groupe : ajouté aux options, montré et renvoyé', async () => {
		avec({ ...ENREGISTRE, journalAccountId: 14 });
		await etapePrete();
		expect(lienAffiche()).toContain('1022');
		await envoyer();
		await waitFor(() => expect(api.setBankAccount).toHaveBeenCalledTimes(1));
		expect(corps()).toHaveProperty('journalAccountId', 14);
	});

	it('lien vers un compte archivé (absent du plan lu) : champ omis, le lien reste au serveur', async () => {
		avec({ ...ENREGISTRE, journalAccountId: 99 });
		await etapePrete();
		expect(lienAffiche()).toBe('Non configuré');
		expect(garde()?.textContent).toContain('Kesh le garde tant que vous n’en choisissez pas un autre');
		await envoyer();
		await waitFor(() => expect(api.setBankAccount).toHaveBeenCalledTimes(1));
		expect(corps()).not.toHaveProperty('journalAccountId');
	});

	it('lien vers un compte archivé, puis un choix : le choix part', async () => {
		avec({ ...ENREGISTRE, journalAccountId: 99 });
		await etapePrete();
		await fireEvent.change(lien(), { target: { value: '12' } });
		expect(garde()).toBeNull();
		await envoyer();
		await waitFor(() => expect(api.setBankAccount).toHaveBeenCalledTimes(1));
		expect(corps()).toHaveProperty('journalAccountId', 12);
	});

	it('liste des comptes en échec : champ omis, le reste repart', async () => {
		fetchAccountsMock.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'MOTIF-PLAN', status: 500 });
		avec(ENREGISTRE);
		await etapePrete();
		await envoyer();
		await waitFor(() => expect(api.setBankAccount).toHaveBeenCalledTimes(1));
		expect(corps()).not.toHaveProperty('journalAccountId');
		expect(corps()).toMatchObject({ qrIban: ENREGISTRE.qrIban, description: 'Compte courant' });
	});

	it('liste des comptes en échec et lien enregistré : le lien gardé et le motif, sans « lié plus tard »', async () => {
		fetchAccountsMock.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'MOTIF-PLAN', status: 500 });
		avec(ENREGISTRE);
		await etapePrete();
		expect(garde()?.textContent).toContain('MOTIF-PLAN');
		expect(document.querySelector('[data-testid="onboarding-bank-ledger-error"]')).toBeNull();
	});

	it('liste des comptes en échec sans lien enregistré : « lié plus tard » et le motif', async () => {
		fetchAccountsMock.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'MOTIF-PLAN', status: 500 });
		avec({ ...ENREGISTRE, journalAccountId: null });
		await etapePrete();
		expect(garde()).toBeNull();
		const erreur = document.querySelector('[data-testid="onboarding-bank-ledger-error"]');
		expect(erreur?.textContent).toContain('peut être lié plus tard');
		expect(erreur?.textContent).toContain('MOTIF-PLAN');
	});

	it('pendant la lecture, les champs et le compte lié sont inactifs', async () => {
		companyMock.mockReturnValue(new Promise(() => {}));
		render(Page);
		for (const id of ['bank-name', 'bank-iban', 'bank-qr-iban', 'bank-description']) {
			expect(champ(id).disabled, id).toBe(true);
		}
		expect(lien().disabled).toBe(true);
	});

	it('lecture en échec : motif, rien ne part, « Configurer plus tard » actif ; Réessayer relit et préremplit', async () => {
		companyMock.mockRejectedValueOnce({ code: 'INTERNAL_ERROR', message: 'MOTIF-SOCIETE', status: 500 });
		avec(ENREGISTRE);
		render(Page);
		const alerte = await waitFor(() => {
			const el = document.querySelector('[data-testid="onboarding-bank-stored-error"]');
			expect(el).not.toBeNull();
			return el as HTMLElement;
		});
		expect(alerte.getAttribute('role')).toBe('alert');
		expect(alerte.textContent).toContain('n’a pas pu lire le compte bancaire');
		expect(alerte.textContent).toContain('MOTIF-SOCIETE');
		expect(bouton(/Enregistrer/).disabled).toBe(true);
		expect(lien().disabled).toBe(true);
		expect(bouton(/Configurer plus tard/).disabled).toBe(false);
		// Même des valeurs posées de force (extension du navigateur) ne partent pas par Entrée.
		await fireEvent.input(champ('bank-name'), { target: { value: 'Autre' } });
		await fireEvent.input(champ('bank-iban'), { target: { value: 'CH9300762011623852957' } });
		await envoyer();
		await new Promise((r) => setTimeout(r));
		expect(api.setBankAccount).not.toHaveBeenCalled();
		expect(toastError).not.toHaveBeenCalled();

		await fireEvent.click(bouton(/Réessayer/));
		await waitFor(() => expect(champ('bank-name').value).toBe('Banque Exemple'));
		expect(document.querySelector('[data-testid="onboarding-bank-stored-error"]')).toBeNull();
		expect(lien().value).toBe('13');
		expect(lien().disabled).toBe(false);
		expect(companyMock).toHaveBeenCalledTimes(2);
	});

	it('lecture en échec pendant que la liste charge : pas de « dans un instant »', async () => {
		fetchAccountsMock.mockReturnValue(new Promise(() => {}));
		companyMock.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'MOTIF-SOCIETE', status: 500 });
		render(Page);
		await waitFor(() =>
			expect(document.querySelector('[data-testid="onboarding-bank-stored-error"]')).not.toBeNull()
		);
		expect(document.querySelector('[data-testid="onboarding-bank-loading"]')).toBeNull();
	});
});
