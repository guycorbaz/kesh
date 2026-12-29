/**
 * La fiche facture et les frais de rappel non encaissés — Story 67-1b (#401).
 *
 * - D31 : la ligne « Frais de rappel non encaissés », détaillée par niveau, et le total
 *   réclamé ; D34 : sur une facture qui ne doit plus rien, « réclamés, non payés », sans
 *   total.
 * - D35 : après TOUT geste réussi (et toute relecture sur refus ou conflit), la fiche relit
 *   ENSEMBLE le détail de la facture — seul porteur de `unpaidReminderFees` — et l'historique
 *   des rappels ; en échec, la réponse du geste reste, sans annonce d'échec.
 * - D30 : annuler un rappel depuis l'historique (Administrateur).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type { InvoiceResponse } from "$lib/features/invoices/invoices.types";
import type { ReminderResponse } from "$lib/features/reminders/reminders.types";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn(), beforeNavigate: vi.fn() }));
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
// `importOriginal` : `fetchInvoicePdf` reste le vrai, et lit par `apiClient.getBlob` (`api.getBlob`).
vi.mock("$lib/features/invoices/invoices.api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("$lib/features/invoices/invoices.api")>()),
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

// Le jour de l'avoir est en TDFN : sans effet sur une vente dont la fiche ne porte pas cette forme.
vi.mock("$lib/features/vat-settings/vat-settings.api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("$lib/features/vat-settings/vat-settings.api")>()),
  getVatStatus: vi.fn(async () => ({
    subject: true,
    reason: null,
    registration: null,
    setting: {
      year: 2027,
      method: "net_tax_rate",
      periodicity: "half_yearly",
      consideration: "agreed",
      receivedAuthorizedOn: null,
      afcReference: null,
      pricesIncludeVat: false,
      roundPayableTo5ct: false,
    },
  })),
}));

import Page from "./+page.svelte";
import { choisirCompte } from "$lib/features/invoices/settle-panel.test-helper";
import { featureFlags } from "$lib/shared/utils/feature-flags.svelte";
import { poserResultatDuStub } from "$lib/features/reconciliation/cancel-reconciliation-stub.test-helper";
import { clePiece, prendre } from "$lib/features/invoices/invoice-warnings.svelte";
import { fetchAccounts } from "$lib/features/accounts/accounts.api";
import { listBankAccounts } from "$lib/features/bank-accounts/bank-accounts.api";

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
    projectId: 11,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: null,
    pdfLanguage: null,
    isOverdue: true,
    amountSettled: "0.00",
    amountDue: "100.00",
    unpaidReminderFees: "30.00",
    version: 3,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-05T00:00:00",
    lines: [],
    ...partial,
  };
}

/** La réponse d'un geste : une facture SANS `unpaidReminderFees` (le serveur ne la rend qu'au détail). */
function gestureInvoice(partial: Partial<InvoiceResponse> = {}): InvoiceResponse {
  const inv = invoice(partial);
  delete inv.unpaidReminderFees;
  return inv;
}

function rappel(
  id: number,
  levelNumber: number,
  feeAmount: string,
  sentAt: string,
  cancelledAt: string | null = null,
): ReminderResponse {
  return {
    id,
    levelNumber,
    feeAmount,
    sentAt,
    channel: "manual",
    sentTo: null,
    subject: "",
    body: "",
    note: null,
    cancelledAt,
  };
}

const R1 = rappel(1, 1, "10.00", "2026-10-01T10:00:00");
const R2 = rappel(2, 2, "20.00", "2026-11-02T10:00:00");
const R3 = rappel(3, 3, "15.00", "2026-11-20T10:00:00");

