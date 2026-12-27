// Story 85-9 (#2053) — le taux d'un article, dans le sélecteur du catalogue, s'écrit avec une
// espace avant « % » dans les quatre langues : « 8,1 % » en français, « 8.1 % » ailleurs. Il
// passe par le formateur unique (`libelleTaux`) ; ce test rougit si le signe est recollé.
//
// Le mock i18n reproduit l'interpolation du vrai `i18nMsg` sur le texte de repli : le gabarit
// `common-vat-rate` des catalogues est tenu par `ecriture-des-taux.test.ts`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

const localeTest = vi.hoisted(() => ({ value: 'fr-CH' }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => localeTest.value,
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? ''))
			: fallback,
}));

vi.mock('$lib/features/products/products.api', () => ({
	listProducts: vi.fn(async () => ({
		items: [
			{
				id: 1,
				companyId: 1,
				name: 'Conseil',
				description: null,
				unitPrice: '100.00',
				vatRate: '8.10',
				defaultRevenueAccountId: null,
				active: true,
				version: 1,
				createdAt: '2026-01-01T00:00:00',
				updatedAt: '2026-01-01T00:00:00',
			},
		],
		total: 1,
		limit: 50,
		offset: 0,
	})),
}));

vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

import ProductPicker from './ProductPicker.svelte';
import { listProducts } from '$lib/features/products/products.api';

async function settle() {
	await new Promise((r) => setTimeout(r, 50));
}

afterEach(() => {
	cleanup();
	localeTest.value = 'fr-CH';
});

describe('ProductPicker — une espace avant « % » dans le taux de l’article (85-9, #2053)', () => {
	it.each([
		['fr-CH', 'TVA 8,1 %'],
		['de-CH', 'TVA 8.1 %'],
		['it-CH', 'TVA 8.1 %'],
		['en-CH', 'TVA 8.1 %'],
	])('%s : « %s »', async (locale, attendu) => {
		localeTest.value = locale;
		render(ProductPicker, { open: true, onOpenChange: () => {}, onSelect: () => {} });
		await settle();
		const entree = document.querySelector('[role="dialog"] ul li button') as HTMLElement | null;
		expect(entree, 'le sélecteur doit proposer l’article').toBeTruthy();
		const texte = entree!.textContent ?? '';
		expect(texte).toContain(attendu);
		expect(texte).not.toMatch(/\d%/);
	});
});

// Story 119-3 (#2226) — un prix à fraction de centime se lit en entier, comme la ligne le recevra.
describe('ProductPicker — le prix d’un article (119-3, #2226)', () => {
	// MUTATION : `formatInvoiceTotal` remis.
	it.each([
		['0.1250', '0.1250 CHF'],
		['1500.0000', '1’500.00 CHF'],
	])('%s se lit « %s »', async (unitPrice, attendu) => {
		const r = await listProducts({});
		vi.mocked(listProducts).mockResolvedValueOnce({ ...r, items: [{ ...r.items[0], unitPrice }] });
		render(ProductPicker, { open: true, onOpenChange: () => {}, onSelect: () => {} });
		await settle();
		const texte = document.querySelector('[role="dialog"] ul li button')?.textContent ?? '';
		expect(texte.replace(/\s+/g, ' ')).toContain(`Conseil ${attendu}`);
	});
});
