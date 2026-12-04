import path from "node:path";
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
