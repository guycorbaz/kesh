/**
 * Story 55-3b (AC-2, AC-3, AC-5, AC-11) — la visionneuse des justificatifs : la liste au-dessus de
 * `DocumentPreview`, le lecteur de chaque genre, « PDF pas encore émis » sans rien lire, la lecture unique.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));
// Story 41-7 — le lecteur PDF est simulé : jsdom n'a ni canevas ni worker.
vi.mock('$lib/features/imported-supplier-invoices/pdf-reader', () => ({
	openPdf: () => fakePdf().opening,
	refusalOf: () => 'unreadable',
}));
vi.mock('./reports.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('./reports.api')>()),
	fetchEntryDocuments: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/invoices/invoices.api')>()),
	fetchInvoicePdf: vi.fn(),
}));
vi.mock('$lib/features/credit-notes/credit-notes.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/credit-notes/credit-notes.api')>()),
	fetchCreditNotePdf: vi.fn(),
}));
vi.mock('$lib/features/imported-supplier-invoices/imported-supplier-invoices.api', () => ({
	fetchSupplierInvoiceSourceDocument: vi.fn(),
}));
// Story tva4b-6 — le lecteur d'une pièce du dépôt d'un décompte de TVA.
vi.mock('$lib/features/vat-returns/vat-return-documents.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/vat-returns/vat-return-documents.api')>()),
	fetchVatReturnDocument: vi.fn(),
}));

const auth = vi.hoisted(() => ({ currentUser: { role: 'Admin' } }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

import * as invoicesApi from '$lib/features/invoices/invoices.api';
import * as creditNotesApi from '$lib/features/credit-notes/credit-notes.api';
import * as supplierApi from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.api';
import * as vatDocsApi from '$lib/features/vat-returns/vat-return-documents.api';
import { fakePdf, stubLayout } from '$lib/features/imported-supplier-invoices/pdf-test-doubles';
import EntryDocumentsViewer from './EntryDocumentsViewer.svelte';
import type { EntryDocument } from './reports.types';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

const invoicePdf = vi.mocked(invoicesApi.fetchInvoicePdf);
const creditNotePdf = vi.mocked(creditNotesApi.fetchCreditNotePdf);
const supplierDoc = vi.mocked(supplierApi.fetchSupplierInvoiceSourceDocument);
const vatDoc = vi.mocked(vatDocsApi.fetchVatReturnDocument);

/** Story 115-2a (#1713) — la visionneuse ne fige jamais. */
const SANS_FIGER = { freeze: false };

const pdf = () => new Blob(['%PDF-1.7'], { type: 'application/pdf' });
const vide = () => new Blob([], { type: 'application/pdf' });

const facture = (over: Partial<EntryDocument> = {}): EntryDocument => ({
	kind: 'invoice',
	id: 42,
	number: 'F-2026-0007',
	pdfStatus: 'frozen',
	...over,
});
const avoir = (over: Partial<EntryDocument> = {}): EntryDocument => ({
	kind: 'creditNote',
	id: 3,
	number: 'AV-2026-0001',
	...over,
});
const fournisseur = (over: Partial<EntryDocument> = {}): EntryDocument => ({
	kind: 'supplierDocument',
	id: 18,
	number: 'FF-2026-004',
	fileName: 'facture-mai.pdf',
	...over,
});

beforeEach(() => {
	vi.clearAllMocks();
	let n = 0;
	stubLayout();
	vi.spyOn(URL, 'createObjectURL').mockImplementation(() => `blob:doc-${++n}`);
	vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
	invoicePdf.mockImplementation(async () => pdf());
	creditNotePdf.mockImplementation(async () => pdf());
	supplierDoc.mockImplementation(async () => pdf());
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
	vi.restoreAllMocks();
});

/** Le nom accessible du cadre de l'aperçu PDF, une fois le document ouvert. */
async function nomDuCadre(r: { findByTestId: (id: string) => Promise<HTMLElement> }): Promise<string | null> {
	return (await r.findByTestId('pdf-preview-pages')).getAttribute('aria-label');
}

