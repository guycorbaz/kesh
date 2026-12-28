# Story 87-9 — Un règlement fournisseur ne calcule plus sa TVA sur un état dépassé

Status: done — refs #2267, P2, sans migration.

Prémisses lues au code de `story/87-7-transitions` (`c09a3c965`). Défaut constaté à la lecture, **non reproduit**.

## Story

En tant qu'utilisateur, je veux qu'un paiement fournisseur lancé au moment même où une transition TVA de la facture est
confirmée ou contre-passée soit juste, ou refusé et à refaire, afin que l'impôt préalable ne soit jamais déduit deux
fois.

## Contexte (lu au code)

- La base lit en `REPEATABLE READ` : la **première lecture ordinaire** d'une transaction fige ce que voient les lectures
  ordinaires suivantes ; une lecture `FOR UPDATE` voit, elle, le dernier état validé.
- Trois chemins lisent avant de verrouiller la facture :

  | Chemin | Première lecture ordinaire | Verrou de la facture |
  |---|---|---|
  | lot de paiement | compte bancaire, `payment_batches.rs` `confirm_batch` (2) | `pay_in_tx_as` (1), une à une |
  | règlement groupé | transaction bancaire, `grouped_settlements.rs` `pay_supplier_inner` (3) | `lock_invoices_sql` (4), toutes, par identifiant |
  | rapprochement | tout le lot de propositions, `reconciliation.rs` `accept_batch`, avant sa boucle | `lock_for_bank_settlement_in_tx`, puis `pay_in_tx_as` |

- **La fiche de la facture n'a pas le défaut** : `guard_not_in_generated_batch` (`supplier_invoices.rs:2996`) commence par
  verrouiller la facture ; l'instantané naît après et voit tout.

- La TVA en attente (`vat_transfert.rs`) et la borne de date (`refuser_si_date_avant_transition_in`) se lisent ensuite
  **sur l'instantané**, alors que la version comparée à la fin vient **du verrou** : la garde passe toujours.
- Confirmer ou contre-passer une transition **augmente la `version`** de la pièce
  (`vat_mode_transitions.rs`, `incrementer_la_version_in`). Les factures client sont ainsi protégées : elles lisent la
  version sur l'instantané.
- Ordre des verrous en vigueur : **facture, compte, lot** ; toutes les factures d'un groupe par identifiant croissant.
  `confirm_batch` prend d'abord son lot ; `accept_batch` tient déjà le verrou du compte bancaire de l'import.

## La règle

**Juste après avoir verrouillé la facture, relire sa `version` par une lecture ordinaire. Si elle diffère de celle du
verrou, ou si la facture est absente de cette lecture (créée depuis), l'instantané est dépassé : refuser, ne rien
écrire.** Refaire le geste ouvre une transaction neuve, qui voit
tout.

Une fonction commune, appelée à deux endroits, suffit pour les trois chemins :

1. `supplier_invoices::pay_in_tx_as`, après (1) et la garde de statut : lot et rapprochement (la fiche y passe aussi, sans effet) ;
2. `pay_supplier_inner`, juste après `lock_for_bank_settlement_in_tx` (`grouped_settlements.rs:2869`) et avant
   `purchase_payable_line`, qui rendrait sinon une erreur interne pour une facture absente de l'instantané : règlement
   groupé.

Le commentaire de la fonction dit sa condition : MariaDB 10.11, `innodb_snapshot_isolation = OFF`. Dès la 11.6, la
lecture verrouillante échouerait d'elle-même (1020) : rien d'écrit, mais un autre code.

| Chemin | Refus rendu (tous existent déjà) |
|---|---|
| lot | `409 OPTIMISTIC_LOCK_CONFLICT` ; le lot entier reste `generated` |
| rapprochement | `failed[]`, `RECONCILIATION_INVOICE_NOT_ELIGIBLE`, `reason: race_during_update` ; les autres propositions passent |
| règlement groupé | `GroupRefusal::InvoiceNotEligible { RaceDuringUpdate }`, même code et même raison |

Pas de faux refus par nos propres écritures : une transaction voit ses propres modifications en lecture ordinaire. Si
aucune lecture ordinaire n'a précédé, celle-ci fait naître l'instantané après le verrou, et les versions sont égales.

## Pourquoi pas « verrouiller avant la première lecture » (piste de l'issue)

Écart retenu par le coordinateur (C-1).

- **Rapprochement** : une requête porte plusieurs propositions de sortes différentes dans **une** transaction. Il faudrait
  verrouiller en tête toutes les factures fournisseur de la requête, donc les tenir pendant les écritures des autres
  propositions, qui prennent exercice, comptes et factures client. Un ordre nouveau, donc des interblocages nouveaux
  contre la fiche, un lot ou une transition.
