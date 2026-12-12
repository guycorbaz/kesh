import path from "node:path";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type TestInfo } from "@playwright/test";
import {
  seedTestState,
  clearAuthStorage,
  authedApiContext,
  disposeContextSafe,
} from "./helpers/test-state";
import { todayInZurich } from "./helpers/api-fixtures";

test.beforeAll(async () => {
  await seedTestState("with-company");
});

test.afterEach(async ({ page }) => {
  await clearAuthStorage(page);
});

/**
 * Tests E2E — Lots de paiement pain.001 (Story 12.3, #191).
 *
 * Parcours : enregistrer une facture fournisseur (avec IBAN) + générer un lot (API),
 * puis confirmer le lot via l'UI → le lot passe « Confirmé » et la facture « payée ».
 */

async function login(page: import("@playwright/test").Page) {
  await page.goto("/login");
  await page.fill("#username", "admin");
  await page.fill("#password", "admin123");
  await page.click('button[type="submit"]');
  await expect(page).toHaveURL("/");
}

function uniq(prefix: string): string {
  return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

/** Garantit la config (compte créanciers + compte de charge) et retourne un bank account avec journal_account_id. */
async function ensureSetup(page: import("@playwright/test").Page): Promise<{
  expenseAccountId: number;
  bankAccountId: number;
}> {
  const ctx = await authedApiContext(page);
  try {
    const accRes = await ctx.get("/api/v1/accounts");
    const accounts = (await accRes.json()) as Array<{
      id: number;
      number: string;
      accountType: string;
      active: boolean;
      postable: boolean;
    }>;
    const payable = accounts.find((a) => a.number === "2000");
    const expense = accounts.find(
      (a) => a.accountType === "Expense" && a.active && a.postable,
    );
    const liquid = accounts.find(
      (a) => a.accountType === "Asset" && a.active && a.postable,
    );
    expect(payable && expense && liquid).toBeTruthy();

    // Le seed `with-company` (`seed_accounting_company`) ne désigne pas le compte
    // créanciers : on le pose ici quand il manque (Story 15-5d, AC6 — contournement
    // gardé ; il ne dépend pas de #521).
    const sRes = await ctx.get("/api/v1/company/invoice-settings");
    const s = await sRes.json();
    if (s.defaultPayableAccountId == null) {
      const put = await ctx.put("/api/v1/company/invoice-settings", {
        data: { ...s, defaultPayableAccountId: payable!.id },
      });
      expect(put.ok()).toBeTruthy();
    }

    // Compte bancaire avec journal_account_id.
    const banksRes = await ctx.get("/api/v1/bank-accounts");
    const banks = (await banksRes.json()) as Array<{
      id: number;
      journalAccountId: number | null;
    }>;
    let bank = banks.find((b) => b.journalAccountId !== null);
    if (!bank) {
      // Créer un compte bancaire + lier au compte liquide.
      const createRes = await ctx.post("/api/v1/bank-accounts", {
        data: {
          bankName: "Banque E2E",
          iban: "CH9300762011623852957",
          isPrimary: banks.length === 0,
        },
      });
      expect(
        createRes.ok(),
        `create bank failed: ${createRes.status()}`,
      ).toBeTruthy();
      const created = await createRes.json();
      const patchRes = await ctx.put(`/api/v1/bank-accounts/${created.id}`, {
        data: { ...created, journalAccountId: liquid!.id },
      });
      expect(
        patchRes.ok(),
        `link bank failed: ${patchRes.status()}`,
      ).toBeTruthy();
      bank = { id: created.id, journalAccountId: liquid!.id };
    }
    return { expenseAccountId: expense!.id, bankAccountId: bank.id };
  } finally {
    await disposeContextSafe(ctx);
  }
}

async function createSupplierWithInvoice(
  page: import("@playwright/test").Page,
  expenseAccountId: number,
): Promise<number> {
  const ctx = await authedApiContext(page);
  try {
    const supRes = await ctx.post("/api/v1/contacts", {
      data: {
        contactType: "Entreprise",
        name: uniq("Fourn"),
        isClient: false,
        isSupplier: true,
      },
    });
    const supplierId = (await supRes.json()).id as number;
    const today = todayInZurich();
    const invRes = await ctx.post("/api/v1/supplier-invoices", {
      data: {
        contactId: supplierId,
        supplierInvoiceNumber: uniq("FF"),
        invoiceDate: today,
        creditorIban: "CH5604835012345678009",
        paymentReference: "Facture E2E",
        lines: [
          {
            description: "Achat",
            quantity: "1",
            unitPrice: "100.00",
            vatRate: "0",
            expenseAccountId,
          },
        ],
      },
    });
    expect(
      invRes.ok(),
      `create supplier invoice failed: ${invRes.status()}`,
    ).toBeTruthy();
    const draft = (await invRes.json()) as { id: number; version: number };
    // Story v017-4b (#849, AC-30) : la création rend un BROUILLON, qu'aucun lot ne
    // prend ; la facture se valide d'abord.
    const val = await ctx.post(
      `/api/v1/supplier-invoices/${draft.id}/validate`,
      {
        data: { version: draft.version },
      },
    );
    expect(
      val.ok(),
      `validate supplier invoice failed: ${val.status()}`,
    ).toBeTruthy();
    return draft.id;
  } finally {
    await disposeContextSafe(ctx);
  }
}

test.describe("Lots de paiement pain.001", () => {
  test("génère un lot et le confirme via l’UI → facture payée", async ({
    page,
  }) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const invoiceId = await createSupplierWithInvoice(page, expenseAccountId);

    // Génération du lot via API.
    const ctx = await authedApiContext(page);
    let batchId: number;
    try {
      const today = todayInZurich();
      const res = await ctx.post("/api/v1/payment-batches", {
        data: {
          bankAccountId,
          requestedExecutionDate: today,
          supplierInvoiceIds: [invoiceId],
        },
      });
      expect(res.ok(), `create batch failed: ${res.status()}`).toBeTruthy();
      const body = await res.json();
      expect(body.batch).not.toBeNull();
      batchId = body.batch.id as number;
    } finally {
      await disposeContextSafe(ctx);
    }

    // Détail + confirmation via UI.
    await page.goto(`/payment-batches/${batchId}`);
    // ⚠️ L'assertion porte sur le CODE (`data-status`), jamais sur le libellé affiché.
    // Dans sa rédaction précédente elle attendait `/Généré/i` — un verrou de français que
    // NI la spec de la 23-3b NI ses deux greps de contrôle n'avaient vu, parce que ce
    // n'est ni un `getByText` ni un `getByRole({ name })` mais une assertion de CONTENU
    // sur un sélecteur déjà stable. Seule la suite réellement exécutée l'a révélé.
    await expect(page.getByTestId("payment-batch-status")).toHaveAttribute(
      "data-status",
      "generated",
    );
    await page.getByTestId("payment-batch-confirm").click();
    await expect(page.getByTestId("payment-batch-status")).toHaveAttribute(
      "data-status",
      "confirmed",
    );

    // Vérif backend : lot confirmé + facture payée.
    const ctx2 = await authedApiContext(page);
    try {
      const inv = await (
        await ctx2.get(`/api/v1/supplier-invoices/${invoiceId}`)
      ).json();
      expect(inv.status).toBe("paid");
      expect(inv.settlementType).toBe("bank_transfer");
      // pain.001 téléchargeable.
      const pain = await ctx2.get(`/api/v1/payment-batches/${batchId}/pain001`);
      expect(pain.status()).toBe(200);
      expect(pain.headers()["content-type"]).toContain("xml");
      const xml = await pain.text();
      expect(xml).toContain("pain.001.001.09");
    } finally {
      await disposeContextSafe(ctx2);
    }
  });
});