beforeEach(() => {
  auth.currentUser = { role: "Comptable", username: "c", userId: "1" };
  featureFlags.setSmtpConfigured(true);
  api.getInvoice.mockResolvedValue(invoice());
  api.listReminderHistory.mockResolvedValue([R2, R1]);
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

const fees = async (r: { findByTestId: (id: string) => Promise<HTMLElement> }) =>
  (await r.findByTestId("invoice-reminder-fees")).textContent ?? "";

describe("fiche facture — la ligne des frais de rappel (D31, D34)", () => {
  it("deux niveaux : le montant du serveur, le détail par niveau avec sa date, le total réclamé", async () => {
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    expect(r.getByTestId("invoice-reminder-fees-label").textContent).toContain(
      "Frais de rappel non encaissés",
    );
    await waitFor(() =>
      expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain(
        "niveau 1 : 10.00 (01.10.2026), niveau 2 : 20.00 (02.11.2026)",
      ),
    );
    expect(r.getByTestId("invoice-total-claimed").textContent).toContain("130.00");
  });

  it("une part encaissée : « déjà encaissé », jamais « dont » (mutation : détail limité au dernier rappel)", async () => {
    api.getInvoice.mockResolvedValue(invoice({ unpaidReminderFees: "20.00" }));
    const r = render(Page);
    expect(await fees(r)).toContain("20.00");
    await waitFor(() => {
      const d = r.getByTestId("invoice-reminder-fees-detail").textContent ?? "";
      expect(d).toContain("niveau 1 : 10.00");
      expect(d).toContain("niveau 2 : 20.00");
      expect(d).toContain("déjà encaissé : 10.00");
    });
  });

  it("facture payée (reste dû 0.00) avec des frais : « réclamés, non payés », détail, aucun total (D34 ; mutations : condition retirée, libellé gardé)", async () => {
    api.getInvoice.mockResolvedValue(
      invoice({ paidAt: "2026-11-25T00:00:00", amountSettled: "100.00", amountDue: "0.00", unpaidReminderFees: "20.00" }),
    );
    const r = render(Page);
    expect(await fees(r)).toContain("20.00");
    expect(r.getByTestId("invoice-reminder-fees-label").textContent).toContain(
      "Frais de rappel réclamés, non payés",
    );
    await waitFor(() =>
      expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain(
        "déjà encaissé : 10.00",
      ),
    );
    expect(r.queryByTestId("invoice-total-claimed")).toBeNull();
  });

  it("historique en échec : le montant et le total seuls", async () => {
    api.listReminderHistory.mockRejectedValue(new Error("réseau"));
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    expect(r.getByTestId("invoice-total-claimed").textContent).toContain("130.00");
    expect(r.queryByTestId("invoice-reminder-fees-detail")).toBeNull();
  });

  it("aucun frais (0.00 ou champ absent) : aucune ligne", async () => {
    api.getInvoice.mockResolvedValue(invoice({ unpaidReminderFees: "0.00" }));
    const r = render(Page);
    await r.findByTestId("settle-open");
    expect(r.queryByTestId("invoice-reminder-fees-row")).toBeNull();
    cleanup();
    api.getInvoice.mockResolvedValue(gestureInvoice());
    const s = render(Page);
    await s.findByTestId("settle-open");
    expect(s.queryByTestId("invoice-reminder-fees-row")).toBeNull();
  });
});

/**
 * Chaque geste de la fiche, joué jusqu'au succès. Avant le geste, `X` vaut 30.00 (niveaux 1
 * et 2) ; le serveur rend ensuite au détail `X` = 45.00 et un niveau 3 à 15.00 (un rappel
 * envoyé ailleurs, qui ne monte pas la version). La réponse du geste n'a pas le champ.
 */
const monterPage = () => render(Page);
type R = ReturnType<typeof monterPage>;

type Geste = {
  nom: string;
  role?: "Admin" | "Comptable";
  arm: () => void;
  play: (r: R) => Promise<void>;
};

const apres = invoice({ unpaidReminderFees: "45.00", version: 4 });

const GESTES: Geste[] = [
  {
    nom: "règlement partiel",
    arm: () =>
      api.settleInvoice.mockResolvedValue({
        invoice: gestureInvoice({ version: 4, amountSettled: "0.00" }),
        fullySettled: false,
      }),
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("settle-open"));
      await fireEvent.change(await r.findByTestId("settle-type"), {
        target: { value: "internal_account" },
      });
      await choisirCompte();
      await fireEvent.click(r.getByTestId("settle-confirm"));
      await waitFor(() => expect(api.settleInvoice).toHaveBeenCalled());
    },
  },
  {
    nom: "annulation d'un règlement",
    arm: () => {
      api.listInvoiceSettlements.mockResolvedValueOnce([
        {
          id: 7,
          journalEntryId: 11,
          amount: "10.00",
          settledOn: "2026-03-05",
          settlementType: "internal_account",
          writeOffNature: null,
          cancellable: true,
          cancelBlockedBy: null,
          cancelBlockedLabel: null,
          cancelBlockedDocumentId: null,
        },
      ]);
      api.cancelInvoiceSettlement.mockResolvedValue({
        invoice: gestureInvoice({ version: 4 }),
        reversalJournalEntryId: 12,
      });
    },
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("invoice-settlement-cancel"));
      await fireEvent.click(r.getByTestId("invoice-settlement-cancel-confirm"));
      await waitFor(() => expect(api.cancelInvoiceSettlement).toHaveBeenCalled());
    },
  },
  {
    nom: "solde du reste",
    arm: () =>
      api.writeOffInvoice.mockResolvedValue({
        invoice: gestureInvoice({ version: 4, amountDue: "100.00" }),
        journalEntryId: 50,
        amount: "100.00",
      }),
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("write-off-open"));
      await fireEvent.click(await r.findByTestId("write-off-nature-discount"));
      await fireEvent.click(r.getByTestId("write-off-confirm"));
      await waitFor(() => expect(api.writeOffInvoice).toHaveBeenCalled());
    },
  },
  {
    nom: "réaffectation du compte analytique",
    arm: () =>
      api.reassignInvoiceProject.mockResolvedValue({
        invoice: gestureInvoice({ projectId: 12, version: 4 }),
        journalEntryIds: [9],
      }),
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("invoice-reassign-project-button"));
      await fireEvent.change(await r.findByTestId("project-reassign-select-5"), {
        target: { value: "12" },
      });
      await fireEvent.click(r.getByTestId("project-reassign-save"));
      await waitFor(() => expect(api.reassignInvoiceProject).toHaveBeenCalled());
    },
  },
  {
    nom: "suspension des rappels",
    arm: () =>
      api.pauseDunning.mockResolvedValue({
        invoiceId: 5,
        dunningPausedAt: "2026-11-25T10:00:00",
        dunningPausedNote: null,
        version: 4,
      }),
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("dunning-pause-button"));
      await fireEvent.click(await r.findByTestId("dunning-pause-confirm"));
      await waitFor(() => expect(api.pauseDunning).toHaveBeenCalled());
    },
  },
  {
    nom: "reprise des rappels",
    arm: () => {
      api.getInvoice.mockResolvedValueOnce(invoice({ dunningPausedAt: "2026-11-01T10:00:00" }));
      api.resumeDunning.mockResolvedValue({
        invoiceId: 5,
        dunningPausedAt: null,
        dunningPausedNote: null,
        version: 4,
      });
    },
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("dunning-resume-button"));
      await waitFor(() => expect(api.resumeDunning).toHaveBeenCalled());
    },
  },
  {
    nom: "envoi de la facture par e-mail",
    arm: () => {
      api.getInvoiceEmailPreview.mockResolvedValue({
        to: "client@example.invalid",
        language: "fr-CH",
        subject: "Facture",
        body: "Bonjour",
      });
      api.sendInvoiceEmail.mockResolvedValue(gestureInvoice({ version: 4, emailedAt: "2026-11-25T10:00:00" }));
    },
    play: async (r) => {
      await fireEvent.click(await r.findByTestId("send-email-button"));
      await fireEvent.click(await r.findByTestId("send-email-confirm"));
      await waitFor(() => expect(api.sendInvoiceEmail).toHaveBeenCalled());
    },
  },
  {
    nom: "annulation d'un rappel",
    role: "Admin",
    arm: () => api.cancelReminder.mockResolvedValue({ ...R2, cancelledAt: "2026-11-25T10:00:00" }),
    play: async (r) => {
      const boutons = await r.findAllByTestId("reminder-history-cancel");
      await fireEvent.click(boutons[0]);
      await fireEvent.click(await r.findByTestId("reminder-cancel-confirm"));
      await waitFor(() => expect(api.cancelReminder).toHaveBeenCalled());
    },
  },
];

