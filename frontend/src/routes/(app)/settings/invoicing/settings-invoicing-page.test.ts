// Story 25-4-c3-a1 (#476) — tests Vitest de la page Administration → Facturation :
// le sélecteur du compte de différences d'arrondi.
//
// - ne propose que les comptes actifs, imputables, de charge ou de produit ;
// - garde visible le compte déjà choisi, même sorti du filtre (issue #271) ;
// - envoie `defaultRoundingAccountId` à l'enregistrement.
//
// Mocks hoistés avant l'import de la page ; `authState` est le vrai store.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import Big from 'big.js';
import { authState } from '$lib/app/stores/auth.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/environment', () => ({ browser: true }));
// Story 48-10 (M10b) : le mock interpole `{ $max }`, comme celui de
// `journal-entries-list-page.test.ts` — sans quoi un nombre de décimales faux resterait invisible.
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
}));

const getInvoiceSettingsMock = vi.fn<() => Promise<InvoiceSettingsResponse>>();
const updateInvoiceSettingsMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
	updateInvoiceSettings: (req: unknown) => updateInvoiceSettingsMock(req),
}));
const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
}));

// Story 15-6c (#474, AC8) : la page lit les comptes bancaires pour écarter des
// menus débiteurs et créanciers les comptes qui y sont liés. Par défaut, aucun
// compte bancaire : les tests existants gardent leur sens.
// Story 28-4b (#642, T-b10) : les arguments sont transmis au mock, pour que le
// test du second paramètre (`includeClosed`) les voie.
const listBankAccountsMock =
	vi.fn<(includeArchived?: boolean, includeClosed?: boolean) => Promise<Array<{ journalAccountId: number | null }>>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: (includeArchived?: boolean, includeClosed?: boolean) =>
		listBankAccountsMock(includeArchived, includeClosed),
}));

// Story 56-4 (AC-9) — l'icône « Grand livre » des comptes de TVA (exercice du jour) et la garde des
// modifications non enregistrées (`beforeNavigate` capturé).
const fy = vi.hoisted(() => ({ years: [] as unknown[] }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: async () => fy.years }));
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: async () => {},
}));

import Page from './+page.svelte';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

// Story 71-2a (#1196) — l'aperçu des trois formats montre l'année du jour de Zurich. À 00 h 30
// le 2027-01-01 à Zurich, l'UTC est encore en 2026 : un aperçu figé ou tiré de l'UTC échoue.
describe('Administration → Facturation — année de l’aperçu de numérotation (#1196)', () => {
	pinClock('2026-12-31T23:30:00Z');

	it('les trois aperçus montrent 2027, aucun 2026', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		const { findByTestId } = render(Page);
		for (const id of [
			'settings-format-preview',
			'settings-credit-note-format-preview',
			'settings-supplier-format-preview',
		]) {
			const p = await findByTestId(id);
			await waitFor(() => expect(p.textContent).toContain('2027'));
			expect(p.textContent, id).not.toContain('2026');
		}
	});
});

function account(
	id: number,
	number: string,
	accountType: AccountResponse['accountType'],
	overrides: Partial<AccountResponse> = {},
): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType,
		parentId: null,
		active: true,
		postable: true,
		role: null,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	} as AccountResponse;
}

function settings(overrides: Partial<InvoiceSettingsResponse> = {}): InvoiceSettingsResponse {
	return {
		companyId: 1,
		invoiceNumberFormat: 'F-{YEAR}-{SEQ:04}',
		creditNoteNumberFormat: 'AV-{YEAR}-{SEQ:04}',
		supplierInternalNumberFormat: 'FF-{YEAR}-{SEQ:03}',
		defaultReceivableAccountId: null,
		defaultRevenueAccountId: null,
		defaultVatPayableAccountId: null,
		defaultVatRecoverableAccountId: null,
		defaultVatDecompteAccountId: null,
		defaultPayableAccountId: null,
		defaultSalesJournal: 'Ventes',
		journalEntryDescriptionTemplate: '{YEAR}-{INVOICE_NUMBER}',
		defaultRoundingAccountId: null,
		roundTo5Centimes: true,
		minimumInvoiceAmount: null,
		defaultDiscountAccountId: null,
		defaultBankFeesAccountId: null,
		defaultBadDebtAccountId: null,
		groupSettlementMaxDifference: '5.00',
		differenceRoundingThreshold: '0.05',
		version: 3,
		...overrides,
	};
}

const ACCOUNTS = [
	account(1, '1020', 'Asset'),
	account(2, '2200', 'Liability'),
	account(3, '3000', 'Revenue'),
	account(4, '6940', 'Expense'),
	account(5, '6000', 'Expense', { postable: false }),
	account(6, '6100', 'Expense', { active: false }),
];

function optionValues(select: HTMLSelectElement): string[] {
	return Array.from(select.options).map((o) => o.value);
}

beforeEach(() => {
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
	fetchAccountsMock.mockResolvedValue(ACCOUNTS);
	listBankAccountsMock.mockResolvedValue([]);
	updateInvoiceSettingsMock.mockReset();
});

afterEach(async () => {
	await authState.logout();
	vi.clearAllMocks();
});

