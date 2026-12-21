// Story 67-1b (#401, D2, D32, AC 2) — le compte de produit des frais de rappel, aux réglages des
// rappels : sélecteur des comptes que le serveur accepte, clé absente quand on enregistre la
// grâce, refus du serveur affiché, et l'avertissement « niveau à frais sans compte ».
// Chaque test nomme la MUTATION qu'il attrape.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { DunningLevelResponse } from '$lib/features/dunning';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const m = vi.hoisted(() => ({
	list: vi.fn(),
	create: vi.fn(),
	update: vi.fn(),
	getSettings: vi.fn(),
	updateSettings: vi.fn(),
	accounts: vi.fn(),
}));
vi.mock('$lib/features/dunning', () => ({
	listDunningLevels: () => m.list(),
	createDunningLevel: (...a: unknown[]) => m.create(...a),
	updateDunningLevel: (...a: unknown[]) => m.update(...a),
	deleteDunningLevel: vi.fn(),
	getDunningSettings: () => m.getSettings(),
	updateDunningSettings: (...a: unknown[]) => m.updateSettings(...a),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (...a: unknown[]) => m.accounts(...a),
}));

import Page from './+page.svelte';

const niveau = (id: number, fee: string): DunningLevelResponse =>
	({ id, levelNumber: id, delayDays: 10, feeAmount: fee, version: 1 }) as DunningLevelResponse;

const compte = (id: number, over: Record<string, unknown> = {}) => ({
	id,
	companyId: 1,
	number: String(3800 + id),
	name: `Produit ${id}`,
	accountType: 'Revenue',
	parentId: null,
	active: true,
	role: null,
	postable: true,
	letterable: false,
	...over,
});

const settings = (feeIncomeAccountId: number | null) => ({
	gracePeriodDays: 5,
	feeIncomeAccountId,
	seededAt: null,
	version: 1,
});