describe('EntryDocumentsViewer', () => {
	it('un seul justificatif : aucune liste, la visionneuse l’ouvre directement (mutation : liste rendue à un élément)', async () => {
		const r = render(EntryDocumentsViewer, { documents: [facture()] });
		expect(r.queryByTestId('entry-documents-list')).toBeNull();
		expect(await nomDuCadre(r)).toBe('Aperçu de facture-F-2026-0007.pdf, lecture seule');
		expect(invoicePdf).toHaveBeenCalledTimes(1);
		expect(invoicePdf).toHaveBeenCalledWith(42, SANS_FIGER);
	});

	it('deux justificatifs : la liste en haut, le premier affiché et marqué ; un clic sur le second ne lit que lui (mutation : sélection ignorée)', async () => {
		const r = render(EntryDocumentsViewer, { documents: [facture(), avoir()] });
		const list = r.getByTestId('entry-documents-list');
		expect(list.querySelectorAll('li')).toHaveLength(2);
		expect(r.getByTestId('entry-documents-item-invoice-42').getAttribute('aria-current')).toBe('true');
		expect(r.getByTestId('entry-documents-item-creditNote-3').getAttribute('aria-current')).toBeNull();
		await r.findByTestId('document-preview-pdf');
		expect(invoicePdf).toHaveBeenCalledTimes(1);
		await fireEvent.click(r.getByTestId('entry-documents-item-creditNote-3'));
		await waitFor(() => expect(creditNotePdf).toHaveBeenCalledWith(3));
		expect(creditNotePdf).toHaveBeenCalledTimes(1);
		expect(invoicePdf).toHaveBeenCalledTimes(1);
		expect(r.getByTestId('entry-documents-item-creditNote-3').getAttribute('aria-current')).toBe('true');
		await waitFor(async () =>
			expect(await nomDuCadre(r)).toBe('Aperçu de avoir-AV-2026-0001.pdf, lecture seule'),
		);
	});

	it('libellés de la liste : genre, numéro (l’identifiant à défaut), nom du fichier fournisseur', () => {
		const r = render(EntryDocumentsViewer, {
			documents: [facture({ number: null }), avoir(), fournisseur()],
		});
		expect(r.getByTestId('entry-documents-item-invoice-42').textContent?.trim()).toBe('Facture #42');
		expect(r.getByTestId('entry-documents-item-creditNote-3').textContent?.trim()).toBe('Avoir AV-2026-0001');
		expect(r.getByTestId('entry-documents-item-supplierDocument-18').textContent?.trim()).toBe(
			'Document fournisseur FF-2026-004 — facture-mai.pdf',
		);
	});

	for (const [cas, status] of [
		['notFrozen', 'notFrozen'],
		['champ absent', undefined],
		['valeur inconnue', 'external'],
	] as const) {
		it(`facture « ${cas} » : « PDF pas encore émis », aucun lecteur, aucun DocumentPreview (mutation : lecteur de facture appelé)`, async () => {
			const r = render(EntryDocumentsViewer, { documents: [facture({ pdfStatus: status })] });
			await new Promise((res) => setTimeout(res, 10));
			// Assertions d'abord sur la lecture : c'est elle qui figerait la facture.
			expect(invoicePdf).not.toHaveBeenCalled();
			expect(r.queryByTestId('document-preview')).toBeNull();
			const msg = r.queryByTestId('entry-documents-not-issued');
			expect(msg?.getAttribute('role')).toBe('status');
			expect(msg?.textContent).toContain('PDF pas encore émis');
		});
	}

	// Story 115-3a (AC3) — mutation : la phrase de `notFrozen`.
	// Relecture de #2311, LOW 6 : la Consultation ne peut pas joindre (mutation : la même phrase à tous).
	it.each([
		['Admin', "L'original de cette facture manque : joignez-le depuis la facture."],
		['Comptable', "L'original de cette facture manque : joignez-le depuis la facture."],
		['Consultation', "L'original de cette facture manque."],
	])('facture `missing`, %s : l’original manque, aucun lecteur', async (role, phrase) => {
		auth.currentUser.role = role;
		const r = render(EntryDocumentsViewer, { documents: [facture({ pdfStatus: 'missing' })] });
		await new Promise((res) => setTimeout(res, 10));
		expect(invoicePdf).not.toHaveBeenCalled();
		expect(r.queryByTestId('document-preview')).toBeNull();
		expect(r.getByTestId('entry-documents-not-issued').textContent?.trim()).toBe(phrase);
		auth.currentUser.role = 'Admin';
	});

	for (const [cas, doc] of [
		['facture figée', facture()],
		['avoir', avoir()],
		['document fournisseur', fournisseur()],
	] as const) {
		it(`${cas} : aucun message « pas encore émis » (mutation : message toujours affiché)`, async () => {
			const r = render(EntryDocumentsViewer, { documents: [doc] });
			expect(r.queryByTestId('entry-documents-not-issued')).toBeNull();
			await r.findByTestId('document-preview-pdf');
		});
	}

	it('le message suit l’élément CHOISI : notFrozen puis frozen, un clic sur la seconde ouvre son PDF (mutation : état tenu par list[0])', async () => {
		const r = render(EntryDocumentsViewer, {
			documents: [facture({ id: 1, number: 'F-1', pdfStatus: 'notFrozen' }), facture({ id: 2, number: 'F-2' })],
		});
		expect(r.getByTestId('entry-documents-not-issued')).toBeTruthy();
		await fireEvent.click(r.getByTestId('entry-documents-item-invoice-2'));
		expect(r.queryByTestId('entry-documents-not-issued')).toBeNull();
		await r.findByTestId('document-preview-pdf');
		expect(invoicePdf).toHaveBeenCalledTimes(1);
		expect(invoicePdf).toHaveBeenCalledWith(2, SANS_FIGER);
	});

	it('les trois lecteurs et leurs noms de repli (numéro nul : identifiant ; fichier fournisseur absent : justificatif-<id>)', async () => {
		for (const [doc, lecteur, nom] of [
			[facture({ number: null }), invoicePdf, 'facture-42.pdf'],
			[avoir({ number: null }), creditNotePdf, 'avoir-3.pdf'],
			[fournisseur({ fileName: undefined }), supplierDoc, 'justificatif-18'],
			[fournisseur(), supplierDoc, 'facture-mai.pdf'],
		] as const) {
			vi.clearAllMocks();
			const r = render(EntryDocumentsViewer, { documents: [doc] });
			expect(await nomDuCadre(r)).toBe(`Aperçu de ${nom}, lecture seule`);
			expect(lecteur).toHaveBeenCalledTimes(1);
			expect(lecteur.mock.calls).toEqual([lecteur === invoicePdf ? [doc.id, SANS_FIGER] : [doc.id]]);
			r.unmount();
		}
	});

	it('un Blob vide, pour chacun des trois genres : « Le document reçu est vide. » (mutation : contrôle de taille retiré)', async () => {
		invoicePdf.mockImplementation(async () => vide());
		creditNotePdf.mockImplementation(async () => vide());
		supplierDoc.mockImplementation(async () => vide());
		for (const doc of [facture(), avoir(), fournisseur()]) {
			const r = render(EntryDocumentsViewer, { documents: [doc] });
			await waitFor(() =>
				expect(r.queryByTestId('document-preview-error')?.textContent?.trim()).toBe(
					'Le document reçu est vide.',
				),
			);
			r.unmount();
		}
	});

	it('410 INVOICE_PDF_GONE : le message du serveur, qui nomme le fichier (pdfErrorMessage)', async () => {
		invoicePdf.mockRejectedValue({
			code: 'INVOICE_PDF_GONE',
			status: 410,
			message: 'Le PDF émis de cette facture est introuvable : restaurez abc.pdf.',
		});
		const r = render(EntryDocumentsViewer, { documents: [facture()] });
		expect((await r.findByTestId('document-preview-error')).textContent?.trim()).toBe(
			'Le PDF émis de cette facture est introuvable : restaurez abc.pdf.',
		);
	});

	// Story 115-2a (#1713, AC4) — la liste datait : mutation, le cas `INVOICE_PDF_NOT_FROZEN` retiré.
	it.each([
		['INVOICE_PDF_NOT_FROZEN', 'PDF pas encore émis'],
		['INVOICE_ORIGINAL_PDF_MISSING', "L'original de cette facture manque"],
	])('409 %s : « %s », comme si la liste l’avait dit', async (code, phrase) => {
		invoicePdf.mockRejectedValueOnce({ code, status: 409, message: 'message du serveur' });
		const r = render(EntryDocumentsViewer, { documents: [facture()] });
		const annonce = await r.findByTestId('document-preview-error');
		expect(annonce.textContent).toContain(phrase);
		// Annoncée au lecteur d'écran, comme quand la liste le dit (mutation : `role` retiré).
		expect(annonce.getAttribute('role')).toBe('status');
	});

	// Story 74-5 (#1725) — la visionneuse affiche, elle ne télécharge pas : un code sans message propre ne dit
	// plus « Erreur lors du téléchargement du PDF ». Mutation : second argument de `pdfErrorMessage` ignoré →
	// rouge ; repli appliqué aux codes nommés → le cas `PDF_GENERATION_FAILED` rougit.
	it('facture ou avoir, code sans message propre : « Le document n’a pas pu être affiché. »', async () => {
		for (const [kind, lecteur, doc] of [
			['invoice', invoicePdf, facture()],
			['creditNote', creditNotePdf, avoir()],
		] as const) {
			lecteur.mockRejectedValueOnce({ code: 'INTERNAL_ERROR', status: 500, message: 'boom' });
			const r = render(EntryDocumentsViewer, { documents: [doc] });
			expect((await r.findByTestId('document-preview-error')).textContent?.trim(), kind).toBe(
				'Le document n’a pas pu être affiché.',
			);
			r.unmount();
		}
	});

	it('un code nommé garde sa clé (`PDF_GENERATION_FAILED`), non le repli de la visionneuse', async () => {
		invoicePdf.mockRejectedValueOnce({ code: 'PDF_GENERATION_FAILED', status: 500, message: 'message du serveur' });
		const r = render(EntryDocumentsViewer, { documents: [facture()] });
		// Le simulacre d'`i18nMsg` rend le repli de l'appel, ici `err.message` (`pdf-error.ts`).
		expect((await r.findByTestId('document-preview-error')).textContent?.trim()).toBe('message du serveur');
	});

	it('document fournisseur en 410 SOURCE_DOCUMENT_GONE : l’état d’aujourd’hui de DocumentPreview (`gone`)', async () => {
		supplierDoc.mockRejectedValue({ code: 'SOURCE_DOCUMENT_GONE', status: 410, message: 'parti' });
		const r = render(EntryDocumentsViewer, { documents: [fournisseur()] });
		expect(await r.findByTestId('document-preview-gone')).toBeTruthy();
	});

	it('lecture unique : la liste remplacée par des objets égaux ne relit pas le document (mutation : sélection tenue par l’objet)', async () => {
		const r = render(EntryDocumentsViewer, { documents: [facture(), avoir()] });
		await r.findByTestId('document-preview-pdf');
		await r.rerender({ documents: [facture(), avoir()] });
		await r.rerender({ documents: [facture(), avoir()] });
		await new Promise((res) => setTimeout(res, 10));
		expect(invoicePdf).toHaveBeenCalledTimes(1);
	});
});

