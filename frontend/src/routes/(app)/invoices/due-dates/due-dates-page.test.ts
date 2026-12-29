/**
 * L'échéancier porte le reste dû — Story 25-4-b1 (#416).
 *
 * Ce que ni le test Rust ni l'E2E ne prouvent seuls : que la page **affiche**
 * le reste dû de la ligne, rend le statut « partiellement payée », et **passe**
 * ce reste dû au dialogue de règlement, qui le pré-remplit.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Patron :
 * `invoices/[id]/invoice-settlements-page.test.ts` — mocks hoistés AVANT
 * l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { tick } from "svelte";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type {
  DueDateItem,
  DueDatesResponse,
} from "$lib/features/invoices/invoices.types";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn(), beforeNavigate: vi.fn() }));
vi.mock("$app/state", () => ({
  page: {
    params: {},
    url: new URL("http://localhost/invoices/due-dates"),
  },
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
}));
vi.mock("$lib/app/stores/auth.svelte", () => ({
  authState: { currentUser: { role: "Comptable", username: "c", userId: "1" } },
}));

const listDueDatesMock = vi.fn();
const settleMock = vi.fn();
const exportDueDatesCsvMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/features/invoices/invoices.api", () => ({
  listDueDates: (q: unknown) => listDueDatesMock(q),
  settleInvoice: (id: number, payload: unknown) => settleMock(id, payload),
  exportDueDatesCsv: (q: unknown) => exportDueDatesCsvMock(q),
}));
vi.mock("$lib/features/accounts/accounts.api", () => ({
  fetchAccounts: vi.fn(async () => [
    { id: 1, number: "1000", name: "Caisse", accountType: "Asset", active: true, postable: true, role: null },
  ]),
}));
vi.mock("$lib/features/bank-accounts/bank-accounts.api", () => ({
  listBankAccounts: vi.fn(async () => []),
}));
vi.mock("$lib/features/contacts/contacts.api", () => ({
  getContact: vi.fn(),
  listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 20 })),
}));

import Page from "./+page.svelte";
import { choisirCompte } from "$lib/features/invoices/settle-panel.test-helper";
import { notifyError } from "$lib/shared/utils/notify";
import { pinClock } from "$lib/shared/utils/pin-clock.test-helper";
import { page } from "$app/state";
import { goto } from "$app/navigation";
import { getContact, listContacts } from "$lib/features/contacts/contacts.api";
import { listBankAccounts } from "$lib/features/bank-accounts/bank-accounts.api";

function item(partial: Partial<DueDateItem> = {}): DueDateItem {
  return {
    id: 5,
    companyId: 1,
    contactId: 1,
    contactName: "Client SA",
    invoiceNumber: "F-2026-005",
    status: "validated",
    date: "2026-03-01",
    dueDate: "2026-03-31",
    paymentTerms: null,
    totalAmount: "100.00",
    totalTtc: "108.10",
    amountSettled: "40.00",
    amountDue: "68.10",
    paidAt: null,
    dunningPausedAt: null,
    dunningPausedNote: null,
    isOverdue: false,
    version: 3,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-05T00:00:00",
    ...partial,
  };
}

function response(items: DueDateItem[]): DueDatesResponse {
  return {
    items,
    total: items.length,
    offset: 0,
    limit: 20,
    summary: {
      unpaidCount: items.length,
      unpaidTotal: "68.10",
      overdueCount: 0,
      overdueTotal: "0.00",
    },
  };
}

beforeEach(() => {
  listDueDatesMock.mockResolvedValue(response([item()]));
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("échéancier — le reste dû (Story 25-4-b1)", () => {
  it("la ligne affiche le reste dû, pas le seul TTC (mutation : colonne retirée)", async () => {
    const { findByTestId } = render(Page);
    const cell = await findByTestId("due-dates-amount-due");
    expect(cell.textContent).toContain("68.10");
  });

  it("un reste à fraction de centime s'affiche aux quatre décimales, pas « 0.00 » (Story 25-4-d2b ; mutation : `formatInvoiceTotal`)", async () => {
    listDueDatesMock.mockResolvedValue(
      response([item({ amountSettled: "9.9960", amountDue: "0.0040" })]),
    );
    const { findByTestId } = render(Page);
    expect((await findByTestId("due-dates-amount-due")).textContent).toContain("0.0040");
  });

  it("une facture réglée en partie est « partiellement payée » (mutation : `partial` retiré du statut)", async () => {
    const { findByText } = render(Page);
    expect(await findByText("Partiellement payée")).toBeTruthy();
  });

  it("une facture sans règlement reste « impayée »", async () => {
    listDueDatesMock.mockResolvedValue(
      response([item({ amountSettled: "0.00", amountDue: "108.10" })]),
    );
    const { findByText, queryByText } = render(Page);
    expect(await findByText("Impayée")).toBeTruthy();
    expect(queryByText("Partiellement payée")).toBeNull();
  });

  it("le dialogue de règlement est pré-rempli au reste dû (mutation : `amountDue={null}` remis)", async () => {
    const { findByText, container } = render(Page);
    await fireEvent.click(await findByText("Régler"));
    await waitFor(() => {
      const input = document.getElementById("settle-amount") as HTMLInputElement | null;
      expect(input?.value).toBe("68.10");
    });
    expect(container).toBeTruthy();
  });
});

// Story v0171 (#879) — les dates de l'échéancier en forme suisse. Mutation M5 : retirer
// `formatSwissDate` d'un site rougit le test qui le nomme.
describe("échéancier — dates (v0171)", () => {
  it("date de facture `01.03.2026` (mutation M5 : site `inv.date`)", async () => {
    const { findByTestId, container } = render(Page);
    expect((await findByTestId("due-dates-date")).textContent?.trim()).toBe(
      "01.03.2026",
    );
    expect(container.textContent).not.toContain("2026-03-01");
  });

  it("échéance `31.03.2026`, absente ⇒ `—` (mutation M5 : site `inv.dueDate`)", async () => {
    listDueDatesMock.mockResolvedValue(
      response([item(), item({ id: 6, dueDate: null })]),
    );
    const { findAllByTestId, container } = render(Page);
    const dues = await findAllByTestId("due-dates-due");
    expect(dues.map((d) => d.textContent?.trim())).toEqual(["31.03.2026", "—"]);
    expect(container.textContent).not.toContain("2026-03-31");
  });

  it("« Payée le » `10.04.2026`, non payée ⇒ `—` (mutation M5 : site `inv.paidAt`)", async () => {
    listDueDatesMock.mockResolvedValue(
      response([
        item({ paidAt: "2026-04-10T09:30:00", amountDue: "0.00" }),
        item({ id: 6 }),
      ]),
    );
    const { findAllByTestId, container } = render(Page);
    const paid = await findAllByTestId("due-dates-paid-at");
    expect(paid.map((d) => d.textContent?.trim())).toEqual(["10.04.2026", "—"]);
    expect(container.textContent).not.toContain("2026-04-10");
  });
});

// Story v0174-correctifs-3 (#889, AC-3.6, site 10 ; AC-3.8, f) — à 00 h 30 le 5 novembre à
// Zurich : le CSV exporté porte la date du 5 ; une date de règlement (minuit) reste la sienne.
describe("échéancier — date du jour locale (#889)", () => {
  pinClock();

  it("le fichier exporté s'appelle echeancier-2026-11-05.csv (site 10)", async () => {
    exportDueDatesCsvMock.mockResolvedValue(new Blob(["a;b\r\n"], { type: "text/csv" }));
    vi.stubGlobal("URL", {
      createObjectURL: vi.fn().mockReturnValue("blob:http://localhost/x"),
      revokeObjectURL: vi.fn(),
    });
    const names: string[] = [];
    const click = vi
      .spyOn(HTMLAnchorElement.prototype, "click")
      .mockImplementation(function (this: HTMLAnchorElement) {
        names.push(this.download);
      });
    const { findByText } = render(Page);
    await fireEvent.click(await findByText("Exporter CSV"));
    await waitFor(() => expect(names).toEqual(["echeancier-2026-11-05.csv"]));
    click.mockRestore();
    // `URL` reste remplacé : la page révoque l'URL objet 5 s plus tard (minuterie réelle).
  });

  it("« Payée le » d'une date à minuit reste `04.11.2026` (f, conforme)", async () => {
    listDueDatesMock.mockResolvedValue(
      response([item({ paidAt: "2026-11-04T00:00:00", amountDue: "0.00" })]),
    );
    const { findAllByTestId } = render(Page);
    const paid = await findAllByTestId("due-dates-paid-at");
    expect(paid.map((d) => d.textContent?.trim())).toEqual(["04.11.2026"]);
  });
});

describe("échéancier — une date en cours de frappe (Story 33-4)", () => {
  it("l'année tapée n'interroge pas, ne notifie rien, ne vide ni la liste ni les totaux (mutation : valeur appliquée sans contrôle)", async () => {
    const { findAllByTestId, container } = render(Page);
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalled());
    await waitFor(() =>
      expect(container.querySelector("#dd-due-before")).not.toBeNull(),
    );
    const input = container.querySelector("#dd-due-before") as HTMLInputElement;
    const avant = listDueDatesMock.mock.calls.length;
    for (const v of ["0002-12-31", "0020-12-31", "0202-12-31"]) {
      await fireEvent.input(input, { target: { value: v } });
      expect(input.value).toBe(v);
    }
    await new Promise((r) => setTimeout(r, 0));
    expect(listDueDatesMock.mock.calls.length).toBe(avant);
    expect(vi.mocked(notifyError)).not.toHaveBeenCalled();
    expect((await findAllByTestId("due-dates-date")).length).toBeGreaterThan(0);

    await fireEvent.input(input, { target: { value: "2026-12-31" } });
    await waitFor(() =>
      expect(listDueDatesMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ dueBefore: "2026-12-31" }),
      ),
    );
    await fireEvent.input(input, { target: { value: "0202-12-31" } });
    await fireEvent.blur(input);
    expect(input.value).toBe("2026-12-31");
  });
});

// Revue P1 de la 33-6 (E-4 = A-4) : le même geste, depuis l'échéancier.
describe("échéancier — règlement à l'issue inconnue", () => {
  async function regler() {
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    return r;
  }

  beforeEach(() => {
    settleMock.mockReset();
  });

  it("sans réponse : le dialogue se ferme, la liste est relue, l'issue est dite et nomme la facture", async () => {
    settleMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const r = await regler();
    const avis = await r.findByTestId("due-dates-settle-unknown");
    expect(avis.textContent).toContain("F-2026-005");
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    await waitFor(() => expect(listDueDatesMock.mock.calls.length).toBeGreaterThan(1));
    await waitFor(() =>
      expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false),
    );
  });

  it("un 503 à l'instant du commit vaut issue inconnue : dialogue fermé, liste relue (P2-2)", async () => {
    settleMock.mockRejectedValue({ code: "SERVICE_UNAVAILABLE", status: 503, message: "Base." });
    const r = await regler();
    await r.findByTestId("due-dates-settle-unknown");
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    await waitFor(() => expect(listDueDatesMock.mock.calls.length).toBeGreaterThan(1));
  });

  it("l'avis nomme la facture réglée ; pendant l'envoi, aucune autre ne s'ouvre (P2-3, 116-4a)", async () => {
    listDueDatesMock.mockResolvedValue(
      response([item(), item({ id: 6, invoiceNumber: "F-2026-006" })]),
    );
    let rejeter: (err: unknown) => void = () => {};
    settleMock.mockReturnValue(new Promise((_, reject) => (rejeter = reject)));
    const r = await regler();
    expect((r.getByTestId("due-dates-settle-6") as HTMLButtonElement).matches(":disabled")).toBe(true);
    rejeter({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const avis = await r.findByTestId("due-dates-settle-unknown");
    expect(avis.textContent).toContain("F-2026-005");
    expect(avis.textContent).not.toContain("F-2026-006");
  });

  it("relecture en échec : la liste vidée n'offre aucun geste, Relire la rétablit", async () => {
    settleMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    listDueDatesMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await r.findByTestId("due-dates-settle-unknown-reread");

    listDueDatesMock.mockResolvedValue(response([item()]));
    await fireEvent.click(r.getByTestId("due-dates-settle-unknown-reread"));
    await waitFor(() =>
      expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false),
    );
    expect(r.queryByTestId("due-dates-settle-unknown-reread")).toBeNull();
    expect(r.getByTestId("due-dates-settle-unknown")).toBeTruthy();
  });

  it("un refus du serveur garde le dialogue ouvert, sans relecture", async () => {
    settleMock.mockRejectedValue({ code: "VALIDATION_ERROR", status: 400, message: "Trop-perçu." });
    const r = await regler();
    await r.findByText("Trop-perçu.");
    expect(r.getByTestId("settle-confirm")).toBeTruthy();
    expect(r.queryByTestId("due-dates-settle-unknown")).toBeNull();
  });
});

// Story 34-5 (#951) — la version de la ligne part avec le règlement ; un 409 de version
// ferme le dialogue, relit la liste, et dit que rien n'a été enregistré (C-e343-4).
describe("échéancier — règlement à une version périmée", () => {
  const conflit = { code: "OPTIMISTIC_LOCK_CONFLICT", status: 409, message: "Conflit." };

  async function regler() {
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    return r;
  }

  beforeEach(() => {
    settleMock.mockReset();
  });

  it("le règlement part avec la version de la ligne", async () => {
    settleMock.mockResolvedValue({ invoice: {}, fullySettled: false });
    await regler();
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(1));
    expect(settleMock.mock.calls[0][0]).toBe(5);
    expect(settleMock.mock.calls[0][1]).toMatchObject({ version: 3 });
  });

  it("409 : dialogue fermé, liste relue, l'avis nomme la facture et dit « non enregistré » (M4, M5)", async () => {
    settleMock.mockRejectedValue(conflit);
    const r = await regler();
    const avis = await r.findByTestId("due-dates-settle-conflict");
    expect(avis.getAttribute("role")).toBe("alert");
    expect(avis.textContent).toContain("F-2026-005");
    expect(avis.textContent).toContain("n’a pas été enregistré");
    expect(avis.textContent).not.toContain("n’est pas connue");
    expect(r.queryByTestId("due-dates-settle-unknown")).toBeNull();
    await waitFor(() => expect(r.queryByTestId("settle-confirm")).toBeNull());
    await waitFor(() => expect(listDueDatesMock.mock.calls.length).toBeGreaterThan(1));
    await waitFor(() =>
      expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false),
    );
    expect(r.queryByTestId("due-dates-settle-conflict-reread")).toBeNull();
  });

  it("revue P1 (E1-7) : après un conflit relu, le règlement suivant part avec la version de la ligne relue", async () => {
    listDueDatesMock
      .mockResolvedValueOnce(response([item()]))
      .mockResolvedValue(response([item({ version: 4 })]));
    settleMock.mockRejectedValueOnce(conflit);
    const r = await regler();
    await r.findByTestId("due-dates-settle-conflict");
    await waitFor(() =>
      expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false),
    );
    settleMock.mockResolvedValueOnce({ invoice: {}, fullySettled: false });
    await fireEvent.click(r.getByTestId("due-dates-settle-5"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(2));
    expect(settleMock.mock.calls[0][1]).toMatchObject({ version: 3 });
    expect(settleMock.mock.calls[1][1]).toMatchObject({ version: 4 });
  });

  // Revue P1 (A1-2). Sur l'échéancier, `conflict-blocked` ne coexiste jamais avec une ligne
  // affichée : la liste est masquée pendant la relecture (`{#if loading}`), vidée si elle
  // échoue, et un chargement réussi lève l'état (C-e345-10). La garantie qui compte — aucun
  // « Régler » sur une liste qui n'a pas été relue — se prouve donc par l'absence du geste ;
  // le `disabled` de `settleBlocked` n'y est pas observable (mutation M7, équivalente).
  it("revue P1 (A1-2) et P2 (B2-1) : pendant la relecture d'après un 409, aucun « Régler », et l'avis dit « en cours », non « échoué »", async () => {
    let rendre: (v: unknown) => void = () => {};
    listDueDatesMock
      .mockResolvedValueOnce(response([item()]))
      .mockReturnValue(new Promise((resolve) => (rendre = resolve)));
    settleMock.mockRejectedValue(conflit);
    const r = await regler();
    await waitFor(() =>
      expect(r.getByTestId("due-dates-settle-conflict").textContent).toContain(
        "Relecture de la liste en cours",
      ),
    );
    const enCours = r.getByTestId("due-dates-settle-conflict").textContent ?? "";
    expect(enCours).toContain("F-2026-005");
    expect(enCours).not.toContain("n’a pas pu être relue");
    expect(r.queryByTestId("due-dates-settle-conflict-reread")).toBeNull();
    expect(r.queryByTestId("due-dates-settle-5")).toBeNull();
    rendre(response([item({ version: 4 })]));
    await waitFor(() =>
      expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false),
    );
    expect(r.getByTestId("due-dates-settle-conflict").textContent).toContain(
      "La liste a été relue",
    );
  });

  it("revue P1 (E1-5) : une relecture supplantée par un filtre réussi lève l'état bloquant", async () => {
    let rendreRelecture: (v: unknown) => void = () => {};
    listDueDatesMock
      .mockResolvedValueOnce(response([item()]))
      .mockReturnValueOnce(new Promise((resolve) => (rendreRelecture = resolve)))
      .mockResolvedValue(response([item({ version: 4 })]));
    settleMock.mockRejectedValue(conflit);
    const r = await regler();
    await r.findByTestId("due-dates-settle-conflict");
    // Pendant la relecture, un autre filtre part et réussit : il la supplante.
    await fireEvent.click(r.getByRole("tab", { name: "Toutes" }));
    await waitFor(() =>
      expect(r.getByTestId("due-dates-settle-conflict").textContent).toContain(
        "La liste a été relue",
      ),
    );
    expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false);
    // La relecture supplantée qui rend enfin sa réponse ne change plus rien.
    rendreRelecture(response([item({ version: 3 })]));
    await waitFor(() =>
      expect(r.getByTestId("due-dates-settle-conflict").textContent).toContain(
        "La liste a été relue",
      ),
    );
  });

  it("revue P3 (C3-1) : une relecture supplantée reste « en cours » jusqu'à l'issue du chargement qui l'emporte", async () => {
    let rendreRelecture: (v: unknown) => void = () => {};
    let rejeterFiltre: (e: unknown) => void = () => {};
    listDueDatesMock
      .mockResolvedValueOnce(response([item()]))
      .mockReturnValueOnce(new Promise((resolve) => (rendreRelecture = resolve)))
      .mockReturnValueOnce(new Promise((_, reject) => (rejeterFiltre = reject)));
    settleMock.mockRejectedValue(conflit);
    const r = await regler();
    await r.findByTestId("due-dates-settle-conflict");
    // Pendant la relecture, un filtre part : il la supplante, et reste en attente.
    await fireEvent.click(r.getByRole("tab", { name: "Toutes" }));
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(3));
    // La relecture supplantée rend sa réponse : la relecture n'est pas finie pour autant.
    rendreRelecture(response([item({ version: 3 })]));
    await new Promise((resolve) => setTimeout(resolve, 0));
    const pendant = r.getByTestId("due-dates-settle-conflict").textContent ?? "";
    expect(pendant).toContain("Relecture de la liste en cours");
    expect(pendant).not.toContain("n’a pas pu être relue");
    expect(r.queryByTestId("due-dates-settle-conflict-reread")).toBeNull();
    // Le chargement qui l'emporte échoue : alors seulement, l'avis d'échec et *Relire*.
    rejeterFiltre({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await r.findByTestId("due-dates-settle-conflict-reread");
    expect(r.getByTestId("due-dates-settle-conflict").textContent).toContain(
      "la liste n’a pas pu être relue",
    );
  });

  it("revue P4 : une relecture supplantée par un filtre qui réussit reste « en cours », puis passe à « relue »", async () => {
    let rendreRelecture: (v: unknown) => void = () => {};
    let rendreFiltre: (v: unknown) => void = () => {};
    listDueDatesMock
      .mockResolvedValueOnce(response([item()]))
      .mockReturnValueOnce(new Promise((resolve) => (rendreRelecture = resolve)))
      .mockReturnValueOnce(new Promise((resolve) => (rendreFiltre = resolve)));
    settleMock.mockRejectedValue(conflit);
    const r = await regler();
    await r.findByTestId("due-dates-settle-conflict");
    await fireEvent.click(r.getByRole("tab", { name: "Toutes" }));
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(3));
    rendreRelecture(response([item({ version: 3 })]));
    await new Promise((resolve) => setTimeout(resolve, 0));
    const pendant = r.getByTestId("due-dates-settle-conflict").textContent ?? "";
    expect(pendant).toContain("Relecture de la liste en cours");
    expect(r.queryByTestId("due-dates-settle-conflict-reread")).toBeNull();
    // Le chargement qui l'emporte réussit : l'état se lève, la ligne relue est offerte.
    rendreFiltre(response([item({ version: 4 })]));
    await waitFor(() =>
      expect(r.getByTestId("due-dates-settle-conflict").textContent).toContain(
        "La liste a été relue",
      ),
    );
    expect(r.queryByTestId("due-dates-settle-conflict-reread")).toBeNull();
    expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false);
  });

  it("409 puis liste illisible : `conflict-blocked`, puis « Relire » mène au conflit, non à l'issue inconnue", async () => {
    settleMock.mockRejectedValue(conflit);
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    listDueDatesMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));

    await r.findByTestId("due-dates-settle-conflict-reread");
    const bloque = r.getByTestId("due-dates-settle-conflict");
    expect(bloque.textContent).toContain("F-2026-005");
    expect(bloque.textContent).toContain("la liste n’a pas pu être relue");
    expect(bloque.textContent).not.toContain("n’est pas connue");
    expect(r.queryByTestId("due-dates-settle-unknown")).toBeNull();

    listDueDatesMock.mockResolvedValue(response([item({ version: 4 })]));
    await fireEvent.click(r.getByTestId("due-dates-settle-conflict-reread"));
    await waitFor(() =>
      expect((r.getByTestId("due-dates-settle-5") as HTMLButtonElement).disabled).toBe(false),
    );
    const relu = r.getByTestId("due-dates-settle-conflict");
    expect(relu.textContent).toContain("La liste a été relue");
    expect(relu.textContent).not.toContain("n’est pas connue");
    expect(r.queryByTestId("due-dates-settle-conflict-reread")).toBeNull();

    // Le règlement suivant part avec la version relue.
    settleMock.mockReset();
    settleMock.mockResolvedValue({ invoice: {}, fullySettled: false });
    await fireEvent.click(r.getByTestId("due-dates-settle-5"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(1));
    expect(settleMock.mock.calls[0][1]).toMatchObject({ version: 4 });
  });
});

// Story 58-5 (#253) — l'onglet de statut sélectionné est lisible au seuil AA : fond
// `bg-primary` (#1e40af) et texte `text-primary-foreground` (blanc), 8,72:1 ; jamais le fond
// `bg-primary-light` (#3b82f6, 3,98:1 sous le texte foncé). Garde de classe : la valeur
// calculée est mesurée par `email-templates.spec.ts` (E2E) ; la recette en fait la capture.
// Mutation : remettre `class:bg-primary-light` à `+page.svelte:498`.
describe("échéancier — onglet de statut sélectionné (#253)", () => {
  it("l'onglet sélectionné porte bg-primary et text-primary-foreground, non bg-primary-light ; un onglet non sélectionné ne les porte pas", async () => {
    const r = render(Page);
    await r.findByTestId("due-dates-amount-due");
    const onglets = r.getAllByRole("tab");
    expect(onglets.length).toBe(4);
    const choisis = onglets.filter((o) => o.getAttribute("aria-selected") === "true");
    expect(choisis.length).toBe(1);
    expect(choisis[0].classList.contains("bg-primary")).toBe(true);
    expect(choisis[0].classList.contains("text-primary-foreground")).toBe(true);
    expect(choisis[0].classList.contains("bg-primary-light")).toBe(false);
    for (const o of onglets.filter((o) => o.getAttribute("aria-selected") !== "true")) {
      expect(o.classList.contains("bg-primary")).toBe(false);
      expect(o.classList.contains("text-primary-foreground")).toBe(false);
    }
  });
});

// Story 71-4 (#1232) — le libellé « Contact » du filtre désigne son champ (`dd-contact`).
describe("échéancier — libellé Contact relié au champ (Story 71-4, #1232)", () => {
  it("getByLabelText(« Contact ») désigne le champ du filtre (le rouge se prouve en retirant l’`id`)", async () => {
    const { findByTestId, getByLabelText } = render(Page);
    await findByTestId("due-dates-amount-due");
    const champ = getByLabelText("Contact") as HTMLInputElement;
    expect(champ.id).toBe("dd-contact");
    expect(champ.getAttribute("placeholder")).toBe("Tous les contacts");
  });
});

// Story 90-1 (#1874, AC 6) — l'en-tête « Total TTC » trie sur le TTC (`TotalTtc`), et
// l'export CSV reçoit le même `sortBy` ; le serveur ordonne le fichier comme la
// liste (108-7, #1929).
describe("échéancier — le tri de la colonne Total TTC (90-1, #1874)", () => {
  const urlParDefaut = page.url;
  /** L'adresse simulée de la page (`page` est le double de `$app/state`). */
  const adresse = (u: string) => new URL(u) as typeof page.url;
  afterEach(() => {
    page.url = urlParDefaut;
    vi.unstubAllGlobals();
  });

  it("clic sur « Total TTC » : la liste et l'export CSV partent avec `sortBy: 'TotalTtc'` (mutation : `toggleSort('TotalAmount')`)", async () => {
    exportDueDatesCsvMock.mockResolvedValue(new Blob(["a;b\r\n"], { type: "text/csv" }));
    const { findByTestId, getByText, findByText } = render(Page);
    await findByTestId("due-dates-amount-due");
    await fireEvent.click(getByText("Total TTC", { exact: true }));
    await waitFor(() =>
      expect(listDueDatesMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ sortBy: "TotalTtc" }),
      ),
    );
    vi.stubGlobal("URL", {
      createObjectURL: vi.fn().mockReturnValue("blob:http://localhost/x"),
      revokeObjectURL: vi.fn(),
    });
    const click = vi
      .spyOn(HTMLAnchorElement.prototype, "click")
      .mockImplementation(() => {});
    await fireEvent.click(await findByText("Exporter CSV"));
    await waitFor(() =>
      expect(exportDueDatesCsvMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ sortBy: "TotalTtc" }),
      ),
    );
    click.mockRestore();
  });

  it("clic deux fois sur « Client » : l'export part avec `sortBy: 'ContactName'` et `sortDirection: 'Desc'` (108-7, #1929)", async () => {
    exportDueDatesCsvMock.mockResolvedValue(new Blob(["a;b\r\n"], { type: "text/csv" }));
    const { findByTestId, findByText } = render(Page);
    await findByTestId("due-dates-amount-due");
    const entete = await findByTestId("due-dates-sort-contact");
    await fireEvent.click(entete);
    await fireEvent.click(await findByTestId("due-dates-sort-contact"));
    vi.stubGlobal("URL", {
      createObjectURL: vi.fn().mockReturnValue("blob:http://localhost/x"),
      revokeObjectURL: vi.fn(),
    });
    const click = vi
      .spyOn(HTMLAnchorElement.prototype, "click")
      .mockImplementation(() => {});
    await fireEvent.click(await findByText("Exporter CSV"));
    await waitFor(() =>
      expect(exportDueDatesCsvMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ sortBy: "ContactName", sortDirection: "Desc" }),
      ),
    );
    click.mockRestore();
  });

  it("un favori `?sortBy=TotalAmount` retombe sur le tri par défaut (`DueDate`)", async () => {
    page.url = adresse("http://localhost/invoices/due-dates?sortBy=TotalAmount");
    const { findByTestId } = render(Page);
    await findByTestId("due-dates-amount-due");
    expect(listDueDatesMock).toHaveBeenLastCalledWith(
      expect.objectContaining({ sortBy: "DueDate" }),
    );
  });

  it("un favori `?sortBy=TotalTtc` est conservé", async () => {
    page.url = adresse("http://localhost/invoices/due-dates?sortBy=TotalTtc&sortDirection=Desc");
    const { findByTestId } = render(Page);
    await findByTestId("due-dates-amount-due");
    expect(listDueDatesMock).toHaveBeenLastCalledWith(
      expect.objectContaining({ sortBy: "TotalTtc", sortDirection: "Desc" }),
    );
  });
});