/** Captures (thème clair) : `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon la sortie du test. */
function capturePath(testInfo: TestInfo, name: string): string {
  const dossier = process.env.KESH_E2E_CAPTURES_DIR;
  return dossier
    ? path.join(dossier, `${name}.png`)
    : testInfo.outputPath(`${name}.png`);
}

test.describe("Lots de paiement — réponse perdue (Story 73-1b, #1356)", () => {
  test("le lot créé, la réponse perdue : avis, liste relue, aucun renvoi, reprise", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId } = await ensureSetup(page);
    await createSupplierWithInvoice(page, expenseAccountId);

    await page.goto("/payment-batches");
    // Nombre de lots avant l'envoi (liste chargée) : la relecture se prouve par un lot de plus.
    await page.waitForLoadState("networkidle");
    const lignes = page.getByTestId("payment-batch-row");
    const avant = await lignes.count();
    await page.getByTestId("payment-batch-new").click();
    const form = page.getByTestId("payment-batch-form");
    await form.locator("select").selectOption({ index: 1 });
    await page.getByTestId("payment-batch-invoice-checkbox").first().check();

    // Issue inconnue simulée : le serveur crée le lot, la réponse n'arrive jamais.
    let envois = 0;
    await page.route("**/api/v1/payment-batches", async (route) => {
      if (route.request().method() !== "POST") return route.fallback();
      envois += 1;
      await route.fetch();
      await route.abort("connectionreset");
    });
    await page.getByTestId("payment-batch-submit").click();

    const avis = page.getByTestId("payment-batch-unknown-outcome");
    await expect(avis).toBeVisible();
    await expect(avis).toContainText("Le lot a peut-être été créé");
    // La liste a été relue : le lot que la réponse perdue n'a pas annoncé y figure,
    // une ligne de plus qu'avant l'envoi (non vraie par construction).
    await expect(lignes).toHaveCount(avant + 1);
    // Écran figé : rien ne part.
    await expect(page.getByTestId("payment-batch-submit")).toBeDisabled();
    expect(envois).toBe(1);
    await page.screenshot({
      path: capturePath(testInfo, "73-1b-7-lot-avis-fige"),
      fullPage: true,
      animations: "disabled",
    });

    // « J'ai vérifié… » : la saisie est rendue, la sélection gardée, rien n'est envoyé.
    await page.getByTestId("payment-batch-resume-entry").click();
    await expect(avis).toHaveCount(0);
    await expect(
      page.getByTestId("payment-batch-invoice-checkbox").first(),
    ).toBeChecked();
    await expect(page.getByTestId("payment-batch-submit")).toBeEnabled();
    expect(envois).toBe(1);
    await page.screenshot({
      path: capturePath(testInfo, "73-1b-8-lot-apres-verification"),
      fullPage: true,
      animations: "disabled",
    });

    // Le renvoi ne crée pas de second lot : la facture est déjà dans un lot créé.
    await page.unroute("**/api/v1/payment-batches");
    await page.getByTestId("payment-batch-submit").click();
    await expect(page.getByTestId("payment-batch-result")).toContainText(
      "Déjà dans un lot créé",
    );
  });
});

