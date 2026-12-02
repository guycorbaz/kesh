import { expect, test } from "@playwright/test";
import {
  seedTestState,
  clearAuthStorage,
  authedApiContext,
  disposeContextSafe,
} from "./helpers/test-state";
import { todayInZurich } from "./helpers/api-fixtures";

test.beforeAll(async () => {
  await seedTestState("with-data");
});

test.afterEach(async ({ page }) => {
  await clearAuthStorage(page);
});

async function login(page: import("@playwright/test").Page) {
  await page.goto("/login");
  await page.fill("#username", "admin");
  await page.fill("#password", "admin123");
  await page.click('button[type="submit"]');
  await expect(page).toHaveURL("/");
}

/** Une facture validée de 100.00 HT (108.10 TTC), sans règlement ; rend son id. */
async function validatedInvoice(page: import("@playwright/test").Page): Promise<number> {
  const ctx = await authedApiContext(page);
  try {
    const contact = await ctx.post("/api/v1/contacts", {
      data: {
        contactType: "Entreprise",
        name: `Issue inconnue ${Date.now()}-${Math.floor(Math.random() * 1e6)}`,
        isClient: true,
        isSupplier: false,
      },
    });
    expect(contact.ok(), `contact: ${contact.status()}`).toBeTruthy();
    const created = await ctx.post("/api/v1/invoices", {
      data: {
        contactId: (await contact.json()).id,
        date: todayInZurich(),
        dueDate: todayInZurich(),
        paymentTerms: null,
        lines: [
          { description: "Prestation", quantity: "1", unitPrice: "100.00", vatRate: "8.10" },
        ],
      },
    });
    expect(created.ok(), `facture: ${created.status()}`).toBeTruthy();
    const id = (await created.json()).id as number;
    const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
    expect(validated.ok(), `validation: ${validated.status()}`).toBeTruthy();
    return id;
  } finally {
    await disposeContextSafe(ctx);
  }
}

/** Une facture validée de 100.00 HT (108.10 TTC), sans règlement ; rend son id. */
async function validatedInvoice(page: import("@playwright/test").Page): Promise<number> {
  const ctx = await authedApiContext(page);
  try {
    const contact = await ctx.post("/api/v1/contacts", {
      data: {
        contactType: "Entreprise",
        name: `Issue inconnue ${Date.now()}-${Math.floor(Math.random() * 1e6)}`,
        isClient: true,
        isSupplier: false,
      },
    });
    expect(contact.ok(), `contact: ${contact.status()}`).toBeTruthy();
    const created = await ctx.post("/api/v1/invoices", {
      data: {
        contactId: (await contact.json()).id,
        date: todayInZurich(),
        dueDate: todayInZurich(),
        paymentTerms: null,
        lines: [
          { description: "Prestation", quantity: "1", unitPrice: "100.00", vatRate: "8.10" },
        ],
      },
    });
    expect(created.ok(), `facture: ${created.status()}`).toBeTruthy();
    const id = (await created.json()).id as number;
    const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
    expect(validated.ok(), `validation: ${validated.status()}`).toBeTruthy();
    return id;
  } finally {
    await disposeContextSafe(ctx);
  }
}


/**
 * Story 75-3 (#1357) : la réponse de « Créer un avoir » perdue. La coupure est réelle :
 * `route.fetch()` envoie la requête au serveur (l'avoir est écrit), puis `route.abort()`
 * jette sa réponse. L'écran relit la facture (annulée), le dit, et « Voir les avoirs »
 * mène à la liste, où l'avoir figure.
 *
 * Les captures de la recette visuelle (`KESH_CAPTURE_DIR`) se prennent par le second test,
 * ignoré sans cette variable.
 */

type Page = import("@playwright/test").Page;

const creditNoteUrl = "**/api/v1/credit-notes";

/** Laisse le serveur écrire l'avoir, puis jette sa réponse. */
async function cutAfterWrite(page: Page) {
  await page.route(creditNoteUrl, async (route) => {
    if (route.request().method() !== "POST") return route.fallback();
    const response = await route.fetch();
    expect(response.status(), "le serveur a bien écrit").toBeLessThan(300);
    await route.abort("connectionreset");
  });
}

/** Coupe avant l'écriture : le serveur ne reçoit rien. */
async function cutBeforeWrite(page: Page) {
  await page.route(creditNoteUrl, async (route) => {
    if (route.request().method() !== "POST") return route.fallback();
    await route.abort("connectionreset");
  });
}

async function openDialog(page: Page, id: number) {
  await page.goto(`/invoices/${id}`);
  await page.getByTestId("invoice-credit-note-button").click();
}

async function creditNoteCount(page: Page): Promise<number> {
  const ctx = await authedApiContext(page);
  try {
    const res = await ctx.get("/api/v1/credit-notes");
    expect(res.ok()).toBeTruthy();
    const json = await res.json();
    return (Array.isArray(json) ? json : json.items).length;
  } finally {
    await disposeContextSafe(ctx);
  }
}

