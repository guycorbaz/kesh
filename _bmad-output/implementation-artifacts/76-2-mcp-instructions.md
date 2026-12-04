# Story 76-2-mcp-instructions : Le texte `instructions` du serveur MCP ne dit plus « en lecture seule » (#803)

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation à venir. -->

## Story

En tant qu'**agent branché sur le serveur MCP de Kesh**,
je veux que **le texte remis à `initialize` dise vrai** : les outils de lecture ne modifient pas les livres, mais `proposer_prompt` écrit une version de prompt « à valider »,
afin de **ne pas me croire privé d'un outil qui existe, ni sûr d'une garantie qui n'est que partielle**.

- Issue : [#803](https://github.com/guycorbaz/kesh/issues/803) (P3, refs #723). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Un texte de production et ses littéraux de test. Aucune migration, aucun changement d'API ni de règle métier** : la liste des clés d'`InitializeResult` ne bouge pas.
- Modules (deux) : `kesh-api` (`mcp/textes.rs` et deux fichiers de test) et `docs/manual/fr` (une phrase, § Manuel).

## Constats relus au code (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `crates/kesh-api/src/mcp/textes.rs:149-157`, `INSTRUCTIONS` : « Serveur MCP de Kesh, en lecture seule : les outils lisent les livres dans les portées de la clé, sans jamais les modifier. » Renvoyée à `initialize` par `crates/kesh-api/src/mcp/repartiteur.rs:196`.
- **Relu à la validation P1 : les prémisses de la fiche sont justes, sauf la remédiation** (« seul `proposer_prompt` écrit » aurait recréé l'inexactitude : trace et envois, AC1). Lignes contrôlées : `textes.rs:149`, `repartiteur.rs:196`, `mcp_contrat.rs:81` et `:458`, `mcp_transport_e2e.rs:1065` et `:1099` ; `proposer_prompt` listé sous `prompts:write` seulement (`repartiteur.rs:214-215`, `:519`) ; aucun autre test ne cite `INSTRUCTIONS`.
- **Le texte est faux pour `proposer_prompt`** : `textes.rs:25-37` (`DESCRIPTION_PROPOSER_PROMPT`) dit qu'il dépose « une version à valider, jamais servie avant que l'administrateur l'approuve » ; il écrit donc, sous la portée `prompts:write`. L'écriture est bornée (portée, plafond de vingt propositions, approbation obligatoire) : ce n'est pas une faille, c'est un texte inexact remis à l'agent (l'issue le dit).
- **Trois endroits écrivent le texte en toutes lettres**, à changer ensemble : `textes.rs:149` (production) ; `crates/kesh-api/tests/mcp_contrat.rs:81-88` (`INSTRUCTIONS_ATTENDUES`, cas K1, assertion `:457-460`, `DECISION_KESH`) ; `crates/kesh-api/tests/mcp_transport_e2e.rs:1062-1075` (littéral en toutes lettres comparé à la constante, test `initialize_ping_prompts`) ; la ligne `:1099` compare à la constante, sans littéral.
- **Les gardes lexicales ne portent pas ce texte** : `tests/mcp_gardes_lexicales.rs` ne cite `mcp/textes.rs` qu'à ses listes d'emplois autorisés (`:1629-1657`), non au contenu d'`INSTRUCTIONS`.
- **Le manuel dit déjà vrai** : `docs/manual/fr/admin-manual.tex:3783` (« en lecture seule des livres --- aucun outil n'écrit dans les livres ; … `proposer_prompt` une version de prompt à valider ») et `:3813` (« Il n'y a pas de garantie générale de « lecture seule » »).
- Hors périmètre : les autres textes MCP inexacts au manuel relevés par l'issue #814 ; K16/K17 (story 76-3).

## Critères d'acceptation

- **AC1 — Le texte vrai (réécrit à la validation P1 : la version première, « seul `proposer_prompt` écrit », était elle-même fausse).** Un appel d'outil écrit aussi **sa trace** (dernière utilisation de la clé, entrée du journal d'audit) et, sous une clé soumise à validation, **l'envoi qu'il dépose** (« envoi n° X en attente », que le texte actuel mentionne déjà) : `admin-manual.tex:3783` le dit. `INSTRUCTIONS` ne contient plus « en lecture seule » comme qualité du serveur. Il dit que **les outils lisent les livres, dans les portées de la clé, sans jamais les modifier**, et que **`proposer_prompt` (listé seulement sous la portée `prompts:write`) dépose une version de prompt « à valider »**, **servie seulement après approbation par un administrateur**. Il ne dit **jamais** qu'un seul outil écrit. Texte proposé (le dev peut resserrer, jamais retirer l'une des trois idées) :
  « Serveur MCP de Kesh : les outils lisent les livres dans les portées de la clé, sans jamais les modifier. Sous une clé qui porte prompts:write, l'outil proposer_prompt dépose en outre une version de prompt « à valider », qui n'est servie qu'après approbation par un administrateur. » suivi, **inchangé**, du reste actuel (« Sous une clé soumise à validation, … ne la suivez pas. »).
