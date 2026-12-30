// Story 26-1 (#620, #621), AC12 — tests Vitest du formulaire de profil CSV :
// le réglage du sens des débits (mode séparé seulement) et le plafond des
// lignes à ignorer.
//
// Pattern : mock de `bank-profile.api` + render via `@testing-library/svelte`
// (patron `reconciliation/TransactionSplitModal.test.ts`). Mocks définis AVANT
// l'import du composant (hoisting Vitest).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('./bank-profile.api', () => ({
	createBankProfile: vi.fn(),
	updateBankProfile: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import * as api from './bank-profile.api';
import BankProfileForm from './BankProfileForm.svelte';
import type { BankProfile } from './bank-profile.types';

const mockApi = vi.mocked(api);

function existingProfile(overrides: Partial<BankProfile> = {}): BankProfile {
	return {
		id: 3,
		bankName: 'UBS',
		filenamePattern: null,
		columnMapping: { date: 2, debit_credit_split: [5, 6], reference: 9, details: 10 },
		dateFormat: '%Y-%m-%d',
		decimalSeparator: '.',
		fieldSeparator: ';',
		encoding: null,
		headerRowCount: 9,
		debitSign: 'negative',
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	};
}

async function submit(container: HTMLElement): Promise<void> {
	const form = container.querySelector('[data-testid="bank-import-profile-form"]');
	expect(form).not.toBeNull();
	await fireEvent.submit(form as HTMLFormElement);
}

function radio(container: HTMLElement, testid: string): HTMLInputElement {
	const el = container.querySelector(`[data-testid="${testid}"]`);
	expect(el, testid).not.toBeNull();
	return el as HTMLInputElement;
}

describe('BankProfileForm — sens des débits (Story 26-1)', () => {
	beforeEach(() => {
		mockApi.createBankProfile.mockReset();
		mockApi.updateBankProfile.mockReset();
		mockApi.createBankProfile.mockResolvedValue(existingProfile());
		mockApi.updateBankProfile.mockResolvedValue(existingProfile());
	});
	afterEach(() => cleanup());

	it('(a) mode séparé + « signe moins » → la requête porte debitSign negative', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		await fireEvent.input(container.querySelector('[data-testid="bank-name-input"]')!, {
			target: { value: 'UBS' },
		});
		await fireEvent.click(container.querySelector('[data-testid="use-debit-credit-split"]')!);
		await fireEvent.click(radio(container, 'debit-sign-negative'));
		await submit(container);
		expect(mockApi.createBankProfile).toHaveBeenCalledTimes(1);
		const req = mockApi.createBankProfile.mock.calls[0][0];
		expect(req.debitSign).toBe('negative');
		expect(req.columnMapping.debit_credit_split).toBeDefined();
		expect(req.columnMapping.amount).toBeUndefined();
	});

	it('(b) colonne unique → debitSign positive, même après avoir choisi « signe moins » puis décoché', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		const split = container.querySelector('[data-testid="use-debit-credit-split"]')!;
		// Groupe absent en colonne unique.
		expect(container.querySelector('[data-testid="debit-sign-negative"]')).toBeNull();
		await fireEvent.click(split);
		await fireEvent.click(radio(container, 'debit-sign-negative'));
		await fireEvent.click(split);
		expect(container.querySelector('[data-testid="debit-sign-negative"]')).toBeNull();
		await submit(container);
		const req = mockApi.createBankProfile.mock.calls[0][0];
		expect(req.debitSign).toBe('positive');
		expect(req.columnMapping.amount).toBeDefined();
	});

	it('(c) un profil existant negative s’ouvre avec le bon bouton coché', () => {
		const { container } = render(BankProfileForm, { props: { existing: existingProfile() } });
		expect(radio(container, 'debit-sign-negative').checked).toBe(true);
		expect(radio(container, 'debit-sign-positive').checked).toBe(false);
	});

	it('(d) le champ des lignes à ignorer porte max="20"', () => {
		const { container } = render(BankProfileForm, { props: {} });
		const input = container.querySelector('[data-testid="header-row-count-input"]');
		expect(input?.getAttribute('max')).toBe('20');
		expect(input?.getAttribute('min')).toBe('0');
	});

	it('(e) « signe moins », décocher, recocher → le choix est gardé', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		const split = container.querySelector('[data-testid="use-debit-credit-split"]')!;
		await fireEvent.click(split);
		await fireEvent.click(radio(container, 'debit-sign-negative'));
		await fireEvent.click(split);
		await fireEvent.click(split);
		expect(radio(container, 'debit-sign-negative').checked).toBe(true);
		await submit(container);
		expect(mockApi.createBankProfile.mock.calls[0][0].debitSign).toBe('negative');
	});

	it('un profil existant sans signe s’ouvre sur « sans signe » et le renvoie au PUT', async () => {
		const { container } = render(BankProfileForm, {
			props: { existing: existingProfile({ debitSign: 'positive' }) },
		});
		expect(radio(container, 'debit-sign-positive').checked).toBe(true);
		await submit(container);
		expect(mockApi.updateBankProfile).toHaveBeenCalledWith(
			3,
			expect.objectContaining({ debitSign: 'positive', headerRowCount: 9 }),
		);
	});
});

