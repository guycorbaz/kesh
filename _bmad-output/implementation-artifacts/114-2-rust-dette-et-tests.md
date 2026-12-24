# Story 114-2 : commentaires, code mort et tests Rust (lot sans risque)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5), workflow `bmad-create-story`, sans interaction. Code lu dans le worktree `kesh-114-2`, branche `story/114-2-rust-dette-et-tests`, partie de `origin/epic/114-nettoyage` (tête `12fb3148e`, kickoff de l'epic, au-dessus de `ba0cf653e` = `main` après la v0.29.0). Sources : fichier d'epic `_bmad-output/planning-artifacts/epic-114-nettoyage.md` (§ 114-2 et tableau des fichiers déclarés), notes de tri `kesh-gate-logs/e114/verif-B.md` et `verif-C.md`, les dix issues relues par `gh issue view` (lecture seule), et le code. **Rien n'a été compilé ni exécuté** : aucune mutation ci-dessous n'a encore été vue rouge. Toutes les lignes citées sont celles de `12fb3148e`, relevées aujourd'hui.*

*Remédiée le même jour après la passe 1 de validation (rapport `kesh-gate-logs/e114/validation-114-2-p1.md`) : voir le Change Log. Le code de `9afca32e8` (commit de la fiche) est celui de `12fb3148e` ; les lignes citées restent valables.*

*Lot **sans risque** : commentaires, une fonction morte retirée, une duplication réduite, deux corrections cosmétiques (un message PDF centré, un tiret de nom de fichier), des tests. **Aucune migration, aucun changement de règle métier, de code d'erreur, de route ni de schéma** (le nom de fichier de `Content-Disposition` perd un tiret parasite pour un nom de société qui commence par un signe : cosmétique, sans rupture du contrat de l'API).*

## Story

En tant que mainteneur de Kesh,
je veux que les commentaires Rust disent l'état réel d'une facture fournisseur, que le code mort et la duplication de la normalisation d'IBAN disparaissent, que deux défauts d'aspect (PDF vide, nom de fichier) soient corrigés, et que cinq tests ou gardes disent exactement ce qu'ils prouvent,
afin que la suite Rust rougisse quand le produit est faux, et seulement alors.

## Les dix issues (décompte)

Décompte depuis le fichier d'epic, § 114-2 (lignes de `- #` sous le titre de la story) : **10 issues, 9 fermes, 1 conditionnelle** (#1580). Après relecture au code et la passe 1 : **10 retenues** — **8 fermes** (#867, #1629, #1429, #2068, #1043, #1059, #1111, #1133), **1 en attente de Q3** (#1512), **1 conditionnelle** (#1580, en attente de Q4) —, **0 sortie**. Labels relus par `gh issue view` : **5 portent `bug`** (#2068, #1043, #1059, #1111, #1133), 5 `technical-debt` sans `bug` (#867, #1629, #1512, #1429, #1580) ; priorités : P3 = #1512, #1043, #1059, #1111, #1580 (5), P4 = #867, #1629, #1429, #2068, #1133 (5).

**Fermetures conditionnées** (une issue ne se ferme que si le reste suffit) : #867 (sites de Q1 et phrases du guide de l'API corrigées par la 114-1 ; le site de `kesh-reconciliation` passe au relevé hors lot) ; #2068 (phrase de `sauvegarde-et-restauration.tex:744` réécrite par la 114-1) ; #1512 (réponse à Q3 ; le commentaire de `kesh-reconciliation` passe au relevé hors lot) ; #1580 (réponse à Q4).

| Issue | Prio | État au code (`12fb3148e`) | Décision |
|---|---|---|---|
| #867 | P4 | « ouverte » pour l'état `open` d'une facture fournisseur : dans les fichiers déclarés `routes/reconciliation.rs:170-171`, `:485`, `:1158`, `:4098`, `routes/supplier_invoices.rs:1268` ; dans des fichiers de production non déclarés de `kesh-db` (Q1 a) et de `kesh-reconciliation` (hors lot) ; dans 46 lignes de tests déjà relevées (§ 1) ; dans trois phrases pour l'utilisateur ou l'intégrateur, que l'issue croyait corrigées (§ 1) | retenue (sites de Q1 en attente de Q1) |
| #1629 | P4 | `existing_transaction_ids` (`kesh-db/src/repositories/bank_transactions.rs:195-212`) n'est appelée que par son test (`kesh-db/tests/bank_transactions_repository.rs:486`, `:495`, `:502`) | retenue |
| #1512 | P3 | deux copies restent : `routes/bank_imports.rs:944` (`to_ascii_uppercase`) et `routes/reconciliation_rules.rs:201` (`normalize_iban_canonical`, `to_uppercase`) ; la référence est `kesh_qrbill::validation::normalize_iban` (`kesh-qrbill/src/validation.rs:33`) ; `kesh-reconciliation` est déjà aligné (`rules.rs:32`) | retenue, **en attente de Q3** |
| #1429 | P4 | `draw_empty_message` (`kesh-report/src/pdf.rs:841-856`) pose le message à `MARGIN_LEFT_MM + 30.0` ; cinq appelants (`:1002`, `:1181`, `:1654`, `:1866`, `:2404`), qui servent **huit** rendus publics (§ 4) | retenue |
| #2068 | P4 | `slugify_max` (`kesh-api/src/util.rs:53-92`) ne retire que le tiret final (`:86`) ; le manuel d'administration **décrit le défaut** (`sauvegarde-et-restauration.tex:744`, `% R1264`, phrase réécrite par la 114-1) ; un jumeau au frontend retire déjà les deux bords (§ 5) | retenue |
| #1043 | P3 | `the_settlement_exclusion_matches_the_classification` (`kesh-db/src/repositories/reconciliation_link.rs:2408-2431`) compte les `" AND "` (`:2424-2428`) et ne couvre que le bras fournisseur ; sa doc (`:791-798`) annonce « rapproche les deux textes » | retenue (option de l'issue : doc à sa portée réelle) |
| #1059 | P3 | `WrongTypeDesignatedAccounts::new` (`kesh-db/src/errors.rs:1350-1364`) : tri et `dedup_by` sans test ; `mod tests` à `:3903` | retenue |
| #1111 | P3 | `temp_dir` des tests (`kesh-api/src/document_storage.rs:613-619`) : chemin fixe `kesh-doc-store-test-{tag}`, effacé au début ; six appelants (`:623`, `:642`, `:652`, `:661`, `:674`, `:681`) | retenue |
| #1133 | P4 | `references_de` (`kesh-api/tests/audit_acteur_garde.rs:604-642`) : le filtre `avant.ends_with(':')` (`:633`) écarte `self::f(` ; `re_nu` exige `(` (`:609`), un pointeur nu après un import à accolades échappe ; l'angle mort 8 (`:118-135`) ne nomme ni l'un ni l'autre | retenue (variante simple : angle mort écrit) |
| #1580 (c) | P3 | sonde `PROCESSLIST` recopiée dans cinq fichiers d'attente (§ 10) ; l'assistant partagé est `kesh_db::test_fixtures::attendre_une_requete_en_cours` (`kesh-db/src/test_fixtures.rs:693`) | conditionnelle, **en attente de Q4** |

### Sorties

**Aucune.** Les dix prémisses sont encore vraies au code (lignes ci-dessus). Aucune ne demande de règle métier, de migration ni de changement d'API.

### Stories de correction

**Aucune** issue de la fiche n'en relève. Le seul effet de comportement est celui de #1512 sur une entrée impossible en pratique (§ 3, angle mort écrit).

### Relevé hors lot (à tracer par l'orchestrateur, aucune issue ouverte par la fiche)

