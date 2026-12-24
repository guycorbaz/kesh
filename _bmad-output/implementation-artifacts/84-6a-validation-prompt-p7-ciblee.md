Tu es la passe **P7 ciblée** de validation de la story **84-6a** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-6a-pieces-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`), rapport
`kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p6.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`le worktree e84-epic`. Fiche : `_bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`.

Mission :
1. Pour chaque remédiation de la P6 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Rapports des passes : sous `kesh-gate-logs/epic-tva/epic-84/` et `.../done/`. Table des interfaces partagées : `kesh-gate-logs/epic-tva/epic-84/interfaces-partagees.md` ; registre C-0-1 à C-0-16.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p7.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P7 (ciblée sur la P6) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-6a-validation-prompt-p7-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(84-6a) : validation P7 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`kesh-gate-logs/epic-tva/epic-84/done/84-6a-validate-p7.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
