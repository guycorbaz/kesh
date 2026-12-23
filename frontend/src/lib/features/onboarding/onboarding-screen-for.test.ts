/**
 * Story 36-17 (#1187, D8) — `onboardingScreenFor`, branches que la matrice de la page ne
 * joue pas (revue P1, E9) : une étape non entière tombe sur l'écran de repli, jamais sur
 * l'écran d'une étape voisine.
 */
import { describe, it, expect } from 'vitest';
import { onboardingScreenFor } from './onboarding-screens';

const base = {
	loaded: true,
	isDemo: false,
	finalizing: false,
	finalizeFailed: false,
	demoLoading: false,
	isAdmin: true,
};

describe('onboardingScreenFor — étapes non entières (E9)', () => {
	it.each([1.5, 7.5, Number.NaN, Number.POSITIVE_INFINITY])('étape %s → repli', (stepCompleted) => {
		expect(onboardingScreenFor({ ...base, stepCompleted })).toBe('fallback');
	});

	it('démo à l’étape 1,5 → repli aussi', () => {
		expect(onboardingScreenFor({ ...base, isDemo: true, stepCompleted: 1.5 })).toBe('fallback');
	});
});

/**
 * Story 113-1 (#2072, AC6) — seul l'Administrateur mène l'assistant : un autre rôle voit
 * l'écran neutre à toute étape incomplète, et les écrans sans geste tels quels.
 * Mutation : retirer la branche `!s.isAdmin` de `onboardingScreenFor` fait rougir ce bloc.
 */
describe('onboardingScreenFor — non-administrateur (113-1)', () => {
	const nonAdmin = { ...base, isAdmin: false };

	it.each([0, 1, 2, 3, 4, 5, 6, 7])('production, étape %i → écran neutre', (stepCompleted) => {
		expect(onboardingScreenFor({ ...nonAdmin, stepCompleted })).toBe('admin-only');
	});

	it.each([0, 1, 2])('démonstration pas encore chargée, étape %i → écran neutre', (stepCompleted) => {
		expect(onboardingScreenFor({ ...nonAdmin, isDemo: true, stepCompleted })).toBe('admin-only');
	});

	it('chargement de la démonstration en cours → écran neutre', () => {
		expect(onboardingScreenFor({ ...nonAdmin, stepCompleted: 2, demoLoading: true })).toBe('admin-only');
	});

	it.each([
		['finalisation en cours', { finalizing: true }],
		['finalisation échouée', { finalizeFailed: true }],
	])('étape 7, %s → écran neutre', (_nom, drapeaux) => {
		expect(onboardingScreenFor({ ...nonAdmin, stepCompleted: 7, ...drapeaux })).toBe('admin-only');
	});

	it.each([3, 7, 10])('démonstration prête (étape %i) → écran inchangé', (stepCompleted) => {
		expect(onboardingScreenFor({ ...nonAdmin, isDemo: true, stepCompleted })).toBe('demo-ready');
	});

	it.each([8, 10])('terminé (étape %i) → écran inchangé', (stepCompleted) => {
		expect(onboardingScreenFor({ ...nonAdmin, stepCompleted })).toBe('done');
	});

	it('état non chargé → écran inchangé', () => {
		expect(onboardingScreenFor({ ...nonAdmin, loaded: false, stepCompleted: 0 })).toBe('unloaded');
	});

	it('étape non entière → repli inchangé', () => {
		expect(onboardingScreenFor({ ...nonAdmin, stepCompleted: 1.5 })).toBe('fallback');
	});

	it.each([0, 3, 6, 7])('Administrateur, étape %i → écran d’étape inchangé', (stepCompleted) => {
		const attendu = stepCompleted === 7 ? 'resume' : String(stepCompleted);
		expect(onboardingScreenFor({ ...base, stepCompleted })).toBe(attendu);
	});
});
