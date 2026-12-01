# Epic 73 — Corrections, suite : réponses perdues et tests datés de 2026

*Ouvert le 2026-12-01 sur décision du Project Lead : les issues du milestone « Vendredi 2026-12-04 » que l'Epic 71 ne
traite pas sont travaillées par des agents, à la charge que les machines supportent ; **point le jeudi 2026-12-03 au
soir** : ce qui est prêt à fusionner entre dans la release du 2026-12-04, le reste part dans une **release
intermédiaire deux ou trois jours plus tard**. Branche `epic/73-corrections-suite`, partie de `main` à `cf05d21f1`.
Sans migration prévue.*

## Stories

| Story | Issues | Objet | Priorité |
|---|---|---|---|
| 73-1-reponses-perdues | #984, #986, #1356, #1404 | une réponse perdue suivie d'un second clic : écrasement, faux échec, double lot, relecture | P2 |
| 73-2-tests-dates-2026 | #1125, #1127 | tests à dates ou exercices fixes de 2026, qui rougiront le 2027-01-01 ; rouges et mutations sur un seul site | P3 (échéance réelle : 2026-12-31) |

Les stories suivantes (P3 et P4 restants du milestone) ne s'ouvrent que si la charge le permet avant jeudi.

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
