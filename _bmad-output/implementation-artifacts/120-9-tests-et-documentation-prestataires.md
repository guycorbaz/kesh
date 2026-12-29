# Story 120-9 : tests manquants et documentation, comptes de prestataires et rapports (lot sans risque)

Status: review

*Fiche rédigée le 2026-12-28, équivalent de `bmad-create-story` sans interaction, code lu à `aff46430d` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0. **Aucun comportement ne change** : ni migration, ni route, ni champ, ni code d'erreur, ni texte i18n, ni code de TVA.*

## Story

En tant que développeur ou intégrateur,
je veux que la documentation et les commentaires disent ce que fait le code, et que les règles déjà écrites soient tenues par un test,
afin qu'une régression se voie et qu'une intégration ne parte pas d'une phrase fausse.

## Comment lire cette fiche

- **18 issues retenues** ; trois doublons se ferment avec elles : #1593 et #1663 avec #1701, #1662 avec #1598 (21 issues fermées).
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture).
- **Test neuf** : le code de production étant juste, le test passe vert d'emblée. Le « rouge » se prouve par la **mutation** nommée, jouée une fois puis retirée (toucher le fichier après restauration : cargo garde le binaire muté), et consignée au Dev Agent Record.
- **Un test neuf qui rougit sans mutation révèle un défaut** : l'issue sort du lot, le défaut suit son propre chemin, une ligne au Change Log.

Chemins : `T` = `crates/kesh-api/tests` ; `R` = `T/paypal_reconciliation_e2e.rs` ; `API` = `docs/api-external.md` ; `M` = `docs/manual/fr/chapitres/utilisateur/comptes-prestataires.tex` ; `A` = `_bmad-output/implementation-artifacts`.

| § | Issue | Nature | Fichier |
|---|---|---|---|
| 1 | #1701 (#1593, #1663) | commentaire et assertion | `T/audit_route_registry.rs` |
| 2 | #1702 | guide de l'API | `API` |
| 3 | #1598 (#1662) | guide de l'API | `API` |
| 4 | #1567 | guide de l'API | `API` |
| 5 | #1672 | manuel | `M` |
| 6 | #1579 | manuel | `M` |
| 7 | #1630 | commentaires | `routes/companies.rs`, `settings.types.ts` |
| 8 | #1493 | commentaire | `routes/provider_accept.rs` |
| 9 | #1566 | nom de test | `R` |
| 10 | #1575 | test | `R` |
| 11 | #1576 | tests | `R` |
| 12 | #1577 | test | `R` |
| 13 | #1625 | test | `features/wise/wise-labels.test.ts` |
| 14 | #1635 | test | `reconciliation/wise/wise-page.test.ts` |
| 15 | #1636 | test | `T/mcp_outils_e2e.rs` |
| 16 | #1638 | aide de test et test | `crates/kesh-report/src/texte_pdf.rs` |
| 17 | #1749 | annotation datée | `A/55-3a-justificatifs-serveur.md` |
| 18 | #1751 | annotation datée | `A/55-3b-justificatifs-ecran.md` |

**Modules dont le code de production change** : `kesh-api` (commentaires), `kesh-report` (soutien de tests logé dans `src/`), `frontend/src/lib/features/settings` (commentaire). Trois.

## § 1 — #1701 : le point (vi) du registre d'audit oublie des routes rejouées

**Défaut.** `T/audit_route_registry.rs:182` écrit un total (« cinquante-quatre routes `SansEcritureAuJournal` sont rejouées ») qu'aucune assertion ne tient. `stripe_imports::create` (`routes/stripe_imports.rs:410`, par `provider_imports::import_lines`, enveloppe `:474`) n'est nommée que dans la table ; les deux téléchargements (`paypal_downloads::create`, `stripe_downloads::create`), rejoués dans leur tâche de fond (`paypal_downloads.rs:244`, `stripe_downloads.rs:258`), ne sont pas nommés. Deux handlers directs manquent aussi : `accounts::archive_account` (enveloppe `routes/accounts.rs:1025`) et `vat_codes::delete_vat_code` (`routes/vat_codes.rs:1177`).

