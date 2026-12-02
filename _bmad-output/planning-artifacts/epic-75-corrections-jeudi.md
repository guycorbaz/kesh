# Epic 75 — Corrections, jeudi : pain.001 et réponses perdues

*Ouvert le 2026-12-02 sur décision du Project Lead : ajouter des corrections à la release du vendredi 2026-12-04.
**Coupure le jeudi 2026-12-03 au soir** : n'entre que ce qui est clos (boucle de revue terminée, gate complet vert) ;
le reste part à la release suivante, sans retarder vendredi. Branche `epic/75-corrections-jeudi`, partie de `main` à
`34e48cb25`. Sans migration prévue. **Une issue par story** (sauf code réellement partagé).*

## Stories

| Story | Issues | Objet | Priorité |
|---|---|---|---|
| 75-1-pain001-arrondi | #1441, #822 | pain.001 : montants arrondis au pair au lieu de l'arrondi commercial ; `CtrlSum` arrondit la somme brute au lieu de sommer les montants émis (même calcul) | P2, P3 — usage réel du Project Lead |
| 75-2-facture-reponse-perdue | #1354 | facture client : une réponse perdue suivie d'un second clic crée une seconde facture | P2 |
| 75-3-avoir-reponse-perdue | #1357 | avoir : même défaut, un second avoir | P2 |
| 75-4-releve-manuel-reponse-perdue | #1366 | relevé bancaire saisi à la main : même défaut, un second relevé | P2 |
| 75-5-tracage-cle-api | #431 | une action faite par une clé d'API est journalisée sans l'attribution à la clé | P2 |

Les stories 75-2 à 75-4 reprennent le motif posé par les 73-1b et 73-1c (garde contre le double envoi, avis
« issue inconnue », relecture, `isSettlementOutcomeUnknown`).

## Modules (prévision)

75-1 : `crates/kesh-payment`. 75-2 à 75-4 : `features/invoices`, `features/credit-notes` ou `invoices`,
`features/bank-import` ou `bank-accounts`, `kesh-i18n`. 75-5 : `crates/kesh-db`, `crates/kesh-api`.

## Story sortie (2026-12-02)

La **75-5** (#431, traçage par clé d'API) sort de l'epic : sa fiche relève 50 sites à convertir dans 14 repositories, trop lourd pour la coupure du jeudi, et la règle « une issue, une release » interdit de la livrer par morceaux. Elle part à une release suivante ; sa fiche reste sur `story/75-5-tracage-cle-api` (D4 : périmètre des sites d'administration, à confirmer par le Project Lead).
