/**
 * Story 74-5 (#1739) — le clic sur l'icône des justificatifs du Grand livre ouvre le dialogue de
 * l'**écriture** (`openFor(l.entryId, …)`, `GeneralLedgerView.svelte`), comme celle du Journal
 * (`EntryDocuments.test.ts`). Jusqu'ici, seul l'E2E le couvrait.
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
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import * as api from './reports.api';
import * as invoicesApi from '$lib/features/invoices/invoices.api';
import { fakePdf, stubLayout } from '$lib/features/imported-supplier-invoices/pdf-test-doubles';
import GeneralLedgerView from './GeneralLedgerView.svelte';
import type { GeneralLedgerDto, LedgerLine } from './reports.types';

const listDocs = vi.mocked(api.fetchEntryDocuments);

/** Deux lignes : la première (ligne 1, écriture 70) a des justificatifs ; ligne et écriture diffèrent. */
function dto(): GeneralLedgerDto {
	const line = (lineId: number, entryId: number, entryNumber: number, hasDocuments?: boolean): LedgerLine => ({
		lineId,
		entryId,
		entryDate: '2026-03-04',
		fiscalYearId: 1,
		fiscalYearName: 'Exercice 2026',
		entryNumber,
		journal: 'Banque',
		description: `Écriture ${entryNumber}`,
		counterpart: ['6000'],
		debit: '100.00',
		credit: '0.00',
		runningBalance: '100.00',
		letteringCode: null,
		...(hasDocuments ? { hasDocuments: true } : {}),
	});
	return {
		period: { from: '2026-01-01', to: '2026-12-31' },
		sections: [
			{
				accountId: 7,
				accountNumber: '1020',
				accountName: 'Banque',
				accountType: 'Asset',
				active: true,
				balanceSide: 'debit',
				opening: '0.00',
				lines: [line(1, 70, 12, true), line(2, 80, 13)],
				totalDebit: '200.00',
				totalCredit: '0.00',
				closing: '200.00',
				unnaturalBalance: false,
				fiscalYearBreaks: [],
				lineCount: 2,
			},
		],
	} as GeneralLedgerDto;
}

beforeEach(() => {
	vi.clearAllMocks();
	stubLayout();
	vi.spyOn(URL, 'createObjectURL').mockImplementation(() => 'blob:doc-1');
	vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
	vi.mocked(invoicesApi.fetchInvoicePdf).mockImplementation(async () => new Blob(['%PDF'], { type: 'application/pdf' }));
	listDocs.mockImplementation(async () => [{ kind: 'invoice', id: 42, number: 'F-1', pdfStatus: 'frozen' }]);
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
	vi.restoreAllMocks();
});

describe('GeneralLedgerView — le clic sur l’icône des justificatifs (Story 74-5, #1739)', () => {
	it('lit la liste de l’ÉCRITURE (70), non de la ligne (1) ; le dialogue porte le titre de l’icône (mutations : `openFor(l.lineId, …)` ; `onOpen` qui n’appelle rien)', async () => {
		const r = render(GeneralLedgerView, { dto: dto() });
		const icone = r.getByTestId('ledger-entry-documents-1');
		expect(listDocs).not.toHaveBeenCalled();
		await fireEvent.click(icone);
		await waitFor(() => expect(document.querySelector('[data-testid="entry-documents-dialog"]')).not.toBeNull());
		expect(listDocs).toHaveBeenCalledTimes(1);
		expect(listDocs).toHaveBeenCalledWith(70);
		await r.findByTestId('document-preview-pdf');
		const titre = icone.getAttribute('aria-label')!;
		expect(titre).toBe("Justificatifs de l'écriture n° 12");
		// Le titre du dialogue EST l'`aria-label` de l'icône (non seulement contenu dans le dialogue).
		expect(document.querySelector('[role="dialog"] [data-slot="dialog-title"]')?.textContent?.trim()).toBe(titre);
	});

	it('aucune icône sur la ligne sans justificatif', () => {
		const r = render(GeneralLedgerView, { dto: dto() });
		expect(r.queryByTestId('ledger-entry-documents-2')).toBeNull();
	});
});
