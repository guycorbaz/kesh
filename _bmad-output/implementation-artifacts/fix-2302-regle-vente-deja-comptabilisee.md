# Correctif : une règle ne compte plus deux fois une transaction de prestataire déjà passée au journal (#2302)

Status: done (close le 2026-12-27)

*Fiche rédigée le 2026-12-27, branche `story/fix-2302-regle-vente-deja-comptabilisee`, partie de `main` à `d739ad788`. Issue #2302 (P1, `bug`), milestone v0.30.0 (décision du Project Lead du 2026-12-27 : la release la plus proche, d'abord numérotée v0.29.1). Sans migration, sans code de TVA, sans composant d'écran neuf. Quatre passes de validation (Change Log) ; ce qui suit a été établi par lecture, avant le code.*

Abréviations : **PR** = `crates/kesh-reconciliation/src/provider_review.rs` ; **PA** = `crates/kesh-api/src/routes/provider_accept.rs` ; **RL** = `crates/kesh-db/src/repositories/reconciliation_link.rs` ; **W** = `crates/kesh-api/src/routes/wise.rs`.

## Intention

Une vente est au journal (débit du compte PayPal, crédit d'un produit), avec `TXN <id>` au libellé. Le paiement arrive sous un type que Kesh ne tient pas pour un encaissement (`General Payment`), et une règle le reconnaît. Kesh propose une seconde écriture sans rien dire, et l'accepte. Le produit est compté deux fois, avec la TVA due si le compte porte un code.

Après le correctif, la ligne va *À examiner*, « Déjà comptabilisée », avec le lien vers l'écriture ; l'utilisateur la rattache. L'acceptation de l'ancienne proposition est refusée, sans rien écrire. Il en va de même de tout ce que Kesh écrit pour un prestataire : achats, retraits, conversions, frais (ceux de PayPal compris) et versements.

## Constat (lu au code)

1. `General Payment` n'est dans aucune liste de types : `classify` rend `Other` (`crates/kesh-reconciliation/src/paypal.rs:28-82`).
2. Les ventes de l'exercice sont lues (PR:721), mais la branche `Other` n'appelle que `matching_rule` (PR:798). La proposition part avec `entry: None`.
3. La seule garde est `already_posted` (PR:757). Sa présélection exige une écriture **rapprochée d'une transaction d'un autre compte bancaire** : `posted_elsewhere_side` (RL:876), lu par `page_entry_rows` (colonne `posted`) puis filtré par `r.posted` dans `posted_elsewhere_for_page` (RL:1614). Une vente rapprochée de rien n'y entre pas, quel que soit son libellé.
4. L'acceptation a le même trou : `rejudge_writing` (PA:1490) lit `find_posted_elsewhere` (RL:1156), même condition.
5. Aucun écart ne le révèle : la clé de toute transaction, quel que soit son genre, retire la vente de « Vente sans encaissement » (PR:822).
6. C'était un angle mort **assumé** (`fix-prestataires-ecriture-unique.md`, Décision 5) : étendre la garde aux écritures non rattachées aurait retenu « toute transaction dont un mouvement de même montant traîne ». L'argument ne vaut que **sans** la condition du nom. Avec elle, un mouvement du même montant ne retient rien. Cette fiche remplace ce point 5.
7. **Frais PayPal** : même trou, avec une cause de plus. Leur clé est `<id>:FEE` (`paypal.rs`, `match_key`), alors que leur écriture, celle de Kesh comprise, porte `TXN <id>` (`entry_label`, `paypal_id`). `txn_ids_in` ne rend jamais `:FEE` : aucune écriture ne les nomme (PR:998-1000 le dit). Une écriture « Frais · TXN <id> » passée à la main est donc réécrite, et la charge comptée deux fois.
8. La réconciliation bancaire générique n'est pas une autre porte : elle refuse un compte de prestataire (`routes/reconciliation.rs:1341`, `2265`, `5918`, `6403`).

## Décision

### D1 — Le critère

Une transaction en attente `t` est aussi déjà comptabilisée quand une écriture remplit **toutes** ces conditions :

| Condition | Source |
|---|---|
| même société, même compte du plan que le solde (lien actuel) | `page_entry_rows` |
| mouvement égal au montant, **signe compris**, dans la devise du compte | `m.movement IN (…)`, `entry_movements` ; devise : `transaction_can_be_linked_to_entry` |
| ni contre-passée, ni contre-passation, ni règlement client par virement sur ce compte | `ENTRY_NOT_REVERSED_NOR_SETTLEMENT` |
| **aucune transaction du compte bancaire de `t`** ne lui est rapprochée | colonne neuve `own_linked` : `EXISTS (… bt.matched_entry_id = e.id AND bt.bank_account_id = ?)` |
| elle n'est pas rapprochée de l'autre côté de `t` | colonne `posted`, déjà lue : ces écritures restent jugées par la règle existante. Utile aux seuls frais PayPal : la règle existante ne les nomme jamais, et l'écriture d'un retrait détaché ne doit pas retenir ses frais |
| son libellé **nomme** `t` | `ProviderSpec::extract_ids` contient le **nom** de `t` (`name_key`, ci-dessous) |

**Le nom.** `ProviderSpec` reçoit un champ `name_key: fn(&BankTransaction) -> Option<&str>` : l'identifiant que porte l'écriture d'une transaction. Wise et Stripe : `match_key`. PayPal : `transaction_id` sans `:FEE`. Il ne sert **qu'au rang 2** de D2. `entry_names`, le rang 1, `own_keys` et les écarts gardent `match_key` : le test `libelle_paypal_nomme_la_seule_transaction_ecrite` reste vrai. `paypal_id` s'écrit sur `name_key`, pour n'avoir qu'une règle.

**Pourquoi « du compte bancaire de `t` ».** L'écriture retenue porte, sur le compte du plan de `t`, exactement le mouvement de `t`, et la nomme. Si seule une transaction d'un **autre** compte bancaire lui est rapprochée, le côté de `t` est encore à rattacher. Les cas :

| Cas | Verdict pour `t` | Geste de l'utilisateur |
|---|---|---|
| Écriture à la main, rapprochée de rien | retenue | rattacher |
| Virement interne, l'autre côté rapproché | règle existante (`posted`) | rattacher, inchangé |
| Virement interne, l'autre côté pas encore rapproché | retenue | rattacher ; puis l'autre côté, inchangé |
| Conversion en une écriture, une moitié rapprochée | règle existante | rattacher, inchangé |
| Conversion en deux écritures | chacune est rapprochée de sa moitié : libre pour personne | annuler une moitié contre-passe son écriture |
| Paiement Wise par carte converti, une seule écriture à la main pour CHF et USD, la ligne USD déjà rattachée | ligne CHF retenue | rattachement refusé (même sens, `linkable_side`) : annuler le rapprochement de la ligne USD, qui contre-passe l'écriture, puis accepter le paiement entier |
| Reprise d'une part seule (amendement A-3) : l'écriture de la part USD n'a pas de mouvement sur le compte CHF | proposée | accepter, inchangé |
| Deux comptes bancaires sur un même compte du plan, transactions différentes | proposée (autre nom) | accepter |
| Les mêmes, la même transaction importée deux fois | retenue | la seconde ligne n'est pas à écrire : elle reste *À examiner* |
| Écriture des frais, rapprochée des frais du même compte | paiement proposé | accepter |
| Vente de X rattachée **par erreur** à Y, du même compte | **X proposée : double** | voir *Angles morts* |

Un seul geste juste est refusé, sans effet sur les comptes : le retrait passé en une écriture dont la banque a déduit des frais, déjà rapprochée d'elle (*Angles morts*, R055g). Ailleurs, une écriture rapprochée ailleurs qui porte le mouvement de `t` et la nomme **est** celle de `t`, ou celle de la même transaction importée deux fois.

Le reste, inchangé :

- **Sans nom, rien.** Le repli prudent (`unnamed_and_free`, PR:1044) reste réservé aux écritures rapprochées de l'autre côté. Ailleurs, il bloquerait toute ligne du même montant.
- **Date** : aucune borne. Une vente de décembre encaissée en janvier est vue.
- **Brouillon** : sans objet, une écriture du journal n'a pas d'état de brouillon.
- **Contre-passée** : exclue. La transaction redevient proposable.
- **Règlement fournisseur passé depuis la fiche** : **non vu**. Son libellé est fixe, « Règlement fournisseur <n°> - <contact> » (`supplier_invoices.rs:3283`), et l'écriture, possédée par la facture, ne se modifie pas. La mise en garde du manuel reste (R069) ; angle mort déclaré.

### D1 bis — Le paiement et ses frais ne se bloquent pas

L'écriture du paiement et celle de ses frais portent le même `TXN`. Ce qui les sépare : le mouvement, **signe compris**, puis le rattachement. Soit `P` le paiement (montant A), `F` ses frais (montant B), `EP` et `EF` leurs écritures.

| Situation | Paiement | Frais |
|---|---|---|
| **Vente** : A > 0, B < 0, `EP` seule | `EP` (*Déjà comptabilisée*) | proposés : le mouvement de `EP` est A, jamais B |
| Vente, `EF` seule | proposé, ou « encaissement sans vente » | `EF` |
| Vente, `EP` et `EF` | `EP` | `EF` |
| Vente et frais **de même valeur** (5.00 et −5.00) | comme ci-dessus : le signe les sépare | de même |
| Remboursement : A < 0, frais rendus B > 0 | comme une vente, signes inversés | de même |
| Paiement **sortant** et frais de même montant et de même signe (−50 et −50), `EP` seule, non rattachée | retenu par `EP` | retenus par `EP` **jusqu'au rattachement** du paiement ; puis `EP` est rapprochée de ce compte (`own_linked`) et les frais se proposent |
| Les mêmes, `EF` seule | retenu par `EF` jusqu'au rattachement des frais, puis proposé | `EF` |
| Les mêmes, `EP` rapprochée de la banque seulement (retrait détaché) | `EP`, règle existante | proposés : `posted` sort `EP` du rang 2 |

Une vente et ses frais ne se confondent donc **jamais**, même à valeur égale. Le seul recouvrement est un paiement sortant dont les frais ont exactement le même montant : il retient un instant de trop, n'écrit rien deux fois, et se lève par le geste que Kesh demande.

### D2 — Plusieurs candidates : l'ordre

1. une écriture rapprochée de l'autre côté qui nomme la transaction (inchangé) ;
2. une écriture **libre** qui la nomme, au sens de D1 (**neuf**) ;
3. le repli prudent (inchangé).

Dans chaque rang : la plus proche par date, puis la plus ancienne. ⚠️ La date est celle de **RL**, `repositories::reconciliation::payment_date` (`COALESCE(value_date, booking_date)`), et non la fonction du même nom de PR (`booking_date` seule) : pour Stripe elles diffèrent. Le rang 2 passe avant le 3 : un nom vaut mieux qu'une supposition. Une seule écriture est nommée dans `details.journalEntryId` ; la fenêtre de rattachement montre les autres.

### D3 — Une seule décision

La revue et l'acceptation ont aujourd'hui chacune leur assemblage (présélection, liens, `own_keys`, `first_naming_entry`) : PA:373, PA:1490, et une troisième fois dans `accept_link_entry` (PA:2163). On n'en garde qu'un.

- `already_posted_in_review` devient **la** fonction, renommée `already_posted_entries(tx, company_id, spec, balances, transactions) -> Result<HashMap<i64, i64>, DbError>`. La revue lui passe sa page, `rejudge_writing` sa seule transaction, `accept_link_entry` de même pour sa variable `named`. Prévoir un paramètre de comptes que la revue (`&[ProviderBalance]`) et l'acceptation (`ctx.balances`, une table) savent fournir sans copie inutile.
- `accept_link_entry` **doit** suivre : sinon la revue Wise dirait « déjà comptabilisée par V » et l'acceptation d'un rattachement forgé vers une autre écriture passerait. Son contrôle `names_another` sur la cible reste tel quel.
- L'acceptation garde ses verrous : même transaction, même verrou nommé du compte (`accept_once`, PA). Aucun verrou neuf.
- `find_posted_elsewhere`, `EntrySqlMode::PostedElsewhere` et son test de texte n'ont alors plus d'appelant de production : à retirer. L'égalité que garde `s34_4_ac8_la_lecture_par_page_egale_les_fonctions_du_dialogue` (`reconciliation_link_entry_e2e.rs`, vers 2620) devient une liste attendue écrite dans le test, relevée **avant** le retrait.

### D4 — Aucune lecture de plus, et pas de produit cartésien

- `page_entry_rows` rend déjà ces écritures, avec libellé, date et mouvement ; `posted_elsewhere_for_page` les jette. On y ajoute la colonne `own_linked` (une liaison de plus, le compte bancaire de la page ; `linked` reste, pour les décomptes). La fonction rend en plus les écritures **libres** (`!own_linked && !posted`), **une fois par compte et non par transaction** : par exemple `{ elsewhere: HashMap<i64, Vec<PostedEntry>>, free: Vec<FreeEntry { journal_entry_id, entry_date, movement, description }> }`. Zéro requête ajoutée.
- ⛔ Ne pas ranger les écritures libres par transaction : 600 paiements et 600 ventes du même montant donneraient 360 000 libellés copiés puis relus (`cout_de_la_revue_600_transactions_600_ecritures`, borne de 10 s).
- Un index pur dans PR associe chaque identifiant extrait à ses écritures, extraction faite **une fois par écriture**. Pour chaque transaction : `name_key`, recherche dans l'index, filtre sur le mouvement, puis l'ordre de D2.
- `first_naming_entry` reçoit en plus le résultat du rang 2 (`free_named: Option<i64>`), placé entre ses deux passes ; les appels des tests existants passent `None`.
- Les écritures libres n'entrent ni dans `linked_to_entries` ni dans `own_keys` : le rang 2 ne lit que leur libellé.
- **À l'acceptation**, chaque proposition lit les écritures libres de son seul montant, sous le verrou du compte. `find_posted_elsewhere` calculait déjà les mêmes mouvements, mais filtrait en SQL. Le surcoût (libellés transférés, identifiants extraits) se **mesure** (AC-14) ; au-delà du double de la durée d'avant, filtrer `posted OR NOT own_linked` en SQL dans la lecture de l'acceptation, par `HAVING` ou par `posted_elsewhere_side("?")` : MariaDB refuse `m.movement` dans cet `EXISTS` en `WHERE` (doc de RL:868).

### D5 — Les genres

La garde s'applique où elle s'applique déjà (`writes`, PR:862) ; aucune liste ne change.

| Genre | Effet |
|---|---|
| Règle (`Other`), PayPal et Wise | cas de l'issue ; achat comme encaissement |
| Encaissement PayPal, charge Stripe | **inchangé** : `admits_link` les exclut, `decide_receipt` propose toujours `link_entry` ou l'écart |
| Retrait | un retrait passé à la main avec son `TXN` n'est plus réécrit |
| Conversion | les moitiés que le libellé nomme. PayPal : si une seule est nommée, l'autre sort « sans sa paire », dont la consigne actuelle est de la passer à la main : ce serait un double. Le manuel dit de rattacher d'abord la moitié nommée, puis de recharger : l'autre est alors reconnue par sa paire (règle existante, R047). Wise : même identifiant, les deux sont reconnues |
| Frais Wise (`FEE-…`) | vus : l'identifiant entier se lit au libellé |
| Frais PayPal (`<id>:FEE`) | vus par `TXN <id>` et leur mouvement (`name_key`, D1 bis) |
| Versement Stripe | couvert par le moteur commun (`crates/kesh-api/src/routes/stripe.rs:414` et `decide_payout`), sans code propre |
| Frais Stripe | vus si le libellé porte leur clé, l'objet lié (`ch_…`, `py_…`). Avec le seul `txn_…` ou `po_…` du rapport : **non vus** (*Angles morts*) |
| Virement Wise | W:426 : sans candidate, l'écriture trouvée passe avant la règle. Le rattachement proposé vers un autre côté reste, sauf si une écriture libre nomme le virement (W:402) |
| Versement Stripe reçu sur Wise | jamais de règle. Sans écriture : `stripe_payout_unmatched`, inchangé. Écriture au-delà de cinq jours : `already_posted` au lieu de ce motif, qui conseillait de la passer à la main (*trouvé en développement*, AC-24) |
| Paiement Wise par carte groupé | une ligne nommée retire le groupe (W:240), comme aujourd'hui |

**L'issue de chaque ligne retenue.**

- Écriture rapprochée de rien : elle remplit les conditions 1 à 6 du rattachement, `link-entry` l'accepte.
- Écriture rapprochée d'un autre compte **dans le même sens** (paiement par carte en une écriture) : le rattachement est refusé. L'issue est d'annuler le premier rapprochement. Relu au code (`reconciliation_cancel.rs`, `entry_cancel_outlook`) : sans autre côté, l'annulation contre-passe l'écriture, même saisie à la main ; elle suit les refus habituels (exercice clos, période verrouillée). Les lignes redeviennent libres et le paiement entier se propose.
- Ce n'est pas la bonne écriture : corriger son libellé ou la contre-passer, et la proposition revient.

### D6 — Ce que voit l'utilisateur

Rien de neuf à l'écran : ligne *À examiner*, lien *Écriture déjà passée*, bouton *Rattacher à une écriture* (`ProviderReviewPage.svelte:793-822`). Seuls les textes changent : ils affirment que « l'autre côté y est rattaché », ce qui devient faux. Trois clés, quatre langues : douze valeurs, plus les trois textes de repli (`provider-labels.ts` vers 85 et 125, `paypal-labels.ts` vers 197), égaux au français.

`provider-review-already-posted` et `paypal-to-review-already-posted` (même texte) :

| Langue | Texte |
|---|---|
| fr-CH | Déjà comptabilisée : une écriture porte déjà cette transaction. Rattachez la transaction à cette écriture, ne l'écrivez pas une seconde fois. |
| de-CH | Bereits verbucht: Eine Buchung enthält diese Transaktion bereits. Verknüpfen Sie die Transaktion mit dieser Buchung, buchen Sie sie nicht ein zweites Mal. |
| it-CH | Già contabilizzata: una registrazione contiene già questa transazione. Collegate la transazione a questa registrazione, non registratela una seconda volta. |
| en-CH | Already posted: an entry already covers this transaction. Link the transaction to that entry, do not post it a second time. |

`provider-failed-already-posted` :

| Langue | Texte |
|---|---|
| fr-CH | La transaction est déjà comptabilisée par une écriture existante : rien n'a été écrit. Rechargez la page et rattachez-la à cette écriture. |
| de-CH | Die Transaktion ist bereits durch eine bestehende Buchung verbucht: Es wurde nichts gebucht. Laden Sie die Seite neu und verknüpfen Sie sie mit dieser Buchung. |
| it-CH | La transazione è già contabilizzata da una registrazione esistente: nulla è stato registrato. Ricaricate la pagina e collegatela a questa registrazione. |
| en-CH | The transaction is already posted by an existing entry: nothing was posted. Reload the page and link it to that entry. |

Ni code d'erreur, ni champ, ni clé nouvelle. `sitesTotal` ne bouge pas. Les deux clés `…-already-posted-by-provider` de la réconciliation générique ne sont pas touchées.

## Critères d'acceptation et tests

« Rouge » : échoue sur `main`. « Garde » : vert avant et après.

**PayPal** (`crates/kesh-api/tests/paypal_reconciliation_e2e.rs`) — une règle dont la contrepartie est le compte de produit et qui reconnaît la contrepartie posée par `transaction_sur` ; type `General Payment`.

- **AC-1 (rouge)** — vente de 100.00 CHF, libellé `Commande 1 · TXN <id>`, non rapprochée ; paiement de +100.00. La revue ne le propose pas, le rend `already_posted` avec `details` égal à `{ journalEntryId: vente }`. La proposition `rule`, relevée **avant** de passer la vente, rend `200`, `failed[]` `PROVIDER_TRANSACTION_ALREADY_POSTED`, aucune écriture ni trace, transaction en attente. Puis `link-entry` rend 200, et le mouvement du compte de produit est −100.00, une seule fois.
- **AC-2 (rouge)** — même chose en EUR : vente de 100 EUR à 0.95, comparée en EUR (`transaction_sur` écrit toujours en CHF : lui donner la devise).
- **AC-4 (rouge)** — un retrait CHF passé à la main avec son `TXN`, rattaché d'aucun côté : `already_posted`, acceptation refusée.
- **AC-5 (garde)** — la règle reste proposée et s'accepte quand l'écriture : (a) n'a pas d'identifiant ; (b) nomme une autre transaction ; (c) a un autre montant ; (d) a le sens contraire ; (e) est sur un autre compte du plan ; (f) est contre-passée ; (g) est déjà rapprochée d'une transaction **du même compte bancaire** : retrait de −50.00 et frais de −50.00 du même `TXN`, les frais acceptés **seuls** d'abord ; le retrait reste proposé et s'accepte. Un cas par ligne ; (a) à (f) à un seul écart de l'AC-1.
- **AC-6 (rouge)** — deux ventes nomment la transaction : la plus proche par date est rendue ; à égalité, la plus ancienne ; même identifiant à la revue et à l'acceptation.
- **AC-7 (garde)** — un encaissement `Website Payment` et sa vente : toujours `link_entry`, qui s'accepte.
- **AC-8 (rouge)** — vente du 30 décembre, paiement `General Payment` du 2 janvier dans l'exercice suivant : `already_posted`. Un `Website Payment` n'est pas concerné (*Angles morts*).
- **AC-18 (rouge)** — **frais passés à la main** : `Frais · TXN <id>`, débit frais 3.20, crédit PayPal 3.20, non rapprochée. La ligne `<id>:FEE` est `already_posted` vers cette écriture ; la proposition `fee` relevée avant est refusée sans rien écrire ; le rattachement rend 200 ; le compte de frais porte 3.20 une seule fois. Même chose sans compte de frais réglé : `already_posted` passe avant `fee_account_missing`.
- **AC-19 (garde)** — **le paiement et ses frais ne se bloquent pas** (D1 bis), une vente en `General Payment` avec règle, montants 100.00 / −3.20 puis 5.00 / −5.00 : (a) écriture de vente seule, les frais restent proposés et s'acceptent ; (b) écriture de frais seule, la règle reste proposée et s'accepte ; (c) **(rouge)** les deux écritures, chaque ligne est `already_posted` vers la sienne.
- **AC-20 (rouge)** — paiement **sortant** de −50.00 et frais de −50.00, l'écriture du paiement seule : les deux lignes sont retenues ; le paiement rattaché, les frais se proposent et s'acceptent.

**Wise** (`wise_reconciliation_e2e.rs`)

- **AC-9 (rouge)** — un virement reçu `TRANSFER-…` qu'une règle reconnaît et une ligne `CARD-…` simple, chacun déjà passé à la main avec son identifiant : `already_posted`, règle refusée, rattachement accepté.
- **AC-10 (rouge)** — un frais `FEE-TRANSFER-…` passé à la main avec son identifiant n'est pas réécrit.
- **AC-11 (rouge)** — une écriture libre V nomme un virement, et une autre écriture, sans nom, rapprochée de la banque, est dans la fenêtre de cinq jours : la revue rend `already_posted` vers V ; un `link_entry` forgé vers l'autre rend `PROVIDER_PROPOSAL_STALE`, `entry_changed`.

- **AC-21 (rouge)** — paiement par carte converti, une seule écriture à la main (charge / CHF 10.00 / USD 13.85) nommant `CARD-…`. Avant tout geste : les deux lignes `already_posted`. Puis, **dans les deux ordres** (USD d'abord, CHF d'abord), une ligne rattachée : l'autre reste `already_posted`, sa règle est refusée. L'annulation du rattachement contre-passe l'écriture, et le paiement entier se propose et s'accepte.

**Stripe** (`stripe_reconciliation_e2e.rs`)

- **AC-12 (rouge)** — un versement passé à la main avec son `po_…`, non rattaché : `already_posted`, acceptation refusée.
- **AC-22 (rouge)** — des frais Stripe passés à la main avec leur `ch_…`, non rattachés : `already_posted`, acceptation refusée, rattachement accepté.
- **AC-23 (garde)** — charge et vente rattachées comme avant ; l'écriture d'un frais rapproché, dont le libellé porte `po_…`, ne retient pas un versement du même montant.

**Purs** (`provider_review.rs`)

- **AC-13** — l'ordre de D2 : écriture libre qui nomme avant repli prudent, après une écriture de l'autre côté qui nomme ; une écriture libre sans nom ne rend rien ; transaction sans clé, rien. `name_key` de chaque prestataire : PayPal ôte `:FEE`, les autres rendent `match_key`.

- **AC-24 (rouge)** — *trouvé en développement (« main »)* : un versement Stripe reçu sur Wise dix jours après l'écriture de son versement, rapprochée du côté Stripe. La revue disait `stripe_payout_unmatched` (la branche passait avant `already_posted`, W:421) : elle dit `already_posted`, avec l'écriture. Témoin : sans écriture, l'ancien motif reste. L'acceptation de `link_entry` et le rattachement à la main passent après cinq jours.

**Coût et isolement**

- **AC-14 (garde)** — `cout_de_la_revue_600_transactions_600_ecritures` reste sous sa borne ; variante de même taille en `General Payment` avec règle : 600 `already_posted`, même borne. **Acceptation** : un lot de 500 règles du même montant, face à 600 écritures libres du même montant nommant d'autres transactions ; durée avant et après, le seuil de D4 décide du filtre SQL. Toutes les durées au Change Log.
- **AC-15 (garde)** — une écriture d'une autre société, même identifiant et même montant, ne retient rien.

**Écran**

- **AC-16** — `frontend/tests/e2e/paypal-import.spec.ts` : le scénario de l'AC-1, jusqu'au rattachement par la fenêtre, sur son **propre relevé** `General Payment` (les tests 4 et 5 comptent les lignes de la fixture existante). Capture de la ligne (recette visuelle).
- **AC-17** — les trois clés dans les quatre langues, textes de repli alignés.

**Mutations à jouer**, et le test qui doit rougir :

| Mutation | Test |
|---|---|
| (a) retirer le rang 2 de l'acceptation seule ; (b) de la revue seule | AC-1. Si D3 est tenue, elles ne s'isolent plus : le dire |
| (c) retirer `!own_linked` | AC-5 (g), AC-20 |
| (d) retirer la comparaison du mouvement | AC-5 (c) et (d), AC-19 (a) et (b) |
| (e) admettre le repli prudent sur une écriture libre | AC-5 (a) |
| (f) inverser les rangs 2 et 3 | AC-13 |
| (g) rendre à `accept_link_entry` l'ancienne présélection | AC-11 |
| (h) `linked` (« rapprochée de rien ») à la place de `own_linked` | AC-21, ordre « USD d'abord » |
| (i) retirer `!posted` | `frais_du_meme_montant_que_le_retrait_jamais_confondus` (existant) |
| (j) `match_key` à la place de `name_key` au rang 2 | AC-18 |
| (k) `name_key` à la place de `match_key` dans `entry_names` | `libelle_paypal_nomme_la_seule_transaction_ecrite` (existant) |

**Tests existants** : à la lecture, aucun ne devrait changer d'attente, critère de D1 et frais compris. `frais_du_meme_montant_que_le_retrait_jamais_confondus` (−50 et −50, même `TXN`) : le retrait détaché laisse son écriture rapprochée de la banque, donc `posted`, hors du rang 2 ; les frais restent proposés. `rattacher_l_autre_retrait_ne_permet_pas_de_seconde_ecriture` relève du rang 1. Les écritures à la main non liées de `retrait_jamais_ecrit_reste_propose` et `partielle_traitee_a_la_main_par_l_api` ne portent aucun identifiant ; `ecriture_a_la_main_citant_un_identifiant_n_est_pas_une_vente` cite un identifiant qu'aucune ligne ne porte. Le doc-comment du premier (« l'angle mort assumé de la fiche ») se récrit. Le type de retour de `posted_elsewhere_for_page` change aussi `crates/kesh-db/tests/reconciliation_received_elsewhere.rs:781` (`deja.len()`) : adapter la lecture, non l'attente. Si un autre rougit, s'arrêter et le dire.

## Tâches

- **T1** — tests rouges, sortie rouge gardée, commit.
- **T2** — RL : colonne `own_linked` ; `posted_elsewhere_for_page` rend aussi les écritures libres.
- **T3** — PR : `ProviderSpec::name_key` (trois prestataires), index des noms, rang 2, doc de `REVIEW_ALREADY_POSTED`, `entry_names`, `first_naming_entry`, `ReviewInput::already_posted`.
- **T4** — PA : la fonction unique et ses trois appelants ; retrait de `find_posted_elsewhere` ; docs de `rejudge_writing` et `accept_link_entry`.
- **T5** — textes (D6), quatre langues.
- **T6** — manuel et `docs/api-external.md` (ci-dessous).
- **T7** — grep du symptôme, mutations, gate complet (RL est un repository de `kesh-db` : gate complet même en cours de boucle), E2E, captures.

**Grep du symptôme** : `rapprochée de l'autre côté`, `autre côté y est rattaché`, `pas encore rattach`, `n'est pas vue`, `find_posted_elsewhere`, `already_posted`, `déjà comptabilis`, `jamais nommés` (frais PayPal : PR, `api-external.md`) — code, tests, quatre langues, manuel, guide de l'API.

## Manuel (règles visibles)

Fichier : `docs/manual/fr/chapitres/utilisateur/comptes-prestataires.tex`. Base : le texte de la **77-10b** (PR #2303, branche `docs/77-10b-prestataires-paiement`, relu à `16abed556`, contenu définitif). Les numéros R sont ceux de son inventaire, à mettre à jour avec le texte. Entrée dans `main` à `007283108` : les textes ci-dessous y sont reportés (T6).

**§ « Une transaction ne s'écrit qu'une fois » (`sec:prestataire-une-fois`)**

- **R046**, les conditions, réécrites :

  ```latex
  Une transaction est déjà comptabilisée quand une écriture porte le même mouvement, dans le même sens, sur le compte du solde. Cette écriture n'est pas contre-passée, et elle est dans l'un de ces deux cas~: % R046

  \begin{itemize}
      \item son libellé nomme la transaction, et aucune transaction de ce solde ne lui est rattachée~;
      \item elle est rapprochée d'une transaction de sens contraire, sur un autre compte bancaire. Son libellé nomme la transaction, ou n'en nomme aucune (voir plus bas).
  \end{itemize}
  ```

- **R049 à R051** (« Quel identifiant mettre au libellé », même §), complétées d'un exemple. La règle ne s'écrit qu'ici : R055, R059 et R063a y renvoient.

  ```latex
  \item PayPal~: «~TXN~» ou «~transaction~», un espace, puis l'identifiant de la transaction, par exemple «~Commande 12 TXN 0TEST00000000012A~». Sans ce mot, ou collé à lui, il n'est pas lu. Pour des frais, mettez l'identifiant du paiement~: Kesh distingue les deux par le montant et le sens. % R049
  \item Stripe~: pour un versement, l'identifiant qui commence par \texttt{po\_}, par exemple «~Versement po\_1Exemple~». Pour une charge ou ses frais, celui qui commence par \texttt{ch\_} ou \texttt{py\_}, par exemple «~Frais ch\_3Exemple~». Respectez les majuscules. Celui qui commence par \texttt{txn\_} n'est pas lu. Une autre ligne n'en a aucun que Kesh reconnaisse. % R050
  \item Wise~: l'identifiant entier, début compris, par exemple «~Repas CARD-90000001~» ou «~Frais FEE-CARD-90000001~». % R051
  ```

- **R055**, remplacée :

  ```latex
  \item Kesh reconnaît une écriture que vous n'avez pas encore rattachée, si son libellé porte l'identifiant de la transaction, sous la forme donnée plus haut. Le compte, le montant et le sens doivent être les mêmes. % R055
  \item Sinon, Kesh ne la voit pas. C'est le cas d'une écriture sans identifiant, d'une vente passée au net des frais ou par un autre compte. C'est aussi celui de plusieurs ventes passées en une écriture, ou du règlement d'une facture. N'acceptez pas la proposition~: elle compterait l'opération deux fois. Si l'identifiant manque et que l'écriture se modifie, ajoutez-le au libellé. % R055a
  ```

- **Neuves**, dans la même liste :

  ```latex
  \item Si l'écriture trouvée n'est pas la bonne, corrigez son libellé. Ne la contre-passez que si elle est fausse. Rechargez la page~: la proposition revient. % R055b
  \item Si un paiement sortant et ses frais ont le même montant, une seule écriture les retient tous deux. Rattachez-y la bonne ligne, puis rechargez la page~: l'autre se propose. % R055c
  \item Conversion passée à la main~: rattachez d'abord le côté que le libellé nomme, puis rechargez la page. N'écrivez pas l'autre côté. % R055d
  \item Paiement par carte converti passé en une écriture~: elle n'accepte que l'une des lignes. Annulez ce rapprochement, puis acceptez le paiement entier. % R055e
  \item La même transaction importée sur deux comptes bancaires d'un même compte du plan~: la seconde ligne reste \emph{À examiner}. N'écrivez rien. % R055f
  \item Retrait dont la banque a déduit des frais, passé en une écriture déjà rapprochée à la banque~: la ligne du prestataire ne s'y rattache pas. Elle reste \emph{À examiner}. Les livres sont justes~: n'écrivez rien. % R055g
  ```

- **R056**, à compléter (l'écran dit « Déjà comptabilisée » dans les deux cas) :

  ```latex
  Dans ce cas, \emph{Déjà comptabilisée} est une supposition, tirée du montant. Ouvrez \emph{Écriture déjà passée}, puis contrôlez la date et le libellé. Si c'est l'écriture d'une autre transaction, rattachez-y d'abord celle-ci, puis rechargez la page. % R056
  ```

- **R059**, l'avertissement, sans la condition de reconnaissance (R055 la donne seule) : « Avant d'accepter une proposition de genre \emph{Règle}, de créer une règle ou d'écrire un produit, cherchez si la vente est déjà aux livres. Il en va de même d'un achat. »
- **R062** : « \textbf{Proposition de genre \emph{Règle}}~: ne l'acceptez pas, elle compterait le produit deux fois. Ajoutez l'identifiant au libellé de l'écriture (\S\ref{sec:modifier-ecriture}), puis rechargez la page. La ligne passe \emph{Déjà comptabilisée}~: rattachez-la. Si la ligne reste une proposition, ou si l'écriture ne se modifie pas, restreignez ou désactivez la règle. La ligne passe \emph{À examiner}~: rattachez-la si le montant est le même. Si une autre règle la reconnaît, faites de même. »
- **R063**, règle déjà acceptée, précisée : « annulez ce rapprochement (\S\ref{sec:prestataire-annuler}). Kesh contre-passe l'écriture de la règle, non celle de la vente. Rechargez la page, puis traitez la ligne comme ci-dessus. »
- **Neuve**, chercher un double (R063b disparaît) :

  ```latex
  \item \textbf{Contrôlez vos livres} si vous passez des écritures à la main sur un compte PayPal, Wise ou Stripe. Une opération a pu être comptée deux fois. Comparez vos écritures au relevé du prestataire. Un paiement et ses frais font deux écritures, sans être un double. Cherchez sur le compte, pour la même opération, deux écritures non contre-passées, du même montant et dans le même sens. S'il y en a, gardez celle de votre vente, de votre achat ou de votre facture. Annulez tous les rapprochements de celle que Kesh a écrite~: il la contre-passe. N'acceptez pas la proposition qui revient ensuite~: traitez la ligne comme ci-dessus. Les deux écritures peuvent aussi différer, par exemple une vente passée au net ou par un autre compte. Dans ce cas, demandez conseil à votre comptable avant de corriger. % R063a
  ```

- **R069**, facture fournisseur : **inchangée**. Pour le solde en CHF, l'écriture ne reçoit pas d'identifiant. Pour le solde en devise, l'étape existante « Mettez au libellé l'identifiant » suffit.
- **Facture client** (phrase après R065) : « Si la ligne reste une proposition de genre \emph{Règle}, contrôlez l'identifiant, le montant et le sens de l'écriture. N'acceptez pas la règle. »

**Tableaux** : R127 (*Conversion sans sa paire*), ajouter « si la conversion est déjà passée, voyez la \S\ref{sec:prestataire-une-fois} » ; R129 (*Aucune règle*) et R130 inchangées. R111, réécrite : « Pour un paiement reçu d'un autre type, comme \texttt{General Payment}, Kesh ne propose pas de rattachement. Si Kesh reconnaît l'écriture (\S\ref{sec:prestataire-une-fois}), la ligne passe \emph{Déjà comptabilisée}. Sinon, une règle peut la proposer. »

**R216**, versement Stripe reçu sur Wise (AC-24), réécrite, dans le tableau : « un versement Stripe sans son écriture & Kesh ne trouve pas l'écriture du versement & acceptez-le à la page Stripe. S'il est déjà passé, rattachez la ligne à son écriture~: n'en passez pas d'autre. Sans compte Stripe dans Kesh, passez l'écriture à la main ». **R217** (*Déjà comptabilisée*), à compléter : « pour un versement Stripe reçu plus de cinq jours après, contrôlez que l'écriture est bien la sienne ».

**R215**, plusieurs écritures possibles pour un virement, à compléter : « Si aucune n'est la bonne, cherchez dans la fenêtre de rattachement celle dont le libellé porte l'identifiant. »

`docs/api-external.md` : l. 1642 (PayPal), 2006 (Wise), 2024 (Stripe) et 4089 (table des codes) décrivent la condition « rapprochée d'une transaction d'un autre compte bancaire » ; y ajouter la seconde forme. La l. 1642 dit que les frais « ne sont jamais nommés » : à corriger.

## Recoupements

- **77-10b** : même chapitre du manuel, et son inventaire de règles, ci-dessus.
- **Code** : parmi les branches locales et poussées non fusionnées, aucune en cours ne modifie PR, `paypal.rs`, PA, W ou RL ; les seules qui apparaissent sont des branches de stories déjà publiées. À recontrôler au développement.
- **Catalogues, `sprint-status.yaml`, `api-external.md`** : fichiers communs, garder les deux côtés.
- **Contributeur** : PA et W ont été touchés par ses epics de TVA ; l'annoncer par la synchronisation. Aucune ligne de TVA n'est modifiée ici.

## Angles morts assumés

- **Écriture sans identifiant** : invisible, comme le dit l'issue (R055a).
- **Règlement d'une facture, client ou fournisseur, passé depuis sa fiche** : libellé fixe, sans identifiant, et non modifiable ; invisible (R055a, R069).
- **Frais Stripe passés à la main avec le `txn_…` ou le `po_…`** du rapport : ces identifiants ne sont pas leur clé (R050) ; Kesh les écrit une seconde fois.
- **Mouvement différent** : vente passée au net des frais ; plusieurs ventes en une écriture ; paiement par carte et ses frais en une écriture (R055a).
- **Autre compte du plan** : vente passée par un compte de passage ou un compte débiteurs, sans ligne sur le compte du solde (R055a).
- **`Website Payment` de janvier, vente de décembre** : la revue ne lit que les ventes de l'exercice (`sale_entries`) ; la ligne sort « Encaissement sans vente ». Kesh n'écrit rien pour ce genre, il n'y a pas de double automatique. Antérieur, non traité ici.
- **Vente de X rattachée par erreur à Y, du même compte bancaire** : l'écriture est occupée, et la règle se propose pour X. Le critère ne le couvre pas. Le fermer voudrait dire : ignorer un lien dont la transaction n'est pas nommée par l'écriture. Écarté : il faudrait lire les liens de ces écritures, et les frais Stripe seraient pris pour un tel lien (leur écriture nomme le versement `po_…`, non leur charge), ce qui retiendrait à tort un versement du même montant. Il suppose une erreur de l'utilisateur, que R058 dit déjà comment défaire.
- **Écriture saisie pendant l'acceptation** : la saisie au journal ne prend pas le verrou du compte bancaire ; une écriture validée après la lecture n'est pas vue.
- **Écriture désignée par supposition** (rang 3, inchangé ; atteint aussi, depuis AC-24, par un versement Stripe reçu sur Wise au-delà de cinq jours) : l'écran dit « une écriture porte déjà cette transaction » alors que Kesh n'a que le montant et le sens. Le motif ne porte que l'écriture, et aucun texte existant ne dit la supposition : R056 et R217 la disent. Au pire, deux versements du même montant sont rattachés l'un à la place de l'autre ; les comptes restent justes.
- **`ambiguous_link` de Wise** : quand deux écritures sont candidates et qu'une troisième, libre, nomme le virement, la ligne ne cite que les deux premières. Kesh n'écrit rien, et la fenêtre de rattachement montre la troisième (R215).
- **Retrait de 100 reçu 99 à la banque**, frais bancaires dans la même écriture, déjà rapprochée de la banque : la ligne du prestataire est retenue à juste titre, mais ne se rattache pas (l'autre côté n'a pas le montant opposé). Elle reste *À examiner* ; les livres sont justes (R055g).
- **Double dont les deux écritures diffèrent** : vente passée au net, puis réécrite au brut avec ses frais ; plusieurs ventes en une écriture ; paiement Wise par carte converti, que Kesh écrit frais compris ; vente passée par un autre compte. La consigne ne donne pas de réparation : elle renvoie au comptable.
- **Doublons déjà écrits** : le correctif ne les répare pas. Les notes de version et R063a disent comment les trouver.
- **Double dans un exercice clos ou une période verrouillée** : l'annulation d'un rapprochement y est refusée, la contre-passation directe se date du jour, et un règlement de facture ne se contre-passe que depuis sa fiche. L'écran dit alors quoi faire ; exercice clos : voir avec qui tient les comptes.

## Questions tranchées par « main » (2026-12-27)

- **Q1** — les frais PayPal passés à la main entrent dans cette story.
- **Q2** — ⚠️ en tête des notes de version : un comportement contraire au contrat documenté est corrigé.

## Notes de version

> ⚠️ **PayPal, Wise, Stripe : une transaction déjà passée au journal n'est plus écrite une seconde fois** (#2302). Kesh reconnaît désormais une écriture passée à la main, même pas encore rattachée, quand son libellé porte l'identifiant de la transaction, sur le même compte, pour le même montant et dans le même sens. L'identifiant s'écrit ainsi au libellé :
>
> - **PayPal** : « TXN » ou « transaction » juste devant, séparé par une espace. Exemple : « Commande 12 TXN 0TEST00000000012A ». Sans ce mot, l'identifiant n'est pas lu. Pour des frais, c'est celui du paiement.
> - **Wise** : l'identifiant entier, début compris. Exemples : « Repas CARD-90000001 », « Frais FEE-CARD-90000001 ».
> - **Stripe** : `po_…` pour un versement, exemple « Versement po_1Exemple » ; celui de la charge, `ch_…` ou `py_…`, pour ses frais, exemple « Frais ch_3Exemple ». Respectez les majuscules. Le `txn_…` du rapport n'est pas lu.
>
> La ligne passe *À examiner*, « Déjà comptabilisée », et l'acceptation est refusée. Avant, une règle d'affectation pouvait compter une vente ou un achat deux fois sans avertissement ; des frais, un retrait ou un versement de même. **API** : la revue rend `already_posted`, et l'acceptation `PROVIDER_TRANSACTION_ALREADY_POSTED`, à la place d'une proposition ou d'un autre motif ; aucun champ ni code ne change.
>
> **Contrôlez vos livres** si vous passez des écritures à la main sur un compte PayPal, Wise ou Stripe : une opération a pu être comptée deux fois. Comparez vos écritures au relevé du prestataire. Un paiement et ses frais font deux écritures, sans être un double. Si le compte porte, pour la même opération, deux écritures non contre-passées, du même montant et dans le même sens, gardez celle de votre vente, de votre achat ou de votre facture. Annulez tous les rapprochements de celle que Kesh a écrite : il la contre-passe. N'acceptez pas la proposition qui revient ensuite : le chapitre « Comptes PayPal, Stripe et Wise » du manuel dit comment rattacher la ligne. Les deux écritures peuvent aussi différer, par exemple une vente passée au net ou par un autre compte : dans ce cas, demandez conseil à votre comptable avant de corriger.

## Change Log

- 2026-12-27 — fiche rédigée (Opus 5.6), par lecture du code à `d739ad788`.
- 2026-12-27 — validation, passe 1 (Sonnet, complète) : 0/1/3/6, remédiée en un lot (Opus 5.6). H1 : frais PayPal inclus. M1 : critère « aucune transaction du compte bancaire de `t` », avec `!posted`. M2 : consigne de contrôle. M3 : un test par mutation. LOW : tous.
- 2026-12-27 — validation, passe 2 (Opus 5.6, complète) : 0/0/2/7, remédiée en un lot (Opus 5.6) ; l'algorithme ne change pas. M1 : consigne de contrôle limitée à PayPal et Wise, Stripe à part, angle mort `txn_`/`po_`, AC-22. M2 : la règle à restreindre reste en second recours, R069 inchangée, règlement fournisseur en angle mort. L1 à L7 appliqués. Retirés : comparaison avec le critère « rapprochée de rien », symétrique d'AC-20, AC-3 (numéro non réattribué).
- 2026-12-27 — validation, passe 3 (Sonnet, ciblée sur `7b8af99d1..d678f4172`) : 0/0/1/4. Le mode d'emploi pour réparer un ancien double revenait pour la troisième fois : remplacé par une seule consigne générale (décision de « main »). Vérifié au code : une écriture rapprochée ne se contre-passe pas (`ReversalBlocker` de `DocumentKind::BankTransaction`), d'où « annulez les rapprochements, ou contre-passez-la si elle n'en a pas ». L1, L2, L4 appliqués ; L3 disparaît. L'algorithme étant validé, une passe réduite relit ces seuls textes **pendant** le développement.
- 2026-12-27 — validation, passe 4 (Opus 5.6, ciblée sur les textes de `d678f4172..0e2396f13`) : 0/0/2/2. M1 et M2 : texte unique du rapport repris aux notes de version et à R063a ; L1 aux angles morts ; L2 dans l'en-tête. **Tendance des quatre passes** (CRITICAL/HIGH/MEDIUM/LOW) : 0/1/3/6, 0/0/2/7, 0/0/1/4, 0/0/2/2. Ces derniers textes se relisent à la première passe de la revue de code.
- 2026-12-27 — développement (Opus 5.6). **Trouvé en développement** (par « main ») : un versement Stripe reçu sur Wise plus de cinq jours après son écriture était annoncé sans écriture ; branches inversées, AC-24, rouge puis vert. Mesure d'AC-14 : le seuil de D4 a joué ; la lecture est filtrée en SQL, mais le seuil reste dépassé (voir le Dev Agent Record).

- 2026-12-27 — revue de code, passe 1 (Sonnet, complète) : 0/1/2/5. Remédiée en un lot (Opus 5.6), sans changer l'algorithme. **H1** : consigne de contrôle réécrite aux notes et à R063a (deux écritures du même montant et du même sens ; un paiement et ses frais n'en sont pas un double) ; les doubles qu'elle ne montre pas sont aux angles morts. **M1** : forme de l'identifiant et exemple par prestataire, aux notes et à R049 à R051, où R055, R059 et R063a renvoient ; exemples tenus par le test `exemples_de_libelles_du_manuel`. **M2** : textes du manuel recalés sur la 77-10b à `16abed556`, à reporter quand elle sera dans `main`. **L1 à L3** : R056, R215 à R217, R055g et angles morts ; l'affirmation « aucun geste juste n'est bloqué » corrigée. **L4** : plan relevé, déduction non confirmée. **L5** : phrase Stripe du guide de l'API récrite.
- 2026-12-27 — revue de code, remédiation de la passe 1, complément (« main ») : les notes de version et R063a disent qu'un double peut porter des montants différents, et renvoient à la comparaison des soldes. À relire à la passe 2.
- 2026-12-27 — revue de code, passe 2 (Opus 5.6, complète, `d739ad788..f71be69af`) : 0/0/2/5, aucun défaut de code. M1 et M2 visaient la consigne « Contrôlez vos livres », née des remédiations précédentes : **simplifiée au lieu d'être étendue** (« main »), même texte aux notes et à R063a ; ni définition du double, ni comparaison des soldes ; deux écritures qui diffèrent vont au comptable. L1 disparaît avec elle. L2 : R055a, règlement client compris. L3 : phrase de l'API. L4 : borne de l'acceptation à 30 s. L5 : commentaire de `accept_payout`.
- 2026-12-27 — revue de code, complément (« main ») : la consigne dit de mettre l'identifiant au libellé avant de rattacher, sans quoi la ligne revient comme proposition, sans bouton de rattachement.
- 2026-12-27 — revue de code, passe 3 (Sonnet, ciblée sur les textes de `f71be69af..57c798ed4`) : 0/0/1/3. M1 : la consigne bloquait quand l'écriture gardée est le règlement d'une facture. Le mode d'emploi est **retiré** des notes et de R063a, qui renvoient aux gestes déjà décrits (R060 à R063, R067 à R069). L1 : « le compte porte ». L2 disparaît. L3 : R055a.
- 2026-12-27 — revue de code, passe 4 (Opus 5.6, ciblée sur les textes de `57c798ed4..afc3509b4`) : 0/0/1/2. M1 : « non contre-passées » rétabli, perdu à la simplification. L1 : sans suite. L2 : R055a, R062 et R063a partent dans la même release que ces notes, à contrôler à l'intégration. La passe suivante relira les notes avec le manuel, une fois celui-ci écrit sur la 77-10b (T6).
- 2026-12-27 — **T6, le manuel** (Opus 5.6), après reprise de `main` (77-10b, `007283108`). Textes de la fiche reportés dans `comptes-prestataires.tex`. Écarts : phrases de plus de 25 mots coupées, sans changer le sens (ce chapitre n'en avait aucune ; la fiche suit) ; R063a est un paragraphe après la liste R060 à R063, non un point de celle-ci. Symptôme cherché dans tout le manuel, la FAQ, le guide de l'API, la brochure, la fiche technique et le site : une seule autre phrase fausse, R1759 (`reconciliation-bancaire.tex`), corrigée. Inventaire de la 77-10b mis à jour (277 règles). Contrôles : manuel composé hors du dépôt, sans référence indéfinie, pages relues ; `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise` et `audit_route_registry` 132 verts ; `kesh-db --lib le_manuel` 1 vert ; fmt et clippy du workspace verts. Aucun PDF commité. Gate complet et E2E complet : pas encore lancés.
- 2026-12-27 — revue de code, passe 5 (Sonnet, ciblée sur le manuel et les notes, `33d94d752`) : 0/0/1/3. M1 : R059 et R111 promettaient la reconnaissance sur le seul identifiant ; la condition est retirée de R059 (R055 et R055a, juste au-dessus, la donnent en entier) et R111 y renvoie. LOW sans suite.
- 2026-12-27 — **revue de code terminée** : passe 6 (Opus 5.6, ciblée sur `03438ce91`) 0/0/0/0. Tendance des six passes : 0/1/2/5, 0/0/2/5, 0/0/1/3, 0/0/1/2, 0/0/1/3, 0/0/0/0 ; aucun défaut de code depuis la première, tous les MEDIUM suivants dans la consigne et le manuel. Reste : gate complet et E2E complet.
- 2026-12-27 — jointe à la v0.29.1 : le Project Lead la veut dès qu'elle est prête. Ni champ ni code d'API changé ; la note porte un ⚠️.
- 2026-12-27 — **clôture** : `gate-ci.sh` 9 986 passés, 0 échec ; E2E 888 passés, 28 ignorés, 7 échecs, tous de la KF-029 ; tête `bbd4b2ad6`. La release prend le numéro 0.30.0.

## Dev Agent Record

**Fait** : T1 à T6, T7 (hors gate complet et E2E complet).

**Choix du code**

- `already_posted_entries` (PA) est la seule décision ; la revue, `rejudge_writing` et `accept_link_entry` l'appellent. `accept_link_entry` ne lit plus à part que les liens de l'écriture visée, pour `names_another`.
- L'index des écritures libres est `FreeNames` (PR) ; la présélection rend `PostedForPage { elsewhere, free }` (RL).
- `find_posted_elsewhere`, `EntrySqlMode::PostedElsewhere` et leur test de texte sont retirés. La liste attendue du test `s34_4_ac8_…` a été comparée à l'ancienne fonction avant le retrait (vert).
- `page_entry_rows` reçoit `PageUse` : pour l'écriture déjà passée, elle ne calcule que `posted` et `own_linked`, et écarte le reste par `HAVING`.

**Rouge d'abord** : 21 tests sur le code d'avant, 15 rouges, 6 verts (les gardes AC-5, AC-5 (g), AC-15, AC-23, le coût de l'acceptation et `s34_4_ac8_…`). AC-24 : rouge avant l'inversion.

**Coût** (AC-14, build de développement, station chargée)

| Lecture | Avant | Sans filtre SQL | État final |
|---|---|---|---|
| Revue, 600 paiements et 600 écritures libres (une mesure) | 0,25 s | 0,33 s | 0,05 à 0,08 s, avant le `+ 0` |
| Acceptation, 500 règles et 600 écritures libres (test isolé, trois ou quatre passages) | 5,4 / 1,7 / 1,5 s | 66,8 / 66,7 / 6,4 s | 5,6 / 5,7 / 5,9 / 5,5 s |

- **Seuil de D4 encore dépassé** : l'acceptation coûte trois à quatre fois plus qu'avant (hors premier passage), soit 8 ms de plus par proposition, dans ce cas extrême où 600 écritures libres ont le même montant. SQL : 3,5 s sur 5,6 s. Accepté par « main » à la revue P1.
- **Plan relevé** (revue P1, L4) : `EXPLAIN` et `ANALYZE FORMAT=JSON` sur la base de ce test, gardée après l'acceptation (1100 écritures, 515 transactions, 500 rattachées), avec les statistiques du moment, puis après `ANALYZE TABLE`. `own_linked` lit l'index `fk_bank_transactions_matched_entry` dans tous les cas, **avec ou sans** `+ 0`, avec ou sans `HAVING` : 1100 passages, une ligne au plus chacun, 0,8 à 2,0 ms sur une lecture de 6 à 8 ms (une à 45 ms, passée à lire les lignes d'écriture). Les 66 s **ne sont donc pas expliquées** : le plan lent n'a pas reparu, et rien ne prouve que `+ 0` l'écarte. Il reste, comme précaution sans coût. Relevé : `kesh-gate-logs/fix-2302/plan.txt`.
- Vu au même relevé : avec des statistiques anciennes, `posted` (antérieure à cette story) parcourt pour chaque écriture les transactions des **autres** comptes bancaires (index `idx_bank_transactions_account_txid`) ; après `ANALYZE TABLE`, elle prend le bon index. Six lignes ici, davantage sur une grande base. Non traité.
- Essayé, non retenu : trier les libellés par le nom avant d'en extraire les identifiants (4,5 à 5,3 s) ; une règle de plus pour 15 % de gain.

**Mutations** : chacune rougit son test. (a) et (b) ne s'isolent plus, la décision étant unique : 15 rouges ensemble. (c) et (h) ont dû être rejouées : `HAVING` filtre déjà, la mutation du seul filtre Rust ne changeait rien. (d) : AC-19 et trois tests existants ou purs ; AC-5 (c) et (d) ne rougissent pas, la lecture ne rend que les écritures aux montants de la page. (e) AC-5 et deux tests existants ; (f) AC-13 et AC-11 ; (g) AC-11 et un test existant ; (i) et (k) les tests existants prévus ; (j) AC-18 à AC-20. Rejouées : (c) AC-5 (g), AC-20, AC-23 et un test existant ; (h) AC-21, dans les deux ordres.

**Ce qui a tourné** au dernier état du code (un commentaire de `page_entry_rows` réécrit ensuite) : `fmt`, `clippy --workspace --all-targets -D warnings`, tests ciblés (`kesh-reconciliation`, `kesh-i18n`, les tests de `reconciliation_link`, `reconciliation_received_elsewhere`, `reconciliation_link_entry_e2e`, `paypal_`, `wise_` et `stripe_reconciliation_e2e`, `contrepartie_tva_e2e`, `textes_coherents`) : 501 verts, 0 rouge. Aucun test existant n'a changé d'attente. Sur `ea360d614`, avant le `+ 0` de `own_linked` : les dix mutations et l'E2E ciblé `paypal-import.spec.ts`, 9 verts. Sur `eac269c28` : `npm run check`, `lint-i18n-ownership`, vitest ciblé (76 fichiers, 1189 tests), `npm run build`. **Pas tourné** : le gate complet, la suite E2E complète, la mesure `#[ignore]` de `reconciliation_received_elsewhere.rs`.

**Après la revue P1** : `fmt`, `clippy` et les 134 tests de `kesh-reconciliation`, verts ; ailleurs, seuls un commentaire et des textes changent.

**Après la revue P2** : `fmt`, et `paypal_reconciliation_e2e` entier, 55 verts (acceptation 6,3 s, borne 30 s).

**Captures** (`kesh-gate-logs/fix-2302/captures/`) : 14 à 19 — règle proposée, règle refusée, ligne « Déjà comptabilisée », fenêtre de rattachement, après rattachement.
