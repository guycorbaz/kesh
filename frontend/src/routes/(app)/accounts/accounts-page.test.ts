// Story 25-2-a (#382, #274) — tests Vitest pour l'avertissement bloquant au
// retypage d'un compte mouvementé.
//
// ⚠️ Cette page n'avait AUCUN test de page avant cette story, contrairement à
// `contacts/`, `users/` ou `settings/fiscal-years/`. Le harnais est calqué sur
// celui des exercices comptables : mocks hoistés AVANT l'import du composant,
// `authState` piloté via `login`.
//
// ⛔ `isApiError` n'est PAS mocké — c'est la vraie fonction, et elle exige
// `code` (string) ET `status` (number). Une erreur simulée à laquelle il
// manquerait `status` serait silencieusement rejetée par le garde de type, et
// l'écran retomberait sur « Erreur inattendue » : le test passerait à côté de la
// branche qu'il prétend couvrir, sans rien signaler.
//
// ⚠️ `i18nMsg` rend le repli SANS interpoler les arguments. Les assertions
// portent donc sur le COMPORTEMENT — présence du bloc des exercices clos, appel
// de `updateAccount` avec le drapeau — et jamais sur le texte interpolé, qui est
// affaire de traduction et non de code.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { toast } from 'svelte-sonner';

vi.mock('$app/environment', () => ({ browser: true }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Story 81-1d — arguments substitués : le libellé du sélecteur de code TVA est un gabarit.
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	// Story 81-1d — le sélecteur de code TVA lit la locale.
	i18nLocale: () => 'fr-CH',
}));

vi.mock('svelte-sonner', () => ({
	toast: { success: vi.fn(), error: vi.fn() },
}));

const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
const updateAccountMock = vi.fn();
const archiveAccountMock = vi.fn();
const createAccountMock = vi.fn();
const downloadExportMock = vi.fn<(format: 'pdf' | 'csv', includeArchived: boolean) => Promise<void>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
	updateAccount: (id: number, req: unknown) => updateAccountMock(id, req),
	createAccount: (req: unknown) => createAccountMock(req),
	archiveAccount: (id: number, req: unknown) => archiveAccountMock(id, req),
	reactivateAccount: vi.fn(),
	downloadAccountsExport: (format: 'pdf' | 'csv', includeArchived: boolean) =>
		downloadExportMock(format, includeArchived),
}));
// Story 37-1 : la page lit la société (multi-devises) ; ici, une société au franc
// seul : l'écran du mono-devise, celui que ces tests exercent, sans l'avis de #2134.
const company = vi.hoisted(() => ({ reads: 0 }));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: () => {
		company.reads += 1;
		return Promise.resolve({ company: { multiCurrencyEnabled: false }, bankAccounts: [] });
	},
}));
// Story 56-4 (AC-1) — le lien de chaque compte résout l'exercice du jour par la liste des exercices
// (`link-period.ts`, qui ne lit que `listFiscalYears`).
const fy = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: () => fy.list() }));
// Story 81-5b (AC-1) — les codes TVA et les réglages TVA (champ « Code TVA par défaut »). Par
// défaut : jeu installé, société non inscrite — champ masqué, corps inchangés.
const vat = vi.hoisted(() => ({ codes: vi.fn(), settings: vi.fn() }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: (date?: string) => vat.codes(date) }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: () => vat.settings() }));

import Page from './+page.svelte';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';

function account(overrides: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id: 42,
		companyId: 1,
		number: '6500',
		name: 'Frais de bureau',
		accountType: 'Expense',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	};
}

/** Le 409 que rend l'API quand le compte porte des écritures. */
function accountHasEntries(details: Record<string, unknown>) {
	return {
		code: 'ACCOUNT_HAS_ENTRIES',
		message: 'Ce compte porte des écritures.',
		status: 409,
		details,
	};
}

const IMPACT = {
	entryCount: 3,
	closedFiscalYears: ['Exercice 2025'],
	fromType: 'Expense',
	toType: 'Asset',
};

/** Ouvre la boîte de modification du compte 6500 et soumet. */
async function openEditAndSubmit() {
	const edit = await screen.findByTestId('account-row-6500-edit-button');
	await fireEvent.click(edit);
	const submit = await screen.findByTestId('account-edit-dialog-submit');
	await fireEvent.click(submit);
}

/**
 * Story 81-5b — un code TVA tel que le rend `GET /vat-codes`. Genre `purchase` (81-1d) : parmi
 * les principales du sélecteur pour un compte de charge ou d'actif, sans dépliage.
 */
function VAT_CODE(id: number, active = true) {
	return {
		id,
		code: `C${id}`,
		label: `Libellé ${id}`,
		kind: 'purchase',
		formBox: 400,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active,
		version: 1,
		inUse: false,
		equivalences: [],
	};
}

