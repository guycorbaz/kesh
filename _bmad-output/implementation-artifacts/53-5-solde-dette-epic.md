# Story 53-5 : Solde de l'Epic 53 — trois issues P4 de dette des stories de l'epic (#1653, #1656, #1657)

Status: done

*Fiche rédigée le 2026-11-28 (Sonnet 5.5), worktree `kesh-53-5`, branche `story/53-5-solde-dette-epic` partie de `epic/53-ecritures-justes` à `4ac401e36`, par le workflow `bmad-create-story`, en autonomie. Epic 53 « Écritures justes » (réduit le 2026-11-28 : il se clôt avec la release des corrections P1), story de solde. **Aucune migration, aucune règle métier, aucun changement d'API.** Les trois issues sont de la dette de revue de priorité basse : aucune ne touche la comptabilité. Validée en quatre passes (voir le Change Log).*

## Story

En tant que mainteneur de Kesh, je veux solder la dette que les revues des stories 53-1a et 53-3 ont laissée en issues — un raccourci clavier non affirmé par un test, un doc-comment inexact sur le mode d'un verrou, une garde lexicale dont la limite n'est pas écrite —, afin que l'Epic 53 se close sans autre dette de revue qu'ouverte et nommée.

## Choix du lot (plafond de trois issues)

Plafond fixé par le Project Lead le 2026-11-23 : **trois issues** ; la règle du choix est la priorité (P2, P3, P4) puis l'ancienneté. **Dérogation du Project Lead du 2026-11-28** : le lot reste les trois P4 ci-dessous, pour que la release des corrections P1 parte au plus tôt ; les trois P3 de dette de l'epic, #1580, #1590 et #1591, passent à l'**Epic 67**. L'orchestrateur propose #1653, #1656, #1657 ; **les trois sont retenues**, après vérification qu'aucune n'est déjà corrigée (étape 0). Aucune substitution.

## Étape 0 — prémisses relues au code (`4ac401e36`)

**P1 — #1653 reste ouverte (confirmée).** `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte:895-907` : `handleKeydown` pose `e.preventDefault()` (`:898`), puis `(document.activeElement as HTMLElement | null)?.blur()` (`:902`), puis `if (pendingAssistant !== null) return;` (`:904`), puis `if (canSubmit) handleSubmit();`. Le test `JournalEntryForm.assistant.test.ts:91-97` (« Ctrl+S, modale ouverte, n’envoie rien ») affirme `createMock` non appelé et la modale encore présente ; **il n'affirme rien sur `defaultPrevented`** (`grep -n "defaultPrevented"` sur `frontend/src` ne rend aucun test de ce raccourci). Le `fireEvent.keyDown(window, …)` de `@testing-library/svelte` rend un booléen : `false` si un écouteur a appelé `preventDefault()` (c'est le retour de `dispatchEvent`).

**P2 — #1656 reste ouverte (confirmée), avec des numéros de ligne de l'issue périmés.** `crates/kesh-db/src/repositories/journal_entries.rs:1066-1068` (doc-comment de `create_opening_entry`, § « Verrous, dans l'ordre ») écrit : « Les gestes qui **modifient** un compte existant (dont le retypage, `accounts::update`, `archive_guarded`, `reactivate`) prennent `companies` en partage d'abord ». Au code actuel : `accounts::update_in_tx` prend `CompanyLock::Share` seulement si `own_fx_accounts` est `Unchanged`, sinon `CompanyLock::ForUpdate` (`accounts.rs:1221-1225`) ; `accounts::create_in_tx`, idem (`:215-219`, `ForUpdate` si `own_fx_accounts.is_some()`). `archive_guarded` (`:1908`) et `reactivate` (`:2109`) prennent `Share` sans condition. Les numéros de l'issue (`:1148-1152`, `:195-197`) ont bougé de quelques lignes : **la fiche cite ceux d'aujourd'hui**. La conclusion du doc-comment (exclusion au sentinelle `companies FOR UPDATE` de `create_opening_entry`) reste vraie : `FOR UPDATE` et `LOCK IN SHARE MODE` s'excluent. Seul le **mode décrit** est inexact. Une seule occurrence de la formule dans tout le dépôt : `grep -rn "en partage d'abord" crates docs` rend `journal_entries.rs:1067` et, hors production, la fiche 53-3 (`:374`, qui cite l'issue et ne se réécrit pas).

