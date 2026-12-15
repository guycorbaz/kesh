/**
 * La fiche facture selon le rôle — Story 101-2 (#1986).
 *
 * `POST /invoices/{id}/validate`, `PUT /invoices/{id}` et `POST /invoices/{id}/settlements`
 * sont Comptable+ : le Consultation ne voit pas les boutons que le serveur lui refuse.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Patron : `invoice-pdf-page.test.ts`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type { InvoiceResponse } from "$lib/features/invoices/invoices.types";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
vi.mock("$app/state", () => ({
  page: { params: { id: "5" }, url: new URL("http://localhost/invoices/5") },
}));
// ⚠️ Le mock honore un CATALOGUE, comme le vrai `i18nMsg` : une clé connue
// l'emporte sur le repli, et le catalogue est résolu sans arguments (revue P1,
// M1 — un mock qui rendait toujours le repli cachait un `{ $sha256 }` affiché).
const CATALOGUE: Record<string, string> = {
  "error-invoice-pdf-gone":
    "Le fichier \u2068{ $sha256 }\u2069.pdf manque dans le répertoire des documents.",
};
vi.mock("$lib/shared/utils/i18n.svelte", () => ({
  i18nMsg: (
    k: string,
    fallback: string,
    args?: Record<string, string | number>,
  ) => {
    const raw = CATALOGUE[k] ?? fallback;
    return args
      ? raw.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ""))
      : raw;
  },
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/shared/utils/notify", () => ({
  notifyError: (m: string) => notifyErrorMock(m),
  notifySuccess: vi.fn(),
  notifyWarning: vi.fn(),
  notifyMissingFiscalYearOrFallback: vi.fn(() => false),
}));

const auth = vi.hoisted(() => ({
  currentUser: { role: "Admin", username: "a", userId: "1" },
}));
vi.mock("$lib/app/stores/auth.svelte", () => ({ authState: auth }));

const getBlobMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/shared/utils/api-client", async (importOriginal) => {
  const real =
    await importOriginal<typeof import("$lib/shared/utils/api-client")>();
  return {
    ...real,
    apiClient: { ...real.apiClient, getBlob: (url: string) => getBlobMock(url) },
  };
});

const getInvoiceMock = vi.fn();
const refreezeMock = vi.fn();
// `importOriginal` : `fetchInvoicePdf` reste le vrai, et lit par `apiClient.getBlob` (`getBlobMock`).
vi.mock("$lib/features/invoices/invoices.api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("$lib/features/invoices/invoices.api")>()),
  getInvoice: (id: number) => getInvoiceMock(id),
  refreezeInvoicePdf: (id: number) => refreezeMock(id),
  listInvoiceSettlements: vi.fn(async () => []),
  cancelInvoiceSettlement: vi.fn(),
  deleteInvoice: vi.fn(),
  validateInvoice: vi.fn(),
  unvalidateInvoice: vi.fn(),
  settleInvoice: vi.fn(),
  getInvoiceEmailPreview: vi.fn(),
  sendInvoiceEmail: vi.fn(),
  getInvoiceSettings: vi.fn(async () => ({})),
}));
vi.mock("$lib/features/accounts/accounts.api", () => ({
  fetchAccounts: vi.fn(async () => []),
}));
vi.mock("$lib/features/bank-accounts/bank-accounts.api", () => ({
  listBankAccounts: vi.fn(async () => []),
}));
vi.mock("$lib/features/reminders/reminders.api", () => ({
  listReminderHistory: vi.fn(async () => []),
  pauseDunning: vi.fn(),
  resumeDunning: vi.fn(),
}));
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: vi.fn(async () => []),
}));
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: vi.fn(),
}));

import Page from "./+page.svelte";

function invoice(partial: Partial<InvoiceResponse> = {}): InvoiceResponse {
  return {
    id: 5,
    companyId: 1,
    contactId: 1,
    invoiceNumber: "F-2026-005",
    status: "validated",
    date: "2026-03-01",
    dueDate: "2026-03-31",
    paymentTerms: null,
    totalAmount: "100.00",
    totalTtc: "100.00",
    vatBreakdown: [],
    roundingAmount: "0",
    roundingIsPreview: false,
    journalEntryId: 9,
    paidAt: null,
    emailedAt: null,
    emailedTo: null,
    projectId: null,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: null,
    pdfLanguage: null,
    isOverdue: false,
    amountSettled: "0.00",
    amountDue: "100.00",
    version: 3,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-05T00:00:00",
    lines: [],
    ...partial,
  };
}


beforeEach(() => {
  auth.currentUser.role = "Admin";
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("fiche facture — gestes réservés au Comptable+ (101-2)", () => {
  for (const role of ["Admin", "Comptable"]) {
    it(`${role} : brouillon avec Valider et Modifier (M2 : critère réduit à Admin)`, async () => {
      auth.currentUser.role = role;
      getInvoiceMock.mockResolvedValue(invoice({ status: "draft", invoiceNumber: null }));
      const { findByTestId, getByTestId, getByText } = render(Page);
      await findByTestId("invoice-detail-date");
      expect(getByTestId("invoice-validate-button")).toBeTruthy();
      expect(getByText("Modifier")).toBeTruthy();
    });
    it(`${role} : validée non soldée avec Enregistrer un règlement`, async () => {
      auth.currentUser.role = role;
      getInvoiceMock.mockResolvedValue(invoice());
      const { findByTestId } = render(Page);
      expect(await findByTestId("settle-open")).toBeTruthy();
    });
  }

  it("Consultation : un brouillon sans Valider ni Modifier (M5 : {#if canManage} retiré)", async () => {
    auth.currentUser.role = "Consultation";
    getInvoiceMock.mockResolvedValue(invoice({ status: "draft", invoiceNumber: null }));
    const { findByTestId, queryByTestId, queryByText } = render(Page);
    await findByTestId("invoice-detail-date");
    expect(queryByTestId("invoice-validate-button")).toBeNull();
    expect(queryByText("Modifier")).toBeNull();
  });

  it("Consultation : une validée sans Enregistrer un règlement, mais le PDF reste (M5 ; M8 : garde posée sur toute la rangée)", async () => {
    auth.currentUser.role = "Consultation";
    getInvoiceMock.mockResolvedValue(invoice());
    const { findByTestId, queryByTestId } = render(Page);
    expect(await findByTestId("invoice-download-pdf")).toBeTruthy();
    expect(queryByTestId("settle-open")).toBeNull();
  });
});
