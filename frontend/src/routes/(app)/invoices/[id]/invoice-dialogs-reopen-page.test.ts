/**
 * La fiche facture — les quatre dialogues (Valider, Supprimer, Dévalider, Refiger le
 * document) ne montrent plus l'ancien refus à la réouverture — Story 101-4 (#1990).
 *
 * L'erreur d'un dialogue s'efface à l'**ouverture** (l'ouvreur), non à la fermeture :
 * *Annuler* et les refus qui ferment ne passent pas par `onOpenChange`.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Les tests d'Échap sont de
 * NON-RÉGRESSION (déjà couverts par `onOpenChange`), sans mutation attribuée.
 * Patron : `invoice-validate-page.test.ts` — mocks hoistés AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type { InvoiceResponse } from "$lib/features/invoices/invoices.types";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
vi.mock("$app/state", () => ({
  page: { params: { id: "5" }, url: new URL("http://localhost/invoices/5") },
}));
vi.mock("$lib/shared/utils/i18n.svelte", () => ({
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

const pauseMock = vi.fn();
const cancelReminderMock = vi.fn();
const cancelSettlementMock = vi.fn();
const listes = vi.hoisted(() => ({ rappels: [] as unknown[], reglements: [] as unknown[] }));
const getInvoiceMock = vi.fn();
const validateMock = vi.fn();
const deleteMock = vi.fn();
const unvalidateMock = vi.fn();
const refreezeMock = vi.fn();
vi.mock("$lib/features/invoices/invoices.api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("$lib/features/invoices/invoices.api")>()),
  getInvoice: (id: number) => getInvoiceMock(id),
  validateInvoice: (id: number) => validateMock(id),
  deleteInvoice: (id: number) => deleteMock(id),
  unvalidateInvoice: (id: number, v: number) => unvalidateMock(id, v),
  refreezeInvoicePdf: (id: number) => refreezeMock(id),
  listInvoiceSettlements: async () => listes.reglements,
  cancelInvoiceSettlement: (id: number, sid: number) => cancelSettlementMock(id, sid),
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
  listReminderHistory: async () => listes.rappels,
  cancelReminder: (id: number, rid: number) => cancelReminderMock(id, rid),
  pauseDunning: (id: number, req: unknown) => pauseMock(id, req),
  resumeDunning: vi.fn(),
}));
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: vi.fn(async () => []),
}));
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: vi.fn(),
}));

import Page from "./+page.svelte";

function invoice(status: "draft" | "validated"): InvoiceResponse {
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
    totalTtc: "100.00",
    vatBreakdown: [],
    roundingAmount: "0",
    roundingIsPreview: false,
    journalEntryId: status === "draft" ? null : 9,
    paidAt: null,
    emailedAt: null,
    emailedTo: null,
    projectId: null,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: status === "draft" ? null : "2026-03-02T10:00:00.000",
    pdfLanguage: null,
    isOverdue: false,
    amountSettled: "0.00",
    amountDue: "100.00",
    version: 3,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-05T00:00:00",
    lines: [],
  } as unknown as InvoiceResponse;
}

const REFUS = "Refus d'avant la correction de la cause";
const gone = {
  code: "INVOICE_PDF_GONE",
  message: "Le fichier abc123.pdf manque dans le répertoire des documents.",
  status: 410,
};

/** Le sous-ensemble de `render` utilisé ici (le type complet ne se laisse pas passer en paramètre). */
interface Rendered {
  findByTestId: (id: string) => Promise<HTMLElement>;
  getByTestId: (id: string) => HTMLElement;
  queryByTestId: (id: string) => HTMLElement | null;
}
interface Dialogue {
  nom: string;
  role: "Admin" | "Comptable";
  statut: "draft" | "validated";
  mock: ReturnType<typeof vi.fn>;
  /** Amène la page à l'état où l'ouvreur existe. */
  prepare: (r: Rendered) => Promise<void>;
  ouvreur: string;
  confirm: string;
  cancel: string;
  erreur: string;
}

