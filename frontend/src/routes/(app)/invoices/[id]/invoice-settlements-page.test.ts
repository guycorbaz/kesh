/**
 * La fiche facture, côté annulation d'un règlement — Story 25-3-a-1 (#414) —
 * et côté avoir sur une facture réglée — Story 25-4-a (#456).
 *
 * Ce que le composant de liste ne peut pas prouver seul : que la fiche
 * **confirme** avant d'envoyer, **relit** facture et règlements après succès, et
 * affiche un refus **dans le dialogue** sans effacer la fiche.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Patron : `contacts-page.test.ts`
 * — mocks hoistés AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor, within } from "@testing-library/svelte";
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
// 120-3 (#1009) : le dialogue d'annulation d'un rapprochement, réduit à son seul succès.
vi.mock("$lib/features/reconciliation/CancelReconciliationDialog.svelte", async () => ({
  default: (await import("$lib/features/reconciliation/CancelReconciliationDialogStub.test.svelte"))
    .default,
}));
const createCreditNoteMock = vi.fn();
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: (req: unknown) => createCreditNoteMock(req),
}));

import Page from "./+page.svelte";
import { notifySuccess } from "$lib/shared/utils/notify";
import { unvalidateInvoice, writeOffInvoice } from "$lib/features/invoices/invoices.api";
import { pauseDunning, resumeDunning } from "$lib/features/reminders/reminders.api";
import { listBankAccounts } from "$lib/features/bank-accounts/bank-accounts.api";
import { fetchAccounts } from "$lib/features/accounts/accounts.api";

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
    paidAt: "2026-03-05T00:00:00",
    emailedAt: null,
    emailedTo: null,
    projectId: null,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: null,
    pdfLanguage: null,
    isOverdue: false,
    amountSettled: "100.00",
    amountDue: "0.00",
    version: 3,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-05T00:00:00",
    lines: [],
    ...partial,
  };
}

const reglement: InvoiceSettlementResponse = {
  id: 7,
  journalEntryId: 11,
  amount: "100.00",
  settledOn: "2026-03-05",
  settlementType: "internal_account",
  writeOffNature: null,
  feeAmount: "0.00",
  cancellable: true,
  cancelBlockedBy: null,
  cancelBlockedLabel: null,
  cancelBlockedDocumentId: null,
};

beforeEach(() => {
  getInvoiceMock.mockResolvedValue(invoice());
  listSettlementsMock.mockResolvedValueOnce([reglement]).mockResolvedValue([]);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  listSettlementsMock.mockReset();
});

describe("fiche facture — annuler un règlement", () => {
  it("confirme, annule LE règlement nommé, puis relit facture et liste (mutation : pas de relecture)", async () => {
    const annulee = invoice({
      paidAt: null,
      amountSettled: "0.00",
      amountDue: "100.00",
      version: 4,
    });
    cancelSettlementMock.mockResolvedValue({
      invoice: annulee,
      reversalJournalEntryId: 12,
    });
    // Story 67-1b (D35) : après le geste, la fiche relit le détail, qui rend l'état d'après.
    getInvoiceMock.mockResolvedValueOnce(invoice()).mockResolvedValue(annulee);
    const { findByTestId, getByTestId, queryByTestId } = render(Page);

    await fireEvent.click(await findByTestId("invoice-settlement-cancel"));
    // Rien n'est envoyé avant la confirmation.
    expect(cancelSettlementMock).not.toHaveBeenCalled();
    await fireEvent.click(getByTestId("invoice-settlement-cancel-confirm"));

    await waitFor(() =>
      expect(cancelSettlementMock).toHaveBeenCalledWith(5, 7),
    );
    await waitFor(() => expect(listSettlementsMock).toHaveBeenCalledTimes(2));
    // La facture relue n'est plus soldée : le bouton de règlement revient.
    await waitFor(() => expect(queryByTestId("settle-open")).not.toBeNull());
    await waitFor(() =>
      expect(queryByTestId("invoice-settlements")).toBeNull(),
    );
  });

  // Story 87-6a2 (remédiation P1, contrat de 87-6a1 M-3) — l'annulation qui remet de la TVA au différé
  // après une transition reçu → convenu : l'avertissement servi au bandeau de la fiche, avec ses
  // montant, année et période. Mutation : `warnings` de la réponse non retenus.
  it("l'avertissement de l'annulation (`VAT_DEFERRED_RESTORED_AFTER_TRANSITION`) s'affiche au bandeau", async () => {
    const annulee = invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00", version: 4 });
    cancelSettlementMock.mockResolvedValue({
      invoice: annulee,
      reversalJournalEntryId: 12,
      warnings: [
        { code: "VAT_DEFERRED_RESTORED_AFTER_TRANSITION", details: { tax: "8.10", year: 2027, period: 1 } },
      ],
    });
    getInvoiceMock.mockResolvedValueOnce(invoice()).mockResolvedValue(annulee);
    const { findByTestId, getByTestId } = render(Page);
    await fireEvent.click(await findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(getByTestId("invoice-settlement-cancel-confirm"));
    const avis = await findByTestId("invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION");
    expect(avis.textContent).toBe(
      "Cette opération porte 8.10 de TVA au compte différé après la transition vers les contre-prestations convenues de 2027 : cette TVA sera déclarée à la période de son règlement, et non à la période 1 de 2027. N'écrivez aucune correction à la main, le règlement la compterait une seconde fois ; faites vérifier ce point (manuel utilisateur, § « Limites connues des contre-prestations reçues »). Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la première période de 2027 : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon, faites vérifier ce point.",
    );
  });

  it("une annulation sans avertissement n'affiche aucun bandeau", async () => {
    const annulee = invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00", version: 4 });
    cancelSettlementMock.mockResolvedValue({ invoice: annulee, reversalJournalEntryId: 12, warnings: [] });
    getInvoiceMock.mockResolvedValueOnce(invoice()).mockResolvedValue(annulee);
    const { findByTestId, getByTestId, queryByTestId } = render(Page);
    await fireEvent.click(await findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(getByTestId("invoice-settlement-cancel-confirm"));
    await waitFor(() => expect(listSettlementsMock).toHaveBeenCalledTimes(2));
    expect(queryByTestId("invoice-warnings")).toBeNull();
  });

  it("un refus s’affiche DANS le dialogue, la fiche reste (mutation : message dans `errorMsg`)", async () => {
    cancelSettlementMock.mockRejectedValue({
      code: "FISCAL_YEAR_CLOSED",
      message:
        "Ce règlement appartient à un exercice clôturé : pour pouvoir l'annuler, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
      status: 409,
    });
    const { findByTestId, getByTestId, findByText } = render(Page);

    await fireEvent.click(await findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(getByTestId("invoice-settlement-cancel-confirm"));

    const erreur = await findByTestId("invoice-settlement-cancel-error");
    expect(erreur.textContent).toContain("en commençant par le plus récent");
    // La fiche est toujours là.
    expect(await findByText("F-2026-005", { exact: false })).toBeTruthy();
  });

  // Revue P1 de la 63-1 (L4) — le verrou posé entre la lecture et le clic.
  it("400 PERIOD_LOCKED au clic : le motif de la fiche, borne en date suisse, sans date ISO (mutation : `err.message` tel quel)", async () => {
    cancelSettlementMock.mockRejectedValue({
      code: "PERIOD_LOCKED",
      message:
        "Les écritures sont verrouillées jusqu'au 2025-12-31 ; celle-ci est datée du 2025-12-20.",
      status: 400,
      details: { lockedThrough: "2025-12-31", attempted: "2025-12-20" },
    });
    const { findByTestId, getByTestId } = render(Page);

    await fireEvent.click(await findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(getByTestId("invoice-settlement-cancel-confirm"));

    const texte = (await findByTestId("invoice-settlement-cancel-error")).textContent ?? "";
    expect(texte).toContain("Cette écriture est dans une période verrouillée");
    expect(texte).toContain("La période est verrouillée jusqu'au 31.12.2025 inclus.");
    expect(texte).not.toContain("2025-12-31");
  });
});

describe("fiche facture — créer un avoir sur une facture réglée (Story 25-4-a)", () => {
  it("le bouton s'affiche sur une facture ENTIÈREMENT payée (mutation m6 : `!invoice.paidAt` remis)", async () => {
    const { findByTestId } = render(Page);
    expect(await findByTestId("invoice-credit-note-button")).toBeTruthy();
  });

  it("le bouton s'affiche sur une facture réglée EN PARTIE, sans `paidAt`", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ paidAt: null, amountSettled: "40.00", amountDue: "60.00" }),
    );
    const { findByTestId } = render(Page);
    expect(await findByTestId("invoice-credit-note-button")).toBeTruthy();
  });

  it("le refus du serveur s'affiche DANS le dialogue, avec son motif (le serveur tranche, l'écran le dit)", async () => {
    createCreditNoteMock.mockRejectedValue({
      code: "CREDIT_NOTE_INVOICE_SETTLED",
      message:
        "Cette facture porte un règlement, même partiel : annulez-le d'abord pour pouvoir émettre un avoir. (F-2026-005)",
      status: 409,
    });
    // Story 96-11 (AC 4) : la liste est VIDE malgré `paidAt` (facture réglée avant la
    // gestion des règlements) : le signal se tait, le dialogue est ordinaire et le serveur tranche.
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    const { findByTestId, getByTestId } = render(Page);

    await fireEvent.click(await findByTestId("invoice-credit-note-button"));
    await fireEvent.click(getByTestId("invoice-credit-note-confirm"));

    await waitFor(() => expect(createCreditNoteMock).toHaveBeenCalledTimes(1));
    const erreur = await findByTestId("invoice-credit-note-error");
    expect(erreur.textContent).toContain("annulez-le d'abord");
  });

  // Story tva1-2b (#395, AC-4, AC-7) — l'avoir recopie les taux de la facture ; le serveur
  // les juge à la date de la FACTURE et refuse en `VAT_RATE_NOT_VALID_AT_DATE`. L'écran
  // affiche son `message` tel quel (qu'il nomme la date de la facture est éprouvé côté
  // serveur, tva1-2a).
  it("création d'avoir refusée pour un taux hors date : le message du serveur, tel quel", async () => {
    const msg =
      "L’avoir reprend les taux de la facture du 15.06.2023. Taux refusés : 7,7 % (non en vigueur à cette date, ou désactivés depuis).";
    createCreditNoteMock.mockRejectedValue({
      code: "VAT_RATE_NOT_VALID_AT_DATE",
      message: msg,
      status: 400,
    });
    // Fusion de la v0.26.0 (Story 96-11) : une facture réglée n'ouvre plus la confirmation de
    // l'avoir ; le refus du taux se joue sur une facture sans règlement.
    getInvoiceMock.mockResolvedValue(
      invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00" }),
    );
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    const { findByTestId, getByTestId } = render(Page);
    await fireEvent.click(await findByTestId("invoice-credit-note-button"));
    await fireEvent.click(getByTestId("invoice-credit-note-confirm"));
    await waitFor(() => expect(createCreditNoteMock).toHaveBeenCalledTimes(1));
    const erreur = await findByTestId("invoice-credit-note-error");
    expect(erreur.textContent?.trim()).toBe(msg);
  });

  // Story 25-4-c4-b (#494) — la ligne « Arrondi » du récapitulatif. Story 85-4b (AC-6) : réécrits
  // sur le pied commun (`DocumentFooter`, `footer` du serveur, `invoices-footer-rounding`).
  const pied = (rounding: string, total: string) => ({
    footer: {
      net: "123.4400",
      vatByRate: [],
      gross: "123.4400",
      rounding,
      total,
    },
  });

  it("une facture émise arrondie montre la ligne « Arrondi » (mutation : ligne retirée)", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ ...pied("0.01", "123.4500") }));
    const { findByTestId } = render(Page);
    const row = await findByTestId("invoices-footer-rounding");
    expect(row.textContent).toContain("Arrondi");
    expect(row.textContent).not.toContain("estimé");
    expect(row.textContent).toContain("+0.01");
  });

  it("un brouillon montre l'aperçu « estimé » et le total de `footer` (mutation : total sans l'aperçu)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ status: "draft", footer: { net: "234.5200", vatByRate: [], gross: "234.5200", rounding: "-0.02", total: "234.5000" } }),
    );
    const { findByTestId } = render(Page);
    const row = await findByTestId("invoices-footer-rounding");
    expect(row.textContent).toContain("Arrondi (estimé)");
    expect(row.textContent).toContain("-0.02");
    const total = await findByTestId("invoices-footer-total");
    // Revue P1, L8 : le total qui comprend l'arrondi estimé le dit.
    expect(total.textContent).toContain("Total à payer (estimé)");
    expect(total.textContent).toContain("234.50");
  });

  it("une facture émise arrondie : « Total à payer » sans « estimé » (revue P1, L8)", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ ...pied("0.01", "123.4500") }));
    const { findByTestId } = render(Page);
    const total = await findByTestId("invoices-footer-total");
    expect(total.textContent).toContain("Total à payer");
    expect(total.textContent).not.toContain("estimé");
    // Revue P1, M3 (charte TA2) : le montant par `Amount`, sans `font-mono`.
    const montant = await findByTestId("invoices-footer-total-amount");
    expect(montant.className).not.toContain("font-mono");
    expect(montant.querySelector("span.tabular-nums")?.textContent).toBe("123.45");
    // Revue P2, L-1 : le montant du total, demi-gras comme son libellé ; un montant ordinaire, non.
    expect(montant.querySelector("span.tabular-nums")?.classList.contains("font-semibold")).toBe(true);
    const arrondi = await findByTestId("invoices-footer-rounding-amount");
    expect(arrondi.querySelector("span.tabular-nums")?.classList.contains("font-semibold")).toBe(false);
  });

  it("un écart infra-centime ne montre pas « 0.00 » (mutation : décision sur la valeur brute)", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ ...pied("0.0004", "123.4404") }));
    const { findByText, queryByTestId } = render(Page);
    expect(await findByText("F-2026-005", { exact: false })).toBeTruthy();
    expect(queryByTestId("invoices-footer-rounding")).toBeNull();
  });

  it("sans arrondi, aucune ligne « Arrondi »", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ ...pied("0", "123.4400") }));
    const { findByText, queryByTestId } = render(Page);
    expect(await findByText("F-2026-005", { exact: false })).toBeTruthy();
    expect(queryByTestId("invoices-footer-rounding")).toBeNull();
  });
});

// Revue P1 de la 33-6 (E-4 = A-4) : sans réponse, le règlement a pu être écrit. L'écran relit
// pour montrer ce qui est écrit ; un clic après la relecture part avec la version fraîche et
// est un nouveau règlement, accepté. Le serveur ne refuse qu'un envoi sans relecture
// (Story 34-5, #951 ; C-e343-5).
describe("fiche facture — règlement à l'issue inconnue", () => {
  const aRegler = () => invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00" });

  async function regler() {
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    return r;
  }

  beforeEach(() => {
    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(aRegler());
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    settleMock.mockReset();
  });

  for (const [nom, erreur] of [
    ["coupure réseau", { code: "NETWORK_ERROR", status: 0, message: "Serveur injoignable." }],
    ["délai dépassé", { code: "TIMEOUT", status: 0, message: "Pas de réponse." }],
    ["502 du proxy", { code: "BAD_GATEWAY", status: 502, message: "Passerelle." }],
    ["504 du proxy", { code: "GATEWAY_TIMEOUT", status: 504, message: "Passerelle." }],
    ["500 du serveur", { code: "INTERNAL_ERROR", status: 500, message: "Erreur interne." }],
    ["503 au commit", { code: "SERVICE_UNAVAILABLE", status: 503, message: "Base injoignable." }],
    ["réponse illisible", new TypeError("réponse vide")],
  ] as const) {
    it(`${nom} : plus de geste identique, facture et règlements relus, issue dite`, async () => {
      settleMock.mockRejectedValue(erreur);
      const r = await regler();
      const avis = await r.findByTestId("settle-unknown-outcome");
      expect(avis.getAttribute("role")).toBe("alert");
      await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
      expect(settleMock).toHaveBeenCalledTimes(1);
      await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(2));
      await waitFor(() => expect(listSettlementsMock).toHaveBeenCalledTimes(2));
      await waitFor(() =>
        expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
      );
    });
  }

  it("relecture en échec : bouton indisponible jusqu'à une relecture réussie", async () => {
    settleMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    getInvoiceMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await r.findByTestId("settle-unknown-reread");
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);

    getInvoiceMock.mockRejectedValueOnce({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await fireEvent.click(r.getByTestId("settle-unknown-reread"));
    await waitFor(() => expect(getInvoiceMock.mock.calls.length).toBeGreaterThan(2));
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);

    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(aRegler());
    await fireEvent.click(await r.findByTestId("settle-unknown-reread"));
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
    expect(r.queryByTestId("settle-unknown-reread")).toBeNull();
    expect(r.getByTestId("settle-unknown-outcome")).toBeTruthy();
  });

  it("une liste de règlements illisible n'est pas une relecture réussie", async () => {
    settleMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    listSettlementsMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await r.findByTestId("settle-unknown-reread");
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);
  });

  // Story 120-5b (#2288, AC-2) — témoin : la session n'a pas pu être prolongée à temps, rien n'est
  // parti. Le code distinct (et non `TIMEOUT`) garde la fenêtre et la saisie.
  it("session non prolongée à temps : dialogue ouvert, saisie gardée, message, aucune relecture", async () => {
    settleMock.mockRejectedValue({
      code: "SESSION_RENEWAL_TIMEOUT",
      status: 0,
      message: "Le serveur ne répond pas. Réessayez ultérieurement.",
    });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    const montant = () => document.getElementById("settle-amount") as HTMLInputElement;
    await fireEvent.input(montant(), { target: { value: "42.50" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));

    expect((await r.findByTestId("settle-error")).textContent).toContain("Le serveur ne répond pas.");
    expect(montant().value).toBe("42.50");
    expect((r.getByTestId("settle-account") as HTMLSelectElement).value).toBe("1");
    expect((r.getByTestId("settle-confirm") as HTMLButtonElement).disabled).toBe(false);
    expect(r.queryByTestId("settle-unknown-outcome")).toBeNull();
    expect(settleMock).toHaveBeenCalledTimes(1);
    expect(getInvoiceMock).toHaveBeenCalledTimes(1);
  });

  it("un refus du serveur reste un refus : dialogue ouvert, message, aucune relecture", async () => {
    settleMock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: "Trop-perçu." });
    const r = await regler();
    await r.findByText("Trop-perçu.");
    expect(r.getByTestId("settle-confirm")).toBeTruthy();
    expect(r.queryByTestId("settle-unknown-outcome")).toBeNull();
    expect(getInvoiceMock).toHaveBeenCalledTimes(1);
  });

  it("un règlement réussi ensuite retire l'avis", async () => {
    settleMock.mockRejectedValueOnce({ code: "TIMEOUT", status: 0, message: "x" });
    const r = await regler();
    await r.findByTestId("settle-unknown-outcome");
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
    settleMock.mockResolvedValueOnce({ invoice: aRegler(), fullySettled: false });
    await fireEvent.click(r.getByTestId("settle-open"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await waitFor(() => expect(r.queryByTestId("settle-unknown-outcome")).toBeNull());
  });
});

// Story 34-5 (#951) — le règlement porte la version de la facture ; un 409 de version
// ferme le dialogue, relit, et dit que rien n'a été enregistré (C-e343-4).
describe("fiche facture — règlement à une version périmée", () => {
  const aRegler = (partial: Partial<InvoiceResponse> = {}) =>
    invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00", ...partial });
  const conflit = {
    code: "OPTIMISTIC_LOCK_CONFLICT",
    status: 409,
    message: "Conflit de version.",
  };

  async function ouvrirEtRegler(r: {
    findByTestId: (id: string) => Promise<HTMLElement>;
    getByTestId: (id: string) => HTMLElement;
  }) {
    await fireEvent.click(await r.findByTestId("settle-open"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
  }

  beforeEach(() => {
    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(aRegler());
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    settleMock.mockReset();
  });

  it("le règlement part avec la version que la fiche a lue", async () => {
    settleMock.mockResolvedValue({ invoice: aRegler({ version: 4 }), fullySettled: false });
    const r = render(Page);
    await ouvrirEtRegler(r);
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(1));
    expect(settleMock.mock.calls[0][1]).toMatchObject({
      settlementType: "internal_account",
      accountId: 1,
      version: 3,
    });
  });

  it("deux acomptes successifs : le second part avec la version RENDUE par le premier (M3)", async () => {
    settleMock
      .mockResolvedValueOnce({
        invoice: aRegler({ version: 4, amountSettled: "40.00", amountDue: "60.00" }),
        fullySettled: false,
      })
      .mockResolvedValueOnce({
        invoice: aRegler({ version: 5, amountSettled: "100.00", amountDue: "0.00" }),
        fullySettled: true,
      });
    // Story 67-1b (D35) : la relecture qui suit chaque geste échoue ici — la fiche garde
    // alors la réponse du geste, version comprise, sans annoncer d'échec.
    getInvoiceMock.mockResolvedValueOnce(aRegler()).mockRejectedValue(new Error("réseau"));
    const r = render(Page);
    await ouvrirEtRegler(r);
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    await ouvrirEtRegler(r);
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(2));
    expect((settleMock.mock.calls[0][1] as { version: number }).version).toBe(3);
    expect((settleMock.mock.calls[1][1] as { version: number }).version).toBe(4);
    // Une relecture après chaque geste réussi (D35), en échec : la réponse a suffi.
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(3));
  });

  // Story 118-7, revue de code P3 (LOW-1) — le règlement est écrit : la fenêtre n'a plus à
  // comparer le montant saisi au reste dû que ce règlement vient de réduire.
  it("acompte partiel, relecture lente : fenêtre fermée et succès dit au 200 ; rouverte, elle le reste (118-7, M26)", async () => {
    vi.mocked(notifySuccess).mockClear();
    const apres = aRegler({ version: 4, amountSettled: "60.00", amountDue: "40.00" });
    settleMock.mockResolvedValueOnce({ invoice: apres, fullySettled: false });
    let rendre!: (f: InvoiceResponse) => void;
    getInvoiceMock
      .mockResolvedValueOnce(aRegler())
      .mockReturnValueOnce(new Promise<InvoiceResponse>((res) => (rendre = res)));
    const montant = () => document.getElementById("settle-amount") as HTMLInputElement | null;
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    await fireEvent.input(montant()!, { target: { value: "60.00" } });
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    // La relecture est partie : le 200 est traité.
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(2));
    expect(document.body.textContent).not.toContain("Le montant dépasse");
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    expect(notifySuccess).toHaveBeenCalledWith("Règlement partiel enregistré");

    // Rouverte pendant la relecture : le nouveau reste dû, et la fin du geste ne la ferme pas.
    await fireEvent.click(r.getByTestId("settle-open"));
    await waitFor(() => expect(montant()?.value).toBe("40.00"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    // Complète, elle ne se confirme pourtant qu'à la fin de la relecture.
    const confirmer = () => r.getByTestId("settle-confirm") as HTMLButtonElement;
    await new Promise((res) => setTimeout(res, 30));
    expect(confirmer().disabled).toBe(true);
    rendre(apres);
    await waitFor(() => expect(confirmer().disabled).toBe(false));
    expect(montant()?.value).toBe("40.00");
  });

  it("409 : dialogue fermé, facture et règlements relus, avis « non enregistré » (M4)", async () => {
    settleMock.mockRejectedValue(conflit);
    const r = render(Page);
    getInvoiceMock.mockResolvedValue(aRegler({ version: 4 }));
    await ouvrirEtRegler(r);
    const avis = await r.findByTestId("settle-conflict");
    expect(avis.getAttribute("role")).toBe("alert");
    expect(avis.textContent).toContain("n’a pas été enregistré");
    expect(avis.textContent).toContain("liste des règlements");
    expect(avis.textContent).not.toContain("n’est pas connue");
    expect(r.queryByTestId("settle-unknown-outcome")).toBeNull();
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(listSettlementsMock).toHaveBeenCalledTimes(2));
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
    expect(r.queryByTestId("settle-conflict-reread")).toBeNull();

    // Le clic suivant part avec la version relue, non la périmée.
    settleMock.mockReset();
    settleMock.mockResolvedValue({ invoice: aRegler({ version: 5 }), fullySettled: false });
    await ouvrirEtRegler(r);
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(1));
    expect((settleMock.mock.calls[0][1] as { version: number }).version).toBe(4);
    await waitFor(() => expect(r.queryByTestId("settle-conflict")).toBeNull());
  });

  it("409 puis relecture en échec : `conflict-blocked`, puis « Relire » réussi mène au conflit, non à l'issue inconnue (M6)", async () => {
    settleMock.mockRejectedValue(conflit);
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    getInvoiceMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));

    await r.findByTestId("settle-conflict-reread");
    const bloque = r.getByTestId("settle-conflict");
    expect(bloque.textContent).toContain("n’a pas été enregistré");
    expect(bloque.textContent).toContain("n’a pas pu être relue");
    expect(bloque.textContent).not.toContain("n’est pas connue");
    expect(r.queryByTestId("settle-unknown-outcome")).toBeNull();
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);

    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(aRegler({ version: 4 }));
    await fireEvent.click(r.getByTestId("settle-conflict-reread"));
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
    const relu = r.getByTestId("settle-conflict");
    expect(relu.textContent).toContain("Elle a été relue");
    expect(relu.textContent).not.toContain("n’est pas connue");
    expect(r.queryByTestId("settle-unknown-outcome")).toBeNull();
    expect(r.queryByTestId("settle-conflict-reread")).toBeNull();
  });

  it("un autre 4xx garde le dialogue ouvert, sans relecture ni avis de conflit", async () => {
    settleMock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: "Trop-perçu." });
    const r = render(Page);
    await ouvrirEtRegler(r);
    await r.findByText("Trop-perçu.");
    expect(r.getByTestId("settle-confirm")).toBeTruthy();
    expect(r.queryByTestId("settle-conflict")).toBeNull();
    expect(getInvoiceMock).toHaveBeenCalledTimes(1);
  });

  it("revue P1 (E1-7) : issue inconnue relue avant l'écriture, puis 409 au clic suivant : l'avis de conflit remplace l'issue inconnue", async () => {
    settleMock
      .mockRejectedValueOnce({ code: "TIMEOUT", status: 0, message: "Pas de réponse." })
      .mockRejectedValueOnce(conflit);
    const r = render(Page);
    await ouvrirEtRegler(r);
    // Relue avant que le serveur ait écrit : version inchangée, état `verify`.
    await r.findByTestId("settle-unknown-outcome");
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
    // Le serveur écrit entre-temps ; le clic suivant part avec la version relue (3), refusée.
    getInvoiceMock.mockResolvedValue(aRegler({ version: 4 }));
    await ouvrirEtRegler(r);
    await r.findByTestId("settle-conflict");
    expect(r.queryByTestId("settle-unknown-outcome")).toBeNull();
    expect((settleMock.mock.calls[1][1] as { version: number }).version).toBe(3);
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
  });

  it("revue P1 (E1-4) : une annulation en échec relit aussi la facture, pour ne pas régler à une version périmée", async () => {
    getInvoiceMock.mockResolvedValue(
      aRegler({ amountSettled: "100.00", amountDue: "0.00", paidAt: "2026-03-05T00:00:00" }),
    );
    listSettlementsMock.mockResolvedValue([reglement]);
    cancelSettlementMock.mockRejectedValue({ code: "INTERNAL_ERROR", status: 500, message: "x" });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(r.getByTestId("invoice-settlement-cancel-confirm"));
    await waitFor(() => expect(cancelSettlementMock).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(2));
  });

  it("revue P2 (B2-1) : pendant la relecture d'après un 409, l'avis dit « en cours », le geste est fermé, sans *Relire*", async () => {
    settleMock.mockRejectedValue(conflit);
    let rendre: (v: unknown) => void = () => {};
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    getInvoiceMock.mockReturnValue(new Promise((resolve) => (rendre = resolve)));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));

    const avis = await r.findByTestId("settle-conflict");
    await waitFor(() => expect(avis.textContent).toContain("Relecture en cours"));
    expect(avis.textContent).not.toContain("n’a pas pu être relue");
    expect(r.queryByTestId("settle-conflict-reread")).toBeNull();
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);

    rendre(aRegler({ version: 4 }));
    await waitFor(() => expect(r.getByTestId("settle-conflict").textContent).toContain("Elle a été relue"));
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false);
  });
});

// Story 36-16a (#1167, T12) — après le changement de compte analytique, la fiche reprend la
// facture RENDUE, version comprise : un règlement envoyé ensuite part avec la version
// d'après le geste. Mutation : ne reprendre que `projectId` (le règlement partirait avec 3).
describe("fiche facture — changer le compte analytique, puis régler", () => {
  const aRegler = (partial: Partial<InvoiceResponse> = {}) =>
    invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00", projectId: 11, ...partial });

  beforeEach(() => {
    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(aRegler());
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    settleMock.mockReset();
    reassignMock.mockReset();
  });

  it("le règlement qui suit part avec la version rendue par le geste (ancienne + 1)", async () => {
    reassignMock.mockResolvedValue({
      invoice: aRegler({ projectId: 12, version: 4 }),
      journalEntryIds: [9],
    });
    settleMock.mockResolvedValue({ invoice: aRegler({ projectId: 12, version: 5 }), fullySettled: false });
    // Story 67-1b (D35) : la relecture qui suit le geste échoue — la réponse reste.
    getInvoiceMock.mockResolvedValueOnce(aRegler()).mockRejectedValue(new Error("réseau"));
    const r = render(Page);

    await fireEvent.click(await r.findByTestId("invoice-reassign-project-button"));
    await fireEvent.change(await r.findByTestId("project-reassign-select-5"), {
      target: { value: "12" },
    });
    await fireEvent.click(r.getByTestId("project-reassign-save"));
    await waitFor(() => expect(r.queryByTestId("project-reassign-save")).toBeNull());
    expect(reassignMock).toHaveBeenCalledWith(5, 12, 3, false);
    await waitFor(() => expect(r.getByTestId("invoice-project").textContent).toContain("Compte Q"));

    await fireEvent.click(await r.findByTestId("settle-open"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(1));
    expect((settleMock.mock.calls[0][1] as { version: number }).version).toBe(4);
    // Chargement, puis une relecture (en échec) après chacun des deux gestes (D35).
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(3));
  });
});

// Story 96-11 (#1878) — la fenêtre « Créer un avoir » dit, avant le geste, qu'un avoir n'est pas
// possible sur une facture qui porte un règlement ou un solde. Le signal est la liste « Règlements »
// elle-même (`settlements.length > 0`) : l'écran lit ce qu'il montre, il ne rejoue pas la règle.
describe("fiche facture — créer un avoir : l'avis avant le geste (Story 96-11)", () => {
  const solde: InvoiceSettlementResponse = {
    ...reglement,
    id: 8,
    amount: "5.00",
    settlementType: "write_off",
    writeOffNature: "discount",
  };
  const rapproche: InvoiceSettlementResponse = {
    ...reglement,
    settlementType: "bank_transfer",
    cancellable: false,
    cancelBlockedBy: "MATCHED_BANK_TRANSACTION",
    cancelBlockedDocumentId: 42,
  };

  /** Ouvre le dialogue APRÈS que la liste est affichée (le signal est la liste, L3). */
  async function ouvrir(attendreListe = true) {
    const r = render(Page);
    const bouton = await r.findByTestId("invoice-credit-note-button");
    if (attendreListe) await r.findByTestId("invoice-settlements");
    await fireEvent.click(bouton);
    return r;
  }

  const cas: Array<[string, Partial<InvoiceResponse>, InvoiceSettlementResponse[]]> = [
    ["réglée en partie (sans paidAt)", { paidAt: null, amountSettled: "40.00", amountDue: "60.00" }, [{ ...reglement, amount: "40.00" }]],
    ["entièrement payée", {}, [reglement]],
    ["solde du reste seul", { paidAt: null, amountSettled: "100.00", amountDue: "0.00" }, [solde]],
    ["règlement rapproché d'une transaction bancaire", {}, [rapproche]],
  ];

  for (const [nom, facture, liste] of cas) {
    it(`${nom} : l'avis remplace la confirmation, le serveur n'est pas appelé (AC 1 ; mutations a et c)`, async () => {
      getInvoiceMock.mockResolvedValue(invoice(facture));
      listSettlementsMock.mockReset();
      listSettlementsMock.mockResolvedValue(liste);
      const { findByTestId, queryByTestId } = await ouvrir();

      const avis = await findByTestId("invoice-credit-note-blocked");
      expect(avis.textContent).toContain("Un avoir n’est pas possible");
      expect(document.body.textContent ?? "").not.toContain("le solde du client revient à zéro");
      expect(queryByTestId("invoice-credit-note-confirm")).toBeNull();
      expect(createCreditNoteMock).not.toHaveBeenCalled();
    });
  }

  it("l'avis nomme le titre de la liste tel que la liste l'affiche, sans nommer de bouton (AC 2 ; mutation d)", async () => {
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([reglement]);
    const { findByTestId } = await ouvrir();

    const liste = await findByTestId("invoice-settlements");
    const titre = liste.querySelector("h2, h3")?.textContent?.trim() ?? "";
    expect(titre).not.toBe("");
    const avis = (await findByTestId("invoice-credit-note-blocked")).textContent ?? "";
    expect(avis).toContain(`« ${titre} »`);
    expect(avis).not.toContain("Annuler le règlement");
    expect(avis).not.toContain("Annuler le solde");
  });

  it("à l'avis, le bouton de fermeture dit « Retour » et ferme le dialogue (L2)", async () => {
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([reglement]);
    const { findByTestId, getByRole, queryByTestId } = await ouvrir();
    await findByTestId("invoice-credit-note-blocked");

    await fireEvent.click(within(getByRole("dialog")).getByRole("button", { name: "Retour" }));
    await waitFor(() => expect(queryByTestId("invoice-credit-note-blocked")).toBeNull());
    expect(createCreditNoteMock).not.toHaveBeenCalled();
  });

  it("sans règlement : dialogue ordinaire, confirmation en `destructive`, l'avoir se crée (AC 3, mutation b ; Q1)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00" }),
    );
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    createCreditNoteMock.mockResolvedValue({ id: 1 });
    const { findByTestId, queryByTestId, getByRole } = await ouvrir(false);

    const confirmer = await findByTestId("invoice-credit-note-confirm");
    expect(queryByTestId("invoice-credit-note-blocked")).toBeNull();
    expect(document.body.textContent ?? "").toContain("le solde du client revient à zéro");
    expect(document.body.textContent ?? "").toContain("il passe l’écriture inverse de celle de cette facture");
    expect(confirmer.className).toContain("bg-destructive");
    // Le bouton de fermeture reste « Annuler » dans le dialogue ordinaire.
    expect(within(getByRole("dialog")).getByRole("button", { name: "Annuler" })).toBeTruthy();
    await fireEvent.click(confirmer);
    await waitFor(() => expect(createCreditNoteMock).toHaveBeenCalledTimes(1));
  });

  it("liste non chargée (échec toléré) : dialogue ordinaire, le serveur tranche (AC 4)", async () => {
    listSettlementsMock.mockReset();
    listSettlementsMock.mockRejectedValue(new Error("réseau"));
    const { findByTestId, queryByTestId } = await ouvrir(false);

    expect(await findByTestId("invoice-credit-note-confirm")).toBeTruthy();
    expect(queryByTestId("invoice-credit-note-blocked")).toBeNull();
  });

  it("après l'annulation du dernier règlement, la liste est relue et le dialogue redevient ordinaire (AC 5)", async () => {
    const annulee = invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00", version: 4 });
    cancelSettlementMock.mockResolvedValue({ invoice: annulee, reversalJournalEntryId: 12 });
    getInvoiceMock.mockResolvedValueOnce(invoice()).mockResolvedValue(annulee);
    // beforeEach : [reglement] à la première lecture, [] ensuite.
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(r.getByTestId("invoice-settlement-cancel-confirm"));
    await waitFor(() => expect(listSettlementsMock).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(r.queryByTestId("invoice-settlements")).toBeNull());

    await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
    expect(await r.findByTestId("invoice-credit-note-confirm")).toBeTruthy();
    expect(r.queryByTestId("invoice-credit-note-blocked")).toBeNull();
  });

  it("le refus du serveur ne reste pas affiché après « Annuler » puis réouverture du dialogue (revue P1 L3)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ paidAt: null, amountSettled: "0.00", amountDue: "100.00" }),
    );
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    createCreditNoteMock.mockRejectedValue({
      code: "CREDIT_NOTE_INVOICE_SETTLED",
      message: "Cette facture porte un règlement, même partiel.",
      status: 409,
    });
    const { findByTestId, queryByTestId, getByRole } = await ouvrir(false);
    await fireEvent.click(await findByTestId("invoice-credit-note-confirm"));
    expect(await findByTestId("invoice-credit-note-error")).toBeTruthy();

    await fireEvent.click(within(getByRole("dialog")).getByRole("button", { name: "Annuler" }));
    await waitFor(() => expect(queryByTestId("invoice-credit-note-error")).toBeNull());
    await fireEvent.click(await findByTestId("invoice-credit-note-button"));
    await findByTestId("invoice-credit-note-confirm");
    expect(queryByTestId("invoice-credit-note-error")).toBeNull();
  });
});

