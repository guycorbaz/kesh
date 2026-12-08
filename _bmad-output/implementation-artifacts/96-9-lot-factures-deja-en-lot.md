# Story 96-9-lot-factures-deja-en-lot : le formulaire « Créer un lot de virements » grise les factures déjà dans un lot créé, avec « Déjà dans le lot n° N »

Status: drafted

*Fiche rédigée le 2026-12-08 (agent de rédaction, Opus 5.5 pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Worktree `kesh-96-9`, branche `story/96-9-lot-factures-deja-en-lot`, partie de `epic/96-corrections-p2` (la story se développera sur la même branche). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1879 (P3, `bug`)**. Modèle de forme : `96-4-comptes-bancaires-relecture-perimee.md`. Sœur : 96-10 (#1880, fiche d'une facture fournisseur déjà en lot), écrite en parallèle.*

## Story

En tant qu'utilisateur qui prépare un lot de virements, je veux que **l'écran me dise quelles factures sont déjà dans un lot créé**, pour ne pas les cocher, valider, puis lire un refus.

## Ce que l'écran sait déjà : rien

Relu au code de la branche, le 2026-12-08. Le formulaire lit `GET /supplier-invoices?status=open` (`payment-batches/+page.svelte:79`, par pages de 200 jusqu'à `total`) ; l'élément de liste (`SupplierInvoiceListItemResponse`, `routes/supplier_invoices.rs:304`, `supplier-invoices.types.ts:144`) ne porte **aucun champ de lot**. Une facture d'un lot `generated` reste `open` (migration `20260628000002`, DC1 : l'état « en cours de paiement » n'est pas un statut). L'écran ne peut donc pas le deviner : le seul savoir est le refus du serveur, après l'envoi (`ALREADY_IN_GENERATED_BATCH`, `payment_batches.rs:619`).

**Vérification préalable** : défaut présent ; `gh issue view 1879` ouverte, P3 ; aucune correction dans `main` (`grep` du symptôme dans `payment-batches/+page.svelte` : aucun filtre ni case inactive).

## Les voies comparées

- **Retenue : un champ facultatif de la réponse du serveur.** La liste porte `inGeneratedBatchId` ; l'écran grise la case.
- *Autre voie, écartée : l'écran déduit des lots.* `GET /payment-batches` ne porte pas les lignes (une lecture du détail par lot, plafonnée à 100 lots) : N lectures de plus, et une règle (« ligne non libérée d'un lot `generated` ») recopiée dans le client alors qu'elle n'est écrite qu'une fois côté serveur (`OPEN_BATCH_LINE_SQL`).
- *Autre voie, écartée : filtrer côté serveur* (`?status=open&notInBatch`) : la liste du formulaire serait vide à tort pour qui veut comprendre, et le filtre n'explique rien.

## Exclure ou griser : griser (retenu)

Une facture qui disparaît sans explication inquiète (« où est passée FF-2026-002 ? », « Aucune facture à payer » alors que des factures sont dues). **La case est inactive, la ligne reste visible**, avec « Déjà dans le lot n° N », N renvoyant au lot (lien). Même place, aucune ligne perdue, un seul texte neuf.

## Décisions

- **D1 (choix technique)** : champ additif de la **liste** des factures fournisseur : **`inGeneratedBatchId: number | null`**, **toujours présent** (`null` : aucune ligne non libérée d'un lot `generated`). Jamais de « non calculé » : la liste le calcule toujours.
- **D2 (la définition)** : celle de `OPEN_BATCH_LINE_SQL` (`payment_batches.rs:94`), réutilisée par sous-requête corrélée dans la liste SELECT de `list_filtered`, avec `pb.company_id = si.company_id`, `ORDER BY pb.id LIMIT 1` (même forme que `reconciliation.rs:947-958`). **Aucun littéral `pb.status = 'generated'` de plus** (garde `payment_batch_predicates_inventory.rs`, AC 22 de la 89-1). Coût : `idx_payment_batch_items_invoice`, une page de 200 au plus ; EXPLAIN à confirmer en T3.
- **D3 (ce qui est grisé)** : les seules factures d'un lot **`generated`** — « Créé » à l'écran, fichier pain.001 téléchargé ou non (il n'existe pas de statut « transmis »). Les autres cas, établis au code :

| Cas | Ligne du lot | Champ | Écran |
|---|---|---|---|
| lot `generated` (créé, fichier téléchargé ou non) | non libérée | numéro du lot | grisée, lien |
| lot `confirmed` | la facture est payée, donc hors liste `open` | — | n/a |
| lot `confirmed` dont le règlement a été annulé (facture rouverte, **retenue**) | non libérée, `HOLDING` | `null` | cochable ; refus **après envoi** (`HELD_BY_PAYMENT_BATCH`, nomme le lot) |
| lot `cancelled`, fichier non téléchargé | libérée | `null` | cochable, entre dans le lot : correct |
| lot `cancelled`, fichier téléchargé ou état inconnu (retenue) | non libérée | `null` | cochable ; refus après envoi |

  Les deux cas « retenue » sont un **angle mort assumé** (cas rare, un administrateur doit libérer ; le refus existant les nomme déjà ; question Q1).
- **D4 (pagination)** : le champ est **par ligne** ; la liste du formulaire lit déjà toutes les pages (`loadOpenInvoices`), aucune page ne le perd. Un lot créé dans un autre onglet **après** la lecture : refus du serveur comme aujourd'hui (angle mort, § ci-dessous).
- **D5 (serveur inchangé)** : le refus `ALREADY_IN_GENERATED_BATCH` (200, `failed[]`), son libellé « Déjà dans un lot créé » et `validate_invoice_for_batch` ne bougent pas. L'écran grise par commodité ; **le serveur reste le seul juge**.
- **D6 (contrat avec la 96-10)** : la 96-10 lit la **fiche** (`GET /supplier-invoices/{id}`), pas la liste, et lui faut aussi la date d'exécution. **Aucun champ commun** : la 96-9 ne touche pas `SupplierInvoiceResponse` ; la 96-10 ajoute sa propre lecture à la vue de la fiche. Ce qu'elles partagent : le prédicat `OPEN_BATCH_LINE_SQL` (déjà écrit), et le **nom** : la 96-10 écrit `inGeneratedBatch: { id: number, requestedExecutionDate: 'AAAA-MM-JJ' } | null` sur la fiche, et la 96-9 `inGeneratedBatchId: number | null` sur la liste (même sens, deux formes selon le besoin). Conflit de fichiers (`routes/supplier_invoices.rs`, `repositories/supplier_invoices.rs`, `supplier-invoices.types.ts`) : le second arrivé résout.
- **D7 (texte)** : une clé, `payment-batches-invoice-in-batch`, « Déjà dans le lot n° { $batch } » (DE : « Bereits in Zahlungsstapel Nr. { $batch } » ; IT : « Già nel lotto n. { $batch } » ; EN : « Already in batch no. { $batch } »). Écrite en toutes lettres.

## Critères d'acceptation

1. **API** : `GET /supplier-invoices` rend `inGeneratedBatchId` sur chaque élément : le numéro du lot pour une facture d'un lot `generated` non libérée, `null` sinon (lot `confirmed` ou `cancelled`, ligne libérée, facture sans lot) ; la clé est **présente** (`null`, jamais absente).
2. **Pagination et filtre** : sur la deuxième page (`offset` > 0) et avec `q`, le champ est juste.
3. **Écran** : une facture au champ non nul a sa case **inactive** (`disabled`) et affiche « Déjà dans le lot n° N », avec un lien vers `/payment-batches/N` ; un clic dessus ne la sélectionne pas, l'envoi ne la porte pas. Une facture au champ `null` est inchangée.
4. **Aucune ligne perdue** : quand toutes les factures ouvertes sont dans un lot, la liste s'affiche (grisées) et le texte « Aucune facture fournisseur validée à payer » **n'apparaît pas**.
5. **Après la création d'un lot**, la relecture (`loadOpenInvoices`) grise aussitôt les factures qui viennent d'y entrer.
6. **Serveur inchangé** : les tests de `ALREADY_IN_GENERATED_BATCH` (`payment_batches_repository.rs`, `payment-batch-helpers.test.ts:100`, `:127`) passent **sans modification d'assertion** ; une facture envoyée malgré tout (autre onglet) reçoit toujours « Déjà dans un lot créé » dans « Factures non incluses ».
7. **Quatre langues** : la clé existe en fr, de, it, en (`parity_between_locales`, `i18n-keys.test.ts`).
8. **Manuel** : § T5. **Notes de version** : § ci-dessous. **Aucune migration.**

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- **T0. Reprise.** Rebaser sur l'epic. Contrôler la branche de la 96-10 (D6) et les Epics 81 à 88 (la liste de fichiers du contributeur nomme `supplier_invoices.rs` : le lui signaler avant le développement).
- **T1. Tests rouges.**
  - `crates/kesh-db/tests/supplier_invoices_repository.rs` : `list_filtered` : lot `generated` → `Some(id)` ; lot `confirmed` (statut posé par SQL) → `None` ; lot `cancelled` à ligne libérée → `None` ; deux lots, deux factures → chacune son lot ; page 2 et `q` (AC 1, 2).
  - `crates/kesh-api/tests/supplier_invoice_response_e2e.rs` (ou voisin) : la clé `inGeneratedBatchId` est présente, `null` puis le numéro (AC 1).
  - `payment-batches-page.test.ts` : case `disabled`, libellé, lien, clic natif sans effet, envoi sans la facture grisée, liste toute grisée sans « Aucune facture », relecture après création (AC 3 à 5) ; AC 6 par les tests existants.
- **T2. Correctif.** `SupplierInvoiceListItem` (`repositories/supplier_invoices.rs:86`) et sa requête (`:350`) ; `SupplierInvoiceListItemResponse` et son `From` (`routes/supplier_invoices.rs:304-333`) ; `supplier-invoices.types.ts:144` ; `payment-batches/+page.svelte:225-238` ; clé aux quatre catalogues ; `docs/api-external.md` (la ligne de `GET /supplier-invoices` : champ additif, `c`, sans ⚠️).
- **T3. Propagation.** `grep` de `SupplierInvoiceListItemResponse` et de `SupplierInvoiceListItem` (les fixtures qui construisent un élément : compléter le champ) ; de `payment-batch-invoice-checkbox` (E2E : aucun test ne coche une facture d'un lot) ; EXPLAIN de la requête de liste (index `idx_payment_batch_items_invoice`). **Les autres lecteurs de la liste** (`supplier-invoices/+page.svelte`, import de factures) ignorent le champ : établi, non traité.
- **T4. Mutations** (chacune tuée par un test nommé) : M1 sous-requête sans `OPEN_BATCH_LINE_SQL` (lots `confirmed` et `cancelled` rougissent) ; M2 champ toujours `null` ; M3 `disabled` retiré de la case ; M4 lien retiré ; M5 case grisée remplacée par un filtre qui retire la ligne (AC 4) ; M6 `pb.company_id` retiré (non observable en base à une société : **assumé**, test de lecture du SQL non écrit).
- **T5. Manuel** (`factures-fournisseurs-et-paiements.tex`, chapitre *Paiements fournisseurs*, l. 517-520 et 835-837) : dire que, dans la liste du formulaire, une facture déjà dans un lot créé est **grisée** avec « Déjà dans le lot n° N » et ne se coche pas ; que les factures **retenues** par un lot confirmé ou téléchargé restent cochables et sont refusées à l'envoi (renvoi `sec:lot-telecharge`) ; que « Déjà dans un lot créé » n'apparaît plus parmi les refus que si le lot a été créé entre-temps dans une autre fenêtre. PDF aplati avant de greper pour les passes ; aucun PDF commité.
- **T6. Recette visuelle** : captures sur la base de démonstration (lot n° 1 « Créé » avec FF-2026-002 et FF-2026-003), thème clair, hors dépôt (`kesh-gate-logs/`) : (a) formulaire, deux factures grisées avec libellé et lien, une libre ; (b) toutes grisées ; (c) refus inchangé après envoi depuis un second onglet ; au Dev Agent Record et au prompt de revue.
- **T7. Gates** : `cargo fmt/clippy`, `nextest -E 'binary(supplier_invoices_repository)'`, `payment_batch_predicates_inventory`, `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, `cargo test -p kesh-api --test textes_coherents` (manuel), puis gate et E2E complets (`scripts/…` sous `mem-guard`).
- **T8. Validation et revue** (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Paiements fournisseurs** ([#1879](https://github.com/guycorbaz/kesh/issues/1879)) : dans « Créer un lot de virements », les factures déjà dans un lot créé sont grisées avec « Déjà dans le lot n° … » et ne se cochent plus. La liste des factures fournisseur de l'API porte le champ additif `inGeneratedBatchId`.

*Aucune migration ; changement d'API additif (`c`), aucun ⚠️.*

## Angles morts assumés

- **Lot créé dans une autre fenêtre après la lecture de la liste** : refus du serveur, comme avant (aucune relecture automatique).
- **Factures retenues** (lot confirmé rouvert, lot annulé après téléchargement) : cochables, refusées à l'envoi avec le lot nommé (D3, Q1).
- `pb.company_id` de la sous-requête : garde de défense non observable (M6).

## Fichiers touchés (prévus)

Production : `crates/kesh-db/src/repositories/supplier_invoices.rs`, `crates/kesh-api/src/routes/supplier_invoices.rs`, `frontend/src/lib/features/supplier-invoices/supplier-invoices.types.ts`, `frontend/src/routes/(app)/payment-batches/+page.svelte`, catalogues i18n des quatre locales, `docs/api-external.md`, manuel (`factures-fournisseurs-et-paiements.tex`). Tests : `supplier_invoices_repository.rs`, `supplier_invoice_response_e2e.rs`, `payment-batches-page.test.ts`, fixtures de T3. **Modules de production : `kesh-db`, `kesh-api`, frontend `payment-batches` et `supplier-invoices` (types), `kesh-i18n` : quatre, sous la borne de cinq.** Recoupements : 96-10, Epics 81 à 88. **Aucune migration.**

## Questions au Project Lead

- **Q1.** Griser aussi les factures **retenues** (lot confirmé rouvert, lot annulé après téléchargement), avec « Retenue par le lot n° N » ? **Défaut le plus simple : non** ; le refus après envoi les nomme déjà.

## Change Log

- 2026-12-08 — Fiche rédigée (Opus 5.5, agent de rédaction), statut `drafted` : champ de liste `inGeneratedBatchId`, case grisée, serveur inchangé ; question Q1. Validation P1 à lancer.
