Tu es la passe **P3 ciblée** de validation de la story **84-2** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de l'harmonisation de l'epic** (commit `5bad6c58a`, entrée « Harmonisation de l'epic (orchestrateur) » du Change Log ; table `kesh-gate-logs/epic-tva/epic-84/interfaces-partagees.md`) et, avant elle, la dernière validation (
`git log --oneline -- _bmad-output/implementation-artifacts/84-2-gel-decomptes-deposes.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-2-gel-decomptes-deposes.md`), rapport
`kesh-gate-logs/epic-tva/epic-84/84-2-validate-p2.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`le worktree de l'epic`. Fiche : `_bmad-output/implementation-artifacts/84-2-gel-decomptes-deposes.md`.

Mission :
1. Pour chaque remédiation de l'harmonisation : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Vérifie aussi la cohérence de la fiche avec la table des interfaces partagées (noms, formes, propriétaires) et avec les décisions C-0-1 à C-0-16 du registre ; les reprises croisées sont dans `kesh-gate-logs/epic-tva/epic-84/reprises-croisees.md`. Les rapports des passes précédentes sont sous `kesh-gate-logs/epic-tva/epic-84/` (et `done/`).
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-84/84-2-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P3 (ciblée sur l'harmonisation) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-2-validation-prompt-p3-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(84-2) : validation P3 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Aucune ligne de coauteur, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`kesh-gate-logs/epic-tva/epic-84/done/84-2-validate-p3.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