// Story 98-8 (#2060) — le tri de l'échéancier se fait au clavier : quatre en-têtes boutons
// (`Table.SortHead`), `aria-sort`, et le focus rendu au bouton trié une fois la liste relue
// (le tableau reste masqué pendant la relecture : « aucun Régler sur une liste non relue »).
describe("échéancier — le tri au clavier (98-8, #2060)", () => {
  const COLONNES = [
    ["due-dates-sort-date", "Date"],
    ["due-dates-sort-due-date", "DueDate"],
    ["due-dates-sort-contact", "ContactName"],
    ["due-dates-sort-total", "TotalTtc"],
  ] as const;
  const urlParDefaut = page.url;
  afterEach(() => {
    page.url = urlParDefaut;
  });

  /** Une lecture retenue : la page attend `livrer`. */
  function retenir() {
    let livrer: (v: unknown) => void = () => {};
    const p = new Promise((resolve) => (livrer = resolve));
    return { p, livrer };
  }

  const sens = (container: HTMLElement) =>
    [...container.querySelectorAll("th")].map((th) => th.getAttribute("aria-sort"));

  it("les quatre en-têtes triables sont des boutons, aucun <th> n'a de onclick (mutation : `<th onclick>` remis)", async () => {
    const { findByTestId, container } = render(Page);
    await findByTestId("due-dates-date");
    for (const [id] of COLONNES) {
      const b = container.querySelector(`[data-testid="${id}"]`) as HTMLElement;
      expect(b.tagName).toBe("BUTTON");
      expect(b.closest("th")).not.toBeNull();
    }
    // En Svelte 5 un `onclick` ne pose aucun attribut : `th[onclick]` ne trouverait jamais rien. On exige
    // plutôt que chaque en-tête triable (`th[aria-sort]`) contienne un vrai bouton ; la garde
    // `tableaux-inventory` compte, elle, les `onclick` posés sur un `<th>` dans le source.
    const triables = [...container.querySelectorAll("th[aria-sort]")];
    expect(triables.length).toBe(COLONNES.length);
    for (const th of triables) expect(th.querySelector("button")).not.toBeNull();
  });

  it("`aria-sort` dit la colonne et le sens ; le sens de départ est celui d'aujourd'hui (mutation : `aria-sort` sur la mauvaise colonne, `sortOf` inversé)", async () => {
    const { findByTestId, container, getByTestId } = render(Page);
    await findByTestId("due-dates-date");
    // Tri par défaut : Échéance croissante. Neuf colonnes : Date, Échéance, N°, Client, Total, …
    expect(sens(container)).toEqual([
      "none", "ascending", null, "none", "none", null, null, null, null,
    ]);
    await fireEvent.click(getByTestId("due-dates-sort-total"));
    await waitFor(() =>
      expect(listDueDatesMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ sortBy: "TotalTtc", sortDirection: "Desc", offset: 0 }),
      ),
    );
    await findByTestId("due-dates-date");
    expect(sens(container)).toEqual([
      "none", "none", null, "none", "descending", null, null, null, null,
    ]);
  });

  it("`Entrée` sur un en-tête trie, un second appui inverse le sens (mutation : `onsort` non branché)", async () => {
    const { findByTestId, getByTestId } = render(Page);
    await findByTestId("due-dates-date");
    const bouton = getByTestId("due-dates-sort-contact");
    bouton.focus();
    // jsdom : `Entrée` sur un bouton produit un clic ; on le simule par `click`.
    await fireEvent.click(bouton);
    await waitFor(() =>
      expect(listDueDatesMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ sortBy: "ContactName", sortDirection: "Asc" }),
      ),
    );
    await findByTestId("due-dates-date");
    await fireEvent.click(getByTestId("due-dates-sort-contact"));
    await waitFor(() =>
      expect(listDueDatesMock).toHaveBeenLastCalledWith(
        expect.objectContaining({ sortBy: "ContactName", sortDirection: "Desc" }),
      ),
    );
  });

  it("AC1-bis — après un tri, le focus est sur le bouton de l'en-tête trié une fois la liste relue ; la liste reste masquée pendant la relecture (mutation : restauration du focus retirée)", async () => {
    const { findByTestId, getByTestId, queryByTestId, container } = render(Page);
    await findByTestId("due-dates-date");
    const ancien = getByTestId("due-dates-sort-contact");
    ancien.focus();
    const lecture = retenir();
    listDueDatesMock.mockReturnValueOnce(lecture.p);
    await fireEvent.click(ancien);
    await waitFor(() => expect(container.textContent).toContain("Chargement…"));
    expect(queryByTestId("due-dates-settle-5")).toBeNull();
    lecture.livrer(response([item()]));
    await waitFor(() => expect(queryByTestId("due-dates-settle-5")).not.toBeNull());
    await waitFor(() => expect(document.activeElement).toBe(getByTestId("due-dates-sort-contact")));
    // Le tableau a été remonté : c'est un autre nœud.
    expect(document.activeElement).not.toBe(ancien);
  });

  it("AC1-bis — un filtre qui remplace la relecture d'un tri ne déplace pas le focus (mutation : mémoire vidée après le focus seulement, `ok` ignoré)", async () => {
    const { findByTestId, getByTestId, getByText } = render(Page);
    await findByTestId("due-dates-date");
    const lectureTri = retenir();
    const lectureFiltre = retenir();
    listDueDatesMock
      .mockReturnValueOnce(lectureTri.p)
      .mockReturnValueOnce(lectureFiltre.p);
    await fireEvent.click(getByTestId("due-dates-sort-contact"));
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(2));
    await fireEvent.click(getByText("Toutes"));
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(3));
    // Le filtre d'abord, puis le tri.
    lectureFiltre.livrer(response([item()]));
    await findByTestId("due-dates-date");
    lectureTri.livrer(response([item()]));
    await new Promise((r) => setTimeout(r, 20));
    await tick();
    expect(document.activeElement).not.toBe(getByTestId("due-dates-sort-contact"));
  });

  it("un tri ne lance qu'une lecture de plus (mutation : `sortFocusCol` passée en `$state`)", async () => {
    const { findByTestId, getByTestId } = render(Page);
    await findByTestId("due-dates-date");
    const avant = listDueDatesMock.mock.calls.length;
    await fireEvent.click(getByTestId("due-dates-sort-total"));
    await findByTestId("due-dates-date");
    await new Promise((r) => setTimeout(r, 20));
    expect(listDueDatesMock.mock.calls.length).toBe(avant + 1);
  });
});

