// Story 114-4 (#1776, #2210) — rendu réel du formulaire de profil CSV en en-CH.
//
// Fichier distinct de `BankProfileForm.test.ts`, dont la moque d'`i18nMsg` rend le
// repli pour tout le fichier. Ici, la moque lit le CATALOGUE en-CH (`catalogueDe`),
// jamais un dictionnaire recopié à la main : recopié, le test fournirait lui-même la
// valeur qu'il affirme.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

vi.mock('./bank-profile.api', () => ({
	createBankProfile: vi.fn(),
	updateBankProfile: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const { catalogueDe } = await import('$lib/shared/i18n-repli-catalogue');
	const en = catalogueDe('../crates/kesh-i18n/locales', 'en-CH');
	return {
		i18nMsg: (key: string, fallback: string, args?: Record<string, unknown>) =>
			(en.get(key) || fallback).replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args?.[k] ?? '')),
		i18nLocale: () => 'en-CH',
	};
});

import { catalogueDe } from '$lib/shared/i18n-repli-catalogue';
import BankProfileForm from './BankProfileForm.svelte';

const en = catalogueDe('../crates/kesh-i18n/locales', 'en-CH');

function libelleDe(container: HTMLElement, id: string): string {
	return container.querySelector(`label[for="${id}"]`)?.textContent?.trim() ?? '';
}

describe('BankProfileForm — rendu en en-CH (Story 114-4)', () => {
	afterEach(() => cleanup());

	it('les légendes des colonnes et l’option vide de l’encodage sont celles du catalogue en-CH', () => {
		const { container } = render(BankProfileForm, { props: {} });
		expect(en.get('bank-import-profile-labels-col-amount')).toBe('amount');
		expect(libelleDe(container, 'col-amount-input')).toBe(en.get('bank-import-profile-labels-col-amount'));
		expect(libelleDe(container, 'col-date-input')).toBe(en.get('bank-import-profile-labels-col-date'));
		const vide = container.querySelector('[data-testid="encoding-select"] option[value=""]');
		expect(vide?.textContent?.trim()).toBe(en.get('bank-import-profile-labels-encoding-auto'));
		expect(vide?.textContent?.trim()).toBe('— Auto-detect —');
	});
});
