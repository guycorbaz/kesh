# Story 114-2 : commentaires, code mort et tests Rust (lot sans risque)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5), workflow `bmad-create-story`, sans interaction. Code lu dans le worktree `kesh-114-2`, branche `story/114-2-rust-dette-et-tests`, partie de `origin/epic/114-nettoyage` (tête `12fb3148e`, kickoff de l'epic, au-dessus de `ba0cf653e` = `main` après la v0.29.0). Sources : fichier d'epic `_bmad-output/planning-artifacts/epic-114-nettoyage.md` (§ 114-2 et tableau des fichiers déclarés), notes de tri `kesh-gate-logs/e114/verif-B.md` et `verif-C.md`, les dix issues relues par `gh issue view` (lecture seule), et le code. **Rien n'a été compilé ni exécuté** : aucune mutation ci-dessous n'a encore été vue rouge. Toutes les lignes citées sont celles de `12fb3148e`, relevées aujourd'hui.*

*Lot **sans risque** : commentaires, une fonction morte retirée, une duplication réduite, deux corrections cosmétiques (un message PDF centré, un tiret de nom de fichier), des tests. **Aucune migration, aucun changement de règle métier, de code d'erreur, de route ni de schéma** (le nom de fichier de `Content-Disposition` perd un tiret parasite pour un nom de société qui commence par un signe : cosmétique, sans rupture du contrat de l'API).*

## Story

En tant que mainteneur de Kesh,
je veux que les commentaires Rust disent l'état réel d'une facture fournisseur, que le code mort et la duplication de la normalisation d'IBAN disparaissent, que deux défauts d'aspect (PDF vide, nom de fichier) soient corrigés, et que cinq tests ou gardes disent exactement ce qu'ils prouvent,
afin que la suite Rust rougisse quand le produit est faux, et seulement alors.

## Les dix issues (décompte)

Décompte depuis le fichier d'epic, § 114-2 (lignes de `- #` sous le titre de la story) : **10 issues, 9 fermes, 1 conditionnelle** (#1580). Après relecture au code : **10 retenues** (9 fermes, 1 conditionnelle), **0 sortie**. Labels relus par `gh issue view` : **5 portent `bug`** (#2068, #1043, #1059, #1111, #1133), 5 `technical-debt` sans `bug` (#867, #1629, #1512, #1429, #1580) ; priorités : P3 = #1512, #1043, #1059, #1111, #1580 (5), P4 = #867, #1629, #1429, #2068, #1133 (5).

| Issue | Prio | État au code (`12fb3148e`) | Décision |
|---|---|---|---|
| #867 | P4 | « ouverte » pour l'état `open` d'une facture fournisseur : `routes/reconciliation.rs:485`, `:1158`, `:4098`, `routes/supplier_invoices.rs:1268`, et une vingtaine de commentaires de tests (§ 1) ; **aussi** trois phrases destinées à l'utilisateur ou à l'intégrateur, que l'issue croyait corrigées (§ 1, Q1) | retenue |
| #1629 | P4 | `existing_transaction_ids` (`kesh-db/src/repositories/bank_transactions.rs:195-212`) n'est appelée que par son test (`kesh-db/tests/bank_transactions_repository.rs:486`, `:495`, `:502`) | retenue |
| #1512 | P3 | deux copies restent : `routes/bank_imports.rs:944` (`to_ascii_uppercase`) et `routes/reconciliation_rules.rs:201` (`normalize_iban_canonical`, `to_uppercase`) ; la référence est `kesh_qrbill::validation::normalize_iban` (`kesh-qrbill/src/validation.rs:33`) ; `kesh-reconciliation` est déjà aligné (`rules.rs:32`) | retenue (Q3) |
| #1429 | P4 | `draw_empty_message` (`kesh-report/src/pdf.rs:841-856`) pose le message à `MARGIN_LEFT_MM + 30.0` ; cinq appelants (`:1002`, `:1181`, `:1654`, `:1866`, `:2404`) | retenue |
| #2068 | P4 | `slugify_max` (`kesh-api/src/util.rs:53-92`) ne retire que le tiret final (`:86`) ; le manuel d'administration **décrit le défaut** (`sauvegarde-et-restauration.tex:744`, `% R1264`) | retenue (Q2) |
| #1043 | P3 | `the_settlement_exclusion_matches_the_classification` (`kesh-db/src/repositories/reconciliation_link.rs:2408-2431`) compte les `" AND "` (`:2424-2428`) et ne couvre que le bras fournisseur ; sa doc (`:791-798`) annonce « rapproche les deux textes » | retenue (Q5) |
| #1059 | P3 | `WrongTypeDesignatedAccounts::new` (`kesh-db/src/errors.rs:1350-1364`) : tri et `dedup_by` sans test ; `mod tests` à `:3902` | retenue |
| #1111 | P3 | `temp_dir` des tests (`kesh-api/src/document_storage.rs:613-619`) : chemin fixe `kesh-doc-store-test-{tag}`, effacé au début ; six appelants (`:623`, `:642`, `:652`, `:661`, `:674`, `:681`) | retenue |
| #1133 | P4 | `references_de` (`kesh-api/tests/audit_acteur_garde.rs:604-642`) : le filtre `avant.ends_with(':')` (`:633`) écarte `self::f(` ; `re_nu` exige `(` (`:609`), un pointeur nu après un import à accolades échappe ; l'angle mort 8 (`:118-135`) ne nomme ni l'un ni l'autre | retenue (variante simple : angle mort écrit) |
| #1580 (c) | P3 | sonde `PROCESSLIST` recopiée dans cinq fichiers d'attente (§ 10) ; l'assistant partagé est `kesh_db::test_fixtures::attendre_une_requete_en_cours` (`kesh-db/src/test_fixtures.rs:693`) | conditionnelle (Q4) |

### Sorties