// ---------------------------------------------------------------------------
// Story 89-1 (#1873, #1913) — la facture d'un lot téléchargé ne part jamais deux fois.
// ---------------------------------------------------------------------------

/** Crée un lot sur `ids` par l'API ; rend son id. */
async function lotParApi(
  page: import("@playwright/test").Page,
  bankAccountId: number,
  ids: number[],
): Promise<number> {
  const ctx = await authedApiContext(page);
  try {
    const res = await ctx.post("/api/v1/payment-batches", {
      data: {
        bankAccountId,
        requestedExecutionDate: todayInZurich(),
        supplierInvoiceIds: ids,
      },
    });
    expect(res.ok(), `create batch failed: ${res.status()}`).toBeTruthy();
    const body = await res.json();
    expect(body.batch, JSON.stringify(body)).not.toBeNull();
    return body.batch.id as number;
  } finally {
    await disposeContextSafe(ctx);
  }
}

/** Un appel d'API sous la session de la page ; rend `(statut, corps)`. */
async function api(
  page: import("@playwright/test").Page,
  method: "get" | "post",
  url: string,
  data?: unknown,
): Promise<{ status: number; body: unknown; text: string }> {
  const ctx = await authedApiContext(page);
  try {
    const res = method === "get" ? await ctx.get(url) : await ctx.post(url, { data });
    const text = await res.text();
    let body: unknown = null;
    try {
      body = JSON.parse(text);
    } catch {
      body = null;
    }
    return { status: res.status(), body, text };
  } finally {
    await disposeContextSafe(ctx);
  }
}

async function loginAs(
  page: import("@playwright/test").Page,
  username: string,
  password: string,
) {
  await clearAuthStorage(page);
  await page.goto("/login");
  await page.fill("#username", username);
  await page.fill("#password", password);
  await page.click('button[type="submit"]');
  await expect(page).toHaveURL("/");
}

