# 98-8 — revue de code P1 (passe complète, Opus, contexte frais)

Tu fais une revue adversariale du code de la story de solde 98-8 de Kesh (#2060 tri de l'Échéancier au clavier, #2061 ligne d'avoir qui s'ouvre au clavier, #2062 ligne de lot de paiements fournisseurs qui s'ouvre au clavier). Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code, « Les cas rares s'écrivent », § Recette visuelle), puis la fiche `_bmad-output/implementation-artifacts/98-8-solde-dette-epic.md` en entier : les décisions de Guy du 2026-12-12 (variante B de l'échéancier ; #2060-#2062 retenues ; Q1 et Q3 hors story) ne se rouvrent pas.

Worktree : `/home/gcorbaz/devel/kesh-98-8`, branche `story/98-8-solde-epic-100`. Diff à relire : `git diff 262fb79d2 1ab7cc6de` (aplati : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/diff-dev-1ab7cc6de.diff`). Modèle déjà livré : story 98-4 (`_bmad-output/implementation-artifacts/98-4-tableau-commun.md`).

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Critères d'acceptation** : chacun tenu par le code, ligne citée ; écart nommé.
2. **Retour du focus après un tri** (`due-dates/+page.svelte`) : `sortFocusCol` non réactif, pris et vidé au départ de chaque exécution de l'`$effect`, focus seulement si la lecture est la dernière et a réussi, après `tick()` ; jamais après un filtre, une pagination, un règlement, une lecture supplantée ou échouée ; `{#if loading}` et la garantie « aucun Régler sur une liste non relue » intacts ; aucune lecture en double ni boucle.
3. **En-têtes triables** : `Table.SortHead`, `aria-sort`, `sortOf`, sens, adresse (`sortBy`, `sortDirection`) inchangée ; souris conservée.
4. **Avoirs et lots** : colonne *Actions*, lien *Voir* (`IconLink`), nom accessible distinct par ligne (numéro absent compris), `openFromRow` gardé par `closest('a, button')`, clic souris inchangé, aucune double navigation.
5. **Garde `tableaux-inventory`** : les trois exemptions retirées ; elle rougirait si un `onclick` revenait ; aucune assertion vraie par construction.
6. **Tests et mutations** : chacun rougirait sans le code qu'il garde (journaux dans `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/`) ; la mutation non jouée (« mémoire vidée après le focus seulement », déclarée équivalente à « ok ignoré ») : la raison tient-elle ?
7. **i18n** : quatre catalogues, `lint-i18n-ownership`, `sitesTotal` 4343, `CLES_RELEVEES` 534, `common-loading` aux Avoirs, `common-actions` neuve ; les tests, catalogues et specs ont été écrits par heredoc, sed ou script (écart avoué) : cherche une ligne abîmée ou un encodage cassé.
8. **E2E** : specs touchées (Tab/Entrée, tri avec focus, axe, défilement) ; l'AC6 à 1024 px compare au débordement de l'accueil (débordement global déjà tracé en #2036) : l'assertion prouve-t-elle encore quelque chose ?
9. **Manuel** (`docs/manual/fr/`, `.tex` touchés, marqueurs R1260-R1262 ; PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible de la fiche écrite ; aucune promesse que le code ne tient pas ; ni numéro d'issue ni « depuis la version ».
10. **Recette visuelle** : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/captures/avant-apres.html` : chaque état de la fiche présent et lisible ; captures manquantes avouées (avoir sans numéro, allemand, « avant ») : acceptable ?

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/review-P1.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.
