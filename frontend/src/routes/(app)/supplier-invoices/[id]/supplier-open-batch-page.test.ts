/**
 * La fiche d'une facture fournisseur déjà dans un lot « Créé » — Story 96-10 (#1880).
 *
 * `openPaymentBatch` (le lot `generated` qui engage la facture) remplace le formulaire
 * « Payer » par un avis qui nomme le lot et sa date d'exécution et y mène, pour tous les
 * rôles. Mutation (a) : retirer la condition `openPaymentBatch` de la vue ; (d) : un lien
 * vers un autre identifiant. Mocks recopiés de `supplier-invoice-display-page.test.ts`.
 */
import { describe, it, expect, vi, afterEach } from "vitest";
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
const attachMock = vi.fn();
const listImportedMock = vi.fn(async (_status: string) => [] as unknown[]);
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
    attachSourceDocument: (id: number, doc: number) => attachMock(id, doc),
    detachSourceDocument: vi.fn(),
    listImported: (status: string) => listImportedMock(status),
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

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

const LOT = { id: 7, requestedExecutionDate: "2026-07-01" };

function ouverte(partial: Partial<SupplierInvoiceResponse> = {}) {
  return inv({
    status: "open",
    settlementType: null,
    settlementJournalEntryId: null,
    paidAt: null,
    settlementCancellable: false,
    settlementCancelBlockedBy: "SUPPLIER_INVOICE_NOT_PAID",
    sourceDocument: null,
    ...partial,
  });
}

