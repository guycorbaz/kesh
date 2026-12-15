# 98-8 — revue de code P2 (passe complète, Sonnet, contexte frais)

Tu fais une revue adversariale du code de la story de solde 98-8 de Kesh (#2060 tri de l'Échéancier au clavier, #2061 ligne d'avoir qui s'ouvre au clavier, #2062 ligne de lot de paiements fournisseurs qui s'ouvre au clavier). Passe **complète** : la remédiation de la P1 (`b483eaf2e`) touche plusieurs domaines (`lib/shared/navigation/open-from-row.ts` neuf, pages Avoirs, Lots de paiements et **Factures fournisseurs**, helpers E2E, manuel). Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code, « Les cas rares s'écrivent », § Recette visuelle), puis la fiche `_bmad-output/implementation-artifacts/98-8-solde-dette-epic.md` en entier ; les décisions de Guy du 2026-12-12 (variante B ; #2060-#2062 ; Q1 et Q3 hors story) ne se rouvrent pas. Lis le rapport P1 (`/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/review-P1.md`) **après** ta propre lecture du code.

Worktree : `/home/gcorbaz/devel/kesh-98-8`, branche `story/98-8-solde-epic-100`, tête `b483eaf2e`. Diff entier : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/diff-b483eaf2e.diff` (`262fb79d2..b483eaf2e`) ; remédiation seule : `diff-remediation-P1.diff` (`1ab7cc6de..b483eaf2e`).

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Constats P1** : chacun (M1, L1 à L6) fermé au code, preuve citée ; aucun recyclé sous une autre forme.
2. **`openFromRow` partagé** : comportement identique aux trois copies qu'il remplace (garde `closest('a, button')`, touches, modificateurs, navigation unique) ; la page **Factures fournisseurs**, hors des trois issues, garde exactement son comportement (souris, clavier, liens et boutons internes) ; test unitaire qui rougirait sans le code.
3. **Critères d'acceptation** de la fiche : chacun tenu, ligne citée.
4. **Retour du focus après un tri** (`due-dates/+page.svelte`) : intact après la remédiation.
5. **AC6 par `main.scrollWidth <= main.clientWidth`** (`helpers/largeur.ts`) : mesure-t-elle le bon élément (le `main` qui défile, `(app)/+layout.svelte`) ? La sonde positive (`sonde-m1.log`) prouve-t-elle qu'elle rougit ?
6. **`tabJusqua`** (`helpers/clavier.ts`) : vraie touche `Tab`, borne d'itérations, échec net si l'élément n'est jamais atteint.
7. **Tests et mutations** : `mutations-1.log` ; chaque mutation rouge sur un test qui la vise réellement.
8. **i18n** : quatre catalogues, `sitesTotal`, `CLES_RELEVEES`, aucune ligne abîmée.
9. **Manuel** : R1260 réécrite dans `facturation.tex` (sens du premier appui par colonne) exacte au code `+page.svelte:94-95`, `:318-326` ; R1261-R1262 ; PDF du dépôt aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; aucune promesse fausse ; ni numéro d'issue ni « depuis la version ».
10. **Recette visuelle** : `captures-r1/` (Guidé/Expert distincts, allemand) ; la capture de l'Échéancier non reprise (`page.screenshot` qui ne rend pas la main) : acceptable, ou symptôme d'un défaut de la page (boucle de rendu, minuterie) à chercher au code ?

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/review-P2.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.
