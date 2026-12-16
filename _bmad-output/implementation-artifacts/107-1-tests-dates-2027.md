# Story 107-1 : la suite de tests reste verte après le 31 décembre 2026 et sous tout instant de 2026 à 2029 (#1125)

Status: drafted

<!-- Fiche rédigée le 2026-12-16 (Opus 5.5) avec `bmad-create-story`, depuis `epic/107-nettoyage-0270` (partie de `origin/main` à `9d8340f3d`). Epic : `planning-artifacts/epic-107-nettoyage-0270.md`. Clé `sprint-status.yaml` : `107-1-tests-dates-2027`. **Reprend la fiche `73-2a-tests-dates-2027.md`** (sortie de l'Epic 73 le 2026-12-02 ; **validée P1 à P4 seulement : la P4 a rendu deux MEDIUM et déclaré un recyclage (signal de splitting), la P5 n'a jamais été jouée** ; conservée pour l'historique, statut `superseded` à `sprint-status.yaml` seulement : son en-tête porte encore `Status: drafted`, fichier hors de cette story) : ses constats, décisions D1 à D7, critères et recettes sont repris par renvoi, non recopiés ; **ce qui change est écrit ici**. Toutes les lignes citées sont lues dans ce worktree. Aucun code écrit. Validation adversariale à suivre, par un autre agent : **la 107-1 n'hérite d'aucune validation de la 73-2a ; sa boucle est la sienne** (voir *Reprise de la 73-2a*). -->

## Story

En tant que mainteneur de Kesh, je veux que la suite entière (Rust, Vitest, Playwright) reste verte le 1er janvier 2027 et au-delà, et que les onze tests qui rougissent sous un instant antérieur suivent le jour de test, pour que #1125 se ferme sur une preuve exécutée et que la suite ne rougisse pas le jour du Nouvel An.

- Issue : [#1125](https://github.com/guycorbaz/kesh/issues/1125) (`known-failure`, **P3**, KF-060 ; **échéance : avant le 2027-01-01**). **Aucune migration, aucun changement de l'API, aucune ligne de production.**
- Modules de production touchés : **aucun** (tests, `scripts/date-decalee.mjs`, `docs/testing.md`).

## Décisions de Guy (2026-12-16)

- **La campagne « 2027 » se rejoue une fois sur l'arbre intégré de la branche de release** (gate de la release ; instants `2027-01-04T10:00:00Z` et `2026-12-31T23:30:00Z`), les rouges neufs vus à l'intégration se corrigeant dans la branche de release. La 107-1 livre la recette et les onze corrections et prouve `main` ; « la suite reste verte le 1er janvier » se prouve sur ce qui part, donc à l'intégration (les Epics 101/105 ajoutent 42 fichiers de test, 70 : 9, 72 : 5, la PR #1997 : 128).
- **Pas de garde statique** contre le retour des dates fixes (D6) ; la recette annuelle de `docs/testing.md` est le filet.

## Reprise de la 73-2a : ce qui n'a pas convergé

La 73-2a a eu les passes **P1 à P4**, jamais la P5. La P4 a rendu **deux MEDIUM** et déclaré le **recyclage** (défauts nés des correctifs précédents). Ce que la 107-1 reprend par renvoi (D1 à D7, AC, recettes) **n'a donc jamais eu de passe sans MEDIUM** : la présente boucle le relit comme neuf. **Les deux MEDIUM de la P4 se traitent ici** :

- **V4-1 (angle mort de la KF-029)** : la 73-2a disait l'angle mort « couvert par l'AC1 » ; faux, `fiscal_years_e2e::path_b_finalize_a_minuit_le_1er_janvier_cree_l_exercice_suisse` monte un instant **fixe** (`2025-12-31T23:30:00Z`) et attend « Exercice 2026 » : `KESH_TEST_INSTANT` n'y change rien. Écrit à l'AC5 ci-dessous.
- **V4-2 (ressources de la recette)** : les recettes copiées de la 36-7a retombaient sur ses valeurs câblées. Valeurs écrites aux *Dev Notes*.

## Le constat, relu au code de `main`

### La prémisse de l'issue est en grande partie réfutée

Le corps de #1125 (2026-11-12) cite des sites qui **ne rougissent plus** : la Story 36-7a (0.18.0) a corrigé les treize rouges de 2027 et la suite a été relevée verte sous `2027-01-04T10:00:00Z`, `2026-12-31T23:30:00Z` et `2029-06-15T10:00:00Z` (`docs/testing.md:121` ; commentaire de la 36-7a sur l'issue). Relu sur `main` :

| Site cité par #1125 | État | Preuve |
|---|---|---|
| `bank_statements_manual_e2e.rs:218-220` | **décor volontairement figé** (21 tests) ; les tests qui datent au jour en dérivent leur exercice | `:220` (`Exercice 2026`), `:1064`, `:1073`, `:1087-1092` (`aujourd_hui_test().year()`) |
| `admin_full_import_e2e.rs:4972` | converti | `:4965-4972` (`n - 1`, `n`) |
| `journal_entries_modification.rs` | converti | `:314`, `:449`, `:563` (`aujourd_hui_test()`) |
| `migrations_upgrade_path.rs:1498` | converti | `:1490-1502` |
| `opening_complement_repository.rs` | **décor en vase clos** : `year_span(2026)` (`:252`, `:283`, `:304`, `:317`) avec `today = d(2026, 6, 1)` **passé en paramètre** (`:253`, `:362`) : aucune lecture du jour | `:173-181`, `:253` |
| `open_items_invariant.rs:180` | converti : `jours_avant(40)` | `:184` |
| `dates_bornes_e2e.rs:1010` | converti : `echeance_temoin()` (jour + 30) | `:60-70`, `:1025` |

### Ce qui reste vrai

1. **Onze tests rouges sous un instant antérieur** (`docs/testing.md:119`, exception (a) ; la 73-2a en comptait **neuf** : **deux de plus** depuis la Story 102-1). Ils sont **verts à l'heure réelle et en 2027**, rouges sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z` parce qu'ils posent une date fixe que le jour du test n'a pas atteinte. Lignes relues sur `main` :

| Test | Fonction | Date fixe |
|---|---|---|
| `admin_full_import_e2e::full_import_letters_a_reopened_historical_piece` | `:1999` | `:2004` `from_ymd_opt(2026, 3, 31)` |
| `admin_full_import_e2e::validating_a_backdated_invoice_is_refused_by_the_period_lock` | `:2272` | `:2278` `from_ymd_opt(2026, 6, 30)` |
| `invoice_echeancier_e2e::settlement_cancel_blocked_by_closed_lettering` | `:2005` | `:2029` `from_ymd_opt(2026, 4, 15)` (`:1240` : autre test) |
| `reconciliation_e2e::unreconcile_of_a_closed_lettering_is_refused_in_its_family` | `:7525` | **à relire** : `from_ymd_opt(2026, 5, 15)` n'apparaît qu'à `:621` et `:741`, loin de la fonction (la date vient d'une aide) |
| `supplier_settlement_cancel_e2e::cancel_blocked_by_closed_lettering` | `:804` | **à relire** : `from_ymd_opt(2026, 6, 20)` à `:404` et `:454` (aides), non dans la fonction |
| `project_reports_e2e::project_expenses_cumulative_mode` | `:224` | `:131` `from_ymd_opt(2026, 6, 1)` (dans l'aide `post_expense`) |
| `services_rollout::ac11_a_les_services_lisent_en_lecture_seule` | `:1278` | `:207` (`poser_livres`) et `:240` `from_ymd_opt(2026, 6, 1)` |
| `supplier_invoice_draft_e2e::the_open_items_document_carries_both_numbers` | `:1863` | `"paymentDate": "2026-06-20"` dans une aide appelée (`:357`, `:630`) : **à relire** |
| `kesh-db::supplier_invoices_draft::cancelled_invoice_returns_to_draft` | `:1659` | `jour(2026, 6, 15)` (de nombreuses lignes en emploient, `:101`, `:117`, `:167`… : seule celle du test se change, ou l'aide partagée avec un paramètre) |
| `invoice_send_email_e2e::s671_a_manual_reminder_is_never_dated_before_the_last_of_its_level` | `:3418` | rappels datés de janvier 2026 (Story 102-1) |
| `invoice_send_email_e2e::s671_a_reissue_at_lower_fees_replaces_the_level` | `:3280` | idem ; **rougit en outre sous tout instant antérieur à l'heure réelle, tel celui de l'AC1** (envoi horodaté à l'heure réelle, rappel manuel daté de l'horloge de test qui le précède ; `docs/testing.md:119`, qui cite `2026-03-10T23:30:00Z`). **Il n'est pas rouge sous les instants de la campagne** (postérieurs à l'heure réelle : `2027-01-04T10:00:00Z`, `2026-12-31T23:30:00Z`, `2029-06-15T10:00:00Z`) : **remède à étudier**, peut-être inatteignable sans toucher l'horodatage de l'envoi (voir *Angles morts*) |

   *Les numéros de la 73-2a (`invoice_echeancier_e2e :2022`, `reconciliation_e2e :7523`, `supplier_settlement_cancel_e2e :807`…) ont bougé : **tout numéro se relit à l'étape 0** (`grep -nE '\b2026\b'` par fichier).*

2. **Ce qui s'est écrit depuis la campagne** : la tête de la 0.18.0 est le 2026-11-16 (`v0.18.0`, `8b50fd195`). `git diff --diff-filter=A --name-only v0.18.0..HEAD -- 'crates/*/tests/*.rs' 'crates/*/tests/**/*.rs'` : **91 fichiers de test Rust ajoutés**, dont **53** portent `\b2026\b` ; côté frontend, **96** fichiers `*.test.ts` ou `tests/e2e/*.ts` ajoutés portent `\b2026\b` (dont **3** specs Playwright). Aucun n'a été joué sous 2027. *(Périmètre : de `v0.18.0` à `HEAD` = `9d8340f3d`, `git diff` sans fusions ; à recompter à l'étape 0.)*

3. **La campagne elle-même**, fixée par le Project Lead « fin décembre 2026, avant le 1er janvier » (commentaire du 2026-12-01 sur l'issue). Jamais rejouée depuis le 2026-11-16.

### Inventaire clos : le symptôme, non le littéral

*Un détecteur part du symptôme* (mémoire de travail) : « un test qui rougit le 2027-01-01 » ne se déduit d'aucune liste de littéraux. Un littéral `2026` ne rougit que si **quelque chose juge la date par rapport au jour** (le serveur : verrou, exercice, échéance, `asOf`, date future refusée ; ou le test). Les populations ci-dessous **ordonnent** la campagne ; **l'ensemble clos des sites qui ne résolvent pas est la liste des rouges** de la campagne, chaque rouge classé (défaut de test corrigé ; défaut de production → issue, D5 de la 73-2a ; famille faketime nommée). Commandes (à la racine, recomptées à l'étape 0, chaque nombre écrit avec son périmètre) :

```sh
P='\b2026\b'
grep -rlE "$P" crates/*/tests --include='*.rs' | wc -l        # 189 fichiers Rust de crates/*/tests (2026-12-16, 9d8340f3d)
grep -rlE "$P" crates/*/src --include='*.rs' | wc -l          # les modules `#[cfg(test)]` de src : exceptions (b), (c) de docs/testing.md:119
grep -rn '#\[ignore' crates/*/tests | wc -l                    # 22 tests ignorés : ni gate ni campagne (raison relue, écrite au Change Log)
ls frontend/tests/e2e/*.spec.ts | wc -l                         # 159 specs ; celles qui portent $P : grep -lE "$P"
```

**Angles morts assumés** (repris de la 73-2a) : les tests `#[ignore]` ; MariaDB, restée à l'heure réelle sous toutes les recettes (`docs/testing.md:134`) ; un instant autre que ceux rejoués (fin de mois, 29 février) ; le jugement par le **serveur** d'une date fixe de 2026 envoyée par une spec qui ne lit pas l'horloge (exemple de la 73-2a : `supplier-invoice-draft-cycle.spec.ts`) : seule la campagne le voit.

## Décisions (reprises de la 73-2a, sauf mention)

- **D1 — Remède par site** : année calculée (N-1 sur N = `aujourd_hui_test().year()`), `jours_avant(k)`, `asOf` explicite, ou rien, selon `docs/testing.md:121`. Un décor partagé ne change pas ; le test en dérive sa copie.
- **D2 — La preuve est une campagne, non un grep.** Le critère de clôture est le vert de la campagne, non l'épuisement d'une liste.
- **D3 — Aucune horloge mondiale à écrire** : `KESH_TEST_INSTANT`, `faketime`, préchargement Node.
- **D4 — Les onze rouges de l'instant antérieur sont dans le périmètre**, après les rouges réels de 2027 (ordre des tâches).
- **D5 — Un défaut de production révélé** s'ouvre en issue (comme #1208 à #1210), ne se corrige pas ici.
- **D6 — Pas de garde statique** (reprise, avec sa raison : un fichier qui porte un littéral de 2026 et lit le jour ne se distingue pas d'un décor volontaire ; `date_du_jour_garde.rs` et `local-date-guard.test.ts` tiennent déjà les lectures du jour). *Variante simple* : la **recette annuelle** de `docs/testing.md:121` est le filet. À confirmer par le Project Lead (Q5 du kickoff).
- **D7 — `scripts/date-decalee.mjs`** entre au dépôt (décision du Project Lead du 2026-12-01) : préchargement Vitest repris de `/home/gcorbaz/devel/kesh-gate-logs/e36-7/date-decalee-36-7.mjs`.
- **D8 (neuve) — L'issue ne se ferme qu'avec la campagne** ; si la campagne n'a pas pu tourner avant la coupure, la story reste `review` et l'orchestrateur le dit : **ne jamais déclarer « vert en 2027 » sur la lecture**.

## Critères d'acceptation

1. **AC1 — Les onze rouges sont verts.** `KESH_TEST_INSTANT=2026-03-10T23:30:00Z scripts/test-fast.sh --ci` : les onze tests du tableau passent, **sauf `s671_a_reissue_at_lower_fees_replaces_the_level`** si son remède exige de toucher l'horodatage de la production : il reste alors **nommément** dans l'exception (a) de `docs/testing.md:119`, avec sa raison (envoi horodaté à l'heure réelle). **Règle unique de fermeture de #1125** : l'issue se ferme quand les AC2 à AC5 (campagne) sont verts et que les dix autres tests passent sous l'instant antérieur ; le test exclu **n'empêche pas la fermeture** (il est vert sous tous les instants de la campagne), mais sa raison s'écrit au Change Log et à `docs/testing.md:119`. Tout autre test qui ne se corrige pas sans toucher la production ouvre une issue (D5) et se nomme de même. Un instant antérieur au 2026-01-01 ou postérieur au 2029-12-31 n'est pas visé (exercice de la base de dev 2020-2030).
2. **AC2 — La suite Rust, verte sous 2027** : `KESH_TEST_INSTANT=2027-01-04T10:00:00Z`, `…=2026-12-31T23:30:00Z` et `…=2029-06-15T10:00:00Z` avec `scripts/test-fast.sh --ci` : 0 échec aux rouges de charge nommés près. Les **53 fichiers Rust ajoutés depuis `v0.18.0` qui portent `\b2026\b`** se jouent **d'abord** par un filtre nommé (`-E 'binary(…) | …'`), avec la **sonde du filtre** de la 73-2a (AC3 : `cargo nextest list --message-format json -E '<filtre>'`, nombre de tests non nul par binaire, écrit au journal) ; leur verdict, fichier par fichier, s'écrit au Change Log. Journaux : `kesh-gate-logs/e1071/`.
3. **AC3 — nextest sous horloge de processus** (`faketime '@2027-01-04 11:00:00'`, recette de `docs/testing.md:124-134`, cargo à l'heure réelle, borné par `timeout`) : les seuls rouges sont les **six** de la famille faketime connue ; tout autre rouge se classe.
4. **AC4 — Vitest sous 2027** : `scripts/date-decalee.mjs` versé (D7) ; sonde positive d'abord (2027 avec `KESH_TEST_INSTANT_JS`, 2026 sans), puis `npm run test:unit` sous `NODE_OPTIONS="--import $PWD/scripts/date-decalee.mjs"` (chemin absolu), sous `mem-guard` : 0 échec ; un test rouge se corrige par `pinClock`, non par une date plus lointaine. Les 96 fichiers frontend ajoutés portant `\b2026\b` sont nommés, leur verdict écrit.
5. **AC5 — Playwright sous 2027** *(angle mort de la KF-029 corrigé, V4-1)* : la sonde `horloge-sonde.spec.ts` (avec `KESH_SONDE_JOUR_ATTENDU=2027-01-04`), la spec témoin `supplier-invoice-draft-cycle.spec.ts` **seule d'abord**, puis l'E2E complet, serveur et runner sous `faketime` ; les seuls rouges sont les échecs attendus (§ *Les échecs attendus*, KF-029) plus `audit-log.spec.ts:56`. La comparaison à l'heure réelle, test par test et message par message, et ses **recettes copiées et adaptées** (`kesh-gate-logs/e36-7/e2e-36-7a.sh`, `ac4-36-7a.sh`, câblées sur un autre worktree, port et base : **à copier sous `e1071/` et adapter avant tout lancement**, le `mkdir` de la recette crée un dossier hors du worktree) sont celles de l'AC5 de la 73-2a. **Angle mort assumé, à écrire tel quel au Change Log** : un test déjà rouge à l'heure réelle s'arrête à son premier échec, et ce qui le suit n'est exercé par aucun des deux runs ; c'est le cas des sept tests de la KF-029 (#97), dont `onboarding-path-b.spec.ts:65` et `:92` et `onboarding.spec.ts`, où la finalisation crée le premier exercice à l'année du jour. Ce chemin n'est **pas** exercé de bout en bout sous 2027 ; il n'est **pas** couvert par l'AC2 : `fiscal_years_e2e::path_b_finalize_…` monte son propre instant fixe et attend « Exercice 2026 » (`fiscal_years_e2e.rs:1115-1121`), la variable n'y change rien. Seule la mutation « site 17 lit l'horloge injectée » le met à l'épreuve ; sur les sept tests, seuls les trois `onboarding*.spec.ts` portent une date.
6. **AC6 — Aucune ligne de production ne bouge** : `git diff --stat origin/epic/107-nettoyage-0270...HEAD -- 'crates/*/src/*' 'frontend/src'` ne nomme que des fichiers de test ou un bloc `#[cfg(test)]` (exceptions (b), (c) de `docs/testing.md:119`) ; `scripts/date-decalee.mjs` est de l'outillage de test.
7. **AC7 — Les docs disent vrai** : `docs/testing.md:119` n'annonce plus l'exception (a) (ou la réduit aux seuls tests non corrigibles, nommés) ; `:121` nomme les instants rejoués et **la date du rejeu** ; `:135` renvoie à `scripts/date-decalee.mjs` et donne la commande entière ; la phrase « ces recettes ne sont pas outillées dans le dépôt » (choix C-36-7-4) se réécrit.
8. **AC8 — Les gardes sont intactes** : `date_du_jour_garde.rs` et `local-date-guard.test.ts` verts sans retouche de leurs listes closes.

## Tâches (tests d'abord)

1. **Étape 0** : brancher depuis `epic/107-nettoyage-0270` (`story/107-1-tests-dates-2027`) ; relire `docs/testing.md:119-135` ; **rejouer les onze rouges de départ** sous l'instant antérieur (le rouge avant le correctif est la preuve de la tâche 4) ; relire au code chaque numéro de ce document ; recalculer les populations ; lire la raison de chacun des 22 `#[ignore]` ; noter si `origin/epic/101-corrections-0270` ou `origin/pr-1997` est déjà dans `main` (leurs 42 et 128 fichiers de test entrent alors dans la campagne).
2. **Verser `scripts/date-decalee.mjs`** (D7) avant l'AC4 : en-tête réécrit (usage, variable, limites, plus de « hors dépôt »), sonde positive journalisée ; copier et adapter les deux recettes sous `kesh-gate-logs/e1071/`.
3. **Campagne 2027** (une commande lourde à la fois, sous `flock` et `mem-guard`) : fichiers ajoutés depuis `v0.18.0` ; suite Rust sous les trois instants ; nextest sous faketime ; Vitest ; E2E. Journaux classés rouge par rouge.
4. **Corriger les onze montages** (D1) par un patch par fichier, chaque patch suivi de son test sous l'instant antérieur **et** sous 2027 ; corriger les rouges de test trouvés à la tâche 3 ; ouvrir en issue tout défaut de production (D5).
5. **Documentation** : `docs/testing.md` (AC7).
6. **Gates** : `scripts/test-fast.sh --ci` à l'heure réelle et sous les instants de l'AC1 et de l'AC2, `scripts/gate-ci.sh` sur la place, `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; E2E complet à l'heure réelle au dernier commit de code, puis la campagne E2E (AC5). `kesh-db` n'a que des tests touchés : gate complet dès le premier patch de `supplier_invoices_draft.rs`.

## Mutations

Les « mutations » d'une story de tests sont les **retours en arrière** qui doivent refaire rougir le test sous l'instant antérieur :

- **M1** à **M11** : pour chacun des onze tests, remettre la date fixe d'origine → rouge sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z` (le rouge est le *même* que celui du départ, journalisé à la tâche 1). **La preuve de M1 à M11 est le journal de la tâche 1 (rouge de départ) et le vert de la tâche 4 sur le même binaire** ; la date d'origine ne se rejoue pas : aucune passe ne la cherche ailleurs.
- **M12** : retirer le décalage de `scripts/date-decalee.mjs` (rendre `Date.now()` réel) → la sonde positive de l'AC4 rend 2026 au lieu de 2027.
- **M13** : un filtre nextest qui ne nomme aucun test (un nom de binaire faux) → la sonde du filtre (AC2) rend 0 et la tâche s'arrête.

## Modules touchés (règle de splitting)

**Aucun module au sens du CLAUDE.md** (aucun crate ni domaine du frontend dont le code de production change). Arborescences de tests : `kesh-api/tests` (huit fichiers), `kesh-db/tests` (un fichier), d'autres que la campagne fait rougir ; `scripts/` ; `docs/testing.md`. Le seuil de cinq n'est pas le signal ; le signal est le **volume** de la campagne, tenu par sa réserve : si la campagne trouve plus de quinze fichiers à corriger, l'orchestrateur sort les rouges au-delà vers la v0.27.1 et le dit au Change Log, la 107-1 gardant les onze et les rouges de 2027 (l'échéance).

## Manuel

**Aucun contrôle visible, aucune règle visible.** Le manuel (`docs/manual/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ne parle pas des tests : le grep de la valeur `2026` du manuel ne se rattache à aucune règle de cette story ; **la tâche « manuel » est de le constater au grep, non de le supposer**. La documentation de l'outillage est `docs/testing.md` (AC7).

## Angles morts assumés

- **`s671_a_reissue_at_lower_fees_replaces_the_level`** : rouge sous tout instant **antérieur à l'heure réelle** (celui de l'AC1, `2026-03-10T23:30:00Z`, cité à `docs/testing.md:119`), parce que l'envoi par courriel est horodaté à l'heure réelle et que le rappel manuel, daté de l'horloge de test, le précède. **Vert sous les instants de la campagne** (postérieurs à l'heure réelle). Si le correctif ne peut se faire côté test (date de rappel dérivée du jour **réel** de l'envoi), il reste dans l'exception (a), **nommé**, avec la raison, et **n'empêche pas de fermer #1125** (règle unique : AC1).
- Les angles morts de l'inventaire ci-dessus (MariaDB, `#[ignore]`, instants non rejoués, jugement par le serveur).
- **Hors périmètre** : les sept mutations de #1127 (Story 73-2b, `done`). *(L'aperçu de numérotation de `supplier-internal-number.spec.ts` n'est plus un cas à part : #1196 est close et la spec lit `todayInZurich()` à `:242` ; elle entre dans la campagne comme les autres.)*

## Notes de version

*Modifié* — Les tests de Kesh restent verts après le 31 décembre 2026 et sous tout instant de test de 2026 à 2029. Aucun changement pour l'utilisateur. (refs #1125)

## Dev Notes

- **Ressources (valeurs écrites, V1-4 et V4-2 ; l'orchestrateur ne les change qu'en le disant au lancement)** : clé courte `1071` ; **port du serveur de test `3107`** ; **bases `kesh_1071` et `kesh_e2e_1071`** ; conteneur `kesh-mariadb-dev` (port `3306`), voie « base et Rust » de `docs/agents-orchestration.md` § 5.1 ; `TMPDIR=/tmp/kesh-1071` ; prise `flock /tmp/station-heavy.lock flock /home/gcorbaz/devel/kesh-gate-logs/.gate.lock scripts/mem-guard.sh …` ; MariaDB de dev partagé, jamais redémarré ni recréé par l'agent. La voie 2 (`kesh-mariadb-dev2`, `3307`, `.gate-base2.lock`) ne s'emploie que si l'orchestrateur la désigne. **Les recettes copiées de la 36-7a (`e2e-36-7a.sh`, `ac4-36-7a.sh`) ne gardent aucune de ses valeurs** (`kesh-36-7`, `3367`, `kesh_e367`, `kesh_e2e_e367`, `.gate-base2.lock`, `/tmp/kesh-voie2`) : elles se copient sous `e1071/`, s'adaptent à ces valeurs **avant** l'AC2, et l'en-tête du journal les nomme. E2E : `KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8`. Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e1071/`.
- **Faketime** : ni `cargo` ni `rustc` ne tournent sous faketime (blocage constaté le 2026-11-16) ; l'archive nextest se construit à l'heure réelle, `cargo-nextest` est appelé directement, `timeout` obligatoire.
- **Axes de la revue (à nommer dans chaque prompt de passe)** : chaque correctif contre `docs/testing.md:121` ; la sonde positive de chaque famille ; la propagation (grep de la **valeur** `\b2026\b` sur les tests touchés, du jeton `KF-2026` et de `2027-01-01`) ; l'absence de toute ligne de production ; **le manuel**, PDF compris (le grep doit le **confirmer**) ; axes exercés et non exercés déclarés.

## Change Log

- 2026-12-16 — Fiche rédigée (Opus 5.5), reprise de la 73-2a rejouée contre `main` à `9d8340f3d` : sites de l'issue réfutés (36-7a), **onze** tests rouges sous instant antérieur (et non neuf), campagne 2027 jamais rejouée depuis le 2026-11-16 ; lignes à relire à l'étape 0 pour quatre tests.
- 2026-12-16 — **Validation P1 (Opus) : 0 CRITICAL / 0 HIGH / 2 MEDIUM / 3 LOW, tous remédiés ; décisions de Guy** (Q2 : campagne rejouée sur l'arbre intégré de la branche de release ; Q5 : pas de garde statique). V1-1 : la 73-2a n'a eu que P1 à P4, la P4 a rendu deux MEDIUM (V4-1 angle mort KF-029, V4-2 ressources) et déclaré le recyclage ; la 107-1 n'hérite d'aucune validation, sa boucle est celle-ci, et traite ces deux MEDIUM (AC5, *Dev Notes*) ; l'en-tête de la 73-2a (`Status: drafted`) est hors périmètre de la story. V1-2 : prémisse relue (`docs/testing.md:119` cite l'instant de l'AC1, non ceux de la campagne) ; angle mort réécrit, règle unique de fermeture de #1125 à l'AC1. V1-3 : mention de #1196 réécrite (close ; la spec lit `todayInZurich()`). V1-4 : ressources écrites. V1-5 : preuve de M1 à M11 nommée.
