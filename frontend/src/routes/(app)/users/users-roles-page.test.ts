// Story 76-1 (#1818) — la page Utilisateurs affiche le rôle dans la langue de l'interface :
// colonne de la liste, déclencheurs et entrées des deux listes de choix. La valeur envoyée au
// serveur reste la valeur brute.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor, within } from '@testing-library/svelte';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string) => `⟦${key}⟧`,
	i18nLocale: () => 'de-CH',
	loadI18nMessages: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		isAuthenticated: true,
		currentUser: { role: 'Admin', username: 'admin', userId: '1' },
	},
}));
const getMock = vi.hoisted(() => vi.fn());
const postMock = vi.hoisted(() => vi.fn());
const putMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => {
	const real = await importOriginal<typeof import('$lib/shared/utils/api-client')>();
	return {
		...real,
		apiClient: {
			...real.apiClient,
			get: (url: string) => getMock(url),
			post: (url: string, body: unknown) => postMock(url, body),
			put: (url: string, body?: unknown) => putMock(url, body),
		},
	};
});

import Page from './+page.svelte';

const user = (id: number, username: string, role: string) => ({
	id,
	username,
	role,
	active: true,
	email: null,
	version: 1,
	createdAt: '2026-11-04T10:00:00',
	updatedAt: '2026-11-04T10:00:00',
});

