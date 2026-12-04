# Epic 74 — revue du code d'intégration, passe 2 (ciblée : la remédiation de P1 et les axes que P1 n'a qu'effleurés)

*Prompt versionné. Passe ciblée (`CLAUDE.md` § *La passe ciblée*), contexte frais, une lentille.*

## Contexte

Branche `epic/74-nos-defauts` de Kesh, worktree donné au lancement. Base `fb291efc2`. La passe 1
(`epic-74-revue-integration-p1.md`) a rendu 0/0/1/3 sur la tête `36809abae` :
- M1 — trois formes de marque de version provisoire (« depuis la v0.24.0 », « depuis la release de l'Epic 74 »,
  « Prochaine release planifiée ») dans `docs/api-external.md` et `docs/manual/fr/user-manual.tex` ;
- L1 — #1852 absente des issues que l'epic ferme ; L2 — mention périmée dans `sprint-status.yaml` (74-4b) ; L3 —
  dépassement de la borne de six stories non écrit.

Remédiation : commits `f26954311` (M1) et `4fdb8b0c1` (L1 à L3) ; tête `4fdb8b0c1`.

## Axes (à déclarer exercés / non exercés)

- **B1 — La remédiation M1.** `git show f26954311` : chaque marque remplacée est-elle juste (même sens, ponctuation,
  italique Markdown équilibré, LaTeX valide — `~`, accolades —, phrase lisible, pas de « depuis la v0.24.0 » redoublé
  de façon fautive) ? Reste-t-il une marque provisoire d'une autre forme dans les fichiers versionnés hors
  `_bmad-output/` (`grep -rnE "release de l'Epic|Prochaine release|Epic~74|v0\.24\.0|0\.24\.0" docs README.md website
  crates frontend/src`) ? La consigne de tag du fichier d'epic et de la fiche 74-1 trouve-t-elle **toutes** les
  marques (exécuter son `grep`) ? Une marque posée sur un texte **déjà présent sur `main`** (`git show
  fb291efc2:docs/api-external.md`) serait une erreur : vérifier ligne à ligne.
- **B2 — La remédiation L1 à L3.** `git show 4fdb8b0c1` : cohérence du décompte (13), du registre et de la phrase
  de taille avec les fiches et les notes de version ; YAML toujours valide (`python3 -c "import yaml; yaml.safe_load(open(…))"`).
- **B3 — Axe A5 de P1 non lu : PDF du bilan par groupes.** `git diff fb291efc2 4fdb8b0c1 -- crates/kesh-report/src/pdf.rs
  crates/kesh-report/src/csv.rs crates/kesh-report/src/groupes.rs` : le suffixe « (comptes seuls) » (74-3) et
  `porte_montant_de_groupe` sont-ils appliqués au PDF exactement comme au CSV et à l'écran
  (`frontend/src/lib/features/reports/GroupedReportRows.svelte`) ? Un mode (`footer`, `header`, à plat, niveau `all`)
  où le PDF et l'écran divergent ?
- **B4 — Axes A2/A3 de P1 effleurés : tests neufs.** Lire `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs`,
  `reconciliation_versement_deja_passe_e2e.rs`, `frontend/tests/e2e/reconciliation-already-booked-provider.spec.ts` et
  `frontend/tests/e2e/account-info.spec.ts` : un test de la 74-1 qui passerait aujourd'hui pour une autre raison que
  sa garde à cause de la 74-2 (ou l'inverse) — p. ex. une transaction refusée par `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`
  alors que le test croit vérifier `BANK_ACCOUNT_IS_PROVIDER` ; un test qui ne fait qu'asserter un statut sans le code ;
  une spec E2E qui dépend d'un libellé changé par une autre story.

## Méthode et interdits

- Chaque finding vérifié au code (`grep -nF`, lecture), extrait cité ; sévérités CRITICAL/HIGH/MEDIUM/LOW.
- Lecture seule stricte : aucun fichier écrit, aucun commit, aucune compilation, aucun test, aucune base, aucun réseau,
  aucun script du dépôt (dont `scripts/prepare-release.sh`).

## Rapport

Findings par sévérité, puis **axes exercés** et **non exercés** (B1 à B4), avec ce qui a été lu.