/** L'exercice que résout `{ today: true }` (celui du jour, sinon le plus récent). */
const EXERCICE = { id: 1, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' };

beforeEach(() => {
	fetchAccountsMock.mockReset();
	updateAccountMock.mockReset();
	downloadExportMock.mockReset();
	downloadExportMock.mockResolvedValue(undefined);
	fetchAccountsMock.mockResolvedValue([account()]);
	resetLinkPeriodCache();
	fy.list.mockReset();
	fy.list.mockResolvedValue([EXERCICE]);
	vat.codes.mockReset();
	vat.settings.mockReset();
	vat.codes.mockResolvedValue([VAT_CODE(5), VAT_CODE(6, false)]);
	vat.settings.mockResolvedValue({ registrations: [], years: [], rules: [] });
	createAccountMock.mockReset();
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});

afterEach(async () => {
	await authState.logout();
});

describe('retypage d’un compte mouvementé — avertissement bloquant', () => {
	it('un 409 ACCOUNT_HAS_ENTRIES ouvre l’avertissement et nomme les exercices clos', async () => {
		updateAccountMock.mockRejectedValue(accountHasEntries(IMPACT));

		render(Page);
		await openEditAndSubmit();

		// L'avertissement s'ouvre — et ce n'est pas un message d'erreur, c'est
		// une question posée à l'utilisateur.
		expect(await screen.findByTestId('account-retype-dialog-confirm')).toBeTruthy();
		// Et il NOMME les exercices clos : c'est tout l'écart entre un
		// avertissement bloquant et un refus sec.
		expect(await screen.findByTestId('account-retype-closed-years')).toBeTruthy();
	});

	it('sans exercice clos, l’avertissement s’ouvre mais ne prétend pas en nommer', async () => {
		updateAccountMock.mockRejectedValue(
			accountHasEntries({ ...IMPACT, closedFiscalYears: [] })
		);

		render(Page);
		await openEditAndSubmit();

		expect(await screen.findByTestId('account-retype-dialog-confirm')).toBeTruthy();
		expect(screen.queryByTestId('account-retype-closed-years')).toBeNull();
	});

	it('confirmer rejoue la requête AVEC confirmAccountRetype', async () => {
		updateAccountMock
			.mockRejectedValueOnce(accountHasEntries(IMPACT))
			.mockResolvedValueOnce(account({ accountType: 'Asset', version: 2 }));

		render(Page);
		await openEditAndSubmit();

		const confirm = await screen.findByTestId('account-retype-dialog-confirm');
		await fireEvent.click(confirm);

		await waitFor(() => expect(updateAccountMock).toHaveBeenCalledTimes(2));

		// Le premier appel ne porte PAS le drapeau, le second si : c'est
		// exactement le contrat de l'avertissement bloquant.
		const [, premier] = updateAccountMock.mock.calls[0];
		const [, second] = updateAccountMock.mock.calls[1];
		expect((premier as Record<string, unknown>).confirmAccountRetype).toBeUndefined();
		expect((second as Record<string, unknown>).confirmAccountRetype).toBe(true);
	});

	it('renoncer ne rejoue RIEN', async () => {
		updateAccountMock.mockRejectedValue(accountHasEntries(IMPACT));

		render(Page);
		await openEditAndSubmit();

		const cancel = await screen.findByTestId('account-retype-dialog-cancel');
		await fireEvent.click(cancel);

		// Un seul appel : celui qui a été refusé. Le compte n'est pas retypé.
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalledTimes(1));
	});

	it('un details illisible retombe sur le message générique, sans avertissement à trous', async () => {
		// `entryCount` n'est pas un nombre : `readRetypeImpact` rend `null`.
		updateAccountMock.mockRejectedValue(accountHasEntries({ entryCount: 'beaucoup' }));

		render(Page);
		await openEditAndSubmit();

		await waitFor(() =>
			expect(screen.queryByTestId('account-retype-dialog-confirm')).toBeNull()
		);
		// Et le message du serveur est affiché tel quel plutôt qu'un
		// « undefined écriture(s) ».
		expect(await screen.findByText('Ce compte porte des écritures.')).toBeTruthy();
	});
});