**Aucune.** Les dix prémisses sont encore vraies au code (lignes ci-dessus). Aucune ne demande de règle métier, de migration ni de changement d'API.

### Stories de correction

**Aucune** issue de la fiche n'en relève. Le seul effet de comportement est celui de #1512 sur une entrée impossible en pratique (§ 3, angle mort écrit).

### Relevé hors lot (à tracer par l'orchestrateur, aucune issue ouverte par la fiche)

- `kesh-report/src/pdf.rs:1882` : `builder.write_line("(aucune écriture)", …)` — libellé français en dur dans le PDF du journal (section vide), quelle que soit la langue. Aucune issue trouvée (`gh issue list --state all --search "aucune écriture in:body pdf journal"`, 2026-12-24). Hors du périmètre de #1429 (ce n'est pas `draw_empty_message`) : une issue P4 à ouvrir, après la vérification de doublon de § *Priorités des défauts*.

## Questions au Project Lead

- **Q1 — #867 : jusqu'où ?** Le fichier d'epic déclare `routes/{reconciliation,supplier_invoices}.rs` et « les commentaires de tests ». Le grep du symptôme (§ 1) trouve en plus : (a) des doc-comments de **production** dans des fichiers non déclarés : `kesh-db/src/repositories/reconciliation.rs:917`, `:974`, `kesh-db/src/repositories/supplier_invoices.rs:3640`, `kesh-reconciliation/src/matching.rs:812` ; (b) **trois phrases pour l'utilisateur ou l'intégrateur** qui disent encore « ouvertes » là où l'écran dit « Validée » (`supplier-invoices-status-open = Validée`, `kesh-i18n/locales/fr-CH/messages.ftl:3644`) : le manuel `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:264` (« factures fournisseur \textbf{ouvertes et hors de tout lot} ») et le guide `docs/api-external.md:1681` (« factures fournisseur **ouvertes, hors de tout lot** ») et `:1720` (« une autre facture fournisseur ouverte, engagée dans un lot »). **Recommandation** : (a) dans cette story (commentaires seuls, aucun autre fichier de l'epic ne les nomme) ; (b) le manuel dans cette story (« validées (état \emph{Validée}) »), les deux phrases du guide de l'API **confiées à la 114-1**, qui tient `docs/api-external.md`, pour qu'aucun fichier ne soit écrit par deux stories. C'est une promesse fausse de la documentation : elle se corrige dans la story qui la trouve, sans issue (CLAUDE.md § *Qualité du code*).
- **Q2 — #2068 : le manuel d'administration est dans le lot de la 114-1.** La phrase à réécrire (`sauvegarde-et-restauration.tex:744`, fin du paragraphe : « un nom qui commence par un caractère changé en tiret laisse un tiret de plus après \texttt{kesh-installation-} (par exemple \texttt{kesh-installation--sa-…}) ») décrit le défaut corrigé ; le fichier est déclaré par la 114-1 (ligne 733, #1857) et touché par la 113-3. Et `exports-de-souverainete.tex:141` (non déclaré) dit la règle du nom sans les bords. **Recommandation** : la 114-2 réécrit **la seule phrase de la ligne 744** (paragraphe distinct de la ligne 733 de la 114-1), conflit éventuel résolu en gardant les deux côtés, et ajoute à `exports-de-souverainete.tex:141` « sans tiret au début ni à la fin ». Variante : confier la phrase de la ligne 744 à la 114-1.
- **Q3 — #1512 : retenue malgré le classement de l'Epic 94.** Le fichier `epic-94-nettoyage-issues-simples.md:225` rangeait #1512 parmi les « duplications avec règle métier » (risque de changer un appariement). Lu au code : `reconciliation_rules.rs` emploie déjà `to_uppercase` (aucun changement) ; `bank_imports.rs` passe de `to_ascii_uppercase` à `to_uppercase`, ce qui ne change rien pour un IBAN ASCII. Or l'IBAN du compte est validé ASCII à l'écriture (`kesh-core/src/types/iban.rs:141`, `!normalized.is_ascii()` refusé) : l'empreinte d'import (`bank_import_fingerprint.rs:137`) ne bouge pas. Seul un relevé CAMT dont l'IBAN porte un caractère non ASCII que la capitalisation Unicode rend ASCII (`ı` → `I`, `ſ` → `S`) serait choisi là où il ne l'était pas : entrée impossible d'une banque, qui ne fausse ni comptes ni données → angle mort écrit, non codé. **Recommandation** : garder #1512 dans le lot sur ce constat ; le commentaire de `kesh-reconciliation/src/rules.rs:22-27`, qui cite `normalize_iban_canonical` et #1512, se met à jour dans la même story (fichier non déclaré, commentaire seul ; même traitement que Q1 a).
- **Q4 — #1580 (conditionnelle) : liste à soumettre à l'agent du contributeur.** Trois des cinq fichiers touchent ses epics : `reconciliation_compte_prestataire_e2e.rs` et `reconciliation_versement_deja_passe_e2e.rs` (prestataires, Epics 38 à 40) et `kesh-db/tests/credit_card_repository.rs` (dont l'historique porte un commit de l'Epic 47, réservé au contributeur ; `git log -- crates/kesh-db/tests/credit_card_repository.rs`). **Recommandation** : soumettre les cinq fichiers, avec les trois écarts de sémantique de § 10, par l'orchestrateur, avant l'étape 0 ; migrer ceux qu'il accepte ; pour un refus, écrire la raison en tête de la copie gardée (l'issue le prévoit : « ou dire pourquoi l'un d'eux ne le peut pas »). L'issue ne se ferme que si les cinq sont traités, migrés ou justifiés.
- **Q5 — #1043 : le bras client.** La requête client du classement est écrite en ligne dans `reconciliation_cancel.rs:359-363` (`format!`), sans constante ; la comparer textuellement demanderait d'extraire une constante dans `reconciliation_cancel.rs`, fichier non déclaré, et de changer du code de production. **Recommandation** : variante simple — le bras fournisseur passe à une comparaison de critères normalisés (§ 6), et la doc du test et celle de `other_side_predicate` disent leur portée réelle : le bras client est gardé par les tests HTTP `s34_11b_b2_2_…` (mutation M13b de la 34-11b), non par ce test.

