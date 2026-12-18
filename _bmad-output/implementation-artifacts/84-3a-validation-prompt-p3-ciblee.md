Tu es la passe **P3 ciblée** de validation de la story **84-3a** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de l'harmonisation de l'epic** (commit `5bad6c58a`, entrée « Harmonisation de l'epic (orchestrateur) » du Change Log ; table `interfaces-partagees.md`) et, avant elle, la dernière validation (
`git log --oneline -- _bmad-output/implementation-artifacts/84-3a-depot-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-3a-depot-serveur.md`), rapport
`84-3a-validate-p2.md`.

Lis d'abord en entier `consignes-communes.md`. Worktree :
`<worktree>`. Fiche : `_bmad-output/implementation-artifacts/84-3a-depot-serveur.md`.

Mission :
1. Pour chaque remédiation de l'harmonisation : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Vérifie aussi la cohérence de la fiche avec la table des interfaces partagées (noms, formes, propriétaires) et avec les décisions C-0-1 à C-0-16 du registre ; les reprises croisées sont dans `reprises-croisees.md`. Les rapports des passes précédentes sont sous `` (et `done/`).
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `84-3a-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P3 (ciblée sur l'harmonisation) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-3a-validation-prompt-p3-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(84-3a) : validation P3 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`done/84-3a-validate-p3.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