test.describe("Lots de paiement — fichier téléchargé, libération, annulation (Story 89-1)", () => {
  test("Administrateur : télécharger, retélécharger, libérer, confirmer ; annuler un second lot", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const f1 = await createSupplierWithInvoice(page, expenseAccountId);
    const f2 = await createSupplierWithInvoice(page, expenseAccountId);
    const lot = await lotParApi(page, bankAccountId, [f1, f2]);

    await page.goto(`/payment-batches/${lot}`);
    const etat = page.getByTestId("payment-batch-file-state");
    await expect(etat).toHaveAttribute("data-state", "not_downloaded");
    await page.screenshot({ path: capturePath(testInfo, "01-lot-jamais-telecharge"), fullPage: true });

    // Premier téléchargement : aucun dialogue.
    const premier = page.waitForEvent("download");
    await page.getByTestId("payment-batch-download").click();
    const contenu1 = await (await premier).createReadStream();
    const morceaux1: Buffer[] = [];
    for await (const m of contenu1) morceaux1.push(m as Buffer);
    await expect(etat).toHaveAttribute("data-state", "downloaded");
    await expect(page.getByTestId("payment-batch-download-warning")).toHaveCount(0);
    await page.screenshot({ path: capturePath(testInfo, "02-lot-telecharge"), fullPage: true });

    // Second téléchargement : l'avertissement, puis le même fichier.
    await page.getByTestId("payment-batch-download").click();
    await expect(page.getByTestId("payment-batch-download-warning")).toBeVisible();
    await page.screenshot({ path: capturePath(testInfo, "03-avertissement-second-telechargement") });
    const second = page.waitForEvent("download");
    await page.getByTestId("payment-batch-download-warning-confirm").click();
    const contenu2 = await (await second).createReadStream();
    const morceaux2: Buffer[] = [];
    for await (const m of contenu2) morceaux2.push(m as Buffer);
    expect(Buffer.concat(morceaux2).equals(Buffer.concat(morceaux1))).toBe(true);

    // Libérer la première facture : case obligatoire, date d'exécution affichée.
    await page
      .locator(`[data-testid="payment-batch-item"][data-invoice-id="${f1}"]`)
      .getByTestId("payment-batch-item-release")
      .click();
    const dialogue = page.getByTestId("payment-batch-release-dialog");
    await expect(dialogue).toBeVisible();
    await expect(dialogue).toContainText("Date d’exécution demandée");
    const confirmer = page.getByTestId("payment-batch-release-dialog-confirm");
    await expect(confirmer).toBeDisabled();
    await page.screenshot({ path: capturePath(testInfo, "04-liberation-vide") });
    await page.getByTestId("payment-batch-release-dialog-checkbox").check();
    await expect(confirmer).toBeEnabled();
    // La transition d'opacité du bouton finie : la capture montre l'état « prêt ».
    await expect(confirmer).toHaveCSS("opacity", "1");
    await page.screenshot({ path: capturePath(testInfo, "05-liberation-prete") });
    await confirmer.click();
    await expect(page.getByTestId("payment-batch-item-released")).toHaveCount(1);
    await expect(page.getByTestId("payment-batch-download")).toHaveCount(0);
    await expect(page.getByTestId("payment-batch-download-blocked")).toHaveAttribute(
      "data-reason",
      "partly_released",
    );
    await page.screenshot({ path: capturePath(testInfo, "06-ligne-liberee-sans-telechargement"), fullPage: true });

    // Confirmer : la facture libérée reste ouverte.
    await page.getByTestId("payment-batch-confirm").click();
    await expect(page.getByTestId("payment-batch-status")).toHaveAttribute("data-status", "confirmed");
    const f1Etat = (await api(page, "get", `/api/v1/supplier-invoices/${f1}`)).body as { status: string };
    expect(f1Etat.status).toBe("open");
    const f2Etat = (await api(page, "get", `/api/v1/supplier-invoices/${f2}`)).body as { status: string };
    expect(f2Etat.status).toBe("paid");

    // Second lot, téléchargé : « Annuler le lot » ouvre le dialogue des deux motifs.
    const lot2 = await lotParApi(page, bankAccountId, [f1]);
    expect((await api(page, "get", `/api/v1/payment-batches/${lot2}/pain001`)).status).toBe(200);
    await page.goto(`/payment-batches/${lot2}`);
    await page.getByTestId("payment-batch-cancel-declared").click();
    const annulation = page.getByTestId("payment-batch-cancel-declared-dialog");
    await expect(annulation).toBeVisible();
    const annuler = page.getByTestId("payment-batch-cancel-declared-dialog-confirm");
    await expect(annuler).toBeDisabled();
    await page.screenshot({ path: capturePath(testInfo, "07-annulation-vide") });
    await page.getByTestId("payment-batch-cancel-declared-dialog-choice-payments_rejected").check();
    await expect(annuler).toBeDisabled();
    await page.screenshot({ path: capturePath(testInfo, "08-annulation-motif-sans-case") });
    await page.getByTestId("payment-batch-cancel-declared-dialog-checkbox").check();
    await expect(annuler).toBeEnabled();
    await expect(annuler).toHaveCSS("opacity", "1");
    await page.screenshot({ path: capturePath(testInfo, "09-annulation-prete") });
    await annuler.click();
    await expect(page.getByTestId("payment-batch-status")).toHaveAttribute("data-status", "cancelled");
    await expect(page.getByTestId("payment-batch-cancel-declaration")).toHaveAttribute(
      "data-declaration",
      "payments_rejected",
    );
    await expect(page.getByTestId("payment-batch-download")).toHaveCount(0);
    await page.screenshot({ path: capturePath(testInfo, "10-lot-annule-motif"), fullPage: true });

    // La liste marque les fichiers téléchargés.
    await page.goto("/payment-batches");
    await expect(page.getByTestId("payment-batch-row-file-state").first()).toBeVisible();
    await page.screenshot({ path: capturePath(testInfo, "11-liste-marques"), fullPage: true });
  });

  test("Comptable : renvoi à un administrateur ; annulation du règlement à case, facture retenue", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const username = `compta-89-${Date.now()}`;
    const cree = await api(page, "post", "/api/v1/users", {
      username,
      password: "MotDePasse12345",
      role: "Comptable",
    });
    expect(cree.status, cree.text).toBe(201);
    const f1 = await createSupplierWithInvoice(page, expenseAccountId);
    const f2 = await createSupplierWithInvoice(page, expenseAccountId);
    const lotTelecharge = await lotParApi(page, bankAccountId, [f1]);
    expect((await api(page, "get", `/api/v1/payment-batches/${lotTelecharge}/pain001`)).status).toBe(200);
    const lotConfirme = await lotParApi(page, bankAccountId, [f2]);
    const conf = await api(page, "post", `/api/v1/payment-batches/${lotConfirme}/confirm`, {
      paymentDate: todayInZurich(),
    });
    expect(conf.status, conf.text).toBe(200);

    await loginAs(page, username, "MotDePasse12345");
    await page.goto(`/payment-batches/${lotTelecharge}`);
    await expect(page.getByTestId("payment-batch-cancel-admin-only")).toBeVisible();
    await expect(page.getByTestId("payment-batch-cancel")).toHaveCount(0);
    await expect(page.getByTestId("payment-batch-item-release")).toHaveCount(0);
    await page.screenshot({ path: capturePath(testInfo, "12-vue-comptable-lot-telecharge"), fullPage: true });

    // Facture payée par un lot confirmé : le dialogue à case de l'annulation du règlement.
    await page.goto(`/supplier-invoices/${f2}`);
    await page.getByTestId("supplier-invoice-settlement-cancel").click();
    const dialogue = page.getByTestId("supplier-invoice-held-settlement-cancel");
    await expect(dialogue).toBeVisible();
    await expect(dialogue).toContainText(`retenue par le lot de paiement n° ${lotConfirme}`);
    const confirmer = page.getByTestId("supplier-invoice-held-settlement-cancel-confirm");
    await expect(confirmer).toBeDisabled();
    await page.screenshot({ path: capturePath(testInfo, "13-annulation-reglement-vide") });
    await page.getByTestId("supplier-invoice-held-settlement-cancel-checkbox").check();
    await expect(confirmer).toBeEnabled();
    await expect(confirmer).toHaveCSS("opacity", "1");
    await page.screenshot({ path: capturePath(testInfo, "14-annulation-reglement-case-cochee") });
    await confirmer.click();
    await expect
      .poll(async () => ((await api(page, "get", `/api/v1/supplier-invoices/${f2}`)).body as { status: string }).status)
      .toBe("open");

    // Un nouveau lot la refuse : retenue par le lot confirmé.
    const nouveau = await api(page, "post", "/api/v1/payment-batches", {
      bankAccountId,
      requestedExecutionDate: todayInZurich(),
      supplierInvoiceIds: [f2],
    });
    expect(nouveau.status).toBe(200);
    const corps = nouveau.body as { batch: unknown; failed: Array<{ errorCode: string }> };
    expect(corps.batch).toBeNull();
    expect(corps.failed[0].errorCode).toBe("SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH");

    // Le formulaire de création dit le refus.
    const numero = ((await api(page, "get", `/api/v1/supplier-invoices/${f2}`)).body as {
      internalNumber: string;
    }).internalNumber;
    await page.goto("/payment-batches");
    await page.getByTestId("payment-batch-new").click();
    const form = page.getByTestId("payment-batch-form");
    await form.locator("select").selectOption({ index: 1 });
    await form
      .locator("label")
      .filter({ hasText: numero })
      .getByTestId("payment-batch-invoice-checkbox")
      .check();
    await page.getByTestId("payment-batch-submit").click();
    await expect(page.getByTestId("payment-batch-result")).toContainText(
      `Retenue par le lot de paiement n° ${lotConfirme} : un administrateur doit d'abord la libérer`,
    );
    await page.screenshot({ path: capturePath(testInfo, "15-refus-au-formulaire"), fullPage: true });
  });

  test("lot jamais téléchargé : le geste ordinaire d'annulation", async ({ page }) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const f = await createSupplierWithInvoice(page, expenseAccountId);
    const lot = await lotParApi(page, bankAccountId, [f]);
    await page.goto(`/payment-batches/${lot}`);
    await expect(page.getByTestId("payment-batch-cancel-declared")).toHaveCount(0);
    page.once("dialog", (d) => d.accept());
    await page.getByTestId("payment-batch-cancel").click();
    await expect(page.getByTestId("payment-batch-status")).toHaveAttribute("data-status", "cancelled");
  });
});

