# Story 76-2-mcp-instructions : Le texte `instructions` du serveur MCP ne dit plus « en lecture seule » (#803)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation à venir. -->

## Story

En tant qu'**agent branché sur le serveur MCP de Kesh**,
je veux que **le texte remis à `initialize` dise vrai** : les outils de lecture ne modifient pas les livres, mais `proposer_prompt` écrit une version de prompt « à valider »,
afin de **ne pas me croire privé d'un outil qui existe, ni sûr d'une garantie qui n'est que partielle**.

- Issue : [#803](https://github.com/guycorbaz/kesh/issues/803) (P3, refs #723). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Un texte de production et ses littéraux de test. Aucune migration, aucun changement d'API ni de règle métier** : la liste des clés d'`InitializeResult` ne bouge pas.
- Modules (un) : `kesh-api` (`mcp/textes.rs` et deux fichiers de test).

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
- **AC5 — Notes de version.** « Le texte que le serveur MCP remet à l'agent à l'ouverture de session ne prétend plus que tous les outils sont en lecture seule : il dit qu'aucun outil ne modifie les livres et que `proposer_prompt` dépose une version à valider (#803). »
- **AC6 — Les autres textes « lecture seule » vérifiés, non changés.** `TEXTE_ENTETE_DONNEES` (`textes.rs:164`, « Données lues … en lecture seule. », figé par `mcp_contrat.rs:606` et `:1136`, `mcp_transport_e2e.rs:1078`, `common/mcp_pieges.rs:146`) décrit des données lues : exact, **non changé**. Les prompts standard (`kesh-db/src/entities/mcp_prompt_standards.rs:26-57`) décrivent ce que l'agent fait des livres : exacts, **non changés** (textes versionnés en base). `kesh_version.rs:36` (« lecture seule ou non ») : exact.

## Tests rouges d'abord

1. Changer **d'abord** les deux littéraux de test (`INSTRUCTIONS_ATTENDUES` et celui de `mcp_transport_e2e.rs`) vers le texte de l'AC1, sans toucher la production : `cargo nextest run -E 'binary(mcp_contrat) | binary(mcp_transport_e2e)'` **rouge** sur `k01_initialize_version_servie` et `initialize_ping_prompts`. La production change ensuite, **vert**.
2. Un test d'unité de `textes.rs` (nouveau, dans le `mod tests` existant, `:331`) : `INSTRUCTIONS` contient `proposer_prompt`, `prompts:write` et « approbation » et ne contient **ni** « en lecture seule : » **ni** « Seul l'outil » — il tue une régression de la seule production sans toucher aux littéraux.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration : cargo garde le binaire muté)

- **M1** : retirer `proposer_prompt` du texte de production → K1 et `initialize_ping_prompts` rougissent.
- **M2** : remettre « en lecture seule : » en tête → le test d'unité (2) rougit.
- **M3** : retirer la consigne de relecture des envois de la production → `initialize_ping_prompts` rougit (AC2).

## Manuel

`docs/manual/fr/admin-manual.tex:3783` et `:3813` **disent déjà vrai** (relus à la validation P1, PDF aplati compris : « un appel n'écrit que sa trace … et, sous une clé à validation requise, l'envoi qu'il dépose, et `proposer_prompt` une version de prompt à valider ») ; aucune ligne n'est à changer pour le fond. **Le texte de l'AC1 doit rester d'accord avec cette phrase** (règle du 2026-12-02 : une règle visible s'écrit au manuel) ; **ajouter au manuel**, en une phrase près de `:3783`, que le serveur remet à l'agent, à l'ouverture de session, un texte (`instructions`) qui ne promet qu'une chose : les outils ne modifient pas les livres. À **vérifier** au développement, sur le `.tex` et sur le **PDF aplati** (`pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`) : qu'aucune phrase ne cite l'ancien texte des `instructions`. Si le PDF versionné est en retard, c'est la régénération de la release qui le rattrape, non cette story. Manuel DE/IT/EN : inexistants (README seulement).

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

## Validation P1

Passe 1, complète, contexte frais (Sonnet 5.5, `bmad-create-story validate`). **Décompte : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 2 LOW, tous remédiés.**

- **M1 (MEDIUM)** : le texte proposé à l'AC1, « seul `proposer_prompt` écrit », est faux comme l'ancien : un appel écrit sa trace et, sous une clé à validation, l'envoi (`admin-manual.tex:3783`). Réécrit : « aucun outil ne modifie les livres » plus `proposer_prompt` sous `prompts:write` ; test d'unité et AC5 alignés.
- **L1** : le manuel (déjà exact) reçoit une phrase sur le texte d'ouverture de session (règle du 2026-12-02), et doit rester d'accord avec l'AC1. **L2** : autres textes « lecture seule » inventoriés (AC6), tous exacts, non changés ; `mod tests` de `textes.rs` existe (`:331`).

**Axes exercés** : réalité du symptôme (`textes.rs:149`) ; trois sites du littéral et leurs lignes ; autres citations de `INSTRUCTIONS` (aucune) ; grep « lecture seule » sur `crates/`, `docs/`, `website/`, `frontend/src` (inventaire AC6) ; portée de `proposer_prompt` (`repartiteur.rs`) ; exactitude du texte proposé contre le manuel (`.tex` et PDF aplati, `:3783` et `:3813`) ; AC, test rouge, mutations. **Non exercés** : exécution des tests ; appel `initialize` réel ; grep de `lecture seule` dans les quatre locales (`kesh-i18n` : aucune occurrence MCP, mais l'inventaire reste au grep ci-dessus) ; manuels DE, IT, EN (seul un `README.md`) ; brochure.
