# Story 78-1-reconciliation-refus-prestataire : la réconciliation générique refuse le solde d'un prestataire (#1468)

Status: drafted — validation suspendue au 2026-12-03 (recyclage, voir Change Log)

## Story

En tant que **comptable qui pilote Kesh par l'API ou par un script**,
je veux que **la réconciliation générique refuse le solde d'un compte PayPal, Wise ou Stripe**, comme le fait déjà l'écran,
afin que **toute transaction d'un prestataire passe par la revue du prestataire** et que la piste de contrôle ne soit pas contournée.

- Issue : [#1468](https://github.com/guycorbaz/kesh/issues/1468) (**P2**, piste de contrôle). **Epic 78**, release visée à confirmer par le Project Lead (voir § *Question au Project Lead* : trois lectures possibles).
- **Aucune migration.** Le correctif refuse des appels que l'écran ne fait jamais (`withoutProviders`, 38-11d), mais que l'API acceptait : la numérotation de la release n'est pas tranchée ici.
- Modules touchés : `kesh-api` (`routes/reconciliation.rs`, `routes/reconciliation_group.rs`, tests d'intégration), `docs/api-external.md` et le manuel FR (`docs/manual/fr/user-manual.tex`). Ni `kesh-db`, ni frontend, ni i18n.
- **Pas de recoupement avec la release en cours** : aucun epic ouvert ne touche `routes/reconciliation.rs` (Epic 75 : relevé manuel, autre code). **#1033 est dans le même fichier : ne pas la mener en parallèle.**

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Le défaut existe encore. Lignes lues dans `crates/kesh-api/src/routes/reconciliation.rs` :

- `get_proposals` (l. 1092) : lit le compte à l. 1112 (`find_by_id_for_company`), refuse l'archivé, **aucun** refus d'un prestataire.
- `post_accept` (l. 1712) : lit le compte à l. 1845, refuse l'archivé, puis le **clos** (l. 1858 : `closed_account_failed`, `200`, tout le lot en `failed[]`). **Aucun** refus d'un prestataire, et **aucun refus « non configuré »** au pré-vol (l. 1840-1870). Le lot dispatche ensuite, par `accept_one` (l. 2211), vers `accept_one_invoice` (l. 2604), `accept_one_split` (l. 3782), `accept_one_rule` (l. 4223), `accept_one_supplier_invoice` (l. 3558) et les deux règlements groupés (`reconciliation_group.rs`, l. 169 et 193).
- `post_reject` (l. 4772) : même pré-vol (l. 4801-4830), même branche « clos » (l. 4811), aucun refus d'un prestataire, aucun refus « non configuré ».
- `post_manual` (l. 5167) et `post_split` (l. 5596) : compte lu l. 5202 et l. 5662, « archivé » puis « clos » (`409 BANK_ACCOUNT_CLOSED`), puis « non configuré » (l. 5222 et 5672) ; aucun refus d'un prestataire.
- **Le seul refus existant** est celui de la proposition « facture fournisseur » : `DbError::BankAccountIsProvider`, levé par `pay_in_tx_as` (`kesh-db`, `supplier_invoices.rs` l. ~2595) et rendu en `FailedProposal` à l. 3457-3461 (`BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`). **La forme `supplier_invoice` est donc déjà refusée sur `main`** : son test d'AC-1 est vert avant le correctif (voir § *Tests*).
- **Le modèle à copier** : `bank_imports::refuse_provider_account` (`routes/bank_imports.rs` l. 75-87) : `account.provider_settings.is_provider()` → `DbError::BankAccountIsProvider`, après « archivé » et « clos ». Le règlement d'une facture client (`invoice_settlements_write.rs` l. 234) et `payment_batches.rs` l. 197 refusent déjà de même. Le code et sa correspondance HTTP `409` existent (`errors.rs` l. 5354).
- `docs/api-external.md` l. 1173 le dit en toutes lettres comme **angle mort** (« ⚠️ Angle mort, comme la carte de crédit… »), et l. 1237 (Stripe) renvoie aux « six refus » de PayPal ; la section Wise (l. 1189) dit « mêmes chemins et mêmes angles morts », formule à réécrire.

### Le piège : le rattachement ne doit PAS être refusé

L'issue range le « rattachement d'une transaction à un règlement (29-8) » parmi les chemins non gardés. **Le refuser casserait les pages de prestataire** : `ProviderReviewPage.svelte` importe `LinkSettlementModal` (l. 50), qui appelle `link-candidates`, `link`, `entry-candidates` et `link-entry` du module `reconciliation` sur un compte PayPal, Wise ou Stripe ; le manuel renvoie lui-même l'utilisateur de Wise vers *Rattacher à une écriture existante*. Ces routes passent par `link_preflight` (l. 6612, utilisé aux l. 6678, 6779, 6948, 7069 et par `reconciliation_group.rs` l. 854, dans `get_group_candidates`). **La garde ne se pose donc jamais dans `link_preflight`.** Les pages de prestataire ont leur propre acceptation (`provider_accept.rs`, qui n'appelle aucun `accept_one_*` générique ; elle emploie `closed_account_failed` aux l. 112, 1210 et 1413, appels à garder intacts, voir D2), qui n'est pas touchée.

## Décisions

- **D1 — Une garde au pré-vol, non une garde par chemin.** Comme le compte clos (28-4a), le refus se pose une fois, au pré-vol de chaque route qui écrit ou propose, juste après « archivé » et « clos » (**sauf `get_proposals`**, qui ne refuse pas le compte clos, et **`get_group_candidates`**, dont `link_preflight` refuse déjà archivé et clos : voir D6), sur la ligne déjà lue (`ba_check` / `bank_account`) : `account.provider_settings.is_provider()`. Il couvre d'un coup les cinq formes d'acceptation (« facture », « fournisseur », « ventilée », « règle », règlements groupés), qui passent toutes par `post_accept`. **Aucune lecture de plus, aucun verrou de plus, sauf pour `get_group_candidates`** : `link_preflight` rend `(i64, String)`, non la ligne `BankAccount`, et sa signature ne change pas (elle sert quatre routes autorisées). Cette route **relit le compte par `find_by_id_for_company`, après `link_preflight`**, puis juge la ligne.
- **D2 — Refus de lot : `failed[]`, `200`** (§ *Pattern batch*). `post_accept` et `post_reject` rendent **une `FailedProposal` par transaction**, `error_code = "BANK_ACCOUNT_IS_PROVIDER"` (constante), `details = { "bankAccountId": n }`, identifiant métier = `bankTransactionId`, jamais l'indice. Aucune `AppError` globale : le refus est propre au compte, pas au corps de la requête. Même forme que `closed_account_failed`, **dont on tire un assistant commun** paramétré par le code (DRY), sans copier la fonction. **L'assistant garde l'ordre reçu** : c'est `post_reject` qui trie les identifiants (`sorted_ids`) avant de l'appeler, `post_accept` suit l'ordre du corps. `closed_account_failed` a d'autres appelants : `provider_accept.rs` (l. 112, 1210, 1413) et `stripe.rs` (import l. 58, appel l. 434). **Tous ses appelants restent intacts** : elle subsiste comme enveloppe fine de l'assistant (signature inchangée), sans quoi tous ces appels sont mis à jour dans le même patch ; `provider_accept` et `stripe.rs` ne sont pas touchés pour le reste.
- **D3 — Refus à la pièce : `409 BANK_ACCOUNT_IS_PROVIDER`.** `get_proposals`, `get_group_candidates`, `post_manual`, `post_split` : `AppError::Database(DbError::BankAccountIsProvider { bank_account_id })`, exactement ce que rend `refuse_provider_account` ; on **réemploie** cette fonction, déjà `pub(crate)` (`bank_imports.rs` l. 75) : `super::bank_imports::refuse_provider_account(&ba_check)?`, sans en écrire une seconde. Le message du 409 (`errors.rs` l. 5354 et suivantes : « relevé bancaire », « règlement de facture ») convient à peu près à ces routes : **on le garde tel quel**, sans toucher à l'i18n.
- **D3-bis — Défense en profondeur conservée.** La branche de `reconciliation.rs` l. 3457-3461 (rendu de `BankAccountIsProvider` en `FailedProposal` pour la forme `supplier_invoice`) et la garde de `pay_in_tx_as` **restent, sans modification** : `pay_in_tx_as` est aussi appelée par `/supplier-invoices/{id}/pay` et par `/payment-batches`, et la branche reste la seconde ligne de défense du lot d'acceptation. Elles deviennent inatteignables par `/accept` ; cela est voulu, et un commentaire le dit. Rien n'est retiré.
- **D4 — Les trois prestataires d'un coup.** `is_provider()` couvre PayPal, Wise et Stripe ; le titre de l'issue dit PayPal, la règle vaut pour tous (`api-external.md` l. 1237 : « les six refus de PayPal valent pour lui »). La garde vaut **pour toute devise** : le qualificatif « en CHF » de `api-external.md` l. 1173 (et « en francs » du manuel) disparaît à la réécriture.
- **D5 — Inventaire clos des routes du module, chacune classée** (§ *Inventorier les sites non résolus*). Le développeur le dresse **depuis la table des routes de `lib.rs`** (l. 1101-1168, 13 routes de réconciliation), non par un `grep pub async fn` qui ramasse aussi des fonctions auxiliaires (`link_preflight`, `bank_account_of_transaction`, `accept_one_*_group`, `group_view_fields`), et le consigne au Dev Agent Record. Le tableau route par route (classe, ordre des refus, AC, test, mutation) est en § *Tableau route par route* ; la classe en résumé :

  | Route | Décision |
  |---|---|
  | `get_proposals`, `post_accept` (toutes variantes), `post_reject`, `post_manual`, `post_split` | **refusées** (D1 à D3) |
  | `group-candidates` (`get_group_candidates`, `reconciliation_group.rs` l. 854) | **refusée** (409) : `getGroupCandidates` n'est appelé que par `GroupSettlementModal`, monté seulement par `ReconciliationProposals` (écran générique, qui filtre déjà les prestataires par `withoutProviders`) ; `ProviderReviewPage` ne monte que `LinkSettlementModal`. Elle ne sert qu'à préparer le règlement groupé, refusé, et propose sans écrire comme `get_proposals`. La garde se pose dans `get_group_candidates`, après `link_preflight` et une relecture du compte (D1), **jamais dans** `link_preflight`. |
  | `get_link_candidates`, `post_link_transaction`, `get_entry_candidates`, `post_link_entry` | **autorisées** : employées par `LinkSettlementModal`, monté par `ProviderReviewPage` (piège ci-dessus) |
  | `post_cancel_reconciliation`, `post_unreject_transaction` | **autorisées** : `/cancel` défait un rattachement fait par la revue du prestataire, et le chemin manuel que `api-external.md` documente pour Wise (« écriture puis `link-entry` », « Annuler … `/cancel` ») y passe ; `/unreject` débloque les rejets **antérieurs au correctif** (faits par la route générique sur un compte de prestataire, que la revue ne revoit plus). La revue du prestataire ne rejette jamais. |
  | `get_reconciliation_transaction` (lecture) | **autorisée** : appelée par `CancelReconciliationDialog.svelte` (l. 77) avant `cancelReconciliation` ; ce dialogue est monté sur `bank-import/[id]` et `invoices/[id]`, où paraissent les transactions des prestataires (leurs imports créent des lignes `bank_imports`, `provider_imports.rs` l. 775) |
  | les 5 routes de `reconciliation_rules` (`lib.rs` l. 1200, 1204, 1497, 1501) | **hors champ** : sans compte bancaire, employées par les pages de prestataire |

  **Pourquoi `post_reject` est refusé** : la revue d'un prestataire ne lit que `status = 'pending'` (`provider_review.rs` l. 98-99). Un rejet par la route générique fait donc disparaître la transaction de la revue, ce qui contourne la piste de contrôle. Aucune page de prestataire ne rejette : `rejectProposals` n'est appelé que par `ReconciliationProposals`, et il n'existe aucune route de rejet propre aux prestataires. Le refus ne casse donc rien.
- **D6 — Ordre des refus, route par route.**
  - `post_accept`, `post_reject` : archivé (`404`) → clos (`failed[]`, `BANK_ACCOUNT_CLOSED`) → **prestataire** (`failed[]`). Ces deux routes n'ont **pas** de refus « non configuré » au pré-vol.
  - `post_manual`, `post_split` : archivé (`404`) → clos (`409 BANK_ACCOUNT_CLOSED`) → **prestataire** (`409`) → compte non configuré (refus existant de la route).
  - `get_proposals` : archivé (`404`) → **prestataire**. Cette route ne refuse pas le compte clos (l. 1112-1121 ne refusent que l'archivé ; le clos ne sert qu'au filtre de la l. 1164) et n'en refusera pas, sous peine de changer la réponse d'un compte ordinaire (AC-5). Un compte de prestataire **clos** rend donc `409 BANK_ACCOUNT_IS_PROVIDER` sur `/proposals`.
  - `get_group_candidates` : transaction introuvable (`404`) → archivé (`404`) → clos (`BANK_ACCOUNT_CLOSED`) → non configuré (`412`) — ces quatre refus sont ceux de `link_preflight`, inchangé — → relecture du compte → **prestataire** (`409`) → transaction non en attente. **Pour un compte de prestataire non configuré, la route rend donc `412`, non `409`**, contrairement à `/manual` et `/split` ; le test 3 configure le compte (`journal_account_id`) pour atteindre la garde.
- **D7 — Rien n'est écrit sur refus** : ni écriture, ni trace d'audit, ni changement de statut ; les transactions restent en attente.

## Critères d'acceptation

1. **AC-1** — `POST /reconciliation/accept` sur le compte d'un prestataire (PayPal, Wise, Stripe), avec une proposition de chaque forme (`invoice`, `supplier_invoice`, `split`, `rule`, règlement groupé client, règlement groupé fournisseur) : `200`, `accepted: []`, une entrée de `failed[]` par transaction, `error_code = BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`. Aucune écriture, aucune ligne d'audit ; transactions toujours `pending` ; factures inchangées (statut, `version`). **Un lot mêlant `invoice` et `supplier_invoice` rend une seule entrée par transaction** (une seule garde de lot, non une par forme).
2. **AC-2** — `POST /reconciliation/reject` sur un tel compte : même `failed[]` (identifiants triés), `200`, rien d'écrit.
3. **AC-3** — `POST /reconciliation/manual`, `POST /reconciliation/split`, `GET /reconciliation/proposals` et `GET /reconciliation/group-candidates` sur un tel compte (configuré) : `409 BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`, rien d'écrit.
4. **AC-4 (ordre)** — ordre de D6, route par route :
   - sur `accept`, `reject`, `manual`, `split` et `group-candidates`, un compte prestataire **clos** rend `BANK_ACCOUNT_CLOSED` (pas le refus du prestataire) ;
   - sur `GET /proposals`, un compte prestataire **clos** rend `409 BANK_ACCOUNT_IS_PROVIDER` ;
   - un compte prestataire **archivé** reste `404` sur les **six** routes (`accept`, `reject`, `manual`, `split`, `proposals`, `group-candidates`) : le refus du prestataire ne trahit pas l'existence d'un compte archivé (KF-002) ;
   - sur `group-candidates`, un compte prestataire non configuré rend `412`.
   La clause « une transaction d'un autre compte n'est pas atteinte » est **retirée** : elle relève de la portée existante des routes, sans lien avec ce correctif.
5. **AC-5 (non-régression, la moitié qui compte)** — sur un compte bancaire ordinaire, **aucun** de ces appels ne change de réponse ; sur un compte de prestataire, `link-candidates`, `link`, `entry-candidates`, `link-entry`, `cancel`, `unreject` et `GET transactions/{id}` **restent acceptés** (au moins un test par route), et l'acceptation propre aux prestataires (`provider_accept`) est inchangée.
6. **AC-6 (pattern batch)** — aucune erreur propre à une proposition n'est une `AppError` globale ; l'identifiant de `FailedProposal` est `bankTransactionId`, le code une constante, pas d'`unreachable!()` (§ *Pattern batch*, références `accept_one_invoice`, `accept_one_split`, `accept_one_rule`).
7. **AC-7 (DRY)** — une seule fonction de refus de prestataire (réemploi de `refuse_provider_account`) et un seul assistant de `failed[]` pour « clos » et « prestataire ».
8. **AC-8 (documentation et commentaires)** — `docs/api-external.md` mis à jour **partout**, puis grep de propagation (`BANK_ACCOUNT_IS_PROVIDER`, `angle mort`, `\bsix\b`, `en CHF`, `group-candidates`) :
   - l. 1173 : l'angle mort de PayPal est **réécrit** : la liste des routes refusées s'allonge, le rattachement et l'annulation sont dits autorisés avec leur motif ; le qualificatif « en CHF » disparaît (D4) ;
   - l. 1189 (Wise) : la formule « mêmes chemins et mêmes angles morts » est réécrite ; l. 1237 (Stripe) : « six refus » recomptés depuis la liste ;
   - l. 1682, tableau des codes : la ligne `BANK_ACCOUNT_IS_PROVIDER` énumère aussi les routes de réconciliation et la forme `failed[]` de `/accept` et `/reject`, sur le modèle de la ligne `BANK_ACCOUNT_CLOSED` (l. 1729) ;
   - l. 854 : le paragraphe « Compte bancaire clos » reçoit le refus du prestataire, avec son rang dans l'ordre des refus (D6) ;
   - l. 948 : la section `group-candidates` reçoit l'ordre des refus et le `409` ;
   - les sections de `/proposals`, `/manual` et `/split` (à partir de la l. 912 environ) : l'ordre des refus y est écrit.
   - **Ne pas toucher** les « angle mort » des l. 708, 832, 840, 1024, 1128 et 1316 (autres sujets, #568 et voisines), ni l'angle mort de la **carte de crédit** (#1033), qui subsiste.
   - **Commentaires du code devenus faux**, à corriger dans le même patch : `invoice_settlements_write.rs` l. 197-206 (« Même angle mort que la carte (acceptations de la réconciliation) » : ne garder que la carte), `supplier_invoices.rs` l. 2565, et la doc de `bank_imports::refuse_provider_account` (l. 70-74), qui ne cite que les chemins de relevé et doit citer la réconciliation générique. Un commentaire sur D3-bis est ajouté à la branche de la l. 3457.
   - Le marquage suit la manière du document : « ⚠️ **Changement de contrat** » et *(depuis la vX.Y.Z, à fixer au tag)* si le Project Lead retient la lecture `b` ; pas de mention de version dans le corps tant qu'il n'a pas tranché.

## Tableau route par route

Les 13 routes de `lib.rs` (l. 1101-1168), plus les règles. « Rien » = aucune mutation propre à la route. Les tests et mutations sont ceux des sections suivantes.

| Route | Classe | Ordre des refus (D6) | AC | Tests | Mutations |
|---|---|---|---|---|---|
| `GET proposals` | refusée, 409 | archivé 404 → prestataire 409 (pas de clos) | 3, 4, 5 | 3, 4 (clos : 409 prestataire), 5, 8 (archivé) | M7, M8 ; **pas M6** |
| `POST accept` | refusée, `failed[]` 200 | archivé 404 → clos → prestataire | 1, 4, 5, 6, 7 | 1 (cinq formes), 1-bis (`supplier_invoice`, déjà vert), 4, 5, 7, 8, 9 | M1 (cinq formes), M3, M4, M5, M6, M8 |
| `POST reject` | refusée, `failed[]` 200 | archivé 404 → clos → prestataire | 2, 4, 5, 6, 7 | 2 (ids triés), 4, 5, 8 | M3, M5, M6, M7, M8 |
| `POST manual` | refusée, 409 | archivé 404 → clos 409 → prestataire 409 → non configuré | 3, 4, 5 | 3, 4, 5, 8 | M3, M6, M7, M8 |
| `POST split` | refusée, 409 | archivé 404 → clos 409 → prestataire 409 → non configuré | 3, 4, 5 | 3, 4, 5, 8 | M3, M6, M7, M8 |
| `GET group-candidates` | refusée, 409 | introuvable 404 → archivé 404 → clos → non configuré 412 → relecture → prestataire 409 → non en attente | 3, 4 | 3 (compte configuré), 4 (clos, non configuré), 8 (archivé) | M7, M2 (garde dans `link_preflight`) ; pas M6 ni M8 (clos et archivé sont jugés par `link_preflight`) |
| `GET link-candidates` | autorisée | `link_preflight` | 5 | 6 | M2 |
| `POST link` | autorisée | `link_preflight` | 5 | 6 | M2 |
| `GET entry-candidates` | autorisée | `link_preflight` | 5 | 6 | M2 |
| `POST link-entry` | autorisée | `link_preflight` | 5 | 6 (et tests existants cités) | M2 |
| `POST cancel` | autorisée | inchangé | 5 | 6 (et tests existants cités) | rien |
| `POST unreject` | autorisée | inchangé | 5 | 6 | rien |
| `GET transactions/{id}` | autorisée | inchangé | 5 | 6 | rien |
| 5 routes de `reconciliation_rules` | hors champ | sans compte bancaire | — | — | rien |

## Tests à écrire, en rouge d'abord

Dans `crates/kesh-api/tests/reconciliation_e2e.rs` (fixture `setup_301b` ; le test lui-même pose `provider = 'paypal'` par `UPDATE`, l. 10968, la contrainte imposant aussi `is_primary = FALSE` ; modèle : `accepting_a_supplier_invoice_on_a_provider_account_is_refused_by_name`, l. 10953). **Chaque test est vu rouge sur `origin/main` avant le correctif, journal cité au Dev Agent Record, sauf ceux déclarés « vert avant et après » (1-bis, 5, 6) : ceux-là prouvent la non-régression, et le journal le dit.**

1. `accept_*_on_a_provider_account_is_refused_by_name` — un test par forme **sauf `supplier_invoice`** : `invoice`, `split`, `rule`, règlement groupé client, règlement groupé fournisseur (AC-1), paramétré sur `paypal`, `wise`, `stripe` (`provider_account` rempli selon la contrainte de la table). Rouge sur `main`.
   - **1-bis** — la forme `supplier_invoice` : le test existant (l. 10953) est **déjà vert sur `main`**, car `pay_in_tx_as` refuse déjà le prestataire ; il est classé « non-régression » et étendu aux trois prestataires. Il ne prouve pas la nouvelle garde (voir M1, M4, M5).
2. `reject_on_a_provider_account_is_refused_by_name` (AC-2), avec l'assertion « `failed[]` trié » (c'est `post_reject` qui trie).
3. `manual_split_proposals_and_group_candidates_on_a_provider_account_are_409` (AC-3), avec assertion « rien d'écrit » (comptage `journal_entries`, `audit_log`, statut des transactions) ; **le compte est configuré** (`journal_account_id`) pour que `group-candidates` atteigne la garde.
4. `closed_provider_account_keeps_bank_account_closed` (AC-4) : `accept`, `reject`, `manual`, `split` et `group-candidates` rendent `BANK_ACCOUNT_CLOSED` ; **`/proposals` rend `409 BANK_ACCOUNT_IS_PROVIDER`** ; `group-candidates` sur un compte prestataire non configuré rend `412`.
5. `ordinary_bank_account_is_unaffected` — le même parcours sur un compte ordinaire, vert avant **et** après.
6. `link_cancel_unreject_stay_allowed_on_a_provider_account` (AC-5), vert avant et après : c'est la sonde qui rougirait si la garde était posée dans `link_preflight`. Des tests existent déjà pour `link-entry` et `cancel` sur un compte de prestataire (`paypal_reconciliation_e2e.rs` l. 558 et 566 ; `wise_reconciliation_e2e.rs` l. 544 et 554 ; `stripe_reconciliation_e2e.rs` l. 567 et 1508) : on les cite. **Restent à écrire** ceux de `link-candidates`, `link`, `entry-candidates`, `unreject` et `GET transactions/{id}`, qui font rougir M2.
7. Un test unitaire de l'assistant commun de `failed[]` : code, `details`, et **ordre des ids conservé tel que reçu** (l'assistant ne trie pas).
8. `archived_provider_account_stays_404` (AC-4) : un compte prestataire **archivé** rend `404` sur `accept`, `reject`, `manual`, `split`, `proposals` et `group-candidates`, jamais le `409` du prestataire. Rouge si la garde précède « archivé ».
9. `mixed_invoice_and_supplier_invoice_batch_on_a_provider_account` (AC-1) : un lot mêlant `invoice` et `supplier_invoice` rend une seule entrée de `failed[]` par transaction, et rien n'est écrit.

