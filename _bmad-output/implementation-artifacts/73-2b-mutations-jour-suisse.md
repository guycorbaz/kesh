# Story 73-2b : les mutations de la 35-5a se jouent à chaque site, la nuit du jour suisse (#1127)

Status: review

<!-- Fille de `73-2-tests-dates-2026.md` (découpée le 2026-12-01 : règle de splitting préventif, la validation recycle ; signal déclaré au Project Lead). Reprend **#1127 entière** de la mère : les sept mutations sur les sites 1, 2, 3, 4, 7, 8 et 17 de la 35-5a, chacune tuée par un test nommé ; AC8 et AC9 (AC10 et AC12 valent aussi pour elle), tâches 1, 5 et 7. Épic : `planning-artifacts/epic-73-corrections-suite.md`. Clé `sprint-status.yaml` : `73-2b-mutations-jour-suisse`. Fiche sœur : `73-2a-tests-dates-2027.md` (#1125 entière). Les constats, décisions, critères, tests, mutations et l'historique des validations P1 à P4 ci-dessous sont ceux de la mère, à l'identique pour ce qui concerne #1127 ; la numérotation des AC, des décisions et des mutations de la mère est conservée (pas de renumérotation) pour que les renvois restent valables. Ressources de cette fille : port **3734**, bases **`kesh_734`** et **`kesh_e2e_734`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e734/`. -->

*Fiche mère rédigée le 2026-12-01 par un agent de rédaction (`bmad-create-story`), code lu sur `main` à `cf05d21f1`, sans
exécuter ni `cargo`, ni `docker`, ni `curl`, ni `faketime` : tout ce qui suit est établi à la lecture ; ce qui demande
une exécution est prescrit au développement et nommé comme tel. Epic 73
(`_bmad-output/planning-artifacts/epic-73-corrections-suite.md`), priorité P3, **sans échéance réelle** (contrairement
à #1125). Release visée : celle du vendredi 2026-12-04 si prête au point du jeudi soir, sinon la release intermédiaire
suivante. Aucune migration, aucune ligne de code de production.*

*Validation P5 (2026-12-01, Opus, sur cette fille) : 0/0/2/4 remédiée, voir § *Validation P5*. *Validation P6 (2026-12-01, Sonnet, ciblée sur `e5612f168`) : 0/0/0/0, voir § *Validation P6 (ciblée)* ; statut `ready-for-dev`.*

*Validation P3 (2026-12-01, Opus) : 0/0/4/3 remédiée, plus la décision D7 du Project Lead (préchargement Vitest versé
sous `scripts/`, portée par la 73-2a), voir § *Validation P3*.*

*Validation P4 (2026-12-01, Sonnet) : 0/0/2/3 remédiée, voir § *Validation P4* ; recyclage constaté, signal de
splitting déclaré ; P5 à lancer.*

*Validation P2 (2026-12-01, Sonnet) : 0/0/2/5 remédiée, voir § *Validation P2*.*

*Validation P1 (2026-12-01, contexte frais) : sites relus sur `main` à `0865ab9f7` (deux commits après `cf05d21f1`, qui ne
touchent aucun des fichiers de test cités ici, `wise_reconciliation_e2e.rs` excepté) ; corrections portées dans le texte,
détail en § *Validation P1*.*

## Story

En tant que mainteneur de Kesh, je veux que chaque site de la 35-5a qui lit la date du jour soit tué par sa propre
mutation, afin que #1127 se ferme sur une preuve exécutée, et non sur une lecture. *(La première moitié de la story de
la mère, « la suite entière reste verte le 1er janvier 2027 » (#1125), est portée par la fille sœur
`73-2a-tests-dates-2027`.)*

## Constats lus sur `main` (`cf05d21f1`)

### #1127 : les mutations d'un seul site

Constat de la 35-5a (`35-5a-date-du-jour-horloge.md`, § *LOW non traités*, A4). Les tests d'AC2 (solde d'ouverture) et
d'AC3 (contre-passation et annulations) enchaînent plusieurs sites qui lisent la date du jour ; **M3** (« un site qui lit
`Utc::now()` ») n'a été jouée que sur `journal_entries.rs` et **M7** (« la contre-passation de l'annulation relit
l'horloge ») que sur l'annulation du règlement d'une facture client (`invoice_settlements_write.rs`,
`ac3_annulation_d_un_reglement_client_la_nuit`). Pour les autres, la couverture est « établie par lecture ».

*(Corrigé par la validation P1 : la liste des sites mêlait des sites de la 35-5b et des gestes qui ne lisent plus le jour.)*
Les sites de #1127 sont les **sites 35-5a** de la fiche `35-5a-date-du-jour-horloge.md` (§ *Ce qui se lit au code*,
sites 1 à 8 et 17). Relus sur `main` à `0865ab9f7` :

