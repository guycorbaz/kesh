/**
 * La fiche facture cliente, côté affichage — Story v0171 (#866, #879).
 *
 * La quantité d'une ligne s'affiche lisible (`1.0000` → `1`, `readableAmount`) ; les dates
 * de la fiche (date, échéance, payée le, document figé le, envoyée le) en forme suisse
 * (`02.03.2026`, `formatSwissDate`). Mutations M4/M5/M7 : retirer le helper d'un site
 * rougit le seul test qui le nomme. Mocks recopiés de `invoice-pdf-page.test.ts`.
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
  i18nLocale: () => "fr-CH",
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
vi.mock("$lib/features/invoices/invoices.api", () => ({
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
// Story 56-2 (AC-2, AC-4) — la période du lien de compte, résolue par `AccountLink` (cache de la 56-1).
const listFiscalYearsMock = vi.hoisted(() => vi.fn(async () => [] as unknown[]));
vi.mock("$lib/features/fiscal-years/fiscal-years.api", () => ({
  listFiscalYears: () => listFiscalYearsMock(),
}));
vi.mock("$lib/features/bank-accounts/bank-accounts.api", () => ({
  listBankAccounts: vi.fn(async () => []),
}));
vi.mock("$lib/features/reminders/reminders.api", () => ({
  listReminderHistory: vi.fn(async () => []),
  pauseDunning: vi.fn(),
  resumeDunning: vi.fn(),
}));
// Story 36-16a (revue P1, E-2) — la liste des comptes analytiques peut échouer.
const listProjectsMock = vi.hoisted(() => vi.fn(async () => [] as unknown[]));
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: () => listProjectsMock(),
}));
const createCreditNoteMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: (req: unknown) => createCreditNoteMock(req),
}));

// Story 85-4b (AC-3, AC-10) — statut TVA et codes à la date de la facture. Par défaut : société
// non inscrite, aucun code (la fiche d'avant, plus le pied).
const getVatStatusMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/features/vat-settings/vat-settings.api", () => ({
  getVatStatus: (d: string) => getVatStatusMock(d),
}));
const listVatCodesMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/features/vat-codes/vat-codes.api", () => ({
  listVatCodes: (d?: string) => listVatCodesMock(d),
  proposeVatCode: vi.fn(),
}));

import Page from "./+page.svelte";
import { pinClock } from "$lib/shared/utils/pin-clock.test-helper";
import { clePiece, retenir } from "$lib/features/invoices/invoice-warnings.svelte";
import { unvalidateInvoice } from "$lib/features/invoices/invoices.api";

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
  getVatStatusMock.mockResolvedValue({ subject: false, reason: "not_registered", setting: null });
  listVatCodesMock.mockResolvedValue([]);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

function ligne(id: number, quantity: string) {
  return {
    id,
    invoiceId: 5,
    position: id,
    description: `Ligne ${id}`,
    quantity,
    unitPrice: "10.00",
    vatRate: "8.10",
    lineTotal: "10.00",
    revenueAccountId: null,
  };
}

describe("fiche facture — quantité (v0171, #866)", () => {
  it("`1.0000` ⇒ `1`, `2.5000` ⇒ `2.5`, `33.3333` gardé, `1250.0000` ⇒ `1250` (mutation M4)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({
        lines: [
          ligne(1, "1.0000"),
          ligne(2, "2.5000"),
          ligne(3, "33.3333"),
          ligne(4, "1250.0000"),
        ],
      } as unknown as Partial<InvoiceResponse>),
    );
    const { findAllByTestId, container } = render(Page);
    const cells = await findAllByTestId("invoice-line-quantity");
    expect(cells.map((c) => c.textContent?.trim())).toEqual([
      "1",
      "2.5",
      "33.3333",
      "1250",
    ]);
    expect(container.textContent).not.toContain("1.0000");
  });
});

// #2201 — le prix unitaire s'affiche tel qu'il est enregistré : au centime, ou aux
// quatre décimales s'il porte une fraction de centime (règle des autres montants de
// la fiche, `formatExactAmount`).
describe("fiche facture — prix unitaire (#2201)", () => {
  it("`10.0049` ⇒ `10.0049`, `1500.0000` ⇒ `1’500.00` (mutation : formatInvoiceTotal remis)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({
        lines: [
          { ...ligne(1, "1.0000"), unitPrice: "10.0049" },
          { ...ligne(2, "1.0000"), unitPrice: "1500.0000" },
        ],
      } as unknown as Partial<InvoiceResponse>),
    );
    const { findAllByTestId } = render(Page);
    const cells = await findAllByTestId("invoice-line-unit-price");
    expect(cells.map((c) => c.textContent?.trim())).toEqual(["10.0049", "1’500.00"]);
  });
});

describe("fiche facture — dates (v0171, #879)", () => {
  it("date `01.03.2026` (mutation M5 : site `invoice.date`)", async () => {
    getInvoiceMock.mockResolvedValue(invoice());
    const { findByTestId, container } = render(Page);
    expect((await findByTestId("invoice-detail-date")).textContent?.trim()).toBe(
      "01.03.2026",
    );
    expect(container.textContent).not.toContain("2026-03-01");
  });

  it("échéance `31.03.2026` (mutation M5 : site `invoice.dueDate`)", async () => {
    getInvoiceMock.mockResolvedValue(invoice());
    const { findByTestId, container } = render(Page);
    expect((await findByTestId("invoice-detail-due")).textContent?.trim()).toBe(
      "31.03.2026",
    );
    expect(container.textContent).not.toContain("2026-03-31");
  });

  it("échéance absente ⇒ `—`", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ dueDate: null }));
    const { findByTestId } = render(Page);
    expect((await findByTestId("invoice-detail-due")).textContent?.trim()).toBe(
      "—",
    );
  });

  it("« Payée le » `10.04.2026` (mutation M5 : site `paidAt`)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ status: "paid" as never, paidAt: "2026-04-10T09:30:00" }),
    );
    const { findByTestId, container } = render(Page);
    expect((await findByTestId("invoice-detail-paid-at")).textContent?.trim()).toBe(
      "10.04.2026",
    );
    expect(container.textContent).not.toContain("2026-04-10");
  });

  it("« Document figé le » `02.03.2026` (mutation M5 : site `pdfFrozenAt`)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ pdfFrozenAt: "2026-03-02T10:00:00.000" }),
    );
    const { findByTestId, container } = render(Page);
    expect((await findByTestId("invoice-pdf-frozen-at")).textContent?.trim()).toBe(
      "02.03.2026",
    );
    expect(container.textContent).not.toContain("2026-03-02");
  });

  it("« Envoyée le » `03.03.2026` (mutation M7 : site `emailedAt`)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({
        emailedAt: "2026-03-03T11:00:00",
        emailedTo: "client@example.invalid",
      }),
    );
    const { findByTestId, container } = render(Page);
    expect((await findByTestId("invoice-emailed-at")).textContent?.trim()).toBe(
      "03.03.2026",
    );
    expect(container.textContent).not.toContain("2026-03-03");
  });
});

// Story v0174-correctifs-3 (#889) — à 00 h 30 le 5 novembre à Zurich (23 h 30 UTC la
// veille) : l'avoir est daté du 5 (site 9) ; un instant UTC du 4 à 23 h 30 s'affiche à sa
// date suisse, le 5 (affichages b et c) ; une date de règlement (minuit) reste la sienne (a).
describe("fiche facture — la date du jour et les instants à l'heure suisse (#889)", () => {
  pinClock();

  it("l'avoir créé est daté du 5 novembre (site 9)", async () => {
    getInvoiceMock.mockResolvedValue(invoice());
    createCreditNoteMock.mockResolvedValue({ id: 77 });
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("invoice-credit-note-button"));
    await fireEvent.click(await findByTestId("invoice-credit-note-confirm"));
    await waitFor(() => expect(createCreditNoteMock).toHaveBeenCalled());
    expect(createCreditNoteMock.mock.calls[0][0]).toEqual({
      invoiceId: 5,
      date: "2026-11-05",
    });
  });

  it("« Document figé le » d'un instant à 23 h 30 UTC : `05.11.2026` (b)", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ pdfFrozenAt: "2026-11-04T23:30:00" }));
    const { findByTestId } = render(Page);
    expect((await findByTestId("invoice-pdf-frozen-at")).textContent?.trim()).toBe(
      "05.11.2026",
    );
  });

  it("« Envoyée le » d'un instant à 23 h 30 UTC : `05.11.2026` (c)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ emailedAt: "2026-11-04T23:30:00", emailedTo: "client@example.invalid" }),
    );
    const { findByTestId } = render(Page);
    expect((await findByTestId("invoice-emailed-at")).textContent?.trim()).toBe(
      "05.11.2026",
    );
  });

  it("« Payée le » d'une date à minuit reste `04.11.2026` (a, conforme)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ status: "paid" as never, paidAt: "2026-11-04T00:00:00" }),
    );
    const { findByTestId } = render(Page);
    expect((await findByTestId("invoice-detail-paid-at")).textContent?.trim()).toBe(
      "04.11.2026",
    );
  });
});

// Story 36-16a (#1167, AC12, D13) — « Changer le compte analytique » : Comptable et
// Administrateur, hors brouillon (validée, payée, annulée) ; ni le rôle Lecture, ni le
// brouillon (qui a son formulaire). Mutation : bouton montré au rôle Lecture.
describe("fiche facture — bouton « Changer le compte analytique » (36-16a)", () => {
  const bouton = "invoice-reassign-project-button";

  it("validée, payée, annulée : présent pour l'Administrateur et le Comptable", async () => {
    for (const role of ["Admin", "Comptable"]) {
      for (const partial of [
        {},
        { paidAt: "2026-03-10T00:00:00" },
        { status: "cancelled" as const },
      ]) {
        auth.currentUser.role = role;
        getInvoiceMock.mockResolvedValue(invoice(partial as Partial<InvoiceResponse>));
        const r = render(Page);
        expect(await r.findByTestId(bouton)).toBeTruthy();
        cleanup();
      }
    }
  });

  /**
   * La fiche rendue ET la liste des comptes analytiques réglée (chargée ou en échec) : le bouton
   * en a dépendu (revue P1, E-2 ; plus depuis la 120-3), si bien qu'une absence constatée avant elle ne
   * prouvait rien — c'est ainsi que la mutation F4 (bouton au rôle Lecture) a survécu une fois.
   */
  async function ficheReglee(r: { findByTestId: (id: string) => Promise<HTMLElement> }) {
    await r.findByTestId("invoice-detail-date");
    await waitFor(() => expect(listProjectsMock).toHaveBeenCalled());
    await new Promise((resolve) => setTimeout(resolve, 0));
  }

  it("rôle Lecture : pas de bouton", async () => {
    auth.currentUser.role = "Consultation";
    getInvoiceMock.mockResolvedValue(invoice());
    const r = render(Page);
    await ficheReglee(r);
    expect(r.queryByTestId(bouton)).toBeNull();
  });

  // Story 120-3 (#1219) — sans la liste, le bouton reste et le clic la relit ; la fenêtre ne
  // s'ouvre jamais sans elle (revue P1 de la 36-16a, E-2 : le sélecteur dirait « — Aucun »).
  const COMPTE_3 = {
    id: 3, parentId: null, code: "R", name: "Compte R", description: null, archived: false,
    startDate: null, endDate: null, version: 1, createdAt: "2026-01-01T00:00:00",
  };

  it("comptes analytiques non lus : le bouton est là, aucune fenêtre (mutation : `projectsLoaded` dans la condition)", async () => {
    listProjectsMock.mockRejectedValueOnce(new Error("réseau"));
    getInvoiceMock.mockResolvedValue(invoice({ projectId: 3 }));
    const r = render(Page);
    await ficheReglee(r);
    expect(r.getByTestId(bouton)).toBeTruthy();
    expect(r.queryByTestId("project-reassign-save")).toBeNull();
  });

  it("clic, seconde lecture réussie : la fenêtre s'ouvre sur le compte actuel, bouton inactif pendant la lecture (mutation : ouverture avant la liste)", async () => {
    let rendre: (v: unknown[]) => void = () => {};
    listProjectsMock
      .mockRejectedValueOnce(new Error("réseau"))
      .mockReturnValueOnce(new Promise<unknown[]>((res) => (rendre = res)));
    getInvoiceMock.mockResolvedValue(invoice({ projectId: 3 }));
    const r = render(Page);
    await ficheReglee(r);
    await fireEvent.click(r.getByTestId(bouton));
    await waitFor(() => expect((r.getByTestId(bouton) as HTMLButtonElement).disabled).toBe(true));
    expect(r.queryByTestId("project-reassign-save")).toBeNull();
    rendre([COMPTE_3]);
    const choix = (await r.findByTestId("project-reassign-select-5")) as HTMLSelectElement;
    expect(choix.selectedOptions[0].textContent).toContain("Compte R");
    expect((r.getByTestId(bouton) as HTMLButtonElement).disabled).toBe(false);
  });

  it("clic, second échec : aucune fenêtre, une notification, et le bouton se reclique (mutation : échec muet)", async () => {
    listProjectsMock
      .mockRejectedValueOnce(new Error("réseau"))
      .mockRejectedValueOnce(new Error("réseau"));
    getInvoiceMock.mockResolvedValue(invoice({ projectId: 3 }));
    const r = render(Page);
    await ficheReglee(r);
    await fireEvent.click(r.getByTestId(bouton));
    await waitFor(() =>
      expect(notifyErrorMock).toHaveBeenCalledWith(
        "Les comptes analytiques n’ont pas pu être lus. Réessayez.",
      ),
    );
    expect(r.queryByTestId("project-reassign-save")).toBeNull();
    expect((r.getByTestId(bouton) as HTMLButtonElement).disabled).toBe(false);
  });

  it("brouillon : pas de bouton", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ status: "draft", journalEntryId: null }));
    const r = render(Page);
    await ficheReglee(r);
    expect(r.queryByTestId(bouton)).toBeNull();
  });
});

