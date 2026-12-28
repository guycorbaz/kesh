# Story 87-7c : Refuser un paiement ou un solde daté d'avant la transition de sa facture

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Rédigée le 2026-12-26, refondue le même jour ; **validation terminée**. **P1**, issue #2266. **Développée
juste après 87-7a**, dont elle emploie la règle de date. États A à H et M1 à M3 : table de `87-7b1-re-differer-piece-transitionnee.md`. Prémisses lues au code de
`6999b55d8` ; l'étape 0 les relit. Choix sous « Choix » (C-7c-k).*

## Story

En tant que **comptable qui lit en janvier un paiement de décembre**,
je veux **que Kesh refuse de l'enregistrer tel quel si la transition a déjà repris la facture, et me dise quoi faire**,
afin que **la TVA soit déclarée dans la bonne période**.

## La règle

**Aucun geste sur une facture reprise ne se date d'avant sa dernière transition vivante.** Le 1er janvier est admis. Elle vaut pour le règlement, l'escompte, la perte, les
frais bancaires et le reste d'arrondi (ici), et pour l'avoir (87-7b2). Une transition contre-passée ne compte plus. Aucune exception, aucune autre borne.

## Contexte (lu au code)

- **Rien ne contrôle la date.** Un règlement transfère ce que la facture porte au compte différé **aujourd'hui** (`transfert_du_reglement_in_tx`, `vat_transfert.rs:669`).
  Facture de 1081 (1000 + 81) de mars 2026, T27 en place, paiement du 20.12.2026 saisi ensuite :

  | Sens | Juste : 2026 / 2027/1 | Aujourd'hui | Geste juste : contre-passer (au 1.1.2027), puis payer |
  |---|---|---|---|
  | convenu → reçu (C) | +81 / 0 | **+162 / −81** | +81 / 0, sans transfert |
  | reçu → convenu (D) | +81 / 0 | **0 / +81** | +81 / 0, transfert de 81 |

  Mêmes chiffres sur l'impôt préalable d'un achat ; les deux côtés pour une acquisition. Une perte datée de 2026 : en D, −81 en 2026 et +81 en 2027/1.
- **Le geste juste existe** : une écriture de transition par facture, et la contre-passation datée du 1er janvier (87-7a).
- Décompte de 2026 déposé, convenu → reçu : refusé par hasard (`VAT_PERIOD_FILED`), avec un message qui ferait rouvrir 2026 à tort.
- Ni l'aperçu ni le manuel (`rapports-comptables.tex:595`) ne demandent d'enregistrer d'abord les paiements de l'ancienne année.

| Chemin | Passe par | Refus rendu en |
|---|---|---|
| Encaissement, écran ou clé d'API | `invoice_settlements_write.rs:414` | `409` |
| Rapprochement client | `reconciliation.rs:3682` | `failed[]` |
| Règlement groupé client | `grouped_settlements.rs:998` | refus du groupe |
| Paiement fournisseur : fiche, lot, rapprochement | `supplier_invoices.rs:3322` | `409` ; lot entier refusé ; `failed[]` |
| Règlement groupé fournisseur | `grouped_settlements.rs:2988` | refus du groupe |
| Escompte, perte, frais, arrondi | `write_off_invoice` (`invoice_settlements_write.rs:630`) | `409` |

Les cinq premiers appellent la même fonction. Le rapprochement et les groupes ne traduisent qu'une **liste** de ses erreurs : le refus neuf y deviendrait `DATABASE_ERROR`, ou sortirait du
refus de groupe (AC-2). Annuler un règlement n'y passe pas : la règle ne le bloque jamais.

## Modules

`kesh-db`, `kesh-api`, `kesh-i18n`, textes de la fenêtre de transition, manuel et API. **Aucune migration.**

## Acceptance Criteria

0. **Étape 0.** Relire les chemins (`grep -rn "transfert_du_reglement_in_tx(\|invoice_settlements::create_in_tx(" crates/*/src`), lignes lues au Change Log. Un chemin de plus :
   l'ajouter, ou s'arrêter et le dire.
1. **Le refus** (C-7c-1). **Une fonction** du dépôt rend la date de la dernière transition vivante d'une pièce et refuse une date strictement antérieure, rien d'écrit.
   `transfert_du_reglement_in_tx`, qui reçoit désormais la date du règlement (cinq appelants à changer), et `write_off_invoice`, quelle que soit la nature, l'appellent **avant** toute lecture des restes, donc avant
   `VAT_PERIOD_FILED`. Si aucun exercice ouvert ne couvre la date, elle rend le refus existant `FISCAL_YEAR_INVALID` : contre-passer ne servirait à rien.