// ---------------------------------------------------------------------------
// Story 96-9 (#1879) — le formulaire grise les factures déjà dans un lot créé.
// ---------------------------------------------------------------------------

/** Le numéro interne d'une facture fournisseur (la ligne du formulaire le porte). */
async function numeroInterne(
  page: import("@playwright/test").Page,
  id: number,
): Promise<string> {
  const res = await api(page, "get", `/api/v1/supplier-invoices/${id}`);
  return (res.body as { internalNumber: string }).internalNumber;
}

test.describe("Lots de paiement — factures déjà dans un lot (Story 96-9, #1879)", () => {
  test("case inactive, « Déjà dans le lot n° N » et lien ; la facture libre reste cochable", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const dansLot = await createSupplierWithInvoice(page, expenseAccountId);
    const libre = await createSupplierWithInvoice(page, expenseAccountId);
    const lot = await lotParApi(page, bankAccountId, [dansLot]);
    const numDansLot = await numeroInterne(page, dansLot);
    const numLibre = await numeroInterne(page, libre);

    await page.goto("/payment-batches");
    await page.getByTestId("payment-batch-new").click();
    const form = page.getByTestId("payment-batch-form");
    const ligneLot = form.locator("label").filter({ hasText: numDansLot });
    const ligneLibre = form.locator("label").filter({ hasText: numLibre });
    await expect(ligneLot.getByTestId("payment-batch-invoice-checkbox")).toBeDisabled();
    const lien = ligneLot.getByTestId("payment-batch-invoice-in-batch");
    await expect(lien).toHaveText(`Déjà dans le lot n° ${lot}`);
    await expect(lien).toHaveAttribute("href", `/payment-batches/${lot}`);
    await expect(ligneLibre.getByTestId("payment-batch-invoice-checkbox")).toBeEnabled();
    await expect(ligneLibre.getByTestId("payment-batch-invoice-in-batch")).toHaveCount(0);
    await page.screenshot({
      path: capturePath(testInfo, "96-9-a-formulaire-factures-grisees"),
      fullPage: true,
      animations: "disabled",
    });

    await lien.click();
    await expect(page).toHaveURL(`/payment-batches/${lot}`);
  });

  test("toutes les factures dans un lot : la liste reste, sans « Aucune facture »", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId } = await ensureSetup(page);
    await createSupplierWithInvoice(page, expenseAccountId);
    // Toutes grisées : la réponse de la liste est réécrite (le décor partagé de la
    // suite garde des factures libres), le rendu seul est en jeu.
    await page.route("**/api/v1/supplier-invoices?*status=open*", async (route) => {
      const res = await route.fetch();
      const corps = await res.json();
      corps.items = corps.items.map((i: object) => ({ ...i, openPaymentBatchId: 1 }));
      await route.fulfill({ response: res, json: corps });
    });
    await page.goto("/payment-batches");
    await page.getByTestId("payment-batch-new").click();
    const form = page.getByTestId("payment-batch-form");
    const cases = form.getByTestId("payment-batch-invoice-checkbox");
    await expect(cases.first()).toBeDisabled();
    expect(await cases.evaluateAll((l) => l.every((c) => (c as HTMLInputElement).disabled))).toBe(
      true,
    );
    await expect(form).not.toContainText("Aucune facture fournisseur validée à payer");
    await page.screenshot({
      path: capturePath(testInfo, "96-9-b-toutes-grisees"),
      fullPage: true,
      animations: "disabled",
    });
  });

  test("liste antérieure au lot : le serveur refuse encore « Déjà dans un lot créé »", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const f = await createSupplierWithInvoice(page, expenseAccountId);
    const num = await numeroInterne(page, f);
    await page.goto("/payment-batches");
    await page.getByTestId("payment-batch-new").click();
    const form = page.getByTestId("payment-batch-form");
    const ligne = form.locator("label").filter({ hasText: num });
    await expect(ligne.getByTestId("payment-batch-invoice-checkbox")).toBeEnabled();
    // Un autre onglet crée le lot : la liste affichée ne le sait pas.
    await lotParApi(page, bankAccountId, [f]);
    await form.locator("select").selectOption({ index: 1 });
    await ligne.getByTestId("payment-batch-invoice-checkbox").check();
    await page.getByTestId("payment-batch-submit").click();
    await expect(page.getByTestId("payment-batch-result")).toContainText(
      "Déjà dans un lot créé",
    );
    await page.screenshot({
      path: capturePath(testInfo, "96-9-c-refus-inchange"),
      fullPage: true,
      animations: "disabled",
    });
  });
});

