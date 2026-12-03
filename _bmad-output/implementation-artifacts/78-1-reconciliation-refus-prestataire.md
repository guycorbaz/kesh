# Story 78-1-reconciliation-refus-prestataire : la réconciliation générique refuse le solde d'un prestataire (#1468)

Status: ready-for-dev

## Story

En tant que **comptable qui pilote Kesh par l'API ou par un script**,
je veux que **la réconciliation générique refuse le solde d'un compte PayPal, Wise ou Stripe**, comme le fait déjà l'écran,
afin que **toute transaction d'un prestataire passe par la revue du prestataire** et que la piste de contrôle ne soit pas contournée.

- Issue : [#1468](https://github.com/guycorbaz/kesh/issues/1468) (**P2**, piste de contrôle). **Epic 78**, release visée v0.23.1 (milestone à confirmer par le Project Lead).
- **Aucune migration, aucune rupture du contrat de l'API** : un refus de plus sur des appels que l'écran ne fait jamais (`withoutProviders`, 38-11d). Release `c`.
- Modules touchés : `kesh-api` seul (`routes/reconciliation.rs`, tests d'intégration, `docs/api-external.md`). Ni `kesh-db`, ni frontend, ni i18n.
- **Pas de recoupement avec la release en cours** : aucun epic ouvert ne touche `routes/reconciliation.rs` (Epic 75 : relevé manuel, autre code). **#1033 est dans le même fichier : ne pas la mener en parallèle.**

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Le défaut existe encore. Lignes lues dans `crates/kesh-api/src/routes/reconciliation.rs` :

- `get_proposals` (l. 1092) : lit le compte à l. 1112 (`find_by_id_for_company`), refuse l'archivé, **aucun** refus d'un prestataire.
- `post_accept` (l. 1712) : lit le compte à l. 1845, refuse l'archivé, puis le **clos** (l. 1858 : `closed_account_failed`, `200`, tout le lot en `failed[]`). **Aucun** refus d'un prestataire. Le lot dispatche ensuite, par `accept_one` (l. ~2190), vers `accept_one_invoice` (l. 2604), `accept_one_split` (l. 3782), `accept_one_rule` (l. 4223), `accept_one_supplier_invoice` (l. 3558) et les deux règlements groupés (`reconciliation_group.rs`, l. 169 et 193).
- `post_reject` (l. 4772) : même pré-vol (l. 4801), même branche « clos » (l. 4811), aucun refus d'un prestataire.
- `post_manual` (l. 5167) et `post_split` (l. 5596) : compte lu l. 5202 et l. 5662, « archivé » puis « clos » (`409 BANK_ACCOUNT_CLOSED`), aucun refus d'un prestataire.
- **Le seul refus existant** est celui de la proposition « facture fournisseur » : `DbError::BankAccountIsProvider`, levé par `pay_in_tx_as` (`kesh-db`, `supplier_invoices.rs` l. ~2595) et rendu en `FailedProposal` à l. 3457-3461 (`BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`).
- **Le modèle à copier** : `bank_imports::refuse_provider_account` (`routes/bank_imports.rs` l. 75-87) : `account.provider_settings.is_provider()` → `DbError::BankAccountIsProvider`, après « archivé » et « clos ». Le règlement d'une facture client (`invoice_settlements_write.rs` l. 234) et `payment_batches.rs` l. 197 refusent déjà de même. Le code et sa correspondance HTTP `409` existent (`errors.rs` l. 5354).
- `docs/api-external.md` l. 1173 le dit en toutes lettres comme **angle mort** (« ⚠️ Angle mort, comme la carte de crédit… »), et l. 1237 (Stripe) renvoie aux « six refus » de PayPal ; la section Wise (l. 1189) suit.

### Le piège : le rattachement ne doit PAS être refusé

L'issue range le « rattachement d'une transaction à un règlement (29-8) » parmi les chemins non gardés. **Le refuser casserait les pages de prestataire** : `ProviderReviewPage.svelte` importe `LinkSettlementModal` (l. 50), qui appelle `link-candidates`, `link`, `entry-candidates` et `link-entry` du module `reconciliation` sur un compte PayPal, Wise ou Stripe ; le manuel renvoie lui-même l'utilisateur de Wise vers *Rattacher à une écriture existante*. Ces routes passent par `link_preflight` (l. 6612, utilisé aux l. 6678, 6779, 6948, 7069 et par `reconciliation_group.rs` l. 854). **La garde ne se pose donc jamais dans `link_preflight`.** Les pages de prestataire ont leur propre acceptation (`provider_accept.rs`, qui n'appelle aucun `accept_one_*` générique : elle n'emploie que `closed_account_failed`, l. 1210 et 1413), qui n'est pas touchée.

## Décisions

- **D1 — Une garde au pré-vol, non une garde par chemin.** Comme le compte clos (28-4a), le refus se pose une fois, au pré-vol de chaque route qui écrit ou propose, juste après « archivé » et « clos », sur la ligne déjà lue (`ba_check` / `bank_account`) : `account.provider_settings.is_provider()`. Il couvre d'un coup les cinq formes d'acceptation (« facture », « fournisseur », « ventilée », « règle », règlements groupés), qui passent toutes par `post_accept`. Aucune lecture de plus, aucun verrou de plus.
- **D2 — Refus de lot : `failed[]`, `200`** (§ *Pattern batch*). `post_accept` et `post_reject` rendent **une `FailedProposal` par transaction**, `error_code = "BANK_ACCOUNT_IS_PROVIDER"` (constante), `details = { "bankAccountId": n }`, identifiant métier = `bankTransactionId`, jamais l'indice. Aucune `AppError` globale : le refus est propre au compte, pas au corps de la requête. Même forme que `closed_account_failed`, **dont on tire un assistant commun** paramétré par le code (DRY), sans copier la fonction.
- **D3 — Refus à la pièce : `409 BANK_ACCOUNT_IS_PROVIDER`.** `get_proposals`, `post_manual`, `post_split` : `AppError::Database(DbError::BankAccountIsProvider { bank_account_id })`, exactement ce que rend `refuse_provider_account` ; on **réemploie** cette fonction (la passer en `pub(super)` / la déplacer à un endroit commun) plutôt que d'en écrire une seconde.
- **D4 — Les trois prestataires d'un coup.** `is_provider()` couvre PayPal, Wise et Stripe ; le titre de l'issue dit PayPal, la règle vaut pour tous (`api-external.md` l. 1237 : « les six refus de PayPal valent pour lui »).
- **D5 — Inventaire clos des routes du module, chacune classée** (§ *Inventorier les sites non résolus*). Le développeur le dresse par `grep -n "pub async fn\|pub(super) async fn" routes/reconciliation.rs routes/reconciliation_group.rs`, et le consigne au Dev Agent Record :

  | Route | Décision |
  |---|---|
  | `get_proposals`, `post_accept` (toutes variantes), `post_reject`, `post_manual`, `post_split` | **refusées** (D1 à D3) |
  | `get_link_candidates`, `post_link_transaction`, `get_entry_candidates`, `post_link_entry`, `group-candidates` | **autorisées** : employées par la revue des prestataires (piège ci-dessus) |
  | `post_cancel_reconciliation`, `post_unreject_transaction` | **autorisées** : on doit pouvoir défaire ce que la revue du prestataire a fait |
  | `get_reconciliation_transaction` (lecture) | **autorisée**, à confirmer par grep des appelants frontend |

  `post_reject` est **proposé** refusé, pour la cohérence avec `get_proposals` (rien à écarter de ce qui n'est pas proposé) ; il n'écrit pas dans les livres. Si un appelant des pages de prestataire s'avère l'employer, il passe en « autorisée » et la décision se réécrit ici.
- **D6 — Ordre des refus.** archivé (`404`) → clos → **prestataire** → compte non configuré. Un compte clos reste `BANK_ACCOUNT_CLOSED`.
- **D7 — Rien n'est écrit sur refus** : ni écriture, ni trace d'audit, ni changement de statut ; les transactions restent en attente.

## Critères d'acceptation

1. **AC-1** — `POST /reconciliation/accept` sur le compte d'un prestataire (PayPal, Wise, Stripe), avec une proposition de chaque forme (`invoice`, `supplier_invoice`, `split`, `rule`, règlement groupé client, règlement groupé fournisseur) : `200`, `accepted: []`, une entrée de `failed[]` par transaction, `error_code = BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`. Aucune écriture, aucune ligne d'audit ; transactions toujours `pending` ; factures inchangées (statut, `version`).
2. **AC-2** — `POST /reconciliation/reject` sur un tel compte : même `failed[]`, `200`, rien d'écrit.
3. **AC-3** — `POST /reconciliation/manual`, `POST /reconciliation/split` et `GET /reconciliation/proposals` sur un tel compte : `409 BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`, rien d'écrit.
4. **AC-4 (ordre)** — un compte prestataire **clos** rend `BANK_ACCOUNT_CLOSED` (pas le refus du prestataire) ; un compte **archivé** reste `404`. Une transaction d'un autre compte n'est pas atteinte.
5. **AC-5 (non-régression, la moitié qui compte)** — sur un compte bancaire ordinaire, **aucun** de ces appels ne change de réponse ; sur un compte de prestataire, `link-candidates`, `link`, `entry-candidates`, `link-entry`, `cancel` et `unreject` **restent acceptés** (au moins un test par route), et l'acceptation propre aux prestataires (`provider_accept`) est inchangée.
6. **AC-6 (pattern batch)** — aucune erreur propre à une proposition n'est une `AppError` globale ; l'identifiant de `FailedProposal` est `bankTransactionId`, le code une constante, pas d'`unreachable!()` (§ *Pattern batch*, références `accept_one_invoice`, `accept_one_split`, `accept_one_rule`).
7. **AC-7 (DRY)** — une seule fonction de refus de prestataire (réemploi de `refuse_provider_account`) et un seul assistant de `failed[]` pour « clos » et « prestataire ».
8. **AC-8 (documentation)** — `docs/api-external.md` : l'angle mort de PayPal (l. 1173) est **réécrit** : la liste des routes refusées s'allonge, le rattachement et l'annulation sont dits autorisés avec leur motif ; les sections Wise (l. 1189) et Stripe (l. 1237) restent cohérentes (« six refus » recomptés depuis la liste, jeton `six` greppé). Aucune mention « depuis la version X » ajoutée au corps.

## Tests à écrire, en rouge d'abord

Dans `crates/kesh-api/tests/reconciliation_e2e.rs` (fixture `setup_301b`, qui pose déjà `provider = 'paypal'` par `UPDATE`, l. ~10960 ; modèle : `accepting_a_supplier_invoice_on_a_provider_account_is_refused_by_name`). Chaque test est **vu rouge sur `origin/main`** avant le correctif, journal cité au Dev Agent Record.

1. `accept_*_on_a_provider_account_is_refused_by_name` — un test par forme (AC-1), paramétré sur `paypal`, `wise`, `stripe` (`provider_account` rempli selon la contrainte de la table).
2. `reject_on_a_provider_account_is_refused_by_name` (AC-2).
3. `manual_split_and_proposals_on_a_provider_account_are_409` (AC-3), avec assertion « rien d'écrit » (comptage `journal_entries`, `audit_log`, statut des transactions).
4. `closed_provider_account_keeps_bank_account_closed` (AC-4).
5. `ordinary_bank_account_is_unaffected` — le même parcours sur un compte ordinaire, vert avant **et** après.
6. `link_cancel_unreject_stay_allowed_on_a_provider_account` (AC-5), vert avant et après : c'est la sonde qui rougirait si la garde était posée dans `link_preflight`.
7. Un test unitaire de l'assistant commun de `failed[]` (code, `details`, ordre des ids).

## Mutations à jouer (Rust, `cargo-mutants` ou main, restaurer puis **toucher le fichier** : cargo garde le binaire muté)

- **M1** — retirer la garde de `post_accept` → les tests AC-1 rougissent (un par forme).
- **M2** — placer la garde **dans `link_preflight`** → le test 6 rougit (preuve que l'emplacement compte).
- **M3** — inverser `is_provider()` (`!`) → le test 5 (compte ordinaire) et les tests AC-1 rougissent.
- **M4** — rendre le lot en `AppError` globale (`?` au lieu de `failed[]`) → AC-1 rougit sur le `200`.
- **M5** — changer la constante du code (`BANK_ACCOUNT_IS_PROVIDER` → autre) → rougit.
- **M6** — placer la garde **avant** « clos » → AC-4 rougit.
- **M7** — retirer la garde de `post_manual`, puis de `post_split`, `post_reject`, `get_proposals` (une mutation chacune) → un test rougit à chaque fois ; sinon le test manque.

## Tâches

- [ ] Branche de travail `story/78-1-reconciliation-refus-prestataire` depuis `epic/78-bugs-simples` ; rouge d'abord (tests 1 à 7 sur `origin/main`).
- [ ] Assistant commun `failed[]` + réemploi de `refuse_provider_account` (AC-7).
- [ ] Gardes de `get_proposals`, `post_accept`, `post_reject`, `post_manual`, `post_split` (D1 à D3, D6).
- [ ] Inventaire D5 au Dev Agent Record, grep des appelants frontend de chaque route classée « autorisée » (`grep -rn "reconciliation/" frontend/src`).
- [ ] Mutations M1 à M7, résultats au Dev Agent Record.
- [ ] `docs/api-external.md` (AC-8).
- [ ] Gate ciblé en cours (`cargo fmt`, `clippy`, `nextest -E 'binary(reconciliation_e2e)'`) ; gate complet et E2E au passage en `review` ou à la clôture (consignes `e35-dev-commun.md`).

## Manuel et captures

- **Manuel FR : aucun changement attendu.** La règle visible (l'écran n'offre pas ces comptes, leur relevé passe par la page du prestataire) y est déjà écrite (§ PayPal, Wise, Stripe) ; le comportement ajouté ne concerne que l'API. À **vérifier par grep** (`pdftotext` du PDF aplati, `grep -n -i "réconciliation" ... | grep -i "paypal\|wise\|stripe"`) qu'aucune phrase ne dit l'inverse ; sinon la corriger, en phrases de 25 mots au plus et sans « depuis la version X ». Les manuels DE, IT, EN ne sont pas touchés par ce changement.
- **Captures : aucune**, aucun contrôle visible ne change (dit ici, en application de § *Recette visuelle*).

## Notes de version

- (API) La réconciliation générique refuse désormais le solde d'un compte PayPal, Wise ou Stripe : `409 BANK_ACCOUNT_IS_PROVIDER` pour les propositions, la saisie manuelle et l'éclatement ; une entrée de `failed[]` du même code pour l'acceptation et le rejet par lot. Le rattachement et l'annulation restent permis. L'écran ne propose déjà pas ces comptes : seuls les scripts sont concernés.

## Points à confirmer par le Project Lead

- Le rattachement (29-8) et l'annulation restent **autorisés** sur un compte de prestataire (D5), contrairement à ce que dit l'issue : l'interdire casserait la revue des prestataires. Sinon, il faudrait une route de rattachement propre aux prestataires : story à part.
- `post_reject` refusé (D5, proposition).

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), défaut revérifié au code de `origin/main` (v0.23.0). Validation à lancer (§ *Review Iteration Rule*).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
