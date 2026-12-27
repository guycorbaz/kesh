# Story 118-5 : tests et dette, sans changement pour l'utilisateur (onze issues)

Status: review

*Epic 118, story 118-5 ; v0.31.0. **Ni migration, ni changement de l'API, ni règle métier.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Chaque issue a été relue au code ; rien n'a été compilé ni rejoué.*

## Story

En tant que mainteneur de Kesh,
je veux solder onze issues de tests et de dette, chacune relue au code,
afin que les tests prouvent ce qu'ils disent.

## Le tri : dix-sept issues relues

**Onze retenues** : #2032, #2052, #2233, #1283 (sûres) ; #834, #864, #865, #806, #770 (plusieurs points) ; #994, #761 (conditionnelles).

**#2006 passe à la 118-6** : elle attend la TVA, et sa règle clippy relève de la CI. Son inventaire est au fichier d'epic.

**Trois sans travail à faire**, fermées le 2026-12-26 par l'orchestrateur, preuve à l'appui :

| Issue | Constat | Preuve |
|---|---|---|
| #1514 | **Déjà gardée.** La duplication demeure, mais le premier remède de l'issue, une garde de test, est en place des deux côtés. | `AccountRole` : `singleton_list_matches_sql_generation_expression` (`kesh-db/src/repositories/accounts.rs:7499`) compare `ALL`, `is_singleton` et le `CHECK` SQL. `Journal` : les deux `From` sont des `match` sans joker (`entities/journal_entry.rs:102-125`), donc une variante oubliée ne compile pas ; les textes sont comparés (`:320`). |
| #1278 | **Corrigée** par la seconde piste de l'issue : documenter la locale. | `docs/testing.md:281` et `:323-336`, qui cite la KF-064. |
| #1654 | **Corrigée** par la story 78-3. | `JournalEntryForm.assistant.test.ts:167-173`, « Remplacer applique l'assistant et ferme » : clic, lignes à 50.00. Le test 2, à renommer, a été remplacé (`:106`). La capture demandée n'a plus d'objet : *Valider* est inactif, modale ouverte. La garde `canWriteEntry` est inatteignable, et déclarée telle (`JournalEntryForm.svelte:974-977`). |

**Deux écartées** :

- **#862** : toujours vraie en partie (doc-comment du QR-IBAN, `kesh-core/src/errors.rs:25` ; « Héritée (langue de l'instance) », `contacts/+page.svelte:892, 1540`). Elle touche `kesh-core`, les contacts, l'assistant et les quatre catalogues : trop de modules. Elle rejoint le lot reporté (ancienne 118-4), pour l'epic de nettoyage suivant.
- **#788** : toujours vraie. Elle touche `kesh-report`, un cinquième module, et deux de ses quatre points portent sur la forme de la réponse de l'API.

**Aucune des onze ne révèle un défaut de comportement.**

## Les onze issues