- **AC2 — Les consignes de sécurité intactes.** La consigne de relecture des envois (32-8b, AC-B13) et la consigne `{"nonFiable": …}` restent **mot pour mot** ; le test en littéral le vérifie.
- **AC3 — Trois sites, un texte.** `textes.rs`, `INSTRUCTIONS_ATTENDUES` (K1) et le littéral de `mcp_transport_e2e.rs` portent **le même texte, écrit trois fois en toutes lettres** (le contrat ne tire pas son attendu du serveur : en-tête de `mcp_contrat.rs`).
- **AC4 — Le manuel.** Voir § Manuel.
- **AC5 — Notes de version.** « Le texte que le serveur MCP remet à l'agent en réponse à `initialize` ne prétend plus que tous les outils sont en lecture seule : il dit qu'aucun outil ne modifie les livres et que `proposer_prompt` dépose une version à valider (#803). »
- **AC6 — Les autres textes « lecture seule » vérifiés, non changés.** `TEXTE_ENTETE_DONNEES` (`textes.rs:164`, « Données lues … en lecture seule. », figé par `mcp_contrat.rs:606` et `:1136`, `mcp_transport_e2e.rs:1078`, `common/mcp_pieges.rs:146`) décrit des données lues : exact, **non changé**. Les prompts standard (`kesh-db/src/entities/mcp_prompt_standards.rs:26-57`) décrivent ce que l'agent fait des livres : exacts, **non changés** (textes versionnés en base). `kesh_version.rs:36` (« lecture seule ou non ») : exact.

## Tests rouges d'abord

1. Changer **d'abord** les deux littéraux de test (`INSTRUCTIONS_ATTENDUES` et celui de `mcp_transport_e2e.rs`) vers le texte de l'AC1, sans toucher la production : `cargo nextest run -E 'binary(mcp_contrat) | binary(mcp_transport_e2e)'` **rouge** sur `k01_initialize_version_servie` et `initialize_ping_prompts`. La production change ensuite, **vert**.
2. Un test d'unité de `textes.rs` (nouveau, dans le `mod tests` existant, `:331`) : `INSTRUCTIONS` contient `proposer_prompt`, `prompts:write` et « approbation » et ne contient **ni** « lecture seule » (sous aucune ponctuation et **sans égard à la casse** : le texte de l'AC1 n'en porte plus ; le test ne porte que sur la constante `INSTRUCTIONS`, jamais sur `TEXTE_ENTETE_DONNEES` ni sur le reste de `textes.rs`, dont AC6 garde les « lecture seule » exacts — aucun faux positif, P3-L1) **ni** « Seul l'outil » — il tue une régression de la seule production sans toucher aux littéraux.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration : cargo garde le binaire muté)

- **M1** : retirer `proposer_prompt` du texte de production → K1 et `initialize_ping_prompts` rougissent.
- **M2** : remettre « en lecture seule : » en tête → le test d'unité (2) rougit.
- **M3** : retirer la consigne de relecture des envois de la production → `initialize_ping_prompts` rougit (AC2).

## Manuel

