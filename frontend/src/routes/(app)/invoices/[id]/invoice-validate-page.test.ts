/**
 * La fiche facture, côté « Valider » — Story 15-5d (#429, choix C41, C46).
 *
 * Le refus de la garde à l'usage (400 `ACCOUNT_NOT_POSTABLE` : un compte
 * DÉSIGNÉ dans les réglages de facturation est devenu non imputable) s'affiche
 * **tel que le serveur l'a rédigé** — il dit déjà où agir et qui peut le
 * faire —, pour un Comptable comme pour un Admin : il n'emprunte ni le suffixe
 * « Configurez les comptes par défaut » ni le « Demandez à votre
 * administrateur » de la branche `CONFIGURATION_REQUIRED`. Et le dialogue se
 * FERME : réessayer rendrait le même refus.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Patron :
 * `invoice-write-off-page.test.ts` — mocks hoistés AVANT l'import du composant.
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
  notifyInfo: vi.fn(),
  notifyWarning: vi.fn(),
  notifyMissingFiscalYearOrFallback: vi.fn(() => false),
}));
const auth = vi.hoisted(() => ({
  currentUser: { role: "Comptable", username: "c", userId: "1" },
}));
vi.mock("$lib/app/stores/auth.svelte", () => ({ authState: auth }));

const getInvoiceMock = vi.fn();
const listSettlementsMock = vi.fn();
const cancelSettlementMock = vi.fn();
const writeOffMock = vi.fn();
const validateInvoiceMock = vi.fn();
const unvalidateInvoiceMock = vi.fn();
vi.mock("$lib/features/invoices/invoices.api", () => ({
  getInvoice: (id: number) => getInvoiceMock(id),
  listInvoiceSettlements: (id: number) => listSettlementsMock(id),
  cancelInvoiceSettlement: (id: number, sid: number) =>
    cancelSettlementMock(id, sid),
  deleteInvoice: vi.fn(),
  validateInvoice: (id: number, accord: boolean) => validateInvoiceMock(id, accord),
  unvalidateInvoice: (id: number, v: number) => unvalidateInvoiceMock(id, v),
  settleInvoice: vi.fn(),
  getInvoiceEmailPreview: vi.fn(),
  sendInvoiceEmail: vi.fn(),
  getInvoiceSettings: vi.fn(async () => ({})),
  writeOffInvoice: (id: number, req: unknown) => writeOffMock(id, req),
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
const createCreditNoteMock = vi.fn();
vi.mock("$lib/features/credit-notes/credit-notes.api", () => ({
  createCreditNote: (req: unknown) => createCreditNoteMock(req),
}));

import Page from "./+page.svelte";
import { notifyError, notifyInfo } from "$lib/shared/utils/notify";

const MESSAGE =
  "Le compte 1100, désigné dans Administration → Facturation, n’est pas imputable (compte de regroupement, de résultat ou de clôture) : un administrateur doit y désigner à sa place un compte imputable.";

function brouillon(): InvoiceResponse {
  return {
    id: 5,
    companyId: 1,
    contactId: 1,
    invoiceNumber: null,
    status: "draft",
    date: "2026-03-01",
    dueDate: "2026-03-31",
    paymentTerms: null,
    totalAmount: "100.00",
    totalTtc: "108.10",
    vatBreakdown: [],
    roundingAmount: "0",
    roundingIsPreview: true,
    journalEntryId: null,
    paidAt: null,
    emailedAt: null,
    emailedTo: null,
    projectId: null,
    dunningPausedAt: null,
    dunningPausedNote: null,
    pdfFrozenAt: null,
    pdfLanguage: null,
    isOverdue: false,
    amountSettled: null,
    amountDue: null,
    version: 1,
    createdAt: "2026-03-01T00:00:00",
    updatedAt: "2026-03-01T00:00:00",
    lines: [],
  } as unknown as InvoiceResponse;
}

beforeEach(() => {
  getInvoiceMock.mockResolvedValue(brouillon());
  listSettlementsMock.mockResolvedValue([]);
  validateInvoiceMock.mockRejectedValue({
    code: "ACCOUNT_NOT_POSTABLE",
    status: 400,
    message: MESSAGE,
  });
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  getInvoiceMock.mockReset();
  listSettlementsMock.mockReset();
  validateInvoiceMock.mockReset();
});

describe("fiche facture — validation refusée par la garde des comptes désignés", () => {
  for (const role of ["Comptable", "Admin"] as const) {
    it(`${role} : le message du serveur est affiché tel quel et le dialogue se ferme (mutations : branche CONFIGURATION_REQUIRED empruntée ; code retiré de la liste de fermeture)`, async () => {
      auth.currentUser = { role, username: "u", userId: "1" };
      const r = render(Page);
      await fireEvent.click(await r.findByTestId("invoice-validate-button"));
      await r.findByTestId("invoice-validate-dialog");
      await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
      await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(1));
      await waitFor(() => expect(notifyError).toHaveBeenCalledWith(MESSAGE));
      const affiche = vi.mocked(notifyError).mock.calls.map((c) => String(c[0])).join(" ");
      expect(affiche).not.toContain("Configurez les comptes par défaut");
      expect(affiche).not.toContain("Demandez à votre administrateur");
      await waitFor(() => expect(r.queryByTestId("invoice-validate-dialog")).toBeNull());
    });
  }
});

// Story 15-12b (#543, AC 18) — le filet sous un bilan clos : l'exercice de la facture est
// suivi d'un exercice clos (état hérité). Rien dans le dialogue ne le rend corrigeable :
// le message du serveur (qui porte la marche à suivre) est affiché tel quel et le dialogue
// se ferme.
describe("fiche facture — validation refusée par le filet sous un bilan clos", () => {
  const FILET =
    "L’exercice « Exercice 2027 », postérieur, est clôturé, et son bilan reprend tout ce qui le précède : aucune écriture datée avant sa date de début ne peut être enregistrée, modifiée ni supprimée tant qu’il l’est.";
  it("le message du serveur est affiché et le dialogue se ferme (mutation : code retiré de la liste de fermeture)", async () => {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    validateInvoiceMock.mockRejectedValue({
      code: "LATER_FISCAL_YEAR_CLOSED",
      status: 400,
      message: FILET,
      details: { fiscalYearId: 9, fiscalYearName: "Exercice 2027" },
    });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(notifyError).toHaveBeenCalledWith(FILET));
    await waitFor(() => expect(r.queryByTestId("invoice-validate-dialog")).toBeNull());
  });
});

// Story 35-3 (#537, AC8) — un compte désigné aux réglages de facturation a été retypé
// depuis sa désignation : `DESIGNATED_ACCOUNT_WRONG_TYPE`. Le message du serveur nomme le
// compte, le réglage, les deux types et dit qui agit et où ; réessayer rend le même refus.
describe("fiche facture — validation refusée pour un compte désigné de mauvais type", () => {
  const TYPE =
    "Le compte 1100, désigné comme compte créance client dans Administration → Facturation, est un compte de passif ; ce réglage demande un compte d’actif. Rien n’a été enregistré. Un administrateur doit désigner, dans le réglage concerné, un compte du bon type — ou, si ce compte a changé de type depuis sa désignation, lui rendre son type d’origine —, puis l’opération pourra être relancée telle quelle.";
  for (const role of ["Comptable", "Admin"] as const) {
    it(`${role} : le message du serveur est affiché tel quel et le dialogue se ferme (mutation M6 : code retiré de la liste de fermeture)`, async () => {
      auth.currentUser = { role, username: "u", userId: "1" };
      validateInvoiceMock.mockRejectedValue({
        code: "DESIGNATED_ACCOUNT_WRONG_TYPE",
        status: 400,
        message: TYPE,
        details: {
          rejected: [
            {
              accountId: 2,
              accountNumber: "1100",
              setting: "receivable",
              expectedType: "Asset",
              actualType: "Liability",
            },
          ],
        },
      });
      const r = render(Page);
      await fireEvent.click(await r.findByTestId("invoice-validate-button"));
      await r.findByTestId("invoice-validate-dialog");
      await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
      await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(1));
      await waitFor(() => expect(notifyError).toHaveBeenCalledWith(TYPE));
      const affiche = vi.mocked(notifyError).mock.calls.map((c) => String(c[0])).join(" ");
      expect(affiche).not.toContain("Configurez les comptes par défaut");
      await waitFor(() => expect(r.queryByTestId("invoice-validate-dialog")).toBeNull());
    });
  }
});

// Story tva1-2b (#395, AC-2, AC-7) — un brouillon porte un taux qui n'était pas en vigueur à
// la date de la facture : la validation est refusée en `VAT_RATE_NOT_VALID_AT_DATE`. Rejouer
// la validation rend le même refus tant que le brouillon n'est pas corrigé : le message du
// serveur s'affiche tel quel et le dialogue se ferme (la page de modification corrige).
describe("fiche facture — validation refusée pour un taux hors de la date", () => {
  const MSG =
    "Taux de TVA hors vigueur au 15.06.2026 : 7,7 %. Choisissez un taux valide à cette date.";
  it("le message du serveur est affiché tel quel et le dialogue se ferme", async () => {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    validateInvoiceMock.mockRejectedValue({
      code: "VAT_RATE_NOT_VALID_AT_DATE",
      status: 400,
      message: MSG,
      details: { date: "2026-06-15", rates: ["7.70"], basis: "invoice_date" },
    });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(notifyError).toHaveBeenCalledWith(MSG));
    await waitFor(() => expect(r.queryByTestId("invoice-validate-dialog")).toBeNull());
  });
});

// Story 87-6a2 (reprise du contrat de 87-6a1, revue P2 M-1) — la validation d'une facture d'une
// année en reçu, après la transition vers le convenu, rend `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`
// dans ses `warnings` : la fiche l'affiche au bandeau.
describe("fiche facture — validation qui porte de la TVA au différé après la transition", () => {
  const validee = (extra: Record<string, unknown>) =>
    ({ ...brouillon(), status: "validated", invoiceNumber: "F-1", ...extra }) as unknown as InvoiceResponse;
  async function valider() {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(1));
    return r;
  }

  it("l'avertissement est affiché au bandeau, avec montant, année et période (mutation : warnings de la validation non retenus)", async () => {
    validateInvoiceMock.mockResolvedValue(
      validee({
        warnings: [
          { code: "VAT_DEFERRED_RESTORED_AFTER_TRANSITION", details: { tax: "8.10", year: 2027, period: 1 } },
        ],
      }),
    );
    getInvoiceMock.mockResolvedValueOnce(brouillon()).mockResolvedValue(validee({}));
    const r = await valider();
    const avis = await r.findByTestId("invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION");
    expect(avis.textContent).toBe(
      "Cette opération porte 8.10 de TVA au compte différé après la transition vers les contre-prestations convenues de 2027 : cette TVA sera déclarée à la période de son règlement, et non à la période 1 de 2027. N'écrivez aucune correction à la main, le règlement la compterait une seconde fois ; faites vérifier ce point (manuel utilisateur, § « Limites connues des contre-prestations reçues »). Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la première période de 2027 : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon, faites vérifier ce point.",
    );
  });

  it("sans avertissement, aucun bandeau", async () => {
    validateInvoiceMock.mockResolvedValue(validee({ warnings: [] }));
    getInvoiceMock.mockResolvedValueOnce(brouillon()).mockResolvedValue(validee({}));
    const r = await valider();
    await waitFor(() => expect(document.querySelector('[data-testid="invoice-validate-dialog"]')).toBeNull());
    expect(r.queryByTestId("invoice-warnings")).toBeNull();
  });
});

// Story 85-4b (AC-9, C-4b-8) — `VAT_CODE_REQUIRED` : le dialogue reste ouvert et liste les lignes
// sans code (numéro, description) ; « Modifier la facture » ouvre l'édition, aucun « appliquer »
// ne s'écrit sur la fiche. Un refus qui nomme une ligne la nomme dans le dialogue.
describe("fiche facture — validation refusée faute de code TVA (85-4b, AC-9)", () => {
  const avecLignes = () =>
    ({
      ...brouillon(),
      lines: [
        { id: 1, position: 0, description: "Conseil", quantity: "1", unitPrice: "100", vatRate: "8.10", lineTotal: "100", revenueAccountId: null },
        { id: 2, position: 1, description: "Frais", quantity: "1", unitPrice: "10", vatRate: "8.10", lineTotal: "10", revenueAccountId: null },
      ],
    }) as unknown as InvoiceResponse;

  it("les lignes nommées, « Modifier la facture » vers l’édition ; le dialogue reste ouvert", async () => {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    getInvoiceMock.mockResolvedValue(avecLignes());
    validateInvoiceMock.mockRejectedValue({
      code: "VAT_CODE_REQUIRED",
      status: 400,
      message: "Une ligne chiffrée n’a pas de code TVA.",
      details: { lines: [{ position: 2, proposedVatCodeId: null, proposedSource: null }] },
    });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    const item = await r.findByTestId("invoice-validate-missing-code-2");
    expect(item.textContent).toContain("Ligne 2");
    expect(item.textContent).toContain("Frais");
    expect(r.queryByTestId("invoice-validate-missing-code-1")).toBeNull();
    expect(r.getByTestId("invoice-validate-dialog")).toBeTruthy();
    // Revue P1, L6 : le refus se lit dans le dialogue, sans doublon en notification.
    expect(notifyError).not.toHaveBeenCalled();
    const { goto } = await import("$app/navigation");
    await fireEvent.click(r.getByTestId("invoice-validate-edit"));
    expect(goto).toHaveBeenCalledWith("/invoices/5/edit");
  });

  it("un refus qui nomme une ligne (`VAT_CODE_INACTIVE`) : message du serveur et ligne nommée", async () => {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    getInvoiceMock.mockResolvedValue(avecLignes());
    validateInvoiceMock.mockRejectedValue({
      code: "VAT_CODE_INACTIVE",
      status: 400,
      message: "Ligne 1 : le code TVA est désactivé.",
      details: { line: 1, vatCodeId: 4 },
    });
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    expect((await r.findByTestId("invoice-validate-refused-line")).textContent).toContain("Conseil");
    expect(r.getByTestId("invoice-validate-error").textContent).toContain("le code TVA est désactivé");
  });
});

// Story 72-6b (#2083, AC 6) — la validation qui coche la case « Client » du contact le dit,
// par une seconde notification d'information, lue sur la RÉPONSE de la validation.
describe("fiche facture — validation qui pose le rôle client", () => {
  const PHRASE =
    "Le contact de cette facture n'était pas client : Kesh a coché sa case « Client ».";
  const validee = (extra: Record<string, unknown>) =>
    ({ ...brouillon(), status: "validated", invoiceNumber: "F-1", ...extra }) as unknown as InvoiceResponse;
  async function valider() {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(1));
  }

  it("true sur la réponse de la validation : seconde notification (mutations : jamais affichée ; lue sur getInvoice, qui n'a pas le champ)", async () => {
    validateInvoiceMock.mockResolvedValue(validee({ contactMarkedClient: true }));
    getInvoiceMock.mockResolvedValueOnce(brouillon()).mockResolvedValue(validee({}));
    await valider();
    await waitFor(() => expect(notifyInfo).toHaveBeenCalledWith(PHRASE));
    expect(notifyInfo).toHaveBeenCalledTimes(1);
  });

  for (const [nom, extra] of [
    ["false", { contactMarkedClient: false }],
    ["absent", {}],
  ] as const) {
    it(`${nom} : aucune seconde notification (mutation : affichée quand false ou absent)`, async () => {
      validateInvoiceMock.mockResolvedValue(validee(extra));
      // Même si la facture relue portait le champ, seul `updated` compte.
      getInvoiceMock
        .mockResolvedValueOnce(brouillon())
        .mockResolvedValue(validee({ contactMarkedClient: true }));
      await valider();
      await waitFor(() => expect(r_closed()).toBe(true));
      expect(notifyInfo).not.toHaveBeenCalled();
    });
  }
  function r_closed() {
    return document.querySelector('[data-testid="invoice-validate-dialog"]') === null;
  }
});

// Story 87-8 (AC-5) — `409 VAT_STATUS_TO_CONFIRM` : une question posée dans la fenêtre, qui reste
// ouverte ; *Valider quand même* donne l'accord ; l'avis de la réponse a son texte d'après.
describe("fiche facture — statut TVA à confirmer (87-8)", () => {
  const validee = (extra: Record<string, unknown>) =>
    ({ ...brouillon(), status: "validated", invoiceNumber: "F-1", ...extra }) as unknown as InvoiceResponse;
  const avis = (reason: string) => ({
    code: "VAT_STATUS_TO_CONFIRM",
    details: { reason, year: 2026, vatAmount: "1081.00" },
  });
  const refus = (reason: string) => ({ ...avis(reason), status: 409, message: `Texte du serveur : ${reason}` });
  async function demander(role = "Comptable") {
    auth.currentUser = { role, username: "u", userId: "1" };
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    return r;
  }

  for (const [reason, apres] of [
    [
      "not_registered",
      "Cette facture a été validée avec CHF 1’081.00 de TVA, alors que selon les réglages TVA de Kesh, votre société n'est pas inscrite à la TVA à cette date. Si c'est une erreur, repassez la facture en brouillon, corrigez les lignes ou l'inscription, puis validez-la de nouveau. Si la prestation date d'avant la fin de l'assujettissement, la facture peut rester ainsi ; mais Kesh ne reporte cette TVA dans aucun décompte : vérifiez qu'elle figure dans votre décompte final, sinon déclarez-la vous-même.",
    ],
    [
      "year_not_set",
      "Cette facture a été validée sans les réglages TVA de 2026 : elle n'entre pas dans les chiffres de votre décompte. Repassez-la en brouillon, complétez l'année 2026 dans Paramètres → TVA, puis validez-la de nouveau. Si un autre avis s'affiche alors, lisez-le : la facture peut encore manquer au décompte.",
    ],
  ] as const) {
    it(`${reason} : l'avis sans notification d'erreur, l'accord au second clic, le texte d'après au bandeau (mutation M-5 : le second envoi garde false)`, async () => {
      validateInvoiceMock
        .mockRejectedValueOnce(refus(reason))
        .mockResolvedValueOnce(validee({ warnings: [avis(reason)] }));
      getInvoiceMock.mockResolvedValueOnce(brouillon()).mockResolvedValue(validee({}));
      const r = await demander();
      expect((await r.findByTestId("invoice-validate-vat-status")).textContent).toContain(`Texte du serveur : ${reason}`);
      expect(r.queryByTestId("invoice-validate-error")).toBeNull();
      expect(notifyError).not.toHaveBeenCalled();
      const bouton = r.getByTestId("invoice-validate-confirm");
      expect(bouton.textContent?.trim()).toBe("Valider quand même");
      await fireEvent.click(bouton);
      const bandeau = await r.findByTestId("invoice-warning-VAT_STATUS_TO_CONFIRM");
      expect(bandeau.textContent?.replace(/\s+/g, " ").trim()).toBe(
        `${apres} Vous n'avez pas accès à ces réglages : demandez à votre administrateur.`.replace(/\s+/g, " "),
      );
      expect(validateInvoiceMock.mock.calls).toEqual([
        [5, false],
        [5, true],
      ]);
      await waitFor(() => expect(r.queryByTestId("invoice-validate-dialog")).toBeNull());
    });
  }

  it("fermer oublie l'avis : la tentative suivante redemande", async () => {
    validateInvoiceMock.mockRejectedValue(refus("not_registered"));
    const r = await demander();
    await r.findByTestId("invoice-validate-vat-status");
    await fireEvent.click(r.getByTestId("invoice-validate-cancel"));
    await waitFor(() => expect(r.queryByTestId("invoice-validate-dialog")).toBeNull());
    await fireEvent.click(r.getByTestId("invoice-validate-button"));
    await r.findByTestId("invoice-validate-dialog");
    expect(r.queryByTestId("invoice-validate-vat-status")).toBeNull();
    expect(r.getByTestId("invoice-validate-confirm").textContent?.trim()).toBe("Valider");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    await waitFor(() => expect(validateInvoiceMock).toHaveBeenCalledTimes(2));
    expect(validateInvoiceMock.mock.calls[1]).toEqual([5, false]);
  });

  it("un autre refus après l'accord : l'avis s'efface, l'erreur s'affiche", async () => {
    validateInvoiceMock
      .mockRejectedValueOnce(refus("not_registered"))
      .mockRejectedValueOnce({ code: "AUTRE", status: 409, message: "Autre refus." });
    const r = await demander();
    await r.findByTestId("invoice-validate-vat-status");
    await fireEvent.click(r.getByTestId("invoice-validate-confirm"));
    expect((await r.findByTestId("invoice-validate-error")).textContent).toContain("Autre refus.");
    expect(r.queryByTestId("invoice-validate-vat-status")).toBeNull();
  });

  it("l'avis prend le focus : le bouton « Valider quand même » ne reçoit pas une touche maintenue", async () => {
    validateInvoiceMock.mockRejectedValue(refus("not_registered"));
    const r = await demander();
    const avisAffiche = await r.findByTestId("invoice-validate-vat-status");
    await waitFor(() => expect(document.activeElement).toBe(avisAffiche));
  });

  it("le lien vers les réglages TVA, pour l'Administrateur seul ; les autres, à qui demander", async () => {
    validateInvoiceMock.mockRejectedValue(refus("year_not_set"));
    let r = await demander("Comptable");
    await r.findByTestId("invoice-validate-vat-status");
    expect(r.queryByTestId("invoice-validate-vat-settings")).toBeNull();
    expect(r.getByTestId("invoice-validate-vat-ask-admin").textContent?.trim()).toBe(
      "Vous n'avez pas accès à ces réglages : demandez à votre administrateur.",
    );
    cleanup();
    r = await demander("Admin");
    expect((await r.findByTestId("invoice-validate-vat-settings")).getAttribute("href")).toBe("/settings/vat");
    expect(r.queryByTestId("invoice-validate-vat-ask-admin")).toBeNull();
  });
});

// #1845 — la dévalidation refusée par un exercice clôturé : pour une facture, le geste
// est l'avoir (jamais une « contre-passation »). Deux codes ont leur texte propre ;
// tout autre refus garde le message du serveur.
describe("fiche facture — dévalidation refusée sous un exercice clôturé (#1845)", () => {
  function validee(): InvoiceResponse {
    return {
      ...brouillon(),
      status: "validated",
      invoiceNumber: "F-2026-0001",
      journalEntryId: 10,
    } as unknown as InvoiceResponse;
  }
  async function devalider(rejet: unknown) {
    auth.currentUser = { role: "Comptable", username: "u", userId: "1" };
    getInvoiceMock.mockResolvedValue(validee());
    unvalidateInvoiceMock.mockRejectedValue(rejet);
    const r = render(Page);
    await fireEvent.click(await r.findByTestId("invoice-unvalidate-button"));
    await r.findByTestId("invoice-unvalidate-dialog");
    await fireEvent.click(r.getByTestId("invoice-unvalidate-confirm"));
    await waitFor(() => expect(unvalidateInvoiceMock).toHaveBeenCalledTimes(1));
    return (await r.findByTestId("invoice-unvalidate-error")).textContent ?? "";
  }
  afterEach(() => unvalidateInvoiceMock.mockReset());

  it("exercice de la facture clôturé : l'encadré propose l'avoir, non le message du serveur (mutation : branche retirée)", async () => {
    const texte = await devalider({
      code: "FISCAL_YEAR_CLOSED",
      status: 400,
      message: "MOTIF-SERVEUR",
    });
    expect(texte).toContain("avoir");
    expect(texte).not.toContain("MOTIF-SERVEUR");
    expect(notifyError).toHaveBeenCalledWith(expect.stringContaining("avoir"));
  });

  it("exercice postérieur clôturé : l'encadré nomme l'exercice et propose l'avoir (mutation : nom perdu)", async () => {
    const texte = await devalider({
      code: "LATER_FISCAL_YEAR_CLOSED",
      status: 400,
      message: "MOTIF-SERVEUR",
      details: { fiscalYearId: 9, fiscalYearName: "Exercice 2027" },
    });
    expect(texte).toContain("avoir");
    expect(texte).toContain("Exercice 2027");
    expect(texte).not.toContain("MOTIF-SERVEUR");
    expect(texte).not.toContain("contre-passation");
  });

  it("un autre refus garde le message du serveur (mutation : texte propre étendu à tout code)", async () => {
    const texte = await devalider({
      code: "PERIOD_LOCKED",
      status: 400,
      message: "MOTIF-SERVEUR",
    });
    expect(texte).toContain("MOTIF-SERVEUR");
  });
});
