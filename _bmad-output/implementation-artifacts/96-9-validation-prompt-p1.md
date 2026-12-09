# Prompt — validation P1 de la fiche `96-9-lot-factures-deja-en-lot` (#1879), passe complète

Tu valides, **en lecture seule**, la fiche `_bmad-output/implementation-artifacts/96-9-lot-factures-deja-en-lot.md` de Kesh (comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5 runes), release v0.26.0 (coupure le jeudi 2026-12-10 à midi). Kesh tient des livres réels : un lot de virements sert à payer de vraies factures ; **aucune migration** n'est permise, le refus du serveur ne doit pas changer.

- **Modèle : Opus. Contexte frais. Passe complète** (première passe : jamais ciblée, jamais Haiku). Langue du rapport : français.
- Worktree `kesh-96-9`, branche `story/96-9-lot-factures-deja-en-lot` (partie de `epic/96-corrections-p2`). Lis d'abord : `CLAUDE.md` (Review Iteration Rule, Inventorier les sites NON RÉSOLUS, Pattern batch, Migration breaking policy, Recette visuelle, Priorités des défauts) ; le fichier d'epic `_bmad-output/planning-artifacts/epic-96-corrections-p2.md` ; la fiche sœur 96-4 (forme) ; `gh issue view 1879` et `1880` (lecture seule).

## Interdits

Aucun fichier écrit hors de ton rapport. Ni `cargo`, `npm`/`npx`, `make`, aucun `scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`), ni `docker`, `mariadb`, `sqlx`, ni `git commit|checkout|stash|restore|reset|push|worktree`, ni `gh` en écriture, ni `sed -i`, `tee`, `>` vers un fichier du dépôt. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, `gh … view|list`.

Rapport : `kesh-gate-logs/96-9/validation-p1.md` (hors dépôt, le seul fichier que tu écris).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

1. **Prémisses au code.** La liste ne porte aucun champ de lot ; le formulaire lit `status=open` page par page ; une facture d'un lot `generated` reste `open` ; chaque `chemin:ligne` cité est relu.
2. **Inventaire clos des états d'un lot et d'une ligne** (`generated`, `confirmed`, `cancelled` ; ligne libérée ou non ; fichier téléchargé ou non ; `pain001_download_tracked`) : le tableau de D3 est-il complet et exact ? Quelle facture `open` peut être refusée par le serveur sans être grisée, et la fiche la nomme-t-elle ?
3. **Le champ.** La sous-requête réutilise-t-elle `OPEN_BATCH_LINE_SQL` sans littéral de plus (garde `payment_batch_predicates_inventory.rs`) ? Liaisons, `ORDER BY`, coût (index), `total` et `COUNT` inchangés ? Le contrat « toujours présent » tient-il pour tous les lecteurs de `SupplierInvoiceListItem` ?
4. **Recoupement 96-10 et TVA.** D6 : la forme annoncée suffit-elle à la 96-10 ? Les fichiers communs sont-ils tous nommés ? Le contributeur (Epics 81 à 88) touche-t-il `supplier_invoices.rs` ?
5. **Griser contre exclure.** Le choix est-il justifié ; l'accessibilité (case `disabled`, lien dans un `label`) ; le clic sur le lien dans le `label` ; aucun état d'écran oublié (chargement, erreur, liste vide, après création).
6. **Critères et tests.** Chaque AC est testable et rougit pour la bonne raison ; mutations M1 à M6 uniques et tuées par un test nommé ; sondes positives avant toute assertion d'absence ; aucun test vrai par construction ; le mock `i18nMsg` des tests de page ignore les paramètres (la fiche en tient-elle compte ?).
7. **i18n.** Clé aux quatre locales, parité, compteurs (`sitesTotal`), libellés DE/IT/EN justes.
8. **Manuel et documentation.** `docs/manual/` (`factures-fournisseurs-et-paiements.tex`, **PDF compris**, aplati avant de greper) contre le code : chaque règle visible de la fiche y figure-t-elle (T5) ? Les phrases existantes l. 517-520 et 835-837 deviennent-elles fausses ? `docs/api-external.md`, brochure et site : une promesse fausse ?
9. **Règles du dépôt.** Priorité P3, une issue par fiche, règle de splitting (modules de production), aucune migration, notes de version, aucun chemin de la station versionné, aucun nom de logiciel.
10. **Propagation.** Grep de la valeur : `ALREADY_IN_GENERATED_BATCH`, `Déjà dans un lot créé`, `payment-batch-invoice-checkbox`, `SupplierInvoiceListItem` sur tout le dépôt (code, tests, i18n, E2E, manuels).

Pour chaque finding : sévérité, preuve (`chemin:ligne`, extrait), remède minimal. Un finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`. **Termine par la liste des axes exercés et non exercés** ; un « 0 finding » sans cette liste ne compte pas.
