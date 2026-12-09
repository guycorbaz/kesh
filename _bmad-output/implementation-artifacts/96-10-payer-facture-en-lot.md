# Story 96-10-payer-facture-en-lot : la fiche d'une facture déjà dans un lot « Créé » dit où elle est, au lieu de laisser saisir un paiement que le serveur refusera

Status: done

*Fiche rédigée le 2026-12-08 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Worktree `kesh-96-10`, branche `story/96-10-payer-facture-en-lot` (partie de `epic/96-corrections-p2`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (coupure jeudi 2026-12-10 à midi), numéro provisoire. Issue : **#1880 (P3, `bug`)**. Modèle de forme : `96-4-comptes-bancaires-relecture-perimee.md`. Voisine : 96-9 (#1879, formulaire de création des lots).*

## Story

En tant qu'utilisateur qui ouvre la fiche d'une facture fournisseur validée déjà engagée dans un lot de paiement « Créé », je veux que le bloc « Payer la facture » **dise que la facture attend dans le lot n° N (exécution le JJ.MM.AAAA) et m'y mène**, pour ne plus remplir un formulaire que le serveur refusera.

## Ce que la fiche sait déjà, et ce qui manque

Établi au code (T1 écrit les tests).

- **Le refus du serveur** : `pay` appelle `guard_not_in_generated_batch` (`supplier_invoices.rs`), qui refuse si une ligne **non libérée** d'un lot `generated` porte la facture (`in_generated_batch`, `OPEN_BATCH_LINE_SQL`) : `409 ILLEGAL_STATE_TRANSITION`. **L'issue se trompe de code** : `SUPPLIER_INVOICE_IN_PAYMENT_BATCH` est le motif de *l'annulation* et du *repassage en brouillon*, pas du paiement. Le refus reste **inchangé**.
- **Ce que la fiche porte** : `cancelBlockedBy = SUPPLIER_INVOICE_IN_PAYMENT_BATCH` (dernier rang de `supplier_invoice_cancel_blocker`), d'où la note grise sous le bloc « Annuler ». **Insuffisant** : ce code ne nomme **ni le lot ni sa date**, et il est **masqué** par tout motif de rang inférieur (période verrouillée, compte archivé…), alors que le paiement reste refusé par la garde du lot. `lastConfirmedBatch` et `heldByConfirmedBatchId` ne parlent que des lots **confirmés**.
- **Conclusion** : le lot « Créé » qui engage la facture **n'est pas dans la réponse**. La 96-10 ajoute **un champ additif** à la vue de la facture. La 96-9 (liste du formulaire de création) a besoin, elle, d'une information par ligne de **liste**, autre objet ; elles ne s'attendent pas l'une l'autre, mais la fonction de lecture ci-dessous est à écrire **une seule fois** (voir Recoupements).

## Les états d'un lot, et ce qui se passe

Un lot n'a que trois états (`generated` « Créé », `confirmed`, `cancelled`) ; « transmis » n'est pas un état, c'est `pain001FileState` (fichier téléchargé ou non), sans effet sur la garde du paiement.

| Lot | Ligne de la facture | Garde du paiement | Fiche (après la story) |
|---|---|---|---|
| `generated`, fichier non téléchargé **ou** téléchargé | non libérée | **refuse** | avis + lien, formulaire masqué |
| `generated` | libérée par un administrateur | laisse payer | formulaire |
| `confirmed` | la facture est payée par le lot (statut `paid`) ; rouverte par l'annulation du règlement : retenue, non libérée | laisse payer (la retenue ne vaut que pour un nouveau lot) | formulaire, avis de retenue existant inchangé |
| `cancelled` | libérée, ou retenue (fichier téléchargé / inconnu) | laisse payer | formulaire |

Seule la première ligne change. **Droits** : l'avis et le lien se montrent à **tous les rôles** (comme le bloc « Payer » aujourd'hui, et comme la lecture d'un lot) ; le serveur reste l'arbitre du droit de payer (Comptable ou Administrateur). **Relecture** : l'écran lit la facture au chargement ; un lot créé ailleurs ensuite se révèle au refus (`ILLEGAL_STATE_TRANSITION` relit déjà la facture, `isStaleState` / `reloadAfterStaleRefusal`) ; un lot annulé ailleurs se révèle au retour sur la fiche (montage neuf). Pas de relecture périodique (angle mort).

## Voie retenue (la plus simple)

- **Serveur, lecture seule** (validation P1, L2 et L3) : **réutiliser `in_generated_batch`** (`supplier_invoices.rs`), qui sert déjà la garde de `pay` et le dernier rang du motif d'annulation. Elle rend désormais `Option<(i64, NaiveDate)>` (`pb.id`, `pb.requested_execution_date`) au lieu de l'id de ligne, reçoit `company_id` (`AND pb.company_id = ?`) et ajoute `ORDER BY pb.id LIMIT 1` (lot nommé déterministe si deux lignes non libérées d'une facture, cas rare, existaient). Le littéral `OPEN_BATCH_LINE_SQL` reste écrit une seule fois (garde de source `payment_batch_predicates_inventory`) ; `payment_batches.rs` n'est pas touché ; pas de second lecteur ; la fonction est déjà à l'inventaire de `services/mod.rs`. Les trois appelants (garde de `pay`, rang du motif d'annulation, vue) lisent `is_some()` ou le couple. Lecture non verrouillante, appelée dans `get_settlement_view_in_tx`, donc dans l'instantané de la fiche et des neuf gestes qui écrivent. Réponse : `openPaymentBatch: { id, requestedExecutionDate } | null` (additif, `c` ; `null` aussi quand non calculé, comme `heldByConfirmedBatchId`). `from_parts` : `None`. **Le nom du champ est fixé** ; la 96-9 s'aligne avec `openPaymentBatchId` sur la ligne de liste (décision de l'orchestrateur).
- **Frontend** (`supplier-invoices/[id]/+page.svelte`) : dans `{#if invoice.status === 'open'}`, `{#if invoice.openPaymentBatch}` remplace le formulaire par un bloc `data-testid="supplier-invoice-pay-in-batch"` : avis, puis lien `/payment-batches/{id}`. Sinon, le formulaire, inchangé. Sur un refus `ILLEGAL_STATE_TRANSITION` qui relit une facture désormais portant le lot, `payError` se vide (`reloadAfterRefusal`) : l'avis remplace le formulaire sans laisser le message d'erreur du refus. La note grise sous « Annuler » et son texte restent.
- **Textes** (quatre locales, `supplier-invoices-pay-in-batch` et `supplier-invoices-pay-in-batch-link`, paramètres `{ $batch }` et `{ $date }`) :
  - fr : « En attente de paiement dans le lot n° { $batch } (exécution le { $date }). Pour la payer seule, annulez d'abord ce lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture du lot. Si la banque l'a exécuté, confirmez le lot. » ; lien « Ouvrir le lot n° { $batch } ».
  - de, it, en : traductions fidèles, dans le registre des clés voisines (`supplier-invoices-cancel-blocked-in-payment-batch`), phrase finale comprise ; en allemand « Zahlungsstapel Nr. ». Date par `formatSwissDate`.

## Critères d'acceptation

1. **API** : `GET /supplier-invoices/{id}` d'une facture ouverte dont une ligne non libérée appartient à un lot `generated` porte `openPaymentBatch { id, requestedExecutionDate }` ; `null` si le lot est `confirmed` ou `cancelled`, si la ligne est libérée, si la facture n'est dans aucun lot, ou si le lot est d'**une autre société** (jamais lu). Les réponses des neuf gestes portent le même champ, calculé dans leur instantané.
2. **Écran** : facture ouverte avec `openPaymentBatch` : le bloc d'avis (lot, date en `JJ.MM.AAAA`, lien vers `/payment-batches/{id}`) **remplace** le formulaire : ni compte, ni date, ni bouton `supplier-invoice-pay-submit`. Rouge sur `main`. Même rendu pour Administrateur, Comptable et Consultation.
3. **Sans lot** (champ `null`) : formulaire inchangé, bouton actif ; **facture payée, annulée, brouillon** : aucun avis.
4. **Refus inchangé** : `POST …/pay` sur une facture d'un lot `generated` rend toujours `409 ILLEGAL_STATE_TRANSITION` (test existant, sans modification d'assertion). Un lot créé après le chargement : le refus relit la facture, l'avis remplace le formulaire et `payError` est vidé (rouge sur `main`). Le test HTTP du `409 ILLEGAL_STATE_TRANSITION` de `POST …/pay` pour une facture en lot est à **écrire** (aucun test existant ne l'épingle à ce niveau) ; `docs/api-external.md` (ligne 862) cite le refus et le champ.
5. **Quatre langues** : les deux clés dans fr, de, it, en ; le lien et la date se rendent ; `lint-i18n-ownership` et `i18n-keys.test.ts` (`sitesTotal` recompté) verts.
6. **Mutations** (chacune fait rougir au moins un test) : (a) retirer la condition `openPaymentBatch` de la vue ; (b) la lecture sans `released_at IS NULL` (ou sur `confirmed`) ; (c) la lecture sans `pb.company_id` (lot d'une autre société, posé par SQL direct dans le test) ; (d) lien vers un autre identifiant.
7. **Manuel** (§ T4) et **notes de version** (ci-dessous).

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- **T0. Reprise.** Rebaser sur l'epic ; contrôler que `supplier_invoices.rs` (liste du contributeur TVA, Epics 81 à 88) n'a pas bougé sur ses branches poussées ; contrôler avec la 96-9 le sort de la fonction de lecture (Recoupements).
- **T1. Tests rouges.** Intégration `kesh-db` (`#[sqlx::test]`, schéma de test) : `open_batch_for_invoice` sur les lignes du tableau, plus l'autre société ; `kesh-api` : AC 1 et 4 (champ sur le `GET` et sur la réponse d'un geste ; refus du paiement inchangé) ; Vitest de la page (motif de `supplier-invoice-display-page.test.ts`) : AC 2, 3 et le lot apparu au refus.
- **T2. Correctif.** Fonction de lecture, champ de la vue (`SupplierInvoiceSettlementView`) et de la réponse (`from_view`), bloc Svelte, types TypeScript, catalogues.
- **T3. Propagation.** Greper `lastConfirmedBatch` et `heldByConfirmedBatchId` (réponse, types, mocks de tests, `docs/api-external.md`) : chaque site qui construit une `SupplierInvoiceResponse` ou une vue reçoit le champ.
- **T4. Manuel** (`factures-fournisseurs-et-paiements.tex`, § *Régler une facture fournisseur*, après la liste des deux moyens de paiement) : **un paragraphe** : une facture engagée dans un lot « Créé » ne se règle pas depuis sa fiche ; la fiche dit le lot et sa date d'exécution et y mène, pour tous les rôles ; annuler le lot (jamais téléchargé) ou faire libérer la facture par un administrateur la rend payable ; le paiement par l'API est refusé de même (`ILLEGAL_STATE_TRANSITION`). `docs/api-external.md` : champ additif `openPaymentBatch` au paragraphe de `lastConfirmedBatch`. PDF aplati avant de greper à la revue ; aucun PDF commité.
- **T5. Gates et recette visuelle.** Gate complet (`kesh-db`, `kesh-api` touchés ; pas de migration) et E2E des factures fournisseurs et des lots. **Captures** (base de démonstration, thème clair, hors dépôt, `kesh-gate-logs/`) : l'avis (Administrateur), l'avis (Consultation), le formulaire après annulation du lot et retour sur la fiche, l'avis en allemand (texte long).
- **T6. Validation et revue** (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Factures fournisseurs** ([#1880](https://github.com/guycorbaz/kesh/issues/1880)) : la fiche d'une facture déjà dans un lot de paiement « Créé » n'offre plus le formulaire « Payer » : elle indique le lot et sa date d'exécution et y mène. L'API de la facture porte le champ additif `openPaymentBatch` ; le refus du paiement est inchangé.

*Aucune migration ; changement additif de l'API (`c`, sans ⚠️).*

## Recoupements

- **96-9** (#1879) : mêmes zones (lots, catalogues, chapitre du manuel). La lecture de la 96-10 est `in_generated_batch` (adaptée) ; si la 96-9 veut le même fait par ligne de liste, elle joint la même constante `OPEN_BATCH_LINE_SQL`, sans second littéral, et nomme son champ `openPaymentBatchId`. Premier arrivé écrit, second reprend.
- **Contributeur TVA (Epics 81 à 88)** : sa liste nomme `supplier_invoices.rs` ; la 96-10 y ajoute une lecture et un champ de vue : **à lui signaler avant le développement**.
- **Epic 91** (menus) : aucun fichier commun relevé.

## Angles morts assumés

- **Pas de relecture automatique** quand le lot change ailleurs : un lot annulé se voit au retour sur la fiche, un lot créé au refus.
- **Autres entrées de paiement** (règlement groupé, réconciliation) : non examinées, hors fiche.
- **Facture retenue par un lot confirmé ou annulé** : le serveur laisse payer, l'écran aussi ; inchangé.

## Fichiers touchés (prévus)

Production : `crates/kesh-db/src/repositories/supplier_invoices.rs` (`payment_batches.rs` non touché) ; `crates/kesh-api/src/routes/supplier_invoices.rs` ; catalogues `kesh-i18n` (quatre locales) ; `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte`, `frontend/src/lib/features/supplier-invoices/supplier-invoices.types.ts` ; manuel `factures-fournisseurs-et-paiements.tex`, `docs/api-external.md`. Modules de production : `kesh-db`, `kesh-api`, `kesh-i18n`, frontend `supplier-invoices` (quatre ; sous la borne de cinq). **Aucune migration.**

## Questions au Project Lead

- **Q1.** Le champ d'API : la voie retenue ajoute `openPaymentBatch` (serveur, quatre modules). La voie sans serveur (lire `cancelBlockedBy`) ne nomme pas le lot et est masquée par d'autres motifs : écartée. **Défaut : le champ.**
- **Q2.** Le sort de la 96-9 : elle réutilise la fonction de lecture ou fait sa propre jointure de liste. **Défaut : chacune son besoin, une seule constante SQL.**

## Change Log

- 2026-12-08 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted`.
- 2026-12-08 — Validation P1 (Opus, `db823393a`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 6 LOW, validation terminée. Les six LOW corrigés en un lot (agent de développement, Sonnet 5.5) : L1 nom du champ fixé (`openPaymentBatch`), la 96-9 s'aligne avec `openPaymentBatchId` ; L2 réutilisation de `in_generated_batch` (adaptée : couple id/date, `company_id`), plus de `open_batch_for_invoice`, `payment_batches.rs` non touché ; L3 `ORDER BY pb.id LIMIT 1` ; L4 `payError` vidé au rechargement qui porte le lot, assertion à l'AC 4 ; L5 phrase « Si la banque l'a exécuté, confirmez le lot. » en quatre langues et au manuel ; L6 test HTTP du 409 de `/pay` à écrire, `api-external.md` ligne 862. Statut `ready-for-dev`.
- 2026-12-09 — Développement (agent de développement, Sonnet 5.5) : tâches T0 à T4 faites, T5 partiel (E2E et captures **en file**), statut `review`. Voir le Dev Agent Record.
- 2026-12-09 — Remédiation de la revue P1 (Opus, `73af4a76a`, 0/0/0/6) par l'agent de développement (Sonnet 5.5) : six LOW corrigés en un lot ; passe ciblée Sonnet à lancer (`96-10-review-prompt-p2-ciblee.md`).
- 2026-12-09 — **Revue P2 ciblée** (Sonnet, sur `658233937`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, boucle terminée. Angles morts assumés : `role="status"` posé sur un bloc inséré déjà rempli ne garantit pas l'annonce par tous les lecteurs d'écran ; sous l'avis, la ligne grise du blocage de l'annulation, antérieure à la story, redit en partie le même conseil. Gate complet et E2E complet à suivre, sur une branche commune aux 96-7 à 96-11.
- 2026-12-09 — **Terminée.** Gate commun aux 96-7 à 96-11, sur `story/96-lot-commun`. Rust et frontend à la tête `1a7b09ffb`, sur la station : 7520 tests Rust passés, 0 échec, 24 ignorés (306 groupes) ; 7097 tests Vitest, `check`, `lint-i18n-ownership` et `build` verts. E2E complet sur le serveur d'exécution à `714892519` : 660 passés, 22 ignorés ; échecs : les sept de la KF-029 et `supplier-documents.spec.ts:183` (délai de 5 s dépassé sous charge, fichier rejoué trois fois, 30 tests sur 30 verts). Entre les deux têtes, une seule ligne de production change (`crates/kesh-api/src/exports/mod.rs`, une republication inutilisée retirée) ; l'E2E ne s'est pas rejoué sur `1a7b09ffb` seule, celui de la release la couvre.

## Dev Agent Record

*Remédiation de la revue P1 (6 LOW) : L1 `de-CH` ligne 3309 « Zahlungsstapel » ; L2 `role="status"` sur l'avis, assertion au test ; L3 test par le chemin atteignable (refus, avis, lot annulé ailleurs, document joint refusé, formulaire rouvert sans ancien refus) : 8 Vitest verts, rouge (1 sur 8) sans la ligne `if (invoice.openPaymentBatch) payError = '';` (journal `mut-l3.log`), restaurée ; L4 manuel en six phrases mesurées par `scripts/langage-clair.py` (0 phrase au-dessus du seuil, 0 terme à éviter, 0 paragraphe de plus de cinq phrases), code relu : la garde de `pay` ne refuse que `pb.status = 'generated'` non libéré, donc un lot confirmé, annulé après téléchargement ou d'état inconnu laisse payer ; L5 `api-external.md` « depuis la v0.26.0 » ; L6 phrase sur `textes_coherents` ci-dessous. Recette visuelle : E2E FR 10 verts, avis allemand 1 vert (`e2e-fr.log`, `e2e-de.log`), captures 21 à 24 regardées : avis lisible pour Administrateur et Consultation, formulaire « Payer » rétabli après annulation du lot, avis allemand complet. Constat (non traité, hors périmètre) : sous l'avis, la ligne grise de blocage d'annulation (clé `supplier-invoices-cancel-blocked-in-payment-batch`) répète le même conseil. Les E2E ont tourné sur le build d'avant la remédiation (sans `role="status"`).*

*Agent de développement : Sonnet 5.5. Branche `story/96-10-payer-facture-en-lot`. Journaux hors dépôt : `/home/gcorbaz/devel/kesh-gate-logs/s96-10/`. Ne figure ici que ce qui a tourné.*

**Écrit.**
- `crates/kesh-db/src/repositories/supplier_invoices.rs` : `in_generated_batch(conn, company_id, invoice_id)` rend `Option<(i64, NaiveDate)>` (`pb.id`, `pb.requested_execution_date`), `AND pb.company_id = ?`, `ORDER BY pb.id LIMIT 1` (L2, L3) ; ses trois appelants (garde de `pay`, dernier rang du motif d'annulation, vue) lisent `is_some()` ou le couple ; `SupplierInvoiceSettlementView.open_payment_batch`, lu dans `get_settlement_view_in_tx`. `payment_batches.rs` non touché ; `OPEN_BATCH_LINE_SQL` écrit une fois.
- `crates/kesh-api/src/routes/supplier_invoices.rs` : `OpenPaymentBatchResponse { id, requestedExecutionDate }`, `open_payment_batch` (`from_parts` : `None`, `from_view` : le couple).
- Quatre catalogues `supplier-invoices-pay-in-batch` et `…-link` (phrase « Si la banque l'a exécuté, confirmez le lot. » ; « Zahlungsstapel Nr. »).
- `+page.svelte` : l'avis `supplier-invoice-pay-in-batch` (statut `open` et lot) remplace le formulaire ; `reloadAfterRefusal` vide `payError` quand la facture relue porte le lot (L4) ; type TypeScript, six mocks de tests ; compteurs `sitesTotal` 4280 → 4282 et `CLES_RELEVEES` 528 → 530 (relevés par les gardes).
- Manuel (`factures-fournisseurs-et-paiements.tex`, § *Régler une facture fournisseur*) : un paragraphe de cinq phrases, accordé à la 96-9 (lot « Créé », fichier téléchargé ou non ; lot confirmé ou annulé après téléchargement : retenue, § `sec:lot-telecharge`). `docs/api-external.md` : champ `openPaymentBatch`, « depuis la v0.26.0 ». Aucun PDF commité ni régénéré.
- Tests : `kesh-db` `payment_batches_repository` (2 neufs : vue, lot annulé/autre société), `kesh-api` `payment_batches_telechargement_e2e` (3 neufs : fiche pour trois rôles, lot annulé, refus 409 de `/pay` — L6) et `supplier_invoice_response_e2e` (clé présente sur chaque geste), Vitest `supplier-open-batch-page.test.ts` (7), spec Playwright `payment-batches.spec.ts` (bloc 96-10).

**Ce qui a tourné** (journaux en `s96-10/`).
- Rouge d'abord : Vitest 4 rouges sur 7 (commit T1) ; Rust rouge par non-compilation (champ absent).
- `cargo fmt` propre ; `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy.log`).
- `kesh-db` : `payment_batches_repository`, `payment_batch_predicates_inventory`, `supplier_invoices_repository` verts (`db-tests.log`). `kesh-api` : `payment_batches_telechargement_e2e`, `supplier_invoice_response_e2e`, `supplier_settlement_cancel_e2e`, `services_rollout` verts sur la tête `73af4a76a` (`api-tests.log`). `textes_coherents` (44 verts) a tourné sur cette tête **avant** la remédiation de la revue P1 ; sa relance sur la nouvelle tête est en file (`textes2.log`), rien n'est affirmé d'ici là.
- Frontend : `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; `npm run build` fait ; `test:unit` complet : 7041 verts sur 7042, le seul rouge était un compteur (`CLES_RELEVEES`) puis `sitesTotal` ; après correction, les deux fichiers de garde rejoués : 15 verts (le complet n'a pas été rejoué après ces deux lignes).
- Mutations (restaurées par `git checkout` puis `touch`, arbre contrôlé : aucune différence de production) : (a) condition retirée : 4 rouges ; (d) lien vers `invoice.id` : 3 rouges ; (b) sans `released_at IS NULL` : `la_vue_nomme_le_lot_cree…` rouge ; (c) sans `pb.company_id` : `la_vue_ignore_un_lot_annule_et_un_lot_d_une_autre_societe` rouge (`mut-front.log`, `mut-rust.log`).

**Écarts et constats.**
- L2 : la borne de société n'empêche pas la réutilisation : `in_generated_batch` reçoit `company_id` (ses trois appelants le possèdent) ; le refus de `pay` est inchangé (test existant et nouveau test 409).
- L4 : l'effacement de `payError` n'est observable que par un geste qui ne vide pas les refus à son début (le rattachement de document) ; les autres gestes appellent `clearBlockErrors`. L'assertion de l'AC 4 porte donc sur ce qui se voit (ni formulaire ni message d'erreur après la relecture) ; le code est prophylactique. Pas de test dédié du rattachement.
- Le test de la fiche pour la ligne `ORDER BY pb.id` (deux lignes non libérées) n'est pas écrit : `create_batch` interdit ce cas.

**En file (non joué, rien d'affirmé).** `s96-10/e2e-all.sh` (spec `payment-batches.spec.ts` + `supplier-invoices.spec.ts` contre un backend à moi, base `kesh_e2e_96_10`, port 39610, puis l'avis en allemand par spec jetable) : journaux `e2e-fr.log`, `e2e-de.log`, drapeau `e2e.fin` ; captures attendues dans `s96-10/captures/` (`21-avis-administrateur`, `22-avis-consultation`, `23-formulaire-apres-annulation`, `24-avis-allemand`). Gate complet, E2E complet, recette visuelle regardée : à l'orchestrateur.