/** Une facture à régler, et le règlement refusé ou perdu qui pose l'avis (Story 120-3). */
const factureARegler = (partial: Partial<InvoiceResponse> = {}) =>
  invoice({
    paidAt: null,
    amountSettled: "0.00",
    amountDue: "100.00",
    projectId: 11,
    ...partial,
  });
const SANS_REPONSE = { code: "NETWORK_ERROR", status: 0, message: "Serveur injoignable." };
const CONFLIT = { code: "OPTIMISTIC_LOCK_CONFLICT", status: 409, message: "Conflit de version." };

const monterFiche = () => render(Page);
type Fiche = ReturnType<typeof monterFiche>;

async function envoyerUnReglement(r: Fiche) {
  await fireEvent.click(await r.findByTestId("settle-open"));
  await fireEvent.change(await r.findByTestId("settle-type"), {
    target: { value: "internal_account" },
  });
  await fireEvent.change(await r.findByTestId("settle-account"), { target: { value: "1" } });
  await fireEvent.click(r.getByTestId("settle-confirm"));
}

// Story 120-3 (#1009) — l'avis d'un règlement incertain ou en conflit décrit un état que la facture
// n'a plus dès qu'un autre geste a changé sa version.
describe("fiche facture — l'avis d'un règlement s'efface au geste réussi suivant (120-3, #1009)", () => {
  const rapproche: InvoiceSettlementResponse = {
    ...reglement,
    amount: "10.00",
    settlementType: "bank_transfer",
    cancellable: false,
    cancelBlockedBy: "MATCHED_BANK_TRANSACTION",
    cancelBlockedDocumentId: 33,
  };

  beforeEach(() => {
    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(factureARegler());
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    settleMock.mockReset();
  });

  /** L'avis posé et la relecture finie ; `erreur` choisit lequel des deux. */
  async function avisPose(erreur: unknown, avis: string): Promise<Fiche> {
    settleMock.mockRejectedValueOnce(erreur);
    const r = monterFiche();
    await envoyerUnReglement(r);
    await r.findByTestId(avis);
    await waitFor(() =>
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(false),
    );
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    return r;
  }

  const pause = async (r: Fiche) => {
    vi.mocked(pauseDunning).mockResolvedValueOnce({
      invoiceId: 5,
      dunningPausedAt: "2026-11-25T10:00:00",
      dunningPausedNote: null,
      version: 4,
    });
    await fireEvent.click(await r.findByTestId("dunning-pause-button"));
    await fireEvent.click(await r.findByTestId("dunning-pause-confirm"));
    await waitFor(() => expect(notifySuccess).toHaveBeenCalledWith("Rappels suspendus"));
  };

  const gestes: Array<{ nom: string; arm?: () => void; jouer: (r: Fiche) => Promise<void> }> = [
    { nom: "suspension des rappels", jouer: pause },
    {
      nom: "reprise des rappels",
      arm: () =>
        getInvoiceMock.mockResolvedValue(factureARegler({ dunningPausedAt: "2026-11-01T10:00:00" })),
      jouer: async (r) => {
        vi.mocked(resumeDunning).mockResolvedValueOnce({
          invoiceId: 5,
          dunningPausedAt: null,
          dunningPausedNote: null,
          version: 4,
        });
        await fireEvent.click(await r.findByTestId("dunning-resume-button"));
        await waitFor(() => expect(notifySuccess).toHaveBeenCalledWith("Rappels repris"));
      },
    },
    {
      nom: "solde du reste",
      jouer: async (r) => {
        vi.mocked(writeOffInvoice).mockResolvedValueOnce({
          invoice: factureARegler({ version: 4 }),
          journalEntryId: 50,
          amount: "100.00",
        } as never);
        await fireEvent.click(await r.findByTestId("write-off-open"));
        await fireEvent.click(await r.findByTestId("write-off-nature-discount"));
        await fireEvent.click(r.getByTestId("write-off-confirm"));
        await waitFor(() =>
          expect(notifySuccess).toHaveBeenCalledWith("Reste soldé — facture payée"),
        );
      },
    },
    {
      nom: "annulation d'un règlement",
      arm: () => listSettlementsMock.mockResolvedValue([reglement]),
      jouer: async (r) => {
        cancelSettlementMock.mockResolvedValueOnce({
          invoice: factureARegler({ version: 4 }),
          reversalJournalEntryId: 12,
        });
        await fireEvent.click(await r.findByTestId("invoice-settlement-cancel"));
        await fireEvent.click(r.getByTestId("invoice-settlement-cancel-confirm"));
        await waitFor(() =>
          expect(notifySuccess).toHaveBeenCalledWith(
            "Règlement annulé : l'écriture inverse a été passée.",
          ),
        );
      },
    },
    {
      nom: "changement de compte analytique",
      jouer: async (r) => {
        reassignMock.mockResolvedValueOnce({
          invoice: factureARegler({ projectId: 12, version: 4 }),
          journalEntryIds: [9],
        });
        await fireEvent.click(await r.findByTestId("invoice-reassign-project-button"));
        await fireEvent.change(await r.findByTestId("project-reassign-select-5"), {
          target: { value: "12" },
        });
        await fireEvent.click(r.getByTestId("project-reassign-save"));
        await waitFor(() => expect(notifySuccess).toHaveBeenCalledWith("Compte analytique changé."));
      },
    },
    {
      nom: "dévalidation",
      jouer: async (r) => {
        const brouillon = factureARegler({ status: "draft", version: 4 });
        vi.mocked(unvalidateInvoice).mockResolvedValueOnce(brouillon);
        getInvoiceMock.mockResolvedValue(brouillon);
        await fireEvent.click(await r.findByTestId("invoice-unvalidate-button"));
        await fireEvent.click(await r.findByTestId("invoice-unvalidate-confirm"));
        await waitFor(() =>
          expect(notifySuccess).toHaveBeenCalledWith("Facture repassée en brouillon"),
        );
      },
    },
  ];

  for (const g of gestes) {
    it(`${g.nom} : l'avis « issue inconnue » part (mutation : appel retiré de ce geste)`, async () => {
      g.arm?.();
      const r = await avisPose(SANS_REPONSE, "settle-unknown-outcome");
      await g.jouer(r);
      await waitFor(() => expect(r.queryByTestId("settle-unknown-outcome")).toBeNull());
    });
  }

  it("l'avis de conflit part aussi (mutation : seul `verify` effacé)", async () => {
    const r = await avisPose(CONFLIT, "settle-conflict");
    await pause(r);
    await waitFor(() => expect(r.queryByTestId("settle-conflict")).toBeNull());
  });

  for (const [nom, erreur, avis, relire] of [
    ["issue inconnue", SANS_REPONSE, "settle-unknown-outcome", "settle-unknown-reread"],
    ["conflit", CONFLIT, "settle-conflict", "settle-conflict-reread"],
  ] as const) {
    it(`${nom}, relecture en échec : la pause réussie laisse l'avis et *Relire* (mutation : effacement sans condition)`, async () => {
      settleMock.mockRejectedValueOnce(erreur);
      const r = monterFiche();
      await r.findByTestId("settle-open");
      await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(1));
      getInvoiceMock.mockRejectedValue(SANS_REPONSE);
      await envoyerUnReglement(r);
      await r.findByTestId(relire);
      await pause(r);
      expect(r.getByTestId(avis)).toBeTruthy();
      expect(r.getByTestId(relire)).toBeTruthy();
      expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);
    });
  }

  /** Annule le rapprochement par le dialogue d'essai, et attend la fin des relectures. */
  async function derapprocher(r: Fiche) {
    const lectures = listSettlementsMock.mock.calls.length;
    await fireEvent.click(await r.findByTestId("invoice-settlement-cancel-reconciliation"));
    await fireEvent.click(await r.findByTestId("stub-reconciliation-success"));
    await waitFor(() => expect(listSettlementsMock.mock.calls.length).toBe(lectures + 1));
    await new Promise((res) => setTimeout(res, 0));
  }

  it("rapprochement annulé, facture relue à une version neuve : l'avis part (mutation : pas d'effacement)", async () => {
    listSettlementsMock.mockResolvedValue([rapproche]);
    const r = await avisPose(SANS_REPONSE, "settle-unknown-outcome");
    getInvoiceMock.mockResolvedValue(factureARegler({ version: 4 }));
    await derapprocher(r);
    await waitFor(() => expect(r.queryByTestId("settle-unknown-outcome")).toBeNull());
  });

  it("rapprochement annulé, même version (lien seul retiré) : l'avis reste (mutation : effacement sans comparer)", async () => {
    listSettlementsMock.mockResolvedValue([rapproche]);
    const r = await avisPose(SANS_REPONSE, "settle-unknown-outcome");
    await derapprocher(r);
    expect(r.getByTestId("settle-unknown-outcome")).toBeTruthy();
  });

  it("rapprochement annulé, facture non relue : l'avis reste", async () => {
    listSettlementsMock.mockResolvedValue([rapproche]);
    const r = await avisPose(SANS_REPONSE, "settle-unknown-outcome");
    getInvoiceMock.mockRejectedValue(SANS_REPONSE);
    await derapprocher(r);
    expect(r.getByTestId("settle-unknown-outcome")).toBeTruthy();
  });
});

