// Story 87-1b (AC-5) — la mention « contre-prestations reçues » d'une pièce, et son prédicat.
//
// Chaque test nomme la mutation qu'il attrape (fiche, « Mutations prescrites »).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import type { VatStatusResponse, VatYearSetting } from './vat-settings.types';

const { api } = vi.hoisted(() => ({ api: { getVatStatus: vi.fn() } }));
vi.mock('./vat-settings.api', () => api);
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(), proposeVatCode: vi.fn() }));

import VatReceivedNotice from './VatReceivedNotice.svelte';
import { afficheMentionRecu, estRefusCompteDiffere, statutRetenu } from './vat-received';

function reglage(over: Partial<VatYearSetting> = {}): VatYearSetting {
	return {
		year: 2031,
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'received',
		receivedAuthorizedOn: '2030-12-01',
		afcReference: null,
		pricesIncludeVat: false,
		roundPayableTo5ct: false,
		...over,
	};
}

function statut(date: string, over: Partial<VatYearSetting> | null = {}, subject = true): VatStatusResponse {
	return {
		date,
		subject,
		reason: subject ? null : 'not_registered',
		registration: subject ? { id: 1, registeredFrom: '2030-01-01', registeredTo: null } : null,
		setting: over === null ? null : reglage(over),
	};
}

/** Une promesse résolue à la main. */
function differee<T>() {
	let resolve!: (v: T) => void;
	const promise = new Promise<T>((r) => (resolve = r));
	return { promise, resolve };
}

beforeEach(() => {
	api.getVatStatus.mockReset();
});

describe('afficheMentionRecu (i)', () => {
	it('reçu assujetti : oui ; non assujetti, sans réglage, convenu : non', () => {
		expect(afficheMentionRecu(statut('2031-03-01'))).toBe(true);
		expect(afficheMentionRecu(statut('2031-03-01', {}, false))).toBe(false);
		expect(afficheMentionRecu(statut('2031-03-01', null))).toBe(false);
		expect(afficheMentionRecu(statut('2031-03-01', { consideration: 'agreed' }))).toBe(false);
		expect(afficheMentionRecu(null)).toBe(false);
	});

	it('facture fournisseur : méthode effective seulement (aucun impôt préalable en TDFN ou au forfait)', () => {
		expect(afficheMentionRecu(statut('2031-03-01'), 'purchase')).toBe(true);
		expect(afficheMentionRecu(statut('2031-03-01', { method: 'net_tax_rate' }), 'purchase')).toBe(false);
		expect(afficheMentionRecu(statut('2031-03-01', { method: 'flat_rate' }), 'purchase')).toBe(false);
		// Vente : le mode, quelle que soit la méthode (D-7).
		expect(afficheMentionRecu(statut('2031-03-01', { method: 'net_tax_rate' }), 'sale')).toBe(true);
	});

	it('statutRetenu : seulement la réponse reçue de la date demandée', () => {
		const s = statut('2031-03-01');
		expect(statutRetenu('ok', s, '2031-03-01')).toBe(s);
		expect(statutRetenu('ok', s, '2031-03-02')).toBeNull();
		expect(statutRetenu('error', s, '2031-03-01')).toBeNull();
		expect(statutRetenu('pending', s, '2031-03-01')).toBeNull();
		expect(statutRetenu('ok', s, null)).toBeNull();
	});

	it('estRefusCompteDiffere : les deux codes de 87-1a, aucun autre', () => {
		expect(estRefusCompteDiffere('VAT_DEFERRED_ACCOUNT_MISSING')).toBe(true);
		expect(estRefusCompteDiffere('VAT_DEFERRED_ACCOUNT_AMBIGUOUS')).toBe(true);
		expect(estRefusCompteDiffere('VAT_CODE_REQUIRED')).toBe(false);
		expect(estRefusCompteDiffere(null)).toBe(false);
	});
});

