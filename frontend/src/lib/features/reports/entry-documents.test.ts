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

// Revue de code P1 de tva4b-6 (L4 c) — la lecture d'une pièce du dépôt, relevée.
const fetchVatReturnDocumentMock = vi.hoisted(() => vi.fn(async (_r: number, _d: number) => new Blob(['%PDF'])));
vi.mock('$lib/features/vat-returns/vat-return-documents.api', () => ({
	fetchVatReturnDocument: fetchVatReturnDocumentMock,
}));

// Story 41-5 (#235) — la lecture d'une pièce jointe, relevée.
const fetchEntryPieceMock = vi.hoisted(() => vi.fn(async (_id: number) => new Blob(['%PDF'])));
vi.mock('$lib/features/journal-entries/entry-pieces.api', () => ({ fetchEntryPiece: fetchEntryPieceMock }));

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import {
	entryDocumentLoader,
	entryDocumentErrorMessage,
	entryDocumentFileName,
	entryDocumentItemLabel,
	entryDocumentKindLabel,
	preferredDocument,
} from './entry-documents';
import type { EntryDocument } from './reports.types';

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

// Story tva4b-6 (AC-11) — la pièce du dépôt d'un décompte de TVA, justificatif de l'écriture de décompte.
describe('les pièces du décompte TVA (Story tva4b-6)', () => {
	const piece = (over: Partial<EntryDocument> = {}): EntryDocument => ({
		kind: 'vatReturnDocument',
		id: 31,
		number: null,
		fileName: 'portail-t2.pdf',
		vatReturnId: 12,
		documentKind: 'portal_pdf',
		...over,
	});

	it('libellé du genre, précisé par le genre de pièce (table de 84-6b), sans numéro', () => {
		expect(entryDocumentKindLabel('vatReturnDocument')).toBe('Pièce du décompte TVA');
		expect(entryDocumentItemLabel(piece())).toBe('Pièce du décompte TVA (PDF du portail) — portail-t2.pdf');
		expect(entryDocumentItemLabel(piece({ documentKind: 'xml_sent', fileName: 'depot.xml' }))).toBe(
			'Pièce du décompte TVA (XML envoyé) — depot.xml',
		);
		expect(entryDocumentItemLabel(piece({ fileName: undefined }))).toBe('Pièce du décompte TVA (PDF du portail)');
		expect(entryDocumentItemLabel(piece({ documentKind: undefined }))).toBe('Pièce du décompte TVA — portail-t2.pdf');
		expect(entryDocumentItemLabel(piece())).not.toContain('#31');
	});

	it('nom du fichier : `fileName`, à défaut `decompte-tva-{id}`', () => {
		expect(entryDocumentFileName(piece())).toBe('portail-t2.pdf');
		expect(entryDocumentFileName(piece({ fileName: undefined }))).toBe('decompte-tva-31');
	});

	it('preferredDocument : le PDF du portail d’abord, sinon le premier (listes sans pièce inchangées)', () => {
		const xml = piece({ id: 30, documentKind: 'xml_sent', fileName: 'depot.xml' });
		const pdf = piece();
		expect(preferredDocument([xml, pdf])).toBe(pdf);
		expect(preferredDocument([xml])).toBe(xml);
		const f = { kind: 'invoice' as const, id: 1, number: 'F-1', pdfStatus: 'frozen' };
		const a = { kind: 'creditNote' as const, id: 2, number: 'A-1' };
		expect(preferredDocument([f, a])).toBe(f);
	});

	// Revue de code P1 (L4 c) — la pièce se lit par son décompte ET son identifiant ; sans
	// `vatReturnId` (serveur incohérent), le lecteur rejette sans rien lire (mutation : le contrôle
	// de `vatReturnId` retiré de `readerOf`).
	it('entryDocumentLoader : la pièce lue par (décompte, pièce) ; sans vatReturnId, rejet sans lecture', async () => {
		fetchVatReturnDocumentMock.mockClear();
		await entryDocumentLoader(piece())();
		expect(fetchVatReturnDocumentMock).toHaveBeenCalledWith(12, 31);
		fetchVatReturnDocumentMock.mockClear();
		await expect(entryDocumentLoader(piece({ vatReturnId: undefined }))()).rejects.toThrow('sans vatReturnId');
		expect(fetchVatReturnDocumentMock).not.toHaveBeenCalled();
	});

	it('une erreur d’API d’une pièce : le message du serveur (410 VAT_RETURN_DOCUMENT_GONE)', () => {
		const err = { code: 'VAT_RETURN_DOCUMENT_GONE', status: 410, message: 'Le fichier de cette pièce est absent.' };
		expect(entryDocumentErrorMessage('vatReturnDocument', err)).toBe('Le fichier de cette pièce est absent.');
		expect(entryDocumentErrorMessage('supplierDocument', err)).toBeUndefined();
	});
});

// Story 41-5 (#235, AC1, AC2 ; M1) — la pièce jointe à l'écriture.
describe('une pièce jointe à une écriture', () => {
	const doc: EntryDocument = { kind: 'entryDocument', id: 12, number: null, fileName: 'ticket.pdf' };

	it('son genre et son nom, jamais son identifiant', () => {
		expect(entryDocumentKindLabel('entryDocument')).toBe('Pièce jointe');
		expect(entryDocumentItemLabel(doc)).toBe('Pièce jointe — ticket.pdf');
		expect(entryDocumentItemLabel({ ...doc, fileName: ' ' })).toBe('Pièce jointe');
	});

	it('le nom du fichier enregistré', () => {
		expect(entryDocumentFileName(doc)).toBe('ticket.pdf');
		expect(entryDocumentFileName({ ...doc, fileName: undefined })).toBe('piece-12');
	});

	it('lue par sa route, son échec dit par le serveur', async () => {
		await entryDocumentLoader(doc)();
		expect(fetchEntryPieceMock).toHaveBeenCalledWith(12);
		const err = { code: 'JOURNAL_ENTRY_DOCUMENT_GONE', status: 410, message: 'Le fichier est absent ou altéré.' };
		expect(entryDocumentErrorMessage('entryDocument', err)).toBe('Le fichier est absent ou altéré.');
	});
});
