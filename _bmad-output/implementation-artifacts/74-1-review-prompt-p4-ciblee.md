# Prompt — revue de code P4 de la story 74-1 (#1468), passe ciblée sur le lot de LOW de la P3

Passe **ciblée**, une lentille (chasseur de régressions), contexte frais, rapport en français. Elle relit le **seul**
lot de LOW de la P3 de la story **74-1-garde-compte-prestataire** : trois annotations de la fiche datées, l'entrée
« Revue de code P3 » du Change Log et les gates finaux déclarés. Aucun code n'a changé depuis `ca3c927ab`.

## Ce que tu lis

Worktree `<worktree>`. `git -C <worktree> diff 912dcf8c3 HEAD` (la fiche et ce prompt seulement ; vérifie-le par
`--stat`). Journaux sous `$GATE_LOGS` : `final-full.log` (ligne `Summary`), `front-final/front-test-unit.log`,
`front-final/front-*.log`, `e2e-final/e2e.log` (fin), `e2e-specs.txt`, `clippy-p2.log`, `741-review-p3.md`.

## Interdits

Lecture seule ; aucun fichier hors du rapport, aucune redirection ; rien qui compile ou exécute (ni `python3`, `cargo`,
`npm`, `docker`, `mariadb`, ni **`scripts/prepare-release.sh`**, ni aucun script) ; aucun `git` qui écrit ; aucun `gh`,
aucun réseau. Permis : `git diff`, `git show`, `git log`, `/usr/bin/grep`, `sed -n`, `cat`, `ls`, `wc`, `tail`. Toute
affirmation s'appuie sur une sortie copiée.

## Axes

1. Les trois annotations datées : texte d'origine conservé, date ajoutée seulement, aucune entrée passée réécrite.
2. L'entrée P3 et les gates finaux : chaque chiffre (7315, 20 ignorés, 1378 s, 6570, 371, 82, 22 specs) recompté dans
   son journal ; commits cités (`ca3c927ab`, `912dcf8c3`) existants et décrits justement (`git log --oneline`) ; la
   tendance (P1 0/0/4/9, P2 0/0/1/3, P3 0/0/0/2) conforme aux entrées P1 à P3 et aux rapports.

## Rapport

`$GATE_LOGS/741-review-p4.md`. Verdict C / H / M / L en tête ; findings avec identifiant (`P4-1`…), sévérité, ligne,
extrait, correctif ; **axes exercés et non exercés**.