// Story 33-8 (#486, AC-8) — archiver un compte désigné dans les paramètres.
describe('archivage d’un compte désigné — avertissement, puis confirmation', () => {
	function designated(settings: unknown) {
		return {
			code: 'ACCOUNT_DESIGNATED_IN_SETTINGS',
			message: 'Ce compte est désigné.',
			status: 409,
			details: { settings },
		};
	}

	async function openAndConfirm() {
		await fireEvent.click(await screen.findByTestId('account-row-6500-archive-button'));
		await fireEvent.click(await screen.findByTestId('account-archive-dialog-confirm'));
	}

	beforeEach(() => {
		archiveAccountMock.mockReset();
		vi.mocked(toast.error).mockClear();
	});

	it('Administrateur : les réglages par leur libellé, le lien, et la confirmation archive', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated(['discount', 'vatPayable']));
		archiveAccountMock.mockResolvedValueOnce(account({ active: false }));
		render(Page);
		await openAndConfirm();

		const items = await screen.findAllByTestId('account-archive-designated-setting');
		expect(items[0].textContent).toContain("Compte d'escompte accordé");
		expect(items[1].textContent).toContain('Compte TVA due (Passif)');
		expect(screen.getByTestId('account-archive-designated-link').getAttribute('href')).toBe(
			'/settings/invoicing',
		);
		expect(screen.queryByTestId('account-archive-designated-admin-only')).toBeNull();
		expect(toast.error).not.toHaveBeenCalled();
		expect(archiveAccountMock).toHaveBeenCalledWith(42, { version: 1 });

		await fireEvent.click(screen.getByTestId('account-archive-dialog-anyway'));
		await waitFor(() => expect(archiveAccountMock).toHaveBeenCalledTimes(2));
		expect(archiveAccountMock).toHaveBeenLastCalledWith(42, {
			version: 1,
			confirmDesignated: true,
		});
		await waitFor(() =>
			expect(screen.queryByTestId('account-archive-designated')).toBeNull(),
		);
	});

	// Story 94-1 (#1825, AC-8) — le compte de produit des frais de rappel s'affiche par son libellé.
	it('frais de rappel : « Compte de produit des frais de rappel », jamais le code brut', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated(['dunningFeeIncome']));
		render(Page);
		await openAndConfirm();
		const items = await screen.findAllByTestId('account-archive-designated-setting');
		expect(items).toHaveLength(1);
		expect(items[0].textContent).toContain('Compte de produit des frais de rappel');
		expect(items[0].textContent).not.toContain('dunningFeeIncome');
	});

	// Story 119-6 (#1931) — le lien mène à l'écran du réglage. MUTATION : lien fixe ; `else` au lieu des deux.
	for (const [reglages, facturation, rappels] of [
		[['dunningFeeIncome'], false, true],
		[['receivable'], true, false],
		[['receivable', 'dunningFeeIncome'], true, true],
		[[], true, false],
	] as const) {
		it(`liens pour [${reglages.join(', ')}]`, async () => {
			archiveAccountMock.mockRejectedValueOnce(designated([...reglages]));
			render(Page);
			await openAndConfirm();
			await screen.findByTestId('account-archive-designated');
			const href = (id: string) => screen.queryByTestId(id)?.getAttribute('href') ?? null;
			expect(href('account-archive-designated-link')).toBe(facturation ? '/settings/invoicing' : null);
			expect(href('account-archive-designated-link-dunning')).toBe(rappels ? '/settings/dunning' : null);
			if (rappels) {
				expect(screen.getByTestId('account-archive-designated-link-dunning').textContent).toContain(
					'Modifier les réglages des rappels',
				);
			}
		});
	}

	it('Comptable, frais de rappel : aucun des deux liens', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'compta', role: 'Comptable', expiresIn: 3600 });
		archiveAccountMock.mockRejectedValueOnce(designated(['receivable', 'dunningFeeIncome']));
		render(Page);
		await openAndConfirm();
		await screen.findByTestId('account-archive-designated-admin-only');
		expect(screen.queryByTestId('account-archive-designated-link')).toBeNull();
		expect(screen.queryByTestId('account-archive-designated-link-dunning')).toBeNull();
	});

	it('Comptable : aucun lien, le texte « Un administrateur… », et sa confirmation archive', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'compta', role: 'Comptable', expiresIn: 3600 });
		archiveAccountMock.mockRejectedValueOnce(designated(['rounding']));
		archiveAccountMock.mockResolvedValueOnce(account({ active: false }));
		render(Page);
		await openAndConfirm();

		await screen.findByTestId('account-archive-designated');
		expect(screen.queryByTestId('account-archive-designated-link')).toBeNull();
		expect(screen.getByTestId('account-archive-designated-admin-only')).toBeTruthy();

		await fireEvent.click(screen.getByTestId('account-archive-dialog-anyway'));
		await waitFor(() =>
			expect(archiveAccountMock).toHaveBeenLastCalledWith(42, {
				version: 1,
				confirmDesignated: true,
			}),
		);
	});

	it('un 409 de version garde son message, sans liste ni confirmation', async () => {
		archiveAccountMock.mockRejectedValueOnce({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'conflit',
			status: 409,
		});
		render(Page);
		await openAndConfirm();
		// Story 98-7 (#1893, AC11) : l'erreur s'affiche DANS le dialogue resté ouvert, sans toast.
		const alerte = await screen.findByTestId('account-archive-error');
		expect(alerte.getAttribute('role')).toBe('alert');
		expect(alerte.textContent).toContain('Les données ont été modifiées. Rechargez la page.');
		expect(toast.error).not.toHaveBeenCalled();
		expect(screen.queryByTestId('account-archive-designated')).toBeNull();
		expect(screen.queryByTestId('account-archive-dialog-anyway')).toBeNull();
		// Les boutons restent (le dialogue n'est pas fermé).
		expect(screen.getByTestId('account-archive-dialog-confirm')).toBeTruthy();
		expect(screen.getByTestId('account-archive-dialog-cancel')).toBeTruthy();
	});

	it('une autre erreur (serveur) s’affiche dans le dialogue ; la nouvelle tentative l’efface (AC11)', async () => {
		archiveAccountMock.mockRejectedValueOnce({ code: 'INTERNAL', message: 'Panne serveur', status: 500 });
		archiveAccountMock.mockResolvedValueOnce(account({ active: false }));
		render(Page);
		await openAndConfirm();
		const alerte = await screen.findByTestId('account-archive-error');
		expect(alerte.textContent).toContain('Panne serveur');
		expect(alerte.textContent).not.toContain('Rechargez');
		expect(toast.error).not.toHaveBeenCalled();
		// Nouvelle tentative : l'alerte part dès le début de `submitArchive`.
		await fireEvent.click(screen.getByTestId('account-archive-dialog-confirm'));
		await waitFor(() => expect(screen.queryByTestId('account-archive-error')).toBeNull());
	});

	it('l’erreur ne survit ni à Annuler ni à l’ouverture de l’archivage d’un autre compte (AC11)', async () => {
		fetchAccountsMock.mockResolvedValue([
			account(),
			account({ id: 43, number: '6510', name: 'Autre frais' }),
		]);
		archiveAccountMock.mockRejectedValueOnce({ code: 'INTERNAL', message: 'Panne serveur', status: 500 });
		render(Page);
		await openAndConfirm();
		expect((await screen.findByTestId('account-archive-error')).textContent).toContain('Panne serveur');
		await fireEvent.click(screen.getByTestId('account-archive-dialog-cancel'));
		await waitFor(() => expect(screen.queryByTestId('account-archive-error')).toBeNull());
		// Archivage d'un autre compte : aucune trace de l'erreur précédente.
		await fireEvent.click(await screen.findByTestId('account-row-6510-archive-button'));
		await screen.findByTestId('account-archive-dialog-confirm');
		expect(screen.queryByTestId('account-archive-error')).toBeNull();
	});

	it('une erreur inattendue (non ApiError) s’affiche aussi dans le dialogue (AC11)', async () => {
		archiveAccountMock.mockRejectedValueOnce(new Error('boom'));
		render(Page);
		await openAndConfirm();
		const alerte = await screen.findByTestId('account-archive-error');
		expect(alerte.textContent).toContain('Erreur inattendue.');
		expect(toast.error).not.toHaveBeenCalled();
	});

	// Revue P1 (A L-2) : le Comptable n'est jamais enfermé, même si `details` est illisible.
	it('details illisible : le message du serveur, sans liste, et la confirmation reste offerte', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated('receivable'));
		archiveAccountMock.mockResolvedValueOnce(account({ active: false }));
		render(Page);
		await openAndConfirm();
		const avis = await screen.findByTestId('account-archive-designated');
		expect(avis.textContent).toContain('Ce compte est désigné.');
		expect(screen.queryByTestId('account-archive-designated-setting')).toBeNull();
		await fireEvent.click(screen.getByTestId('account-archive-dialog-anyway'));
		await waitFor(() =>
			expect(archiveAccountMock).toHaveBeenLastCalledWith(42, {
				version: 1,
				confirmDesignated: true,
			}),
		);
	});

	// Revues P2 à P4 : une règle générale, dite une fois et sans condition, pour tout
	// réglage, décompte TVA compris (son compte reçoit à la main le décompte et le paiement
	// à l'AFC, que la garde refuse aussi).
	it('les réglages par leur seul libellé, la règle générale une fois', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated(['receivable', 'vatDecompte', 'payable']));
		render(Page);
		await openAndConfirm();
		const items = await screen.findAllByTestId('account-archive-designated-setting');
		expect(items.map((i) => i.textContent?.trim())).toEqual([
			'Compte créance client (Actif)',
			'Compte de décompte TVA (Passif)',
			'Compte créanciers (Passif)',
		]);
		const regle = screen.getByTestId('account-archive-designated-effect').textContent ?? '';
		expect(regle).toBe(
			'Tant que ce compte est archivé, toute écriture qui l’emploie est refusée, y compris sur une pièce déjà validée. Pour lever le blocage, réactivez-le.',
		);
		expect(screen.getAllByTestId('account-archive-designated-effect')).toHaveLength(1);
		expect(screen.queryByTestId('account-archive-designated-vat-decompte')).toBeNull();
		const avis = screen.getByTestId('account-archive-designated');
		expect(avis.getAttribute('role')).toBe('alert');
	});

	// Revue P4 (F1) : le décompte TVA seul n'a plus d'exception, la règle vaut pour lui.
	it('le décompte TVA seul : la règle générale, sans autre phrase', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated(['vatDecompte']));
		render(Page);
		await openAndConfirm();
		await screen.findByTestId('account-archive-designated-effect');
		expect(screen.queryByTestId('account-archive-designated-vat-decompte')).toBeNull();
	});

	it('details illisible : la règle générale reste dite', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated('receivable'));
		render(Page);
		await openAndConfirm();
		await screen.findByTestId('account-archive-designated');
		expect(screen.getByTestId('account-archive-designated-effect')).toBeTruthy();
	});

	it('rouvrir le dialogue repart de la première question', async () => {
		archiveAccountMock.mockRejectedValueOnce(designated(['discount']));
		render(Page);
		await openAndConfirm();
		await screen.findByTestId('account-archive-designated');
		await fireEvent.click(screen.getByTestId('account-archive-dialog-cancel'));
		await fireEvent.click(await screen.findByTestId('account-row-6500-archive-button'));
		await screen.findByTestId('account-archive-dialog-confirm');
		expect(screen.queryByTestId('account-archive-designated')).toBeNull();
	});
});