- **Lot** : faisable (factures par identifiant, juste après le lot), mais les règlements suivent l'ordre des positions,
  et toute lecture ajoutée plus tard avant le verrou rouvrirait le trou sans rien signaler.
- La comparaison ne prend **aucun verrou de plus** et n'en change pas l'ordre : aucun interblocage nouveau. Elle protège
  aussi une lecture ajoutée demain. Son prix : un refus à refaire, dans une fenêtre de quelques millisecondes.

## Critères d'acceptation

- **AC-0 — reproduire d'abord.** Écrire T-1, T-2 et T-3 avant le correctif et constater le rouge : pour
  la **facture 2** seule, impôt préalable de 162 au lieu de 81. Copier la sortie au Dev Agent Record. Si l'un reste vert, s'arrêter et le dire : la prémisse
  serait fausse pour ce chemin. Vérifier aussi si le recodage d'une écriture d'achat (`line_attributes.rs:912`, qui
  n'augmente pas la version de la facture) peut fausser un paiement simultané ; si oui, ouvrir une issue, sans le
  corriger ici.
- **AC-1 — lot.** Transition contre-passée pendant que le lot attend : `409`, lot encore `generated`, aucune facture
  réglée, aucune écriture. Relancé, il passe et l'impôt préalable de la facture 2
  vaut 81.
- **AC-2 — règlement groupé.** Même course : refus `race_during_update`, rien d'écrit, transaction bancaire toujours en
  attente ; refait, il passe.
- **AC-3 — rapprochement.** Même course sur la seconde proposition : la première est acceptée, la seconde dans
  `failed[]`, `race_during_update` ; refaite, elle passe.
- **AC-4 — fiche, inchangée.** Transition contre-passée pendant que le paiement attend la facture : le paiement passe,
  avec la TVA juste.
- **AC-5 — la borne de date.** Une transition apparue après l'instantané n'est plus contournée par un règlement
  antidaté : la version a changé, le geste est refusé ; refait, il rend `VAT_TRANSITION_POSTED_FOR_PIECE`.
- **AC-6 — aucun faux refus, aucun verrou de plus.** Les tests existants des trois chemins et de la fiche restent verts sans
  retouche ; un seul endroit porte la comparaison (fonction commune), appelé aux deux sites.

## Tests et mutations

Un même montage déterministe pour T-1 à T-3, sans temporisation : **deux** factures reprises par une transition
convenu → reçu. (a) Une transaction de test tient la facture 1 `FOR UPDATE`. (b) Le chemin est lancé ; on attend par
`test_fixtures::attendre_une_requete_en_cours` qu'il bute sur la facture 1 : son instantané est né. (c) L'écriture de
transition de la facture **2** est contre-passée et validée. (d) La transaction de test se termine. (e) Le chemin
verrouille la facture 2 et doit voir la différence.

| AC | Test | Mutation qui doit rougir |
|---|---|---|
| 1 | T-1, `confirm_batch`, facture 1 en première position | M-1 : retirer la comparaison de `pay_in_tx_as` ; M-4 : y relire la version `FOR UPDATE` au lieu d'une lecture ordinaire |
| 2 | T-2, `pay_supplier_invoices_in_tx`, facture 1 au plus petit identifiant | M-2 : retirer la comparaison de `pay_supplier_inner` |
| 3 | T-3, `POST /reconciliation/accept`, deux propositions fournisseur, facture 1 d'abord | M-1 |
| 4 | T-4, `pay`, non-régression : la transaction de test tient l'unique facture, y pose la contre-passation et la version augmentée, puis valide → payée, impôt préalable de 81 | M-7 : retirer le `FOR UPDATE` de `guard_not_in_generated_batch` |
| 5 | T-5, `confirm_batch` antidaté, une seule facture : la transaction de test qui la tient y pose une écriture de transition, puis valide → `409` ; refait → `VAT_TRANSITION_POSTED_FOR_PIECE` | M-1 |
| 6 | T-6 : suites existantes ; un règlement groupé et un lot de deux factures sans concurrence passent, le brouillon de la seconde ayant été modifié une fois (le test vérifie d'abord que les deux versions diffèrent) ; au groupe (`pay_supplier_invoices_in_tx`, transaction ouverte par le test, qui fait une lecture ordinaire puis crée et valide une facture ailleurs) → `race_during_update`, jamais une erreur interne | M-6 : comparer à la version de la première facture ; M-8 : traiter « absente » comme « égale » |

T-4 et T-5 écrivent **dans** la transaction de test, qui tient la facture (un appel par le pool l'attendrait) : T-4 par
`journal_entries::reverse_in_tx`, qui n'augmente pas la version (l'augmenter à la main) ; T-5 par
`vat_mode_transitions::ecrire_in_tx`, qui l'augmente.

À vérifier à l'étape 0 : au pas (c), la contre-passation n'attend aucun verrou que le chemin tient déjà (lot, ou compte
bancaire de l'import) ; et `lock_invoices_sql` verrouille bien la facture 1 avant la 2 (lu au code, à constater).

## Choix

- **C-1 — comparer les versions plutôt que déplacer les verrous** (section ci-dessus) : **retenu** le
  2026-12-26.
- **C-2 — pas de rejeu automatique.** L'enveloppe `retry_on_deadlock` ne rejoue que les interblocages ; l'étendre
  toucherait tous ses appelants. L'utilisateur refait le geste.
- **C-3 — la fiche ne change pas** : déjà protégée par sa garde ; un test le fixe.

## Laissé ouvert

- Le refus dit « la ressource a été modifiée », sans nommer la facture d'un lot. Suffisant pour une fenêtre aussi étroite ;
  la fiche du lot se relit d'elle-même.
- Toute autre modification simultanée de la facture provoque le même refus : c'est le comportement déjà en place côté client.

## Risque pour la 0.30.0

Faible : une lecture par facture, aucun verrou, aucun texte, aucun contrat nouveau. Le travail est dans les tests de
concurrence. Avec l'option « verrous en tête », le risque serait moyen, à cause du rapprochement ; à reporter dans ce cas.

## Taille et dépendances

Très petite en production : `supplier_invoices.rs`, `grouped_settlements.rs`, et leurs commentaires (celui
d'`incrementer_la_version_in` dit à tort que le paiement groupé fournisseur est déjà protégé). Gate complet exigé
(`kesh-db`). Dépend de 87-7a et 87-7c. Ni écran, ni catalogue ; `docs/api-external.md` : une phrase sur le `409` de la
confirmation d'un lot (« confirmez de nouveau le lot »).

## Notes de version

*Corrigé* — Un paiement fournisseur lancé au moment où une transition TVA de la même facture est confirmée ou annulée
est refusé et se refait, au lieu de calculer la TVA sur l'état d'avant. (refs #2267)

## Dev Agent Record

- **Étape 0** : `lock_invoices_sql` verrouille bien par identifiant croissant (T-2 bute sur la facture 1) ; la contre-passation du pas (c)
  n'attend aucun verrou tenu par le chemin.
- **AC-0, rouge constaté avant le correctif** (6 tests : 5 échecs, T-4 vert comme attendu) :
  - T-1 (lot), T-2 (groupe), T-3 (rapprochement) : `left: 243, right: 162` sur les deux factures, soit 162 au lieu de 81 pour la facture 2 ;
  - T-5 : `left: (200, "")`, `right: (409, "OPTIMISTIC_LOCK_CONFLICT")` ; T-6 : erreur interne pour la facture créée après l'instantané.
- **Recodage simultané** (question de l'AC-0) : pas de défaut. Les rôles différés ne se posent pas par l'API
  (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`), et le résultat simultané est celui de l'ordre « payer, puis recoder », que Kesh admet. Aucune issue.
- **Correctif** : `supplier_invoices::instantane_a_jour_in_tx`, appelée par `pay_in_tx_as` et `pay_supplier_inner` ; commentaire de
  `incrementer_la_version_in` corrigé ; une phrase au guide de l'API.
- **Mutations** : M-1, M-2, M-4, M-6, M-7, M-8, toutes rouges, sur les tests prévus.

## Change Log

- 2026-12-26 — fiche écrite.
- 2026-12-26 — validation P1 (0/1/1/6) : C-1 retenu ; la fiche de la facture n'a pas le défaut (AC-4 devient une
  non-régression) ; T-6 à versions différentes ; six LOW corrigés.
- 2026-12-26 — validation P2 (0/0/0/1) : fonctions de T-4 et T-5 nommées ; `ready-for-dev`.
- 2026-12-26 — développement ; `review`. Lot commun avec 87-7, 87-8 et 87-9, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers : 9930 exécutés, 9929 passés, 30 ignorés, **1 échec** (`arrondi_centime_garde` : un `{:.2}` de 87-8, remplacé par `format_two_decimals`) ; après cette correction, clippy et 2642 tests rejoués, tous verts (gardes, factures, ventes, avoirs, TVA, unités de `kesh-db`), non le lot entier. Front : `check`, `lint-i18n-ownership`, Vitest 11640/11640. E2E partiel 22/22, et 2/2 en allemand ; après lui, le front n'a changé que par des gardes et le renommage d'une variable. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
- 2026-12-26 — **Revue de code P1** (avec 87-8) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. L-1 : au rapprochement, `race_during_update` dit que la facture a été
  modifiée et de recommencer, en quatre langues. L-2 : T-6 vérifie d'abord que les deux versions diffèrent.
- 2026-12-26 — **Revue de code P2, ciblée** (avec 87-8) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW. Pour 87-9 : en règlement groupé, où la facture est retirée
  de la liste, le texte dit de la rajouter ; décomptes du commentaire de tête corrigés. `done`.
