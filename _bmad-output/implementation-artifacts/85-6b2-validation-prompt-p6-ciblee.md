Tu es la passe **P6 ciblée** de validation de la story **85-6b2 — Mention d'autoliquidation : l'écran** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P5** (dernier commit « validation P5 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-6b2-autoliquidation-ecran.md` puis `git show <sha> -- <fiche>`), rapport
`<journal>/85-6b2-validate-p5.md`.

Lis d'abord en entier `<journal>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree e85-epic>`. Fiche :
`_bmad-output/implementation-artifacts/85-6b2-autoliquidation-ecran.md`.

Mission :
1. Pour chaque remédiation de la P5 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. 7ae21c374
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journal>/85-6b2-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P6 (ciblée sur la P5) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-6b2-validation-prompt-p6-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-6b2) : validation P6 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journal>/done/85-6b2-validate-p6.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
