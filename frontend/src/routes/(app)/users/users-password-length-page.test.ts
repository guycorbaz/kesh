// #2069 — la page Utilisateurs applique la longueur minimale RÉGLÉE sur le serveur
// (`passwordPolicy`, alimenté par `GET /health`), en points de code Unicode, à la
// création et à la réinitialisation. Le défaut (12) garde le message d'avant.

import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Comme le vrai `i18nMsg` : texte de repli, `{ $x }` substitué.
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args?.[k] ?? '')),
	i18nLocale: () => 'fr-CH',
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
import { passwordPolicy } from '$lib/shared/utils/password-policy.svelte';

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

async function ouvrirCreation() {
	getMock.mockResolvedValue({ items: [adm], total: 1, offset: 0, limit: 50 });
	const r = render(Page);
	await r.findByTestId('user-row-adm');
	await fireEvent.click(await r.findByTestId('user-create-button'));
	await waitFor(() => {
		if (!document.querySelector('#create-password')) throw new Error('dialogue absent');
	});
	return r;
}

async function tenterCreation(r: Awaited<ReturnType<typeof ouvrirCreation>>, pw: string) {
	await fireEvent.input(document.querySelector('#create-username')!, { target: { value: 'nouveau' } });
	await fireEvent.input(document.querySelector('#create-password')!, { target: { value: pw } });
	await fireEvent.input(document.querySelector('#create-confirm')!, { target: { value: pw } });
	await fireEvent.click(await r.findByTestId('user-create-dialog-submit'));
}

async function ouvrirReinit() {
	getMock.mockResolvedValue({ items: [adm], total: 1, offset: 0, limit: 50 });
	const r = render(Page);
	await r.findByTestId('user-row-adm');
	await fireEvent.click(await r.findByLabelText('Réinitialiser le mot de passe de adm'));
	await waitFor(() => {
		if (!document.querySelector('#reset-password')) throw new Error('dialogue absent');
	});
	return r;
}

async function tenterReinit(pw: string) {
	await fireEvent.input(document.querySelector('#reset-password')!, { target: { value: pw } });
	await fireEvent.input(document.querySelector('#reset-confirm')!, { target: { value: pw } });
	const form = document.querySelector('#reset-password')!.closest('form') as HTMLFormElement;
	await fireEvent.submit(form);
}

function messageLongueur(n: number) {
	return `Le mot de passe doit contenir au moins ${n} caractères.`;
}

const messageVide = 'Le mot de passe ne peut pas être vide.';

beforeEach(() => {
	passwordPolicy.setPasswordMinLength(12);
	postMock.mockResolvedValue({});
	putMock.mockResolvedValue({});
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	passwordPolicy.setPasswordMinLength(12);
});

describe('utilisateurs — longueur minimale réglée (#2069)', () => {
	it.each([
		[8, 7, 8],
		[12, 11, 12],
		[16, 15, 16],
	])('création, réglé à %i : %i caractères refusés, %i acceptés', async (min, refuse, accepte) => {
		passwordPolicy.setPasswordMinLength(min);
		const r = await ouvrirCreation();
		await tenterCreation(r, 'a'.repeat(refuse));
		await waitFor(() => expect(document.querySelector('#create-error')?.textContent).toBe(messageLongueur(min)));
		expect(postMock).not.toHaveBeenCalled();
		await tenterCreation(r, 'a'.repeat(accepte));
		await waitFor(() => expect(postMock).toHaveBeenCalledTimes(1));
	});

	it.each([
		[8, 7, 8],
		[12, 11, 12],
		[16, 15, 16],
	])('réinitialisation, réglé à %i : %i refusés, %i acceptés', async (min, refuse, accepte) => {
		passwordPolicy.setPasswordMinLength(min);
		await ouvrirReinit();
		await tenterReinit('a'.repeat(refuse));
		await waitFor(() => expect(document.querySelector('#reset-error')?.textContent).toBe(messageLongueur(min)));
		expect(putMock).not.toHaveBeenCalled();
		await tenterReinit('a'.repeat(accepte));
		await waitFor(() => expect(putMock).toHaveBeenCalledTimes(1));
	});

	it('réglé à 16 : 12, 13 et 14 caractères sont refusés (création)', async () => {
		passwordPolicy.setPasswordMinLength(16);
		const r = await ouvrirCreation();
		for (const n of [12, 13, 14]) {
			await tenterCreation(r, 'a'.repeat(n));
			await waitFor(() => expect(document.querySelector('#create-error')?.textContent).toBe(messageLongueur(16)));
		}
		expect(postMock).not.toHaveBeenCalled();
	});

	it('réglé à 16 : 12, 13 et 14 caractères sont refusés (réinitialisation)', async () => {
		passwordPolicy.setPasswordMinLength(16);
		await ouvrirReinit();
		for (const n of [12, 13, 14]) {
			await tenterReinit('a'.repeat(n));
			await waitFor(() => expect(document.querySelector('#reset-error')?.textContent).toBe(messageLongueur(16)));
		}
		expect(putMock).not.toHaveBeenCalled();
	});

	it('mot de passe fait d’espaces : refusé comme vide, à la création et à la réinitialisation', async () => {
		const r = await ouvrirCreation();
		await tenterCreation(r, ' '.repeat(12));
		await waitFor(() => expect(document.querySelector('#create-error')?.textContent).toBe(messageVide));
		expect(postMock).not.toHaveBeenCalled();
		cleanup();
		await ouvrirReinit();
		await tenterReinit(' '.repeat(12));
		await waitFor(() => expect(document.querySelector('#reset-error')?.textContent).toBe(messageVide));
		expect(putMock).not.toHaveBeenCalled();
	});

	it('points de code : 11 émojis refusés, 12 acceptés (création)', async () => {
		const r = await ouvrirCreation();
		await tenterCreation(r, '😀'.repeat(11));
		await waitFor(() => expect(document.querySelector('#create-error')?.textContent).toBe(messageLongueur(12)));
		expect(postMock).not.toHaveBeenCalled();
		await tenterCreation(r, '😀'.repeat(12));
		await waitFor(() => expect(postMock).toHaveBeenCalledTimes(1));
	});

	it('points de code : 11 émojis refusés, 12 acceptés (réinitialisation)', async () => {
		await ouvrirReinit();
		await tenterReinit('😀'.repeat(11));
		await waitFor(() => expect(document.querySelector('#reset-error')?.textContent).toBe(messageLongueur(12)));
		expect(putMock).not.toHaveBeenCalled();
		await tenterReinit('😀'.repeat(12));
		await waitFor(() => expect(putMock).toHaveBeenCalledTimes(1));
	});

	it('valeur de lecture invalide : le store reste à 12, 11 refusé avec le message historique', async () => {
		passwordPolicy.setPasswordMinLength(129);
		passwordPolicy.setPasswordMinLength('7');
		const r = await ouvrirCreation();
		await tenterCreation(r, 'a'.repeat(11));
		await waitFor(() =>
			expect(document.querySelector('#create-error')?.textContent).toBe(
				'Le mot de passe doit contenir au moins 12 caractères.',
			),
		);
		expect(postMock).not.toHaveBeenCalled();
	});

	it('valeur de lecture invalide : même constat à la réinitialisation', async () => {
		passwordPolicy.setPasswordMinLength(129);
		passwordPolicy.setPasswordMinLength('7');
		await ouvrirReinit();
		await tenterReinit('a'.repeat(11));
		await waitFor(() => expect(document.querySelector('#reset-error')?.textContent).toBe(messageLongueur(12)));
		expect(putMock).not.toHaveBeenCalled();
	});
});
