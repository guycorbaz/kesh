/**
 * Story 119-2 (#1344) — à l'étape des coordonnées, la raison sociale et le couple prénom
 * et nom s'excluent : un côté rempli grise l'autre, le vider le rouvre, et une phrase liée
 * au champ dit pourquoi. Les trois remplis d'un coup (remplissage automatique du
 * navigateur) : le prénom et le nom comptent, seule la raison sociale est grisée.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';

const { toastError } = vi.hoisted(() => ({ toastError: vi.fn() }));

vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Admin' }, isAuthenticated: true },
}));
vi.mock('$lib/features/onboarding/onboarding.api', () => ({
	fetchState: vi.fn(),
	setCoordinates: vi.fn(),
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

const champ = (id: string) => document.getElementById(id) as HTMLInputElement;
const nom = () => champ('coord-name');
const prenom = () => champ('coord-firstname');
const famille = () => champ('coord-lastname');

function saisir(el: HTMLInputElement, valeur: string) {
	el.value = valeur;
	return fireEvent.input(el);
}

/** Les trois champs grisés ou non : `[raison sociale, prénom, nom]`. */
const grises = () => [nom(), prenom(), famille()].map((c) => c.disabled);

/** La phrase que `aria-describedby` cite, ou `null`. */
function motif(el: HTMLInputElement): string | null {
	const id = el.getAttribute('aria-describedby');
	return id ? (document.getElementById(id)?.textContent?.trim() ?? null) : null;
}

beforeEach(async () => {
	vi.clearAllMocks();
	vi.mocked(api.fetchState).mockResolvedValue(etat(5));
	vi.mocked(api.setCoordinates).mockResolvedValue(etat(5));
	await onboardingState.fetchState();
});

describe('coordonnées — raison sociale OU prénom et nom (Story 119-2, #1344)', () => {
	it('rien de saisi : les trois champs sont actifs, sans phrase', () => {
		render(Page);
		expect(grises()).toEqual([false, false, false]);
		expect([motif(nom()), motif(prenom()), motif(famille())]).toEqual([null, null, null]);
	});

	it('la raison sociale grise le prénom et le nom, avec le motif ; la vider les rouvre', async () => {
		render(Page);
		await saisir(nom(), 'Exemple Sàrl');
		expect(grises()).toEqual([false, true, true]);
		expect(motif(prenom())).toBe(
			'Vous avez saisi une raison sociale : effacez-la pour saisir un prénom et un nom.'
		);
		expect(motif(famille())).toBe(motif(prenom()));
		await saisir(nom(), '');
		expect(grises()).toEqual([false, false, false]);
		expect(motif(prenom())).toBeNull();
	});

	it.each([
		['prénom', prenom],
		['nom', famille],
	])('le seul %s grise la raison sociale, avec le motif ; le vider la rouvre', async (_n, cote) => {
		render(Page);
		await saisir(cote(), 'Exemple');
		expect(grises()).toEqual([true, false, false]);
		expect(motif(nom())).toBe(
			'Vous avez saisi un prénom ou un nom : effacez-les pour saisir une raison sociale.'
		);
		await saisir(cote(), '');
		expect(grises()).toEqual([false, false, false]);
	});

	it('un champ fait de blancs compte pour vide', async () => {
		render(Page);
		await saisir(nom(), '   ');
		expect(grises()).toEqual([false, false, false]);
		await saisir(prenom(), '  ');
		expect(grises()).toEqual([false, false, false]);
	});

	it('les trois remplis d’un coup : la raison sociale grisée et visible, le reste actif, et l’envoi part', async () => {
		render(Page);
		// Remplissage automatique : les trois valeurs arrivent avant tout nouveau rendu.
		nom().value = 'Exemple Sàrl';
		prenom().value = 'Camille';
		famille().value = 'Exemple';
		for (const c of [nom(), prenom(), famille()]) c.dispatchEvent(new Event('input', { bubbles: true }));
		await waitFor(() => expect(grises()).toEqual([true, false, false]));
		expect(nom().value).toBe('Exemple Sàrl');

		await saisir(champ('coord-npa'), '1003');
		await saisir(champ('coord-city'), 'Lausanne');
		await fireEvent.submit(document.querySelector('form') as HTMLFormElement);
		await waitFor(() => expect(api.setCoordinates).toHaveBeenCalledTimes(1));
		expect(vi.mocked(api.setCoordinates).mock.calls[0].slice(0, 3)).toEqual([
			'Exemple Sàrl',
			'Camille',
			'Exemple',
		]);
		expect(toastError).not.toHaveBeenCalled();
	});
});
