/**
 * Story 74-5 (#1724) — le libellé d'un justificatif est assemblé par un message à variables de chaque locale
 * (`reports-nav-documents-item`, `reports-nav-documents-item-file`), non par concaténation.
 *
 * Le VRAI `i18nMsg` est employé (catalogue vide : le repli, variables remplacées), enveloppé pour relever ses
 * appels : un simulacre qui remplace déjà par une fonction ferait passer le cas `$&` par construction.
 */
import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', async (importOriginal) => {
	const vrai = await importOriginal<typeof import('$lib/shared/utils/i18n.svelte')>();
	return { ...vrai, i18nMsg: vi.fn(vrai.i18nMsg) };
});

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { entryDocumentItemLabel } from './entry-documents';

const appelsDe = (cle: string) => vi.mocked(i18nMsg).mock.calls.filter((c) => c[0] === cle);

describe('entryDocumentItemLabel (Story 74-5, #1724)', () => {
	it('document fournisseur : la clé à trois variables (mutation : retour à la concaténation → rouge)', () => {
		vi.mocked(i18nMsg).mockClear();
		const label = entryDocumentItemLabel({ kind: 'supplierDocument', id: 18, number: 'FF-2026-004', fileName: 'facture-mai.pdf' });
		expect(label).toBe('Document fournisseur FF-2026-004 — facture-mai.pdf');
		expect(appelsDe('reports-nav-documents-item-file')).toEqual([
			['reports-nav-documents-item-file', '{ $kind } { $number } — { $fileName }', { kind: 'Document fournisseur', number: 'FF-2026-004', fileName: 'facture-mai.pdf' }],
		]);
	});

	it('facture sans numéro : la clé à deux variables, l’identifiant à défaut', () => {
		vi.mocked(i18nMsg).mockClear();
		expect(entryDocumentItemLabel({ kind: 'invoice', id: 42, number: null, pdfStatus: 'frozen' })).toBe('Facture #42');
		expect(appelsDe('reports-nav-documents-item')).toEqual([
			['reports-nav-documents-item', '{ $kind } { $number }', { kind: 'Facture', number: '#42' }],
		]);
		expect(appelsDe('reports-nav-documents-item-file')).toEqual([]);
	});

	it('un nom de fichier qui contient `$&` ou `{ $x }` est rendu tel quel', () => {
		expect(
			entryDocumentItemLabel({ kind: 'supplierDocument', id: 1, number: 'A', fileName: 'prix $& { $kind }.pdf' }),
		).toBe('Document fournisseur A — prix $& { $kind }.pdf');
	});
});
