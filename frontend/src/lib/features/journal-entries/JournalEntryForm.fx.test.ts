// Story 37-3b (AC-2) — le formulaire d'écriture en société multi-devises : ligne
// en devise (cours proposé, CHF dérivé, corps envoyé), bouton d'écart (une ligne
// ajoutée, aucun appel réseau), une devise par écriture (R7), refus du serveur
// sur la bonne ligne (rang du corps sans lignes vides), « Garder mon cours ».

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen, waitFor } from '@testing-library/svelte';

const { createMock, updateMock, toastError } = vi.hoisted(() => ({
	createMock: vi.fn(),
	updateMock: vi.fn(),
	toastError: vi.fn()
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m: string, k: string) => String(args?.[k] ?? ''))
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m: string, k: string) => String(args?.[k] ?? ''))
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: createMock,
	updateJournalEntry: updateMock
}));
vi.mock('svelte-sonner', () => ({
	toast: { error: toastError, success: vi.fn() }
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));
const beforeNav = vi.hoisted(() => [] as Array<(n: unknown) => void>);
vi.mock('$app/navigation', () => ({
	goto: vi.fn(),
	beforeNavigate: (cb: (n: unknown) => void) => beforeNav.push(cb)
}));
vi.mock('$lib/shared/utils/local-date', () => ({ todayLocal: () => '2026-03-15' }));

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { createRateLookupCache } from './rate-lookup';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

function account(id: number, number: string, extra: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...extra
	};
}

const CHF = account(1, '1000');
const USD = account(10, '1022', { currency: 'USD' });
const EUR = account(12, '1021', { currency: 'EUR' });
const GAIN = account(31, '6840', { accountType: 'Revenue' });
const LOSS = account(32, '6940', { accountType: 'Expense' });
const ACCOUNTS = [CHF, USD, EUR, GAIN, LOSS];

let lookup: ReturnType<typeof vi.fn>;
/** Le cours que rend le `lookup` du dernier cache créé (attendu au champ). */
let proposedRate = '0.8846';
function cache(rate = '0.8846', source = 'afc') {
	proposedRate = rate;
	lookup = vi.fn(async (currency: string, date: string) => ({
		currency,
		kind: 'month',
		rateDate: date,
		effectiveRate: rate,
		source,
		publishedRate: null,
		publishedUnit: null,
		sourceDate: null
	}));
	return createRateLookupCache({
		lookup: lookup as unknown as Parameters<typeof createRateLookupCache>[0]['lookup'],
		fetch: vi.fn(),
		canFetch: () => true,
		today: () => '2026-03-15'
	});
}

async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

function optionsOf(index: number): string[] {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	void fireEvent.focus(input);
	return screen.queryAllByRole('option').map((o) => o.textContent ?? '');
}

function mount(rateLookup = cache()) {
	return render(JournalEntryForm, {
		props: {
			accounts: ACCOUNTS,
			accountsLoadError: false,
			onRetryAccounts: () => {},
			multiCurrency: true,
			companyFx: { fxGainAccountId: 31, fxLossAccountId: 32 },
			rateLookup,
			onSuccess: vi.fn(),
			onCancel: vi.fn()
		}
	});
}

const tick = () => new Promise((r) => setTimeout(r, 0));
/** La valeur d'un champ désigné par son `data-testid`. */
const val = (id: string) => (screen.getByTestId(id) as HTMLInputElement).value;

/** Ligne 0 : USD 100 au débit (cours proposé par le cache, `proposedRate`) ; ligne 1 : CHF au crédit. */
async function usdLine(credit: string) {
	await fireEvent.input(document.getElementById('entry-description')!, {
		target: { value: 'Écriture USD' }
	});
	await pick(0, '1022');
	await waitFor(() => expect(val('journal-entry-line-fx-rate-0')).toBe(proposedRate));
	await fireEvent.input(screen.getByTestId('journal-entry-line-fx-debit-0'), { target: { value: '100' } });
	await pick(1, '1000');
	const montants = screen.getAllByPlaceholderText('0.00');
	await fireEvent.input(montants[montants.length - 1], { target: { value: credit } });
}