describe('VatReceivedNotice — par date', () => {
	it('(a) assujetti en reçu : la mention', async () => {
		api.getVatStatus.mockResolvedValue(statut('2031-03-01'));
		render(VatReceivedNotice, { piece: 'sale', date: '2031-03-01' });
		const m = await screen.findByTestId('vat-received-notice');
		expect(m.textContent).toContain('Contre-prestations reçues : TVA due au paiement');
		expect(api.getVatStatus).toHaveBeenCalledWith('2031-03-01');
	});

	it('(b) assujetti en convenu : rien (mutation 1)', async () => {
		api.getVatStatus.mockResolvedValue(statut('2031-03-01', { consideration: 'agreed' }));
		render(VatReceivedNotice, { piece: 'sale', date: '2031-03-01' });
		await waitFor(() => expect(api.getVatStatus).toHaveBeenCalled());
		await Promise.resolve();
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
	});

	it('(c) non assujetti : rien', async () => {
		api.getVatStatus.mockResolvedValue(statut('2031-03-01', {}, false));
		render(VatReceivedNotice, { piece: 'sale', date: '2031-03-01' });
		await waitFor(() => expect(api.getVatStatus).toHaveBeenCalled());
		await Promise.resolve();
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
	});

	it('(d) lecture en échec : rien, sans erreur remontée (mutation 2)', async () => {
		api.getVatStatus.mockRejectedValue(new Error('réseau'));
		const erreurs: unknown[] = [];
		const capte = (e: PromiseRejectionEvent) => erreurs.push(e.reason);
		window.addEventListener('unhandledrejection', capte);
		render(VatReceivedNotice, { piece: 'sale', date: '2031-03-01' });
		await waitFor(() => expect(api.getVatStatus).toHaveBeenCalled());
		await new Promise((r) => setTimeout(r, 0));
		window.removeEventListener('unhandledrejection', capte);
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
		expect(erreurs).toEqual([]);
	});

	it('(e) date changée, réponses croisées : la dernière date l’emporte (mutation 3)', async () => {
		const premiere = differee<VatStatusResponse>();
		const seconde = differee<VatStatusResponse>();
		api.getVatStatus.mockImplementation((d: string) => (d === '2031-03-01' ? premiere.promise : seconde.promise));
		const { rerender } = render(VatReceivedNotice, { piece: 'sale', date: '2031-03-01' });
		await rerender({ piece: 'sale', date: '2032-03-01' });
		expect(api.getVatStatus).toHaveBeenCalledTimes(2);
		// La seconde (convenu) arrive d'abord, puis la première (reçu) : périmée, ignorée.
		seconde.resolve(statut('2032-03-01', { consideration: 'agreed', year: 2032 }));
		await Promise.resolve();
		premiere.resolve(statut('2031-03-01'));
		await new Promise((r) => setTimeout(r, 0));
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
	});

	it('(f) date nulle ou incomplète : aucune requête', async () => {
		render(VatReceivedNotice, { piece: 'sale', date: null });
		render(VatReceivedNotice, { piece: 'sale', date: '0002-01-01' });
		await Promise.resolve();
		expect(api.getVatStatus).not.toHaveBeenCalled();
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
	});
});

describe('VatReceivedNotice — statut fourni', () => {
	it('(g) aucune requête, et la mention suit le statut fourni (mutation 8)', async () => {
		const { rerender } = render(VatReceivedNotice, {
			piece: 'sale',
			status: statut('2031-03-01'),
			date: '2031-03-01',
		});
		expect(screen.getByTestId('vat-received-notice')).toBeTruthy();
		await rerender({ piece: 'sale', status: statut('2031-03-01', { consideration: 'agreed' }), date: '2031-03-01' });
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
		await rerender({ piece: 'sale', status: null, date: '2031-03-01' });
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
		expect(api.getVatStatus).not.toHaveBeenCalled();
	});

	it('(h) les trois textes selon la pièce ; l’achat dit « impôt préalable », jamais « TVA due »', () => {
		const s = statut('2031-03-01');
		const { unmount } = render(VatReceivedNotice, { piece: 'purchase', status: s });
		const achat = screen.getByTestId('vat-received-notice').textContent ?? '';
		expect(achat).toContain('impôt préalable déduit au paiement');
		expect(achat).toContain('art. 40 al. 1 LTVA');
		expect(achat).not.toContain('TVA due');
		unmount();
		const v = render(VatReceivedNotice, { piece: 'sale', status: s });
		expect(screen.getByTestId('vat-received-notice-help').textContent).toContain('due quand elle est encaissée');
		v.unmount();
		render(VatReceivedNotice, { piece: 'credit_note', status: s });
		expect(screen.getByTestId('vat-received-notice-help').textContent).toContain("la TVA encore en attente n'est plus due");
		expect(screen.getByTestId('vat-received-notice').dataset.piece).toBe('credit_note');
	});

	it('aucun document interne cité dans les textes affichés', () => {
		const s = statut('2031-03-01');
		for (const piece of ['sale', 'credit_note', 'purchase'] as const) {
			const { unmount } = render(VatReceivedNotice, { piece, status: s });
			expect(screen.getByTestId('vat-received-notice').textContent).not.toMatch(/conception|§|epic/i);
			unmount();
		}
	});
});

describe('VatReceivedNotice — avoir et vente créditée (décision C-0-21)', () => {
	it('avoir daté d’une année en convenu d’une vente en reçu : la mention, par la vente', () => {
		render(VatReceivedNotice, {
			piece: 'credit_note',
			status: statut('2032-02-01', { consideration: 'agreed', year: 2032 }),
			saleStatus: statut('2031-11-01'),
		});
		expect(screen.getByTestId('vat-received-notice')).toBeTruthy();
	});

	it('vente lue par sa date ; deux dates en convenu : rien', async () => {
		api.getVatStatus.mockImplementation(async (d: string) => statut(d, { consideration: 'agreed' }));
		render(VatReceivedNotice, { piece: 'credit_note', date: '2032-02-01', saleDate: '2031-11-01' });
		await waitFor(() => expect(api.getVatStatus).toHaveBeenCalledTimes(2));
		await new Promise((r) => setTimeout(r, 0));
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
	});

	it('la date de vente ne compte pas pour une facture', async () => {
		api.getVatStatus.mockResolvedValue(statut('2031-11-01'));
		render(VatReceivedNotice, {
			piece: 'sale',
			status: statut('2032-02-01', { consideration: 'agreed' }),
			saleDate: '2031-11-01',
		});
		await Promise.resolve();
		expect(api.getVatStatus).not.toHaveBeenCalled();
		expect(screen.queryByTestId('vat-received-notice')).toBeNull();
	});
});
