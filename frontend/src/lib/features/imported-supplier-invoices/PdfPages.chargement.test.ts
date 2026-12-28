// Story 41-7 (AC5) — le lecteur lui-même ne se charge pas : un refus, et *Télécharger*.
import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: (_k: string, fallback: string) => fallback }));
vi.mock('./pdf-reader', () => {
	throw new Error('module non chargé');
});

import PdfPages from './PdfPages.svelte';

afterEach(cleanup);

it('module non chargé : « Ce PDF n’a pas pu être affiché », et *Télécharger* (mutation : `catch` extérieur retiré)', async () => {
	const r = render(PdfPages, { blob: new Blob(['x'], { type: 'application/pdf' }), fileName: 'a.pdf' });
	expect((await r.findByTestId('pdf-preview-refusal')).textContent).toContain('Ce PDF n’a pas pu être affiché');
	expect(r.getByTestId('pdf-preview-download')).toBeTruthy();
});