// Story 34-11a2 (#972 ; revue P1, A9) — le retypage refusé d'un compte lié à un compte bancaire
// s'affiche tel que le serveur le formule (il nomme le compte bancaire), sans ouvrir
// l'avertissement de retypage : aucune confirmation ne le lève.
describe('retypage d’un compte lié à un compte bancaire', () => {
	it('un 409 ACCOUNT_LINKED_TO_BANK_ACCOUNT s’affiche, sans avertissement de retypage', async () => {
		updateAccountMock.mockRejectedValue({
			code: 'ACCOUNT_LINKED_TO_BANK_ACCOUNT',
			message: 'Ce compte est lié au compte bancaire « Visa — Personnel », qui n’admet pas ce type.',
			status: 409,
			details: { bankAccountId: 7, bankAccountName: 'Visa — Personnel' },
		});
		render(Page);
		await openEditAndSubmit();
		expect((await screen.findByRole('alert')).textContent).toContain('Visa — Personnel');
		expect(screen.queryByTestId('account-retype-dialog-confirm')).toBeNull();
	});
});

/** Une promesse tenue en suspens, résolue à la demande. */
function deferred<T>() {
	let resolve!: (v: T) => void;
	const promise = new Promise<T>((r) => (resolve = r));
	return { promise, resolve };
}

const GRAND_LIVRE = (id: number) =>
	`/reports?tab=general-ledger&accountId=${id}&from=2026-01-01&to=2026-12-31`;

