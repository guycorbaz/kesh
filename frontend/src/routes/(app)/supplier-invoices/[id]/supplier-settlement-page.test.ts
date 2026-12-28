/**
 * La fiche facture fournisseur, côté annulation du règlement — Story 25-3-a-2 (#414).
 *
 * Premier test de cette fiche. ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 * Patron : `invoices/[id]/invoice-settlements-page.test.ts` — mocks hoistés
 * AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type { SupplierInvoiceResponse } from "$lib/features/supplier-invoices/supplier-invoices.types";

vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
vi.mock("$app/state", () => ({
  page: {
    params: { id: "9" },
    url: new URL("http://localhost/supplier-invoices/9"),
  },
}));
vi.mock("$lib/shared/utils/i18n.svelte", () => ({
  // Story 87-6c : le bandeau des avertissements (`InvoiceWarnings`) lit la locale.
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
  notifyInfo: vi.fn(),
}));
const role = { value: "Comptable" };
vi.mock("$lib/app/stores/auth.svelte", () => ({
  authState: {
    get currentUser() {
      return { role: role.value, username: "c", userId: "1" };
    },
  },
}));

const getMock = vi.fn();
const payMock = vi.fn();
const cancelSettlementMock = vi.fn();
const cancelInvoiceMock = vi.fn();
vi.mock("$lib/features/supplier-invoices/supplier-invoices.api", () => ({
  getSupplierInvoice: (id: number) => getMock(id),
  paySupplierInvoice: (id: number, req: unknown) => payMock(id, req),
  cancelSupplierInvoice: (id: number) => cancelInvoiceMock(id),
  cancelSupplierInvoiceSettlement: (id: number) => cancelSettlementMock(id),
}));
vi.mock("$lib/features/bank-accounts/bank-accounts.api", () => ({
  listBankAccounts: vi.fn(async () => []),
}));
vi.mock("$lib/features/accounts/accounts.api", () => ({
  fetchAccounts: vi.fn(async () => [
    { id: 1, number: "1000", name: "Caisse", active: true, postable: true },
  ]),
}));
// #1649 : le lien du compte de charge lit les exercices.
vi.mock("$lib/features/fiscal-years/fiscal-years.api", () => ({
  listFiscalYears: vi.fn(async () => []),
}));
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: vi.fn(async () => []),
}));
vi.mock(
  "$lib/features/imported-supplier-invoices/imported-supplier-invoices.api",
  () => ({
    downloadSupplierInvoiceSourceDocument: vi.fn(),
    // Story 30-2c — la fiche joint, détache et prévisualise le document ; ces
    // tests-ci ne touchent pas au document (`sourceDocument` absent : rien
    // n'est rendu, rien n'est appelé).
    fetchSupplierInvoiceSourceDocument: vi.fn(),
    attachSourceDocument: vi.fn(),
    detachSourceDocument: vi.fn(),
    listImported: vi.fn(async () => []),
    fetchImportedSourceDocument: vi.fn(),
  }),
);

import Page from "./+page.svelte";

function inv(
  partial: Partial<SupplierInvoiceResponse> = {},
): SupplierInvoiceResponse {
  return {
    id: 9,
    contactId: 1,
    supplierInvoiceNumber: "FF-9",
    internalNumber: null,
    status: "paid",
    invoiceDate: "2026-06-15",
    dueDate: null,
    totalAmount: "100.00",
    creditorIban: null,
    creditorQrIban: null,
    paymentReference: null,
    expectedPaymentAmount: null,
    projectId: null,
    purchaseJournalEntryId: 4,
    settlementType: "internal_account",
    settlementBankAccountId: null,
    settlementAccountId: 1,
    settlementJournalEntryId: 5,
    paidAt: "2026-06-20T00:00:00",
    version: 2,
    createdAt: "2026-06-15T00:00:00",
    lines: [],
    settlementCancellable: true,
    settlementCancelBlockedBy: null,
    settlementCancelBlockedLabel: null,
    lastConfirmedBatch: null,
    heldByConfirmedBatchId: null,
    openPaymentBatch: null,
    cancellable: true,
    cancelBlockedBy: null,
    cancelBlockedLabel: null,
    ...partial,
  };
}

let confirmSpy: ReturnType<typeof vi.spyOn>;
beforeEach(() => {
  role.value = "Comptable";
  confirmSpy = vi.spyOn(window, "confirm").mockReturnValue(true);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  confirmSpy.mockRestore();
});

describe("fiche facture fournisseur — annuler le règlement", () => {
  it("payée et annulable ⇒ le bouton, qui annule puis rouvre la facture (mutation : réponse ignorée)", async () => {
    getMock.mockResolvedValue(inv());
    cancelSettlementMock.mockResolvedValue({
      invoice: inv({
        status: "open",
        settlementJournalEntryId: null,
        paidAt: null,
        settlementCancellable: false,
        settlementCancelBlockedBy: "SUPPLIER_INVOICE_NOT_PAID",
      }),
      reversalJournalEntryId: 12,
    });
    const { findByTestId, queryByTestId } = render(Page);
    expect(
      (await findByTestId("supplier-invoice-settlement-entry")).getAttribute(
        "href",
      ),
    ).toBe("/journal-entries/5");
    await fireEvent.click(
      await findByTestId("supplier-invoice-settlement-cancel"),
    );
    await waitFor(() => expect(cancelSettlementMock).toHaveBeenCalledWith(9));
    // Revenue « validée » : le formulaire de paiement revient, le motif « non
    // payée » ne s'affiche PAS à côté de lui.
    await waitFor(() =>
      expect(queryByTestId("supplier-invoice-pay")).not.toBeNull(),
    );
    expect(
      queryByTestId("supplier-invoice-settlement-cancel-blocked"),
    ).toBeNull();
  });

  // Story 87-6c (AC-5, AC-8, AC-11) — l'annulation du paiement après la transition vers le convenu :
  // le différé remis s'affiche au bandeau, chaque côté nommé. Mutation : `warnings` non retenus.
  for (const [cas, sides, attendus] of [
    ["un côté", ["purchase"], ["Impôt préalable — "]],
    ["deux côtés (acquisition)", ["sale", "purchase"], ["Impôt sur les acquisitions — ", "Impôt préalable — "]],
  ] as const) {
    it(`annulation du paiement, ${cas} ⇒ le bandeau, côté nommé (87-6c)`, async () => {
      getMock.mockResolvedValue(inv());
      cancelSettlementMock.mockResolvedValue({
        invoice: inv({ status: "open", settlementJournalEntryId: null, paidAt: null, settlementCancellable: false }),
        reversalJournalEntryId: 12,
        warnings: sides.map((side) => ({
          code: "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
          details: { tax: "81.00", year: 2028, period: 1, side },
        })),
      });
      const { findByTestId, findAllByTestId } = render(Page);
      await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
      const avis = await findAllByTestId("invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION");
      expect(avis).toHaveLength(attendus.length);
      avis.forEach((a, i) => {
        expect(a.textContent).toMatch(new RegExp(`^${attendus[i]}Cette opération porte 81\\.00 de TVA`));
      });
    });
  }

  it("annulation du paiement sans avertissement ⇒ aucun bandeau (87-6c)", async () => {
    getMock.mockResolvedValue(inv());
    cancelSettlementMock.mockResolvedValue({
      invoice: inv({ status: "open", settlementJournalEntryId: null, paidAt: null, settlementCancellable: false }),
      reversalJournalEntryId: 12,
      warnings: [],
    });
    const { findByTestId, queryByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
    await waitFor(() => expect(cancelSettlementMock).toHaveBeenCalledWith(9));
    await waitFor(() => expect(queryByTestId("supplier-invoice-pay")).not.toBeNull());
    expect(queryByTestId("invoice-warnings")).toBeNull();
  });

  it("non annulable ⇒ le MOTIF à la place du bouton (mutation : bouton sur le seul statut)", async () => {
    getMock.mockResolvedValue(
      inv({
        settlementCancellable: false,
        settlementCancelBlockedBy: "ACCOUNT_ARCHIVED",
        settlementCancelBlockedLabel: "1000",
      }),
    );
    const { findByTestId, queryByTestId } = render(Page);
    expect(
      (await findByTestId("supplier-invoice-settlement-cancel-blocked"))
        .textContent,
    ).toContain("(1000)");
    expect(queryByTestId("supplier-invoice-settlement-cancel")).toBeNull();
  });

  it("sans droit d’écriture ⇒ pas de bouton (mutation : rôle ignoré)", async () => {
    role.value = "Consultation";
    getMock.mockResolvedValue(inv());
    const { findByTestId, queryByTestId } = render(Page);
    await findByTestId("supplier-invoice-settlement");
    expect(queryByTestId("supplier-invoice-settlement-cancel")).toBeNull();
  });

  // Story 89-1 (#1913, M-10, AC 21) — dans le champ (`paid` et `heldByConfirmedBatchId`), le
  // dialogue à case remplace `confirm(message)`, pour le Comptable comme pour
  // l'Administrateur ; hors du champ, le geste d'aujourd'hui, sans consigne de lot.
  // Mutation M24 : `confirm(message)` dans le champ, ou lecture de `lastConfirmedBatch`.
  for (const qui of ["Comptable", "Admin"]) {
    it(`retenue par un lot confirmé ⇒ le dialogue à case, pour ${qui} (M24)`, async () => {
      role.value = qui;
      getMock.mockResolvedValue(
        inv({
          lastConfirmedBatch: { id: 42, confirmedAt: "2026-07-02T10:00:00" },
          heldByConfirmedBatchId: 42,
        }),
      );
      cancelSettlementMock.mockResolvedValue({
        invoice: inv({ status: "open", heldByConfirmedBatchId: 42 }),
        reversalJournalEntryId: 1,
      });
      const { findByTestId, getByTestId, getAllByTestId } = render(Page);
      await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
      expect(confirmSpy).not.toHaveBeenCalled();
      await findByTestId("supplier-invoice-held-settlement-cancel");
      const textes = getAllByTestId("supplier-invoice-held-settlement-cancel-paragraph").map(
        (p) => p.textContent ?? "",
      );
      expect(textes[0]).toContain("Annuler ce règlement ? Une écriture inverse");
      expect(textes[1]).toContain("retenue par le lot de paiement n° 42");
      expect(textes[1]).toContain("libération par un administrateur");
      const confirmer = getByTestId(
        "supplier-invoice-held-settlement-cancel-confirm",
      ) as HTMLButtonElement;
      expect(confirmer.disabled).toBe(true);
      await fireEvent.click(getByTestId("supplier-invoice-held-settlement-cancel-cancel"));
      expect(cancelSettlementMock).not.toHaveBeenCalled();

      await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
      await fireEvent.click(
        await findByTestId("supplier-invoice-held-settlement-cancel-checkbox"),
      );
      const pret = getByTestId(
        "supplier-invoice-held-settlement-cancel-confirm",
      ) as HTMLButtonElement;
      expect(pret.disabled).toBe(false);
      await fireEvent.click(pret);
      await waitFor(() => expect(cancelSettlementMock).toHaveBeenCalledWith(9));
    });
  }

  it("lot confirmé mais ligne libérée (`heldByConfirmedBatchId` nul) ⇒ le geste d'aujourd'hui, sans consigne de lot (M24)", async () => {
    getMock.mockResolvedValue(
      inv({
        lastConfirmedBatch: { id: 42, confirmedAt: "2026-07-02T10:00:00" },
        heldByConfirmedBatchId: null,
      }),
    );
    cancelSettlementMock.mockResolvedValue({
      invoice: inv({ status: "open" }),
      reversalJournalEntryId: 1,
    });
    const { findByTestId, queryByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
    const texte = String(confirmSpy.mock.calls[0][0]);
    expect(texte).not.toContain("lot de paiement");
    expect(queryByTestId("supplier-invoice-held-settlement-cancel")).toBeNull();
    await waitFor(() => expect(cancelSettlementMock).toHaveBeenCalledWith(9));
  });

  it("refus au clic ⇒ affiché localement, la fiche reste (mutation : message dans `errorMsg`)", async () => {
    getMock.mockResolvedValue(inv());
    cancelSettlementMock.mockRejectedValue({
      code: "FISCAL_YEAR_CLOSED",
      message: "Ce règlement appartient à un exercice clôturé.",
      status: 409,
    });
    const { findByTestId } = render(Page);
    await fireEvent.click(
      await findByTestId("supplier-invoice-settlement-cancel"),
    );
    expect(
      (await findByTestId("supplier-invoice-settlement-cancel-error"))
        .textContent,
    ).toContain("exercice clôturé");
    expect(
      (await findByTestId("supplier-invoice-detail-supplier-number"))
        .textContent,
    ).toContain("FF-9");
  });

  it("après `pay`, la réponse porte les champs : le bouton apparaît sans rechargement (mutation : `pay` sans champs)", async () => {
    getMock.mockResolvedValue(
      inv({
        status: "open",
        settlementJournalEntryId: null,
        paidAt: null,
        settlementCancellable: false,
        settlementCancelBlockedBy: "SUPPLIER_INVOICE_NOT_PAID",
      }),
    );
    payMock.mockResolvedValue(inv());
    const { findByTestId, getByTestId } = render(Page);
    await findByTestId("supplier-invoice-pay");
    const radios = document.querySelectorAll('input[type="radio"]');
    await fireEvent.click(radios[1]);
    const select = getByTestId("pay-internal-account") as HTMLSelectElement;
    select.value = select.options[1].value;
    await fireEvent.change(select);
    await fireEvent.click(getByTestId("supplier-invoice-pay-submit"));
    expect(
      await findByTestId("supplier-invoice-settlement-cancel"),
    ).toBeTruthy();
    expect(getMock).toHaveBeenCalledTimes(1);
  });
});

describe("fiche facture fournisseur — annuler la facture (Story 25-3-c)", () => {
  it("payée et annulable ⇒ le bouton, AUSSI sur une facture payée (mutation : bouton réservé à `open`)", async () => {
    getMock.mockResolvedValue(inv());
    const { findByTestId } = render(Page);
    expect(await findByTestId("supplier-invoice-cancel")).toBeTruthy();
  });

  it("Consultation ⇒ pas de bouton (mutation : rôle ignoré)", async () => {
    role.value = "Consultation";
    getMock.mockResolvedValue(inv({ status: "open", settlementJournalEntryId: null }));
    const { findByTestId, queryByTestId } = render(Page);
    await findByTestId("supplier-invoice-status");
    expect(queryByTestId("supplier-invoice-cancel")).toBeNull();
  });

  it("non annulable ⇒ le motif à la place du bouton, avec le numéro du compte (mutation : bouton sur le seul statut)", async () => {
    getMock.mockResolvedValue(
      inv({
        status: "open",
        cancellable: false,
        cancelBlockedBy: "ACCOUNT_ARCHIVED",
        cancelBlockedLabel: "4000",
      }),
    );
    const { findByTestId, queryByTestId } = render(Page);
    const motif = await findByTestId("supplier-invoice-cancel-blocked");
    expect(motif.textContent).toContain("archivé");
    expect(motif.textContent).toContain("4000");
    expect(queryByTestId("supplier-invoice-cancel")).toBeNull();
  });

  it("confirmation d'une facture payée ⇒ elle dit « paiement sans facture » (mutation : texte `open` seul)", async () => {
    getMock.mockResolvedValue(inv());
    cancelInvoiceMock.mockResolvedValue(
      inv({
        status: "cancelled",
        settlementJournalEntryId: null,
        paidAt: null,
        cancellable: false,
        cancelBlockedBy: "SUPPLIER_INVOICE_CANCELLED",
      }),
    );
    const { findByTestId, queryByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-cancel"));
    await waitFor(() => expect(cancelInvoiceMock).toHaveBeenCalledWith(9));
    const message = String(confirmSpy.mock.calls[0][0]);
    expect(message).toContain("paiement sans facture");
    expect(message).toContain("annulez plutôt le règlement d'abord");
    // Annulée : l'état, et ni bouton, ni motif « déjà annulée », ni lien de règlement.
    await findByTestId("supplier-invoice-cancelled-info");
    expect(queryByTestId("supplier-invoice-cancel")).toBeNull();
    expect(queryByTestId("supplier-invoice-cancel-blocked")).toBeNull();
    expect(queryByTestId("supplier-invoice-settlement-entry")).toBeNull();
  });

  it("confirmation d'une facture validée ⇒ sans le paragraphe du paiement", async () => {
    getMock.mockResolvedValue(inv({ status: "open", settlementJournalEntryId: null }));
    cancelInvoiceMock.mockResolvedValue(inv({ status: "cancelled", cancellable: false }));
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-cancel"));
    await waitFor(() => expect(cancelInvoiceMock).toHaveBeenCalled());
    expect(String(confirmSpy.mock.calls[0][0])).not.toContain("paiement sans facture");
  });

  // Story 63-1 (#1754, AC-13, D5) — l'inverse de l'achat est datée comme lui, dans son
  // exercice : le texte neuf est affirmé (mutation : « datée d'aujourd'hui » rétabli).
  it("confirmation de l'annulation ⇒ l'inverse datée comme l'achat, dans son exercice, TVA comprise", async () => {
    getMock.mockResolvedValue(inv({ status: "open", settlementJournalEntryId: null }));
    cancelInvoiceMock.mockResolvedValue(inv({ status: "cancelled", cancellable: false }));
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-cancel"));
    await waitFor(() => expect(cancelInvoiceMock).toHaveBeenCalled());
    expect(String(confirmSpy.mock.calls[0][0])).toContain(
      "Annuler cette facture ? Une écriture inverse de l'achat, datée comme lui, sera passée au grand livre dans son exercice. Les totaux de la période de l'achat changent, TVA comprise : si elle a déjà été déclarée, faites d'abord verrouiller la période — l'annulation sera alors refusée, ce qui protège la déclaration.",
    );
  });

  // Story 63-1 (#1753, AC-13, D5) — même chose pour le règlement : datée du paiement.
  it("confirmation de l'annulation du règlement ⇒ l'inverse datée du paiement, dans son exercice", async () => {
    getMock.mockResolvedValue(inv());
    cancelSettlementMock.mockResolvedValue({
      invoice: inv({ status: "open" }),
      reversalJournalEntryId: 1,
    });
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
    expect(String(confirmSpy.mock.calls[0][0])).toContain(
      "Annuler ce règlement ? Une écriture inverse, datée du paiement, sera passée au grand livre dans son exercice, et la facture redeviendra validée, à payer. Les soldes de la période du paiement changent, la TVA non : un paiement n'en porte pas. Si cette période est verrouillée, l'annulation sera refusée : un administrateur doit d'abord faire reculer le verrou.",
    );
  });

  it("refus au clic ⇒ affiché LOCALEMENT, la fiche reste (mutation : refus dans `errorMsg`)", async () => {
    getMock.mockResolvedValue(inv({ status: "open", settlementJournalEntryId: null }));
    cancelInvoiceMock.mockRejectedValue({
      code: "FISCAL_YEAR_CLOSED",
      message: "Cette facture appartient à un exercice clôturé",
      status: 409,
    });
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-cancel"));
    expect((await findByTestId("supplier-invoice-cancel-error")).textContent).toContain(
      "exercice clôturé",
    );
    // La fiche est toujours là.
    expect(await findByTestId("supplier-invoice-status")).toBeTruthy();
  });

  // Revue P1 de la 63-1 (L3, L4) — le verrou posé entre la lecture et le clic.
  const REFUS_VERROU = {
    code: "PERIOD_LOCKED",
    message:
      "Les écritures sont verrouillées jusqu'au 2025-12-31 ; celle-ci est datée du 2025-12-20.",
    status: 400,
    details: { lockedThrough: "2025-12-31", attempted: "2025-12-20" },
  };

  it("400 PERIOD_LOCKED au clic sur « Annuler la facture » ⇒ le motif de la fiche, borne en date suisse, et la facture relue (mutation L3 : PERIOD_LOCKED hors de `isStaleState` ; L4 : `err.message` tel quel)", async () => {
    getMock
      .mockResolvedValueOnce(inv({ status: "open", settlementJournalEntryId: null }))
      .mockResolvedValue(
        inv({
          status: "open",
          settlementJournalEntryId: null,
          version: 3,
          cancellable: false,
          cancelBlockedBy: "PERIOD_LOCKED",
          cancelBlockedLabel: "2025-12-31",
        }),
      );
    cancelInvoiceMock.mockRejectedValue(REFUS_VERROU);
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-cancel"));
    await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
    // La relecture remplace le bouton par le motif, avec la borne.
    const motif = (await findByTestId("supplier-invoice-cancel-blocked")).textContent ?? "";
    expect(motif).toContain("31.12.2025");
    expect(motif).not.toContain("2025-12-31");
  });

  it("400 PERIOD_LOCKED au clic : le texte du refus est celui de la fiche, sans date ISO (mutation L4 : `err.message` tel quel)", async () => {
    getMock.mockResolvedValue(inv({ status: "open", settlementJournalEntryId: null }));
    cancelInvoiceMock.mockRejectedValue(REFUS_VERROU);
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-cancel"));
    const texte = (await findByTestId("supplier-invoice-cancel-error")).textContent ?? "";
    expect(texte).toContain("période verrouillée");
    expect(texte).toContain("La période est verrouillée jusqu'au 31.12.2025 inclus.");
    expect(texte).not.toContain("2025-12-31");
  });

  it("400 PERIOD_LOCKED au clic sur « Annuler le règlement » : même texte, même relecture (mutation L3/L4)", async () => {
    getMock.mockResolvedValue(inv());
    cancelSettlementMock.mockRejectedValue(REFUS_VERROU);
    const { findByTestId } = render(Page);
    await fireEvent.click(await findByTestId("supplier-invoice-settlement-cancel"));
    const texte =
      (await findByTestId("supplier-invoice-settlement-cancel-error")).textContent ?? "";
    expect(texte).toContain("La période est verrouillée jusqu'au 31.12.2025 inclus.");
    expect(texte).not.toContain("2025-12-31");
    await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
  });
});

// Story 15-6b (#474, AC8 ; test 19) — le compte créanciers n'est pas une contrepartie.
describe("fiche facture fournisseur — la contrepartie n’est pas le compte créanciers", () => {
  const CAISSE = {
    id: 1,
    number: "1000",
    name: "Caisse",
    active: true,
    postable: true,
    role: null,
  };
  const CREANCIERS = {
    id: 2000,
    number: "2000",
    name: "Créanciers",
    active: true,
    postable: true,
    role: "Payable",
  };
  function banque(id: number, journalAccountId: number | null) {
    return {
      id,
      bankName: `Banque ${id}`,
      description: null,
      iban: "CH00",
      qrIban: null,
      isPrimary: id === 1,
      journalAccountId,
      version: 1,
      archived: false,
    };
  }
  const EMPTY =
    "Aucun compte bancaire utilisable : le seul compte lié est le compte créanciers de cette facture. Reliez un compte bancaire à son propre compte de banque, ou réglez par un compte interne.";
  const options = (testId: string) =>
    Array.from(
      (document.querySelector(`[data-testid="${testId}"]`) as HTMLSelectElement)
        .options,
    ).map((o) => o.value);

  async function monter(banks: unknown[], accounts: unknown[] = [CAISSE, CREANCIERS]) {
    const { listBankAccounts } = await import(
      "$lib/features/bank-accounts/bank-accounts.api"
    );
    const { fetchAccounts } = await import(
      "$lib/features/accounts/accounts.api"
    );
    vi.mocked(listBankAccounts).mockResolvedValueOnce(banks as never);
    vi.mocked(fetchAccounts).mockResolvedValueOnce(accounts as never);
    getMock.mockResolvedValue(
      inv({ status: "open", settlementJournalEntryId: null, paidAt: null }),
    );
    return render(Page);
  }

  it("la banque liée au 2000 est absente, l’autre reste (mutation : filtre retiré)", async () => {
    const { findByTestId, queryByTestId } = await monter([
      banque(1, 2000),
      banque(2, 1020),
    ]);
    await findByTestId("pay-bank-account");
    await waitFor(() => expect(options("pay-bank-account")).toContain("2"));
    expect(options("pay-bank-account")).not.toContain("1");
    expect(queryByTestId("pay-no-eligible-bank")).toBeNull();
  });

  // Story 38-11d (revue P1, M2) — un compte PayPal n'est pas proposé au paiement : le
  // serveur le refuse (409 BANK_ACCOUNT_IS_PROVIDER, 38-11b).
  it("un compte de prestataire (PayPal) n’est pas proposé au paiement (mutation : filtre retiré)", async () => {
    const { findByTestId } = await monter([
      { ...banque(3, 1031), provider: "paypal", paypal: { account: "PayPal www", feeAccountId: null } },
      banque(2, 1020),
    ]);
    await findByTestId("pay-bank-account");
    await waitFor(() => expect(options("pay-bank-account")).toContain("2"));
    expect(options("pay-bank-account")).not.toContain("3");
  });

  // Story 40-7d (AC-1) — de même un compte Stripe ou Wise (`withoutProviders`).
  it.each(["stripe", "wise"])("un compte %s n’est pas proposé au paiement", async (provider) => {
    const { findByTestId } = await monter([{ ...banque(3, 1031), provider }, banque(2, 1020)]);
    await findByTestId("pay-bank-account");
    await waitFor(() => expect(options("pay-bank-account")).toContain("2"));
    expect(options("pay-bank-account")).not.toContain("3");
  });

  // Story 26-2b (#622, AC9, site D5) — l'option nomme le compte décrit.
  it("l’option du compte bancaire porte sa description, et garde « banque — IBAN » sans", async () => {
    const { findByTestId } = await monter([
      { ...banque(2, 1020), description: "Personnel" },
      banque(3, 1021),
    ]);
    await findByTestId("pay-bank-account");
    const labels = () =>
      Array.from(
        (document.querySelector('[data-testid="pay-bank-account"]') as HTMLSelectElement)
          .options,
      ).map((o) => o.textContent?.trim() ?? "");
    await waitFor(() => expect(labels()).toContain("Banque 2 — Personnel — CH00"));
    expect(labels()).toContain("Banque 3 — CH00");
  });

  it("2000 est absent du menu « Compte interne »", async () => {
    const { findByTestId, container } = await monter([banque(2, 1020)]);
    await findByTestId("supplier-invoice-pay");
    const radio = container.querySelector(
      'input[value="internal_account"]',
    ) as HTMLInputElement;
    await fireEvent.click(radio);
    await findByTestId("pay-internal-account");
    await waitFor(() => expect(options("pay-internal-account")).toContain("1"));
    expect(options("pay-internal-account")).not.toContain("2000");
  });

  it("seule banque liée au 2000 → le message de liste vide", async () => {
    const { findByText } = await monter([banque(1, 2000)]);
    expect(await findByText(EMPTY)).toBeTruthy();
  });

  // Revue de code P1 (finding L6) — les ids se calculent AVANT le filtre
  // `active && postable` : un 2000 devenu non imputable écarte toujours la
  // banque qui y est liée.
  it("2000 non imputable : la banque qui y est liée reste absente (mutation : ids calculés après le filtre `active && postable`)", async () => {
    const { findByTestId } = await monter(
      [banque(1, 2000), banque(2, 1020)],
      [CAISSE, { ...CREANCIERS, postable: false }],
    );
    await findByTestId("pay-bank-account");
    await waitFor(() => expect(options("pay-bank-account")).toContain("2"));
    expect(options("pay-bank-account")).not.toContain("1");
  });

  it("aucun compte bancaire lié → pas de message de liste vide", async () => {
    const { findByTestId, queryByTestId } = await monter([banque(3, null)]);
    await findByTestId("pay-bank-account");
    expect(queryByTestId("pay-no-eligible-bank")).toBeNull();
  });
});

// Story v017-3b (#687, AC-10, C-v017-3-26, C-v017-3-27) — une facture EXISTANTE au
// total sous le centime : la fiche l'affiche aux décimales exactes et l'avertit,
// sauf annulée. L'intégration de `SupplierInvoiceTotal` dans la page.
describe("fiche facture fournisseur — total sous le centime", () => {
  const ligne = {
    position: 1,
    description: "Prestation",
    quantity: "1.0000",
    unitPrice: "100.0040",
    vatRate: "0.00",
    lineTotal: "100.0040",
    expenseAccountId: 1,
    // Story 85-7b (AC-11) : la fiche lit le brut de la ligne au serveur (`lineGross`).
    lineNet: "100.0040",
    lineVat: "0.00",
    lineGross: "100.0040",
  };

  it("validée, 100.0040 ⇒ l'avertissement, le TTC et les cellules de lignes exacts (M14, M16)", async () => {
    getMock.mockResolvedValue(
      inv({
        status: "open",
        totalAmount: "100.0040",
        lines: [ligne],
        settlementType: null,
        settlementAccountId: null,
        settlementJournalEntryId: null,
        paidAt: null,
      }),
    );
    const { findByTestId, getAllByTestId } = render(Page);
    expect(
      (await findByTestId("supplier-invoice-subcentime-warning")).textContent,
    ).toContain("100.0040");
    expect(
      (await findByTestId("supplier-invoice-total")).textContent?.trim(),
    ).toBe("100.0040");
    expect(
      getAllByTestId("supplier-invoice-detail-line-unit-price")[0].textContent?.trim(),
    ).toBe("100.0040");
    expect(
      // Story 85-7b (AC-11) : la colonne « Total HT » d'avant est le brut lu au serveur.
      getAllByTestId("supplier-invoice-detail-line-gross")[0].textContent?.trim(),
    ).toBe("100.0040");
  });

  it("annulée, 100.0040 ⇒ aucun avertissement : la page transmet le statut (M7)", async () => {
    getMock.mockResolvedValue(
      inv({
        status: "cancelled",
        totalAmount: "100.0040",
        lines: [ligne],
        settlementType: null,
        settlementAccountId: null,
        settlementJournalEntryId: null,
        paidAt: null,
        cancellable: false,
        settlementCancellable: false,
      }),
    );
    const { findByTestId, queryByTestId } = render(Page);
    expect(
      (await findByTestId("supplier-invoice-total")).textContent?.trim(),
    ).toBe("100.0040");
    expect(queryByTestId("supplier-invoice-subcentime-warning")).toBeNull();
  });
});