describe('Administration → Facturation — compte de différences d’arrondi', () => {
	it('ne propose que les charges et produits actifs et imputables', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		const { findByTestId } = render(Page);
		const select = (await findByTestId('settings-rounding-account')) as HTMLSelectElement;
		const values = optionValues(select);
		expect(values).toContain('3'); // produit
		expect(values).toContain('4'); // charge
		expect(values).not.toContain('1'); // actif
		expect(values).not.toContain('2'); // passif
		expect(values).not.toContain('5'); // non imputable
		expect(values).not.toContain('6'); // archivé
	});

	it('garde visible le compte déjà choisi, même sorti du filtre', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultRoundingAccountId: 6 }));
		const { findByTestId } = render(Page);
		const select = (await findByTestId('settings-rounding-account')) as HTMLSelectElement;
		expect(optionValues(select)).toContain('6');
	});

	it('envoie le compte choisi à l’enregistrement', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		updateInvoiceSettingsMock.mockResolvedValue(settings({ defaultRoundingAccountId: 4, version: 4 }));
		const { findByTestId, container } = render(Page);
		const select = (await findByTestId('settings-rounding-account')) as HTMLSelectElement;
		const option = Array.from(select.options).find((o) => o.textContent?.includes('6940'))!;
		option.selected = true;
		await fireEvent.change(select);
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			defaultRoundingAccountId: 4,
		});
	});

	// Story 25-4-c4-b (#494) — l'arrondi à 5 centimes, réglable.
	it('la case reflète le réglage et son changement part à l’enregistrement (mutation : champ non envoyé)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ roundTo5Centimes: true }));
		updateInvoiceSettingsMock.mockResolvedValue(settings({ roundTo5Centimes: false, version: 4 }));
		const { findByTestId, container } = render(Page);
		const box = (await findByTestId('settings-round-to-5-centimes')) as HTMLInputElement;
		await waitFor(() => expect(box.checked).toBe(true));
		await fireEvent.click(box);
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			roundTo5Centimes: false,
		});
	});

	// Story 25-4-e (#495) — le montant minimum : chargé, envoyé, vide = aucun seuil.
	it('le montant minimum est chargé et envoyé ; vide, il part à null (mutation : chaîne vide envoyée)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ minimumInvoiceAmount: '5.00' }));
		updateInvoiceSettingsMock.mockResolvedValue(settings({ minimumInvoiceAmount: null, version: 4 }));
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-minimum-invoice-amount')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.00'));
		await fireEvent.input(input, { target: { value: '  ' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({ minimumInvoiceAmount: null });
	});
});

// Story 85-4b (AC-12) — le type de prix des articles neufs : texte seul tant qu'un seul type est
// servi ; ni `defaultProductPriceType` ni `priceDisplay` ne partent (absents : préservés).
describe('Administration → Facturation — type de prix des articles neufs (85-4b, AC-12)', () => {
	it('une ligne de texte, aucun sélecteur ; l’enregistrement n’envoie ni le type ni l’affichage', async () => {
		getInvoiceSettingsMock.mockResolvedValue({ ...settings(), defaultProductPriceType: 'net' });
		updateInvoiceSettingsMock.mockResolvedValue(settings({ version: 4 }));
		const { findByTestId, container } = render(Page);
		expect((await findByTestId('settings-price-type')).textContent?.trim()).toBe('Prix saisis hors taxe (HT)');
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		const corps = updateInvoiceSettingsMock.mock.calls[0][0] as Record<string, unknown>;
		expect('defaultProductPriceType' in corps).toBe(false);
		expect('priceDisplay' in corps).toBe(false);
	});
});

// Story 35-1 (#932, AC5) — le format des avoirs à l'écran (D3), le compteur obligatoire
// (D1), jugé seulement quand le format change (D2).
describe('Administration → Facturation — numérotation des factures et des avoirs', () => {
	// #1196 : l'aperçu montre l'année du jour ; l'instant est épinglé (2026) pour des attentes stables.
	pinClock();
	const saveButton = (getByTestId: (id: string) => HTMLElement) =>
		getByTestId('settings-invoicing-save') as HTMLButtonElement;

	it('le champ Format des avoirs affiche la valeur lue et son aperçu, et part à l’enregistrement (M5)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		updateInvoiceSettingsMock.mockResolvedValue(settings({ version: 4 }));
		const { findByLabelText, getByTestId } = render(Page);
		const input = (await findByLabelText('Format des avoirs')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('AV-{YEAR}-{SEQ:04}'));
		expect(getByTestId('settings-credit-note-format-preview').textContent).toContain('AV-2026-0001');
		await fireEvent.input(input, { target: { value: 'AVOIR-{YEAR}-{SEQ:03}' } });
		await waitFor(() =>
			expect(getByTestId('settings-credit-note-format-preview').textContent).toContain('AVOIR-2026-001'),
		);
		await fireEvent.click(saveButton(getByTestId));
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			invoiceNumberFormat: 'F-{YEAR}-{SEQ:04}',
			creditNoteNumberFormat: 'AVOIR-{YEAR}-{SEQ:03}',
		});
	});

	for (const champ of [
		{ label: 'Format de numérotation', error: 'settings-format-error' },
		{ label: 'Format des avoirs', error: 'settings-credit-note-format-error' },
	]) {
		it(`${champ.label} changé en F-{YEAR} : refus d’écran, bouton désactivé, aucun appel (M6)`, async () => {
			getInvoiceSettingsMock.mockResolvedValue(settings());
			const { findByLabelText, getByTestId, container } = render(Page);
			const input = (await findByLabelText(champ.label)) as HTMLInputElement;
			await waitFor(() => expect(input.value).not.toBe(''));
			await fireEvent.input(input, { target: { value: 'F-{YEAR}' } });
			await waitFor(() => expect(getByTestId(champ.error).textContent).toContain('compteur'));
			expect(getByTestId(champ.error).className).toContain('text-destructive');
			expect(saveButton(getByTestId).disabled).toBe(true);
			await fireEvent.submit(container.querySelector('form')!);
			await new Promise((r) => setTimeout(r, 20));
			expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();
		});
	}

	for (const champ of [
		{
			label: 'Format de numérotation',
			loaded: { invoiceNumberFormat: 'F-{YEAR}' },
			preview: 'settings-format-preview',
			hint: 'settings-format-noseq-hint',
			error: 'settings-format-error',
			sent: { invoiceNumberFormat: 'F-{YEAR}' },
		},
		{
			label: 'Format des avoirs',
			loaded: { creditNoteNumberFormat: 'AV-{YEAR}' },
			preview: 'settings-credit-note-format-preview',
			hint: 'settings-credit-note-format-noseq-hint',
			error: 'settings-credit-note-format-error',
			sent: { creditNoteNumberFormat: 'AV-{YEAR}' },
		},
	]) {
		it(`${champ.label} chargé sans compteur, laissé tel quel : bouton actif, PUT envoyé, aide non bloquante (D2, M7)`, async () => {
			getInvoiceSettingsMock.mockResolvedValue(settings(champ.loaded));
			updateInvoiceSettingsMock.mockResolvedValue(settings({ ...champ.loaded, version: 4 }));
			const { findByLabelText, getByTestId, queryByTestId } = render(Page);
			const input = (await findByLabelText(champ.label)) as HTMLInputElement;
			await waitFor(() => expect(input.value).toBe(Object.values(champ.loaded)[0]));
			expect(getByTestId(champ.preview)).toBeTruthy();
			expect(queryByTestId(champ.error)).toBeNull();
			const hint = getByTestId(champ.hint);
			expect(hint.textContent).toContain('compteur');
			expect(hint.className).not.toContain('text-destructive');
			// Un autre réglage modifié.
			const box = getByTestId('settings-round-to-5-centimes') as HTMLInputElement;
			await fireEvent.click(box);
			const button = saveButton(getByTestId);
			expect(button.disabled).toBe(false);
			await fireEvent.click(button);
			await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
			expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject(champ.sent);
		});
	}
});

