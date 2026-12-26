/**
 * Story 86-4b — le dialogue d’avoir d’une vente en TDFN (AC-1).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type {
  InvoiceResponse,
  } from "$lib/features/invoices/invoices.types";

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
vi.mock("$lib/app/stores/auth.svelte", () => ({
  authState: { currentUser: { role: "Comptable", username: "c", userId: "1" } },
}));

const getInvoiceMock = vi.fn();
const listSettlementsMock = vi.fn();
const cancelSettlementMock = vi.fn();
const settleMock = vi.fn();
vi.mock("$lib/features/invoices/invoices.api", () => ({
  getInvoice: (id: number) => getInvoiceMock(id),
  listInvoiceSettlements: (id: number) => listSettlementsMock(id),
  cancelInvoiceSettlement: (id: number, sid: number) =>
    cancelSettlementMock(id, sid),
  deleteInvoice: vi.fn(),
  validateInvoice: vi.fn(),
  unvalidateInvoice: vi.fn(),
  settleInvoice: (id: number, payload: unknown) => settleMock(id, payload),
  getInvoiceEmailPreview: vi.fn(),
  sendInvoiceEmail: vi.fn(),
  getInvoiceSettings: vi.fn(async () => ({})),
  writeOffInvoice: vi.fn(),
}));
vi.mock("$lib/features/accounts/accounts.api", () => ({
  fetchAccounts: vi.fn(async () => [
    { id: 1, number: "1000", name: "Caisse", accountType: "Asset", active: true, postable: true, role: null },
  ]),
}));
vi.mock("$lib/features/bank-accounts/bank-accounts.api", () => ({
  listBankAccounts: vi.fn(async () => []),
}));
vi.mock("$lib/features/reminders/reminders.api", () => ({
  listReminderHistory: vi.fn(async () => []),
  pauseDunning: vi.fn(),
  resumeDunning: vi.fn(),
}));
// Story 36-16a (#1167) — deux comptes analytiques, et le geste qui en change.
const reassignMock = vi.fn();
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: vi.fn(async () => [
    { id: 11, parentId: null, code: "P", name: "Compte P", description: null, archived: false, startDate: null, endDate: null, version: 1, createdAt: "2026-01-01T00:00:00" },
    { id: 12, parentId: null, code: "Q", name: "Compte Q", description: null, archived: false, startDate: null, endDate: null, version: 1, createdAt: "2026-01-01T00:00:00" },
  ]),
  reassignInvoiceProject: (...args: unknown[]) => reassignMock(...args),
}));
const getVatStatusMock = vi.fn();
vi.mock("$lib/features/vat-settings/vat-settings.api", () => ({
  getVatStatus: (d: string) => getVatStatusMock(d),
}));
vi.mock("$lib/features/vat-codes/vat-codes.api", () => ({
  listVatCodes: vi.fn(async () => []),
  proposeVatCode: vi.fn(),
}));
const createCreditNoteMock = vi.fn();
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: (req: unknown) => createCreditNoteMock(req),
}));

import Page from "./+page.svelte";
import { todayLocal } from "$lib/shared/utils/local-date";

/**
 * Story 86-4b (AC-1, C-4b-2, C-4b-3, mutation M2) — l'avis de méthode du dialogue d'avoir : lu À LA
 * DATE DE L'AVOIR (`todayLocal()`, une seconde instance de `VatEntry`), seulement si la fiche porte
 * `saleForm === "tdfn"` ; sous la phrase de 85-5, qui reste.
 */
const setting = (method: string, consideration = "agreed") => ({
  year: 2027,
  method,
  periodicity: "half_yearly",
  consideration,
  receivedAuthorizedOn: null,
  afcReference: null,
  pricesIncludeVat: false,
  roundPayableTo5ct: false,
});
const TDFN = { subject: true, reason: null, registration: null, setting: setting("net_tax_rate") };
const EFFECTIVE = { subject: true, reason: null, registration: null, setting: setting("effective") };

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


/** La date de la facture en effective, celle de l'avoir (`todayLocal()`) au statut donné. */
async function ouvrir(saleForm: InvoiceResponse["saleForm"], avoir: unknown) {
  getVatStatusMock.mockImplementation(async (d: string) => (d === todayLocal() ? avoir : EFFECTIVE));
  getInvoiceMock.mockResolvedValue(invoice({ saleForm, saleHasActivityCode: saleForm === "tdfn", saleVatIncluded: saleForm === "tdfn" }));
  const r = render(Page);
  await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
  return r;
}

beforeEach(() => {
  vi.clearAllMocks();
  listSettlementsMock.mockResolvedValue([]);
});
afterEach(() => cleanup());

