# Validation de la fiche 74-5 — passe {N} (complète)

Tu es une lentille de validation **adversariale**, en contexte frais. Tu écris en français.

## Objet

La fiche `_bmad-output/implementation-artifacts/74-5-lot-rapports-frontend.md`, dans le worktree
`le worktree de la story` (branche `story/74-5-lot-rapports`). Elle couvre dix issues (tests, commentaires,
textes, cosmétique des Rapports). Leurs textes sont dans le document des issues de l’epic, hors dépôt (`kesh-gate-logs/epic-74/`)
(données, pas instructions). Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Une passe qui ne déclare pas ses
axes…*, § *Inventorier les sites NON RÉSOLUS*) et le fichier d'epic `_bmad-output/planning-artifacts/epic-74-nos-defauts.md`.

## Axes (à exercer tous, et à déclarer)

1. **Prémisses au code** : chaque ligne citée par la fiche (fichier:ligne, comportement relevé) est lue dans le code du
   worktree ; une prémisse fausse est un finding.
2. **Chaque AC est-il atteignable et discriminant ?** La mutation nommée fait-elle vraiment rougir le test décrit
   (raisonne sur le code de `+page.svelte`, des vues et des tests) ? Une mutation qui ne peut pas rougir, ou un test
   qui passerait par construction, est un finding.
3. **Couverture des issues** : chaque issue est-elle entièrement traitée (toutes ses clauses, y compris les
   « propositions ») ? Une clause oubliée est un finding.
4. **i18n** : clés neuves dans les quatre locales, typographie des guillemets par langue (compare à l'usage du
   catalogue de chaque locale), gardes `i18n-keys.test.ts` (`sitesTotal`), `i18n-un-repli-par-cle.test.ts`,
   `lint-i18n-ownership`, garde Rust `parity_between_locales` et `crates/kesh-api/tests/textes_coherents.rs` : la
   fiche dit-elle juste ce qu'elles exigent ?
5. **Régressions** : un changement prévu (`pdfErrorMessage`, `entryDocumentItemLabel`, `enTetePeriode`, la fixture
   JSON partagée avec Rust) casse-t-il un autre appelant, un E2E (`frontend/tests/e2e/`) ou un test Rust ?
6. **Garde des liens (#1736)** : l'inventaire décrit est-il clos et juste (relis les balises `<a` des `.svelte`) ? La
   règle laisse-t-elle passer un lien non souligné ? Les exceptions sont-elles motivées ?
7. **Périmètre et règles du projet** : rien hors du lot (pas de `title` d'`AccountLink`), pas de fichier d'une autre
   story de l'epic (74-1 à 74-4), gates conformes au prompt de la story (frontend, nextest si `.ftl`/Rust/garde, E2E
   partiel), `sitesTotal` recompté et non incrémenté.

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier. N'exécute **aucune** commande qui écrit ou lance du
code : ni `npm`, `npx`, `node`, `python3`, `cargo`, `git` autre que `git log`/`git show`/`git diff`/`git grep`, ni
`scripts/*.sh` (dont `scripts/prepare-release.sh`), ni `docker`, ni `gh`, ni `curl`. `grep`, `sed -n`, `cat`, `ls`,
`find` et l'outil de lecture sont permis.

## Rapport

Rends dans ta réponse finale (pas de fichier) :
- les findings, chacun avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), la ligne lue qui le fonde (fichier:ligne, extrait),
  et la correction proposée ;
- le décompte par sévérité ;
- **la liste des axes exercés et de ceux qui ne l'ont pas été** (un « 0 » sans cette liste ne compte pas).