// Story 35-1, revue P1 (E2) — un format chargé invalide pour une autre raison que le compteur
// (posé hors de l'application) reste bloquant, comme au serveur.
describe('Administration → Facturation — format chargé mal formé', () => {
	for (const loaded of ['F-}{YEAR}', 'F-{YEAR}-{SEQ: 4}']) {
		it(`${loaded} chargé tel quel : refus affiché, bouton désactivé`, async () => {
			getInvoiceSettingsMock.mockResolvedValue(settings({ invoiceNumberFormat: loaded }));
			const { findByLabelText, getByTestId, queryByTestId } = render(Page);
			const input = (await findByLabelText('Format de numérotation')) as HTMLInputElement;
			await waitFor(() => expect(input.value).toBe(loaded));
			expect(getByTestId('settings-format-error').className).toContain('text-destructive');
			expect(queryByTestId('settings-format-noseq-hint')).toBeNull();
			expect((getByTestId('settings-invoicing-save') as HTMLButtonElement).disabled).toBe(true);
		});
	}
});

// Story 25-4-d1 (#384) — les comptes des natures d'écart soldé.
describe('Administration → Facturation — solde du reste', () => {
	pinClock(); // #1196 : l'aperçu du format fournisseur (2026) suit l'horloge.
	const FIELDS = [
		{ testid: 'settings-discount-account', key: 'defaultDiscountAccountId' },
		{ testid: 'settings-bank-fees-account', key: 'defaultBankFeesAccountId' },
		{ testid: 'settings-bad-debt-account', key: 'defaultBadDebtAccountId' },
	] as const;

	it('chaque sélecteur ne propose que les charges et produits actifs et imputables, et affiche le compte chargé', async () => {
		getInvoiceSettingsMock.mockResolvedValue(
			settings({ defaultDiscountAccountId: 3, defaultBankFeesAccountId: 4, defaultBadDebtAccountId: 6 }),
		);
		const { findByTestId } = render(Page);
		for (const [field, loaded] of [
			[FIELDS[0], '3'],
			[FIELDS[1], '4'],
			[FIELDS[2], '6'], // archivé, mais déjà choisi : gardé visible (#271)
		] as const) {
			const select = (await findByTestId(field.testid)) as HTMLSelectElement;
			await waitFor(() => expect(select.value).toBe(loaded));
			const values = optionValues(select);
			expect(values).toContain('3');
			expect(values).toContain('4');
			expect(values).not.toContain('1');
			expect(values).not.toContain('2');
			expect(values).not.toContain('5');
		}
	});

	// Story 33-1b (#926, AC7) — le format des factures fournisseur.
	it('le format fournisseur : chargé, envoyé au `PUT` (M10), refusé sur place sans envoi', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		updateInvoiceSettingsMock.mockResolvedValue(settings({ version: 4 }));
		const { findByTestId, container, queryByTestId } = render(Page);
		const champ = (await findByTestId('settings-supplier-internal-number-format')) as HTMLInputElement;
		await waitFor(() => expect(champ.value).toBe('FF-{YEAR}-{SEQ:03}'));
		expect((await findByTestId('settings-supplier-format-preview')).textContent).toContain(
			'FF-2026-001',
		);

		await fireEvent.input(champ, { target: { value: 'FF-{YEAR}' } });
		expect(await findByTestId('settings-supplier-format-error')).toBeTruthy();
		// Revue P1 de la 33-1b (B-F3) : le bouton suit ce champ, comme les deux autres formats.
		expect(container.querySelector<HTMLButtonElement>('button[type="submit"]')?.disabled).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();

		await fireEvent.input(champ, { target: { value: 'KF-{YEAR}-{SEQ:04}' } });
		expect(queryByTestId('settings-supplier-format-error')).toBeNull();
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0].supplierInternalNumberFormat).toBe(
			'KF-{YEAR}-{SEQ:04}',
		);
	});

	it('envoie les trois comptes à l’enregistrement (mutation : un champ non envoyé)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultBadDebtAccountId: 3 }));
		updateInvoiceSettingsMock.mockResolvedValue(settings({ version: 4 }));
		const { findByTestId, container } = render(Page);
		for (const [testid, number] of [
			['settings-discount-account', '3000'],
			['settings-bank-fees-account', '6940'],
		] as const) {
			const select = (await findByTestId(testid)) as HTMLSelectElement;
			const option = Array.from(select.options).find((o) => o.textContent?.includes(number))!;
			option.selected = true;
			await fireEvent.change(select);
		}
		const badDebt = (await findByTestId('settings-bad-debt-account')) as HTMLSelectElement;
		await waitFor(() => expect(badDebt.value).toBe('3'));
		badDebt.value = '';
		Array.from(badDebt.options)[0].selected = true;
		await fireEvent.change(badDebt);
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			defaultDiscountAccountId: 3,
			defaultBankFeesAccountId: 4,
			defaultBadDebtAccountId: null,
		});
	});
});

