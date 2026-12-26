# Story 118-5 : tests et dette, sans changement pour l'utilisateur (#2006 et onze autres)

Status: drafted

*Epic 118, story 118-5 ; v0.31.0. **Ni migration, ni changement de l'API, ni règle métier.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Chaque issue a été relue au code ; rien n'a été compilé ni rejoué.*

## Story

En tant que mainteneur de Kesh,
je veux solder douze issues de tests et de dette, chacune relue au code,
afin que les tests prouvent ce qu'ils disent et que les traces techniques soient saines.

## Le tri : dix-sept issues relues

**Douze retenues** : #2006, #2032, #2052, #2233, #1283 (sûres) ; #834, #864, #865, #806, #770 (plusieurs points) ; #994, #761 (conditionnelles).

**Trois sans travail à faire**, que l'orchestrateur ferme, preuve à l'appui :

| Issue | Constat | Preuve |
|---|---|---|
| #1514 | **Prémisse fausse.** Les enums en double sont déjà gardés, des deux côtés. | `AccountRole` : `singleton_list_matches_sql_generation_expression` (`kesh-db/src/repositories/accounts.rs:7499`) compare `ALL`, `is_singleton` et le `CHECK` SQL. `Journal` : les deux `From` sont des `match` sans joker (`entities/journal_entry.rs:102-125`), donc une variante oubliée ne compile pas ; les textes sont comparés (`:320`). |
| #1278 | **Corrigée** par la seconde piste de l'issue : documenter la locale. | `docs/testing.md:281` et `:323-336`, qui cite la KF-064. |
| #1654 | **Corrigée** par la story 78-3. | `JournalEntryForm.assistant.test.ts`, « Remplacer applique l'assistant et ferme » : clic, lignes à 50.00. La capture demandée n'a plus d'objet : *Valider* est inactif, modale ouverte. La garde `canWriteEntry` est inatteignable, et déclarée telle (`JournalEntryForm.svelte:974-977`). |

**Deux écartées** :

- **#862** : toujours vraie en partie (`errors.rs:25`, « Héritée (langue de l'instance) »). Elle touche `kesh-core`, les contacts, l'assistant et les quatre catalogues : trop de modules. Sa place est la 118-4.
- **#788** : toujours vraie. Elle touche `kesh-report`, un cinquième module, et deux de ses quatre points portent sur la forme de la réponse de l'API.

**Aucune des dix-sept ne révèle un défaut de comportement établi.** #2006 est la seule en doute (ci-dessous).

## #2006 : ce que la story promet, et ce qu'elle ne promet pas

