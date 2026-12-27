# Correctif : une règle ne compte plus deux fois une transaction de prestataire déjà passée au journal (#2302)

Status: ready-for-dev

*Fiche rédigée le 2026-12-27, branche `story/fix-2302-regle-vente-deja-comptabilisee`, partie de `main` à `d739ad788`. Issue #2302 (P1, `bug`), milestone v0.30.0. Sans migration, sans code de TVA, sans composant d'écran neuf. À valider avant tout code. Tout ce qui suit est établi par lecture : aucun test n'a été lancé.*

Abréviations : **PR** = `crates/kesh-reconciliation/src/provider_review.rs` ; **PA** = `crates/kesh-api/src/routes/provider_accept.rs` ; **RL** = `crates/kesh-db/src/repositories/reconciliation_link.rs` ; **W** = `crates/kesh-api/src/routes/wise.rs`.

## Intention

Une vente est au journal (débit du compte PayPal, crédit d'un produit), avec `TXN <id>` au libellé. Le paiement arrive sous un type que Kesh ne tient pas pour un encaissement (`General Payment`), et une règle le reconnaît. Kesh propose une seconde écriture sans rien dire, et l'accepte. Le produit est compté deux fois, avec la TVA due si le compte porte un code.

Après le correctif, la ligne va *À examiner*, « Déjà comptabilisée », avec le lien vers l'écriture ; l'utilisateur la rattache. L'acceptation de l'ancienne proposition est refusée, sans rien écrire.

## Constat (lu au code)

1. `General Payment` n'est dans aucune liste de types : `classify` rend `Other` (`crates/kesh-reconciliation/src/paypal.rs:28-82`).
2. Les ventes de l'exercice sont lues (PR:721), mais la branche `Other` n'appelle que `matching_rule` (PR:798). La proposition part avec `entry: None`.
3. La seule garde est `already_posted` (PR:757). Sa présélection exige une écriture **rapprochée d'une transaction d'un autre compte bancaire** : `posted_elsewhere_side` (RL:876), lu par `page_entry_rows` (colonne `posted`) puis filtré par `r.posted` dans `posted_elsewhere_for_page` (RL:1614). Une vente rapprochée de rien n'y entre pas, quel que soit son libellé.
4. L'acceptation a le même trou : `rejudge_writing` (PA:1490) lit `find_posted_elsewhere` (RL:1156), même condition.
5. Aucun écart ne le révèle : la clé de toute transaction, quel que soit son genre, retire la vente de « Vente sans encaissement » (PR:822).
6. C'était un angle mort **assumé** (`fix-prestataires-ecriture-unique.md`, Décision 5) : étendre la garde aux écritures non rattachées aurait retenu « toute transaction dont un mouvement de même montant traîne ». L'argument ne vaut que **sans** la condition du nom. Avec elle, un mouvement du même montant ne retient rien. Cette fiche remplace ce point 5.
7. La réconciliation bancaire générique n'est pas une autre porte : elle refuse un compte de prestataire (`routes/reconciliation.rs:1341`, `2265`, `5918`, `6403`).

## Décision

### D1 — Le critère

Une transaction en attente est aussi déjà comptabilisée quand une écriture remplit **toutes** ces conditions :

| Condition | Source existante |
|---|---|
| même société, même compte du plan que le solde (lien actuel) | `page_entry_rows` |
| mouvement égal au montant, signe compris, dans la devise du compte | `m.movement IN (…)`, `entry_movements` ; devise : `transaction_can_be_linked_to_entry` |
| ni contre-passée, ni contre-passation, ni règlement client par virement sur ce compte | `ENTRY_NOT_REVERSED_NOR_SETTLEMENT` |
| rapprochée d'**aucune** transaction | colonne `linked` (`HAS_LINK`), déjà lue |
| son libellé porte **la clé de la transaction** | `ProviderSpec::extract_ids` et `match_key`, première forme de `entry_names` (PR:1011) |

- **Sans nom, rien.** Le repli prudent (`unnamed_and_free`, PR:1044) reste réservé aux écritures rapprochées de l'autre côté. Pour une écriture sans aucun lien il rendrait vrai (aucune transaction ne l'occupe) et bloquerait toute ligne du même montant.
- **Date** : aucune borne, comme aujourd'hui. Une vente de décembre encaissée en janvier est donc vue.
- **Brouillon** : sans objet, une écriture du journal n'a pas d'état de brouillon.
- **Contre-passée** (« extournée ») : exclue. La transaction redevient proposable.
- **Paiement d'une facture fournisseur passé depuis la fiche** : il est retenu si son libellé nomme la transaction, et le rattachement l'admet (la condition 6 de RL ne vise que les règlements clients).