// Story 15-5d (#429, choix C34) — le compte créanciers, à l'écran. C'est le
// CHEMIN DE CORRECTION que désigne le refus « compte désigné non imputable » :
// sans ce champ, la saisie de toute facture fournisseur bloquée sur des
// créanciers devenus non imputables n'avait aucun recours à l'écran.
describe('Administration → Facturation — compte créanciers', () => {
	// Story 33-8, revue P3 (L3) : le serveur conserve sans contrôle un compte créanciers
	// absent du corps (AC19 de la 15-5b) ; l'écran, lui, l'envoie toujours. Rangé ici à
	// la revue P4 (L2).
	it('le compte créanciers part à chaque enregistrement, même inchangé (mutation : champ retiré)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultPayableAccountId: 3 }));
		updateInvoiceSettingsMock.mockResolvedValue(settings({ defaultPayableAccountId: 3, version: 4 }));
		const { findByTestId, container } = render(Page);
		await findByTestId('settings-round-to-5-centimes');
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toHaveProperty('defaultPayableAccountId', 3);
	});

	// Le compte créanciers en place, DEVENU non imputable (sous-comptes créés) :
	// avec un compte imputable, l'affichage marcherait sans `withCurrentAccount`.
	const NON_POSTABLE_PAYABLE = account(7, '2000', 'Liability', { postable: false });

	beforeEach(() => {
		fetchAccountsMock.mockResolvedValue([...ACCOUNTS, NON_POSTABLE_PAYABLE]);
	});

	it('affiche le compte en place même devenu non imputable, et ne propose sinon que les passifs actifs et imputables (mutation : liste sans la valeur courante)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultPayableAccountId: 7 }));
		const { findByTestId } = render(Page);
		const select = (await findByTestId('settings-payable-account')) as HTMLSelectElement;
		await waitFor(() => expect(select.value).toBe('7'));
		const values = optionValues(select);
		expect(values).toContain('7'); // en place, préservé (#271)
		expect(values).toContain('2'); // passif imputable
		expect(values).not.toContain('1'); // actif
		expect(values).not.toContain('5'); // charge non imputable
		expect(values).not.toContain('6'); // archivé
	});

	// Story 33-8 (#486) — le serveur ne rend un compte archivé que sur demande : le mock
	// le simule, sans quoi la liste complète masquerait l'oubli du paramètre.
	it('un compte désigné puis archivé reste affiché, marqué, et non proposé aux autres champs', async () => {
		const ARCHIVED = account(9, '2099', 'Liability', { active: false });
		fetchAccountsMock.mockImplementation(async (includeArchived) =>
			includeArchived ? [...ACCOUNTS, ARCHIVED] : ACCOUNTS,
		);
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultPayableAccountId: 9 }));
		const { findByTestId, container } = render(Page);
		const select = (await findByTestId('settings-payable-account')) as HTMLSelectElement;
		await waitFor(() => expect(select.value).toBe('9'));
		expect(select.selectedOptions[0].textContent).toContain('(archivé)');
		const vatPayable = container.querySelector('select[id$="-vat-payable"]') as HTMLSelectElement;
		expect(optionValues(vatPayable)).toContain('2');
		expect(optionValues(vatPayable)).not.toContain('9');
	});

	it('envoie le compte choisi à l’enregistrement (mutation : champ non envoyé)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultPayableAccountId: 7 }));
		updateInvoiceSettingsMock.mockResolvedValue(settings({ defaultPayableAccountId: 2, version: 4 }));
		const { findByTestId, container } = render(Page);
		const select = (await findByTestId('settings-payable-account')) as HTMLSelectElement;
		await waitFor(() => expect(select.value).toBe('7'));
		const option = Array.from(select.options).find((o) => o.textContent?.includes('2200'))!;
		option.selected = true;
		await fireEvent.change(select);
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			defaultPayableAccountId: 2,
		});
	});

	it('la relecture sur conflit de version reprend le compte créanciers (mutation : champ non relu)', async () => {
		getInvoiceSettingsMock
			.mockResolvedValueOnce(settings({ defaultPayableAccountId: null }))
			.mockResolvedValueOnce(settings({ defaultPayableAccountId: 7, version: 9 }));
		updateInvoiceSettingsMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'Conflit de version',
		});
		const { findByTestId, container } = render(Page);
		const select = (await findByTestId('settings-payable-account')) as HTMLSelectElement;
		await waitFor(() => expect(select.value).toBe(''));
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(getInvoiceSettingsMock).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(select.value).toBe('7'));
	});
});

describe('Administration → Facturation — comptes liés à un compte bancaire (Story 15-6c, AC8)', () => {
	// 1020 (id 1) et 2100 sont liés chacun à un compte bancaire ; 1100 (débiteurs
	// en place) aussi — donnée antérieure, qui doit rester affichée.
	const LINKED_ASSET = account(10, '1100', 'Asset');
	const LINKED_LIABILITY = account(11, '2100', 'Liability');
	const FREE_ASSET = account(12, '1170', 'Asset');

	beforeEach(() => {
		fetchAccountsMock.mockResolvedValue([...ACCOUNTS, LINKED_ASSET, LINKED_LIABILITY, FREE_ASSET]);
		listBankAccountsMock.mockResolvedValue([
			{ journalAccountId: 1 },
			{ journalAccountId: 11 },
			{ journalAccountId: 10 },
			{ journalAccountId: null },
		]);
		getInvoiceSettingsMock.mockResolvedValue(settings({ defaultReceivableAccountId: 10 }));
	});

	it("débiteurs et créanciers n'offrent pas un compte lié, gardent la valeur en place, et la TVA est intacte (mutation : filtre absent)", async () => {
		const { findByTestId, container } = render(Page);
		const payable = (await findByTestId('settings-payable-account')) as HTMLSelectElement;
		const receivable = container.querySelector('#receivable') as HTMLSelectElement;
		await waitFor(() => expect(receivable.value).toBe('10'));
		await waitFor(() => expect(optionValues(payable)).not.toContain('11'));

		const r = optionValues(receivable);
		expect(r).toContain('10'); // en place, lié : reste affiché
		expect(r).toContain('12'); // actif libre
		expect(r).not.toContain('1'); // 1020, lié à un compte bancaire

		const p = optionValues(payable);
		expect(p).toContain('2'); // passif libre
		expect(p).not.toContain('11'); // 2100, lié

		// Les menus de TVA partagent `assetAccounts` / `liabilityAccounts` : intacts.
		const vatRecoverable = container.querySelector('[id$="-vat-recoverable"]') as HTMLSelectElement;
		const vatPayable = container.querySelector('[id$="-vat-payable"]') as HTMLSelectElement;
		expect(optionValues(vatRecoverable)).toContain('1');
		expect(optionValues(vatPayable)).toContain('11');
	});

	// Story 28-4b (#642, AC12, T-b10, C-28-4-7) — le serveur compte un compte bancaire
	// CLOS comme lié à son compte comptable (`first_active_bank_account_linked_to`) :
	// l'écran demande donc aussi les clos (second paramètre), sans les archivés.
	it('demande les comptes bancaires clos, non les archivés (includeClosed = true)', async () => {
		const { findByTestId } = render(Page);
		await findByTestId('settings-payable-account');
		expect(listBankAccountsMock).toHaveBeenCalledTimes(1);
		expect(listBankAccountsMock).toHaveBeenCalledWith(false, true);
	});

	it('comptes bancaires illisibles : pas de filtre, page affichée', async () => {
		listBankAccountsMock.mockRejectedValue(new Error('réseau'));
		const { findByTestId, container } = render(Page);
		const payable = (await findByTestId('settings-payable-account')) as HTMLSelectElement;
		const receivable = container.querySelector('#receivable') as HTMLSelectElement;
		await waitFor(() => expect(receivable.value).toBe('10'));
		expect(optionValues(receivable)).toContain('1');
		expect(optionValues(payable)).toContain('11');
	});
});

