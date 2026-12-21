# Story 111-9 : la réconciliation ne règle jamais une facture client par une transaction de carte de crédit

Status: done

*Fiche rédigée le 2026-12-20, `bmad-create-story`. Epic 111, **sans migration**. Issue **#1033** (P3 ; règlement porté sur un mauvais compte). Code lu sur `kesh-rel0280`. Commits `refs #1033`. Story de queue de l'epic : sort la première si la semaine ne tient pas.*

## Décision de Guy (2026-12-20)

Le dialogue de règlement refuse déjà une carte (`SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`, Story 34-11a2, `kesh-db/src/repositories/invoice_settlements_write.rs:244-246`, 400 `kesh-api/src/errors.rs:7364-7376`). La réconciliation **réutilise cette règle** : elle ne propose pas, et n'accepte pas, le règlement d'une facture client par une transaction de carte.

## Story

En tant que comptable, je veux que le rapprochement d'une transaction de carte de crédit ne puisse jamais solder une facture client, afin qu'un client ne soit jamais crédité sur la dette de ma carte.

## Preuve au code et inventaire clos des chemins qui règlent une facture client par une transaction

Prémisse **vraie** : aucun `account_kind`/`CreditCard` dans `routes/reconciliation.rs`, `routes/reconciliation_group.rs` ni `kesh-db/…/grouped_settlements.rs` (`grep -rn "account_kind\|BankAccountKind"` : seul `invoice_settlements_write.rs` le lit). Le code **sait** l'angle mort : `invoice_settlements_write.rs:207-211` (« ⚠️ Angle mort assumé … ») et le manuel (`comptes-bancaires.tex:71` : « Seule exception, assumée … ») et le guide (`docs/api-external.md:322` : « ⚠️ … reste possible ») le **disent** ; ces trois textes sont à retirer (§ Manuel).

| # | Chemin | Site | Statut |
|---|---|---|---|
| P | proposition « facture » d'un crédit | `get_proposals`, branche crédit : `find_unpaid_invoices_for_window` `routes/reconciliation.rs:~1502` ; `ba_check` (avec `account_kind`, `entities/bank_account.rs:386`) est déjà lu `:1318` | **à fermer** |
| A | acceptation `type: "invoice"` | `accept_one_invoice` `:3102`, lecture du compte bancaire inline `:3334` (le compte **clos** est déjà écarté en amont par le pré-vol de `post_accept`, `:2222-2233`, qui met toutes les propositions en `failed[]`) (`SELECT journal_account_id FROM bank_accounts …`) | **à fermer** |
| G1 | proposition de règlement groupé | `get_group_candidates` `routes/reconciliation_group.rs:935` (famille client) | **à fermer** |
| G2 | acceptation `type: "invoice_group"` | `grouped_settlements::settle_invoices_in_tx` `kesh-db/src/repositories/grouped_settlements.rs:~766` (`SELECT journal_account_id, archived FROM bank_accounts`, `:771-781` : `BankAccountNotConfigured` **puis** `ensure_open_in_tx` → `BankAccountClosed`) | **à fermer** |
| — | `split`, `rule`, `manual`, `link` | contreparties choisies par l'utilisateur, aucune facture client réglée (`accept_one_split` garde déjà le compte client en amont, 15-5b) | hors sujet |
| — | fournisseur (`supplier_invoice`, groupe fournisseur) | un achat par carte est **légitime** (`comptes-bancaires.tex:71`, `credit_card_e2e.rs:1060`) | ne change pas |

## Conception

Le refus est **par proposition** (pattern batch du CLAUDE.md) : une carte porte légitimement des propositions fournisseur dans le même lot ; **aucune `AppError` globale**, `200` avec `failed[]`.

