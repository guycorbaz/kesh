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
const updateMock = vi.hoisted(() => vi.fn());
vi.mock("$lib/features/email-templates", () => ({
  EMAIL_TEMPLATE_LANGUAGES: ["FR", "DE", "IT", "EN"],
  listEmailTemplates: () => listMock(),
  getEmailTemplate: (t: string, l: string, n: number) => getMock(t, l, n),
  updateEmailTemplate: (t: string, l: string, b: unknown, n: number) =>
    updateMock(t, l, b, n),
  restoreEmailTemplateDefault: (t: string, l: string, n: number) =>
    restoreMock(t, l, n),
}));

import { notifyError, notifySuccess } from "$lib/shared/utils/notify";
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
  updateMock.mockReset();
  vi.mocked(notifyError).mockClear();
  vi.mocked(notifySuccess).mockClear();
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

// Story 119-6 (#2091) — les niveaux qui reprennent le Générique suivent son enregistrement et sa restauration.
describe("Niveaux hérités relus après un geste sur le Générique (#2091)", () => {
  const NEUF = { subject: "Sujet neuf", body: "Corps neuf" };
  const GENERIC_NEUF = tpl({ levelNumber: 0, version: 5, ...NEUF });
  const corps = (r: { getByTestId: (id: string) => HTMLElement }) =>
    (r.getByTestId("email-template-body") as HTMLTextAreaElement).value;
  const aller = (r: { getByTestId: (id: string) => HTMLElement }, n: number) =>
    fireEvent.click(r.getByTestId(`email-template-level-${n}`));
  const enregistrer = (r: { getByTestId: (id: string) => HTMLElement }) =>
    fireEvent.click(r.getByTestId("email-template-save-button"));
  /** Le serveur après le geste : R1 et R2 reprennent le texte neuf, R3 garde le sien. */
  const RELU = [
    ENVOI,
    GENERIC_NEUF,
    tpl({ levelNumber: 1, version: null, ...NEUF }),
    tpl({ levelNumber: 2, version: null, ...NEUF }),
    tpl({ levelNumber: 3, version: 9, subject: "Autre", body: "Autre" }),
    tpl({ levelNumber: 1, language: "DE", version: null, ...NEUF }),
  ];

  // MUTATION : retirer l'appel après l'enregistrement ; ne plus comparer le brouillon ; ne plus filtrer
  // `version === null` ; ne plus filtrer la langue.
  it("Générique enregistré : R1 montre le texte neuf ; brouillon de R2, R3 et l'allemand intacts", async () => {
    const deR1 = tpl({ levelNumber: 1, language: "DE", version: null });
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE, deR1]);
    listMock.mockResolvedValueOnce(RELU);
    updateMock.mockResolvedValue(GENERIC_NEUF);
    const r = await ouvrir(2);
    await fireEvent.input(r.getByTestId("email-template-body"), {
      target: { value: "Brouillon en cours" },
    });
    await aller(r, 0);
    await enregistrer(r);
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    await aller(r, 1);
    await waitFor(() => expect(corps(r)).toBe("Corps neuf"));
    expect((r.getByTestId("email-template-subject") as HTMLInputElement).value).toBe("Sujet neuf");
    await aller(r, 2);
    expect(corps(r)).toBe("Brouillon en cours");
    // R2 lui-même est devenu hérité : la valeur du serveur est prise, seul le brouillon reste.
    expect(r.getByTestId("email-template-inherited-note")).toBeTruthy();
    await aller(r, 3);
    expect(corps(r)).toBe("Corps");
    await aller(r, 1);
    await fireEvent.click(r.getByTestId("email-template-lang-tab-DE"));
    expect(corps(r)).toBe("Corps");
    expect(notifyError).not.toHaveBeenCalled();
  });

  // MUTATION : retirer l'appel après la restauration.
  it("Générique restauré : R1 montre le modèle fourni", async () => {
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE]);
    listMock.mockResolvedValueOnce([
      tpl({ levelNumber: 1, version: null, isDefault: true, body: "Fourni 1" }),
    ]);
    restoreMock.mockResolvedValue(undefined);
    getMock.mockResolvedValue(tpl({ version: null, isDefault: true, body: "Fourni 0" }));
    const r = await ouvrir(0);
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    await fireEvent.click(await r.findByTestId("email-template-restore-confirm"));
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    await aller(r, 1);
    await waitFor(() => expect(corps(r)).toBe("Fourni 1"));
  });

  // MUTATION : retirer l'appel après la relecture d'un 409.
  it("Conflit sur le Générique : R1 est relu avec lui", async () => {
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE]);
    listMock.mockResolvedValueOnce(RELU);
    updateMock.mockRejectedValue({ code: "OPTIMISTIC_LOCK_CONFLICT", message: "Conflit", status: 409 });
    getMock.mockResolvedValue(GENERIC_NEUF);
    const r = await ouvrir(0);
    await enregistrer(r);
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    await aller(r, 1);
    await waitFor(() => expect(corps(r)).toBe("Corps neuf"));
  });

  // MUTATION : laisser l'échec de la relecture tomber dans le `catch` de l'enregistrement, ou le taire.
  it("Relecture en échec : l'avis le dit, l'enregistrement reste réussi", async () => {
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE]);
    listMock.mockRejectedValueOnce(new Error("réseau"));
    updateMock.mockResolvedValue(GENERIC_NEUF);
    const r = await ouvrir(0);
    await enregistrer(r);
    await waitFor(() => expect(notifyError).toHaveBeenCalledTimes(1));
    expect(vi.mocked(notifyError).mock.calls[0][0]).toBe(
      "Les niveaux qui reprennent le Générique n'ont pas pu être relus : rechargez la page.",
    );
    expect(notifySuccess).toHaveBeenCalledWith("Modèle enregistré");
  });

  // Une réponse partie avant qu'un niveau ne soit personnalisé ne l'écrase pas.
  // MUTATION : ne plus comparer la version au départ de la lecture.
  it("Niveau enregistré pendant la relecture : il garde son texte", async () => {
    let rendre!: (v: EmailTemplateResponse[]) => void;
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE]);
    listMock.mockReturnValueOnce(new Promise((ok) => (rendre = ok)));
    restoreMock.mockResolvedValue(undefined);
    getMock.mockResolvedValue(tpl({ version: null, isDefault: true }));
    updateMock.mockResolvedValue(tpl({ levelNumber: 1, version: 1, body: "À moi" }));
    const r = await ouvrir(0);
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    await fireEvent.click(await r.findByTestId("email-template-restore-confirm"));
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    await aller(r, 1);
    await enregistrer(r);
    await waitFor(() => expect(corps(r)).toBe("À moi"));
    rendre(RELU);
    await new Promise((ok) => setTimeout(ok, 0));
    expect(corps(r)).toBe("À moi");
  });

  // La restauration rend la main avant la relecture : un second geste peut la devancer.
  // MUTATION : ne plus ignorer une réponse dépassée ; compter les relectures toutes langues confondues.
  it.each([
    { langue: "FR", attendu: "Corps neuf" },
    { langue: "DE", attendu: "Fourni 1" },
  ])("Relecture tardive du français après un geste en $langue : R1 montre « $attendu »", async (c) => {
    let rendre!: (v: EmailTemplateResponse[]) => void;
    const deGenerique = tpl({ levelNumber: 0, language: "DE", version: 4 });
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE, deGenerique]);
    listMock.mockReturnValueOnce(new Promise((ok) => (rendre = ok)));
    listMock.mockResolvedValueOnce(RELU);
    restoreMock.mockResolvedValue(undefined);
    getMock.mockResolvedValue(tpl({ version: null, isDefault: true }));
    updateMock.mockResolvedValue(
      tpl({ levelNumber: 0, language: c.langue as "FR" | "DE", version: 5, ...NEUF }),
    );
    const r = await ouvrir(0);
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    await fireEvent.click(await r.findByTestId("email-template-restore-confirm"));
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    await fireEvent.click(r.getByTestId(`email-template-lang-tab-${c.langue}`));
    await enregistrer(r);
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(3));
    await new Promise((ok) => setTimeout(ok, 0));
    rendre([tpl({ levelNumber: 1, version: null, isDefault: true, body: "Fourni 1" })]);
    await new Promise((ok) => setTimeout(ok, 0));
    await fireEvent.click(r.getByTestId("email-template-lang-tab-FR"));
    await aller(r, 1);
    expect(corps(r)).toBe(c.attendu);
  });

  // MUTATION : relire après tout enregistrement.
  it("Contre-preuve : enregistrer le Rappel 1 ou l'envoi de facture ne relit pas la liste", async () => {
    updateMock.mockImplementation(async (t: string, _l: string, _b: unknown, n: number) =>
      tpl({ templateType: t, levelNumber: n, version: 1 }),
    );
    const r = await ouvrir(1);
    await enregistrer(r);
    await waitFor(() => expect(notifySuccess).toHaveBeenCalledTimes(1));
    await fireEvent.click(r.getByTestId("email-template-type-invoice_send"));
    await enregistrer(r);
    await waitFor(() => expect(notifySuccess).toHaveBeenCalledTimes(2));
    expect(listMock).toHaveBeenCalledTimes(1);
  });
});