// Story 43-7 (#823) — l'écart admis d'un règlement de plusieurs factures.
describe('Administration → Facturation — écart admis d’un règlement groupé', () => {
	beforeEach(() => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		updateInvoiceSettingsMock.mockResolvedValue(settings());
	});

	it('charge la valeur à deux décimales et l’envoie à l’enregistrement (mutation : champ non envoyé)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ groupSettlementMaxDifference: '2.50' }));
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('2.50'));
		await fireEvent.input(input, { target: { value: '1,00' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			groupSettlementMaxDifference: '1.00',
		});
	});

	it.each([
		['1.250', 'Montant ambigu'],
		['1.005', 'Montant ambigu'],
		['100.01', 'ne peut pas dépasser 100.00'],
		['1.2345', 'deux décimales au plus'],
		['', 'Indiquez l'],
		['abc', 'Montant illisible'],
	])('« %s » : refus affiché, bouton désactivé, aucun appel', async (raw, message) => {
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.00'));
		await fireEvent.input(input, { target: { value: raw } });
		const error = await findByTestId('settings-group-max-error');
		expect(error.textContent).toContain(message);
		expect(input.getAttribute('aria-invalid')).toBe('true');
		expect((await findByTestId('settings-invoicing-save')).hasAttribute('disabled')).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();
	});

	it('0 est une valeur valide : aucun écart admis', async () => {
		const { findByTestId, container, queryByTestId } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.00'));
		await fireEvent.input(input, { target: { value: '0' } });
		expect(queryByTestId('settings-group-max-error')).toBeNull();
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({
			groupSettlementMaxDifference: '0',
		});
	});

	// Revue P1 (B1-1) — mutation : le champ envoyé à chaque enregistrement.
	it('le plafond non modifié n’est pas envoyé : un autre réglage ne le réécrit pas', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ groupSettlementMaxDifference: '5.01' }));
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.01'));
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).not.toHaveProperty(
			'groupSettlementMaxDifference',
		);
	});

	// Revue P2 (B2-1) — mutation : comparaison de la saisie brute (« 5,01 » ≠ « 5.01 » en texte).
	it.each([
		['5.01', '5,01'],
		['5.00', '5,00'],
		['5.00', '5.0'],
	])('« %s » rendu, « %s » saisi : même valeur, le plafond n’est pas envoyé', async (stored, typed) => {
		getInvoiceSettingsMock.mockResolvedValue(settings({ groupSettlementMaxDifference: stored }));
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe(stored));
		await fireEvent.input(input, { target: { value: typed } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).not.toHaveProperty(
			'groupSettlementMaxDifference',
		);
	});

	// Revue P1 (B1-3) — le champ reprend la valeur que le serveur rend.
	it('après l’enregistrement, le champ reprend la valeur rendue (« 1,5 » → « 1.50 »)', async () => {
		updateInvoiceSettingsMock.mockResolvedValue(
			settings({ groupSettlementMaxDifference: '1.50', version: 4 }),
		);
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.00'));
		await fireEvent.input(input, { target: { value: '1,5' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(input.value).toBe('1.50'));
	});

	// Revue P1 (B1-4) — l'aide reste lue quand l'erreur s'affiche.
	it('en erreur, aria-describedby nomme le refus et l’aide', async () => {
		const { findByTestId } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.00'));
		await fireEvent.input(input, { target: { value: '1.250' } });
		await findByTestId('settings-group-max-error');
		const ids = (input.getAttribute('aria-describedby') ?? '').split(' ');
		expect(ids.some((i) => i.endsWith('-group-max-error'))).toBe(true);
		expect(ids.some((i) => i.endsWith('-group-max-hint'))).toBe(true);
	});

	// Revue P1 (relecture sur conflit) — mutation : champ non relu.
	it('la relecture sur conflit de version reprend le plafond', async () => {
		getInvoiceSettingsMock
			.mockResolvedValueOnce(settings())
			.mockResolvedValueOnce(settings({ groupSettlementMaxDifference: '9.00', version: 9 }));
		updateInvoiceSettingsMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'Conflit de version',
		});
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId('settings-group-max-difference')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('5.00'));
		await fireEvent.input(input, { target: { value: '2' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(getInvoiceSettingsMock).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(input.value).toBe('9.00'));
	});
});