**Correctif.** Nommer les cinq routes au point (vi). **Retirer le total de la phrase de tête** (« des routes `SansEcritureAuJournal` sont rejouées quand même ») et n'en écrire aucun nouveau ; les relevés datés restent, ce sont des relevés.

**Garde** (`T/audit_route_registry.rs`), test `les_appelantes_d_enveloppe_hors_registre_sont_ecrites` :

- parcourir par `syn` les `fn` (libres et méthodes) de `src/routes/*.rs` et de `src/exchange_rates/recuperation.rs`, hors modules `#[cfg(test)]` ;
- retenir celles dont le corps **appelle** un nom d'`ENVELOPPES` ou `PRIMITIVE` (`ChercheEnveloppe`, `accepte_primitive: true`) : des appels, non du texte (`provider_imports.rs:15` cite l'enveloppe en commentaire) ;
- ôter les handlers de `LIB_ROUTES` et `TEST_ENDPOINT_ROUTES` ;
- **comparer l'ensemble obtenu à une liste écrite**, chaque entrée commentée de ses routes. Relevé à la rédaction (recherche textuelle, à confirmer par `syn`) : `accounts::apply_groups_checked`, `exchange_rates::acquitter`, `payment_batches::get_payment_batch_pain001` (route `GET`), `provider_imports::import_lines`, `recuperation::copier_pour`, `recuperation::ecrire`.

**Mutations** : retirer l'enveloppe de `exchange_rates::acquitter` : rouge ; retirer `import_lines` de la liste écrite : rouge.

**Angle mort** : un handler direct `SansEcritureAuJournal` qui perd son enveloppe ne fait rien rougir dans ce registre.

**Manuel** : rien (`le_manuel_dit_le_compte_du_registre` compte autre chose).

## § 2 — #1702 : les interblocages du guide ignorent les prestataires

**Défaut.** `API:5523` (« Interblocages ») ne cite ni `POST /paypal/accept`, `/stripe/accept`, `/wise/accept`, ni les trois imports.

**Correctif.** Les trois acceptations dans la première liste (elles écrivent au journal). `POST /paypal-imports`, `/wise-imports`, `/stripe-imports` dans la partie « Rejouent aussi » (ils n'écrivent pas au journal, et se croisent avec un geste sur un compte bancaire). Une phrase pour les téléchargements, fermés aux clés, rejoués en tâche de fond. Relire les accepte des clés `read-write` au code avant d'écrire.

**Test** : aucun (texte) ; `textes_coherents` reste vert. **Manuel** : rien.

## § 3 — #1598 : les frais d'un versement Stripe

**Défaut.** `API:2594` : « et tout identifiant Stripe pour des frais ». Au code (`crates/kesh-reconciliation/src/stripe.rs:226-232`, `same_key_kind`), c'est faux pour des frais dont la clé est un `po_…` (frais d'un versement) : seul un `po_…` compte ; une transaction sans clé d'un genre connu n'en compte aucun. La même ligne dit de la clé des frais « jamais le `txn_…` ni le `po_…` », ce que le cas des frais d'un versement contredit.

**Correctif.** Écrire les trois cas, et corriger dans le même geste la phrase sur la clé : des frais portent l'objet lié de leur ligne (`ch_…` ou `py_…`), ceux d'un versement son `po_…`, jamais le `txn_…`. La seconde moitié de l'issue (`lib.rs`, `po_` omis) est déjà faite : `lib.rs:31` cite `ch_`/`py_`/`po_`.

**Manuel** (`M`, inexact au même bord) :

- R050 : avant « Une autre ligne n'en a aucun que Kesh reconnaisse », ajouter « Les frais d'un versement portent son `po_`. » ;
- R056 : après « ne compte pas », ajouter « Exception chez Stripe : pour les frais d'une charge ou d'un paiement, un identifiant de versement (`po_`) compte aussi. »

