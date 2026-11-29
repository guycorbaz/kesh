# Story 67-1 : Comptabiliser les frais de rappel encaissés (#401) — fiche mère

Status: split

*Fiche créée le 2026-11-29, Epic 67 « Écritures justes, suite ». Priorité **P1** (#401, reclassée par le Project Lead le 2026-11-26). Migration : oui, non breaking (67-1a). **Découpée le 2026-11-29 (D8)** : cette fiche ne se développe pas ; elle garde l'origine, les décisions et le rapport de validation.*

## Filles

- [67-1a — le serveur](67-1a-frais-de-rappel-serveur.md) : migration, classement du paiement, règlement avec frais, rapprochement (garde de la règle d'affectation), annulations, gardes des comptes désignés. Statut `drafted`.
- [67-1b — l'écran](67-1b-frais-de-rappel-ecran.md) : dialogue de règlement, réglage du compte, libellés, manuels, notes de version. Statut `drafted`, dépend de la 67-1a.

## Story

En tant que comptable dont le client paie le montant d'un rappel, frais compris, je veux que Kesh **enregistre le paiement en entier** — le reste dû soldé, les frais en produit — afin que le produit encaissé ne reste ni refusé ni saisi à la main hors des règlements.

## Décisions du Project Lead (2026-11-29)

- **D1 — TVA** : frais hors du champ de la TVA (art. 18 al. 2 let. i LTVA) ; Kesh l'applique par défaut et le manuel l'écrit.
- **D2 — compte de produit désigné par la société** (paramètres des rappels, colonne `fee_income_account_id`) : migration non breaking, P1 à P8.
- **D3 — écriture à l'encaissement**, en une seule écriture (banque au payé, créance au réglé, produit des frais).
- **D4 — paiement partiel des frais accepté** : l'excédent au-delà du reste dû, borné par les frais non annulés, va au produit ; le solde des frais est abandonné.
- **D5 — priorité gardée en P1.**
- **D6 (H2)** : la proposition automatique du rapprochement n'accepte que le montant **exact**, reste dû avec ou sans les frais. Un paiement partiel des frais ne passe que par le règlement manuel (« c'est à l'utilisateur de trancher en cas de doute ») ; D4 ne vaut qu'au règlement manuel.
- **D7 (D3 revue)** : aucune installation connue n'est touchée ; ni détection ni procédure de rattrapage ; une ligne dans les notes de version suffit.
- **D8 (M6)** : découpage en 67-1a (serveur) et 67-1b (écran, manuels, notes), la 67-1b dépendant de la 67-1a.

D6 à D8 font foi sur toute formulation antérieure.

## Validation P1

*Passe P1 du 2026-11-29 (Opus, lecture seule du code au commit `399a9291f`) : **0 CRITICAL, 2 HIGH, 6 MEDIUM, 4 LOW**. Remédiée dans les filles :*

- H1 (règle d'affectation qui écrit faux au paiement `reste dû + frais`), H2, M1 à M5, L1 à L4 : 67-1a (H2 : D6) ; M6 (frontend) : 67-1b ; les manuels (L1, L3) : 67-1b.
- Axes non exercés : PDF des manuels et manuels DE/IT/EN ; commande P6 ; squash `crates/kesh-db/test-schema/` ; corps de `reverse_owned_in_tx` ; `reconciliation_cancel.rs` en détail — repris au développement (T0).
- Une passe P2 (Sonnet) reste à faire sur chaque fille.

## Change Log

- 2026-11-29 — Validation P1 (Opus) : 0/2/6/4, remédiée ; découpée (D8) en 67-1a et 67-1b.