**P3 — #1657 reste ouverte (confirmée).** `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs:184-190` : `ordre_lecture_et_recensement` prend `corps.find(&format!("{LECTURE}("))` et `corps.find("count_by_company(")` dans le corps **masqué** de `create_opening_entry`, puis `la_lecture_des_types_precede_le_recensement` (`:200-208`) compare les deux positions. Une lecture placée sous un `if`, ou après un retour anticipé, garderait sa position textuelle sans s'exécuter sur tous les chemins. La doc du test (`:192-199`) écrit la limite des **noms** (« elle ne connaît que les noms des deux appels »), **pas** celle du **flux** (ordre textuel, non ordre d'exécution). Une occurrence de chaque appel dans le code actuel, comme dit l'issue.

## Acceptance Criteria

### Lot A — #1653 : Ctrl+S, modale ouverte, empêche l'action par défaut du navigateur

1. **AC-1.** Le test `Ctrl+S, modale ouverte, n’envoie rien` (ou un test voisin du même fichier) affirme que l'événement Ctrl+S émis modale ouverte est **annulé** : `const poursuivi = await fireEvent.keyDown(window, { key: 's', ctrlKey: true }); expect(poursuivi).toBe(false);`. Les assertions existantes (`createMock` non appelé, modale présente) sont conservées.
2. **AC-2.** Le test rougit sur **chacune** de ces deux mutations de `JournalEntryForm.svelte` (appliquées à la main, binaire/test relancé, puis restaurées ; consignées au Dev Agent Record) :
   - **M1** : supprimer `e.preventDefault();` (`:898`) → `fireEvent.keyDown` rend `true`, AC-1 échoue ;
   - **M2** : déplacer `e.preventDefault();` **après** `if (pendingAssistant !== null) return;` (`:904`) → modale ouverte, l'événement n'est plus annulé, AC-1 échoue.
