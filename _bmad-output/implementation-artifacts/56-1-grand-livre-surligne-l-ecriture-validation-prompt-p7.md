# Prompt — validation P7 de la fiche 56-1 (passe ciblée)

## Contexte

Kesh : comptabilité suisse (Rust/Axum, MariaDB, SvelteKit), en production chez son mainteneur. Epic 56, « Liens de compte
dans toute l'application » : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md` (il fait foi pour le périmètre,
l'inventaire et les décisions). Worktree `<worktree>`, branche `epic/56-liens-de-compte`,
partie de `epic/55-navigation` (`22cf838f0`), elle-même partie de `origin/main` à `1e23edb55`. **L'Epic 55 n'est pas encore
développé** : ses fiches (`_bmad-output/implementation-artifacts/55-*.md`) décrivent `AccountLink.svelte`, `reports-url.ts`
et `ledgerHref` tels qu'ils seront ; lis-les comme contrat. Le code d'aujourd'hui se lit à `origin/main` (`fbfa64a27`) par
`git show origin/main:<fichier>` (l'inventaire est relevé là) ; Wise (Epic 39, hors de `main`) par
`git show pr/39-wise-v2:<fichier>` ; l'Epic 46 par `git show pr/46-rapports-groupes-v2:<fichier>`.

Passe **7**, passe ciblée, **contexte frais**. Langue du rapport : français.

## À lire d'abord

1. `CLAUDE.md` du worktree : § *Review Iteration Rule* et ses sous-sections, § *Test Locally First* (E2E, recette visuelle),
   § *Travailler à plusieurs développeurs*, § *Issue Tracking Rule*, § *Priorités des défauts*.
2. Le fichier d'epic en entier.
3. La fiche : `_bmad-output/implementation-artifacts/56-1-grand-livre-surligne-l-ecriture.md`.
4. Le code qu'elle cite, **ligne par ligne** : chaque `chemin:ligne` se vérifie à la base indiquée.
5. Les fiches `55-1a-etat-des-rapports-dans-l-url.md` et `55-2-lien-de-compte-partout.md` (contrats `reports-url.ts`, `ledgerHref`, `AccountLink`).

**Passe ciblée** : une seule lentille, braquée sur la remédiation de la passe précédente, commit `7d9d94ad8` (`git show 7d9d94ad8`). Vérifie que chaque correctif est juste au code, qu'il ne crée pas de défaut neuf et qu'il est propagé (même symptôme ailleurs dans la fiche, le fichier d'epic et les autres fiches). Les axes ne s'exercent que sur ce que touche ce commit.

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
- **A8 — Modèle d'URL** : `entryId` s'insère-t-il sans contradiction dans le modèle de la 55-1a (ordre canonique, clé « déjà appliquée », mémoire du rapport, normalisation, gestes) ? Paramètre d'affichage hors requête : sans boucle ni requête en double ? `ledgerHref` égal à l'octet sans `entryId` ?
- **A9 — Surlignage** : rendu, amenée à l'écran (une fois, quand, Retour), avis d'absence (deux cas), grand livre « tous les comptes », lignes en devise, troncature à 500.

Sévérités : CRITICAL / HIGH / MEDIUM réservées à ce qui fausserait le développement, la vérification ou le produit ;
LOW pour la rédaction sans effet. Ne gonfle pas, ne minimise pas.

## Interdits

Lecture seule. N'écris **aucun** fichier du dépôt ni du worktree. Aucun `cargo`, `npm`, `make`, `docker`, `mariadb`,
`sqlx`, aucun `scripts/*` (en particulier ni `scripts/prepare-release.sh`, ni `scripts/test-fast.sh`, ni
`scripts/gate-ci.sh`, ni `scripts/mem-guard.sh`). Aucun `git commit`, `push`, `checkout`, `switch`, `stash`, `merge`,
`reset`, `worktree`. **Aucun `gh`.** Ne touche à aucun port ni service. `grep`, `git show`, `git log`, `sed -n`, `pdftotext`,
`python3 -I` en lecture sont admis.

## Rapport

Écris **un seul fichier** : `$GATE_LOGS/s56-kickoff/56-1-validation-p7.md`, avec :
- le **verdict chiffré** : CRITICAL / HIGH / MEDIUM / LOW ;
- chaque finding : identifiant `V7-N`, sévérité, ce qui est faux, la preuve (ligne lue), le correctif proposé ;
- la **liste des axes exercés et non exercés** (une passe qui ne la donne pas ne compte pas).
Puis rends ce même contenu en réponse, en entier.