// Story 27-2 (#624), AC8 et AC8-bis — la colonne Devise, et les clés que le
// formulaire ne montre pas (aujourd'hui `counterparty`, réglable par l'API).
describe('BankProfileForm — colonne Devise et clés non montrées (Story 27-2)', () => {
	beforeEach(() => {
		mockApi.createBankProfile.mockReset();
		mockApi.updateBankProfile.mockReset();
		mockApi.createBankProfile.mockResolvedValue(existingProfile());
		mockApi.updateBankProfile.mockResolvedValue(existingProfile());
	});
	afterEach(() => cleanup());

	function currencyInput(container: HTMLElement): HTMLInputElement {
		const el = container.querySelector('[data-testid="col-currency-input"]');
		expect(el).not.toBeNull();
		return el as HTMLInputElement;
	}

	async function setCurrency(container: HTMLElement, value: string): Promise<void> {
		await fireEvent.input(currencyInput(container), { target: { value } });
	}

	function splitToggle(container: HTMLElement): Element {
		return container.querySelector('[data-testid="use-debit-credit-split"]')!;
	}

	it('(v1) devise 4 en mode séparé → columnMapping.currency === 4', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		await fireEvent.click(splitToggle(container));
		await setCurrency(container, '4');
		await submit(container);
		const req = mockApi.createBankProfile.mock.calls[0][0];
		expect(req.columnMapping.debit_credit_split).toBeDefined();
		expect(req.columnMapping.currency).toBe(4);
	});

	it('(v2) devise 4 en colonne unique → columnMapping.currency === 4', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		await setCurrency(container, '4');
		await submit(container);
		const req = mockApi.createBankProfile.mock.calls[0][0];
		expect(req.columnMapping.amount).toBeDefined();
		expect(req.columnMapping.currency).toBe(4);
	});

	it('(v3) champ vidé → currency undefined, absent du JSON envoyé', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		await setCurrency(container, '4');
		await setCurrency(container, '');
		await submit(container);
		const req = mockApi.createBankProfile.mock.calls[0][0];
		expect(req.columnMapping.currency).toBeUndefined();
		expect(JSON.stringify(req)).not.toContain('"currency"');
	});

	it('(v4) profil existant currency 4 → le champ s’ouvre à 4 et le PUT le renvoie', async () => {
		const existing = existingProfile({
			columnMapping: { date: 2, debit_credit_split: [5, 6], reference: 9, details: 10, currency: 4 },
		});
		const { container } = render(BankProfileForm, { props: { existing } });
		expect(currencyInput(container).value).toBe('4');
		await submit(container);
		expect(mockApi.updateBankProfile.mock.calls[0][1].columnMapping.currency).toBe(4);
	});

	it('la colonne État (#2372) : relue, renvoyée, et omise une fois vidée', async () => {
		const existing = existingProfile({
			columnMapping: { date: 2, debit_credit_split: [5, 6], details: 10, state: 8 },
		});
		const { container } = render(BankProfileForm, { props: { existing } });
		const input = container.querySelector('[data-testid="col-state-input"]') as HTMLInputElement;
		expect(input.value).toBe('8');
		await submit(container);
		expect(mockApi.updateBankProfile.mock.calls[0][1].columnMapping.state).toBe(8);
		await fireEvent.input(input, { target: { value: '' } });
		await submit(container);
		expect(JSON.stringify(mockApi.updateBankProfile.mock.calls[1][1])).not.toContain('"state"');
	});

	it('(v5) profil existant sans devise → champ vide', () => {
		const { container } = render(BankProfileForm, { props: { existing: existingProfile() } });
		expect(currencyInput(container).value).toBe('');
	});

	it('(v6) counterparty posé par l’API, enregistré sans y toucher, dans les deux modes → gardé', async () => {
		for (const mapping of [
			{ date: 2, debit_credit_split: [5, 6] as [number, number], counterparty: 3 },
			{ date: 2, amount: 1, counterparty: 3 },
		]) {
			mockApi.updateBankProfile.mockClear();
			const { container, unmount } = render(BankProfileForm, {
				props: { existing: existingProfile({ columnMapping: mapping }) },
			});
			await submit(container);
			const req = mockApi.updateBankProfile.mock.calls[0][1];
			expect(req.columnMapping.counterparty, JSON.stringify(mapping)).toBe(3);
			unmount();
		}
	});

	it('(v7) colonne unique → mode séparé : debit_credit_split et counterparty, plus d’amount', async () => {
		const existing = existingProfile({
			debitSign: 'positive',
			columnMapping: { date: 2, amount: 1, counterparty: 3 },
		});
		const { container } = render(BankProfileForm, { props: { existing } });
		await fireEvent.click(splitToggle(container));
		await submit(container);
		const req = mockApi.updateBankProfile.mock.calls[0][1];
		expect(req.columnMapping.debit_credit_split).toBeDefined();
		expect(req.columnMapping.counterparty).toBe(3);
		expect(req.columnMapping.amount).toBeUndefined();
		expect(JSON.stringify(req)).not.toContain('"amount"');
	});

	it('(v8) mode séparé → colonne unique : amount et counterparty, plus de debit_credit_split', async () => {
		const existing = existingProfile({
			columnMapping: { date: 2, debit_credit_split: [5, 6], counterparty: 3 },
		});
		const { container } = render(BankProfileForm, { props: { existing } });
		await fireEvent.click(splitToggle(container));
		await submit(container);
		const req = mockApi.updateBankProfile.mock.calls[0][1];
		expect(req.columnMapping.amount).toBeDefined();
		expect(req.columnMapping.counterparty).toBe(3);
		expect(JSON.stringify(req)).not.toContain('debit_credit_split');
	});

	it('(v10) le champ Devise est nommé par son libellé et décrit par son aide', () => {
		const { container } = render(BankProfileForm, { props: {} });
		const input = currencyInput(container);
		const label = container.querySelector(`label[for="${input.id}"]`);
		expect(label?.textContent).toContain('devise (facultative)');
		const helpId = input.getAttribute('aria-describedby');
		expect(helpId).toBeTruthy();
		const help = container.querySelector(`#${helpId}`);
		expect(help?.textContent).toContain('francs suisses (CHF)');
	});

	it('(v9) création → la requête ne porte que les clés du formulaire', async () => {
		const { container } = render(BankProfileForm, { props: {} });
		await submit(container);
		const req = mockApi.createBankProfile.mock.calls[0][0];
		const sent = Object.keys(JSON.parse(JSON.stringify(req.columnMapping))).sort();
		expect(sent).toEqual(['amount', 'date']);
	});
});