## Mutations à jouer (Rust, `cargo-mutants` ou main, restaurer puis **toucher le fichier** : cargo garde le binaire muté)

- **M1** — retirer la garde de `post_accept` → les tests AC-1 des **cinq formes** rougissent (`invoice`, `split`, `rule`, deux règlements groupés). La forme `supplier_invoice` **ne rougit pas** (la branche de la l. 3457 la garde : D3-bis) ; c'est attendu et noté.
- **M2** — placer la garde **dans `link_preflight`** → le test 6 rougit (preuve que l'emplacement compte).
- **M3** — inverser `is_provider()` (`!`) → le test 5 (compte ordinaire) et les tests AC-1 rougissent.
- **M4** — rendre le lot en `AppError` globale (`?` au lieu de `failed[]`) dans la garde de `post_accept` → AC-1 rougit sur le `200`, pour les cinq formes (pas `supplier_invoice`, déjà gardée par son propre code).
- **M5** — changer la constante du code (`BANK_ACCOUNT_IS_PROVIDER` → autre) **à chaque site d'appel de l'assistant** (`post_accept`, puis `post_reject`, une mutation chacune) → le test correspondant rougit ; l'assistant reçoit le code, il n'en porte pas.
- **M6** — placer la garde **avant** « clos » dans `post_accept`, `post_reject`, `post_manual`, `post_split` → AC-4 rougit (`get_proposals` n'en fait pas partie ; `get_group_candidates` non plus, le clos y étant jugé par `link_preflight`).
- **M7** — retirer la garde de `post_manual`, puis de `post_split`, `post_reject`, `get_proposals`, `get_group_candidates` (une mutation chacune) → un test rougit à chaque fois ; sinon le test manque.
- **M8** — placer la garde **avant « archivé »** dans `post_accept`, `post_reject`, `post_manual`, `post_split` et `get_proposals` (une mutation chacune) → le test 8 rougit (le `409` fuirait l'existence d'un compte archivé, KF-002).

## Tâches

- [ ] Branche de travail `story/78-1-reconciliation-refus-prestataire` depuis `epic/78-bugs-simples` ; rouge d'abord (tests 1 à 9 sur `origin/main`, ceux du « vert avant et après » nommés).
- [ ] Assistant commun `failed[]` + réemploi de `refuse_provider_account` (AC-7) ; `closed_account_failed` et ses appelants (`provider_accept.rs`, `stripe.rs`) intacts.
- [ ] Gardes de `get_proposals`, `post_accept`, `post_reject`, `post_manual`, `post_split`, `get_group_candidates` (D1 à D3, D6) ; branche de la l. 3457 et garde de `pay_in_tx_as` conservées (D3-bis).
- [ ] Inventaire D5 depuis la table des routes de `lib.rs`, au Dev Agent Record, grep des appelants frontend de chaque route classée « autorisée » (`grep -rn "reconciliation/" frontend/src`).
- [ ] Mutations M1 à M8, résultats au Dev Agent Record.
- [ ] `docs/api-external.md` (AC-8, dont la l. 948) ; commentaires du code devenus faux (AC-8) ; manuel FR : réécriture des paragraphes « Angle mort » (l. 3830, Wise ; l. 3955, PayPal).
- [ ] Gate ciblé en cours (`cargo fmt`, `clippy`, `nextest -E 'binary(reconciliation_e2e)'`) ; gate complet et E2E au passage en `review` ou à la clôture (consignes `e35-dev-commun.md`).

## Manuel et captures

- **Manuel FR : deux paragraphes « Angle mort » à réécrire** dans `docs/manual/fr/user-manual.tex`, qui deviennent faux avec le correctif (le PDF aplati, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, porte les mêmes phrases) :
  - l. 3830 (Wise) : « par l'API, la réconciliation générale ne refuse pas un compte Wise en francs » ;
  - l. 3955 (PayPal) : la liste « facture », « ventilée », « règle », règlement groupé, écriture manuelle, éclatement et rattachement.
  - La règle à écrire : le serveur refuse ces chemins, en 409 ou dans `failed[]`, et la transaction passe par la page du prestataire ; le rattachement et l'annulation restent permis ; le refus vaut pour toute devise. Phrases de 25 mots au plus, sans « depuis la version X ».
  - La section Stripe (l. 3970, « ni à l'écran de réconciliation ») reste exacte. Les manuels DE, IT et EN n'ont pas de `.tex` (un README seulement) : rien à faire. Les PDF ne se commitent pas dans la branche (seul le `.tex` change).
- **Captures : aucune**, aucun contrôle visible ne change (dit ici, en application de § *Recette visuelle*).

## Notes de version

- (API) La réconciliation générique refuse désormais le solde d'un compte PayPal, Wise ou Stripe : `409 BANK_ACCOUNT_IS_PROVIDER` pour les propositions, la recherche de candidats de règlement groupé, la saisie manuelle et l'éclatement ; une entrée de `failed[]` du même code pour l'acceptation et le rejet par lot. Le rattachement et l'annulation restent permis. ⚠️ **Changement de contrat** si le Project Lead retient la lecture `b` ou `v2` (voir § *Question au Project Lead*). L'écran ne propose déjà pas ces comptes : seuls les scripts sont concernés.

## Question au Project Lead

Le correctif **refuse des appels qui réussissaient**, et dont le succès était documenté comme un angle mort (`api-external.md` l. 1173). La fiche ne tranche pas.

1. **Comment numéroter cette correction ?** Trois lectures de CLAUDE.md § *Versions de l'API* :
   - **`c`** : le refus est vu comme un simple correctif, sans rupture du contrat ;
   - **v0.24.0 en release `b`**, ⚠️ en tête des notes de version, sans nouvelle version de l'API : correction d'un comportement contraire au contrat documenté ;
   - **rupture, donc `v2`** : le succès de ces appels étant documenté (l. 1173), un refus nouveau peut se lire comme une rupture.

   Recommandation de l'orchestrateur : la **v0.24.0** en release `b`, avec ⚠️ en tête des notes. À fixer au tag.
2. **Votre agent, qui écrit par l'API, appelle-t-il `/reconciliation/accept`, `/manual`, `/split` ou `/reject` sur un compte PayPal, Wise ou Stripe ?** Si oui, son script se casse avec ce correctif.

*Pour information, sans réponse attendue :*

- Le rattachement (29-8) et l'annulation restent **autorisés** sur un compte de prestataire (D5), contrairement à ce que dit l'issue : l'interdire casserait la revue des prestataires. Sinon, il faudrait une route de rattachement propre aux prestataires : story à part.
- `post_reject` et `group-candidates` sont refusés (D5), pour les motifs écrits en D5.

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), défaut revérifié au code de `origin/main` (v0.23.0). Validation à lancer (§ *Review Iteration Rule*).
- 2026-12-03 : validation P1 (Opus) 0/0/5/8, remédiée en un lot :
  - M-1 : `group-candidates` classée « refusée » (409, garde dans `get_group_candidates`), motif corrigé, mutation M7 et test ajoutés ;
  - M-2 : `get_proposals` sorti de l'ordre archivé → clos → prestataire (il ne refuse pas le clos) ; D1, D6, AC-4, M6 et test réécrits ;
  - M-3 : le manuel FR (l. 3830 et 3955) ajouté aux fichiers touchés et aux tâches, règle à écrire dite ;
  - M-4 : AC-8 complété (`api-external.md` l. 854, 1189, 1682, ordres de refus de `/proposals`, `/manual`, `/split`) et grep de propagation ;
  - M-5 : l'affirmation « release `c`, aucune rupture » retirée ; section « Question au Project Lead » ajoutée (`b` recommandée, agent de Guy), marquage ⚠️ prévu ;
  - L-1 : `refuse_provider_account` est déjà `pub(crate)` ; L-2 : `closed_account_failed` et `provider_accept` précisés ;
  - L-3 : motif du refus de `post_reject` réécrit ; L-4 : `get_reconciliation_transaction` classée « autorisée » avec ses appelants ;
  - L-5 : inventaire dressé depuis `lib.rs` (13 routes) et 5 routes de règles classées ; L-6 : l. 10968 et l. 2211 corrigées ;
  - L-7 : tests existants cités ; L-8 : message du 409 gardé tel quel.
- 2026-12-03 : validation P2 (Sonnet) 0/0/4/6, remédiée en un lot :
  - M-1 : la forme `supplier_invoice` classée « déjà verte, non-régression » (test 1-bis) ; M1, M4 et M5 réduites aux cinq autres formes ; test 9 (lot mêlant `invoice` et `supplier_invoice`) ajouté ; D3-bis : la branche de la l. 3457 et la garde de `pay_in_tx_as` restent, en défense en profondeur partagée avec `/pay` et `/payment-batches` ;
  - M-2 : `group-candidates` : relecture du compte par `find_by_id_for_company` après `link_preflight` (D1), ligne propre dans D6, ajoutée à AC-3, AC-4, test 3 (compte configuré), test 4 ; hors champ de M6 et M8 (dit) ; `412` pour un prestataire non configuré ;
  - M-3 : AC-8 complété (`api-external.md` l. 948, grep `en CHF` et `group-candidates`, disparition du qualificatif de devise en D4) ;
  - M-4 : test 8 (prestataire archivé, `404` sur six routes) et mutation M8 (garde avant « archivé ») ajoutés ; clause « autre compte » retirée de AC-4 ;
  - L-1 : `stripe.rs` (l. 58, 434) ajouté aux appelants de `closed_account_failed` ; L-2 : « non configuré » limité à `manual` et `split` ; L-3 : commentaires du code devenus faux ajoutés à AC-8 ; L-4 : `group-candidates` ajoutée aux notes de version ; L-5 : l'assistant garde l'ordre reçu, `post_reject` trie (test 2 et M5 précisés) ; L-6 : question 1 reformulée en trois lectures, recommandation en dernier, deux points marqués « pour information », motif de `unreject` corrigé (rejets antérieurs au correctif) ;
  - ajout du § *Tableau route par route* (classe, ordre des refus, AC, test, mutation), relu contre D1 à D7, AC-1 à AC-8, tests 1 à 9 et M1 à M8.
  - **Signal de recyclage déclaré au Project Lead** : M-2 et M-3 de la P2 sont nés de la remédiation de la P1 (reclassement de `group-candidates` non reporté partout) ; pas de découpage, story d'un seul module.
  - Une passe P3 reste à lancer, avec un autre modèle que la P2.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
- 2026-12-03 : validation P3 (Opus) 0/0/5/10, **non remédiée** (rapport hors dépôt, kesh-gate-logs/nuit-2026-12-03/78-1-validation-P3.md). **Second signal de recyclage** : quatre des cinq MEDIUM naissent de la remédiation de la P2 (tableau route par route, test 8, exclusions de mutations, commentaires d'AC-8, lecture v2). Règle de splitting préventif (CLAUDE.md) : la boucle est **suspendue par l'orchestrateur** et soumise au Project Lead avec deux décisions : (1) la release (c, b en 0.24.0, ou v2 — sous v2 la story est à refaire et bloquée par la CR des versions d'API) ; (2) découper la story (une story zéro sur `accept`/`reject`, puis `manual`/`split`/`proposals`/`group-candidates`) ou la garder avec dérogation. Statut remis à `drafted` : aucun développement avant ces réponses.