const dialogues: Dialogue[] = [
  {
    nom: "Supprimer",
    role: "Admin",
    statut: "draft",
    mock: deleteMock,
    prepare: async () => {},
    ouvreur: "invoice-delete-button",
    confirm: "invoice-delete-confirm",
    cancel: "invoice-delete-cancel",
    erreur: "invoice-delete-error",
  },
  {
    nom: "Dévalider",
    role: "Comptable",
    statut: "validated",
    mock: unvalidateMock,
    prepare: async () => {},
    ouvreur: "invoice-unvalidate-button",
    confirm: "invoice-unvalidate-confirm",
    cancel: "invoice-unvalidate-cancel",
    erreur: "invoice-unvalidate-error",
  },
  {
    nom: "Refiger le document",
    role: "Admin",
    statut: "validated",
    mock: refreezeMock,
    // `pdfGone` ne passe à vrai que sur le clic du téléchargement refusé en 410.
    prepare: async (r) => {
      getBlobMock.mockRejectedValue(gone);
      await fireEvent.click(await r.findByTestId("invoice-download-pdf"));
    },
    ouvreur: "invoice-pdf-refreeze-button",
    confirm: "invoice-pdf-refreeze-confirm",
    cancel: "invoice-pdf-refreeze-cancel",
    erreur: "invoice-pdf-refreeze-error",
  },
];

beforeEach(() => {
  auth.currentUser = { role: "Admin", username: "a", userId: "1" };
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  getInvoiceMock.mockReset();
  validateMock.mockReset();
  deleteMock.mockReset();
  unvalidateMock.mockReset();
  refreezeMock.mockReset();
  getBlobMock.mockReset();
  listes.rappels = [];
  listes.reglements = [];
});

async function ouvrir(r: Rendered, d: Dialogue) {
  await fireEvent.click(await r.findByTestId(d.ouvreur));
  await r.findByTestId(d.confirm);
}
async function fermerParCroix(r: Rendered, confirm: string) {
  // Scopée au dialogue qui porte le bouton de confirmation.
  const contenu = r.getByTestId(confirm).closest('[data-slot="dialog-content"]');
  const croix = contenu?.querySelector('[data-slot="dialog-close"]') ?? null;
  expect(croix, "la croix du dialogue existe").not.toBeNull();
  await fireEvent.click(croix as Element);
  await waitFor(() => expect(r.queryByTestId(confirm)).toBeNull());
}
async function fermerParEchap(r: Rendered, confirm: string) {
  await fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
  await waitFor(() => expect(r.queryByTestId(confirm)).toBeNull());
}

