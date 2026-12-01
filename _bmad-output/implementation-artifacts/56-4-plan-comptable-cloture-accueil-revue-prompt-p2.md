# Story 56-4 — revue de code P2 (trois lentilles, sur la remédiation de la P1)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-4/rapport-p<N>.md`.

La P1 (`$GATE_LOGS/s56-dev2/revue-56-4/rapport-p1.md`) a rendu 0/0/3/6 ; sa remédiation touche trois modules de
production (réévaluation, plan comptable, dialogue de la garde des modifications non enregistrées, commun à toutes les
pages) : passe à trois lentilles. Objet : `git diff a9e483bec 2c3b8eff7`, lu avec le code autour.
1. **Chasseur de régressions** : chaque finding R1-1 à R1-9, le LOW n° 2 (double lecture) et E10 sont-ils réellement
   corrigés ; le test neuf rougit-il sans le correctif ; la remédiation introduit-elle un défaut neuf — `typeRate` à la
   frappe (garde levée quand la valeur revient à l'origine ? relecture au `change` intacte ? saisie invalide ?) ; plan
   comptable (l'`$effect` seul relit-il au montage, au `snapshot`, au changement de filtre, sans boucle ?) ;
   `UnsavedChangesDialog` en `z-[60]` (au-dessus de quoi, au-dessous de quoi : `SessionIdleWarning`, toasts, menus
   déroulants, autres dialogues ; focus et pointeur) ; helpers E2E élargis (`expenseAccount`, `setDesignatedAccountsViaApi` :
   les autres specs qui les utilisent gardent-elles leur comportement ?).
2. **Cas limites** des mêmes sites ; l'exclusion `definition-list` d'axe sur `/settings` (E9) est-elle bornée à la seule
   règle et motivée ?
3. **Auditeur** : le Change Log et les écarts E8 à E10 de la fiche n'affirment-ils que ce qui a tourné (journaux
   `$GATE_LOGS/s56-dev2/56-4/remed-p1/`) ?
Vérifie toute affirmation « absent/présent » par `grep -nF`. Rapport : findings (R2-n, sévérité, lentille,
`fichier:ligne`, constat, extrait lu, correctif, production ou non), axes exercés et non exercés, décompte C/H/M/L.