async function apiPost(page: Page, path: string, data?: unknown) {
  const ctx = await authedApiContext(page);
  try {
    const res = await ctx.post(path, data === undefined ? {} : { data });
    expect(res.ok(), `${path}: ${res.status()}`).toBeTruthy();
  } finally {
    await disposeContextSafe(ctx);
  }
}

test("fiche facture : réponse d'avoir coupée après l'écriture, l'écran relit et le dit", async ({
  page,
}) => {
  await login(page);
  const id = await validatedInvoice(page);
  const avant = await creditNoteCount(page);
  await cutAfterWrite(page);
  await openDialog(page, id);
  await page.getByTestId("invoice-credit-note-confirm").click();

  const avis = page.getByTestId("credit-note-unknown-outcome");
  await expect(avis).toBeVisible();
  await expect(avis).toContainText("l’avoir a été créé");
  await expect(page.getByTestId("invoice-credit-note-confirm")).toHaveCount(0);
  await expect(page.getByTestId("invoice-credit-note-button")).toHaveCount(0);
  expect(await creditNoteCount(page)).toBe(avant + 1);

  await page.getByTestId("invoice-view-credit-notes").click();
  await expect(page).toHaveURL(/\/credit-notes$/);
  await expect(page.getByTestId("credit-notes-table")).toBeVisible();
  expect(await page.getByTestId("credit-note-row").count()).toBe(avant + 1);
});

test("captures de la recette visuelle (KESH_CAPTURE_DIR)", async ({ browser, page }) => {
  const dir = process.env.KESH_CAPTURE_DIR;
  test.skip(!dir, "KESH_CAPTURE_DIR non posé");
  const shot = (name: string) => page.screenshot({ path: `${dir}/${name}.png`, fullPage: true });
  await login(page);

  // (1) dialogue de confirmation ouvert.
  let id = await validatedInvoice(page);
  await openDialog(page, id);
  await expect(page.getByTestId("invoice-credit-note-confirm")).toBeVisible();
  await shot("1-dialogue");

  // (2) coupure après l'écriture : avoir créé.
  id = await validatedInvoice(page);
  await cutAfterWrite(page);
  await openDialog(page, id);
  await page.getByTestId("invoice-credit-note-confirm").click();
  await expect(page.getByTestId("credit-note-unknown-outcome")).toContainText("l’avoir a été créé");
  await shot("2-avoir-cree");
  await page.unroute(creditNoteUrl);

  // (3) et (7) coupure avant l'écriture : « pour l'instant », avec « Relire ».
  id = await validatedInvoice(page);
  await cutBeforeWrite(page);
  await openDialog(page, id);
  await page.getByTestId("invoice-credit-note-confirm").click();
  await expect(page.getByTestId("credit-note-unknown-outcome")).toContainText("pour l’instant");
  await expect(page.getByTestId("credit-note-unknown-reread")).toBeVisible();
  await shot("3-7-pour-linstant-relire");
  await page.unroute(creditNoteUrl);

  // (4) relecture en échec : bloqué, « Relire » seul, « Créer un avoir » inactif.
  id = await validatedInvoice(page);
  await cutBeforeWrite(page);
  await openDialog(page, id);
  await page.route(`**/api/v1/invoices/${id}`, (route) => route.abort("connectionreset"));
  await page.getByTestId("invoice-credit-note-confirm").click();
  await expect(page.getByTestId("credit-note-unknown-outcome")).toContainText("n’a pas pu être relue");
  await expect(page.getByTestId("invoice-credit-note-button")).toBeDisabled();
  await shot("4-relecture-en-echec");
  await page.unroute(`**/api/v1/invoices/${id}`);
  await page.unroute(creditNoteUrl);

  // (5) second onglet : l'avoir est créé dans le premier, le second clique ensuite.
  id = await validatedInvoice(page);
  const second = await (await browser.newContext({ storageState: await page.context().storageState() })).newPage();
  await openDialog(second, id);
  await apiPost(page, "/api/v1/credit-notes", { invoiceId: id, date: todayInZurich() });
  await second.getByTestId("invoice-credit-note-confirm").click();
  await expect(second.getByTestId("credit-note-unknown-outcome")).toContainText("l’avoir a été créé");
  await expect(second.getByTestId("invoice-credit-note-error")).toHaveCount(0);
  await second.screenshot({ path: `${dir}/5-409-avoir-cree.png`, fullPage: true });
  await second.close();

  // (6) second onglet : facture dévalidée dans le premier.
  id = await validatedInvoice(page);
  const third = await (await browser.newContext({ storageState: await page.context().storageState() })).newPage();
  await openDialog(third, id);
  const ctx = await authedApiContext(page);
  try {
    const version = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()).version;
    const res = await ctx.post(`/api/v1/invoices/${id}/unvalidate`, { data: { version } });
    expect(res.ok(), `dévalidation: ${res.status()}`).toBeTruthy();
  } finally {
    await disposeContextSafe(ctx);
  }
  await third.getByTestId("invoice-credit-note-confirm").click();
  await expect(third.getByTestId("credit-note-unknown-outcome")).toContainText("n’est plus validée");
  await third.screenshot({ path: `${dir}/6-409-plus-validee.png`, fullPage: true });
  await third.close();
});