for (const d of dialogues) {
  describe(`fiche facture — « ${d.nom} » : l'ancien refus ne reste pas à la réouverture`, () => {
    beforeEach(() => {
      auth.currentUser = { role: d.role, username: "u", userId: "1" };
      getInvoiceMock.mockResolvedValue(invoice(d.statut));
    });

    it("refus, Annuler, réouverture : plus de message ; le refus reste affiché tant que le dialogue est ouvert (mutations : effacement retiré de l'ouvreur ; effacement par un $effect sur l'erreur)", async () => {
      d.mock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
      const r = render(Page);
      await d.prepare(r);
      await ouvrir(r, d);
      await fireEvent.click(r.getByTestId(d.confirm));
      // AC5 : un refus tout juste reçu, dialogue resté ouvert, s'affiche.
      expect((await r.findByTestId(d.erreur)).textContent).toContain(REFUS);
      await fireEvent.click(r.getByTestId(d.cancel));
      await waitFor(() => expect(r.queryByTestId(d.confirm)).toBeNull());
      await ouvrir(r, d);
      expect(r.queryByTestId(d.erreur)).toBeNull();
    });

    it("confirmer, Échap pendant l'envoi, refus reçu dialogue fermé, réouverture : plus de message (mutations : effacement dans Annuler ou à la fermeture seulement, au lieu de l'ouvreur)", async () => {
      let reject: (e: unknown) => void = () => {};
      d.mock.mockReturnValue(new Promise((_, rej) => (reject = rej)));
      const r = render(Page);
      await d.prepare(r);
      await ouvrir(r, d);
      await fireEvent.click(r.getByTestId(d.confirm));
      await waitFor(() => expect(d.mock).toHaveBeenCalledTimes(1));
      await fermerParEchap(r, d.confirm);
      reject({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
      await new Promise((done) => setTimeout(done, 0));
      await ouvrir(r, d);
      expect(r.queryByTestId(d.erreur)).toBeNull();
    });

    it("NON-RÉGRESSION : refus, croix, réouverture : plus de message", async () => {
      d.mock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
      const r = render(Page);
      await d.prepare(r);
      await ouvrir(r, d);
      await fireEvent.click(r.getByTestId(d.confirm));
      await r.findByTestId(d.erreur);
      await fermerParCroix(r, d.confirm);
      await ouvrir(r, d);
      expect(r.queryByTestId(d.erreur)).toBeNull();
    });

    it("NON-RÉGRESSION : refus, Échap, réouverture : plus de message", async () => {
      d.mock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
      const r = render(Page);
      await d.prepare(r);
      await ouvrir(r, d);
      await fireEvent.click(r.getByTestId(d.confirm));
      await r.findByTestId(d.erreur);
      await fermerParEchap(r, d.confirm);
      await ouvrir(r, d);
      expect(r.queryByTestId(d.erreur)).toBeNull();
    });
  });
}

describe("fiche facture — « Valider » : l'ancien refus ne reste pas à la réouverture", () => {
  beforeEach(() => {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    getInvoiceMock.mockResolvedValue(invoice("draft"));
  });
  const d = {
    ouvreur: "invoice-validate-button",
    confirm: "invoice-validate-confirm",
    cancel: "invoice-validate-cancel",
    erreur: "invoice-validate-error",
  };
  async function ouvrirV(r: Rendered) {
    await fireEvent.click(await r.findByTestId(d.ouvreur));
    await r.findByTestId(d.confirm);
  }

  it("refus qui FERME le dialogue (ACCOUNT_NOT_POSTABLE), réouverture : plus de message (mutation : effacement dans Annuler ou à la fermeture seulement)", async () => {
    validateMock.mockRejectedValue({ code: "ACCOUNT_NOT_POSTABLE", status: 400, message: REFUS });
    const r = render(Page);
    await ouvrirV(r);
    await fireEvent.click(r.getByTestId(d.confirm));
    await waitFor(() => expect(validateMock).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(r.queryByTestId(d.confirm)).toBeNull());
    await ouvrirV(r);
    expect(r.queryByTestId(d.erreur)).toBeNull();
  });

  it("refus qui laisse ouvert, affiché, puis Annuler et réouverture : plus de message (mutations : effacement retiré de l'ouvreur ; $effect)", async () => {
    validateMock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
    const r = render(Page);
    await ouvrirV(r);
    await fireEvent.click(r.getByTestId(d.confirm));
    expect((await r.findByTestId(d.erreur)).textContent).toContain(REFUS);
    await fireEvent.click(r.getByTestId(d.cancel));
    await waitFor(() => expect(r.queryByTestId(d.confirm)).toBeNull());
    await ouvrirV(r);
    expect(r.queryByTestId(d.erreur)).toBeNull();
  });

  it("NON-RÉGRESSION : refus, croix, réouverture : plus de message", async () => {
    validateMock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
    const r = render(Page);
    await ouvrirV(r);
    await fireEvent.click(r.getByTestId(d.confirm));
    await r.findByTestId(d.erreur);
    await fermerParCroix(r, d.confirm);
    await ouvrirV(r);
    expect(r.queryByTestId(d.erreur)).toBeNull();
  });

  it("NON-RÉGRESSION : refus, Échap, réouverture : plus de message", async () => {
    validateMock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: REFUS });
    const r = render(Page);
    await ouvrirV(r);
    await fireEvent.click(r.getByTestId(d.confirm));
    await r.findByTestId(d.erreur);
    await fermerParEchap(r, d.confirm);
    await ouvrirV(r);
    expect(r.queryByTestId(d.erreur)).toBeNull();
  });
});