// Story 116-4a (#2277) — le règlement se saisit dans un panneau de la page : rien d'autre ne s'ouvre pendant
// l'envoi (Échap et *Annuler* sans effet, *Régler* éteint), ce qui remplace les cas de la 119-3 (#1007, #963).
const montant = () => document.getElementById("settle-amount") as HTMLInputElement | null;
const souffler = () => new Promise((ok) => setTimeout(ok, 30));
const eteint = (el: Element | null) => el !== null && el.matches(":disabled");
type Issue = { ok: (v: unknown) => void; ko: (e: unknown) => void };

/** L'échéancier à deux factures, le panneau de la première ouvert. */
async function panneauOuvert() {
  listDueDatesMock.mockReset();
  listDueDatesMock.mockResolvedValue(
    response([item(), item({ id: 6, invoiceNumber: "F-2026-006", amountDue: "50.00" })]),
  );
  const r = render(Page);
  const regler = await r.findByTestId("due-dates-settle-5");
  regler.focus();
  await fireEvent.click(regler);
  await r.findByTestId("settle-panel");
  return r;
}

/** Le règlement de la première, envoyé et retenu. */
async function aEnvoyee() {
  let fin!: Issue;
  settleMock.mockReset();
  settleMock.mockReturnValue(new Promise((ok, ko) => (fin = { ok, ko })));
  const r = await panneauOuvert();
  await fireEvent.change(r.getByTestId("settle-type"), { target: { value: "internal_account" } });
  await choisirCompte();
  await fireEvent.click(r.getByTestId("settle-confirm"));
  await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(1));
  return { r, fin };
}