describe('Story 56-4 (AC-1) — un compte du plan comptable ouvre son grand livre de l’exercice courant', () => {
	it('le numéro et le nom forment le lien, avec leurs `data-testid` et leur mise en forme (mutation : pas de lien)', async () => {
		render(Page);
		// Le repli rend les mêmes `<span>` sans lien, puis le lien les remplace : l'élément se relit.
		const lien = () => screen.getByTestId('account-row-6500-number').closest('a');
		await waitFor(() => expect(lien()).not.toBeNull());
		const a = lien()!;
		const numero = screen.getByTestId('account-row-6500-number');
		expect(a.getAttribute('href')).toBe(GRAND_LIVRE(42));
		expect(a.getAttribute('title')).toBe('Voir le détail dans le grand livre');
		// Les deux `<span>` d'aujourd'hui sont le contenu du lien, avec leurs classes.
		expect(screen.getByTestId('account-row-6500-name').closest('a')).toBe(a);
		expect(numero.className).toContain('font-mono');
		expect(screen.getByTestId('account-row-6500-name').className).toContain('truncate');
		// Le `gap-3` et la troncature restent possibles : le lien est un conteneur flexible.
		for (const c of ['flex', 'items-center', 'gap-3', 'min-w-0']) expect(a.className.split(' ')).toContain(c);
		expect(screen.getByTestId('account-row-6500-name').textContent).toBe('Frais de bureau');
	});

	it('un compte archivé est lié aussi (son grand livre existe)', async () => {
		fetchAccountsMock.mockResolvedValue([account({ id: 77, number: '6510', name: 'Ancien', active: false })]);
		render(Page);
		await waitFor(() =>
			expect(screen.getByTestId('account-row-6510-number').closest('a')?.getAttribute('href')).toBe(GRAND_LIVRE(77)),
		);
	});

	it('un compte non imputable est lié aussi (il peut porter un solde)', async () => {
		fetchAccountsMock.mockResolvedValue([account({ id: 78, number: '6000', name: 'Groupe', postable: false })]);
		render(Page);
		await waitFor(() =>
			expect(screen.getByTestId('account-row-6000-number').closest('a')?.getAttribute('href')).toBe(GRAND_LIVRE(78)),
		);
	});

	it('une espace sépare le numéro du nom, dans le repli sans lien comme dans le lien (revue P1, R1-5 ; mutation : `<span>` accolés)', async () => {
		const exercices = deferred<unknown[]>();
		fy.list.mockReturnValue(exercices.promise);
		render(Page);
		const numero = await screen.findByTestId('account-row-6500-number');
		// Le repli : un `<span>` en ligne, où « 6500Frais de bureau » se lirait accolé.
		expect(numero.parentElement!.textContent).toBe('6500 Frais de bureau');
		exercices.resolve([EXERCICE]);
		await waitFor(() => expect(screen.getByTestId('account-row-6500-number').closest('a')).not.toBeNull());
		expect(screen.getByTestId('account-row-6500-number').closest('a')!.textContent).toBe('6500 Frais de bureau');
	});

	it('avant la résolution de l’exercice : les `data-testid` sont là, sans `<a>` ; puis le lien', async () => {
		const exercices = deferred<unknown[]>();
		fy.list.mockReturnValue(exercices.promise);
		render(Page);
		await screen.findByTestId('account-row-6500-number');
		expect(screen.getByTestId('account-row-6500-name')).toBeTruthy();
		expect(screen.getByTestId('account-row-6500').querySelector('a')).toBeNull();
		exercices.resolve([EXERCICE]);
		await waitFor(() =>
			expect(screen.getByTestId('account-row-6500-number').closest('a')?.getAttribute('href')).toBe(GRAND_LIVRE(42)),
		);
	});
});

describe('Story 56-4 (AC-2) — le filtre « archivés » revient au Retour (`snapshot`)', () => {
	type Snap = { capture: () => unknown; restore: (v: unknown) => void };
	const snapOf = (r: { component: unknown }) => (r.component as { snapshot: Snap }).snapshot;
	const ARCHIVE = account({ id: 77, number: '6510', name: 'Ancien', active: false });

	it('capture rend la case', async () => {
		const r = render(Page);
		await screen.findByTestId('account-row-6500');
		expect(snapOf(r).capture()).toEqual({ showArchived: false });
		await fireEvent.click(screen.getByTestId('account-show-archived-toggle'));
		expect(snapOf(r).capture()).toEqual({ showArchived: true });
	});

	it('cocher « Afficher les comptes archivés » ne lance qu’une lecture (revue P1, issue 2 du Dev Agent Record ; mutation : `onchange` qui relit aussi)', async () => {
		render(Page);
		await screen.findByTestId('account-row-6500');
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(1));
		await fireEvent.click(screen.getByTestId('account-show-archived-toggle'));
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledWith(true));
		await new Promise((res) => setTimeout(res, 0));
		expect(fetchAccountsMock).toHaveBeenCalledTimes(2);
	});

	it('cocher « Afficher les comptes archivés » ne relit pas la société (revue P2, R2-2 ; mutation : société lue dans l’effet de la liste)', async () => {
		company.reads = 0;
		render(Page);
		await screen.findByTestId('account-row-6500');
		await waitFor(() => expect(company.reads).toBe(1));
		await fireEvent.click(screen.getByTestId('account-show-archived-toggle'));
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledWith(true));
		await new Promise((res) => setTimeout(res, 0));
		expect(company.reads).toBe(1);
	});

	it('restore({ showArchived: true }) coche la case et recharge avec les archivés (mutation : restore sans effet)', async () => {
		fetchAccountsMock.mockImplementation(async (a) => (a ? [account(), ARCHIVE] : [account()]));
		const r = render(Page);
		await screen.findByTestId('account-row-6500');
		snapOf(r).restore({ showArchived: true });
		expect(await screen.findByTestId('account-row-6510')).toBeTruthy();
		expect(fetchAccountsMock).toHaveBeenCalledWith(true);
		expect((screen.getByTestId('account-show-archived-toggle') as HTMLInputElement).checked).toBe(true);
	});

	it('la réponse du montage, arrivée APRÈS celle du restore, est ignorée (mutation : numéro de séquence retiré)', async () => {
		const montage = deferred<AccountResponse[]>();
		const retour = deferred<AccountResponse[]>();
		fetchAccountsMock.mockImplementation((a) => (a ? retour.promise : montage.promise));
		const r = render(Page);
		snapOf(r).restore({ showArchived: true });
		retour.resolve([account(), ARCHIVE]);
		expect(await screen.findByTestId('account-row-6510')).toBeTruthy();
		montage.resolve([account()]);
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.queryByTestId('account-row-6510')).not.toBeNull();
	});
});

