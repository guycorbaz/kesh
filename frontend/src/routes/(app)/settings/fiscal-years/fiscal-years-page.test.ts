// Story 14-2 — tests Vitest pour la page Exercices comptables.
//
// Couvre AC-E/F/J côté frontend :
// - bouton Réouvrir visible seulement si Closed ET Admin (pas Comptable) ;
// - désactivé + tooltip si un exercice postérieur est clos (garde LIFO client) ;
// - modal de confirmation désactivé tant que le motif est vide, activé sinon ;
// - le submit appelle `reopenFiscalYear(id, { motif })` ;
// - (P4-F2) le dialogue de CLÔTURE ne ment plus sur l'irréversibilité absolue
//   (ne rend plus « définitivement » ni « ne pourra plus être enregistré »).
// - (Story 15-12a, #543) la clôture dans l'ordre : bouton « Clôturer » désactivé
//   sous un exercice antérieur ouvert, et refus serveur EARLIER_FISCAL_YEAR_OPEN
//   traité avant la branche « déjà clôturé ».
//
// Mocks (hoistés AVANT l'import du composant) : module API + i18n (fallback) +
// notify. `authState` est le vrai store, piloté via `login`.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';

vi.mock('$app/environment', () => ({ browser: true }));

// i18nMsg renvoie le fallback (déterministe, couvre la copie fallback svelte), variables
// substituées (Story 15-12b : le bandeau nomme trois exercices).
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback,
	i18nLocale: () => 'fr-CH',
}));

vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
}));

const listFiscalYearsMock = vi.fn<() => Promise<FiscalYearResponse[]>>();
const reopenFiscalYearMock = vi.fn();
const closeFiscalYearMock = vi.fn();
const createFiscalYearMock = vi.fn();
// Story 29-1a (Ta5) — le mock est fait PAR LISTE D'EXPORTS : sans cette entrée,
// `getClosingChecks` serait `undefined` dans la page.
const getClosingChecksMock = vi.fn<(id: number) => Promise<ClosingChecksResponse>>();
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: () => listFiscalYearsMock(),
	reopenFiscalYear: (id: number, req: { motif: string }) => reopenFiscalYearMock(id, req),
	closeFiscalYear: (id: number) => closeFiscalYearMock(id),
	createFiscalYear: (req: unknown) => createFiscalYearMock(req),
	updateFiscalYear: vi.fn(),
	getClosingChecks: (id: number) => getClosingChecksMock(id),
	// Story 37-5 — l'écran et l'avis de la réévaluation.
	previewRevaluation: (id: number, req: unknown) => previewRevaluationMock(id, req),
	postRevaluation: vi.fn(),
}));
const previewRevaluationMock = vi.fn();

// Story 41-5 (#235) — les pièces à rattacher, comptées à l'ouverture du dialogue de clôture.
const unattachedMock = vi.hoisted(() => vi.fn(async (): Promise<unknown[]> => []));
vi.mock('$lib/features/journal-entries/entry-pieces.api', () => ({
	listUnattachedPieces: () => unattachedMock(),
}));

