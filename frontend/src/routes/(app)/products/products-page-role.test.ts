/**
 * Story 108-2 (#2110) : au rôle Consultation, la liste des articles ne montre ni *Nouveau produit*, ni
 * les icônes *Modifier* et *Archiver*, ni la colonne *Actions* ; une liste vide dit « Aucun élément
 * trouvé. ». Admin et Comptable gardent tout.
 *
 * Reprise de main (v0.29.0) dans l'Epic 70 : la colonne *Actions* reste au Consultation, pour le seul
 * bouton *Prix* (lecture des prix datés, 70-1b-1) ; *Modifier* et *Archiver* y restent absents. La
 * colonne *Type* (70-1b-1) s'ajoute : 6 colonnes à tous les rôles. Décision du Project Lead du
 * 2026-12-24 : le bouton *Prix* reste visible au rôle Consultation (lecture seule de l'historique).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. `authState` est modifiable par test (`vi.hoisted`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { ProductResponse } from '$lib/features/products/products.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/products') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string; username: string; userId: string }
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

const listProductsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: (q?: unknown) => listProductsMock(q),
	createProduct: vi.fn(),
	updateProduct: vi.fn(),
	archiveProduct: vi.fn()
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: () => Promise.resolve([]) }));
vi.mock('$lib/features/vat-rates', () => ({ getVatRates: () => Promise.resolve([]) }));

import Page from './+page.svelte';

function p(id: number, name: string, active = true): ProductResponse {
	return {
		id,
		name,
		companyId: 1,
		active,
		unitPrice: '10.00',
		vatRate: '8.10',
		version: 1
	} as unknown as ProductResponse;
}

const reponse = (items: ProductResponse[]) => ({ items, total: items.length, limit: 20, offset: 0 });
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const nombre = (id: string) => document.querySelectorAll(`[data-testid="${id}"]`).length;
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const settle = () => new Promise((r) => setTimeout(r, 30));

async function rendre(role: string, items: ProductResponse[]) {
	auth.currentUser = { role, username: 'u', userId: '1' };
	listProductsMock.mockResolvedValue(reponse(items));
	render(Page);
	await settle();
	await waitFor(() => expect(document.querySelector('tbody')).not.toBeNull());
	await settle();
}

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

describe('articles — rôles (108-2, #2110)', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : Nouveau, Modifier et Archiver (article actif seulement) (M7, M8)`, async () => {
			await rendre(role, [p(1, 'Actif'), p(2, 'Archivé', false)]);
			expect(nom('Actif')).toBe(true);
			expect(tid('product-list-new')).not.toBeNull();
			expect(nombre('product-list-edit')).toBe(1);
			expect(nombre('product-list-archive')).toBe(1);
		});
	}

	it('Consultation : lignes lisibles, aucun des trois contrôles (M7, M9)', async () => {
		await rendre('Consultation', [p(1, 'Actif'), p(2, 'Archivé', false)]);
		expect(nom('Actif')).toBe(true);
		expect(nom('Archivé')).toBe(true);
		expect(tid('product-list-new')).toBeNull();
		expect(nombre('product-list-edit')).toBe(0);
		expect(nombre('product-list-archive')).toBe(0);
	});

	it('colonnes : 6 à tous les rôles (Actions gardée au Consultation pour Prix), en-têtes = cellules (M11, M13)', async () => {
		for (const [role, n] of [
			['Consultation', 6],
			['Comptable', 6],
			['Admin', 6]
		] as const) {
			await rendre(role, [p(1, 'Actif')]);
			expect(document.querySelectorAll('thead th').length, role).toBe(n);
			for (const tr of document.querySelectorAll('tbody tr')) {
				expect(tr.querySelectorAll('td').length, role).toBe(n);
			}
			cleanup();
		}
	});

	it('liste vide : « Aucun élément trouvé. » au Consultation, texte des articles aux autres, colspan juste (M10, M11)', async () => {
		await rendre('Consultation', []);
		expect(nom('Aucun élément trouvé.')).toBe(true);
		expect(nom('Nouveau produit »')).toBe(false);
		expect(document.querySelector('tbody td')?.getAttribute('colspan')).toBe('6');
		cleanup();
		await rendre('Comptable', []);
		expect(nom('Aucun produit.')).toBe(true);
		expect(nom('Aucun élément trouvé.')).toBe(false);
		expect(document.querySelector('tbody td')?.getAttribute('colspan')).toBe('6');
	});

	it('chargement : la ligne « … » couvre 6 colonnes à tous les rôles (M11)', async () => {
		for (const [role, n] of [
			['Consultation', '6'],
			['Comptable', '6']
		] as const) {
			auth.currentUser = { role, username: 'u', userId: '1' };
			listProductsMock.mockReturnValue(new Promise(() => {}));
			render(Page);
			await settle();
			expect(document.querySelector('tbody td')?.getAttribute('colspan'), role).toBe(n);
			cleanup();
		}
	});
});