## § 1 — #867 : « ouverte » devient « validée »

**Constat** (grep `grep -rnP "fournisseurs?.{0,40}\bouvertes?\b|\bouvertes?\b.{0,30}fournisseur" --include=*.rs crates | grep -v rouverte`, 2026-12-24, 30 lignes, dont les faux positifs ci-dessous). Le `grep -E` à `\b` rend un résultat incomplet sous `LANG=fr_FR.UTF-8` (5 lignes au lieu de 30, constaté) : **employer `grep -P`**.

- **Production, fichiers déclarés** : `kesh-api/src/routes/reconciliation.rs:485` (« une facture fournisseur ouverte au montant exact »), `:1158` (« d'une facture fournisseur **ouverte** par un **débit** », la ligne `:1157` porte « fournisseur » : site sur deux lignes que le grep d'une ligne ne voit pas, trouvé à la lecture), `:4098` (« fournisseur **ouverte** ») ; `kesh-api/src/routes/supplier_invoices.rs:1268` (« **ouverte ou payée** »).
- **Tests** (« commentaires de tests », déclarés) : `kesh-api/tests/bank_accounts_closed_e2e.rs:445`, `difference_rounding_threshold_setting_e2e.rs:452`, `services_rollout.rs:189`, `:391`, `payment_batches_telechargement_e2e.rs:198`, `:272`, `reconciliation_link_entry_e2e.rs:524`, `supplier_settlement_cancel_e2e.rs:124`, `:176`, `admin_full_import_e2e.rs:5356`, `reconciliation_e2e.rs:10604`, `:12002`, `:12108`, `reconciliation_group_e2e.rs:690`, `acteur_cle_e2e.rs:1242` ; `kesh-db/tests/supplier_document_attachment.rs:83`, `support/fournisseur_rapproche.rs:312`, `:358` (message d'`expect`), `supplier_invoices_repository.rs:4274`.
- **Production, fichiers non déclarés** (Q1 a) : `kesh-db/src/repositories/reconciliation.rs:917`, `:974`, `kesh-db/src/repositories/supplier_invoices.rs:3640`, `kesh-reconciliation/src/matching.rs:812`.
- **Documentation** (Q1 b) : `reconciliation-bancaire.tex:264`, `docs/api-external.md:1681`, `:1720`.
- **Faux positifs, à laisser** : `kesh-api/src/errors.rs:9439` et `kesh-api/tests/textes_coherents.rs:6811` (« ouverte au Comptable » : un droit, non un état) ; `kesh-db/tests/lettering_documents.rs:1724` (nom de variable `ouverte`) ; `supplier_invoices.rs:190` (« rouverte »). Côté **client**, « ouverte » est juste (`reconciliation.rs:91`, `:288` d'après `verif-B.md` ; ne pas y toucher).

**Remède** : « ouverte » → « validée » (« validée ou payée », « factures fournisseur validées »), en gardant l'état d'API en code quand il aide : « validée (`open`) ». Au manuel : le nom de l'état tel que l'écran l'affiche (« \emph{Validée} »).

**Critère** : le grep ci-dessus, relancé après le patch, ne rend plus que les faux positifs listés (sonde positive : le même grep rend les 30 lignes sur `12fb3148e`). Une relecture des sites sur deux lignes : `grep -rnB1 -P "^\s*///.*\bouvertes?\b" crates --include=*.rs`, lignes précédentes lues.

**Preuve** : commentaires seuls, aucun test possible ; le grep est la garde, cité au Dev Agent Record avec son compte avant et après.

## § 2 — #1629 : `existing_transaction_ids` retirée, son test reporté

**Constat** : `bank_transactions.rs:187-212` ; sa doc (`:191-194`) dit qu'elle « reste publique parce qu'une branche d'epic non encore fusionnée l'appelle ». Relu sur les branches distantes (`git grep existing_transaction_ids origin/epic/* origin/integration/* origin/release/*`) : seules `origin/epic/49-types-de-lignes-facture` et `origin/epic/50-corrections` (têtes du 2026-11-25, antérieures à l'entrée de la 39-14 dans `main`) l'appellent, dans une version périmée de `provider_imports.rs` ; aucune branche vivante.

**Remède** : retirer la fonction (`:187-212`). **Ne pas retirer le test sans reporter sa couverture** : `existing_transaction_ids_returns_each_id_once_within_company_and_account` (`bank_transactions_repository.rs:396-516`) prouve trois choses que le test de `existing_transactions_by_ids` (`:325-394`) ne prouve pas — un autre compte de la **même** société exclu, une **autre société réelle** exclue (l'autre test emploie `company + 1`, fictive), et la non-permutation des arguments (assertion de montage `:470-484`). Le réécrire sur `existing_transactions_by_ids` (même décor, même montage) et le renommer. Le contrat diffère : `existing_transactions_by_ids` rend **une ligne par transaction**, un identifiant pouvant revenir (doc `bank_transactions.rs:149-150`, test `:325-328`) ; le test reporté compare donc l'**ensemble** des `transaction_id` rendus (`CARD-1` pour le compte visé, `CARD-3` pour l'autre compte, `CARD-4` pour l'autre société) et ne garde pas l'assertion « une fois », qui était le contrat de la fonction retirée.

**Critère** : `grep -rn "existing_transaction_ids\b" crates` vide ; `cargo build --workspace --all-targets` vert (aucun appelant oublié) ; le test reporté vert.

**Preuve** : mutation M1 — dans `existing_transactions_by_ids`, retirer `AND bank_account_id = ?` du filtre (ou permuter les deux liaisons) → le test reporté rougit (l'autre compte de la société, ou le montage, le voit). Restaurer, **toucher le fichier** (cargo garde sinon le binaire muté).

## § 3 — #1512 : une seule normalisation d'IBAN

**Constat** : voir le tableau. `bank_imports::normalize_iban` est aussi lue par `routes/bank_import_fingerprint.rs:59` (`use crate::routes::bank_imports::normalize_iban;`) et `:137` (empreinte d'import) — fichier **non déclaré**.

**Remède** :
- `bank_imports.rs:943-949` : remplacer la fonction par `pub(crate) use kesh_qrbill::validation::normalize_iban;` (réexport) : `bank_import_fingerprint.rs` reste intact, les appels `:983` et `:987` aussi.
- `reconciliation_rules.rs:194-206` : retirer `normalize_iban_canonical` et son commentaire (« réimplémenté inline pour éviter coupling `kesh-qrbill` », motif caduc : `kesh-api` dépend déjà de `kesh-qrbill`, `crates/kesh-api/Cargo.toml`, et `invoice_pdf_service.rs:33` l'importe), appeler `kesh_qrbill::validation::normalize_iban` aux lignes `:378` et `:519`.
- Commentaire de `kesh-reconciliation/src/rules.rs:22-27` à mettre à jour (Q3).
- Le remède de l'issue (`kesh_core::types::iban`) est faux : aucune `normalize_iban` n'y est publique ; la référence est celle de `kesh-qrbill`, déjà employée par `kesh-reconciliation` (Story 72-0).

**Angle mort écrit** (doc-comment du réexport, une phrase) : un IBAN de relevé CAMT portant un `ı` ou un `ſ` serait rapproché d'un IBAN ASCII ; aucune banque n'émet un tel IBAN, l'IBAN du compte est ASCII par construction.

**Critère** : `grep -rn "fn normalize_iban" crates/*/src` ne rend que `kesh-qrbill/src/validation.rs:33` (sonde positive : trois lignes, avec `normalize_iban_canonical`, sur `12fb3148e`) ; tests `bank_imports` et `reconciliation_rules` verts, inchangés.

**Preuve** : refactor sans effet sur une entrée valide : aucune mutation ne le distingue ; les tests existants sont la caractérisation (les nommer au Dev Agent Record, avec leur binaire). Pas de test « vrai par construction » à ajouter.

## § 4 — #1429 : le message « rapport vide » centré

**Constat** : `pdf.rs:841-856`, commentaire explicite `:846-848`. Les cinq rapports qui l'appellent : bilan groupé (`:1002`), compte de résultat groupé (`:1181`), balance groupée (`:1654`), journal (`:1866`), grand livre (`:2404`).

**Remède** : abscisse = `MARGIN_LEFT_MM + (largeur_utile − largeur_mm(&ctx.empty_message, FONT_SIZE_PT, false)) / 2`, bornée à `MARGIN_LEFT_MM` si le message dépasse la largeur utile (`PAGE_WIDTH_MM − MARGIN_LEFT_MM − MARGIN_RIGHT_MM`, déjà calculée ainsi à `:466`). La police est la police normale (`builder.font`, non grasse). Mesurer **la chaîne exacte** passée à `use_text` (`kesh-qrbill/src/largeurs.rs:508-512`). Retirer le commentaire `:846-848`.

**Hors champ, à laisser** : les rapports analytiques (`:2075-2085`, `:2215-2224`) posent leur message vide **à la marge gauche**, à la suite de l'en-tête : ni décalage arbitraire ni centrage annoncé, l'issue ne les vise pas.

**Critère et preuve** : un test (module de tests de `pdf.rs`, sur `pdf_poses`, `:3719-3750`, et `largeur_mm`) qui, pour chacun des cinq rapports rendus vides (`fixture_bs(true)` `:2661`, `fixture_is(true)` `:2706`, `fixture_tb(true)` `:2747`, `fixture_jr(true)` `:2780`, `ledger_with(1)` sans sections comme `:3521-3527` ; pour les rendus **groupés**, construire l'entrée vide sur le modèle des tests groupés existants), trouve la pose dont `text == ctx.empty_message` et vérifie `|x + largeur/2 − PAGE_WIDTH_MM/2| < 0.01`. Un second cas : un message plus long que la largeur utile → `x == MARGIN_LEFT_MM`. **Mutation M2** : rétablir `MARGIN_LEFT_MM + 30.0` → rouge. Attention : `pdf_poses` décode en Latin-1 ; le message par défaut (« Aucune écriture dans la période sélectionnée. », `:354`) porte des `é`, qu'il décode juste.

**Recette visuelle** : un PDF de bilan vide, avant et après, en capture (`kesh-gate-logs/e114/114-2/`), sur une base de démonstration.

## § 5 — #2068 : ni tiret initial ni tiret final

**Constat** : `util.rs:84-86` (`take(max)` puis `trim_end_matches('-')`). Appelants : `slugify` (`:39`) → `exports.rs:137`, `audit_log.rs:426`, `admin.rs:149`, `reports.rs:653`, `:853`, `:1202` ; `slugify_max` → `reports.rs:852`, `:1178`, `:1201`.

**Remède** : retirer le tiret initial **avant** la coupe (`collapsed.trim_start_matches('-')`, puis `take(max)`, puis `trim_end_matches('-')`), pour garder `max` caractères utiles. `reports.rs:1178-1180` préfixe lui-même un `-` à un suffixe slugifié (`format!("-{s}")`) : inchangé, et il ne doublera plus.

**Critère et preuve** : tests unitaires dans `util.rs` (`mod tests`, à la suite de `:323-376`) : `slugify("(SA) Exemple", "x") == "sa-exemple"` ; `slugify("--- Kesh", "x") == "kesh"` ; `slugify(&format!("({})", "a".repeat(25)), "x")` rend 20 `a` ; `slugify("---", "x") == "x"` (déjà couvert par `admin.rs:1147`, à garder vert). **Mutation M3** : revenir au seul `trim_end_matches` → les deux premiers rougissent. Relancer les tests de noms de fichier (`exports.rs:239`, `admin.rs:1118`, `exports_global_e2e.rs`, `admin_full_export_e2e.rs`, `jour_suisse_nuit_e2e.rs`).

**Manuel** (Q2) : `sauvegarde-et-restauration.tex:744`, remplacer la fin (« les tirets en fin de nom étant retirés ; un nom qui commence par un caractère changé en tiret laisse un tiret de plus … ») par « les tirets en début et en fin de nom étant retirés » ; `exports-de-souverainete.tex:141`, ajouter « sans tiret au début ni à la fin » ; le journal d'audit (`tracabilite-journal-d-audit.tex:130`) et le guide de l'API (`docs/api-external.md:877`, `:3027`, `:3079`) nomment `<société>` sans décrire ses bords : inchangés. Grep de la valeur : `grep -rn "installation--\|--sa-" docs website README.md crates frontend` vide après le patch (sonde positive : une ligne, `sauvegarde-et-restauration.tex:744`, sur `12fb3148e`).

## § 6 — #1043 : critères comparés, non des `AND` comptés

**Constat** : voir le tableau ; `SUPPLIER_SETTLEMENT_CLASSIFY_SQL` est à `reconciliation_cancel.rs:306-308`.

**Remède** (Q5) : une petite fonction de test `criteres_where(sql: &str) -> Vec<(String, String)>` qui normalise les blancs (`split_whitespace` puis `join(" ")`), prend le texte après `WHERE`, le découpe sur ` AND ` et rend, pour chaque critère, `(colonne, membre droit)` (`company_id`/`?`, `settlement_journal_entry_id`/`?`, `status`/`'paid'`). Le test vérifie que **chaque** critère du classement figure dans `other_side_predicate` sous `si2.<colonne>` avec son membre droit transposé (`?` → `bt.company_id` / `bt.matched_entry_id`, littéral → identique). Le `assert_eq!(… matches(" AND ").count(), 2, …)` disparaît : un critère ajouté au classement rougit parce qu'il n'est pas trouvé dans le prédicat. Réécrire la doc du test et `reconciliation_link.rs:791-798` à leur portée réelle (bras fournisseur par ce test, bras client par les tests HTTP).

**Critère et preuve** : deux tests de `criteres_where` lui-même : (a) le classement reformaté (sauts de ligne, doubles espaces) rend les mêmes critères — ce cas rougissait avec l'ancien compte si un saut de ligne précédait un `AND` ; (b) un classement augmenté d'un critère (`… AND x = ?`) n'est plus couvert par le prédicat → la comparaison échoue (sonde positive, sur une copie locale de la chaîne, jamais sur la constante). **Mutation M4** : retirer `AND si2.status = 'paid'` de `other_side_predicate` (`:810`) → rouge.

## § 7 — #1059 : le contrat de `WrongTypeDesignatedAccounts::new` fixé

**Remède** : un test dans `kesh-db/src/errors.rs` `mod tests` (`:3902`, sur le modèle du test de `NonPostableAccounts` qui suit `:3906-3913`) : entrées **désordonnées** portant (i) des numéros `"9"` et `"10"` (l'ordre lexicographique met `"10"` avant `"9"`), (ii) un même compte désigné pour deux réglages, donnés dans l'ordre inverse de `DesignatedSetting` (dont l'`Ord` dérivé, `:1270`, suit `Receivable < VatPayable < Payable < VatRecoverable`), (iii) un doublon exact `(identifiant, réglage)`, (iv) deux identifiants sous un même numéro. Attendu : l'ordre exact du doc-comment (`:1334-1340`, `:1345-1346`), le doublon retiré, le compte à deux réglages présent deux fois.

**Preuve** : **M5** `dedup_by` retiré → rouge (iii) ; **M6** `.then(a.setting.cmp(&b.setting))` retiré → rouge (ii) (le tri est stable : l'ordre d'entrée reste) ; **M7** tri numérique du numéro → rouge (i). Le constat de l'issue (« `dedup_by` mutant équivalent » parce que `check_written` pousse une entrée par rôle) reste vrai au niveau des appelants : le test fixe le contrat de la fonction, non celui de l'appelant — l'écrire dans la doc du test.

## § 8 — #1111 : un répertoire temporaire propre à chaque test

**Remède** : retirer `temp_dir(tag)` (`document_storage.rs:613-619`) ; chacun des six tests prend `let tmp = tempfile::tempdir().unwrap();` et travaille dans `tmp.path()` (ou un sous-chemin `tmp.path().join("docs")` quand le test veut un répertoire **absent** au départ : `store_document` le crée, `:385` et `:580` ; `read_rejects_traversal` et `store_rejects_*` n'ont besoin d'aucun fichier). Le même fichier emploie déjà `tempfile::tempdir()` (`:821`, `:850`, `:871`) ; `tempfile` est dépendance de `kesh-api` (`Cargo.toml:105`). Les `remove_dir_all` de fin (`:647`, `:656`) disparaissent (le `TempDir` nettoie à sa chute).

**Critère** : `grep -rn "kesh-doc-store-test" crates` vide. **Inventaire clos** des `env::temp_dir()` des tests (`grep -rn "env::temp_dir()" crates --include=*.rs`, 2026-12-24, 10 lignes) : après le patch, chaque site restant est unique par exécution — `admin_full_export_e2e.rs:615` (UUID), `invoice_frozen_pdf_e2e.rs:64`, `inbox_import_e2e.rs:60`, `journal_entry_documents_e2e.rs:68`, `company_ide_e2e.rs:129` (UUID), `kesh-payment/tests/pain001_xsd.rs:36` (PID + compteur) ; `admin_full_export_e2e.rs:1326` est une comparaison, `configuration_transmise.rs:72`, `:1562` des commentaires. Les chaînes `/tmp/kesh-documents-test` et `/tmp/kesh-inbox-test` de `config.rs` ne créent rien (hors sujet, comme l'issue le dit).

**Preuve** : la course n'est pas reproductible de façon déterministe ; la garde est le grep et l'inventaire ci-dessus, non un test. Les six tests verts.

## § 9 — #1133 : deux formes écrites en angle mort

**Remède** (variante simple, décision du kickoff ; règle des cas rares : un faux vert de garde, sans effet sur les comptes) : compléter l'angle mort 8 (`audit_acteur_garde.rs:118-135`) d'une phrase : un appel `self::<nom>(` dans le fichier de définition (écarté par le filtre `ends_with(':')`) et un pointeur de fonction **nu** après un import à accolades (`post(unlock_company_books)`, sans parenthèse d'appel) échappent au compte des références ; aucun cas au code.

**Étape 0** : vérifier « aucun cas au code » avant d'écrire la phrase : pour chaque dernier segment des chemins de `REFERENCES` (`:328` et suivantes), `grep -rnP "self::<nom>\s*\("` et `grep -rnP "[(,]\s*<nom>\s*[),]"` sur `crates/kesh-api/src` ; un cas trouvé fait passer l'issue au remède codé (compter la forme), ou hors lot si le patch dépasse le fichier.

**Critère** : `grep -nF "self::" crates/kesh-api/tests/audit_acteur_garde.rs` montre la nouvelle phrase dans l'angle mort 8 ; garde verte (`cargo nextest run -E 'binary(audit_acteur_garde)'`). Pas de test : doc-comment.

## § 10 — #1580 (conditionnelle) : la sonde partagée

**Condition, vérifiée à l'étape 0** : Q4 (liste acceptée par l'agent du contributeur, par l'orchestrateur). Sans réponse, la story se clôt sans #1580, qui reste ouverte et se dit à la clôture.

**Sites** (`grep -rln "FROM information_schema.PROCESSLIST" crates`, 2026-12-24 : 8 fichiers, dont l'assistant lui-même et deux mesures hors champ, `mcp_transport_e2e.rs:1812` et `kesh-db/tests/pool_lecture_seule.rs:188`, que l'issue écarte) :

| Fichier | Copie | Motifs | Écart avec l'assistant |
|---|---|---|---|
| `kesh-api/tests/credit_card_e2e.rs:790` | `attendre_requete_en_cours`, panique à 10 s | `RELECTURE_DU_TYPE` = `"%account_type, active FROM accounts%LOCK IN SHARE MODE%"` (`:809`) | un `LIKE` complet → découper en `["account_type, active FROM accounts", "LOCK IN SHARE MODE"]` : l'**ordre** des deux morceaux n'est plus imposé |
| `kesh-db/tests/credit_card_repository.rs:153` | idem | `"%FROM accounts WHERE id = ? FOR UPDATE%"` (`:380`) | un seul motif : aucun |
| `kesh-api/tests/inbox_import_e2e.rs:1467` | `attendre_requete_bloquee`, **30 s**, motif **préfixe** `"{debut}%"` | `"UPDATE imported_supplier_invoices"` (`:1610`), `"INSERT INTO imported_supplier_invoices"` (`:1672`) | l'assistant cherche « contient » (non « commence par ») et attend **10 s** |
| `kesh-api/tests/reconciliation_compte_prestataire_e2e.rs:1135` | `requete_vue_en_attente`, rend `false` à 10 s | `REJUGEMENT` = `"%SELECT provider FROM bank_accounts%LOCK IN SHARE MODE%"` | rend `bool` (la transaction tenue est validée même si rien n'est vu, puis `assert!(vue, "… {s} {b}")` affiche le statut) ; l'assistant panique → passer `interrompre = || requete.is_finished()` pour rendre `false` quand la requête a fini sans attendre |
| `kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs:771` | idem | `"%GET_LOCK%"` (`:818`) | idem |

**Remède** : chaque copie remplacée par `kesh_db::test_fixtures::attendre_une_requete_en_cours(pool, &[…], interrompre)` (déjà employé par une quarantaine de fichiers de tests), les écarts ci-dessus écrits en une ligne au site. L'ordre perdu (credit_card_e2e, prestataire) : écrire au site pourquoi il ne sert pas (les deux morceaux ne peuvent venir que de la même requête), ou garder le motif `LIKE` d'un seul tenant s'il le faut — l'assistant accepte un motif unique contenant `%` (il l'enrobe de `%…%`). Les 10 s au lieu de 30 s d'`inbox_import_e2e` : à accepter seulement si le test n'a jamais eu besoin de plus (lire son histoire : `git log -L1467,1490:crates/kesh-api/tests/inbox_import_e2e.rs`) ; sinon le site garde sa copie, raison écrite.

**Critère** : `grep -rln "FROM information_schema.PROCESSLIST" crates` ne rend plus que `test_fixtures.rs`, les deux mesures et les copies justifiées. **Preuve** : pour chaque fichier migré, une sonde positive jouée une fois (motif qui ne correspond à rien → l'assistant panique, ou rend `false` sous `interrompre`) : la migration n'a pas rendu l'attente muette. Les binaires des cinq fichiers verts (avec base).

## Critères d'acceptation

1. **AC1 (#867)** : le grep de § 1 ne rend plus que les faux positifs listés ; les sites retenus par Q1 corrigés ; compte avant/après cité.
2. **AC2 (#1629)** : la fonction n'existe plus ; le test reporté sur `existing_transactions_by_ids` garde les trois exclusions et rougit sous M1.
3. **AC3 (#1512)** : une seule `fn normalize_iban` dans `crates/*/src` ; `bank_import_fingerprint.rs` intact ; tests existants verts ; l'angle mort écrit.
4. **AC4 (#1429)** : le message vide des cinq rapports est centré à 0,01 mm près, borné à la marge ; rouge sous M2 ; capture avant/après.
5. **AC5 (#2068)** : les quatre cas de § 5 verts, rouges sous M3 ; le manuel dit la règle (Q2) ; grep de la valeur vide.
6. **AC6 (#1043)** : comparaison par critères normalisés ; les deux tests de `criteres_where` verts ; rouge sous M4 ; docs à leur portée réelle.
7. **AC7 (#1059)** : le test du contrat vert, rouge sous M5, M6 et M7.
8. **AC8 (#1111)** : `kesh-doc-store-test` absent ; inventaire de § 8 vérifié au patch.
9. **AC9 (#1133)** : étape 0 consignée ; l'angle mort 8 nomme les deux formes.
10. **AC10 (#1580, conditionnelle)** : condition consignée ; fichiers acceptés migrés ou refus écrits ; sonde positive par fichier migré.

**Mutations** (aucune ne reste dans le code ; après chaque restauration par `cp`/`mv`, `touch` du fichier) : M1 (§ 2), M2 (§ 4), M3 (§ 5), M4 (§ 6), M5 à M7 (§ 7). Aucune n'a encore été vue rouge.

## Tâches (tests d'abord)

1. [ ] **Étape 0** : #1580 — réponse de l'agent du contributeur (Q4), consignée ; #1133 — grep « aucun cas au code » (§ 9) ; réponses de Guy à Q1, Q2, Q3, Q5 lues dans la fiche (sans réponse : la recommandation s'applique, sauf Q4 qui exige la réponse).
2. [ ] #1059 : test du contrat (rouge sous M5-M7), § 7. Commit.
3. [ ] #1043 : `criteres_where` et ses deux tests, comparaison, docs, § 6. Commit.
4. [ ] #1111 : `tempfile::tempdir()` dans les six tests, § 8. Commit.
5. [ ] #2068 : tests rouges puis `trim_start_matches` avant la coupe, § 5 ; manuel (Q2). Commit.
6. [ ] #1429 : test de position rouge puis centrage, § 4 ; capture. Commit.
7. [ ] #1629 : test reporté (rouge sous M1), fonction retirée, § 2. Commit (repository `kesh-db` touché : gate complet avant la passe suivante, exception `kesh-db` du CLAUDE.md).
8. [ ] #1512 : réexport, retrait de `normalize_iban_canonical`, commentaire de `kesh-reconciliation`, angle mort, § 3. Commit.
9. [ ] #867 : commentaires, puis manuel (Q1), § 1 ; grep avant/après. Commit.
10. [ ] #1133 : phrase de l'angle mort 8, § 9. Commit.
11. [ ] #1580 (si la condition tient) : migrations et sondes positives, § 10. Commit.
12. [ ] **Manuel** : toute règle visible touchée écrite au manuel FR — #2068 (§ 5 : `sauvegarde-et-restauration.tex:744`, `exports-de-souverainete.tex:141`), #867 (`reconciliation-bancaire.tex:264`) ; les manuels DE, IT, EN existent (`docs/manual/{de,en,it}`) mais leurs traductions « viendront plus tard » (CLAUDE.md, 4-ter) : vérifier par `grep -rn "installation--\|ouvertes et hors" docs/manual/{de,en,it}` qu'aucune jumelle ne porte la phrase ; si une jumelle la porte, la corriger aussi. Aucun texte d'interface ne change : **aucun catalogue i18n touché**. Aucun numéro d'epic dans un document pour l'utilisateur (ni « Epic N » ni « Epic~N ») : `grep -rnE "Epic[ ~][0-9]" ` sur les fichiers de manuel touchés, vide.
13. [ ] **Grep du symptôme** pour chaque correction, valeur et non formulation, sur tout le dépôt (code, fiches, doc-comments, tests, i18n des quatre locales, replis Svelte, manuels, `website/`, `README.md`) : `ouverte`/`ouvertes` côté fournisseur (§ 1, `grep -P`), `normalize_iban_canonical` et `#1512` (§ 3), `MARGIN_LEFT_MM + 30` (§ 4), `--sa-`/`installation--` (§ 5), `matches(" AND ")` (§ 6), `kesh-doc-store-test` (§ 8), `existing_transaction_ids` (§ 2), `FROM information_schema.PROCESSLIST` (§ 10). Chaque grep cité au Dev Agent Record avec son compte.
14. [ ] **Notes de version** : section ci-dessous, relue au code final.
15. [ ] **Gates** (§ *Gates*), puis Dev Agent Record (n'affirmer que ce qui a tourné), puis revue de code.

## Gates

- **Rust ciblé entre deux passes** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(kesh_db) | binary(bank_transactions_repository) | binary(kesh_api) | binary(audit_acteur_garde) | binary(kesh_report)'` (et les binaires de § 10 si #1580 tient). Les noms de binaires de lib sont à vérifier par `cargo nextest list` (le binaire de lib de `kesh-api` porte le nom du crate).
- **Rust complet** obligatoire au push, à la clôture, et **dès le patch de #1629** (repository `kesh-db`, exception du CLAUDE.md § *Pendant une boucle de revue*) : base remise à zéro d'abord (CLAUDE.md § *Base de gate* ; en travail parallèle, sur sa base `kesh_<clé>`, sans redémarrer le conteneur), via `scripts/mem-guard.sh` et le verrou `flock` de `kesh-gate-logs/.gate.lock`.
- **`textes_coherents`** : le manuel change (Q1, Q2) — `cargo nextest run -E 'binary(textes_coherents)'`, que le gate ciblé ne lance pas.
- **Front** : aucun fichier du frontend ne change ; `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` se lancent quand même avant le push (la CI les joue ; CLAUDE.md § *Test Locally First*).
- **E2E complet** au dernier commit de code (fichier d'epic, tableau des gates de la 114-2), montage de `docs/testing.md` § *Prérequis Playwright local* ; « vert » au sens du CLAUDE.md (échecs attendus seulement, jugés fichier par fichier).
- **Recette visuelle** : aucun contrôle d'écran ne change ; le PDF de bilan vide (#1429) se capture avant/après (`kesh-gate-logs/e114/114-2/`), sur une base de démonstration.

## Fichiers touchés

Déclarés au fichier d'epic pour la 114-2 : `routes/{reconciliation,supplier_invoices,bank_imports,reconciliation_rules}.rs`, `kesh-api/src/{util,document_storage}.rs`, `kesh-db/src/repositories/{bank_transactions,reconciliation_link}.rs`, `kesh-db/src/errors.rs` (`mod tests` seulement), `kesh-report/src/pdf.rs`, `kesh-api/tests/audit_acteur_garde.rs`, les tests de course (c), et les commentaires de tests de #867 (`kesh-api/tests/*`, `kesh-db/tests/*`, liste de § 1) ; `kesh-db/tests/bank_transactions_repository.rs` (test de #1629, déclaré avec la fonction au tri, `verif-B.md`).

**Hors de la liste déclarée, soumis à Q1, Q2, Q3** : `kesh-db/src/repositories/{reconciliation,supplier_invoices}.rs`, `kesh-reconciliation/src/{matching,rules}.rs` (commentaires seuls) ; `docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,exports-de-souverainete}.tex` ; `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` (ligne 744, fichier de la 114-1 et de la 113-3). Sans accord, la story s'en tient à la liste déclarée et l'écrit à la clôture (les issues concernées restent alors partiellement traitées : ne pas les fermer).

**Partagés avec les autres stories de l'epic** : les catalogues i18n et le compteur `sitesTotal` d'`i18n-keys.test.ts` sont partagés par les six stories, rédigées en parallèle. **La 114-2 n'y touche pas** (aucun texte d'interface ne change). Si le développement en venait à toucher un catalogue, la story garde son bloc et le compteur se recompte depuis la source à la fusion.

**Recoupements hors epic** (fichier d'epic) : `kesh-db/src/errors.rs` (Epics 70 et 80 : la 114-2 n'écrit que dans `mod tests`) ; `audit_acteur_garde.rs` (Epic 70 : la 114-2 n'écrit qu'un doc-comment de l'en-tête). À la fusion, garder les deux côtés.

## Dev Notes

- **Ce qui doit rester intact** : l'empreinte d'import (`bank_import_fingerprint.rs:137` lit la normalisation par le réexport, résultat identique sur un IBAN de compte, ASCII par construction) ; le contrat de `existing_transactions_by_ids` et son appelant `provider_imports.rs:678` ; les noms de fichier exportés pour tout nom de société qui ne commence pas par un signe ; le comportement de `the_settlement_exclusion_matches_the_classification` sur le code actuel (vert) ; les quatre garde-fous d'`attendre_une_requete_en_cours` (motifs, base courante, `interrompre`, 10 s).
- **`grep -E` et `\b` sous `fr_FR.UTF-8`** : constaté aujourd'hui, `grep -E "fournisseurs?\b.{0,40}\bouvertes?\b"` rate « fournisseur ouverte » (code 1 sur une chaîne d'essai) ; `grep -P` le trouve. Tout grep de garde de cette fiche se lance en `-P` ou en `-F`.
- **Mutation restaurée, binaire périmé** : après `cp`/`mv` d'une mutation, `touch` du fichier.
- **Commits** : un par étape (tâches 2 à 11), `refs #N`, **aucun mot-clé de fermeture** dans un message de commit (contrôle : `git log origin/epic/114-nettoyage..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'` vide). Push de la seule branche `story/114-2-rust-dette-et-tests` à chaque étape.
- **Ni CHANGELOG ni PDF** dans la story (fichier d'epic) : seule la section *Notes de version* ci-dessous.

### Références

- Fichier d'epic : `_bmad-output/planning-artifacts/epic-114-nettoyage.md` (§ 114-2, tableau des fichiers, recoupements).
- Notes de tri : `kesh-gate-logs/e114/verif-B.md` (#867, #1629, #1512, #1429, #2068), `verif-C.md` (#1043, #1059, #1111, #1133, #1580).
- Modèle de forme : `_bmad-output/implementation-artifacts/112-3-tests-rust.md`.
- CLAUDE.md : § *Review Iteration Rule* (cas rares, grep du symptôme, inventaire des sites non résolus), § *Test Locally First*, § *Qualité du code* (manuel, promesse fausse).

## Notes de version

*Pour le CHANGELOG de la v0.29.1, sans nom d'epic.*

- **Corrigé** — Le nom d'un fichier exporté (export global, journal d'audit, rapports, sauvegarde complète) ne commence plus par un tiret de trop quand le nom de la société commence par un signe : « (SA) Exemple » donne `sa-exemple`, non `-sa-exemple` (#2068).
- **Corrigé** — Dans les PDF du bilan, du compte de résultat, de la balance, du journal et du grand livre, le message d'un rapport vide est centré sur la page (#1429).
- *(Interne, sans effet visible : commentaires du code, fonction inutilisée retirée, normalisation d'IBAN unique, tests plus précis — #867, #1629, #1512, #1043, #1059, #1111, #1133, #1580.)*

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-24 — Fiche rédigée (Opus 5.5, `bmad-create-story`, sans interaction) : 10 issues retenues (9 fermes, 1 conditionnelle), 0 sortie ; cinq questions au Project Lead (Q1 à Q5) ; un relevé hors lot (libellé en dur du PDF du journal) à tracer par l'orchestrateur.
