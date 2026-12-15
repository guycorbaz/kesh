# 98-6 — revue de code P1 (passe complète, Opus, contexte frais)

Tu fais une revue adversariale du code de la story 98-6 de Kesh (champ de date au format suisse, issue #1978). Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code, « Les cas rares s'écrivent »), puis la fiche `_bmad-output/implementation-artifacts/98-6-champ-de-date-suisse.md` en entier : les décisions de Guy du 2026-12-11 (Change Log) ne se rouvrent pas.

Worktree : `/home/gcorbaz/devel/kesh-98-6`, branche `story/98-6-champ-de-date-suisse`. Diff à relire : `git diff bb71423b6 7d32df53d` (aplati : `diff-dev-7d32df53d.diff` dans `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/`).

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Critères d'acceptation** : chacun tenu par le code, ligne citée ; écart nommé.
2. **Analyse de la date** (`lireDateSuisse`) : chaque règle de la fiche (séparateurs, ISO, jour/mois sur un ou deux chiffres, année sur quatre chiffres seulement, 1000 à 9999, calendrier réel, espaces, vide) ; aucune forme acceptée que la fiche refuse, aucune refusée qu'elle accepte ; fuseau horaire (aucune conversion par `Date` locale qui décale un jour).
3. **Composant `DateInput`** : lecture au `blur` et à Entrée seulement ; `commit()` ; types (`Omit` du `onchange` natif) ; accessibilité (`aria-invalid` posé par la page avec son message, `aria-describedby`) ; libellé ; aucune fuite d'état entre instances.
4. **Écran des projets** : `{#key}` sur le compteur d'ouverture, drapeaux remis à faux par `resetForm()`, envoi bloqué tant qu'un champ est illisible, revalidation Début/Fin, comparaison seulement si les deux dates sont lisibles ; boutons `preventDefault` sur `mousedown`.
5. **Filtres des Factures** : garde en tête de `load()` (tous les appelants), `loading` remis à faux, `syncUrl()` seulement si lisibles, `dateRangeError` seulement si lisibles, message de format, élargissement des champs (captures) ; aucune plage inversée envoyée au serveur.
6. **Garde `dates-inventory`** : elle échoue quand un `type="date"` s'ajoute ; aucune assertion vraie par construction.
7. **Tests et mutations** : chacun rougirait sans le code qu'il garde ; journal `mutations-1.log` ; M19 déclarée équivalente : la raison tient-elle ; M14 et le test ajouté.
8. **i18n** : quatre catalogues, `lint-i18n-ownership`, `sitesTotal`, repli unique `REPLI_ERR_DATE_FORMAT`.
9. **Manuel** (`docs/manual/fr/`, `.tex` touchés ; PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible de la fiche écrite (format, refus, message, pas de calendrier, gel de la liste des Factures, angles morts visibles) ; aucune promesse que le code ne tient pas ; ni numéro d'issue ni « depuis la version ».
10. **Recette visuelle** : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/captures/avant-apres.html` : chaque état de la fiche présent, lisible ; défaut visible.
11. **Écarts de méthode avoués** au Dev Agent Record (build « avant » par `git checkout … -- frontend/src`, en-tête refait, sélecteurs E2E) : un reste dans l'arbre ?

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/review-P1.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.
