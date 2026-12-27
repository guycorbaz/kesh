// Story 46-5b (AC-3 à AC-5, AC-8) — la page « Créer des groupes » : Confirmer
// inactif puis actif, Écarter et Revenir, refus du serveur affiché sans perdre
// l'état. Harnais calqué sur `accounts-page.test.ts` (mocks hoistés, `isApiError`
// réel : une erreur simulée porte `code` ET `status`).
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { toast } from 'svelte-sonner';

vi.mock('$app/environment', () => ({ browser: true }));
const gotoMock = vi.fn();
vi.mock('$app/navigation', () => ({ goto: (url: string) => gotoMock(url) }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
const applyGroupsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
	applyGroups: (req: unknown) => applyGroupsMock(req),
}));

// Epic 46, garde du mainteneur du 2026-11-26 : la page lit les comptes bancaires (clos et archivés compris)
// pour ne pas proposer comme groupe un compte qu'un compte bancaire désigne.
const listBankAccountsMock = vi.fn<(a?: boolean, c?: boolean) => Promise<unknown[]>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: (a?: boolean, c?: boolean) => listBankAccountsMock(a, c),
}));

import Page from './+page.svelte';

function account(id: number, number: string, name: string, parentId: number | null): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name,
		accountType: 'Asset',
		parentId,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		currencyLocked: true,
		version: 2,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	};
}

const PLAN = [
	{ ...account(1, '10', 'Actifs circulants', null), currencyLocked: false },
	account(2, '1030', 'Banque A CHF', 1),
	account(3, '1031', 'Banque A EUR', 1),
];

/** Deux banques sous 10, et 1032 d'une autre banque (revue P1 de la 46-5b, M1, M2, L6). */
const PLAN_WIDE = [
	...PLAN,
	account(4, '1032', 'Banque B CHF', 1),
	account(5, '1040', 'Dépôt 1', 1),
	account(6, '1041', 'Dépôt 2', 1),
];

const cardOf = (key: string) => screen.getByTestId(`account-groups-proposal-${key}`);
const click = (card: HTMLElement, testId: string) => fireEvent.click(card.querySelector(`[data-testid="${testId}"]`)!);

async function renderWithProposal() {
	render(Page);
	await fireEvent.click(await screen.findByTestId('account-groups-check-1030'));
	await fireEvent.click(screen.getByTestId('account-groups-check-1031'));
	return screen.findByTestId('account-groups-proposal-digit:103');
}