3. **AC-3.** Aucun code de production du frontend ne change : le correctif est le test seul. **`blur()` avant le `return` (relevé par #1653) : non traité ici.** Que le `blur()` (`JournalEntryForm.svelte:902`) s'exécute modale ouverte puisse jeter un brouillon de compte, la modale n'étant pas dans le `<fieldset>` ni gérant le focus, n'est pas établi ; le défaut possible sort de la story de solde (plafond de trois issues) et suit son propre chemin : **#1787** (P3), qui recoupe **#1655** (la modale n'est ni inerte ni piégée au focus ; le piège du focus est le remède commun, et le scénario de #1787 n'existe que tant que #1655 est ouverte). Le test d'AC-1 n'asserte rien sur `blur()`.

### Lot B — #1656 : le doc-comment de `create_opening_entry` dit le bon mode de verrou (texte pur)

4. **AC-4.** Le § « Verrous, dans l'ordre » de `create_opening_entry` (`journal_entries.rs`, doc-comment, ~`:1066-1068`) dit que les gestes qui modifient un compte existant prennent `companies` « d'abord (en partage, ou en `FOR UPDATE` quand le geste change ou pose des comptes en devise propres : `update`, `create`) », en nommant les sites vrais au code actuel (`accounts::update_in_tx` : `FOR UPDATE` si `own_fx_accounts` n'est pas `Unchanged` ; `accounts::create_in_tx` : `FOR UPDATE` si le geste pose des comptes en devise propres, `own_fx_accounts.is_some()` ; `archive_guarded`, `reactivate`, `apply_groups` : en partage). `create` figure parmi les gestes qui modifient un compte existant parce que la création d'un compte enfant rend son parent non imputable (`UPDATE accounts SET postable = FALSE`, `accounts.rs:344`) ; la phrase suivante des créations en lot (comptes neufs seulement) reste vraie. La phrase finale reste vraie et reste écrite : ils s'excluent de cette fonction dès son sentinelle.
5. **AC-5.** Vérifié **par grep, sans test** (texte pur) :
   - sur le texte joint, insensible à la coupure de ligne (`sed 's|^/// *||' | tr '\n' ' '` du doc-comment), l'**ancienne** chaîne, `grep -cF "prennent \`companies\` en partage d'abord"` (backticks échappés : le shell ne les exécute pas) → **0** ;
   - contrôle du texte joint, insensible à la coupure de ligne : `sed -n '1055,1085p' crates/kesh-db/src/repositories/journal_entries.rs | sed 's|^/// *||' | tr '\n' ' ' | grep -cF "quand le geste change ou pose des comptes en devise propres"` → **1** (la plage se recale sur le doc-comment de `create_opening_entry`) ;
   - l'**ancienne** chaîne (celle du point précédent, non la nouvelle) sur le texte joint de chaque fichier de `crates` et `docs` → 0 (la fiche 53-3 est hors du périmètre du grep et ne se réécrit pas : elle cite l'issue) ;
   - le diff de `journal_entries.rs` ne porte **que** des lignes `///` (contrôle : `git diff -U0 4ac401e36..HEAD -- crates/kesh-db/src/repositories/journal_entries.rs | grep -E '^[+-]' | grep -vE '^(\+\+\+|---)' | grep -vE '^[+-]///'` → vide ; **sonde positive** : le même pipeline sans le dernier `grep -vE` rend au moins une ligne, faute de quoi le contrôle est vide par construction ; la base `4ac401e36` est fixe pour qu'il tienne après commit).
6. **AC-6.** Le mode décrit pour **chaque** geste est relu au code et la ligne lue citée au Dev Agent Record (`accounts.rs:1221-1225`, `:215-219`, `:1908`, `:2109`, et `apply_groups` `:1619`, en partage : les cinq **appels** de `lock_company_currency_in_tx(`, hors sa définition `:2880` : le `grep -nF` sur `accounts.rs` rend six lignes), jamais déduit de l'issue.

### Lot C — #1657 : la garde d'ordre dit sa limite de flux, et la réduit

Choix de l'agent (l'issue offre « une phrase » ou « une garde de flux ») : **les deux, au moindre coût** — la phrase, et une garde lexicale **de niveau de bloc** qui ferme le cas que l'issue décrit (appel sous une branche), sans prétendre à une analyse de flux.

7. **AC-7.** La doc de `la_lecture_des_types_precede_le_recensement` (`opening_types_sous_verrou_lexical.rs:192-199`) ajoute une phrase : la garde compare l'**ordre textuel**, non l'ordre d'exécution ; elle voit un appel déplacé ; un appel rendu conditionnel lui échappe, et la garde de niveau (`…_au_niveau_du_corps`, AC-8) n'en ferme qu'une partie, avec ses propres limites (AC-11).
8. **AC-8.** Un test neuf `la_lecture_des_types_et_le_recensement_sont_au_niveau_du_corps` (même fichier) exige, dans le corps masqué de `create_opening_entry`, pour **chacun** des deux appels (`lock_types_by_ids_in_tx(`, `count_by_company(`) : **exactement une** occurrence, et une **profondeur d'accolades égale à celle de l'ouverture du corps** à sa position (comptage de `{`/`}` sur le texte masqué, de la première accolade du corps jusqu'à l'appel) — donc ni sous un `if`/`match`/boucle/bloc ni dans une fermeture **à accolades**. Une fermeture sans accolades, une fonction locale ou une macro à parenthèses lui échappent (AC-11). Le développeur relit `corps_masque` (`:173-180`) pour savoir si la tranche inclut l'accolade d'ouverture, et fixe la profondeur attendue en conséquence ; il l'écrit en commentaire.
9. **AC-9.** Sondes négatives, sur une **copie du texte réel** (comme `sonde_negative_l_appel_deplace_apres_le_recensement_rougit`, `:210-`), dans le même fichier : (a) l'appel de lecture enveloppé dans `if true { … }` → AC-8 le voit (rouge) ; (b) l'appel dupliqué (deux occurrences) → rouge. La sonde (a) porte aussi la preuve que la garde d'ordre `la_lecture_des_types_precede_le_recensement`, appliquée à la même copie, **reste verte** (l'appel enveloppé garde sa position textuelle) : la compilation n'entre pas dans une sonde sur copie du texte. Chaque sonde asserte d'abord que sa transformation a bien modifié la copie (ancre unique, comme les sondes existantes) : une sonde dont la substitution ne mord pas serait verte par vacuité.
10. **AC-10.** **Mutations nommées**, appliquées à `create_opening_entry` (`journal_entries.rs`, `let types = super::accounts::lock_types_by_ids_in_tx(…)`), restaurées par `git checkout -- <fichier>` **puis `touch`** (mémoire du dépôt : cargo garde le binaire muté), consignées au Dev Agent Record : **M3** — forme qui **compile** : `let types = if !account_ids.is_empty() { super::accounts::lock_types_by_ids_in_tx(&mut tx, company_id, &account_ids).await? } else { Vec::new() };` (type rendu `Result<Vec<(i64, String)>, DbError>`, `accounts.rs:513-517`) → AC-8 rougit, `la_lecture_des_types_precede_le_recensement` reste verte. Le test d'AC-8 se lance **par son nom** (`cargo nextest run -E 'test(la_lecture_des_types_et_le_recensement_sont_au_niveau_du_corps)'`) et le Dev Agent Record consigne **quels tests rougissent** : les sondes ancrées sur la ligne exacte de l'appel (`sonde_negative_l_appel_deplace_…` et celles d'AC-9) échouent aussi sur M3 et M4, leur rouge n'est donc pas imputable au seul AC-8. *Choix et motif* : une simple enveloppe `if { let types = … }` fait sortir la liaison de portée, `kesh-db` ne compile plus et la seconde moitié de la preuve ne s'observe pas ; la forme `if … else` compile. Elle est **sémantiquement équivalente** (`lock_types_by_ids_in_tx` rend déjà `Ok(vec![])` pour `ids` vide, `accounts.rs:518-520`) : M3 n'est pas un changement de comportement, seulement de forme, que la garde lexicale doit voir. La sonde AC-9 (a) porte la même preuve sur copie ; **M4** — dupliquer la ligne de l'appel → AC-8 rougit.
11. **AC-11.** La doc du test neuf écrit **toute** sa limite, comme l'ensemble clos des sites non résolus : (1) un retour anticipé au niveau du corps, **avant** l'appel ; (2) une fermeture sans accolades ou une fonction locale, appelée sous une branche ; (3) un appel passé en argument d'une macro à parenthèses ; (4) un renommage en alias (déjà écrit en tête du fichier) ; (5) un opérateur à court-circuit au niveau du corps (`let ok = account_ids.is_empty() || …lock_types_by_ids_in_tx(…).await?…;`), appel non exécuté sur un chemin, profondeur 1 et une occurrence ; (6) un attribut de compilation conditionnelle sur l'instruction (`#[cfg(…)] let types = …;`), que ni la profondeur ni le décompte ne voient ; (7) la recherche de sous-chaîne sans frontière d'identifiant (un `recount_by_company(` serait compté), sauf si le test reprend la garde de frontière de `appelants` (`:38-48`). Elle ne prétend à aucune analyse de flux ; c'est à la revue de code de les voir.

### Transverse

12. **AC-12.** Aucun fichier de production Rust ne change hors du doc-comment du lot B ; aucun fichier de production frontend ne change ; aucune migration ; aucune clé i18n ; **aucun changement visible de l'utilisateur** (pas de recette visuelle, pas de ligne de manuel à changer — `grep -rn "Remplacer le brouillon\|Ctrl+S" docs/manual` n'est consulté que pour confirmer l'absence d'écart, résultat consigné).
13. **AC-13.** Les gates de clôture tournent sur le **dernier commit de code** : `scripts/test-fast.sh` (fmt + clippy + nextest), `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; `gate-ci.sh` puisque `kesh-db` est touché (test et doc-comment d'un module de dépôt) ; E2E complet au dernier commit de code (baseline KF-029). Le Dev Agent Record n'affirme que ce qui a tourné.

## Tasks / Subtasks

- [x] **Lot A — #1653** (AC: 1, 2, 3)
  - [x] A.1 Assertion `defaultPrevented` écrite, **verte** sur le code actuel (le défaut est un test absent, non un bug) ; le rouge se prouve par M1 et M2 (A.2).
  - [x] A.2 Mutations M1 et M2 ; capture de chaque rouge ; restauration ; test vert.
- [x] **Lot B — #1656** (AC: 4, 5, 6)
  - [x] B.1 Relire `accounts.rs:1221-1225`, `:215-219`, `:1619`, `:1908`, `:2109` (citer les lignes lues).
  - [x] B.2 Réécrire la phrase du doc-comment ; greps de AC-5, dont le contrôle « que des `///` ».
