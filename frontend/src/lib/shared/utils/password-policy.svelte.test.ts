import { describe, it, expect, vi } from 'vitest';
import {
	passwordPolicy,
	isPasswordLongEnough,
	isPasswordBlank,
	isPasswordAcceptable,
} from './password-policy.svelte';

describe('password-policy — état initial (#2069)', () => {
	it("vaut 12 sur un module FRAIS, avant toute valeur reçue", async () => {
		// L'état du module persiste d'un `it` à l'autre : sans `resetModules`, une
		// valeur remise à 12 par le setter ne prouverait pas « jamais reçu ».
		vi.resetModules();
		const frais = await import('./password-policy.svelte');
		expect(frais.passwordPolicy.passwordMinLength).toBe(12);
	});
});

describe('passwordPolicy.setPasswordMinLength', () => {
	it.each([8, 12, 16, 128])('accepte %i', (n) => {
		passwordPolicy.setPasswordMinLength(n);
		expect(passwordPolicy.passwordMinLength).toBe(n);
	});

	it.each([7, 129, 12.5, '12', null, undefined, NaN, 0, -1])(
		'ignore %s : le store reste inchangé (après une valeur valide)',
		(bad) => {
			passwordPolicy.setPasswordMinLength(16);
			passwordPolicy.setPasswordMinLength(bad);
			expect(passwordPolicy.passwordMinLength).toBe(16);
		},
	);

	it('ignore une valeur invalide sur un module FRAIS : reste à 12', async () => {
		vi.resetModules();
		const frais = await import('./password-policy.svelte');
		for (const bad of [7, 129, 12.5, '12', null, undefined]) {
			frais.passwordPolicy.setPasswordMinLength(bad);
		}
		expect(frais.passwordPolicy.passwordMinLength).toBe(12);
	});
});

describe('isPasswordLongEnough', () => {
	it.each([8, 12, 16])('accepte exactement %i caractères, refuse un de moins', (min) => {
		expect(isPasswordLongEnough('a'.repeat(min), min)).toBe(true);
		expect(isPasswordLongEnough('a'.repeat(min - 1), min)).toBe(false);
	});

	it('compte des points de code : 11 émojis refusés, 12 acceptés à 12', () => {
		expect(isPasswordLongEnough('😀'.repeat(11), 12)).toBe(false);
		expect(isPasswordLongEnough('😀'.repeat(12), 12)).toBe(true);
	});

	it('une chaîne vide est refusée', () => {
		expect(isPasswordLongEnough('', 8)).toBe(false);
	});
});

describe('isPasswordBlank / isPasswordAcceptable (miroir de validate_password)', () => {
	it.each(['', ' ', ' '.repeat(12), '\t\n ', '  '])('%j est blanc', (pw) => {
		expect(isPasswordBlank(pw)).toBe(true);
	});

	it.each(['a', ' a ', 'a'.repeat(12)])('%j n’est pas blanc', (pw) => {
		expect(isPasswordBlank(pw)).toBe(false);
	});

	it('des espaces assez nombreux restent refusés ; un mot de passe avec espaces est accepté', () => {
		expect(isPasswordAcceptable(' '.repeat(12), 12)).toBe(false);
		expect(isPasswordAcceptable(' '.repeat(11) + 'a', 12)).toBe(true);
		expect(isPasswordAcceptable('a'.repeat(11), 12)).toBe(false);
		expect(isPasswordAcceptable('a'.repeat(12), 12)).toBe(true);
	});
});