import Page from './+page.svelte';
import { notifyError } from '$lib/shared/utils/notify';
import type { ClosingChecksResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { closingChecks } from '$lib/features/fiscal-years/closing-checks.test-fixtures';

function fy(overrides: Partial<FiscalYearResponse>): FiscalYearResponse {
	return {
		id: 1,
		companyId: 1,
		name: 'Exercice 2026',
		startDate: '2026-01-01',
		endDate: '2026-12-31',
		status: 'Closed',
		multiCurrency: false,
		openingRateKind: 'day',
		closingRateKind: 'day',
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	};
}

beforeEach(() => {
	listFiscalYearsMock.mockReset();
	reopenFiscalYearMock.mockReset();
	reopenFiscalYearMock.mockResolvedValue(fy({ status: 'Open' }));
	closeFiscalYearMock.mockReset();
	createFiscalYearMock.mockReset();
	getClosingChecksMock.mockReset();
	getClosingChecksMock.mockResolvedValue(closingChecks());
	vi.mocked(notifyError).mockReset();
});

afterEach(async () => {
	await authState.logout();
});

describe('bouton Réouvrir — visibilité RBAC', () => {
	it('Admin voit le bouton Réouvrir sur un exercice clôturé (sans postérieur clos)', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Closed' })]);

		render(Page);

		const btn = await screen.findByTestId('fiscal-year-reopen-1');
		expect(btn).toBeTruthy();
		expect((btn as HTMLButtonElement).disabled).toBe(false);
	});

	it('Comptable ne voit PAS le bouton Réouvrir', async () => {
		authState.login({ userId: '2', username: 'comptable', role: 'Comptable', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Closed' })]);

		render(Page);

		// La ligne existe (Comptable a canMutate) mais pas le bouton Réouvrir.
		await screen.findByTestId('fiscal-year-row-1');
		expect(screen.queryByTestId('fiscal-year-reopen-1')).toBeNull();
	});
});

describe('garde LIFO client', () => {
	it('désactive le bouton + tooltip nommant le postérieur clos (un seul postérieur)', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' }),
			fy({ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Closed' }),
		]);

		render(Page);

		const btn = (await screen.findByTestId('fiscal-year-reopen-1')) as HTMLButtonElement;
		expect(btn.disabled).toBe(true);
		expect(btn.getAttribute('title') ?? '').toContain('Exercice 2026');
		// Un bouton désactivé ne reçoit pas le survol (`pointer-events: none`) :
		// l'infobulle doit aussi être portée par son enveloppe (revue P1 15-12a, B-3).
		expect(btn.parentElement?.getAttribute('title') ?? '').toContain('Exercice 2026');
	});

	// Story 31-5 (#589, AC5) — trois exercices clos 2024 < 2025 < 2026 : la garde LIFO
	// du serveur (`reopen`) refuse tout exercice suivi d'un clos, si bien que seul le
	// PLUS RÉCENT est rouvrable. L'infobulle doit le nommer, et non le plus proche
	// (2025), que le serveur refuserait à son tour.
	it('trois clos : l’infobulle nomme le plus récent clos, pas le plus proche', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2024', startDate: '2024-01-01', endDate: '2024-12-31', status: 'Closed' }),
			fy({ id: 2, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' }),
			fy({ id: 3, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Closed' }),
		]);

		render(Page);

		const btn2024 = (await screen.findByTestId('fiscal-year-reopen-1')) as HTMLButtonElement;
		expect(btn2024.disabled).toBe(true);
		const title2024 = btn2024.getAttribute('title') ?? '';
		const wrap2024 = btn2024.parentElement?.getAttribute('title') ?? '';
		expect(title2024).toContain('Exercice 2026');
		expect(title2024).not.toContain('Exercice 2025');
		expect(wrap2024).toContain('Exercice 2026');
		expect(wrap2024).not.toContain('Exercice 2025');

		const btn2025 = screen.getByTestId('fiscal-year-reopen-2') as HTMLButtonElement;
		expect(btn2025.disabled).toBe(true);
		expect(btn2025.getAttribute('title') ?? '').toContain('Exercice 2026');
		expect(btn2025.parentElement?.getAttribute('title') ?? '').toContain('Exercice 2026');

		const btn2026 = screen.getByTestId('fiscal-year-reopen-3') as HTMLButtonElement;
		expect(btn2026.disabled).toBe(false);
		expect(btn2026.getAttribute('title')).toBeNull();
		expect(btn2026.parentElement?.getAttribute('title')).toBeNull();
	});

	// #732 (point 4) — clos, OUVERT, clos : A est suivi d'un ouvert puis d'un clos ; la
	// garde regarde le plus récent clos (C), pas l'exercice immédiatement suivant (B,
	// ouvert, qui ne bloquerait rien). La mutation « ne regarder que le suivant » est déjà
	// tuée par « trois clos » ; ce cas la tue aussi, sans prétendre à un trou neuf.
	it('clos, ouvert, clos : l’infobulle de A nomme C ; B n’a pas de bouton ; C est rouvrable', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2024', startDate: '2024-01-01', endDate: '2024-12-31', status: 'Closed' }),
			fy({ id: 2, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open' }),
			fy({ id: 3, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Closed' }),
		]);

		render(Page);

		const btnA = (await screen.findByTestId('fiscal-year-reopen-1')) as HTMLButtonElement;
		expect(btnA.disabled).toBe(true);
		const titleA = btnA.getAttribute('title') ?? '';
		const wrapA = btnA.parentElement?.getAttribute('title') ?? '';
		expect(titleA).toContain('Exercice 2026');
		expect(titleA).not.toContain('Exercice 2025');
		expect(wrapA).toContain('Exercice 2026');
		expect(wrapA).not.toContain('Exercice 2025');

		expect(screen.queryByTestId('fiscal-year-reopen-2')).toBeNull();

		const btnC = screen.getByTestId('fiscal-year-reopen-3') as HTMLButtonElement;
		expect(btnC.disabled).toBe(false);
		expect(btnC.getAttribute('title')).toBeNull();
		expect(btnC.parentElement?.getAttribute('title')).toBeNull();
	});

	// Story 32-1a (#716, E2) — seul un postérieur CLOS bloque la réouverture : un
	// postérieur ouvert n'est pas une garde. Sans ce cas, retirer le filtre sur le
	// statut de `latestLaterClosed` ne rougissait aucun test (tous n'avaient que des clos).
	it('un clos suivi d’un ouvert reste rouvrable, sans infobulle', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' }),
			fy({ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }),
		]);

		render(Page);

		const btn = (await screen.findByTestId('fiscal-year-reopen-1')) as HTMLButtonElement;
		expect(btn.disabled).toBe(false);
		expect(btn.getAttribute('title')).toBeNull();
		expect(btn.parentElement?.getAttribute('title')).toBeNull();
	});
});

