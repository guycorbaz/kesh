# Story 112-3 : tests Rust — fixtures, horloge décalée, tests intermittents (lot sans risque)

Status: done

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, code lu dans `kesh-rel0280` (tête `ad81a4500`, branche de la 0.28.0), fichier d'epic `_bmad-output/planning-artifacts/epic-112-nettoyage.md`. Branche de développement : `story/112-3-tests-rust`, partie de `main` après l'entrée de la 0.28.0. Les quinze issues et leurs commentaires ont été relus (quatorze après la sortie de #1257, dont #989, déjà sortie : voir *Sorties du lot*) (`gh api`, lecture seule) ; chaque prémisse a été cherchée au code. **Rien n'a été compilé ni exécuté** : aucune mutation ci-dessous n'a encore été vue rouge, et aucun test intermittent n'a été rejoué. Lot **sans risque** : tests, doc-comments, `docs/testing.md` ; **un seul fichier de production touché, pour la visibilité d'une constante** (`grouped_settlements.rs`, #1256 : `SUPPLIER_MEMBERS_WHERE` et la requête entière de `locked_supplier_members` passent `pub` (un test d'intégration, autre crate, ne voit pas `pub(crate)` ; aucun autre lecteur), comportement inchangé), aucune migration, aucun changement de contrat de l'API.*

## Story

En tant que mainteneur de Kesh,
je veux que les tests sous horloge décalée, les fixtures de bornes et les tests intermittents de la suite Rust disent vrai (rouge quand le produit est faux, vert sinon, sans dépendre de la charge de la station),
afin que le gate complet et la recette sous `faketime` ne portent plus de rouges attendus sans rapport avec le produit.

## Sorties du lot

- **#1257 sort du lot** (décision de l'orchestrateur du 2026-12-21, à confirmer par Guy). *Motif* : la correction proposée par l'issue remplace un **refus par proposition** (`Ok(Err(GroupRefusal::InvoiceNotEligible { … RaceDuringUpdate }))`) par `DbError::Invariant`, que `crates/kesh-api/src/errors.rs` rend en **erreur 500 globale** (`INTERNAL_ERROR`). Le `CLAUDE.md` (§ *Pattern batch — FailedProposal per-proposal*) l'interdit : « une donnée inattendue sur un code qui compile est une erreur métier (`FailedProposal`) », et l'erreur globale est réservée à ce qui invalide toute la requête. Ce n'est donc pas une issue sans risque : le code de réponse change. Elle suivra le chemin d'un **défaut de comportement**, une story de correction à elle (prémisse « inatteignable » à rétablir sur les bons sites : les factures du paiement groupé sont tenues par `lock_invoices_sql` (`grouped_settlements.rs:2610-2618`) puis `lock_for_bank_settlement_in_tx` (`:2625`), les doublons refusés à l'étape (2) (`:2529`) ; le `FOR UPDATE` de `locked_supplier_members` (`:1545`) sert l'annulation, non ce chemin ; remède à arbitrer par le Project Lead : garder le refus et poser un commentaire qui prouve l'inatteignabilité, ou autre). Aucune tâche ici.
- **#989** reste hors lot (§ 6).

*Nombre d'issues de la fiche après la sortie : 14 (dont #989, hors lot : 13 traitées).*

## Questions pour Guy (ouvertes, la fiche ne tranche pas)

- **Q1 — #1140, #1141, #1205 : écrire ou coder ?** Les trois portent sur un test qui franchit minuit à Zurich (le 31 décembre pour l'année), sur une seule fenêtre de quelques secondes ; ils ne faussent ni les comptes ni les données. La règle du 2026-12-04 (*Les cas rares s'écrivent*) les range en « angle mort assumé ». De plus, **le code ne peut pas les fermer** : le serveur lit sa propre horloge à chaque requête (`horloge_de_test()`, `crates/kesh-api/tests/common/jour.rs:15`), et sous `KESH_TEST_INSTANT` l'instant est figé, donc **aucun test déterministe ne franchit minuit** (#1141 le prévoit : « l'écrire comme angle mort »). Mémoriser le jour dans `aujourd_hui_test()` serait faux (un binaire `cargo test` de la CI tourne plusieurs minutes : le jour mémorisé et celui du serveur divergeraient). **Recommandation : une seule phrase au `docs/testing.md`, § *La date du jour des tests*, et les trois issues fermées avec renvoi à cette phrase.** Si Guy préfère coder #1140 (côté Playwright seulement : mémoriser `todayInZurich()` par test, un seul site, `helpers/api-fixtures.ts:527`), c'est une story à part, car 82 specs l'appellent.
- **Q2 — #1197 : garde ou élargissement ?** Recommandation : **garde** (voir § 5). Élargir l'exercice de test (2020-2030) touche une cinquantaine de sites (`test_fixtures.rs:143`, `seed-dev-db.sql`, specs, tests Vitest, `docs/testing.md:113`) pour un échéancier à 2031.

## Ce qui se lit au code (`ad81a4500`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1073** | P3 | `opening-amount-cases.json` (139 lignes) ne porte ni `._5`, `1._5`, U+200B, U+FF10, `0001.234`, `-0.000`. Les comptes en dur de `solde_ouverture_parite_ecran_serveur` sont `(58, 1, 24, 13, 4)` (`opening_balances.rs:~960`). | **retenue** (§ 1) |
| **#1208** | P3 | Cinq tests posent l'échéance par l'horloge du processus (`Utc::now()`), jugée par `NOW(3)` de MariaDB (`refresh_tokens.rs:61`, `mcp_keys.rs:260`, `password_reset_tokens.rs:76`). Sites : § 2. | **retenue** |
| **#1209** | P3 | `supprimer_les_partiels_ages` (`crates/kesh-api/src/auto_backup.rs:490`) compare `SystemTime::now()` (processus) à `meta.modified()` (`:503-512`) ; le test pose `recent` sans date explicite (`admin_auto_backup_e2e.rs:1072`). | **retenue** |
| **#1210** | P3 | `audit_log.created_at` est posé par MariaDB (`DEFAULT CURRENT_TIMESTAMP(3)`) ; la spec filtre sur `todayInZurich()` du runner (`audit-log.spec.ts:130-131`). La ligne citée (`:61`) a dérivé : le test est à `:56`. | **retenue** |
| **#1994** | P4 | Cinq décors portent `DuplicatePolicy::Confirmed` avec le seul commentaire générique « écritures identiques à dessein (décor) » (53-1a) : `accounts.rs:5314`, `journal_entries.rs:5546`, `:6726`, `:7218`, `:7298` (lignes de l'issue périmées). Deux autres sites (`:5752`, `:5759`) ont un vrai motif (numérotation concurrente) : **hors lot**. | **retenue** |
| **#1651** | P3 | Prémisse **établie** : `create_in_tx_inner` pose l'étape 0 (`validate_taggable_in_tx`, `FOR UPDATE` sur les projets, `projects.rs:108-109`) **avant** le verrou de l'exercice (`journal_entries.rs:683`, puis `:690`) ; AC-7 (`journal_entry_duplicate.rs:530-575`) n'emploie aucun projet. | **retenue** |
| **#1256** | P4 | `locked_supplier_members` (`grouped_settlements.rs:1539`) n'a aucun `EXPLAIN` ; son prédicat est `SUPPLIER_MEMBERS_WHERE` (`:1499`), recopié de `SUPPLIER_SETTLEMENT_CLASSIFY_SQL` (`reconciliation_cancel.rs:306`). Le classement, lui, a son test (`reconciliation_cancel.rs:1202`). | **retenue** |
| **#1257** | P4 | `RaceDuringUpdate` côté fournisseur (`grouped_settlements.rs:2836`) : aucun test ne l'atteint côté fournisseur. Le remède de l'issue (`Invariant`) change un refus par proposition en erreur 500, contraire au *Pattern batch*. | **sortie du lot** (voir *Sorties du lot*) |
| **#989** | P3 | KF-057 : cause **probable, non établie** (voir § 6). | **sort du lot** |
| **#1126** | P3 | KF-061 : le témoin « sonde servie » (`mcp_transport_e2e.rs:1887`) est un délai de 300 ms sur une requête qui ouvre une connexion neuve. Rouge sous charge seulement dans les quatre relevés des commentaires. | **retenue**, avec étape 0 (§ 7) |
| **#1189** | P3 | Cause **établie** au code (§ 8). | **retenue** |
| **#1140, #1141, #1205** | P3, P3, P4 | Voir Q1. | **angle mort écrit** (une tâche) |
| **#1197** | P4 | `test_fixtures.rs:143` : `'2020-01-01'` à `'2030-12-31'` ; `docs/testing.md:121` dit déjà « juste jusqu'au 2029-12-31 ». | **retenue** : garde (Q2) |

## § 1 — #1073 : six saisies de plus à la table D3

Les ajouter à `frontend/src/lib/features/bank-accounts/opening-amount-cases.json`, la table que lisent `format.test.ts` (Vitest) **et** le test de parité Rust. Classements **à établir en rejouant** `openingAmountKind` (`format.ts:~300`), déroulés ici à la main :

| `raw` | Classement attendu | Charge | Pourquoi (étape de `format.ts`) |
|---|---|---|---|
| `._5` | `unreadable` | — | L3 : le souligné précède le premier chiffre |
| `1._5` | `clear` | `1.5` | L3 : souligné après un chiffre, retiré |
| `\u200b1` | `unreadable` | — | `\s` de JS ne couvre pas U+200B : L6, chiffre non ASCII |
| `\uff10` | `unreadable` | — | L6 : `[0-9]` ne couvre pas le chiffre pleine chasse |
| `0001.234` | `ambiguous` | — | L7 : zéros de tête hors compte (`01.234` l'est déjà) |
| `-0.000` | `clear` | `0.000` | L7 : `-` sur une valeur nulle ne rend pas `negative` |

Côté Rust, une ligne **n'entre dans un compteur que si elle est dans l'alphabet `[0-9._+-]`** (`in_alphabet`) : `._5`, `1._5`, `0001.234`, `-0.000` y sont (l'attendu serveur de `._5` et de `1._5` est celui de `Decimal::from_str` : **le rejouer**, ne pas le supposer) ; U+200B et U+FF10 n'y sont pas. **Recompter les cinq compteurs depuis la source** après l'ajout (`(a, b, c, d, e)` aujourd'hui `(58, 1, 24, 13, 4)`).

## § 2 — #1208 : cinq tests d'expiration, une seule horloge

Sous `faketime`, `Utc::now()` du test est en 2027 et `NOW(3)` de MariaDB en 2026 : une échéance « il y a une heure » n'est plus échue pour la base. **Aucun code de production ne change** (`FIND_ACTIVE_BY_TOKEN_SQL`, `NOW(3)` : c'est la base qui juge, pour tous les processus). Le test pose l'échéance **par la base** : `SELECT NOW(3) - INTERVAL 1 HOUR` (lu en `NaiveDateTime`, même fuseau que la colonne) ou `UPDATE … SET expires_at = NOW(3) - INTERVAL 1 HOUR` après la création.

Sites (lignes de `ad81a4500`) : `kesh-db/tests/refresh_tokens_repository.rs:105` (`find_active_by_token_returns_none_for_expired_token`) et `:252` (`revoke_all_for_user_counting_live_…`, la session `passe`) ; `kesh-db/tests/password_reset_tokens_repository.rs:120` (`expired_token_is_not_valid`) ; `kesh-api/tests/password_recovery_e2e.rs:402` (`expired_token_returns_generic_400`) ; `kesh-api/tests/cles_mcp_e2e.rs:296` (`cle_expiree_refusee`). Un helper commun (`kesh_db::test_fixtures` ou `tests/support/`) évite cinq recopies (DRY). Les échéances **futures** (`+30 jours`, `+30 min`) restent à l'horloge du processus : elles tiennent sous toute dérive de moins d'un jour, et **ne sont pas dans le lot**.

## § 3 — #1209 : le `.partial` « récent » porte une date réelle

`partiels_residuels_supprimes` (`admin_auto_backup_e2e.rs:1065`) pose `recent` sans toucher sa date : sous `NO_FAKE_STAT=1` elle est réelle (2026), l'horloge du processus 2027, le fichier paraît vieux de 49 jours et part. Correctif : poser sa date **explicitement** à `SystemTime::now()` (le même procédé que `vieillir`, `:1051`, qui recule d'une heure). À rejouer sous la recette `faketime` de `docs/testing.md:124-134` **et** à l'heure réelle.