// Story 49-1c (#1242, T9, AC5) — un commentaire (et un titre, jusqu'à la 49-3) s'affiche
// en une cellule sur toutes les colonnes, sans montant, taux ni « (défaut société) » ;
// la ligne chiffrée voisine garde ses six cellules.
describe("fiche facture — ligne de commentaire (49-1c)", () => {
  function texte(id: number, lineType: "comment" | "heading", description: string) {
    return {
      ...ligne(id, "0.0000"),
      lineType,
      description,
      unitPrice: "0.0000",
      vatRate: "0.00",
      lineTotal: "0.0000",
    };
  }

  for (const status of ["draft", "validated"] as const) {
    it(`${status} : le commentaire tient une cellule colspan 6, sauts de ligne gardés ; la ligne chiffrée est inchangée`, async () => {
      getInvoiceMock.mockResolvedValue(
        invoice({
          status,
          journalEntryId: status === "draft" ? null : 9,
          lines: [
            { ...ligne(1, "1.0000"), lineType: "priced" },
            texte(2, "comment", "Merci\nà bientôt"),
            texte(3, "heading", "Travaux"),
          ],
        } as unknown as Partial<InvoiceResponse>),
      );
      const { findAllByTestId } = render(Page);
      const cellules = await findAllByTestId("invoice-line-comment");
      expect(cellules.map((c) => c.textContent)).toEqual(["Merci\nà bientôt", "Travaux"]);
      for (const c of cellules) {
        expect(c.getAttribute("colspan")).toBe("6");
        expect(c.className).toContain("whitespace-pre-line");
        const rangee = c.parentElement!;
        expect(rangee.querySelectorAll(":scope > td")).toHaveLength(1);
        expect(rangee.textContent).not.toContain("défaut société");
        expect(rangee.textContent).not.toContain("0.00");
        expect(rangee.textContent).not.toContain("%");
      }
      // Seule la ligne chiffrée a une quantité et un compte.
      expect(await findAllByTestId("invoice-line-quantity")).toHaveLength(1);
      expect(await findAllByTestId("invoice-line-revenue-account")).toHaveLength(1);
      const chiffree = (await findAllByTestId("invoice-line-quantity"))[0].parentElement!;
      expect(chiffree.querySelectorAll(":scope > td")).toHaveLength(6);
    });
  }
});