describe('modal de réouverture — motif obligatoire + submit', () => {
	it('confirmation désactivée si motif vide, activée sinon, et appelle reopenFiscalYear', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 7, status: 'Closed' })]);

		render(Page);

		const openBtn = await screen.findByTestId('fiscal-year-reopen-7');
		await fireEvent.click(openBtn);

		const confirm = (await screen.findByTestId('fiscal-year-reopen-confirm')) as HTMLButtonElement;
		// Motif vide → désactivé.
		expect(confirm.disabled).toBe(true);

		const motif = (await screen.findByTestId('fiscal-year-reopen-motif')) as HTMLTextAreaElement;
		await fireEvent.input(motif, { target: { value: 'Correction TVA' } });

		await waitFor(() => expect(confirm.disabled).toBe(false));

		await fireEvent.click(confirm);

		await waitFor(() => expect(reopenFiscalYearMock).toHaveBeenCalledWith(7, { motif: 'Correction TVA' }));
	});

	it("n'est PAS désactivée pour 500 caractères significatifs suivis d'espaces (F1 — miroir trim serveur)", async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 7, status: 'Closed' })]);

		render(Page);

		const openBtn = await screen.findByTestId('fiscal-year-reopen-7');
		await fireEvent.click(openBtn);

		const confirm = (await screen.findByTestId('fiscal-year-reopen-confirm')) as HTMLButtonElement;
		const motif = (await screen.findByTestId('fiscal-year-reopen-motif')) as HTMLTextAreaElement;

		// 500 caractères significatifs + espaces de fin : le serveur trim puis
		// compte (500 ≤ 500 → accepté). Le client doit faire pareil et NE PAS
		// bloquer. Avant le fix F1 (`.length` brut = 503 > 500), le bouton était
		// désactivé à tort.
		await fireEvent.input(motif, { target: { value: 'x'.repeat(500) + '   ' } });

		await waitFor(() => expect(confirm.disabled).toBe(false));
	});
});

describe('dialogue de clôture — ne ment plus sur l’irréversibilité (P4-F2)', () => {
	it('ne rend plus « définitivement » ni « ne pourra plus être enregistré »', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 3, status: 'Open' })]);

		render(Page);

		// Ouvre le dialogue de clôture via le bouton Lock (aria-label).
		const closeBtn = await screen.findByLabelText(/Clôturer Exercice 2026/);
		await fireEvent.click(closeBtn);

		// Le corps + l'action du dialogue sont désormais montés (portail).
		await waitFor(() => {
			const body = document.body.textContent ?? '';
			expect(body).not.toContain('définitivement');
			expect(body).not.toContain('ne pourra plus être enregistré');
		});
	});
});

describe('clôture dans l’ordre (Story 15-12a, #543)', () => {
	it('désactive « Clôturer » sous un antérieur ouvert, tooltip nommant le PLUS ANCIEN', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 3, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }),
			fy({ id: 2, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open' }),
			fy({ id: 1, name: 'Exercice 2024', startDate: '2024-01-01', endDate: '2024-12-31', status: 'Open' }),
		]);

		render(Page);

		const btn2026 = (await screen.findByTestId('fiscal-year-close-3')) as HTMLButtonElement;
		expect(btn2026.disabled).toBe(true);
		const title = btn2026.getAttribute('title') ?? '';
		expect(title).toContain('« Exercice 2024 »');
		expect(title).not.toContain('Exercice 2025');
		// L'enveloppe, qui reçoit le survol, porte la même infobulle (revue P1, B-3).
		expect(btn2026.parentElement?.getAttribute('title')).toBe(title);
		// Le plus ancien se clôture.
		const btn2024 = (await screen.findByTestId('fiscal-year-close-1')) as HTMLButtonElement;
		expect(btn2024.disabled).toBe(false);
		expect(btn2024.getAttribute('title')).toBeNull();
	});

	it('un antérieur CLOS ne bloque pas', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }),
			fy({ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' }),
		]);

		render(Page);

		const btn = (await screen.findByTestId('fiscal-year-close-2')) as HTMLButtonElement;
		expect(btn.disabled).toBe(false);
	});

	// Revue P1 (A6) — AC 17, dernière phrase : la boîte de création affiche le
	// message du refus `LATER_FISCAL_YEAR_CLOSED` (chemin générique de
	// `submitCreate`), sans toast en doublon, et reste ouverte.
	it('refus serveur LATER_FISCAL_YEAR_CLOSED à la création : message affiché dans la boîte', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Closed' }),
		]);
		const serveur =
			'L’exercice « Exercice 2026 », postérieur, est clôturé, et son bilan reprend tout ce qui le précède : aucun exercice ne peut être créé avant sa date de début tant qu’il l’est.';
		createFiscalYearMock.mockRejectedValue({
			code: 'LATER_FISCAL_YEAR_CLOSED',
			status: 400,
			message: serveur,
		});

		render(Page);

		await fireEvent.click(await screen.findByTestId('fiscal-year-create-button'));
		const nom = (await screen.findByLabelText('Nom')) as HTMLInputElement;
		await fireEvent.input(nom, { target: { value: 'Exercice 2025' } });
		await fireEvent.input(screen.getByLabelText('Début'), { target: { value: '2025-01-01' } });
		await fireEvent.input(screen.getByLabelText('Fin'), { target: { value: '2025-12-31' } });
		await fireEvent.submit(nom.closest('form') as HTMLFormElement);

		const alerte = await screen.findByRole('alert');
		expect(alerte.textContent).toBe(serveur);
		expect(createFiscalYearMock).toHaveBeenCalledWith({
			name: 'Exercice 2025',
			startDate: '2025-01-01',
			endDate: '2025-12-31',
		});
		expect(vi.mocked(notifyError)).not.toHaveBeenCalled();
	});

	// ⛔ Tue la mutation (viii) : si la branche ILLEGAL_STATE_TRANSITION
	// attrape ce code, l'écran dit « Cet exercice est déjà clôturé » — faux.
	it('refus serveur EARLIER_FISCAL_YEAR_OPEN : message du serveur, pas « déjà clôturé »', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		// L'écran croit 2025 clos (liste périmée) : le bouton est actif, le
		// serveur refuse.
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }),
			fy({ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' }),
		]);
		const serveur =
			'Clôturez d’abord l’exercice « Exercice 2025 », plus ancien et encore ouvert : le bilan est cumulatif, et un exercice ne se clôt qu’après tous ceux qui le précèdent.';
		closeFiscalYearMock.mockRejectedValue({
			code: 'EARLIER_FISCAL_YEAR_OPEN',
			status: 409,
			message: serveur,
		});

		render(Page);

		await fireEvent.click(await screen.findByTestId('fiscal-year-close-2'));
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-confirm'));

		await waitFor(() => expect(vi.mocked(notifyError)).toHaveBeenCalledWith(serveur));
		expect(vi.mocked(notifyError)).not.toHaveBeenCalledWith('Cet exercice est déjà clôturé');
		expect(closeFiscalYearMock).toHaveBeenCalledWith(2);
		// La liste se recharge.
		await waitFor(() => expect(listFiscalYearsMock).toHaveBeenCalledTimes(2));
	});
});