- **Accepter (A, G2)** : jugé **sous le verrou**, à la lecture du compte bancaire déjà faite à ces deux endroits (ajouter `account_kind` aux colonnes lues, aucune requête de plus) ; `CreditCard` → `FailedProposal { error_code: "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD", details: { "bankAccountId": … } }` (**même code que le dialogue**, jamais une chaîne interpolée), identifiant métier = `bank_transaction_id`. **Place exacte, par chemin** (relue au code) : **A** : à la lecture du compte `:3334`, dans `accept_one_invoice` (« clos » est déjà écarté par le pré-vol de lot ; l'ordre à l'intérieur de la proposition est donc sans objet) ; **G2** : dans `settle_invoices_in_tx`, **après** `ensure_open_in_tx` et **avant** `claim_refusal` (`:791`, le compte de banque comme compte de créance d'une facture : le refus de carte est plus précis), donc après « non configuré » et « clos », qui gardent leur ordre existant `:771-781` : aucun réordonnancement des refus existants. **A** : après le refus « non configuré » (`Some((None,))`, `:3343-3348`) : une carte non liée au plan est refusée comme « non configurée », avant « carte » ; un test d'ordre le fige. Pour le groupe : nouvelle variante `GroupRefusal::SettlementAccountIsCreditCard`, traduite par `group_refusal_to_failed_proposal` (`group_refusal_to_failed_proposal`, `reconciliation_group.rs:303`). Le littéral s'écrit sous la forme `error_code: "…"` (lue par la recette des codes, `failed-proposal-label.test.ts`). Pas de pré-vol de lot : un seul rejugement sous verrou suffit (la variante la plus simple).
- **Proposer (P, G1)** : un crédit sur une carte ne reçoit **aucune** candidate facture client (liste vide), sans erreur ; `get_group_candidates` rend la réponse vide (`candidates: []`) pour la famille client d'un compte carte. Même condition lue sur `ba_check.account_kind` (P) et par `link_preflight` étendu d'un `is_credit_card` (G1). **`link_preflight` est défini dans `routes/reconciliation.rs:7381`** (importé par `reconciliation_group.rs:46`) et **sert aussi aux quatre routes de rattachement** (`:7451`, `:7567`, `:7758`, `:7883`) : y ajouter un champ ne doit rien changer à leur comportement (test de non-régression de ces routes).
- Aucun code de `kesh-reconciliation` (`matching.rs`) ne change.

## Question pour Guy

- **Q1 — numéro de release (tranchée par Guy le 2026-12-21, E4 : rupture assumée, ⚠️ et `b`).** La règle ôte un comportement que le manuel et le guide documentaient (« exception assumée »). Selon § *Versions de l'API*, c'est une rupture de contrat documenté : ⚠️ en tête des notes de version, et `b` — alors que l'epic vise une `c` sans migration. Recommandation : **assumer le ⚠️ et laisser Guy trancher le numéro au tag** ; la story sort la première de l'epic si cela gêne (ordre de sortie du kickoff : 111-9 d'abord). Le remboursement reçu sur la carte reste rapprochable par l'**écriture manuelle** (`reconciliation-bancaire.tex:152`).

## Critères d'acceptation

- **AC1** — `POST /reconciliation/accept` `{type: "invoice"}` sur une transaction d'un compte carte : `200`, `accepted: []`, `failed[0].errorCode = "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD"`, `details.bankAccountId`, **rien d'écrit** (ni écriture, ni règlement, ni rapprochement ; transaction toujours `pending`).
- **AC2** — idem pour `{type: "invoice_group"}`.
- **AC3** — lot mixte sur une carte : une proposition `invoice` refusée, une `supplier_invoice` du même lot **acceptée** (200, `accepted` et `failed` renseignés).
- **AC4** — `GET /reconciliation/proposals` d'un compte carte : un crédit n'a aucune candidate facture client ; un débit garde ses candidates fournisseur ; un compte bancaire ordinaire : inchangé.
- **AC5** — `GET /reconciliation/transactions/{id}/group-candidates` : crédit d'une carte → `candidates: []` ; débit → inchangé.
- **AC6** — le dialogue de règlement (`settle_invoice`) est **inchangé** ; un compte bancaire ordinaire règle toujours une facture client (les tests existants restent verts sans changer d'assertion).
- **AC7** — l'écran de réconciliation nomme le refus (libellé du code dans les quatre locales, § Frontend).

## Tâches (tests d'abord)

- [x] **T0** — Recompter l'inventaire (grep ci-dessus) ; confirmer qu'aucun autre appelant de `settle_invoices_in_tx`/`accept_one_invoice` n'existe ; écrire l'écart au Change Log.
- [x] **T1 — Tests rouges** : nouveau binaire `kesh-api/tests/reconciliation_carte_credit_e2e.rs` (montage de `credit_card_e2e.rs` : `ctx.carte(...)`, facture client validée, transaction au crédit) : AC1 à AC5, plus un témoin sur compte bancaire ordinaire (AC6, vert au départ). Rouges par l'écriture du règlement. **Test d'ordre du chemin A** : une proposition dont la transaction porte sur une carte **non liée au plan** rend `BANK_ACCOUNT_NOT_CONFIGURED` (bras `Some((None,))`, `reconciliation.rs:3343-3348`), jamais `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`. Cet état ne se fabrique pas par l'API (`bank_accounts.rs:532` refuse une carte sans compte lié, aucun CHECK SQL ne l'impose) : le test le pose par un `UPDATE bank_accounts SET journal_account_id = NULL` direct, sur une carte créée normalement, et le dit en commentaire.
- [x] **T2** — A : lecture `account_kind` + refus dans `accept_one_invoice`. G2 : `settle_invoices_in_tx` + `GroupRefusal` + mapper ; la variante neuve `GroupRefusal::SettlementAccountIsCreditCard` prend son bras dans `fn rang` (`reconciliation_group.rs:1118`) et sa ligne de table, et `RANGS` passe de 30 à 31 (`:1109`). P : branche crédit de `get_proposals`. G1 : `link_preflight` + `get_group_candidates`.
- [x] **T3 — Frontend** : `failed-proposal-label.ts` (`case 'SETTLEMENT_ACCOUNT_IS_CREDIT_CARD'`), clé `reconciliation-failed-settlement-account-is-credit-card` dans fr-CH, de-CH, it-CH, en-CH, `failed-proposal-label.test.ts` (relever le décompte des codes, `:25`, qui monte de 1 ; le recompter depuis la source), `npm run lint-i18n-ownership`. Aucun contrôle neuf : l'écran affiche déjà `failed[]`.
- [ ] **T4** — Gate complet, E2E complet à la clôture (à venir, par l'orchestrateur sur le serveur d'exécution) ; vérifier que `comptes-bancaires.tex` et `api-external.md` ne promettent plus l'exception (grep « exception, assumée », « reste possible »).
- [x] **T5 — Manuel** (§ Manuel), grep du symptôme : `credit_card`, « carte », « angle mort » sur `crates/`, doc-comments `invoice_settlements_write.rs:207-211` et `:214-219`, fiches.

## Mutations (production)

- **M1** — retirer le refus de `accept_one_invoice` → rouge AC1. **M2** — idem `settle_invoices_in_tx` → AC2. **M3** — refuser aussi les propositions fournisseur d'une carte → rouge AC3. **M4** — retirer le filtre de `get_proposals` → AC4. **M5** — retirer le filtre de `get_group_candidates` → AC5. **M7** (chemin A) — poser le refus de carte **avant** le bras `Some((None,))` d'`accept_one_invoice` → rouge le test d'ordre du chemin A (T1). **M6** (**chemin G2 seulement**, `settle_invoices_in_tx`) — poser le refus de carte **avant** `ensure_open_in_tx` → rouge du test d'ordre (compte carte clos : `BankAccountClosed`). *Non jouable sur le chemin A* : le pré-vol de lot écarte déjà un compte clos, quel que soit le rang du refus de carte ; M6 n'y est pas déclarée.

## Manuel

Une fois, `comptes-bancaires.tex:71` (« Où elle est proposée ») : retirer « Seule exception, assumée … » et écrire que la réconciliation ne règle pas non plus une facture client par une transaction de carte (refus nommé `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` à l'acceptation, aucune facture proposée) ; un remboursement reçu sur la carte se rapproche d'une écriture manuelle. `reconciliation-bancaire.tex` renvoie à ce point, sans le redire. `docs/api-external.md:322` : retirer « ⚠️ … reste possible » ; `:3671` (ligne du code `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`) : le code s'applique aussi à `POST /reconciliation/accept` (`failed[]`, `200`). **Angle mort écrit, non codé** (cas rare qui ne fausse pas les comptes) : une facture client déjà réglée par une transaction de carte **avant** le correctif reste telle quelle dans les livres ; le règlement s'annule comme tout règlement (une phrase au manuel, `comptes-bancaires.tex`). Retirer l'angle mort du doc-comment `invoice_settlements_write.rs`.

## Angles morts assumés (cas rares, ni les comptes ni les données faussés)

- **Règlement antérieur sur la carte** : `link_in_tx` (condition 2, règlement `bank_transfer` sur le même compte) rattache encore un crédit de carte à un règlement client passé sur cette carte avant la story, ou restauré. L'écriture existe déjà ; rien de faux n'est écrit. Une phrase au manuel (`comptes-bancaires.tex`).
- **Compte du grand livre partagé** entre un compte bancaire ordinaire et la carte : `link-entry` rattache un crédit de carte à l'écriture d'un règlement client passé sur le compte bancaire. Même nature ; même phrase au manuel.

## Modules touchés (4)

`kesh-db` (grouped_settlements.rs, doc d'invoice_settlements_write.rs), `kesh-api` (routes/reconciliation.rs, reconciliation_group.rs), `frontend` (features/reconciliation), `kesh-i18n`. Recoupe l'Epic 72 (`routes/reconciliation.rs`) : le second arrivé résout.

## Notes de version

⚠️ **Rupture du contrat de l'API** (décision de Guy du 2026-12-21, E4 ; `b` pour la release qui la porte) — Réconciliation : une transaction de carte de crédit ne règle plus une facture client (proposition et acceptation, seule ou groupée) ; l'acceptation rend `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` dans `failed[]`, comme le dialogue de règlement. Les paiements fournisseur par carte ne changent pas.

## Recette visuelle

Base de démonstration, thème clair : (1) compte carte, crédit, aucune facture proposée. Le libellé du refus (lot mixte) n'est atteint que par l'API (aucune facture client n'est proposée sur une carte, AC4) : il se prouve par le test unitaire `failed-proposal-label.test.ts`, sans capture. Captures hors dépôt (`kesh-gate-logs/e111/`). Contrôle E2E par `data-testid` de la liste des échecs (à relever dans `frontend/src/routes/(app)/reconciliation/`, non vérifié ici).

## Change Log

- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW (V1-111-9-1 à V1-111-9-3) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `reconciliation.rs:2222-2233` (pré-vol d'un compte clos avant tout `accept_one_invoice`), `:3334` (lecture du compte sans « clos »), `grouped_settlements.rs:771-781` (« non configuré » puis « clos »), `:3102`, `:1318`, `:7381` (`link_preflight`), `api-external.md:3671`. Corrigé : place exacte du refus pour A et G2, M6 limitée à G2, citations recalées, `link_preflight` et ses quatre autres routes, angle mort des règlements déjà passés par une carte.
- **2026-12-21 — Passe P2 (Sonnet), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (V2-111-9-1) ; sur l'epic : 0/0/1/8. **Aucun finding réfuté.** Prémisses relues au code : `grouped_settlements.rs:764-795` (`ensure_open_in_tx` puis `claim_refusal`), `reconciliation.rs:3330-3355` (`Some((None,))` → `BANK_ACCOUNT_NOT_CONFIGURED`). Corrigé : rang exact du refus de carte pour G2 et A, test d'ordre « carte non liée ».
- **2026-12-21 — Passe P3 ciblée (Haiku) sur f70acb1e4, remédiée par l'orchestrateur.** 1 MEDIUM, 2 LOW (V3-111-9-1 à 3) : test d'ordre du chemin A et mutation M7 ajoutés, rang et `RANGS` cités en T2, citations recalées. Aucun finding réfuté ; prémisses relues au code. Passe ciblée suivante (Sonnet) à suivre.
- **2026-12-21 — Passe P4 ciblée (Sonnet) sur 8ba5d35d0 : 0/0/0/3 (+1 de forme).** LOW de texte corrigés par l'orchestrateur, vérifiés par grep, sans passe de plus : V4-111-9-1 (état « carte non liée » posé par SQL direct) et V4-111-9-2 (parenthèse). **Validation terminée** pour cette fiche (P1 Opus, P2 Sonnet, P3 ciblée Haiku, P4 ciblée Sonnet). Statut : ready-for-dev.
- **2026-12-21 — Décision de Guy (E4).** Le retrait de l'exception « carte de crédit » est assumé comme rupture du contrat de l'API : ⚠️ en tête des notes de version, et `b` pour la release qui portera la story. Développement autorisé.

- **2026-12-21 — Revue P1 (Opus) : 0/0/2/6, remédiée ; R1 remède (a), décision de l'orchestrateur en application de E4.** Prémisses relues au code : `reconciliation.rs:575-614` (`load_rule_mask` lit les factures trop payées sans regarder le type du compte), `:1526` (`get_proposals` ne les lit pas pour une carte), `:5120` (appel sans condition). Corrigé : R1 (test rouge `une_regle_d_une_carte_n_est_pas_masquee_par_une_facture_trop_payee`, correctif dans `load_rule_mask`, mutation « retirer la condition carte » rougit le test), R2 (manuel `reconciliation-bancaire.tex`, renvois à `sec:carte-credit` et phrase de la règle), R3 (guide : group-candidates, rejeu du masquage, ordre des refus), R4 (recompte : 41 littéraux, recompté depuis la source), R5 (T4 décochée, phrases périmées retirées), R6 (angles morts écrits, § ci-dessus et manuel), R8 (italien à l'infinitif). Gate ciblé de la remédiation : `cargo fmt --all -- --check`, `clippy --workspace --all-targets -D warnings` verts ; nextest `reconciliation_carte_credit_e2e`, `reconciliation_rules_e2e`, `reconciliation_group_e2e`, `textes_coherents` : 172 tests verts (test R1 rouge avant correctif, vert après) ; mutation `if false && … CreditCard` dans `load_rule_mask` : le test R1 rougit (7 verts, 1 rouge) ; frontend : `npm run check` 0 erreur, `lint-i18n-ownership` vert, `failed-proposal-label.test.ts` et `e2e-selecteurs-traduits.test.ts` verts (181). Journaux : `kesh-gate-logs/e111/r1-111-9-*.log`. **R7 : écart déclaré à l'orchestrateur** : pas de capture (aucune base de démonstration montée dans cette passe, et l'état n'est atteint que par l'API) ; scénario (2) retiré de la recette.

## Dev Agent Record

*Développée le 2026-12-21 (Sonnet 5.5), sur `story/111-9-carte-de-credit-facture-client` partie de `epic/111-corrections-bugs` à `1910fd1f0` (étape 0 : fusion « déjà à jour »). Sans migration.*

**Étape 0, prémisses relues contre l'arbre.** `reconciliation.rs` : lecture du compte bancaire `accept_one_invoice` (`SELECT journal_account_id FROM bank_accounts … LIMIT 1`, bras `Some((None,))` → `BANK_ACCOUNT_NOT_CONFIGURED`) et `find_unpaid_invoices_for_window` de la branche crédit de `get_proposals` : conformes à la fiche. `grouped_settlements.rs` : `SELECT journal_account_id, archived FROM bank_accounts`, puis `ensure_open_in_tx`, puis `claim_refusal` : conformes. `link_preflight` : défini dans `reconciliation.rs`, quatre routes de rattachement le lisent par `..` (deux) ou par `refuse_provider` : aucun comportement changé. Écart au Change Log : aucun (T0 : `settle_invoices_in_tx` n'a qu'un appelant, `reconciliation_group.rs`).

**Fait.**
- A : `accept_one_invoice` lit `account_kind` dans la requête existante ; `CreditCard` → `FailedProposal SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` (`details.bankAccountId`), après « non configuré ».
- G2 : `settle_client_inner` lit `account_kind`, nouvelle variante `GroupRefusal::SettlementAccountIsCreditCard`, après « non configuré » et « clos », avant le refus du compte de créance ; mapper, `rang` (30) et `RANGS` 30 → 31, ligne de la table.
- P : `get_proposals` : un crédit de carte n'a aucune candidate facture client (ni les « légèrement trop payées »). G1 : `LinkPreflight.is_credit_card` ; `get_group_candidates` rend `candidates: []` (`direction: client`) pour la famille client d'une carte.
- Frontend : `case 'SETTLEMENT_ACCOUNT_IS_CREDIT_CARD'`, clé `reconciliation-failed-settlement-account-is-credit-card` dans les quatre locales, recette des codes 75 → 76, `sitesTotal` 5566 → 5567.
- Manuel : `comptes-bancaires.tex` (« Où elle est proposée », marqueur `% R1810` ; l'angle mort des règlements antérieurs y est écrit en une phrase) ; `docs/api-external.md` (puce *Règlement client* : ⚠️ rupture, v0.29.0 provisoire ; ligne du code `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`). `reconciliation-bancaire.tex` : renvois à `sec:carte-credit` et phrase ajoutés à la remédiation P1 (R2), complétés à la passe 2 (facture à montant exact). Marqueur R1810 libre sur `story/111-*` et `story/112-*` poussées (plus haut relevé : R1801).
- Les doc-comments de l'angle mort d'`invoice_settlements_write.rs` sont retirés (`:209-218`).

**Tests.** Nouveau binaire `crates/kesh-api/tests/reconciliation_carte_credit_e2e.rs` (7 tests : AC1 à AC6, ordre « carte non liée » par `UPDATE bank_accounts SET journal_account_id = NULL`) ; rouges avant correctif (5 rouges, 2 verts : le témoin AC6 et l'ordre), verts après. `kesh-db/tests/grouped_settlements.rs::a_credit_card_refuses_a_client_group_after_not_configured_and_closed` (ordre de G2 au niveau du dépôt : la route écarte un compte clos en amont, l'ordre « clos » avant « carte » ne se voit pas par l'API). Mutations jouées, toutes rouges : **M1** (retrait du refus de A) → AC1 et AC3 ; **M2** (retrait du refus de G2) → AC2 ; **M3** (refus aussi du fournisseur d'une carte) → AC3 ; **M4** (retrait du filtre de `get_proposals`) → AC4 ; **M5** (retrait du filtre de `get_group_candidates`) → AC5 ; **M7** (carte avant « non configuré », chemin A) → test d'ordre ; **M6** (carte avant `ensure_open_in_tx`, G2) → test d'ordre du dépôt. M1, M2, M4, M5 jouées ensemble, M3, M6, M7 ensemble (tests distincts, un échec par mutation relevé).

**Gate ciblé** (développement) : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, nextest sur `reconciliation_carte_credit_e2e` et `grouped_settlements` (résultat de la remédiation P1 : voir le Change Log) ; frontend : `npm run check` (0 erreur), `lint-i18n-ownership`, `failed-proposal-label.test.ts`, `e2e-selecteurs-traduits.test.ts`, `i18n-keys.test.ts`. **`kesh-db` touché** (`grouped_settlements.rs` et son binaire de test) : l'orchestrateur lance le gate complet.

**Recette visuelle** : non faite (écart déclaré, voir le Change Log de la remédiation P1). Aucun contrôle neuf ; l'état visible touché est le libellé du refus dans la liste des échecs, atteint par l'API seulement.

## Change Log (développement)

- **2026-12-21 — Développement (Sonnet 5.5).** Décision de Guy E4 inscrite : ⚠️ aux notes de version, au guide de l'API et à la fiche, `b` pour la release. Aucun écart de périmètre.
- **2026-12-21 — Revue P2 complète (Sonnet) : 0/0/1/3, remédiée.** R2-111-9-1 (MEDIUM) : le test R1 appelle aussi `get_proposals` (carte : la règle est candidate ; compte ordinaire : témoin, elle ne l'est pas), mutation « retrait de `carte ||` » jouée (journal `kesh-gate-logs/e111/r2-111-9-mutation.log`). R2-111-9-2 : une phrase au manuel (`reconciliation-bancaire.tex`) et au guide de l'API (sur une carte, une facture à montant exact ne passe plus devant la règle, qui devient la proposition). R2-111-9-3 : Dev Agent Record corrigé. R2-111-9-4 : écart de recette visuelle accepté par l'orchestrateur le 2026-12-21 (libellé atteignable par l'API seulement ; tenu par le test du libellé). Réserve italienne : les voisines `reconciliation-failed-*` disent « riconciliare » (« abbinare » est le lettrage) ; la clé le reprend.
- **2026-12-21 — Revue P3 ciblée (Haiku) sur c0005b4c0 : 0/0/0/2.** LOW de texte corrigés par l'orchestrateur, vérifiés par grep, sans passe de plus : R3-111-9-1 (« sur une carte de crédit » écrit dans la phrase du manuel `reconciliation-bancaire.tex:12` et du guide `api-external.md:1422`) ; R3-111-9-2 (la phrase reste dans la puce du masquage, où elle explique l'effet sur la règle : placement jugé juste, sans déplacement). L'écart de recette visuelle est accepté par l'orchestrateur, non par Guy. **Revue terminée** : P1 Opus 0/0/2/6, P2 Sonnet 0/0/1/3, P3 Haiku ciblée 0/0/0/2. Reste le gate complet sur le serveur d'exécution.
- **2026-12-21 — Clôture.** Gate complet sur le serveur d'exécution, run `111-9`, tête 0d751118d : gate-ci 9577 passés, 0 échec, 37 ignorés ; frontend vert ; E2E 859 passés, 7 échecs, exactement les sept de la KF-029 (#97). Statut `done`.