### D2 — Plusieurs candidates : l'ordre

1. une écriture rapprochée de l'autre côté qui nomme la transaction (inchangé) ;
2. une écriture rapprochée de rien qui la nomme (**neuf**) ;
3. le repli prudent (inchangé).

Dans chaque rang : la plus proche par date (`days_apart`, sur la même date de paiement qu'aujourd'hui), puis la plus ancienne. Le rang 2 passe avant le 3 : un nom vaut mieux qu'une supposition. Une seule écriture est nommée dans `details.journalEntryId` ; la fenêtre de rattachement montre les autres.

### D3 — Une seule décision

La revue et l'acceptation ont aujourd'hui chacune leur assemblage (présélection, liens, `own_keys`, `first_naming_entry`) : PA:373, PA:1490, et une troisième fois dans `accept_link_entry` (PA:2163). On n'en garde qu'un.

- `already_posted_in_review` devient **la** fonction, renommée `already_posted_entries(tx, company_id, spec, balances, transactions) -> Result<HashMap<i64, i64>, DbError>`. La revue lui passe sa page, `rejudge_writing` sa seule transaction, `accept_link_entry` de même pour sa variable `named`. Prévoir un paramètre de comptes que la revue (`&[ProviderBalance]`) et l'acceptation (`ctx.balances`, une table) savent fournir sans copie inutile.
- `accept_link_entry` **doit** suivre : sinon la revue Wise dirait « déjà comptabilisée par V » et l'acceptation d'un rattachement forgé vers une autre écriture passerait. Son contrôle `names_another` sur la cible reste tel quel.
- L'acceptation garde ses verrous : même transaction, même verrou nommé du compte (`accept_once`, PA). Aucun verrou neuf.
- `find_posted_elsewhere`, `EntrySqlMode::PostedElsewhere` et son test de texte n'ont alors plus d'appelant de production : à retirer. L'égalité que garde `s34_4_ac8_la_lecture_par_page_egale_les_fonctions_du_dialogue` (`reconciliation_link_entry_e2e.rs`, vers 2620) devient une liste attendue écrite dans le test, relevée **avant** le retrait.

### D4 — Aucune lecture de plus, et pas de produit cartésien

- `page_entry_rows` rend déjà les écritures non liées (`linked = false`) avec libellé, date et mouvement. `posted_elsewhere_for_page` les jette ; elle les rend en plus, **une fois par compte et non par transaction** : par exemple `{ elsewhere: HashMap<i64, Vec<PostedEntry>>, unlinked: Vec<UnlinkedEntry { journal_entry_id, entry_date, movement, description }> }`. Zéro requête ajoutée.
- ⛔ Ne pas ranger les non liées par transaction : 600 paiements et 600 ventes du même montant donneraient 360 000 libellés copiés puis relus (`cout_de_la_revue_600_transactions_600_ecritures`, borne de 10 s).
- Un index pur dans PR associe chaque identifiant extrait à ses écritures, extraction faite **une fois par écriture**. Pour chaque transaction : `match_key`, recherche dans l'index, filtre sur le mouvement, puis l'ordre de D2.
- `first_naming_entry` reçoit en plus le résultat du rang 2 (`unlinked_named: Option<i64>`), placé entre ses deux passes ; les appels des tests existants passent `None`.
- Les écritures non liées n'entrent pas dans `linked_to_entries` ni `own_keys` : elles n'ont pas de lien.

### D5 — Les genres

La garde s'applique où elle s'applique déjà (`writes`, PR:862) ; aucune liste ne change.