beforeEach(() => {
	m.list.mockResolvedValue([niveau(1, '20.00'), niveau(2, '40.00')]);
	m.getSettings.mockResolvedValue(settings(null));
	m.accounts.mockResolvedValue([
		compte(1),
		compte(2, { accountType: 'Asset' }),
		compte(3, { active: false }),
		compte(4, { postable: false }),
		compte(5, { currency: 'EUR' }),
		compte(6, { role: 'Receivable' }),
	]);
	m.updateSettings.mockImplementation(async (req: { feeIncomeAccountId?: number | null }) => ({
		gracePeriodDays: 5,
		feeIncomeAccountId: req.feeIncomeAccountId ?? null,
		seededAt: null,
		version: 2,
	}));
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

const options = () =>
	[...document.querySelectorAll<HTMLOptionElement>('[data-testid="dunning-fee-account-select"] option')].map(
		(o) => o.value,
	);

describe('réglages des rappels — compte de produit des frais (67-1b)', () => {
	it('le sélecteur n’offre que les comptes de produit actifs, imputables, en CHF, hors créance', async () => {
		const r = render(Page);
		await r.findByTestId('dunning-fee-account-select');
		await waitFor(() => expect(options()).toEqual(['', '1']));
	});

	it('un compte désigné puis archivé se nomme « numéro nom — archivé », jamais `#id` (112-5b, #1925 ; mutation : fetchAccounts(false))', async () => {
		// Le serveur ne rend les archivés que sur demande (`includeArchived`).
		m.accounts.mockImplementation(async (includeArchived?: boolean) =>
			includeArchived ? [compte(1), compte(3, { active: false })] : [compte(1)],
		);
		m.getSettings.mockResolvedValue(settings(3));
		const r = render(Page);
		const select = (await r.findByTestId('dunning-fee-account-select')) as HTMLSelectElement;
		await waitFor(() => expect(select.textContent).toContain('3803 Produit 3 — archivé'));
		expect(select.textContent).not.toContain('#3');
	});

	it('enregistrer la grâce n’envoie pas la clé du compte (mutation : clé toujours envoyée)', async () => {
		m.getSettings.mockResolvedValue(settings(1));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('dunning-grace-save'));
		await waitFor(() => expect(m.updateSettings).toHaveBeenCalledTimes(1));
		expect('feeIncomeAccountId' in m.updateSettings.mock.calls[0][0]).toBe(false);
	});

	it('enregistrer le compte : la clé, la version, puis `null` pour l’effacer', async () => {
		const r = render(Page);
		const select = (await r.findByTestId('dunning-fee-account-select')) as HTMLSelectElement;
		await waitFor(() => expect(options()).toContain('1'));
		await fireEvent.change(select, { target: { value: '1' } });
		await fireEvent.click(r.getByTestId('dunning-fee-account-save'));
		await waitFor(() => expect(m.updateSettings).toHaveBeenCalledTimes(1));
		expect(m.updateSettings.mock.calls[0][0]).toEqual({
			gracePeriodDays: 5,
			feeIncomeAccountId: 1,
			version: 1,
		});
		await fireEvent.change(select, { target: { value: '' } });
		await fireEvent.click(r.getByTestId('dunning-fee-account-save'));
		await waitFor(() => expect(m.updateSettings).toHaveBeenCalledTimes(2));
		expect(m.updateSettings.mock.calls[1][0]).toEqual({
			gracePeriodDays: 5,
			feeIncomeAccountId: null,
			version: 2,
		});
	});

	it('refus DUNNING_FEE_ACCOUNT_INVALID : le message du serveur', async () => {
		const message = 'Ce compte ne peut pas recevoir les frais de rappel.';
		m.updateSettings.mockRejectedValue({ code: 'DUNNING_FEE_ACCOUNT_INVALID', message, status: 400 });
		const r = render(Page);
		const select = (await r.findByTestId('dunning-fee-account-select')) as HTMLSelectElement;
		await waitFor(() => expect(options()).toContain('1'));
		await fireEvent.change(select, { target: { value: '1' } });
		await fireEvent.click(r.getByTestId('dunning-fee-account-save'));
		expect((await r.findByTestId('dunning-fee-account-error')).textContent).toContain(message);
	});

	it('refus DUNNING_FEE_ACCOUNT_REQUIRED de l’effacement : message affiché, sélecteur revenu au compte enregistré (90-3, mutation : choix non remis)', async () => {
		const message = 'Des frais de rappel exigent un compte de produit des frais de rappel utilisable.';
		m.getSettings.mockResolvedValue(settings(1));
		m.updateSettings.mockRejectedValue({ code: 'DUNNING_FEE_ACCOUNT_REQUIRED', message, status: 400 });
		const r = render(Page);
		const select = (await r.findByTestId('dunning-fee-account-select')) as HTMLSelectElement;
		await waitFor(() => expect(options()).toContain('1'));
		await waitFor(() => expect(select.value).toBe('1'));
		await fireEvent.change(select, { target: { value: '' } });
		await fireEvent.click(r.getByTestId('dunning-fee-account-save'));
		expect((await r.findByTestId('dunning-fee-account-error')).textContent).toContain(message);
		await waitFor(() => expect(select.value).toBe('1'));
	});

	it('avertissement : niveau à frais, compte nul ; disparu après l’enregistrement d’un compte', async () => {
		const r = render(Page);
		expect(await r.findByTestId('dunning-fee-account-warning')).toBeTruthy();
		const select = r.getByTestId('dunning-fee-account-select') as HTMLSelectElement;
		await waitFor(() => expect(options()).toContain('1'));
		await fireEvent.change(select, { target: { value: '1' } });
		await fireEvent.click(r.getByTestId('dunning-fee-account-save'));
		await waitFor(() => expect(r.queryByTestId('dunning-fee-account-warning')).toBeNull());
	});

	it('aucun avertissement : compte désigné et admissible', async () => {
		m.getSettings.mockResolvedValue(settings(1));
		const r = render(Page);
		await r.findByTestId('dunning-fee-account-select');
		await waitFor(() => expect(options()).toContain('1'));
		expect(r.queryByTestId('dunning-fee-account-warning')).toBeNull();
	});

	it('aucun avertissement : tous les frais à zéro, ou aucun niveau', async () => {
		m.list.mockResolvedValue([niveau(1, '0.00')]);
		const r = render(Page);
		await r.findByTestId('dunning-fee-account-select');
		expect(r.queryByTestId('dunning-fee-account-warning')).toBeNull();
		cleanup();
		m.list.mockResolvedValue([]);
		const s = render(Page);
		await s.findByTestId('dunning-fee-account-select');
		expect(s.queryByTestId('dunning-fee-account-warning')).toBeNull();
	});

	it('compte désigné devenu inadmissible (inactif) : avertissement, compte nommé', async () => {
		m.getSettings.mockResolvedValue(settings(3));
		const r = render(Page);
		expect(await r.findByTestId('dunning-fee-account-warning')).toBeTruthy();
		await waitFor(() => expect(options()).toContain('3'));
	});

	it('un niveau qui reçoit des frais fait apparaître l’avertissement (mutation : avis lié au formulaire en cours)', async () => {
		m.list.mockResolvedValue([niveau(1, '0.00')]);
		m.update.mockResolvedValue(niveau(1, '15.00'));
		const r = render(Page);
		await r.findByTestId('dunning-fee-account-select');
		expect(r.queryByTestId('dunning-fee-account-warning')).toBeNull();
		// Le formulaire porte des frais : rien tant que rien n'est enregistré.
		await fireEvent.click((await r.findAllByText('Modifier'))[0]);
		await fireEvent.input(r.getByTestId('dunning-form-fee'), { target: { value: '15.00' } });
		expect(r.queryByTestId('dunning-fee-account-warning')).toBeNull();
		m.list.mockResolvedValue([niveau(1, '15.00')]);
		await fireEvent.click(r.getByTestId('dunning-form-submit'));
		expect(await r.findByTestId('dunning-fee-account-warning')).toBeTruthy();
	});
});