// Story tva4b-6 (AC-11, C-6-9) — les pièces du dépôt d'un décompte de TVA : le lecteur reçoit le décompte
// ET la pièce, le PDF du portail est affiché d'office, une erreur d'API rend le message du serveur.
describe('EntryDocumentsViewer — pièces du décompte TVA (Story tva4b-6)', () => {
	const piece = (over: Partial<EntryDocument> = {}): EntryDocument => ({
		kind: 'vatReturnDocument',
		id: 31,
		number: null,
		fileName: 'portail-t2.pdf',
		vatReturnId: 12,
		documentKind: 'portal_pdf',
		...over,
	});
	const xml = () => piece({ id: 30, documentKind: 'xml_sent', fileName: 'depot.xml' });

	it('le PDF du portail est sélectionné d’office, lu par (vatReturnId, id) (mutation : lecteur appelé avec (kind, id))', async () => {
		vatDoc.mockImplementation(async () => pdf());
		const r = render(EntryDocumentsViewer, { documents: [xml(), piece()] });
		expect(await nomDuCadre(r)).toBe('Aperçu de portail-t2.pdf, lecture seule');
		expect(vatDoc).toHaveBeenCalledTimes(1);
		expect(vatDoc).toHaveBeenCalledWith(12, 31);
		expect(r.getByTestId('entry-documents-item-vatReturnDocument-31').getAttribute('aria-current')).toBe('true');
		expect(r.getByTestId('entry-documents-item-vatReturnDocument-30').textContent?.trim()).toBe(
			'Pièce du décompte TVA (XML envoyé) — depot.xml',
		);
	});

	it('410 VAT_RETURN_DOCUMENT_GONE : le message du serveur', async () => {
		vatDoc.mockRejectedValue({ code: 'VAT_RETURN_DOCUMENT_GONE', status: 410, message: 'Le fichier de cette pièce est absent.' });
		const r = render(EntryDocumentsViewer, { documents: [piece()] });
		expect((await r.findByTestId('document-preview-error')).textContent?.trim()).toBe(
			'Le fichier de cette pièce est absent.',
		);
	});

	it('les listes sans pièce de décompte gardent leur premier élément affiché', async () => {
		const r = render(EntryDocumentsViewer, { documents: [facture(), avoir()] });
		await r.findByTestId('document-preview-pdf');
		expect(invoicePdf).toHaveBeenCalledWith(42, SANS_FIGER);
		expect(vatDoc).not.toHaveBeenCalled();
	});
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('EntryDocumentsViewer — nom trompeur (Story 120-7a, #2284)', () => {
	it('la liste des justificatifs (mutation : `isolateName` retiré)', () => {
		const r = render(EntryDocumentsViewer, { documents: [facture(), fournisseur({ fileName: NOM_TROMPEUR })] });
		expectNomLisible(r.getByTestId('entry-documents-item-supplierDocument-18').textContent);
	});
});
