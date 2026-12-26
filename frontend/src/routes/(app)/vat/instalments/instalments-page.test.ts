// Story 87-5b (AC-5, AC-14, M-4) — le câblage de la page *Acomptes TVA* : la condition d'écriture
// est `canWriteVatReturns` (Comptable et Administrateur), jamais un test de rôle recopié ; un
// Lecteur ne voit aucun geste.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('$app/state', async () => {
	const h = await import('$lib/features/vat-form/vat-form-page.test-helper.svelte');
	return { page: h.pageState };
});
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: vi.fn().mockResolvedValue({ years: [] }) }));
vi.mock('$lib/features/vat-instalments/vat-instalments.api', async () => {
	const h = await import('$lib/features/vat-instalments/vat-instalments.test-helper');
	return {
		listVatInstalments: vi.fn().mockResolvedValue(h.anneeDAcomptes({ instalments: [h.acompte()] })),
		createVatInstalment: vi.fn(),
		updateVatInstalment: vi.fn(),
		deleteVatInstalment: vi.fn(),
	};
});
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import { authState } from '$lib/app/stores/auth.svelte';
import { arriverSur } from '$lib/features/vat-form/vat-form-page.test-helper.svelte';
import Page from './+page.svelte';

function connecter(role: 'Admin' | 'Comptable' | 'Consultation') {
	authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 }, { broadcast: false });
}

beforeEach(() => arriverSur('/vat/instalments?year=2027'));

describe('page Acomptes TVA — qui écrit', () => {
	it.each([['Admin'], ['Comptable']] as const)('%s : les gestes', async (role) => {
		connecter(role);
		render(Page);
		expect(await screen.findByTestId('vat-instalments-create')).toBeTruthy();
		expect(screen.getByTestId('vat-instalment-edit')).toBeTruthy();
	});

	it('Lecteur : aucun geste', async () => {
		connecter('Consultation');
		render(Page);
		await screen.findByTestId('vat-instalments-table');
		expect(screen.queryByTestId('vat-instalments-create')).toBeNull();
		expect(screen.queryByTestId('vat-instalment-edit')).toBeNull();
	});
});
