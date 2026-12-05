# Story 94-6 : crates, tests manquants

Status: drafted

*Fiche rédigée le 2026-12-06 (Sonnet 5.5), workflow `bmad-create-story`, sur `epic/94-nettoyage-issues-simples`. Étape 0 faite : les sept issues relues (`gh issue view`, lecture seule) et leur symptôme retrouvé au code. Rien n'a été compilé ni exécuté pour cette fiche : aucune mutation ci-dessous n'a encore été vue rouge ; c'est la tâche de développement.*

## Story

En tant que mainteneur de Kesh,
je veux que les tests de `kesh-api`, `kesh-db` et `kesh-report` qui devraient figer un comportement le figent vraiment — features d'un arbre `cargo tree`, nom composé d'une personne physique, collisions de doublon, garde du parent bancaire, ordre des refus de réactivation, absence de justificatif —,
afin qu'un changement de ces comportements rougisse un test, sans qu'aucun code de production ne change.

## Ce qui se lit au code

Les sept issues sont **encore vraies**, certaines **en partie** (#1705, #1708 : une partie de ce qu'elles réclament est déjà gardée, voir le tableau). **Aucun test à écrire ne révèle de défaut de comportement connu** : le code de production relu (`accounts.rs`, `onboarding.rs`) fait ce que dit `docs/api-external.md`. Si un test rougit sans mutation en développement, l'issue sort du lot et se déclare (CLAUDE.md § *Deux traitements*). Deux points de #1705 ne sont **pas** des tests Rust : voir D5.

| Issue | Site au code | Test à ajouter | Statut |
|---|---|---|---|
| #1402 | `crates/kesh-api/tests/configuration_transmise.rs:2404-2421` (`features_du_paquet`) : `rsplit_once(')').map_or("", …)` rend `""` quand la ligne n'a **pas** de chemin (`tiers v1.0.0 test-support,std`) donc `[]`. Pire que l'issue ne le dit : la garde `la_feature_de_test_n_entre_pas_en_production` (`:2376-2395`) lit `sans_dev.iter().all(\|f\| !f.iter().any(\|x\| x == nom))`, **vraie par construction** pour un paquet du registre. | D1 : `s_features_du_paquet` (`:2424`) asserte la ligne `tiers` (déjà dans la chaîne d'essai, jamais lue) ; le correctif du lecteur vit dans le même fichier de test. | vraie |
| #1403 | Même test, même chaîne d'essai : ni chemin portant `)`, ni paquet racine (`kesh-api v0.19.0 (/d/crates/kesh-api)`, sans espace avant le nom : `marque = " {paquet} v"` ne le trouve pas). | D1 : deux lignes de plus, deux assertions. | vraie |
| #1586 | `crates/kesh-api/src/routes/onboarding.rs:542-545` : `(Some(f), Some(l)) => format!("{f} {l}")`, sinon `body.name.trim()`. `crates/kesh-api/tests/onboarding_path_b_e2e.rs` : aucun test ne lit `lignes[0].0` quand un prénom est fourni — `:1289-1290` (prénom mêlé) lit `.1` et `.2`, `assert_lone_70_accepted` (`:1519`, prénom seul) lit `.1` ou `.2` ; seul `:1310` (prénom absent) lit `.0`. | D2 : trois affirmations de `name`. | vraie |
| #1652 | Inventaire clos au D3 (grep `DuplicatePolicy::Confirmed` et `confirmNotDuplicate` dans `crates/*/tests`). Les six sites de l'issue portent déjà un commentaire « écritures identiques à dessein (décor) » **sans** dire lesquels collisionnent. | D3. | vraie |
| #1705 | `crates/kesh-db/tests/account_groups.rs:933-1075` et `:1080-1180` ; `crates/kesh-api/tests/accounts_parent_guard_e2e.rs:775-805` ; `account_groups_e2e.rs:569-668`. Déjà gardés : `reuse`, parent d'un groupe créé et `PUT` au niveau dépôt ; compte de frais de `paypal` et `wise`, **clos** et **archivé** ; `POST /accounts` en HTTP (code seul, `details` non lus) ; réactivation. | D4 : `attach` ; compte du plan désigné par un compte bancaire **archivé** ; compte de frais d'un `stripe` ; `PUT /accounts/{id}` en HTTP ; `details` du `POST /accounts`. | **en partie** : quatre points sur cinq (voir D5) |
| #1708 | Ordre au code : `reactivate` (`accounts.rs:2310-2340`) juge `fx_designations_of_in_tx` puis `refuse_unfit_parent_in_tx` (`:3495-3510` : lien bancaire, désignation de facturation, devise mouvementée, mouvementé). Aucun test ne réunit deux conditions : `account_parent_change.rs:572` (une seule à la fois ; le cas « devise mouvementée » y vaut aussi pour « mouvementé »), `account_groups.rs:1080` (lien seul). | D6 : quatre tests de paires. | vraie |
| #1737 | `crates/kesh-report/tests/documents.rs:653-740` (`ac4_…`) : les négatifs ne passent que par `documents_of_entry` (`liste`) et `entries_with_documents` (`avec_justificatifs`), jamais par `generate_journal_report`, `generate_general_ledger` (qui lisent le même ensemble, `journal_report.rs:197`, `general_ledger.rs:940`). `crates/kesh-api/tests/journal_entry_documents_e2e.rs` : aucun négatif par la route ; `:313-321` (« la liste ne fige rien ») ne lit que `pdf_storage_path`. | D7. | vraie |

## Décisions

- **D1 — #1402 et #1403 : un lecteur correct, puis la sonde qui le prouve.** Dans `configuration_transmise.rs`, `features_du_paquet` lit les features **après la version** : sur le reste de la ligne après `" {paquet} v"`, retirer le jeton de version (jusqu'à la première espace) ; si ce qui reste commence par `(` (chemin, ou marque `(proc-macro)`), les features suivent la **dernière** `)` (un chemin peut en porter) ; sinon (paquet du registre) elles suivent directement. `s_features_du_paquet` reçoit, en plus de la chaîne actuelle (qu'il faut **laisser telle quelle** : elle porte déjà `tiers` et le suffixe `(*)`) : une ligne de chemin à parenthèse (`kesh-qrbill v0.19.0 (/d/crates (x)/kesh-qrbill) test-support`, sans oublier `(*)` final) et la ligne du paquet racine, avec leurs assertions : le paquet du registre rend `[["test-support","std"]]` ; la ligne à parenthèse rend `["test-support"]` ; le **paquet racine ne se lit pas** (`features_du_paquet(arbre, "kesh-api")` rend `[]` : c'est une dépendance que la garde cherche, la racine est hors sujet — l'assertion fige ce choix, elle ne l'invente pas). **Une assertion de montage** : la chaîne d'essai porte bien chacune des lignes (`arbre.lines().filter(|l| l.contains("tiers v1.0.0")).count() == 1`, etc.), pour qu'un retrait futur de la ligne ne vide pas le test en silence.
  - **Garde vraie par construction (finding de l'étape 0)** : le cas « paquet du registre » rendait `[[]]`, donc la garde (2) de `la_feature_de_test_n_entre_pas_en_production` serait restée verte si une feature de test d'un paquet du registre avait été activée. Le correctif de D1 ferme ce cas ; la mutation M1 le prouve.
- **D2 — #1586 : trois affirmations dans `onboarding_path_b_e2e.rs`.** (a) **Nouveau test** `coordinates_compose_the_name_from_first_and_last_name_1586` : `firstName: "Marie"`, `lastName: "Dupont"`, `name: "Démo SA"` (une raison sociale **non vide**, qui doit être écartée), puis `lignes[0].0 == "Marie Dupont"`, `.1 == "Marie"`, `.2 == "Dupont"`. (b) **Nouveau test** pour « nom absent, prénom présent » : `firstName: "Marie"`, pas de `lastName`, `name: "Démo SA"` → `lignes[0].0 == "Démo SA"` (la raison sociale saisie) et `.1 == Some("Marie")`, `.2 == None` ; **et de même** « nom présent, prénom absent » **si** ce cas n'est pas déjà couvert (`:1296-1310` couvre « les deux absents » : un prénom absent **avec** un nom fourni ne l'est pas ; l'issue le dit couvert, c'est inexact) — un test chacun. (c) `coordinates_accept_a_mixed_first_name_as_typed_1343` (`:1269`) gagne `assert_eq!(lignes[0].0, "Jean\u{AD}Pierre Dupont")`. (d) `assert_lone_70_accepted` gagne `assert_eq!(ligne.0, "Démo SA")`, la raison sociale d'un prénom ou d'un nom **seul** n'étant jamais composée. **Assertion de montage** : chaque test lit d'abord `lignes.len() == 1`. Aucun écran ne change : la recette visuelle ne s'applique pas.
- **D3 — #1652 : décider site par site au rouge, non au jugé.** Inventaire clos (grep `DuplicatePolicy::Confirmed` et `confirmNotDuplicate` dans `crates/*/tests`, relevé le 2026-12-06), **dix sites de décor** :
  1. `kesh-db/tests/journal_entries_foreign_currency.rs:182` (`creer`, partagé) ;
  2. `kesh-api/tests/journal_entries_foreign_currency_e2e.rs:178` (`post`, partagé : pose `confirmNotDuplicate` sur **tout** corps) ;
  3. `kesh-report/tests/general_ledger.rs:95` ;
  4. `kesh-db/tests/grouped_settlements.rs:304` ;
  5. `kesh-db/tests/invoice_write_off.rs:150` ;
  6. `kesh-api/tests/reconciliation_group_e2e.rs:371` ;
  7. `kesh-api/tests/reconciliation_group_e2e.rs:1752` ;
  8. `kesh-api/tests/reconciliation_compte_prestataire_e2e.rs:499` (**sans** commentaire) ;
  9. `kesh-db/tests/fiscal_years_repository.rs:1036` ;
  10. `kesh-db/tests/supplier_invoices_internal_number.rs:105` (`creer`) et `:578` (la même forme sur les factures fournisseur, `supplier_invoices::DuplicatePolicy` : règle 2, sans numéro, même date et même montant).

  **Hors inventaire, objet du test** (le doublon est la chose jugée, `Confirmed` y est voulu) : `journal_entry_conversions.rs:341-388`, `journal_entry_duplicate*.rs`, `supplier_invoice_duplicate*.rs`, `journal_entries_fx_ecrans_e2e.rs:1611-1655`. **Procédure par site** : (i) poser la politique par défaut (`DuplicatePolicy::Refuse`, ou retirer `confirmNotDuplicate`) ; (ii) jouer le seul binaire ; (iii) **rouge** → le site est une vraie collision de décor : il garde `Confirmed`, et son commentaire dit « **tous les appels, collision ou non** » en nommant quels appels collisionnent (le test et la ligne qui rougissent, relevés au journal) ; (iv) **vert** → le site n'a jamais collisionné : il passe à la politique par défaut, et la sonde du point (v) le garde ; (v) pour un site des deux premiers cas partagés (1, 2), une **assistance** `creer_distincte` / variante qui prend la politique en paramètre, plutôt qu'un `Confirmed` en bloc : seuls les appels qui collisionnent la passent. **Les écritures se rendent distinctes** (libellé, montant) quand l'objet du test n'est pas le doublon et que la distinction ne change rien à ce qu'il juge ; **sinon on commente**, comme le dit l'issue. Le **tableau final des dix sites** (rouge / vert à la politique par défaut, décision) s'écrit au Dev Agent Record, d'après le journal des exécutions : un site non décidé par exécution est un site non traité (« couverture supposée », mémoire `tests-qui-prouvent-moins`).
- **D4 — #1705 : quatre tests, sur les gardes déjà en place.**
  - (a) **`attach`** : au niveau dépôt (`account_groups.rs`), `rattacher(lie_id, membres)` avec un compte du plan désigné par un compte bancaire **et** qui a déjà un sous-compte actif (un `attach` exige un groupe : `notAGroup` sinon, `rattacher_et_ses_refus`, `:475`) → `AccountParentBankLinked`, `group_index`/`account_id` à l'étape, rien d'écrit ; **et** en HTTP (`account_groups_e2e.rs`) : `kind: "attach"` → `409 ACCOUNT_PARENT_BANK_LINKED`, `details.groupStep == { groupIndex: 0, accountId }`.
  - (b) **Compte bancaire archivé** qui désigne le **compte du plan** (`journal_account_id`, non le compte de frais : celui-ci est déjà gardé `:1048-1060`, `:1149`) : `UPDATE bank_accounts SET archived = TRUE` puis le rangement reste refusé ; **idem clos** (`closed_on`). Le test de `:1080` (réactivation) en pose la forme.
  - (c) **Compte de frais d'un `stripe`** : `prestataire(&pool, &s, "stripe", frais)` (la fonction l'accepte, `:892-894`) dans `compte_de_frais_partage_ne_devient_pas_groupe` ou un test voisin : refusé, le refus nomme le compte bancaire ; **et** le compte de versement d'un Stripe, qui est un compte bancaire dont le compte du plan est `journal_account_id` (doc-comment de `refuse_bank_linked_parent_in_tx`) : même refus.
  - (d) **HTTP** (`accounts_parent_guard_e2e.rs`, qui ne couvre aujourd'hui que le code du `POST /accounts`, `:798-806`) : `PUT /accounts/{id}` (`ranger_sous`) vers un compte lié → `409 ACCOUNT_PARENT_BANK_LINKED`, `details { parentAccountId, parentNumber, bankAccountId, bankName }` lus **tous les quatre**, parent inchangé ; et le même `details` pour `POST /accounts` (le test `ordre_des_refus_…` ne les lit pas).
- **D5 — #1705 : deux points ne sont pas des tests, et ne se coderont pas ici.** *Décision du Project Lead demandée ; la fiche ne tranche pas.*
  - **Le double appel pour le parent d'un groupe créé** (`guard_parent_change_in_tx`, `accounts.rs:1899`, puis `create_in_tx`, `:281`) : les deux appels jugent **la même condition sur la même entrée, dans la même transaction**. Retirer l'un ou l'autre ne change **aucune** sortie observable : un test n'y peut rien (il serait vrai par construction, ou ne rougirait jamais). Deux issues propres : **écrire la redondance comme voulue** (une ligne de commentaire au site, rien de plus : défense en profondeur ; c'est ce que la fiche recommande), ou **retirer un appel** (code de production : story de dette, pas ici). Cette fiche écrit seulement l'**angle mort assumé** au Dev Agent Record si le Project Lead retient la première voie.
  - **Le sélecteur de parent du formulaire du plan** (`frontend/src/lib/features/accounts/account-options.ts`) ne filtre pas les comptes désignés : c'est un **comportement de l'écran** (l'API refuse déjà, `409`), et le frontend n'est pas de ce module (tests seulement). L'issue **ne se ferme pas** sur cette story : elle sort du lot et, **si le Project Lead le décide**, se scinde (la règle « une issue par problème ») : #1705 garde les quatre points Rust (D4), une issue neuve (P4, `enhancement` ou `bug` selon l'avis) porte le filtre du sélecteur. Rien n'est ouvert par cette fiche.
- **D6 — #1708 : quatre tests de paires dans `crates/kesh-db/tests/account_parent_change.rs`**, qui porte déjà les montages de désignation de change (`:241-290`) et de devise mouvementée (`:572`). Chacun pose un compte parent qui réunit **deux** conditions, un sous-compte archivé, puis `accounts::reactivate`, et affirme **le code rendu** (la variante), `reactivated_number == Some(numéro du sous-compte)` quand la variante le porte, le sous-compte archivé, le parent inchangé (`postable`, `version`) :
  1. **change + lien bancaire** → `AccountIsFxDifferenceAccount` (compte de gains désigné par la société, **et** compte du plan d'un compte bancaire) ;
  2. **change + devise mouvementée** → `AccountIsFxDifferenceAccount` (la paire que l'issue nomme : change avant `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`) ;
  3. **lien bancaire + désignation de facturation** → `AccountParentBankLinked` ;
  4. **désignation de facturation + devise mouvementée** → `AccountParentDesignated`.

  Avec la paire **lien bancaire + devise mouvementée** (`AccountParentBankLinked`, la troisième de l'issue), **cinq** tests, couvrant la chaîne **change < lien < désignation < devise mouvementée < mouvementé** de `docs/api-external.md:1435` par ses paires adjacentes **et** la paire que l'issue nomme ; la dernière paire (devise mouvementée < mouvementé) est **déjà gardée** par `:596-630` (un parent en devise mouvementé est aussi mouvementé, et rend la variante de devise). **Assertion de montage** dans chaque test : les **deux** conditions sont posées, relues par une requête **avant** `reactivate` (sans cela, un test qui ne pose qu'une condition passerait avec n'importe quel ordre) ; un `CHECK` de `accounts` peut refuser un compte de gains en devise : **dans ce cas, sortir la paire 2 et l'écrire**, sans forcer la base (SQL direct, comme `:581-594`, est admis). Le HTTP n'est pas rejoué : le mappage de chaque variante est déjà couvert.
- **D7 — #1737 : les négatifs par les trois chemins, la lecture qui ne fige rien en trois mesures.**
  - (a) `kesh-report/tests/documents.rs` : à la fin de `ac4_…`, **pour chaque écriture de `negatifs`** (le même ensemble, sans le recopier), relire `generate_journal_report` et `generate_general_ledger` (les appels de `ac3_…`, `:580-610`, en fonction commune `rapports(&pool, &ctx) -> (journal, grand livre)`, DRY) et affirmer `has_documents == false` **de façon indépendante** : la valeur **n'est pas** dérivée de `liste` (l'`ac3_…` écrit `attendu = !liste(…).is_empty()`, qui n'éprouve rien si `liste` et le rapport se trompent ensemble). **Montage** : chaque écriture négative se **retrouve** au journal (`journal.journals.flat_map(entries).any(|r| r.entry_id == e)`) et au grand livre ; sinon, la mesure ne porterait sur rien. La vente positive `e_fa` reste le contrôle positif (`has_documents == true` aux deux).
  - (b) `kesh-api/tests/journal_entry_documents_e2e.rs` : un test de négatifs par la **route** (`GET` des documents de l'écriture) → `200` et `[]` pour : une **écriture manuelle sans pièce** ; l'écriture d'achat dont le document est **écarté** (`discarded`) ; (la liste des autres cas de `ac4_…` reste au rapport : le fichier e2e n'en reprend que deux, les cas qui n'ont pas besoin de la société B). Le journal HTTP (`/reports/journals`) dit `hasDocuments: false` pour les mêmes. Montage minimal par SQL, aux formes de `documents.rs:254-306` (`facture_fournisseur`, `document`) ; **extraire** ces deux fonctions dans `crates/kesh-api/tests/common/` seulement si le fichier e2e n'en a pas l'équivalent (pas de copie).
  - (c) `la_facture_validee_passe_de_not_frozen_a_frozen_apres_le_pdf` : « la liste ne fige rien » lit **aussi** `invoices.version` (avant et après **chaque** lecture de la liste, égale) et **l'absence de trace d'audit** (`common::audit_traces::max_audit_id` avant, `audit_depuis` après : **aucune** ligne nouvelle) — pas seulement `pdf_storage_path`. **Montage** : la sonde d'audit est **positive** ailleurs dans le test : le `GET /pdf` qui suit fige la facture, et le test relève ce qu'il écrit (`version` ou trace) : une mesure qui ne voit rien après l'écriture qu'elle surveille ne prouve rien.

## Critères d'acceptation

1. **AC-1 (#1402, #1403).** `features_du_paquet` lit les trois formes (chemin, registre sans chemin, chemin à parenthèse) ; `s_features_du_paquet` les asserte, avec le paquet racine ; les assertions de montage passent ; M1 à M3 rougissent chacune, annulées elles verdissent.
2. **AC-2 (#1586).** Les affirmations de D2 (a) à (d) sont en place ; M4 à M6 rougissent.
3. **AC-3 (#1652).** Les dix sites sont décidés **par exécution**, le tableau est au Dev Agent Record, chaque site qui garde `Confirmed` dit lesquels de ses appels collisionnent ; chaque site passé à la politique par défaut est vert et gardé par sa sonde (M7).
4. **AC-4 (#1705).** Les quatre tests de D4 sont en place ; M8 à M11 rougissent. Le double appel et le sélecteur de parent : **décision du Project Lead rendue** (D5) avant la clôture de la story, ou la story ne ferme **pas** #1705.
5. **AC-5 (#1708).** Les cinq tests de D6 (ou quatre et la paire sortie, écrite) passent, chacun avec son assertion de montage ; M12 à M14 rougissent.
6. **AC-6 (#1737).** D7 (a), (b), (c) en place ; M15 à M17 rougissent.
7. **AC-7 (aucun code de production).** `git diff --stat main..HEAD -- 'crates/*/src/*'` est **vide** (pathspec avec `/*`, mémoire `pathspec-git-muet` : une sonde positive d'abord) ; **sinon** la story s'arrête et déclare l'issue qui a révélé le défaut.
8. **AC-8 (manuel, règle du 2026-12-01).** Aucune règle visible ne change (tests seulement) : rien à écrire au manuel ; la tâche 9 le dit en une ligne et vérifie que l'ordre des refus de `docs/api-external.md:1434-1435` concorde avec ce que D6 fige.
9. **AC-9 (gates).** Voir tâche 10. Le story file n'affirme que ce qui a tourné.

## Mutations de contrôle

*Une mutation ne prouve rien si elle n'est pas exécutée* (mémoire `tests-qui-prouvent-moins`) : chaque ligne se **joue**, se consigne (diff, journal, rouge puis vert) dans `kesh-gate-logs/e94/94-6/`, et **le fichier se touche après annulation** (cargo garde sinon le binaire muté, mémoire `mutation-restauree-binaire-perime`). Les mutations touchent **du code de production le temps d'un essai** : elles s'annulent toutes, le diff final n'en porte aucune (AC-7).

| # | Test | Mutation | Rouge attendu |
|---|---|---|---|
| M1 | D1 | dans `features_du_paquet`, rendre `[]` si la ligne n'a pas de `)` (l'état d'avant) | l'assertion `tiers` |
| M2 | D1 | `rsplit_once(')')` → `split_once(')')` | la ligne à parenthèse |
| M3 | D1 | `marque = format!("{paquet} v")` (sans l'espace de tête) | la ligne racine (assertion `[]` du paquet racine) |
| M4 | D2 (a) | `onboarding.rs:543` : `format!("{l} {f}")` | le nom composé |
| M5 | D2 (a) | `(Some(f), Some(l))` → `_ =>` seul bras : `body.name.trim()` | le nom composé et le prénom mêlé |
| M6 | D2 (b) | ajouter un bras `(Some(f), None) => f.clone()` | « nom absent, prénom présent » ; `assert_lone_70…` |
| M7 | D3 | pour un site passé à la politique par défaut : y ajouter **un second appel identique** | la sonde du site (le doublon n'est plus masqué) |
| M8 | D4 (a) | dans `apply_groups` (`accounts.rs`), sauter `guard_parent_change_in_tx` pour `GroupKind::Attach` | `attach` (dépôt et HTTP) |
| M9 | D4 (b) | `refuse_bank_linked_parent_in_tx` : `journal_account_id = ?` → `(journal_account_id = ? AND archived = FALSE)` (si `archived` est une colonne de `bank_accounts` ; sinon sa forme réelle, `closed_on IS NULL` pour le clos) | le compte du plan d'un compte bancaire archivé (puis clos) |
| M10 | D4 (c) | même requête : `OR (fee_account_id = ? AND provider <> 'stripe')` | le compte de frais d'un stripe |
| M11 | D4 (d) | `routes/accounts.rs` (PUT) : ne pas rendre `details` du refus, ou `409` → `422` pour `AccountParentBankLinked` **à la seule route PUT** | `PUT` HTTP |
| M12 | D6 | dans `reactivate`, déplacer `fx_designations_of_in_tx` **après** `refuse_unfit_parent_in_tx` | paires 1 et 2 |
| M13 | D6 | échanger `refuse_bank_linked_parent_in_tx` et `refuse_designated_parent_in_tx` (`:3501-3502`) | paire 3 |
| M14 | D6 | échanger `refuse_designated_parent_in_tx` et `refuse_foreign_parent_with_entries_in_tx` ; et lien/devise | paires 4 et 5 |
| M15 | D7 (a) | `journal_report.rs:253` : `has_documents: true` pour toute écriture présente dans l'ensemble **de la période seule** (retirer le filtre de société de `entries_with_documents`) | journal, grand livre (les négatifs de la société B) |
| M16 | D7 (b) | `documents_of_entry` : retirer le filtre `status <> 'discarded'` de la branche achat | la route, l'écriture écartée |
| M17 | D7 (c) | dans la route des documents, ajouter un `UPDATE invoices SET version = version + 1` ou une écriture d'audit, **sans** toucher `pdf_storage_path` | `version`, puis l'audit |

## Tâches

- [ ] **0. Étape 0 et mise en place.** Reprendre `main` dans la branche d'epic si elle a avancé ; relire si un epic qui touche `kesh-api/tests/accounts_parent_guard_e2e.rs`, `account_groups*`, `onboarding_path_b_e2e.rs` ou `kesh-report/tests/documents.rs` est entré dans `main` (`git diff --name-only`) ; **recouper avec la 94-5** (aucun fichier commun au relevé : `kesh-db/tests/lexique/`, `bank_account_closed_inventory.rs`, `date_du_jour_garde.rs`, `textes_coherents.rs` y sont ; ici, aucun). Brancher avant le premier `Edit`.
- [ ] **1. #1402 et #1403 (D1).** Écrire d'abord les assertions (rouges sur le lecteur actuel : `tiers` rend `[[]]`, preuve que l'état initial est rouge), puis le lecteur ; M1 à M3.
- [ ] **2. #1586 (D2).** Tests rouges par mutation d'abord (M4 à M6), jamais « verts du premier coup » : un test qui passe sur le code actuel et sur la mutation ne prouve rien.
- [ ] **3. #1708 (D6).** Cinq tests, montage assertionné ; M12 à M14.
- [ ] **4. #1705 (D4).** Quatre tests ; M8 à M11 ; **attendre la décision de D5** pour le double appel et le sélecteur.
- [ ] **5. #1737 (D7).** (a), (b), (c) ; M15 à M17.
- [ ] **6. #1652 (D3).** **En dernier** : c'est le plus large (dix sites, une dizaine de binaires à rejouer) et le plus décomposable ; si la durée de la story l'impose, il se sort **entier** (sa fiche propre) plutôt qu'en partie (CLAUDE.md : « une issue, une release »).
- [ ] **7. Grep du symptôme.** Voir tableau ci-dessous.
- [ ] **8. Doc-comments.** Les commentaires de décor de la tâche 6 ; le doc-comment de `features_du_paquet` (« la liste qui suit la parenthèse du chemin » devient exact) ; l'en-tête de chaque test neuf (issue, mutation, rouge).
- [ ] **9. Manuel (AC-8).** Aucune règle visible : « rien à écrire » en une ligne au compte rendu ; contrôle de `docs/api-external.md:1434-1435` contre l'ordre figé par D6, aplati si un PDF le cite (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, PDF de la v0.24.1).
- [ ] **10. Gates (voir Dev Notes).** L'exception `kesh-db` (gate complet en cours de boucle) ne joue pas : aucune migration, aucun repository (les mutations s'annulent) ; gate ciblé entre deux passes, gate complet au push.

## Grep du symptôme (étape 0, 2026-12-06)

| Symptôme (valeur) | Sites | Sort |
|---|---|---|
| `features_du_paquet` (#1402, #1403) | `configuration_transmise.rs:2381`, `:2392`, `:2404`, `:2432`, `:2435` | seul fichier ; doc-comment relu |
| `DuplicatePolicy::Confirmed` / `confirmNotDuplicate` (#1652) | dix sites de D3, plus les quatre objets du test | tableau de D3 |
| `ACCOUNT_PARENT_BANK_LINKED` (#1705) | `kesh-db/src/errors.rs:3125`, `kesh-api/src/errors.rs:5749`, `docs/api-external.md:1434`, `:1784`, frontend `group-proposals.ts`, `groups/+page.svelte` | aucun changement de code ; `docs/api-external.md` concorde |
| `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` à la réactivation (#1708) | `docs/api-external.md:1434-1435` | concorde avec le code relu |
| `has_documents` (#1737) | `journal_report.rs:197,253`, `general_ledger.rs:940,1050`, tests de `kesh-report/tests/documents.rs` | D7 |
| `lignes[0].0` à `firstName` (#1586) | `onboarding_path_b_e2e.rs:1289-1310`, `:1391`, `:1519-1560` | D2 |

## Dev Notes

- **Modules touchés** : `kesh-api` (`tests/{configuration_transmise,onboarding_path_b_e2e,accounts_parent_guard_e2e,account_groups_e2e,journal_entry_documents_e2e,journal_entries_foreign_currency_e2e,reconciliation_group_e2e,reconciliation_compte_prestataire_e2e}.rs`, `tests/common/` si D7 (b) l'exige), `kesh-db` (`tests/{account_groups,account_parent_change,journal_entries_foreign_currency,grouped_settlements,invoice_write_off,fiscal_years_repository,supplier_invoices_internal_number}.rs`), `kesh-report` (`tests/{documents,general_ledger}.rs`). **Trois crates, tests seulement** : sous la borne de cinq modules du splitting préventif.
- **Taille** : **à l'estimation, une journée et demie plutôt qu'une** (sept issues, dix sites pour #1652, dix-sept mutations à **jouer**, dont huit dans du code de production à annuler). **Ce qu'on sort si la journée presse, sans trancher** : #1652 entière (dix binaires à rejouer, la plus large, la plus indépendante des six autres) ; puis, en second, #1737 (b)+(c) (le montage HTTP). **Ne pas** couper en deux #1705 par la fiche : D5 le demande au Project Lead.
- **Gates** (`CLAUDE.md` § *Test Locally First*, rien n'a tourné pour cette fiche) : base remise à zéro avant le gate complet ; entre deux, gate ciblé `cargo nextest run -E 'binary(<…>)'` sur chaque binaire touché ; gate complet (`scripts/test-fast.sh`, puis `scripts/gate-ci.sh` **une fois**) avant le push. Les mutations passent par `scripts/mem-guard.sh`. L'E2E Playwright **ne s'impose pas** : aucun fichier du frontend, aucun écran.
- **Pas de recette visuelle** : aucun contrôle visible ne change.
- **Mémoire `tests-qui-prouvent-moins`** : (1) un test sans assertion **positive** de montage est suspect (D1, D6, D7 en portent) ; (2) la couverture ne se **suppose** pas : la table de D3 se remplit par exécution ; (3) une mutation non exécutée ne compte pas. **Détecteur partant du symptôme** : l'inventaire de D3 et les `negatifs` de D7 sont des ensembles clos relevés par grep, non des listes de l'issue.
- **Recoupements** : **94-5** (outillage de tests de `kesh-api`/`kesh-db`, aucun fichier commun au relevé : `bank_account_closed_inventory.rs` y est, pas ici) ; **94-8** (`kesh-api/src/errors.rs`, replis : aucun fichier ici) ; **Epic 91** et tout epic qui touche `kesh-api/src/routes/accounts.rs` ou `kesh-db/src/repositories/accounts.rs` : les mutations M8 à M14 s'y jouent le temps d'un essai, sans diff final ; à relire au rebase.
- **Constats voisins, hors périmètre, à tracer par l'orchestrateur** (une issue chacun) : (1) le filtre du sélecteur de parent du plan (D5, deuxième point) ; (2) le double appel du garde du parent d'un groupe créé (D5, premier point), si le Project Lead retient de le retirer.

### Notes de version (pour le CHANGELOG, assemblé à la release)

Aucune : tests seulement, aucun comportement n'a changé.

### References

- `_bmad-output/planning-artifacts/epic-94-nettoyage-issues-simples.md` § 94-6 et *Lancement (synchro)*.
- `CLAUDE.md` : § *Cadence* (deux traitements), § *Toute règle visible s'écrit au manuel*, § *Inventorier les sites NON RÉSOLUS*, § *Les cas rares s'écrivent*, § *Pendant une boucle de revue*, § *Test Locally First*.
- Mémoires : `tests-qui-prouvent-moins`, `mutation-restauree-binaire-perime`, `detecteur-part-du-symptome`, `pathspec-git-muet`.
- Précédents : 49-1b (`configuration_transmise.rs`, feature de test), 48-13 et 48-15 (`onboarding.rs`, nom composé), 53-1a (politique de doublon), 46 (garde du parent bancaire, PR #1600), 37-1 (désignations de change), 55-3a (justificatifs).

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-06 | Fiche rédigée (Sonnet 5.5) : sept issues relues au code, aucune déjà corrigée en entier ; **quatre écarts à l'énoncé des issues** — #1402 : la garde est vraie par construction pour un paquet du registre (pas seulement un manque de sonde) ; #1586 : le cas « nom présent, prénom absent » n'est pas couvert, contrairement à ce que dit l'issue ; #1652 : dix sites de décor, non six, dont deux hors de la liste de l'issue (`fiscal_years_repository.rs`, `reconciliation_compte_prestataire_e2e.rs`) et la famille des factures fournisseur ; #1705 : une part est déjà gardée (frais paypal et wise, clos et archivé, `POST /accounts` HTTP, `reuse`) ; **deux points de #1705 ne sont pas des tests** (double appel : vrai par construction ; sélecteur de parent : comportement de l'écran) : décision demandée (D5) ; taille estimée à une journée et demie, #1652 proposée à la sortie si besoin. Aucune validation lancée. |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
