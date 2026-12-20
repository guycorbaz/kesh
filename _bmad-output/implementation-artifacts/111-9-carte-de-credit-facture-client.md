# Story 111-9 : la réconciliation ne règle jamais une facture client par une transaction de carte de crédit

Status: drafted

*Fiche rédigée le 2026-12-20, `bmad-create-story`. Epic 111, **sans migration**. Issue **#1033** (P3 ; règlement porté sur un mauvais compte). Code lu sur `kesh-rel0280`. Commits `refs #1033`. Story de queue de l'epic : sort la première si la semaine ne tient pas.*

## Décision de Guy (2026-12-20)

Le dialogue de règlement refuse déjà une carte (`SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`, Story 34-11a2, `kesh-db/src/repositories/invoice_settlements_write.rs:244-246`, 400 `kesh-api/src/errors.rs:7364-7376`). La réconciliation **réutilise cette règle** : elle ne propose pas, et n'accepte pas, le règlement d'une facture client par une transaction de carte.

## Story

En tant que comptable, je veux que le rapprochement d'une transaction de carte de crédit ne puisse jamais solder une facture client, afin qu'un client ne soit jamais crédité sur la dette de ma carte.

## Preuve au code et inventaire clos des chemins qui règlent une facture client par une transaction

Prémisse **vraie** : aucun `account_kind`/`CreditCard` dans `routes/reconciliation.rs`, `routes/reconciliation_group.rs` ni `kesh-db/…/grouped_settlements.rs` (`grep -rn "account_kind\|BankAccountKind"` : seul `invoice_settlements_write.rs` le lit). Le code **sait** l'angle mort : `invoice_settlements_write.rs:207-211` (« ⚠️ Angle mort assumé … ») et le manuel (`comptes-bancaires.tex:71` : « Seule exception, assumée … ») et le guide (`docs/api-external.md:322` : « ⚠️ … reste possible ») le **disent** ; ces trois textes sont à retirer (§ Manuel).

| # | Chemin | Site | Statut |
|---|---|---|---|
| P | proposition « facture » d'un crédit | `get_proposals`, branche crédit : `find_unpaid_invoices_for_window` `routes/reconciliation.rs:~1502` ; `ba_check` (avec `account_kind`, `entities/bank_account.rs:386`) est déjà lu `:1316` | **à fermer** |
| A | acceptation `type: "invoice"` | `accept_one_invoice` `:3125`, lecture du compte bancaire inline `:~3359` (`SELECT journal_account_id FROM bank_accounts …`) | **à fermer** |
| G1 | proposition de règlement groupé | `get_group_candidates` `routes/reconciliation_group.rs:935` (famille client) | **à fermer** |
| G2 | acceptation `type: "invoice_group"` | `grouped_settlements::settle_invoices_in_tx` `kesh-db/src/repositories/grouped_settlements.rs:~766` (`SELECT journal_account_id, archived FROM bank_accounts`) | **à fermer** |
| — | `split`, `rule`, `manual`, `link` | contreparties choisies par l'utilisateur, aucune facture client réglée (`accept_one_split` garde déjà le compte client en amont, 15-5b) | hors sujet |
| — | fournisseur (`supplier_invoice`, groupe fournisseur) | un achat par carte est **légitime** (`comptes-bancaires.tex:71`, `credit_card_e2e.rs:1060`) | ne change pas |

## Conception

Le refus est **par proposition** (pattern batch du CLAUDE.md) : une carte porte légitimement des propositions fournisseur dans le même lot ; **aucune `AppError` globale**, `200` avec `failed[]`.

- **Accepter (A, G2)** : jugé **sous le verrou**, à la lecture du compte bancaire déjà faite à ces deux endroits (ajouter `account_kind` aux colonnes lues, aucune requête de plus) ; `CreditCard` → `FailedProposal { error_code: "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD", details: { "bankAccountId": … } }` (**même code que le dialogue**, jamais une chaîne interpolée), identifiant métier = `bank_transaction_id`. Ordre : après « clos », avant `BANK_ACCOUNT_NOT_CONFIGURED`, comme le dialogue. Pour le groupe : nouvelle variante `GroupRefusal::SettlementAccountIsCreditCard`, traduite par `group_refusal_to_failed_proposal` (`reconciliation_group.rs:~405-470`). Le littéral s'écrit sous la forme `error_code: "…"` (lue par la recette des codes, `failed-proposal-label.test.ts`). Pas de pré-vol de lot : un seul rejugement sous verrou suffit (la variante la plus simple).
- **Proposer (P, G1)** : un crédit sur une carte ne reçoit **aucune** candidate facture client (liste vide), sans erreur ; `get_group_candidates` rend la réponse vide (`candidates: []`) pour la famille client d'un compte carte. Même condition lue sur `ba_check.account_kind` (P) et par `link_preflight` étendu d'un `is_credit_card` (G1).
- Aucun code de `kesh-reconciliation` (`matching.rs`) ne change.

## Question pour Guy

