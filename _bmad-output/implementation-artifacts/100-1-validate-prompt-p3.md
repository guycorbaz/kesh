# 100-1 — prompt de la validation P3 (passe complète, Opus, contexte frais)

Dépôt : le worktree de la story (branche story/100-1-plan-comptable-imprimable, partie de epic/100-socle-interface-suite). Fiche : `_bmad-output/implementation-artifacts/100-1-plan-comptable-imprimable.md` (lis-la en entier), issue #2056 (`gh issue view 2056`, lecture seule). Lis `CLAUDE.md` (§ Review Iteration Rule, § Versions de l'API, § Toute règle visible s'écrit au manuel, § Recette visuelle).

Tu fais une validation adversariale de la fiche, AVANT développement. Lecture seule : tu n'écris que ton rapport `validation-P3-100-1.md` dans le dossier des rapports qu'on te donne. Interdits : aucune modification du dépôt, aucun commit, aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh` ni aucun script mutant, ni docker, ni compilation, jamais pkill/killall.

Décision de Guy du 2026-12-11 : « un plan comptable imprimé est un outil quasi indispensable pour un comptable » ; PDF et CSV, case « inclure les comptes désactivés » décochée par défaut, v0.27.0. Q1 à Q6 sont tranchées par Guy (2026-12-11 ; Q5 : « page » du pied en français, PdfBuilder intact ; Q6 : en-têtes CSV fixes, libellés des comptes dans la langue comptable), voir la Décision de la fiche ; vérifie qu'elles y sont fidèlement écrites.

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Prémisses au code** : chemins, lignes, routes, `PdfBuilder`, `buildAccountTree`, état « archivé », droits ; sortie `grep -nF` copiée.
2. **Ordre et contenu** : l'ordre du PDF et du CSV est-il prouvé identique à l'écran par une source indépendante (pas un test vrai par construction) ? Groupes, classes, comptes archivés sous un parent actif et l'inverse.
3. **Moteur PDF partagé** : le `PdfBuilder` reste-t-il vraiment intact (Q5) ? L’en-tête de colonnes répété à chaque page tient-il sans toucher au builder ? Inventaire clos des appelants si quelque chose y change.
4. **API** : route additive (`c`), placement par rapport à `/api/v1/accounts/{id}` (collision de chemin `export`), droits, clés d'API, rôle Consultation.
5. **CSV** : séparateur, encodage, échappement, injection de formule (`=`, `+`, `-`, `@`) dans un libellé de compte.
6. **Tests et mutations** : chaque AC a un test qui rougirait sans lui.
7. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible a sa tâche ; marqueurs `% R…` libres sur toutes les branches `origin/epic/*` et `origin/story/*` — attention, la branche story/101-9-ecart-facture-seule réserve R1220 à R1243, et l'Epic 102 R1200 à R1219.
8. **i18n** : quatre locales, `sitesTotal`.
9. **Recette visuelle** : captures prévues de chaque état.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête du rapport.

Les rapports de la P1 et de la P2 (`validation-P1-100-1.md`, `validation-P2-100-1.md`) se lisent APRÈS ta propre lecture. Axe supplémentaire : les remédiations de la P2 (commits 18a7d09ee et f8fe7820c) ont-elles introduit un défaut neuf (recyclage) ? Dis-le explicitement, finding par finding.