| Genre | Effet |
|---|---|
| Règle (`Other`), PayPal et Wise | cas de l'issue ; achat comme encaissement |
| Encaissement PayPal, charge Stripe | **inchangé** : `admits_link` les exclut, `decide_receipt` propose toujours `link_entry` ou l'écart |
| Retrait | un retrait passé à la main avec son `TXN` n'est plus réécrit |
| Conversion | les moitiés que le libellé nomme. PayPal : si la débitée est nommée, l'autre sort « sans sa paire » ; une fois la première rattachée, elle est reconnue par sa paire (règle existante). Wise : même identifiant, les deux sont reconnues |
| Frais Wise (`FEE-…`) | vus : l'identifiant entier se lit au libellé |
| Frais PayPal (`<id>:FEE`) | **non vus** : `txn_ids_in` ne lit jamais ce suffixe. Voir Q1 |
| Frais et versement Stripe | couverts par le moteur commun (`stripe.rs:414` et `decide_payout`), sans code propre |
| Virement Wise | W:426 : sans candidate, l'écriture trouvée passe avant la règle. Le rattachement proposé vers un autre côté reste, sauf si une écriture non liée nomme le virement (W:402) |
| Versement Stripe reçu sur Wise | inchangé : `stripe_payout_unmatched`, jamais de règle |
| Paiement Wise par carte groupé | une ligne nommée retire le groupe (W:240), comme aujourd'hui |

**Aucun geste sans issue.** Une écriture retenue remplit les conditions 1 à 6 du rattachement (elle n'a aucun lien) : `link-entry` l'accepte. Si elle n'est pas la bonne, l'utilisateur corrige son libellé ou la contre-passe, et la proposition revient. Cas particulier : une seule écriture à la main pour les deux parts d'un paiement par carte converti. La première ligne se rattache, la seconde non (même sens) ; le motif existant `card_group_partly_reconciled` dit alors de défaire ce rapprochement, puis d'accepter le paiement entier.

### D6 — Ce que voit l'utilisateur

Rien de neuf à l'écran : ligne *À examiner*, lien *Écriture déjà passée*, bouton *Rattacher à une écriture* (`ProviderReviewPage.svelte:793-822`). Seuls les textes changent, car ils affirment que « l'autre côté y est rattaché », ce qui devient faux. Trois clés, quatre langues, et leurs textes de repli :

- `provider-review-already-posted` et `paypal-to-review-already-posted` : « Déjà comptabilisée : une écriture porte déjà cette transaction. Rattachez la transaction à cette écriture, ne l'écrivez pas une seconde fois. »
- `provider-failed-already-posted` : « La transaction est déjà comptabilisée par une écriture existante : rien n'a été écrit. Rechargez la page et rattachez-la à cette écriture. »

Ni code d'erreur, ni champ, ni clé nouvelle. `sitesTotal` ne bouge pas.

## Critères d'acceptation et tests

« Rouge » : échoue sur `main`. « Garde » : vert avant et après.

**PayPal** (`crates/kesh-api/tests/paypal_reconciliation_e2e.rs`) — une règle dont la contrepartie est le compte de produit et qui reconnaît la contrepartie posée par `transaction_sur` ; type `General Payment`.

- **AC-1 (rouge)** — vente de 100.00 CHF, libellé `Commande 1 · TXN <id>`, non rapprochée ; paiement de +100.00. La revue ne le propose pas, le rend `already_posted` avec `details` égal à `{ journalEntryId: vente }`. La proposition `rule`, relevée **avant** de passer la vente, rend `200`, `failed[]` `PROVIDER_TRANSACTION_ALREADY_POSTED`, aucune écriture ni trace, transaction en attente. Puis `link-entry` rend 200, et le mouvement du compte de produit est −100.00, une seule fois.
- **AC-2 (rouge)** — même chose en EUR : vente de 100 EUR à 0.95, comparée en EUR.
- **AC-3 (rouge)** — un achat (débit) passé à la main avec son `TXN` n'est pas réécrit par sa règle.
- **AC-4 (rouge)** — un retrait CHF passé à la main avec son `TXN`, rattaché d'aucun côté : `already_posted`, acceptation refusée.
- **AC-5 (garde)** — la règle reste proposée et s'accepte quand l'écriture : (a) n'a pas d'identifiant ; (b) nomme une autre transaction ; (c) a un autre montant ; (d) a le sens contraire ; (e) est sur un autre compte du plan ; (f) est contre-passée. Un cas par ligne, chacun à un seul écart de l'AC-1.
- **AC-6 (rouge)** — deux ventes nomment la transaction : la plus proche par date est rendue ; à égalité, la plus ancienne ; même identifiant à la revue et à l'acceptation.
- **AC-7 (garde)** — un encaissement `Website Payment` et sa vente : toujours `link_entry`, qui s'accepte.
- **AC-8 (rouge)** — vente du 30 décembre, paiement du 2 janvier dans l'exercice suivant : `already_posted`.

**Wise** (`wise_reconciliation_e2e.rs`)

- **AC-9 (rouge)** — un virement reçu `TRANSFER-…` qu'une règle reconnaît et une ligne `CARD-…` simple, chacun déjà passé à la main avec son identifiant : `already_posted`, règle refusée, rattachement accepté.
- **AC-10 (rouge)** — un frais `FEE-TRANSFER-…` passé à la main avec son identifiant n'est pas réécrit.
- **AC-11 (rouge)** — une écriture non liée V nomme un virement, et une autre écriture, sans nom, rapprochée de la banque, est dans la fenêtre de cinq jours : la revue rend `already_posted` vers V ; un `link_entry` forgé vers l'autre rend `PROVIDER_PROPOSAL_STALE`, `entry_changed`.

**Stripe** (`stripe_reconciliation_e2e.rs`)

- **AC-12 (rouge)** — un versement passé à la main avec son `po_…`, non rattaché : `already_posted`, acceptation refusée. **(garde)** : charge et vente rattachées comme avant.

**Purs** (`provider_review.rs`)

- **AC-13** — l'ordre de D2 : non liée qui nomme avant repli prudent, après une écriture de l'autre côté qui nomme ; une non liée sans nom ne rend rien ; transaction sans clé, rien.

**Coût et isolement**

- **AC-14 (garde)** — `cout_de_la_revue_600_transactions_600_ecritures` reste sous sa borne ; variante de même taille en `General Payment` avec règle : 600 `already_posted`, même borne. Durées avant et après au Change Log.
- **AC-15 (garde)** — une écriture d'une autre société, même identifiant et même montant, ne retient rien.

**Écran**

- **AC-16** — `frontend/tests/e2e/paypal-import.spec.ts` : le scénario de l'AC-1, jusqu'au rattachement par la fenêtre. Capture de la ligne (recette visuelle).
- **AC-17** — les trois clés dans les quatre langues, textes de repli alignés.

**Mutations à jouer** : (a) retirer le rang 2 de l'acceptation seule ; (b) de la revue seule (si D3 est tenue, (a) et (b) ne s'isolent plus : le dire) ; (c) retirer `!linked` ; (d) retirer la comparaison du mouvement ; (e) admettre le repli prudent sur une non liée ; (f) inverser les rangs 2 et 3 ; (g) rendre à `accept_link_entry` l'ancienne présélection.