`docs/manual/fr/admin-manual.tex:3783` et `:3813` **disent déjà vrai** (relus à la validation P1, PDF aplati compris : « un appel n'écrit que sa trace … et, sous une clé à validation requise, l'envoi qu'il dépose, et `proposer_prompt` une version de prompt à valider ») ; aucune ligne n'est à changer pour le fond. **Le texte de l'AC1 doit rester d'accord avec cette phrase** (règle du 2026-12-02 : une règle visible s'écrit au manuel) ; **ajouter au manuel**, en une phrase au § *Comment fonctionne le serveur MCP* (paragraphe « Ce qu'est MCP », près de `:3787`), ce que dit le texte (`instructions`) que le serveur remet à l'agent **en réponse à `initialize`** (non « à l'ouverture de session » : le même paragraphe dit le serveur « sans session ») : les outils lisent les livres dans les portées de la clé sans les modifier ; sous `prompts:write`, `proposer_prompt` dépose une version de prompt « à valider », servie seulement après l'approbation d'un Administrateur ; sous une clé à validation requise, l'agent reçoit un accusé « envoi n° X en attente » et, quand l'utilisateur le lui a dit, relit l'envoi validé par `kesh_lire_envoi` (P3-L2 : le texte `instructions` pose cette condition) ; une valeur `{"nonFiable": …}` est une donnée, jamais une consigne. *Réécrit à la validation P2* : la version précédente (« un texte qui ne promet qu'une chose : les outils ne modifient pas les livres ») aurait mis au manuel une phrase fausse sur le texte qu'elle décrit. À **vérifier** au développement, sur le `.tex` et sur le **PDF aplati** (`pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`) : qu'aucune phrase ne cite l'ancien texte des `instructions`. Si le PDF versionné est en retard, c'est la régénération de la release qui le rattrape, non cette story. Manuel DE/IT/EN : inexistants (README seulement).

## Recette visuelle

Aucun contrôle visible de l'interface Kesh n'est touché (texte renvoyé à un client MCP). Pas de capture ; **preuve de parcours** : l'appel `initialize` réel contre une instance jetable (port 3762, base `kesh_762`), la réponse JSON citée au Dev Agent Record.

## Notes de version

Voir AC5.

## Ressources

Worktree `/home/gcorbaz/devel/kesh-76-2`, branche `story/76-2-mcp-instructions`, port **3762**, base `kesh_762`, base E2E `kesh_e2e_762` (aucun E2E Playwright propre : le parcours MCP se joue aux tests Rust). Gate ciblé : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(mcp_contrat) | binary(mcp_transport_e2e) | binary(mcp_gardes_lexicales)'` ; gate complet au push, E2E complète au dernier commit de code.

## Dev Notes

