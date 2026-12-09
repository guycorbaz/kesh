/**
 * Story 88-1a (AC-9) — les dialogues « Geler… » et « Lever le gel… » du plan
 * comptable : champs envoyés, bornes des champs, refus du serveur affiché.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, n: string) => String(args?.[n] ?? '')),
}));

import AccountFreezeDialog from './AccountFreezeDialog.svelte';
import AccountUnfreezeDialog from './AccountUnfreezeDialog.svelte';
import type { AccountResponse } from './accounts.types';

const TODAY = '2026-06-15';

function account(o: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id: 7,
		companyId: 1,
		number: '1020',
		name: 'Banque',
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 3,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...o,
	};
}

function poser(a: AccountResponse, onConfirm = vi.fn(), errorMsg = '') {
	return render(AccountFreezeDialog, {
		props: { open: true, onOpenChange: vi.fn(), account: a, today: TODAY, errorMsg, onConfirm },
	});
}

function lever(a: AccountResponse, onConfirm = vi.fn(), errorMsg = '') {
	return render(AccountUnfreezeDialog, {
		props: { open: true, onOpenChange: vi.fn(), account: a, today: TODAY, errorMsg, onConfirm },
	});
}

afterEach(() => cleanup());

describe('AccountFreezeDialog', () => {
	it('n’envoie que le champ saisi (mutation : les deux champs envoyés vides)', async () => {
		const onConfirm = vi.fn();
		const r = poser(account(), onConfirm);
		await fireEvent.input(r.getByTestId('account-freeze-amounts'), {
			target: { value: '2026-03-31' },
		});
		await fireEvent.click(r.getByTestId('account-freeze-confirm'));
		expect(onConfirm).toHaveBeenCalledWith({ amountsThrough: '2026-03-31' });
	});

	it('rien de saisi : confirmation désactivée (mutation : corps vide envoyé)', async () => {
		const onConfirm = vi.fn();
		const r = poser(account(), onConfirm);
		const confirm = r.getByTestId('account-freeze-confirm') as HTMLButtonElement;
		expect(confirm.disabled).toBe(true);
		await fireEvent.click(confirm);
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it('max à la veille du jour, min au lendemain de la borne courante (mutation : bornes absentes)', () => {
		const r = poser(account({ frozenFullThrough: '2025-12-31' }));
		const full = r.getByTestId('account-freeze-full') as HTMLInputElement;
		const amounts = r.getByTestId('account-freeze-amounts') as HTMLInputElement;
		expect(full.max).toBe('2026-06-14');
		expect(full.min).toBe('2026-01-01');
		expect(amounts.max).toBe('2026-06-14');
		expect(amounts.min).toBe('');
		// Les bornes courantes sont rappelées.
		expect(r.getByTestId('account-freeze-current').textContent).toContain('31.12.2025');
	});

	it('borne courante à la veille : champ désactivé et dit (mutation : champ actif)', () => {
		const r = poser(account({ frozenAmountsThrough: '2026-06-14' }));
		expect((r.getByTestId('account-freeze-amounts') as HTMLInputElement).disabled).toBe(true);
		expect(r.getByTestId('account-freeze-amounts-exhausted')).toBeTruthy();
	});

	it('date hors limites : phrase, confirmation désactivée, rien envoyé (mutation : date hors bornes envoyée)', async () => {
		const onConfirm = vi.fn();
		const r = poser(account({ frozenFullThrough: '2026-02-28' }), onConfirm);
		const confirm = r.getByTestId('account-freeze-confirm') as HTMLButtonElement;
		// Le jour même : hors max.
		await fireEvent.input(r.getByTestId('account-freeze-full'), { target: { value: TODAY } });
		expect(r.getByTestId('account-freeze-full-out-of-range')).toBeTruthy();
		expect(confirm.disabled).toBe(true);
		await fireEvent.click(confirm);
		expect(onConfirm).not.toHaveBeenCalled();
		// La borne courante : hors min.
		await fireEvent.input(r.getByTestId('account-freeze-full'), {
			target: { value: '2026-02-28' },
		});
		expect(r.getByTestId('account-freeze-full-out-of-range')).toBeTruthy();
		expect(confirm.disabled).toBe(true);
		// Dans les limites : la phrase disparaît, la confirmation se rouvre.
		await fireEvent.input(r.getByTestId('account-freeze-full'), {
			target: { value: '2026-03-01' },
		});
		expect(r.queryByTestId('account-freeze-full-out-of-range')).toBeNull();
		expect(confirm.disabled).toBe(false);
	});

	it('compte sans borne, date du jour : la phrase ne suppose pas de borne courante, aux deux champs (mutation : retour à « La date doit suivre la borne actuelle … »)', async () => {
		const r = poser(account());
		for (const champ of ['full', 'amounts']) {
			await fireEvent.input(r.getByTestId(`account-freeze-${champ}`), { target: { value: TODAY } });
			const phrase = r.getByTestId(`account-freeze-${champ}-out-of-range`).textContent ?? '';
			expect(phrase).toContain('précéder aujourd');
			expect(phrase).toContain('si le compte est déjà gelé');
		}
	});

	it('le refus du serveur s’affiche (mutation : erreur muette)', () => {
		const r = poser(account(), vi.fn(), 'La date du gel doit être antérieure à aujourd’hui.');
		expect(r.getByTestId('account-freeze-error').textContent).toContain('antérieure');
	});
});

describe('AccountUnfreezeDialog', () => {
	const gele = account({ frozenFullThrough: '2025-12-31', frozenAmountsThrough: '2026-03-31' });

	it('retirer une borne, garder l’autre, avec motif (mutation : garder envoyé comme retrait)', async () => {
		const onConfirm = vi.fn();
		const r = lever(gele, onConfirm);
		await fireEvent.click(r.getByTestId('account-unfreeze-full-remove'));
		await fireEvent.input(r.getByTestId('account-unfreeze-motif'), {
			target: { value: 'Erreur de pose' },
		});
		await fireEvent.click(r.getByTestId('account-unfreeze-confirm'));
		expect(onConfirm).toHaveBeenCalledWith({ fullThrough: null, motif: 'Erreur de pose' });
	});

	it('reculer une borne, date bornée à la veille de la borne (mutation : max absent)', async () => {
		const onConfirm = vi.fn();
		const r = lever(gele, onConfirm);
		await fireEvent.click(r.getByTestId('account-unfreeze-amounts-move-back'));
		const date = r.getByTestId('account-unfreeze-amounts-date') as HTMLInputElement;
		expect(date.max).toBe('2026-03-30');
		await fireEvent.input(date, { target: { value: '2026-01-31' } });
		await fireEvent.input(r.getByTestId('account-unfreeze-motif'), {
			target: { value: 'Relevé corrigé' },
		});
		await fireEvent.click(r.getByTestId('account-unfreeze-confirm'));
		expect(onConfirm).toHaveBeenCalledWith({
			amountsThrough: '2026-01-31',
			motif: 'Relevé corrigé',
		});
	});

	it('sans motif ou sans changement, confirmation désactivée (mutation : motif facultatif)', async () => {
		const onConfirm = vi.fn();
		const r = lever(gele, onConfirm);
		const confirm = r.getByTestId('account-unfreeze-confirm') as HTMLButtonElement;
		await fireEvent.input(r.getByTestId('account-unfreeze-motif'), { target: { value: 'm' } });
		expect(confirm.disabled).toBe(true);
		await fireEvent.click(r.getByTestId('account-unfreeze-full-remove'));
		await fireEvent.input(r.getByTestId('account-unfreeze-motif'), { target: { value: '   ' } });
		expect(confirm.disabled).toBe(true);
		await fireEvent.click(confirm);
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it('recul hors limites : phrase et confirmation désactivée (mutation : recul à la borne courante envoyé)', async () => {
		const onConfirm = vi.fn();
		const r = lever(gele, onConfirm);
		await fireEvent.click(r.getByTestId('account-unfreeze-amounts-move-back'));
		await fireEvent.input(r.getByTestId('account-unfreeze-motif'), { target: { value: 'm' } });
		const confirm = r.getByTestId('account-unfreeze-confirm') as HTMLButtonElement;
		const date = r.getByTestId('account-unfreeze-amounts-date');
		await fireEvent.input(date, { target: { value: '2026-03-31' } }); // la borne courante
		expect(r.getByTestId('account-unfreeze-amounts-out-of-range')).toBeTruthy();
		expect(confirm.disabled).toBe(true);
		await fireEvent.click(confirm);
		expect(onConfirm).not.toHaveBeenCalled();
		await fireEvent.input(date, { target: { value: '2026-03-30' } }); // la limite, incluse
		expect(r.queryByTestId('account-unfreeze-amounts-out-of-range')).toBeNull();
		expect(confirm.disabled).toBe(false);
	});

	it('seules les bornes posées sont proposées (mutation : borne absente proposée)', () => {
		const r = lever(account({ frozenFullThrough: '2025-12-31' }));
		expect(r.getByTestId('account-unfreeze-full-remove')).toBeTruthy();
		expect(r.queryByTestId('account-unfreeze-amounts-remove')).toBeNull();
	});

	it('le refus du serveur s’affiche (mutation : erreur muette)', () => {
		const r = lever(gele, vi.fn(), 'Transition d’état interdite');
		expect(r.getByTestId('account-unfreeze-error').textContent).toContain('interdite');
	});
});