test.describe("Facture dans un lot « Créé » — l'avis de la fiche (Story 96-10, #1880)", () => {
  test("l'avis remplace le formulaire, mène au lot ; le lot annulé, le formulaire revient ; Consultation voit l'avis", async ({
    page,
  }, testInfo) => {
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const f = await createSupplierWithInvoice(page, expenseAccountId);
    const lot = await lotParApi(page, bankAccountId, [f]);
    const jour = todayInZurich().split("-").reverse().join(".");

    await page.goto(`/supplier-invoices/${f}`);
    const avis = page.getByTestId("supplier-invoice-pay-in-batch");
    await expect(avis).toContainText(`lot n° ${lot}`);
    await expect(avis).toContainText(jour);
    await expect(page.getByTestId("supplier-invoice-pay")).toHaveCount(0);
    await expect(page.getByTestId("supplier-invoice-pay-submit")).toHaveCount(0);
    await page.screenshot({ path: capturePath(testInfo, "21-avis-administrateur"), fullPage: true });

    // Le lien mène au lot.
    await avis.getByRole("link").click();
    await expect(page).toHaveURL(new RegExp(`/payment-batches/${lot}$`));

    // Consultation voit le même avis.
    const username = `consult-lot-${Date.now()}`;
    const ctx = await authedApiContext(page);
    try {
      const res = await ctx.post("/api/v1/users", {
        data: { username, password: "MotDePasse12345", role: "Consultation" },
      });
      expect(res.ok(), `create user: ${res.status()}`).toBeTruthy();
    } finally {
      await disposeContextSafe(ctx);
    }
    await clearAuthStorage(page);
    await page.goto("/login");
    await page.fill("#username", username);
    await page.fill("#password", "MotDePasse12345");
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL("/");
    await page.goto(`/supplier-invoices/${f}`);
    await expect(page.getByTestId("supplier-invoice-pay-in-batch")).toContainText(`lot n° ${lot}`);
    await expect(page.getByTestId("supplier-invoice-pay")).toHaveCount(0);
    await page.screenshot({ path: capturePath(testInfo, "22-avis-consultation"), fullPage: true });

    // Le lot annulé (administrateur), la fiche rouvre son formulaire.
    await clearAuthStorage(page);
    await login(page);
    await page.goto(`/payment-batches/${lot}`);
    page.once("dialog", (d) => d.accept());
    await page.getByTestId("payment-batch-cancel").click();
    await expect(page.getByTestId("payment-batch-status")).toHaveAttribute("data-status", "cancelled");
    await page.goto(`/supplier-invoices/${f}`);
    await expect(page.getByTestId("supplier-invoice-pay-submit")).toBeEnabled();
    await expect(page.getByTestId("supplier-invoice-pay-in-batch")).toHaveCount(0);
    await page.screenshot({ path: capturePath(testInfo, "23-formulaire-apres-annulation"), fullPage: true });
  });
});