## § 4 — #1567 : motifs que `already_posted` précède

**Défaut.** `API:2206` à `2207` : la phrase « avant tout autre motif » du volet PayPal énumère `fee_account_missing` et `no_rule` seuls, alors que la règle (`provider_review.rs:761-774`) passe aussi avant `conversion_unpaired` et `withdrawal_foreign_currency`.

**Correctif.** PayPal : ajouter ces deux motifs, comme le volet Stripe énumère les siens. Wise (`API:2570` à `:2582`, « avant les motifs qui conseillent d'écrire (`no_rule`, `fee_account_missing`) ») : **ne pas recopier PayPal**, Wise ne rend ni l'un ni l'autre ; ce qui manque est l'écart `conversion_half_missing` (`crates/kesh-reconciliation/src/wise.rs:319`), qu'une moitié déjà comptabilisée ne reçoit pas.

**Manuel** : rien, `M` dit « Ce motif passe avant tous les autres » (R048).

## § 5 — #1672 : le centime du frais d'un paiement par carte Wise

**Défaut.** Dans l'écriture unique (`routes/wise.rs`, `accept_card_group`), le frais est converti au cours séparément de la part de son solde (`fx_chf`, arrondi au centime) ; l'écart d'arrondi tombe dans la différence de change (`credited - merchant_chf - fees_chf`). Le manuel ne le dit pas.

**Correctif** (`M`, règle R221, § *Wise : un paiement par carte converti*) : « La différence de change va au compte de perte ou de gain de la société. L'arrondi de la conversion des frais, d'un centime au plus par solde, en fait partie. »

**Test** : aucun. **Manuel** : la phrase ci-dessus.

## § 6 — #1579 : changer le compte lié après la suppression d'un relevé

**Déjà fait en grande partie** : le changement est refusé tant qu'une transaction existe (`409 PROVIDER_ACCOUNT_IN_USE`, `routes/bank_accounts.rs`, `refuse_provider_change_in_use`), et le manuel le dit (R014). **Reste** : un relevé sans transaction rapprochée se supprime, solde de prestataire compris ; une fois tous supprimés, le compte lié redevient modifiable, et une écriture restée sur l'ancien compte n'est plus reconnue au réimport (`provider_accept.rs:399` lit le compte actuel).

**Correctif** (`M`, après R014) : « Si vous supprimez tous les relevés d'un solde, gardez son compte lié : sur un autre compte, Kesh ne reconnaîtrait plus les écritures déjà passées et proposerait de nouveau leurs transactions. »

## § 7 — #1630 : deux commentaires disent « paypal » seul

`crates/kesh-api/src/routes/companies.rs:719` et `frontend/src/lib/features/settings/settings.types.ts:134`. Écrire `"paypal"`, `"stripe"`, `"wise"` ou `null`. **Test et manuel** : rien.

## § 8 — #1493 : « relecture des réglages sous les verrous »

**Défaut.** `routes/provider_accept.rs`, en-tête, point 2 (`:35-36`) : la lecture (`:1299`, `list_provider_balances`) est ordinaire ; les verrous nommés ne couvrent pas `PUT /bank-accounts/{id}`.

**Correctif** : le commentaire seul. Dire : lecture ordinaire sous les verrous nommés ; un changement concurrent du compte de frais n'est pas sérialisé ; une proposition `fee` compare le compte à celui de la revue (`accept_fee`, `provider_accept.rs:2250`, `provider_settings_changed`) ; une proposition `card_group` écrit au compte de frais relu ici, sans comparaison, rejugé actif, imputable et de charge (`routes/wise.rs`, `fee_account_of` puis `check_counterparty`) ; la garde `PROVIDER_ACCOUNT_IN_USE` protège libellé et compte lié. La variante verrouillante n'est **pas** employée (ce serait un changement de comportement).

## § 9 — #1566 : nom de test trop large

`R:1485` : renommer `meme_identifiant_sur_deux_comptes_aucun_faux_deja_comptabilise` en `meme_identifiant_sur_deux_comptes_regle_bornee_au_compte_du_plan` ; le commentaire dit déjà la borne. Greper l'ancien nom (les fiches passées ne se réécrivent pas).

## § 10 — #1575 : la moitié débitée d'une conversion, détachée

**Test** (`R`, après `conversion_chf_en_une_ecriture_puis_annulation_d_un_cote`, `:988`) : `moitie_debitee_detachee_jamais_reecrite`. Aides : `monter`, `importer(&fichier_conversion_chf())`, `tx`, `revue`, `proposition`, `accepter`, `post(…/cancel)`, `etat`, `ecritures`.

**Déroulé** : accepter la conversion (garder la proposition `conv`) ; annuler le rapprochement de **`chf`**. **Assertions** : `chf` est en `toReview`, code `already_posted`, `details.journalEntryId` ; renvoyer `conv` : `accepted == []`, `failed == [{bankTransactionId: chf, errorCode: "PROVIDER_TRANSACTION_ALREADY_POSTED", details: {journalEntryId}}]` ; `ecritures()` inchangé ; `eur` reste rapprochée.

**Mutation** : `accept_conversion` (`provider_accept.rs:2519`) lit le débit par `rejudge` au lieu de `rejudge_writing` : le refus devient `PROVIDER_PROPOSAL_STALE`.

Le second cas proposé par l'issue (moitié créditée détachée) est déjà couvert à la revue (`:988`).

## § 11 — #1576 : un identifiant de format non reconnu, de bout en bout

**Tests** (`R`), sur le montage de `ecriture_saisie_a_la_main_rattachee_puis_detachee_jamais_reecrite` (`:1353`) :

1. `identifiant_de_format_non_reconnu_vaut_aucun` : même scénario, libellé « Retrait TXN 123456 » ; fin par `detache_ni_propose_ni_ecrit_deux_fois` (`:599`).
2. `ecriture_qui_nomme_une_autre_transaction_n_est_pas_retenue` : libellé « Retrait TXN 0TESTAUTRE000001 » ; rattacher des deux côtés, annuler le côté PayPal : `deja_comptabilisee(revue, retrait) == None` et `proposition(revue, retrait)["type"] == "withdrawal"`. C'est la règle écrite au manuel (R054, « Ne mettez jamais l'identifiant d'une autre transaction ») : **ne pas accepter** la proposition dans le test, l'assertion porte sur la revue.

**Mutations** : (1) `unnamed_and_free` (`provider_review.rs:1058`) juge « aucun identifiant » par `!description.contains("TXN")` : le test 1 rougit ; (2) le filtre `same_key_kind` retiré (tout libellé vaut « sans identifiant ») : le test 2 rougit.

## § 12 — #1577 : la réception imputée à la banque avant l'écriture du prestataire

**Test** (`R`) : `reception_imputee_par_la_banque_d_abord_jamais_reecrite`. `monter` ; garder la proposition `v` du retrait `0TEST00000000007G` ; `reception = autre_cote(ba_banque(), "1000.00", "2020-02-28")` ; `POST /api/v1/reconciliation/manual` avec `bankAccountId` de la banque, `bankTransactionId: reception`, `counterpartyAccountId: ctx.chf`, `description: "Versement reçu"`. **Assertions** : `deja_comptabilisee(revue, retrait) == Some(ecriture)` ; `accepter([v])` : `failed[0].errorCode == "PROVIDER_TRANSACTION_ALREADY_POSTED"`, aucune écriture de plus. Le doc-comment du test nomme ce second chemin (« banque d'abord » : la réception imputée au compte du plan du prestataire avant son écriture), comme l'issue le demande.

**Mutation** : `unnamed_and_free` exige au moins un identifiant au libellé (repli prudent retiré) : rouge.

**Manuel** : rien, R046 couvre le cas (« son libellé nomme la transaction, ou n'en nomme aucune »).

## § 13 — #1625 : les codes du lecteur Wise contre les libellés

**Test** (`features/wise/wise-labels.test.ts`, bloc « les listes contre la source Rust ») : lire `../crates/kesh-import/src/wise.rs` ; extraire les graphies de `WiseLineErrorCode::as_str` (`:233`) et de `WiseCsvError::code` (`:343`) ; les comparer à deux listes **écrites en dur** (12 codes de ligne, 9 raisons) ; pour chaque code de ligne, `wiseLineErrorLabel({ code }) !== code` ; pour chaque raison hors `WISE_CSV_FEES_NOT_SEPARATED` (code d'API propre), `wiseImportErrorLines(invalid(raison, …))` ne rend pas `['message du serveur']` (avec `lines: [{line, code}]` pour `WISE_CSV_LINES`).

**Mutation** : ajouter une branche `Self::X => "X"` au texte lu (ou dans `wise.rs`, Vitest ne compilant pas) : rouge.

## § 14 — #1635 : le motif `card_group_partly_posted` à l'écran

**Test** (`routes/(app)/reconciliation/wise/wise-page.test.ts`, bloc « la revue ») : `reviewMock` rend `review()` avec un seul `toReview` `card_group_partly_posted`, `transaction: sum(50)`, `details: { journalEntryIds: [88], lines: [sum(50), sum(51, { transactionId: 'FEE-CARD-6' })] }`. **Assertions** : `wise-to-review-50` contient « Une ligne de ce paiement est déjà comptabilisée » ; `wise-to-review-entry-88` mène à `/journal-entries/88` ; `wise-to-review-line-51` et `wise-link-line-51` existent.

**Mutation** : dans `wise-labels.ts`, `wisePartlyReconciledEntryIds` réduite au seul `card_group_partly_reconciled` : rouge.

## § 15 — #1636 : fidélité des lignes `group`, `own`, `subtotal` du serveur MCP

**Défaut.** `groupes_lignes_fideles_au_plat` saute tout ce qui n'est pas `account`.

**Test neuf** (`T/mcp_outils_e2e.rs`, à côté ; le test existant ne change pas) : `groupes_soldes_des_groupes_et_sous_totaux`. Montage : `societe_piegee`, `compte_usd_mouvemente`, plus un enfant `11050` (USD, `parent_id` = ce compte) mouvementé, ce qui fait de `1105` un groupe à solde propre ; `compte_numero`, `banc`, `cle_de`. Pour `kesh_bilan` et `kesh_compte_de_resultat`, `detailLevel: "all"`, `subtotalPosition: "footer"` :

- chaque `subtotal` égale la somme des `solde` des lignes `account` et `own` situées entre la ligne `group` de même `compteId` et lui (décimales exactes, `Decimal`) ;
- la ligne `group` porte le même `solde` que son `subtotal` ;
- la ligne `own` égale la ligne plate de même `compteId` ; au moins une `own` est comparée ;
- à `detailLevel: 1` sans `open`, le groupe `1` a `ouvert: false` et le `solde` de son sous-total à `all`.

**Mutations** (`mcp/outils/rapports.rs`, `lignes_groupees`) : `solde` nul pour le genre `group` ; `ouvert: l.open.map(|_| true)`.

Si la relation entre `group` et `subtotal` se révèle autre au code de `kesh_report::groupes`, ajuster l'assertion sur la règle écrite de la 46-1, non sur la valeur observée.

## § 16 — #1638 : l'extracteur de texte PDF ignore les pages

**Défaut.** `texte_pdf.rs`, `lignes` : seul l'écart d'ordonnée sépare deux lignes.

**Correctif** (le plus simple, sans toucher `TextePose` ni `poses`) : `lignes` traite séparément chaque flux de contenu (découpe sur `endstream`), et vide la ligne courante entre deux. Doc-comment à jour.

**Test** (module `tests` du fichier) : `deux_pages_de_meme_ordonnee_ne_fusionnent_pas`, deux flux factices séparés par `endstream`, texte à `700.0` dans chacun : deux lignes. **Mutation** : découpe retirée : une seule ligne.

Les tests qui lisent un PDF (`pdf.rs`, `reports_export_e2e`, `accounts_export_e2e`, `vat_form_export_e2e`) doivent rester verts : gate `package(kesh-report)` et ces binaires.

## § 17 — #1749 : décomptes de la fiche 55-3a

Annotation datée sous le Dev Agent Record de `A/55-3a-justificatifs-serveur.md`, sans réécrire les lignes :

- matrice de l'AC-3 : **20** écritures, non 22 ;
- négatifs de l'AC-4 : **15**, non 18 ;
- lignes `has_documents: false` : **8**, non 7.

Périmètre : relevé à `b41d045aa` (entrée de l'Epic 55 dans `main`), `crates/kesh-report/tests/documents.rs` (18 insertions plus une boucle de deux ; 15 `negatifs.push`) et `git grep 'has_documents: false' b41d045aa -- crates`. Recompté à la rédaction ; à recompter à l'écriture.

## § 18 — #1751 : constats de la fiche 55-3b

Annotation datée dans `A/55-3b-justificatifs-ecran.md`, quatre points :

1. `grep -n "role" EntryDocuments.svelte` n'est pas vide : trois lignes (`:120`, `:124`, `:128`), des attributs ARIA ; la conclusion (aucun contrôle de rôle applicatif à cette date) se relit à `b41d045aa` avant de l'écrire ;
2. les lignes de `lib.rs` citées sont périmées : redonner les noms de route ;
3. le test R-11 (`EntryDocuments.test.ts:256`) est nommé d'une mutation (« sélection tenue par l'objet ») qu'il ne tue pas ; la rejouer : si elle survit, le dire, et nommer le test qui la tue (`EntryDocumentsViewer.test.ts:285`, à vérifier) ;
4. le constat « pas de vignettes » ne vaut que pour Chromium.

Si le point 3 se confirme, corriger aussi le titre du test (grep du symptôme).

## Issues sorties du lot (restent ouvertes)

| Issue | Raison |
|---|---|
| #1498 | montage lourd : peupler la recette de montée d'une désignation longue change ses gardes (`scripts/recette-montee.sh:812-816`) et ne se prouve qu'en rejouant la recette entre deux images |
| #1747 | l'issue ne nomme pas les trois mutations ; le compte rendu de la mère en déclare deux non faites et 20 jouées : les identifier demande de rapprocher toutes les mutations prescrites par ses AC, hors d'un lot mécanique |
| #1750 | recopie, depuis l'historique, d'un texte destiné à la fiche d'un epic qui n'existe pas encore ; la fiche 55-3a la signale déjà en tête |
| #1639 | le jeu PME n'a ni solde propre ni groupe en devise : il faut l'étendre sans déplacer ses fixtures, et traiter la troncature au niveau `all` ; borne de 18 |

## Critères d'acceptation

1. Le point (vi) nomme `stripe_imports::create`, les deux téléchargements, `accounts::archive_account` et `vat_codes::delete_vat_code`, sa phrase de tête n'écrit plus de total, et la liste des appelantes d'enveloppe hors registre est tenue par un test (§ 1).
2. `docs/api-external.md` cite les acceptations et imports des prestataires aux interblocages, dit la règle des frais Stripe en ses trois cas et complète les motifs précédés (§ 2 à § 4).
3. Le manuel dit l'arrondi du frais Wise, la garde du compte lié après suppression des relevés et l'identifiant des frais Stripe (§ 3, § 5, § 6).
4. Les trois commentaires et le nom de test disent ce que fait le code (§ 7 à § 9).
5. Chaque test neuf est vert, et rouge sous sa mutation, consignée (§ 10 à § 16).
6. Les fiches 55-3a et 55-3b portent une annotation datée, sans réécriture (§ 17, § 18).
7. Aucun comportement, contrat d'API, migration, texte i18n ni calcul de TVA ne change.

## Tâches

- [x] 0. Rejouer les prémisses et les numéros de ligne.
- [x] 1. Registre d'audit (§ 1).
- [x] 2. Guide de l'API (§ 2 à § 4), un commit par issue.
- [x] 3. Manuel (§ 3, § 5, § 6) : `.tex` seulement, aucun PDF commité.
- [x] 4. Commentaires et renommage (§ 7 à § 9).
- [x] 5. Tests Rust (§ 10 à § 12, § 15, § 16), mutations jouées.
- [x] 6. Tests Vitest (§ 13, § 14), mutations jouées.
- [x] 7. Annotations (§ 17, § 18).
- [x] 8. Gates : `fmt`, `clippy`, `nextest` (`paypal_reconciliation_e2e`, `audit_route_registry`, `mcp_outils_e2e`, `textes_coherents`, `package(kesh-report)`, binaires qui lisent un PDF) ; `check`, `test:unit`, `build`.

## Pièges des compteurs

- `audit_route_registry.rs` : n'ajouter aucune ligne à `LIB_ROUTES` ; les assertions de partition ne changent pas.
- `textes_coherents.rs` lit `api-external.md` et les manuels (G25 « compte analytique » notamment).
- `i18n-keys.test.ts`, `notice-inventory.test.ts`, `rendu_avant_apres.rs` : rien n'est ajouté ; s'ils rougissent, c'est un autre lot.
- `wise-labels.test.ts` lit des sources Rust par chemin relatif (`../crates/…`).

## Recoupements

`R`, `API` et `M` sont propres à cette story dans l'epic ; à revérifier contre les fiches 120-6 (réconciliation) et 120-4b à la clôture.

## Notes de version (à reprendre au CHANGELOG)

- Guide de l'API : interblocages des routes des prestataires, règle des frais de versement Stripe, motifs précédés par « déjà comptabilisée ».
- Manuel : arrondi du frais d'un paiement par carte Wise ; compte lié d'un solde de prestataire après suppression de ses relevés.

## Angles morts assumés

- § 6 : supprimer tous les relevés d'un solde puis changer son compte lié reste admis ; écrit au manuel, non codé (cas rare, geste double et volontaire).
- § 8 : un changement du compte de frais pendant une acceptation n'est pas sérialisé ; les livres restent justes (`fee` : compte comparé à celui de la revue ; `card_group` : compte relu, rejugé actif, imputable et de charge).
- § 1 : la garde ne voit ni une route neuve qui délègue à une appelante déjà listée, ni une enveloppe hors de `src/routes/` et `recuperation.rs` (`kesh-seed`), ni un handler neuf, enveloppé dans son corps, que le point (vi) omet de nommer.

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-28 : fiche rédigée. 18 issues retenues, 3 doublons ; #1498, #1747, #1750, #1639 sorties. Écarts avec les issues : #1579 et #1598 sont faites en partie ; #1575, un seul test (le second cas est couvert à la revue).
- 2026-12-28 : validation P1 (Opus), 0/0/3/4, remédiée : garde du § 1 refaite sans total (M1, M2), commentaire du § 8 distingue `fee` et `card_group` (M3), § 3, § 4, § 6, § 12 précisés (L1 à L4) ; les trois conditions (#1579, #1577, #1672) levées au code.
- 2026-12-28 | Validation, passe 2 (ciblée, Sonnet) : 0/0/1/1, remédiés par l'orchestrateur, prémisses relues au code. M1 : cinq routes nommées au lieu de trois. L1 : mutation sur l'enveloppe, angle mort écrit.
- 2026-12-29 : revue de code close (P1 Opus 0/0/1/9 ; P2 Sonnet ciblée 0/0/0/2, textes seuls) ; développement vérifié sur le serveur, mutations jouées. Statut `review`.

## Dev Agent Record

**Base** : `2da8d4bfd`.

**Exécution.** Aucun test n'a tourné sur la station (chargée) : un seul lot sur le serveur d'exécution, à la tête
`2bbac1876`, code 0, chaque étape contrôlée au journal (`resume.log`). Seul `cargo fmt --check` avait aussi tourné sur
la station.

| Étape | Résultat |
|---|---|
| `npm ci`, puis `vitest` entier | 694 fichiers, 12 589 tests verts |
| `npm run check` | 0 erreur, 32 avertissements dans 6 fichiers |
| `npm run lint-i18n-ownership`, `npm run build` | verts |
| `cargo fmt --check`, `clippy --workspace --all-targets -D warnings` | verts |
| `nextest` : `package(kesh-report)` et neuf binaires de `kesh-api` (`paypal_reconciliation_e2e`, `audit_route_registry`, `mcp_outils_e2e`, `textes_coherents`, `reports_export_e2e`, `accounts_export_e2e`, `vat_form_export_e2e`, `mcp_matrice_manuel`, `configuration_transmise`) | 695 tests verts (294 `kesh-api`, 401 `kesh-report`), 2 ignorés |
| `nextest -p kesh-db --lib` (`le_manuel`) | 1 test vert |

**Tests ajoutés** : 7 en Rust (un au registre d'audit, quatre sur les prestataires, un MCP, un sur l'extracteur PDF) et
2 en Vitest (codes du lecteur Wise, écran Wise) ; un test renommé.

**Mutations** (posées une à une, source restaurée par `git checkout` après chacune ; aucune erreur de compilation,
aucune « mutation non posée ») :

| § | Mutation | Rouge sur |
|---|---|---|
| 1 | enveloppe d'`exchange_rates::acquitter` appelée sous un autre nom (équivaut, pour la garde, à la retirer) | la liste obtenue perd `acquitter` |
| 1 | `import_lines` retiré de la liste écrite | la liste obtenue l'a en trop |
| 10 | débit lu par `rejudge` au lieu de `rejudge_writing` | `PROVIDER_PROPOSAL_STALE` au lieu d'`ALREADY_POSTED` |
| 11 | « aucun identifiant » jugé par `!contains("TXN")` | la transaction reste proposée |
| 11 | filtre `same_key_kind` retiré | « déjà comptabilisée » rendue pour une autre transaction |
| 12 | repli prudent retiré | plus de « déjà comptabilisée » (`None` au lieu de l'écriture) |
| 13 | code `X` ajouté au texte Rust lu | liste des graphies |
| 14 | `card_group_partly_posted` retiré de `wisePartlyReconciledEntryIds` | `wise-to-review-entry-88` introuvable |
| 15 | solde nul pour le genre `group` | solde du groupe, 0.00 au lieu de 100.00 |
| 15 | `ouvert: l.open.map(\|_\| true)` | `ouvert` à `true` au niveau 1 |
| 16 | découpe par flux retirée | `["A B"]` au lieu de `["A", "B"]` |
| 18 | « sélection tenue par l'objet » | survit à `EntryDocuments.test.ts` (12 verts), tuée par `EntryDocumentsViewer.test.ts` |

**Non prouvé, non joué** : le PDF du manuel n'est pas régénéré ; `lignes_non_servies_e2e` n'était pas au filtre ; la
garde `lexique_sondes` de `kesh-db` est un binaire d'intégration que `--lib` n'a pas lancé (rien de la story ne le
touche) ; le titre de R-11 a changé après le run, non rejoué (une chaîne). **Gate complet et E2E sur la tête finale de
la 0.32.0.**

**Revue de code** : close. Rapports hors dépôt, `120-9-revue-p1.md` et `-p2.md`.