const RESEAU = { code: "NETWORK_ERROR", status: 0, message: "x" };
const CONFLIT = { code: "OPTIMISTIC_LOCK_CONFLICT", status: 409, message: "x" };

describe("échéancier — le panneau de règlement (116-4a, #2277)", () => {
  it("*Régler* ouvre un panneau dans la page, focus au premier champ, sans erreur (AC-1, AC-3)", async () => {
    const r = await panneauOuvert();
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    await waitFor(() => expect(document.activeElement?.id).toBe("settle-type"));
    expect(document.querySelector('[id^="settle-"][id$="-error"]')).toBeNull();
    // Sous l'en-tête, au-dessus du contenu.
    const avant = (a: Element, b: Element) =>
      Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
    expect(avant(r.container.querySelector("h1")!, r.getByTestId("settle-panel"))).toBe(true);
    expect(avant(r.getByTestId("settle-panel"), r.getByTestId("due-dates-export-csv"))).toBe(true);
  });

  // MUTATION : un des deux `fieldset` retiré ; `disabled` non rendu à la fermeture.
  it("panneau ouvert, chaque geste de la liste close est éteint et la phrase le dit ; fermé, il revient (AC-8)", async () => {
    vi.mocked(getContact).mockRejectedValueOnce({ code: "INTERNAL_ERROR", status: 500, message: "x" });
    const urlParDefaut = page.url;
    page.url = new URL("http://localhost/invoices/due-dates?contactId=7&offset=20") as typeof page.url;
    try {
      listDueDatesMock.mockResolvedValue({
        ...response([item(), item({ id: 6, invoiceNumber: "F-2026-006" })]),
        total: 60,
      });
      const r = render(Page);
      await r.findByTestId("due-dates-settle-5");
      const gestes = (): [string, Element | null][] => [
        ["régler 5", r.queryByTestId("due-dates-settle-5")],
        ["régler 6", r.queryByTestId("due-dates-settle-6")],
        ["recherche", document.getElementById("dd-search")],
        ["contact", document.getElementById("dd-contact")],
        ["échéance avant", document.getElementById("dd-due-before")],
        ["tous les contacts", r.queryByTestId("due-dates-contact-unread-clear")],
        ["export", r.queryByTestId("due-dates-export-csv")],
        ...r.getAllByRole("tab").map((o): [string, Element] => [`onglet ${o.textContent?.trim()}`, o]),
        ...["date", "due-date", "contact", "total"].map((c): [string, Element | null] => [
          `tri ${c}`,
          r.queryByTestId(`due-dates-sort-${c}`),
        ]),
        ["précédent", r.getByText("Précédent").closest("button")],
        ["suivant", r.getByText("Suivant").closest("button")],
      ];
      const eteints = () => gestes().filter(([, el]) => eteint(el)).map(([nom]) => nom);
      expect(gestes()).toHaveLength(17);
      expect(eteints()).toEqual([]);
      expect(r.queryByTestId("settle-panel-open-note")).toBeNull();

      await fireEvent.click(r.getByTestId("due-dates-settle-5"));
      await r.findByTestId("settle-panel");
      expect(eteints()).toEqual(gestes().map(([nom]) => nom));
      expect(r.getByTestId("settle-panel-open-note").textContent?.trim()).not.toBe("");
      expect(r.getByTestId("due-dates-settle-6").getAttribute("aria-describedby")).toBe(
        r.getByTestId("settle-panel-open-note").id,
      );
      // Les liens et les lectures restent.
      expect(r.getByText("F-2026-006").closest("a")?.getAttribute("href")).toBe("/invoices/6");
      expect(r.getByTestId("due-dates-link-reminders").hasAttribute("disabled")).toBe(false);

      await fireEvent.click(r.getByTestId("settle-cancel"));
      await waitFor(() => expect(eteints()).toEqual([]));
      expect(r.queryByTestId("settle-panel-open-note")).toBeNull();
    } finally {
      page.url = urlParDefaut;
    }
  });

  // MUTATION : le `fieldset` englobe l'avis d'échec de lecture.
  it("liste illisible derrière le panneau : son *Réessayer* reste actif", async () => {
    const r = render(Page);
    await r.findByTestId("due-dates-settle-5");
    listDueDatesMock.mockRejectedValue(RESEAU);
    // Une recherche tapée juste avant l'ouverture part à l'ouverture, et échoue.
    await fireEvent.input(document.getElementById("dd-search")!, { target: { value: "Cli" } });
    await fireEvent.click(r.getByTestId("due-dates-settle-5"));
    const reessayer = await r.findByTestId("due-dates-retry");
    expect(r.getByTestId("settle-panel")).toBeTruthy();
    expect(eteint(reessayer)).toBe(false);
  });

  // MUTATION : la recherche en attente laissée partir plus tard — la garde de départ poserait sa question.
  it("une recherche tapée juste avant l'ouverture part aussitôt, et rien ensuite", async () => {
    const r = render(Page);
    await r.findByTestId("due-dates-settle-5");
    vi.mocked(goto).mockClear();
    await fireEvent.input(document.getElementById("dd-search")!, { target: { value: "Cli" } });
    await fireEvent.click(r.getByTestId("due-dates-settle-5"));
    // Bien avant les 300 ms d'attente de la recherche.
    await souffler();
    expect(goto).toHaveBeenCalledTimes(1);
    expect(listDueDatesMock).toHaveBeenLastCalledWith(expect.objectContaining({ search: "Cli" }));
    await new Promise((ok) => setTimeout(ok, 350));
    expect(goto).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["*Annuler*", (r: Awaited<ReturnType<typeof panneauOuvert>>) => fireEvent.click(r.getByTestId("settle-cancel"))],
    ["Échap", () => fireEvent.keyDown(montant()!, { key: "Escape" })],
  ])("%s : fermé, focus au bouton d'ouverture (AC-2)", async (_nom, fermer) => {
    const r = await panneauOuvert();
    await waitFor(() => expect(document.activeElement?.id).toBe("settle-type"));
    await fermer(r);
    await waitFor(() => expect(montant()).toBeNull());
    await waitFor(() => expect(document.activeElement).toBe(r.getByTestId("due-dates-settle-5")));
  });

  // MUTATION : focus rendu avant la relecture ; au bouton éteint.
  it("règlement partiel : focus au bouton de la ligne, une fois la liste relue (AC-2)", async () => {
    const { r, fin } = await aEnvoyee();
    let rendre!: (v: unknown) => void;
    listDueDatesMock.mockReturnValueOnce(new Promise((ok) => (rendre = ok)));
    fin.ok({ fullySettled: false });
    await waitFor(() => expect(montant()).toBeNull());
    await souffler();
    expect(r.queryByTestId("due-dates-settle-5")).toBeNull();
    rendre(response([item({ version: 4 })]));
    await waitFor(() => expect(document.activeElement).toBe(r.getByTestId("due-dates-settle-5")));
  });

  // MUTATION : après une issue inconnue ou un conflit, focus au bouton relu.
  it.each([
    ["facture soldée, sortie de la liste", { ok: { fullySettled: true } }, [item({ id: 6 })]],
    ["issue inconnue", { ko: RESEAU }, [item()]],
    ["conflit de version", { ko: CONFLIT }, [item({ version: 4 })]],
  ] as [string, { ok?: unknown; ko?: unknown }, DueDateItem[]][])(
    "%s : focus au titre, une fois la liste relue (AC-2)",
    async (_nom, issue, relue) => {
      const { r, fin } = await aEnvoyee();
      let rendre!: (v: unknown) => void;
      listDueDatesMock.mockReturnValueOnce(new Promise((ok) => (rendre = ok)));
      if (issue.ko) fin.ko(issue.ko);
      else fin.ok(issue.ok);
      await waitFor(() => expect(montant()).toBeNull());
      rendre(response(relue));
      const titre = r.container.querySelector("h1");
      await waitFor(() => expect(document.activeElement).toBe(titre));
      await r.findByTestId("due-dates-date");
      await souffler();
      expect(document.activeElement).toBe(titre);
      expect(notifyError).not.toHaveBeenCalled();
    },
  );

  // MUTATION : *Régler* actif pendant l'envoi ; deux envois.
  it("pendant l'envoi, ni Échap, ni *Annuler*, ni une autre facture, ni un second clic (AC-7)", async () => {
    const { r } = await aEnvoyee();
    await fireEvent.keyDown(montant()!, { key: "Escape" });
    r.getByTestId("settle-cancel").click();
    r.getByTestId("settle-confirm").click();
    r.getByTestId("due-dates-settle-6").click();
    await souffler();
    expect(montant()?.value).toBe("68.10");
    expect(settleMock).toHaveBeenCalledTimes(1);
    expect(settleMock.mock.calls[0][0]).toBe(5);
  });

  // MUTATION : sujet non passé au panneau (revue P1, M2) ; deux loyers identiques ne se distinguent que là.
  it("le titre du panneau nomme la facture et le client de la ligne cliquée", async () => {
    listDueDatesMock.mockReset();
    listDueDatesMock.mockResolvedValue(
      response([item(), item({ id: 6, invoiceNumber: "F-2026-006", contactName: "Locataire B" })]),
    );
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-6"));
    const panneau = await r.findByTestId("settle-panel");
    expect(panneau.querySelector("h2")?.textContent?.trim()).toBe(
      "Enregistrer un règlement — F-2026-006 · Locataire B",
    );
  });

  // MUTATION : la fin d'une relecture supplantée donne l'envoi suivant pour fini.
  it("une relecture supplantée qui finit pendant l'envoi suivant ne le rouvre pas", async () => {
    const { r, fin } = await aEnvoyee();
    let rendre!: (v: unknown) => void;
    listDueDatesMock.mockReturnValueOnce(new Promise((ok) => (rendre = ok)));
    fin.ok({ fullySettled: false });
    await waitFor(() => expect(montant()).toBeNull());
    // Un filtre l'emporte sur la relecture ; la liste, fraîche, offre de nouveau *Régler*.
    await fireEvent.click(r.getByRole("tab", { name: "Toutes" }));
    const regler = await r.findByTestId("due-dates-settle-6");
    await waitFor(() => expect(eteint(regler)).toBe(false));
    settleMock.mockReturnValueOnce(new Promise(() => {}));
    await fireEvent.click(regler);
    await fireEvent.change(r.getByTestId("settle-type"), { target: { value: "internal_account" } });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await waitFor(() => expect(settleMock).toHaveBeenCalledTimes(2));
    rendre(response([item()]));
    await souffler();
    expect(eteint(r.getByTestId("settle-confirm"))).toBe(true);
    r.getByTestId("settle-confirm").click();
    expect(settleMock).toHaveBeenCalledTimes(2);
  });

  // MUTATION : toast remis.
  it("refus du serveur : dans le panneau, une fois, sans notification ; page quittée, notification (AC-10, D4)", async () => {
    vi.mocked(notifyError).mockClear();
    const refus = { code: "VALIDATION_ERROR", status: 400, message: "Trop-perçu." };
    const a = await aEnvoyee();
    a.fin.ko(refus);
    expect((await a.r.findByTestId("settle-error")).textContent).toContain("Trop-perçu.");
    expect(notifyError).not.toHaveBeenCalled();
    cleanup();
    const b = await aEnvoyee();
    cleanup();
    b.fin.ko(refus);
    await waitFor(() => expect(notifyError).toHaveBeenCalledWith("Trop-perçu."));
    expect(notifyError).toHaveBeenCalledTimes(1);
  });

  // La page quittée ne montre plus l'avis : l'issue se notifie, comme quand une autre fenêtre le cachait (119-3).
  it.each([
    { nom: "issue inconnue", ko: RESEAU, texte: /F-2026-005 n’est pas connue.*Ouvrez la facture/ },
    { nom: "conflit de version", ko: CONFLIT, texte: /F-2026-005 n’a pas été enregistré.*Ouvrez la facture/ },
  ])("$nom, page quittée pendant l'envoi : une notification nomme la facture", async ({ ko, texte }) => {
    vi.mocked(notifyError).mockClear();
    const { fin } = await aEnvoyee();
    cleanup();
    fin.ko(ko);
    await waitFor(() => expect(notifyError).toHaveBeenCalledWith(expect.stringMatching(texte)));
    expect(notifyError).toHaveBeenCalledTimes(1);
  });
});