## § 4 — #1210 : la spec filtre un jour que le runner choisit seul

`audit-log.spec.ts:56` filtre `audit-log-filter-date-from/-to` sur `todayInZurich()` (`:130-131`) alors que `created_at` vient de MariaDB. Correctif : prendre le jour **de l'entrée elle-même** — `createdAt` rendu par `GET /api/v1/audit-log` pour le contact créé, converti en jour de Zurich (`toLocaleDateString('sv-SE', { timeZone: 'Europe/Zurich' })`, comme `todayInZurich`) — et filtrer sur lui. La spec garde son objet (le filtre est au jour **de Zurich**, non UTC : le commentaire `:126-129`). Si l'import de `todayInZurich` devient inutile, le retirer ; `local-date-guard.test.ts` ne doit pas rougir.

## § 5 — #1994, #1651, #1256, #1257, #1189, #1197

- **#1994.** Pour chacun des cinq sites, retirer `Confirmed` (politique par défaut `Refuse`), jouer le test : vert → laisser la valeur par défaut ; rouge → garder `Confirmed` avec **le motif en une ligne** (ce qui collisionne) à la place du commentaire générique. Même procédé que les onze sites de #1652.
- **#1651.** Variante d'AC-7 (`journal_entry_duplicate.rs`, à la suite de `:575`) : A crée E par `create_in_tx` dans F, **avec un projet sur chaque ligne** ; B (`Refuse`, identique, mêmes projets) part en tâche. **Le motif d'attente change** : B bute d'abord sur le `FOR UPDATE` des projets tenus par A (`["projects", "FOR UPDATE"]`), non sur l'exercice (`["multi_currency", "FOR UPDATE"]`) ; choisir le motif **en lisant** la requête qui attend, pas en le déduisant. A valide, B est refusée citant E, une seule écriture. C'est aussi **la mesure** que l'issue réclame (le journal `kesh-gate-logs/e531/d3-mesure.md` n'a ni sentinelle ni projets) : le test la porte, on n'écrit pas un second document. **Mutation M1** : une lecture ordinaire (`SELECT … FROM projects` sans `FOR UPDATE`) ajoutée **en tête de `validate_taggable_in_tx`, avant le `SELECT … FOR UPDATE` des projets** (`projects.rs:109`) : placée après, l'instantané naît après l'attente et la mutation survit ; le commentaire de `journal_entries.rs:966-977` le dit (« une lecture ordinaire ajoutée AVANT l'étape 1 fait naître l'instantané avant l'attente ») → la variante rougit (B n'écrit pas de doublon : elle écrirait). Si la mutation ne rougit **pas**, la prémisse « une lecture verrouillante ne fait pas naître l'instantané » est fausse sur MariaDB : **stop, l'écrire à l'issue**, ne pas fermer.
- **#1256.** Rendre le `SELECT … FOR UPDATE` de `locked_supplier_members` jouable par un test (constante `pub(crate)` ou `pub` comme `SUPPLIER_SETTLEMENT_CLASSIFY_SQL`) et ajouter son `EXPLAIN` sur le modèle de `reconciliation_cancel.rs:1202-1230` : `key = fk_supplier_invoices_settlement_je`, un seul membre au plan. Pour « prédicat recopié » : un test qui affirme que `SUPPLIER_MEMBERS_WHERE` contient le même `WHERE` que `SUPPLIER_SETTLEMENT_CLASSIFY_SQL` (même `company_id`, `settlement_journal_entry_id`, `status = 'paid'`), de sorte qu'un changement de l'un rougisse l'autre.
- **#1257.** *Sortie du lot* (voir *Sorties du lot*) : aucune tâche.
- **#1189.** Voir § 8.
- **#1197.** Une garde dans `test_fixtures.rs` (module de tests `mod tests`, `:880`) : le jour **réel** (non `KESH_TEST_INSTANT`, la recette 2029 doit passer) doit être antérieur au 2029-01-01, avec un message qui nomme #1197 et la marche à suivre (élargir l'exercice, `docs/testing.md:113` et `:121`). Elle rougit un an avant l'échéance. Vérifier que `date_du_jour_garde.rs` (« horloge réelle d'un test », liste close) l'accepte, sinon ajouter le site à la liste **nommément**.

