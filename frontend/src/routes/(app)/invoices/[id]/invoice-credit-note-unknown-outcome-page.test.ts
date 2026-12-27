/**
 * La fiche facture, créer un avoir — une réponse perdue ne se rejoue pas à
 * l'aveugle — Story 75-3 (#1357).
 *
 * Après une issue inconnue (coupure, délai dépassé, 5xx), ou un refus 409
 * `ILLEGAL_STATE_TRANSITION`, l'écran ferme le dialogue, relit la facture et dit
 * ce que la relecture a vu, sans rien conclure de plus. Chaque test nomme la
 * mutation qu'il attrape (M1 à M10 de la fiche ; M11 à M13 : remédiation de la revue). Patron :
 * `invoice-settlements-page.test.ts`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type {
  InvoiceResponse,
  InvoiceSettlementResponse,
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
const createCreditNoteMock = vi.fn();
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: (req: unknown) => createCreditNoteMock(req),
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

const AVIS = "credit-note-unknown-outcome";
const RELIRE = "credit-note-unknown-reread";

/** Ouvre le dialogue de confirmation, sur une facture validée, `getInvoice` remis à zéro. */
async function ouvrir() {
  getInvoiceMock.mockResolvedValue(invoice());
  const r = render(Page);
  await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
  getInvoiceMock.mockClear();
  return r;
}

async function confirmer(r: Awaited<ReturnType<typeof ouvrir>>) {
  await fireEvent.click(r.getByTestId("invoice-credit-note-confirm"));
}

beforeEach(() => {
  getInvoiceMock.mockReset();
  createCreditNoteMock.mockReset();
  listSettlementsMock.mockReset();
  listSettlementsMock.mockResolvedValue([]);
});

afterEach(() => cleanup());

