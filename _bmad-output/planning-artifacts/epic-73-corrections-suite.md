# Epic 73 — Corrections, suite : réponses perdues et tests datés de 2026

*Ouvert le 2026-12-01 sur décision du Project Lead : les issues du milestone « Vendredi 2026-12-04 » que l'Epic 71 ne
traite pas sont travaillées par des agents, à la charge que les machines supportent ; **point le jeudi 2026-12-03 au
soir** : ce qui est prêt à fusionner entre dans la release du 2026-12-04, le reste part dans une **release
intermédiaire deux ou trois jours plus tard**. Branche `epic/73-corrections-suite`, partie de `main` à `cf05d21f1`.
Sans migration prévue.*

## Stories

| Story | Issues | Objet | Priorité |
|---|---|---|---|
| 73-1-reponses-perdues | #984, #986, #1356, #1404 | **découpée** (statut `split`, 2026-12-01) en 73-1a, 73-1b et 73-1c : six modules, au-dessus de la borne de cinq | P2 |
| 73-1a-reponses-perdues-ecrans | #984 | conflit de version relu et montré : comptes bancaires (modification, archivage) | P2 |
| 73-1c-reponses-perdues-facture-fournisseur | #986 | conflit de version relu et montré : édition d'un brouillon de facture fournisseur | P2 |
| 73-1b-reponses-perdues-lot-et-piece | #1356, #1404 | issue inconnue : lot de paiement figé, document relu par identifiant (une route de lecture) | P2 |
| 73-2-tests-dates-2026 | #1125, #1127 | **découpée** (statut `split`, 2026-12-01) en 73-2a et 73-2b : la validation recycle | P3 |
| 73-2a-tests-dates-2027 | #1125 | tests à dates ou exercices fixes de 2026, qui rougiront le 2027-01-01 ; campagne sous 2027 | P3 (échéance réelle : 2026-12-31) |
| 73-2b-mutations-jour-suisse | #1127 | les sept mutations de la 35-5a, une par site (1, 2, 3, 4, 7, 8, 17), chacune tuée par un test nommé | P3 |

Les stories suivantes (P3 et P4 restants du milestone) ne s'ouvrent que si la charge le permet avant jeudi.

## Découpage de la 73-1 (règle de splitting préventif)

Déclaré au Project Lead le 2026-12-01 : la 73-1 touchait six modules de production. Elle est découpée en **73-1a** (lot A : #984, `features/bank-accounts`, `kesh-i18n` ; deux modules ; port 3731, bases `kesh_731` et `kesh_e2e_731`), **73-1c** (#986, `features/supplier-invoices`, `kesh-i18n` ; deux modules ; port 3735, bases `kesh_735` et `kesh_e2e_735` : sortie de la 73-1a le même jour, parce que la validation de la 73-1a **recyclait** ses défauts — les findings de la P3 naissaient des corrections de la P2 ; signal déclaré au Project Lead, découpage par issue décidé par l'orchestrateur) et **73-1b** (lot B : `features/payment-batches`, `features/imported-supplier-invoices`, `kesh-api`, `kesh-i18n` ; quatre à cinq modules ; port 3733, bases `kesh_733` et `kesh_e2e_733`). Les trois ne partagent aucun fichier hors les quatre catalogues i18n (chacune dans son bloc de clés) et le manuel français (sections distinctes) ; elles sont indépendantes et parallélisables.

## Découpage de la 73-2 (règle de splitting préventif)

Déclaré au Project Lead le 2026-12-01 : la validation de la 73-2 **recycle** (les MEDIUM des passes P2, P3 et P4 naissent des remédiations précédentes ; aucun module de production n'est touché, le motif est le recyclage et le volume). Découpage décidé par l'orchestrateur, **par issue, sans en scinder aucune** : **73-2a** (#1125 entière : tests datés de 2026, campagne sous 2027, AC1 à AC7, AC10 à AC12, D1 à D7, préchargement `scripts/date-decalee.mjs` ; port 3732, bases `kesh_732` et `kesh_e2e_732`) et **73-2b** (#1127 entière : les sept mutations des sites 1, 2, 3, 4, 7, 8 et 17 de la 35-5a, AC8 et AC9 ; port 3734, bases `kesh_734` et `kesh_e2e_734`). Fichier commun possible : `jour_suisse_nuit_e2e.rs`, seulement si la campagne de la 73-2a y trouve un rouge (la 73-2b part alors de la 73-2a fusionnée). Avec les deux découpages, l'epic compte **cinq stories** (73-1a, 73-1b, 73-1c, 73-2a, 73-2b) et sa story de solde, à la borne de six ; les lignes mères 73-1 et 73-2 sont `split`.

## Hors de cet epic

- **#401 (P1)** : frais de rappel, Epic 67 (67-1a, 67-1b), en validation ; même échéance (jeudi soir, sinon release
  intermédiaire).
- **TVA** (#390, #391, #392, #525, #1198, #1763) : Epic 54 et suites ; règles métier, à planifier.
- **Demandes de changement et fonctions** (#173, #1236, #1374, #1248, #1250, #1584) : releases suivantes.

## Modules touchés (prévision)

73-1 : `crates/kesh-api` (routes des comptes bancaires, factures fournisseur, lots de paiement), `frontend`
(`bank-accounts`, `supplier-invoices`, `payments`). 73-2 : tests seuls, frontend et Rust.

## Report de la 73-2a (décision du Project Lead, 2026-12-01)

La **73-2a** (#1125, tests datés de 2026) sort de cette release : l'essai de la suite complète sous une date de 2027 se fait **fin décembre 2026**, avant le 1er janvier ; la fiche se réduira ensuite aux tests qui rougissent réellement. La 73-2b (#1127) reste dans l'epic.

## Clôture (2026-12-02)

Toutes les stories de la release sont closes (73-1a, 73-1b, 73-1c, 73-2b). La **73-2a sort de l'epic** vers un epic ultérieur (campagne sous 2027 fin décembre, décision du Project Lead). Pas de story de solde : aucune dette ouverte, les LOW hors périmètre sont tracés en issues. Gate complet idefix vert sur `7dc1a6434` (gate-ci 7283 passés, frontend vert, E2E 601 passés et les 7 KF-029 seuls, run `20261202-145551`). Statut : **ready-for-release**.