**Tests existants** : à la lecture, aucun ne devrait changer d'attente. Les écritures à la main non liées de `retrait_jamais_ecrit_reste_propose` et `partielle_traitee_a_la_main_par_l_api` ne portent aucun identifiant ; `ecriture_a_la_main_citant_un_identifiant_n_est_pas_une_vente` cite un identifiant qu'aucune ligne ne porte. Le doc-comment du premier (« l'angle mort assumé de la fiche ») se récrit. Si un autre rougit, s'arrêter et le dire.

## Tâches

- **T1** — tests rouges, sortie rouge gardée, commit.
- **T2** — RL : `posted_elsewhere_for_page` rend aussi les écritures non liées.
- **T3** — PR : index des noms, rang 2, doc de `REVIEW_ALREADY_POSTED`, `entry_names`, `first_naming_entry`, `ReviewInput::already_posted`.
- **T4** — PA : la fonction unique et ses trois appelants ; retrait de `find_posted_elsewhere` ; docs de `rejudge_writing` et `accept_link_entry`.
- **T5** — textes (D6), quatre langues.
- **T6** — manuel et `docs/api-external.md` (ci-dessous).
- **T7** — grep du symptôme, mutations, gate complet (RL est un repository de `kesh-db` : gate complet même en cours de boucle), E2E, captures.

**Grep du symptôme** : `rapprochée de l'autre côté`, `autre côté y est rattaché`, `pas encore rattach`, `n'est pas vue`, `find_posted_elsewhere`, `already_posted`, `déjà comptabilis` — code, tests, quatre langues, manuel, guide de l'API.

## Manuel (règles visibles)

Fichier : `docs/manual/fr/chapitres/utilisateur/comptes-prestataires.tex`. ⚠️ La 77-10b le réécrit (branche `docs/77-10b-prestataires-paiement`, `1db3840b1`). **Si elle entre dans `main` avant le développement, partir de son texte** ; sinon, corriger l'ancien texte et reporter dans le sien.

- R1. Une écriture passée à la main, pas encore rattachée, est reconnue si son libellé nomme la transaction, sur le même compte, au même montant et dans le même sens. → remplace « Une écriture […] pas encore rattachée n'est pas vue » (texte actuel l. 55, 141 et 209 ; R055 de la 77-10b) et ajuste la liste des conditions (R046).
- R2. Sans identifiant au libellé, ou d'un autre montant, elle n'est pas vue : rattachez-la avant d'accepter la revue.
- R3. Si l'écriture trouvée n'est pas la bonne, corrigez son libellé ou contre-passez-la.
- R4. Le frais PayPal n'est jamais reconnu : rattachez-le avant d'accepter (selon Q1).
- Consigne « Proposition de genre *Règle* : ne l'acceptez pas » (R062) : ne vaut plus que pour une vente sans identifiant.
- L'avertissement « cherchez si la vente est déjà aux livres » (R059) reste.

`docs/api-external.md` : l. 1642 (PayPal), 2006 (Wise), 2024 (Stripe) et 4089 (table des codes) décrivent la condition « rapprochée d'une transaction d'un autre compte bancaire » ; y ajouter la seconde forme.

## Recoupements

- **77-10b** : même chapitre du manuel, ci-dessus.
- **Code** : parmi les branches locales et poussées non fusionnées, aucune en cours ne modifie PR, `paypal.rs`, PA, W ou RL ; les seules qui apparaissent sont des branches de stories déjà publiées. À recontrôler au développement.
- **Catalogues, `sprint-status.yaml`, `api-external.md`** : fichiers communs, garder les deux côtés.
- **Contributeur** : PA et W ont été touchés par ses epics de TVA ; l'annoncer par la synchronisation. Aucune ligne de TVA n'est modifiée ici.

## Angles morts assumés

- **Vente sans identifiant, ou d'un autre montant** (nette de frais, par exemple) : invisible, comme le dit l'issue.
- **Vente rattachée par erreur à une autre transaction du même compte** : elle n'est plus « rapprochée de rien ». Kesh proposera la règle pour la transaction qu'elle nomme. L'étendre obligerait à distinguer l'écriture de frais PayPal, qui porte le `TXN` du paiement. À confirmer en validation.
- **Frais PayPal du même montant que le paiement**, passés à la main avec son `TXN` : pris pour l'écriture du paiement. Sans exemple connu.
- **Écriture saisie pendant l'acceptation** : la saisie au journal ne prend pas le verrou du compte bancaire ; une écriture validée après la lecture n'est pas vue.
- **Doublons déjà écrits** : le correctif ne les répare pas. Ils se cherchent au journal par l'identifiant (deux écritures portant le même `TXN`), et l'écriture en trop se défait en annulant le rapprochement. À dire dans les notes de version.

## Questions pour « main »

- **Q1 — Frais PayPal passés à la main.** `Frais TXN <id>` n'est pas reconnu : accepter la proposition compte la charge deux fois. Même nature que #2302, mais la règle de nommage devrait changer. Recommandation : issue séparée, ce correctif gardant la règle existante.
- **Q2 — Signalement ⚠️.** Le guide de l'API décrit la condition que l'on élargit : une ligne `rule` devient `already_posted`. Aucun champ ni code ne change, et la v0.30.0 porte déjà des migrations. Recommandation : le dire en ⚠️ dans les notes.

## Notes de version

> **PayPal, Wise, Stripe : une transaction déjà passée au journal n'est plus écrite une seconde fois** (#2302). Quand une écriture porte l'identifiant de la transaction, sur le même compte et pour le même montant, Kesh la reconnaît même si elle n'est pas encore rattachée : la ligne passe *À examiner*, « Déjà comptabilisée », et l'acceptation est refusée. Avant, une règle d'affectation pouvait compter une vente deux fois sans avertissement. Pour contrôler vos livres, cherchez au journal les identifiants portés par deux écritures ; annulez le rapprochement de celle qui est en trop.

## Change Log

- 2026-12-27 — fiche rédigée (Opus 5.6), par lecture du code à `d739ad788`.

## Dev Agent Record

*À remplir au développement.*
