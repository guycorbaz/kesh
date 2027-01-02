/**
 * Story 80-1d (#2219) — la fiche d'un bail à la charte : *Archiver* en contour (BO4), archivage
 * sans fenêtre (ME5, Q1 du Project Lead), *Archiver* désactivé avec sa bulle tant que la fiche est
 * modifiée (AC 17), refus général en `Notice` (AC 15).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import { STATUS_TONE_CLASSES } from '$lib/components/ui/status-badge/tones';
import { leaseStateTone } from '$lib/features/leases/lease-status-tone';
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
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {}
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
const auth = vi.hoisted(() => ({ currentUser: { role: 'Comptable', username: 'c', userId: '1' }, isAuthenticated: true }));
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
const notify = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notify.error(...a),
	notifySuccess: (...a: unknown[]) => notify.success(...a),
	notifyWarning: vi.fn()
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: auth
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
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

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
	notify.error.mockReset();
	nav.before.length = 0;
	auth.currentUser.role = 'Comptable';
	resetUnsavedChangesForTests();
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
		expect(notify.success).toHaveBeenCalledWith('Bail de Dupont — Tilleuls, Studio archivé.');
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

describe('retour et état (80-3, #2236)', () => {
	const pastille = (r: { getByTestId: (id: string) => HTMLElement }) => r.getByTestId('lease-state');

	it('« Retour aux baux » au-dessus du titre, vers /leases ; un seul <h1>', async () => {
		const r = render(Page);
		await r.findByTestId('lease-form');
		const retour = r.getByTestId('lease-back');
		expect(retour.getAttribute('href')).toBe('/leases');
		expect(retour.textContent?.trim()).toBe('Retour aux baux');
		const h1 = r.container.querySelectorAll('h1');
		expect(h1.length).toBe(1);
		expect(retour.compareDocumentPosition(h1[0]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('offert pendant le chargement et après une lecture en échec, sans titre', async () => {
		let echouer: (e: unknown) => void = () => {};
		api.getLease.mockImplementation(() => new Promise((_, rej) => (echouer = rej)));
		const r = render(Page);
		await r.findByTestId('leases-loading');
		expect(r.getByTestId('lease-back').getAttribute('href')).toBe('/leases');
		expect(r.queryByTestId('lease-reactivate')).toBeNull();
		echouer(new Error('panne'));
		await waitFor(() => expect(r.queryByTestId('leases-loading')).toBeNull());
		expect(r.getByTestId('lease-back').getAttribute('href')).toBe('/leases');
		expect(r.container.querySelector('h1')).toBeNull();
		// Sans bail lu, aucun geste : *Réactiver* n'aurait aucun effet.
		expect(r.queryByTestId('lease-reactivate')).toBeNull();
		expect(r.queryByTestId('lease-archive')).toBeNull();
	});

	it('un bail inexistant dès la première lecture : « Fiche introuvable », ni avis ni toast', async () => {
		api.getLease.mockRejectedValueOnce({ code: 'NOT_FOUND', message: 'introuvable', status: 404 });
		const r = render(Page);
		await r.findByTestId('lease-notfound');
		expect(r.queryByTestId('lease-load-error')).toBeNull();
		expect(notify.error).not.toHaveBeenCalled();
	});

	it('lecture en échec : un avis et *Réessayer*, qui relit la fiche ; aucun toast', async () => {
		api.getLease.mockRejectedValueOnce(new Error('panne'));
		const r = render(Page);
		expect((await r.findByTestId('lease-load-error')).textContent).toContain('Réessayer');
		expect(notify.error).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('lease-load-retry'));
		await r.findByTestId('lease-form');
		expect(api.getLease).toHaveBeenCalledTimes(2);
		expect(r.queryByTestId('lease-load-error')).toBeNull();
	});

	it('une relecture en échec garde la fiche affichée, et le dit par un toast', async () => {
		const r = render(Page);
		await r.findByTestId('lease-form');
		api.archiveLease.mockRejectedValueOnce({ code: 'TIMEOUT', message: 'délai', status: 0 });
		api.getLease.mockRejectedValueOnce(new Error('panne'));
		await fireEvent.click(r.getByTestId('lease-archive'));
		await waitFor(() => expect(notify.error).toHaveBeenCalledTimes(1));
		expect(r.getByTestId('lease-form')).toBeTruthy();
		expect(r.queryByTestId('lease-load-error')).toBeNull();
	});

	it('une fiche modifiée retient le départ vers la liste ; intacte, non', async () => {
		const r = render(Page);
		await r.findByTestId('lease-form');
		const partir = () => {
			const n = { type: 'link', to: { url: new URL('http://localhost/leases') }, cancel: vi.fn() };
			for (const fn of [...nav.before]) fn(n);
			return n.cancel;
		};
		expect(partir()).not.toHaveBeenCalled();
		await fireEvent.input(r.container.querySelector('#lease-f-remark') as HTMLElement, { target: { value: 'x' } });
		expect(partir()).toHaveBeenCalled();
	});

	it.each([
		['upcoming', 'À venir'],
		['current', 'En cours'],
		['ended', 'Terminé'],
		['archived', 'Archivé']
	] as const)('pastille de l’état « %s » : libellé et ton de la liste', async (state, libelle) => {
		api.getLease.mockResolvedValue(lease({ state, active: state !== 'archived' }));
		const r = render(Page);
		await r.findByTestId('lease-form');
		expect(pastille(r).textContent?.trim()).toBe(libelle);
		expect(pastille(r).getAttribute('data-state')).toBe(state);
		expect(pastille(r).className).toContain(STATUS_TONE_CLASSES[leaseStateTone(state)]);
	});

	it('elle suit *Archiver*, *Réactiver* et l’enregistrement, sans relecture ; les toasts nomment le bail', async () => {
		api.reactivateLease.mockResolvedValue(lease({ state: 'upcoming', version: 4 }));
		api.updateLease.mockResolvedValue(lease({ state: 'ended', version: 5 }));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('lease-archive'));
		await waitFor(() => expect(pastille(r).getAttribute('data-state')).toBe('archived'));
		await fireEvent.click(r.getByTestId('lease-reactivate'));
		await waitFor(() => expect(pastille(r).getAttribute('data-state')).toBe('upcoming'));
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(pastille(r).getAttribute('data-state')).toBe('ended'));
		expect(api.getLease).toHaveBeenCalledTimes(1);
		expect(notify.success.mock.calls.map((c) => c[0])).toEqual([
			'Bail de Dupont — Tilleuls, Studio archivé.',
			'Bail de Dupont — Tilleuls, Studio réactivé.',
			'Bail de Dupont — Tilleuls, Studio enregistré.'
		]);
	});

	it('traverser le loyer ne modifie pas la fiche : *Archiver* reste actif (AC 8)', async () => {
		const r = render(Page);
		await r.findByTestId('lease-form');
		const loyer = r.container.querySelector('#lease-f-rent-0-rentAmount') as HTMLInputElement;
		loyer.focus();
		await fireEvent.blur(loyer);
		expect(loyer.value).toBe('1’000.00');
		expect((r.getByTestId('lease-archive') as HTMLButtonElement).disabled).toBe(false);
	});
});

describe('fiche archivée : la note selon le rôle (recette 0.34.0)', () => {
	it.each([
		['Comptable', 'Cette fiche est archivée : elle ne se modifie pas. Réactivez-la pour la modifier.', true],
		['Consultation', 'Cette fiche est archivée : elle ne se modifie pas.', false]
	] as const)('%s', async (role, note, reactiver) => {
		auth.currentUser.role = role;
		api.getLease.mockResolvedValue(lease({ active: false, state: 'archived' }));
		const r = render(Page);
		expect((await r.findByTestId('lease-archived-note')).textContent?.trim()).toBe(note);
		expect(r.queryByTestId('lease-reactivate') !== null).toBe(reactiver);
	});
});