/** L'écriture USD relue, au cours 0.95 alors que la société tient 0.8846. */
function mountEdit(rateLookup: ReturnType<typeof cache>) {
	return render(JournalEntryForm, {
		props: {
			accounts: ACCOUNTS,
			accountsLoadError: false,
			onRetryAccounts: () => {},
			multiCurrency: true,
			companyFx: { fxGainAccountId: 31, fxLossAccountId: 32 },
			rateLookup,
			initialEntry: {
				id: 42,
				companyId: 1,
				fiscalYearId: 7,
				entryNumber: 3,
				entryDate: '2026-03-10',
				journal: 'OD',
				description: 'Écriture USD relue',
				version: 1,
				reversesEntryId: null,
				lines: [
					{
						id: 1,
						accountId: 10,
						lineOrder: 1,
						debit: '95.0000',
						credit: '0.0000',
						projectId: null,
						letteringKey: null,
						letteringCode: null,
						letteringOrigin: null,
						foreign: { currency: 'USD', amount: '100', rate: '0.95', rateSource: 'afc' }
					},
					{
						id: 2,
						accountId: 1,
						lineOrder: 2,
						debit: '0.0000',
						credit: '95.0000',
						projectId: null,
						letteringKey: null,
						letteringCode: null,
						letteringOrigin: null
					}
				],
				createdAt: '2026-03-10T10:00:00',
				updatedAt: '2026-03-10T10:00:00'
			} as never,
			entryFiscalYear: { startDate: '2026-01-01', endDate: '2026-12-31' },
			onSuccess: vi.fn(),
			onCancel: vi.fn()
		}
	});
}