describe("fiche facture — créer un avoir : réponse perdue (Story 75-3, #1357)", () => {
  it("AC1 — deux clics synchrones n'envoient qu'une requête (M1 : garde retirée)", async () => {
    let finir: (v: unknown) => void = () => {};
    createCreditNoteMock.mockReturnValue(new Promise((res) => (finir = res)));
    const r = await ouvrir();
    const bouton = r.getByTestId("invoice-credit-note-confirm");
    // Sans `await` entre les deux : l'attribut `disabled` n'est posé qu'au rendu suivant.
    void fireEvent.click(bouton);
    void fireEvent.click(bouton);
    await waitFor(() => expect(createCreditNoteMock).toHaveBeenCalled());
    expect(createCreditNoteMock).toHaveBeenCalledTimes(1);
    finir({ id: 77 });
  });

  const familles: [string, unknown][] = [
    ["TIMEOUT", { code: "TIMEOUT", status: 0, message: "délai" }],
    ["NETWORK_ERROR", { code: "NETWORK_ERROR", status: 0, message: "coupure" }],
    ["502", { code: "BAD_GATEWAY", status: 502, message: "proxy" }],
    ["504", { code: "GATEWAY_TIMEOUT", status: 504, message: "proxy" }],
    ["503 (5xx)", { code: "UNAVAILABLE", status: 503, message: "panne" }],
    ["erreur non-API", new Error("boum")],
  ];

  it.each(familles)(
    "AC2 — issue inconnue (%s) : dialogue fermé, facture relue, avis affiché (M2 : ancien catch)",
    async (_nom, erreur) => {
      createCreditNoteMock.mockRejectedValue(erreur);
      const r = await ouvrir();
      await confirmer(r);
      await waitFor(() => expect(getInvoiceMock).toHaveBeenCalled());
      expect(await r.findByTestId(AVIS)).toBeTruthy();
      expect(r.queryByTestId("invoice-credit-note-confirm")).toBeNull();
      expect(r.queryByTestId("invoice-credit-note-error")).toBeNull();
    },
  );

  it("AC3 — relue `cancelled` : « l'avoir a été créé » + « Voir les avoirs » (cas nominal : M5 se tue par les tests `validated` et `draft`, non par celui-ci)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const r = await ouvrir();
    getInvoiceMock.mockResolvedValue(invoice({ status: "cancelled" }));
    await confirmer(r);
    const avis = await r.findByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("l’avoir a été créé"));
    expect(r.getAllByText("Voir les avoirs").length).toBeGreaterThan(0);
    expect(r.queryByTestId(RELIRE)).toBeNull();
  });

  it("AC3 — relue `validated` : « pour l'instant », jamais sans réserve (M8 : réserve perdue)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "TIMEOUT", status: 0, message: "x" });
    const r = await ouvrir();
    await confirmer(r);
    const avis = await r.findByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("pour l’instant"));
    expect(avis.textContent).toContain("relisez la facture avant de recommencer");
    expect(avis.textContent).not.toContain("l’avoir a été créé");
    expect(avis.textContent).not.toContain("aucun avoir n’a été enregistré");
    // L-2 : relue `validated`, le geste est rouvert (M12 : `disabled` hors de `known`).
    const creer = r.getByTestId("invoice-credit-note-button") as HTMLButtonElement;
    expect(creer.disabled).toBe(false);
  });

  it("M-1 — pendant la relecture, texte neutre, jamais « n'a pas pu être relue » (M11 : `blocked` sans garde `creditNoteRereading`)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "TIMEOUT", status: 0, message: "x" });
    const r = await ouvrir();
    let finir: (v: InvoiceResponse) => void = () => {};
    getInvoiceMock.mockReturnValue(new Promise((res) => (finir = res)));
    await confirmer(r);
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(1));
    const avis = await r.findByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("Relecture en cours"));
    expect(avis.textContent).not.toContain("n’a pas pu être relue");
    expect((r.getByTestId("invoice-credit-note-button") as HTMLButtonElement).disabled).toBe(true);
    finir(invoice({ status: "validated" }));
    await waitFor(() => expect(avis.textContent).toContain("pour l’instant"));
    expect(avis.textContent).not.toContain("Relecture en cours");
  });

  it("L-5 — rouvrir le dialogue garde l'avis « encore validée » ; l'envoi l'efface (M13 : remise à `known` à l'ouverture)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "TIMEOUT", status: 0, message: "x" });
    const r = await ouvrir();
    await confirmer(r);
    await waitFor(() =>
      expect(r.getByTestId(AVIS).textContent).toContain("pour l’instant"),
    );
    await fireEvent.click(r.getByTestId("invoice-credit-note-button"));
    await r.findByTestId("invoice-credit-note-confirm");
    expect(r.queryByTestId(AVIS)).not.toBeNull();
    createCreditNoteMock.mockReturnValue(new Promise(() => {}));
    await confirmer(r);
    await waitFor(() => expect(r.queryByTestId(AVIS)).toBeNull());
  });

  it("AC3 — relue `draft` : « n'est plus validée » (M5)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "TIMEOUT", status: 0, message: "x" });
    const r = await ouvrir();
    getInvoiceMock.mockResolvedValue(invoice({ status: "draft" }));
    await confirmer(r);
    const avis = await r.findByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("n’est plus validée"));
    expect(avis.textContent).toContain("aucun avoir n’a été créé");
    expect(r.queryByTestId(RELIRE)).toBeNull();
  });

  it("AC4 — relecture en échec : bloqué, « Relire » seul, « Créer un avoir » inactif ; Relire réussi débloque (M6)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const r = await ouvrir();
    getInvoiceMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await confirmer(r);
    const avis = await r.findByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("n’a pas pu être relue"));
    const relire = await r.findByTestId(RELIRE);
    const creer = r.getByTestId("invoice-credit-note-button") as HTMLButtonElement;
    expect(creer.disabled).toBe(true);

    getInvoiceMock.mockResolvedValue(invoice({ status: "cancelled" }));
    await fireEvent.click(relire);
    await waitFor(() => expect(avis.textContent).toContain("l’avoir a été créé"));
    expect(r.queryByTestId(RELIRE)).toBeNull();
  });

  it("AC4 — relue `validated` : l'avis offre « Relire », qui relit et bloque pendant la relecture (M10 : bouton retiré)", async () => {
    createCreditNoteMock.mockRejectedValue({ code: "TIMEOUT", status: 0, message: "x" });
    const r = await ouvrir();
    await confirmer(r);
    const relire = await r.findByTestId(RELIRE);
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(1));
    let finir: (v: InvoiceResponse) => void = () => {};
    getInvoiceMock.mockReturnValue(new Promise((res) => (finir = res)));
    await fireEvent.click(relire);
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(2));
    const creer = r.getByTestId("invoice-credit-note-button") as HTMLButtonElement;
    expect(creer.disabled).toBe(true);
    finir(invoice({ status: "cancelled" }));
    const avis = r.getByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("l’avoir a été créé"));
  });

  it("AC10 — 409 ILLEGAL_STATE_TRANSITION : dialogue fermé, facture relue, avis « avoir créé » (M7 : branche D6 retirée)", async () => {
    createCreditNoteMock.mockRejectedValue({
      code: "ILLEGAL_STATE_TRANSITION",
      status: 409,
      message: "Transition d'état interdite",
    });
    const r = await ouvrir();
    getInvoiceMock.mockResolvedValue(invoice({ status: "cancelled" }));
    await confirmer(r);
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalled());
    const avis = await r.findByTestId(AVIS);
    await waitFor(() => expect(avis.textContent).toContain("l’avoir a été créé"));
    expect(r.queryByTestId("invoice-credit-note-error")).toBeNull();
    expect(r.queryByText(/Transition d'état interdite/)).toBeNull();
  });

  it("AC5 — 409 CREDIT_NOTE_INVOICE_SETTLED : erreur dans le dialogue, pas d'avis (M3, M9 : tout 409 relit)", async () => {
    createCreditNoteMock.mockRejectedValue({
      code: "CREDIT_NOTE_INVOICE_SETTLED",
      status: 409,
      message: "Cette facture porte un règlement : annulez-le d'abord.",
    });
    const r = await ouvrir();
    await confirmer(r);
    const erreur = await r.findByTestId("invoice-credit-note-error");
    expect(erreur.textContent).toContain("annulez-le d'abord");
    expect(r.queryByTestId(AVIS)).toBeNull();
    expect(getInvoiceMock).not.toHaveBeenCalled();
  });
});
