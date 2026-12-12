// Story 17-4d Pass 1 (PD6) — Tests Vitest du composant ResetPasswordForm.
//
// Couvre les transitions d'état : token null/vide → lien invalide sans appel
// API ; validation locale (longueur réglée Unicode-safe + correspondance) ; succès →
// CTA login ; 400 INVALID_OR_EXPIRED_TOKEN → bascule lien invalide.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor, cleanup } from '@testing-library/svelte';

vi.mock('./auth-recovery.api', () => ({
	resetPassword: vi.fn().mockResolvedValue(undefined),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Substitue `{ $x }` comme le vrai `i18nMsg` (#2069 : l'aide porte `{ $min }`).
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

vi.mock('$lib/shared/utils/api-client', () => ({
	isApiError: (e: unknown) =>
		typeof e === 'object' && e !== null && 'code' in e && 'status' in e,
}));

import ResetPasswordForm from './ResetPasswordForm.svelte';
import { resetPassword } from './auth-recovery.api';
import { passwordPolicy } from '$lib/shared/utils/password-policy.svelte';

const VALID_PW = 'valid-12-chars-pw';

describe('ResetPasswordForm', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('token null → état lien invalide, pas de formulaire ni d’appel API', () => {
		const { queryByTestId } = render(ResetPasswordForm, { props: { token: null } });
		expect(queryByTestId('reset-invalid-link')).toBeTruthy();
		expect(queryByTestId('reset-request-new-link')).toBeTruthy();
		expect(queryByTestId('reset-submit')).toBeNull();
		expect(resetPassword).not.toHaveBeenCalled();
	});

	it('token espaces-seulement → état lien invalide', () => {
		const { queryByTestId } = render(ResetPasswordForm, { props: { token: '   ' } });
		expect(queryByTestId('reset-invalid-link')).toBeTruthy();
		expect(queryByTestId('reset-submit')).toBeNull();
	});

	it('submit désactivé tant que la validation locale échoue (longueur + correspondance)', async () => {
		const { getByTestId, queryByTestId } = render(ResetPasswordForm, {
			props: { token: 'tok27' },
		});
		const pw = getByTestId('reset-password') as HTMLInputElement;
		const confirm = getByTestId('reset-password-confirm') as HTMLInputElement;
		const submit = getByTestId('reset-submit') as HTMLButtonElement;

		expect(submit.disabled).toBe(true);

		await fireEvent.input(pw, { target: { value: 'court' } });
		await fireEvent.input(confirm, { target: { value: 'court' } });
		expect(submit.disabled).toBe(true);

		await fireEvent.input(pw, { target: { value: VALID_PW } });
		await fireEvent.input(confirm, { target: { value: 'DIFFERENT-12-chars' } });
		expect(queryByTestId('reset-password-mismatch')).toBeTruthy();
		expect(submit.disabled).toBe(true);

		await fireEvent.input(confirm, { target: { value: VALID_PW } });
		expect(submit.disabled).toBe(false);
	});

	it('succès → resetPassword(token, pw) appelé + état succès avec CTA login', async () => {
		const { getByTestId, container, queryByTestId } = render(ResetPasswordForm, {
			props: { token: 'tok27' },
		});
		await fireEvent.input(getByTestId('reset-password'), { target: { value: VALID_PW } });
		await fireEvent.input(getByTestId('reset-password-confirm'), {
			target: { value: VALID_PW },
		});
		await fireEvent.submit(container.querySelector('form') as HTMLFormElement);

		await waitFor(() => expect(queryByTestId('reset-success')).toBeTruthy());
		expect(resetPassword).toHaveBeenCalledWith('tok27', VALID_PW);
		expect(queryByTestId('reset-login-cta')).toBeTruthy();
		expect(queryByTestId('reset-submit')).toBeNull();
	});

	it('400 INVALID_OR_EXPIRED_TOKEN → bascule en état lien invalide (générique DC4)', async () => {
		vi.mocked(resetPassword).mockRejectedValueOnce({
			code: 'INVALID_OR_EXPIRED_TOKEN',
			message: 'Lien invalide ou expiré',
			status: 400,
		});
		const { getByTestId, container, queryByTestId } = render(ResetPasswordForm, {
			props: { token: 'tok-perime' },
		});
		await fireEvent.input(getByTestId('reset-password'), { target: { value: VALID_PW } });
		await fireEvent.input(getByTestId('reset-password-confirm'), {
			target: { value: VALID_PW },
		});
		await fireEvent.submit(container.querySelector('form') as HTMLFormElement);

		await waitFor(() => expect(queryByTestId('reset-invalid-link')).toBeTruthy());
		expect(queryByTestId('reset-request-new-link')).toBeTruthy();
		expect(queryByTestId('reset-submit')).toBeNull();
	});

	it('429 RATE_LIMITED → message rate-limit, formulaire toujours visible', async () => {
		vi.mocked(resetPassword).mockRejectedValueOnce({
			code: 'RATE_LIMITED',
			message: 'Trop de tentatives',
			status: 429,
		});
		const { getByTestId, container, queryByTestId } = render(ResetPasswordForm, {
			props: { token: 'tok27' },
		});
		await fireEvent.input(getByTestId('reset-password'), { target: { value: VALID_PW } });
		await fireEvent.input(getByTestId('reset-password-confirm'), {
			target: { value: VALID_PW },
		});
		await fireEvent.submit(container.querySelector('form') as HTMLFormElement);

		await waitFor(() => expect(queryByTestId('reset-error')).toBeTruthy());
		expect(queryByTestId('reset-submit')).toBeTruthy();
		expect(queryByTestId('reset-invalid-link')).toBeNull();
	});
});

// #2069 — la longueur minimale est celle RÉGLÉE sur le serveur (`passwordPolicy`),
// comptée en points de code ; l'aide la dit.
describe('ResetPasswordForm — longueur minimale réglée (#2069)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		passwordPolicy.setPasswordMinLength(12);
	});
	afterEach(() => passwordPolicy.setPasswordMinLength(12));

	async function saisir(pw: string) {
		const r = render(ResetPasswordForm, { props: { token: 'tok27' } });
		await fireEvent.input(r.getByTestId('reset-password'), { target: { value: pw } });
		await fireEvent.input(r.getByTestId('reset-password-confirm'), { target: { value: pw } });
		return r;
	}
	const desactive = (r: { getByTestId: (id: string) => HTMLElement }) =>
		(r.getByTestId('reset-submit') as HTMLButtonElement).disabled;

	it.each([
		[8, 7, 8],
		[12, 11, 12],
		[16, 15, 16],
	])('réglé à %i : %i caractères refusés, %i acceptés, aide à jour', async (min, refuse, accepte) => {
		passwordPolicy.setPasswordMinLength(min);
		const r1 = await saisir('a'.repeat(refuse));
		expect(desactive(r1)).toBe(true);
		expect(r1.container.textContent).toContain(`Au moins ${min} caractères.`);
		cleanup();
		const r2 = await saisir('a'.repeat(accepte));
		expect(desactive(r2)).toBe(false);
	});

	it('réglé à 16 : 12, 13 et 14 caractères sont refusés', async () => {
		passwordPolicy.setPasswordMinLength(16);
		for (const n of [12, 13, 14]) {
			const r = await saisir('a'.repeat(n));
			expect(desactive(r)).toBe(true);
			cleanup();
		}
	});

	it('mot de passe fait d’espaces : refusé comme au serveur', async () => {
		const r = await saisir(' '.repeat(12));
		expect(desactive(r)).toBe(true);
	});

	it('points de code : 11 émojis refusés, 12 acceptés (réglé à 12)', async () => {
		const r1 = await saisir('😀'.repeat(11));
		expect(desactive(r1)).toBe(true);
		cleanup();
		const r2 = await saisir('😀'.repeat(12));
		expect(desactive(r2)).toBe(false);
	});

	it('valeur de lecture invalide : le store reste à 12, aide « 12 », 11 refusé', async () => {
		passwordPolicy.setPasswordMinLength(129);
		passwordPolicy.setPasswordMinLength('12');
		const r = await saisir('a'.repeat(11));
		expect(desactive(r)).toBe(true);
		expect(r.container.textContent).toContain('Au moins 12 caractères.');
	});

	it('le repli d’erreur serveur sans message dit la longueur réglée', async () => {
		passwordPolicy.setPasswordMinLength(16);
		vi.mocked(resetPassword).mockRejectedValueOnce({
			code: 'VALIDATION_ERROR',
			message: '',
			status: 400,
		});
		const r = await saisir('a'.repeat(16));
		await fireEvent.submit(r.container.querySelector('form') as HTMLFormElement);
		await waitFor(() =>
			expect(r.getByTestId('reset-error').textContent).toContain('Au moins 16 caractères.'),
		);
	});
});