// ---------------------------------------------------------------------------
// Story 15-12b (#543, AC 15) — le bandeau de l'état hérité
// ---------------------------------------------------------------------------

describe('bandeau « exercices dans le désordre » (état hérité)', () => {
	const desordre = [
		fy({ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open' }),
		fy({ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Closed' }),
		fy({ id: 3, name: 'Exercice 2027', startDate: '2027-01-01', endDate: '2027-12-31', status: 'Open' }),
		fy({ id: 4, name: 'Exercice 2028', startDate: '2028-01-01', endDate: '2028-12-31', status: 'Closed' }),
	];

	for (const role of ['Admin', 'Comptable', 'Consultation'] as const) {
		it(`${role} : le bandeau nomme le plus ancien ouvert, son plus proche clos et le plus récent clos`, async () => {
			authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 });
			listFiscalYearsMock.mockResolvedValue(desordre);
			render(Page);
			const bandeau = await screen.findByTestId('fiscal-year-out-of-order');
			expect(bandeau.getAttribute('role')).toBe('status');
			const texte = bandeau.textContent ?? '';
			// {open} = 2025 (le plus ancien ouvert), {closed} = 2026, {latest} = 2028 ≠ {closed}.
			expect(texte).toContain('« Exercice 2025 » est ouvert');
			// Story 94-8 (#1864) — le mot ne redouble pas le nom (mutation : « L’exercice « … » » remis).
			expect(texte).not.toMatch(/exercice « Exercice/i);
			expect(texte).toContain('un exercice postérieur, « Exercice 2026 », est clôturé');
			expect(texte).toContain('Clôturez « Exercice 2025 » si ses comptes sont arrêtés');
			expect(texte).toContain('en commençant par le plus récent, « Exercice 2028 »');
			// ⛔ Jamais « rouvrir l'exercice clos le plus proche » en premier.
			expect(texte).not.toMatch(/rouvre[^.]*« Exercice 2026 »/);
			expect(texte).not.toContain('{ $');
		});
	}

	it('état sain (les clos forment un préfixe) : pas de bandeau', async () => {
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', status: 'Closed' }),
			fy({ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Open' }),
			fy({ id: 3, name: 'Exercice 2027', startDate: '2027-01-01', status: 'Open' }),
		]);
		render(Page);
		await screen.findByTestId('fiscal-year-table');
		expect(screen.queryByTestId('fiscal-year-out-of-order')).toBeNull();
	});
});

// ---------------------------------------------------------------------------
// Story 29-1a (#232, AC5, AC6, T-a12) — « Préparer la clôture » et le rappel
// ---------------------------------------------------------------------------

/** Une promesse qu'on résout ou rejette à la main (chargement en attente). */
function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

describe('Préparer la clôture — bouton et colonne d’actions (AC5)', () => {
	it('Consultation : colonne d’actions rendue, « Préparer la clôture » seul', async () => {
		authState.login({ userId: '3', username: 'lecture', role: 'Consultation', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, status: 'Open' }),
			fy({ id: 2, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' }),
		]);
		render(Page);
		expect(await screen.findByTestId('fiscal-year-checks-1')).toBeTruthy();
		expect(screen.getByText('Actions')).toBeTruthy();
		// Un exercice clos n'a pas de bouton ; aucun geste réservé n'apparaît.
		expect(screen.queryByTestId('fiscal-year-checks-2')).toBeNull();
		expect(screen.queryByTestId('fiscal-year-close-1')).toBeNull();
		expect(screen.queryByLabelText(/Renommer/)).toBeNull();
		expect(screen.queryByTestId('fiscal-year-reopen-2')).toBeNull();
	});

	it('Admin : « Préparer la clôture » à côté des gestes existants', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
		render(Page);
		expect(await screen.findByTestId('fiscal-year-checks-1')).toBeTruthy();
		expect(screen.getByTestId('fiscal-year-close-1')).toBeTruthy();
		expect(screen.getByLabelText(/Renommer Exercice 2026/)).toBeTruthy();
	});

	it('Consultation : la ligne « aucun exercice » couvre les cinq colonnes', async () => {
		authState.login({ userId: '3', username: 'lecture', role: 'Consultation', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([]);
		render(Page);
		const cell = await screen.findByText('Aucun exercice comptable.');
		expect(cell.getAttribute('colspan')).toBe('5');
	});
});

describe('Préparer la clôture — le panneau (AC5)', () => {
	it('chargement : l’état d’attente seul ; puis les neuf lignes', async () => {
		authState.login({ userId: '3', username: 'lecture', role: 'Consultation', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
		const d = deferred<ClosingChecksResponse>();
		getClosingChecksMock.mockReturnValue(d.promise);
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-checks-1'));
		expect(await screen.findByTestId('fiscal-year-checks-loading')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-checks-list')).toBeNull();
		expect(screen.queryByText('Rien à signaler')).toBeNull();
		expect(getClosingChecksMock).toHaveBeenCalledWith(1);
		d.resolve(closingChecks());
		const list = await screen.findByTestId('fiscal-year-checks-list');
		// Story v017-4b (#849, AC-26) — K8 en huitième ligne (7 → 8) ; Story 37-5 — K9
		// en neuvième (8 → 9).
		expect(list.querySelectorAll('[data-testid^="fiscal-year-checks-row-"]')).toHaveLength(9);
	});

	// Story 119-6 (#2181) — MUTATION : ne pas brancher `canAct`, ou le brancher sur `true`.
	for (const [role, attendu] of [
		['Consultation', false],
		['Comptable', true],
		['Admin', true]
	] as const) {
		it(`${role} : lien vers les documents à traiter ${attendu ? 'offert' : 'absent'}`, async () => {
			authState.login({ userId: '3', username: 'u', role, expiresIn: 3600 });
			listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
			getClosingChecksMock.mockResolvedValue(
				closingChecks({ IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE: { status: 'attention', count: 2 } })
			);
			render(Page);
			await fireEvent.click(await screen.findByTestId('fiscal-year-checks-1'));
			await screen.findByTestId('fiscal-year-checks-list');
			expect(
				screen.queryByTestId('fiscal-year-checks-link-IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE') !== null
			).toBe(attendu);
		});
	}

	it('échec : « indisponible », jamais « Rien à signaler »', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
		getClosingChecksMock.mockRejectedValue({ code: 'INTERNAL', status: 500, message: 'boom' });
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-checks-1'));
		expect(await screen.findByTestId('fiscal-year-checks-error')).toBeTruthy();
		expect(screen.queryByText('Rien à signaler')).toBeNull();
	});
});

describe('Rappel dans le dialogue de clôture (AC6)', () => {
	async function openCloseDialog() {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-1'));
		return (await screen.findByTestId('fiscal-year-close-confirm')) as HTMLButtonElement;
	}

	it('chargement : texte d’attente, ni « Aucun point » ni « point(s) » ; bouton actif (M-a22)', async () => {
		const d = deferred<ClosingChecksResponse>();
		getClosingChecksMock.mockReturnValue(d.promise);
		const confirm = await openCloseDialog();
		expect(await screen.findByTestId('fiscal-year-close-checks-loading')).toBeTruthy();
		const rappel = screen.getByTestId('fiscal-year-close-checks').textContent ?? '';
		expect(rappel).not.toMatch(/Aucun point à vérifier/);
		expect(rappel).not.toMatch(/point\(s\) à vérifier/);
		expect(confirm.disabled).toBe(false);
		d.resolve(closingChecks());
		expect(await screen.findByTestId('fiscal-year-close-checks-none')).toBeTruthy();
	});

	it('compte les contrôles en attention, `info` compris (C-29-1-19)', async () => {
		getClosingChecksMock.mockResolvedValue(
			closingChecks({
				DRAFT_INVOICES: { status: 'attention', count: 2, details: { invoices: [] } },
				NEXT_FISCAL_YEAR: { status: 'attention', count: 1, details: { fiscalYear: null } },
			}),
		);
		const confirm = await openCloseDialog();
		const count = await screen.findByTestId('fiscal-year-close-checks-count');
		expect(count.textContent).toMatch(/2 point\(s\) à vérifier/);
		expect(screen.getByTestId('fiscal-year-close-checks-point-DRAFT_INVOICES').textContent).toBe(
			'Factures en brouillon',
		);
		expect(screen.getByTestId('fiscal-year-close-checks-point-NEXT_FISCAL_YEAR')).toBeTruthy();
		expect(confirm.disabled).toBe(false);
	});

	it('les comptes non vérifiables de K3 ne comptent pas', async () => {
		getClosingChecksMock.mockResolvedValue(
			closingChecks({
				BANK_STATEMENT_AT_YEAR_END: {
					details: {
						accounts: [],
						notCheckable: [{ bankAccountId: 6, name: 'Poste', reason: 'NO_BALANCE_STATEMENT' }],
					},
				},
			}),
		);
		await openCloseDialog();
		expect(await screen.findByTestId('fiscal-year-close-checks-none')).toBeTruthy();
	});

	it('échec : dit sans bloquer', async () => {
		getClosingChecksMock.mockRejectedValue({ code: 'INTERNAL', status: 500, message: 'boom' });
		const confirm = await openCloseDialog();
		expect(await screen.findByTestId('fiscal-year-close-checks-error')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-close-checks-none')).toBeNull();
		expect(confirm.disabled).toBe(false);
	});

	it('le lien du rappel ouvre le panneau', async () => {
		getClosingChecksMock.mockResolvedValue(
			closingChecks({ DRAFT_INVOICES: { status: 'attention', count: 1, details: { invoices: [] } } }),
		);
		await openCloseDialog();
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-checks-open-panel'));
		expect(await screen.findByTestId('fiscal-year-checks-list')).toBeTruthy();
		expect(getClosingChecksMock).toHaveBeenCalledTimes(2);
	});
});

// ---------------------------------------------------------------------------
// Revue de code P1 de la 29-1a (E1 = A1) — le jeton de requête (C-29-1-37) :
// une réponse arrivée APRÈS une demande plus récente est ignorée, qu'elle
// réussisse ou qu'elle échoue. Chaque cas tue la mutation qui retire l'une des
// quatre gardes `if (request !== …Request) return;` (M-a23 à M-a26).
// ---------------------------------------------------------------------------

/** Laisse s'écouler les micro-tâches et un tour de rendu. */
async function flush(): Promise<void> {
	await new Promise((r) => setTimeout(r, 0));
	await new Promise((r) => setTimeout(r, 0));
}

/** Réponse reconnaissable : un brouillon en attention, que la réponse récente n'a pas. */
const stale = () =>
	closingChecks({ DRAFT_INVOICES: { status: 'attention', count: 3, details: { invoices: [] } } });

describe('Jeton de requête — une réponse tardive est ignorée (C-29-1-37)', () => {
	const deuxOuverts = () => [
		fy({ id: 1, status: 'Open' }),
		fy({ id: 2, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open' }),
	];

	/** Panneau ouvert sur 2026 (réponse A en attente), fermé, rouvert sur 2025 (réponse B). */
	async function deuxPanneaux() {
		authState.login({ userId: '3', username: 'lecture', role: 'Consultation', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue(deuxOuverts());
		const a = deferred<ClosingChecksResponse>();
		const b = deferred<ClosingChecksResponse>();
		getClosingChecksMock.mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise);
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-checks-1'));
		await fireEvent.click(await screen.findByTestId('fiscal-year-checks-close'));
		await fireEvent.click(await screen.findByTestId('fiscal-year-checks-2'));
		expect(getClosingChecksMock.mock.calls).toEqual([[1], [2]]);
		return { a, b };
	}

	it('panneau : la réponse tardive RÉUSSIE de l’exercice précédent ne remplace pas la plus récente (M-a23)', async () => {
		const { a, b } = await deuxPanneaux();
		b.resolve(closingChecks());
		expect(await screen.findByTestId('fiscal-year-checks-list')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-checks-link-DRAFT_INVOICES')).toBeNull();
		a.resolve(stale());
		await flush();
		expect(screen.getByTestId('fiscal-year-checks-list')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-checks-link-DRAFT_INVOICES')).toBeNull();
		expect(screen.getByTestId('fiscal-year-checks-status-DRAFT_INVOICES').textContent).toContain(
			'Rien à signaler',
		);
	});

	it('panneau : la réponse tardive en ÉCHEC de l’exercice précédent ne remplace pas la plus récente (M-a24)', async () => {
		const { a, b } = await deuxPanneaux();
		b.resolve(closingChecks());
		expect(await screen.findByTestId('fiscal-year-checks-list')).toBeTruthy();
		a.reject({ code: 'INTERNAL', status: 500, message: 'boom' });
		await flush();
		expect(screen.queryByTestId('fiscal-year-checks-error')).toBeNull();
		expect(screen.getByTestId('fiscal-year-checks-list')).toBeTruthy();
	});

	/** Dialogue de clôture ouvert (réponse 1 en attente), annulé, rouvert (réponse 2). */
	async function deuxRappels() {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
		const first = deferred<ClosingChecksResponse>();
		const second = deferred<ClosingChecksResponse>();
		getClosingChecksMock.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-1'));
		await screen.findByTestId('fiscal-year-close-checks-loading');
		await fireEvent.click(screen.getByText('Annuler'));
		await waitFor(() => expect(screen.queryByTestId('fiscal-year-close-confirm')).toBeNull());
		await fireEvent.click(screen.getByTestId('fiscal-year-close-1'));
		await screen.findByTestId('fiscal-year-close-checks-loading');
		expect(getClosingChecksMock).toHaveBeenCalledTimes(2);
		return { first, second };
	}

	it('rappel : la réponse tardive RÉUSSIE de l’ouverture précédente ne remplace pas la plus récente (M-a25)', async () => {
		const { first, second } = await deuxRappels();
		second.resolve(closingChecks());
		expect(await screen.findByTestId('fiscal-year-close-checks-none')).toBeTruthy();
		first.resolve(stale());
		await flush();
		expect(screen.getByTestId('fiscal-year-close-checks-none')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-close-checks-count')).toBeNull();
	});

	it('rappel : la réponse tardive en ÉCHEC de l’ouverture précédente ne remplace pas la plus récente (M-a26)', async () => {
		const { first, second } = await deuxRappels();
		second.resolve(closingChecks());
		expect(await screen.findByTestId('fiscal-year-close-checks-none')).toBeTruthy();
		first.reject({ code: 'INTERNAL', status: 500, message: 'boom' });
		await flush();
		expect(screen.queryByTestId('fiscal-year-close-checks-error')).toBeNull();
		expect(screen.getByTestId('fiscal-year-close-checks-none')).toBeTruthy();
	});
});

// v0172-correctifs (#880, AC-C2) — les dates de début et de fin, en forme suisse dans la
// liste et dans le dialogue de renommage.
describe('exercices — dates en forme suisse (v0172, #880)', () => {
	it('liste : 01.01.2026 et 31.12.2026 ; dialogue de renommage : idem ; jamais l’ISO', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }),
		]);
		render(Page);
		const row = await screen.findByTestId('fiscal-year-row-1');
		expect(row.textContent).toContain('01.01.2026');
		expect(row.textContent).toContain('31.12.2026');
		expect(row.textContent).not.toContain('2026-01-01');
		await fireEvent.click(screen.getByRole('button', { name: 'Renommer Exercice 2026' }));
		await waitFor(() => expect(document.body.textContent).toMatch(/Début\s*01\.01\.2026/));
		expect(document.body.textContent).toMatch(/Fin\s*31\.12\.2026/);
		expect(document.body.textContent).not.toContain('2026-12-31');
	});
});

// Story 37-5 (AC-6, AC-9) — l'action « Réévaluer les devises » et le dialogue de
// clôture sous K9.
describe('réévaluation des devises (37-5)', () => {
	const k9 = () =>
		closingChecks({
			FOREIGN_ACCOUNTS_NOT_REVALUED: {
				status: 'attention',
				count: 1,
				details: {
					accounts: [
						{ accountId: 10, number: '1020', name: 'PayPal USD', currency: 'USD', delta: '31.93', reason: 'NOT_REVALUED' },
					],
				},
			},
		});

	it('l’action n’apparaît que pour un exercice ouvert, multi-devises, au Comptable et à l’Administrateur', async () => {
		authState.login({ userId: '2', username: 'compta', role: 'Comptable', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([
			fy({ id: 1, status: 'Open', multiCurrency: true }),
			fy({ id: 2, name: 'Mono', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open', multiCurrency: false }),
			fy({ id: 3, name: 'Clos', startDate: '2024-01-01', endDate: '2024-12-31', status: 'Closed', multiCurrency: true }),
		]);
		render(Page);
		expect(await screen.findByTestId('fiscal-year-revaluation-1')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-revaluation-2')).toBeNull();
		expect(screen.queryByTestId('fiscal-year-revaluation-3')).toBeNull();
	});

	it('Consultation : aucune action de réévaluation', async () => {
		authState.login({ userId: '3', username: 'lecture', role: 'Consultation', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open', multiCurrency: true })]);
		render(Page);
		await screen.findByTestId('fiscal-year-row-1');
		expect(screen.queryByTestId('fiscal-year-revaluation-1')).toBeNull();
	});

	it('dialogue de clôture : « Clôturer » désactivé sous K9 en attention', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open', multiCurrency: true })]);
		getClosingChecksMock.mockResolvedValue(k9());
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-1'));
		expect(await screen.findByTestId('fiscal-year-close-blocked-k9')).toBeTruthy();
		expect((screen.getByTestId('fiscal-year-close-confirm') as HTMLButtonElement).disabled).toBe(true);
		expect(screen.getByTestId('fiscal-year-close-checks-point-FOREIGN_ACCOUNTS_NOT_REVALUED')).toBeTruthy();
	});

	it('contrôles en échec : « Clôturer » actif, et le 409 FOREIGN_ACCOUNTS_NOT_REVALUED s’affiche', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open', multiCurrency: true })]);
		getClosingChecksMock.mockRejectedValue({ code: 'INTERNAL', status: 500, message: 'boom' });
		const serveur = 'Réévaluez d’abord les comptes en devise au cours de clôture.';
		closeFiscalYearMock.mockRejectedValue({ code: 'FOREIGN_ACCOUNTS_NOT_REVALUED', status: 409, message: serveur });
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-1'));
		await screen.findByTestId('fiscal-year-close-checks-error');
		const bouton = screen.getByTestId('fiscal-year-close-confirm') as HTMLButtonElement;
		expect(bouton.disabled).toBe(false);
		await fireEvent.click(bouton);
		await waitFor(() => expect(vi.mocked(notifyError)).toHaveBeenCalledWith(serveur));
		expect(vi.mocked(notifyError)).not.toHaveBeenCalledWith('Cet exercice est déjà clôturé');
	});
});

// Story 41-5 (#235, AC13) — les pièces à rattacher de l'exercice, dites avant de clôturer (M12).
describe('dialogue de clôture — les pièces à rattacher', () => {
	const du = (date: string | null) => ({ id: 1, formerEntry: date && { number: 1, date, description: 'x' } });
	async function ouvrir() {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 1, status: 'Open' })]);
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-close-1'));
		return (await screen.findByTestId('fiscal-year-close-confirm')) as HTMLButtonElement;
	}

	it('compte celles de l’exercice, bornes comprises ; Clôturer reste actif', async () => {
		unattachedMock.mockResolvedValueOnce(
			['2025-12-31', '2026-01-01', '2026-06-15', '2026-12-31', '2027-01-01', null].map(du),
		);
		const confirm = await ouvrir();
		const phrase = await screen.findByTestId('fiscal-year-close-unattached');
		expect(phrase.textContent).toContain('Pièces à rattacher qui viennent d’écritures de cet exercice : 3.');
		expect(phrase.querySelector('a')!.getAttribute('href')).toBe('/journal-entries');
		expect(confirm.disabled).toBe(false);
	});

	it('pendant la lecture : aucune phrase, Clôturer actif (mutation : attendre la réponse)', async () => {
		const d = deferred<unknown[]>();
		unattachedMock.mockReturnValueOnce(d.promise);
		const confirm = await ouvrir();
		await screen.findByTestId('fiscal-year-close-checks-none');
		expect(confirm.disabled).toBe(false);
		expect(screen.queryByTestId('fiscal-year-close-unattached')).toBeNull();
		d.resolve([du('2026-06-15')]);
		expect(await screen.findByTestId('fiscal-year-close-unattached')).toBeTruthy();
	});

	it('aucune de cet exercice : rien', async () => {
		unattachedMock.mockResolvedValueOnce([du('2025-12-31')]);
		await ouvrir();
		await screen.findByTestId('fiscal-year-close-checks-none');
		expect(screen.queryByTestId('fiscal-year-close-unattached')).toBeNull();
		expect(screen.queryByTestId('fiscal-year-close-unattached-error')).toBeNull();
	});

	it('lecture en échec : une phrase, Clôturer reste actif', async () => {
		unattachedMock.mockRejectedValueOnce({ code: 'X', status: 500, message: 'boom' });
		const confirm = await ouvrir();
		expect((await screen.findByTestId('fiscal-year-close-unattached-error')).textContent).toContain(
			'Les pièces à rattacher n’ont pas pu être lues.',
		);
		expect(confirm.disabled).toBe(false);
	});
});

// #1340 — le motif d'une réouverture : un texte collé trop long n'est plus coupé en silence, et le
// refus, qui ne faisait que désactiver le bouton, se lit sous le champ.
describe('modal de réouverture — le motif trop long (#1340)', () => {
	const TROP_LONG = 'Le motif de réouverture est trop long (500 caractères maximum).';

	async function ouvrir() {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		listFiscalYearsMock.mockResolvedValue([fy({ id: 7, status: 'Closed' })]);
		render(Page);
		await fireEvent.click(await screen.findByTestId('fiscal-year-reopen-7'));
		const champ = (await screen.findByTestId('fiscal-year-reopen-motif')) as HTMLTextAreaElement;
		const bouton = screen.getByTestId('fiscal-year-reopen-confirm') as HTMLButtonElement;
		return { champ, bouton };
	}

	it('501 caractères : le motif sous le champ, le bouton inactif, la saisie reste', async () => {
		const { champ, bouton } = await ouvrir();
		expect(champ.hasAttribute('maxlength')).toBe(false);
		// Motif vide : rien n'est dit, comme avant.
		expect(screen.queryByTestId('fiscal-year-reopen-motif-error')).toBeNull();
		await fireEvent.input(champ, { target: { value: 'a'.repeat(501) } });
		expect(screen.getByTestId('fiscal-year-reopen-motif-error').textContent?.trim()).toBe(TROP_LONG);
		expect(bouton.disabled).toBe(true);
		expect(reopenFiscalYearMock).not.toHaveBeenCalled();
		expect(champ.value).toHaveLength(501);
	});

	it('témoin : 500 caractères avec un émoji sont admis', async () => {
		const { champ, bouton } = await ouvrir();
		await fireEvent.input(champ, { target: { value: 'a'.repeat(499) + '😀' } });
		expect(screen.queryByTestId('fiscal-year-reopen-motif-error')).toBeNull();
		await waitFor(() => expect(bouton.disabled).toBe(false));
	});
});