2. **Sa forme** : code existant `409 VAT_TRANSITION_POSTED_FOR_PIECE`, `details { pieceKind, pieceId, pieceLabel, journalEntryIds, notBefore }` ; mêmes `details` dans `failed[]`
   et dans le refus d'un groupe ; un lot nomme la facture. Texte, quatre langues : « La facture { $piece } a été reprise par la transition TVA du { $date }, et cette opération est
   datée d'avant. Contre-passez d'abord l'écriture de transition de cette facture, puis enregistrez l'opération à sa vraie date. » Deux transitions vivantes après cette date :
   la plus récente d'abord, l'autre au second essai.
   - `GesteSurPiece` reçoit une cinquième valeur, le règlement ; `pieceLabel` et `notBefore` ne s'ajoutent que pour elle (et pour l'avoir, dans 87-7b2).
   - **Trois traducteurs** apprennent ce refus **et** `FISCAL_YEAR_INVALID`, que la fonction rend désormais avant eux : `vat_transfer_failed_proposal` (`reconciliation.rs:2924`),
     `supplier_payment_error_to_failed_proposal` (`:4081`, qui connaît déjà l'exercice) et `refus_du_transfert` (`grouped_settlements.rs:362`). Pour ce dernier, `GroupRefusal` reçoit une
     variante `VatTransitionPostedForPiece`, avec sa seule conversion (`group_refusal_to_failed_proposal`, commune au client et au fournisseur) ; l'exercice y emploie la variante existante `FiscalYearInvalid`. Les `details` d'aujourd'hui de
     `FISCAL_YEAR_INVALID` (`valueDate`) sont gardés : les deux traducteurs du rapprochement reçoivent pour cela la date de valeur.
   - **Lot de paiement** : refusé en entier ; contre-passer la transition de la facture nommée, puis confirmer le lot de nouveau. Le fichier déjà remis à la banque n'est pas touché.
3. **Prévenir avant.** La fenêtre qui confirme la transition ajoute : « Enregistrez d'abord tous les paiements de { $previous }, y compris ceux que vous lirez sur les relevés de
   janvier. » Texte seul : Kesh ne peut pas savoir qu'un paiement manque.
4. **Textes.** Manuel, § « Changer de mode de décompte » (`.tex` seul) : la phrase de l'AC-3, et « Un paiement, un escompte ou une perte daté d'avant la transition est refusé si la
   facture a été reprise : contre-passez l'écriture de transition de cette facture seule, puis enregistrez l'opération à sa vraie date. Vérifiez d'abord que la période de l'opération est ouverte : une contre-passation ne se défait pas. Si le
   décompte de la période du 1er janvier est déposé, voyez \S Annuler. Si le paiement est partiel, contre-passez
   toutes les écritures de la transition, enregistrez-le, puis confirmez la transition de nouveau ; si une autre facture reprise est déjà réglée, soldée ou annulée par un avoir, faites vérifier
   ce point. »
   `docs/api-external.md` : routes de règlement et de solde, code et `details`. **Captures** : refus à l'encaissement et au rapprochement, fenêtre de confirmation.

## Tests et mutations

Serveur : `vat_mode_transitions_e2e.rs` ; formulaire lu période par période, montants en dur.

| Test | Attendu | Mutation qui doit le faire rougir |
|---|---|---|
| T-1 (AC-1, 2) C et D : encaissement, escompte, perte, frais et arrondi du 20.12.2026 | `409`, facture et `notBefore` 2027-01-01, rien d'écrit | M-1 : refus limité aux factures qui ont un reste différé ; M-1b : solde oublié |
| T-2 (AC-1) les mêmes au 1.1.2027 ; facture sans transition, datée de 2026 | `201`, écritures d'avant | M-2 : date égale refusée |
| T-3 (AC-1, 2) les chemins du tableau | refus nommant la facture ; lot entier refusé ; les autres propositions passent | M-3 : date non transmise par un chemin ; M-3b : refus neuf oublié par un traducteur |
| T-4 (AC-1) le geste entier au 10.8.2027, deux sens, client, achat, acquisition | 2026 +81, 2027/1 0, 2027/2 0, différé 0 | M-4 : transition contre-passée encore comptée |
| T-5 (AC-1, 2) décompte 2026/2 déposé ; exercice 2026 clos, à l'encaissement, au rapprochement (client, fournisseur) et en groupe (client, fournisseur) | `VAT_TRANSITION_POSTED_FOR_PIECE` ; `FISCAL_YEAR_INVALID` partout, avec ses `details` d'aujourd'hui | M-5 : contrôle placé après la période ; M-5b : exercice non regardé ; M-5c : exercice oublié par un traducteur (`DATABASE_ERROR`) |
| T-6 (AC-1) E, encaissement daté de 2026, puis de 2027 | refusé par T28, puis par T27 ; daté de 2027 : par T28 seule | M-6 : première transition prise pour borne |
| T-7 (AC-4) paiement partiel de 540.50 de 2026, toutes contre-passées, transition confirmée de nouveau, reste payé en 2027/2 | convenu → reçu 81 / −40.50 / +40.50 ; reçu → convenu 40.50 / +40.50 / 0 | M-7 : contre-passation non déduite de la nouvelle transition |
| E-1 (AC-2) Playwright | le refus se lit à l'encaissement et au rapprochement | M-8 : code non traduit au rapprochement |
| L-1 (AC-3, 4) gardes des clés et des textes | quatre langues, manuel et API | M-9 : clé retirée d'une langue |

## Laissé ouvert

- **Paiement partiel quand d'autres factures reprises sont déjà réglées, soldées ou annulées par un avoir** : la transition ne peut plus se repasser en entier. Contre-passer la seule facture laisse un total juste, mais la TVA
  du reste ne passe pas au 1er janvier. De même pour un paiement partiel de décembre dé-rapproché puis rapproché de nouveau, transition vivante.
  Reproposer une facture seule serait une autre fiche.

## Dépendances et taille

Après **87-7a**. **Petite à moyenne** : une fonction, deux appels, trois traducteurs, une variante du refus de groupe, trois textes ; environ 16 fichiers, tests compris. À publier avec l'Epic 87.

## Notes de version

- **Opération datée d'avant un changement de mode de TVA** : Kesh la refuse si la transition a déjà repris la facture, et dit comment faire. **API** : les routes de règlement et de solde
  peuvent rendre `VAT_TRANSITION_POSTED_FOR_PIECE` (`409`, ou dans `failed[]`). (#2266)

## Choix

- **C-7c-1** — Un refus, non un avertissement : accepter fausse presque toujours deux périodes, et le geste juste existe.
- **C-7c-2** — Une seule règle pour tous les gestes, même là où l'écart serait nul : elle se dit en une phrase.
- **C-7c-3** — Kesh ne contre-passe pas lui-même : il dit le geste.

## Question au décideur TVA (confirmée)

- **Q-7c-1** — Un client a payé le 20 décembre, mais nous l'enregistrons en janvier, après le changement de mode au 1er janvier. Nous pensons que cette facture n'était plus ouverte au
  1er janvier : sa TVA reste dans le décompte de décembre et l'art. 106 OTVA ne s'y applique pas. Si le décompte de décembre est déjà déposé et qu'il y manque cette TVA, faut-il un
  décompte rectificatif ? *Recommandation* : oui aux deux. **Confirmée le 2026-12-26.**

## Dev Agent Record

**T0.** Prémisses de la fiche relues au code, aucune fausse. Le défaut (paiement du 20 décembre saisi après la transition : 162 / −81 et 0 / 81) a d'abord
été reproduit par un test rouge sur le code d'avant.

**Livré.** Une seule règle, `vat_mode_transitions::refuser_si_date_avant_transition_in`, appelée par `transfert_du_reglement_in_tx` (tous les règlements) et
`write_off_invoice` (tous les soldes) ; trois traducteurs du rapprochement ; rappel « enregistrez d'abord tous les paiements » avant la confirmation.
Aucune migration.

Gate commun aux deux stories (87-7a et 87-7c), au code des deux réunies, le 2026-12-26 :

- fmt et clippy du workspace (toutes cibles) : verts.
- nextest `kesh-db`, `kesh-api` et `kesh-i18n` entiers : 8164 exécutés, 8157 passés, 29 ignorés, **7 échecs**, tous dans des gardes à liste close que
  le changement devait mettre à jour (`arrondi_centime_garde`, `bank_account_closed_inventory`, `cancellation_dating_today_lexical`,
  `ecritures_de_documents_closes` ×2, `loader` ×2). Listes corrigées, sans toucher la production ; ces quatre binaires et `kesh-i18n` rejoués :
  68/68. **Le lot entier n'a pas été rejoué après cette correction** : il l'est au gate d'intégration.
- Front : `check` sans erreur, `lint-i18n-ownership` vert, Vitest 11639/11639.
- E2E partiel : `vat-mode-transition.spec.ts`, 11/11. La suite E2E complète n'a pas tourné.

**Mutations jouées, toutes rouges** : M-1, M-1b, M-2, M-3 (paiement fournisseur, groupe fournisseur), M-3b (fournisseur), M-4, M-5, M-5b, M-5c (client, groupe),
M-6, M-7, M-8 (Vitest), M-9 (`parity_between_locales`). M-3 et M-3b ne sont pas jouées sur chaque chemin : ni le groupe client, ni le bras du groupe.
**M-3b côté client n'est prouvée que par la lecture** : jouée, elle a rougi sur la même assertion que celle du fournisseur (le rapprochement fournisseur,
premier du test) ; l'assertion du client, plus loin dans le même test, n'a pas été vue rouge.

**Captures** (thème clair, hors dépôt, `epic-87/87-7/captures/`) : 03, 40, 41.

## Change Log

- 2026-12-26 — Fiche rédigée sur le code de `6999b55d8`. Montants calculés à la main ; rien n'a été compilé ni exécuté.
- 2026-12-26 — **Refonte** : la datation de la contre-passation passe à 87-7a ; une seule borne, étendue à l'escompte et à la perte ; développée en deuxième. Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P1 : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, confirmés au code et corrigés : les trois traducteurs et `FISCAL_YEAR_INVALID` (M-1, T-5), L-1 à L-6 ; « soldée ou
  annulée par un avoir » (L-1 de la relecture de 87-7b1). Aucune règle changée. Rien n'a été compilé ni exécuté.
- 2026-12-26 — **validation terminée** : dernière relecture 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, intégrés (une seule conversion ; date transmise aux deux traducteurs).
- 2026-12-26 — **Développement.** AC-0, appelants relevés : `transfert_du_reglement_in_tx(` `supplier_invoices.rs`, `grouped_settlements.rs` ×2, `reconciliation.rs`,
  `invoice_settlements_write.rs` ; `invoice_settlements::create_in_tx(` `grouped_settlements.rs`, `reconciliation.rs`, `invoice_settlements_write.rs` ×2 : ceux de la fiche.
  11 tests neufs dans `vat_mode_transitions_e2e.rs`.
- 2026-12-26 — **Revue de code P1** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW. M-1 : *Régler et déduire les frais* (encaissement avec perte) disait « non confirmé » pour
  `VAT_TRANSITION_POSTED_FOR_PIECE`, `PERIOD_LOCKED` et `VAT_PERIOD_FILED` ; les trois sont des refus nets, un test par code. Les autres listes fermées du
  rapprochement (`RETIRER_SUR`, `FERMER_SUR`, `RELIRE_SUR`) ne cachent aucun message : elles règlent la suite du refus. L-1, L-2 : guide de l'API.
  L-3 : les lignes des écritures au jour de la transition. L-4 : `GesteSurPiece::Reglement` porte sa borne, `avant` retiré. L-5 : hors dépôt. L-6 : ci-dessus.
- 2026-12-26 — **Revue de code, passe ciblée** (avec 87-7a) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW. P2-1 (MEDIUM) et P2-2 : *Régler et déduire les frais* tenait trois
  listes fermées de refus sûrs, et tout code absent d'elles s'affichait « non confirmé ». Règle inversée : toute réponse 4xx portant un code du serveur est
  un refus sûr ; coupure, délai dépassé, 5xx et 4xx sans code restent « non confirmé ». Les trois listes disparaissent. Quatre mutations, rouges : un code
  retiré de la règle, 5xx admis, coupure admise, 4xx sans code admis.
  P2-3 : `VAT_TRANSITION_POSTED_FOR_PIECE` au tableau des règlements du guide de l'API. P2-7 : T-2 vérifie l'écriture d'arrondi ; son commentaire
  « toute la TVA étant déjà née » était faux : à trois centimes du solde, 80.99 naissent au paiement et le dernier centime au solde (C-2a-2).
  Lot commun aux quatre stories, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers :
  8603 exécutés, 8601 passés, 30 ignorés, **2 échecs**, deux attentes fausses de tests neufs (l'une à T-2 de 87-7c, l'autre à la revue P1 de 87-7b2), corrigées ; `vat_mode_transitions_e2e` et
  `test_schema_guard` rejouées : 148/148, aucune ligne de production changée depuis le lot. Front : `check` sans erreur, `lint-i18n-ownership` vert,
  Vitest 11635/11635. E2E partiel : `vat-mode-transition.spec.ts` et `vat-received-screens.spec.ts`, 13/13. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
- 2026-12-26 — **Revue de code P3, ciblée** (les trois remédiations de P2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés dans la story. L-3 : `VAT_TRANSITION_POSTED_FOR_PIECE` prend sa place dans l'ordre des refus du guide de l'API, entre le compte d'arrondi et l'exercice. Aucune ligne de production changée.
  Boucle terminée, `done`. Lot commun avec 87-7, 87-8 et 87-9, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers : 9930 exécutés, 9929 passés, 30 ignorés, **1 échec** (`arrondi_centime_garde` : un `{:.2}` de 87-8, remplacé par `format_two_decimals`) ; après cette correction, clippy et 2642 tests rejoués, tous verts (gardes, factures, ventes, avoirs, TVA, unités de `kesh-db`), non le lot entier. Front : `check`, `lint-i18n-ownership`, Vitest 11640/11640. E2E partiel 22/22, et 2/2 en allemand ; après lui, le front n'a changé que par des gardes et le renommage d'une variable. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