## § 6 — #989 : sort du lot

Le motif d'attente `["fiscal_years", "FOR UPDATE"]` (`rejeu_interblocage_e2e.rs:1449`) est vu dès que la requête **de chevauchement** démarre (`find_overlapping`, `fiscal_years.rs:1076-1080`, `LIMIT 1 FOR UPDATE`) : le motif est un `INFO LIKE` (`test_fixtures.rs:685-690`), il ne dit pas que la requête **attend** un verrou. L'hypothèse de l'issue (la transaction lourde demande M avant que la route l'ait pris) est donc possible. Mais : (1) la **correction transposée de la 34-7** (motifs de la requête qui suit la prise du verrou, `AND name = ?`) **n'existe pas ici** : la requête qui bloque est le chevauchement lui-même, qui prend M puis bute sur la borne de Y ; aucune requête ultérieure ne signale « M est pris » ; (2) un signal d'attente de verrou exigerait `INNODB_TRX`, que la doc du helper dit inaccessible (« sans le privilège `PROCESS` », `test_fixtures.rs:649-652`) ; (3) **aucun rejeu** n'a eu lieu et un seul rouge existe (2026-11-10). **La cause n'est pas établie** et le seul remède imaginable est un délai : l'issue **reste ouverte**, nommée comme telle ; ne pas la fermer.

