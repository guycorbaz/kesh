import path from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { seedTestState, clearAuthStorage } from "./helpers/test-state";
import {
  createSupplierWithInvoice,
  ensureSetup,
  login,
  lotParApi,
} from "./helpers/payment-batches-fixtures";

/**
 * Story 106-4 (#906) — la liste des lots de paiement se pagine : cinquante par page, au-delà
 * de cent lots rien ne disparaît. Dans son propre fichier : 51 lots « créés » fausseraient le
 * décompte avant/après de `payment-batches.spec.ts`. Cibles par `data-testid` seulement.
 */
test.beforeAll(async () => {
  await seedTestState("with-company");
});

test.afterEach(async ({ page }) => {
  await clearAuthStorage(page);
});

/** Capture de la recette visuelle (`KESH_E2E_CAPTURES_DIR`), sinon dans le dossier du test. */
async function capture(page: Page, name: string) {
  const dossier = process.env.KESH_E2E_CAPTURES_DIR;
  if (!dossier) return;
  await page.screenshot({
    path: path.join(dossier, `${name}.png`),
    fullPage: true,
    animations: "disabled",
  });
}

test.describe("Lots de paiement — pagination (#906)", () => {
  test("51 lots : 50 sur la première page, 1 sur la seconde, retour par Précédent", async ({
    page,
  }) => {
    test.setTimeout(300_000);
    await login(page);
    const { expenseAccountId, bankAccountId } = await ensureSetup(page);
    await page.goto("/payment-batches");
    await expect(page.getByTestId("payment-batches-table")).toHaveCount(0);
    await capture(page, "106-4-1-liste-vide");
    for (let i = 0; i < 51; i++) {
      const invoiceId = await createSupplierWithInvoice(page, expenseAccountId);
      await lotParApi(page, bankAccountId, [invoiceId]);
      if (i === 0) {
        await page.goto("/payment-batches");
        await expect(page.getByTestId("payment-batches-count")).toContainText(
          /\b1 lot\b/,
        );
        await expect(page.getByTestId("payment-batches-next")).toHaveCount(0);
        await capture(page, "106-4-2-une-seule-page");
      }
    }

    await page.goto("/payment-batches");
    const rows = page.getByTestId("payment-batch-row");
    await expect(rows).toHaveCount(50);
    await expect(page.getByTestId("payment-batches-count")).toContainText(/\b51 lots\b/);
    await expect(page.getByTestId("payment-batches-prev")).toBeDisabled();
    await capture(page, "106-4-3-premiere-page");

    await page.getByTestId("payment-batches-next").click();
    await expect(rows).toHaveCount(1);
    await expect(page).toHaveURL(/offset=50/);
    await expect(page.getByTestId("payment-batches-next")).toBeDisabled();
    await capture(page, "106-4-4-derniere-page");

    await page.getByTestId("payment-batches-prev").click();
    await expect(rows).toHaveCount(50);
    await expect(page).not.toHaveURL(/offset=/);

    // La page est dans l'adresse : un rechargement relit la page 2.
    await page.goto("/payment-batches?offset=50");
    await expect(rows).toHaveCount(1);

    // Sous l'avis « réponse perdue », la pagination est bloquée (un lot de plus, 52 en tout).
    await createSupplierWithInvoice(page, expenseAccountId);
    await page.goto("/payment-batches");
    await expect(rows).toHaveCount(50);
    await page.getByTestId("payment-batch-new").click();
    await page.getByTestId("payment-batch-bank-select").selectOption({ index: 1 });
    await page
      .getByTestId("payment-batch-invoice-checkbox")
      .and(page.locator(":enabled"))
      .check();
    await page.route("**/api/v1/payment-batches", async (route) => {
      if (route.request().method() !== "POST") return route.fallback();
      await route.fetch();
      await route.abort("connectionreset");
    });
    await page.getByTestId("payment-batch-submit").click();
    await expect(page.getByTestId("payment-batch-unknown-outcome")).toBeVisible();
    await expect(page.getByTestId("payment-batches-count")).toContainText(/\b52 lots\b/);
    await expect(page.getByTestId("payment-batches-next")).toBeDisabled();
    await expect(page.getByTestId("payment-batches-prev")).toBeDisabled();
    await capture(page, "106-4-5-pagination-bloquee");
    await page.getByTestId("payment-batch-resume-entry").click();
    await expect(page.getByTestId("payment-batches-next")).toBeEnabled();
  });
});
