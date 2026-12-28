/**
 * Story 80-1d (#2219) — la fiche d'un bail à la charte : *Archiver* en contour (BO4), archivage
 * sans fenêtre (ME5, Q1 du Project Lead), *Archiver* désactivé avec sa bulle tant que la fiche est
 * modifiée (AC 17), refus général en `Notice` (AC 15).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { LeaseResponse } from '$lib/features/leases/leases.types';

// La bulle de `bits-ui` est montée pour de bon ; jsdom n'a pas de `ResizeObserver` (patron d'`icon-link.test.ts`).
vi.stubGlobal(
	'ResizeObserver',
	class {
		observe() {}
		unobserve() {}
		disconnect() {}
	}
);

vi.mock('$app/state', () => ({ page: { params: { id: '1' }, url: new URL('http://localhost/leases/1') } }));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(async () => {}),
	beforeNavigate: () => {},
	afterNavigate: () => {}
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
const notify = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notify.error(...a),
	notifySuccess: (...a: unknown[]) => notify.success(...a),
	notifyWarning: vi.fn()
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' }, isAuthenticated: true }
}));
const api = vi.hoisted(() => ({
	getLease: vi.fn(),
	archiveLease: vi.fn(),
	reactivateLease: vi.fn(),
	updateLease: vi.fn(),
	createLease: vi.fn(),
	listLeases: vi.fn()
}));
vi.mock('$lib/features/leases/leases.api', () => ({
	getLease: (...a: unknown[]) => api.getLease(...a),
	archiveLease: (...a: unknown[]) => api.archiveLease(...a),
	reactivateLease: (...a: unknown[]) => api.reactivateLease(...a),
	updateLease: (...a: unknown[]) => api.updateLease(...a),
	createLease: (...a: unknown[]) => api.createLease(...a),
	listLeases: (...a: unknown[]) => api.listLeases(...a)
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: async () => ({ items: [], total: 0, limit: 20, offset: 0 })
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: async () => [] }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: async () => [] }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatSettings: async () => ({ registrations: [] }),
	getVatStatus: async () => ({ subject: false, setting: null })
}));

import Page from './+page.svelte';

function lease(over: Partial<LeaseResponse> = {}): LeaseResponse {
	return {
		id: 1,
		contact: { id: 4, name: 'Dupont' },
		unit: { id: 6, label: 'Studio' },
		building: { id: 2, name: 'Tilleuls', address: null },
		startDate: '2026-01-01',
		fixedTerm: false,
		endDate: null,
		dueTerms: null,
		noticeMonths: null,
		terminationTerms: null,
		referenceRate: null,
		cpiAtSignature: null,
		lastAdjustmentDate: null,
		depositHeld: false,
		depositAmount: null,
		depositBank: null,
		depositDate: null,
		remark: null,
		billingMonths: 1,
		billingAnchorMonth: 1,
		standingOrder: false,
		rentAccountId: 9,
		vatCodeId: null,
		vatCodeIssue: null,
		parties: [],
		familyHome: false,
		jointLiability: null,
		amounts: [{ validFrom: '2026-01-01', rentAmount: '1000.00', chargesRegime: 'included' }],
		state: 'current',
		currentRent: '1000.00',
		active: true,
		version: 2,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over
	};
}

beforeEach(() => {
	for (const m of Object.values(api)) m.mockReset();
	notify.success.mockReset();
	api.getLease.mockResolvedValue(lease());
	api.archiveLease.mockResolvedValue(lease({ active: false, state: 'archived', version: 3 }));
});
afterEach(() => cleanup());

describe('fiche d’un bail à la charte (80-1d)', () => {
	it('*Archiver* est un bouton contour (AC 16)', async () => {
		const r = render(Page);
		const archiver = await r.findByTestId('lease-archive');
		// La variante contour pose `bg-background` ; la variante pleine, `bg-primary`.
		expect(archiver.classList.contains('bg-background')).toBe(true);
		expect(archiver.classList.contains('bg-primary')).toBe(false);
	});

	it('un clic archive aussitôt, sans fenêtre, par un seul appel (AC 17)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('lease-archive'));
		await waitFor(() => expect(api.archiveLease).toHaveBeenCalledTimes(1));
		expect(api.archiveLease).toHaveBeenCalledWith(1, 2);
		expect(r.queryByRole('dialog')).toBeNull();
		await r.findByTestId('lease-reactivate');
		expect(notify.success).toHaveBeenCalledWith('Fiche de bail archivée.');
	});

	it('un archivage refusé va à l’avis de la fiche (AC 15, 17)', async () => {
		api.archiveLease.mockRejectedValue(new Error('panne'));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('lease-archive'));
		const avis = await r.findByTestId('lease-banner');
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.getAttribute('data-tone')).toBe('erreur');
	});

	it('fiche modifiée : *Archiver* désactivé, avec sa bulle, et aucun appel (AC 17)', async () => {
		const r = render(Page);
		const remarque = (await waitFor(() => {
			const el = r.container.querySelector('#lease-f-remark');
			expect(el).not.toBeNull();
			return el;
		})) as HTMLInputElement;
		const avant = remarque.value;
		await fireEvent.input(remarque, { target: { value: 'Remarque neuve' } });
		const archiver = await waitFor(() => {
			const b = r.getByTestId('lease-archive') as HTMLButtonElement;
			expect(b.disabled).toBe(true);
			return b;
		});
		const enveloppe = r.getByTestId('lease-archive-dirty-wrapper');
		expect(enveloppe.contains(archiver)).toBe(true);
		// La bulle s'ouvre sur l'enveloppe (le bouton désactivé ne reçoit ni survol ni focus) et dit
		// pourquoi *Archiver* est indisponible.
		await fireEvent.focus(enveloppe);
		await waitFor(() =>
			expect(document.querySelector('[data-slot="tooltip-content"]')?.textContent).toContain(
				'Enregistrez ou annulez vos modifications avant d’archiver.'
			)
		);
		await fireEvent.click(archiver);
		expect(api.archiveLease).not.toHaveBeenCalled();
		// Remise à sa valeur : *Archiver* revient.
		await fireEvent.input(remarque, { target: { value: avant } });
		await waitFor(() => expect((r.getByTestId('lease-archive') as HTMLButtonElement).disabled).toBe(false));
	});
});

describe('immeuble, objet et chevauchement (80-4c-bis, AC-2, AC-5)', () => {
	it('l’en-tête dit « locataire — immeuble, objet »', async () => {
		const r = render(Page);
		await r.findByTestId('lease-form');
		expect(r.container.textContent).toContain('Dupont — Tilleuls, Studio');
	});

	const chevauchement = { code: 'LEASE_UNIT_OVERLAP', message: 'Cet objet est déjà loué à Martin.', status: 409, details: { leaseId: 12 } };
	it.each(['PUT', 'réactivation'])('chevauchement au geste « %s » : dans l’avis, avec son lien, sans relecture', async (geste) => {
		if (geste === 'PUT') api.updateLease.mockRejectedValue(chevauchement);
		else {
			api.getLease.mockResolvedValue(lease({ active: false, state: 'archived' }));
			api.reactivateLease.mockRejectedValue(chevauchement);
		}
		const r = render(Page);
		await fireEvent.click(await r.findByTestId(geste === 'PUT' ? 'lease-save' : 'lease-reactivate'));
		const avis = await r.findByTestId('lease-banner');
		expect(avis.textContent).toContain('déjà loué à Martin');
		const lien = r.getByTestId('lease-overlap-link');
		expect(avis.contains(lien)).toBe(true);
		expect(lien.getAttribute('href')).toBe('/leases/12');
		expect(lien.getAttribute('target')).toBe('_blank');
		expect(r.queryByTestId('lease-banner-reload')).toBeNull();
		expect(api.getLease).toHaveBeenCalledTimes(1);
	});

	it('archivage sans réponse : la fiche est relue, et l’avis ne dit pas d’échec', async () => {
		api.archiveLease.mockRejectedValue({ code: 'TIMEOUT', message: 'délai', status: 0 });
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('lease-archive'));
		expect((await r.findByTestId('lease-banner')).textContent).toContain('a peut-être été enregistrée');
		expect(api.getLease).toHaveBeenCalledTimes(2);
	});
});