- [x] **Lot C — #1657** (AC: 7 à 11)
  - [x] C.1 Phrase de limite à la doc de `la_lecture_des_types_precede_le_recensement`.
  - [x] C.2 Test `…_au_niveau_du_corps` + deux sondes négatives (AC-8, AC-9).
  - [x] C.3 Mutations M3 et M4 sur le texte réel ; restauration + `touch` ; garde verte.
- [x] **Clôture** (AC: 12, 13)
  - [x] Gates de clôture et E2E au dernier commit de code ; Dev Agent Record, Change Log (une entrée) ; `sprint-status.yaml` ; recette de la documentation (aucune).

## Dev Notes

- **Périmètre minimal** (`docs/agents-orchestration.md` § 3) : aucune de ces issues n'élargit. Un défaut voisin découvert se **demande en issue** dans le rapport, il ne s'intègre que s'il est mécanique.
- **Commits** : `refs #1653`, `refs #1656`, `refs #1657` seulement ; aucun mot-clé de fermeture (ils vont dans la PR de l'epic). Un commit par lot et par étape franchie (test, mutation, remédiation), et **push de la seule branche `story/53-5-solde-dette-epic` à chaque étape** (CLAUDE.md § *Worktrees et agents*).
- **Modules touchés** : `frontend/src/lib/features/journal-entries` (test), `kesh-db` (doc-comment de `repositories/journal_entries.rs` ; test `tests/opening_types_sous_verrou_lexical.rs`). Au sens du CLAUDE.md (code de production qui change), un seul module : `kesh-db` (doc-comment) ; le domaine `journal-entries` ne reçoit qu'un test. Sous la borne de cinq.
- **Réutiliser, ne pas réécrire** : le comptage de profondeur du lot C s'appuie sur `tests/lexique/mod.rs` (`decouper`, `fonctions`, `bloc_apres` `:120`) ; si une fonction de profondeur y existe ou y est naturelle, la mettre là (DRY), sinon une fonction locale de dix lignes. Le texte est **masqué** (chaînes, commentaires, tests exclus) : les accolades d'une chaîne ne faussent pas le compte.
- **Précondition de M3 et M4** : ils mutent `journal_entries.rs`, le fichier du lot B ; avant la première, `git status --porcelain -- crates/kesh-db/src/repositories/journal_entries.rs` est **vide** (lot B commité), faute de quoi `git checkout -- <fichier>` effacerait le doc-comment.
- **Tests Rust** : binaire ciblé `cargo nextest run -E 'binary(opening_types_sous_verrou_lexical)'` entre deux passes, **sauf** patch qui touche `crates/kesh-db/src/repositories/journal_entries.rs` (ou tout repository) : **gate complet même en cours de boucle** (exception `kesh-db`, CLAUDE.md § *Pendant une boucle de revue*) ; le lot B le touche.
- **Tests frontend** : `scripts/mem-guard.sh npm --prefix frontend run test:unit -- JournalEntryForm.assistant`.
- **Base et ports** : port 3657, bases `kesh_535` et `kesh_e2e_535`, journaux `kesh-gate-logs/e53/s535/`.
- **Manuel** : aucun contrôle visible ni comportement documenté ne change ; `docs/manual/` n'est lu que pour constater l'absence d'écart (AC-12). Le prompt de chaque passe de validation et de revue **nomme** le manuel (CLAUDE.md § *Le prompt d'une passe doit NOMMER le manuel*), PDF aplati compris.
- **Ce qui reste hors de la story** : une garde de **flux** complète (analyse de contrôle) ; non planifiée, la garde de niveau de bloc suffit à la classe décrite. Aucune issue neuve à ouvrir au stade de la fiche.

