// Story v011-5 — Tests Vitest pour `SetupForm.svelte`.
//
// Couvre :
// - Validation client : password < 12 chars, password mismatch, username vide.
// - Submit désactivé tant que form invalide.
// - Submit happy path → setupAdmin appelé avec args trimmés.
// - Story 17-4d : champ email optionnel (vide → undefined, sans `@` → bloqué,
//   renseigné → transmis trimé).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('./setup.api', () => ({
	setupAdmin: vi.fn().mockResolvedValue(undefined),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Substitue `{ $x }` comme le vrai `i18nMsg` (#2069 : l'aide porte `{ $min }`).
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

vi.mock('$app/navigation', () => ({
	goto: vi.fn().mockResolvedValue(undefined),
}));

vi.mock('$lib/shared/utils/api-client', () => ({
	isApiError: (e: unknown) =>
		typeof e === 'object' && e !== null && 'code' in e && 'status' in e,
}));

import SetupForm from './SetupForm.svelte';
import { setupAdmin } from './setup.api';
import { passwordPolicy } from '$lib/shared/utils/password-policy.svelte';

describe('SetupForm validation', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('submit button is disabled by default (empty form)', () => {
		const { getByTestId } = render(SetupForm);
		const submit = getByTestId('setup-submit') as HTMLButtonElement;
		expect(submit.disabled).toBe(true);
	});

	it('submit is disabled when password < 12 chars', async () => {
		const { getByTestId } = render(SetupForm);
		const username = getByTestId('setup-username') as HTMLInputElement;
		const pw = getByTestId('setup-password') as HTMLInputElement;
		const pwConfirm = getByTestId('setup-password-confirm') as HTMLInputElement;
		const submit = getByTestId('setup-submit') as HTMLButtonElement;

		await fireEvent.input(username, { target: { value: 'admin' } });
		await fireEvent.input(pw, { target: { value: 'short-10ch' } });
		await fireEvent.input(pwConfirm, { target: { value: 'short-10ch' } });

		expect(submit.disabled).toBe(true);
	});

	it('submit is disabled on password mismatch + shows error', async () => {
		const { getByTestId, queryByTestId } = render(SetupForm);
		const username = getByTestId('setup-username') as HTMLInputElement;
		const pw = getByTestId('setup-password') as HTMLInputElement;
		const pwConfirm = getByTestId('setup-password-confirm') as HTMLInputElement;
		const submit = getByTestId('setup-submit') as HTMLButtonElement;

		await fireEvent.input(username, { target: { value: 'admin' } });
		await fireEvent.input(pw, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(pwConfirm, { target: { value: 'DIFFERENT-12-chars-pw' } });

		expect(queryByTestId('setup-password-mismatch')).toBeTruthy();
		expect(submit.disabled).toBe(true);
	});

	it('submit is enabled when all fields valid', async () => {
		const { getByTestId } = render(SetupForm);
		const username = getByTestId('setup-username') as HTMLInputElement;
		const pw = getByTestId('setup-password') as HTMLInputElement;
		const pwConfirm = getByTestId('setup-password-confirm') as HTMLInputElement;
		const submit = getByTestId('setup-submit') as HTMLButtonElement;

		await fireEvent.input(username, { target: { value: 'admin' } });
		await fireEvent.input(pw, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(pwConfirm, { target: { value: 'valid-12-chars-pw' } });

		expect(submit.disabled).toBe(false);
	});

	it('submit happy path → setupAdmin called with trimmed args', async () => {
		const { getByTestId, container } = render(SetupForm);
		const username = getByTestId('setup-username') as HTMLInputElement;
		const pw = getByTestId('setup-password') as HTMLInputElement;
		const pwConfirm = getByTestId('setup-password-confirm') as HTMLInputElement;

		await fireEvent.input(username, { target: { value: '  admin  ' } });
		await fireEvent.input(pw, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(pwConfirm, { target: { value: 'valid-12-chars-pw' } });

		const form = container.querySelector('form') as HTMLFormElement;
		await fireEvent.submit(form);

		// setupAdmin appelé avec username trim() ; email vide → undefined (omis
		// du JSON, Story 17-4d DD-5).
		expect(setupAdmin).toHaveBeenCalledTimes(1);
		expect(setupAdmin).toHaveBeenCalledWith('admin', 'valid-12-chars-pw', undefined);
	});

	// Story 17-4d (AC21/DD-5) — champ email optionnel.

	it('submit is disabled when email is non-empty without @', async () => {
		const { getByTestId, queryByTestId } = render(SetupForm);
		const username = getByTestId('setup-username') as HTMLInputElement;
		const pw = getByTestId('setup-password') as HTMLInputElement;
		const pwConfirm = getByTestId('setup-password-confirm') as HTMLInputElement;
		const email = getByTestId('setup-email') as HTMLInputElement;
		const submit = getByTestId('setup-submit') as HTMLButtonElement;

		await fireEvent.input(username, { target: { value: 'admin' } });
		await fireEvent.input(pw, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(pwConfirm, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(email, { target: { value: 'pas-un-email' } });

		expect(queryByTestId('setup-email-invalid')).toBeTruthy();
		expect(submit.disabled).toBe(true);
	});

	it('submit with email → setupAdmin receives trimmed email', async () => {
		const { getByTestId, container } = render(SetupForm);
		const username = getByTestId('setup-username') as HTMLInputElement;
		const pw = getByTestId('setup-password') as HTMLInputElement;
		const pwConfirm = getByTestId('setup-password-confirm') as HTMLInputElement;
		const email = getByTestId('setup-email') as HTMLInputElement;

		await fireEvent.input(username, { target: { value: 'admin' } });
		await fireEvent.input(pw, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(pwConfirm, { target: { value: 'valid-12-chars-pw' } });
		await fireEvent.input(email, { target: { value: '  admin@example.ch  ' } });

		const form = container.querySelector('form') as HTMLFormElement;
		await fireEvent.submit(form);

		expect(setupAdmin).toHaveBeenCalledWith('admin', 'valid-12-chars-pw', 'admin@example.ch');
	});
});

// #2069 — la longueur minimale est celle RÉGLÉE sur le serveur (`passwordPolicy`),
// comptée en points de code ; l'aide la dit.
describe('SetupForm — longueur minimale réglée (#2069)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		passwordPolicy.setPasswordMinLength(12);
	});
	afterEach(() => passwordPolicy.setPasswordMinLength(12));

	async function saisir(pw: string) {
		const r = render(SetupForm);
		await fireEvent.input(r.getByTestId('setup-username'), { target: { value: 'admin' } });
		await fireEvent.input(r.getByTestId('setup-password'), { target: { value: pw } });
		await fireEvent.input(r.getByTestId('setup-password-confirm'), { target: { value: pw } });
		return r;
	}
	const desactive = (r: { getByTestId: (id: string) => HTMLElement }) =>
		(r.getByTestId('setup-submit') as HTMLButtonElement).disabled;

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
		passwordPolicy.setPasswordMinLength(7);
		passwordPolicy.setPasswordMinLength(null);
		const r = await saisir('a'.repeat(11));
		expect(desactive(r)).toBe(true);
		expect(r.container.textContent).toContain('Au moins 12 caractères.');
	});
});
