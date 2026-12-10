# 70-1b-2 — revue de code P1 (bmad-code-review), modèle Opus, contexte frais

Lis /home/gcorbaz/devel/kesh/CLAUDE.md (règles ; elles font foi). Worktree `/home/gcorbaz/devel/kesh-70-1b-2`,
branche story/70-1b-2-facture-prix-dates (`git pull -q` d'abord) ; diff à revoir : `git diff origin/epic/70-factures-recurrentes...HEAD`.
Fiche : `_bmad-output/implementation-artifacts/70-1b-2-facture-prix-dates.md` (AC, mutations, Dev Agent Record et ses écarts déclarés).
Lecture seule : aucun fichier écrit hors du rapport ; ni `git commit`, ni `git stash`, ni `scripts/prepare-release.sh`, ni script mutant,
ni `gh` en écriture, ni redémarrage de MariaDB. Tu peux lancer des tests en lecture (vitest ciblé, nextest ciblé).

Décisions de Guy à respecter (ne se rediscutent pas) : variante A de la 70-1b-2 ; le rappel reprend les lignes **telles qu'enregistrées** sur la facture (`invoice_pdf_service.rs`, `lignes_pdf`, bras `Reminder`) ; le bouton « Prix du catalogue à cette date » est la 70-1b-3, hors de cette story ; pagination et panneau de page selon les règles du 2026-12-10.

Axes :
1. Conformité aux AC et aux décisions ; écarts déclarés au Dev Agent Record (AC-5 borné, spec sans libellé traduit, `createFiscalYearViaApi`) : acceptables ou défaut ?
2. Correction : choix du prix à la date de la facture (bornes de validité, prix du jour, changement de date de la facture après saisie, ligne libre), montants (quatre décimales), dates (fuseau suisse), courses de chargement, droits, états d'erreur.
3. Tests : chaque AC couvert ; mutations N1 à N6 et N52 réellement tuées (en rejouer deux) ; tests qui prouvent moins (assertions vraies par construction).
4. Manuel `docs/manual/fr/` (`sec:prix-date-facture`, `sec:rappel-reclame`), PDF compris aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : toute règle visible de la story y figure, rien de faux ; gardes de `textes_coherents.rs`.
5. i18n quatre locales (`invoice-product-price-date`), `lint-i18n-ownership`, `sitesTotal` (4360), accessibilité, socle de l'interface.
6. Recette visuelle : captures `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-2/captures/` contre les états touchés.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-2/review-p1.md` — findings CRITICAL/HIGH/MEDIUM/LOW avec preuve
(fichier:ligne lue) et remède ; axes **exercés et non exercés** ; décompte. Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.