function charger() {
	getMock.mockResolvedValue({
		items: [user(1, 'adm', 'Admin'), user(2, 'compta', 'Comptable'), user(3, 'lecteur', 'Consultation')],
		total: 3,
		offset: 0,
		limit: 50,
	});
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('utilisateurs — le rôle dans la langue de l’interface (#1818)', () => {
	it('la colonne Rôle montre les libellés, aucun rôle brut', async () => {
		charger();
		const { findByText, queryAllByText } = render(Page);
		expect(await findByText('⟦layout-role-admin⟧')).toBeTruthy();
		expect(await findByText('⟦layout-role-comptable⟧')).toBeTruthy();
		expect(await findByText('⟦layout-role-consultation⟧')).toBeTruthy();
		for (const brut of ['Admin', 'Comptable', 'Consultation']) {
			expect(queryAllByText(brut)).toHaveLength(0);
		}
	});

	it('le déclencheur de la création montre le libellé ; le rôle envoyé reste brut', async () => {
		charger();
		postMock.mockResolvedValue({});
		const { findByTestId } = render(Page);
		await findByTestId('user-row-adm');
		await fireEvent.click(await findByTestId('user-create-button'));
		const trigger = await waitFor(() => {
			const t = document.querySelector('#create-role');
			if (!t) throw new Error('déclencheur absent');
			return t;
		});
		expect(trigger.textContent).toContain('⟦layout-role-comptable⟧');
		expect(trigger.textContent).not.toMatch(/\bComptable\b/);
		// Le rôle envoyé au serveur reste la valeur brute.
		await fireEvent.input(document.querySelector('#create-username')!, { target: { value: 'nouveau' } });
		await fireEvent.input(document.querySelector('#create-password')!, { target: { value: 'un-mot-de-passe-long-1' } });
		await fireEvent.input(document.querySelector('#create-confirm')!, { target: { value: 'un-mot-de-passe-long-1' } });
		await fireEvent.click(await findByTestId('user-create-dialog-submit'));
		await waitFor(() => expect(postMock).toHaveBeenCalled());
		expect(postMock.mock.calls[0][1]).toMatchObject({ role: 'Comptable' });
	});

	it('la liste de choix de la création porte les trois libellés', async () => {
		charger();
		const { findByTestId } = render(Page);
		await findByTestId('user-row-adm');
		await fireEvent.click(await findByTestId('user-create-button'));
		const trigger = await waitFor(() => {
			const t = document.querySelector('#create-role');
			if (!t) throw new Error('déclencheur absent');
			return t as HTMLElement;
		});
		await fireEvent.click(trigger);
		await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
		await waitFor(() => {
			const opts = Array.from(document.querySelectorAll('[role="option"]')).map((o) => o.textContent?.trim());
			expect(opts).toEqual([
				'⟦layout-role-admin⟧',
				'⟦layout-role-comptable⟧',
				'⟦layout-role-consultation⟧',
			]);
		});
	});

	it('choisir une entrée à la création envoie la valeur brute, non le libellé', async () => {
		charger();
		postMock.mockResolvedValue({});
		const { findByTestId } = render(Page);
		await findByTestId('user-row-adm');
		await fireEvent.click(await findByTestId('user-create-button'));
		const trigger = await waitFor(() => {
			const t = document.querySelector('#create-role');
			if (!t) throw new Error('déclencheur absent');
			return t as HTMLElement;
		});
		await fireEvent.click(trigger);
		await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
		const admin = await waitFor(() => {
			const o = Array.from(document.querySelectorAll('[role="option"]')).find(
				(e) => e.textContent?.trim() === '⟦layout-role-admin⟧',
			);
			if (!o) throw new Error('entrée Admin absente');
			return o as HTMLElement;
		});
		// bits-ui (Select) choisit une entrée sur `pointerup`, non sur `click` : ce test dépend de ce
		// détail interne de la bibliothèque, à revoir si une mise à jour de bits-ui le fait échouer.
		await fireEvent.pointerUp(admin, { button: 0, pointerType: 'mouse' });
		await fireEvent.input(document.querySelector('#create-username')!, { target: { value: 'nouveau' } });
		await fireEvent.input(document.querySelector('#create-password')!, { target: { value: 'un-mot-de-passe-long-1' } });
		await fireEvent.input(document.querySelector('#create-confirm')!, { target: { value: 'un-mot-de-passe-long-1' } });
		await fireEvent.click(await findByTestId('user-create-dialog-submit'));
		await waitFor(() => expect(postMock).toHaveBeenCalled());
		expect(postMock.mock.calls[0][1]).toMatchObject({ role: 'Admin' });
	});

	it('choisir une entrée à la modification envoie la valeur brute, non le libellé', async () => {
		charger();
		putMock.mockResolvedValue({});
		const { findByTestId } = render(Page);
		// Story 114-4 : la moque rend la clé, le nom accessible est `⟦users-action-edit⟧` ; le bouton
		// se cherche dans la ligne du compte.
		await fireEvent.click(
			within(await findByTestId('user-row-lecteur')).getByRole('button', { name: '⟦users-action-edit⟧' }),
		);
		const trigger = await waitFor(() => {
			const t = document.querySelector('#edit-role');
			if (!t) throw new Error('déclencheur absent');
			return t as HTMLElement;
		});
		await fireEvent.click(trigger);
		await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
		const compta = await waitFor(() => {
			const o = Array.from(document.querySelectorAll('[role="option"]')).find(
				(e) => e.textContent?.trim() === '⟦layout-role-comptable⟧',
			);
			if (!o) throw new Error('entrée Comptable absente');
			return o as HTMLElement;
		});
		await fireEvent.pointerUp(compta, { button: 0, pointerType: 'mouse' });
		await fireEvent.submit(document.querySelector('#edit-role')!.closest('form')!);
		await waitFor(() => expect(putMock).toHaveBeenCalled());
		expect(putMock.mock.calls[0][0]).toBe('/api/v1/users/3');
		expect(putMock.mock.calls[0][1]).toMatchObject({ role: 'Comptable' });
	});

	it('la modification : déclencheur et entrées portent les libellés', async () => {
		charger();
		const { findByTestId } = render(Page);
		// Story 114-4 : la moque rend la clé, le nom accessible est `⟦users-action-edit⟧` ; le bouton
		// se cherche dans la ligne du compte.
		await fireEvent.click(
			within(await findByTestId('user-row-lecteur')).getByRole('button', { name: '⟦users-action-edit⟧' }),
		);
		const trigger = await waitFor(() => {
			const t = document.querySelector('#edit-role');
			if (!t) throw new Error('déclencheur absent');
			return t as HTMLElement;
		});
		expect(trigger.textContent).toContain('⟦layout-role-consultation⟧');
		await fireEvent.click(trigger);
		await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
		await waitFor(() => {
			const opts = Array.from(document.querySelectorAll('[role="option"]')).map((o) => o.textContent?.trim());
			expect(opts).toEqual([
				'⟦layout-role-admin⟧',
				'⟦layout-role-comptable⟧',
				'⟦layout-role-consultation⟧',
			]);
		});
	});
});