// Story 120-3 (#2276) — la fenêtre ne se ferme pas pendant l'envoi : un échec s'y lit, motif gardé.
// Le clic au dehors se prouve en Playwright : jsdom rend mal les événements de pointeur qu'il lit.
describe("fiche facture — « Suspendre les rappels » pendant l'envoi (120-3, #2276)", () => {
  const confirm = "dunning-pause-confirm";
  const motif = (r: Rendered) => r.getByTestId("dunning-pause-note") as HTMLTextAreaElement;
  const croix = (r: Rendered) =>
    r
      .getByTestId(confirm)
      .closest('[data-slot="dialog-content"]')
      ?.querySelector('[data-slot="dialog-close"]') ?? null;

  beforeEach(() => {
    pauseMock.mockReset();
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    getInvoiceMock.mockResolvedValue(invoice("validated"));
  });

  for (const [nom, erreur] of [
    ["500", { code: "INTERNAL_ERROR", status: 500, message: "Erreur interne." }],
    ["réseau", { code: "NETWORK_ERROR", status: 0, message: "Serveur injoignable." }],
  ] as const) {
    it(`${nom} : ni Échap ni croix pendant l'envoi ; l'échec se lit, le motif reste ; Échap ferme ensuite et le bouton rouvre (mutations : une propriété retirée)`, async () => {
      let refuser: (e: unknown) => void = () => {};
      pauseMock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
      const r = render(Page);
      await fireEvent.click(await r.findByTestId("dunning-pause-button"));
      await r.findByTestId(confirm);
      expect(croix(r)).not.toBeNull();
      await fireEvent.input(motif(r), { target: { value: "Litige" } });
      await fireEvent.click(r.getByTestId(confirm));
      await waitFor(() =>
        expect((r.getByTestId(confirm) as HTMLButtonElement).disabled).toBe(true),
      );
      await fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
      await new Promise((done) => setTimeout(done, 30));
      expect(r.queryByTestId(confirm)).not.toBeNull();
      expect(croix(r)).toBeNull();
      expect(motif(r).disabled).toBe(true);

      refuser(erreur);
      await waitFor(() => expect(motif(r).disabled).toBe(false));
      const contenu = r.getByTestId(confirm).closest('[data-slot="dialog-content"]');
      expect(contenu?.textContent).toContain(erreur.message);
      expect(motif(r).value).toBe("Litige");
      expect(croix(r)).not.toBeNull();

      await fermerParEchap(r, confirm);
      await fireEvent.click(r.getByTestId("dunning-pause-button"));
      await r.findByTestId(confirm);
      expect(motif(r).value).toBe("");
      expect(document.body.textContent).not.toContain(erreur.message);
    });
  }

  for (const [code, status] of [
    ["OPTIMISTIC_LOCK_CONFLICT", 409],
    ["INVOICE_NOT_PAUSED", 422],
  ] as const) {
    it(`${status} ${code} : la fenêtre se ferme, comme avant`, async () => {
      pauseMock.mockRejectedValueOnce({ code, status, message: "Refus." });
      const r = render(Page);
      await fireEvent.click(await r.findByTestId("dunning-pause-button"));
      await fireEvent.click(await r.findByTestId(confirm));
      await waitFor(() => expect(r.queryByTestId(confirm)).toBeNull());
    });
  }
});