// Story 120-3 (#1835) — l'avis n'annonce pas l'échec d'une relecture en cours.
describe("fiche facture — l'avis pendant la relecture d'une issue inconnue (120-3, #1835)", () => {
  beforeEach(() => {
    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(factureARegler());
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
    settleMock.mockReset();
  });

  it("en cours : le texte neutre, sans *Relire* ; en échec : l'ancien texte et *Relire* (mutation : `settleRereading` ignoré)", async () => {
    settleMock.mockRejectedValueOnce(SANS_REPONSE);
    let echouer: (e: unknown) => void = () => {};
    const r = monterFiche();
    await r.findByTestId("settle-open");
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(1));
    getInvoiceMock.mockReturnValueOnce(new Promise((_, rej) => (echouer = rej)));
    await envoyerUnReglement(r);

    const avis = await r.findByTestId("settle-unknown-outcome");
    expect(avis.textContent).toContain("L’issue du règlement n’est pas connue. Relecture en cours…");
    expect(avis.textContent).not.toContain("n’a pas pu être relue");
    expect(r.queryByTestId("settle-unknown-reread")).toBeNull();
    expect((r.getByTestId("settle-open") as HTMLButtonElement).disabled).toBe(true);

    echouer(SANS_REPONSE);
    await r.findByTestId("settle-unknown-reread");
    expect(r.getByTestId("settle-unknown-outcome").textContent).toContain("n’a pas pu être relue");
    expect(r.getByTestId("settle-unknown-outcome").textContent).not.toContain("en cours");
  });
});