describe("fiche facture — D35 : la facture et l'historique relus après chaque geste réussi", () => {
  for (const g of GESTES) {
    it(`${g.nom} : la ligne des frais suit le détail relu (mutation : relecture retirée)`, async () => {
      if (g.role) auth.currentUser = { role: g.role, username: "a", userId: "1" };
      g.arm();
      const r = render(Page);
      expect(await fees(r)).toContain("30.00");
      // Le serveur, relu après le geste : X = 45.00, un niveau 3 à 15.00.
      api.getInvoice.mockResolvedValue(apres);
      api.listReminderHistory.mockResolvedValue([R3, R2, R1]);
      await g.play(r);
      await waitFor(() => expect(r.getByTestId("invoice-reminder-fees").textContent).toContain("45.00"));
      await waitFor(() =>
        expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain(
          "niveau 3 : 15.00 (20.11.2026)",
        ),
      );
      expect(r.getByTestId("invoice-reminder-fees-detail").textContent).not.toContain(
        "déjà encaissé",
      );
      expect(notify.notifyError).not.toHaveBeenCalled();
    });
  }

  // Assemblage de la 0.32.0 : `sale*` ne se calcule qu'à la lecture d'une facture (Story 86-4a).
  // Les quatre premiers gestes sont ceux dont la réponse remplace la facture affichée.
  it.each(GESTES.slice(0, 4))(
    "$nom, relecture en échec : l'avoir garde son avis de méthode TVA (mutation : garderLaVente retirée)",
    async (g) => {
      const vente = { saleForm: "tdfn", saleHasActivityCode: true, saleVatIncluded: true } as const;
      api.getInvoice.mockResolvedValue(invoice(vente));
      g.arm();
      const r = render(Page);
      expect(await fees(r)).toContain("30.00");
      api.getInvoice.mockRejectedValue(new Error("réseau"));
      await g.play(r);
      await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalled());
      await fireEvent.click(await r.findByTestId("invoice-credit-note-button"));
      expect(await r.findByTestId("vat-method-notice-credit-note")).toBeTruthy();
    },
  );

  it("relecture de la facture en échec : la réponse du geste reste, aucun échec annoncé, pas de détail périmé (L-P8-1)", async () => {
    api.pauseDunning.mockResolvedValue({
      invoiceId: 5,
      dunningPausedAt: "2026-11-25T10:00:00",
      dunningPausedNote: null,
      version: 4,
    });
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    api.getInvoice.mockRejectedValue(new Error("réseau"));
    api.listReminderHistory.mockResolvedValue([R3, R2, R1]);
    await fireEvent.click(await r.findByTestId("dunning-pause-button"));
    await fireEvent.click(await r.findByTestId("dunning-pause-confirm"));
    await waitFor(() => expect(api.pauseDunning).toHaveBeenCalled());
    await waitFor(() => expect(r.queryByTestId("invoice-reminder-fees-detail")).toBeNull());
    // X d'avant le geste, sans un « déjà encaissé : 15.00 » tiré d'un historique plus neuf.
    expect(r.getByTestId("invoice-reminder-fees").textContent).toContain("30.00");
    expect(notify.notifyError).not.toHaveBeenCalled();
  });

  it("409 d'un règlement : la ligne porte le niveau et la date du nouvel historique (mutation : historique non relu dans `rereadAfterSettle`)", async () => {
    api.settleInvoice.mockRejectedValue({ code: "OPTIMISTIC_LOCK_CONFLICT", message: "conflit", status: 409 });
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    api.getInvoice.mockResolvedValue(apres);
    api.listReminderHistory.mockResolvedValue([R3, R2, R1]);
    await GESTES[0].play(r);
    await waitFor(() =>
      expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain(
        "niveau 3 : 15.00 (20.11.2026)",
      ),
    );
  });

  it("409 d'un solde : la ligne porte le niveau et la date du nouvel historique (mutation : historique non relu dans `reloadInvoiceAndSettlements`)", async () => {
    api.writeOffInvoice.mockRejectedValue({ code: "OPTIMISTIC_LOCK_CONFLICT", message: "conflit", status: 409 });
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    api.getInvoice.mockResolvedValue(apres);
    api.listReminderHistory.mockResolvedValue([R3, R2, R1]);
    await GESTES[2].play(r);
    await waitFor(() =>
      expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain(
        "niveau 3 : 15.00 (20.11.2026)",
      ),
    );
  });

  it("règlement de 110.00 sur 100.00 de reste dû : la fiche montre aussitôt la ligne D34, sans total (D34)", async () => {
    api.settleInvoice.mockResolvedValue({
      invoice: gestureInvoice({ version: 4, paidAt: "2026-11-25T00:00:00", amountSettled: "100.00", amountDue: "0.00" }),
      fullySettled: true,
    });
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    api.getInvoice.mockResolvedValue(
      invoice({ version: 4, paidAt: "2026-11-25T00:00:00", amountSettled: "100.00", amountDue: "0.00", unpaidReminderFees: "20.00" }),
    );
    await GESTES[0].play(r);
    await waitFor(() =>
      expect(r.getByTestId("invoice-reminder-fees-label").textContent).toContain(
        "réclamés, non payés",
      ),
    );
    expect(r.getByTestId("invoice-reminder-fees").textContent).toContain("20.00");
    expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain("déjà encaissé : 10.00");
    expect(r.queryByTestId("invoice-total-claimed")).toBeNull();
  });

  it("la borne du dialogue de règlement suit le détail relu (reste dû + frais)", async () => {
    api.settleInvoice.mockResolvedValue({
      invoice: gestureInvoice({ version: 4, amountSettled: "40.00", amountDue: "60.00" }),
      fullySettled: false,
    });
    const r = render(Page);
    expect(await fees(r)).toContain("30.00");
    api.getInvoice.mockResolvedValue(
      invoice({ version: 4, amountSettled: "40.00", amountDue: "60.00", unpaidReminderFees: "30.00" }),
    );
    await GESTES[0].play(r);
    await waitFor(() => expect(r.getByTestId("invoice-total-claimed").textContent).toContain("90.00"));
    await fireEvent.click(await r.findByTestId("settle-open"));
    const input = () => document.getElementById("settle-amount") as HTMLInputElement;
    const TROP = "Le montant dépasse ce qui reste dû sur cette facture";
    api.settleInvoice.mockClear();
    await fireEvent.input(input(), { target: { value: "90.01" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    expect(await r.findByText(TROP)).toBeTruthy();
    // 90.00 passe la borne : le refus suivant est celui du compte bancaire, jugé après le montant.
    await fireEvent.input(input(), { target: { value: "90.00" } });
    await fireEvent.click(r.getByTestId("settle-confirm"));
    expect(await r.findByText("Choisissez un compte bancaire")).toBeTruthy();
    expect(r.queryByText(TROP)).toBeNull();
    expect(api.settleInvoice).not.toHaveBeenCalled();
  });
});

/**
 * L-3 — les sites de relecture que la mutation « relecture retirée de `rereadAfterGesture` »
 * ne touche pas, ou que `GESTES` ne joue pas : chacun a son cas, avec sa mutation.
 */
describe("fiche facture — D35 : les autres sites de relecture", () => {
  const apresRelecture = async (r: R) => {
    expect(await fees(r)).toContain("30.00");
    api.getInvoice.mockResolvedValue(apres);
    api.listReminderHistory.mockResolvedValue([R3, R2, R1]);
  };
  const detailRelu = (r: R) =>
    waitFor(() => {
      expect(r.getByTestId("invoice-reminder-fees").textContent).toContain("45.00");
      expect(r.getByTestId("invoice-reminder-fees-detail").textContent).toContain(
        "niveau 3 : 15.00 (20.11.2026)",
      );
    });
  const reglement = (blocage: object) => ({
    id: 7,
    journalEntryId: 11,
    amount: "10.00",
    settledOn: "2026-03-05",
    settlementType: "internal_account",
    writeOffNature: null,
    cancellable: true,
    cancelBlockedBy: null,
    cancelBlockedLabel: null,
    cancelBlockedDocumentId: null,
    ...blocage,
  });

  it("refus d'annuler un règlement : la fiche se relit, facture et historique (mutation : relecture retirée du refus)", async () => {
    api.listInvoiceSettlements.mockResolvedValue([reglement({})]);
    api.cancelInvoiceSettlement.mockRejectedValue({ code: "PERIOD_LOCKED", message: "refus", status: 422 });
    const r = render(Page);
    await apresRelecture(r);
    await fireEvent.click(await r.findByTestId("invoice-settlement-cancel"));
    await fireEvent.click(r.getByTestId("invoice-settlement-cancel-confirm"));
    await waitFor(() => expect(api.cancelInvoiceSettlement).toHaveBeenCalled());
    await detailRelu(r);
  });

  it("conflit 409 d'une suspension : la fiche se relit, facture et historique (mutation : relecture retirée de `handleToggleError`)", async () => {
    api.pauseDunning.mockRejectedValue({ code: "OPTIMISTIC_LOCK_CONFLICT", message: "conflit", status: 409 });
    const r = render(Page);
    await apresRelecture(r);
    await GESTES[4].play(r);
    await detailRelu(r);
  });

  it("refigeage du PDF : la fiche se relit, facture et historique (mutation : relecture retirée de `confirmRefreeze`)", async () => {
    auth.currentUser = { role: "Admin", username: "a", userId: "1" };
    api.getBlob.mockRejectedValue({ code: "INVOICE_PDF_GONE", message: "manque", status: 410 });
    api.refreezeInvoicePdf.mockResolvedValue(gestureInvoice({ version: 4 }));
    const r = render(Page);
    await apresRelecture(r);
    await fireEvent.click(await r.findByTestId("invoice-download-pdf"));
    await fireEvent.click(await r.findByTestId("invoice-pdf-refreeze-button"));
    await fireEvent.click(await r.findByTestId("invoice-pdf-refreeze-confirm"));
    await waitFor(() => expect(api.refreezeInvoicePdf).toHaveBeenCalled());
    await detailRelu(r);
  });

  it("rapprochement annulé : la fiche se relit, facture et historique (mutation : relecture retirée de `afterReconciliationCancelled`)", async () => {
    api.listInvoiceSettlements.mockResolvedValue([
      reglement({
        cancellable: false,
        cancelBlockedBy: "MATCHED_BANK_TRANSACTION",
        cancelBlockedDocumentId: 33,
      }),
    ]);
    const r = render(Page);
    await apresRelecture(r);
    await fireEvent.click(await r.findByTestId("invoice-settlement-cancel-reconciliation"));
    await fireEvent.click(await r.findByTestId("stub-reconciliation-success"));
    await detailRelu(r);
  });
});

describe("fiche facture — annuler un rappel (D30)", () => {
  it("Comptable : aucun bouton d'annulation", async () => {
    const r = render(Page);
    await r.findByTestId("reminder-history");
    await waitFor(() => expect(r.getAllByTestId("reminder-history-row").length).toBe(2));
    expect(r.queryByTestId("reminder-history-cancel")).toBeNull();
  });

  it("Administrateur : la confirmation nomme le niveau et la date, puis l'annulation part sans rien d'autre", async () => {
    auth.currentUser = { role: "Admin", username: "a", userId: "1" };
    api.cancelReminder.mockResolvedValue({ ...R2, cancelledAt: "2026-11-25T10:00:00" });
    const r = render(Page);
    const boutons = await r.findAllByTestId("reminder-history-cancel");
    await fireEvent.click(boutons[0]);
    const quoi = await r.findByTestId("reminder-cancel-what");
    expect(quoi.textContent).toContain("niveau 2");
    expect(quoi.textContent).toContain("02.11.2026");
    expect(api.cancelReminder).not.toHaveBeenCalled();
    await fireEvent.click(r.getByTestId("reminder-cancel-confirm"));
    await waitFor(() => expect(api.cancelReminder).toHaveBeenCalledWith(5, 2));
    await waitFor(() => expect(r.queryByTestId("reminder-cancel-dialog")).toBeNull());
  });

  it("refus REMINDER_FEE_COLLECTED : le message du serveur dans la confirmation, ouverte", async () => {
    auth.currentUser = { role: "Admin", username: "a", userId: "1" };
    const message =
      "Des frais de rappel de cette facture sont encaissés : annulez d'abord l'encaissement, puis le rappel.";
    api.cancelReminder.mockRejectedValue({ code: "REMINDER_FEE_COLLECTED", message, status: 409 });
    const r = render(Page);
    const boutons = await r.findAllByTestId("reminder-history-cancel");
    await fireEvent.click(boutons[0]);
    await fireEvent.click(await r.findByTestId("reminder-cancel-confirm"));
    expect((await r.findByTestId("reminder-cancel-error")).textContent).toContain(message);
    expect(r.getByTestId("reminder-cancel-dialog")).toBeTruthy();
    // AC5 : sans règlement à frais, le message seul s'affiche, sans bloc.
    expect(r.queryByTestId("reminder-cancel-collected-by")).toBeNull();
  });

  describe("Story 111-8 (#1826) : le refus nomme les règlements qui ont encaissé les frais", () => {
    const reglementFrais = (id: number, settledOn: string, feeAmount: string) => ({
      id,
      journalEntryId: 10 + id,
      amount: "50.0000",
      settledOn,
      settlementType: "internal_account",
      writeOffNature: null,
      cancellable: true,
      cancelBlockedBy: null,
      cancelBlockedLabel: null,
      cancelBlockedDocumentId: null,
      feeAmount,
    });
    const chargee = async () =>
      waitFor(() => expect(api.listInvoiceSettlements).toHaveBeenCalled());
    const refuser = async (r: R) => {
      api.cancelReminder.mockRejectedValue({
        code: "REMINDER_FEE_COLLECTED",
        message: "Des frais sont encaissés.",
        status: 409,
      });
      const boutons = await r.findAllByTestId("reminder-history-cancel");
      await fireEvent.click(boutons[0]);
      await fireEvent.click(await r.findByTestId("reminder-cancel-confirm"));
      await r.findByTestId("reminder-cancel-error");
    };

    it("deux règlements à frais : deux lignes (date et frais), le règlement sans frais n'est pas nommé (mutations : filtre inversé ou `>= 0`)", async () => {
      auth.currentUser = { role: "Admin", username: "a", userId: "1" };
      api.listInvoiceSettlements.mockResolvedValue([
        reglementFrais(7, "2026-03-05", "20.00"),
        reglementFrais(8, "2026-03-06", "0.00"),
        reglementFrais(9, "2026-03-07", "5.50"),
      ]);
      const r = render(Page);
      await chargee();
      await refuser(r);
      const lignes = await r.findAllByTestId("reminder-cancel-collected-row");
      expect(lignes).toHaveLength(2);
      expect(lignes[0].textContent).toContain("05.03.2026");
      expect(lignes[0].textContent).toContain("20.00");
      expect(lignes[1].textContent).toContain("07.03.2026");
      expect(lignes[1].textContent).toContain("5.50");
      expect(r.getByTestId("reminder-cancel-collected-by").textContent).not.toContain("06.03.2026");
      expect(r.getByTestId("reminder-cancel-dialog")).toBeTruthy();
    });

    it("aucun règlement à frais : pas de bloc, le message seul (AC5)", async () => {
      auth.currentUser = { role: "Admin", username: "a", userId: "1" };
      api.listInvoiceSettlements.mockResolvedValue([reglementFrais(7, "2026-03-05", "0.00")]);
      const r = render(Page);
      await chargee();
      await refuser(r);
      expect(r.queryByTestId("reminder-cancel-collected-by")).toBeNull();
      expect(r.getByTestId("reminder-cancel-error").textContent).toContain("Des frais");
    });

    it("liste en cours de relecture : pas de bloc, même si l'ancienne liste porte des frais (mutation : `settlementsLoaded` ignoré)", async () => {
      auth.currentUser = { role: "Admin", username: "a", userId: "1" };
      api.listInvoiceSettlements.mockResolvedValueOnce([reglementFrais(7, "2026-03-05", "20.00")]);
      api.cancelInvoiceSettlement.mockResolvedValue({
        invoice: invoice(),
        reversalJournalEntryId: 12,
      });
      const r = render(Page);
      await chargee();
      // L'annulation d'un règlement réussit ; la relecture de la liste reste en suspens :
      // `settlementsLoaded` est faux, l'ancienne liste (avec frais) est encore en mémoire.
      api.listInvoiceSettlements.mockReturnValue(new Promise(() => {}));
      await fireEvent.click(await r.findByTestId("invoice-settlement-cancel"));
      await fireEvent.click(r.getByTestId("invoice-settlement-cancel-confirm"));
      await waitFor(() => expect(api.listInvoiceSettlements).toHaveBeenCalledTimes(2));
      await refuser(r);
      expect(r.queryByTestId("reminder-cancel-collected-by")).toBeNull();
    });

    it("un autre refus (403) avec des règlements à frais chargés : pas de bloc (mutation : code `REMINDER_FEE_COLLECTED` retiré de la condition)", async () => {
      auth.currentUser = { role: "Admin", username: "a", userId: "1" };
      api.listInvoiceSettlements.mockResolvedValue([reglementFrais(7, "2026-03-05", "20.00")]);
      const r = render(Page);
      await chargee();
      api.cancelReminder.mockRejectedValue({ code: "FORBIDDEN", message: "Interdit.", status: 403 });
      const boutons = await r.findAllByTestId("reminder-history-cancel");
      await fireEvent.click(boutons[0]);
      await fireEvent.click(await r.findByTestId("reminder-cancel-confirm"));
      expect((await r.findByTestId("reminder-cancel-error")).textContent).toContain("Interdit.");
      expect(r.queryByTestId("reminder-cancel-collected-by")).toBeNull();
    });

    it("liste non chargée (échec de lecture) : pas de bloc, le message seul (AC5)", async () => {
      auth.currentUser = { role: "Admin", username: "a", userId: "1" };
      api.listInvoiceSettlements.mockRejectedValue(new Error("réseau"));
      const r = render(Page);
      await chargee();
      await refuser(r);
      expect(r.queryByTestId("reminder-cancel-collected-by")).toBeNull();
      expect(r.getByTestId("reminder-cancel-error").textContent).toContain("Des frais");
    });
  });
});

// Story 87-6c (AC-4, AC-8) — le dé-rapprochement fait depuis la fiche client : l'avertissement du différé
// remis s'affiche au bandeau de la fiche ; un groupe y pose son total et liste ses pièces dessous.
describe("fiche facture — l'avertissement d'un dé-rapprochement (Story 87-6c)", () => {
  const remis = (tax: string) => ({
    code: "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
    details: { tax, year: 2028, period: 1, side: "sale" },
  });
  const rapproche = {
    id: 7, journalEntryId: 11, amount: "10.00", settledOn: "2026-03-05", settlementType: "bank_transfer",
    writeOffNature: null, cancellable: false, cancelBlockedBy: "MATCHED_BANK_TRANSACTION",
    cancelBlockedLabel: null, cancelBlockedDocumentId: 33,
  };
  const resultat = (extra: Record<string, unknown>) => ({
    bankTransaction: { id: 33, status: "pending", matchedEntryId: null },
    reversalJournalEntryId: 12, invoiceId: null, supplierInvoiceId: null, cancelledInvoices: [], ...extra,
  });
  afterEach(() => poserResultatDuStub(undefined));

  async function derapprocher(r: { findByTestId: (id: string) => Promise<HTMLElement> }) {
    await fireEvent.click(await r.findByTestId("invoice-settlement-cancel-reconciliation"));
    await fireEvent.click(await r.findByTestId("stub-reconciliation-success"));
  }

  it("unitaire : l'avertissement au bandeau (mutation : `afterReconciliationCancelled` ignore le résultat)", async () => {
    api.listInvoiceSettlements.mockResolvedValue([rapproche]);
    poserResultatDuStub(resultat({ kind: "invoice_settlement", invoiceId: 5, warnings: [remis("40.50")] }));
    const r = render(Page);
    await derapprocher(r);
    const avis = await r.findByTestId("invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION");
    expect(avis.textContent).toMatch(/^Cette opération porte 40\.50 de TVA/);
    expect(r.queryByTestId("reconciliation-cancel-warning-pieces")).toBeNull();
  });

  it("groupe : le total au bandeau, les pièces dessous ; rien de retenu pour une autre fiche", async () => {
    api.listInvoiceSettlements.mockResolvedValue([rapproche]);
    const pieces = [
      { kind: "invoice", id: 5, number: "F-2026-005" },
      { kind: "invoice", id: 9, number: "F-2026-009" },
    ];
    poserResultatDuStub(
      resultat({ kind: "grouped_settlement", cancelledInvoices: pieces, warnings: [remis("121.50")] }),
    );
    const r = render(Page);
    await derapprocher(r);
    expect(
      (await r.findByTestId("invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION")).textContent,
    ).toMatch(/^Cette opération porte 121\.50/);
    expect(r.getAllByTestId("reconciliation-cancel-warning-piece").map((a) => a.getAttribute("href"))).toEqual([
      "/invoices/5",
      "/invoices/9",
    ]);
    expect(prendre(clePiece("invoice", 9))).toEqual([]);
  });

  it("groupe de factures fournisseur : le côté nommé, même règle qu'à l'import (mutation : `piece` non transmis)", async () => {
    api.listInvoiceSettlements.mockResolvedValue([rapproche]);
    poserResultatDuStub(
      resultat({
        kind: "grouped_settlement",
        cancelledInvoices: [{ kind: "supplier_invoice", id: 3, number: "FF-2026-003" }],
        warnings: [remis("81.00")],
      }),
    );
    const r = render(Page);
    await derapprocher(r);
    expect(
      (await r.findByTestId("invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION")).textContent,
    ).toMatch(/^Impôt sur les acquisitions — Cette opération porte 81\.00/);
  });

  it("sans avertissement : aucun bandeau", async () => {
    api.listInvoiceSettlements.mockResolvedValue([rapproche]);
    poserResultatDuStub(resultat({ kind: "invoice_settlement", invoiceId: 5, warnings: [] }));
    const r = render(Page);
    await derapprocher(r);
    await waitFor(() => expect(api.listInvoiceSettlements).toHaveBeenCalledTimes(2));
    expect(r.queryByTestId("invoice-warnings")).toBeNull();
  });
});

// #2203 — le dialogue de règlement lit le libellé du compte des frais dans la liste
// COMPLÈTE de la page (archivés compris) : un compte des frais archivé s'y lit
// « numéro nom (archivé) », jamais « #id ». Les comptes bancaires proposés, eux, se
// calculent toujours sur la liste des comptes actifs (`settleAccounts`).
describe("fiche facture — compte des frais archivé au règlement (#2203)", () => {
  const ACTIF = { id: 1, number: "1000", name: "Caisse", accountType: "Asset", active: true, postable: true, role: null };
  const FRAIS_ARCHIVE = { id: 77, number: "3800", name: "Frais de rappel", accountType: "Revenue", active: false, postable: true, role: null };
  const DEBITEURS_ARCHIVE = { id: 55, number: "1101", name: "Débiteurs anciens", accountType: "Asset", active: false, postable: true, role: "Receivable" };
  const BANQUE = {
    id: 3,
    bankName: "Banque liée",
    description: null,
    iban: "CH9300762011623852957",
    qrIban: null,
    isPrimary: true,
    journalAccountId: 55,
    version: 1,
    archived: false,
  };
  const comptes = vi.mocked(fetchAccounts);
  const banques = vi.mocked(listBankAccounts);
  let comptesAvant: ReturnType<typeof comptes.getMockImplementation>;
  let banquesAvant: ReturnType<typeof banques.getMockImplementation>;
  beforeEach(() => {
    // Implémentations propres à ce bloc, rendues ensuite : le mock de module sert les
    // autres tests du fichier (liste des banques vide).
    comptesAvant = comptes.getMockImplementation();
    banquesAvant = banques.getMockImplementation();
    comptes.mockImplementation((async (all?: boolean) =>
      all ? [ACTIF, FRAIS_ARCHIVE, DEBITEURS_ARCHIVE] : [ACTIF]) as never);
    banques.mockImplementation((async () => [BANQUE]) as never);
  });
  afterEach(() => {
    if (comptesAvant) comptes.mockImplementation(comptesAvant);
    if (banquesAvant) banques.mockImplementation(banquesAvant);
  });

  async function ouvrirAvecFrais() {
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("settle-open"));
    const input = document.getElementById("settle-amount") as HTMLInputElement;
    await fireEvent.input(input, { target: { value: "110.00" } });
    return r;
  }

  it("la part des frais nomme le compte archivé, marqué, jamais « #77 » (mutation : câblage `labelAccounts` retiré)", async () => {
    const r = await ouvrirAvecFrais();
    await waitFor(() => {
      const part = r.getByTestId("settle-fee-part").textContent ?? "";
      expect(part).toContain("3800 Frais de rappel");
      expect(part).toContain("(archivé)");
      expect(part).not.toContain("#77");
    });
  });

  it("le compte bancaire lié à un compte débiteurs archivé reste proposé (mutation : liste complète passée à `accounts`)", async () => {
    const r = await ouvrirAvecFrais();
    await waitFor(() => {
      const options = Array.from(
        (r.getByTestId("settle-bank") as HTMLSelectElement).options,
      ).map((o) => o.value);
      expect(options).toContain("3");
    });
  });
});
