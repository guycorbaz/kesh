/**
 * Story 87-1b — la fiche d'une facture d'une année en contre-prestations reçues :
 * - site 1 (AC-6) : la mention lit le statut du `VatEntry` de la fiche, sans requête de plus ;
 * - site 4 : le dialogue de création d'un avoir porte la mention (avoir daté du jour, vente
 *   créditée en reçu : décision C-0-21) ;
 * - V1, V2 (AC-8) : un refus `VAT_DEFERRED_ACCOUNT_*` à la validation ou à la création de
 *   l'avoir montre le message du serveur et les liens de remède ; un autre refus, aucun lien ;
 *   le lien vers les réglages pour l'Administrateur seul.
 *
 * Patron des mocks : `invoice-validate-page.test.ts`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type { InvoiceResponse } from "$lib/features/invoices/invoices.types";
import type { VatStatusResponse } from "$lib/features/vat-settings/vat-settings.types";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
vi.mock("$app/state", () => ({
  page: { params: { id: "5" }, url: new URL("http://localhost/invoices/5") },
}));
vi.mock("$lib/shared/utils/i18n.svelte", () => ({
  i18nLocale: () => "fr-CH",
  i18nMsg: (
    _k: string,
    fallback: string,
    args?: Record<string, string | number>,
  ) =>
    args
      ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ""))
      : fallback,
}));
vi.mock("$lib/shared/utils/notify", () => ({
  notifyError: vi.fn(),
  notifySuccess: vi.fn(),
  notifyWarning: vi.fn(),
  notifyMissingFiscalYearOrFallback: vi.fn(() => false),
}));
const auth = vi.hoisted(() => ({
  currentUser: { role: "Comptable", username: "c", userId: "1" },
}));
vi.mock("$lib/app/stores/auth.svelte", () => ({ authState: auth }));

const getInvoiceMock = vi.fn();
const validateInvoiceMock = vi.fn();
vi.mock("$lib/features/invoices/invoices.api", () => ({
  getInvoice: (id: number) => getInvoiceMock(id),
  listInvoiceSettlements: vi.fn(async () => []),
  cancelInvoiceSettlement: vi.fn(),
  deleteInvoice: vi.fn(),
  validateInvoice: (id: number) => validateInvoiceMock(id),
  unvalidateInvoice: vi.fn(),
  settleInvoice: vi.fn(),
  getInvoiceEmailPreview: vi.fn(),
  sendInvoiceEmail: vi.fn(),
  getInvoiceSettings: vi.fn(async () => ({})),
  writeOffInvoice: vi.fn(),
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
const createCreditNoteMock = vi.fn();
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: (req: unknown) => createCreditNoteMock(req),
}));
const getVatStatusMock = vi.fn();
vi.mock("$lib/features/vat-settings/vat-settings.api", () => ({
  getVatStatus: (d?: string) => getVatStatusMock(d),
}));
vi.mock("$lib/features/vat-codes/vat-codes.api", () => ({
  listVatCodes: vi.fn(async () => []),
  proposeVatCode: vi.fn(),
}));

import Page from "./+page.svelte";

function statut(date: string, consideration: "agreed" | "received"): VatStatusResponse {
  return {
    date,
    subject: true,
    reason: null,
    registration: { id: 1, registeredFrom: "2026-01-01", registeredTo: null },
    setting: {
      year: Number(date.slice(0, 4)),
      method: "effective",
      periodicity: "quarterly",
      consideration,
      receivedAuthorizedOn: null,
      afcReference: null,
      pricesIncludeVat: false,
      roundPayableTo5ct: false,
    },
  };
}

function facture(status: "draft" | "validated"): InvoiceResponse {
  return {
    id: 5,
    companyId: 1,
    contactId: 1,
    invoiceNumber: status === "draft" ? null : "F-2026-005",
    status,
    date: "2026-03-01",
    dueDate: "2026-03-31",
    paymentTerms: null,
    totalAmount: "100.00",
    totalTtc: "108.10",
    vatBreakdown: [],
    roundingAmount: "0",
    roundingIsPreview: status === "draft",
    journalEntryId: status === "draft" ? null : 9,
    paidAt: null,
    emailedAt: null,
    emailedTo: null,
    projectId: null,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: null,
    pdfLanguage: null,
    isOverdue: false,
    amountSettled: status === "draft" ? null : "0.00",
    amountDue: status === "draft" ? null : "108.10",
    version: 1,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-01T00:00:00",
    lines: [],
  } as unknown as InvoiceResponse;
}

const MANQUANT = {
  code: "VAT_DEFERRED_ACCOUNT_MISSING",
  status: 400,
  message: "Aucun compte ne porte le rôle « TVA due sur créances ouvertes » : …",
  details: { accountRole: "VatPayableDeferred" },
};

beforeEach(() => {
  auth.currentUser = { role: "Comptable", username: "c", userId: "1" };
  getVatStatusMock.mockImplementation(async (d: string) => statut(d, "received"));
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  getInvoiceMock.mockReset();
  validateInvoiceMock.mockReset();
  createCreditNoteMock.mockReset();
  getVatStatusMock.mockReset();
});

describe("fiche facture en reçu — la mention (site 1)", () => {
  it("la mention suit le statut lu par la fiche à la date de la facture, une seule lecture", async () => {
    getInvoiceMock.mockResolvedValue(facture("draft"));
    const r = render(Page);
    const m = await r.findByTestId("vat-received-notice");
    expect(m.dataset.piece).toBe("sale");
    expect(m.textContent).toContain("TVA due au paiement");
    // Une seule lecture du statut, celle du `VatEntry` de la fiche, à la date de la facture.
    expect(getVatStatusMock).toHaveBeenCalledTimes(1);
    expect(getVatStatusMock).toHaveBeenCalledWith("2026-03-01");
  });

  it("année en convenu : aucune mention", async () => {
    getVatStatusMock.mockImplementation(async (d: string) => statut(d, "agreed"));
    getInvoiceMock.mockResolvedValue(facture("draft"));
    const r = render(Page);
    await r.findByTestId("invoice-detail-date");
    await waitFor(() => expect(getVatStatusMock).toHaveBeenCalled());
    await new Promise((res) => setTimeout(res, 0));
    expect(r.queryByTestId("vat-received-notice")).toBeNull();
  });
});

describe("fiche facture en reçu — refus de compte différé à la validation (V1)", () => {
  for (const role of ["Comptable", "Admin"] as const) {
    it(`${role} : message du serveur et liens ; réglages pour l'Administrateur seul`, async () => {
      auth.currentUser = { role, username: "u", userId: "1" };
      getInvoiceMock.mockResolvedValue(facture("draft"));
      validateInvoiceMock.mockRejectedValue(MANQUANT);
      const r = render(Page);
      await fireEvent.click(await r.findByTestId("invoice-validate-button"));
      const dialogue = await r.findByTestId("invoice-validate-dialog");
      await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
      await waitFor(() => expect(r.getByTestId("invoice-validate-error").textContent).toContain("Aucun compte ne porte le rôle"));
      const liens = r.getByTestId("vat-deferred-refusal-links");
      expect(dialogue.contains(liens)).toBe(true);
      expect(r.getByTestId("vat-deferred-refusal-chart").getAttribute("href")).toBe("/accounts");
      if (role === "Admin") expect(r.getByTestId("vat-deferred-refusal-settings").getAttribute("href")).toBe("/settings/vat");
      else expect(r.queryByTestId("vat-deferred-refusal-settings")).toBeNull();
    });
  }

  it("AMBIGUOUS : les liens aussi", async () => {
    getInvoiceMock.mockResolvedValue(facture("draft"));
    validateInvoiceMock.mockRejectedValue({ ...MANQUANT, code: "VAT_DEFERRED_ACCOUNT_AMBIGUOUS", details: { accountRole: "VatPayableDeferred", accountIds: [1, 2] } });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await r.findByTestId("vat-deferred-refusal-links");
  });

  it("un autre refus : le message, aucun lien (mutation 6)", async () => {
    getInvoiceMock.mockResolvedValue(facture("draft"));
    validateInvoiceMock.mockRejectedValue({ code: "OPTIMISTIC_LOCK_CONFLICT_X", status: 409, message: "Autre refus." });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await waitFor(() => expect(r.getByTestId("invoice-validate-error").textContent).toContain("Autre refus."));
    expect(r.queryByTestId("vat-deferred-refusal-links")).toBeNull();
  });
});

describe("fiche facture en reçu — création d'un avoir (site 4, V2)", () => {
  it("le dialogue porte la mention de l'avoir ; un refus de compte différé, ses liens", async () => {
    getInvoiceMock.mockResolvedValue(facture("validated"));
    createCreditNoteMock.mockRejectedValue(MANQUANT);
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
    await waitFor(() => expect(r.getAllByTestId("vat-received-notice").some((n) => n.dataset.piece === "credit_note")).toBe(true));
    await fireEvent.click(r.getByTestId("invoice-credit-note-confirm"));
    await waitFor(() => expect(r.getByTestId("invoice-credit-note-error").textContent).toContain("Aucun compte"));
    expect(r.getByTestId("vat-deferred-refusal-chart")).toBeTruthy();
  });

  it("avoir daté d'une année en convenu d'une vente en reçu : la mention, par la vente (C-0-21)", async () => {
    // La vente (2026-03-01) est en reçu ; toute autre date (le jour de l'avoir) en convenu.
    getVatStatusMock.mockImplementation(async (d: string) => statut(d, d === "2026-03-01" ? "received" : "agreed"));
    getInvoiceMock.mockResolvedValue(facture("validated"));
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
    await waitFor(() =>
      expect(r.getAllByTestId("vat-received-notice").some((n) => n.dataset.piece === "credit_note")).toBe(true),
    );
  });

  it("un autre refus de la création : aucun lien", async () => {
    getInvoiceMock.mockResolvedValue(facture("validated"));
    createCreditNoteMock.mockRejectedValue({ code: "CREDIT_NOTE_INVOICE_SETTLED", status: 409, message: "Réglée." });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
    await fireEvent.click(r.getByTestId("invoice-credit-note-confirm"));
    await waitFor(() => expect(r.getByTestId("invoice-credit-note-error").textContent).toContain("Réglée."));
    expect(r.queryByTestId("vat-deferred-refusal-links")).toBeNull();
  });
});