// Story 120-3, revue P1 (M1, L1) — le défaut de #2276 sur deux autres confirmations de la page : leur
// refus ne s'écrit que dans la fenêtre. Le clic au dehors, que jsdom rend mal, n'est pas prouvé ici.
describe("fiche facture — annuler un rappel, un règlement : la fenêtre attend la réponse (120-3, #2276)", () => {
  const confirmations = [
    {
      nom: "Annuler ce rappel",
      mock: cancelReminderMock,
      ouvreur: "reminder-history-cancel",
      confirm: "reminder-cancel-confirm",
      erreur: "reminder-cancel-error",
      refus: { code: "REMINDER_FEE_COLLECTED", status: 409, message: "Des frais sont encaissés." },
      // Un 404 est le seul refus que suit une relecture.
      relu: { code: "NOT_FOUND", status: 404, message: "Rappel introuvable." },
      reponse: () => ({}),
    },
    {
      nom: "Annuler le règlement",
      mock: cancelSettlementMock,
      ouvreur: "invoice-settlement-cancel",
      confirm: "invoice-settlement-cancel-confirm",
      erreur: "invoice-settlement-cancel-error",
      refus: { code: "FISCAL_YEAR_CLOSED", status: 409, message: "Exercice clôturé." },
      relu: { code: "NETWORK_ERROR", status: 0, message: "Serveur injoignable." },
      reponse: () => ({ invoice: invoice("validated"), reversalJournalEntryId: 12, warnings: [] }),
    },
  ];
  const contenu = (r: Rendered, confirm: string) =>
    r.getByTestId(confirm).closest('[data-slot="dialog-content"]') as HTMLElement;
  const croix = (r: Rendered, confirm: string) =>
    contenu(r, confirm).querySelector('[data-slot="dialog-close"]');
  const retour = (r: Rendered, confirm: string) =>
    [...contenu(r, confirm).querySelectorAll("button")].find(
      (b) => b.textContent?.trim() === "Retour",
    ) as HTMLButtonElement;

  beforeEach(() => {
    cancelReminderMock.mockReset();
    cancelSettlementMock.mockReset();
    auth.currentUser = { role: "Admin", username: "a", userId: "1" };
    getInvoiceMock.mockResolvedValue(invoice("validated"));
    listes.rappels = [
      {
        id: 1,
        levelNumber: 1,
        feeAmount: "10.00",
        sentAt: "2026-10-01T10:00:00",
        channel: "manual",
        sentTo: null,
        subject: "",
        body: "",
        note: null,
        cancelledAt: null,
      },
    ];
    listes.reglements = [
      {
        id: 7,
        journalEntryId: 11,
        amount: "10.00",
        settledOn: "2026-03-05",
        settlementType: "internal_account",
        writeOffNature: null,
        feeAmount: "0.00",
        cancellable: true,
        cancelBlockedBy: null,
        cancelBlockedLabel: null,
        cancelBlockedDocumentId: null,
      },
    ];
  });

  const reseau = { code: "NETWORK_ERROR", status: 0, message: "Serveur injoignable." };
  for (const [c, cas, erreur] of confirmations.flatMap(
    (c) => [[c, "refus", c.refus], [c, "réseau coupé", reseau]] as const,
  )) {
    it(`${c.nom}, ${cas} : ni Échap, ni croix, ni *Retour* pendant l'envoi ; l'échec se lit ; Échap ferme ensuite et le bouton rouvre (mutations : Échap non retenu, croix laissée, *Retour* actif)`, async () => {
      let refuser: (e: unknown) => void = () => {};
      c.mock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
      const r = render(Page);
      await fireEvent.click(await r.findByTestId(c.ouvreur));
      await r.findByTestId(c.confirm);
      expect(croix(r, c.confirm)).not.toBeNull();
      await fireEvent.click(r.getByTestId(c.confirm));
      await waitFor(() =>
        expect((r.getByTestId(c.confirm) as HTMLButtonElement).disabled).toBe(true),
      );
      await fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
      await new Promise((done) => setTimeout(done, 30));
      expect(r.queryByTestId(c.confirm)).not.toBeNull();
      expect(croix(r, c.confirm)).toBeNull();
      expect(retour(r, c.confirm).disabled).toBe(true);

      refuser(erreur);
      expect((await r.findByTestId(c.erreur)).textContent).toContain(erreur.message);
      await waitFor(() =>
        expect((r.getByTestId(c.confirm) as HTMLButtonElement).disabled).toBe(false),
      );
      expect(croix(r, c.confirm)).not.toBeNull();

      await fermerParEchap(r, c.confirm);
      await fireEvent.click(r.getByTestId(c.ouvreur));
      await r.findByTestId(c.confirm);
      expect(r.queryByTestId(c.erreur)).toBeNull();
    });
  }

  // Revue P2 (M1, L1) — la relecture qui suit un échec se rejoue longtemps, réseau coupé.
  for (const c of confirmations) {
    it(`${c.nom}, échec puis relecture en suspens : Échap ferme, aucun second envoi (mutations : la fenêtre retenue jusqu'à la fin de la relecture ; confirmation rendue active)`, async () => {
      c.mock.mockRejectedValue(c.relu);
      const r = render(Page);
      await fireEvent.click(await r.findByTestId(c.ouvreur));
      await r.findByTestId(c.confirm);
      getInvoiceMock.mockReset();
      getInvoiceMock.mockReturnValue(new Promise(() => {}));
      await fireEvent.click(r.getByTestId(c.confirm));
      expect((await r.findByTestId(c.erreur)).textContent).toContain(c.relu.message);
      await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(1));
      expect(croix(r, c.confirm)).not.toBeNull();
      expect(retour(r, c.confirm).disabled).toBe(false);
      expect((r.getByTestId(c.confirm) as HTMLButtonElement).disabled).toBe(true);

      await fermerParEchap(r, c.confirm);
      // L'état a suivi la fermeture : le bouton rouvre, sans l'ancien message.
      await fireEvent.click(r.getByTestId(c.ouvreur));
      await r.findByTestId(c.confirm);
      expect(r.queryByTestId(c.erreur)).toBeNull();
      expect((r.getByTestId(c.confirm) as HTMLButtonElement).disabled).toBe(true);
      expect(c.mock).toHaveBeenCalledTimes(1);
    });
  }

  // Revue P3 (L1) — la relecture qui suit un succès ne retient pas non plus la fenêtre rouverte.
  for (const c of confirmations) {
    it(`${c.nom}, succès puis relecture en suspens : la fenêtre rouverte se ferme par Échap (mutation : l'état de l'envoi non remis à faux sur le succès)`, async () => {
      c.mock.mockResolvedValue(c.reponse());
      const r = render(Page);
      await fireEvent.click(await r.findByTestId(c.ouvreur));
      await r.findByTestId(c.confirm);
      getInvoiceMock.mockReset();
      getInvoiceMock.mockReturnValue(new Promise(() => {}));
      await fireEvent.click(r.getByTestId(c.confirm));
      await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledTimes(1));
      // Le rappel ferme aussitôt sa fenêtre ; celle du règlement reste, et se ferme à la main.
      if (c.mock === cancelSettlementMock) await fermerParEchap(r, c.confirm);
      else await waitFor(() => expect(r.queryByTestId(c.confirm)).toBeNull());

      await fireEvent.click(r.getByTestId(c.ouvreur));
      await r.findByTestId(c.confirm);
      expect((r.getByTestId(c.confirm) as HTMLButtonElement).disabled).toBe(true);
      await fermerParEchap(r, c.confirm);
      expect(c.mock).toHaveBeenCalledTimes(1);
    });
  }
});
