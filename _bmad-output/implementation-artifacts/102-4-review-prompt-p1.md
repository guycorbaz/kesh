# 102-4 — revue de code P1 (passe complète, contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/revue-P1.md` ; ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant ; `gh` en lecture seulement.

Objet : la branche `story/102-4-restauration-sauvegarde-prealable` (worktree `/home/gcorbaz/devel/kesh-102-4`) contre `origin/epic/102-correctifs-0261` ; diff : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/diff-revue-p1.patch`. Fiche : `_bmad-output/implementation-artifacts/102-4-restauration-sauvegarde-prealable.md` (#2045, P1 : avant toute restauration, garder une copie). Règles : `/home/gcorbaz/devel/kesh/CLAUDE.md`.

Axes :
1. Chaque AC et tâche de la fiche satisfaite par le diff (avis en tête du chapitre, renvois R1216-R1218, label `sec:sauvegarde-et-restauration`).
2. **Le manuel contre le code** : chaque phrase de l'avis vraie au code et à l'interface (libellés fr-CH du frontend, routes d'export et d'import, refus d'import, assistant « Restaurer une sauvegarde », écran des pièces non incluses). Lis aussi le **PDF** : compile une copie hors du dépôt (dans `/tmp/claude-1000/s/832623881637/scratchpad/102-4-revue/`) ou lis le journal `kesh-gate-logs/e102/102-4/pdf-controle.log`, et aplatis : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`.
3. Cohérence avec le reste du manuel d'administration (Mise à jour, Dépannage, Sauvegarde) : aucune contradiction, aucune promesse que le code ne tient pas.
4. Marqueurs `% R12…` en fin de ligne, hors `lstlisting`, non imprimés ; garde `textes_coherents` (49/49 rapportés).
5. Une règle visible ajoutée ou omise (CLAUDE.md : toute règle visible s'écrit au manuel).

Rapport : findings CRITICAL/HIGH/MEDIUM/LOW avec preuve (fichier:ligne, extrait), puis la liste des **axes exercés et non exercés**.