| Issue | Constat au code | Geste | Test |
|---|---|---|---|
| **#2032** | Vraie. Recompté : 28 `begin tx` et 19 `commit tx`, dans quinze fichiers (l'issue disait 25 et 18) | Passer par `routes::tx`. Huit sites n'ont que le pool (`bank_accounts.rs`, sept ; `invoice_pdf_service.rs`, un) : ajouter `begin_sur(pool)`, que `begin` appelle. **Messages inchangés**. Réécrire l'en-tête de `tx.rs:8-9`, qui parle d'une dette restante | Aucun test neuf : `les_messages_sont_ceux_des_copies` (`tx.rs:46`) garde déjà le texte. **Contrôle joué une fois, à la clôture** : la commande de T6 ne rend rien |
| **#2052** | Vraie : `invoice_email.rs:725`, `Utc::now()` | `state.horloge.maintenant().naive_utc()`, toujours **après** le verrou. Puis deux textes que le geste rend faux : `docs/testing.md:155`, exception (a), d'où l'on retire `s671_a_reissue_at_lower_fees_replaces_the_level` et son explication (« deux tests » devient « un test ») ; le commentaire de `reminder_at` (`invoice_send_email_e2e.rs:3399-3400`), « qu'un test ne fixe pas » | Test neuf dans `invoice_send_email_e2e.rs` : horloge arrêtée, envoi, `sent_at` égal à l'instant fixé. Il tourne au gate ordinaire. Montage : `spawn_app` (`:85`) n'a pas de paramètre d'horloge ; une variante passe l'état par `common::horloge::avec_horloge`, comme `dunning_reminders_e2e.rs:71-74`. **Avant de toucher `docs/testing.md`** : le test `s671_a_reissue…` rejoué, vert, sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z` |
| **#2233** | Vraie : `letterings.rs:2187` | « (facture à l'état `open` : validée, non réglée, elle n'a pas de groupe) » | Aucun : commentaire |
| **#1283** | Vraie : `bank-import.spec.ts:135` compte avant la fin du chargement | Attendre que `bank-import-list-loading` ait disparu, et vérifier l'absence de `bank-import-list-load-error`, puis compter | La spec, jouée après `backup-restore-new-install.spec.ts` |
| **#834** | Deux trous vrais : préfixe non lié (`camt053/mod.rs:188`), balise fermante discordante (`:165`) | Deux tests dans `camt053_hostile.rs`. Commentaire de `malformed_xml_arguments` : elle ne connaît pas les chaînes | Les deux tests. La balise discordante est **une feuille que le parseur ne lit pas**, par exemple `<CreDtTm>` : sur `</Stmt>`, la garde de fin de fichier rendrait la même erreur, et M2 survivrait |
| **#864** | P2-1, P2-2, P2-3 vrais. P2-4 sans objet : phrase réécrite (`configuration.tex:489`) | `qr_decode.rs` : page de 2000 × 1000 pt (`None`), et de 4000 × 3000 pt (échelle 0,5), simple témoin ; T3-bis compare aussi `scan-sans-qr.pdf` au générateur. `inbox_import_e2e.rs` : exiger `restants < N`, si la mesure de T0 le permet. Dans `qr_decode.rs:1054`, retirer le chemin de poste du doc-comment de T4 | Les tests eux-mêmes |
| **#865** | F1 vrai. F2 sans objet : les codes sont assertés (`supplier_invoices_draft.rs:615, 622, 651`). F4 sans objet : phrase réécrite, elle dit l'ordre | F1 : un quatrième cas, compte de charge passé au type `Asset` depuis le brouillon, attend `InactiveOrInvalidAccounts`. F3 : jouer la mutation du numéro blanc et la consigner | F1 |
| **#806** | 2 et 3 vrais en partie. 5 sans objet : les dossiers nommés n'existent plus | `mcp_contrat.rs`, commentaires seuls. K19 : citer aussi le schéma MCP (`id` facultatif). K15, K21 : `null` est admis aussi. K8 : l'assertion attrape une version codée en dur, non un bump oublié | Aucun : commentaires |
| **#770** | 1 vrai : aucun test n'appelle `decider` avec une IPv4 mappée. Le verdict n'en dépend pas (`client` normalise aussi, `mcp/reseau.rs:71`) ; seule la ligne de journal en dépend. 3 vrai : R022 est faux sous `RUST_LOG=error`. 4 sans objet : R044 réécrite. **5 : une vérification sur une installation réelle, qui a son issue propre**, #2282 | Test dans `mcp_reseau_e2e.rs` : `decider` appelé avec `::ffff:127.0.0.1`, `127.0.0.1` déclaré mandataire, sous `CaptureTrace`. R022 corrigée (§ *Manuel*) | La ligne porte `pair=127.0.0.1 pair_mandataire=true` |
| **#994** | **À vérifier par un rejeu.** Cause probable : la KF-056 (#931), fermée le 2026-11-15, cinq jours après l'ouverture de l'issue | Trois passages, montage de `docs/testing.md` : `KESH_E2E_CAPTURES_DIR=<dossier> npx playwright test tests/e2e/backup-restore-new-install.spec.ts`, la spec seule, comme dans l'issue. Verts : l'issue se ferme. Rouge : elle reste ouverte, avec le journal ; **on ne corrige pas ici** | Le rejeu |
| **#761** | 2 vrai. 1 et 7 réglés | `ce_qui_n_est_pas_journalise` : ajouter 400 (lot, type réponse, JSON illisible), 403, 405, 413, 415, et le 401 d'une société non servie. Ce dernier demande **deux sociétés**, l'une servie, l'autre non activée, dont on présente la clé : avec une seule, la réponse est la route absente (`transport.rs:95`). Compter `avant` après ce montage. **`prompts/get` : sans objet.** Il est journalisé depuis la story 32-10a-iii (`repartiteur.rs:250`), même pour un prompt inconnu, et `prompts_get_journalise` (`mcp_prompts_e2e.rs:1192`) le garde. Point 3 : jouer la mutation Mq1b | Le test étendu |

