/**
 * Modèles d'e-mail : « Restaurer le défaut » grisé sur un niveau hérité — Story 106-3 (#2090).
 *
 * Un niveau de rappel sans ligne propre qui reprend le Générique personnalisé
 * arrive du serveur avec `isDefault: false` et `version: null`.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Patron :
 * `invoices/due-dates/due-dates-page.test.ts` — mocks hoistés AVANT l'import.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, fireEvent, cleanup, waitFor } from "@testing-library/svelte";
import type { EmailTemplateResponse } from "$lib/features/email-templates";

vi.mock("$app/environment", () => ({ browser: true }));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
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
  authState: { currentUser: { role: "Admin", username: "a", userId: "1" } },
}));

const listMock = vi.hoisted(() => vi.fn());
const getMock = vi.hoisted(() => vi.fn());
const restoreMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/features/email-templates", () => ({
  EMAIL_TEMPLATE_LANGUAGES: ["FR", "DE", "IT", "EN"],
  listEmailTemplates: () => listMock(),
  getEmailTemplate: (t: string, l: string, n: number) => getMock(t, l, n),
  updateEmailTemplate: vi.fn(),
  restoreEmailTemplateDefault: (t: string, l: string, n: number) =>
    restoreMock(t, l, n),
}));

import Page from "./+page.svelte";

function tpl(p: Partial<EmailTemplateResponse>): EmailTemplateResponse {
  return {
    templateType: "invoice_reminder",
    language: "FR",
    levelNumber: 0,
    subject: "Sujet",
    body: "Corps",
    version: 1,
    isDefault: false,
    allowedVariables: ["numero"],
    ...p,
  };
}

const ENVOI = tpl({ templateType: "invoice_send", levelNumber: 0, isDefault: true, version: null });
/** Générique FR personnalisé ; R1 hérité ; R2 par défaut ; R3 avec ligne propre. */
const GENERIC = tpl({ levelNumber: 0, version: 4 });
const R1_HERITE = tpl({ levelNumber: 1, version: null, isDefault: false });
const R2_DEFAUT = tpl({ levelNumber: 2, version: null, isDefault: true });
const R3_PROPRE = tpl({ levelNumber: 3, version: 2, isDefault: false });

beforeEach(() => {
  listMock.mockReset();
  getMock.mockReset();
  restoreMock.mockReset();
  listMock.mockResolvedValue([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE]);
});
afterEach(() => cleanup());

function estGrise(r: { getByTestId: (id: string) => HTMLElement }): boolean {
  return (r.getByTestId("email-template-restore-button") as HTMLButtonElement).disabled;
}

async function ouvrir(level: number) {
  const r = render(Page);
  await r.findByTestId("email-template-type-invoice_reminder");
  await fireEvent.click(r.getByTestId("email-template-type-invoice_reminder"));
  await fireEvent.click(await r.findByTestId(`email-template-level-${level}`));
  return r;
}

describe("Restaurer le défaut sur un niveau hérité (#2090)", () => {
  // MUTATION M1 (retirer isInherited du disabled), M4 (mention), M6 (aria-describedby).
  it("AC1 : niveau hérité, bouton grisé, mention reliée, aucun DELETE", async () => {
    const r = await ouvrir(1);
    const bouton = r.getByTestId("email-template-restore-button");
    const note = r.getByTestId("email-template-inherited-note");
    expect((bouton as HTMLButtonElement).disabled).toBe(true);
    expect(note.textContent).toContain("Ce niveau reprend le modèle générique");
    expect(note.id).toBeTruthy();
    expect(bouton.getAttribute("aria-describedby")).toBe(note.id);
    // `click()` respecte `disabled` dans jsdom : le clic est impossible (sous M1, le dialogue s'ouvrirait).
    (bouton as HTMLButtonElement).click();
    await new Promise((res) => setTimeout(res, 50));
    expect(document.querySelectorAll("[role=dialog]").length).toBe(0);
    expect(restoreMock).not.toHaveBeenCalled();
  });

  // MUTATION M2 (isInherited = !isDefault), M7 (aria-describedby permanent).
  it("AC2 : niveau avec ligne propre (R3) et Générique personnalisé : bouton actif, pas de mention", async () => {
    const r = await ouvrir(3);
    expect(estGrise(r)).toBe(false);
    expect(r.queryByTestId("email-template-inherited-note")).toBeNull();
    expect(
      r
        .getByTestId("email-template-restore-button")
        .hasAttribute("aria-describedby"),
    ).toBe(false);
    await fireEvent.click(r.getByTestId("email-template-level-0"));
    expect(estGrise(r)).toBe(false);
    expect(r.queryByTestId("email-template-inherited-note")).toBeNull();
  });

  // MUTATION M3 (isInherited = version === null, sans !isDefault), M7.
  it("AC3 : niveau par défaut : bouton grisé, mention absente", async () => {
    const r = await ouvrir(2);
    expect(estGrise(r)).toBe(true);
    expect(r.queryByTestId("email-template-inherited-note")).toBeNull();
    expect(
      r
        .getByTestId("email-template-restore-button")
        .hasAttribute("aria-describedby"),
    ).toBe(false);
  });

  // MUTATION M8 (retirer reloadCurrent de submitRestore).
  it("AC4 : après restauration réelle, le niveau devient hérité sans rechargement", async () => {
    restoreMock.mockResolvedValue(undefined);
    getMock.mockResolvedValue(
      tpl({ levelNumber: 3, version: null, isDefault: false }),
    );
    const r = await ouvrir(3);
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    await fireEvent.click(await r.findByTestId("email-template-restore-confirm"));
    await waitFor(() =>
      expect(estGrise(r)).toBe(true),
    );
    expect(restoreMock).toHaveBeenCalledWith("invoice_reminder", "FR", 3);
    expect(r.getByTestId("email-template-inherited-note")).toBeTruthy();
  });
});