describe('Story 81-5b (AC-1) — le code TVA par défaut d’un compte', () => {
	const INSCRITE = { registrations: [{ id: 1 }], years: [], rules: [] };
	const AVEC_DEFAUT = account({ defaultVatCodeId: 5 });

	async function openEdit() {
		await fireEvent.click(await screen.findByTestId('account-row-6500-edit-button'));
		await screen.findByTestId('account-edit-dialog-submit');
	}

	/** Laisse arriver les deux lectures (codes, réglages). */
	async function lecturesArrivees() {
		await waitFor(() => expect(vat.codes).toHaveBeenCalled());
		await waitFor(() => expect(vat.settings).toHaveBeenCalled());
		await new Promise((res) => setTimeout(res, 0));
	}

	/** Le dernier corps envoyé au `PUT`. */
	function putBody(): Record<string, unknown> {
		return updateAccountMock.mock.calls.at(-1)![1] as Record<string, unknown>;
	}

	/** Choisit un rôle dans le sélecteur (bits-ui : `pointerup`, cf. `users-roles-page.test.ts`). */
	async function chooseRole(prefix: 'create' | 'edit', label: string) {
		const trigger = document.querySelector(`#${prefix}-role`) as HTMLElement;
		await fireEvent.click(trigger);
		await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
		const option = await waitFor(() => {
			const o = Array.from(document.querySelectorAll('[role="option"]')).find(
				(e) => e.textContent?.trim() === label,
			);
			if (!o) throw new Error(`entrée ${label} absente`);
			return o as HTMLElement;
		});
		await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse' });
	}

	/** Le champ du code par défaut (sélecteur de code TVA, 81-1d). */
	const champVat = (prefix: 'create' | 'edit') =>
		screen.findByTestId(`account-${prefix}-dialog-vat-default-vat-code`) as Promise<HTMLInputElement>;

	/** Choisit une entrée du sélecteur à la souris : `option-C5`, ou `none` pour « Aucune ». */
	async function choisirCode(prefix: 'create' | 'edit', entree: string) {
		await fireEvent.click(await champVat(prefix));
		await fireEvent.mouseDown(screen.getByTestId(`account-${prefix}-dialog-vat-default-vat-code-${entree}`));
	}

	async function fillCreate() {
		await fireEvent.click(await screen.findByTestId('account-create-button'));
		await fireEvent.input(document.querySelector('#create-number')!, { target: { value: '3200' } });
		await fireEvent.input(document.querySelector('#create-name')!, { target: { value: 'Ventes B' } });
	}

	it('création avec un code : la clé part ; sans code : absente', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		createAccountMock.mockResolvedValue(account());
		render(Page);
		await lecturesArrivees();
		await fillCreate();
		await choisirCode('create', 'option-C5');
		await fireEvent.click(screen.getByTestId('account-create-dialog-submit'));
		await waitFor(() => expect(createAccountMock).toHaveBeenCalledTimes(1));
		expect(createAccountMock.mock.calls[0][0]).toMatchObject({ defaultVatCodeId: 5 });

		await fillCreate();
		await fireEvent.click(screen.getByTestId('account-create-dialog-submit'));
		await waitFor(() => expect(createAccountMock).toHaveBeenCalledTimes(2));
		expect(createAccountMock.mock.calls[1][0]).not.toHaveProperty('defaultVatCodeId');
	});

	it('refus VALIDATION_ERROR nommant defaultVatCodeId à la création : message au pied du formulaire', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		createAccountMock.mockRejectedValue({
			code: 'VALIDATION_ERROR',
			message: 'Le champ defaultVatCodeId désigne un code inconnu.',
			status: 400,
		});
		render(Page);
		await lecturesArrivees();
		await fillCreate();
		await choisirCode('create', 'option-C5');
		await fireEvent.click(screen.getByTestId('account-create-dialog-submit'));
		const alertes = await screen.findAllByRole('alert');
		expect(alertes.some((a) => a.textContent?.includes('defaultVatCodeId désigne un code inconnu'))).toBe(true);
	});

	it('modification qui retire le défaut : `defaultVatCodeId: null`', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		fetchAccountsMock.mockResolvedValue([AVEC_DEFAUT]);
		updateAccountMock.mockResolvedValue(AVEC_DEFAUT);
		render(Page);
		await lecturesArrivees();
		await openEdit();
		expect((await champVat('edit')).value).toBe('Libellé 5 (C5 · 400)');
		await choisirCode('edit', 'none');
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalled());
		expect(putBody()).toMatchObject({ defaultVatCodeId: null });
	});

	it('modification d’un autre champ : la clé est absente du corps (mutation : clé toujours envoyée)', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		fetchAccountsMock.mockResolvedValue([AVEC_DEFAUT]);
		updateAccountMock.mockResolvedValue(AVEC_DEFAUT);
		render(Page);
		await lecturesArrivees();
		await openEdit();
		await fireEvent.input(document.querySelector('#edit-name')!, { target: { value: 'Autre nom' } });
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalled());
		expect(putBody()).not.toHaveProperty('defaultVatCodeId');
	});

	it('liste des codes en échec : champ masqué et clé absente, même sur un compte qui porte un défaut (C-5-8)', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		vat.codes.mockRejectedValue(new Error('panne'));
		fetchAccountsMock.mockResolvedValue([AVEC_DEFAUT]);
		updateAccountMock.mockResolvedValue(AVEC_DEFAUT);
		render(Page);
		await lecturesArrivees();
		await openEdit();
		// Identifiant du sélecteur (81-1d) : l'ancien `…-dialog-vat-default` ne prouverait plus rien.
		expect(screen.queryByTestId('account-edit-dialog-vat-default-vat-code')).toBeNull();
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalled());
		expect(putBody()).not.toHaveProperty('defaultVatCodeId');
	});

	it('société non inscrite, jeu installé : champ masqué à la création et à la modification, clé absente', async () => {
		updateAccountMock.mockResolvedValue(account());
		render(Page);
		await lecturesArrivees();
		await openEdit();
		expect(screen.queryByTestId('account-edit-dialog-vat-default-vat-code')).toBeNull();
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalled());
		expect(putBody()).not.toHaveProperty('defaultVatCodeId');
		await fireEvent.click(await screen.findByTestId('account-create-button'));
		await screen.findByTestId('account-create-dialog-submit');
		expect(screen.queryByTestId('account-create-dialog-vat-default-vat-code')).toBeNull();
	});

	it('société non inscrite, compte qui porte un défaut : champ affiché (pour le voir et le retirer)', async () => {
		fetchAccountsMock.mockResolvedValue([AVEC_DEFAUT]);
		render(Page);
		await lecturesArrivees();
		await openEdit();
		expect((await champVat('edit')).value).toBe('Libellé 5 (C5 · 400)');
	});

	it('rôle de TVA choisi sur un compte qui porte un défaut : champ désactivé et vidé, corps à rôle et `null`', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		fetchAccountsMock.mockResolvedValue([AVEC_DEFAUT]);
		updateAccountMock.mockResolvedValue(AVEC_DEFAUT);
		render(Page);
		await lecturesArrivees();
		await openEdit();
		const champ = await champVat('edit');
		await chooseRole('edit', 'TVA due');
		await waitFor(() => expect(champ.disabled).toBe(true));
		expect(champ.value).toBe('Aucune');
		expect(screen.getByTestId('account-edit-dialog-vat-default-vat-code-hint')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalled());
		expect(putBody()).toMatchObject({ role: 'VatPayable', defaultVatCodeId: null });
	});

	it('même rôle, liste des codes en échec : la clé reste absente (mutation : `shown` ignoré à l’envoi)', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		vat.codes.mockRejectedValue(new Error('panne'));
		fetchAccountsMock.mockResolvedValue([AVEC_DEFAUT]);
		updateAccountMock.mockResolvedValue(AVEC_DEFAUT);
		render(Page);
		await lecturesArrivees();
		await openEdit();
		await chooseRole('edit', 'TVA due');
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		await waitFor(() => expect(updateAccountMock).toHaveBeenCalled());
		expect(putBody()).toMatchObject({ role: 'VatPayable' });
		expect(putBody()).not.toHaveProperty('defaultVatCodeId');
	});

	it('refus du serveur : le message au pied du formulaire, tel quel', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		updateAccountMock.mockRejectedValue({
			code: 'VAT_DEFAULT_ON_VAT_ACCOUNT',
			message: 'Un compte de TVA ne porte pas de code par défaut.',
			status: 400,
			details: { accountId: 42 },
		});
		render(Page);
		await lecturesArrivees();
		await openEdit();
		await fireEvent.click(screen.getByTestId('account-edit-dialog-submit'));
		const alertes = await screen.findAllByRole('alert');
		expect(alertes.some((a) => a.textContent?.includes('Un compte de TVA ne porte pas de code par défaut.'))).toBe(true);
	});

	it('réglages arrivés dialogue ouvert : le champ paraît à leur arrivée (lecture en vol → masqué)', async () => {
		const reglages = deferred<typeof INSCRITE>();
		vat.settings.mockReturnValue(reglages.promise);
		render(Page);
		await waitFor(() => expect(vat.codes).toHaveBeenCalled());
		await new Promise((res) => setTimeout(res, 0));
		await fireEvent.click(await screen.findByTestId('account-create-button'));
		await screen.findByTestId('account-create-dialog-submit');
		expect(screen.queryByTestId('account-create-dialog-vat-default-vat-code')).toBeNull();
		reglages.resolve(INSCRITE);
		expect(await screen.findByTestId('account-create-dialog-vat-default-vat-code')).toBeTruthy();
	});

	it('81-1d (AC-5) : codes en vol, champ masqué ; codes lus à la date du jour de Zurich, champ affiché', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		const codes = deferred<ReturnType<typeof VAT_CODE>[]>();
		vat.codes.mockReturnValue(codes.promise);
		render(Page);
		await waitFor(() => expect(vat.settings).toHaveBeenCalled());
		// La date passée au serveur : une date stockable (celle du jour de Zurich), jamais absente.
		expect(vat.codes.mock.calls[0][0]).toMatch(/^\d{4}-\d{2}-\d{2}$/);
		await fireEvent.click(await screen.findByTestId('account-create-button'));
		await screen.findByTestId('account-create-dialog-submit');
		expect(screen.queryByTestId('account-create-dialog-vat-default-vat-code')).toBeNull();
		codes.resolve([VAT_CODE(5)]);
		expect(await screen.findByTestId('account-create-dialog-vat-default-vat-code')).toBeTruthy();
	});

	it('cocher « Afficher les archivés » ne relit ni les codes ni les réglages (mutation : lectures dans l’effet de la liste)', async () => {
		render(Page);
		await lecturesArrivees();
		await fireEvent.click(screen.getByTestId('account-show-archived-toggle'));
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledWith(true));
		await new Promise((res) => setTimeout(res, 0));
		expect(vat.codes).toHaveBeenCalledTimes(1);
		expect(vat.settings).toHaveBeenCalledTimes(1);
	});

	it('Consultation : aucune des deux lectures (mutation : lectures pour tout rôle)', async () => {
		await authState.logout();
		authState.login({ userId: '3', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		render(Page);
		await screen.findByTestId('account-row-6500');
		await new Promise((res) => setTimeout(res, 0));
		expect(vat.codes).not.toHaveBeenCalled();
		expect(vat.settings).not.toHaveBeenCalled();
	});
});