describe('page Créer des groupes', () => {
	beforeEach(() => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		fetchAccountsMock.mockResolvedValue(PLAN);
		listBankAccountsMock.mockResolvedValue([]);
	});
	afterEach(async () => {
		vi.clearAllMocks();
		await authState.logout();
	});

	it('lit le plan archivés compris ; Confirmer inactif tant que rien n’est accepté, puis actif', async () => {
		const card = await renderWithProposal();
		expect(fetchAccountsMock).toHaveBeenCalledWith(true);
		const confirm = screen.getByTestId('account-groups-confirm') as HTMLButtonElement;
		expect(confirm.disabled).toBe(true);
		expect(card.getAttribute('data-state')).toBe('pending');
		await fireEvent.click(card.querySelector('[data-testid="account-groups-accept"]')!);
		expect(card.getAttribute('data-state')).toBe('accepted');
		expect(confirm.disabled).toBe(false);
	});

	it('Écarter puis Revenir : la proposition sort puis revient en attente', async () => {
		const card = await renderWithProposal();
		await fireEvent.click(card.querySelector('[data-testid="account-groups-reject"]')!);
		expect(card.getAttribute('data-state')).toBe('rejected');
		expect((screen.getByTestId('account-groups-confirm') as HTMLButtonElement).disabled).toBe(true);
		await fireEvent.click(card.querySelector('[data-testid="account-groups-reset"]')!);
		expect(card.getAttribute('data-state')).toBe('pending');
	});

	it('confirme : la demande part, puis retour à l’écran du plan', async () => {
		applyGroupsMock.mockResolvedValue({ created: [PLAN[0]], reused: [], moved: [PLAN[1], PLAN[2]] });
		const card = await renderWithProposal();
		await fireEvent.click(card.querySelector('[data-testid="account-groups-accept"]')!);
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		await waitFor(() => expect(gotoMock).toHaveBeenCalledWith('/accounts'));
		expect(applyGroupsMock).toHaveBeenCalledWith({
			groups: [
				{
					kind: 'create',
					number: '103',
					name: 'Banque A',
					parentId: 1,
					accounts: [
						{ id: 2, version: 2 },
						{ id: 3, version: 2 },
					],
				},
			],
		});
		expect(toast.success).toHaveBeenCalled();
	});

	it('un refus du serveur s’affiche avec la proposition et le compte, sans perdre l’état', async () => {
		applyGroupsMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'Conflit',
			status: 409,
			details: { groupStep: { groupIndex: 0, accountId: 3 } },
		});
		const card = await renderWithProposal();
		await fireEvent.click(card.querySelector('[data-testid="account-groups-accept"]')!);
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		const alert = await screen.findByTestId('account-groups-refusal');
		expect(screen.getByTestId('account-groups-refusal-message').textContent).toContain(
			'Les données ont été modifiées',
		);
		expect(screen.getByTestId('account-groups-refusal-step')).toBeTruthy();
		expect(alert.textContent).toContain('compte');
		expect(gotoMock).not.toHaveBeenCalled();
		// L'état reste : la proposition, acceptée, désignée ; la sélection cochée.
		expect(card.getAttribute('data-state')).toBe('accepted');
		expect(card.className).toContain('ring-red-500');
		expect((screen.getByTestId('account-groups-check-1030') as HTMLInputElement).checked).toBe(true);
		// Recharger relit le plan sans rien perdre.
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(2));
		expect(screen.getByTestId('account-groups-proposal-digit:103').getAttribute('data-state')).toBe('accepted');
	});

	it('ACCOUNT_GROUP_INVALID : le message du serveur, tel quel', async () => {
		applyGroupsMock.mockRejectedValue({
			code: 'ACCOUNT_GROUP_INVALID',
			message: 'Proposition 1 : les comptes à ranger sont de types différents.',
			status: 400,
			details: { groupIndex: 0, reason: 'mixedTypes', accountId: 3 },
		});
		const card = await renderWithProposal();
		await fireEvent.click(card.querySelector('[data-testid="account-groups-accept"]')!);
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		expect((await screen.findByTestId('account-groups-refusal-message')).textContent).toBe(
			'Proposition 1 : les comptes à ranger sont de types différents.',
		);
		// Recharger le plan s'offre sur tout refus (revue P1 de la 46-5b, M2).
		expect(screen.getByTestId('account-groups-reload')).toBeTruthy();
	});

	it('une acceptée dont les comptes changent repasse en attente, nom recalculé (M1)', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN_WIDE);
		const card = await renderWithProposal();
		await click(card, 'account-groups-accept');
		expect(card.getAttribute('data-state')).toBe('accepted');
		await fireEvent.click(screen.getByTestId('account-groups-check-1032'));
		const wider = cardOf('digit:103');
		expect(wider.getAttribute('data-state')).toBe('pending');
		expect((wider.querySelector('[data-testid="account-groups-name"]') as HTMLInputElement).value).toBe('Banque');
		expect((screen.getByTestId('account-groups-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('une écartée le reste après un changement de mode, puis après Recharger le plan offert sur ACCOUNT_PARENT_HAS_ENTRIES (L6, M2)', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN_WIDE);
		applyGroupsMock.mockRejectedValue({
			code: 'ACCOUNT_PARENT_HAS_ENTRIES',
			message: 'Le compte parent porte des écritures.',
			status: 409,
			details: { groupStep: { groupIndex: 0 } },
		});
		await renderWithProposal();
		await fireEvent.click(screen.getByTestId('account-groups-check-1040'));
		await fireEvent.click(screen.getByTestId('account-groups-check-1041'));
		await click(cardOf('digit:104'), 'account-groups-reject');
		expect(cardOf('digit:104').getAttribute('data-state')).toBe('rejected');
		await fireEvent.click(screen.getByTestId('account-groups-mode-one'));
		expect(screen.queryByTestId('account-groups-proposal-digit:104')).toBeNull();
		await fireEvent.click(screen.getByTestId('account-groups-mode-digit'));
		expect(cardOf('digit:104').getAttribute('data-state')).toBe('rejected');
		await click(cardOf('digit:103'), 'account-groups-accept');
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		expect((await screen.findByTestId('account-groups-refusal-message')).textContent).toBe(
			'Le compte parent porte des écritures.',
		);
		const sent = applyGroupsMock.mock.calls[0][0] as { groups: { number: string }[] };
		expect(sent.groups.map((g) => g.number)).toEqual(['103']);
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(2));
		expect(cardOf('digit:104').getAttribute('data-state')).toBe('rejected');
		expect(cardOf('digit:103').getAttribute('data-state')).toBe('accepted');
		expect(screen.queryByTestId('account-groups-refusal')).toBeNull();
	});
});