// Story 119-3 (#2137) — le contact du filtre ne se lit pas : le filtre reste, l'écran le dit.
describe("échéancier — filtre dont le contact ne se lit pas (119-3, #2137)", () => {
  const urlParDefaut = page.url;
  beforeEach(() => {
    page.url = new URL("http://localhost/invoices/due-dates?contactId=7&offset=20") as typeof page.url;
    vi.mocked(getContact).mockRejectedValue({ code: "INTERNAL_ERROR", status: 500, message: "x" });
    listDueDatesMock.mockReset();
  });
  afterEach(() => {
    page.url = urlParDefaut;
    vi.mocked(getContact).mockReset();
  });

  // MUTATION : oublier l'identifiant dans la lecture, dans l'adresse, ou dans l'export.
  it("la lecture, l'adresse et l'export gardent le contact ; « Voir tous les contacts » le retire", async () => {
    listDueDatesMock.mockResolvedValue({ ...response([item()]), total: 41 });
    const r = render(Page);
    expect((await r.findByTestId("due-dates-contact-unread")).textContent).toContain(
      "Le contact du filtre n'a pas pu être lu. La liste reste limitée à ses factures.",
    );
    await r.findByTestId("due-dates-date");
    expect(listDueDatesMock).toHaveBeenCalledTimes(1);
    expect(listDueDatesMock).toHaveBeenLastCalledWith(expect.objectContaining({ contactId: 7, offset: 20 }));
    expect(String(vi.mocked(goto).mock.lastCall?.[0])).toContain("contactId=7");

    exportDueDatesCsvMock.mockRejectedValueOnce(new Error("arrêt avant le téléchargement"));
    await fireEvent.click(r.getByTestId("due-dates-export-csv"));
    expect(exportDueDatesCsvMock).toHaveBeenLastCalledWith(expect.objectContaining({ contactId: 7 }));

    await fireEvent.click(r.getByTestId("due-dates-contact-unread-clear"));
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(2));
    expect(listDueDatesMock).toHaveBeenLastCalledWith(
      expect.objectContaining({ contactId: undefined, offset: 0 }),
    );
    expect(String(vi.mocked(goto).mock.lastCall?.[0])).not.toContain("contactId");
    expect(r.queryByTestId("due-dates-contact-unread")).toBeNull();
    // MUTATION : ne pas rendre le focus au champ Contact (le bouton disparaît avec l'avis).
    expect(document.activeElement?.id).toBe("dd-contact");
  });

  // MUTATION : poser l'identifiant sans regarder si un contact a été choisi pendant la lecture.
  it("un contact choisi pendant la lecture de celui de l'adresse : aucun avis quand elle échoue", async () => {
    let echouer!: (e: unknown) => void;
    vi.mocked(getContact).mockReturnValue(new Promise((_, ko) => (echouer = ko)) as never);
    vi.mocked(listContacts).mockResolvedValueOnce({ items: [{ id: 9, name: "Autre SA" }], total: 1, offset: 0, limit: 50 } as never);
    listDueDatesMock.mockResolvedValue(response([item()]));
    const r = render(Page);
    await fireEvent.focus(r.getByLabelText("Contact"));
    await fireEvent.mouseDown(await r.findByRole("option", { name: "Autre SA" }));
    echouer({ code: "INTERNAL_ERROR", status: 500, message: "x" });
    await waitFor(() =>
      expect(listDueDatesMock).toHaveBeenLastCalledWith(expect.objectContaining({ contactId: 9 })),
    );
    expect(r.queryByTestId("due-dates-contact-unread")).toBeNull();
  });
});

