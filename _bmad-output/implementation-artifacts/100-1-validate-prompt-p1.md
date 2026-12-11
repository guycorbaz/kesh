# 100-1 — prompt de la validation P1 (passe complète, Opus, contexte frais)

Dépôt : le worktree de la story (branche story/100-1-plan-comptable-imprimable, partie de epic/100-socle-interface-suite). Fiche : `_bmad-output/implementation-artifacts/100-1-plan-comptable-imprimable.md` (lis-la en entier), issue #2056 (`gh issue view 2056`, lecture seule). Lis `CLAUDE.md` (§ Review Iteration Rule, § Versions de l'API, § Toute règle visible s'écrit au manuel, § Recette visuelle).

Tu fais une validation adversariale de la fiche, AVANT développement. Lecture seule : tu n'écris que ton rapport `validation-P1-100-1.md` dans le dossier des rapports qu'on te donne. Interdits : aucune modification du dépôt, aucun commit, aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh` ni aucun script mutant, ni docker, ni compilation, jamais pkill/killall.

Décision de Guy du 2026-12-11 : « un plan comptable imprimé est un outil quasi indispensable pour un comptable » ; PDF et CSV, case « inclure les comptes désactivés » décochée par défaut, v0.27.0. Les points « reco. » et les questions Q1 à Q4 de la fiche sont en attente de Guy : juge-les, ne les tranche pas.

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Prémisses au code** : chemins, lignes, routes, `PdfBuilder`, `buildAccountTree`, état « archivé », droits ; sortie `grep -nF` copiée.
2. **Ordre et contenu** : l'ordre du PDF et du CSV est-il prouvé identique à l'écran par une source indépendante (pas un test vrai par construction) ? Groupes, classes, comptes archivés sous un parent actif et l'inverse.
3. **Moteur PDF partagé** : la modification du `PdfBuilder` (pied localisable, en-tête répété) casse-t-elle un rapport existant ? Inventaire clos des appelants.
4. **API** : route additive (`c`), placement par rapport à `/api/v1/accounts/{id}` (collision de chemin `export`), droits, clés d'API, rôle Consultation.
5. **CSV** : séparateur, encodage, échappement, injection de formule (`=`, `+`, `-`, `@`) dans un libellé de compte.
6. **Tests et mutations** : chaque AC a un test qui rougirait sans lui.
7. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible a sa tâche ; marqueurs `% R…` libres sur toutes les branches `origin/epic/*` et `origin/story/*` — attention, la branche story/101-9-ecart-facture-seule réserve R1220 à R1241.
8. **i18n** : quatre locales, `sitesTotal`.
9. **Recette visuelle** : captures prévues de chaque état.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête du rapport.
