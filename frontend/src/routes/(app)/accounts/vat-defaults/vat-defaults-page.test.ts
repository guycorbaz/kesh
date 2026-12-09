// Story 82-3a (AC-7) — la page « Codes TVA par défaut » : rendu des propositions (code, raison,
// source), sélection et décochage, filtre, corps envoyé (accepter, corriger, laisser vide),
// affichage des refus. Le sélecteur de code (81-1d) se pilote par ses `data-testid` ; les codes
// viennent de la fixture du jeu suisse, retrouvés par leurs attributs — aucun nom écrit en dur.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { VatDefaultProposalsResponse } from '$lib/features/accounts/accounts.types';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import { aLaDate, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const api = vi.hoisted(() => ({ proposals: vi.fn(), apply: vi.fn() }));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	getVatDefaultProposals: () => api.proposals(),
	applyVatDefaults: (req: unknown) => api.apply(req),
}));
const vat = vi.hoisted(() => ({ codes: vi.fn() }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: (date?: string) => vat.codes(date) }));

import Page from './+page.svelte';

const CODES = aLaDate(jeuSuisse(), '2026-06-30');
/** Le code de la fixture par ses attributs (genre, chiffre posé, catégorie). */
function code(kind: string, formBox: number | null, rateCategory: string | null): VatCodeResponse {
	const c = jeuSuisse().find((x) => x.kind === kind && x.formBox === formBox && x.rateCategory === rateCategory);
	if (!c) throw new Error(`fixture : ${kind} ${formBox} ${rateCategory}`);
	return c;
}
const VENTE = code('sale', null, 'normal');
const VENTE_REDUITE = code('sale', null, 'reduced');
const INVESTISSEMENT = code('purchase', 405, 'normal');

const REPONSE: VatDefaultProposalsResponse = {
	accounts: [
		{ accountId: 10, number: '1500', name: 'Machines', accountType: 'Asset', version: 2,
		  proposal: { rule: 'investment', source: 'plan', vatCodeId: INVESTISSEMENT.id } },
		{ accountId: 20, number: '3000', name: 'Ventes', accountType: 'Revenue', version: 3,
		  proposal: { rule: 'sale', source: 'type', vatCodeId: VENTE.id } },
		{ accountId: 30, number: '3200', name: 'Prestations', accountType: 'Revenue', version: 1,
		  proposal: { rule: 'sale', source: 'type', vatCodeId: VENTE.id } },
		{ accountId: 40, number: '5000', name: 'Salaires', accountType: 'Expense', version: 1,
		  proposal: { rule: 'none', source: 'plan', vatCodeId: null, reason: 'PLAN' } },
	],
	excluded: { withDefault: 1, vatAccounts: 2, notPostable: 3, archived: 0 },
};

const apply = () => screen.getByTestId('account-vat-defaults-apply') as HTMLButtonElement;

async function rendu() {
	render(Page);
	await screen.findByTestId('account-vat-defaults-row-1500');
	await waitFor(() => expect(vat.codes).toHaveBeenCalled());
	await new Promise((r) => setTimeout(r, 0));
}