describe('Story 82-3a (AC-7) — le bouton « Codes TVA par défaut »', () => {
	const INSCRITE = { registrations: [{ id: 1 }], years: [], rules: [] };
	const bouton = () => screen.queryByTestId('account-vat-defaults-button');

	async function lecturesArrivees() {
		await screen.findByTestId('account-row-6500');
		await waitFor(() => expect(vat.codes).toHaveBeenCalled());
		await waitFor(() => expect(vat.settings).toHaveBeenCalled());
		await new Promise((res) => setTimeout(res, 0));
	}

	it('société inscrite, code actif : le bouton, vers la page', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		render(Page);
		await lecturesArrivees();
		expect(bouton()?.getAttribute('href')).toBe('/accounts/vat-defaults');
	});

	it('société non inscrite : aucun bouton (le jeu installé ne suffit pas)', async () => {
		render(Page);
		await lecturesArrivees();
		expect(bouton()).toBeNull();
	});

	it('inscription en vol : aucun bouton', async () => {
		const reglages = deferred<typeof INSCRITE>();
		vat.settings.mockReturnValue(reglages.promise);
		render(Page);
		await screen.findByTestId('account-row-6500');
		await waitFor(() => expect(vat.codes).toHaveBeenCalled());
		await new Promise((res) => setTimeout(res, 0));
		expect(bouton()).toBeNull();
		reglages.resolve(INSCRITE);
		await waitFor(() => expect(bouton()).not.toBeNull());
	});

	it('inscription illisible (lecture en échec) : le bouton (règle de showVatCodeField)', async () => {
		vat.settings.mockRejectedValue(new Error('panne'));
		render(Page);
		await lecturesArrivees();
		expect(bouton()).not.toBeNull();
	});

	it('liste des codes en échec, ou aucun code actif : aucun bouton', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		vat.codes.mockRejectedValue(new Error('panne'));
		const premier = render(Page);
		await lecturesArrivees();
		expect(bouton()).toBeNull();
		premier.unmount();
		vat.codes.mockReset();
		vat.codes.mockResolvedValue([VAT_CODE(6, false)]);
		render(Page);
		await lecturesArrivees();
		expect(bouton()).toBeNull();
	});

	it('Consultation : aucun bouton', async () => {
		vat.settings.mockResolvedValue(INSCRITE);
		await authState.logout();
		authState.login({ userId: '3', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		render(Page);
		await screen.findByTestId('account-row-6500');
		await new Promise((res) => setTimeout(res, 0));
		expect(bouton()).toBeNull();
	});
});

