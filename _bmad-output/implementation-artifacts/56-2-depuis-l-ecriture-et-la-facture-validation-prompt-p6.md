# Prompt — validation P6 de la fiche 56-2 (passe complète, après la remédiation de la P5 (commit fa5211ed8), sixième passe : l'orchestrateur ne remédiera plus, il retirera ou renverra au développement)

## Contexte

Kesh : comptabilité suisse (Rust/Axum, MariaDB, SvelteKit), en production chez son mainteneur. Epic 56, « Liens de compte
dans toute l'application » : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md` (il fait foi pour le périmètre,
l'inventaire et les décisions). Worktree `<worktree>`, branche `epic/56-liens-de-compte`,
partie de `epic/55-navigation` (`22cf838f0`), elle-même partie de `origin/main` à `1e23edb55`. **L'Epic 55 n'est pas encore
développé** : ses fiches (`_bmad-output/implementation-artifacts/55-*.md`) décrivent `AccountLink.svelte`, `reports-url.ts`
et `ledgerHref` tels qu'ils seront ; lis-les comme contrat. Le code d'aujourd'hui se lit à `origin/main` (`fbfa64a27`) par
`git show origin/main:<fichier>` (l'inventaire est relevé là) ; Wise (Epic 39, hors de `main`) par
`git show pr/39-wise-v2:<fichier>` ; l'Epic 46 par `git show pr/46-rapports-groupes-v2:<fichier>`.

Passe **6**, passe complète, après la remédiation de la P5 (commit fa5211ed8), sixième passe : l'orchestrateur ne remédiera plus, il retirera ou renverra au développement, **contexte frais**. Langue du rapport : français.

## À lire d'abord

1. `CLAUDE.md` du worktree : § *Review Iteration Rule* et ses sous-sections, § *Test Locally First* (E2E, recette visuelle),
   § *Travailler à plusieurs développeurs*, § *Issue Tracking Rule*, § *Priorités des défauts*.
2. Le fichier d'epic en entier.
3. La fiche : `_bmad-output/implementation-artifacts/56-2-depuis-l-ecriture-et-la-facture.md`.
4. Le code qu'elle cite, **ligne par ligne** : chaque `chemin:ligne` se vérifie à la base indiquée.
5. La fiche 56-1. `<dépôt principal>/frontend/node_modules/@sveltejs/kit/src/runtime/client/client.js` (lecture : `snapshot`, `scroll_positions`, ordre de `restore` et du défilement au `popstate`).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

- **A1 — Prémisses relues au code** : chaque affirmation sur le code (chemin, ligne, comportement, droits d'une route,
  champ d'un DTO) est-elle juste ? Recopie la ligne lue pour chaque point contrôlé.
- **A2 — Périmètre** contre le fichier d'epic et les autres fiches : recouvrements, trous, contradictions entre fiches
  (paramètres d'URL, composants, clés i18n, ordre des stories).
- **A3 — Critères constatables** : chaque AC dit-il comment on le constate (test nommé, commande, valeur attendue) ?
  Un AC invérifiable, ambigu ou vrai par construction est un finding.
- **A4 — Cas limites et modes d'échec** : courses, valeurs invalides, rôles, sociétés multiples, données absentes,
  boucles de navigation, interactions avec l'Epic 46 (et 47) que Git fusionnerait sans conflit.
- **A5 — Preuve du rouge et tests** : chaque test neuf rougit-il sans le correctif ? Un test muet possible ?
- **A6 — Manuel** : la fiche nomme-t-elle les bons paragraphes de `docs/manual/fr/user-manual.tex` (lis-les), et le PDF
  (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`) contient-il une phrase que la story rendra
  fausse sans que la fiche le dise ?
- **A7 — Règles du projet** : DRY, i18n quatre locales et gardes, captures, splitting préventif (> 5 modules), note de
  version (aucun numéro d'epic dans le texte destiné aux utilisateurs, `refs #`), aucun mot-clé de fermeture.
- **A8 — Le rendu du défilement** : le `snapshot` d'un layout est-il capturé et rendu comme la fiche le dit ? L'attente par `ResizeObserver`, ses arrêts et son délai sont-ils sûrs (courses avec le `scrollTo` de SvelteKit, navigation par lien, Suivant, rechargement, `sessionStorage`) ? Effets sur les autres pages (le layout sert toutes les pages) ?
- **A9 — Périodes et identifiants** : exercice de l'écriture (vue d'une écriture, facture, avoir, brouillon) juste au code des DTO ?

Sévérités : CRITICAL / HIGH / MEDIUM réservées à ce qui fausserait le développement, la vérification ou le produit ;
LOW pour la rédaction sans effet. Ne gonfle pas, ne minimise pas.

## Interdits

Lecture seule. N'écris **aucun** fichier du dépôt ni du worktree. Aucun `cargo`, `npm`, `make`, `docker`, `mariadb`,
`sqlx`, aucun `scripts/*` (en particulier ni `scripts/prepare-release.sh`, ni `scripts/test-fast.sh`, ni
`scripts/gate-ci.sh`, ni `scripts/mem-guard.sh`). Aucun `git commit`, `push`, `checkout`, `switch`, `stash`, `merge`,
`reset`, `worktree`. **Aucun `gh`.** Ne touche à aucun port ni service. `grep`, `git show`, `git log`, `sed -n`, `pdftotext`,
`python3 -I` en lecture sont admis.

## Rapport

Écris **un seul fichier** : `$GATE_LOGS/s56-kickoff/56-2-validation-p6.md`, avec :
- le **verdict chiffré** : CRITICAL / HIGH / MEDIUM / LOW ;
- chaque finding : identifiant `V6-N`, sévérité, ce qui est faux, la preuve (ligne lue), le correctif proposé ;
- la **liste des axes exercés et non exercés** (une passe qui ne la donne pas ne compte pas).
Puis rends ce même contenu en réponse, en entier.