describe('JournalEntryForm — multi-devises', () => {
	beforeEach(() => {
		createMock.mockReset();
		toastError.mockReset();
	});

	it('ligne USD : cours proposé AFC, CHF dérivé, corps avec la devise du compte et afc', async () => {
		mount();
		await usdLine('88.46');
		expect(val('journal-entry-line-fx-chf-0')).toBe('88.46');
		expect(screen.getByTestId('journal-entry-line-fx-indicator-0').textContent).toContain('AFC');
		createMock.mockResolvedValueOnce({});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(createMock).toHaveBeenCalledTimes(1);
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0]).toEqual({
			accountId: 10,
			debit: '88.46',
			credit: '0',
			projectId: null,
			foreign: { currency: 'USD', amount: '100', rate: '0.8846', rateSource: 'afc' }
		});
		expect(body.lines[1].foreign).toBeUndefined();
	});

	it('#1316 : les champs d’une ligne en devise portent son rang et son compte', async () => {
		mount();
		await pick(0, '1022');
		await pick(1, '1022');
		await waitFor(() => expect(val('journal-entry-line-fx-rate-1')).toBe('0.8846'));
		const nom = (id: string) => screen.getByTestId(id).getAttribute('aria-label');
		expect(nom('journal-entry-line-fx-rate-0')).toBe('Cours, ligne 1 (1022 Compte 1022)');
		expect(nom('journal-entry-line-fx-rate-1')).toBe('Cours, ligne 2 (1022 Compte 1022)');
		expect(nom('journal-entry-line-fx-chf-1')).toBe('Montant CHF, ligne 2 (1022 Compte 1022)');
	});

	it('cours saisi par la société (source manual) : proposé, indicateur « cours saisi », envoyé manual', async () => {
		mount(cache('0.88', 'manual'));
		await usdLine('88.00');
		expect(screen.getByTestId('journal-entry-line-fx-indicator-0').textContent).toContain('cours saisi');
		createMock.mockResolvedValueOnce({});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(createMock.mock.calls[0][0].lines[0].foreign.rateSource).toBe('manual');
	});

	/** Un cache dont le `lookup` de `month` reste en vol jusqu'à `release`. */
	function heldCache(month: string, rate: string) {
		let release = () => {};
		const wait = new Promise<void>((r) => (release = r));
		const answer = (currency: string, date: string, effectiveRate: string) => ({
			currency,
			kind: 'month',
			rateDate: date,
			effectiveRate,
			source: 'afc',
			publishedRate: null,
			publishedUnit: null,
			sourceDate: null
		});
		proposedRate = '0.8846';
		const rateLookup = createRateLookupCache({
			lookup: vi.fn(async (currency: string, date: string) => {
				if (!date.startsWith(month)) return answer(currency, date, '0.8846');
				await wait;
				return answer(currency, date, rate);
			}) as unknown as Parameters<typeof createRateLookupCache>[0]['lookup'],
			fetch: vi.fn(),
			canFetch: () => true,
			today: () => '2026-03-15'
		});
		return { rateLookup, release: () => release() };
	}

	it('#1314 : le cours reçu pendant l’envoi déséquilibre l’écriture → rien ne part, et l’écran le dit', async () => {
		const { rateLookup, release } = heldCache('2026-02', '0.9');
		mount(rateLookup);
		await usdLine('88.46');
		// Date changée, encore différée : l'envoi la prend tout de suite (`flush`) et attend le cours.
		await fireEvent.input(document.getElementById('entry-date')!, { target: { value: '2026-02-10' } });
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(createMock).not.toHaveBeenCalled();
		release();
		const refusal = await screen.findByTestId('journal-entry-form-refusal');
		expect(refusal.textContent).toContain('Écriture non enregistrée');
		expect(refusal.getAttribute('role')).toBe('alert');
		expect(toastError).toHaveBeenCalledTimes(1);
		expect(createMock).not.toHaveBeenCalled();
		expect(val('journal-entry-line-fx-chf-0')).toBe('90.00');
		// Rééquilibrée, l'écriture peut partir : le message s'efface.
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[montants.length - 1], { target: { value: '90' } });
		await waitFor(() => expect(screen.queryByTestId('journal-entry-form-refusal')).toBeNull());
	});

	/** Écriture USD équilibrée, envoyée pendant que le cours de sa nouvelle date est retenu. */
	async function sentWhileWaiting() {
		const held = heldCache('2026-02', '0.8846');
		const view = mount(held.rateLookup);
		await usdLine('88.46');
		await fireEvent.input(document.getElementById('entry-date')!, { target: { value: '2026-02-10' } });
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(createMock).not.toHaveBeenCalled();
		return { ...held, view };
	}

	it('relecture M3 : formulaire quitté pendant l’attente du cours → rien ne part ensuite', async () => {
		const { release, view } = await sentWhileWaiting();
		view.unmount();
		release();
		await tick();
		await tick();
		expect(createMock).not.toHaveBeenCalled();
		expect(toastError).not.toHaveBeenCalled();
	});

	it('relecture M2 : « Récupérer le mois » puis « Valider » → un seul envoi, aucun « non enregistrée »', async () => {
		const rateLookup = cache();
		mount(rateLookup);
		await usdLine('88.46');
		createMock.mockRejectedValueOnce({
			code: 'RATE_UNAVAILABLE',
			status: 409,
			message: 'serveur',
			details: { currency: 'USD', month: '2026-03-01' }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await screen.findByTestId('journal-entry-rate-unavailable');
		toastError.mockReset();
		createMock.mockResolvedValueOnce({});
		let release = () => {};
		vi.spyOn(rateLookup, 'refresh').mockReturnValue(
			new Promise((r) => {
				release = () =>
					r({ outcome: { kind: 'rate', rate: { rate: '0.8846', source: 'afc', month: '2026-03-01' } }, note: null });
			})
		);
		await fireEvent.click(screen.getByRole('button', { name: 'Récupérer le mois' }));
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		release();
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(2));
		await tick();
		expect(createMock).toHaveBeenCalledTimes(2);
		expect(toastError).not.toHaveBeenCalled();
		expect(screen.queryByTestId('journal-entry-form-refusal')).toBeNull();
	});

	it('#1324 : une date changée juste avant l’envoi part au cours de son mois (`flush`)', async () => {
		const { rateLookup, release } = heldCache('2026-02', '0.8846');
		mount(rateLookup);
		await usdLine('88.46');
		createMock.mockResolvedValueOnce({});
		await fireEvent.input(document.getElementById('entry-date')!, { target: { value: '2026-02-10' } });
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		// Sans `flush`, aucune recherche n'est en vol : l'écriture partirait ici, en « manual ».
		expect(createMock).not.toHaveBeenCalled();
		release();
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
		const body = createMock.mock.calls[0][0];
		expect(body.entryDate).toBe('2026-02-10');
		expect(body.lines[0].foreign.rateSource).toBe('afc');
	});

	it('#1314 : « Récupérer le mois » rend un autre cours, l’écriture n’est plus équilibrée → l’écran le dit', async () => {
		const rateLookup = cache();
		mount(rateLookup);
		await usdLine('88.46');
		createMock.mockRejectedValueOnce({
			code: 'RATE_UNAVAILABLE',
			status: 409,
			message: 'serveur',
			details: { currency: 'USD', month: '2026-03-01' }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await screen.findByTestId('journal-entry-rate-unavailable');
		toastError.mockReset();
		vi.spyOn(rateLookup, 'refresh').mockResolvedValue({
			outcome: { kind: 'rate', rate: { rate: '0.9', source: 'afc', month: '2026-03-01' } },
			note: null
		} as unknown as Awaited<ReturnType<typeof rateLookup.refresh>>);
		await fireEvent.click(screen.getByRole('button', { name: 'Récupérer le mois' }));
		await waitFor(() =>
			expect(screen.getByTestId('journal-entry-form-refusal').textContent).toContain('Écriture non enregistrée')
		);
		expect(toastError).toHaveBeenCalledTimes(1);
		expect(createMock).toHaveBeenCalledTimes(1);
	});

	it('bouton d’écart : un clic ajoute exactement une ligne, aucun appel réseau', async () => {
		mount();
		await usdLine('88.40');
		const before = screen.getAllByRole('textbox', { name: 'Compte' }).length;
		const calls = lookup.mock.calls.length;
		// Story 120-8 (#1321) — 0.06 CHF n'est pas un arrondi : l'avis le dit.
		expect(screen.getByTestId('journal-entry-fx-difference-note').textContent).toContain('pas un arrondi');
		await fireEvent.click(screen.getByTestId('journal-entry-add-fx-difference'));
		expect(screen.getAllByRole('textbox', { name: 'Compte' })).toHaveLength(before + 1);
		expect(createMock).not.toHaveBeenCalled();
		expect(lookup.mock.calls.length).toBe(calls);
		// La ligne ajoutée équilibre : gain 0.06 au crédit.
		expect((screen.getByRole('button', { name: 'Valider' }) as HTMLButtonElement).disabled).toBe(false);
	});

	it('R7 : avec une ligne USD, l’autre ligne n’offre pas de compte EUR ; le lien Conversion apparaît', async () => {
		mount();
		await pick(0, '1022');
		const opts = optionsOf(1);
		expect(opts.some((o) => o.includes('1021'))).toBe(false);
		expect(opts.some((o) => o.includes('1000'))).toBe(true);
		expect(screen.getByTestId('journal-entry-conversion-link')).toBeTruthy();
	});

	it('refus sur la ligne fautive, une ligne vide précédant (rang du corps envoyé)', async () => {
		mount();
		// Ligne 0 laissée vide ; ligne 1 : USD ; ligne 2 : CHF.
		await fireEvent.input(document.getElementById('entry-description')!, {
			target: { value: 'Écriture USD' }
		});
		await fireEvent.click(screen.getByRole('button', { name: '+ Ajouter une ligne' }));
		await pick(1, '1022');
		await waitFor(() => expect(val('journal-entry-line-fx-rate-1')).toBe('0.8846'));
		await fireEvent.input(screen.getByTestId('journal-entry-line-fx-debit-1'), { target: { value: '100' } });
		await pick(2, '1000');
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[montants.length - 1], { target: { value: '88.46' } });
		createMock.mockRejectedValueOnce({
			code: 'FX_CURRENCY_MISMATCH',
			status: 400,
			message: 'serveur',
			details: { line: 1, expected: 'EUR', provided: 'USD' }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		// Le corps omet la ligne vide : son rang 1 est la ligne 1 du formulaire.
		expect(createMock.mock.calls[0][0].lines).toHaveLength(2);
		expect(screen.getByTestId('journal-entry-line-refusal-1').textContent).toContain('Rechargez la page');
		expect(screen.queryByTestId('journal-entry-line-refusal-0')).toBeNull();
	});

	it('FX_RATE_NOT_AFC à expectedRate null : seule « Garder mon cours » ; la ligne repart manual', async () => {
		mount();
		await usdLine('88.46');
		createMock.mockRejectedValueOnce({
			code: 'FX_RATE_NOT_AFC',
			status: 400,
			message: 'serveur',
			details: { line: 1, expectedRate: null }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(screen.queryByTestId('journal-entry-line-take-expected-0')).toBeNull();
		await fireEvent.click(screen.getByTestId('journal-entry-line-keep-rate-0'));
		createMock.mockResolvedValueOnce({});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(createMock.mock.calls[1][0].lines[0].foreign.rateSource).toBe('manual');
		expect(createMock.mock.calls[1][0].lines[0].debit).toBe('88.46');
	});

	it('FX_RATE_NOT_AFC avec cours attendu : « Reprendre le cours attendu » passe la ligne en afc', async () => {
		mount();
		await usdLine('88.46');
		createMock.mockRejectedValueOnce({
			code: 'FX_RATE_NOT_AFC',
			status: 400,
			message: 'serveur',
			details: { line: 1, expectedRate: '0.885' }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		await fireEvent.click(screen.getByTestId('journal-entry-line-take-expected-0'));
		expect(val('journal-entry-line-fx-chf-0')).toBe('88.50');
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[montants.length - 1], { target: { value: '88.50' } });
		createMock.mockResolvedValueOnce({});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(createMock.mock.calls[1][0].lines[0].foreign).toMatchObject({ rate: '0.885', rateSource: 'afc' });
	});

	it('MULTI_CURRENCY_DISABLED (exercice mono-devise) : message traduit, saisie conservée', async () => {
		mount();
		await usdLine('88.46');
		createMock.mockRejectedValueOnce({
			code: 'MULTI_CURRENCY_DISABLED',
			status: 409,
			message: 'serveur',
			details: { fiscalYearId: 3 }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(screen.getByTestId('journal-entry-form-refusal').textContent).toContain('mono-devise');
		expect(val('journal-entry-line-fx-debit-0')).toBe('100');
	});
});

describe('JournalEntryForm — société mono-devise (NFR-37-3b-1, revue de code P2)', () => {
	it('aucun compte en devise offert, aucun champ de devise, aucun lookup', async () => {
		const lk = cache();
		render(JournalEntryForm, {
			props: {
				accounts: ACCOUNTS,
				accountsLoadError: false,
				onRetryAccounts: () => {},
				multiCurrency: false,
				companyFx: null,
				rateLookup: lk,
				onSuccess: vi.fn(),
				onCancel: vi.fn()
			}
		});
		const options = optionsOf(0);
		expect(options.some((o) => o.includes('1000'))).toBe(true);
		expect(options.some((o) => o.includes('1022') || o.includes('1021'))).toBe(false);
		await pick(0, '1000');
		expect(screen.queryByTestId('journal-entry-line-fx-rate-0')).toBeNull();
		expect(screen.queryByTestId('journal-entry-line-fx-debit-0')).toBeNull();
		expect(lookup).not.toHaveBeenCalled();
	});
});

describe('JournalEntryForm — édition, même compte repris (37-3b-CR-P2-4)', () => {
	it('reprendre le compte d’une ligne relue ne change ni cours, ni CHF, ni provenance, sans lookup', async () => {
		updateMock.mockReset();
		const lk = cache('0.8846', 'afc');
		mountEdit(lk);
		expect(val('journal-entry-line-fx-rate-0')).toBe('0.95');
		// Le même compte repris dans la liste (frappe, puis choix).
		const input = screen.getAllByRole('textbox', { name: 'Compte' })[0];
		await fireEvent.focus(input);
		await fireEvent.input(input, { target: { value: '1022' } });
		const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes('1022'));
		expect(option).toBeTruthy();
		await fireEvent.mouseDown(option!);
		await fireEvent.blur(input);
		await tick();
		expect(val('journal-entry-line-fx-rate-0')).toBe('0.95');
		expect(Number(val('journal-entry-line-fx-chf-0'))).toBe(95);
		expect(lookup).not.toHaveBeenCalled();
		updateMock.mockResolvedValueOnce({});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await tick();
		expect(updateMock).toHaveBeenCalledTimes(1);
		const body = updateMock.mock.calls[0][1];
		// La provenance relue (`afc`, cours 0.95 ≠ cours actuel 0.8846) est gardée.
		expect(body.lines[0].foreign).toEqual({ currency: 'USD', amount: '100', rate: '0.95', rateSource: 'afc' });
		expect(Number(body.lines[0].debit)).toBe(95);
	});

	it('#1324 : en édition, le cours lu pour une ligne ajoutée ne remplace pas celui d’une ligne relue', async () => {
		mountEdit(cache());
		await fireEvent.click(screen.getByRole('button', { name: '+ Ajouter une ligne' }));
		await pick(2, '1022');
		await waitFor(() => expect(val('journal-entry-line-fx-rate-2')).toBe('0.8846'));
		expect(val('journal-entry-line-fx-rate-0')).toBe('0.95');
		expect(Number(val('journal-entry-line-fx-chf-0'))).toBe(95);
	});

	it('#1324 : retirer une ligne au-dessus déplace le message de refus avec sa ligne', async () => {
		mount();
		await fireEvent.click(screen.getByRole('button', { name: '+ Ajouter une ligne' }));
		await fireEvent.input(document.getElementById('entry-description')!, { target: { value: 'Écriture USD' } });
		await pick(1, '1022');
		await waitFor(() => expect(val('journal-entry-line-fx-rate-1')).toBe('0.8846'));
		await fireEvent.input(screen.getByTestId('journal-entry-line-fx-debit-1'), { target: { value: '100' } });
		await pick(2, '1000');
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[montants.length - 1], { target: { value: '88.46' } });
		createMock.mockRejectedValueOnce({
			code: 'FX_CURRENCY_MISMATCH',
			status: 400,
			message: 'serveur',
			details: { line: 1, expected: 'EUR', provided: 'USD' }
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await screen.findByTestId('journal-entry-line-refusal-1');
		await fireEvent.click(screen.getAllByRole('button', { name: 'Retirer cette ligne' })[0]);
		expect(screen.getByTestId('journal-entry-line-refusal-0').textContent).toContain('Rechargez la page');
		expect(screen.queryByTestId('journal-entry-line-refusal-1')).toBeNull();
	});

	it('relecture L3 : en modification, un CHF dont aucun cours ne se déduit est une saisie', async () => {
		beforeNav.length = 0;
		authState.login({ userId: '1', username: 'c', role: 'Comptable', expiresIn: 3600 });
		resetUnsavedChangesForTests();
		mountEdit(cache());
		const leave = () => {
			const cancel = vi.fn();
			for (const cb of beforeNav) cb({ type: 'link', to: { url: new URL('/accounts', location.origin) }, cancel });
			return cancel.mock.calls.length > 0;
		};
		expect(leave()).toBe(false);
		await fireEvent.input(screen.getByTestId('journal-entry-line-fx-chf-0'), { target: { value: '99999999999999' } });
		expect(val('journal-entry-line-fx-rate-0')).toBe('0.95');
		expect(leave()).toBe(true);
	});
});
