# Story 118-5 : tests et dette, sans changement pour l'utilisateur (onze issues)

Status: drafted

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

- **#862** : toujours vraie en partie (doc-comment du QR-IBAN, `kesh-core/src/errors.rs:25` ; « Héritée (langue de l'instance) », `contacts/+page.svelte:892, 1540`). Elle touche `kesh-core`, les contacts, l'assistant et les quatre catalogues : trop de modules. Sa place est la 118-4.
- **#788** : toujours vraie. Elle touche `kesh-report`, un cinquième module, et deux de ses quatre points portent sur la forme de la réponse de l'API.

**Aucune des onze ne révèle un défaut de comportement.**

## Les onze issues

| Issue | Constat au code | Geste | Test |
|---|---|---|---|
| **#2032** | Vraie. Recompté : 28 `begin tx` et 19 `commit tx`, dans quinze fichiers (l'issue disait 25 et 18) | Passer par `routes::tx`. Huit sites n'ont que le pool (`bank_accounts.rs`, sept ; `invoice_pdf_service.rs`, un) : ajouter `begin_sur(pool)`, que `begin` appelle. **Messages inchangés** | Garde de source : plus aucun `"begin tx: {` ni `"commit tx: {` en ligne dans `routes/`, hors `setup.rs` |
| **#2052** | Vraie : `invoice_email.rs:725`, `Utc::now()` | `state.horloge.maintenant().naive_utc()`, toujours **après** le verrou | Test neuf dans `invoice_send_email_e2e.rs` : horloge arrêtée (`common::horloge::avec_horloge`), envoi, `sent_at` égal à l'instant fixé. Il tourne au gate ordinaire. En plus, une fois à la main : `s671_…` sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z`. Le retrait demandé dans `docs/testing.md` est sans objet : ce test n'y est pas nommé |
| **#2233** | Vraie : `letterings.rs:2187` | « (facture à l'état `open` : validée, non réglée, elle n'a pas de groupe) » | Aucun : commentaire |
| **#1283** | Vraie : `bank-import.spec.ts:135` compte avant la fin du chargement | Attendre que `bank-import-list-loading` ait disparu, et vérifier l'absence de `bank-import-list-load-error`, puis compter | La spec, jouée après `backup-restore-new-install.spec.ts` |
| **#834** | Deux trous vrais : préfixe non lié (`camt053/mod.rs:188`), balise fermante discordante (`:165`) | Deux tests dans `camt053_hostile.rs`. Commentaire de `malformed_xml_arguments` : elle ne connaît pas les chaînes | Les deux tests |
| **#864** | P2-1, P2-2, P2-3 vrais. P2-4 sans objet : phrase réécrite (`configuration.tex:489`) | `qr_decode.rs` : page de 2000 × 1000 pt (`None`), et de 4000 × 3000 pt (échelle 0,5), simple témoin ; T3-bis compare aussi `scan-sans-qr.pdf` au générateur. `inbox_import_e2e.rs` : exiger `restants < N`, si la mesure de T0 le permet. Retirer le chemin de poste du doc-comment de T4 | Les tests eux-mêmes |
| **#865** | F1 vrai. F2 sans objet : les codes sont assertés (`supplier_invoices_draft.rs:615, 622, 651`). F4 sans objet : phrase réécrite, elle dit l'ordre | F1 : un quatrième cas, compte de charge passé au type `Asset` depuis le brouillon, attend `InactiveOrInvalidAccounts`. F3 : jouer la mutation du numéro blanc et la consigner | F1 |
| **#806** | 2 et 3 vrais en partie. 5 sans objet : les dossiers nommés n'existent plus | `mcp_contrat.rs`, commentaires seuls. K19 : citer aussi le schéma MCP (`id` facultatif). K15, K21 : `null` est admis aussi. K8 : l'assertion attrape une version codée en dur, non un bump oublié | Aucun : commentaires |
| **#770** | 1 vrai : aucun test n'appelle `decider` avec une IPv4 mappée. Le verdict n'en dépend pas (`client` normalise aussi, `mcp/reseau.rs:71`) ; seule la ligne de journal en dépend. 3 vrai : R022 est faux sous `RUST_LOG=error`. 4 sans objet : R044 réécrite | Test dans `mcp_reseau_e2e.rs` : `decider` appelé avec `::ffff:127.0.0.1`, `127.0.0.1` déclaré mandataire, sous `CaptureTrace`. R022 corrigée (§ *Manuel*) | La ligne porte `pair=127.0.0.1 pair_mandataire=true` |
| **#994** | **À vérifier par un rejeu.** Cause probable : la KF-056 (#931), fermée le 2026-11-15, cinq jours après l'ouverture de l'issue | Trois passages, montage de `docs/testing.md` : `KESH_E2E_CAPTURES_DIR=<dossier> npx playwright test tests/e2e/backup-restore-new-install.spec.ts`, la spec seule, comme dans l'issue. Verts : l'issue se ferme. Rouge : elle reste ouverte, avec le journal ; **on ne corrige pas ici** | Le rejeu |
| **#761** | 2 vrai. 1 et 7 réglés | `ce_qui_n_est_pas_journalise` : ajouter 400 (lot, type réponse, JSON illisible), 403, 405, 413, 415, 401 d'une société non servie, `prompts/get`. Point 3 : jouer la mutation Mq1b | Le test étendu |