### Project Structure Notes

- Test frontend : `frontend/src/lib/features/journal-entries/JournalEntryForm.assistant.test.ts` ; test Rust : `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs` (garde lexicale sur le texte, sans base : `grep -c "sqlx::test"` du fichier rend 0, donc rien à déclarer dans `test_schema_guard.rs`, qui ne porte que sur les fichiers montant un migrateur).

### References

- #1653 (53-1a, revue de code P2, L1), #1656 et #1657 (53-3, hors périmètre), #669 (ordre de lecture sous `innodb_snapshot_isolation`), #513.
- `_bmad-output/planning-artifacts/epic-53-ecritures-justes.md` § *Story de solde*.
- `docs/agents-orchestration.md` § 2.1, § 3 ; CLAUDE.md § *Priorités des défauts*, § *Review Iteration Rule*.

## Dev Agent Record

### Agent Model Used

Sonnet 5.5 (`claude-sonnet-5-5`), workflow `bmad-dev-story`, le 2026-11-28, worktree `kesh-53-5`.

### Debug Log References

Journaux dans `/home/gcorbaz/devel/kesh-gate-logs/e53/s535/` : `mutations/M1.log`, `M2.log`, `M3.log`, `M4.log` (premier jeu, `fail-fast`), `M3-bis.log`, `M4-bis.log` (rejeu `--no-fail-fast`, restauration tracée), `test-fast.log`, `gate-ci.log` et `gate-ci.journal`, `front-*.log`, `e2e.log`, `gate-distant.out`.

