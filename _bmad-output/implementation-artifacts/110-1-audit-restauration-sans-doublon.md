# Story 110-1 : la restauration ne réinsère pas une entrée du journal d'audit déjà présente

Status: drafted

Epic 110 (corrections de la v0.27.1, **sans migration**) ; reprend la 101-5 ; issue **#1964** (P2, piste de contrôle trompeuse) ; refs #376. Branche : `story/110-1-audit-restauration-sans-doublon`, partie de `epic/110-corrections-0271`. Fiche rédigée le 2026-12-19 (Sonnet 5.5).

## Contexte

Restaurer un `.keshbackup` sur l'installation d'où il vient fait paraître deux fois, à l'écran et dans l'export, toutes les entrées de `audit_log` antérieures à la sauvegarde ; chaque restauration en ajoute une copie. Aucun effet sur les comptes, aucune entrée perdue : le journal devient trompeur. Une restauration sur la même installation est le **cas d'usage normal** d'un retour arrière (kickoff Epic 101, Q4), pas un cas rare.

**Décision de Guy du 2026-12-10 (Q4 de l'Epic 101), reprise sans la rediscuter** : « se corrige dans le code — une entrée du journal d'audit strictement identique n'est pas réinsérée à la restauration » (`epic-101-corrections-0270.md`, § Décisions du Project Lead). La règle de la #376 reste : un import n'efface jamais une entrée, et une entrée réellement distincte est toujours gardée.

## Preuve au code (worktree, 2026-12-19)

- `crates/kesh-db/src/backup.rs:1017` : `audit_log` est exclue du `DELETE` (fusion voulue depuis la 25-1a, #376, contre le blanchiment).
- `backup.rs:1062-1085` : `skip_id = table == "audit_log"` ; la colonne `id` est écartée des colonnes et des valeurs, et chaque ligne de l'archive est insérée par `INSERT` sans test d'existence. Aucune contrainte d'unicité ne retient le doublon (`audit_log` : clé primaire `id`, index non uniques `idx_audit_log_entity (entity_type, entity_id)` et `idx_audit_log_company_date`, migrations `20260413000001`, `20260915000001`). Même en base, rien n'empêche deux lignes identiques.
- `backup.rs:518-551` (`decode_cell`) : forme exportée de chaque cellule (entiers `i64`, `DATETIME(3)` en `%Y-%m-%dT%H:%M:%S%.f`, JSON/varchar en chaîne, NULL). Colonnes de la table : `id, user_id, action, entity_type, entity_id, details_json, actor_type, actor_api_key_id, actor_label, company_id, created_at` (`entities/audit_log.rs:101-136`).
- `crates/kesh-api/src/routes/admin.rs:520-535` : l'import compare `rows_restored` à `parsed.total_rows - onboarding_rows` et **annule tout** en cas d'écart. **Piège** : ne pas insérer une ligne sans la compter ferait échouer chaque restauration sur la même installation (« incohérence restore »).
- Doc de la limite : `docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex:29-30` (« paraissent deux fois ») ; chapitre `administration/securite.tex:163` (`sec:supports-modifiables`) et `sauvegarde-et-restauration.tex:821` y renvoient pour le journal ; en-tête de `crates/kesh-db/src/repositories/audit_log.rs:8-15` (chemin d'effacement n° 1).
- Test existant : `backup.rs:1718` `restore_merges_audit_log_and_keeps_actor_names` (entrée locale d'`id` 100, entrée d'archive d'autre contenu, même `id`) ; `admin_full_import_e2e.rs:2430-2530` (C7 : archive antérieure à la 25-1a, **privée de `actor_label`**) ; `crates/kesh-api/src/pre_upgrade_backup/tests.rs:545` (aller-retour via `restore_tables_in_tx_avec_inventaire`).

### Inventaire clos des chemins qui insèrent au journal pendant une restauration

1. **`restore_body`** (`backup.rs:1062-1085`) : le seul qui insère des lignes **de l'archive**. C'est lui qu'on corrige. Les appelants : `restore_tables_in_tx` → `admin.rs:520` (production) ; `restore_tables_in_tx_avec_inventaire` (`pre_upgrade_backup/tests.rs:545`, test) ; la restauration par le crochet d'`admin_full_import_e2e`.
2. Après le restore, dans la même transaction, des entrées **neuves** (datées de l'instant, jamais présentes dans l'archive) : `repair_installation_in_tx` (`repositories/companies.rs:790`), `books.restored` (`admin.rs:676`), `account.freeze_restored` (`admin.rs:722`), `admin.full_import` (`admin.rs:791`). Aucune n'est concernée ; elles se retrouvent dans la **sauvegarde suivante**, et la restauration de celle-ci sur la même installation les rencontrera identiques : c'est le second cas du test.
3. Sans insertion de ligne d'archive : le rejeu `post_restore` n'agit sur `audit_log` que par `UPDATE` (sentinelle `actor_label`, `post_restore.rs:327-344`) ; la sauvegarde pré-import est « sans audit » (`admin.rs:453`) ; `truncate_all` (`_test/reset`) vide la table, hors production.

Aucun autre site n'écrit des lignes d'`audit_log` issues d'une archive : `grep -n "audit_log" crates/kesh-db/src/backup.rs` et `grep -rn "restore_tables_in_tx" crates` à rejouer à la fin de la story (propagation).

## Décision technique

**Sans migration, sans index.** Deux entrées sont « identiques » quand **les dix colonnes hors `id`** sont égales : `user_id, action, entity_type, entity_id, details_json, actor_type, actor_api_key_id, actor_label, company_id, created_at`. L'`id` est exclu (l'espace d'identifiants d'une archive et celui de l'installation ne sont pas comparables ; le code l'écarte déjà). Aucune colonne n'est « tolérée » : `created_at` (à la milliseconde) et `details_json` comptent, de sorte que deux gestes réellement distincts ne se confondent jamais.

Mise en œuvre, dans `restore_body`, pour la seule table `audit_log` :

1. **Avant** la boucle d'insertion, lire une fois les entrées déjà présentes (les dix colonnes, via `decode_cell` avec leurs types fixes : `bigint`, `varchar`, `longtext`, `datetime`) et en tirer un multiensemble `HashMap<clé, nombre>`, la clé étant la sérialisation JSON du vecteur de valeurs. L'archive vient du même exporteur : les deux côtés ont la même forme (c'est ici voulu, l'identité est celle de l'export). **Recommandé contre un `SELECT COUNT(*)` par ligne** : celui-ci coûte O(N·M) sur les entrées à `entity_id = 0` (rapports, exports) que l'index `(entity_type, entity_id)` ne départage pas, et l'égalité SQL passerait par la collation `utf8mb4_unicode_ci` (insensible à la casse, aux accents et aux espaces de fin : `Alice` = `alice`), qui fusionnerait des entrées distinctes et perdrait une trace. Si le développeur préfère le SQL, la comparaison est `BINARY … <=> BINARY ?` colonne à colonne (égalité nulle sûre), et le test de casse ci-dessous la couvre.
2. **Multiensemble, pas ensemble** : pour chaque ligne de l'archive, si sa clé figure dans le multiensemble avec un compteur > 0, décrémenter et **ne pas insérer** ; sinon insérer. Deux entrées identiques dans l'archive face à une locale donnent donc deux au total (une absorbée, une insérée), jamais une : deux gestes de même instant à la milliseconde ne se perdent pas.
3. **Archive à colonnes manquantes** (archive antérieure à une migration : `actor_label`, `company_id`, `actor_type`… : cas C7 de l'E2E) : si l'une des dix colonnes manque, **aucune dédoublonnage**, toutes les lignes s'insèrent comme aujourd'hui (une colonne absente prend sa valeur par défaut, donc la ligne ne peut pas être « strictement identique »). Angle mort assumé, à écrire au manuel en une phrase : une archive ancienne restaurée sur la même installation peut encore faire paraître ses anciennes entrées deux fois.
4. **Le décompte** : les lignes déjà présentes comptent comme restaurées (`rows_restored` = lignes de l'archive insérées **ou** reconnues déjà présentes), pour que la garde d'`admin.rs:529` reste vraie sans changer la signature `(usize, usize)` ni ses appelants. Le doc-comment de `restore_tables_in_tx` le dit. (Ne pas ajouter de compteur « ignorées » au détail de `admin.full_import` : hors périmètre.)

Rien d'autre ne change : l'exclusion du `DELETE`, l'écartement de l'`id`, `TABLES_TO_TRUNCATE`.

**Contrat de l'API et sauvegarde** : aucun changement de format `.keshbackup`, d'endpoint ni de manifeste ; pas de `b`. **Coordination (Epics 85 à 87 de Beat, non publiés)** : ils ajoutent des tables à `TABLES_TO_TRUNCATE` ; cette story touche la boucle d'insertion de `restore_body` et le bloc `audit_log`, pas la liste des tables : le second arrivé (Beat) résout dans sa branche. L'Epic 70 (`backup.rs`, liste des tables) idem. Pas de nouvelle table, donc pas d'entrée à `EXEMPT_MIGRATIONS`.

## Critères d'acceptation

1. **AC1** — Restaurer sur l'installation d'où vient l'archive (état identique) ne change **ni le nombre ni le contenu** des entrées de `audit_log` hors celles que la restauration écrit elle-même ; l'import réussit (aucune « incohérence restore »).
2. **AC2** — Une entrée de l'archive qui diffère d'une locale par **une seule** des dix colonnes (y compris la casse ou un espace de fin dans `actor_label`/`action`, ou une milliseconde de `created_at`) est **insérée**.
3. **AC3** — Multiensemble : archive à deux copies identiques et une locale → deux au total ; archive à deux copies et aucune locale → deux.
4. **AC4** — Après un cycle exporter → restaurer → exporter → restaurer sur la même installation, le journal n'a gagné que les entrées de chaque restauration (une `admin.full_import` par restauration, plus `books.restored` etc. le cas échéant), sans copie des anciennes.
5. **AC5** — Archive privée d'une des dix colonnes (C7) : toutes les lignes sont insérées, comme avant ; le test C7 reste vert.
6. **AC6** — La règle de la #376 tient : une entrée locale n'est jamais supprimée ni modifiée ; une entrée d'archive d'une autre installation (autre contenu) est fusionnée, `id` en collision ou non (`restore_merges_audit_log_and_keeps_actor_names` vert, inchangé).
7. **AC7** — Le manuel dit la règle (voir Manuel) ; aucun autre texte du dépôt ne promet l'inverse (`grep` de « deux fois » et « paraissent » sur `docs/`, `website/`, `README.md`, i18n des quatre locales).

## Tâches

- [ ] **T1 — Tests rouges d'abord** (`crates/kesh-db/src/backup.rs`, module de tests, `#[sqlx::test(migrations = "./test-schema")]`, sur le modèle de `restore_merges_audit_log_and_keeps_actor_names`) ; ils échouent sur `main` de l'epic :
  - `restore_ne_reinsere_pas_une_entree_identique` : entrée locale complète (dix colonnes, `details_json` non nul, `created_at` à la milliseconde, `company_id`, `actor_api_key_id` non nuls), archive qui la porte à l'identique avec un autre `id` → une seule ligne (AC1) ;
  - `restore_garde_une_entree_qui_differe_d_une_colonne` : une variante par colonne (dix cas, boucle), dont `actor_label = 'Alice'` contre `'alice'`, `'x '` contre `'x'`, `created_at` à `.001` d'écart, `details_json` à clé réordonnée, `NULL` contre valeur → chaque cas donne deux lignes (AC2) ;
  - `restore_multiensemble_des_entrees_identiques` : (2 archive, 1 locale) → 2 ; (2, 0) → 2 ; (1, 2) → 2, rien supprimé (AC3, AC6) ;
  - `restore_archive_sans_colonne_ne_dedoublonne_pas` : archive privée d'`actor_label` face à une locale par ailleurs identique → deux lignes (AC5) ;
  - `restore_rows_restored_compte_les_lignes_reconnues` : le décompte rendu égale le nombre de lignes de l'archive (la garde d'`admin.rs`) ;
  - E2E Rust `crates/kesh-api/tests/admin_full_import_e2e.rs` : `import_sur_la_meme_installation_ne_double_pas_le_journal` — exporter, importer sur la même base (chemin HTTP), compter `audit_log` avant/après (écart = entrées neuves de la restauration seulement), recommencer (AC1, AC4).
- [ ] **T2 — Correctif** dans `restore_body` (`backup.rs`) : lecture du multiensemble, saut des lignes reconnues, décompte (voir Décision technique) ; doc-comments de `restore_body` et de `restore_tables_in_tx` réécrits (la phrase sur la fusion dit désormais « fusionnée, sans réinsérer une entrée identique »).
- [ ] **T3 — Mutations nommées**, chacune jouée, vue rouge, restaurée, `touch` du fichier (cargo garde le binaire muté) :
  - **M1** retirer le saut (insérer toujours) → AC1/AC4 rouges ;
  - **M2** ignorer `created_at` dans la clé → AC2 (variante milliseconde) rouge ;
  - **M3** comparer en minuscules/sans espaces de fin (ou `COUNT` SQL sans `BINARY`) → AC2 (casse) rouge ;
  - **M4** ensemble au lieu de multiensemble (ne pas décrémenter) → AC3 rouge ;
  - **M5** ne pas compter les lignes reconnues dans `rows_restored` → l'E2E et le test de décompte rouges (« incohérence restore ») ;
  - **M6** dédoublonner même quand une colonne manque → AC5 rouge.
- [ ] **T4 — Propagation** : greper `restore_tables_in_tx`, `rows_restored`, `audit_log` dans `crates/` et les doc-comments qui affirment la fusion sans réserve (`repositories/audit_log.rs:8-15`, `entities/audit_log.rs`, commentaire `backup.rs:1000-1010`) ; les mettre d'accord.
- [ ] **T5 — Manuel** (règle visible, AC7) :
  - `utilisateur/tracabilite-journal-d-audit.tex:29-30` : réécrire les deux puces : l'import ajoute les entrées de la sauvegarde aux vôtres, **sauf celles qui y figurent déjà à l'identique** (mêmes valeurs partout, hors le numéro) ; restaurer sur la même installation ne les double donc plus ; deux entrées distinguées ne serait-ce que par la milliseconde se gardent toutes les deux ; **une sauvegarde faite avant l'ajout d'une information du journal (cas d'une très ancienne sauvegarde) ne peut pas être reconnue et ajoute ses entrées** (angle mort, une phrase). Garder le marqueur `% R004` ;
  - `administration/sauvegarde-et-restauration.tex` (§ Importer, l.821 et suivantes) : une phrase renvoyant à la règle (une seule fois au manuel, ailleurs on renvoie) ; vérifier `securite.tex:163` (`sec:supports-modifiables`) : ce qu'il dit du journal à l'import reste vrai (sinon l'aligner) ;
  - passe sur les PDF **aplatis avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour trouver toute autre phrase sur le doublon ; les PDF ne se commitent pas dans l'epic (régénérés à la release) ;
  - le manuel dit aussi, une fois, ce que la restauration écrit au journal (`admin.full_import`, `books.restored`) : ces entrées sont neuves à chaque restauration, et c'est voulu.
- [ ] **T6 — Contrôles** : `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ; gate ciblé `cargo nextest run -E 'binary(<kesh-db lib>) | binary(admin_full_import_e2e)'` entre deux passes ; **gate complet** avant tout push, avant `done` et au dernier commit de la boucle (**exception `kesh-db`** : `backup.rs` touché, gate complet même en cours de boucle) ; base remise à zéro avant (`docker compose` depuis le dépôt principal, jamais un worktree ; l'agent ne redémarre pas le conteneur, il travaille sur sa base `kesh_<clé>`). **E2E Playwright complet** à la clôture (aucun écran ne change, mais l'E2E de restauration `admin-restore*.spec.ts` doit rester vert) ; recette visuelle sans objet (aucun contrôle visible neuf). Ne pas écrire dans `~/kesh/` ni sur la base du NAS : le test de cycle se joue sur base jetable.
- [ ] **T7 — Revue** : boucle de `bmad-code-review` selon la Review Iteration Rule ; le prompt de chaque passe **nomme le manuel** (PDF aplati) et exige les axes exercés/non exercés.

## Dev Notes

- Module touché en production : `kesh-db` seul (plus le texte du manuel). Pas de règle de splitting en jeu.
- Le test d'aller-retour de bout en bout doit passer par `export_installation` (même exporteur que la production) : un test qui fabrique l'archive à la main ne prouve pas que la forme exportée (`DATETIME` `%.f`, JSON en chaîne) rejoint celle lue en base. Une assertion dont les deux côtés sortent du même extracteur est vraie par construction : l'E2E de T1 compare donc aussi le **nombre de lignes** lu par un `SELECT COUNT(*)` indépendant.
- `created_at` : `DATETIME(3)` ; l'export omet les zéros de fin (`%.f`) ; le multiensemble compare des chaînes issues de la même fonction, donc stables.
- Ce que cette story ne fait pas : pas d'index unique sur `audit_log` (migration, et deux gestes distincts peuvent légitimement coïncider à la milliseconde) ; pas de déduplication des entrées déjà doublées par des restaurations passées (rien ne les distingue, on n'efface jamais une entrée : à écrire au manuel, une phrase) ; pas de compteur « entrées ignorées » dans le détail d'`admin.full_import`.

## Notes de version (v0.27.1)

- **Journal d'audit** : restaurer une sauvegarde sur la même installation ne double plus les anciennes entrées du journal ; les entrées distinctes sont toutes gardées, et celles déjà doublées par une restauration antérieure restent (Kesh n'efface jamais une entrée). Aucune migration ; pas de sauvegarde spéciale demandée.

## Questions pour Guy

Aucune qui retienne la story. Une à confirmer, non bloquante (recommandation : accepter) : **les copies déjà créées par des restaurations passées** restent dans le journal, puisque rien ne les distingue de gestes répétés et qu'un import n'efface jamais une entrée (règle de la #376) ; on le dit au manuel en une phrase. Pas d'outil de nettoyage.

## Change Log

- 2026-12-19 — Fiche rédigée (Sonnet 5.5) depuis le code du worktree ; décision de Guy du 2026-12-10 appliquée telle quelle. Constat dont dépend la conception : la garde `rows_restored` d'`admin.rs:529` annulerait toute restauration si les lignes reconnues n'étaient pas comptées ; l'égalité SQL passerait par la collation `utf8mb4_unicode_ci` (casse insensible).