// Story 119-3 (#1988) — la page affichée s'est vidée : la liste revient à la dernière qui reste.
describe("échéancier — la dernière page vidée (119-3, #1988)", () => {
  const urlParDefaut = page.url;
  beforeEach(() => {
    page.url = new URL("http://localhost/invoices/due-dates?offset=20") as typeof page.url;
    listDueDatesMock.mockReset();
  });
  afterEach(() => {
    page.url = urlParDefaut;
  });
  const vide20 = () => ({ ...response([]), total: 20, offset: 20 });
  function retenir() {
    let livrer!: (v: unknown) => void;
    listDueDatesMock.mockReturnValueOnce(new Promise((ok) => (livrer = ok)));
    return (v: unknown) => livrer(v);
  }

  // MUTATION : retirer le repli ; éteindre `loading` pendant le repli.
  it("page 2 vide, total 20 : la page 1 est relue, sans jamais dire « Aucune facture »", async () => {
    listDueDatesMock.mockResolvedValueOnce(vide20());
    const livrer = retenir();
    const r = render(Page);
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(2));
    expect(listDueDatesMock).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 0 }));
    await tick();
    expect(r.container.textContent).toContain("Chargement…");
    expect(r.container.textContent).not.toContain("Aucune facture à afficher.");
    livrer({ ...response([item()]), total: 20 });
    await r.findByTestId("due-dates-date");
    expect(listDueDatesMock).toHaveBeenCalledTimes(2);
  });

  // Contre-preuve : une page vide qui EST la dernière ne se relit pas sans fin.
  it("page vide à son propre rang : une seule lecture", async () => {
    listDueDatesMock.mockResolvedValue({ ...response([]), total: 21, offset: 20 });
    const r = render(Page);
    await waitFor(() => expect(r.container.textContent).toContain("Aucune facture à afficher."));
    expect(listDueDatesMock).toHaveBeenCalledTimes(1);
  });

  // MUTATION : remettre `settleRereading` à faux pendant le repli ; lever l'état bloquant sur la page vide.
  it("issue inconnue sur la dernière ligne : pas de « Relire » pendant le repli, puis « Vérifiez »", async () => {
    settleMock.mockReset();
    settleMock.mockRejectedValue({ code: "NETWORK_ERROR", status: 0, message: "x" });
    listDueDatesMock.mockResolvedValueOnce({ ...response([item()]), total: 21, offset: 20 });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    await fireEvent.change(await r.findByTestId("settle-type"), { target: { value: "internal_account" } });
    await choisirCompte();
    listDueDatesMock.mockResolvedValueOnce(vide20());
    const livrer = retenir();
    await fireEvent.click(r.getByTestId("settle-confirm"));
    await waitFor(() => expect(listDueDatesMock).toHaveBeenCalledTimes(3));
    await tick();
    expect(r.getByTestId("due-dates-settle-unknown").textContent).not.toContain("Vérifiez son reste dû");
    expect(r.queryByTestId("due-dates-settle-unknown-reread")).toBeNull();
    livrer({ ...response([item({ id: 6 })]), total: 20 });
    await waitFor(() =>
      expect(r.getByTestId("due-dates-settle-unknown").textContent).toContain("Vérifiez son reste dû"),
    );
    expect(((await r.findByTestId("due-dates-settle-6")) as HTMLButtonElement).disabled).toBe(false);
  });
});

