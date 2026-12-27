// Story 114-4 (#1777, décision D1) — les messages construits en script de la page
// Utilisateurs passent par le catalogue : rendu réel en en-CH d'un message de
// validation du dialogue de création.
//
// La moque d'`i18nMsg` lit le CATALOGUE en-CH (`catalogueDe`), jamais un dictionnaire
// recopié à la main, et substitue les arguments comme le vrai.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const { catalogueDe } = await import('$lib/shared/i18n-repli-catalogue');
	const en = catalogueDe('../crates/kesh-i18n/locales', 'en-CH');
	return {
		i18nMsg: (key: string, fallback: string, args?: Record<string, unknown>) =>
			(en.get(key) || fallback).replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args?.[k] ?? '')),
		i18nLocale: () => 'en-CH',
		loadI18nMessages: vi.fn(),
	};
});
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		isAuthenticated: true,
		currentUser: { role: 'Admin', username: 'admin', userId: '1' },
	},
}));
const getMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => {
	const real = await importOriginal<typeof import('$lib/shared/utils/api-client')>();
	return {
		...real,
		apiClient: { ...real.apiClient, get: (url: string) => getMock(url), post: vi.fn(), put: vi.fn() },
	};
});

import Page from './+page.svelte';
import { catalogueDe } from '$lib/shared/i18n-repli-catalogue';
import { passwordPolicy } from '$lib/shared/utils/password-policy.svelte';

const en = catalogueDe('../crates/kesh-i18n/locales', 'en-CH');

const adm = {
	id: 1,
	username: 'adm',
	role: 'Admin',
	active: true,
	email: null,
	version: 1,
	createdAt: '2026-11-04T10:00:00',
	updatedAt: '2026-11-04T10:00:00',
};

describe('page Utilisateurs — messages du script en en-CH (Story 114-4, D1)', () => {
	afterEach(() => cleanup());

	it('mots de passe différents à la création : la valeur en-CH de users-password-mismatch', async () => {
		const attendu = en.get('users-password-mismatch');
		expect(attendu).toBe('Passwords do not match.');
		getMock.mockResolvedValue({ items: [adm], total: 1, offset: 0, limit: 50 });
		const r = render(Page);
		await r.findByTestId('user-row-adm');
		await fireEvent.click(await r.findByTestId('user-create-button'));
		await waitFor(() => {
			if (!document.querySelector('#create-password')) throw new Error('dialogue absent');
		});
		const pw = 'a'.repeat(passwordPolicy.passwordMinLength);
		await fireEvent.input(document.querySelector('#create-username')!, { target: { value: 'nouveau' } });
		await fireEvent.input(document.querySelector('#create-password')!, { target: { value: pw } });
		await fireEvent.input(document.querySelector('#create-confirm')!, { target: { value: pw + 'b' } });
		await fireEvent.click(await r.findByTestId('user-create-dialog-submit'));
		const erreur = await waitFor(() => {
			const p = document.querySelector('#create-error');
			if (!p) throw new Error('message absent');
			return p;
		});
		expect(erreur.textContent?.trim()).toBe(attendu);
		expect(erreur.textContent).not.toContain('ne correspondent pas');
	});
});
