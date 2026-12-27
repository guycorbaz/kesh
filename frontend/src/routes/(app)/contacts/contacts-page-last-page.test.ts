/**
 * Story 119-3 (#1988) : la page affichée d'une liste de contacts s'est vidée (dernière ligne archivée) :
 * la liste revient à la dernière page qui reste, sans dire « Aucun contact. ».
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2109) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/contacts?offset=20') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));

vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn()
}));

const listContactsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	createContact: vi.fn(),
	updateContact: vi.fn(),
	archiveContact: vi.fn()
}));

import Page from './+page.svelte';

function c(id: number, name: string): ContactResponse {
	return {
		id,
		name,
		companyId: 1,
		contactType: 'Entreprise',
		isClient: true,
		isSupplier: false,
		active: true,
		version: 1
	} as unknown as ContactResponse;
}

const page = (items: ContactResponse[], total = items.length, offset = 0) => ({
	items,
	total,
	limit: 20,
	offset
});

function deferred<T>() {
	let resolve!: (v: T) => void;
	const promise = new Promise<T>((res) => {
		resolve = res;
	});
	return { promise, resolve };
}

const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
/** Le message de liste vide (aucun `data-testid` : `contact-empty-list` n'est que sa clé i18n). */
const vide = () => nom('Aucun contact.');

beforeEach(() => {
	vi.clearAllMocks();
});
afterEach(() => cleanup());

describe('contacts — la dernière page vidée (119-3, #1988)', () => {
	// MUTATION : retirer le repli ; éteindre `loading` pendant le repli.
	it('page 2 vide, total 20 : la page 1 est relue, sans jamais dire « Aucun contact. »', async () => {
		const d = deferred<ReturnType<typeof page>>();
		listContactsMock.mockResolvedValueOnce(page([], 20, 20));
		listContactsMock.mockReturnValueOnce(d.promise);
		render(Page);
		await waitFor(() => expect(listContactsMock).toHaveBeenCalledTimes(2));
		expect(listContactsMock).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 0 }));
		await new Promise((ok) => setTimeout(ok, 0));
		expect(vide()).toBe(false);
		d.resolve(page([c(1, 'Alpha SA')], 20));
		await waitFor(() => expect(nom('Alpha SA')).toBe(true));
		expect(listContactsMock).toHaveBeenCalledTimes(2);
	});

	// Contre-preuve : une page vide qui EST la dernière ne se relit pas sans fin.
	it('page vide à son propre rang : une seule lecture', async () => {
		listContactsMock.mockResolvedValueOnce(page([], 21, 20));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(listContactsMock).toHaveBeenCalledTimes(1);
	});
});
