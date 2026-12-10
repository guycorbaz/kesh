// Story 53-1a (D8, revue P1 E1) puis 78-3 — la modale « Remplacer le brouillon ? » de
// l'assistant TVA, hors du `<fieldset>`, ne doit laisser partir la saisie ni par Valider ni
// par Ctrl+S, ni jeter un brouillon de champ par le `blur()`. Le cas « envoi parti, modale
// ouverte » est inatteignable depuis la 78-3 (D7) et n'est plus testé. L'assistant est
// remplacé par un bouton qui rend un résultat fixe.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, screen, cleanup, waitFor, within } from '@testing-library/svelte';

const { createMock, toastError } = vi.hoisted(() => ({ createMock: vi.fn(), toastError: vi.fn() }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: createMock,
	updateJournalEntry: vi.fn()
}));
vi.mock('svelte-sonner', () => ({ toast: { error: toastError, success: vi.fn() } }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));
vi.mock('$lib/shared/utils/local-date', () => ({ todayLocal: () => '2026-03-15' }));
vi.mock('./VatAssistant.svelte', async () => ({
	default: (await import('./test-stubs/VatAssistantStub.svelte')).default
}));

import JournalEntryForm from './JournalEntryForm.svelte';
import formSource from './JournalEntryForm.svelte?raw';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

function account(id: number, number: string): AccountResponse {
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
		createdAt: '',
		updatedAt: ''
	};
}

const tick = () => new Promise((r) => setTimeout(r, 0));

async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

/** Une saisie valide « Vente 1 », puis la modale de remplacement ouverte par l'assistant. */
async function saisieAvecModale() {
	render(JournalEntryForm, {
		props: {
			accounts: [account(1, '1000'), account(2, '2000')],
			accountsLoadError: false,
			onRetryAccounts: () => {},
			onSuccess: vi.fn(),
			onCancel: vi.fn()
		}
	});
	await fireEvent.input(document.getElementById('entry-description')!, {
		target: { value: 'Vente 1' }
	});
	await pick(0, '1000');
	await pick(1, '2000');
	const montants = screen.getAllByPlaceholderText('0.00');
	await fireEvent.input(montants[0], { target: { value: '100.00' } });
	await fireEvent.input(montants[3], { target: { value: '100.00' } });
	await fireEvent.click(screen.getByTestId('stub-vat-apply'));
	expect(screen.getByRole('dialog')).toBeTruthy();
}

beforeEach(() => {
	createMock.mockReset();
	toastError.mockReset();
});
afterEach(() => cleanup());

describe('JournalEntryForm — la modale de remplacement de l’assistant TVA et le gel', () => {
	it('Ctrl+S, modale ouverte, n’envoie rien', async () => {
		await saisieAvecModale();
		// #1653 : `fireEvent` rend le retour de `dispatchEvent`, `false` quand un écouteur a
		// annulé l'événement : le navigateur n'enregistre pas la page, même modale ouverte.
		const poursuivi = await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
		await tick();
		expect(poursuivi).toBe(false);
		expect(createMock).not.toHaveBeenCalled();
		expect(screen.getByRole('dialog')).toBeTruthy();
	});

	// Story 78-3 (#1655, AC-3, AC-4, AC-7) : le test de la 53-1a « envoi parti, modale
	// ouverte (J5) » est remplacé. Il n'atteignait J5 qu'en cliquant « Valider » modale
	// ouverte, scénario que `canSubmit` refuse désormais ; son assertion « saisie non
	// réécrite » passe ici.
	it('Valider reste inactif et n’envoie rien, modale ouverte', async () => {
		await saisieAvecModale();
		const valider = screen.getByRole('button', { name: 'Valider' }) as HTMLButtonElement;
		expect(valider.disabled).toBe(true);
		// Clic forcé : un `disabled` retiré à la main ne doit rien envoyer non plus.
		valider.disabled = false;
		await fireEvent.click(valider);
		await tick();
		expect(createMock).not.toHaveBeenCalled();
		expect(screen.getByRole('dialog')).toBeTruthy();
		expect((document.getElementById('entry-description') as HTMLInputElement).value).toBe('Vente 1');
		expect((screen.getAllByPlaceholderText('0.00')[0] as HTMLInputElement).value).toBe('100.00');
	});

	// Story 78-3 (#1787, AC-5) : la garde précède le `blur()`, qui jetterait le brouillon
	// d'un champ de compte resté actif derrière la modale.
	it('Ctrl+S, modale ouverte, n’appelle pas blur()', async () => {
		await saisieAvecModale();
		const blur = vi.spyOn(HTMLElement.prototype, 'blur');
		try {
			// `false` : le gestionnaire a bien tourné (il annule l'événement, #1653) ; sans
			// cela, un gestionnaire détaché ferait passer l'assertion à vide.
			const poursuivi = await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
			await tick();
			expect(poursuivi).toBe(false);
			expect(blur).not.toHaveBeenCalled();
		} finally {
			blur.mockRestore();
		}
	});

	it('la modale est un dialogue du composant du projet', async () => {
		await saisieAvecModale();
		const dialogue = screen.getByRole('dialog');
		expect(dialogue.getAttribute('data-slot')).toBe('dialog-content');
		// Le focus entre dans la modale (bits-ui le pose au `requestAnimationFrame`).
		// « Sur Annuler » se prouve par l'E2E : `tabbable` ne trouve rien sous jsdom.
		await waitFor(() => expect(dialogue.contains(document.activeElement)).toBe(true));
	});

	it('Échap ferme sans toucher le brouillon', async () => {
		await saisieAvecModale();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect((document.getElementById('entry-description') as HTMLInputElement).value).toBe('Vente 1');
		expect((screen.getAllByPlaceholderText('0.00')[0] as HTMLInputElement).value).toBe('100.00');
		// Le composant relie `open` en interne et se ferme seul : seul `Valider`, de
		// nouveau actif, prouve que `pendingAssistant` est revenu à `null` (mutation M4).
		expect((screen.getByRole('button', { name: 'Valider' }) as HTMLButtonElement).disabled).toBe(false);
	});

	it('Annuler ferme sans toucher le brouillon', async () => {
		await saisieAvecModale();
		await fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Annuler' }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect((document.getElementById('entry-description') as HTMLInputElement).value).toBe('Vente 1');
	});

	it('Remplacer applique l’assistant et ferme', async () => {
		await saisieAvecModale();
		await fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Remplacer' }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		// Les lignes de l'assistant (50.00) remplacent celles du brouillon (100.00).
		expect((screen.getAllByPlaceholderText('0.00')[0] as HTMLInputElement).value).toBe('50.00');
	});

	// #1849 — la phrase de la modale dit ce que « Remplacer » fait : les lignes et le journal
	// sont remplacés, le libellé saisi est gardé (et non « tout le brouillon écrasé »).
	it('la phrase annonce les lignes et le journal remplacés, le libellé gardé — et le libellé l’est', async () => {
		await saisieAvecModale();
		const phrase = within(screen.getByRole('dialog')).getByText(/Continuer/).textContent ?? '';
		expect(phrase).toContain('remplacera les lignes et le journal');
		expect(phrase).toContain('un libellé déjà saisi est gardé');
		expect(phrase).not.toContain('écrasera');
		await fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Remplacer' }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect((document.getElementById('entry-description') as HTMLInputElement).value).toBe('Vente 1');
	});
});