describe('page Codes TVA par défaut', () => {
	beforeEach(() => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		api.proposals.mockResolvedValue(REPONSE);
		api.apply.mockResolvedValue({ accepted: [], failed: [] });
		vat.codes.mockResolvedValue(CODES);
	});
	afterEach(async () => {
		vi.clearAllMocks();
		await authState.logout();
	});

	it('rend la proposition (libellé du code), la source et les exclus ; sans proposition masqué', async () => {
		await rendu();
		expect(screen.getByTestId(`account-vat-defaults-proposal-10`).textContent).toContain(INVESTISSEMENT.code);
		expect(screen.getByTestId('account-vat-defaults-source-10').textContent).toContain("d'après le plan comptable");
		expect(screen.getByTestId('account-vat-defaults-source-20').textContent).toContain("d'après le type du compte");
		expect(screen.queryByTestId('account-vat-defaults-row-5000')).toBeNull();
		expect(screen.getByTestId('account-vat-defaults-excluded').textContent).toContain('6 compte(s) non listé(s)');
		expect(apply().textContent).toContain('Appliquer (3)');
	});

	it('le filtre affiche les comptes sans proposition, avec la raison, décochés', async () => {
		await rendu();
		await fireEvent.click(screen.getByTestId('account-vat-defaults-show-all'));
		expect(screen.getByTestId('account-vat-defaults-proposal-40').textContent).toContain(
			"Aucun — sans TVA d'après le plan comptable",
		);
		const coche = screen.getByTestId('account-vat-defaults-apply-40') as HTMLInputElement;
		expect(coche.checked).toBe(false);
		expect(coche.disabled).toBe(true);
	});

	it('accepter, corriger, laisser vide : le corps envoyé ; puis le résultat et la relecture', async () => {
		api.apply.mockResolvedValue({
			accepted: [
				{ accountId: 10, version: 3, defaultVatCodeId: INVESTISSEMENT.id },
				{ accountId: 20, version: 4, defaultVatCodeId: VENTE_REDUITE.id },
			],
			failed: [],
		});
		await rendu();
		// Corriger 3000 vers la vente au taux réduit.
		await fireEvent.click(screen.getByTestId('vat-defaults-20-vat-code'));
		await fireEvent.mouseDown(screen.getByTestId(`vat-defaults-20-vat-code-option-${VENTE_REDUITE.code}`));
		// Laisser 3200 vide : décocher.
		await fireEvent.click(screen.getByTestId('account-vat-defaults-apply-30'));
		expect(apply().textContent).toContain('Appliquer (2)');
		await fireEvent.click(apply());
		await waitFor(() => expect(api.apply).toHaveBeenCalledTimes(1));
		expect(api.apply.mock.calls[0][0]).toEqual({
			accounts: [
				{ accountId: 10, version: 2, vatCodeId: INVESTISSEMENT.id },
				{ accountId: 20, version: 3, vatCodeId: VENTE_REDUITE.id },
			],
		});
		expect((await screen.findByTestId('account-vat-defaults-result-applied')).textContent).toContain('2 code(s) posé(s).');
		await waitFor(() => expect(api.proposals).toHaveBeenCalledTimes(2));
	});

	it('« Aucune » dans le sélecteur décoche la ligne', async () => {
		await rendu();
		await fireEvent.click(screen.getByTestId('vat-defaults-30-vat-code'));
		await fireEvent.mouseDown(screen.getByTestId('vat-defaults-30-vat-code-none'));
		expect((screen.getByTestId('account-vat-defaults-apply-30') as HTMLInputElement).checked).toBe(false);
		expect(apply().textContent).toContain('Appliquer (2)');
	});

	it('affiche les refus avec leur motif traduit, et un code inconnu en texte générique', async () => {
		api.apply.mockResolvedValue({
			accepted: [{ accountId: 10, version: 3, defaultVatCodeId: INVESTISSEMENT.id }],
			failed: [
				{ accountId: 20, errorCode: 'OPTIMISTIC_LOCK_CONFLICT', details: null },
				{ accountId: 30, errorCode: 'VALIDATION_ERROR', details: { reason: 'inactive' } },
			],
		});
		await rendu();
		await fireEvent.click(apply());
		expect((await screen.findByTestId('account-vat-defaults-refusal-20')).textContent).toContain(
			"le compte a changé depuis l'affichage, rechargez",
		);
		expect(screen.getByTestId('account-vat-defaults-refusal-30').textContent).toContain('code inactif');
	});

	it('un code d’erreur inconnu : texte générique avec le code brut', async () => {
		api.apply.mockResolvedValue({
			accepted: [],
			failed: [{ accountId: 20, errorCode: 'QUELQUE_CHOSE', details: null }],
		});
		await rendu();
		await fireEvent.click(apply());
		expect((await screen.findByTestId('account-vat-defaults-refusal-20')).textContent).toContain(
			'refusé (QUELQUE_CHOSE)',
		);
	});

	it('revue P1, L-2 : un code choisi filtre ouvert reste affiché et envoyé quand on referme le filtre', async () => {
		await rendu();
		await fireEvent.click(screen.getByTestId('account-vat-defaults-show-all'));
		await fireEvent.click(screen.getByTestId('vat-defaults-40-vat-code'));
		await fireEvent.mouseDown(screen.getByTestId(`vat-defaults-40-vat-code-option-${INVESTISSEMENT.code}`));
		await fireEvent.click(screen.getByTestId('account-vat-defaults-show-all'));
		expect(screen.getByTestId('account-vat-defaults-row-5000')).toBeTruthy();
		expect(apply().textContent).toContain('Appliquer (4)');
		await fireEvent.click(apply());
		await waitFor(() => expect(api.apply).toHaveBeenCalledTimes(1));
		const corps = api.apply.mock.calls[0][0] as { accounts: { accountId: number; vatCodeId: number }[] };
		expect(corps.accounts).toContainEqual({ accountId: 40, version: 1, vatCodeId: INVESTISSEMENT.id });
	});

	it('revue P1, L-3 : liste des codes en vol, « Chargement… » ; en échec, un message et jamais l’identifiant', async () => {
		let rejeter: (e: unknown) => void = () => {};
		vat.codes.mockReturnValue(new Promise((_r, rej) => (rejeter = rej)));
		render(Page);
		await screen.findByTestId('account-vat-defaults-row-1500');
		expect(screen.getByTestId('account-vat-defaults-proposal-10').textContent).toContain('Chargement…');
		expect(screen.queryByTestId('account-vat-defaults-codes-error')).toBeNull();
		rejeter(new Error('réseau'));
		expect((await screen.findByTestId('account-vat-defaults-codes-error')).textContent).toContain(
			"La liste des codes TVA n'a pas pu être chargée",
		);
		const texte = screen.getByTestId('account-vat-defaults-proposal-10').textContent ?? '';
		expect(texte).not.toContain(String(INVESTISSEMENT.id));
		expect(texte.trim()).toBe('—');
	});

	it('revue P1, L-4 : une ligne décochée garde son code, atténué', async () => {
		await rendu();
		const cellule = screen.getByTestId('account-vat-defaults-code-cell-30');
		expect(cellule.dataset.applied).toBe('true');
		expect(cellule.className).not.toContain('opacity-50');
		await fireEvent.click(screen.getByTestId('account-vat-defaults-apply-30'));
		expect(cellule.dataset.applied).toBe('false');
		expect(cellule.dataset.attenue).toBe('true');
		// Revue P2, M-1 : le champ seul, non la cellule (la liste ouverte n'hérite de rien).
		expect(cellule.className.split(/\s+/)).toContain('[&_input]:opacity-50');
		expect(cellule.className.split(/\s+/)).not.toContain('opacity-50');
	});

	it('revue P2, M-1 : une ligne sans code n’est pas atténuée (on y choisit un code)', async () => {
		await rendu();
		await fireEvent.click(screen.getByTestId('account-vat-defaults-show-all'));
		const cellule = screen.getByTestId('account-vat-defaults-code-cell-40');
		expect(cellule.dataset.applied).toBe('false');
		expect(cellule.dataset.attenue).toBe('false');
		expect(cellule.className).not.toContain('opacity-50');
		// Un code choisi puis la case décochée : là seulement, l'atténuation.
		await fireEvent.click(screen.getByTestId('vat-defaults-40-vat-code'));
		await fireEvent.mouseDown(screen.getByTestId(`vat-defaults-40-vat-code-option-${INVESTISSEMENT.code}`));
		expect(cellule.className).not.toContain('opacity-50');
		await fireEvent.click(screen.getByTestId('account-vat-defaults-apply-40'));
		expect(cellule.dataset.attenue).toBe('true');
		expect(cellule.className).toContain('[&_input]:opacity-50');
	});

	it('plus de 500 lignes cochées : des appels séquentiels de 500 au plus', async () => {
		const accounts = Array.from({ length: 501 }, (_, i) => ({
			accountId: i + 1,
			number: String(3000 + i),
			name: `Produit ${i}`,
			accountType: 'Revenue' as const,
			version: 1,
			proposal: { rule: 'sale' as const, source: 'type' as const, vatCodeId: VENTE.id },
		}));
		api.proposals.mockResolvedValue({ accounts, excluded: REPONSE.excluded });
		render(Page);
		await screen.findByTestId('account-vat-defaults-row-3000');
		await fireEvent.click(apply());
		await waitFor(() => expect(api.apply).toHaveBeenCalledTimes(2));
		expect(api.apply.mock.calls.map((c) => (c[0] as { accounts: unknown[] }).accounts.length)).toEqual([500, 1]);
	});
});