// Story 56-2 (F1, AC-2, AC-4) — le compte de produit en lien vers son grand livre, sur l'exercice de la
// date de la facture ; hors brouillon, l'écriture de la facture est surlignée (`entryId`). Le texte est
// celui d'aujourd'hui, « (défaut) » compris ; « — » reste du texte.
describe("fiche facture — le compte de produit en lien (56-2, AC-2)", () => {
  const FY = { id: 1, companyId: 1, name: "2026", startDate: "2026-01-01", endDate: "2026-12-31", status: "Open" };
  const ACCOUNTS = [
    { id: 30, number: "3000", name: "Ventes" },
    { id: 32, number: "3200", name: "Honoraires" },
  ];
  const BASE = "/reports?tab=general-ledger";

  function chiffree(id: number, revenueAccountId: number | null) {
    return { ...ligne(id, "1.0000"), lineType: "priced", revenueAccountId };
  }

  beforeEach(async () => {
    const { resetLinkPeriodCache } = await import("$lib/features/reports/link-period");
    resetLinkPeriodCache();
    const { fetchAccounts } = await import("$lib/features/accounts/accounts.api");
    vi.mocked(fetchAccounts).mockResolvedValue(ACCOUNTS as never);
    const { getInvoiceSettings } = await import("$lib/features/invoices/invoices.api");
    vi.mocked(getInvoiceSettings).mockResolvedValue({ defaultRevenueAccountId: 30 } as never);
    listFiscalYearsMock.mockResolvedValue([FY]);
  });

  /** La seule requête dont les cas ont besoin (le type générique de `render` ne s'y réduit pas). */
  type Requetes = { getByTestId: (id: string) => HTMLElement };

  async function lien(over: Partial<InvoiceResponse>, index = 0) {
    getInvoiceMock.mockResolvedValue(invoice(over));
    const r = render(Page);
    const el = await r.findByTestId(`invoice-line-revenue-account-link-${index}`);
    return { r, el };
  }

  async function estLien(testId: string, r: Requetes) {
    return waitFor(() => {
      const el = r.getByTestId(testId);
      expect(el.tagName).toBe("A");
      return el;
    });
  }

  it("validée : lien, écriture surlignée, période de la date de la facture (mutations : `entryId` omis, autre période)", async () => {
    const { r } = await lien({ lines: [chiffree(1, 32)] } as unknown as Partial<InvoiceResponse>);
    const a = await estLien("invoice-line-revenue-account-link-0", r);
    expect(a.getAttribute("href")).toBe(`${BASE}&accountId=32&from=2026-01-01&to=2026-12-31&entryId=9`);
    await waitFor(() => expect(a.textContent).toBe("3200 — Honoraires"));
    // La cellule garde son `data-testid` et son texte.
    expect(r.getByTestId("invoice-line-revenue-account").textContent?.trim()).toBe("3200 — Honoraires");
  });

  it("validée et payée (`paidAt` posé) : même lien — filet de non-régression, la règle ne lit pas `paidAt`", async () => {
    const { r } = await lien({ paidAt: "2026-03-10T00:00:00", lines: [chiffree(1, 32)] } as unknown as Partial<InvoiceResponse>);
    const a = await estLien("invoice-line-revenue-account-link-0", r);
    expect(a.getAttribute("href")).toContain("&entryId=9");
  });

  it("annulée : l'écriture gardée est surlignée (mutation : `entryId` réservé aux validées)", async () => {
    const { r } = await lien({ status: "cancelled", lines: [chiffree(1, 32)] } as unknown as Partial<InvoiceResponse>);
    const a = await estLien("invoice-line-revenue-account-link-0", r);
    expect(a.getAttribute("href")).toContain("&entryId=9");
  });

  it("brouillon au compte choisi : lien sans `entryId` (mutation : `entryId` sur un brouillon)", async () => {
    const { r } = await lien({ status: "draft", journalEntryId: null, lines: [chiffree(1, 32)] } as unknown as Partial<InvoiceResponse>);
    const a = await estLien("invoice-line-revenue-account-link-0", r);
    expect(a.getAttribute("href")).toBe(`${BASE}&accountId=32&from=2026-01-01&to=2026-12-31`);
  });

  it("brouillon au compte par défaut : « (défaut) » dans le lien, vers le compte par défaut", async () => {
    const { r } = await lien({ status: "draft", journalEntryId: null, lines: [chiffree(1, null)] } as unknown as Partial<InvoiceResponse>);
    const a = await estLien("invoice-line-revenue-account-link-0", r);
    await waitFor(() => expect(a.textContent).toBe("3000 — Ventes (défaut)"));
    expect(a.getAttribute("href")).toBe(`${BASE}&accountId=30&from=2026-01-01&to=2026-12-31`);
  });

  it("« — » (ligne à `null` hors brouillon) : du texte, sans lien (mutation : lien vers le compte par défaut)", async () => {
    const { r, el } = await lien({ lines: [chiffree(1, null)] } as unknown as Partial<InvoiceResponse>);
    await waitFor(() => expect(el.textContent).toBe("—"));
    // Laisser la période se résoudre : toujours du texte.
    await new Promise((res) => setTimeout(res, 0));
    expect(r.getByTestId("invoice-line-revenue-account-link-0").tagName).toBe("SPAN");
  });

  it("`journalEntryId` nul (cas résiduel) : un lien sans surlignage", async () => {
    const { r } = await lien({ journalEntryId: null, lines: [chiffree(1, 32)] } as unknown as Partial<InvoiceResponse>);
    const a = await estLien("invoice-line-revenue-account-link-0", r);
    expect(a.getAttribute("href")).not.toContain("entryId");
  });

  it("exercices en échec : le libellé en texte, sans erreur", async () => {
    // Revue P1 (R3) : le contrôle du `SPAN` attend que le rejet ait été consommé.
    const rejet = Promise.reject(new Error("500"));
    rejet.catch(() => {});
    listFiscalYearsMock.mockReturnValue(rejet);
    const { r } = await lien({ lines: [chiffree(1, 32)] } as unknown as Partial<InvoiceResponse>);
    await waitFor(() => expect(r.getByTestId("invoice-line-revenue-account-link-0").textContent).toBe("3200 — Honoraires"));
    await waitFor(() => expect(listFiscalYearsMock).toHaveBeenCalled());
    await rejet.catch(() => {});
    await new Promise((res) => setTimeout(res, 0));
    expect(r.getByTestId("invoice-line-revenue-account-link-0").tagName).toBe("SPAN");
  });

  it("AC-4 : deux liens, un seul appel de `listFiscalYears` (mutation : une lecture par lien)", async () => {
    const { r } = await lien({ lines: [chiffree(1, 32), chiffree(2, 30)] } as unknown as Partial<InvoiceResponse>);
    await estLien("invoice-line-revenue-account-link-0", r);
    await estLien("invoice-line-revenue-account-link-1", r);
    expect(listFiscalYearsMock).toHaveBeenCalledTimes(1);
  });
});

