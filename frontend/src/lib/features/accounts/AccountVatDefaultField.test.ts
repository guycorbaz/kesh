// Story 81-5b (AC-1) — le champ « Code TVA par défaut » : « Aucune » et les codes actifs, le
// code inactif du compte ouvert gardé, désactivé et vidé sur un rôle de TVA. Story 81-1d
// (AC-5) : le champ rend le sélecteur de code TVA (`VatCodeSelect`), filtré par le type du
// compte, sans méthode ; sa valeur est l'identifiant ou `null`.
//
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import Harness from './AccountVatDefaultFieldHarness.svelte';

function code(id: number, active = true, kind: VatCodeResponse['kind'] = 'purchase'): VatCodeResponse {
	return {
		id,
		code: `C${id}`,
		label: `Libellé ${id}`,
		kind,
		formBox: 400,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active,
		version: 1,
		inUse: false,
		equivalences: [],
		jurisdiction: 'CH',
	};
}

const CODES = [code(1), code(2, false), code(3), code(4, true, 'sale')];

const champ = () => screen.getByTestId('h-dialog-vat-default-vat-code') as HTMLInputElement;
const options = () =>
	Array.from(document.querySelectorAll('#h-dialog-vat-default-vat-code-listbox [role="option"]')).map((o) =>
		o.getAttribute('data-testid'),
	);

describe('AccountVatDefaultField', () => {
	it('le libellé visible vise le sélecteur ; « Aucune », puis les codes du type du compte (mutation : `<label for>` resté sur l’ancien id)', async () => {
		render(Harness, { codes: CODES, accountType: 'Expense' });
		const c = await screen.findByTestId('h-dialog-vat-default-vat-code');
		expect(c.id).toBe('h-dialog-vat-default-vat-code');
		expect(document.querySelector('label[for="h-dialog-vat-default-vat-code"]')?.textContent?.trim()).toBe(
			'Code TVA par défaut',
		);
		expect(champ().value).toBe('Aucune');
		await fireEvent.click(champ());
		expect(options()).toEqual([
			'h-dialog-vat-default-vat-code-none',
			'h-dialog-vat-default-vat-code-option-C1',
			'h-dialog-vat-default-vat-code-option-C3',
			'h-dialog-vat-default-vat-code-others',
		]);
		expect(screen.getByTestId('h-dialog-vat-default-vat-code-option-C1').textContent?.trim()).toBe(
			'Libellé 1 (C1 · 400)',
		);
	});

	it('le choix lie l’identifiant numérique (mutation : valeur en texte)', async () => {
		render(Harness, { codes: CODES, accountType: 'Expense' });
		await fireEvent.click(champ());
		await fireEvent.mouseDown(screen.getByTestId('h-dialog-vat-default-vat-code-option-C3'));
		expect(screen.getByTestId('h-state').textContent).toBe('number:3');
	});

	it('le code inactif du compte ouvert reste offert et marqué après un autre choix (mutation : options tirées de `value`)', async () => {
		render(Harness, { codes: CODES, accountType: 'Expense', current: 2, initial: 2 });
		expect(champ().value).toBe('Libellé 2 (C2 · 400) (inactif)');
		await fireEvent.click(champ());
		await fireEvent.mouseDown(screen.getByTestId('h-dialog-vat-default-vat-code-option-C1'));
		expect(screen.getByTestId('h-state').textContent).toBe('number:1');
		await fireEvent.click(champ());
		expect(screen.getByTestId('h-dialog-vat-default-vat-code-option-C2').textContent).toMatch(/\(inactif\)/);
		await fireEvent.mouseDown(screen.getByTestId('h-dialog-vat-default-vat-code-option-C2'));
		expect(screen.getByTestId('h-state').textContent).toBe('number:2');
	});

	it('ni « Selon compte » ni « (défaut du compte) » : le champ EST le défaut du compte', () => {
		render(Harness, { codes: CODES, accountType: 'Expense', current: 1, initial: 1 });
		expect(champ().value).toBe('Libellé 1 (C1 · 400)');
	});

	it('rôle de TVA : désactivé, vidé, la phrase affichée ; retour à un autre rôle : vide (mutation : valeur gardée)', async () => {
		render(Harness, { codes: CODES, accountType: 'Expense', initial: 1 });
		expect(screen.queryByTestId('h-dialog-vat-default-vat-code-hint')).toBeNull();
		await fireEvent.click(screen.getByTestId('h-vat-role'));
		await waitFor(() => expect(screen.getByTestId('h-state').textContent).toBe('null'));
		expect(champ().disabled).toBe(true);
		expect(screen.getByTestId('h-dialog-vat-default-vat-code-hint').textContent?.trim()).toBe(
			'Un compte de TVA ne porte pas de code TVA par défaut.',
		);
		expect(champ().getAttribute('aria-describedby')).toContain('h-dialog-vat-default-vat-code-hint');
		await fireEvent.click(screen.getByTestId('h-vat-role'));
		await waitFor(() => expect(champ().disabled).toBe(false));
		expect(screen.getByTestId('h-state').textContent).toBe('null');
		expect(screen.queryByTestId('h-dialog-vat-default-vat-code-hint')).toBeNull();
	});
});