// Story 101-9a (#2050, AC5) — le seuil du compte d'arrondi, sous le plafond.
describe('Administration → Facturation — seuil du compte d’arrondi', () => {
	const ID = 'settings-rounding-threshold';

	/** Une navigation simulée vers une autre page ; rend `true` si la garde la retient. */
	function retenue(): boolean {
		const n = { type: 'link', to: { url: new URL('http://localhost/invoices') }, cancel: vi.fn() };
		for (const fn of [...nav.before]) fn(n);
		resetUnsavedChangesForTests();
		return n.cancel.mock.calls.length > 0;
	}

	beforeEach(() => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		updateInvoiceSettingsMock.mockResolvedValue(settings({ version: 4 }));
		resetUnsavedChangesForTests();
		nav.before.length = 0;
	});

	async function ouvrir(stored = '0.05') {
		getInvoiceSettingsMock.mockResolvedValue(settings({ differenceRoundingThreshold: stored }));
		const r = render(Page);
		const input = (await r.findByTestId(ID)) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe(stored));
		return { ...r, input };
	}

	it('le champ est sous le plafond, prérempli de la valeur lue, avec son aide', async () => {
		const { input, findByTestId, getByTestId } = await ouvrir();
		const hint = await findByTestId(`${ID}-hint`);
		expect(hint.textContent).toContain('0.05 par défaut');
		expect(hint.textContent).toContain('ne touche aucune écriture passée');
		const plafond = getByTestId('settings-group-max-difference');
		// Même section, et après le plafond dans l'ordre du document.
		expect(plafond.closest('section')?.contains(input)).toBe(true);
		expect(plafond.compareDocumentPosition(input) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it.each([
		['1.01', 'Le seuil va de 0 à 1.00.'],
		['0.005', 'Le seuil se règle au centime : deux décimales au plus.'],
		['abc', 'Montant illisible'],
		['1.250', 'Montant ambigu'],
		['', 'Indiquez le seuil'],
	])('« %s » : refus sous le champ, bouton grisé, aucun appel', async (raw, message) => {
		const { input, findByTestId, container } = await ouvrir();
		await fireEvent.input(input, { target: { value: raw } });
		const error = await findByTestId(`${ID}-error`);
		expect(error.textContent).toContain(message);
		expect(input.getAttribute('aria-invalid')).toBe('true');
		const ids = (input.getAttribute('aria-describedby') ?? '').split(' ');
		expect(ids.some((i) => i.endsWith('-rounding-threshold-error'))).toBe(true);
		expect(ids.some((i) => i.endsWith('-rounding-threshold-hint'))).toBe(true);
		expect((await findByTestId('settings-invoicing-save')).hasAttribute('disabled')).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();
	});

	it.each([
		['0', '0'],
		['1', '1'],
		['1.00', '1.00'],
		['0,25', '0.25'],
	])('« %s » accepté et envoyé (%s)', async (raw, payload) => {
		const { input, queryByTestId, container } = await ouvrir();
		await fireEvent.input(input, { target: { value: raw } });
		expect(queryByTestId(`${ID}-error`)).toBeNull();
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		const req = updateInvoiceSettingsMock.mock.calls[0][0];
		expect(req).toMatchObject({ differenceRoundingThreshold: payload });
		// Le plafond inchangé n'est pas renvoyé.
		expect(req).not.toHaveProperty('groupSettlementMaxDifference');
	});

	it('un enregistrement qui ne change pas le seuil ne l’envoie pas (mutation M6)', async () => {
		const { input, container } = await ouvrir('0.05');
		await fireEvent.input(input, { target: { value: '0,05' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).not.toHaveProperty(
			'differenceRoundingThreshold',
		);
	});

	it('garde : seuil changé puis départ → dialogue ; remis à la valeur lue → aucun (mutation M8)', async () => {
		const { input } = await ouvrir();
		expect(retenue()).toBe(false);
		await fireEvent.input(input, { target: { value: '0.10' } });
		expect(retenue()).toBe(true);
		await fireEvent.input(input, { target: { value: '0.05' } });
		expect(retenue()).toBe(false);
	});

	it('garde : seuil enregistré → aucun dialogue', async () => {
		updateInvoiceSettingsMock.mockResolvedValue(
			settings({ differenceRoundingThreshold: '0.10', version: 4 }),
		);
		const { input, container } = await ouvrir();
		// Saisie « 0,10 », valeur rendue « 0.10 » : le champ prend la forme du serveur
		// (affectation de `roundingThreshold` après l'enregistrement, mutation M14).
		await fireEvent.input(input, { target: { value: '0,10' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		await waitFor(() => expect(input.value).toBe('0.10'));
		expect(retenue()).toBe(false);
	});

	it('après un 409, la page relit les réglages et affiche le seuil de la base (mutation M13)', async () => {
		getInvoiceSettingsMock
			.mockResolvedValueOnce(settings())
			.mockResolvedValueOnce(settings({ differenceRoundingThreshold: '0.20', version: 9 }));
		updateInvoiceSettingsMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'Conflit de version',
		});
		const { findByTestId, container } = render(Page);
		const input = (await findByTestId(ID)) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('0.05'));
		await fireEvent.input(input, { target: { value: '0.30' } });
		await fireEvent.submit(container.querySelector('form')!);
		await waitFor(() => expect(getInvoiceSettingsMock).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(input.value).toBe('0.20'));
	});
});

// Story 48-10 (#1176 ; AC3, AC5, AC7, AC12) — le montant minimum se lit comme le montant d'une
// écriture. Avant la story, la saisie partait rognée mais brute : « 1.250 » était accepté par le
// serveur et lu un franc vingt-cinq.
describe('Administration → Facturation — montant minimum ambigu (Story 48-10)', () => {
	const AMBIGU = 'Montant ambigu';

	beforeEach(() => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		updateInvoiceSettingsMock.mockResolvedValue(settings({ version: 4 }));
	});

	async function ouvrir(minimum: string | null = null) {
		getInvoiceSettingsMock.mockResolvedValue(settings({ minimumInvoiceAmount: minimum }));
		const r = render(Page);
		const input = (await r.findByTestId('settings-minimum-invoice-amount')) as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe(minimum ?? ''));
		return { ...r, input };
	}
	const enregistrer = (container: HTMLElement) => fireEvent.submit(container.querySelector('form')!);

	// AC3 — rouge avant le correctif : `minimumInvoiceAmount: '1.250'` partait (M6).
	it('« 1.250 » → message sous le champ, bouton désactivé, aucun appel par Entrée (M6, M17, M18)', async () => {
		const { input, findByTestId, container } = await ouvrir();
		await fireEvent.input(input, { target: { value: '1.250' } });
		const error = await findByTestId('settings-minimum-invoice-amount-error');
		expect(error.textContent).toContain(AMBIGU);
		expect((await findByTestId('settings-invoicing-save')).hasAttribute('disabled')).toBe(true);
		await enregistrer(container);
		await new Promise((r) => setTimeout(r, 0));
		expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();
		expect(input.value).toBe('1.250');
		const { notifyError } = await import('$lib/shared/utils/notify');
		expect(notifyError).toHaveBeenCalledWith(error.textContent?.trim());
	});

	// AC3 — M10b : « 2 décimales au plus ».
	it("« 12'34 » → message illisible, « 2 décimales au plus », aucun appel (M10b)", async () => {
		const { input, findByTestId, container } = await ouvrir();
		await fireEvent.input(input, { target: { value: "12'34" } });
		const error = await findByTestId('settings-minimum-invoice-amount-error');
		expect(error.textContent).toContain('Montant illisible');
		expect(error.textContent).toContain('2 décimales au plus');
		// Revue P1 : le bouton se désactive aussi pour l'illisible (M17 sur `unreadable`).
		expect((await findByTestId('settings-invoicing-save')).hasAttribute('disabled')).toBe(true);
		await enregistrer(container);
		expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();
	});

	// Revue P1 (B4) — la lecture coïncide avec le message : plus de deux décimales significatives
	// sont illisibles ici (le serveur les refusait, `scale_within(min.normalize(), 2)`).
	it.each(['0.125', '10.1250', '1.2345'])(
		'« %s » → illisible, « 2 décimales au plus », bouton désactivé, aucun appel (M21)',
		async (saisie) => {
			const { input, findByTestId, container } = await ouvrir();
			await fireEvent.input(input, { target: { value: saisie } });
			const error = await findByTestId('settings-minimum-invoice-amount-error');
			expect(error.textContent).toContain('2 décimales au plus');
			expect((await findByTestId('settings-invoicing-save')).hasAttribute('disabled')).toBe(true);
			await enregistrer(container);
			expect(updateInvoiceSettingsMock).not.toHaveBeenCalled();
		},
	);

	// AC3 — rouge avant le correctif : « 1'250 » partait tel quel.
	it("« 1'250 » part `1250`", async () => {
		const { input, container } = await ouvrir();
		await fireEvent.input(input, { target: { value: "1'250" } });
		await enregistrer(container);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({ minimumInvoiceAmount: '1250' });
	});

	it('vide : bouton actif, aucun message, part `null`', async () => {
		const { input, queryByTestId, findByTestId, container } = await ouvrir('5.0000');
		await fireEvent.input(input, { target: { value: '' } });
		expect(queryByTestId('settings-minimum-invoice-amount-error')).toBeNull();
		expect((await findByTestId('settings-invoicing-save')).hasAttribute('disabled')).toBe(false);
		await enregistrer(container);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({ minimumInvoiceAmount: null });
	});

	// AC5 — rien de juste n'est refusé ; la charge part normalisée (M9 : « 1250 » bordé de blancs).
	it.each([
		['1.25', '1.25'],
		['1250', '1250'],
		["1'250.50", '1250.50'],
		['1’250', '1250'],
		['1,25', '1.25'],
		['0.50', '0.50'],
		[' 1250 ', '1250'],
		// Revue P1 (B4) : les zéros de fin au-delà du centime ne comptent pas ; la charge est
		// ramenée au centime, même valeur.
		['1250.0000', '1250.00'],
		['10.0100', '10.01'],
	])('« %s » accepté sans message, part « %s » (M9)', async (saisie, charge) => {
		const { input, queryByTestId, container } = await ouvrir();
		await fireEvent.input(input, { target: { value: saisie } });
		expect(queryByTestId('settings-minimum-invoice-amount-error')).toBeNull();
		await enregistrer(container);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		expect(updateInvoiceSettingsMock.mock.calls[0][0]).toMatchObject({ minimumInvoiceAmount: charge });
	});

	// AC3, AC7 — FILETS (M13 les tue) : rouvert à `5.00` et à la forme réelle rendue par le
	// serveur (`5.0000`, `1.2500`, relevées à l'étape 0, `kesh-gate-logs/e4810/etape0-minimum.log`),
	// aucun message, et la valeur repart égale — comparée EN VALEUR : depuis la revue P1 (B4), la
	// charge est ramenée au centime (`5.0000` part `5.00`), sans changer la valeur.
	it.each([
		['5.00', '5.00'],
		['5.0000', '5.00'],
		['1.2500', '1.25'],
		['1250.5000', '1250.50'],
	])('rouvert à %s : aucun message, renvoyé à la même valeur, « %s » (M13)', async (stored, charge) => {
		const { queryByTestId, container } = await ouvrir(stored);
		expect(queryByTestId('settings-minimum-invoice-amount-error')).toBeNull();
		await enregistrer(container);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		const envoye = (updateInvoiceSettingsMock.mock.calls[0][0] as { minimumInvoiceAmount: string })
			.minimumInvoiceAmount;
		expect(envoye).toBe(charge);
		expect(new Big(envoye).eq(new Big(stored))).toBe(true);
	});

	// AC12 — accessibilité du refus (M16).
	it('« 1.250 » : aria-invalid et aria-describedby nomment le message ; corrigé, ils le quittent', async () => {
		const { input, findByTestId } = await ouvrir();
		await fireEvent.input(input, { target: { value: '1.250' } });
		const error = await findByTestId('settings-minimum-invoice-amount-error');
		expect(error.id).not.toBe('');
		expect(input.getAttribute('aria-invalid')).toBe('true');
		expect((input.getAttribute('aria-describedby') ?? '').split(' ')).toContain(error.id);
		const id = error.id;
		await fireEvent.input(input, { target: { value: "1'250" } });
		expect(['false', null]).toContain(input.getAttribute('aria-invalid'));
		expect((input.getAttribute('aria-describedby') ?? '').split(' ')).not.toContain(id);
	});
});

describe('Administration → Facturation — l’icône « Grand livre » des comptes de TVA et la garde (Story 56-4, AC-9)', () => {
	const GRAND_LIVRE = (id: number) =>
		`/reports?tab=general-ledger&accountId=${id}&from=2026-01-01&to=2026-12-31`;
	const TVA = settings({
		defaultVatPayableAccountId: 2,
		defaultVatRecoverableAccountId: 1,
		defaultVatDecompteAccountId: 7,
	});
	const AVEC_DECOMPTE = [...ACCOUNTS, account(7, '2201', 'Liability')];

	/** Une navigation simulée (l'icône), passée à tous les rappels ; rend son `cancel`. */
	function naviguer() {
		const n = { type: 'link', to: { url: new URL(`http://localhost${GRAND_LIVRE(2)}`) }, cancel: vi.fn() };
		for (const fn of [...nav.before]) fn(n);
		return n.cancel;
	}
	function retenue(): boolean {
		const cancel = naviguer();
		resetUnsavedChangesForTests();
		return cancel.mock.calls.length > 0;
	}
	const select = (c: HTMLElement, suffixe: string) =>
		c.querySelector(`select[id$="-${suffixe}"]`) as HTMLSelectElement;

	beforeEach(() => {
		fy.years = [{ id: 1, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }];
		resetLinkPeriodCache();
		resetUnsavedChangesForTests();
		nav.before.length = 0;
		fetchAccountsMock.mockResolvedValue(AVEC_DECOMPTE);
	});

	it('une icône à côté des trois comptes de TVA, vers leur grand livre de l’exercice courant (mutation : icône absente)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(TVA);
		const r = render(Page);
		for (const [cle, id, suffixe] of [
			['payable', 2, 'vat-payable'],
			['recoverable', 1, 'vat-recoverable'],
			['decompte', 7, 'vat-decompte'],
		] as const) {
			const a = await r.findByTestId(`settings-invoicing-vat-${cle}-ledger`);
			expect(a.getAttribute('href')).toBe(GRAND_LIVRE(id));
			// Même ligne que le sélecteur.
			expect(a.closest('div')?.contains(select(r.container, suffixe))).toBe(true);
		}
		// Les autres sélecteurs restent sans icône.
		expect(r.container.querySelectorAll('[data-testid$="-ledger"]')).toHaveLength(3);
	});

	it('rien sans compte ; l’icône suit le compte choisi', async () => {
		getInvoiceSettingsMock.mockResolvedValue(settings());
		const r = render(Page);
		await r.findByTestId('settings-rounding-account');
		await new Promise((res) => setTimeout(res, 0));
		expect(r.queryByTestId('settings-invoicing-vat-payable-ledger')).toBeNull();
		const due = select(r.container, 'vat-payable');
		await fireEvent.change(due, { target: { value: '2' } });
		expect((await r.findByTestId('settings-invoicing-vat-payable-ledger')).getAttribute('href')).toBe(GRAND_LIVRE(2));
	});

	it('garde : un champ changé retient ; remis, le lien part (mutation : garde absente)', async () => {
		getInvoiceSettingsMock.mockResolvedValue(TVA);
		const r = render(Page);
		await r.findByTestId('settings-invoicing-vat-payable-ledger');
		expect(retenue()).toBe(false);
		const due = select(r.container, 'vat-payable');
		await fireEvent.change(due, { target: { value: '7' } });
		expect(retenue()).toBe(true);
		await fireEvent.change(due, { target: { value: '2' } });
		expect(retenue()).toBe(false);
		// Tout le formulaire, non les seuls comptes de TVA.
		const minimum = r.getByTestId('settings-minimum-invoice-amount');
		await fireEvent.input(minimum, { target: { value: '10' } });
		expect(retenue()).toBe(true);
	});

	it('garde : après l’enregistrement, le lien part', async () => {
		getInvoiceSettingsMock.mockResolvedValue(TVA);
		updateInvoiceSettingsMock.mockResolvedValue({ ...TVA, defaultVatPayableAccountId: 7, version: 4 });
		const r = render(Page);
		await r.findByTestId('settings-invoicing-vat-payable-ledger');
		await fireEvent.change(select(r.container, 'vat-payable'), { target: { value: '7' } });
		await fireEvent.submit(r.container.querySelector('form')!);
		await waitFor(() => expect(updateInvoiceSettingsMock).toHaveBeenCalledTimes(1));
		await waitFor(() => expect(retenue()).toBe(false));
	});

	it('garde : après le rechargement sur conflit 409, le lien part (mutation : relevé non repris après le 409)', async () => {
		getInvoiceSettingsMock
			.mockResolvedValueOnce(TVA)
			.mockResolvedValueOnce({ ...TVA, defaultVatRecoverableAccountId: null, version: 5 });
		updateInvoiceSettingsMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'Conflit', status: 409 });
		const r = render(Page);
		await r.findByTestId('settings-invoicing-vat-payable-ledger');
		await fireEvent.change(select(r.container, 'vat-payable'), { target: { value: '7' } });
		await fireEvent.submit(r.container.querySelector('form')!);
		await waitFor(() => expect(getInvoiceSettingsMock).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(select(r.container, 'vat-payable').value).toBe('2'));
		expect(retenue()).toBe(false);
	});
});

