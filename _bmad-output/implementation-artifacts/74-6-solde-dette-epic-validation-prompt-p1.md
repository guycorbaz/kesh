# Validation de la fiche 74-6 — passe {N} ({complète|ciblée})

Tu es une lentille de validation **adversariale**, en contexte frais. Tu écris en français.

## Objet

La fiche `_bmad-output/implementation-artifacts/74-6-solde-dette-epic.md`, dans le worktree de la story (branche
`story/74-6-solde`, chemin donné par l'orchestrateur). C'est la **story de solde** de l'Epic 74 : quatre points de
dette laissés par les revues des stories 74-4a et 74-5. Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Une
passe qui ne déclare pas ses axes…*, § *Propagation post-patch*), le fichier d'epic
`_bmad-output/planning-artifacts/epic-74-nos-defauts.md` (§ 74-6) et les Change Logs des fiches
`74-4a-bulle-compte-donnees-et-rapports.md` et `74-5-lot-rapports-frontend.md` (dette laissée).

{PÉRIMÈTRE : pour une passe ciblée, le diff à relire est donné ici.}

## Axes (à exercer tous, et à déclarer)

1. **Prémisses au code** : chaque ligne citée par la fiche (fichier:ligne, comportement relevé) est lue dans le code
   du worktree ; une prémisse fausse est un finding.
2. **D1 — mêmes résultats** : l'ordre inverse dérivé de `ORDRE_DES_LIGNES` (`crates/kesh-report/src/general_ledger.rs`)
   rend-il exactement les cinq dernières lignes de l'ordre croissant, renversées (ordre total ? `NULL` possibles dans
   une clé ? `line_order` nullable ?) ; la dérivation par remplacement de `ASC` est-elle sûre ; le grand livre et le
   `focus_rank` restent-ils intacts ? La limite E5 est-elle décrite juste ?
3. **AC-2 discriminant** : le jeu décrit est-il constructible par les aides du test (`journal_entries::create` :
   numérotation, ordre des lignes, date antérieure créée en dernier — refus possible ?) ; chaque mutation nommée
   rougit-elle vraiment ? La coupure tombe-t-elle bien à l'intérieur de l'écriture à trois lignes ?
4. **D2/D3 — i18n** : le choix « années pour un nom par défaut, nom entre guillemets sinon » supprime-t-il le
   redoublement dans tous les cas (nom par défaut d'un exercice décalé, nom saisi, sans exercice) ? Guillemets de
   chaque langue conformes à l'usage de son catalogue ? Gardes `i18n-keys.test.ts` (`sitesTotal`),
   `i18n-un-repli-par-cle.test.ts`, `lint-i18n-ownership`, garde Rust de parité des locales et
   `crates/kesh-api/tests/textes_coherents.rs` : la fiche dit-elle ce qu'elles exigent ? Un renommage de variable
   (`$fiscalYear` → `$years`) casse-t-il un test, un E2E (`frontend/tests/e2e/`) ou une garde ?
5. **D4 — la liste des restes** : est-elle juste (clés antérieures à l'Epic 74 : vérifier par `git log`/`git show
   fb291efc2:…`) ? Une clé de l'epic qui redouble est-elle oubliée ?
6. **D5 — la garde de la palette** : (a) à (d) atteignables sur `node_modules/tailwindcss/theme.css` tel qu'installé
   (vingt-six gammes, onze nuances chacune ? d'autres `--color-…-NNN` qui fausseraient (c) ?) ; mutations d'AC-7
   rougissantes ?
7. **D6** : la description de T1 et T2 correspond-elle au code de `AccountInfo.test.ts` et `AccountInfo.svelte` ?
8. **Périmètre et règles** : rien hors de la dette des 74-1 à 74-5, plafond de huit respecté, aucune migration,
   aucun changement de contrat ; gates conformes (nextest complet, frontend, E2E partiel `account-info*`, `reports*`,
   `account-links*`) ; manuel et guide de l'API : la fiche a-t-elle raison de ne rien y changer ?

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier (pas de redirection `>`, `>>`, `tee`). N'exécute
**aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python3`, `cargo`, `git` autre que
`git log`/`git show`/`git diff`/`git grep`, ni `scripts/*.sh` (dont `scripts/prepare-release.sh`), ni `docker`, ni
`gh`, ni `curl`. `grep`, `sed -n`, `cat`, `ls`, `find` et l'outil de lecture sont permis.

## Rapport

Rends dans ta réponse finale (pas de fichier) :
- les findings, chacun avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), la ligne lue qui le fonde (fichier:ligne,
  extrait), et la correction proposée ;
- le décompte par sévérité ;
- **la liste des axes exercés et de ceux qui ne l'ont pas été** (un « 0 » sans cette liste ne compte pas).