// Story 71-2b (#1339) — les champs texte du profil ne coupent plus en silence ; le serveur refuse
// explicitement (`BankCsvProfileValidation`).
describe('BankProfileForm — champs sans maxlength (Story 71-2b, #1339)', () => {
	afterEach(() => {
		cleanup();
	});

	it.each(['bank-name-input', 'filename-pattern-input', 'date-format-input'])(
		'%s : l’attribut maxlength est absent',
		(testid) => {
			const { container } = render(BankProfileForm, { props: {} });
			const champ = container.querySelector(`[data-testid="${testid}"]`);
			expect(champ, testid).not.toBeNull();
			expect((champ as HTMLElement).hasAttribute('maxlength')).toBe(false);
		},
	);
});

// Story 111-10 (#2199) — champs numériques obligatoires vidés : refus à l'écran, avis générique sous
// chaque champ fautif (motif de la 111-6). `fireEvent.submit` prouve le code de Kesh, non la bulle native.
describe('BankProfileForm — champs entiers vidés (Story 111-10, #2199)', () => {
	beforeEach(() => {
		mockApi.createBankProfile.mockReset();
		mockApi.updateBankProfile.mockReset();
		mockApi.createBankProfile.mockResolvedValue(existingProfile());
		mockApi.updateBankProfile.mockResolvedValue(existingProfile());
	});
	afterEach(() => cleanup());

	function el(container: HTMLElement, testid: string): HTMLElement | null {
		return container.querySelector(`[data-testid="${testid}"]`);
	}
	async function vider(container: HTMLElement, testid: string) {
		await fireEvent.input(el(container, testid)!, { target: { value: '' } });
	}
	async function monter(split = false) {
		const r = render(BankProfileForm, { props: {} });
		await fireEvent.input(el(r.container, 'bank-name-input')!, { target: { value: 'UBS' } });
		if (split) await fireEvent.click(el(r.container, 'use-debit-credit-split')!);
		return r;
	}
	function invalides(container: HTMLElement): string[] {
		return Array.from(container.querySelectorAll('[aria-invalid="true"]')).map(
			(n) => n.getAttribute('data-testid') ?? '',
		);
	}

	// M5 (headerRowCount brut), M5b (error posé en permanence dans aria-describedby)
	it('(f) lignes à ignorer vidées : avis, aria-invalid, aide conservée', async () => {
		const { container } = await monter();
		await vider(container, 'header-row-count-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		const avis = el(container, 'header-row-count-error')!;
		expect(avis.id).toBe('header-row-count-error');
		expect(avis.closest('label')).toBeNull();
		const champ = el(container, 'header-row-count-input')!;
		expect(champ.getAttribute('aria-invalid')).toBe('true');
		expect(champ.getAttribute('aria-describedby')).toBe(
			'header-row-count-help header-row-count-error',
		);
	});

	// M12 (aria-invalid sur tous les champs), M5b
	it("(f') seul le champ fautif est signalé, l'aide seule hors erreur", async () => {
		const { container } = await monter();
		expect(el(container, 'header-row-count-input')!.getAttribute('aria-describedby')).toBe(
			'header-row-count-help',
		);
		expect(el(container, 'col-date-input')!.hasAttribute('aria-describedby')).toBe(false);
		expect(el(container, 'col-amount-input')!.hasAttribute('aria-describedby')).toBe(false);
		await vider(container, 'col-date-input');
		await submit(container);
		expect(invalides(container)).toEqual(['col-date-input']);
		expect(container.querySelectorAll('[role="alert"]').length).toBe(1);
		expect(el(container, 'col-date-error')).not.toBeNull();
		expect(el(container, 'col-date-input')!.getAttribute('aria-describedby')).toBe('col-date-error');
		expect(el(container, 'header-row-count-input')!.getAttribute('aria-describedby')).toBe(
			'header-row-count-help',
		);
	});

	it('(f-mod) modification : date vidée, updateBankProfile non appelé', async () => {
		const { container } = render(BankProfileForm, { props: { existing: existingProfile() } });
		await vider(container, 'col-date-input');
		await submit(container);
		expect(mockApi.updateBankProfile).not.toHaveBeenCalled();
		expect(el(container, 'col-date-error')).not.toBeNull();
	});

	// M13 (oninput de la date retiré)
	it("(f'') la saisie dans la date retire son avis", async () => {
		const { container } = await monter();
		await vider(container, 'col-date-input');
		await submit(container);
		await fireEvent.input(el(container, 'col-date-input')!, { target: { value: '2' } });
		expect(el(container, 'col-date-error')).toBeNull();
	});

	// M13b (oninput retiré de l'un des quatre autres champs)
	it.each([
		['header-row-count', false],
		['col-date', false],
		['col-amount', false],
		['col-debit', true],
		['col-credit', true],
	])('(f-each) %s : la saisie retire avis et aria-invalid', async (base, split) => {
		const { container } = await monter(split);
		await vider(container, `${base}-input`);
		await submit(container);
		expect(el(container, `${base}-error`)).not.toBeNull();
		await fireEvent.input(el(container, `${base}-input`)!, { target: { value: '3' } });
		expect(el(container, `${base}-error`)).toBeNull();
		expect(el(container, `${base}-input`)!.hasAttribute('aria-invalid')).toBe(false);
	});

	// M5 à M9 sous leur forme littérale (lecture brute, sans `integerOf`) : un `1.5` passerait.
	// Code seul : en navigateur la bulle native précède, `fireEvent.submit` ne la joue pas.
	it.each([
		['header-row-count', false],
		['col-date', false],
		['col-amount', false],
		['col-debit', true],
		['col-credit', true],
	])('(f-entier) %s : 1.5 refusé, avis sous le champ', async (base, split) => {
		const { container } = await monter(split);
		await fireEvent.input(el(container, `${base}-input`)!, { target: { value: '1.5' } });
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		expect(el(container, `${base}-error`)).not.toBeNull();
		expect(el(container, `${base}-input`)!.getAttribute('aria-invalid')).toBe('true');
	});

	// M6 (dateIdx brut)
	it('(g) date vidée : avis sous la date', async () => {
		const { container } = await monter();
		await vider(container, 'col-date-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		expect(el(container, 'col-date-input')!.parentElement!.contains(el(container, 'col-date-error'))).toBe(true);
	});

	// M7
	it('(h) colonne unique, montant vidé : avis', async () => {
		const { container } = await monter();
		await vider(container, 'col-amount-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		expect(el(container, 'col-amount-error')).not.toBeNull();
	});

	// M8
	it('(i-débit) mode séparé, débit vidé', async () => {
		const { container } = await monter(true);
		await vider(container, 'col-debit-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		expect(el(container, 'col-debit-error')).not.toBeNull();
	});

	// M9
	it('(i-crédit) mode séparé, crédit vidé', async () => {
		const { container } = await monter(true);
		await vider(container, 'col-credit-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		expect(el(container, 'col-credit-error')).not.toBeNull();
	});

	// M13c (oninput de la date vide tout l'état)
	it('(i-deux) date et crédit vidés : deux avis ; la saisie de la date ne retire que le sien', async () => {
		const { container } = await monter(true);
		await vider(container, 'col-date-input');
		await vider(container, 'col-credit-input');
		await submit(container);
		expect(el(container, 'col-date-error')).not.toBeNull();
		expect(el(container, 'col-credit-error')).not.toBeNull();
		expect(el(container, 'col-debit-input')!.hasAttribute('aria-invalid')).toBe(false);
		await fireEvent.input(el(container, 'col-date-input')!, { target: { value: '2' } });
		expect(el(container, 'col-date-error')).toBeNull();
		expect(el(container, 'col-credit-error')).not.toBeNull();
		expect(el(container, 'col-credit-input')!.getAttribute('aria-invalid')).toBe('true');
	});

	// M10 (montant contrôlé dans les deux modes)
	it("(i-séquence) un champ d'un mode non affiché n'est pas contrôlé", async () => {
		const { container } = await monter();
		await vider(container, 'col-amount-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		await fireEvent.click(el(container, 'use-debit-credit-split')!);
		await fireEvent.input(el(container, 'col-debit-input')!, { target: { value: '1' } });
		await fireEvent.input(el(container, 'col-credit-input')!, { target: { value: '2' } });
		await submit(container);
		expect(mockApi.createBankProfile).toHaveBeenCalledTimes(1);
		mockApi.createBankProfile.mockClear();
		await vider(container, 'col-debit-input');
		await submit(container);
		expect(mockApi.createBankProfile).not.toHaveBeenCalled();
		await fireEvent.click(el(container, 'use-debit-credit-split')!);
		await fireEvent.input(el(container, 'col-amount-input')!, { target: { value: '1' } });
		await submit(container);
		expect(mockApi.createBankProfile).toHaveBeenCalledTimes(1);
	});

	it('(j) colonnes facultatives vidées : l\'appel part, clés omises', async () => {
		const { container } = await monter();
		for (const t of ['col-reference-input', 'col-details-input', 'col-currency-input'])
			await vider(container, t);
		await submit(container);
		const m = mockApi.createBankProfile.mock.calls[0][0].columnMapping;
		expect(m.reference).toBeUndefined();
		expect(m.details).toBeUndefined();
		expect(m.currency).toBeUndefined();
	});

	// M11 (referenceIdx par integerOf)
	it("(j') colonne facultative non entière : le code ne la contrôle pas", async () => {
		const { container } = await monter();
		await fireEvent.input(el(container, 'col-reference-input')!, { target: { value: '1.5' } });
		await submit(container);
		expect(mockApi.createBankProfile.mock.calls[0][0].columnMapping.reference).toBe(1.5);
	});

	it('la colonne Frais (#2371) : relue, renvoyée, et omise une fois vidée', async () => {
		const existing = existingProfile({ columnMapping: { date: 3, amount: 5, details: 4, fee: 6 } });
		const { container } = render(BankProfileForm, { props: { existing } });
		expect((el(container, 'col-fee-input') as HTMLInputElement).value).toBe('6');
		await submit(container);
		expect(mockApi.updateBankProfile.mock.calls.at(-1)![1].columnMapping.fee).toBe(6);
		await vider(container, 'col-fee-input');
		await submit(container);
		const req = mockApi.updateBankProfile.mock.calls.at(-1)![1];
		expect(JSON.stringify(req)).not.toContain('"fee"');
	});

	it('la colonne Frais part aussi avec des colonnes débit et crédit', async () => {
		const existing = existingProfile({
			columnMapping: { date: 2, debit_credit_split: [5, 6], details: 10, fee: 7 },
		});
		const { container } = render(BankProfileForm, { props: { existing } });
		await submit(container);
		expect(mockApi.updateBankProfile.mock.calls.at(-1)![1].columnMapping).toEqual({
			date: 2,
			debit_credit_split: [5, 6],
			details: 10,
			fee: 7,
		});
	});

	it('(k) 0 est un index valide', async () => {
		const { container } = await monter();
		await fireEvent.input(el(container, 'col-date-input')!, { target: { value: '0' } });
		await submit(container);
		expect(mockApi.createBankProfile.mock.calls[0][0].columnMapping.date).toBe(0);
	});

	// M18 (aria-invalid dérivé de errorMessage)
	it('(p) refus du serveur : message général, aucun champ en aria-invalid', async () => {
		mockApi.createBankProfile.mockRejectedValueOnce({
			code: 'BANK_CSV_PROFILE_VALIDATION',
			status: 400,
			message: 'Profil refusé.',
		});
		const { container } = await monter();
		await submit(container);
		await new Promise((r) => setTimeout(r));
		expect(el(container, 'bank-import-profile-error')!.textContent).toContain('Profil refusé.');
		expect(invalides(container)).toEqual([]);
		for (const t of ['header-row-count', 'col-date', 'col-amount'])
			expect(el(container, `${t}-error`)).toBeNull();
	});
});
