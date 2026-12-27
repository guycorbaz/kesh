/**
 * Le pied de la fiche d'une facture — Story 94-1 (#1553).
 *
 * Chaque montant du pied (sous-total, TVA par taux, arrondi, totaux, réglé, reste dû,
 * frais de rappel, total réclamé) porte `pr-2`, comme la colonne « Total » des lignes :
 * sans lui, les montants du pied débordent à droite de celle-ci.
 *
 * ⚠️ Mutation attrapée : retirer `pr-2` d'un seul `td` de montant du pied.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, cleanup, waitFor } from "@testing-library/svelte";
import type { InvoiceResponse } from "$lib/features/invoices/invoices.types";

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
const notify = vi.hoisted(() => ({
  notifyError: vi.fn(),
  notifySuccess: vi.fn(),
  notifyWarning: vi.fn(),
  notifyMissingFiscalYearOrFallback: vi.fn(() => false),
}));
vi.mock("$lib/shared/utils/notify", () => notify);
const auth = vi.hoisted(() => ({
  currentUser: { role: "Comptable", username: "c", userId: "1" },
}));
vi.mock("$lib/app/stores/auth.svelte", () => ({ authState: auth }));

const api = vi.hoisted(() => ({
  getInvoice: vi.fn(),
  listInvoiceSettlements: vi.fn(),
  cancelInvoiceSettlement: vi.fn(),
  settleInvoice: vi.fn(),
  writeOffInvoice: vi.fn(),
  getInvoiceEmailPreview: vi.fn(),
  sendInvoiceEmail: vi.fn(),
  listReminderHistory: vi.fn(),
  pauseDunning: vi.fn(),
  resumeDunning: vi.fn(),
  cancelReminder: vi.fn(),
  reassignInvoiceProject: vi.fn(),
  getDunningSettings: vi.fn(),
  refreezeInvoicePdf: vi.fn(),
  getBlob: vi.fn(),
}));
// L-3 : le téléchargement du PDF (410 puis refigeage) passe par `apiClient.getBlob`.
vi.mock("$lib/shared/utils/api-client", async (importOriginal) => {
  const real = await importOriginal<typeof import("$lib/shared/utils/api-client")>();
  return { ...real, apiClient: { ...real.apiClient, getBlob: (u: string) => api.getBlob(u) } };
});
// L-3 : le dialogue d'annulation d'un rapprochement, réduit à son seul succès.
vi.mock("$lib/features/reconciliation/CancelReconciliationDialog.svelte", async () => ({
  default: (await import("$lib/features/reconciliation/CancelReconciliationDialogStub.test.svelte"))
    .default,
}));
vi.mock("$lib/features/invoices/invoices.api", () => ({
  getInvoice: api.getInvoice,
  listInvoiceSettlements: api.listInvoiceSettlements,
  cancelInvoiceSettlement: api.cancelInvoiceSettlement,
  deleteInvoice: vi.fn(),
  validateInvoice: vi.fn(),
  unvalidateInvoice: vi.fn(),
  refreezeInvoicePdf: api.refreezeInvoicePdf,
  settleInvoice: api.settleInvoice,
  getInvoiceEmailPreview: api.getInvoiceEmailPreview,
  sendInvoiceEmail: api.sendInvoiceEmail,
  getInvoiceSettings: vi.fn(async () => ({})),
  writeOffInvoice: api.writeOffInvoice,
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
  listReminderHistory: api.listReminderHistory,
  pauseDunning: api.pauseDunning,
  resumeDunning: api.resumeDunning,
  cancelReminder: api.cancelReminder,
}));
vi.mock("$lib/features/dunning/dunning.api", () => ({
  getDunningSettings: api.getDunningSettings,
}));
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: vi.fn(async () => [
    { id: 11, parentId: null, code: "P", name: "Compte P", description: null, archived: false, startDate: null, endDate: null, version: 1, createdAt: "2026-01-01T00:00:00" },
    { id: 12, parentId: null, code: "Q", name: "Compte Q", description: null, archived: false, startDate: null, endDate: null, version: 1, createdAt: "2026-01-01T00:00:00" },
  ]),
  reassignInvoiceProject: api.reassignInvoiceProject,
}));
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: vi.fn(),
}));

import Page from "./+page.svelte";
import { featureFlags } from "$lib/shared/utils/feature-flags.svelte";

function invoice(): InvoiceResponse {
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
    totalTtc: "108.10",
    vatBreakdown: [{ ratePercent: "8.1", vatAmount: "8.10", baseHt: "100.00" }],
    roundingAmount: "0.02",
    roundingIsPreview: false,
    // Story 85-4b (AC-6) : le pied lit `footer` (net, TVA par taux, brut, arrondi, total).
    footer: {
      net: "100.0000",
      vatByRate: [{ rate: "8.10", net: "100.0000", vat: "8.10", gross: "108.1000" }],
      gross: "108.1000",
      rounding: "0.02",
      total: "108.1200",
    },
    journalEntryId: 9,
    paidAt: null,
    emailedAt: null,
    emailedTo: null,
    projectId: 11,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: null,
    pdfLanguage: null,
    isOverdue: true,
    amountSettled: "50.00",
    amountDue: "58.12",
    unpaidReminderFees: "30.00",
    version: 3,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-05T00:00:00",
    lines: [],
  } as unknown as InvoiceResponse;
}

beforeEach(() => {
  auth.currentUser = { role: "Comptable", username: "c", userId: "1" };
  featureFlags.setSmtpConfigured(true);
  api.getInvoice.mockResolvedValue(invoice());
  api.listReminderHistory.mockResolvedValue([]);
  api.listInvoiceSettlements.mockResolvedValue([]);
  api.getDunningSettings.mockResolvedValue({
    gracePeriodDays: 5,
    feeIncomeAccountId: 77,
    seededAt: null,
    version: 1,
  });
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  for (const m of Object.values(api)) m.mockReset();
});

describe("fiche facture — le pied aligné sur la colonne Total (#1553)", () => {
  it("chaque montant du pied porte pr-2", async () => {
    const r = render(Page);
    await waitFor(() => r.getByTestId("invoice-total-claimed"));
    const montants = Array.from(
      // Le pied commun rend ses montants par `Amount`, sans `font-mono` (revue P1, M3) : ses
      // cellules se reconnaissent à leur `data-testid` en `-amount`.
      r.container.querySelectorAll<HTMLElement>('tfoot td.font-mono, tfoot td[data-testid$="-amount"]'),
    );
    // Story 85-4b (AC-6) : net, TVA, brut, arrondi, total à payer, reste dû, frais, total réclamé.
    expect(montants.length).toBeGreaterThanOrEqual(7);
    const sans = montants.filter((td) => !td.classList.contains("pr-2"));
    expect(sans.map((td) => td.textContent?.trim())).toEqual([]);
  });
});
