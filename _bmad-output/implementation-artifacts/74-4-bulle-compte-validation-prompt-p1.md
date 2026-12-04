# Validation des fiches 74-4a et 74-4b — passe {N} ({portée})

Tu es une lentille de validation **adversariale**, en contexte frais. Tu écris en français.

## Objet

Les fiches `_bmad-output/implementation-artifacts/74-4a-bulle-compte-donnees-et-rapports.md` et
`74-4b-bulle-compte-saisies.md`, dans le worktree de la story (branche `story/74-4-bulle-compte`), et leurs entrées
C-744-* du registre `epic-74-choix-autonomes.md`. Elles décrivent une bulle d'information « i » sur un compte (nom,
solde d'ouverture de l'exercice, solde à une date, cinq derniers mouvements, lien vers le grand livre), une lecture
serveur neuve `GET /api/v1/accounts/{id}/summary` sans trace, et sa pose dans les Rapports puis dans les saisies.

Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Une passe qui ne déclare pas ses axes…*, § *Règle de splitting
préventif*, § *Travailler à plusieurs développeurs*) et le fichier d'epic
`_bmad-output/planning-artifacts/epic-74-nos-defauts.md` (§ 74-4). La demande du contributeur exige : déclencheur
« i » au clic ou au clavier, bulle sans quitter la page ; nom (sans répéter le numéro), solde actuel, solde d'ouverture
de l'exercice, cinq derniers mouvements liés à leur écriture, « Ouvrir le grand livre » ; partout, saisie comprise,
sans perte de la saisie ; survol = nom seul ; liens d'écriture sans infobulle ; une requête par ouverture, aucune
avant ; droits respectés ; quatre locales.

{Consigne propre à la passe}

## Axes (à exercer tous, et à déclarer)

1. **Prémisses au code** : chaque ligne citée (fichier:ligne, comportement) est lue dans le worktree ; une prémisse
   fausse est un finding. Vérifie en particulier : la trace du grand livre, les aides privées de
   `crates/kesh-report/src/general_ledger.rs`, `fiscal_year_current_at`, les droits des rapports
   (`crates/kesh-api/src/services/rapports.rs`), la garde `crates/kesh-api/tests/services_motif.rs`, le comportement du
   `Popover` de `bits-ui` (cherche-le dans un `node_modules` d'un autre worktree s'il manque dans celui-ci), l'absence de
   garde des modifications non enregistrées sur les formulaires d'écriture et de facture.
2. **Justesse comptable** : la période (exercice en cours à la date), l'ouverture (bilan, résultat), le solde, le signe
   des mouvements, l'exercice décalé, la devise, une date hors exercice : la fiche dit-elle juste et le test prévu
   discrimine-t-il ?
3. **Chaque AC est-il atteignable et discriminant ?** La mutation nommée fait-elle vraiment rougir le test décrit ?
4. **Contrat d'API et gardes du dépôt** : route, rôle, clés d'API, MCP, `404`, `400`, documentation
   (`docs/api-external.md`), tableau des services (`crates/kesh-api/src/services/mod.rs`), gardes de
   `services_motif.rs` et autres tests qui énumèrent routes ou handlers (cherche-les) : la fiche prévoit-elle ce
   qu'elles exigent ?
5. **Interface et accessibilité** : clavier (Entrée, Espace, Échap, Tab), focus, `aria-*`, `title`, lecteurs d'écran,
   bulle dans une cellule de tableau, dans un formulaire (`type="button"`), coût d'une balance de centaines de lignes,
   saisie jamais perdue (le choix du nouvel onglet est-il sûr et suffisant ?).
6. **Inventaire des sites** : la liste des sites couverts et non couverts est-elle close et juste (relis les
   `<AccountLink`, `<LedgerIconLink`, `<AccountAutocomplete` des `.svelte`) ? Un site cher ou risqué pris pour bon
   marché, ou l'inverse ?
7. **Périmètre et règles du projet** : découpage (nombre de modules), i18n (quatre locales, `sitesTotal` recompté,
   `lint-i18n-ownership`), pas de fichier d'une autre story de l'epic (74-1, 74-2, 74-3, 74-5), pas de `CHANGELOG.md`,
   PDF non commité, gates prévus conformes, aucun nom de personne ni chemin de station dans les fichiers versionnés.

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
