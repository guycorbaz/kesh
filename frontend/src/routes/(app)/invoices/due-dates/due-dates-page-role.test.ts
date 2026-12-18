/**
 * Story 108-2 (#2108) : au rôle Consultation, l'échéancier ne montre ni *Régler*, ni le lien vers les
 * rappels, ni l'export CSV, ni la colonne *Actions* ; Admin et Comptable gardent tout (le serveur refuse
 * déjà ces gestes, cacher ne protège rien).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. `authState` est modifiable par test (`vi.hoisted`,
 * patron `invoices/[id]/invoice-role-page.test.ts`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { DueDateItem, DueDatesResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: {}, url: new URL('http://localhost/invoices/due-dates') }
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn()
}));

const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string; username: string; userId: string }
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

const listDueDatesMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/invoices/invoices.api', () => ({
	listDueDates: (q: unknown) => listDueDatesMock(q),
	settleInvoice: vi.fn(),
	exportDueDatesCsv: vi.fn()
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn(async () => [])
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 20 }))
}));

import Page from './+page.svelte';

function item(partial: Partial<DueDateItem> = {}): DueDateItem {
	return {
		id: 5,
		companyId: 1,
		contactId: 1,
		contactName: 'Client SA',
		invoiceNumber: 'F-2026-005',
		status: 'validated',
		date: '2026-03-01',
		dueDate: '2026-03-31',
		paymentTerms: null,
		totalAmount: '100.00',
		totalTtc: '108.10',
		amountSettled: '0.00',
		amountDue: '108.10',
		paidAt: null,
		dunningPausedAt: null,
		dunningPausedNote: null,
		isOverdue: false,
		version: 3,
		createdAt: '2026-03-01T00:00:00',
		updatedAt: '2026-03-05T00:00:00',
		...partial
	};
}

function response(items: DueDateItem[]): DueDatesResponse {
	return {
		items,
		total: items.length,
		offset: 0,
		limit: 20,
		summary: { unpaidCount: 1, unpaidTotal: '108.10', overdueCount: 0, overdueTotal: '0.00' }
	};
}

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);

async function rendre(role: string) {
	auth.currentUser = { role, username: 'u', userId: '1' };
	listDueDatesMock.mockResolvedValue(
		response([item(), item({ id: 6, invoiceNumber: 'F-2026-006', paidAt: '2026-04-01T00:00:00' })])
	);
	render(Page);
	await waitFor(() => expect(tid('due-dates-date')).not.toBeNull());
}

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

describe('échéancier — rôles (108-2, #2108)', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : Régler sur la ligne non payée seulement, rappels et export visibles (M2, M3, M8, M12)`, async () => {
			await rendre(role);
			expect(tid('due-dates-settle-5')).not.toBeNull();
			expect(tid('due-dates-settle-6')).toBeNull();
			expect(tid('due-dates-link-reminders')).not.toBeNull();
			expect(tid('due-dates-link-aged')).not.toBeNull();
			expect(tid('due-dates-export-csv')).not.toBeNull();
		});
	}

	it('Consultation : ni Régler, ni lien rappels, ni export, mais lignes et balance âgée (M1, M4, M9, M12)', async () => {
		await rendre('Consultation');
		expect(tid('due-dates-date')).not.toBeNull();
		expect(document.body.textContent).toContain('F-2026-005');
		expect(tid('due-dates-settle-5')).toBeNull();
		expect(tid('due-dates-link-reminders')).toBeNull();
		expect(tid('due-dates-export-csv')).toBeNull();
		expect(tid('due-dates-link-aged')).not.toBeNull();
	});

	it('colonne Actions : 8 colonnes au Consultation, 9 aux autres, en-têtes = cellules (M11, M13)', async () => {
		for (const [role, n] of [
			['Consultation', 8],
			['Comptable', 9],
			['Admin', 9]
		] as const) {
			await rendre(role);
			expect(document.querySelectorAll('thead th').length, role).toBe(n);
			for (const tr of document.querySelectorAll('tbody tr')) {
				expect(tr.querySelectorAll('td').length, role).toBe(n);
			}
			cleanup();
		}
	});
});
