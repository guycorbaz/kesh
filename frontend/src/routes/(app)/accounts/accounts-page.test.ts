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
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

vi.mock('svelte-sonner', () => ({
	toast: { success: vi.fn(), error: vi.fn() },
}));

const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
const updateAccountMock = vi.fn();
const archiveAccountMock = vi.fn();
const downloadExportMock = vi.fn<(format: 'pdf' | 'csv', includeArchived: boolean) => Promise<void>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
	updateAccount: (id: number, req: unknown) => updateAccountMock(id, req),
	createAccount: vi.fn(),
	archiveAccount: (id: number, req: unknown) => archiveAccountMock(id, req),
	reactivateAccount: vi.fn(),
	downloadAccountsExport: (format: 'pdf' | 'csv', includeArchived: boolean) =>
		downloadExportMock(format, includeArchived),
}));
// Story 37-1 : la page lit la société (multi-devises) ; ici, une lecture qui
// échoue laisse l'écran du mono-devise, celui que ces tests exercent.
const company = vi.hoisted(() => ({ reads: 0 }));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: () => {
		company.reads += 1;
		return Promise.reject(new Error('non simulée'));
	},
}));
// Story 56-4 (AC-1) — le lien de chaque compte résout l'exercice du jour par la liste des exercices
// (`link-period.ts`, qui ne lit que `listFiscalYears`).
const fy = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: () => fy.list() }));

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