## § 7 — #1126 : le témoin « sonde servie » est un délai de 300 ms

`sonde_bloquee` (`mcp_transport_e2e.rs:1823`) est vraie si un `kesh_version` reste sans réponse **300 ms** ; le test l'emploie en témoin **négatif** (`:1887`, `assert!(!sonde_bloquee(...), "témoin : sonde servie")`). Sous charge, l'appel — qui ouvre une connexion neuve (`after_release` ferme chaque connexion du pool des outils, selon le commentaire du test voisin `abandon_par_deconnexion_…`) puis authentifie — dépasse 300 ms **sans qu'aucun permis soit pris** : le témoin rougit. Les deux relevés de charge cités (2026-11-14, 2026-12-02) tombent sur ce témoin, ou sur la ligne voisine.

**Correctif (sans allonger de délai)** : le témoin ne prouve que « la sonde est servie » : l'attendre **par sa réponse** (`b.mcp(...).await` sous un garde-fou de 10 s, comme `deverrouiller_et_sonder` `:1858`) et vérifier la réponse (`attendu_version_delai`), sans seuil de latence. Les usages **positifs** de `sonde_bloquee` (le permis reste pris : `true` attendu) ne changent pas : la charge ne peut que les rendre plus vrais.

**Étape 0 (avant tout correctif).** L'issue rapporte aussi « rouge 3 sur 3 lancé seul » (relevé de la Story 35-5a, avant la tenue actuelle du test) et un rouge « juste avant minuit à Zurich » : **non établis ici**. Rejouer **cinq fois le test seul** (`cargo nextest run -E 'test(abandon_au_delai_le_permis_reste_pris)'`) et le consigner. Si un rouge isolé persiste, la cause n'est pas le témoin : **l'issue sort du lot**, sans correctif.

## § 8 — #1189 : l'échéance du montage passe pendant le test

`lister_rend_au_plus_deux_cents_lignes` (`mcp_sends_repository.rs:957-976`) pose des échéances `NOW(3) + INTERVAL seq SECOND` (`seq` de 1 à 201) ; `lister` classe d'abord les envois **en attente vivants**, par échéance croissante, puis les autres par création décroissante (`mcp_sends.rs:206-208`). Si plus d'une seconde s'écoule entre l'insertion et la lecture, la première ligne devient « expirée » et passe en queue : l'assertion `windows(2)` (`:975`) échoue. Correctif : `NOW(3) + INTERVAL seq HOUR` (la marge du **montage**, non un délai d'attente : aucune attente n'est allongée). Étendre le test pour qu'il **prouve** : la dernière ligne lue est la 200e échéance, la 201e est exclue.

## Critères d'acceptation

