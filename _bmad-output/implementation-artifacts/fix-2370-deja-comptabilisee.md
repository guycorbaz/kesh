# Correctif : « déjà comptabilisée » se revérifie au moment d'écrire

Status: done

*Rédigée le 2026-12-31. **P1**, `bug` ; issue #2370. Défaut lu au code, **non rejoué**. Sans migration. **Release** : 0.34.0, avec les loyers. ⚠️ Changement de contrat de l'API. Quatre modules : `kesh-db`, `kesh-api`, `kesh-i18n`, `reconciliation` (frontend).*

*Lignes citées : `local/fix-2370` à `b88d5dcbd`. **RC** = `crates/kesh-api/src/routes/reconciliation.rs` ; **RL** = `crates/kesh-db/src/repositories/reconciliation_link.rs` ; **PA** = `crates/kesh-api/src/routes/provider_accept.rs` ; **GS** = `frontend/src/lib/features/reconciliation/group-settlement.ts`.*

## Intention

La page de réconciliation signale une transaction « déjà comptabilisée » quand une écriture lui ressemble, et demande confirmation avant d'en passer une autre. Ce signal date du **chargement de la page**. Si l'écriture naît ensuite (autre personne, autre onglet, règlement saisi sur une fiche), *Accepter* passe une seconde écriture sans rien dire.

Après le correctif, Kesh revérifie au moment d'écrire. Si une écriture semblable existe et que la demande ne dit pas qu'elle a été vue, il n'écrit rien et demande confirmation. L'utilisateur peut confirmer.

**Décision de Guy du 2026-12-30**, acquise : revérifier à l'acceptation, ne rien écrire sans confirmation, laisser confirmer.

