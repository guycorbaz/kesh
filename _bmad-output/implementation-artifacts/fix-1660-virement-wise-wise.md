# Correctif #1660 : un virement entre deux comptes Wise n'est écrit qu'une fois

Status: review

*Fiche rédigée le 2026-11-30, branche `fix/1660-virement-wise-wise`, partie de `origin/main` à `6510735c1` (v0.21.0).
Correctif non urgent du moteur commun des prestataires et de la revue Wise, **sans migration**. Relevé par la revue
d'intégration de la PR de l'Epic 39 (L1), issue #1660 (bug, P3).*

## Intention

Deux comptes Wise tenus dans Kesh (deux profils, chacun un compte Wise de Kesh) et un virement de l'un vers l'autre :
le virement figure dans les **deux** relevés, au débit du premier, au crédit du second. Le premier côté accepté par sa
règle écrit l'écriture du virement, dont le libellé nomme l'envoi (`Wise <compte> · TRANSFER · TRANSFER-<id>`,
`wise::entry_label`), rapprochée de l'envoi. Le second côté doit se **rattacher** à cette écriture (l'autre côté déjà
passé, 39-11c AC-4 : `find_matched_elsewhere`, le mécanisme du second côté d'un virement des Stories 34-4 et 34-11b),
jamais s'écrire une seconde fois.

**Prémisse vérifiée au code** (`6510735c1`), et reproduite par le test : quand la réception porte un **autre**
identifiant Wise que l'envoi, l'écriture cite un identifiant du même genre (`TRANSFER`) que la clé de la réception,
sans être la sienne :

- la revue Wise écarte la candidate, `names_another` (`routes/wise.rs`, étape 2 de `build_wise_review`) — la garde
  de la revue P1 de la PR 39 (L1), qui ne distingue pas « une autre transaction de ce solde » du « nom de l'autre
  côté » ;