// Story 98-8 (#2062) — la ligne d'un lot s'ouvre au clavier ; AC5 (axe) et AC6 (pas de défilement horizontal).
test.describe("Lots de paiement — la liste au clavier (98-8, #2062)", () => {
  async function creerLot(page: import("@playwright/test").Page): Promise<number> {
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    const invoiceId = await createSupplierWithInvoice(page, expenseAccountId);
    const ctx = await authedApiContext(page);
    try {
      const res = await ctx.post("/api/v1/payment-batches", {
        data: {
          bankAccountId,
          requestedExecutionDate: todayInZurich(),
          supplierInvoiceIds: [invoiceId],
        },
      });
      expect(res.ok(), `create batch failed: ${res.status()}`).toBeTruthy();
      return (await res.json()).batch.id as number;
    } finally {
      await disposeContextSafe(ctx);
    }
  }

  test("Tab atteint le lien « Voir le lot », Entrée ouvre le lot", async ({ page }) => {
    await login(page);
    const id = await creerLot(page);
    await page.goto("/payment-batches");
    const lien = page.locator(`a[href="/payment-batches/${id}"][data-testid="payment-batch-open"]`);
    await expect(lien).toBeVisible();
    await expect(lien).toHaveAttribute("aria-label", `Voir le lot #${id}`);
    await lien.focus();
    await expect(lien).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(new RegExp(`/payment-batches/${id}$`));
  });

  test("AC5 — axe-core sans violations sur la liste peuplée", async ({ page }) => {
    await login(page);
    await creerLot(page);
    await page.goto("/payment-batches");
    await expect(page.getByTestId("payment-batch-open").first()).toBeVisible();
    await page.waitForLoadState("networkidle");
    const results = await new AxeBuilder({ page }).analyze();
    expect(results.violations).toEqual([]);
  });

  test("AC6 — aucun défilement horizontal au-delà de celui de l’accueil, à 1280 et 1024 px", async ({ page }) => {
    await login(page);
    await creerLot(page);
    // Écart à la fiche : à 1024 px la mise en page de l'application déborde déjà partout (la page
    // d'accueil mesure 1280 de large) ; la liste ne doit donc pas dépasser le débordement de l'accueil.
    await page.goto("/");
    const [fond] = await page.evaluate(() => [document.documentElement.scrollWidth]);
    for (const width of [1280, 1024]) {
      await page.setViewportSize({ width, height: 800 });
      await page.goto("/payment-batches");
      await expect(page.getByTestId("payment-batch-open").first()).toBeVisible();
      const [scroll, client] = await page.evaluate(() => [
        document.documentElement.scrollWidth,
        document.documentElement.clientWidth,
      ]);
      expect(scroll, `${width} px`).toBeLessThanOrEqual(Math.max(client, fond));
    }
  });
});