**Points déclarés, sans geste** : #834 B2, B4, A1, A3, E2 et le `.trim()` d'A4 ; #806 points 1 et 4 ; #770 points 2 et 5 ; #761 points 4, 5 et 6. Ce sont des remarques de revue ou des cas rares sans effet sur les données. **L'orchestrateur juge à la clôture si elles permettent de fermer l'issue** ; #770 point 5 demande une vérification sur l'installation du Project Lead.

## Critères d'acceptation

1. **AC1** — Les erreurs `begin tx: …` et `commit tx: …` gardent leur texte exact.
2. **AC2** — L'instant d'un rappel envoyé est celui de l'horloge de l'application.
3. **AC3** — Chaque geste du tableau est fait, ou écarté au Dev Agent Record avec sa raison.
4. **AC4** — `git diff` : aucune migration, aucun changement de `docs/api-external.md` ni des catalogues.

## Tâches

- [ ] **T0** — Relire les lignes citées à la tête de la branche. Rejouer #994. Mesurer T12 (#864) : dix passages, pendant qu'un autre gate tourne. **Règle** : si deux fichiers au moins sont traités à chaque passage, l'assertion `restants < N` entre ; sinon elle n'entre pas, et le point est déclaré.
- [ ] **T1 — #2052** : le test d'abord (rouge), puis le geste. Commit séparé.
- [ ] **T2 — #2032**, commit séparé, mécanique.
- [ ] **T3 — Tests seuls** : #834, #864, #865, #770, #761. **T4 — E2E** : #1283.
- [ ] **T5 — Commentaires et manuel** : #2233, #806, R022.
- [ ] **T6 — Gates** : clippy, binaires touchés, `textes_coherents` ; complet et E2E complet au dernier commit de code. Un commentaire de `kesh-db/src/repositories` suffit à exiger le gate complet.

**Rien n'attend la TVA.** La branche de la TVA change `journal_entries.rs` et `invoice_pdf_service.rs`, mais loin des sites de #2032 (`:1545` et `:305`, hors de tout bloc modifié). La story se clôt sans elle. Les autres recoupements, et le site neuf de l'Epic 80, sont au fichier d'epic.

### Mutations

Seulement celles qu'aucun test actuel ne tue.

| Mutation | Test qui rougit |
|---|---|
| M1 : `Utc::now()` remis (`invoice_email.rs:725`) | #2052, horloge arrêtée |
| M2 : un `begin tx` remis en ligne | #2032, garde de source |
| M3 : `check_end_names = false` | #834, balise discordante |
| M4 : préfixe non lié traité comme absent (`String::new()`) | #834, préfixe |
| M5 : `.min(1.0)` retiré (`qr_decode.rs:142-143`) | #864, page de 2000 × 1000 pt |
| M6 : `_ => {}` dans `validate_in_tx` (`supplier_invoices.rs:2664`) | #865 F1 |
| M7 : `to_canonical()` retiré de `decider` (`mcp/reseau.rs:132`) | #770, ligne de journal |
| M8 : une ligne de journal écrite pour une société non servie | #761 |

Huit mutations.

## Manuel

`docs/manual/fr/chapitres/administration/monitoring-et-logs.tex:140` (R022) :

> Kesh écrit un refus au niveau \texttt{warn}, et une admission au niveau \texttt{debug} seulement. Si \texttt{RUST\_LOG} ne laisse passer que les erreurs, aucun des deux ne s'écrit.

Aucune autre règle visible ne change. Pas de recette visuelle : aucun contrôle visible ne change.

## Modules, version, notes de version

**Quatre modules** : `kesh-api`, `kesh-db` (un commentaire et un test), `kesh-import` (tests seuls), specs E2E. Release `c` pour cette story.

*Notes de version* : aucune ligne, rien ne change pour l'utilisateur.

## Angles morts assumés

- **L'ordre « après le verrou »** (#2052) n'a pas de test : il faudrait tenir le verrou de la facture entre le SMTP et l'enregistrement, ce qui coûte plus que le geste. Le geste ne déplace pas la ligne ; la revue le vérifie.
- `setup.rs` garde ses deux messages propres (`setup begin tx`, `setup commit tx`), et `invoice_email.rs` ses `tx: …` : les changer changerait le texte.
- Le `CHECK` SQL du journal n'est pas comparé à l'enum `Journal`, à la différence de celui des rôles. Hors du constat de #1514 ; non traité.

Aucune question ouverte.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Dix-sept issues relues : douze retenues, trois à fermer, deux écartées. Validation à lancer.
- **2026-12-26 — Passe 1 (Fable 5.2, complète, sur `7f320f6c6`) : 0/0/4/8, remédiée.** M1 : le test de #770 juge la ligne de journal. M2 : test de #2052 à horloge arrêtée ; l'ordre après le verrou, angle mort. M3 : mutation remplacée. M4 : #2006 passe à la 118-6, plus rien n'attend la TVA. L1, L2 : au fichier d'epic, pour la 118-6. L3 à L8 : traités. Aucun finding réfuté. Issues : 12 → 11. Critères : 7 → 4. Mutations : 11 → 8. Passe 2 à lancer.