Hors périmètre : la fenêtre de dates du signal (#982) ; nommer l'écriture dans la confirmation (#1052).

## Constat (lu au code)

1. `get_proposals` calcule `alreadyBooked` (RC:1937-1965) par `count_already_booked_for_page` (RL:1319) : des nombres, sans identifiant, lus sur le pool.
2. `accept_batch` (RC:3247), sous le verrou du compte, ne cherche que le versement de prestataire déjà passé (`find_posted_by_provider_for_lot`, RL:1227). Rien d'autre n'est relu. Le guide le dit : « le serveur n'en refuse rien » (`docs/api-external.md:2366`).
3. `post_manual_once` (RC:6897) et `post_split_once` (RC:7392) : de même, par `refuse_if_posted_by_provider` (RL:1192).
4. L'écran juge sur les propositions qu'il a en mémoire (`guard`, `selectedFlagged`, `ReconciliationProposals.svelte:605,645`), et n'envoie rien de ce qu'il a montré.

## Décision

**D1 — Les écritures vues ont un nom.** `alreadyBooked` gagne `journalEntryIds` : les écritures semblables, règlements et écritures réunis, sans doublon (un règlement groupé a plusieurs lignes pour une écriture), **par identifiant décroissant, 50 au plus**. L'ordre décroissant est voulu : une écriture neuve a le plus grand identifiant, elle n'est jamais cachée par le plafond.

**D2 — La demande dit ce qui a été vu.** Champ facultatif `acknowledgedEntryIds` (liste d'identifiants) sur chaque proposition d'`…/accept`, quel que soit son type, et sur `…/manual` et `…/split`. Absent, `null` ou vide : rien n'a été vu.

- Dans `…/accept`, un seul champ pour les sept types : une structure d'enveloppe, `#[serde(flatten)]` sur `AcceptProposalInput` (RC:1639), plutôt que sept champs. ⚠️ À prouver dès la tâche 1 : une proposition de chaque type se lit comme avant. À défaut, un champ par variante, et un accesseur comme `bank_transaction_id()` (RC:1725).
- Bornes, jugées au pré-vol comme celles de `splits` (RC:2901) : 50 identifiants au plus (la liste du serveur n'en rend jamais davantage), tous strictement positifs ; sinon `400 VALIDATION_ERROR` de la requête.
- Un identifiant inconnu, d'une autre société ou qui ne ressemble plus est ignoré : le champ ne sert qu'à une différence d'ensembles.

**D3 — Le serveur compare.** Une fonction de RL rend les écritures semblables de chaque transaction, avec la **même règle que l'écran** : `count_already_booked_for_page` rend aussi les identifiants et reçoit une connexion au lieu du pool. ⛔ Pas de seconde règle. S'il reste un identifiant non vu, rien n'est écrit :

| Route | Refus |
|---|---|
| `…/accept` | `200`, la proposition dans `failed[]`, `errorCode: "RECONCILIATION_POSSIBLY_ALREADY_BOOKED"`, `details: { journalEntryIds }` |
| `…/manual`, `…/split` | `409`, même code, `details: { bankTransactionId, journalEntryIds }` |

`journalEntryIds` porte la liste **complète** du moment, celles déjà vues comprises. **Confirmer, c'est renvoyer la demande avec cette liste** dans `acknowledgedEntryIds`. Une écriture apparue depuis n'y est pas : Kesh redemande.

**Rang.** Juste après le refus « versement de prestataire », qui prime parce qu'il ne se confirme pas ; au `match` d'`accept_batch` (RC:3316), avant l'appel d'`accept_one`, donc avant les refus propres à chaque type ; pour `…/manual` et `…/split`, avant l'exercice. Le refus ne vaut que pour cette proposition : les autres sont traitées.

**Compte clos.** Les trois routes le refusent au pré-vol (RC:2955, 6756, 7241), donc avant cette garde : `BANK_ACCOUNT_CLOSED` ne change pas. Un compte clos entre le pré-vol et le verrou n'a pas de règle à part : la garde s'y applique, rien n'est écrit, et le renvoi rend `BANK_ACCOUNT_CLOSED`.

**D4 — L'écran.** Un refus ferme la fenêtre et relit la liste ; l'utilisateur reprend par la confirmation existante. Voir *Écran*. Aucun dialogue neuf, aucun état neuf.

### Variantes écartées

- **Garder la fenêtre ouverte, son bouton devenant *Continuer quand même*** : la saisie serait gardée, mais il faudrait un état de plus dans trois fenêtres et un second texte. Le croisement est rare ; ressaisir coûte moins.
- **Un booléen `confirm: true`** : il confirmerait aussi une écriture que personne n'a vue, soit le défaut lui-même.
- **Comparer des nombres, ou l'heure du chargement** : une écriture supprimée et une autre créée laissent le même nombre ; l'heure dépend des horloges et ne dit pas ce qui a été montré.
- **Rendre le champ obligatoire** (`400` s'il manque) : il casserait tous les clients, même quand rien ne ressemble à la transaction.
- **Un second dialogue de confirmation après le refus** : la ligne relue porte déjà l'avertissement, et *Accepter* ouvre déjà la confirmation.

## Inventaire clos des chemins

Établi depuis les écritures de `bank_transactions.matched_entry_id`, les appels de `with_account_lock*`, les routes de `crates/kesh-api/src/lib.rs` et les appels du frontend.

### Chemins qui créent une écriture depuis une transaction bancaire

| Chemin | Signal affiché | Revérifié | Verdict |
|---|---|---|---|
| `…/accept`, `invoice` (RC:3916), `supplier_invoice` (RC:4991), `split` (RC:5218), `rule` (RC:5813) | oui | non | **D3**, un seul site : `accept_batch` |
| `…/accept`, `invoice_group`, `supplier_invoice_group` (`reconciliation_group.rs:191,215`), `vat_liability` (`reconciliation_vat.rs:692`) | oui | non | **D3**, même site |
| `…/manual` (RC:6897) | oui | non | **D3** |
| `…/split` (RC:7392) | oui | non | **D3** |
| *Régler des factures…*, perte ou reste gardé dû : `settleWithLoss`, `settleKeepingRest` (GS:665,681) → règlement de la facture, puis `…/link`, **sans `…/accept`** | oui, à l'ouverture | non | **D5**, contrôle par l'écran |
| Perte d'une ligne de la liste (`settleLossesAfterBatch`, `proposal-gap.ts`) | oui | — | couvert : le paiement passe par `…/accept` ; le solde ne touche pas la banque |
| Revues PayPal, Stripe, Wise (`run_batch`, PA:1358) | non ; autre signal, `sameAmountReceived` | par identifiant, sous verrou (`rejudge_writing`, PA:1728) | **laissé** : voir ci-dessous |

**Les revues de prestataires restent telles quelles.** Leur règle « déjà comptabilisée » porte sur l'identifiant du paiement et se rejuge déjà sous le verrou. La pastille *Montant identique* est une information qui ne bloque rien, et le manuel le dit (R233, R240). Le module est réservé au contributeur ; l'y étendre serait une autre décision.

### Clé d'API et MCP

- **Clé d'API** : les mêmes routes, donc couvertes.
- **MCP** : aucun outil ne touche au rapprochement (`crates/kesh-api/src/mcp/outils/`). Aucun chemin.

### Ce qui ne part pas d'une transaction bancaire : laissé

- Écriture au journal, règlement sur la fiche, paiement d'une facture fournisseur, confirmation d'un lot de paiement, solde d'une facture : aucune transaction n'est en jeu. Leur écriture devient au contraire celle que le signal montre.
- Imports de relevés et relevés saisis : aucune écriture.
- `…/link`, `…/link-entry`, `…/reject` : aucune écriture. *Rejeter* garde sa confirmation d'écran, sans revérification : rien n'est compté deux fois, et le rejet s'annule.
- `…/cancel` : contre-passe, ne comptabilise pas.

**D5 — Perte et reste gardé dû.** `settleKeepingRest` relit déjà la facture avant de payer, et lit `getLinkCandidates` après. Il lira cette route **aussi avant** `settleInvoice`. Sa réponse gagne `similarEntryIds`, la liste de D1 pour cette transaction, rendue par la même fonction de RL. Elle vaut `[]` sur un compte de prestataire, où la route sort avant de lire la transaction (RC:8331). Pour un débit, elle est calculée comme pour un crédit : `candidates` y est vide, `similarEntryIds` ne l'est pas forcément.

- Un identifiant non vu : rien n'est payé, issue neuve `already-booked`, que la fenêtre traite comme le refus du serveur (*Écran*).
- Une lecture qui échoue : rien n'est payé non plus ; le refus net rend `payment-refused`, le reste `unconfirmed`, comme la relecture de la facture.
- `settleWithLoss` en hérite. Ce contrôle n'est pas sous verrou (*Angles morts*, 2).

⛔ Ne pas réunir à l'écran les deux listes de rattachement : elles sont plafonnées à 50 **par proximité de date**, non par identifiant. Au-delà de 50 écritures du même montant, elles nommeraient des écritures que la ligne ne porte pas, et le geste serait refusé à chaque nouvelle tentative.

Écarté : porter `acknowledgedEntryIds` sur la route de règlement des factures, qui ne connaît pas la transaction.

## Concurrence

La revérification se fait **dans la transaction, sous le verrou nommé du compte**, au même endroit que la garde de prestataire. Ce verrou est rendu après le commit (`with_account_lock_past_commit`).

- **Deux gestes sur le même compte** : en file ; le second voit l'écriture du premier.
- **Un rattachement en cours** : depuis #2369, il tient le verrou de tous les comptes de son écriture. S'il touche ce compte, il est en file aussi.
- **Lecture** : ordinaire, sans `FOR UPDATE`. Pour `…/accept`, une seule pour le lot, avant la boucle, sur les transactions déjà relues (`pending`). Elle suffit : une écriture née du lot est rapprochée d'une transaction de ce compte, donc ne ressemble plus à aucune autre (`LINKABLE_SETTLEMENTS`, `linkable_side`).
- **Rejeu après interblocage** : la lecture est dans la tentative, elle est refaite.
- **Coût** : deux lectures par lot, celles d'une page de propositions. Aucun verrou neuf, aucun ordre changé.

## Contrat de l'API

⚠️ **Rupture, sous `/api/v1/`, avec montée de `b`.** Les champs et le code sont des ajouts, mais un client qui ne lit pas `alreadyBooked` verra refuser des demandes acceptées jusqu'ici, chaque fois qu'une écriture ressemble à la transaction. Ce sera fréquent pour un montant récurrent, le signal ne regardant pas la date (#982).

Ce que ce client fait : montrer les écritures à l'utilisateur, puis **rattacher** (`…/link` ou `…/link-entry`), ou renvoyer la demande avec `details.journalEntryIds` dans `acknowledgedEntryIds`. ⛔ Le guide dit de ne pas renvoyer la liste d'office. Un client qui n'a jamais d'écriture semblable n'a rien à changer.

## Écran

`seenEntryIds(p)`, dans `already-booked.ts`, rend `journalEntryIds`, ou `[]` si `alreadyBooked` est `null` ou si la ligne est `isPostedByProvider` (elle n'entre pas dans la confirmation). ⚠️ Liste vide : le champ est **omis** du corps, qui reste celui d'aujourd'hui.

**La liste.** *Accepter* joint à chaque élément les identifiants de sa ligne, après la confirmation existante. `onAccept` (l. 921) relit déjà la liste après un lot. Une proposition refusée paraît dans *Échecs partiels*, et sa ligne revient avec l'avertissement. L'utilisateur la recoche ; *Accepter* ouvre la confirmation habituelle.

**Les fenêtres** *Écriture manuelle*, *Éclater*, *Régler des factures…* (`…/accept`, perte, reste gardé dû). Elles envoient les identifiants de la ligne qui les a ouvertes. Au refus, un seul geste pour toutes :

1. la fenêtre se ferme ; un toast d'erreur dit que rien n'a été enregistré, et pourquoi ;
2. la liste est relue : la ligne porte l'avertissement ;
3. l'utilisateur la rattache, ou rouvre la fenêtre **par la confirmation existante**.

L'étape 3 tient au code actuel : `requestManualMatch`, `requestSplit` et `requestGroup` (`ReconciliationProposals.svelte:676,681,706`) passent toutes par `guard` avec la ligne **relue** ; la confirmation ouvre la fenêtre sur cette même ligne (`runGesture`), et une relecture referme toute confirmation ouverte. Les identifiants envoyés ensuite sont donc ceux de la ligne confirmée.

*Régler des factures…* a déjà ce geste : `closeStale` (`GroupSettlementModal.svelte:589`). Le code entre dans `FERMER_SUR`, et `submitPayment` appelle `closeStale` pour l'issue `already-booked`, sans la poser dans `lossOutcome` : ni phrase d'issue, ni verrouillage, ni second toast. *Écriture manuelle* et *Éclater* reçoivent un `onStale`, traité comme `onGroupStale`. Le message est un toast : `load()` efface les erreurs de la page.

**Coût accepté** : la saisie est à refaire (contrepartie, lignes, factures choisies). Seulement quand une écriture semblable est apparue depuis la lecture de la liste ; une ligne déjà signalée et confirmée passe du premier coup.

**Texte**, une seule clé neuve, `reconciliation-failed-possibly-already-booked`, pour la liste, les trois fenêtres et le message du `409` (le serveur lit déjà des clés `reconciliation-…`, `kesh-api/src/errors.rs:8873`) :

| | |
|---|---|
| fr | Rien n’a été enregistré : une écriture qui ressemble à cette transaction existe déjà. Si c’est le même mouvement, rattachez la transaction à cette écriture (« Rattacher à une écriture existante »). Sinon, refaites le geste depuis sa ligne et confirmez. |
| de | Es wurde nichts gespeichert: Eine Buchung, die dieser Transaktion ähnelt, besteht bereits. Ist es dieselbe Bewegung, ordnen Sie die Transaktion dieser Buchung zu („Einer bestehenden Buchung zuordnen“). Andernfalls wiederholen Sie den Vorgang in ihrer Zeile und bestätigen Sie. |
| en | Nothing was saved: an entry similar to this transaction already exists. If it is the same movement, link the transaction to that entry ("Link to an existing entry"). Otherwise, repeat the action from its row and confirm. |
| it | Non è stato registrato nulla: esiste già una scrittura simile a questa transazione. Se è lo stesso movimento, colleghi la transazione a questa scrittura («Collega a una scrittura esistente»). Altrimenti ripeta l’operazione dalla sua riga e confermi. |

**Recette visuelle**, base de démonstration : la liste après un lot refusé (bilan et ligne signalée) ; la page après le refus de chacune des trois fenêtres (toast et ligne signalée) ; la confirmation.

## Critères d'acceptation

- **AC-1** — Propositions lues, puis écriture semblable passée au journal, puis `…/accept` sans `acknowledgedEntryIds` : `200`, la proposition dans `failed[]` avec le code et la liste ; aucune écriture de plus, transaction en attente. Vrai pour les **sept** types. Une autre proposition du même lot est acceptée.
- **AC-2** — Même suite avec `…/manual` et `…/split` : `409`, rien d'écrit.
- **AC-3** — La demande renvoyée avec `details.journalEntryIds` aboutit, par les trois routes.
- **AC-4** — Une **seconde** écriture semblable naît entre le refus et le renvoi : nouveau refus, liste des deux. Variante : la première est contre-passée entre-temps ; refus, liste de la seule seconde.
- **AC-5** — Un règlement client par virement, saisi sur la fiche, déclenche le même refus qu'une écriture. De même l'écriture d'un virement déjà rapprochée de l'autre côté.
- **AC-6** — `alreadyBooked.journalEntryIds` égale l'ensemble des écritures des deux listes de rattachement tant qu'il y en a moins de 50 ; au-delà, les 50 plus récentes. `similarEntryIds` de `…/link-candidates` rend la même liste pour la même transaction. Une 51ᵉ, née après la lecture, est refusée, puis la confirmation aboutit.
- **AC-7** — Le versement de prestataire déjà passé garde son code : d'abord **sans** `acknowledgedEntryIds`, puis avec le champ nommant son écriture.
- **AC-8** — Le geste attend le verrou du compte, que le test tient ; une écriture semblable est commitée entre-temps ; le verrou est rendu : refusé (`…/accept`, `…/manual` et `…/split`).
- **AC-9** — Sans écriture semblable, rien ne change, avec ou sans le champ. Un identifiant étranger est sans effet. Compte clos avec une écriture semblable : `BANK_ACCOUNT_CLOSED`, par les trois routes. Plus de 50 identifiants, ou un identifiant nul ou négatif : `400`.
- **AC-10** — Écran : la liste et les trois fenêtres suivent *Écran* : fenêtre fermée, toast, ligne relue et signalée ; rouverte par la confirmation, elle envoie les identifiants et aboutit. Sans écriture semblable, le corps ne contient pas le champ. Perte et reste gardé dû n'enregistrent **aucun paiement** avant la confirmation.
- **AC-11** — Guide de l'API et manuel à jour.

## Tests

**Rust**, `reconciliation_versement_deja_passe_e2e.rs` (montage : `monter`, `ecriture`, `transaction`, `manuel`, `eclater`, `accepter`, `regle_sur`, `ecritures`, `course`). Chaque test juge **d'abord les livres**, puis la réponse. Les groupes et la TVA ont leur montage dans `reconciliation_group_e2e.rs` et `reconciliation_vat_liability_e2e.rs`.

**Rouge attendu sans le correctif** : AC-1, AC-2, AC-4, AC-5, AC-8, une écriture de trop, `200` et la proposition dans `accepted[]` ; AC-6, champ absent. **AC-3, AC-7 et AC-9 (hors bornes) sont verts avant comme après** : ce sont des sondes.

**Tests existants que la garde fait rougir**, à corriger en envoyant le champ, jamais en retirant l'assertion :

- `ac6_sondes_positives` : cas (a) et (b), une écriture semblable existe ; il faut confirmer. Les cas (c), (d), (e) doivent rester verts sans rien changer ;
- `ac7_course_ecriture_manuelle` et `ac7_course_lot` : la sonde « sans rapprochement, la même séquence écrit » ;
- les scénarios du gate qui passent une seconde écriture exprès. Relever la liste au premier gate ; tout rouge **sans** écriture semblable est un défaut du correctif.

**Vitest** : `already-booked` (`seenEntryIds`), `proposal-gap` et `group-settlement` (l'ordre : la lecture avant le paiement ; issue `already-booked`), les trois fenêtres (fermeture, toast, `onStale`), `ReconciliationProposals` (corps envoyé, champ omis si vide ; réouverture par la confirmation, pour les trois). `failed-proposal-label.test.ts` compte les codes ; `i18n-keys.test.ts`, `sitesTotal` recompté.

**Playwright** :

- parcours neuf dans `reconciliation-already-booked.spec.ts` : page ouverte, écriture passée par l'API, *Accepter*, refus, ligne signalée, confirmation, succès ; puis le même départ par *Écriture manuelle* : fenêtre fermée, toast, ligne signalée, réouverture par la confirmation, saisie refaite, succès ;
- à relire parce qu'elles appellent les routes ou jugent leur corps : `reconciliation-group`, `reconciliation-already-booked-provider`, `reconciliation-already-booked-reject`, `reconciliation-list-readable`, `reconciliation-proposal-gap`, `reconciliation-manual-entry`, `reconciliation-cancel`, `reconciliation-vat-liability`, `vat-instalments`, `provider-same-amount`, et les montages par l'API d'`account-links`, `fiscal-year-closing-journey`, `project-reassignment`, `reports-entry-documents`, `supplier-invoice-draft-cycle`, `vat-mode-transition` ; `reconciliation-supplier` et `reconciliation-vat-rule` (elle juge le corps par `objectContaining`, qui tolère le champ). Acceptent par l'écran, sans citer la route : les specs de loyers et de priorité (`reconciliation-rent-*`, `-priority`, `-payer-name`, `-message-number`) et `bank-manual-statement`. ⚠️ Un montant employé par deux specs sur le même compte du grand livre peut désormais faire refuser la seconde : montant unique, ou champ envoyé. `reconciliation-group.spec.ts:175` et `reconciliation-proposal-gap.spec.ts:248` comparent le corps entier : elles rougissent si le champ part vide, ou si une autre spec a laissé une écriture du même montant.

| | Mutation | Rougit |
|---|---|---|
| M1 | retirer la garde d'`accept_batch` | AC-1 |
| M2 | retirer celle de `…/manual`, puis celle de `…/split` | AC-2, chacune |
| M3 | comparer des nombres au lieu des identifiants | AC-4, variante contre-passée |
| M4 | identifiants par ordre croissant | AC-6 : la 51ᵉ, neuve, passe sans être vue |
| M5 | garde placée avant le verrou | AC-8 |
| M6 | garde placée avant celle du prestataire | AC-7, demande sans le champ |
| M7 | oublier les règlements | AC-5 |
| M8 | dans GS, comparer après le paiement | AC-10 |
| M9 | au refus, ne pas relire la liste (`onStale` retiré) | AC-10 |

## Documentation

- **`docs/api-external.md`** :
  - *Déjà comptabilisée* (l. 2366) : `journalEntryIds` ; « le serveur n'en refuse rien » et « seule la confirmation de l'écran la garde » deviennent faux, les réécrire ; « Limites » : renvoyer aux angles morts ci-dessous ;
  - `…/accept` (l. 2209), `…/manual` (l. 2253), `…/split` (l. 2255) : `acknowledgedEntryIds`, le refus, son rang, ⚠️ changement de contrat *depuis la v0.34.0* ;
  - *Dépense déjà réglée par un autre chemin* (l. 2395) : « rien n'empêche » devient faux quand l'écriture est semblable ;
  - `…/link-candidates` (l. 2545) : `similarEntryIds`, champ additif, et ses deux cas (`[]` sur un compte de prestataire ; calculé pour un débit) ;
  - ordre des refus du règlement groupé **et** de l'acceptation `vat_liability` (l. 2309) ; index des codes.
- **Manuel**, `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`, § `sec:deja-comptabilisee`. Premier numéro libre : **R4744** (R4741 et R4742 sont pris par une autre branche) ; à recontrôler sur toutes les branches.
  - **R4744** : « Kesh revérifie au moment d'enregistrer. Si une écriture semblable est apparue depuis l'ouverture de la page, il n'enregistre rien pour cette ligne et le dit. Dans un lot, les autres lignes suivent leur cours. »
  - **R4745** : « La ligne revient avec l'avertissement. Rattachez-la, ou refaites le geste et confirmez. Une fenêtre ouverte se ferme~: votre saisie est à refaire. »
  - **R4746** : « Votre confirmation vaut pour les écritures que Kesh vous a signalées. S'il en apparaît une autre, il redemande. »
  - **R4747** : « \emph{Rejeter} n'est pas revérifié~: il ne passe aucune écriture. »
  - **R4748** : « Deux gestes enregistrés au même instant peuvent encore se croiser~: une écriture saisie au journal, ou un règlement saisi sur une fiche, pendant l'enregistrement, ou les deux côtés d'un virement traités par deux personnes. L'enregistrement dure un peu plus longtemps quand vous passez un écart en perte ou gardez un reste dû. »
  - R3568 à R3574 restent vrais ; relire R3571.
- **Commentaires devenus faux** : en-tête d'`already-booked.ts` (« n'est refusée par le serveur que dans un cas »), `AlreadyBooked` de `reconciliation.types.ts` (« rien n'y est refusé »), `AlreadyBooked` de RC et `AlreadyBookedCounts` de RL, ordre de validation de `post_manual` et `post_split`, en-tête de `settleWithLoss`.
- PDF non commités.

## Notes de version

⚠️ **Changement de contrat de l'API.** `POST /reconciliation/accept`, `/manual` et `/split` refusent d'écrire quand une écriture semblable existe et que la demande ne la nomme pas dans `acknowledgedEntryIds` (`RECONCILIATION_POSSIBLY_ALREADY_BOOKED`). Pour confirmer, renvoyez la liste `details.journalEntryIds`. `alreadyBooked` porte désormais `journalEntryIds`, et `…/link-candidates` `similarEntryIds`.

**Corrigé.** Kesh vérifiait qu'une transaction n'était pas déjà comptabilisée à l'ouverture de la page seulement. Une écriture passée entre-temps pouvait être comptée deux fois, sans avertissement. Kesh revérifie maintenant au moment d'enregistrer, et vous demande de confirmer. Si une fenêtre de saisie était ouverte, elle se ferme et la saisie est à refaire.

## Angles morts assumés

1. **Une écriture passée au journal, ou un règlement sur une fiche, entre la lecture et le commit de l'acceptation.** Ces gestes ne prennent pas le verrou du compte bancaire. Fenêtre : le temps de la requête, donc de tout le lot pour `…/accept`, la lecture étant unique et avant la boucle. Le résultat est celui de l'écriture saisie juste **après** l'acceptation, qu'aucune garde n'arrête.
2. **Perte et reste gardé dû** : contrôle et paiement sont deux requêtes. Même fenêtre, un peu plus longue.
3. **Les deux côtés d'un virement entre comptes ordinaires, traités au même instant** : chacun sous le verrou de son compte, aucun ne voit l'autre. Deux écritures naissent. Rare, mais les comptes sont faux : P1, **issue distincte, #2378**, hors de cette fiche. Le remède (prendre aussi le verrou des comptes bancaires de la contrepartie, comme #2369) change les verrous de trois chemins. #1869 demande autre chose : refuser au lieu de confirmer.
4. **Une écriture vue, puis modifiée** : même identifiant, la confirmation vaut toujours.
5. Tout ce que le signal ne voit pas : autre montant, autre compte du grand livre, compte clos. Inchangé.
6. **Versement de prestataire accepté pendant que *Régler des factures…* est ouverte** (perte ou reste gardé dû) : le toast invite à refaire le geste et à confirmer, alors que la ligne relue le désactive. Rien n'est écrit, et l'avertissement de la ligne explique.

## Tâches

- [x] **0.** Contrôler les lignes citées sur la branche d'intégration de la 0.34.0, et le premier numéro R libre.
- [x] **1.** Tests Rust d'AC-1, AC-2, AC-4, AC-5, AC-8, rouge constaté pour la raison attendue ; commit. Test de lecture des sept types (D2).
- [x] **2.** RL : identifiants, connexion ; AC-6 ; `similarEntryIds` ; égalité avec les listes de rattachement (test `s34_4_ac8_…` étendu).
- [x] **3.** API : D2, D3, variante de `DbError` (`kesh-db/src/errors.rs`, mapping de `kesh-api/src/errors.rs`, `match` exhaustif de `vat_recoding.rs`), message en quatre langues. Le code s'écrit `error_code: "…"`, forme que lit `failed-proposal-label.test.ts`. Mutations M1 à M7.
- [x] **4.** Tests existants touchés, un par un, motif au Dev Agent Record.
- [x] **5.** Frontend, tests d'abord : types, `seenEntryIds`, liste, trois fenêtres, D5, libellé ; M8, M9.
- [x] **6.** Playwright, captures.
- [x] **7.** Guide de l'API, manuel, commentaires. Greper « n'en refuse rien », « rien n'y est refusé », « seule la confirmation ».
- [ ] **8.** *(orchestrateur)* `kesh-db` touché : gate complet même en cours de boucle, et au dernier commit de code, avec l'E2E complet.

## Dev Agent Record

**Agent** : Opus 5.6, 2026-12-31. **Journaux** : `kesh-gate-logs/rel034/fix-2370/` ; captures : `kesh-gate-logs/rel034/fix-2370-captures/2370-*.png` (lot refusé, écriture manuelle, éclatement, règlement de facture par *Régler des factures…*, confirmation à la réouverture). La capture de l'éclatement est identique à celle de l'écriture manuelle, à l'octet près : mêmes données, fenêtre fermée, même toast, même ligne signalée.

### Rouges constatés

- Rust, avant le code : 15 tests joués, 11 rouges pour la raison attendue (une écriture de trop, champ absent), 4 verts (sondes). Lecture `serde(flatten)` prouvée d'abord sur les sept types.
- Vitest, avant le code, dossier `reconciliation` : 55 rouges sur 1292.

### Un défaut du correctif, trouvé par les binaires de l'inventaire

La lecture des règlements joignait `contacts`, dont seul le dialogue se sert pour montrer un nom. Faite désormais dans la transaction du geste, elle attendait une table de plus : quatre tests de course, qui tiennent un verrou sur `contacts`, rougissaient sans aucune écriture semblable. La jointure a quitté le texte partagé ; `candidates_sql` lit le nom par une sous-requête. `invoices.contact_id` est obligatoire et sous clé étrangère : aucun règlement n'était écarté par la jointure.

### Tests existants touchés (tâche 4), une écriture semblable existe dans chacun

| Test | Écriture semblable | Correction |
|---|---|---|
| `ac6_sondes_positives`, `ac7_course_ecriture_manuelle`, `ac7_course_lot` (versement déjà passé) | l'écriture que le test a saisie | prévus par la fiche ; le champ est envoyé |
| `gestes_de_rapprochement_e2e` : `autres_factures_du_montant_d_un_lot_en_cours`, `lot_jamais_depose_a_la_banque`, `lot_confirme_debite_en_une_ligne_n_aboutit_pas`, `lot_confirme_debite_en_une_ligne_un_paiement_refuse`, `factures_reglees_une_a_une_seconde_annulation_refusee` | un paiement du même montant, déjà enregistré | confirmation explicite dans ces cinq tests (`accepter_en_confirmant` : refus exigé, liste comparée à celle de la ligne, puis renvoi) ; `accepter` reste strict |
| `reconciliation_e2e` : `accept_refuses_per_proposal_a_bank_ledger_that_is_the_receivable`, `each_supplier_refusal_lands_in_failed` | l'écriture de vente ou d'achat, le compte de la banque étant le compte de créance ou de dette | l'écriture est nommée ; le refus jugé reste celui du compte |
| `reconciliation_e2e` : `la_facture_designee_ecarte_la_regle_dans_tous_ses_etats` | le règlement de la facture payée | le règlement est nommé, pour cette facture seule |

Aucune assertion retirée.

### Inventaire (grep de `/accept`, `/manual`, `/split`, `link-candidates`)

41 binaires (grep large, montages compris) : `admin_full_import_e2e`, `bank_accounts_closed_e2e`, `bank_accounts_e2e`, `bank_statements_manual_e2e`, `contrepartie_tva_e2e`, `database_error_garde`, `dates_bornes_e2e`, `difference_rounding_threshold_setting_e2e`, `dunning_reminders_e2e`, `gestes_de_rapprochement_e2e`, `invoice_echeancier_e2e`, `invoice_send_email_e2e`, `jour_suisse_nuit_e2e`, `lignes_non_servies_e2e`, `payment_batches_telechargement_e2e`, `paypal_import_e2e`, `paypal_reconciliation_e2e`, `project_reassignment_e2e`, `reconciliation_carte_credit_e2e`, `reconciliation_compte_prestataire_e2e`, `reconciliation_e2e`, `reconciliation_group_e2e`, `reconciliation_link_e2e`, `reconciliation_link_entry_e2e`, `reconciliation_manual_e2e`, `reconciliation_rules_e2e`, `reconciliation_split_e2e`, `reconciliation_vat_liability_e2e`, `reconciliation_versement_deja_passe_e2e`, `rejeu_interblocage_e2e`, `stripe_import_e2e`, `stripe_reconciliation_e2e`, `supplier_invoice_draft_e2e`, `supplier_invoice_vat_codes_e2e`, `textes_coherents`, `vat_instalments_e2e`, `vat_mode_transitions_e2e`, `vat_transfert_client_e2e`, `vat_transfert_fournisseur_e2e`, `wise_import_e2e`, `wise_reconciliation_e2e`. Plus trois gardes : `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry` (`textes_coherents` est dans la liste).

### Mutations

Chacune restaurée par `git checkout --` puis `touch`. Rust : quatre binaires, 160 tests (versement déjà passé, groupe, `vat_liability`, `link_entry`). Vitest : dossier `reconciliation`, 1292 tests.

| | Rouges | Dont |
|---|---|---|
| M1 | 9 | `p2370_ac1_…` (lot, quatre types de facture, TVA) |
| M2 `/manual` | 7 | `p2370_ac1_a_ac4_…`, `p2370_ac8_…` |
| M2 `/split` | 4 | `p2370_ac1_a_ac4_…`, `p2370_ac8_…` |
| M3 | 3 | `p2370_ac4_une_autre_ecriture_au_meme_nombre` |
| M4 | 4 | `p2370_ac6_les_cinquante_plus_recentes` |
| M5 (sur `/manual` seule) | 6 | `p2370_ac8_…` |
| M6 (sur `/accept` seule) | 5 | `p2370_ac7_le_versement_de_prestataire_prime` |
| M7 | 2 | `p2370_ac5_un_reglement_de_fiche`, `s34_4_ac8_…` |
| M8 | 23 | écriture semblable apparue, perte et reste gardé dû |
| M9 | 1, 1, 10 | écriture manuelle ; éclatement ; règlement groupé |

### Gates joués

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` : verts.
- `kesh-api` : `--lib`, les 41 binaires et les trois gardes, 3181 tests, tous verts (10 ignorés).
- `kesh-db --lib` : 655 sur 655, sur une base neuve à moi. Un premier passage sur la base partagée `kesh` a donné 73 rouges (`products`, `invoices`) : cette base est à 118 migrations sur 124 (`Unknown column 'lease_id'`, `product_prices` absente). **À remettre à niveau avant le gate complet.**
- Frontend : `check` 0 erreur (32 avertissements), `lint-i18n-ownership`, `test:unit` 13964 sur 13964 (733 fichiers), `build` : verts.
- Playwright, base jetable : 180 sur 180 (toutes les specs `reconciliation*` et les autres specs de la fiche) ; quatre parcours neufs compris.

### Écarts à la fiche

- Playwright : deux parcours de plus que demandé, *Éclater* et *Régler des factures…* avec reste gardé dû (D5). Chaque test repart d'une société neuve : ni montant unique, ni nettoyage nécessaires.
- `group-settlement.test.ts` a été adapté par un script et non par l'outil d'édition ; diff relu en entier.
- Tâche 8 : gate complet et E2E complet **non joués** ici ; l'orchestrateur les lance.

### Axes non exercés

Les angles morts 1 à 6 : aucun test. M5 sur `/split` et le lot, M6 sur `/manual` et `/split`. Captures en français seulement. PDF non reconstruits.

## Change Log

- 2026-12-31 — Fiche rédigée (Opus 5.6), sur la décision de Guy du 2026-12-30. Aucun test joué.
- 2026-12-31 — **Validation, passe 1, Sonnet, 0/0/2/9**, remédiée (Opus 5.6). M-1 et L-2 : variante simple, la fenêtre se ferme et la liste se relit ; un seul texte. M-2 : AC-7 d'abord sans le champ. L-1 : avec la variante simple, l'écart de plafond devenait un refus sans fin ; supprimé par `similarEntryIds` au lieu d'être écrit en angle mort. L-3, L-5, L-6, L-7, L-9 corrigés. L-4 : prémisse en partie fausse, un compte clos est déjà refusé au pré-vol ; règle écrite, sonde ajoutée. L-8 : issue distincte (#2378).
- 2026-12-31 — **Validation, passe 2, Opus 5.6, 0/0/0/7** : aucun finding au-dessus de LOW, **validation terminée** (passe 1 Sonnet 0/0/2/9 → passe 2 Opus 0/0/0/7). Les sept LOW, tous de texte, corrigés à l'étape 0 du développement : L-1 (règle du compte clos sous verrou supprimée, elle aurait affaibli la garde), L-2 (`similarEntryIds` vide), L-3 (variante d'AC-4, que tue M3), L-4 (`…/split` à AC-8), L-5 (specs), L-6 (durée de la fenêtre), L-7 (#2378).
- 2026-12-31 — **Développement terminé (Opus 5.6), `review`.** Tâches 0 à 7 faites ; la tâche 8 (gate complet, E2E complet) revient à l'orchestrateur. Un défaut du correctif trouvé et corrigé en cours de route : la revérification lisait `contacts` dans la transaction du geste. Chiffres et tests touchés : Dev Agent Record.
- 2026-12-31 — **Revue de code, passe 1, Sonnet, 0/0/0/5.** Les cinq LOW corrigés en un lot (Opus 5.6), sans code de production : L-1 (R4748), L-2 (demi-phrase non prouvée retirée), L-3 (confirmation explicite dans les tests qui en ont besoin ; aides strictes, contrôlées d'abord sans confirmation : les cinq tests attendus, et eux seuls, rougissent dans `gestes_de_rapprochement_e2e`), L-4 (capture de la confirmation), L-5 (angle mort 6). Joués : fmt, clippy `kesh-api`, trois binaires touchés et `textes_coherents` (447 verts, 1 ignoré), `reconciliation-already-booked` (4 sur 4).
- 2026-12-31 — **Revue de code, passe 2, ciblée (Haiku), 0/0/0/1, revue terminée** : la phrase du guide de l'API nomme aussi le règlement saisi sur une fiche (texte, vérifié par `grep`). Au-dessus de LOW : 0, 0. Gate complet et E2E complet sur la ligne réunie des loyers.
