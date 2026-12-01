# Story 56-2 — revue de code P2 (ciblée, une lentille : chasseur de régressions)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-2/rapport-p<N>.md`.

Objet : **la seule remédiation de la P1** (`$GATE_LOGS/s56-dev2/revue-56-2/rapport-p1.md`, 0/0/1/9), commits
`f7f658f8c` (tests), `ae241d451` (code), `be66f0231` (manuel), lus en un seul diff (`git diff c41cc4989 be66f0231 --
. ':!_bmad-output'`, en excluant les fichiers de la 56-3 : `9514f0c80` s'intercale, ses fichiers ne sont pas l'objet).
Pour chaque finding R1 à R10 : est-il réellement corrigé, le test neuf est-il rouge sans le correctif (raisonne la
mutation), et la remédiation introduit-elle un défaut neuf — en particulier :
- R5, `isChoice` du module de Retour (`return-scroll.svelte.ts`) : `pointerdown` du bouton 0, `keydown` Entrée/Espace
  non répété ; un choix pendant la grâce arrête-t-il l'attente sans faire perdre une restauration légitime (Entrée dans
  un champ, Espace qui fait défiler la page, clic qui ne navigue pas) ? Écouteurs retirés au démontage et à l'arrêt ?
- R4, `revenueAccountCell` (`{ id, label }`, compte déduit de `invoiceRevenueAccountLabel`) : ligne à `null` (défaut
  de la société), « — », brouillon hors exercice ; le lien vise-t-il exactement le compte affiché ?
- R6 et R7 : le commentaire et les phrases du manuel (`docs/manual/fr/user-manual.tex`, `.tex` seul) disent-ils vrai
  contre le code ?
Vérifie toute affirmation « absent/présent » par `grep -nF`.

Rapport : findings (R2-n, sévérité, `fichier:ligne`, constat, extrait lu, correctif, touche-t-il la production), axes
exercés et non exercés, décompte C/H/M/L.