// Story 119-6 (#2096) — restaurer un niveau de rappel dit ce qui le remplacera.
describe("Textes de la restauration (#2096)", () => {
  async function dialogue(r: Awaited<ReturnType<typeof ouvrir>>) {
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    const bouton = await r.findByTestId("email-template-restore-confirm");
    return { bouton, texte: document.querySelector("[role=dialog]")?.textContent ?? "" };
  }

  // MUTATION : garder les textes du modèle par défaut pour un niveau.
  it("Rappel 3 : le niveau reprend le Générique s'il est personnalisé", async () => {
    restoreMock.mockResolvedValue(undefined);
    getMock.mockResolvedValue(tpl({ levelNumber: 3, version: null }));
    const r = await ouvrir(3);
    const { bouton, texte } = await dialogue(r);
    expect(texte).toContain("Supprimer le texte de ce niveau ?");
    expect(texte).toContain(
      "Votre texte personnalisé pour ce niveau et cette langue sera supprimé. Le niveau reprendra le Générique de cette langue s'il est personnalisé, sinon le modèle fourni. Cette action est irréversible.",
    );
    expect(texte).not.toContain("modèle par défaut");
    expect(bouton.textContent).toContain("Restaurer le défaut");
    await fireEvent.click(bouton);
    await waitFor(() => expect(notifySuccess).toHaveBeenCalledWith("Texte du niveau supprimé"));
  });

  // MUTATION : employer les textes du niveau partout.
  it("Générique et envoi de facture : les textes d'aujourd'hui", async () => {
    restoreMock.mockResolvedValue(undefined);
    getMock.mockResolvedValue(tpl({ version: null, isDefault: true }));
    listMock.mockResolvedValue([
      tpl({ templateType: "invoice_send", version: 2 }), GENERIC, R1_HERITE,
    ]);
    const r = await ouvrir(0);
    const g = await dialogue(r);
    expect(g.texte).toContain("Restaurer le modèle par défaut ?");
    expect(g.texte).toContain("remplacé par le modèle par défaut");
    await fireEvent.click(g.bouton);
    await waitFor(() => expect(notifySuccess).toHaveBeenCalledWith("Modèle par défaut restauré"));
    await fireEvent.click(r.getByTestId("email-template-type-invoice_send"));
    const e = await dialogue(r);
    expect(e.texte).toContain("Restaurer le modèle par défaut ?");
  });
});