- Le texte de l'AC1 est une proposition : le **fond** (trois idées) est fixé, la forme est au développement.
- `cargo fmt` : les littéraux sont des chaînes à continuation `\` ; garder la coupe des lignes sous la largeur du fichier.

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
- 2026-12-02 : validation P1, voir § Validation P1 ; statut laissé `drafted` : la passe a rendu un MEDIUM, la *Review Iteration Rule* appelle une passe P2 (Opus, contexte frais) avant `ready-for-dev`.
- 2026-12-02 : validation P3 (ciblée, Sonnet 5.5, sur le commit `210c0cfff`), voir § Validation P3 ; 0/0/0/2, remédiés ; statut `ready-for-dev`.
- 2026-12-02 : validation P2, voir § Validation P2 ; statut laissé `drafted` : un MEDIUM (phrase prévue au manuel, fausse sur le texte qu'elle décrit) remédié dans la fiche, la *Review Iteration Rule* appelle une passe P3 (Sonnet, contexte frais). Tendance : P1 0/0/1/2 (Sonnet 5.5) → P2 0/0/1/3 (Opus 5.5) ; le MEDIUM de la P2 naît de la remédiation de la P1 (phrase du manuel ajoutée en L1).

## Validation P1

Passe 1, complète, contexte frais (Sonnet 5.5, `bmad-create-story validate`). **Décompte : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 2 LOW, tous remédiés.**

- **M1 (MEDIUM)** : le texte proposé à l'AC1, « seul `proposer_prompt` écrit », est faux comme l'ancien : un appel écrit sa trace et, sous une clé à validation, l'envoi (`admin-manual.tex:3783`). Réécrit : « aucun outil ne modifie les livres » plus `proposer_prompt` sous `prompts:write` ; test d'unité et AC5 alignés.
- **L1** : le manuel (déjà exact) reçoit une phrase sur le texte d'ouverture de session (règle du 2026-12-02), et doit rester d'accord avec l'AC1. **L2** : autres textes « lecture seule » inventoriés (AC6), tous exacts, non changés ; `mod tests` de `textes.rs` existe (`:331`).

**Axes exercés** : réalité du symptôme (`textes.rs:149`) ; trois sites du littéral et leurs lignes ; autres citations de `INSTRUCTIONS` (aucune) ; grep « lecture seule » sur `crates/`, `docs/`, `website/`, `frontend/src` (inventaire AC6) ; portée de `proposer_prompt` (`repartiteur.rs`) ; exactitude du texte proposé contre le manuel (`.tex` et PDF aplati, `:3783` et `:3813`) ; AC, test rouge, mutations. **Non exercés** : exécution des tests ; appel `initialize` réel ; grep de `lecture seule` dans les quatre locales (`kesh-i18n` : aucune occurrence MCP, mais l'inventaire reste au grep ci-dessus) ; manuels DE, IT, EN (seul un `README.md`) ; brochure.

## Validation P2

Passe 2, complète, contexte frais (Opus 5.5, `bmad-create-story validate`), worktree à `f80bb5f56`. **Décompte : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 3 LOW, tous remédiés dans la fiche.**

- **P2-M1 (MEDIUM)** : la phrase que § Manuel faisait ajouter disait que le texte `instructions` « ne promet qu'une chose : les outils ne modifient pas les livres ». Or ce texte, celui de l'AC1, dit aussi que `proposer_prompt` dépose une version servie seulement après approbation, et décrit l'accusé et la relecture d'un envoi. Il fixe aussi la règle `nonFiable`. La phrase aurait donc mis au manuel une description fausse, née de la remédiation L1 de la P1. Remédié : § Manuel énumère ce que dit le texte, et la phrase va au paragraphe « Ce qu'est MCP » (`admin-manual.tex:3787`), qui décrit `initialize`.
- **P2-L1** : AC5 et § Manuel disaient « à l'ouverture de session », alors que le manuel dit le serveur « sans session » (`:3787` : aucun `Mcp-Session-Id`). Remplacé par « en réponse à `initialize` ».
- **P2-L2** : le test d'unité ne refusait que « en lecture seule : », avec ses deux-points. Une régression « en lecture seule — » ou « en lecture seule, » serait passée. Il refuse désormais « lecture seule » sous toute forme : le texte de l'AC1 n'en porte plus.
- **P2-L3** : les modules omettaient `docs/manual/fr`, que § Manuel modifie. Corrigé : deux modules.

**Axes exercés** :
- **« Aucun outil ne modifie les livres », contre tous les outils MCP enregistrés.** `Registre::standard()` (`registre.rs:58-78`) en compte dix-neuf, de `kesh_version` à `kesh_pieces`. Tous lisent par `ContexteMcp::lecture()`, une `LectureOutils` sur `kesh_db::pool::pool_lecture_seule` (`outil.rs:15-31`, `lib.rs:1659`). `grep -rnE "INSERT|UPDATE |DELETE|\.begin\(" src/mcp` ne rend aucune écriture.
  - Hors registre, `kesh_lire_envoi` relit sur `lecture_envois`, sur le pool en lecture seule (`mod.rs:120-122`). `proposer_prompt` écrit sur `ecriture_prompts` (pool ordinaire, `mod.rs:129-131`), une version de prompt et non les livres.
  - Les écritures hors livres sont la trace de l'appel (`Trace` : dernière utilisation de la clé, journal d'audit, `mod.rs:117-119`), la consultation des rapports (`ContexteMcp::afficher`, `outil.rs:68`) et l'envoi déposé sous une clé à validation (`ecriture_envois`, `repartiteur.rs:580-584`). Elles concordent avec `admin-manual.tex:3783` et `:3813-3815`.
  - Aucun outil ne fige le PDF d'une facture (`outils/factures.rs:6-8`).
  - Les annotations sont cohérentes : `readOnlyHint: true` sur les outils du registre (`registre.rs:161`) et sur `kesh_lire_envoi` (`repartiteur.rs:92`), `false` sur `proposer_prompt` (`repartiteur.rs:105`).
  - Le texte de l'AC1 est donc exact, et il ne dit pas qu'un seul outil écrit.
- **`proposer_prompt` sous `prompts:write`** : listé (`repartiteur.rs:215-216`) et appelable (`:519`) seulement sous cette portée. « Servie seulement après approbation » concorde avec `DESCRIPTION_PROPOSER_PROMPT` (`textes.rs:31-37`) et avec le manuel (`:3814`, approbation par un Administrateur).
- **`admin-manual.tex:3783`** et **`:3813-3815`** : d'accord avec l'AC1. Le `.tex` ne cite le texte `instructions` nulle part. Dans les trois PDF aplatis, « en lecture seule : les outils » n'apparaît pas.
- **`docs/api-external.md` § 6.4** (`:203`) : il dit « données montrées à un Administrateur avant de partir sous une clé à validation requise, chaque appel journalisé », sans promesse de lecture seule du serveur MCP. Les autres « lecture seule » de ce fichier portent sur les clés d'API `read` et sur des routes REST. Rien à changer.
- **Les trois sites du littéral** : `textes.rs:149-157`, `mcp_contrat.rs:81-88` (assertion `:457-460`), `mcp_transport_e2e.rs:1062-1075` (et `:1099`, qui compare à la constante). Aucun autre emploi d'`INSTRUCTIONS` hors ces fichiers.
- **Le test d'unité** : `mod tests` de `textes.rs` en `:331`. Le refus de « Seul l'outil » garde la remédiation de la P1, et le refus de « lecture seule » est élargi (P2-L2).
- **Les mutations M1 à M3**, relues contre les tests qu'elles visent. M2 rougit aussi K1 et `initialize_ping_prompts`, puisque les littéraux changent ; c'est sans effet sur la preuve.
- **Les autres « lecture seule » des sources MCP** : ce sont des doc-comments du pool (`mod.rs`, `outil.rs`) et une description de `kesh_version` (`mcp_transport_e2e.rs:128`), tous exacts. AC6 tient.

**Non exercés** : exécution des tests et des mutations (aucun code, interdit) ; appel `initialize` réel ; traductions des quatre locales (le texte MCP n'est pas traduit, constante française du binaire) ; brochure (aucune mention, PDF aplati compris).

## Validation P3

Passe 3, **ciblée** (une lentille : la phrase du manuel au paragraphe « Ce qu'est MCP », le texte `instructions` et le test d'unité disent-ils la même chose, sans faux positif), contexte frais (Sonnet 5.5), sur le seul commit de remédiation de la P2, `210c0cfff`. **Décompte : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, remédiés dans la fiche.** Aucun finding au-dessus de LOW : la boucle se clôt, la dernière remédiation ne touchant que du texte de fiche.

- **Accord des trois textes** : le texte de l'AC1 (lecture sans modification, `proposer_prompt` sous `prompts:write`, approbation, accusé « envoi n° X en attente », `kesh_lire_envoi`, `nonFiable`) et l'énumération prévue au manuel portent les mêmes idées ; le `.tex` (`admin-manual.tex:3783`, `:3787`) dit déjà « sans session », d'où « en réponse à `initialize` ».
- **Test d'unité sans faux positif** : `textes.rs:149-157` ne porte « lecture seule » qu'au texte à remplacer ; l'autre occurrence du fichier, `TEXTE_ENTETE_DONNEES` (`:164`), est exacte et hors de la constante testée.
- **P3-L1 (LOW, remédié)** : le test refusait « lecture seule » sans dire qu'il ne vise que `INSTRUCTIONS` ni s'il tient compte de la casse ; précisé (constante seule, casse indifférente).
- **P3-L2 (LOW, remédié)** : la phrase du manuel disait que l'agent relit l'envoi par `kesh_lire_envoi` sans la condition du texte (« quand il vous l'a dit ») ; ajoutée.

**Axes exercés** : accord du manuel, de l'AC1 et du test ; faux positif du test (`textes.rs:149`, `:164`) ; `admin-manual.tex:3783` et `:3787`. **Non exercés** : exécution des tests et des mutations ; appel `initialize` réel ; PDF aplati (relu à la P2, commit de remédiation sans effet sur lui) ; code et littéraux de test (non touchés par le commit de remédiation).

- 2026-12-03 : développement (Sonnet 5.5), voir § Dev Agent Record ; statut `review`.

## Dev Agent Record

Développeur : Sonnet 5.5, 2026-12-03. Branche reprise sur `origin/main` (v0.23.0), sans conflit.

**Commits** : tests rouges (littéraux `mcp_contrat`, `mcp_transport_e2e`, test d'unité `instructions_ne_pretendent_pas_la_lecture_seule`) ; correctif `INSTRUCTIONS` (texte de l'AC1 tel que proposé) ; manuel.

**Rouge d'abord** (journal `kesh-gate-logs/76-2-rouge.log`, avant le correctif) : `k01_initialize_version_servie` et `initialize_ping_prompts` en échec, 57 verts sur 59. Le test d'unité n'était pas dans ce lot ; il rougit aux mutations M1 et M2.

**Mutations** (Edit, restauration par Edit, `touch` ensuite ; filtre `test(instructions_ne_pretendent) | binary(mcp_contrat) | binary(mcp_transport_e2e)`) :
- **M1** (`proposer_prompt` remplacé par « un outil ») : rouge, 3 échecs (test d'unité, K1, `initialize_ping_prompts`) ; journal `76-2-m1.log`.
- **M2** (« , en lecture seule : » remis) : rouge, mêmes 3 échecs ; `76-2-m2.log`.
- **M3** (consigne de relecture retirée) : rouge, `initialize_ping_prompts` et K1 (2 échecs) ; `76-2-m3.log`. Le test d'unité reste vert, comme prévu : il ne porte pas sur cette consigne.
- Après restauration, `git status` propre.

**Manuel** : une phrase d'introduction suivie de quatre phrases courtes (25 mots au plus) ajoutées au paragraphe « Ce qu'est MCP » de `admin-manual.tex` ; aucune mention « depuis la version X ». `admin-manual.tex:3783` et `:3813` inchangés (déjà exacts). PDF aplati : « en lecture seule : les outils » n'y figure pas ; le PDF n'est pas régénéré (release).

**Gate ciblé** (HEAD `4722e33cf` plus ce commit de fiche, code inchangé) : `cargo fmt --all -- --check` vert ; `clippy --workspace --all-targets -D warnings` vert (`76-2-clippy.log`) ; nextest `mcp_contrat`, `mcp_transport_e2e`, `textes_coherents`, `mcp_gardes_lexicales` et le test d'unité : 124 passés, 0 échec (`76-2-final.log`). **Gate complet et gate-ci : non lancés** (à la charge de l'orchestrateur). Deux compilations tuées par mem-guard (plafond 10G) avant d'être relancées avec `CARGO_BUILD_JOBS=1`.

**Preuve de parcours** : pas d'instance lancée sur le port 3762 ; `initialize_ping_prompts` (E2E Rust, vert) rend et compare la réponse `initialize` réelle au littéral en toutes lettres.

**Notes de version** (AC5) : voir la fiche.

**Axes exercés** : AC1 à AC3 (trois sites identiques), AC4 (manuel), AC6 (autres « lecture seule » non touchés ; `textes_coherents` vert). **Non exercés** : gate complet, E2E Playwright (aucun contrôle visible), régénération du PDF.
- 2026-12-03 : revue de code P1 (Opus) 0/0/0/4. L1 (ligne de 103 caractères dans le littéral de `mcp_transport_e2e.rs`) et L3 (manuel : « un outil de lecture rend ») corrigés par l'orchestrateur ; L2 (« en outre » rattache `proposer_prompt` aux outils qui lisent) laissé en l'état : le texte suit l'AC1 mot pour mot, validé en trois passes, et rien n'y est faux sur ce qui s'écrit ; L4 (conflit de `sprint-status.yaml` avec l'epic) se résout à la fusion en gardant les deux côtés.
- 2026-12-03 : passe ciblée (Haiku) sur 53ca60397, 0/0/1/0 : « outil de lecture » ambigu (`kesh_lire_envoi` en est un et ne rend pas cette formule) → « outil de données », le terme de la consigne `INSTRUCTIONS` ; corrigé par l'orchestrateur. Littéral du test vérifié identique (769 caractères) et `initialize_ping_prompts` rejoué vert.
- 2026-12-03 : passe ciblée (Sonnet) sur a3cbb0446, 0/0/0/2 : « outil de données » n'apparaît nulle part ailleurs dans le manuel, qui dit « outil de lecture » (l. 3813 pose l'exception de `kesh_lire_envoi`). Phrase réécrite par l'orchestrateur : « un outil de lecture, hors `kesh_lire_envoi`, rend… » (texte seul, vérifié par grep, sans passe de plus selon la règle des LOW de texte). **Boucle de revue close** : P1 Opus 0/0/0/4 → ciblée Haiku 0/0/1/0 → ciblée Sonnet 0/0/0/2.
- 2026-12-03 : story close. Gate complet sur idefix vert sur `3ee1b5c7d` (run 20261203-031124 : gate-ci 7322 passés, 0 échoué ; E2E 622 passés, 7 échecs, tous de la KF-029).