1. **AC1 (#1073)** : la fixture porte les six saisies, classées comme rejoué ; `format.test.ts` et `solde_ouverture_parite_ecran_serveur` verts ; les cinq compteurs recomptés depuis la source.
2. **AC2 (#1208)** : les cinq tests verts **à l'heure réelle, sous `KESH_TEST_INSTANT=2027-01-04T10:00:00Z` et sous la recette `faketime`** de `docs/testing.md:124-134`.
3. **AC3 (#1209)** : `partiels_residuels_supprimes` vert dans les trois modes ; **AC4 (#1210)** : `audit-log.spec.ts` vert à l'heure réelle et sous la recette E2E sous `faketime`.
4. **AC5 (#1994)** : zéro `Confirmed` sans motif propre aux cinq sites ; chaque `Confirmed` gardé nomme sa collision.
5. **AC6 (#1651)** : la variante avec projets rejoue vert, **rouge sous M1**.
6. **AC7 (#1256)** : `EXPLAIN` de `locked_supplier_members` vert (clé `fk_supplier_invoices_settlement_je`, présente à `migrations/20260628000001_supplier_invoices.sql:63`), le test du prédicat rouge si on retire `status = 'paid'` (M3). *(#1257 : sortie du lot.)*
7. **AC8 (#1126)** : étape 0 consignée ; témoin sans seuil ; le test passe cinq fois seul et dans le gate complet.
8. **AC9 (#1189)** : le test passe 20 fois d'affilée ; il rougit si une échéance est posée à `NOW(3) - INTERVAL 1 SECOND` (M4).
9. **AC10 (#1197)** : la garde est verte aujourd'hui et rougit sous un jour réel simulé du 2029-01-01 (sonde positive, dans le test de la garde).
10. **AC11 (Q1)** : la phrase de l'angle mort est écrite à `docs/testing.md`, et les **six** tests rendus verts (les cinq tests d'expiration de AC2 et `partiels_residuels_supprimes` de AC3) y sont retirés de la liste des « rouges attendus » (`docs/testing.md:134` : « les six sont verts sous `KESH_TEST_INSTANT` seul »).

**Mutations** (aucune ne touche du code de production fonctionnel : M1 ajoute une lecture à retirer) : M1 ci-dessus (#1651) ; M2 supprimée (#1257 sortie) ; M3 : `status = 'paid'` retiré de `SUPPLIER_MEMBERS_WHERE` → l'`EXPLAIN` ou le test de prédicat rougit ; M4 : (§ 8). Aucune n'a encore été vue rouge.

## Tâches (tests d'abord)

1. [ ] Étape 0 de #1126 : cinq rejeux isolés, consignés (§ 7). Brancher avant le premier `Edit`.
2. [ ] #1073 : six lignes à `opening-amount-cases.json`, classements rejoués, compteurs Rust recomptés.
3. [ ] #1208 : helper d'échéance par la base ; cinq sites (§ 2) ; jeu sous les trois modes.
4. [ ] #1209 : date explicite de `recent` ; #1210 : jour tiré de `createdAt`.
5. [ ] #1994 : cinq décors, un par un.
6. [ ] #1651 : variante AC-7 avec projets ; M1.
7. [ ] #1256 : constante, `EXPLAIN`, test du prédicat.
8. [ ] #1126 : témoin par la réponse ; #1189 : `INTERVAL seq HOUR`, assertions de borne.
9. [ ] #1197 : garde.
10. [ ] **Manuel** : aucune règle visible (tests seulement). `docs/testing.md` : angle mort de minuit (Q1), liste des rouges sous `faketime` (`:134`) réduite, `Les échecs attendus` si #1126 y figure. **Propagation** : `grep -rn "partiels_residuels_supprimes\|cinq tests d'expiration\|audit-log.spec.ts:5" docs/` (**le symptôme**, pas la formulation).
11. [ ] Gate complet (base remise à zéro, `docker compose` depuis le dépôt principal), gate sous `KESH_TEST_INSTANT` ; E2E complet **pour #1210** (un fichier de spec seul suffit au développement, l'E2E complet à la clôture).

## Contrôles et gate

Entre deux passes : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(<touché>)'`. Gate complet obligatoire (`kesh-db` : repository touché au #1256, visibilité d'une constante). La recette `faketime` se joue par `cargo-nextest` appelé directement, jamais sous `cargo` (`docs/testing.md:124`).

## Notes de version

Aucune (tests et documentation de test). Sans migration.

## Angles morts assumés

Un test qui franchit minuit à Zurich (le 31 décembre pour l'année) peut mélanger deux jours : #1140, #1141, #1205 (Q1). Les échéances futures des tests de jetons restent à l'horloge du processus.

## Hors périmètre

#989 (§ 6) ; #1257 (*Sorties du lot*) ; les sites `Confirmed` motivés (`journal_entries.rs:5752`, `:5759`) ; le variant `RaceDuringUpdate`.

## Change Log

- 2026-12-20 : fiche rédigée (aucune passe de validation encore).
- 2026-12-21 — **Passe P1 (Opus 5.5), remédiée** (Sonnet 5.5). Décompte de la fiche : 15 → **14 issues** (#1257 sort, décision de l'orchestrateur du 2026-12-21, à confirmer par Guy : le remède change un refus par proposition en 500, contraire au *Pattern batch* ; #989 était déjà hors lot). Corrigés : V1-112-3-1 (prémisse du verrou recitée : `lock_invoices_sql` `:2610-2618`, `lock_for_bank_settlement_in_tx` `:2625`, doublons `:2529` ; `:1545` sert l'annulation ; en-tête « un seul fichier de production » réécrit : visibilité d'une constante, #1256) ; V1-112-3-2 (M1 en tête de `validate_taggable_in_tx`, avant le `FOR UPDATE` des projets) ; V1-112-3-3 (six tests, `mod tests` `:880`, `auto_backup.rs:490`) ; V1-112-3-4 (AC7 : mention de l'index retirée, nom de clé cité). Réfutés : aucun. Prémisses relues au code : `grouped_settlements.rs:2606-2630, :2830-2840`, `journal_entries.rs:960-977`, `test_fixtures.rs:879-880`, `auto_backup.rs:490`, `docs/testing.md:134`, migration `20260628000001:63`.

- **2026-12-21 — Passe P2 (Sonnet) : aucun finding sur cette fiche. **Validation terminée** (P1 Opus 5.5 remédiée, P2 Sonnet sans finding).** Statut : ready-for-dev.

- **2026-12-21 — Revue P1 (Opus) : 0/0/4/4, remédiée** (Sonnet 5.5 ; rapport `kesh-gate-logs/e112-3/revue-p1.md`). R1-1 (#1126) : la preuve « le permis n'est pas rendu » est le compte de lectures encore en cours (3 pour un pool de 3, sans délai) ; la sonde de 300 ms n'est plus qu'un recoupement au seuil calibré sur la latence du témoin (`300 ms + 2 × latence`, borné à 800 ms, sinon « non concluante » écrit sur stderr) ; angle mort écrit au commentaire, **#1126 reste ouverte** (la sonde bloquée n'a pas de preuve sans délai ; rouges sous `KESH_TEST_INSTANT` et « 3 sur 3 lancé seul » non établis). R1-2 (#1256) : `LOCKED_SUPPLIER_MEMBERS_SQL`, requête entière, employée par la production et par l'`EXPLAIN`, sans recopie (macro `supplier_members_where!`). R1-3 : phrase de `docs/testing.md` réécrite (relevé du 2026-12-16 moins les six tests, suite non rejouée depuis). R1-4 : phrase d'angle mort réécrite (horloge de processus et d'état qui avancent, mémoire par test non appliquée par décision, fenêtre = durée du test). R1-5 : garde de #1197 écrite au § *Les tests dans une autre année*. R1-6 : en-tête aligné (`pub`, nécessaire aux tests d'intégration). R1-7 : message du `find(...)!`. R1-8 : inventaire des échéances passées jugées par l'horloge Rust écrit à `docs/testing.md`. **Mutation M5 (R1-2)** : `USE INDEX (idx_supplier_invoices_company_status)` ajouté à `LOCKED_SUPPLIER_MEMBERS_SQL` : `the_locked_supplier_members_read_the_settlement_entry_index` rougit (`key` = `None`), le test de parité reste vert ; retirée. **Ce qui a tourné** : `cargo fmt`, `clippy --workspace --all-targets -D warnings` propre, nextest `kesh-db` (`reconciliation_cancel`, `test_schema_guard`, `journal_entry_duplicate`) 41 verts, `kesh-api` `mcp_transport_e2e` 37 verts. **Issues fermables** : #1073, #1208, #1209, #1210, #1994, #1651, #1189, #1256 (mutation vue rouge, ci-dessous) ; sous décision de Guy : #1197 (Q2), #1140, #1141, #1205 (Q6) ; **non fermable** : #1126.

- **2026-12-21 — Revue P2 (Sonnet) sur 12c9dfa6c..4e61ff94e : 0/0/0/2.** Requête de production `LOCKED_SUPPLIER_MEMBERS_SQL` vérifiée identique mot à mot à l'ancienne. R2-1 (« non concluante » sur stderr, invisible d'un run vert) et R2-2 (marge au plafond ≈ 0,4 s, non 0,9 s) corrigés par l'orchestrateur, commentaire seul, `cargo fmt --check` vert. **Boucle de revue close** (P1 Opus, P2 Sonnet).

## Dev Agent Record

*Développée le 2026-12-21 (Sonnet 5.5), worktree `kesh-112-3`, branche `story/112-3-tests-rust`, cible `…/kesh-cargo/112-3`, base `kesh_112_3` (E2E : `kesh_112_3_e2e`, port 3112).*

### Étape 0

`git merge --no-ff origin/epic/112-nettoyage` : « Déjà à jour » (tête `72662c307`). Lignes citées relues sur l'arbre : `refresh_tokens_repository.rs` (`expired_at`, `passe`), `password_reset_tokens_repository.rs` (`expires_at … minutes(1)`), `password_recovery_e2e.rs` (`expired_at`), `cles_mcp_e2e.rs` (`Utc::now().naive_utc() - TimeDelta::minutes(1)`), `admin_auto_backup_e2e.rs:1065-1075` (`recent` sans date), `audit-log.spec.ts:130-131` (`todayInZurich()`, maintenant `:56` pour le test), `accounts.rs:5314`, `journal_entries.rs:5546/6726/7218/7298` (lignes de la fiche exactes), `grouped_settlements.rs:1499/1539`, `mcp_transport_e2e.rs:1887`, `mcp_sends_repository.rs:957-976`, `test_fixtures.rs:143`. Rien n'a bougé ; seule remarque : `create_in_tx_inner` prend d'abord le verrou **sentinelle `companies FOR UPDATE`** (`acquire_company_sentinel_lock`, `bank_accounts.rs:2179`) puis les projets : le motif d'attente de la variante #1651 est donc `["companies", "FOR UPDATE"]` et non `["projects", …]` (la fiche demandait de le lire au code).

### Issue par issue (preuves)

| Issue | Ce qui est fait | Preuve |
|---|---|---|
| **#1126** | Étape 0 : cinq rejeux isolés du test **avant** correctif (fichier = HEAD) : 5/5 verts (2,5 s) ; aucun rouge isolé, donc l'issue reste dans le lot. Le témoin « sonde servie » attend la **réponse** du `kesh_version` (garde-fou de 10 s) et la compare à `attendu_version_delai(9, 2.0)`, sans seuil de latence. Cinq rejeux après : 5/5 verts. | `mcp_transport_e2e.rs` (`abandon_au_delai_le_permis_reste_pris`) ; `nextest run -p kesh-api -E 'binary(mcp_transport_e2e) & test(abandon_au_delai_le_permis_reste_pris)'`. Le rouge sous charge de l'issue n'est pas rejoué ici (pas de charge) : le témoin ne dépend plus d'aucune latence. |
| **#1073** | Six lignes ajoutées à `opening-amount-cases.json` : `._5` unreadable, `1._5` clear (`1.5`), `\u200b1` unreadable, `\uff10` unreadable, `0001.234` ambiguous, `-0.000` clear (`0.000`). Compteurs recomptés par la sortie du test : `(58,1,24,13,4)` → **`(60,1,26,14,4)`** (+2 a, +2 c, +1 d ; U+200B, U+FF10 et `0001.234` n'entrent dans aucun compteur : hors alphabet ou ambigu). | Vitest : `format.test.ts` 172 verts, classements déroulés à la main confirmés ; Rust : `solde_ouverture_parite_ecran_serveur` d'abord rouge `left: (60, 1, 26, 14, 4)`, puis vert après `opening_balances.rs:918`. |
| **#1208** | Helper `kesh_db::test_fixtures::echeance_par_la_base(pool, secondes)` (`SELECT NOW(3) + INTERVAL ? SECOND`) ; cinq sites convertis (§ 2). Aucune échéance future touchée. | Archive nextest, `78 passed, 1 skipped` dans **les trois modes** : heure réelle, `KESH_TEST_INSTANT=2027-01-04T10:00:00Z`, faketime `@2027-01-04 11:00:00` (recette de `docs/testing.md`). |
| **#1209** | `dater_maintenant()` pose la date du `.partial` récent à `SystemTime::now()` du processus. | Même run : `partiels_residuels_supprimes` vert dans les trois modes. |
| **#1210** | `audit-log.spec.ts` filtre sur le jour de Zurich de `createdAt`, lu à `GET /api/v1/audit-log` ; import de `todayInZurich` retiré. | Playwright seul (backend 3112, `kesh_112_3_e2e`) : 3 passés à l'heure réelle ; runner sous faketime `@2027-01-04 11:00:00` : l'ancienne spec (`72662c307`) **rougit**, la nouvelle passe (3 passés) ; `local-date-guard.test.ts` vert. |
| **#1994** | Cinq décors : `Confirmed` gardé avec **son motif** (boucle de N écritures identiques ; `mk_entry` appelé deux fois avec les mêmes arguments pour `accounts.rs`). Les sites `:5752`, `:5759` non touchés. | Mutation : les cinq `Confirmed` mis à `Refuse` → cinq rouges (`retype_impact_compte_les_ecritures_d_un_exercice_ouvert`, `test_create_sequential_numbering`, `test_list_paginated_default`, `test_list_pagination_offset_limit`, `test_list_sort_by_entry_number_asc`) ; restauré. |
| **#1651** | `une_saisie_concurrente_avec_projets_attend_puis_voit_l_ecriture` (`journal_entry_duplicate.rs`) : projets P1/P2 sur les deux lignes, A `create_in_tx`, B `Refuse` en tâche, motif d'attente `["companies","FOR UPDATE"]`, B refusée citant E, une seule écriture. | **M1** (lecture ordinaire `SELECT id FROM projects WHERE company_id = ? LIMIT 1` en tête de `validate_taggable_in_tx`, avant le verrou sentinelle) : la variante **rougit** ; l'AC-7 d'origine reste verte ; la prémisse est donc vraie sur MariaDB. Mutation retirée. Vert sans mutation. |
| **#1256** | `SUPPLIER_MEMBERS_WHERE` passe `pub` (seul fichier de production : visibilité, comportement inchangé). Deux tests dans `reconciliation_cancel.rs` : l'`EXPLAIN` de la requête verrouillante (clé `fk_supplier_invoices_settlement_je`, une ligne) et la parité du prédicat avec `SUPPLIER_SETTLEMENT_CLASSIFY_SQL`. | **M3** (`AND status = 'paid'` retiré) : le test de parité **rougit** ; l'`EXPLAIN` reste vert (le plan ne dépend pas du statut : c'est le test de parité qui porte M3). Restauré. |
| **#1189** | `NOW(3) + INTERVAL seq HOUR` ; le test prouve que la 201e échéance est exclue et que la dernière ligne lue est la 200e. | **M4** (`NOW(3) + INTERVAL (seq - 1) HOUR - INTERVAL 1 SECOND`, première échéance échue) : `lister_rend_au_plus_deux_cents_lignes` rougit. **Vingt rejeux d'affilée : 20/20 verts** (`nextest run -p kesh-db --test mcp_sends_repository -E 'test(lister_rend_au_plus_deux_cents_lignes)'`). |
| **#1197** | Garde `l_exercice_du_decor_tient_encore_un_an` (`test_fixtures.rs`, `mod tests`) sur le jour réel (`Utc::now()`, non `KESH_TEST_INSTANT`) et sonde positive `la_garde_du_decor_rougit_au_2029_01_01` (vert la veille, rouge au 2029-01-01, message nommant #1197). | Verts ; `date_du_jour_garde` vert (la garde n'emploie aucune forme relevée : `Utc::now()` comparé, sans `.date_naive()`). |
| **#1140, #1141, #1205** | Phrase d'angle mort écrite à `docs/testing.md` (§ *La date du jour des tests*), recommandation de la fiche (Q1/Q6, question 6 du fichier `questions-guy.md`, **non tranchée par Guy**). Les trois issues ne se ferment pas ici : l'orchestrateur les ferme avec renvoi à la phrase si Guy confirme. | `docs/testing.md`, paragraphe « Angle mort assumé : le passage de minuit à Zurich ». |

Hors lot, non touchées : **#1257** (Q13), **#989**.

### Documentation (AC11)

`docs/testing.md` : phrase de l'angle mort ; la liste des « rouges attendus » sous faketime ne porte plus les six tests (ni `audit-log.spec.ts:56`) ; seul `gate_ci_script_…` reste attendu ; le relevé de seize specs est annoté « avant la correction de `audit-log.spec.ts:56` ». Propagation : `grep -rn "partiels_residuels_supprimes\|cinq tests d'expiration\|audit-log.spec.ts:5" docs/` ne rend plus que les lignes réécrites. Aucune règle visible : pas de manuel, pas de notes de version, aucune migration.

### Ce qui a tourné (exactement)

- `cargo fmt --all` ; `cargo clippy --workspace --all-targets -- -D warnings` : propre.
- Gate ciblé : `nextest run -p kesh-db` sur `binary(refresh_tokens_repository)`, `password_reset_tokens_repository`, `journal_entry_duplicate`, `mcp_sends_repository`, `reconciliation_cancel`, `test_schema_guard` + les tests de la lib touchés : 115 verts ; `-p kesh-api` sur `binary(admin_auto_backup_e2e)`, `cles_mcp_e2e`, `password_recovery_e2e`, `date_du_jour_garde`, `mcp_transport_e2e` + `solde_ouverture_parite_ecran_serveur` (après recomptage). **Ni gate complet ni E2E complet** (l'orchestrateur les lance).
- Frontend : `vitest run` sur `format.test.ts`, `gardes-assertions.test.ts`, `local-date-guard.test.ts`, `e2e-selecteurs-traduits.test.ts` : 205 verts.
- E2E : `audit-log.spec.ts` seule.
- `#[sqlx::test]` : le nouveau test de `journal_entry_duplicate.rs` et ceux de `reconciliation_cancel.rs` montent `./test-schema` ; `test_schema_guard` vert.

### Écarts à la fiche

- Le motif d'attente de #1651 est `["companies","FOR UPDATE"]` (verrou sentinelle pris avant les projets), non `["projects","FOR UPDATE"]`.
- #1256 : M3 est portée par le test de parité, non par l'`EXPLAIN` (le plan ne dépend pas de `status`).
- Le seul fichier de production touché est `grouped_settlements.rs` (constante `pub`) ; `test_fixtures.rs` (compilé en permanence) gagne le helper `echeance_par_la_base`.

### Fichiers touchés

`crates/kesh-db/src/{test_fixtures.rs,repositories/{grouped_settlements,accounts,journal_entries}.rs}` ; `crates/kesh-db/tests/{refresh_tokens_repository,password_reset_tokens_repository,journal_entry_duplicate,mcp_sends_repository,reconciliation_cancel}.rs` ; `crates/kesh-api/src/routes/opening_balances.rs` (compteurs, `mod tests`) ; `crates/kesh-api/tests/{password_recovery_e2e,cles_mcp_e2e,admin_auto_backup_e2e,mcp_transport_e2e}.rs` ; `frontend/src/lib/features/bank-accounts/opening-amount-cases.json` ; `frontend/tests/e2e/audit-log.spec.ts` ; `docs/testing.md` ; cette fiche et `sprint-status.yaml`.

- **2026-12-21 — Clôture.** Gate complet sur le serveur d'exécution, run `112-3`, tête 68c310442 : gate-ci 9565 passés, 0 échec ; frontend 10 338 tests verts ; E2E 858 passés, 7 échecs, exactement les sept de la KF-029 (#97). Statut `done`.
- **2026-12-21 — Revue indépendante de la fusion 044daa517 (Haiku)** : 0/0/1/3 (`kesh-gate-logs/e112/revue-fusion-112-3.md`). Le MEDIUM (sonde de 300 ms de `mcp_transport_e2e.rs` sautée au-delà de 800 ms de latence, avec un message sur stderr) n'est pas un défaut d'interaction : c'est la décision R1-1 de la revue P1, déjà arbitrée ; la preuve première (compte des lectures en cours, sans délai) ne dépend pas de la sonde, qui n'est qu'un recoupement ; l'angle mort est écrit au commentaire et #1126 reste ouverte. Reclassé par l'orchestrateur, sans code. LOW : le commentaire de la 112-1 dans `sprint-status.yaml` se réécrit à sa clôture ; le conflit attendu de `docs/testing.md` avec la 112-4 se résout à sa fusion, en gardant les deux côtés ; les commentaires de plus de 100 colonnes sont admis par `rustfmt` (fmt vert au gate).
