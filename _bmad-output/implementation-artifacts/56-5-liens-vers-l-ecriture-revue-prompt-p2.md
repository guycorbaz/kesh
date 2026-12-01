# Story 56-5 — revue de code P2 (trois lentilles, sur la remédiation de la P1)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-5/rapport-p<N>.md`.

La P1 (`$GATE_LOGS/s56-dev2/revue-56-5/rapport-p1.md`) a rendu 0/0/3/9 ; sa remédiation touche plusieurs modules de
production, d'où une passe à trois lentilles plutôt qu'une lentille ciblée. Objet : `git diff 3d25474aa c2aa94e3f`
(commits `ef71f8318` R1-4, `92ec52619` R1-5, `3d1ce6ce4` R1-7, `1f16bc3c1` R1-6, `27a191506` R1-10, `8858503f4` R1-9,
`e94d942fb` R1-11, `61d26be88` R1-1, `70ea8c232` R1-3/R1-8, `c2aa94e3f` fiche), lu avec le code autour.
1. **Chasseur de régressions** : chaque finding R1-1 à R1-12 est-il réellement corrigé ; le test neuf rougit-il sans le
   correctif (raisonne la mutation) ; la remédiation introduit-elle un défaut neuf — génération de `startEdit` (effet
   de l'AC-7, lectures en vol, *Annuler*, enregistrement), `fadedKey` remis à nul (estompage de la 56-1 et de la 56-5,
   même clé revisitée), `openEntry` (`try/catch`, trace, focus, adresse remplacée), repli de période de E1 (une seule
   journée, dates vides, exercice courant absent), réindentation (`git diff -w` vide ?) ?
2. **Cas limites** des mêmes sites, et du test E2E « Journaux » avec son `axe`.
3. **Auditeur** : les phrases du manuel (`docs/manual/fr/user-manual.tex`, `.tex` seul) touchées par R1-3 et R1-8 contre le
   code ; le Change Log de la fiche n'affirme-t-il que ce qui a tourné (journaux sous `$GATE_LOGS/s56-dev2/56-5/remed-p1/`) ?
Vérifie toute affirmation « absent/présent » par `grep -nF`.

Rapport : findings (R2-n, sévérité, lentille, `fichier:ligne`, constat, extrait lu, correctif, production ou non), axes
exercés et non exercés, décompte C/H/M/L.