// Story 120-3 (#1835) — l'avis n'annonce pas l'échec d'une relecture en cours.
describe("échéancier — l'avis pendant la relecture d'une issue inconnue (120-3, #1835)", () => {
  it("en cours : le texte neutre, sans *Relire* ; en échec : l'ancien texte et *Relire* (mutation : `settleRereading` ignoré)", async () => {
    settleMock.mockReset();
    settleMock.mockRejectedValueOnce({ code: "NETWORK_ERROR", status: 0, message: "x" });
    let echouer: (e: unknown) => void = () => {};
    listDueDatesMock
      .mockResolvedValueOnce(response([item()]))
      .mockReturnValueOnce(new Promise((_, rej) => (echouer = rej)));
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    await fireEvent.change(await r.findByTestId("settle-type"), {
      target: { value: "internal_account" },
    });
    await choisirCompte();
    await fireEvent.click(r.getByTestId("settle-confirm"));

    const avis = await r.findByTestId("due-dates-settle-unknown");
    expect(avis.textContent).toContain(
      "L’issue du règlement de la facture F-2026-005 n’est pas connue. Relecture de la liste en cours…",
    );
    expect(avis.textContent).not.toContain("n’a pas pu être relue");
    expect(r.queryByTestId("due-dates-settle-unknown-reread")).toBeNull();

    echouer({ code: "NETWORK_ERROR", status: 0, message: "x" });
    await r.findByTestId("due-dates-settle-unknown-reread");
    expect(r.getByTestId("due-dates-settle-unknown").textContent).toContain("n’a pas pu être relue");
  });
});

