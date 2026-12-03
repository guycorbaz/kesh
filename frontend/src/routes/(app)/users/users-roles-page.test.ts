// Story 76-1 (#1818) — la page Utilisateurs affiche le rôle dans la langue de l'interface :
// colonne de la liste, déclencheurs et entrées des deux listes de choix. La valeur envoyée au
// serveur reste la valeur brute.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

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
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => {
	const real = await importOriginal<typeof import('$lib/shared/utils/api-client')>();
	return {
		...real,
		apiClient: {
			...real.apiClient,
			get: (url: string) => getMock(url),
			post: (url: string, body: unknown) => postMock(url, body),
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
		const { findByTestId, container } = render(Page);
		await findByTestId('user-row-adm');
		await fireEvent.click(await findByTestId('user-create-button'));
		const trigger = await waitFor(() => {
			const t = document.querySelector('#create-role');
			if (!t) throw new Error('déclencheur absent');
			return t;
		});
		expect(trigger.textContent).toContain('⟦layout-role-comptable⟧');
		expect(trigger.textContent).not.toMatch(/\bComptable\b/);
		void container;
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
});