// Story 82-1b (AC-3, AC-9, C-82-1b-8) — le journal rendu par l'assistant, et le rappel
// `settled` sur chaque chemin de la confirmation (une seule fois par réponse).
describe('JournalEntryForm — journal et `settled` de l’Assistant TVA (82-1b)', () => {
	const g = globalThis as { __vatAssistantStubSettled?: (a: boolean) => void };
	let settled: ReturnType<typeof vi.fn>;
	beforeEach(() => {
		settled = vi.fn();
		g.__vatAssistantStubSettled = settled as unknown as (a: boolean) => void;
	});
	afterEach(() => {
		delete g.__vatAssistantStubSettled;
	});

	it('vente : le journal passe à « Ventes »', async () => {
		render(JournalEntryForm, {
			props: { accounts: [account(1, '1000'), account(2, '2000')], accountsLoadError: false, onRetryAccounts: () => {}, onSuccess: vi.fn(), onCancel: vi.fn() }
		});
		await fireEvent.click(screen.getByTestId('stub-vat-apply-sale'));
		await tick();
		expect(document.getElementById('entry-journal')?.textContent).toContain('Ventes');
		expect(settled).toHaveBeenCalledWith(true);
	});

	it('Annuler : settled(false), une seule fois', async () => {
		await saisieAvecModale();
		await fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Annuler' }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(settled.mock.calls).toEqual([[false]]);
	});

	it('Échap : settled(false), une seule fois', async () => {
		await saisieAvecModale();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(settled.mock.calls).toEqual([[false]]);
	});

	it('Remplacer : settled(true), une seule fois', async () => {
		await saisieAvecModale();
		await fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Remplacer' }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(settled.mock.calls).toEqual([[true]]);
	});
});

// Story 78-3 (AC-1) : aucun `role="dialog"` écrit à la main dans le formulaire.
// Angles morts assumés : un rôle calculé (`role={cond ? 'dialog' : …}`), `role="alertdialog"`
// et un `aria-modal` seul ne sont pas vus ; aucun n'existe dans `JournalEntryForm.svelte`.
const aDialogueAMain = (src: string) => /role\s*=\s*\{?\s*["']dialog/.test(src);

describe('JournalEntryForm — aucun dialogue écrit à la main (78-3, AC-1)', () => {
	it('la sonde reconnaît un dialogue écrit à la main', () => {
		expect(aDialogueAMain('<div role="dialog" aria-modal="true">')).toBe(true);
		expect(aDialogueAMain("<div role='dialog'>")).toBe(true);
		expect(aDialogueAMain("<div role={'dialog'}>")).toBe(true);
		expect(aDialogueAMain('<div role = "dialog">')).toBe(true);
		expect(aDialogueAMain('<Dialog.Content>')).toBe(false);
	});

	it('le formulaire n’écrit aucun role="dialog"', () => {
		expect(aDialogueAMain(formSource)).toBe(false);
	});
});