// Story 100-1 (#2056) — imprimer (PDF) et exporter (CSV) le plan comptable.
describe('impression et export du plan', () => {
	const PRINT_CASE = 'account-print-include-archived';
	const snapOf = (r: { component: unknown }) =>
		(r.component as { snapshot: { restore: (v: unknown) => void } }).snapshot;

	it('la case d’impression n’est jamais cochée au chargement, même si « Afficher les comptes archivés » l’est (mutation : case liée à showArchived)', async () => {
		const r = render(Page);
		await screen.findByTestId('account-row-6500');
		snapOf(r).restore({ showArchived: true });
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledWith(true));
		expect((screen.getByTestId('account-show-archived-toggle') as HTMLInputElement).checked).toBe(true);
		expect((screen.getByTestId(PRINT_CASE) as HTMLInputElement).checked).toBe(false);
	});

	it('cocher « Afficher les comptes archivés » ne coche pas la case d’impression, et inversement', async () => {
		render(Page);
		await screen.findByTestId('account-row-6500');
		await fireEvent.click(screen.getByTestId('account-show-archived-toggle'));
		expect((screen.getByTestId(PRINT_CASE) as HTMLInputElement).checked).toBe(false);
		await fireEvent.click(screen.getByTestId('account-show-archived-toggle'));
		await fireEvent.click(screen.getByTestId(PRINT_CASE));
		expect((screen.getByTestId('account-show-archived-toggle') as HTMLInputElement).checked).toBe(false);
	});

	it('les deux boutons existent pour un rôle Consultation', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		render(Page);
		await screen.findByTestId('account-row-6500');
		expect(screen.getByTestId('account-print-pdf-button')).toBeTruthy();
		expect(screen.getByTestId('account-export-csv-button')).toBeTruthy();
		expect(screen.getByTestId(PRINT_CASE)).toBeTruthy();
		expect(screen.queryByTestId('account-create-button')).toBeNull();
	});

	it('le clic demande le bon format et le bon filtre (mutation : filtre ou format inversé)', async () => {
		render(Page);
		await screen.findByTestId('account-row-6500');
		await fireEvent.click(screen.getByTestId('account-print-pdf-button'));
		await waitFor(() => expect(downloadExportMock).toHaveBeenCalledWith('pdf', false));
		await fireEvent.click(screen.getByTestId(PRINT_CASE));
		await fireEvent.click(screen.getByTestId('account-export-csv-button'));
		await waitFor(() => expect(downloadExportMock).toHaveBeenCalledWith('csv', true));
		expect(downloadExportMock).toHaveBeenCalledTimes(2);
	});

	it('un clic ne part qu’une fois : les deux boutons sont désactivés pendant la demande (mutation : garde retirée)', async () => {
		const attente = deferred<void>();
		downloadExportMock.mockReturnValue(attente.promise);
		render(Page);
		await screen.findByTestId('account-row-6500');
		const pdf = screen.getByTestId('account-print-pdf-button') as HTMLButtonElement;
		const csv = screen.getByTestId('account-export-csv-button') as HTMLButtonElement;
		await fireEvent.click(pdf);
		await waitFor(() => expect(pdf.disabled).toBe(true));
		expect(csv.disabled).toBe(true);
		await fireEvent.click(pdf);
		await fireEvent.click(csv);
		expect(downloadExportMock).toHaveBeenCalledTimes(1);
		attente.resolve();
		await waitFor(() => expect(pdf.disabled).toBe(false));
		expect(csv.disabled).toBe(false);
	});

	it('un échec affiche le toast et rend la main, sans autre effet', async () => {
		downloadExportMock.mockRejectedValue(new Error('réseau'));
		vi.mocked(toast.error).mockClear();
		render(Page);
		await screen.findByTestId('account-row-6500');
		await fireEvent.click(screen.getByTestId('account-print-pdf-button'));
		await waitFor(() => expect(toast.error).toHaveBeenCalledTimes(1));
		expect(vi.mocked(toast.error).mock.calls[0][0]).toContain('plan comptable');
		await waitFor(() =>
			expect((screen.getByTestId('account-print-pdf-button') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(screen.getByTestId('account-row-6500')).toBeTruthy();
	});
});