// Story 120-3 (#2138) — un échec de lecture des comptes se lit dans la fenêtre de règlement.
describe("fiche facture — les comptes du règlement non lus (120-3, #2138)", () => {
  const banque = {
    id: 1,
    bankName: "Banque",
    description: null,
    iban: "CH00",
    qrIban: null,
    isPrimary: true,
    journalAccountId: 10,
    version: 1,
    archived: false,
  };
  const montant = () => document.getElementById("settle-amount") as HTMLInputElement;

  beforeEach(() => {
    getInvoiceMock.mockReset();
    getInvoiceMock.mockResolvedValue(factureARegler());
    listSettlementsMock.mockReset();
    listSettlementsMock.mockResolvedValue([]);
  });

  it("échec, puis *Réessayer* : l'avis part, le compte est proposé, la saisie reste (mutations : `.catch` muet, prop non passée)", async () => {
    vi.mocked(listBankAccounts).mockRejectedValueOnce(SANS_REPONSE);
    const r = monterFiche();
    await fireEvent.click(await r.findByTestId("settle-open"));
    const avis = await r.findByTestId("settle-lists-error");
    expect(avis.textContent).toContain("Les comptes n’ont pas pu être lus");
    await fireEvent.input(montant(), { target: { value: "40.00" } });

    vi.mocked(listBankAccounts).mockResolvedValueOnce([banque] as never);
    await fireEvent.click(r.getByTestId("settle-lists-retry"));
    await waitFor(() => expect(r.queryByTestId("settle-lists-error")).toBeNull());
    await waitFor(() =>
      expect((r.getByTestId("settle-bank") as HTMLSelectElement).options).toHaveLength(1),
    );
    expect(montant().value).toBe("40.00");
  });

  it("une liste lue se garde quand l'autre échoue (mutation : les deux listes posées ensemble)", async () => {
    vi.mocked(listBankAccounts).mockRejectedValueOnce(SANS_REPONSE);
    const r = monterFiche();
    await fireEvent.click(await r.findByTestId("settle-open"));
    await r.findByTestId("settle-lists-error");
    await fireEvent.change(r.getByTestId("settle-type"), { target: { value: "internal_account" } });
    const comptes = await r.findByTestId("settle-account");
    expect([...(comptes as HTMLSelectElement).options].map((o) => o.textContent)).toContain(
      "1000 — Caisse",
    );
  });

  it("deux lectures réussies et vides : aucun avis, une seule lecture (mutation : avis sur liste vide, effet qui se relance)", async () => {
    vi.mocked(fetchAccounts).mockResolvedValueOnce([]).mockResolvedValueOnce([]);
    const r = monterFiche();
    await fireEvent.click(await r.findByTestId("settle-open"));
    await r.findByTestId("settle-bank");
    await new Promise((res) => setTimeout(res, 0));
    expect(r.queryByTestId("settle-lists-error")).toBeNull();
    expect(listBankAccounts).toHaveBeenCalledTimes(1);
  });
});
