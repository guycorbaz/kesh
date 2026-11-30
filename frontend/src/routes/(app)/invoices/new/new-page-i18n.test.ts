// Story 58-4 (#339, AC4) — `invoices/new` : le titre de l'onglet (`<title>`, écrit dans
// `document.head`, hors du `container`) et le `h1` passent par `i18nMsg`. `i18nMsg` est simulé
// par une marque ; `InvoiceForm` est remplacé par un vide (hors périmètre : #1775).
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string) => `⟦${key}⟧`,
}));
vi.mock('$lib/components/invoices/InvoiceForm.svelte', async () => {
	const { createRawSnippet } = await import('svelte');
	void createRawSnippet;
	return { default: () => {} };
});

import Page from './+page.svelte';

afterEach(() => {
	cleanup();
	document.title = '';
});

describe('invoices/new — titre et h1 traduits', () => {
	it('<title> : ⟦invoice-new-title⟧ — Kesh, le suffixe restant celui de stripBrand', () => {
		render(Page);
		expect(document.title).toBe('⟦invoice-new-title⟧ — Kesh');
	});

	it('h1 : la clé du titre', () => {
		const { container } = render(Page);
		expect(container.querySelector('h1')?.textContent).toBe('⟦invoice-new-title⟧');
	});
});
