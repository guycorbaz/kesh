/**
 * Story 108-3 (#2112, D-orch-3) : au rôle Consultation, la page des profils bancaires ne montre ni
 * *Nouveau profil* ni *Supprimer* ; le lien vers le détail reste, nommé *Voir* (119-6, #2177). Admin et Comptable gardent tout.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. `authState` est modifiable par test (`vi.hoisted`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: (_k: string, fallback: string) => fallback }));
const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string; username: string; userId: string },
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn() }));
vi.mock('$lib/features/bank-import/bank-profile.api', () => ({
	listBankProfiles: async () => ({
		items: [{ id: 3, bankName: 'Banque Test', filenamePattern: null, encoding: null }],
	}),
	deleteBankProfile: vi.fn(),
}));

import Page from './+page.svelte';

const nombre = (id: string) => document.querySelectorAll(`[data-testid="${id}"]`).length;

const libelleDuLien = () =>
	document.querySelector('[data-testid="bank-import-profile-edit-link"]')?.textContent?.trim();

async function rendre(role: string) {
	auth.currentUser = { role, username: 'u', userId: '1' };
	render(Page);
	await waitFor(() => expect(nombre('bank-import-profile-list-row')).toBe(1));
}

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

describe('profils bancaires — rôles (108-3, #2112)', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : Nouveau profil, Éditer et Supprimer (M13, M14, M15)`, async () => {
			await rendre(role);
			expect(nombre('bank-import-profile-new-link')).toBe(1);
			expect(nombre('bank-import-profile-edit-link')).toBe(1);
			expect(libelleDuLien()).toBe('Éditer');
			expect(nombre('bank-import-profile-delete-button')).toBe(1);
		});
	}

	it('Consultation : ligne et Voir présents (sondes), ni Nouveau profil ni Supprimer (M13, M15, M19)', async () => {
		await rendre('Consultation');
		expect(nombre('bank-import-profile-edit-link')).toBe(1);
		expect(libelleDuLien()).toBe('Voir');
		expect(nombre('bank-import-profile-new-link')).toBe(0);
		expect(nombre('bank-import-profile-delete-button')).toBe(0);
	});
});
