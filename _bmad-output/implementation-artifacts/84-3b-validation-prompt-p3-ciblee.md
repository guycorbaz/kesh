# 84-3b — prompt de la validation P3 (passe ciblée sur la P2)

Tu es la passe **P3 ciblée** de validation de la story **84-3b** de l'Epic 84. Contexte frais. Une seule
lentille : **la remédiation de la P2** (dernier commit « validation P2 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-3b-depot-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-3b-depot-ecran.md`), rapport
`<gate-logs>/epic-tva/epic-84/84-3b-validate-p2.md`.

Lis d'abord en entier `<gate-logs>/epic-tva/epic-84/consignes-communes.md`. Worktree :
`<worktree>/e84-epic`. Fiche : `_bmad-output/implementation-artifacts/84-3b-depot-ecran.md`.

Mission :
1. Pour chaque remédiation de la P2 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. La P2 a rendu 2 MEDIUM et passé à tort la fiche à `ready-for-dev` : remets `drafted` si ta passe trouve un MEDIUM ou plus. Rapports des passes : sous `<gate-logs>/epic-tva/epic-84/` et `.../done/`.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<gate-logs>/epic-tva/epic-84/84-3b-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P3 (ciblée sur la P2) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-3b-validation-prompt-p3-ciblee.md` en
   retirant le préfixe de station des chemins (aucun préfixe de station). Commit : `docs(84-3b) : validation P3 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`<gate-logs>/epic-tva/epic-84/done/84-3b-validate-p3.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