- **Vu au code** : `let _enter = span.enter();` est tenu à travers des `.await` à sept endroits : `routes/reports.rs:457, 546, 686, 942, 999` et `routes/vat_periods.rs:146, 256`. La documentation de `tracing` l'interdit : la portée reste ouverte sur le fil d'exécution pendant l'attente, et peut se refermer sur un autre.
- **Observé une fois** (commentaire de l'issue, 2026-12-20) : deux tests de la TVA coupés, `socket hang up`, et au même instant une panique de `tracing-subscriber` dont le message désigne cette cause.
- **Non prouvé** : que ce défaut fait échouer un téléchargement chez l'utilisateur. **La story corrige la portée. Elle ne promet pas l'effet**, ni ici, ni dans les notes de version, ni à la fermeture de l'issue.
- `routes/exports.rs` a la bonne forme (`.instrument(span.clone())`). Son commentaire (`:80`) dit le garde « non-`Send` » : c'est faux pour `Entered` (`tracing` 0.1.44), et c'est pourquoi le compilateur n'a rien dit.

## Les douze issues

| Issue | Constat au code | Geste | Test |
|---|---|---|---|
| **#2006** | Vraie, sept sites | Le corps de chaque handler passe dans un futur instrumenté (`.instrument(span.clone())`). Fichier neuf `clippy.toml` : `await-holding-invalid-types` nomme `tracing::span::Entered` et `EnteredSpan`. Commentaire d'`exports.rs` corrigé | Clippy : rouge avant, vert après. Un test par fichier de routes (AC2) |
| **#2032** | Vraie. Recompté : 28 `begin tx` et 19 `commit tx`, dans quinze fichiers (l'issue disait 25 et 18) | Passer par `routes::tx`. Huit sites n'ont que le pool (`bank_accounts.rs`, sept ; `invoice_pdf_service.rs`, un) : ajouter `begin_sur(pool)`, que `begin` appelle. **Messages inchangés** | Garde de source : plus aucun `"begin tx: {` ni `"commit tx: {` en ligne dans `routes/`, hors `setup.rs` |
| **#2052** | Vraie : `invoice_email.rs:725`, `Utc::now()` | `state.horloge.maintenant().naive_utc()`, toujours **après** le verrou | `s671_a_reissue_at_lower_fees_replaces_the_level`, sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z` : rouge avant, vert après |
| **#2233** | Vraie : `letterings.rs:2187` | « (facture à l'état `open` : validée, non réglée, elle n'a pas de groupe) » | Aucun : commentaire |
| **#1283** | Vraie : `bank-import.spec.ts:135` compte avant la fin du chargement | Attendre que `bank-import-list-loading` ait disparu, et vérifier l'absence de `bank-import-list-load-error`, puis compter | La spec, jouée après `backup-restore-new-install.spec.ts` |
| **#834** | Deux trous vrais : préfixe non lié (`camt053/mod.rs:188`), balise fermante discordante (`:165`) | Deux tests dans `camt053_hostile.rs`. Commentaire de `malformed_xml_arguments` : elle ne connaît pas les chaînes | Les deux tests |
| **#864** | P2-1, P2-2, P2-3 vrais. P2-4 sans objet : phrase réécrite (`configuration.tex:489`) | `qr_decode.rs` : pages de 2000 × 1000 pt (`None`) et de 4000 × 3000 pt (échelle 0,5) ; T3-bis compare aussi `scan-sans-qr.pdf` au générateur. `inbox_import_e2e.rs` : exiger `restants < N`. Retirer le chemin de poste du doc-comment de T4 | Les tests eux-mêmes |
| **#865** | F1 vrai. F2 sans objet : les codes sont assertés (`supplier_invoices_draft.rs:615, 622, 651`). F4 sans objet : phrase réécrite, elle dit l'ordre | F1 : un quatrième cas, compte de charge passé au type `Asset` depuis le brouillon, attend `InactiveOrInvalidAccounts`. F3 : jouer la mutation du numéro blanc et la consigner | F1 |
| **#806** | 2 et 3 vrais en partie. 5 sans objet : les dossiers nommés n'existent plus | `mcp_contrat.rs`, commentaires seuls. K19 : citer aussi le schéma MCP (`id` facultatif). K15, K21 : `null` est admis aussi. K8 : l'assertion attrape une version codée en dur, non un bump oublié | Aucun : commentaires |
| **#770** | 1 vrai : aucun test n'appelle `decider` avec une IPv4 mappée. 3 vrai : R022 est faux sous `RUST_LOG=error`. 4 sans objet : R044 réécrite | Test unitaire dans `reseau.rs`. R022 corrigée (§ *Manuel*) | Le test unitaire |
| **#994** | **À vérifier par un rejeu.** Cause probable : la KF-056 (#931), corrigée quatre jours après l'ouverture de l'issue | Trois passages de la spec, `KESH_E2E_CAPTURES_DIR` posé. Verts : l'issue se ferme. Rouge : elle reste ouverte, avec le journal ; **on ne corrige pas ici** | Le rejeu |
| **#761** | 2 vrai. 1 et 7 réglés | `ce_qui_n_est_pas_journalise` : ajouter 400 (lot, type réponse, JSON illisible), 403, 405, 413, 415, 401 d'une société non servie, `prompts/get`. Point 3 : jouer la mutation Mq1b | Le test étendu |

**Points déclarés, sans geste** : #834 B2, B4, A1, A3, E2 et le `.trim()` d'A4 ; #806 points 1 et 4 ; #770 points 2 et 5 ; #761 points 4, 5 et 6. Ce sont des remarques de revue ou des cas rares sans effet sur les données. **L'orchestrateur juge à la clôture si elles permettent de fermer l'issue** ; #770 point 5 demande une vérification sur l'installation du Project Lead.

## Critères d'acceptation

1. **AC1** — Aucun `Entered` n'est tenu à travers un `.await` dans le workspace : `cargo clippy --workspace --all-targets -- -D warnings` passe avec `clippy.toml`, et signale les sept sites avant le correctif.
2. **AC2** — Après une première attente d'un export (un de `reports.rs`, un de `vat_periods.rs`), aucune portée n'est ouverte sur le fil : `Span::current()` est vide. Le test exige que ce premier `poll` rende `Pending`.
3. **AC3** — Les champs de la trace (`report_type`, `format`, `byte_size`, `duration_ms`), les réponses et les noms de fichiers des sept exports sont inchangés.
4. **AC4** — Les erreurs `begin tx: …` et `commit tx: …` gardent leur texte exact.
5. **AC5** — L'instant d'un rappel envoyé suit l'horloge de l'application et reste lu après le verrou.
6. **AC6** — Chaque geste du tableau est fait, ou écarté au Dev Agent Record avec sa raison.
7. **AC7** — `git diff` : aucune migration, aucun changement de `docs/api-external.md` ni des catalogues.

## Tâches

- [ ] **T0** — Relire les lignes citées à la tête de la branche. Rejouer #994.
- [ ] **T1 — #2006** : `clippy.toml` et tests d'AC2 d'abord (rouges), puis les handlers. Commit séparé.
- [ ] **T2 — #2052**, commit séparé.
- [ ] **T3 — #2032**, commit séparé, mécanique.
- [ ] **T4 — Tests seuls** : #834, #864, #865, #770, #761. **T5 — E2E** : #1283.
- [ ] **T6 — Commentaires et manuel** : #2233, #806, R022.
- [ ] **T7 — Gates** : clippy, binaires touchés, `textes_coherents` ; complet et E2E complet au dernier commit de code. Un commentaire de `kesh-db/src/repositories` suffit à exiger le gate complet.

**Ordre avec la TVA.** `vat_periods.rs` (#2006), `journal_entries.rs` et `invoice_pdf_service.rs` (#2032) changent sur la branche de la TVA. Leurs sites se font **après** l'entrée de la v0.30.0 dans `main` ; le reste n'attend pas. `clippy.toml` entre avec les derniers sites, sans quoi clippy rougit.

### Mutations

| Mutation | Test qui rougit |
|---|---|
| M1 : `span.enter()` remis dans un export de `reports.rs` ; M2 : dans un de `vat_periods.rs` | clippy, et AC2 |
| M3 : `Utc::now()` remis | `s671_…` sous l'instant de test |
| M4 : un `begin tx` remis en ligne | garde de source |
| M5 : `_ => {}` dans `validate_in_tx` (`supplier_invoices.rs:2664`) | #865 F1 |
| M6 : `to_canonical()` retiré de `decider` | #770 |
| M7 : `check_end_names = false` ; M8 : `Unknown` traité comme non lié (`String::new()`) | #834 |
| M9 : `identique` toujours vrai ; M10 : toujours faux | #864 P2-1 |
| M11 : une ligne de journal écrite pour une société non servie | #761 |

Onze mutations.

## Manuel

`docs/manual/fr/chapitres/administration/monitoring-et-logs.tex:140` (R022) :

> Kesh écrit un refus au niveau \texttt{warn}, et une admission au niveau \texttt{debug} seulement. Si \texttt{RUST\_LOG} ne laisse passer que les erreurs, aucun des deux ne s'écrit.

Aucune autre règle visible ne change. Pas de recette visuelle : aucun contrôle visible ne change.

## Modules, version, notes de version

**Quatre modules** : `kesh-api`, `kesh-db` (un commentaire et un test), `kesh-import` (tests seuls), specs E2E. Release `c` pour cette story.

*Notes de version* : **Technique** : la trace des téléchargements de rapports ne reste plus ouverte pendant une attente. *(Ne rien ajouter sur un effet visible : il n'est pas prouvé.)*

## Angles morts assumés

- Clippy ne voit que les deux types nommés ; un garde d'un autre type passerait.
- **`restants < N`** (#864) suppose qu'un fichier au moins est traité en deux secondes. Sur une machine très chargée, ce serait un faux rouge : le mesurer avant de le figer, et allonger le délai du client au besoin.
- `setup.rs` garde ses deux messages propres (`setup begin tx`, `setup commit tx`), et `invoice_email.rs` ses `tx: …` : les changer changerait le texte.
- Le `CHECK` SQL du journal n'est pas comparé à l'enum `Journal`, à la différence de celui des rôles. Hors du constat de #1514 ; non traité.

Aucune question ouverte.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Dix-sept issues relues : douze retenues, trois à fermer, deux écartées. Validation à lancer.
