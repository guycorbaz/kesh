# Epic 68 — Budgets : établir le budget de l'année et le suivre contre le réalisé

*Ouvert le 2026-11-29 à la demande du Project Lead : « les budgets vont devenir très utiles dans une semaine ou deux,
quand il faudra planifier la prochaine année ». Branche `epic/68-budgets`, partie de `main` à `287deea33`
(la v0.20.1). **Kickoff à faire** : périmètre, release, issues retenues. **Porte une migration** (tables neuves) :
la release qui l'accueille fait monter `b`, et la sauvegarde complète d'avant la mise à jour est obligatoire.*

## Objet

Le PRD le spécifie depuis l'origine (FR57 à FR59, § *Budgets*) et rien n'existe dans le code (#403) :

- **FR57** — un budget annuel **par compte**, avec des **montants mensuels** ;
- **FR58** — **plusieurs versions** d'un budget par exercice (initial, révisé ; « Budget AG » d'une association) ;
- **FR59** — un **rapport budget contre réalisé**, avec les écarts en montant et en pour cent.

L'ancien « Epic 13 : Budgets » de `sprint-status.yaml` (story `13-1-budgets-annuels-suivi`, jamais commencée,
sans fiche) est **repris ici** et retiré du fichier au kickoff ; le plan `epics.md` porte encore, sous le numéro 13,
la clôture d'exercice, déjà livrée : écart à corriger à la remise en ordre des statuts.

## Stories proposées (à confirmer au kickoff ; borne de six)

| Story | Objet | Remarque |
|---|---|---|
| 68-1-budgets-modele | tables `budgets` (exercice, version, nom, statut) et `budget_lines` (compte, mois, montant), repository, routes CRUD, rôles | **la migration** ; P5 à P7 de la politique des migrations |
| 68-2-budgets-saisie | écran de saisie : grille comptes × mois, total annuel réparti en douze, **préremplissage depuis le réalisé de l'exercice précédent** ou depuis une autre version | le geste de la planification de l'année |
| 68-3-budgets-rapport | rapport budget contre réalisé : mois, trimestre, cumul ; écarts en CHF et en % ; par groupe de comptes (hiérarchie du plan, v0.20.0) ; PDF et CSV | **outil MCP neuf, en lecture seule, pour les budgets et le comparatif budget contre réalisé** (le MCP n'a pas d'outil de projets ; décision du Project Lead du 2026-11-29, la 68-1 ne touche pas au MCP) ; FR59 |
| 68-4-budgets-versions | copier une version, la marquer « de référence », comparer deux versions | FR58 ; peut se fondre dans 68-1 et 68-2 |
| 68-5-solde | dette des stories de l'epic | plafond fixé au kickoff |

Hors de l'epic, à décider : le budget **pluriannuel** (#403 ; se heurte au verrou `ReportPeriod`, qui borne un rapport à
un exercice) et le **widget budget contre réalisé** de la page d'accueil (#197, P4).

## Questions ouvertes au Project Lead

1. Grain de saisie : par mois (FR57) suffit-il, ou faut-il aussi une saisie annuelle seule, répartie en douze ?
2. Préremplissage depuis le réalisé de l'année en cours : utile pour la planification de 2027 ?
3. Versions multiples (FR58) dès la première release, ou plus tard ?
4. Comptes budgétables : charges et produits seulement, ou aussi les comptes de bilan (investissements, trésorerie) ?
5. Release visée : celle du vendredi 2026-12-11 (avec une migration, donc `b`) ?

## Fichiers et modules touchés (prévision)

`crates/kesh-db` (migration, repository), `crates/kesh-core` (calcul des écarts), `crates/kesh-api` (routes),
`crates/kesh-report` (rapport PDF/CSV), `frontend/src/lib/features/budgets/` (neuf), catalogues i18n des quatre
locales, manuels FR (`.tex`). Cinq modules au plus par story : la 68-1 et la 68-3 se découpent si la fiche en touche plus.

## Réponses du Project Lead (2026-11-29)

- **R1 — saisie mixte** : un montant chaque mois, ou un montant dans le mois où il apparaîtra probablement (une ou deux
  fois par an), ou un montant dont on ne connaît que le **trimestre** ou le **semestre**.
- **R2 — préremplissage depuis le réalisé** : oui pour les montants **récurrents** (revenus, assurances…), non
  pour les montants **uniques** (des travaux, par exemple).
- **R3 — versions** : dès le départ.
- **R4 — comptes budgétables** : charges et produits.
- **R5 — release** : vendredi 2026-12-11.
- **R1 révisée (2026-11-29)** : **budget mensuel seulement** (pas de trimestre ni de semestre : un montant incertain se
  place dans le mois probable) ; **plusieurs lignes libellées par compte** (deux chantiers distincts imputés au même
  compte de charges, par exemple). Modèle retenu : une ligne = compte + libellé + douze montants mensuels + marque
  récurrente ou unique.
- **R2 précisée** : base du préremplissage d'une ligne récurrente = **douze derniers mois glissants** du réalisé du compte,
  **modifiable** par l'utilisateur avant validation.
- **R6 — comptes analytiques** : une ligne de budget peut être **rattachée à un compte analytique** de Kesh (ex-projet, table
  `projects`) ; le rapport suit le budget contre le réalisé **par compte analytique** (réalisé = mouvements du compte imputés au
  compte analytique). Terminologie : décision de #1161, confirmée le 2026-11-29.
- **R4 précisée** : chez un particulier, l'entretien d'un bâtiment est une charge (déductible, non amortissable) : couvert.
  Une entreprise pourrait l'activer et l'amortir : l'amortissement est une charge, donc budgétable ; l'investissement
  lui-même, sur un compte d'immobilisation, **reste hors de la première version** (issue à ouvrir).