| Site 35-5a | Lecture du jour aujourd'hui | Statut pour #1127 |
|---|---|---|
| 1 — solde d'ouverture à la création d'un compte | `routes/bank_accounts.rs:1433` (`OpeningRequest.today`) | **à muter** |
| 2 — solde d'ouverture d'un compte existant | `routes/bank_accounts.rs:1708` | **à muter** |
| 3 — statut du complément | `routes/opening_balances.rs:284` | **à muter** |
| 4 — date du complément | `routes/opening_balances.rs:684` | **à muter** |
| 5 — contre-passation directe (`ReversalDating::Today`) | `routes/journal_entries.rs:577` → `kesh-db` `journal_entries::reverse` (`CancellationDating::Today`, `:4010`) | **déjà jouée** (M3 de la 35-5a) ; ne se rejoue pas |
| 6 — rang 5 de `settlement_cancellation.rs` (exercice ouvert au jour d'annulation) | bras `CancellationDating::Today` (`:244-245`) | **sans objet** : inatteignable en production depuis la Story 63-1 (doc-comment `:67-73`, `:110-113`) ; retrait suivi par #1759 |
| 7 — `lock_books` | lu par `routes/companies.rs:711`, comparé à `companies.rs:1202` (`kesh-db`) | **à muter** (M4 de la 35-5a jouée sur `ac4_verrouiller_jusqu_a_hier_la_nuit` seul : recompter) |
| 8 — `unlock_books` | lu par `routes/companies.rs:732`, comparé à `companies.rs:1290` | **à muter** |
| 17 — année du premier exercice (chemin B) | `routes/onboarding.rs:1048` | **à muter** |

Les **annulations** (règlement client et fournisseur, facture fournisseur, rapprochement) **ne lisent plus le jour** :
datées de l'origine (`CancellationDating::OriginDate`) depuis la Story 53-6a (#1674, rapprochement) et la Story 63-1
(#1752, #1753, #1754, gestes depuis la fiche). Les tests le disent eux-mêmes (`jour_suisse_nuit_e2e.rs:661`, `:683`,
`:701-702`, « ne tue plus M7 de la 35-5a0 » ; `:735-737` pour le rapprochement, Story 53-6a) ; en production, `CancellationDating::Today(` n'est plus passé
que par `journal_entries::reverse` (`journal_entries.rs:4010` ; `:4940`, `:6882` sont dans le `mod tests` ouvert à
`:4087`). **M7 n'a donc plus aucun site à muter** : elle est sans objet, non « à jouer ». `routes/bank_accounts.rs:2323`
(`closedOn`, site 11) et `routes/onboarding.rs:271` (`seed_demo`, site 26) sont des sites **35-5b**, hors de #1127.

Les tests (`crates/kesh-api/tests/jour_suisse_nuit_e2e.rs`) : `ac2_solde_d_ouverture_la_nuit_du_nouvel_an` `:565` (sites
1 à 4), `ac3_contre_passation_la_nuit_du_nouvel_an` `:641` (site 5), `ac4_verrouiller_jusqu_a_hier_la_nuit` `:903`,
`…_une_nuit_d_ete` `:911`, `ac4_lever_le_verrou_jusqu_a_hier_la_nuit` `:919` (sites 7, 8) ; pour le site 17,
`fiscal_years_e2e.rs` `path_b_finalize_a_minuit_le_1er_janvier_cree_l_exercice_suisse` `:1115` (confirmé par la
validation P5 : `finalize` sans corps, `premier_exercice` prend l'année de `aujourd_hui`, `onboarding.rs:961`).
**Ce qui manque** : un rouge de départ relevé **à chaque** assertion de ces tests, et une mutation par site restant (1, 2,
3, 4, 7, 8, 17), tuée par une assertion nommée.

## Décisions

- **D5 — Une issue pour ce qui sort du lot** : un défaut de **production** révélé par la campagne (comme #1208, #1209,
  #1210 le furent par la 36-7a) s'ouvre en issue, ne se corrige pas ici ; un rouge de test sans rapport avec l'année
  (famille de faketime) se classe, ne se corrige pas. *(Pour la 73-2b : un site dont la mutation ne rougit pas se dit,
  AC8 ; un défaut de production révélé par une mutation s'ouvre en issue.)*

Les décisions D1 à D4, D6 et D7 de la mère portent sur #1125 : elles sont dans `73-2a-tests-dates-2027.md`, la
numérotation conservée.

## Critères d'acceptation

*(La numérotation de la mère est conservée : AC1 à AC7, AC11 portent sur #1125 et sont dans la 73-2a.)*

8. **AC8 — Les mutations de la 35-5a à chaque site restant (#1127).** Pour chaque ligne de § *Les mutations à jouer*
   (sites 1, 2, 3, 4, 7, 8, 17), la mutation (repasser au jour UTC) est jouée **et tuée par une assertion nommée**,
   journal `kesh-gate-logs/e734/mut/M<n>.log`. Un site dont la mutation ne rougit pas se dit : test muet, ou équivalent
   constaté (raison lue), jamais déclaré par simple lecture. Les sites 5 (déjà joué), 6 et M7 (sans objet depuis les
   Stories 53-6a et 63-1) s'écrivent au Change Log avec leur preuve (journal d'origine ; lignes de code citées).
9. **AC9 — Le rouge de départ de chaque assertion de #1127** est relevé. *Réécrit par la validation P5* : un test Rust
   s'arrête à sa première assertion fausse, si bien que M1 (`jour_suisse` rend le jour UTC) ne montre que **la
   première** ; le rouge de chaque assertion suivante vient des mutations **par site** de l'AC8, une à la fois. Le
   relevé est un tableau « assertion (fichier:ligne) → mutation qui la fait rougir (journal) », qui couvre, pour
   `ac2_solde_d_ouverture_la_nuit_du_nouvel_an`, `ac3_contre_passation_la_nuit_du_nouvel_an` (site 5 : journal de la
   35-5a), les trois tests `ac4_*` du verrou et le test du site 17, **chaque assertion qui porte une date ou un
   exercice** ; M1 s'y joue une fois en plus, sa première assertion rouge notée par test. Une assertion qu'aucune mutation
   au jour UTC ne peut faire rougir s'y écrit avec sa raison (les refus de borne, § *Les mutations à jouer*). Les tests
   `ac3_annulation_*` n'en font pas partie : ils ne jugent plus le jour.
10. **AC10 — Aucune ligne de production ne bouge** : `git diff --stat origin/main...HEAD -- 'crates/*/src/*'
    'crates/*/src/**' 'frontend/src'` ne contient que des fichiers de test (`*.test.ts`, `pin-clock.test-helper.ts`) ;
    **seule exception**, un rouge d'un `mod tests` de `crates/*/src` (exceptions (b) et (c) de `docs/testing.md:119`) :
    le diff de ce fichier ne touche alors que des lignes du bloc `#[cfg(test)]`, ce que le Change Log démontre.
    *(Valable pour les deux filles ; le passage sur `scripts/date-decalee.mjs` (D7) est propre à la 73-2a. Pour la
    73-2b, qui ne touche que `crates/kesh-api/tests/`, hors de ce pathspec, le diff attendu est **vide** — précisé par
    la validation P5.)*
11. **AC11 — (#1125) portée par la 73-2a** (`docs/testing.md`).
12. **AC12 — La garde est intacte** : `date_du_jour_garde.rs` et `local-date-guard.test.ts` verts sans retouche de
    leurs listes closes. *(Valable pour les deux filles.)*

## Les mutations à jouer (#1127)

Chaque mutation s'applique à **un site de production**, sur un arbre propre (tout commité **avant** la mutation ;
la mutation elle-même **ne se commite jamais** — *corrigé par la validation P3* : commitée, elle ne se restaurerait pas
par `git restore --worktree`, qui reprend l'index), se restaure par `git restore --worktree -- <fichier>` puis `touch`
(binaire périmé) ; `git status --porcelain` vide après chaque restauration, écrit au journal. **L'instant est celui du test** : les tests de
`jour_suisse_nuit_e2e.rs` montent leur horloge par `monter(&pool, <instant>, …)` (la nuit où jours UTC et suisse diffèrent)
et `path_b_finalize_…` par `spawn_app_a(pool, Some(instant))` ; `KESH_TEST_INSTANT` n'y change rien. La mutation
remplace, **à la ligne de la route seulement**, `state.horloge.aujourd_hui()` par
`state.horloge.maintenant().date_naive()` (le jour UTC de l'instant du test). *Précisé par la validation P5* :

- **Pas `chrono::Utc::now()`** (forme de la 35-5a, `kesh-gate-logs/e355a/mut/M3.log`, `M4.log`) : l'horloge réelle
  (décembre 2026) ne rejoue pas la nuit du test, et un test peut rougir pour une autre raison que le jour.
- **Pas la comparaison de `kesh-db`** (`companies.rs:1202`, `:1290`) : elle compare un `aujourd_hui` reçu en paramètre
  et ne lit aucune horloge ; la muter ne dit rien de la lecture du jour par la route.
- **La garde rougit par construction** : `\.date_naive\s*\(` est une de ses formes (`date_du_jour_garde.rs:137`).
  Ses rouges (`inventaire_des_dates_du_jour` et les sondes) ne comptent **pas** comme mise à mort : le filtre de la
  mutation est `binary(jour_suisse_nuit_e2e) | binary(fiscal_years_e2e)`, et le journal cite la ligne de la
  **panique de l'assertion nommée** au tableau. La garde se rejoue verte après restauration (AC12).
- Restauration : `git restore --worktree -- <fichier>` (équivalent de `git checkout -- <fichier>`), puis `touch
  <fichier>`, puis `git status --porcelain` vide, au journal.

*(Réécrit par la validation P1 : M3-f, M7-a à M7-d retirés, M3-g scindé ; voir § *#1127*.)*

| M | Site 35-5a muté (relu à `0865ab9f7`, à relire à l'étape 0) | Mutation | Test qui la tue (attendu) |
|---|---|---|---|
| M3-a | 1 — `routes/bank_accounts.rs:1433`, création d'un compte avec solde d'ouverture | `state.horloge.aujourd_hui()` → `state.horloge.maintenant().date_naive()` | `ac2_solde_d_ouverture_la_nuit_du_nouvel_an` (`:565`), `entryDate` du compte créé, `:594` (obtenu `2025-12-31`, attendu `2026-01-01`) |
| M3-b | 2 — `routes/bank_accounts.rs:1708`, solde d'ouverture d'un compte existant | idem | idem, `entryDate` du second appel, `:608` |
| M3-c | 3 — `routes/opening_balances.rs:284`, statut du complément | idem | idem, `complementDate`, `:614` (branche (b) `TODAY` sur `2025-12-31`, exercice 2025 ouvert : `decide_date`, `opening_complement.rs`) |
| M3-d | 4 — `routes/opening_balances.rs:684`, complément (`POST /complete`) | idem | idem, date et exercice de l'écriture du complément, `:627` |
| M3-e | 17 — `routes/onboarding.rs:1048`, année du premier exercice | idem | `fiscal_years_e2e.rs::path_b_finalize_a_minuit_le_1er_janvier_cree_l_exercice_suisse` (`:1115`), `list[0].name == "Exercice 2026"`, `:1143` |
| M4-a | 7 — `lock_books`, `routes/companies.rs:711` | idem | `ac4_verrouiller_jusqu_a_hier_la_nuit` (`:903`) et `…_une_nuit_d_ete` (`:911`), l'acceptation de la veille, `:893` (au jour UTC, la veille suisse égale le jour : refusée). M4 de la 35-5a a muté le même site sous la forme `Utc::now()` (`e355a/mut/M4.log`) : M4-a se joue sous la forme de l'horloge et cite ce journal |
| M4-b | 8 — `unlock_books`, `routes/companies.rs:732` | idem | `ac4_lever_le_verrou_jusqu_a_hier_la_nuit` (`:919`), l'acceptation de la cible `2026-03-10`, `:939` |

*Les assertions de refus (`assert_borne_refusee`, `:885`, `:937`) ne peuvent pas rougir sous le jour UTC* : la nuit,
le jour UTC est la veille du jour suisse, et une borne au jour suisse reste refusée. Elles s'écrivent au tableau de
l'AC9 avec cette raison, non comme « muettes ».

**Ne se jouent pas, et s'écrivent au Change Log avec leur preuve** : M3 sur le site 5 (jouée par la 35-5a, journal
d'origine cité) ; le rang 5 du site 6 (inatteignable en production depuis la 63-1, #1759) ; M7 sur toute annulation (aucune
ne lit plus le jour depuis les Stories 53-6a et 63-1 ; preuve : `grep -rn 'CancellationDating::Today(' crates/*/src`,
qui rend hors `mod tests` **une seule construction**, `journal_entries.rs:4010`, et deux bras de `match` qui n'en
construisent pas — `journal_entries.rs:3214` (`From<CancellationDating> for ReversalDating`) et
`settlement_cancellation.rs:244` (rang 5, #1759) ; *précisé par la validation P3*, le grep rendant trois sites et non un).

## Tests à écrire, et la preuve du rouge

La story **ajoute zéro test de production** ; si une
assertion manque à un site de #1127 (une mutation qui reste verte), un test s'ajoute dans
`jour_suisse_nuit_e2e.rs` (`ac2_…` pour les sites 1 à 4, `ac4_…` pour les sites 7 et 8) ou dans `fiscal_years_e2e.rs`
(site 17), rouge d'abord, avec l'assertion qui tue la mutation.

- **Sonde positive du harnais** : un grep « vide » sur une famille corrigée éveille le soupçon (§ *Propagation
  post-patch* du `CLAUDE.md`).
- **Rouge de départ, #1127** : pour chaque test de l'AC9, le tableau « assertion → mutation qui la fait rougir » au
  Change Log ; M1 (jour UTC partout) ne montre que la première assertion de chaque test, les suivantes se prouvent par
  les mutations par site (AC9, réécrite par la validation P5).

## Tâches

*(Numérotation de la mère conservée : les tâches 2, 3, 4, 6 et 6-bis portent sur #1125 et sont dans la 73-2a.)*

1. **Étape 0** : brancher depuis `main` ; relire au code les numéros de ligne des sites de production et des tests
   tueurs (§ *Constats*) et corriger la fiche si l'un a bougé ; rejouer les rouges de départ (AC9). Si la 73-2a a trouvé
   un rouge dans `jour_suisse_nuit_e2e.rs`, partir de la 73-2a fusionnée.
5. Mutations de #1127 (AC8, AC9) ; ajouter l'assertion qui manque, le cas échéant.
7. Gates (§ *Dev Notes*) → `Status: review`, Dev Agent Record, prompt de la revue P1 de la story, recette visuelle
   sans objet (aucun contrôle visible touché).

## Note de version

*Modifié* — Les mutations qui garantissent le jour de Zurich la nuit sont jouées à chaque site. Aucun changement pour
l'utilisateur. (refs #1127)

## Dev Notes

### Hors périmètre

- La correction d'un défaut de **production** révélé par une mutation : issue séparée (D5).
- Les tests datés de 2026 et la campagne sous 2027 (#1125) : fille sœur `73-2a-tests-dates-2027`.
- Le retrait du rang 5 inatteignable de `settlement_cancellation.rs` : #1759.

### Modules touchés (règle de splitting)

**Aucun module au sens du `CLAUDE.md`** : la 73-2b ne change aucun code de production. Arborescence de tests touchée :
`kesh-api/tests` (`jour_suisse_nuit_e2e.rs`, `fiscal_years_e2e.rs`, seulement si une assertion manque). Les mutations
touchent le code de production **le temps de leur exécution seulement** et ne se commitent jamais.

**Découpage exécuté le 2026-12-01** (la validation P4 constate le recyclage ; signal déclaré au Project Lead ; la coupe
de réserve de la mère est appliquée par l'orchestrateur) : cette fille est la **73-2b = #1127 entière** ; la 73-2a porte
#1125 entière. Aucune issue ne se partage. Fichier commun possible : `jour_suisse_nuit_e2e.rs`, seulement si la campagne
de la 73-2a y trouve un rouge (la 73-2b part alors de la 73-2a fusionnée). AC10 et AC12 valent pour les deux.

### Fichiers communs

`jour_suisse_nuit_e2e.rs` avec la 73-2a (voir ci-dessus).

### Ressources réservées

- **Port du serveur de test : `3734`** ; **bases `kesh_734` et `kesh_e2e_734`** (clé courte `734`) ; MariaDB de dev
  partagé, jamais redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 2). **Place retenue** : conteneur
  `kesh-mariadb-dev` (port `3306`), voie « base et Rust » de `docs/agents-orchestration.md` § 5.1 (prise
  `flock /tmp/station-heavy.lock flock <kesh-gate-logs>/.gate.lock scripts/mem-guard.sh …`), `TMPDIR` propre
  `/tmp/kesh-734` ; la voie 2 (`kesh-mariadb-dev2`, `3307`, `.gate-base2.lock`) n'est employée que si l'orchestrateur la
  désigne au lancement, et l'en-tête du journal nomme celle qui l'a été.
- Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e734/` (mutations dans `mut/`). Verrou de gate :
  `flock /home/gcorbaz/devel/kesh-gate-logs/.gate.lock scripts/mem-guard.sh …`.

### Gates

- Entre deux remédiations : gate ciblé (`cargo nextest run -E 'binary(<touché>)'`, fmt, clippy). **`kesh-db` touché** :
  gate complet dès le premier patch qui y touche un test.
- Passage en `review` : `scripts/test-fast.sh --ci` à l'heure réelle, `scripts/gate-ci.sh` sur la base de la place,
  `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; les mutations ne se commitent
  jamais, `git status --porcelain` vide au passage.
- Le story file n'affirme que ce qui a tourné.

### Axes de la revue (à nommer dans chaque prompt de passe)

Axes à exercer et déclarer **exercés/non exercés** : une mutation par site ; la sonde positive (un grep « vide » éveille
le soupçon) ; l'absence de toute ligne de production dans le diff ; la restauration de chaque mutation
(`git status --porcelain` vide, binaire périmé évité) ; **le manuel** (`docs/manual/`, PDF compris, aplati par
`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : aucun contrôle visible n'est touché, le grep doit le **confirmer**, non
le supposer.

## Validation P1

*2026-12-01, `bmad-create-story validate`, contexte frais (Opus), lecture seule du code : ni `cargo`, ni `faketime`, ni
`docker`, ni commande `gh` qui écrit. Code lu sur `main` à `0865ab9f7` et sur la tête de la branche (`cf05d21f1` pour le
code) ; branche de la 71-2a lue à `origin/story/71-2a-textes-titres-coque`.*

**Décompte : 0 CRITICAL, 2 HIGH, 3 MEDIUM, 4 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V1-1 | HIGH | Le « rouge réel au 2027-01-01 » de `supplier-internal-number.spec.ts:241` n'en est pas un : sur `main`, l'aperçu est figé sur 2026 dans le code de production, la spec est verte en 2027. L'ancienne AC7 (spec à l'année du jour) aurait **créé** ce rouge, et un conflit avec la 71-2a, qui corrige aperçu et spec ensemble (#1196). | `+page.svelte:215`, `:229`, `:236` sur `main` ; `+page.svelte:43`, spec `:241-243` sur la branche de la 71-2a (`177ad1584`) | § *Constats* réécrit ; AC7 réécrite (fichier non touché) ; tâches 1 et 3, tableau de classement, Hors périmètre |
| V1-2 | HIGH | Le tableau des mutations de #1127 était périmé : depuis les Stories 53-6a et 63-1, aucune annulation ne lit plus le jour (M7-a à M7-c sans objet, les tests le disent) ; le rang 5 (M3-f) est inatteignable en production (#1759) ; M7-d confondait la contre-passation directe (site 5, M3 déjà jouée) avec M7 ; `bank_accounts.rs:2323` et `onboarding.rs:271` sont des sites 35-5b, hors de #1127 ; `unlock_books` n'était pas distingué de `lock_books`. | `settlement_cancellation.rs:67-73`, `:110-113` ; `jour_suisse_nuit_e2e.rs:661`, `:683`, `:701-702`, `:735-737` ; `CancellationDating::Today(` hors tests seulement à `journal_entries.rs:4010` ; fiche 35-5a, tableau des sites | § *#1127* (tableau des sites 1-8 et 17), § *Les mutations à jouer* (sept lignes : sites 1, 2, 3, 4, 7, 8, 17), AC8, AC9 |
| V1-3 | MEDIUM | L'« inventaire clos » est une liste de formes (littéral **et** lecture du jour dans le fichier), non l'ensemble clos des sites qui ne résolvent pas : le juge du jour est le plus souvent le serveur. Décomptes non reproductibles (commandes absentes) ; angles morts non nommés. | contre-exemple `supplier-invoice-draft-cycle.spec.ts` (`:522`, sans lecture du jour) ; 21 `#[ignore]` ; recomptes 133/85, 28/26/19, 28 dont 5 | section retitrée, ensemble clos = rouges de la campagne, commandes et chiffres écrits, trois angles morts assumés |
| V1-4 | MEDIUM | « 17 fichiers postérieurs à la campagne » : 20 fichiers ajoutés depuis `v0.18.0` passent le même filtre (trois omis), 35 ajoutés portent un littéral, 81 modifiés portent aussi des tests jamais joués sous 2027. | `git diff --diff-filter=A/M v0.18.0 HEAD` (commandes en § *Constats*) | paragraphe réécrit, AC3 par commande |
| V1-5 | MEDIUM | AC4 ne désignait pas le préchargement : il existe hors dépôt (`kesh-gate-logs/e36-7/date-decalee-36-7.mjs`) et lit `KESH_TEST_INSTANT_JS`, non `KESH_TEST_INSTANT` ; écrit d'après la fiche, un préchargement neuf pouvait rester sans effet, et le tableau disait Vitest « non joué » par la 36-7a, alors qu'il l'a été (3 709 verts). | `date-decalee-36-7.mjs:5`, `ac6-vitest-A2027.log` | AC4 nomme le fichier, la variable, `mem-guard` et une sonde positive ; tableau corrigé |
| V1-6 | LOW | « Cinq modules, borne atteinte » : des fichiers de test ne font pas un module au sens du `CLAUDE.md`. | `CLAUDE.md` § *La passe ciblée* | § *Modules touchés* réécrit ; déclaration de découpage gardée, sur le volume et l'échéance |
| V1-7 | LOW | Renvoi à une section « § *Méthode de preuve* » qui n'existe pas. | grep de la fiche | renvoi à D2 et D3 |
| V1-8 | LOW | Lignes des neuf tests de l'instant antérieur absentes pour six d'entre eux ; un voisin (`…_legacy_reversal_dated_today`, `:1799`) à la même date fixe non mentionné. | lecture des huit fichiers | lignes écrites, voisin signalé, relecture à l'étape 0 gardée |
| V1-9 | LOW | AC9 exigeait un rouge « à chaque assertion », y compris celles qui ne portent aucune date (statut HTTP). | `jour_suisse_nuit_e2e.rs:641-655` | AC9 : chaque assertion qui porte une date ou un exercice |

**Vérifié sans finding** : les numéros de ligne des sites de production de #1127 sur `main` (`bank_accounts.rs:1433`,
`:1708`, `:2323`, `opening_balances.rs:284`, `:684`, `onboarding.rs:271`, `:1048`, `journal_entries.rs:577` : tous justes) ;
les lignes de `docs/testing.md` citées (`:119`, `:121`, `:123`, `:124`, `:134`, `:135`) ; `KESH_TEST_INSTANT`
(`kesh-core/src/horloge.rs:30`, `tests/support/jour.rs`), `faketime` (`/usr/bin/faketime`, libfaketime 0.9.10),
`cargo-nextest` (`~/.cargo/bin`), `pin-clock.test-helper.ts`, `common/horloge.rs`, `horloge-sonde.spec.ts` existent ;
les recettes de la 36-7a sont praticables sous `mem-guard` (archive construite sous `mem-guard`, `faketime` en dernier,
`timeout` : `kesh-gate-logs/e36-7/ac4-36-7a.sh:31-38`, `e2e-36-7a.sh:9-23`) ; les trois sites « à prouver » des imports
(`paypal_import_e2e.rs:1152`, `stripe_import_e2e.rs:1102`, `wise_import_e2e.rs:1389`) ; la reprise de la 48-5 (aucune
fiche propre, `sprint-status.yaml` : `ready-for-dev`) et de la 36-7b (`superseded`), passage de la 48-5 en `superseded`
à la clôture seulement.

**Axes exercés** : la correction du constat 71-2a (branche lue) ; l'inventaire contre le symptôme, un grep par couche
(Rust `tests/`, Vitest, E2E) refait et comparé ; les fichiers postérieurs à `v0.18.0` ; l'existence des trois mécanismes
au code, dans `docs/testing.md` et dans les journaux de la 36-7a, et leur emploi sous `mem-guard` ; les sites de #1127
contre la fiche 35-5a et le code actuel (Stories 53-6a, 63-1) ; les lignes citées ; les modules et le découpage ; la
reprise de la 48-5 et de la 36-7b.

**Axes non exercés** : aucune exécution (interdite) — ni le rejeu des neuf rouges, ni la campagne, ni les mutations : les
décomptes de rouges restent ceux de la fiche d'origine ; le contenu des 168 fichiers Vitest non épinglés et des 23 specs E2E
à littéral sans lecture du jour n'a pas été lu site par site (laissé à la campagne, D2) ; la compatibilité de `faketime`
avec `mem-guard` n'est établie que par les journaux de la 36-7a, non rejouée ; le manuel (`docs/manual/`) n'a pas été
grepé : la story ne touche aucun texte visible, l'axe revient à la revue de code.

**Verdict** : des findings HIGH et MEDIUM ont été rendus ; remédiés dans la fiche, ils appellent une **passe P2** (contexte
frais, Sonnet) avant `ready-for-dev`. Statut maintenu à `drafted`.

## Validation P2

*2026-12-01, `bmad-create-story validate`, contexte frais (Sonnet), lecture seule du code : ni `cargo`, ni `faketime`, ni
`docker`, ni commande `gh` qui écrit. Code lu à `781e4abd1` (tête de la branche ; `main` à `0865ab9f7`).*

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V2-1 | MEDIUM | Le motif `P` des commandes de population porte une apostrophe de tête (`P="'2026-…`) : sa première branche ne voit que les dates entre apostrophes SQL. Les chiffres de la P1 (133, 35, 81, 85) ne se reproduisent qu'avec elle ; l'AC3 omettait **six fichiers ajoutés** (et 17 modifiés). | `grep` rejoué : 133 / 35 / 81 / 85 avec l'apostrophe ; `'\b2026\b'` sur `*.rs` : 174 fichiers, **41 ajoutés**, **98 modifiés** | § *Constats* : motif large, chiffres et six noms ; AC3 |
| V2-2 | MEDIUM | AC5 : « seuls rouges = échecs attendus » peut masquer un rouge de 2027 dans une spec déjà rouge (KF-029) ; et les specs jugées par le serveur (`supplier-invoice-draft-cycle.spec.ts`) n'avaient ni verdict ni ordre. | AC5 d'origine ; spec : dates fixes `:129`, `:202`, `:315`, `:323` | AC5 : rejeu à l'heure réelle, comparaison test par test et message par message ; spec témoin jouée seule d'abord ; 28 specs nommées au journal |
| V2-3 | LOW | Préchargement Vitest hors dépôt : la preuve ne se rejoue qu'avec `kesh-gate-logs`. | `date-decalee-36-7.mjs` (vingt lignes) ; `docs/testing.md:137` (C-36-7-4) | texte versé en bloc de code à `docs/testing.md:135` (AC4, AC11), sans script outillé |
| V2-4 | LOW | § *Mutations* : « jouée sous `KESH_TEST_INSTANT=2025-12-31T23:30:00Z` » : les tests posent leur propre instant (`monter(…)`, `spawn_app_a`), la variable n'y fait rien. | `jour_suisse_nuit_e2e.rs:565-575`, `:903-925` ; `fiscal_years_e2e.rs:1115-1121` | texte réécrit ; forme de la mutation précisée |
| V2-5 | LOW | AC10 interdit tout fichier de `crates/*/src`, alors que les exceptions (b) et (c) vivent dans des `mod tests` de `src`. | `docs/testing.md:119` | exception bornée au bloc `#[cfg(test)]`, démontrée au Change Log |
| V2-6 | LOW | Les 21 `#[ignore]` : angle mort assumé, mais sans nommer qu'ils sont dans treize fichiers dont huit portent 2026, ni relire leurs raisons. | `grep` : générateurs, bancs, relevés réels, placeholder `reconciliation_e2e.rs:2282` | raisons relues à l'étape 0, rejeu `--run-ignored all` si praticable |
| V2-7 | LOW | Découpage 73-2a / 73-2b : #1125 s'y partage, contre « une issue, une release » ; `docs/testing.md:119` et `:121` ne vont pas à la même story. | décision de Guy du 2026-11-19 ; AC11 | contrainte ajoutée à la déclaration de découpage ; AC11 ventilée |

**Vérifié sans finding** : les sept sites de production de #1127 relus à `781e4abd1` (`bank_accounts.rs:1433`, `:1708` ;
`opening_balances.rs:284`, `:684` ; `companies.rs:711`, `:732` et leurs comparaisons `kesh-db` `companies.rs:1202`, `:1290` ;
`onboarding.rs:1048`) et leurs numéros de la fiche 35-5a (1, 2, 3, 4, 7, 8, 17) ; chaque site a une assertion nommée qui le
tue (`ac2_…` : `entryDate`, `fiscalYearId`, `complementDate`, `complementDateKind`, date du complément ; `ac4_*` : refus
et acceptation de la borne ; site 17 : nom et bornes de l'exercice) ; les sites 5, 6 et M7 sans objet ; la remédiation de
#1196 (aucune ligne ne touche `supplier-internal-number.spec.ts`) ; `KESH_TEST_INSTANT` (`horloge.rs:30`),
`KESH_TEST_INSTANT_JS` (`date-decalee-36-7.mjs:5`), `/usr/bin/faketime`, `horloge-sonde.spec.ts`, les scripts de la 36-7a,
`ac6-vitest-A2027.log` (3 709 verts) ; les lignes de `docs/testing.md` (`:119`, `:121`, `:124-134`, `:135`, `:137`) ; les
lignes des neuf tests (`admin_full_import_e2e.rs:2004`, `:2278` ; `invoice_echeancier_e2e.rs:2022` ;
`reconciliation_e2e.rs:7523` ; `supplier_settlement_cancel_e2e.rs:807` ; `supplier_invoices_draft.rs:1662`, `:1802`) ; les
21 `#[ignore]`. L'ensemble clos : les rouges de la campagne couvrent bien le juge serveur, puisque la suite Rust monte le
serveur sur l'horloge de test et que l'E2E décale le binaire servi.

**Axes exercés** : remédiation V1-1 et V1-2 ; sept lignes de production ; assertions tueuses ; ensemble clos et sites
jugés par le serveur ; angles morts ; existence des mécanismes ; reproduction des commandes (rejouées, avec et sans
apostrophe) ; AC3, AC10, AC11, découpage ; statut dans `sprint-status.yaml`.

**Axes non exercés** : aucune exécution (interdite) : mutations, campagne, sonde ; contenu des specs E2E et des Vitest
non épinglés (laissé à la campagne, D2) ; compatibilité `faketime` / `mem-guard` (journaux de la 36-7a seulement) ; le
manuel (`docs/manual/`, PDF compris) : aucun texte visible n'est touché, l'axe revient à la revue de code.

**Verdict** : deux MEDIUM rendus, remédiés dans la fiche hors production : la règle de la boucle appelle une **passe P3**
(contexte frais, Opus) ; statut maintenu à `drafted`.

## Validation P3

*2026-12-01, `bmad-create-story validate`, contexte frais (Opus), lecture seule du code : ni `cargo`, ni `faketime`, ni
`docker` qui écrive, ni commande `gh` qui écrit. Fiche et populations lues à `538d45169` (tête de la branche) ; sites de
production lus sur `main` (`0865ab9f7`) et sur `origin/main` (`cf05d21f1`), identiques aux lignes citées. En cours de
passe, décision du Project Lead transmise par l'orchestrateur : D7 (préchargement versé sous `scripts/`).*

**Décompte : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 3 LOW**, tous remédiés dans la fiche ; plus la décision D7 portée au texte.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V3-1 | MEDIUM | AC3 : les 41 / 98 de la P2 se recomptent (174 fichiers à `\b2026\b`, 160 ajoutés, 129 modifiés), mais l'ensemble n'est pas jouable tel quel ni clos : deux des 41 sont des modules d'aide, que `binary(…)` ne peut nommer (vert à vide) ; au moins vingt fichiers de `crates/*/src` ajoutés depuis `v0.18.0` portent `2026` dans des `mod tests` jamais joués sous 2027 ; un renommage sortirait un fichier des deux listes. | `common/sommes_de_controle.rs` (0 test, `common/mod.rs:300`) ; `support/jeu_pme.rs` (consommé par `reports_e2e`, `reports_export_e2e`) ; `git diff --diff-filter=A v0.18.0 HEAD -- 'crates/*/src/*' \| xargs grep -lE '\b2026\b'` | § *Constats* (note P3), AC3 : binaires consommateurs, `kind(lib)`, `--no-renames`, sonde `nextest list` non nulle par terme |
| V3-2 | MEDIUM | AC5 : la comparaison « test par test, message par message » n'avait ni support (pas de rapport lisible par machine), ni règle de normalisation, ni traitement des échecs de pollution variables. Et elle **peut encore masquer** un rouge de 2027 : un test rouge à l'heure réelle s'arrête à son premier échec, la suite du test n'est exercée par aucun run — c'est le cas de la KF-029, dont `onboarding-path-b`, qui crée le premier exercice à l'année du jour (site 17). | `docs/testing.md:455-485` (sept KF-029) ; `playwright.config.ts:53` ; #97 ouverte | AC5 : rapport JSON, identité et message normalisés (dates gardées), rejeu isolé de toute différence, angle mort nommé et couvert côté Rust |
| V3-3 | MEDIUM | La recette E2E prescrite (`e2e-36-7a.sh`, et `ac4-36-7a.sh`) est câblée sur le worktree retiré `kesh-36-7`, le port `3367`, `kesh_e2e_e367` / `kesh_e367` sur `kesh-mariadb-dev2` et `.gate-base2.lock`, contre les ressources réservées de la fiche ; lancée telle quelle, son `mkdir -p` crée `kesh-36-7/` hors du worktree avant le `cd`, puis elle recrée une base d'une autre story. | `e2e-36-7a.sh:12`, `:15-16`, `:28`, `:30`, `:33` ; `ac4-36-7a.sh:11-26` ; `ls /home/gcorbaz/devel/kesh-36-7` : absent | AC5 : copie adaptée sous `e732/`, valeurs au journal ; tâche 6-bis |
| V3-4 | MEDIUM | Découpage : la coupe 73-2a / 73-2b partageait #1125 ; « une issue, une release » obligeait alors à sortir les deux ensemble ou à faire scinder l'issue par le Project Lead — la coupe ne pouvait pas avancer 2027, son seul motif. | § *Modules touchés* (P2) ; décision de Guy du 2026-11-19 | une seule story ; coupe de réserve **par issue** (#1125 entière / #1127 entière) ; AC11 réécrite |
| V3-5 | LOW | Le préchargement versé en bloc de code (P2) n'était pas rejouable tel quel : commande absente, chemin absolu non dit, en-tête « hors dépôt », limites non écrites (`Date()` sans `new`, `format()` sans argument). Superseded par D7. | `date-decalee-36-7.mjs:1-4` ; `local-date-guard.test.ts:36-37` (ces deux formes déjà relevées par la garde) | D7, AC4, AC10, AC11, tâche 6-bis |
| V3-6 | LOW | Preuve de M7 : `grep 'CancellationDating::Today('` rend trois sites hors `mod tests`, non un ; deux sont des bras de `match`. | `journal_entries.rs:3214`, `:4010` ; `settlement_cancellation.rs:244` | texte précisé |
| V3-7 | LOW | Mutations « commitées avant d'être jouées » puis restaurées par `git restore --worktree` : une mutation commitée ne se restaure pas ainsi (l'index la porte). | § *Les mutations à jouer* | arbre commité avant, mutation jamais commitée, `git status --porcelain` vide au journal |

**Les sept mutations de #1127, sur `main`** (`0865ab9f7`, et `origin/main` `cf05d21f1`) : sans finding. Les sept sites
lisent bien `state.horloge.aujourd_hui()` aux lignes citées (`bank_accounts.rs:1433`, `:1708` ; `opening_balances.rs:284`,
`:684` ; `companies.rs:711`, `:732` ; `onboarding.rs:1048`), et les comparaisons `kesh-db` `companies.rs:1202`
(`through >= aujourd_hui`) et `:1290` (`d >= aujourd_hui`) ; les tests tueurs existent aux lignes citées
(`jour_suisse_nuit_e2e.rs:565`, `:641`, `:903`, `:911`, `:919` ; `fiscal_years_e2e.rs:1115`, instant fixe
`2025-12-31T23:30:00Z`, que la mutation au jour UTC fait passer à l'exercice 2025). Sites 5, 6 et M7 : sans objet, preuve
précisée (V3-6).

**Axes exercés** : recompte de V2-1 (motif large, ajoutés, modifiés, renommages, supprimés) et clôture de l'ensemble ;
jouabilité d'un filtre `binary(…)` par fichier ; `mod tests` de `src` ajoutés ; praticabilité et masquage de l'AC5
(échecs attendus, configuration Playwright, recette de la 36-7a lue ligne à ligne) ; le préchargement lu en entier et
contre `todayInZurich`, l'environnement `jsdom` et la garde `local-date-guard.test.ts` ; découpage et « une issue, une
release » ; les sept sites et leurs tests sur `main` ; la procédure de mutation ; les lignes de `docs/testing.md`
(`:119`, `:121`, `:135`, `:137`, `:455`).

**Axes non exercés** : aucune exécution (interdite) — ni nextest, ni Vitest, ni faketime, ni mutation : la propagation de
`NODE_OPTIONS` aux processus de Vitest sous `mem-guard` n'est établie que par `ac6-vitest-A2027.log` et
`ac6-vitest-sonde.log` de la 36-7a ; contenu des 41 fichiers ajoutés et des Vitest non épinglés, site par site (laissé à
la campagne, D2) ; le manuel (`docs/manual/`, PDF compris) : aucun texte visible n'est touché, l'axe revient à la revue
de code ; les 21 `#[ignore]` (relus par la P2).

**Verdict** : quatre MEDIUM rendus et remédiés dans la fiche, plus une décision du Project Lead portée au texte : la règle
de la boucle appelle une **passe P4** (contexte frais, Sonnet), complète (la remédiation touche AC3, AC4, AC5, AC10,
AC11, D7, les tâches et le découpage). Statut maintenu à `drafted`.

## Validation P4

*2026-12-01, `bmad-create-story validate`, contexte frais (Sonnet), lecture seule : ni `cargo`, ni `faketime`, ni `docker`
qui écrive, ni commande `gh` qui écrit. Fiche lue à `b0402035b`.*

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V4-1 | MEDIUM | AC5 déclarait l'angle mort de la KF-029 « couvert côté Rust par `path_b_finalize_…` et par l'AC1 ». Faux pour l'AC1 : le test monte un instant **fixe** (`2025-12-31T23:30:00Z`) et attend « Exercice 2026 », `KESH_TEST_INSTANT` n'y change rien. Seule la mutation M3-e le met à l'épreuve. Et sur les sept tests, seuls les trois `onboarding*.spec.ts` portent une date. | `fiscal_years_e2e.rs:1115-1121` ; `mode-expert.spec.ts:20-50` (connexion seule) | AC5 réécrite : ce que le test prouve (site 17 lit l'horloge injectée), ce qui reste hors preuve |
| V4-2 | MEDIUM | AC5 renvoyait à § *Ressources réservées* pour le conteneur, le port et le verrou ; la section ne les nommait pas. Un développeur retombait sur les valeurs de la 36-7a (`kesh-mariadb-dev2`, `.gate-base2.lock`, `/tmp/kesh-voie2`) ou choisissait au hasard une place qu'une autre story emploie. | `docs/agents-orchestration.md` § 5.1 ; `e2e-36-7a.sh:15-16`, `:29` ; `ac4-36-7a.sh:13-15` | place retenue écrite (voie base et Rust, `kesh-mariadb-dev`, `TMPDIR` propre), voie 2 sur désignation seulement |
| V4-3 | LOW | AC3 : `kind(lib)` seul prend les tests de bibliothèque de tous les crates ; la sonde ne disait pas comment obtenir un compte par terme. | `cargo-nextest 0.9.140` : `--message-format json`, `--no-tests` (`auto` = échec seulement si tout le filtre est vide) | `package(<crate>) & kind(lib)`, sonde en un appel JSON groupé par binaire |
| V4-4 | LOW | Tâche 6-bis « avant l'AC4 » : la recette `ac4-36-7a.sh` copiée sert dès l'AC2, qui précède. | ordre de la tâche 2 | 6-bis avant la tâche 2 |
| V4-5 | LOW | Normalisation des messages Playwright : séquences ANSI non citées, comparateur sans lieu ni outil. | `jq` et `node` installés ; `playwright.config.ts:53` (`workers: 1`, aucun `retries`) | ANSI retirées, comparateur sous `e732/` |

**Réponses aux cinq vérifications demandées.**
1. *V3-1 / AC3* : la syntaxe est valide contre `cargo-nextest 0.9.140` ; `binary()`, `kind(lib)`, `package()`, `|` et `&`
   existent, `binary(reports_e2e)` ne prend pas `reports_export_e2e`. Les 41 se recalculent (174 fichiers, 41 ajoutés,
   `--no-renames` : sans renommage) ; **deux seulement** ne sont pas des binaires (`common/sommes_de_controle.rs`,
   `support/jeu_pme.rs`, tous deux en sous-dossier), et leurs consommateurs sont `email_test_e2e`, `mcp_outils_e2e`,
   `reports_e2e`, `reports_export_e2e` ; 30 fichiers de `src` ajoutés portent `2026`. L'ensemble est jouable et
   reproductible, **non clos** (assumé, fichier ajouté qui appelle une aide qui écrit `2026`) : l'AC1 le ferme. Le seul
   bandeau de `harness = false` est une `[[bench]]`, hors nextest.
2. *V3-2 / AC5* : praticable avec `--reporter=line,json`, `jq`, `node` ; corrigé (V4-1, V4-5). L'angle mort de la KF-029
   n'était **pas** bien couvert côté Rust (V4-1) ; il l'est désormais honnêtement : dit hors preuve, sauf le site 17.
3. *V3-3* : la copie sous `e732/` est prescrite et son adaptation désormais complète (V4-2). Les scripts d'origine ne
   suppriment que la base nommée (`DROP DATABASE` de `kesh_e2e_e367` / `kesh_e367`), et leur `mkdir -p "$D/…"` part de
   `WT` : copiés et adaptés, rien n'atteint la base ni le worktree d'une autre story.
4. *D7 / 6-bis* : `scripts/date-decalee.mjs` (vingt lignes, `KESH_TEST_INSTANT_JS`) est correct ; `Date()` sans `new` lève
   bien une `TypeError` sous la classe dérivée, limite écrite à l'AC4 ; aucune garde du dépôt ne lit `scripts/*.mjs`
   (`date_du_jour_garde.rs` : `crates/*/src` ; `local-date-guard.test.ts` : `frontend/src`) ; le motif de la garde des
   chemins est le préfixe d’un dossier personnel de la station, non les chemins de Guy. Défaut d'ordre corrigé (V4-4).
5. *Recyclage* : **oui, la fiche recycle.** Des quatre MEDIUM de la P3 : V3-1 (AC3 non jouable) et V3-2 (comparaison AC5
   sans support) sont nés des **corrections de la P2** (V2-1 et V2-2) ; V3-4 (découpage) est né de la remédiation V2-7 ;
   seul V3-3 (recette câblée sur la 36-7a) est un défaut d'origine. Les deux MEDIUM de la P4 naissent à leur tour de
   remédiations de la P3 (l'affirmation « couvert par l'AC1 » ajoutée par V3-2 ; le renvoi à des ressources écrit par
   V3-3). Sévérité égale (MEDIUM) à P2, P3 et P4, défauts nés du correctif précédent : **le signal de la règle de
   splitting préventif est déclaré au Project Lead.** La fiche porte déjà la coupe de réserve par issue (#1125 entière /
   #1127 entière, § *Modules touchés*) ; aucun module de production n'est touché, le volume est le seul motif.

**Axes exercés** : filtre nextest (syntaxe, binaires consommateurs, population recalculée) ; rapport JSON et angle mort
KF-029 contre `fiscal_years_e2e.rs` et `mode-expert.spec.ts` ; recettes de la 36-7a ligne à ligne (valeurs câblées,
écritures hors worktree) ; D7 et 6-bis contre le fichier d'origine et les gardes ; recyclage des MEDIUM ; propagation du
symptôme corrigé (grep de `kesh-voie2`, `.gate-base2`, « par l'AC1 » dans la fiche).

**Axes non exercés** : aucune exécution (interdite) : nextest, Vitest, faketime, mutations, campagne ; la propagation de
`NODE_OPTIONS` sous `mem-guard` (journaux de la 36-7a seulement) ; le contenu des 41 fichiers ajoutés et des Vitest non
épinglés (laissé à la campagne, D2) ; le manuel (`docs/manual/`, PDF compris) : aucun texte visible n'est touché, l'axe
revient à la revue de code ; les droits `GRANT` de l'utilisateur `kesh` sur `kesh_732` et `kesh_e2e_732` (à constater à
l'étape 0).

**Verdict** : deux MEDIUM rendus et remédiés dans la fiche, hors production : la règle de la boucle appelle une **passe
P5** (contexte frais, Opus). Statut maintenu à `drafted`, fiche et `sprint-status.yaml`.

## Validation P5

*2026-12-01, `bmad-create-story validate`, contexte frais (Opus), sur la fille 73-2b seule ; lecture seule du code : ni
`cargo`, ni `faketime`, ni `docker`, ni commande `gh` qui écrit. Fiche lue à `c9ca4d24b` ; code lu par
`git show origin/main:<chemin>` (`origin/main` = `cf05d21f1`).*

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V5-1 | MEDIUM | AC9 n'était pas exécutable telle qu'écrite : un test Rust panique à sa **première** assertion fausse, M1 ne peut donc montrer le rouge que de la première ; « à chaque assertion, non à la première seule » sous M1 menait à un relevé impossible ou affirmé sans exécution. Et les assertions de refus de borne des tests `ac4_*` ne peuvent rougir sous aucune mutation au jour UTC (la nuit, le jour UTC est la veille du jour suisse ; la borne au jour suisse reste refusée). | `jour_suisse_nuit_e2e.rs:593-627` (quatre sites enchaînés), `:885`, `:893`, `:937`, `:939` ; `companies.rs:1202`, `:1290` (`kesh-db`) | AC9 réécrite : tableau assertion → mutation par site (AC8), M1 pour la première ; refus de borne écrits avec leur raison ; § *Tests* aligné |
| V5-2 | MEDIUM | M4-a et M4-b offraient de muter « ou la comparaison `kesh-db` » : celle-ci ne lit aucune horloge (elle reçoit `aujourd_hui` en paramètre) ; la seule mutation « jour UTC » possible y est `Utc::now()`, l'horloge réelle, qui ne rejoue pas la nuit du test et ne dit rien de la lecture du jour par la route. | `kesh-db` `companies.rs:1195-1203`, `:1289-1292` ; `routes/companies.rs:711`, `:732` | lignes de la route seules ; forme exacte écrite |
| V5-3 | LOW | La forme exacte de la mutation n'était pas écrite ; celle de la 35-5a (`chrono::Utc::now().date_naive()`) diffère de celle de la fiche. | `e355a/mut/M3.log`, `M4.log` (en-têtes) ; `kesh-core/src/horloge.rs:35` (`maintenant`) | `state.horloge.maintenant().date_naive()`, `Utc::now()` écarté avec sa raison |
| V5-4 | LOW | La garde rougit sous chaque mutation (`\.date_naive\s*\(`) : son rouge pouvait être pris pour la mise à mort. | `date_du_jour_garde.rs:137` ; `e355a/mut/M4.log` (rouges de la garde) | filtre `binary(jour_suisse_nuit_e2e) \| binary(fiscal_years_e2e)`, garde exclue du décompte, rejouée verte après restauration |
| V5-5 | LOW | Assertions tueuses désignées vaguement (« assertion du statut », site 17 « à confirmer »). | lignes `:594`, `:608`, `:614`, `:627`, `:893`, `:939` ; `fiscal_years_e2e.rs:1143` ; `onboarding.rs:961` ; `decide_date` (`opening_complement.rs`) | ligne de chaque assertion au tableau ; site 17 confirmé |
| V5-6 | LOW | AC10 et § *Tests* parlaient de `*.test.ts` et de tests `ac2_`/`ac3_` seulement, hors de propos pour la 73-2b (sites 7, 8 en `ac4_`, site 17 en `fiscal_years_e2e.rs`). | AC10 ; § *Tests* | diff `src` attendu vide ; nommage par site |

**Les sept mutations, raisonnées sur l'assertion** (sous chaque mutation seule, le reste du test lit le jour suisse) :
M3-a, M3-b : solde d'ouverture daté `2025-12-31` dans l'exercice 2025 ouvert (borne `2025-06-30`), `201` puis
`entryDate` rouge (`:594`, `:608`) ; M3-c : `decide_date` prend la branche (b) au `2025-12-31` (le premier jour de 2025
est verrouillé), `complementDate` rouge (`:614`) ; M3-d : écriture du complément au `2025-12-31`, exercice 2025, rouge à
`:627` ; M3-e : `premier_exercice` sans corps prend l'année 2025, « Exercice 2025 », rouge à `:1143` ; M4-a : au jour UTC
`2026-03-10` (été : `2026-07-01`), la veille suisse égale le jour, refusée, rouge à `:893` pour les deux tests ; M4-b : la
cible `2026-03-10` refusée, rouge à `:939`. **Toutes tuées par raisonnement ; l'exécution reste à l'AC8.**

**Sites 5, 6 et M7, sans objet : juste.** `git grep 'CancellationDating::Today' origin/main -- 'crates/*/src/*'
'crates/*/src/**'` : une seule construction hors tests (`journal_entries.rs:4010`, dans `reverse`, seul appelant
`routes/journal_entries.rs:580`, site 5, M3 de la 35-5a, `e355a/mut/M3.log`) ; bras de `match` `:3214` et
`settlement_cancellation.rs:244` (commentaire `:242-243`, #1759) ; `:4940`, `:6882` après `mod tests` (`:4087`) ; les
tests d'annulation le disent (`jour_suisse_nuit_e2e.rs:661`, `:683`, `:701-702`, `:735-737`).

**Vérifié sans finding** : les sept lignes de production (`bank_accounts.rs:1433`, `:1708` ; `opening_balances.rs:284`,
`:684` ; `routes/companies.rs:711`, `:732` ; `onboarding.rs:1048`) et `kesh-db` `companies.rs:1202`, `:1290` ; les lignes
des tests (`:565`, `:641`, `:903`, `:911`, `:919` ; `fiscal_years_e2e.rs:1115`) ; `monter` et `spawn_app_a` posent
l'horloge de l'état ; la procédure de restauration (arbre commité avant, `git restore --worktree` ≡ `git checkout --`,
`touch`, `git status --porcelain` vide) ; AC8 ; la fiche se lit seule : renvois internes (§ *#1127*, § *Tests*,
§ *Constats*, § *Dev Notes*) présents, renvois à la 73-2a (D1 à D4, D6, D7, AC1 à AC7, AC11) vers un fichier qui existe
et ne sont pas nécessaires au travail de la 73-2b ; aucun module de production (AC10, diff `src` vide).

**Axes exercés** : chaque mutation (site, ligne, forme, assertion tueuse raisonnée) ; les refus de borne ; sites 5, 6,
M7 et la preuve par grep ; journaux de la 35-5a (`e355a/mut/M3.log`, `M4.log`, `M7.log`) ; la garde contre la forme de la
mutation ; restauration ; AC8, AC9, AC10 ; autonomie de la fiche ; statut dans `sprint-status.yaml`.

**Axes non exercés** : aucune exécution (interdite) — ni mutation, ni nextest : les mises à mort sont raisonnées ; le
manuel (`docs/manual/`, PDF compris) n'a pas été grepé : la 73-2b ne touche ni code de production ni texte visible,
l'axe revient à la revue de code ; l'historique P1 à P4 recopié de la mère, propre à #1125, non relu.

**Verdict** : deux MEDIUM rendus et remédiés dans la fiche : la règle de la boucle appelle une **passe P6** (contexte
frais, Sonnet), complète ou ciblée sur ce commit (remédiation de fiche seule, AC9 et § *Les mutations à jouer*). Statut
maintenu à `drafted`, fiche et `sprint-status.yaml`.

## Validation P6 (ciblée)

*2026-12-01, passe ciblée, contexte frais (Sonnet), une seule lentille : les deux corrections de la P5 sont-elles
exactes au code ? Sur le seul commit `e5612f168` ; lecture seule (ni `cargo`, ni commande `gh` qui écrit). Code lu par
`git show origin/main:<chemin>`, chaque ligne citée vérifiée par `awk 'NR==<n>'` ou `grep -nF`.*

**Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW.**

**V5-1 (AC9, tableau assertion → mutation)** : exact.
- `jour_suisse_nuit_e2e.rs:594` (`openingEntry.entryDate`, site 1), `:608` (`entryDate`, site 2), `:614`
  (`complementDate`, site 3), `:627` (`ctx.date_et_exercice(id)` contre `(jour(2026, 1, 1), fy_2026)`, site 4) : chacune
  existe à sa ligne et juge la date du site que la fiche lui attribue ; les `201` (`:593`, `:607`, `:625`) les
  précèdent et passent sous la mutation (jour `2025-12-31`, exercice 2025 ouvert, borne `2025-06-30`).
- Site 3 : `decide_date` (`opening_complement.rs:262`) saute la branche (a) (`first.start_date > l` faux, verrou
  `2025-06-30`), prend (b) avec `today` au `2025-12-31`, exercice 2025 qui le couvre : `complementDate` rouge à `:614`.
- `:893` (`assert_eq!(s, 200, …)`, acceptation de la veille) dans `verrouiller_jusqu_a_hier` (`:871`), appelée par `:903`
  et `:911` ; `:939` (`assert_eq!(s, 200, …)`, cible `2026-03-10`) : au jour UTC, `through >= aujourd_hui`
  (`kesh-db` `companies.rs:1202`, `:1290`) refuse : rouge.
- `fiscal_years_e2e.rs:1143` : `assert_eq!(list[0].name, "Exercice 2026")` dans le test `:1115` (instant
  `2025-12-31T23:30:00Z`, `spawn_app_a`) ; `onboarding.rs:961` prend `aujourd_hui.year()`, lu à `:1048`.
- Refus `:885` et `:937` (`assert_borne_refusee`, défini `:948`) : justifiés. `:885` refuse `aujourd_hui` suisse
  (`2026-03-11`), `:937` la cible `2026-03-11` ; au jour UTC (`2026-03-10`), `2026-03-11 >= 2026-03-10` reste refusé.
- Les cinq lignes de production des sites 1 à 4 et 17 portent bien `state.horloge.aujourd_hui()` (cible de la mutation) :
  `bank_accounts.rs:1433`, `:1708` ; `opening_balances.rs:284`, `:684` ; `onboarding.rs:1048`.

**V5-2** : exact. `routes/companies.rs:711` et `:732` portent `state.horloge.aujourd_hui()` : c'est la ligne **avant**
mutation, que la mutation remplace par `state.horloge.maintenant().date_naive()` (forme qui compile : `Horloge::maintenant`,
`kesh-core/src/horloge.rs:35`). `kesh-db/src/repositories/companies.rs:1202` (`through >= aujourd_hui`) et `:1290`
(`d >= aujourd_hui`) comparent un paramètre `aujourd_hui` (`:1195`) ; `grep -nF 'Utc::now'` y est vide et `horloge` n'y
figure que dans un commentaire (`:1175-1176`) : aucune horloge lue.

**Garde** : exact. `date_du_jour_garde.rs:137` porte `\.date_naive\s*\(` ; la mutation `….maintenant().date_naive()` la
fait rougir par construction ; le filtre `binary(jour_suisse_nuit_e2e) | binary(fiscal_years_e2e)` et la citation de la
ligne de panique de l'assertion nommée excluent ces rouges du décompte ; elle se rejoue verte après restauration (AC12).

**Axes exercés** : chaque ligne tueuse (existence, objet, site) ; les deux refus ; les cinq lignes de production des
sites 1 à 4 et 17 et les deux de `routes/companies.rs` ; les deux comparaisons `kesh-db` ; `decide_date` (site 3) ; la
forme de la mutation ; la garde. **Non exercés** : aucune exécution (interdite) ; le manuel (`docs/manual/`, PDF
compris), la fiche ne touchant ni code ni texte visible ; l'historique P1 à P5 hors du commit.

**Verdict** : aucun finding. La dernière remédiation (P5) est de la fiche seule et cette passe ciblée la relit sans
finding : la boucle se clôt. Statut passé à `ready-for-dev`, fiche et `sprint-status.yaml`.

## Dev Agent Record

*2026-12-01, `bmad-dev-story` (Sonnet), worktree `kesh-73-2b`, branche `story/73-2b-mutations-jour-suisse`, tête de
`origin/main` `0865ab9f7`+. Ce qui a tourné, et rien d'autre.*

- **Rouge de départ** (voie 1, `kesh-mariadb-dev`) : `cargo nextest run -E 'binary(jour_suisse_nuit_e2e) |
  binary(fiscal_years_e2e)'` : **96 tests, 96 verts** (`e734/depart.log`). Arbre propre.
- **Mutations** (voie 2, `kesh-mariadb-dev2` 3307, base `kesh_734`, sous `flock /tmp/station-heavy.lock flock
  .gate-base2.lock scripts/mem-guard.sh`, désignée par l'orchestrateur ; aucun `GRANT`, la base créée par
  `CREATE DATABASE`) : `e734/scripts/mut.sh` pose `state.horloge.maintenant().date_naive()` à la ligne seule (motif
  vérifié unique à la ligne), joue le test nommé, restaure par `git restore --worktree -- <fichier>` puis `touch`.
  `git status --porcelain` vide après chacune (écrit au journal). Journaux `e734/mut/M*.log`.
- **Aucun test ajouté, aucune ligne de production modifiée** : les sept mutations sont tuées par des assertions
  existantes. `git status --porcelain` vide, `git diff --stat origin/main...HEAD -- 'crates/*/src/*' 'frontend/src'`
  vide (AC10).
- Gates de fin : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert
  (`e734/clippy.log`, `clippy=0`) ; **nextest des deux binaires (voie 2, après restauration des sept mutations) :
  96 tests, 96 verts**, `rc=0` (`e734/final.log`). **Non joués** : `scripts/test-fast.sh --ci` complet, `gate-ci.sh`, gates frontend
  (aucun fichier de code ne change ; la garde `date_du_jour_garde.rs` n'a pas été rejouée hors du filtre des deux
  binaires — AC12 reste à confirmer au gate complet de la revue). Recette visuelle sans objet.

### Tableau AC9 : assertion → mutation qui la fait rougir

| Assertion (fichier:ligne) | Mutation | Journal | Panique observée |
|---|---|---|---|
| `jour_suisse_nuit_e2e.rs:594` `openingEntry.entryDate` (site 1) | M3-a, `bank_accounts.rs:1433` | `e734/mut/M3-a.log` | `:594:5` |
| `jour_suisse_nuit_e2e.rs:608` `entryDate` du compte existant (site 2) | M3-b, `bank_accounts.rs:1708` | `M3-b.log` | `:608:5` |
| `jour_suisse_nuit_e2e.rs:614` `complementDate` (site 3) | M3-c, `opening_balances.rs:284` | `M3-c.log` | `:614:5` |
| `jour_suisse_nuit_e2e.rs:627` date et exercice du complément (site 4) | M3-d, `opening_balances.rs:684` | `M3-d.log` | `:627:5` |
| `fiscal_years_e2e.rs:1143` `list[0].name == "Exercice 2026"` (site 17) | M3-e, `onboarding.rs:1048` | `M3-e.log` | `:1143:5` |
| `jour_suisse_nuit_e2e.rs:893` acceptation de la veille, `ac4_verrouiller_jusqu_a_hier_la_nuit` et `…_une_nuit_d_ete` (site 7) | M4-a, `routes/companies.rs:711` | `M4-a.log` | `:893:5`, pour les deux tests |
| `jour_suisse_nuit_e2e.rs:939` acceptation de la cible `2026-03-10` (site 8) | M4-b, `routes/companies.rs:732` | `M4-b.log` | `:939:5` |
| `:885`, `:937` (`assert_borne_refusee`) | aucune | — | ne peuvent pas rougir au jour UTC : la nuit, le jour UTC est la veille du jour suisse, la borne au jour suisse reste refusée |
| `:593`, `:607`, `:625` (les `201`) | aucune | — | passent sous les mutations des sites 1 à 4 (jour `2025-12-31`, exercice 2025 ouvert) ; ne portent pas de date |

Les assertions `:594` à `:627` d'`ac2_…` ne sont atteintes qu'une à une : chaque mutation par site arrête le test à
l'assertion de son site, les autres sites lisant encore le jour suisse. La première assertion rouge sous M1 (jour UTC
partout) est `:594` (= M3-a) ; M1 n'a pas été rejouée à part, la fiche (AC9 réécrite par la P5) la réduit à cette
première assertion.

**Sites sans objet** (AC8) : site 5 (contre-passation directe), jouée par la 35-5a (`e355a/mut/M3.log`) ; rang 5 du site
6 (inatteignable en production, #1759) ; M7 sur toute annulation (plus aucune ne lit le jour depuis les Stories 53-6a
et 63-1) — la preuve par `grep` de la fiche (`CancellationDating::Today(` : une seule construction hors tests,
`journal_entries.rs:4010`) n'a pas été rejouée ici : elle date de la P5.

## Change Log

- **2026-12-01 — Développement (statut `review`).** Les sept mutations de #1127 (M3-a à M3-e, M4-a, M4-b) sont jouées
  sur la voie 2 et **tuées** aux lignes attendues (`:594`, `:608`, `:614`, `:627`, `fiscal_years_e2e.rs:1143`, `:893`,
  `:939`), chacune restaurée (`git status --porcelain` vide au journal). Aucune assertion ne manquait : aucun test ni
  ligne de production ne change (AC10 : diff `src` vide). Rouge de départ : 96/96 verts. Voie 1 laissée libre à la
  demande de l'orchestrateur ; la voie 2 a servi aux mutations et aux gates de fin.
- **2026-12-01 — Fille de la 73-2 (statut `drafted`).** Découpage par issue de la fiche mère `73-2-tests-dates-2026.md`
  (passée en `split`), décidé par l'orchestrateur : le recyclage constaté à la validation P4 (réponse 5) déclenche la
  règle de splitting préventif, signal déclaré au Project Lead. Cette fille porte **#1127 entière** ; la 73-2a porte
  #1125 entière. Ce qui lui est propre : § *#1127*, § *Les mutations à jouer*, AC8 et AC9, tâches 1, 5 et 7, ressources
  (port 3734, bases `kesh_734` et `kesh_e2e_734`, journaux `e734/`). L'historique des validations P1 à P4 de la mère est
  repris en entier (les passages qui concernent #1125 y sont conservés, pour que rien ne se perde). La passe P5 se joue
  sur cette fille : 0/0/2/4 (Opus), remédiée (AC9 réécrite, mutation à la route seule et sous sa forme exacte, garde
  exclue du décompte, assertions tueuses nommées à la ligne). La passe P6 (Sonnet, ciblée sur `e5612f168`) : 0/0/0/0,
  boucle close, statut `ready-for-dev`.