**Points déclarés, sans geste** : #834 B2, B4, A1, A3, E2 et le `.trim()` d'A4 ; #806 points 1 et 4 ; #770 point 2 ; #761 points 4, 5 et 6. Ce sont des remarques de revue ou des cas rares sans effet sur les données. **L'orchestrateur juge à la clôture si elles permettent de fermer l'issue** ; **#770 peut se fermer** : son point 5 est suivi par #2282.

## Critères d'acceptation

1. **AC1** — Les erreurs `begin tx: …` et `commit tx: …` gardent leur texte exact.
2. **AC2** — L'instant d'un rappel envoyé est celui de l'horloge de l'application.
3. **AC3** — Chaque geste du tableau est fait, ou écarté au Dev Agent Record avec sa raison.
4. **AC4** — `git diff` : aucune migration, aucun changement de `docs/api-external.md` ni des catalogues.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche. Rejouer #994. Mesurer T12 (#864) : dix passages, pendant qu'un autre gate tourne. **Règle** : si deux fichiers au moins sont traités à chaque passage, l'assertion `restants < N` entre ; sinon elle n'entre pas, et le point est déclaré.
- [x] **T1 — #2052** : le test d'abord (rouge), le geste, le rejeu de `s671_a_reissue…`, puis les deux textes (`docs/testing.md`, commentaire). Commit séparé.
- [x] **T2 — #2032**, commit séparé, mécanique, en-tête de `tx.rs` compris.
- [x] **T3 — Tests seuls** : #834, #864, #865, #770, #761. **T4 — E2E** : #1283.
- [x] **T5 — Commentaires et manuel** : #2233, #806, R022.
- [ ] **T6 — Gates** : clippy, binaires touchés, `textes_coherents` (faits) ; complet et E2E complet au dernier commit de code (**à passer**, par l'orchestrateur). Un commentaire de `kesh-db/src/repositories` suffit à exiger le gate complet. Contrôle de #2032, joué une fois, **47 lignes avant le geste, 0 après** :

  ```sh
  git grep -nE '"(begin|commit) tx: \{' -- crates/kesh-api/src/routes
  ```

**Rien n'attend la TVA.** La branche de la TVA change `journal_entries.rs` et `invoice_pdf_service.rs`, mais loin des sites de #2032 (`:1545` et `:305`, hors de tout bloc modifié). La story se clôt sans elle. Les autres recoupements, et le site neuf de l'Epic 80, sont au fichier d'epic.

### Mutations

Seulement celles qu'aucun test actuel ne tue.

| Mutation | Test qui rougit |
|---|---|
| M1 : `Utc::now()` remis (`invoice_email.rs:725`) | #2052, horloge arrêtée |
| M2 : `check_end_names = false` | #834, balise discordante |
| M3 : préfixe non lié traité comme absent (`String::new()`) | #834, préfixe |
| M4 : `.min(1.0)` retiré (`qr_decode.rs:142-143`) | #864, page de 2000 × 1000 pt |
| M5 : `_ => {}` dans `validate_in_tx` (`supplier_invoices.rs:2664`) | #865 F1 |
| M6 : `to_canonical()` retiré de `decider` (`mcp/reseau.rs:132`) | #770, ligne de journal |
| M7 : une ligne de journal écrite pour une société non servie | #761 |

Sept mutations.

## Manuel

`docs/manual/fr/chapitres/administration/monitoring-et-logs.tex:140` (R022) :

> Kesh écrit un refus au niveau \texttt{warn}, et une admission au niveau \texttt{debug} seulement. Si \texttt{RUST\_LOG} ne laisse passer que les erreurs, aucun des deux ne s'écrit.

Aucune autre règle visible ne change. Pas de recette visuelle : aucun contrôle visible ne change.

## Modules, version, notes de version

**Quatre modules** : `kesh-api`, `kesh-db` (un commentaire et un test), `kesh-import` (tests seuls), specs E2E. Release `c` pour cette story.

*Notes de version* : aucune ligne, rien ne change pour l'utilisateur.

## Angles morts assumés

- **L'ordre « après le verrou »** (#2052) n'a pas de test : il faudrait tenir le verrou de la facture entre le SMTP et l'enregistrement, ce qui coûte plus que le geste. Le geste ne déplace pas la ligne ; la revue le vérifie.
- `setup.rs` garde ses deux messages propres (`setup begin tx`, `setup commit tx`), `invoice_email.rs` ses `tx: …`, `auth.rs` ses `change-password tx …` et `reset-password tx …`, `admin.rs` son `ouverture transaction : …` : les passer par `routes::tx` changerait le texte. Les `BatchItemError::infra("begin tx" / "commit tx", …)` (`invoice_email.rs:1325, 1358`) sont d'un autre type d'erreur : laissés tels quels.
- **Aucune garde n'empêche un nouveau `begin tx` en ligne** (#2032). C'est une répétition de code, sans effet sur le comportement.
- Le `CHECK` SQL du journal n'est pas comparé à l'enum `Journal`, à la différence de celui des rôles. Hors du constat de #1514 ; non traité.

Aucune question ouverte.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Dix-sept issues relues : douze retenues, trois à fermer, deux écartées. Validation à lancer.
- **2026-12-26 — Passe 1 (Fable 5.2, complète, sur `7f320f6c6`) : 0/0/4/8, remédiée.** M1 : le test de #770 juge la ligne de journal. M2 : test de #2052 à horloge arrêtée ; l'ordre après le verrou, angle mort. M3 : mutation remplacée. M4 : #2006 passe à la 118-6, plus rien n'attend la TVA. L1, L2 : au fichier d'epic, pour la 118-6. L3 à L8 : traités. Aucun finding réfuté. Issues : 12 → 11. Critères : 7 → 4. Mutations : 11 → 8. Passe 2 à lancer.
- **2026-12-26 — Passe 2 (Opus 5.6, complète, sur `64a863111`) : 0/0/2/7, remédiée.** M1 : `docs/testing.md:155` nomme bien le test de #2052 ; la passe 1 disait le contraire, et la fiche l'avait repris sans contrôle. M2 : `prompts/get` retiré de #761, il est journalisé. L1 : garde de source retirée. L2 à L6 : traités. L7 : le point 5 de #770 part à une issue propre. Aucun finding réfuté. Issues : 11, inchangé. Critères : 4, inchangé. Mutations : 8 → 7. Les autres prémisses reprises de la passe 1 ont été relues au code : exactes. Passe ciblée à lancer.
- **2026-12-26 — Passe 3 (Sonnet 5.6, ciblée, sur `2578db224`) : 0/0/1/0, remédiée.** M1 : la commande de contrôle de #2032, écrite dans une cellule de tableau avec `\|`, ne rendait rien ; elle passe en bloc de code sous T6, avec sa sonde. **Reclassé LOW par l'orchestrateur** : un contrôle de clôture, sans effet sur le code ni sur une phrase de l'utilisateur. Corrigé et **vérifié en l'exécutant** depuis la fiche : 47 lignes. #2282 porte le point 5 de #770, qui peut se fermer. **Validation terminée**, trois passes (Fable, Opus, Sonnet), tendance 0/0/4/8 → 0/0/2/7 → 0/0/0/1 après reclassement. Issues 11, critères 4, mutations 7.

### Dev Agent Record (2026-12-26, Opus 5.6)

**Branche.** Partie de la tête des 118-1 et 118-2 (`fe1e82382`), fusion de la branche d'epic (`02eaebbf9`) pour les fiches. Au registre, les états des 118-1 et 118-2 sont ceux de leurs branches.

**Étape 0.** Toutes les prémisses du tableau tiennent, aux mêmes lignes. Sonde de T6 : 47 lignes avant (28 et 19, quinze fichiers), aucune après. Aucune des onze ne révèle un défaut de comportement : rien ne sort du lot.

**Fait, par issue.**

| Issue | Fait |
|---|---|
| #2052 | Horloge de l'application, après le verrou, ligne non déplacée. Test neuf, rouge avant (heure réelle au lieu de l'instant fixé). `s671_a_reissue…` rejoué, vert, sous `2026-03-10T23:30:00Z`, avec tout le binaire (56). Les deux textes corrigés. Commit isolé, `e842dfc5c` |
| #2032 | 47 sites par `routes::tx`, `begin_sur` ajouté, en-tête réécrit |
| #2233, #806 | Commentaires |
| #1283 | Attente posée. Liste retardée de 500 ms : l'ancienne spec compte 0 ligne pendant le chargement, la neuve 1, le compte juste. Jouée aussi après `backup-restore-new-install` : 11 sur 11 |
| #834 | Deux tests, un commentaire |
| #864 | Deux tests de `second_temps`, scan sans QR comparé au générateur, chemin de poste retiré. T12, mesuré sur dix passages, deux autres tâches lourdes en cours : 5 à 8 fichiers traités sur 12 ; `restants < N` entre |
| #865 | F1 : le cas « type ». F3 : mutation jouée |
| #770 | Test de `decider`, R022 |
| #761 | 400 (trois formes), 403, 405, 413, 415, et le 401 d'une société non servie. Mq1b jouée |
| #994 | `backup-restore-new-install.spec.ts`, seule, captures posées : trois passages verts, quatre tests chacun. **L'issue peut se fermer** |

**Écart à la fiche (#2032).** `vat_assistant` (`journal_entries.rs`) passe par `begin_sur(&state.pool)`, non par `begin(&state)`. L'inventaire de `services_motif.rs` (AC12, iii) suit les handlers qui lisent `state.pool` ; il a rougi, car `begin(&state)` lui cache cette lecture. Le geste retenu laisse l'inventaire juste ; la forme `tx::begin(&state)` est ajoutée à ses limites déclarées.

**Mutations** : dix jouées, dix rouges, une à une, fichiers restaurés. M1 à M7 de la fiche ; M5 jouée aussi en ne laissant passer que le type ; F3 (`.or(fournisseur)` sans rognage : `unvalidation_status_refusals`) ; Mq1b (les deux tâches retirées : les deux tests d'abandon).

**Ce qui a tourné.** `cargo fmt --check` ; clippy sur tout le dépôt, puis sur `kesh-api` après l'écart ci-dessus ; `kesh-import` entier, `supplier_invoices_draft`, et les binaires de `kesh-api` touchés. Un premier passage de 2858 tests : 2857 verts, l'inventaire ci-dessus rouge ; après correction, 1558 sur 1558 (bibliothèque, `services_*`, gardes, `textes_coherents`, `inbox_import`, écritures). Manuel d'administration compilé hors du dépôt, R022 relue dans le PDF.

**Ce qui n'a pas tourné.** Ni le gate complet, ni l'E2E complet. T4 de `qr_decode.rs`, qui demande pdfium, n'a pas été rejoué : seul son commentaire change. PDF des manuels non régénérés.

**Fichiers.** `kesh-api/src/routes/` (seize, dont `tx.rs`), `qr_decode.rs`, `qr_decode_synthetique.rs` ; `kesh-api/tests/` : `invoice_send_email_e2e`, `mcp_contrat`, `mcp_journal_e2e`, `mcp_reseau_e2e`, `inbox_import_e2e`, `services_motif` ; `kesh-db` : `letterings.rs` (commentaire), `tests/supplier_invoices_draft.rs` ; `kesh-import/tests/` : `camt053_golden`, `camt053_hostile` ; `frontend/tests/e2e/bank-import.spec.ts` ; `docs/testing.md` ; `monitoring-et-logs.tex`. Ni migration, ni catalogue, ni `docs/api-external.md` (AC4).

- **2026-12-26 — Développement terminé, `review`** (Opus 5.6). Contrôles ciblés verts ; gate complet et E2E complet à lancer.
- **2026-12-26 — Revue de code, passe 1 (Sonnet 5.6, complète, contexte frais, sur `e05e91b19`) : 0/0/0/3. Revue terminée.** Rapport hors dépôt, `kesh-gate-logs/e118/`. L1 : `docs/testing.md` renomme le test que #2052 a corrigé. L2 : T6 décochée, les gates complets restant à passer. L3, non retenu : la forme `tx::begin(&state)` reste une limite déclarée de l'inventaire AC12 (iii), aucun site n'y échappe. Les 47 sites de #2032 relus un par un, `vat_assistant` compris. Corrections de texte contrôlées par `grep`, sans passe de plus.
- **2026-12-27** — Livrée avec la branche des 118-3, 118-7 et 118-8 (`65435c316`) ; revue de la fusion (Opus 5.6) : aucun finding sur cette story. **Revue terminée** ; gate complet en file sur la tête poussée.