### Completion Notes List

**Commits de code** : `e235b3b00` (lots A, B, C, dernier commit de code gaté) ; `bca9835db` (F4 de la revue : texte de la doc du test, deux limites de plus ; après les gates, voir plus bas).

**Lot A (#1653)** : assertion `expect(poursuivi).toBe(false)` sur le retour de `fireEvent.keyDown`, verte sur le code actuel (AC-1). **M1** (suppression de `e.preventDefault()`, `JournalEntryForm.svelte:898`) : le test rougit (`expected true to be false`, 1 échec sur 2). **M2** (`preventDefault` déplacé après le `return` de la modale) : même rouge. Fichier restauré par `git checkout --` puis `touch`, arbre propre. `blur()` non traité (AC-3, #1787, #1655).

**Lot B (#1656)** : doc-comment de `create_opening_entry` réécrit (`apply_groups` et `create` ajoutés, mode « en partage, ou `FOR UPDATE` quand le geste change ou pose des comptes en devise propres »). Lignes lues (AC-6), cinq appels de `lock_company_currency_in_tx(` hors la définition `:2880` : `accounts.rs:215-219` (`create_in_tx`, `ForUpdate` si `own_fx_accounts.is_some()`, sinon `Share`), `:1221-1225` (`update_in_tx`, `Share` si `OwnFxAccountsChange::Unchanged`, sinon `ForUpdate`), `:1619` (`apply_groups`, `Share`), `:1908` (`archive_guarded`, `Share`), `:2109` (`reactivate`, `Share`). Greps d'AC-5, rejoués après commit : lignes hors `///` du diff `4ac401e36..HEAD` = **0** ; même pipeline sans le dernier `grep -vE` (sonde positive) = **10** ; nouvelle phrase sur le texte joint = **1** ; ancienne chaîne sur le texte joint = **0** ; `grep -rl "en partage d'abord" crates docs` = vide.

**Lot C (#1657)** : phrase de limite ajoutée à `la_lecture_des_types_precede_le_recensement`, test `la_lecture_des_types_et_le_recensement_sont_au_niveau_du_corps`, sonde `sondes_negatives_l_appel_conditionnel_ou_duplique_rougit` (a et b). Binaire `opening_types_sous_verrou_lexical` : 10 sur 10, avant comme après les mutations. **Mutations, rejeu `--no-fail-fast`** (`M3-bis.log`, `M4-bis.log`, restauration `git checkout --` puis `touch` écrite au journal, `git status --porcelain -- journal_entries.rs` vide) :
- **M3** (forme `if !account_ids.is_empty() { … } else { Vec::new() }`, compile) : 10 tests joués, 7 verts, 3 rouges : `la_lecture_des_types_et_le_recensement_sont_au_niveau_du_corps`, `sondes_negatives_l_appel_conditionnel_ou_duplique_rougit`, `sonde_negative_l_appel_deplace_apres_le_recensement_rougit` (ancre sur la ligne exacte, attendu). **`la_lecture_des_types_precede_le_recensement` reste verte** : la garde d'ordre seule ne voyait pas M3.
- **M4** (appel dupliqué) : mêmes trois rouges, mêmes sept verts, `la_lecture_des_types_precede_le_recensement` verte.
- Le premier jeu (`M3.log`, `M4.log`, `fail-fast`, 8 tests sur 10) établit seulement les deux rouges de l'ancre et du test de niveau ; il n'établissait pas le rouge des sondes d'AC-9, établi par le rejeu. Le test d'AC-8 n'a pas été lancé seul par `test(…)` : tout le binaire l'a été, avec la liste des rouges.

**F4 de la revue de code** (commit `bca9835db`, texte de doc d'un test) : limites écrites : retour anticipé **sous une branche** (le code inatteignable au niveau du corps est signalé par le compilateur) et appel dans la condition d'un `else if`. Après ce commit, jouées : `cargo fmt --check` vert, `cargo clippy -p kesh-db --tests -- -D warnings` vert, binaire `opening_types_sous_verrou_lexical` 10 sur 10. **Le gate complet et l'E2E ci-dessous ont été joués à `e235b3b00`, non à `bca9835db`** : celui-ci ne change que des lignes `///` d'un test, et attend sa passe ciblée.

**Gates (locaux, sur la station, à `e235b3b00`)** : le gate distant sur idefix, `gate-distant.sh story/53-5-solde-dette-epic tout`, **a échoué avec le code 255** (le run attendait le verrou, idefix engorgé ; mon PID `gate-branche.sh` a été tué sur décision du Project Lead, `gate-distant.out` : « code 255 ») ; **il est remplacé par les gates locaux** ci-dessous, dans les voies de `docs/agents-orchestration.md` § 5.1 :
- `test-fast.sh` (voie base, `DATABASE_URL` sur `kesh_535`) : **7 117 tests sur 7 117 passés**, 19 ignorés, `exit 0` ;
- `gate-ci.sh kesh_ci_535` : **7 136 passés, 0 échoué, 23 ignorés**, code 0 ;
- frontend : `npm run check`, `lint-i18n-ownership`, `build` à `exit 0` ; `test:unit` **5 965 tests sur 5 965** ;
- **E2E complet** (voie base, port 3657, base `kesh_e2e_535`, recette de `docs/testing.md` § *Prérequis Playwright local*, backend arrêté par son PID) : **575 passés, 7 échoués, 20 ignorés** (26,1 min) ; les sept échecs sont exactement ceux de la KF-029 (#97) du tableau de `docs/testing.md` § *Les échecs attendus*, jugés fichier par fichier : `mode-expert.spec.ts:26` et `:41`, `onboarding-path-b.spec.ts:65` et `:92`, `onboarding.spec.ts:57`, `:77` et `:150` ; aucun échec de pollution, aucun autre fichier. Vert au sens de la règle.

**Après la revue de code P2 ciblée (Haiku)** : commit `69f1e5095` (limite (5) : condition d'un `while`, lignes `///` seulement : 0 ligne hors `///` dans `git diff -U0 bca9835db..HEAD`). Contrôles joués après ce commit, journaux `s535/revue-fmt.log` (`cargo fmt --all -- --check`, exit 0), `revue-clippy.log` (`cargo clippy -p kesh-db --tests -- -D warnings`, exit 0), `revue-binaire.log` (`opening_types_sous_verrou_lexical` : 10 sur 10, exit 0). **Chronologie** : le rejeu M3-bis a démarré à 18:26:39, deux secondes après `bca9835db` ; sans effet sur le verdict (le rejeu ne dépend que du texte de `journal_entries.rs`, restauré et vérifié propre).

**Écarts** : gate distant remplacé par le local (ci-dessus) ; `kesh_535` migrée et seedée par l'agent ; recette visuelle sans objet (aucun contrôle visible ne change, AC-12) ; manuel inchangé.

### File List

- `frontend/src/lib/features/journal-entries/JournalEntryForm.assistant.test.ts` (test, #1653)
- `crates/kesh-db/src/repositories/journal_entries.rs` (doc-comment seul, #1656)
- `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs` (test et doc, #1657)
- `_bmad-output/implementation-artifacts/53-5-solde-dette-epic.md`, `sprint-status.yaml`, prompts de validation et de revue.

## Change Log

- 2026-11-28 — **Clôture** : revue de code P1 (Opus) 0/0/2/3, puis P2 ciblée (Haiku) 0/0/0/4 sur le dernier commit de remédiation ; LOW de texte corrigés (`69f1e5095`, journaux de contrôle, chronologie, prompt versionné). Aucune passe de plus. Statut `done` ; la fusion dans l'epic revient à l'orchestrateur.
- 2026-11-28 — **Développement terminé, statut `review`** (Sonnet 5.5). Lots A, B, C livrés ; M1 à M4 jouées ; gates locaux verts (test-fast 7 117/7 117, gate-ci 7 136 passés, Vitest 5 965/5 965, E2E 575 passés et sept échecs de la KF-029) ; gate distant remplacé par le local. Revue de code P1 (Opus) 0/0/2/3 : F1 et F2 réglés par cette clôture, F3 rejeu `--no-fail-fast`, F4 deux limites écrites (`bca9835db`, passe ciblée à venir), F5 sans action.
- 2026-11-28 — **Validation terminée** : P1 (Opus) 0/0/3/9, P2 (Sonnet) 0/0/1/3, P3 (Opus) 0/0/1/5, P4 (Sonnet) 0/0/0/5, toutes remédiées ; dérogation du Project Lead du 2026-11-28 au choix du lot. P4 : F2 commandes d'AC-5 sûres pour le shell et chaîne désignée, F3 citation `:215-219`, F4 prompt P4 versionné ; F1 (dérogation) portée par l'orchestrateur ; F5 sans défaut, à surveiller en revue (taille du test du lot C). Statut `ready-for-dev`.
- 2026-11-28 — **F1 (P3) : dérogation du Project Lead** (2026-11-28) : le lot P4 (#1653, #1656, #1657) est conservé contre la règle « priorité puis ancienneté » ; #1580, #1590 et #1591 (P3) passent à l'Epic 67. F1 de la validation P3 est résolu par cette décision.
- 2026-11-28 — **Validation P3 (Opus) : 0/0/1/5, LOW remédiés ; F1 au Project Lead** (rapport `kesh-gate-logs/e53/s535/53-5-validation-p3.md`, prompt versionné `53-5-solde-dette-epic-validation-prompt-p3.md`). F1 (le lot P4 contredit la règle « priorité puis ancienneté ») **non traité**, en attente du Project Lead ; F2 deux limites ajoutées à AC-11 ; F3 six lignes de grep, définition `:2880` comprise, plage `:1221-1225` ; F4 précondition « lot B commité avant M3 » ; F5 #1655 citée avec #1787 ; F6 subjonctif.
- 2026-11-28 — **Validation P2 (Sonnet) : 0/0/1/3, remédiée ; F1 → #1787** (rapport `kesh-gate-logs/e53/s535/53-5-validation-p2.md`, prompt versionné `53-5-solde-dette-epic-validation-prompt-p2.md`). F1 : le motif « focus dans la modale » (non établi, et faux sur le déplacement) est retiré ; `blur()` non traité ici, renvoyé à #1787 (P3) ; F2 AC-10 lance le test d'AC-8 par son nom ; F3 limite (5) de frontière d'identifiant en AC-11 ; F4 greps négatifs d'AC-5 sur texte joint.
- 2026-11-28 — **Validation P1 (Opus) : 0/0/3/9, remédiée** (rapport `kesh-gate-logs/e53/s535/53-5-validation-p1.md`, prompt versionné `53-5-solde-dette-epic-validation-prompt-p1.md`). F1 M3 : forme `if … else` qui compile, équivalente, + preuve sur la sonde AC-9 (a) ; F2 limite complète en AC-8/AC-11 ; F3 gate complet (exception `kesh-db`) ; F4 `apply_groups` ajouté ; F5 condition exacte de `create_in_tx` et raison de sa présence ; F6 diff borné à `4ac401e36` + sonde positive ; F7 grep sur texte joint ; F8 phrase d'AC-7 réécrite ; F9 A.1 renommée ; F10 `blur()` écarté avec sa raison (AC-3) ; F11 écrit comme établi ; F12 push par étape, décompte des modules recompté.
- 2026-11-28 — Fiche rédigée (Sonnet 5.5). Étape 0 : les trois issues sont encore ouvertes au code ; les numéros de ligne de #1656 étaient périmés (citer ceux d'aujourd'hui). Aucune validation encore.