describe('page Créer des groupes — comptes désignés par un compte bancaire', () => {
	beforeEach(() => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
	});
	afterEach(async () => {
		vi.clearAllMocks();
		await authState.logout();
	});

	it('un numéro pris par un compte lié à un compte bancaire est refusé et ne s’accepte pas', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN_WIDE.map((a) => (a.number === '1040' ? { ...a, currencyLocked: false } : a)));
		listBankAccountsMock.mockResolvedValue([
			{ id: 9, bankName: 'Banque Test', description: null, journalAccountId: 5, archived: false, paypal: null, wise: null, stripe: null },
		]);
		const card = await renderWithProposal();
		expect(listBankAccountsMock).toHaveBeenCalledWith(true, true);
		// Le numéro du groupe porté sur 1040, sans écriture mais lié au compte bancaire.
		await fireEvent.input(card.querySelector('[data-testid="account-groups-number"]')!, { target: { value: '1040' } });
		const err = card.querySelector('[data-code="numberBankLinked"]');
		// `i18nMsg` est simulé sans interpolation : le nom du compte bancaire se vérifie au calcul (`group-proposals.test.ts`).
		expect(err).not.toBeNull();
		expect((card.querySelector('[data-testid="account-groups-accept"]') as HTMLButtonElement).disabled).toBe(true);
	});

	// Story 119-6 (#2135) — MUTATION : taire l'échec (`catch(() => [])`) ; relire aussi le plan.
	it('comptes bancaires illisibles : l’avis le dit sans bloquer, Réessayer ne relit que cette liste', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN_WIDE.map((a) => (a.number === '1040' ? { ...a, currencyLocked: false } : a)));
		listBankAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		const card = await renderWithProposal();
		const avis = screen.getByTestId('account-groups-banks-error');
		expect(avis.getAttribute('role')).toBe('alert');
		expect(screen.getByTestId('account-groups-preview').contains(avis)).toBe(true);
		expect(avis.textContent).toContain(
			"Les comptes bancaires n'ont pas pu être lus : l'aperçu ne signale pas ceux qui ne peuvent pas devenir des groupes.",
		);
		await click(card, 'account-groups-accept');
		expect((screen.getByTestId('account-groups-confirm') as HTMLButtonElement).disabled).toBe(false);
		await click(card, 'account-groups-reset');
		await fireEvent.input(card.querySelector('[data-testid="account-groups-number"]')!, { target: { value: '1040' } });
		expect(card.querySelector('[data-code="numberBankLinked"]')).toBeNull();

		// Nouvel échec : l'avis reste.
		listBankAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		await fireEvent.click(screen.getByTestId('account-groups-banks-retry'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenCalledTimes(2));
		// Nouvel échec : l'avis est un élément neuf, donc relu à voix haute ; le bouton garde le focus.
		// MUTATION : retirer la clé de l'avis ; ne plus rendre le focus au bouton.
		await waitFor(() => {
			const neuf = screen.getByTestId('account-groups-banks-error');
			expect(neuf).not.toBe(avis);
			expect(document.activeElement).toBe(screen.getByTestId('account-groups-banks-retry'));
		});

		listBankAccountsMock.mockResolvedValueOnce([
			{ id: 9, bankName: 'Banque Test', description: null, journalAccountId: 5, archived: false, paypal: null, wise: null, stripe: null },
		]);
		await waitFor(() =>
			expect((screen.getByTestId('account-groups-banks-retry') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(screen.getByTestId('account-groups-banks-retry'));
		await waitFor(() => expect(screen.queryByTestId('account-groups-banks-error')).toBeNull());
		// MUTATION : laisser le focus se perdre avec le bouton.
		await waitFor(() => expect(document.activeElement?.id).toBe('groups-step-3'));
		expect(listBankAccountsMock).toHaveBeenLastCalledWith(true, true);
		const apres = cardOf('digit:103');
		expect(apres.querySelector('[data-code="numberBankLinked"]')).not.toBeNull();
		expect((apres.querySelector('[data-testid="account-groups-number"]') as HTMLInputElement).value).toBe('1040');
		expect((screen.getByTestId('account-groups-check-1030') as HTMLInputElement).checked).toBe(true);
		expect(fetchAccountsMock).toHaveBeenCalledTimes(1);
	});

	// MUTATION : retirer la garde `loadSeq` de *Réessayer*.
	it('une réponse de Réessayer dépassée par Recharger le plan est ignorée', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN);
		listBankAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		applyGroupsMock.mockRejectedValue({ code: 'ACCOUNT_PARENT_HAS_ENTRIES', message: 'Refus.', status: 409 });
		const card = await renderWithProposal();
		await click(card, 'account-groups-accept');
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		await screen.findByTestId('account-groups-refusal');
		let echouer!: (e: unknown) => void;
		listBankAccountsMock.mockReturnValueOnce(new Promise((_ok, ko) => (echouer = ko)));
		await fireEvent.click(screen.getByTestId('account-groups-banks-retry'));
		listBankAccountsMock.mockResolvedValueOnce([]);
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		await waitFor(() => expect(screen.queryByTestId('account-groups-banks-error')).toBeNull());
		echouer(new Error('trop tard'));
		await new Promise((ok) => setTimeout(ok, 0));
		expect(screen.queryByTestId('account-groups-banks-error')).toBeNull();
	});

	// MUTATION : retirer la garde `loadSeq` au succès de *Réessayer*.
	it('un succès de Réessayer dépassé par un rechargement sans comptes bancaires laisse l’avis', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN);
		listBankAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		applyGroupsMock.mockRejectedValue({ code: 'ACCOUNT_PARENT_HAS_ENTRIES', message: 'Refus.', status: 409 });
		const card = await renderWithProposal();
		await click(card, 'account-groups-accept');
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		await screen.findByTestId('account-groups-refusal');
		let reussir!: (v: unknown[]) => void;
		listBankAccountsMock.mockReturnValueOnce(new Promise((ok) => (reussir = ok)));
		await fireEvent.click(screen.getByTestId('account-groups-banks-retry'));
		listBankAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(2));
		await new Promise((ok) => setTimeout(ok, 0));
		reussir([]);
		await new Promise((ok) => setTimeout(ok, 0));
		expect(screen.getByTestId('account-groups-banks-error')).toBeTruthy();
	});

	// MUTATION : confondre « liste vide » et « non lue ».
	it('une liste vide reçue : pas d’avis', async () => {
		fetchAccountsMock.mockResolvedValue(PLAN);
		listBankAccountsMock.mockResolvedValue([]);
		await renderWithProposal();
		expect(screen.queryByTestId('account-groups-banks-error')).toBeNull();
	});
});