// Story 119-6 (revue, passe 1) — la relecture vise la combinaison envoyée, pas celle qui est affichée.
describe("Changer d'onglet pendant un envoi : le brouillon affiché reste", () => {
  const corps = (r: { getByTestId: (id: string) => HTMLElement }) =>
    (r.getByTestId("email-template-body") as HTMLTextAreaElement).value;
  /** Le serveur : le Générique relu est en version 7, tout autre niveau rend « Texte du serveur ». */
  const serveur = (generique: Partial<EmailTemplateResponse>) =>
    getMock.mockImplementation(async (_t: string, _l: string, n: number) =>
      n === 0 ? tpl(generique) : tpl({ levelNumber: n, version: 2, body: "Texte du serveur" }),
    );
  /** Un brouillon au Rappel 3, puis le Générique affiché. */
  async function brouillonPuisGenerique() {
    const r = await ouvrir(3);
    await fireEvent.input(r.getByTestId("email-template-body"), { target: { value: "Brouillon R3" } });
    await fireEvent.click(r.getByTestId("email-template-level-0"));
    return r;
  }

  // MUTATION : relire la combinaison affichée au moment de la réponse.
  it("conflit 409 : le Générique est relu, le brouillon du Rappel 3 intact", async () => {
    let refuser!: (e: unknown) => void;
    updateMock.mockReturnValueOnce(new Promise((_, ko) => (refuser = ko)));
    serveur({ version: 7, body: "Générique relu" });
    const r = await brouillonPuisGenerique();
    await fireEvent.click(r.getByTestId("email-template-save-button"));
    await fireEvent.click(r.getByTestId("email-template-level-3"));
    refuser({ code: "OPTIMISTIC_LOCK_CONFLICT", message: "Conflit", status: 409 });
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    expect(getMock.mock.calls).toEqual([["invoice_reminder", "FR", 0]]);
    expect(corps(r)).toBe("Brouillon R3");
    await fireEvent.click(r.getByTestId("email-template-level-0"));
    expect(corps(r)).toBe("Générique relu");
    // La version relue est celle du Générique : le nouvel enregistrement ne retombe pas en conflit.
    updateMock.mockResolvedValueOnce(tpl({ version: 8 }));
    await waitFor(() =>
      expect((r.getByTestId("email-template-save-button") as HTMLButtonElement).disabled).toBe(false),
    );
    await fireEvent.click(r.getByTestId("email-template-save-button"));
    await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
    expect(updateMock.mock.calls[1][2]).toMatchObject({ expectedVersion: 7 });
  });

  // MUTATION : la même, dans la restauration.
  it("restauration fermée par Échap : le Générique est relu, le brouillon du Rappel 3 intact", async () => {
    let finir!: (v?: unknown) => void;
    restoreMock.mockReturnValueOnce(new Promise((ok) => (finir = ok)));
    serveur({ version: null, isDefault: true, body: "Fourni" });
    const r = await brouillonPuisGenerique();
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    await fireEvent.click(await r.findByTestId("email-template-restore-confirm"));
    await fireEvent.keyDown(document.querySelector("[role=dialog]")!, { key: "Escape" });
    await waitFor(() => expect(document.querySelector("[role=dialog]")).toBeNull());
    await fireEvent.click(r.getByTestId("email-template-level-3"));
    finir();
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    expect(getMock.mock.calls).toEqual([["invoice_reminder", "FR", 0]]);
    expect(corps(r)).toBe("Brouillon R3");
    await fireEvent.click(r.getByTestId("email-template-level-0"));
    expect(corps(r)).toBe("Fourni");
  });

  // MUTATION : avertir avant de regarder si la relecture est dépassée.
  it("relecture dépassée qui échoue après une plus récente réussie : aucun avis", async () => {
    let refuser!: (e: unknown) => void;
    listMock.mockResolvedValueOnce([ENVOI, GENERIC, R1_HERITE, R2_DEFAUT, R3_PROPRE]);
    listMock.mockReturnValueOnce(new Promise((_, ko) => (refuser = ko)));
    restoreMock.mockResolvedValue(undefined);
    serveur({ version: null, isDefault: true });
    updateMock.mockResolvedValue(tpl({ version: 5 }));
    const r = await ouvrir(0);
    await fireEvent.click(r.getByTestId("email-template-restore-button"));
    await fireEvent.click(await r.findByTestId("email-template-restore-confirm"));
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
    await fireEvent.click(r.getByTestId("email-template-save-button"));
    await waitFor(() => expect(listMock).toHaveBeenCalledTimes(3));
    refuser(new Error("réseau"));
    await new Promise((ok) => setTimeout(ok, 0));
    expect(notifyError).not.toHaveBeenCalled();
  });
});
