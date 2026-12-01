# Story 56-4 — revue de code P3 (ciblée, une lentille : chasseur de régressions)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant, ni
serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit : `$GATE_LOGS/s56-dev2/revue-56-4/rapport-p<N>.md`.

Objet : **la seule remédiation de la P2** (`$GATE_LOGS/s56-dev2/revue-56-4/rapport-p2.md`, 0/0/0/5), commits `072d315f7`
(tests) et `7b71738ca` (code), `git show`.
- R2-1 : la confirmation passe en `z-[55]` : reste-t-elle au-dessus de tout dialogue, menu, popover ou toast de page
  (`grep -rn "z-50\|z-\[" frontend/src --include=*.svelte`), et sous l'avis de fin de session (`z-[60]`, hors portail) ?
  Un autre élément en `z-[55]`–`z-[60]` change-t-il l'ordre ?
- R2-2 : la société lue par son propre effet : lue une fois au montage, relue à la reconnexion, jamais à la coche ; la
  liste relue au montage, au `restore`, à la coche, sans boucle ?
- R2-3 : `axe` sur `main` de `/settings` avec la seule exclusion `dl.grid-cols-2` : le sélecteur ne vise-t-il que le
  `<dl>` de la section Organisation (`settings/+page.svelte`), et aucun autre `dl.grid-cols-2` de la page ?
- R2-4 : le titre du test dit-il ce qu'il tient ?
Vérifie toute affirmation par `grep -nF`. Rapport : findings (R3-n, sévérité, `fichier:ligne`, constat, correctif,
production ou non), axes exercés et non exercés, décompte C/H/M/L.