describe("dialogue d’avoir en TDFN (Story 86-4b, AC-1)", () => {
  it("date de l’avoir en TDFN, vente en TDFN : l’avis sous la phrase de 85-5", async () => {
    const r = await ouvrir("tdfn", TDFN);
    const avis = await r.findByTestId("vat-method-notice-credit-note");
    expect(avis.textContent).toContain("L’avoir reprend la vente TVA comprise");
    const phrase = r.getByTestId("invoice-credit-note-vat-note");
    // L'avis vient après la phrase, qui reste.
    expect(phrase.compareDocumentPosition(avis) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(getVatStatusMock).toHaveBeenCalledWith(todayLocal());
  });

  it("vente à TVA séparée : aucun avis (M2)", async () => {
    const r = await ouvrir("separate_vat", TDFN);
    await waitFor(() => expect(getVatStatusMock).toHaveBeenCalledWith(todayLocal()));
    await new Promise((res) => setTimeout(res, 30));
    expect(r.queryByTestId("vat-method-notice-credit-note")).toBeNull();
    expect(r.getByTestId("invoice-credit-note-vat-note")).not.toBeNull();
  });

  it("saleForm absent (serveur plus ancien) : aucun avis", async () => {
    const r = await ouvrir(undefined, TDFN);
    await new Promise((res) => setTimeout(res, 30));
    expect(r.queryByTestId("vat-method-notice-credit-note")).toBeNull();
  });

  it("date de l’avoir en effective, vente en TDFN : aucun avis", async () => {
    const r = await ouvrir("tdfn", EFFECTIVE);
    await waitFor(() => expect(getVatStatusMock).toHaveBeenCalledWith(todayLocal()));
    await new Promise((res) => setTimeout(res, 30));
    expect(r.queryByTestId("vat-method-notice-credit-note")).toBeNull();
  });
});

// Revue de code P1 (temps B, LOW-1) — la garde de date de l'avis du dialogue d'avoir
// (`vatAvoir.status.date === dateDeLAvoir`) : rouvert un autre jour, pendant la lecture du statut
// de la date nouvelle, `vatAvoir.status` garde la réponse de la veille ; l'avis ne la suit pas.
describe("dialogue d’avoir — statut de la date de l’avoir en vol (revue P1, LOW-1)", () => {
  // `lendemain` n'est pas lu par le montage : il n'est que rendu, pour la lisibilité de l'appel ; chaque
  // test résout la promesse en vol lui-même.
  async function rouvrirLeLendemain(veille: unknown, lendemain: unknown) {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date("2027-12-31T10:00:00Z"));
    const jour1 = todayLocal();
    let resoudre!: (v: unknown) => void;
    getVatStatusMock.mockImplementation(async (d: string) => {
      if (d === jour1) return veille;
      if (d > jour1) return new Promise((r) => (resoudre = r));
      return EFFECTIVE;
    });
    getInvoiceMock.mockResolvedValue(invoice({ saleForm: "tdfn", saleHasActivityCode: true, saleVatIncluded: true }));
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
    await waitFor(() => expect(getVatStatusMock).toHaveBeenCalledWith(jour1));
    await new Promise((res) => setTimeout(res, 30));
    await fireEvent.click(r.getByTestId("invoice-credit-note-close"));
    vi.setSystemTime(new Date("2028-01-01T10:00:00Z"));
    await fireEvent.click(r.getByTestId("invoice-credit-note-button"));
    await waitFor(() => expect(getVatStatusMock).toHaveBeenCalledWith(todayLocal()));
    await new Promise((res) => setTimeout(res, 30));
    return { r, resoudre: (v: unknown) => resoudre(v), lendemain };
  }
  afterEach(() => vi.useRealTimers());

  it("veille en TDFN, lendemain en vol : aucun avis avant la réponse ; puis effective, aucun", async () => {
    const { r, resoudre } = await rouvrirLeLendemain(TDFN, EFFECTIVE);
    expect(r.queryByTestId("vat-method-notice-credit-note")).toBeNull();
    resoudre(EFFECTIVE);
    await new Promise((res) => setTimeout(res, 30));
    expect(r.queryByTestId("vat-method-notice-credit-note")).toBeNull();
  });

  // Passe ciblée P2 (LOW-2) : ce sens reste VERT sans la garde de date (la veille est effective, son
  // statut ne donne aucun avis) ; il ne garde pas la garde, mais l'attente de la réponse de la date
  // nouvelle et l'avis qui suit. Seul le test précédent (TDFN → effective) garde la garde.
  it("veille en effective, lendemain en TDFN : aucun avis en vol, l’avis à la réponse", async () => {
    const { r, resoudre } = await rouvrirLeLendemain(EFFECTIVE, TDFN);
    expect(r.queryByTestId("vat-method-notice-credit-note")).toBeNull();
    resoudre(TDFN);
    expect(await r.findByTestId("vat-method-notice-credit-note")).toBeTruthy();
  });
});
