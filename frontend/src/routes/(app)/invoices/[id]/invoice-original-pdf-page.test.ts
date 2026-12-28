/**
 * La fiche facture et le PDF d'origine — Story 115-2b (#1609) : ce que chaque état montre et offre, le dialogue,
 * et ce que la page relit. Chaque test nomme la mutation qu'il attrape. Montage : `invoice-pdf-page.test.ts`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor, type RenderResult } from "@testing-library/svelte";
import type { InvoiceResponse } from "$lib/features/invoices/invoices.types";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
const pageState = vi.hoisted(() => ({ state: {} as { focusTitle?: boolean } }));
vi.mock("$app/state", () => ({
  page: { params: { id: "5" }, url: new URL("http://localhost/invoices/5"), get state() { return pageState.state; } },
}));
const CATALOGUE: Record<string, string> = {};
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
const notifySuccessMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/shared/utils/notify", () => ({
  notifyError: (m: string) => notifyErrorMock(m),
  notifySuccess: (m: string) => notifySuccessMock(m),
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
const attachMock = vi.fn();
const validateMock = vi.fn();
// `importOriginal` : `fetchInvoicePdf` reste le vrai, et lit par `apiClient.getBlob` (`getBlobMock`).
vi.mock("$lib/features/invoices/invoices.api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("$lib/features/invoices/invoices.api")>()),
  getInvoice: (id: number) => getInvoiceMock(id),
  attachOriginalPdf: (id: number, file: File, replace: boolean) => attachMock(id, file, replace),
  refreezeInvoicePdf: (id: number) => refreezeMock(id),
  listInvoiceSettlements: vi.fn(async () => []),
  cancelInvoiceSettlement: vi.fn(),
  deleteInvoice: vi.fn(),
  validateInvoice: (id: number, accord: boolean) => validateMock(id, accord),
  unvalidateInvoice: vi.fn(),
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
  listReminderHistory: vi.fn(async () => []),
  pauseDunning: vi.fn(),
  resumeDunning: vi.fn(),
}));
vi.mock("$lib/features/projects/projects.api", () => ({
  listProjects: vi.fn(async () => []),
}));
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: vi.fn(),
}));

import Page from "./+page.svelte";
import { featureFlags } from "$lib/shared/utils/feature-flags.svelte";
import { NOM_TROMPEUR, expectNomLisible } from "$lib/shared/utils/nom-trompeur.test-helper";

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
    pdfOrigin: "kesh",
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

const ORIGINAL = {
  totalInclVat: "108.10",
  vatTotal: "8.10",
  paymentReference: "RF18539007547034",
  totalDifference: "0.00",
  vatDifference: "0.00",
};
const FIGE = "2026-03-02T09:00:00";
const ENVOYEE = { emailedAt: "2026-03-03T09:00:00", emailedTo: "client@example.ch" };
const erreur = (code: string, status = 409) => ({ code, status, message: `message du serveur ${code}` });
const PERDU = erreur("INVOICE_PDF_GONE", 410);
const reponse = (p = {}) => ({ invoiceId: 5, sha256: "a", sizeBytes: 5, duplicate: false, replaced: false, replacedDocumentId: null, ...p });
const pdf = (taille = 5, nom = "facture.pdf") => new File([new Uint8Array(taille)], nom, { type: "application/pdf" });

const GESTES = ["attach", "replace", "reattach"] as const;
type R = RenderResult<typeof Page>;
const gestes = (r: R) => GESTES.filter((g) => r.queryByTestId(`invoice-original-pdf-${g}`));
const vu = (r: R, id: string) => r.queryByTestId(id)?.textContent?.trim() ?? null;

async function fiche(p: Partial<InvoiceResponse>): Promise<R> {
  getInvoiceMock.mockResolvedValue(invoice(p));
  const r = render(Page);
  await r.findByTestId("invoice-detail");
  return r;
}
async function telecharger(r: R) {
  await fireEvent.click(r.getByTestId("invoice-download-pdf"));
  await waitFor(() => expect((r.getByTestId("invoice-download-pdf") as HTMLButtonElement).disabled).toBe(false));
}
async function ouvrir(r: R, geste: (typeof GESTES)[number], fichier: File | null = pdf()) {
  await fireEvent.click(r.getByTestId(`invoice-original-pdf-${geste}`));
  await r.findByTestId("original-pdf-dialog");
  if (fichier) await choisir(r, fichier);
}
const choisir = (r: R, f: File) => fireEvent.change(r.getByTestId("original-pdf-input"), { target: { files: [f] } });
const confirmer = (r: R) => fireEvent.click(r.getByTestId("original-pdf-confirm"));
const actif = (r: R, id: string) => !(r.getByTestId(id) as HTMLButtonElement).disabled;

beforeEach(() => {
  auth.currentUser.role = "Admin";
  featureFlags.setSmtpConfigured(true);
  // jsdom n'a pas d'URL d'objet ; `triggerDownload` en crée une.
  URL.createObjectURL = vi.fn(() => "blob:x");
  URL.revokeObjectURL = vi.fn();
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  vi.restoreAllMocks();
});

describe("les états", () => {
  // Mutations : ignorer `pdfOrigin`, ignorer `emailedAt`, `canDownloadPdf` inchangé.
  const ext = { pdfOrigin: "external" } as const;
  const f = { pdfFrozenAt: FIGE };
  it.each<[string, Partial<InvoiceResponse>, { kesh?: true; joint?: true; manque?: string; lire: boolean; gestes: string[] }]>([
    ["PDF de Kesh", f, { kesh: true, lire: true, gestes: ["replace"] }],
    ["champ `pdfOrigin` absent", { ...f, pdfOrigin: undefined }, { kesh: true, lire: true, gestes: ["replace"] }],
    ["PDF de Kesh, envoyée", { ...f, ...ENVOYEE }, { kesh: true, lire: true, gestes: [] }],
    ["original joint", { ...f, ...ext }, { joint: true, lire: true, gestes: ["replace"] }],
    ["original joint, envoyée", { ...f, ...ext, ...ENVOYEE }, { joint: true, lire: true, gestes: [] }],
    ["validée sans PDF", {}, { lire: true, gestes: ["attach"] }],
    ["annulée sans PDF", { status: "cancelled" }, { lire: false, gestes: ["attach"] }],
    ["annulée avec original", { status: "cancelled", ...f, ...ext }, { joint: true, lire: true, gestes: ["replace"] }],
    ["original manquant", ext, { manque: "Original manquant", lire: false, gestes: ["attach"] }],
    ["original manquant, annulée", { ...ext, status: "cancelled" }, { manque: "Original manquant", lire: false, gestes: ["attach"] }],
    ["brouillon ordinaire", { status: "draft" }, { lire: false, gestes: [] }],
    ["brouillon avec original", { ...f, ...ext, status: "draft" }, { joint: true, lire: true, gestes: [] }],
    ["brouillon à l'original détaché", { ...ext, status: "draft" }, { manque: "Original manquant : joignez-le après la validation.", lire: false, gestes: [] }],
    // Story 115-4 : `external` présent, soit un brouillon créé comme émis ailleurs. Mutation : le bouton selon `pdfOrigin`.
    ["brouillon émis ailleurs, sans original", { ...ext, status: "draft", external: ORIGINAL }, { manque: "Original manquant", lire: false, gestes: ["attach"] }],
    ["brouillon émis ailleurs, avec original", { ...f, ...ext, status: "draft", external: ORIGINAL }, { joint: true, lire: true, gestes: [] }],
  ])("%s", async (_cas, p, attendu) => {
    const r = await fiche(p);
    expect(!!r.queryByTestId("invoice-pdf-frozen-at")).toBe(!!attendu.kesh);
    expect(!!r.queryByTestId("invoice-original-pdf-joined-at")).toBe(!!attendu.joint);
    expect(vu(r, "invoice-original-pdf-missing")).toBe(attendu.manque ?? null);
    expect(!!r.queryByTestId("invoice-download-pdf")).toBe(attendu.lire);
    expect(gestes(r)).toEqual(attendu.gestes);
    expect(!!r.queryByTestId("invoice-original-pdf-draft-note")).toBe(p.status === "draft" && !!attendu.joint);
  });

  it("Consultation : l'état et Télécharger, aucun geste (mutation : condition de rôle retirée)", async () => {
    auth.currentUser.role = "Consultation";
    const r = await fiche({ ...f, ...ext });
    expect(r.getByTestId("invoice-original-pdf-joined-at")).toBeTruthy();
    expect(r.getByTestId("invoice-download-pdf")).toBeTruthy();
    expect(gestes(r)).toEqual([]);
    cleanup();
    const b = await fiche({ ...f, ...ext, status: "draft" });
    expect(b.getByTestId("invoice-download-pdf")).toBeTruthy();
  });

  // Relecture de #2311, LOW 6 (mutations : le même texte à tous ; la note du brouillon à tous).
  it("Consultation : l'original manquant se lit, sans invitation à le joindre", async () => {
    auth.currentUser.role = "Consultation";
    for (const p of [ext, { ...ext, status: "draft" }, { ...ext, status: "draft", external: ORIGINAL }] as const) {
      const r = await fiche(p);
      expect(vu(r, "invoice-original-pdf-missing")).toBe("Original manquant");
      expect(gestes(r)).toEqual([]);
      cleanup();
    }
    const b = await fiche({ ...f, ...ext, status: "draft", external: ORIGINAL });
    expect(b.getByTestId("invoice-original-pdf-joined-at")).toBeTruthy();
    expect(b.queryByTestId("invoice-original-pdf-draft-note")).toBeNull();
  });

  it("original manquant : l'envoi est désactivé, sa raison lisible (mutation : condition retirée)", async () => {
    const r = await fiche(ext);
    expect(actif(r, "send-email-button")).toBe(false);
    expect(vu(r, "send-email-disabled-reason")).toBe("Joignez d’abord le PDF d’origine.");
    cleanup();
    expect(actif(await fiche(f), "send-email-button")).toBe(true);
  });
});

describe("après un téléchargement", () => {
  it.each([
    ["original perdu", { pdfOrigin: "external" }, ["replace", "reattach"], false],
    ["original perdu, envoyée (mutation : caché dès `emailedAt`)", { pdfOrigin: "external", ...ENVOYEE }, ["reattach"], false],
    ["PDF de Kesh perdu", {}, ["replace"], true],
    ["original perdu, annulée", { pdfOrigin: "external", status: "cancelled" }, ["replace", "reattach"], false],
  ] as const)("410 — %s ; « Refiger » jamais offert à un original", async (_cas, p, attendu, refiger) => {
    getBlobMock.mockRejectedValue(PERDU);
    const r = await fiche({ pdfFrozenAt: FIGE, ...p });
    await telecharger(r);
    expect(gestes(r)).toEqual(attendu);
    expect(!!r.queryByTestId("invoice-pdf-refreeze-button")).toBe(refiger);
  });

  it("410 sur un brouillon : le message, ni geste ni « est gardé » (mutation : bouton sans condition de statut)", async () => {
    getBlobMock.mockRejectedValue(PERDU);
    const r = await fiche({ status: "draft", pdfOrigin: "external", pdfFrozenAt: FIGE });
    expect(vu(r, "invoice-original-pdf-draft-note")).toContain("Kesh le détache");
    await telecharger(r);
    expect(notifyErrorMock).toHaveBeenCalledWith(PERDU.message);
    expect(gestes(r)).toEqual([]);
    expect(r.queryByTestId("invoice-original-pdf-draft-note")).toBeNull();
  });

  it("premier téléchargement : la page se relit, « Remplacer » et « Document figé le » paraissent (mutation : relecture retirée)", async () => {
    getBlobMock.mockResolvedValue(new Response("%PDF"));
    const r = await fiche({});
    getInvoiceMock.mockResolvedValue(invoice({ pdfFrozenAt: FIGE }));
    await telecharger(r);
    await waitFor(() => expect(gestes(r)).toEqual(["replace"]));
    expect(r.getByTestId("invoice-pdf-frozen-at")).toBeTruthy();
    const lectures = getInvoiceMock.mock.calls.length;
    await telecharger(r);
    expect(getInvoiceMock.mock.calls.length).toBe(lectures);
  });

  it("page périmée, original manquant : le message du serveur, et la page se relit (mutations : code oublié de `pdf-error.ts` ; relecture retirée)", async () => {
    CATALOGUE["invoice-pdf-error-generic"] = "Erreur générique";
    try {
      getBlobMock.mockRejectedValue(erreur("INVOICE_ORIGINAL_PDF_MISSING"));
      const r = await fiche({ pdfFrozenAt: FIGE });
      getInvoiceMock.mockResolvedValue(invoice({ pdfOrigin: "external" }));
      await fireEvent.click(r.getByTestId("invoice-download-pdf"));
      await waitFor(() => expect(gestes(r)).toEqual(["attach"]));
      expect(notifyErrorMock).toHaveBeenCalledWith("message du serveur INVOICE_ORIGINAL_PDF_MISSING");
      expect(r.queryByTestId("invoice-download-pdf")).toBeNull();
    } finally {
      delete CATALOGUE["invoice-pdf-error-generic"];
    }
  });
});

describe("joindre et remplacer", () => {
  it("joindre : sans `replace`, dialogue fermé, page relue, focus au titre (mutations : page non relue ; `replace` toujours envoyé)", async () => {
    attachMock.mockResolvedValue(reponse());
    const r = await fiche({});
    const fichier = pdf();
    await ouvrir(r, "attach", fichier);
    expect(vu(r, "original-pdf-dialog")).toContain("facture.pdf");
    expect(vu(r, "original-pdf-dialog")).not.toContain("le PDF actuel");
    getInvoiceMock.mockResolvedValue(invoice({ pdfOrigin: "external", pdfFrozenAt: FIGE }));
    await confirmer(r);
    expect(attachMock.mock.calls).toEqual([[5, fichier, false]]);
    await waitFor(() => expect(r.queryByTestId("original-pdf-dialog")).toBeNull());
    expect(notifySuccessMock).toHaveBeenCalledWith("PDF d’origine joint.");
    await waitFor(() => expect(r.getByTestId("invoice-original-pdf-joined-at")).toBeTruthy());
    await waitFor(() => expect(document.activeElement?.tagName).toBe("H1"));
  });

  it.each([
    ["ancien gardé", { replaced: true, replacedDocumentId: 7 }, "PDF d’origine joint. L’ancien PDF est parmi les pièces de l’écriture."],
    ["ancien perdu", { replaced: true }, "PDF d’origine joint. L’ancien fichier manquait ou était altéré : il n’a pas pu être conservé."],
    ["doublon (mutation : juger sur `replacedDocumentId`)", { duplicate: true }, "La facture a déjà ce PDF : son fichier est en place."],
  ])("remplacer, %s : `replace=true` et sa notification", async (_cas, rep, texte) => {
    attachMock.mockResolvedValue(reponse(rep));
    const r = await fiche({ pdfFrozenAt: FIGE });
    await ouvrir(r, "replace");
    expect(vu(r, "original-pdf-dialog")).toContain("S’il est différent, le PDF actuel restera parmi les pièces de l’écriture.");
    await confirmer(r);
    expect(attachMock.mock.calls[0][2]).toBe(true);
    await waitFor(() => expect(notifySuccessMock).toHaveBeenCalledWith(texte));
  });

  it.each([
    ["external", "reattach", "Le PDF d’origine est remis en place."],
    ["external", "replace", "Le PDF d’origine est remis en place."],
    ["kesh", "replace", "La facture a déjà ce PDF : son fichier est en place."],
  ] as const)("après un 410 (%s, %s) : un doublon ne parle de remise en place que pour un original, et rien sur le PDF actuel", async (pdfOrigin, geste, texte) => {
    getBlobMock.mockRejectedValue(PERDU);
    attachMock.mockResolvedValue(reponse({ duplicate: true }));
    const r = await fiche({ pdfFrozenAt: FIGE, pdfOrigin });
    await telecharger(r);
    await ouvrir(r, geste);
    expect(vu(r, "original-pdf-dialog")).not.toContain("le PDF actuel");
    await confirmer(r);
    await waitFor(() => expect(attachMock.mock.calls[0]?.[2]).toBe(geste === "replace"));
    await waitFor(() => expect(notifySuccessMock).toHaveBeenCalledWith(texte));
    await waitFor(() => expect(r.queryByTestId("invoice-original-pdf-reattach")).toBeNull());
  });

  it("fichier vide ou de plus de 10 Mio : rien n'est envoyé (mutation : contrôle retiré)", async () => {
    const r = await fiche({});
    await ouvrir(r, "attach", pdf(0));
    expect(vu(r, "original-pdf-error")).toContain("le fichier est vide.");
    expect(actif(r, "original-pdf-confirm")).toBe(false);
    const gros = pdf();
    Object.defineProperty(gros, "size", { value: 10 * 1024 * 1024 + 1 });
    await choisir(r, gros);
    expect(vu(r, "original-pdf-error")).toContain("10 Mio");
    await confirmer(r);
    expect(attachMock).not.toHaveBeenCalled();
  });

  it("deux validations rapides : un envoi ; Échap pendant l'envoi : dialogue ouvert (mutations : gardes retirées)", async () => {
    let finir: (v: unknown) => void = () => {};
    attachMock.mockReturnValue(new Promise((ok) => (finir = ok)));
    const r = await fiche({});
    await ouvrir(r, "attach");
    const bouton = r.getByTestId("original-pdf-confirm");
    bouton.click();
    bouton.click();
    // LOW 7 : l'envoi se dit, et le bouton garde le curseur (mutations : bouton désactivé ; annonce retirée).
    await waitFor(() => expect(r.getByTestId("original-pdf-confirm").getAttribute("aria-disabled")).toBe("true"));
    expect(actif(r, "original-pdf-confirm")).toBe(true);
    expect(vu(r, "original-pdf-confirm")).toBe("Envoi du PDF…");
    expect(vu(r, "original-pdf-sending-status")).toBe("Envoi du PDF…");
    expect(r.getByTestId("original-pdf-sending-status").getAttribute("role")).toBe("status");
    expect(attachMock).toHaveBeenCalledTimes(1);
    await fireEvent.keyDown(document, { key: "Escape" });
    await new Promise((ok) => setTimeout(ok, 20));
    expect(r.queryByTestId("original-pdf-dialog")).not.toBeNull();
    finir(reponse());
    await waitFor(() => expect(r.queryByTestId("original-pdf-dialog")).toBeNull());
  });

  it("Annuler rend le focus au bouton", async () => {
    const r = await fiche({});
    await ouvrir(r, "attach");
    await fireEvent.click(r.getByTestId("original-pdf-cancel"));
    await waitFor(() => expect(document.activeElement).toBe(r.getByTestId("invoice-original-pdf-attach")));
    expect(attachMock).not.toHaveBeenCalled();
  });
});

describe("refus et réponse perdue", () => {
  it.each(["INVOICE_ORIGINAL_PDF_DIFFERENT", "INVOICE_ORIGINAL_PDF_EMAILED", "INVOICE_NOT_VALIDATED"])(
    "%s : l'état était périmé, la page se relit, seul « Fermer » reste (mutation : page non relue)",
    async (code) => {
      attachMock.mockRejectedValue(erreur(code));
      const r = await fiche({});
      await ouvrir(r, "attach");
      const lectures = getInvoiceMock.mock.calls.length;
      await confirmer(r);
      await waitFor(() => expect(vu(r, "original-pdf-error")).toBe(`message du serveur ${code}`));
      expect(r.getByTestId("original-pdf-error").getAttribute("role")).toBe("alert");
      expect(getInvoiceMock.mock.calls.length).toBe(lectures + 1);
      await waitFor(() => expect(r.queryByTestId("original-pdf-confirm")).toBeNull());
      expect(r.queryByTestId("original-pdf-choose")).toBeNull();
      expect(vu(r, "original-pdf-cancel")).toBe("Fermer");
      await waitFor(() => expect(document.activeElement).toBe(r.getByTestId("original-pdf-cancel")));
    },
  );

  it("un autre refus : le message, le fichier reste, la page ne se relit pas", async () => {
    attachMock.mockRejectedValue(erreur("JOURNAL_ENTRY_DOCUMENT_FROZEN"));
    const r = await fiche({});
    await ouvrir(r, "attach");
    const lectures = getInvoiceMock.mock.calls.length;
    await confirmer(r);
    await waitFor(() => expect(vu(r, "original-pdf-error")).toContain("JOURNAL_ENTRY_DOCUMENT_FROZEN"));
    expect(vu(r, "original-pdf-dialog")).toContain("facture.pdf");
    expect(actif(r, "original-pdf-confirm")).toBe(true);
    expect(getInvoiceMock.mock.calls.length).toBe(lectures);
    await waitFor(() => expect(document.activeElement).toBe(r.getByTestId("original-pdf-confirm")));
  });

  it("joindre de nouveau : ce n'est pas le même fichier, on en choisit un autre (mutation : traiter les gestes pareil)", async () => {
    getBlobMock.mockRejectedValue(PERDU);
    attachMock.mockRejectedValueOnce(erreur("INVOICE_ORIGINAL_PDF_EMAILED"));
    attachMock.mockRejectedValueOnce(erreur("INVOICE_ORIGINAL_PDF_DIFFERENT"));
    const r = await fiche({ pdfFrozenAt: FIGE, pdfOrigin: "external", ...ENVOYEE });
    await telecharger(r);
    await ouvrir(r, "reattach");
    for (const n of [1, 2]) {
      await confirmer(r);
      await waitFor(() => expect(attachMock).toHaveBeenCalledTimes(n));
      await waitFor(() => expect(vu(r, "original-pdf-error")).toBe("Ce fichier n’est pas celui d’origine : choisissez le même."));
      await waitFor(() => expect(document.activeElement).toBe(r.getByTestId("original-pdf-choose")));
      await choisir(r, pdf(5, "autre.pdf"));
      expect(r.queryByTestId("original-pdf-error")).toBeNull();
    }
  });

  it.each([
    ["corrigée entre-temps (mutation : relecture d'avant l'envoi retirée)", () => getInvoiceMock.mockResolvedValue(invoice({ pdfOrigin: "external" })), "a changé entre-temps", false],
    ["illisible (mutation : envoyer malgré tout)", () => getInvoiceMock.mockRejectedValue(erreur("X", 500)), "n’a pas pu être relue", true],
  ])("joindre de nouveau, facture %s : rien n'est envoyé", async (_cas, changer, texte, peutReessayer) => {
    getBlobMock.mockRejectedValue(PERDU);
    const r = await fiche({ pdfFrozenAt: FIGE, pdfOrigin: "external" });
    await telecharger(r);
    await ouvrir(r, "reattach");
    changer();
    await confirmer(r);
    await waitFor(() => expect(vu(r, "original-pdf-error")).toContain(texte));
    expect(attachMock).not.toHaveBeenCalled();
    expect(!!r.queryByTestId("original-pdf-confirm")).toBe(peutReessayer);
  });

  it.each([
    ["réponse perdue", { code: "TIMEOUT", status: 0, message: "délai" }, "sans danger"],
    ["état périmé", erreur("INVOICE_ORIGINAL_PDF_EMAILED"), "message du serveur"],
  ])("page quittée pendant l'envoi, %s : une notification, aucune relecture (mutation : écrire dans le dialogue démonté)", async (_cas, err, texte) => {
    let echouer: (e: unknown) => void = () => {};
    attachMock.mockReturnValue(new Promise((_ok, ko) => (echouer = ko)));
    const r = await fiche({});
    await ouvrir(r, "attach");
    await confirmer(r);
    r.unmount();
    const lectures = getInvoiceMock.mock.calls.length;
    echouer(err);
    await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith(expect.stringContaining(texte)));
    expect(getInvoiceMock.mock.calls.length).toBe(lectures);
  });

  it("joindre de nouveau, original remplacé pendant l'envoi : le message du serveur, et « Fermer » seul", async () => {
    getBlobMock.mockRejectedValue(PERDU);
    attachMock.mockImplementation(async () => {
      getInvoiceMock.mockResolvedValue(invoice({ pdfFrozenAt: "2026-03-09T09:00:00", pdfOrigin: "external" }));
      throw erreur("INVOICE_ORIGINAL_PDF_DIFFERENT");
    });
    const r = await fiche({ pdfFrozenAt: FIGE, pdfOrigin: "external" });
    await telecharger(r);
    await ouvrir(r, "reattach");
    await confirmer(r);
    await waitFor(() => expect(vu(r, "original-pdf-error")).toContain("message du serveur"));
    expect(r.queryByTestId("original-pdf-confirm")).toBeNull();
    expect(gestes(r)).toEqual(["replace"]);
  });

  it.each([
    ["délai", { code: "TIMEOUT", status: 0, message: "délai" }],
    ["panne", { code: "INTERNAL_ERROR", status: 500, message: "panne" }],
  ])("réponse perdue (%s) : le dire, relire, laisser renvoyer, même si la relecture échoue", async (_cas, err) => {
    attachMock.mockRejectedValue(err);
    const r = await fiche({});
    await ouvrir(r, "attach");
    getInvoiceMock.mockRejectedValue(err);
    const lectures = getInvoiceMock.mock.calls.length;
    await confirmer(r);
    await waitFor(() => expect(vu(r, "original-pdf-error")).toContain("sans danger"));
    expect(getInvoiceMock.mock.calls.length).toBe(lectures + 1);
    expect(actif(r, "original-pdf-confirm")).toBe(true);
    expect(r.getByTestId("invoice-detail")).toBeTruthy();
  });
});

describe("le curseur, au retour d'un enregistrement (relecture de #2311, LOW 7)", () => {
  afterEach(() => {
    pageState.state = {};
  });
  it("va au titre quand le formulaire le demande, et seulement alors (mutations : jamais ; toujours)", async () => {
    await fiche({});
    await new Promise((ok) => setTimeout(ok, 20));
    expect(document.activeElement?.tagName).not.toBe("H1");
    cleanup();
    pageState.state = { focusTitle: true };
    await fiche({});
    await waitFor(() => expect(document.activeElement?.tagName).toBe("H1"));
  });
});

describe("la facture émise ailleurs (Story 115-4)", () => {
  const AILLEURS = { status: "draft", pdfOrigin: "external", external: ORIGINAL, invoiceNumber: "WEB-77" } as const;

  it("le numéro, les montants et la référence de l'original, sans différence si elle est nulle (mutation : toujours la dire)", async () => {
    const r = await fiche(AILLEURS);
    const texte = vu(r, "invoice-external-summary");
    expect(texte).toContain("Facture émise ailleurs");
    expect(texte).toContain("WEB-77");
    expect(texte).toContain("108.10");
    expect(texte).toContain("8.10");
    expect(texte).toContain("RF18539007547034");
    expect(texte).not.toContain("différence");
  });

  it("une différence se dit à côté de son montant (mutation : différence tue)", async () => {
    const r = await fiche({ ...AILLEURS, status: "validated", external: { ...ORIGINAL, totalDifference: "-0.01" } });
    expect(vu(r, "invoice-external-summary")).toMatch(/108\.10 \(différence avec le calcul de Kesh : .0\.01\)/);
  });

  it("une facture de Kesh n'a pas ce bloc", async () => {
    const r = await fiche({});
    expect(r.queryByTestId("invoice-external-summary")).toBeNull();
  });

  it("le dialogue d'un brouillon ne parle pas des livres arrêtés (mutation : texte de la facture validée)", async () => {
    const r = await fiche(AILLEURS);
    await fireEvent.click(r.getByTestId("invoice-original-pdf-attach"));
    await waitFor(() => expect(document.querySelector('[data-testid="original-pdf-dialog"]')).not.toBeNull());
    const texte = document.querySelector('[data-testid="original-pdf-dialog"]')?.textContent;
    expect(texte).toContain("avant la validation, il ne se remplace pas");
    expect(texte).not.toContain("livres");
  });

  it("un autre PDF joint entre-temps : c'est dit, et non « pas validée » (mutation : message du serveur)", async () => {
    attachMock.mockRejectedValue(erreur("INVOICE_NOT_VALIDATED"));
    const r = await fiche(AILLEURS);
    await fireEvent.click(r.getByTestId("invoice-original-pdf-attach"));
    const q = (id: string) => document.querySelector(`[data-testid="${id}"]`);
    await waitFor(() => expect(q("original-pdf-input")).not.toBeNull());
    await fireEvent.change(q("original-pdf-input")!, { target: { files: [pdf()] } });
    getInvoiceMock.mockResolvedValue(invoice({ ...AILLEURS, pdfFrozenAt: FIGE }));
    await fireEvent.click(q("original-pdf-confirm")!);
    await waitFor(() => expect(q("original-pdf-error")?.textContent).toContain("rien n’a été changé"));
    expect(q("original-pdf-confirm")).toBeNull();
  });

  it("l'original gardé : « joignez alors le bon », sans attendre la validation (mutation : note du brouillon de Kesh)", async () => {
    const r = await fiche({ ...AILLEURS, pdfFrozenAt: FIGE });
    expect(vu(r, "invoice-original-pdf-draft-note")).toContain("joignez alors le bon.");
  });

  it.each([
    ["Admin", "TOTAL", "Le total de l’original est de 108.10, Kesh calcule 110.00.", "supprimez ce brouillon"],
    ["Comptable", "VAT", "La TVA de l’original est de 8.10, Kesh calcule 9.90.", "demandez à un administrateur de supprimer ce brouillon"],
  ])("valider avec un écart, %s, %s : les montants et quoi faire (mutations : message du serveur ; rôle ignoré)", async (role, ecart, montants, conseil) => {
    auth.currentUser.role = role;
    validateMock.mockRejectedValue({
      ...erreur(`INVOICE_EXTERNAL_${ecart}_MISMATCH`, 400),
      message: "message du serveur, vatRounding",
      details: { totalInclVat: "108.10", computedTotal: "110.00", vatTotal: "8.10", computedVat: "9.90" },
    });
    const r = await fiche(AILLEURS);
    await fireEvent.click(r.getByTestId("invoice-validate-button"));
    const dialogue = () => document.querySelector('[data-testid="invoice-validate-dialog"]');
    await waitFor(() => expect(dialogue()).not.toBeNull());
    const boutons = Array.from(dialogue()!.querySelectorAll("button"));
    await fireEvent.click(boutons.find((b) => b.textContent?.trim() === "Valider")!);
    const refus = () => document.querySelector('[data-testid="invoice-validate-error"]')?.textContent ?? "";
    await waitFor(() => expect(refus()).toContain(conseil));
    expect(refus()).toContain(montants);
    expect(refus()).not.toContain("vatRounding");
  });

  it("supprimer : le numéro redevient libre, sans trou annoncé ; un brouillon de Kesh avec son original garde l'avertissement (mutation : selon `pdfOrigin`)", async () => {
    const dialogue = () => document.querySelector('[data-testid="invoice-delete-dialog"]')?.textContent ?? "";
    const r = await fiche(AILLEURS);
    await fireEvent.click(r.getByTestId("invoice-delete-button"));
    await waitFor(() => expect(dialogue()).toContain("Son numéro redevient libre"));
    expect(dialogue()).not.toContain("trou");
    cleanup();
    const k = await fiche({ status: "draft", pdfOrigin: "external", pdfFrozenAt: FIGE });
    await fireEvent.click(k.getByTestId("invoice-delete-button"));
    await waitFor(() => expect(dialogue()).toContain("trou"));
    expect(dialogue()).not.toContain("redevient libre");
  });
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe("le PDF choisi — nom trompeur (Story 120-7a, #2284)", () => {
  it("le nom affiché au dialogue (mutation : `isolateName` retiré)", async () => {
    const r = await fiche({});
    await ouvrir(r, "attach", pdf(5, NOM_TROMPEUR));
    expectNomLisible(vu(r, "original-pdf-file"));
  });
});
