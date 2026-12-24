Tu es la passe **P7 ciblée** de validation de la story **85-4a — Articles et factures client codés : serveur** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md` puis `git show <sha> -- <fiche>`), rapport
`<journal>/epic-tva/epic-85/85-4a-validate-p6.md`.

Lis d'abord en entier `<journal>/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree>`. Fiche :
`_bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md`.

Mission :
1. Pour chaque remédiation de la P6 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Vérifie aussi, signalé par la P2 de 85-6 : la fonction unique `format_vat_rate` doit pouvoir être appelée par `kesh-qrbill` (PDF) ; lis les dépendances des crates (`Cargo.toml` de kesh-qrbill, kesh-i18n, kesh-core) et place-la là où serveur et PDF l'atteignent (kesh-core si kesh-qrbill ne dépend pas de kesh-i18n), en corrigeant le nom partout dans la fiche. Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. 
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journal>/epic-tva/epic-85/85-4a-validate-p7.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P7 (ciblée sur la P6) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-4a-validation-prompt-p7-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-4a) : validation P7 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journal>/epic-tva/epic-85/done/85-4a-validate-p7.md` (en dernier).