describe("fiche facture fournisseur — facture dans un lot « Créé » (96-10)", () => {
  it.each(["Admin", "Comptable", "Consultation"])(
    "%s : l'avis nomme le lot et sa date, le lien mène au lot, le formulaire est remplacé (mutations a et d)",
    async (r) => {
      role.value = r;
      getMock.mockResolvedValue(ouverte({ openPaymentBatch: LOT }));
      const { findByTestId, queryByTestId } = render(Page);
      const avis = await findByTestId("supplier-invoice-pay-in-batch");
      expect(avis.textContent).toContain("lot n° 7");
      expect(avis.textContent).toContain("01.07.2026");
      expect(avis.textContent).not.toContain("2026-07-01");
      expect(avis.textContent).toContain("Si la banque l'a exécuté : la marche à suivre est au manuel, « Quel geste pour quel paiement ».");
      expect(avis.getAttribute("role")).toBe("status");
      const lien = avis.querySelector("a") as HTMLAnchorElement;
      expect(lien.getAttribute("href")).toBe("/payment-batches/7");
      expect(lien.textContent).toContain("Ouvrir le lot n° 7");
      expect(queryByTestId("supplier-invoice-pay")).toBeNull();
      expect(queryByTestId("supplier-invoice-pay-submit")).toBeNull();
      expect(queryByTestId("pay-bank-account")).toBeNull();
    },
  );

  it("sans lot (`null`) : le formulaire, le bouton actif, aucun avis", async () => {
    role.value = "Comptable";
    getMock.mockResolvedValue(ouverte());
    const { findByTestId, queryByTestId } = render(Page);
    const bouton = (await findByTestId("supplier-invoice-pay-submit")) as HTMLButtonElement;
    expect(bouton.disabled).toBe(false);
    expect(queryByTestId("supplier-invoice-pay-in-batch")).toBeNull();
  });

  it("facture payée : aucun avis", async () => {
    role.value = "Comptable";
    getMock.mockResolvedValue(inv());
    const { findByTestId, queryByTestId } = render(Page);
    await findByTestId("supplier-invoice-settlement");
    expect(queryByTestId("supplier-invoice-pay-in-batch")).toBeNull();
  });

  it("facture annulée : aucun avis", async () => {
    role.value = "Comptable";
    getMock.mockResolvedValue(inv({ status: "cancelled", cancellable: false }));
    const { findByTestId, queryByTestId } = render(Page);
    await findByTestId("supplier-invoice-status");
    expect(queryByTestId("supplier-invoice-pay-in-batch")).toBeNull();
    expect(queryByTestId("supplier-invoice-pay")).toBeNull();
  });

  it("un lot créé après le chargement : le refus relit la facture, l'avis remplace le formulaire et l'erreur du refus ne reste pas (AC 4)", async () => {
    role.value = "Comptable";
    getMock
      .mockResolvedValueOnce(ouverte())
      .mockResolvedValue(ouverte({ openPaymentBatch: LOT }));
    payMock.mockRejectedValue({
      code: "ILLEGAL_STATE_TRANSITION",
      status: 409,
      message: "Facture engagée dans un lot de paiement en cours.",
    });
    const { findByTestId, getByTestId, queryByTestId, container } = render(Page);
    await findByTestId("supplier-invoice-pay");
    await fireEvent.click(document.querySelectorAll('input[type="radio"]')[1]);
    const select = getByTestId("pay-internal-account") as HTMLSelectElement;
    select.value = select.options[1].value;
    await fireEvent.change(select);
    await fireEvent.click(getByTestId("supplier-invoice-pay-submit"));
    const avis = await findByTestId("supplier-invoice-pay-in-batch");
    expect(avis.textContent).toContain("lot n° 7");
    expect(queryByTestId("supplier-invoice-pay")).toBeNull();
    expect(queryByTestId("supplier-invoice-pay-error")).toBeNull();
    expect(container.textContent).not.toContain("Facture engagée dans un lot de paiement en cours.");
    expect(getMock).toHaveBeenCalledTimes(2);
  });

  // Revue P1 (L3) — le chemin atteignable de `payError = ''` dans `reloadAfterRefusal` : le
  // rattachement d'un document ne vide pas les refus du paiement à son début ; sa relecture,
  // faite alors que le lot est annulé ailleurs, rouvre le formulaire. Sans l'effacement, le
  // refus du paiement, resté en mémoire sous l'avis, reparaît sous le formulaire rouvert.
  it("refus, avis, lot annulé ailleurs, document joint refusé : le formulaire rouvert ne porte aucun ancien refus (mutation : `payError = ''` retiré de `reloadAfterRefusal`)", async () => {
    role.value = "Comptable";
    getMock
      .mockResolvedValueOnce(ouverte())
      .mockResolvedValueOnce(ouverte({ openPaymentBatch: LOT }))
      .mockResolvedValue(ouverte());
    payMock.mockRejectedValue({
      code: "ILLEGAL_STATE_TRANSITION",
      status: 409,
      message: "Facture engagée dans un lot de paiement en cours.",
    });
    listImportedMock.mockResolvedValue([
      {
        id: 31,
        companyId: 1,
        status: "to_complete",
        supplierInvoiceId: null,
        fileHash: "h",
        storagePath: "h.png",
        originalFilename: "qr-orage.png",
        mimeType: "image/png",
        byteSize: 10,
        creditorIban: "CH4431999123000889012",
        isQrIban: true,
        creditorAddressType: "S",
        creditorName: "Orage SA",
        creditorLine1: null,
        creditorLine2: null,
        creditorPostalCode: null,
        creditorTown: null,
        creditorCountry: "CH",
        referenceType: "QRR",
        referenceValue: "210000000003139471430009017",
        amount: "1949.75",
        currency: "CHF",
        unstructuredMessage: null,
        billingInformation: null,
        version: 1,
        createdAt: "2026-06-16T08:00:00",
        updatedAt: "2026-06-16T08:00:00",
      },
    ]);
    vi.spyOn(window, "confirm").mockReturnValue(true);
    attachMock.mockRejectedValue(
      Object.assign(new Error("Plus en attente."), {
        name: "ApiError",
        code: "IMPORT_NOT_PENDING_COMPLETION",
        status: 409,
      }),
    );
    const { findByTestId, getByTestId, queryByTestId, container } = render(Page);
    await findByTestId("supplier-invoice-pay");
    await fireEvent.click(document.querySelectorAll('input[type="radio"]')[1]);
    const select = getByTestId("pay-internal-account") as HTMLSelectElement;
    select.value = select.options[1].value;
    await fireEvent.change(select);
    await fireEvent.click(getByTestId("supplier-invoice-pay-submit"));
    await findByTestId("supplier-invoice-pay-in-batch");

    await fireEvent.click(await findByTestId("supplier-invoice-attach"));
    await fireEvent.click(await findByTestId("attach-document-submit"));
    await waitFor(() => expect(attachMock).toHaveBeenCalled());
    await findByTestId("supplier-invoice-pay-submit");
    expect(queryByTestId("supplier-invoice-pay-in-batch")).toBeNull();
    expect(queryByTestId("supplier-invoice-pay-error")).toBeNull();
    expect(container.textContent).not.toContain("Facture engagée dans un lot de paiement en cours.");
  });
});