// Story 85-4b (AC-6, AC-8, AC-10) — la fiche : colonne *Code*, `colspan` dérivés, pied commun,
// pays et numéro TVA figés, avertissements retenus.
describe("fiche facture — documents codés (85-4b)", () => {
  const AT = { date: "2026-03-01", rate: "8.10", formBox: 303 };
  const TVA = {
    id: 1, code: "TVA", label: "Ventes au taux normal", kind: "sale", formBox: null, rateCategory: "normal",
    methods: ["effective"], deductiblePct: "100.00", active: true, version: 1, inUse: false, equivalences: [],
    jurisdiction: "CH", atDate: AT,
  };
  const INSCRITE = { subject: true, reason: null, setting: { method: "effective" } };
  const ligneCodee = (vatCodeId: number | null) => ({ ...ligne(1, "1.0000"), vatCodeId, priceType: "net" });
  const PIED = {
    net: "10.0000",
    vatByRate: [{ rate: "8.10", net: "10.0000", vat: "0.81", gross: "10.8100" }],
    gross: "10.8100",
    rounding: "-0.01",
    total: "10.8000",
  };

  it("société non inscrite, sans code : ni colonne *Code* ; le pied sans taux positif est « Total » seul", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({
        lines: [ligneCodee(null)],
        footer: { net: "10.0000", vatByRate: [], gross: "10.0000", rounding: "0", total: "10.0000" },
      } as unknown as Partial<InvoiceResponse>),
    );
    const r = render(Page);
    const total = await r.findByTestId("invoices-footer-total");
    expect(total.textContent).toContain("Total");
    expect(total.textContent).not.toContain("Total à payer");
    expect(r.queryByTestId("invoices-footer-net")).toBeNull();
    expect(r.queryByTestId("invoice-line-vat-code-0")).toBeNull();
    // `colspan` : six colonnes, le libellé du pied en couvre cinq.
    expect(total.querySelector("td")?.getAttribute("colspan")).toBe("5");
  });

  it("une ligne codée : colonne *Code* (libellé du code), 7 colonnes, `colspan` à 6 au pied et au reste dû", async () => {
    getVatStatusMock.mockResolvedValue(INSCRITE);
    listVatCodesMock.mockResolvedValue([TVA]);
    getInvoiceMock.mockResolvedValue(
      invoice({
        lines: [ligneCodee(1)],
        footer: PIED,
        amountSettled: "5.00",
        amountDue: "5.80",
      } as unknown as Partial<InvoiceResponse>),
    );
    const r = render(Page);
    const code = await r.findByTestId("invoice-line-vat-code-0");
    await waitFor(() => expect(code.textContent).toContain("TVA"));
    expect(code.textContent).toContain("8,1 %");
    expect(r.getByTestId("invoice-line-vat-rate-0").textContent?.trim()).toBe("8,1 %");
    for (const id of ["invoices-footer-net", "invoices-footer-vat-8.10", "invoices-footer-gross", "invoices-footer-rounding", "invoices-footer-total"]) {
      expect(r.getByTestId(id).querySelector("td")?.getAttribute("colspan"), id).toBe("6");
    }
    expect(r.getByTestId("invoices-footer-vat-8.10").textContent).toContain("TVA 8,1 %");
    const du = r.getByTestId("invoice-amount-due").closest("tr")!;
    expect(du.querySelector("td")?.getAttribute("colspan")).toBe("6");
    // Aucun `colspan="5"` ne reste dans le tableau d'une facture codée.
    expect(r.container.querySelectorAll('td[colspan="5"]').length).toBe(0);
  });

  it("facture validée : pays et numéro TVA figés affichés ; absents, rien (jamais « CH » par défaut)", async () => {
    getInvoiceMock.mockResolvedValue(
      invoice({ supplyCountry: "DE", customerVatNumber: "CHE109322551", footer: PIED } as unknown as Partial<InvoiceResponse>),
    );
    const r = render(Page);
    expect((await r.findByTestId("invoice-detail-supply-country")).textContent).toBe("DE");
    expect(r.getByTestId("invoice-detail-customer-vat-number").textContent?.trim()).toBe("CHE-109.322.551 TVA");
    cleanup();
    getInvoiceMock.mockResolvedValue(invoice({ supplyCountry: null, customerVatNumber: null, footer: PIED } as unknown as Partial<InvoiceResponse>));
    const r2 = render(Page);
    await r2.findByTestId("invoices-footer-total");
    expect(r2.queryByTestId("invoice-detail-supply-country")).toBeNull();
    expect(r2.queryByTestId("invoice-detail-customer-vat-number")).toBeNull();
  });

  it("les avertissements retenus par le formulaire s’affichent en bandeau, une seule fois", async () => {
    getInvoiceMock.mockResolvedValue(invoice({ footer: PIED, supplyCountry: "CH" } as unknown as Partial<InvoiceResponse>));
    retenir(clePiece("invoice", 5), [{ code: "VAT_CODE_COUNTRY_MISMATCH", line: 1, details: { case: "domestic_customer" } }]);
    const r = render(Page);
    const bandeau = await r.findByTestId("invoice-warnings");
    expect(bandeau.textContent).toContain("Ligne 1");
    expect(bandeau.textContent).toContain("CH");
    cleanup();
    const r2 = render(Page);
    await r2.findByTestId("invoices-footer-total");
    expect(r2.queryByTestId("invoice-warnings")).toBeNull();
  });
});

