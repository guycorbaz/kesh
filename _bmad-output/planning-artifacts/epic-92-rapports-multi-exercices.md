# Epic 92 — Rapports à cheval sur deux exercices et comparaison avec l'exercice précédent

*Créé le 2026-12-04 au soir, sur le plan de la v0.25.0 approuvé par le Project Lead le 2026-12-04 ; **glissé en v0.26.0 par décision du Project Lead le même soir** (§ *Décisions du Project Lead*).* Branche `epic/92-rapports-multi-exercices`, partie de `origin/main` à `895fa7357`. Release visée : **v0.26.0** (numéro **provisoire** jusqu'au tag ; milestone à créer ou à rattacher par le Project Lead, les issues #404 et #1510 quittant le milestone 14 / « Plus tard »). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## Objet

- **#404** : aucun rapport ne franchit la borne d'exercice. `crates/kesh-report/src/period.rs` (l. 16-20) : `ReportPeriod` porte un `fiscal_year_id` obligatoire, et `resolve_dates()` refuse toute borne hors de l'exercice (`ReportError::PeriodOutOfFiscalYear`).
- **#1510** : comparer l'exercice courant à une, deux ou trois périodes précédentes (exercices entiers ou trimestres équivalents), écart en % optionnel ; compte de résultat, bilan, balance de vérification, rapport par projet ; écran, PDF, CSV et API cohérents. Couvre l'art. 958d al. 2 CO (chiffres de l'exercice précédent).

## Stories (provisoires, à affiner à la première fiche)

| Story | Issue | Objet |
|---|---|---|
| 92-1-periode-hors-exercice | #404 | le cœur : une période de rapport qui n'est plus liée à un exercice (bornes libres, contrôle de vraisemblance), `kesh-report` et routes des rapports ; sans changement visible au-delà des bornes acceptées |
| 92-2-comparaison-compte-de-resultat | #1510 | le cœur commun de la comparaison (choix de 0 à 3 périodes, trimestres équivalents, écart en %, exercice absent ou de durée différente) sur le compte de résultat, rapport pilote, écran, PDF, CSV, API |
| 92-3-comparaison-bilan | #1510 | le bilan |
| 92-4-comparaison-balance-et-projet | #1510 | la balance de vérification et le rapport par projet |
| 92-5-solde-dette-epic | — | dette des stories de l'epic ; plafond à fixer par le Project Lead |

Cinq stories, sous la borne de six. **#1510 est résolue sur trois stories d'une même release** : l'epic n'entre dans `main` qu'entier, la règle « une issue, une release » tient. Si l'epic doit être réduit, **#1510 sort entière** (92-2 à 92-4) et #404 part seule.

## Lancement (synchro, kickoff court)

*Forme fixe, objet « [Kesh synchro] Epic 92 : début ».*

- **Périmètre et issues** : #404 (P2, `enhancement`, `technical-debt`), #1510 (P2, CR ; aujourd'hui au milestone « Plus tard »).
- **Modules et fichiers touchés** : `crates/kesh-report/src/period.rs`, les générateurs (`income_statement.rs`, `balance_sheet.rs`, `trial_balance.rs`, `project_report.rs`, `presentation.rs`), `crates/kesh-report/src/pdf.rs` et `csv.rs` ; `crates/kesh-api/src/routes/reports.rs` ; `frontend/src/lib/features/reports/` et la page `reports` ; `kesh-i18n` ; `docs/api-external.md` ; manuel (chapitre *Rapports comptables*). La 92-2 frôle la borne de cinq modules (`kesh-report`, `kesh-api`, `features/reports`, `kesh-i18n`, et peut-être `kesh-core`) : règle de splitting à vérifier à sa fiche.
- **Migration** : aucune attendue.
- **Contrat de l'API** : ajouts seulement (bornes acceptées plus larges, paramètres de comparaison facultatifs, colonnes neuves) : `c`. À confirmer à la 92-1 : un client qui comptait sur le refus `PeriodOutOfFiscalYear` le perd (pas une rupture au sens du CLAUDE.md, à dire en notes de version).
- **Release visée** : **v0.26.0** (décision du Project Lead du 2026-12-04). Les défauts d'abord : la v0.25.0 porte les Epics 89, 90, 91 et 93, avec l'Epic 70.
- **Dépendances** : l'Epic 46 (rapports par groupes, contributeur) est dans `main` : on s'appuie dessus. Ne dépend d'aucun epic absent de `main`.
- **Recoupements de fichiers** (contrôle du 2026-12-04) — **le plus fort de la release** :
  - **Contributeur, epic TVA-3 (numéro 83 prévu)** : sa conception du 2026-12-03 nomme comme fichiers communs `kesh-report` (`vat_report.rs`, **`pdf.rs`**, **`period.rs`**) et la route **`reports.rs`** (le rapport de TVA remplacé par des routes de formulaire). L'Epic 92 change `ReportPeriod` lui-même. **Arbitrage requis avec le contributeur avant la première fiche (décision du Project Lead du 2026-12-04 : l'ordre face à l'epic TVA-3 se règle avec lui)** (§ *Fusions et fichiers communs* : deux epics sur le même module), et **liste à soumettre à l'agent du contributeur**. Proposition : l'Epic 92 ne touche pas `vat_report.rs` ; le rapport de TVA garde sa période d'exercice ; le premier arrivé dans `main` fixe la forme de `ReportPeriod`, le second s'y appuie.
  - **`homepage_summary.rs`** (`kesh-report`) et la route `reports.rs` servent aussi l'Accueil : la 90-2 (Epic 90) lit l'Accueil côté écran seulement ; à recontrôler si elle descend au serveur.
  - **Epic 68 (budgets, `epic/68-budgets`)** : il ajoute un rapport budgétaire dans `kesh-report` (PDF/CSV) et un domaine `features/budgets`. Le budget pluriannuel dépend aussi de #404 (« le budget pluriannuel et la comparaison N-1 en dépendent tous les deux ») : **ordre à fixer avec l'Epic 68**.
  - **Epic 77** : la 77-0 (dans `main` ce soir) découpe les manuels ; le chapitre *Rapports comptables* (story 77-12, backlog) sera réécrit plus tard : la 92 écrit dans l'actuel, selon le guide de rédaction.
  - **Epic 91** : #1675 (paramètres de période des rapports par l'API, non documentés) a été laissée hors du nettoyage pour être traitée ici, à la 92-1 (à déclarer à la fiche).
  - **Epics 70, 79, 89, 90** : aucun fichier commun, hors catalogues i18n et manuels.
- **Issues peu coûteuses des modules touchés** : #1675 (P3, documentation), à confirmer à la fiche ; aucune autre au kickoff.

## Décisions du Project Lead

- **2026-12-04, Guy : l'Epic 92 glisse en v0.26.0** (rapports sur deux exercices, #404 et #1510). Il ne fait plus partie de la v0.25.0 ; aucune de ses stories ne démarre avant l'arbitrage ci-dessous. La v0.25.0 n'a donc plus d'epic de fonctionnalité nouvelle propre à Kesh que l'Epic 70 (factures récurrentes, prix datés) ; la baisse des défauts reste prioritaire (§ *Priorités des défauts*).
- **2026-12-04, Guy : l'ordre de l'Epic 92 face à l'epic TVA-3 du contributeur sera arbitré avec lui.** Les deux epics partagent `crates/kesh-report/src/period.rs`, `crates/kesh-report/src/pdf.rs` et `crates/kesh-api/src/routes/reports.rs`. La proposition ci-dessus (l'Epic 92 ne touche pas `vat_report.rs` ; le premier arrivé dans `main` fixe la forme de `ReportPeriod`, le second s'y appuie) reste la base de la discussion. **En attente** : liste à soumettre à l'agent du contributeur ; l'issue #1675 et l'ordre avec l'Epic 68 se tranchent dans le même échange. Le rattachement des issues #404 et #1510 à la v0.26.0 est une décision du Project Lead (action GitHub non faite ici).