// Story 120-3 (#2138) — un échec de lecture des comptes se lit dans la fenêtre de règlement.
describe("échéancier — les comptes du règlement non lus (120-3, #2138)", () => {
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

  it("échec, puis *Réessayer* : l'avis part, le compte est proposé, la saisie reste (mutations : `.catch` muet, prop non passée)", async () => {
    vi.mocked(listBankAccounts).mockRejectedValueOnce(new Error("réseau"));
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    expect((await r.findByTestId("settle-lists-error")).textContent).toContain(
      "Les comptes n’ont pas pu être lus",
    );
    await fireEvent.input(montant(), { target: { value: "40.00" } });
    vi.mocked(listBankAccounts).mockResolvedValueOnce([banque] as never);
    await fireEvent.click(r.getByTestId("settle-lists-retry"));
    await waitFor(() => expect(r.queryByTestId("settle-lists-error")).toBeNull());
    await waitFor(() =>
      expect((r.getByTestId("settle-bank") as HTMLSelectElement).options).toHaveLength(1),
    );
    expect(montant().value).toBe("40.00");
  });

  it("*Réessayer* en échec : l'avis revient", async () => {
    vi.mocked(listBankAccounts)
      .mockRejectedValueOnce(new Error("réseau"))
      .mockRejectedValueOnce(new Error("réseau"));
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    await fireEvent.click(await r.findByTestId("settle-lists-retry"));
    await waitFor(() => expect(listBankAccounts).toHaveBeenCalledTimes(2));
    expect(await r.findByTestId("settle-lists-error")).toBeTruthy();
  });

  it("listes lues, la banque vide : aucun avis (mutation : avis sur liste vide)", async () => {
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("due-dates-settle-5"));
    await r.findByTestId("settle-bank");
    await new Promise((res) => setTimeout(res, 0));
    expect(r.queryByTestId("settle-lists-error")).toBeNull();
  });
});