// Story 85-6b2 (AC-2, C-6b2-8, C-6b2-9, C-6b2-11) — la ligne « Autoliquidation par le preneur » de
// la fiche : facture validée « oui » seulement ; brouillon « oui », « oui (proposée) », « non »
// seulement si une proposition positive a été écartée ; aucune ligne sans proposition reçue ;
// relecture après la dévalidation.
describe("fiche facture — autoliquidation par le preneur (85-6b2)", () => {
  const ligneRc = (r: { queryByTestId: (id: string) => HTMLElement | null }) =>
    r.queryByTestId("invoice-detail-reverse-charge");
  async function monter(partiel: Partial<InvoiceResponse>) {
    getInvoiceMock.mockResolvedValue(invoice(partiel));
    const r = render(Page);
    await r.findByTestId("invoice-detail-date");
    return r;
  }

  it("facture validée, case figée cochée : « oui »", async () => {
    const r = await monter({ status: "validated", reverseCharge: true });
    expect(ligneRc(r)?.textContent).toContain("Autoliquidation par le preneur");
    expect(ligneRc(r)?.textContent).toContain("oui");
    expect(ligneRc(r)?.textContent).not.toContain("proposée");
  });

  it("facture validée, case `false` ou `NULL` : aucune ligne", async () => {
    let r = await monter({ status: "validated", reverseCharge: false });
    expect(ligneRc(r)).toBeNull();
    cleanup();
    r = await monter({ status: "validated", reverseCharge: null });
    expect(ligneRc(r)).toBeNull();
  });

  it("brouillon proposé : « oui (proposée) » ; proposition fausse ou absente : aucune ligne", async () => {
    let r = await monter({ status: "draft", reverseCharge: null, reverseChargeProposed: true });
    expect(ligneRc(r)?.textContent).toContain("oui (proposée)");
    cleanup();
    r = await monter({ status: "draft", reverseCharge: null, reverseChargeProposed: false });
    expect(ligneRc(r)).toBeNull();
    cleanup();
    r = await monter({ status: "draft", reverseCharge: null });
    expect(ligneRc(r)).toBeNull();
  });

  it("brouillon à choix `false` : « non » seulement si `reverseChargeProposed` est vrai (M18)", async () => {
    let r = await monter({ status: "draft", reverseCharge: false, reverseChargeProposed: true });
    expect(ligneRc(r)?.textContent).toContain("non");
    cleanup();
    // Brouillon dévalidé sans proposition : aucune ligne.
    r = await monter({ status: "draft", reverseCharge: false, reverseChargeProposed: false });
    expect(ligneRc(r)).toBeNull();
    cleanup();
    r = await monter({ status: "draft", reverseCharge: true, reverseChargeProposed: false });
    expect(ligneRc(r)?.textContent).toContain("oui");
    expect(ligneRc(r)?.textContent).not.toContain("proposée");
  });

  it("après une dévalidation : la fiche relit la facture et montre la proposition reçue", async () => {
    const r = await monter({ status: "validated", reverseCharge: null });
    expect(ligneRc(r)).toBeNull();
    // La réponse de la dévalidation ne porte pas `reverseChargeProposed` ; la relecture, si.
    vi.mocked(unvalidateInvoice).mockResolvedValue(invoice({ status: "draft", reverseCharge: null, invoiceNumber: "F-2026-005" }));
    getInvoiceMock.mockResolvedValue(invoice({ status: "draft", reverseCharge: null, reverseChargeProposed: true }));
    getInvoiceMock.mockClear();
    await fireEvent.click(r.getByTestId("invoice-unvalidate-button"));
    await fireEvent.click(await r.findByTestId("invoice-unvalidate-confirm"));
    await waitFor(() => expect(getInvoiceMock).toHaveBeenCalledWith(5));
    await waitFor(() => expect(ligneRc(r)?.textContent).toContain("oui (proposée)"));
  });

  it("après une dévalidation, relecture en échec : la réponse de la dévalidation reste affichée", async () => {
    const r = await monter({ status: "validated", reverseCharge: true });
    vi.mocked(unvalidateInvoice).mockResolvedValue(invoice({ status: "draft", reverseCharge: true }));
    getInvoiceMock.mockRejectedValue(new Error("réseau"));
    await fireEvent.click(r.getByTestId("invoice-unvalidate-button"));
    await fireEvent.click(await r.findByTestId("invoice-unvalidate-confirm"));
    await waitFor(() => expect(r.queryByTestId("invoice-unvalidate-dialog")).toBeNull());
    expect(ligneRc(r)?.textContent).toContain("oui");
  });
});

describe("fiche facture — sous-titre (recette 0.34.0)", () => {
  const sousTitre = async (partial: Partial<InvoiceResponse>) => {
    getInvoiceMock.mockResolvedValue(invoice(partial));
    const r = render(Page);
    const titre = await r.findByRole("heading", { level: 1 });
    return titre.nextElementSibling?.textContent?.replace(/\s+/g, " ").trim();
  };

  it("un brouillon sans numéro dit « Brouillon » une seule fois", async () => {
    expect(await sousTitre({ status: "draft", invoiceNumber: null, journalEntryId: null })).toBe("Brouillon");
  });

  it("avec un numéro : le numéro, puis l'état", async () => {
    expect(await sousTitre({ status: "draft", journalEntryId: null })).toBe("F-2026-005 — Brouillon");
  });
});