- `kesh-report/src/pdf.rs:1882` : `builder.write_line("(aucune écriture)", …)` — libellé français en dur dans le PDF du journal (section vide), quelle que soit la langue. Aucune issue trouvée (`gh issue list --state all --search "aucune écriture in:body pdf journal"`, 2026-12-24). Hors du périmètre de #1429 (ce n'est pas `draw_empty_message`) : une issue P4 à ouvrir, après la vérification de doublon de § *Priorités des défauts*.
- **`kesh-reconciliation`, autre module que ceux de la story (arbitrage de l'orchestrateur : un fichier de production d'un autre module ne se touche pas)** : `kesh-reconciliation/src/matching.rs:812` (« Une facture fournisseur ouverte de `total` », module de tests du fichier, `#[cfg(test)]` à `:316`), site de #867 ; `kesh-reconciliation/src/rules.rs:22-27`, doc-comment qui cite `normalize_iban_canonical` et #1512 et qui sera périmé après le § 3. Deux résidus de commentaire, P4, à tracer (issue après vérification de doublon, ou story d'un epic qui tient ce module).
- **Milestones (à l'orchestrateur, hors fiche)** : les dix issues portent « Plus tard » (sept) ou aucun milestone (#1629, #1512, #1580), non v0.29.1 (CLAUDE.md § *Planification*).

## Questions au Project Lead

Une question reste ouverte jusqu'à la réponse de Guy ; la tâche qui en dépend est marquée « en attente de Qn ». **Aucune recommandation ne s'applique faute de réponse.**

- **Q1 — #867 : jusqu'où ? (ouverte)** Le fichier d'epic déclare `routes/{reconciliation,supplier_invoices}.rs` et « les commentaires de tests ». L'ensemble clos du § 1 trouve en plus : (a) des commentaires de **production** de `kesh-db` (module de la story) dans des fichiers non déclarés, qu'aucun autre epic ne nomme : `kesh-db/src/repositories/reconciliation.rs:917`, `:974`, `kesh-db/src/repositories/supplier_invoices.rs:3384`, `:3395`, `:3459`, `:3640`, `:3792`, `kesh-db/src/repositories/imported_supplier_invoices.rs:275` ; (b) **deux phrases du manuel** : `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:264` (« factures fournisseur \textbf{ouvertes et hors de tout lot} », là où l'écran dit « Validée », `supplier-invoices-status-open = Validée`, `kesh-i18n/locales/fr-CH/messages.ftl:3644`) et `:210` (« Des factures \textbf{ouvertes, hors de tout lot de paiement}, se règlent en revanche ensemble », phrase qui couvre factures clients et fournisseur, « lot de paiement » ne valant que pour les secondes ; PDF `user-manual.pdf`, même texte). **Hors de la question, par arbitrage de l'orchestrateur** : les deux phrases du guide de l'API (`docs/api-external.md:1681`, `:1720`) sont corrigées par la 114-1, qui tient ce fichier ; `kesh-reconciliation/src/matching.rs:812` passe au relevé hors lot. **Recommandation** : (a) dans cette story (commentaires seuls) ; (b) la ligne 264 dans cette story (« validées (état \emph{Validée}) ») ; la ligne 210 laissée, raison écrite au Dev Agent Record (« ouvertes » est l'état juste d'une facture client, et la phrase renvoie au § du règlement groupé, que la ligne 264 précise), sauf si Guy préfère la reprendre avec la 264. C'est une promesse fausse de la documentation : elle se corrige dans la story qui la trouve, sans issue (CLAUDE.md § *Qualité du code*).
- **Q2 — retirée** (arbitrage de l'orchestrateur, question d'organisation) : la phrase de `sauvegarde-et-restauration.tex:744` est réécrite par la 114-1, qui tient ce fichier ; la 114-2 garde `exports-de-souverainete.tex:141` (§ 5).
- **Q3 — #1512 : retenue malgré le classement de l'Epic 94 ? (ouverte)** Le fichier `epic-94-nettoyage-issues-simples.md:225` rangeait #1512 parmi les « duplications avec règle métier » (risque de changer un appariement). Lu au code : `reconciliation_rules.rs` emploie déjà `to_uppercase` (aucun changement) ; `bank_imports.rs` passe de `to_ascii_uppercase` à `to_uppercase`, ce qui ne change rien pour un IBAN ASCII. Or l'IBAN du compte est validé ASCII à l'écriture (`kesh-core/src/types/iban.rs:141`, `!normalized.is_ascii()` refusé) : l'empreinte d'import (`bank_import_fingerprint.rs:137`) ne bouge pas. Seul un relevé CAMT dont l'IBAN porte un caractère non ASCII que la capitalisation Unicode rend ASCII serait choisi là où il ne l'était pas : entrée impossible d'une banque, qui ne fausse ni comptes ni données → angle mort écrit, non codé. L'appariement d'une règle `iban_exact` normalise déjà les deux côtés au moment de comparer (`kesh-reconciliation/src/rules.rs:129`). **Recommandation** : garder #1512 dans le lot sur ce constat, avec le test de caractérisation du § 3 écrit avant le refactor ; le doc-comment de `kesh-reconciliation/src/rules.rs:22-27` (autre module) passe au relevé hors lot.
- **Q4 — #1580 (conditionnelle) : liste à soumettre à l'agent du contributeur. (ouverte)** Trois des cinq fichiers touchent ses epics : `reconciliation_compte_prestataire_e2e.rs` et `reconciliation_versement_deja_passe_e2e.rs` (prestataires, Epics 38 à 40) et `kesh-db/tests/credit_card_repository.rs` (dont l'historique porte un commit de l'Epic 47, réservé au contributeur ; `git log -- crates/kesh-db/tests/credit_card_repository.rs`). Par arbitrage de l'orchestrateur, les fichiers de tests des prestataires restent de côté tant que l'agent du contributeur n'a pas répondu. **Recommandation** : soumettre les cinq fichiers, avec les trois écarts de sémantique de § 10, par l'orchestrateur ; migrer ceux qu'il accepte ; pour un refus, écrire la raison en tête de la copie gardée (l'issue le prévoit : « ou dire pourquoi l'un d'eux ne le peut pas »). L'issue ne se ferme que si les cinq sont traités, migrés ou justifiés.
- **Q5 — retirée** : l'issue #1043 offre elle-même l'option (« ou réécrire la doc du test à sa portée réelle », `gh issue view 1043`, ligne 5 du corps) ; ce n'est pas une décision de produit. Le remède du § 6 la suit.

## § 1 — #867 : « ouverte » devient « validée »

**Ensemble clos** : `LC_ALL=C.UTF-8 grep -rniP "\bouvertes?\b" crates --include=*.rs` — **400 lignes** sur `9afca32e8`. Le mot lui-même n'est jamais coupé : un site sur deux lignes (« fournisseur » sur la ligne d'avant, comme `routes/reconciliation.rs:170-171` ou `:1157-1158`) est dans l'ensemble ; `-i` prend « Ouverte » en tête de phrase (`kesh-db/tests/supplier_document_attachment.rs:856`) ; « rouverte » (`supplier_invoices.rs:190`) n'y est pas (`\b`). Cet ensemble remplace le grep étroit de la version précédente (« fournisseur » à moins de 40 caractères d'« ouverte », 29 lignes et non 30), qui ne voyait pas un fichier propre aux factures fournisseur disant « facture ouverte » sans répéter « fournisseur ». Le `grep -E` à `\b` rend un résultat incomplet sous `LANG=fr_FR.UTF-8` (constaté) : **employer `grep -P`**.

**Classement** (avant le patch, chaque ligne des 400 classée dans `kesh-gate-logs/e114/114-2/inventaire-867.txt`, hors dépôt, une ligne par site avec sa classe) :

- **A — état `open` d'une facture fournisseur → corrigée.** Sites déjà relevés (liste de départ ; le classement la complète) :
  - production, fichiers déclarés : `kesh-api/src/routes/reconciliation.rs:171` (« une facture fournisseur / ouverte au montant **exact** du débit »), `:485`, `:1158`, `:4098` ; `kesh-api/src/routes/supplier_invoices.rs:1268` (« **ouverte ou payée** ») ;
  - production `kesh-db`, fichiers non déclarés (**en attente de Q1 a**) : `repositories/reconciliation.rs:917`, `:974` ; `repositories/supplier_invoices.rs:3384` (« Facture non ouverte »), `:3395`, `:3459`, `:3640`, `:3792` ; `repositories/imported_supplier_invoices.rs:275` (« ouverte, payée, annulée ») ;
  - production d'un autre module, **hors lot** (arbitrage) : `kesh-reconciliation/src/matching.rs:812` → relevé hors lot ;
  - tests (commentaires de tests, déclarés ; fichiers de tests hors déclaration admis, puisqu'ils ne servent qu'au correctif) : `kesh-api/tests/bank_accounts_closed_e2e.rs:445`, `difference_rounding_threshold_setting_e2e.rs:452`, `services_rollout.rs:189`, `:391`, `payment_batches_telechargement_e2e.rs:198`, `:272`, `:1054`, `reconciliation_link_entry_e2e.rs:524`, `supplier_settlement_cancel_e2e.rs:124`, `:176`, `:255`, `:270`, `:390`, `:468`, `:646`, `:668`, `:1181`, `:1243`, `admin_full_import_e2e.rs:5356`, `reconciliation_e2e.rs:10604`, `:10926`, `:11073`, `:12002`, `:12067`, `:12108`, `reconciliation_group_e2e.rs:690`, `:2143`, `:2160`, `acteur_cle_e2e.rs:1242` ; `kesh-db/tests/supplier_document_attachment.rs:83`, `:535`, `:856`, `support/fournisseur_rapproche.rs:312`, `:358`, `supplier_invoices_repository.rs:1434`, `:4274`, `payment_batches_repository.rs:552`, `:1394`, `:1809`, `:1924`, `reconciliation_repository.rs:2420`, `:2623`, `letterings.rs:1385-1386`, `:1857`, `lettering_documents_backfill.rs:582` ;
  - **chaînes de test dans le périmètre** : les messages d'assertion et d'`expect` qui nomment l'état (`supplier_settlement_cancel_e2e.rs:270`, `:468`, `reconciliation_e2e.rs:11073`, `payment_batches_repository.rs:1394`, `supplier_invoices_repository.rs:1434`, `letterings.rs:1857`, `lettering_documents_backfill.rs:582`, `fournisseur_rapproche.rs:358`) se corrigent comme les commentaires : sans effet sur le produit, ils ne s'affichent qu'à l'échec d'un test.
- **B — facture client, poste ouvert, lettrage → laissée** : « ouverte » est l'état juste d'une facture client, et « poste ouvert » le terme comptable (`reconciliation.rs:91`, `:288` d'après `verif-B.md`, `letterings/open_items.rs`, `customer_account_e2e.rs`…).
- **C — autre chose qu'une facture → laissée** : période, exercice, session, transaction, fenêtre ou dialogue, échéance de TVA, droit (« ouverte au Comptable » : `kesh-api/src/errors.rs:9439`, `kesh-api/tests/textes_coherents.rs:6811`).
- **D — historique → laissée** : la facture telle que la rc1 la créait (`kesh-db/tests/migrations_upgrade_path.rs:1378`, `:1854`), l'état transitoire nommé d'une story passée (`bank_account_closed_inventory.rs:1267`).
- **E — identifiant → laissé** : variables `ouverte` (`kesh-db/src/repositories/payment_batches.rs:1254`, `:1259`, `kesh-db/tests/lettering_documents.rs:1724`).

Un site de classe A dans un fichier que la story ne touche pas (Q1 non accordée, autre module) reste dans l'ensemble après le patch, classé « A, hors lot » avec sa raison.

**Documentation** : `reconciliation-bancaire.tex:264` et `:210` (**en attente de Q1 b**) ; `docs/api-external.md:1681` (« factures fournisseur **ouvertes, hors de tout lot** ») et `:1720` (« une autre facture fournisseur ouverte, engagée dans un lot ») sont corrigées par la 114-1 (arbitrage) : la 114-2 le constate à sa clôture (`grep -nP "fournisseurs?.{0,40}\bouvertes?\b" docs/api-external.md` sur la branche d'epic, vide une fois la 114-1 fusionnée) avant de fermer #867.

**Remède** : « ouverte » → « validée » (« validée ou payée », « factures fournisseur validées »), en gardant l'état d'API en code quand il aide : « validée (`open`) ». Au manuel : le nom de l'état tel que l'écran l'affiche (« \emph{Validée} »).

**Critère** : après le patch, l'ensemble clos relancé ne rend plus que des lignes classées B, C, D, E ou « A, hors lot », chacune avec sa raison dans l'inventaire. Le Dev Agent Record cite le compte avant (400 ; sonde positive : 400 sur `9afca32e8`), le nombre de lignes A corrigées, le compte après, et vérifie que le compte après égale 400 moins les lignes corrigées dont le mot a disparu.

**Preuve** : commentaires et chaînes de test seuls, aucun test possible ; l'inventaire clos est la garde.

## § 2 — #1629 : `existing_transaction_ids` retirée, son test reporté

**Constat** : `bank_transactions.rs:187-212` ; sa doc (`:191-194`) dit qu'elle « reste publique parce qu'une branche d'epic non encore fusionnée l'appelle ». Relu sur les branches distantes (`git grep existing_transaction_ids origin/epic/* origin/integration/* origin/release/*`) : seules `origin/epic/49-types-de-lignes-facture` et `origin/epic/50-corrections` (têtes du 2026-11-25, antérieures à l'entrée de la 39-14 dans `main`) l'appellent, dans une version périmée de `provider_imports.rs` ; aucune branche vivante.

**Ce que prouve déjà le test de `existing_transactions_by_ids`** (`bank_transactions_repository.rs:325-394`) : l'exclusion d'un autre compte de la **même** société (`CARD-1` sur `other_account`, `:355-365`, absent du résultat attendu) et le filtre de société (`company + 1`). **Ce que le test à retirer apporte en plus** (`existing_transaction_ids_returns_each_id_once_within_company_and_account`, `:396-516`) : la non-permutation des deux arguments, par son assertion de montage (`:469-484` : aucune ligne ne porte (société = id du compte, compte = id de la société)). Son « autre société réelle » est un décor : les identifiants de compte étant uniques, aucune de ses assertions ne voit le retrait du filtre de société, que seul le `company + 1` du test existant voit.

**Remède** : retirer la fonction (`:187-212`). Réécrire le test retiré sur `existing_transactions_by_ids` (même décor, assertion de montage gardée), et le renommer. Le contrat diffère : `existing_transactions_by_ids` rend **une ligne par transaction**, un identifiant pouvant revenir (doc `bank_transactions.rs:149-150`, test `:325-328`) ; le test reporté compare donc l'**ensemble** des `transaction_id` rendus (`CARD-1` seul pour le compte visé) et ne garde pas l'assertion « une fois », qui était le contrat de la fonction retirée. Sa doc dit sa portée réelle : la non-permutation.

**Critère** : `grep -rn "existing_transaction_ids\b" crates` vide ; `cargo build --workspace --all-targets` vert (aucun appelant oublié) ; le test reporté vert.

**Preuve** : mutation **M1** — dans `existing_transactions_by_ids`, permuter les deux liaisons (société, compte) → le test reporté rougit (résultat vide). Retirer `AND bank_account_id = ?` n'est pas une mutation discriminante du test reporté : le test existant rougit déjà. Restaurer, **toucher le fichier** (cargo garde sinon le binaire muté).

## § 3 — #1512 : une seule normalisation d'IBAN (en attente de Q3)

**Constat** : voir le tableau. `bank_imports::normalize_iban` est aussi lue par `routes/bank_import_fingerprint.rs:59` (`use crate::routes::bank_imports::normalize_iban;`) et `:137` (empreinte d'import) — fichier **non déclaré**, que le remède laisse intact. Les deux appels de `reconciliation_rules.rs` (`:378` à la création, `:519` à la modification d'une règle `iban_exact`) **n'ont aucun test** qui les caractérise : `grep -n -i "iban_exact\|ibanexact" crates/kesh-api/tests/reconciliation_rules_e2e.rs` vide ; les seules règles `iban_exact` des tests HTTP (`wise_reconciliation_e2e.rs:634`, `:2767`, `:2926`, `:3907`) portent un IBAN déjà canonique ; `reconciliation_rules.rs` n'a pas de `mod tests`. Un refactor qui perdrait la normalisation resterait vert. L'appariement, lui, ne casserait pas (il normalise les deux côtés, `kesh-reconciliation/src/rules.rs:129`) : ce qui changerait est la valeur stockée et rendue par l'API.

**Remède** :
- **D'abord**, un test de caractérisation dans `kesh-api/tests/reconciliation_rules_e2e.rs` (fichier de test hors déclaration, admis) : `POST` d'une règle `iban_exact` de valeur `"ch56 0483 5012 3456 7800 9"` → valeur stockée et rendue `CH5604835012345678009` ; puis `PUT` de la même règle avec `"ch93 0076 2011 6238 5295 7"` → `CH9300762011623852957`. Vert avant et après le refactor.
- `bank_imports.rs:943-949` : remplacer la fonction par `pub(crate) use kesh_qrbill::validation::normalize_iban;` (réexport) : `bank_import_fingerprint.rs` reste intact, les appels `:983` et `:987` aussi.
- `reconciliation_rules.rs:194-206` : retirer `normalize_iban_canonical` et son commentaire (« réimplémenté inline pour éviter coupling `kesh-qrbill` », motif caduc : `kesh-api` dépend déjà de `kesh-qrbill`, `crates/kesh-api/Cargo.toml`, et `invoice_pdf_service.rs:33` l'importe), appeler `kesh_qrbill::validation::normalize_iban` aux lignes `:378` et `:519`.
- Le doc-comment de `kesh-reconciliation/src/rules.rs:22-27`, qui cite `normalize_iban_canonical` et #1512, **ne se touche pas** (autre module, arbitrage) : il passe au relevé hors lot.
- Le remède de l'issue (`kesh_core::types::iban`) est faux : aucune `normalize_iban` n'y est publique ; la référence est celle de `kesh-qrbill`, déjà employée par `kesh-reconciliation` (Story 72-0).

**Angle mort écrit** (doc-comment du réexport, une phrase) : un IBAN de relevé CAMT portant un caractère non ASCII que la capitalisation Unicode rend ASCII serait rapproché d'un IBAN ASCII ; aucune banque n'émet un tel IBAN, l'IBAN du compte est ASCII par construction.

**Critère** : `grep -rn "fn normalize_iban" crates/*/src` ne rend que `kesh-qrbill/src/validation.rs:33` (sonde positive : trois lignes, avec `normalize_iban_canonical`, sur `12fb3148e`) ; le test de caractérisation vert avant et après ; tests `bank_imports` existants verts, inchangés (`bank_import_fingerprint.rs:335`, IBAN `"ch93 0076 2011 6238 5295 7"`, les caractérise déjà).

**Preuve** : mutations **M9a** (appel de `:378` retiré, valeur brute stockée) et **M9b** (appel de `:519` retiré) → le test de caractérisation rougit, chacune sur sa requête. Le changement de `to_ascii_uppercase` en `to_uppercase` n'est distingué par aucune entrée valide : angle mort écrit, pas de test « vrai par construction ».

## § 4 — #1429 : le message « rapport vide » centré

**Constat** : `pdf.rs:841-856`, commentaire explicite `:846-848`. Cinq fonctions l'appellent, qui servent **huit** rendus publics : `rendre_bilan_pdf` (`:1002`) pour `render_balance_sheet_pdf` (`:956`) et `render_grouped_balance_sheet_pdf` (`:972`) ; `rendre_resultat_pdf` (`:1181`) pour `render_income_statement_pdf` (`:1145`) et `render_grouped_income_statement_pdf` (`:1154`) ; `rendre_balance_pdf` (`:1654`) pour `render_trial_balance_pdf` (`:1611`) et `render_grouped_trial_balance_pdf` (`:1627`) ; `render_journal_report_pdf` (`:1866`) ; `render_general_ledger_pdf` (`:2404`).

**Remède** : abscisse = `MARGIN_LEFT_MM + (largeur_utile − largeur_mm(&ctx.empty_message, FONT_SIZE_PT, false)) / 2`, bornée à `MARGIN_LEFT_MM` si le message dépasse la largeur utile (`PAGE_WIDTH_MM − MARGIN_LEFT_MM − MARGIN_RIGHT_MM`, déjà calculée ainsi à `:466`). La police est la police normale (`builder.font`, non grasse). Mesurer **la chaîne exacte** passée à `use_text` (`kesh-qrbill/src/largeurs.rs:508-512`). Retirer le commentaire `:846-848`.

**Hors champ, à laisser** : les rapports analytiques (`:2075-2085`, `:2215-2224`) posent leur message vide **à la marge gauche**, à la suite de l'en-tête : ni décalage arbitraire ni centrage annoncé, l'issue ne les vise pas. `pdf.rs:1912` (`MARGIN_LEFT_MM + 30.0`, colonne du nom au journal) n'est pas le message vide : résidu attendu du grep de la tâche 13.

**Critère et preuve** : un test (module de tests de `pdf.rs`, sur `pdf_poses`, `:3719-3750`, et `largeur_mm`) qui, pour chacun des **huit** rendus publics rendus vides (`fixture_bs(true)` `:2661`, `fixture_is(true)` `:2706`, `fixture_tb(true)` `:2747`, `fixture_jr(true)` `:2780`, `ledger_with(1)` sans sections comme `:3521-3527` ; pour les trois rendus **groupés**, construire l'entrée vide sur le modèle des tests groupés existants), trouve la pose dont `text == ctx.empty_message` et vérifie `|x + largeur/2 − PAGE_WIDTH_MM/2| < 0.01`. Un second cas : un message plus long que la largeur utile → `x == MARGIN_LEFT_MM`. **Mutation M2** : rétablir `MARGIN_LEFT_MM + 30.0` → rouge. Attention : `pdf_poses` décode en Latin-1 ; le message par défaut (« Aucune écriture dans la période sélectionnée. », `:354`) porte des `é`, qu'il décode juste.

**Recette visuelle** : un PDF de bilan vide, avant et après, en capture (`kesh-gate-logs/e114/114-2/`), sur une base de démonstration.

## § 5 — #2068 : ni tiret initial ni tiret final

**Constat** : `util.rs:84-86` (`take(max)` puis `trim_end_matches('-')`). Appelants : `slugify` (`:39`) → `exports.rs:137` (export global), `audit_log.rs:426` (journal d'audit), `admin.rs:149` (sauvegarde complète), `reports.rs:653` (balance âgée), `:853` (rapports), `:1202` (`nom_de_fichier_kesh`, appelée par `reports.rs:1182` — décompte de TVA et autres — et `accounts.rs:641`, plan comptable) ; `slugify_max` → `reports.rs:852`, `:1178`, `:1201`. Le doc-comment de `slugify` (`util.rs:31-37`, étape 6 « Strip trailing `-` ») et le nom du test `slugify_truncates_to_20_chars_and_strips_trailing_dash` (`:337`) décrivent l'ancienne règle.

**Jumeau au frontend** : `frontend/src/lib/features/reports/reports.api.ts:384-395` porte une seconde `slugify`, qui nomme le fichier d'un rapport téléchargé depuis l'écran (`buildExportFilename`, `:351-360`, appelée par `routes/(app)/reports/+page.svelte:1031`) ; elle retire déjà les deux bords, **après** la coupe : `.slice(0, 20).replace(/-+$/, '').replace(/^-+/, '')` (test `reports.api.test.ts:105-107`, `'---hello---'` → `'hello'`). Fichier de production d'un autre module : **non touché**, il n'en a pas besoin.

**Remède** : suivre l'issue (« `trim_matches('-')` ») et le jumeau — coupe à `max`, **puis** `trim_matches('-')` (les deux bords). Le même rapport porte ainsi le même nom, qu'il vienne de l'écran ou de l'API. Mettre à jour l'étape 6 du doc-comment (« Strip leading and trailing `-` ») et renommer le test `:337` (`…_strips_dashes`). `reports.rs:1178-1180` préfixe lui-même un `-` à un suffixe slugifié (`format!("-{s}")`) : inchangé, et il ne doublera plus.

**Critère et preuve** : tests unitaires dans `util.rs` (`mod tests`, à la suite de `:323-376`) : `slugify("(SA) Exemple", "x") == "sa-exemple"` ; `slugify("---hello---", "x") == "hello"` (cas commun avec `reports.api.test.ts:105-107`) ; `slugify("--- Kesh", "x") == "kesh"` ; `slugify(&format!("({})", "a".repeat(25)), "x")` rend **19** `a` (le tiret initial compte dans les 20 avant d'être retiré, comme au frontend) ; `slugify("---", "x") == "x"` (déjà couvert par `admin.rs:1147`, à garder vert). **Mutation M3** : revenir au seul `trim_end_matches` → les cas 1 à 4 rougissent. Relancer les tests de noms de fichier (`exports.rs:239`, `admin.rs:1118`, `exports_global_e2e.rs`, `admin_full_export_e2e.rs`, `jour_suisse_nuit_e2e.rs`).

**Manuel** : `exports-de-souverainete.tex:141` (tenu par la 114-2, arbitrage), ajouter « sans tiret au début ni à la fin » ; les Epics 70 (lignes 31 à 33, 43) et 80 (lignes 25, 41, 103) écrivent ailleurs dans ce fichier : à la fusion, garder les deux côtés. La phrase de `sauvegarde-et-restauration.tex:744` (« un nom qui commence par un caractère changé en tiret laisse un tiret de plus après \texttt{kesh-installation-} … ») est **réécrite par la 114-1** (arbitrage) ; la formulation juste après ce remède est « les tirets en début et en fin de nom étant retirés ». Le journal d'audit (`tracabilite-journal-d-audit.tex:130`) et le guide de l'API (`docs/api-external.md:877`, `:3027`, `:3079`) nomment `<société>` sans décrire ses bords : inchangés. Grep de la valeur : `grep -rn "installation--\|--sa-" docs website README.md crates frontend` (sonde positive : une ligne, `sauvegarde-et-restauration.tex:744`, sur `12fb3148e`) ; vide seulement une fois la 114-1 fusionnée dans la branche d'epic : la 114-2 le constate à sa clôture, et #2068 ne se ferme qu'alors.

## § 6 — #1043 : critères comparés, non des `AND` comptés

**Constat** : voir le tableau ; `SUPPLIER_SETTLEMENT_CLASSIFY_SQL` est à `reconciliation_cancel.rs:306-308`. La requête client du classement est écrite en ligne dans `reconciliation_cancel.rs:359-363` (`format!`), sans constante ; la comparer textuellement demanderait de changer du code de production d'un fichier non déclaré.

**Remède** (l'option de l'issue elle-même : « ou réécrire la doc du test à sa portée réelle ») : une petite fonction de test `criteres_where(sql: &str) -> Vec<(String, String)>` qui normalise les blancs (`split_whitespace` puis `join(" ")`), prend le texte après `WHERE`, le découpe sur ` AND ` et rend, pour chaque critère, `(colonne, membre droit)` (`company_id`/`?`, `settlement_journal_entry_id`/`?`, `status`/`'paid'`). Le test vérifie que **chaque** critère du classement figure dans `other_side_predicate` sous `si2.<colonne>` avec son membre droit transposé (`?` → `bt.company_id` / `bt.matched_entry_id`, littéral → identique). Le `assert_eq!(… matches(" AND ").count(), 2, …)` disparaît : un critère ajouté au classement rougit parce qu'il n'est pas trouvé dans le prédicat. Réécrire la doc du test et `reconciliation_link.rs:791-798` à leur portée réelle : le bras fournisseur est gardé par ce test, le bras client par les tests HTTP `s34_11b_b2_2_…` (`reconciliation_link_entry_e2e.rs:3421`, `:3445` ; mutation M13b de la 34-11b).

**Critère et preuve** : deux tests de `criteres_where` lui-même : (a) le classement reformaté (sauts de ligne, doubles espaces) rend les mêmes critères — ce cas rougissait avec l'ancien compte si un saut de ligne précédait un `AND` ; (b) un classement augmenté d'un critère (`… AND x = ?`) n'est plus couvert par le prédicat → la comparaison échoue (sonde positive, sur une copie locale de la chaîne, jamais sur la constante). **Mutation M4** : retirer `AND si2.status = 'paid'` de `other_side_predicate` (`:810`) → rouge.

## § 7 — #1059 : le contrat de `WrongTypeDesignatedAccounts::new` fixé

**Remède** : un test dans `kesh-db/src/errors.rs` `mod tests` (`:3903`, sur le modèle du test de `NonPostableAccounts` qui suit) : entrées **désordonnées** portant (i) des numéros `"9"` et `"10"` (l'ordre lexicographique met `"10"` avant `"9"`), (ii) un même compte désigné pour deux réglages, donnés dans l'ordre inverse de `DesignatedSetting` (dont l'`Ord` dérivé, `:1270`, suit `Receivable < VatPayable < Payable < VatRecoverable`), (iii) un doublon exact `(identifiant, réglage)`, (iv) deux identifiants sous un même numéro, donnés dans l'ordre décroissant des identifiants. Attendu : l'ordre exact du doc-comment (`:1334-1340`, `:1345-1346`), le doublon retiré, le compte à deux réglages présent deux fois.

**Preuve** : **M5** `dedup_by` retiré → rouge (iii) ; **M6** `.then(a.setting.cmp(&b.setting))` retiré → rouge (ii) (le tri est stable : l'ordre d'entrée reste) ; **M7** tri numérique du numéro → rouge (i) ; **M8** `.then(a.account_id.cmp(&b.account_id))` retiré → rouge (iv) (tri stable : l'ordre décroissant d'entrée reste). Le constat de l'issue (« `dedup_by` mutant équivalent » parce que `check_written` pousse une entrée par rôle) reste vrai au niveau des appelants : le test fixe le contrat de la fonction, non celui de l'appelant — l'écrire dans la doc du test.

## § 8 — #1111 : un répertoire temporaire propre à chaque test

**Remède** : retirer `temp_dir(tag)` (`document_storage.rs:613-619`) ; chacun des six tests prend `let tmp = tempfile::tempdir().unwrap();` et travaille dans `tmp.path()` (ou un sous-chemin `tmp.path().join("docs")` quand le test veut un répertoire **absent** au départ : `store_document` le crée, `:385` et `:580` ; `read_rejects_traversal` et `store_rejects_*` n'ont besoin d'aucun fichier). Le même fichier emploie déjà `tempfile::tempdir()` (`:821`, `:850`, `:871`) ; `tempfile` est dépendance de `kesh-api` (`Cargo.toml:105`). Les `remove_dir_all` de fin (`:647`, `:656`) disparaissent (le `TempDir` nettoie à sa chute).

**Critère** : `grep -rn "kesh-doc-store-test" crates` vide. **Inventaire clos** des `env::temp_dir()` des tests (`grep -rn "env::temp_dir()" crates --include=*.rs`, 2026-12-24, 10 lignes) : après le patch, chaque site restant est unique par exécution — `admin_full_export_e2e.rs:615` (UUID), `invoice_frozen_pdf_e2e.rs:64`, `inbox_import_e2e.rs:60`, `journal_entry_documents_e2e.rs:68`, `company_ide_e2e.rs:129` (UUID), `kesh-payment/tests/pain001_xsd.rs:36` (PID + compteur) ; `admin_full_export_e2e.rs:1326` est une comparaison, `configuration_transmise.rs:72`, `:1562` des commentaires. Les chaînes `/tmp/kesh-documents-test` et `/tmp/kesh-inbox-test` de `config.rs` ne créent rien (hors sujet, comme l'issue le dit).

**Preuve** : la course n'est pas reproductible de façon déterministe ; la garde est le grep et l'inventaire ci-dessus, non un test. Les six tests verts.

## § 9 — #1133 : deux formes écrites en angle mort

**Remède** (variante simple, décision du kickoff ; règle des cas rares : un faux vert de garde, sans effet sur les comptes) : compléter l'angle mort 8 (`audit_acteur_garde.rs:118-135`) d'une phrase : un appel `self::<nom>(` dans le fichier de définition (écarté par le filtre `ends_with(':')`) et un pointeur de fonction **nu** après un import à accolades (`post(unlock_company_books)`, sans parenthèse d'appel) échappent au compte des références ; aucun cas au code.

**Étape 0** : « aucun cas au code » a été vérifié par la passe 1 de validation, pour les 57 chemins de `REFERENCES` (`:328` et suivantes), sur `crates/kesh-api/src` **et** `crates/kesh-db/src` (des chemins y sont définis : `:333`, `:394`, `:398`) : aucun `self::<nom>(` ; quatre touches du motif nu, toutes fausses (`contacts.rs:578`, `lib.rs:77`, `rate_limit.rs:4` : des commentaires ; `auth.rs:133`, `:173` : le tuple `(access, refresh)`). Le développeur rejoue ces deux greps (`grep -rnP "self::<nom>\s*\("`, `grep -rnP "[(,]\s*<nom>\s*[),]"`) sur les **deux** crates au code de sa branche, et consigne le résultat ; un cas nouveau fait passer l'issue au remède codé (compter la forme), ou hors lot si le patch dépasse le fichier.

**Critère** : `grep -nF "self::" crates/kesh-api/tests/audit_acteur_garde.rs` montre la nouvelle phrase dans l'angle mort 8 ; garde verte (`cargo nextest run -E 'binary(audit_acteur_garde)'`). Pas de test : doc-comment.

## § 10 — #1580 (conditionnelle) : la sonde partagée

**Condition, vérifiée à l'étape 0** : Q4 (liste acceptée par l'agent du contributeur, par l'orchestrateur). Tant que la réponse manque, les fichiers de tests des prestataires restent de côté (arbitrage) ; sans réponse à la clôture, la story se clôt sans #1580, qui reste ouverte et se dit à la clôture.

**Sites** (`grep -rln "FROM information_schema.PROCESSLIST" crates`, 2026-12-24 : 8 fichiers, dont l'assistant lui-même et deux mesures hors champ, `mcp_transport_e2e.rs:1812` et `kesh-db/tests/pool_lecture_seule.rs:188`, que l'issue écarte) :

| Fichier | Copie | Motifs | Écart avec l'assistant |
|---|---|---|---|
| `kesh-api/tests/credit_card_e2e.rs:790` | `attendre_requete_en_cours`, panique à 10 s | `RELECTURE_DU_TYPE` = `"%account_type, active FROM accounts%LOCK IN SHARE MODE%"` (`:809`) | un `LIKE` complet → découper en `["account_type, active FROM accounts", "LOCK IN SHARE MODE"]` : l'**ordre** des deux morceaux n'est plus imposé |
| `kesh-db/tests/credit_card_repository.rs:153` | idem | `"%FROM accounts WHERE id = ? FOR UPDATE%"` (`:380`) | un seul motif : aucun |
| `kesh-api/tests/inbox_import_e2e.rs:1467` | `attendre_requete_bloquee`, **30 s**, motif **préfixe** `"{debut}%"` | `"UPDATE imported_supplier_invoices"` (`:1610`), `"INSERT INTO imported_supplier_invoices"` (`:1672`) | l'assistant cherche « contient » (non « commence par ») et attend **10 s** |
| `kesh-api/tests/reconciliation_compte_prestataire_e2e.rs:1135` | `requete_vue_en_attente`, rend `false` à 10 s | `REJUGEMENT` = `"%SELECT provider FROM bank_accounts%LOCK IN SHARE MODE%"` | rend `bool` (la transaction tenue est validée même si rien n'est vu, puis `assert!(vue, "… {s} {b}")` affiche le statut) ; l'assistant panique → passer `interrompre = || requete.is_finished()` pour rendre `false` quand la requête a fini sans attendre |
| `kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs:771` | idem | `"%GET_LOCK%"` (`:818`) | idem |

**Remède** : chaque copie remplacée par `kesh_db::test_fixtures::attendre_une_requete_en_cours(pool, &[…], interrompre)` (déjà employé, avec `attendre_des_requetes_en_cours`, par 63 fichiers de tests : `grep -rln "attendre_une_requete_en_cours\|attendre_des_requetes_en_cours" crates/*/tests | wc -l`), les écarts ci-dessus écrits en une ligne au site. L'ordre perdu (credit_card_e2e, prestataire) : écrire au site pourquoi il ne sert pas (les deux morceaux ne peuvent venir que de la même requête), ou garder le motif `LIKE` d'un seul tenant s'il le faut — l'assistant accepte un motif unique contenant `%` (il l'enrobe de `%…%`). Les 10 s au lieu de 30 s d'`inbox_import_e2e` : à accepter seulement si le test n'a jamais eu besoin de plus (lire son histoire : `git log -L1467,1490:crates/kesh-api/tests/inbox_import_e2e.rs`) ; sinon le site garde sa copie, raison écrite.

**Critère** : `grep -rln "FROM information_schema.PROCESSLIST" crates` ne rend plus que `test_fixtures.rs`, les deux mesures et les copies justifiées. **Preuve** : pour chaque fichier migré, une sonde positive jouée une fois (motif qui ne correspond à rien → l'assistant panique, ou rend `false` sous `interrompre`) : la migration n'a pas rendu l'attente muette. Les binaires des fichiers migrés verts (avec base).

## Critères d'acceptation

1. **AC1 (#867)** : les 400 lignes de l'ensemble clos de § 1 classées dans l'inventaire avant le patch ; après le patch, l'ensemble ne rend plus que des lignes classées B, C, D, E ou « A, hors lot », chacune avec sa raison ; sites de Q1 corrigés si Q1 est accordée (en attente de Q1) ; comptes avant/après et lignes corrigées cités et cohérents ; correction de `api-external.md:1681`, `:1720` par la 114-1 constatée avant fermeture.
2. **AC2 (#1629)** : la fonction n'existe plus ; le test reporté sur `existing_transactions_by_ids` garde l'assertion de montage et rougit sous M1 (permutation des liaisons).
3. **AC3 (#1512, en attente de Q3)** : le test de caractérisation `POST`/`PUT` `iban_exact` écrit d'abord, vert avant et après, rouge sous M9a et M9b ; une seule `fn normalize_iban` dans `crates/*/src` ; `bank_import_fingerprint.rs` intact ; tests `bank_imports` existants verts ; l'angle mort écrit.
4. **AC4 (#1429)** : le message vide des huit rendus publics est centré à 0,01 mm près, borné à la marge ; rouge sous M2 ; capture avant/après.
5. **AC5 (#2068)** : les cinq cas de § 5 verts, les quatre premiers rouges sous M3 ; doc-comment et nom du test à jour ; `exports-de-souverainete.tex:141` dit la règle ; grep de la valeur vide une fois la 114-1 fusionnée (constat à la clôture).
6. **AC6 (#1043)** : comparaison par critères normalisés ; les deux tests de `criteres_where` verts ; rouge sous M4 ; docs à leur portée réelle.
7. **AC7 (#1059)** : le test du contrat vert, rouge sous M5, M6, M7 et M8.
8. **AC8 (#1111)** : `kesh-doc-store-test` absent ; inventaire de § 8 vérifié au patch.
9. **AC9 (#1133)** : rejeu de l'étape 0 consigné sur les deux crates ; l'angle mort 8 nomme les deux formes.
10. **AC10 (#1580, conditionnelle, en attente de Q4)** : condition consignée ; fichiers acceptés migrés ou refus écrits ; sonde positive par fichier migré.

**Mutations** (aucune ne reste dans le code ; après chaque restauration par `cp`/`mv`, `touch` du fichier) : M1 (§ 2), M2 (§ 4), M3 (§ 5), M4 (§ 6), M5 à M8 (§ 7), M9a et M9b (§ 3). Aucune n'a encore été vue rouge.

## Tâches (tests d'abord)

1. [ ] **Étape 0** : réponses de Guy à Q1 et Q3 lues dans la fiche — **une question sans réponse laisse en attente la tâche qui en dépend** (aucune recommandation ne s'applique faute de réponse) ; #1580 — réponse de l'agent du contributeur (Q4), consignée ; #1133 — rejeu des greps de § 9 sur les deux crates ; inventaire de § 1 (400 lignes) dressé.
2. [ ] #1059 : test du contrat (rouge sous M5-M8), § 7. Commit.
3. [ ] #1043 : `criteres_where` et ses deux tests, comparaison, docs, § 6. Commit.
4. [ ] #1111 : `tempfile::tempdir()` dans les six tests, § 8. Commit.
5. [ ] #2068 : tests rouges puis coupe et `trim_matches('-')`, doc-comment et nom du test, § 5 ; `exports-de-souverainete.tex:141`. Commit.
6. [ ] #1429 : test de position rouge (huit rendus) puis centrage, § 4 ; capture. Commit.
7. [ ] #1629 : test reporté (rouge sous M1), fonction retirée, § 2. Commit (repository `kesh-db` touché : gate complet avant la passe suivante, exception `kesh-db` du CLAUDE.md).
8. [ ] #1512 (**en attente de Q3**) : test de caractérisation d'abord (rouge sous M9a, M9b), puis réexport, retrait de `normalize_iban_canonical`, angle mort, § 3. Commit.
9. [ ] #867 : commentaires et chaînes de test des fichiers déclarés et des tests ; sites de Q1 a et manuel (Q1 b) **en attente de Q1** ; inventaire avant/après, § 1. Commit.
10. [ ] #1133 : phrase de l'angle mort 8, § 9. Commit.
11. [ ] #1580 (**en attente de Q4**, si la condition tient) : migrations et sondes positives, § 10. Commit.
12. [ ] **Manuel** : toute règle visible touchée écrite au manuel FR — #2068 (§ 5 : `exports-de-souverainete.tex:141` ; la ligne 744 de `sauvegarde-et-restauration.tex` revient à la 114-1), #867 (`reconciliation-bancaire.tex:264`, et `:210` selon Q1 b) ; les manuels DE, IT, EN existent (`docs/manual/{de,en,it}`) mais leurs traductions « viendront plus tard » (CLAUDE.md, 4-ter) : vérifier par `grep -rn "installation--\|ouvertes et hors\|ouvertes, hors" docs/manual/{de,en,it}` qu'aucune jumelle ne porte la phrase ; si une jumelle la porte, la corriger aussi. Aucun texte d'interface ne change : **aucun catalogue i18n touché**. Aucun numéro d'epic dans un document pour l'utilisateur (ni « Epic N » ni « Epic~N ») : `grep -rnE "Epic[ ~][0-9]" ` sur les fichiers de manuel touchés, vide.
13. [ ] **Grep du symptôme** pour chaque correction, valeur et non formulation, sur tout le dépôt (code, fiches, doc-comments, tests, i18n des quatre locales, replis Svelte, manuels, `website/`, `README.md`) : ensemble clos `ouverte`/`ouvertes` de § 1 (`grep -rniP`), `normalize_iban_canonical` (§ 3 ; résidu attendu : `kesh-reconciliation/src/rules.rs:24`, hors lot), `MARGIN_LEFT_MM + 30` (§ 4 ; résidu attendu : `pdf.rs:1912`), `--sa-`/`installation--` (§ 5 ; résidu attendu jusqu'à la fusion de la 114-1 : `sauvegarde-et-restauration.tex:744`), `matches(" AND ")` (§ 6), `kesh-doc-store-test` (§ 8), `existing_transaction_ids` (§ 2), `FROM information_schema.PROCESSLIST` (§ 10). Chaque grep cité au Dev Agent Record avec son compte et ses résidus.
14. [ ] **Notes de version** : section ci-dessous, relue au code final.
15. [ ] **Gates** (§ *Gates*), puis Dev Agent Record (n'affirmer que ce qui a tourné), puis revue de code.

## Gates

- **Rust ciblé entre deux passes** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(kesh_db) | binary(bank_transactions_repository) | binary(kesh_api) | binary(audit_acteur_garde) | binary(kesh_report) | binary(reconciliation_rules_e2e)'` (et les binaires de § 10 si #1580 tient). Les noms de binaires de lib sont à vérifier par `cargo nextest list` (le binaire de lib de `kesh-api` porte le nom du crate).
- **Rust complet** obligatoire au push, à la clôture, et **dès le patch de #1629** (repository `kesh-db`, exception du CLAUDE.md § *Pendant une boucle de revue*) : base remise à zéro d'abord (CLAUDE.md § *Base de gate* ; en travail parallèle, sur sa base `kesh_<clé>`, sans redémarrer le conteneur), via `scripts/mem-guard.sh` et le verrou `flock` de `kesh-gate-logs/.gate.lock`.
- **`textes_coherents`** : le manuel change (§ 5, et Q1 b si accordée) — `cargo nextest run -E 'binary(textes_coherents)'`, que le gate ciblé ne lance pas.
- **Front** : aucun fichier du frontend ne change ; `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` se lancent quand même avant le push (la CI les joue ; CLAUDE.md § *Test Locally First*).
- **E2E complet** au dernier commit de code (fichier d'epic, tableau des gates de la 114-2), montage de `docs/testing.md` § *Prérequis Playwright local* ; « vert » au sens du CLAUDE.md (échecs attendus seulement, jugés fichier par fichier).
- **Recette visuelle** : aucun contrôle d'écran ne change ; le PDF de bilan vide (#1429) se capture avant/après (`kesh-gate-logs/e114/114-2/`), sur une base de démonstration.

## Fichiers touchés

**Déclarés au fichier d'epic pour la 114-2** : `routes/{reconciliation,supplier_invoices,bank_imports,reconciliation_rules}.rs`, `kesh-api/src/{util,document_storage}.rs`, `kesh-db/src/repositories/{bank_transactions,reconciliation_link}.rs`, `kesh-db/src/errors.rs` (`mod tests` seulement), `kesh-report/src/pdf.rs`, `kesh-api/tests/audit_acteur_garde.rs`, les tests de course (c), et les commentaires de tests de #867 (`kesh-api/tests/*`, `kesh-db/tests/*`) ; `kesh-db/tests/bank_transactions_repository.rs` (test de #1629, déclaré avec la fonction au tri, `verif-B.md`).

**Fichiers de test hors déclaration, admis** (arbitrage de l'orchestrateur : ils ne servent qu'à prouver ou accompagner le correctif) : `kesh-api/tests/reconciliation_rules_e2e.rs` (test de caractérisation de #1512) ; les fichiers de tests de la classe A de § 1 (liste au § 1, complétée par l'inventaire), commentaires et chaînes de test seuls.

**Hors déclaration, tenu par la 114-2 sur arbitrage** : `docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex` (ligne 141 seule).

**Hors déclaration, en attente de Q1** : `kesh-db/src/repositories/{reconciliation,supplier_invoices,imported_supplier_invoices}.rs` (commentaires seuls) ; `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` (lignes 264 et 210). Sans réponse, la story s'en tient aux fichiers ci-dessus et l'écrit à la clôture (#867 reste alors partiellement traitée : ne pas la fermer).

**Hors lot, non touchés** : `kesh-reconciliation/src/{matching,rules}.rs` (autre module, relevé hors lot) ; `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` et `docs/api-external.md` (114-1) ; `frontend/src/lib/features/reports/reports.api.ts` (jumeau de § 5, déjà juste) ; les fichiers de tests des prestataires et de l'Epic 47 de § 10, tant que Q4 est sans réponse.

**Partagés avec les autres stories de l'epic** : les catalogues i18n et le compteur `sitesTotal` d'`i18n-keys.test.ts` sont partagés par les six stories, rédigées en parallèle. **La 114-2 n'y touche pas** (aucun texte d'interface ne change). Si le développement en venait à toucher un catalogue, la story garde son bloc et le compteur se recompte depuis la source à la fusion.

**Recoupements hors epic** (fichier d'epic, complété) : `kesh-db/src/errors.rs` (Epics 70 et 80 : la 114-2 n'écrit que dans `mod tests`) ; `audit_acteur_garde.rs` (Epic 70 : la 114-2 n'écrit qu'un doc-comment de l'en-tête) ; `exports-de-souverainete.tex` (Epic 70 : lignes 31 à 33 et 43 ; Epic 80 : lignes 25, 41 et 103 ; la 114-2 : ligne 141). À la fusion, garder les deux côtés.

## Dev Notes

- **Ce qui doit rester intact** : l'empreinte d'import (`bank_import_fingerprint.rs:137` lit la normalisation par le réexport, résultat identique sur un IBAN de compte, ASCII par construction) ; la valeur stockée d'une règle `iban_exact` (canonique, gardée par le test de caractérisation) ; le contrat de `existing_transactions_by_ids` et son appelant `provider_imports.rs:678` ; les noms de fichier exportés pour tout nom de société qui ne commence pas par un signe ; la concordance du nom d'un rapport entre l'écran (`reports.api.ts`) et l'API ; le comportement de `the_settlement_exclusion_matches_the_classification` sur le code actuel (vert) ; les quatre garde-fous d'`attendre_une_requete_en_cours` (motifs, base courante, `interrompre`, 10 s).
- **`grep -E` et `\b` sous `fr_FR.UTF-8`** : constaté aujourd'hui, `grep -E "fournisseurs?\b.{0,40}\bouvertes?\b"` rate « fournisseur ouverte » (code 1 sur une chaîne d'essai) ; `grep -P` le trouve. Tout grep de garde de cette fiche se lance en `-P` ou en `-F`, sous `LC_ALL=C.UTF-8`.
- **Mutation restaurée, binaire périmé** : après `cp`/`mv` d'une mutation, `touch` du fichier.
- **Commits** : un par étape (tâches 2 à 11), `refs #N`, **aucun mot-clé de fermeture** dans un message de commit (contrôle : `git log origin/epic/114-nettoyage..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'` vide). Push de la seule branche `story/114-2-rust-dette-et-tests` à chaque étape.
- **Ni CHANGELOG ni PDF** dans la story (fichier d'epic) : seule la section *Notes de version* ci-dessous.

### Références

- Fichier d'epic : `_bmad-output/planning-artifacts/epic-114-nettoyage.md` (§ 114-2, tableau des fichiers, recoupements).
- Notes de tri : `kesh-gate-logs/e114/verif-B.md` (#867, #1629, #1512, #1429, #2068), `verif-C.md` (#1043, #1059, #1111, #1133, #1580).
- Rapport de validation : `kesh-gate-logs/e114/validation-114-2-p1.md`.
- Modèle de forme : `_bmad-output/implementation-artifacts/112-3-tests-rust.md`.
- CLAUDE.md : § *Review Iteration Rule* (cas rares, grep du symptôme, inventaire des sites non résolus), § *Test Locally First*, § *Qualité du code* (manuel, promesse fausse).

## Notes de version

*Pour le CHANGELOG de la v0.29.1, sans nom d'epic.*

- **Corrigé** — Le nom d'un fichier exporté (export global, journal d'audit, sauvegarde complète, rapports, balance âgée, plan comptable, décompte de TVA) ne commence plus par un tiret de trop quand le nom de la société commence par un signe : « (SA) Exemple » donne `sa-exemple`, non `-sa-exemple` ; il concorde avec le nom donné par l'écran des rapports (#2068).
- **Corrigé** — Dans les PDF du bilan, du compte de résultat et de la balance (à plat ou groupés), du journal et du grand livre, le message d'un rapport vide est centré sur la page (#1429).
- *(Interne, sans effet visible : commentaires du code, fonction inutilisée retirée, normalisation d'IBAN unique, tests plus précis — #867, #1629, #1512, #1043, #1059, #1111, #1133, #1580 ; à relire au code final : seules les issues effectivement traitées y restent.)*

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-24 — Fiche rédigée (Opus 5.5, `bmad-create-story`, sans interaction) : 10 issues retenues (9 fermes, 1 conditionnelle), 0 sortie ; cinq questions au Project Lead (Q1 à Q5) ; un relevé hors lot (libellé en dur du PDF du journal) à tracer par l'orchestrateur.
- 2026-12-24 — **Validation, passe 1 (Fable 5.2)**, rapport `kesh-gate-logs/e114/validation-114-2-p1.md` : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 10 LOW** (15). Remédiation en un lot (Opus 5.5), prémisses relues au code du worktree avant chaque correction. **Retenus et corrigés dans la fiche : 14** (M1 à M5, L1 à L9) ; **transmis à l'orchestrateur, hors fiche : 1** (L10, milestones, inscrit au relevé hors lot) ; **écartés : 0**. Une prémisse partiellement réfutée : M3 affirme qu'une règle `iban_exact` stockée non canonique « ne s'apparie plus » ; or `kesh-reconciliation/src/rules.rs:129` normalise les deux côtés à la comparaison — le finding reste (aucun test ne caractérise `:378` ni `:519`), sa conséquence est récrite (valeur stockée et rendue, non appariement). Ce qui a changé : § 1 remplacé par un ensemble clos (`grep -rniP "\bouvertes?\b"`, 400 lignes, classes A à E, inventaire hors dépôt ; ancien grep étroit recompté à 29 lignes, non 30), sites ajoutés (`routes/reconciliation.rs:170-171`, cinq commentaires de production `kesh-db`, 27 lignes de tests (46 au total, avec les 19 de départ), chaînes de test déclarées dans le périmètre) ; § 5 suit l'issue et le jumeau du frontend (coupe puis `trim_matches`, 19 `a` au troisième cas, cas `---hello---` commun), doc-comment et nom du test, trois exports ajoutés aux Notes de version ; § 3 : test de caractérisation `POST`/`PUT` avant le refactor, mutations M9a et M9b, angle mort sans liste de caractères ; § 2 : ce que prouvent les deux tests récrit, M1 réduite à la permutation ; § 4 : huit rendus publics, résidu `pdf.rs:1912` ; § 7 : `mod tests` à `:3903`, mutation M8 pour le cas (iv) ; § 9 : étape 0 déjà jouée par la passe, rejeu étendu à `kesh-db/src` ; § 10 : 63 fichiers (non « une quarantaine ») ; manuel : `reconciliation-bancaire.tex:210` ajoutée à Q1 b. Arbitrages de l'orchestrateur appliqués : `kesh-reconciliation` (autre module) hors lot, ses deux sites au relevé ; `docs/api-external.md:1681`, `:1720` et `sauvegarde-et-restauration.tex:744` à la 114-1 (M4 résolu ainsi, fermetures de #867 et #2068 conditionnées à son constat) ; `exports-de-souverainete.tex:141` gardé par la 114-2, recoupements des Epics 70 et 80 déclarés ; fichiers de tests hors déclaration admis et inventoriés ; consigne « sans réponse, la recommandation s'applique » retirée (M5), tâches dépendantes marquées « en attente de Qn ». Questions : Q2 retirée (arbitrage), Q5 retirée (L7 : l'issue offre l'option) ; Q1, Q3, Q4 restent ouvertes. Décompte des issues recompté : 10 retenues = 8 fermes + 1 en attente de Q3 (#1512) + 1 conditionnelle (#1580), 0 sortie.
