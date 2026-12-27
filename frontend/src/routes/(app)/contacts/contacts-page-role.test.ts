/**
 * Story 108-2 (#2109) : au rôle Consultation, la liste des contacts ne montre ni *Nouveau contact*, ni
 * les icônes *Modifier* et *Archiver*, ni *Réactiver*, ni la colonne *Actions* ; une liste vide dit « Aucun élément
 * trouvé. » (sans nommer un bouton absent). Admin et Comptable gardent tout.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. `authState` est modifiable par test (`vi.hoisted`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/contacts') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string; username: string; userId: string }
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

const listContactsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	createContact: vi.fn(),
	updateContact: vi.fn(),
	archiveContact: vi.fn()
}));

import Page from './+page.svelte';

function c(id: number, name: string, active = true): ContactResponse {
	return {
		id,
		name,
		companyId: 1,
		contactType: 'Entreprise',
		isClient: true,
		isSupplier: false,
		active,
		version: 1
	} as unknown as ContactResponse;
}

const reponse = (items: ContactResponse[]) => ({ items, total: items.length, limit: 20, offset: 0 });
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const nombre = (id: string) => document.querySelectorAll(`[data-testid="${id}"]`).length;
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const settle = () => new Promise((r) => setTimeout(r, 30));

async function rendre(role: string, items: ContactResponse[]) {
	auth.currentUser = { role, username: 'u', userId: '1' };
	listContactsMock.mockResolvedValue(reponse(items));
	render(Page);
	await settle();
	await waitFor(() => expect(document.querySelector('tbody')).not.toBeNull());
	await settle();
}

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

describe('contacts — rôles (108-2, #2109)', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : Nouveau, Modifier et Archiver sur l'actif, Réactiver sur l'archivé (M5, M6, M8)`, async () => {
			await rendre(role, [c(1, 'Actif SA'), c(2, 'Archivé SA', false)]);
			expect(nom('Actif SA')).toBe(true);
			expect(tid('contact-new')).not.toBeNull();
			expect(nombre('contact-edit')).toBe(1);
			expect(nombre('contact-archive')).toBe(1);
			expect(nombre('contact-reactivate')).toBe(1);
		});
	}

	it('Consultation : lignes lisibles, aucun des quatre contrôles (M5, M6, M9)', async () => {
		await rendre('Consultation', [c(1, 'Actif SA'), c(2, 'Archivé SA', false)]);
		expect(nom('Actif SA')).toBe(true);
		expect(nom('Archivé SA')).toBe(true);
		expect(tid('contact-new')).toBeNull();
		expect(nombre('contact-edit')).toBe(0);
		expect(nombre('contact-archive')).toBe(0);
		expect(nombre('contact-reactivate')).toBe(0);
	});

	it('colonnes : 5 au Consultation, 6 aux autres, en-têtes = cellules (M11, M13)', async () => {
		for (const [role, n] of [
			['Consultation', 5],
			['Comptable', 6],
			['Admin', 6]
		] as const) {
			await rendre(role, [c(1, 'Actif SA')]);
			expect(document.querySelectorAll('thead th').length, role).toBe(n);
			for (const tr of document.querySelectorAll('tbody tr')) {
				expect(tr.querySelectorAll('td').length, role).toBe(n);
			}
			cleanup();
		}
	});

	it('liste vide : « Aucun élément trouvé. » au Consultation, texte des contacts aux autres, colspan juste (M10, M11)', async () => {
		await rendre('Consultation', []);
		expect(nom('Aucun élément trouvé.')).toBe(true);
		expect(nom('Nouveau contact »')).toBe(false);
		expect(document.querySelector('tbody td')?.getAttribute('colspan')).toBe('5');
		cleanup();
		await rendre('Comptable', []);
		expect(nom('Aucun contact.')).toBe(true);
		expect(nom('Aucun élément trouvé.')).toBe(false);
		expect(document.querySelector('tbody td')?.getAttribute('colspan')).toBe('6');
	});

	it('chargement : la ligne « … » couvre 5 colonnes au Consultation, 6 aux autres (M11)', async () => {
		for (const [role, n] of [
			['Consultation', '5'],
			['Comptable', '6']
		] as const) {
			auth.currentUser = { role, username: 'u', userId: '1' };
			listContactsMock.mockReturnValue(new Promise(() => {}));
			render(Page);
			await settle();
			expect(document.querySelector('tbody td')?.getAttribute('colspan'), role).toBe(n);
			cleanup();
		}
	});
});