- **Q1 — numéro de release.** La règle ôte un comportement que le manuel et le guide documentaient (« exception assumée »). Selon § *Versions de l'API*, c'est une rupture de contrat documenté : ⚠️ en tête des notes de version, et `b` — alors que l'epic vise une `c` sans migration. Recommandation : **assumer le ⚠️ et laisser Guy trancher le numéro au tag** ; la story sort la première de l'epic si cela gêne (ordre de sortie du kickoff : 111-9 d'abord). Le remboursement reçu sur la carte reste rapprochable par l'**écriture manuelle** (`reconciliation-bancaire.tex:152`).

## Critères d'acceptation

- **AC1** — `POST /reconciliation/accept` `{type: "invoice"}` sur une transaction d'un compte carte : `200`, `accepted: []`, `failed[0].errorCode = "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD"`, `details.bankAccountId`, **rien d'écrit** (ni écriture, ni règlement, ni rapprochement ; transaction toujours `pending`).
- **AC2** — idem pour `{type: "invoice_group"}`.
- **AC3** — lot mixte sur une carte : une proposition `invoice` refusée, une `supplier_invoice` du même lot **acceptée** (200, `accepted` et `failed` renseignés).
- **AC4** — `GET /reconciliation/proposals` d'un compte carte : un crédit n'a aucune candidate facture client ; un débit garde ses candidates fournisseur ; un compte bancaire ordinaire : inchangé.
- **AC5** — `GET /reconciliation/transactions/{id}/group-candidates` : crédit d'une carte → `candidates: []` ; débit → inchangé.
- **AC6** — le dialogue de règlement (`settle_invoice`) est **inchangé** ; un compte bancaire ordinaire règle toujours une facture client (les tests existants restent verts sans changer d'assertion).
- **AC7** — l'écran de réconciliation nomme le refus (libellé du code dans les quatre locales, § Frontend).

## Tâches (tests d'abord)

- [ ] **T0** — Recompter l'inventaire (grep ci-dessus) ; confirmer qu'aucun autre appelant de `settle_invoices_in_tx`/`accept_one_invoice` n'existe ; écrire l'écart au Change Log.
- [ ] **T1 — Tests rouges** : nouveau binaire `kesh-api/tests/reconciliation_carte_credit_e2e.rs` (montage de `credit_card_e2e.rs` : `ctx.carte(...)`, facture client validée, transaction au crédit) : AC1 à AC5, plus un témoin sur compte bancaire ordinaire (AC6, vert au départ). Rouges par l'écriture du règlement.
- [ ] **T2** — A : lecture `account_kind` + refus dans `accept_one_invoice`. G2 : `settle_invoices_in_tx` + `GroupRefusal` + mapper. P : branche crédit de `get_proposals`. G1 : `link_preflight` + `get_group_candidates`.
- [ ] **T3 — Frontend** : `failed-proposal-label.ts` (`case 'SETTLEMENT_ACCOUNT_IS_CREDIT_CARD'`), clé `reconciliation-failed-settlement-account-is-credit-card` dans fr-CH, de-CH, it-CH, en-CH, `failed-proposal-label.test.ts` (relever le décompte des codes, `:25`, qui monte de 1 ; le recompter depuis la source), `npm run lint-i18n-ownership`. Aucun contrôle neuf : l'écran affiche déjà `failed[]`.
- [ ] **T4** — Gate complet, E2E complet à la clôture ; vérifier que `comptes-bancaires.tex` et `api-external.md` ne promettent plus l'exception (grep « exception, assumée », « reste possible »).
- [ ] **T5 — Manuel** (§ Manuel), grep du symptôme : `credit_card`, « carte », « angle mort » sur `crates/`, doc-comments `invoice_settlements_write.rs:207-211` et `:214-219`, fiches.

## Mutations (production)

- **M1** — retirer le refus de `accept_one_invoice` → rouge AC1. **M2** — idem `settle_invoices_in_tx` → AC2. **M3** — refuser aussi les propositions fournisseur d'une carte → rouge AC3. **M4** — retirer le filtre de `get_proposals` → AC4. **M5** — retirer le filtre de `get_group_candidates` → AC5. **M6** — poser le refus **avant** « compte clos » → rouge du test d'ordre (compte carte clos : `BANK_ACCOUNT_CLOSED`).

## Manuel

Une fois, `comptes-bancaires.tex:71` (« Où elle est proposée ») : retirer « Seule exception, assumée … » et écrire que la réconciliation ne règle pas non plus une facture client par une transaction de carte (refus nommé `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` à l'acceptation, aucune facture proposée) ; un remboursement reçu sur la carte se rapproche d'une écriture manuelle. `reconciliation-bancaire.tex` renvoie à ce point, sans le redire. `docs/api-external.md:322` : retirer « ⚠️ … reste possible » ; `:3669` : le code s'applique aussi à `POST /reconciliation/accept` (`failed[]`, `200`). Retirer l'angle mort du doc-comment `invoice_settlements_write.rs`.

## Modules touchés (4)

`kesh-db` (grouped_settlements.rs, doc d'invoice_settlements_write.rs), `kesh-api` (routes/reconciliation.rs, reconciliation_group.rs), `frontend` (features/reconciliation), `kesh-i18n`. Recoupe l'Epic 72 (`routes/reconciliation.rs`) : le second arrivé résout.

## Notes de version

⚠️ Réconciliation : une transaction de carte de crédit ne règle plus une facture client (proposition et acceptation, seule ou groupée) ; l'acceptation rend `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` dans `failed[]`, comme le dialogue de règlement. Les paiements fournisseur par carte ne changent pas.

## Recette visuelle

Base de démonstration, thème clair : (1) compte carte, crédit, aucune facture proposée ; (2) lot mixte, message de refus lisible sur la ligne client, ligne fournisseur acceptée. Captures hors dépôt (`kesh-gate-logs/e111/`). Contrôle E2E par `data-testid` de la liste des échecs (à relever dans `frontend/src/routes/(app)/reconciliation/`, non vérifié ici).