// Revue P1 de la 71-2a (M1, #1108) — le « : » après « Aperçu » est celui de la langue : il vit
// dans le gabarit `settings-invoicing-format-preview-label` (U+00A0 en fr-CH seulement), non dans
// la page.
describe('libellé de l’aperçu : le « : » vient du catalogue', () => {
	const CLE = 'settings-invoicing-format-preview-label';
	const valeur = (locale: string): string | undefined => {
		const texte = readFileSync(
			join('../crates/kesh-i18n/locales', locale, 'messages.ftl'),
			'utf-8',
		);
		return texte
			.split('\n')
			.find((l) => l.startsWith(`${CLE} = `))
			?.slice(`${CLE} = `.length);
	};

	it('les quatre catalogues portent le gabarit, U+00A0 devant « : » en fr-CH seulement', () => {
		expect(valeur('fr-CH')).toBe('Aperçu :');
		expect(valeur('de-CH')).toBe('Vorschau:');
		expect(valeur('it-CH')).toBe('Anteprima:');
		expect(valeur('en-CH')).toBe('Preview:');
	});

	it('la page ne joint plus « : » en dur et son repli égale le catalogue fr-CH', () => {
		const source = readFileSync(join(process.cwd(), 'src/routes/(app)/settings/invoicing/+page.svelte'), 'utf-8');
		expect(source).not.toMatch(/\)\}\s*:/);
		expect(source.split(`i18nMsg('${CLE}', 'Aperçu :')`).length - 1).toBe(3);
	});
});
