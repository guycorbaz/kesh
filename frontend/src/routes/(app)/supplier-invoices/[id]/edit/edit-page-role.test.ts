/**
 * Story 108-4 (#2115) — la page `/supplier-invoices/[id]/edit` rendue au rôle Consultation (composant
 * monté sans passer par la garde de route) : plus d'avis de refus, aucun des états du gabarit, aucune
 * lecture. `edit-page.test.ts` moque un Comptable fixe : ce fichier porte son propre mock modifiable.
 *
 * Mutations nommées : M12 (avis rétabli, texte compris) ; M13a (garde de lecture de l'`onMount` retirée).
 * M13b (`{#if !canWrite}` remplacé par `{#if false}`) est équivalente sur cette page : `loading` passe à
 * `false`, `invoice` reste `null`, le gabarit ne rend rien (`{:else if invoice}`) ; non jouable.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: { id: '9' }, url: new URL('http://localhost/supplier-invoices/9/edit') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn(),
	notifyInfo: vi.fn(),
}));
const role = vi.hoisted(() => ({ value: 'Comptable' as string }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return { role: role.value, username: 'c', userId: '1' };
		},
	},
}));

const getMock = vi.fn();
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	getSupplierInvoice: (id: number) => getMock(id),
	updateSupplierInvoice: vi.fn(),
	scanQrSupplierInvoice: vi.fn(),
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: vi.fn(async () => ({ items: [], total: 0, limit: 200, offset: 0 })),
	getContact: vi.fn(),
	createContact: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/vat-rates/vat-rates.api', () => ({ listVatRates: vi.fn(async () => []) }));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));

import Page from './+page.svelte';

const settle = () => new Promise((r) => setTimeout(r, 30));
const tid = (id: string) => document.body.querySelector(`[data-testid="${id}"]`);

beforeEach(() => {
	role.value = 'Comptable';
	getMock.mockReset();
	getMock.mockReturnValue(new Promise(() => {}));
});
afterEach(() => cleanup());

describe('modification d’une facture fournisseur — rôle Consultation (108-4)', () => {
	it('aucun avis, aucun état du gabarit, aucune lecture (M12 : avis rétabli ; M13a : garde de lecture retirée)', async () => {
		role.value = 'Consultation';
		render(Page);
		await settle();
		expect(document.body.querySelector('h1')).not.toBeNull();
		expect(document.body.textContent).not.toContain('Votre rôle ne permet pas');
		for (const id of [
			'supplier-invoice-edit-loading',
			'supplier-invoice-edit-error',
			'supplier-invoice-form',
		]) {
			expect(tid(id)).toBeNull();
		}
		expect(getMock).not.toHaveBeenCalled();
	});

	it('sonde positive : le Comptable lit la facture et voit le chargement', async () => {
		render(Page);
		await settle();
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(tid('supplier-invoice-edit-loading')).not.toBeNull();
	});
});