- la décision « déjà comptabilisée » ne la retient pas non plus : `first_naming_entry` ne la trouve ni par le nom
  (`entry_names`) ni au repli prudent (`unnamed_and_free`, qui exige qu'aucun identifiant du genre ne soit cité) ;
- la revue propose donc la **règle** de la réception, et son acceptation écrit une seconde écriture
  (`rejudge_writing` ne la refuse pas) : le virement est compté deux fois.

Sous le **même** identifiant des deux côtés, l'écriture nomme la réception et tout est déjà juste (test de garde).

## Décision

1. **Le nom de l'autre côté n'est pas celui d'une autre transaction** (`provider_review::ids_on_side`, pur) : pour une
   transaction d'un genre admis au rattachement de l'autre côté déjà passé (`ProviderSpec::linkable` : le virement et
   le versement Stripe de Wise ; aucun genre pour PayPal et Stripe), un identifiant cité est retiré s'il est la clé
   (`match_key`) d'une transaction **rapprochée de l'écriture depuis un autre compte bancaire**, qu'**aucune**
   transaction du compte de `t` ne porte (`own_keys`), et qu'il n'est pas la clé de `t`. `names_another` et
   `unnamed_and_free` comptent ces identifiants ; `entry_names` est inchangé. Une conversion (genre non admis au
   rattachement) se nomme toujours par sa paire, jamais par une transaction rapprochée.
2. **`own_keys`** (`provider_accept::own_keys`, lecture `provider_review::transactions_by_keys`) : celles des clés des
   transactions rapprochées depuis un autre compte que porte une transaction du compte de `t`. Sous le même
   identifiant des deux côtés, l'écriture nomme la réception du compte, et une seconde réception de même montant
   reste à sa règle, comme avant. Sans lecture pour un genre non admis au rattachement.
3. **Les quatre sites** de la règle la lisent avec les mêmes données : la revue commune
   (`already_posted_in_review`), le rejugement des genres qui écrivent (`rejudge_writing`), le rattachement
   (`accept_link_entry`) et les candidates de l'autre côté de la revue Wise (`build_wise_review`). Réutilisation, pas
   de mécanisme neuf : l'autre côté reste `find_matched_elsewhere`.
4. **Proposer, jamais créer** : la réception reçoit une proposition `link_entry`, que l'utilisateur accepte. Sous deux
   identifiants, l'écriture ne dit pas laquelle de deux réceptions du même montant, dans la fenêtre de cinq jours, est
   l'autre côté : chacune reçoit la proposition (la règle de chacune est refusée, au repli prudent) ; la première
   acceptée prend la place, l'autre est alors périmée et revient à sa règle — comme deux crédits de même montant pour
   le signal de la 34-4.

## Critères

- AC-1 : sous deux identifiants, la revue du second compte propose de rattacher la réception à l'écriture de
  l'envoi ; l'ancienne règle est refusée `PROVIDER_TRANSACTION_ALREADY_POSTED` sans rien écrire ; le rattachement
  passe sans nouvelle écriture, 300 CHF au compte du solde, non 600 (`s1660_virement_wise_wise_autre_identifiant`).
- AC-2 : sous le même identifiant, même parcours, et une seconde réception de même montant reste à sa règle
  (`s1660_virement_wise_wise_meme_identifiant`, garde de non-régression).
- AC-3 : une fois l'écriture rapprochée des deux côtés, la seconde réception s'écrit par sa règle (sonde positive des
  deux tests).
- AC-4 : les gardes existantes tiennent (virement détaché côté Wise, rattachement forgé vers l'écriture d'un autre
  virement, conversion étrangère de même montant) ; tests unitaires de `ids_on_side`
  (`s1660_le_nom_de_l_autre_cote_n_est_pas_celui_d_un_autre_virement`).

## Change Log

- 2026-11-30 — Test d'intégration écrit d'abord, rouge avant le correctif (`s1660_virement_wise_wise_autre_identifiant` :
  la revue proposait `rule` au lieu de `link_entry`) ; `s1660_virement_wise_wise_meme_identifiant` vert avant et
  après. Correctif, tests unitaires, manuel utilisateur (§ Comptes Wise, « Écrite une seule fois »).
- 2026-11-30 — Mutations (`kesh-gate-logs/s1660/mut/`, copie non mutée verte, 125 tests ciblés) : sept appliquées
  seule à seule, **sept tuées** par une assertion d'un test nommé — filtre retiré (M1), `own_keys` ignorées (M2), même
  compte admis (M3), tout genre admis (M4, tuée aussi par `conversion_nommee_par_sa_paire_rapprochee`), `own_keys`
  toujours vide (M5), revue sans les liens des candidates (M6), rattachement sans les liens de l'écriture visée (M7).

- 2026-11-30 — Gate `scripts/test-fast.sh --ci` au commit `134603da7` : 7120 tests passés, 19 ignorés.
- 2026-11-30 — Revue de code P1 (Opus, contexte frais, lecture seule) : 2 MEDIUM, 3 LOW.
  - M-1 (régression du correctif) : `own_keys` ne cherchait la clé que sur le compte de `t` ; deux comptes Wise sur le
    même compte du plan faisaient passer une réception jamais écrite pour « déjà comptabilisée ». Corrigé : la clé se
    cherche sur tous les comptes bancaires liés au compte du plan de `t` (`transactions_by_keys` prend une liste de
    comptes) ; test `s1660_deux_comptes_wise_sur_le_meme_compte_du_plan`.
  - M-2 : le site `already_posted_in_review` n'était exercé par aucun test. Test
    `s1660_reception_hors_de_la_fenetre_deja_comptabilisee` (réception sept jours après l'envoi : à examiner sous
    `already_posted`, règle refusée, rattachement par la réconciliation).
  - L-1 (manuel) : la phrase couvre l'ordre inverse et le cas hors des cinq jours. L-2 (une lecture par
    transaction) : `own_keys` lue une fois par compte bancaire dans la revue commune. L-3 (`reference` lue en plus
    de `transaction_id`) : gardé, et documenté — la requête sert le paramétrage commun (clé Stripe :
    `reference`), Rust relit par `match_key`.
  - Mutations rejouées (`mut/resultat-p1.txt`, 127 tests ciblés) : neuf, **neuf tuées** — les sept premières, plus M8
    (revue commune sans les liens des écritures) et M9 (compte de `t` seul, sans les comptes de son compte du plan).

- 2026-11-30 — Revue de code P2, ciblée sur la remédiation `1c8e61010` (Sonnet, contexte frais, lecture seule) :
  **0 au-dessus de LOW**, 3 LOW laissés (aucun ne décrit un comportement faux) — le découpage de `own_keys` dépasse
  la borne de liaisons du dépôt au-delà de 500 comptes bancaires sur un même compte du plan (inatteignable, sous la
  limite de MariaDB) ; aucune mutation ne vise l'union des liens par compte dans la revue commune ; `receptions` fixe
  heure et montant. Boucle close : P1 2 MEDIUM, 3 LOW → P2 0 au-dessus de LOW.

## Notes de version

- **Fixed** — Comptes Wise : un virement entre deux de vos comptes Wise, présent dans les deux relevés, ne s'écrit plus
  deux fois quand Wise donne à la réception un autre identifiant qu'à l'envoi ; la revue de l'autre compte propose de
  rattacher la réception à l'écriture de l'envoi, et sa règle est refusée sans rien écrire (#1660).
