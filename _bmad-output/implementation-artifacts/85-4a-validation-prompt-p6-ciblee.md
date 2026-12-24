Tu es la passe **P6 ciblée** de validation de la story **85-4a — Articles et factures client codés : serveur** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P5** (dernier commit « validation P5 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md` puis `git show <sha> -- <fiche>`), rapport
`<journal>/85-4a-validate-p5.md`.

Lis d'abord en entier `<journal>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `.`. Fiche :
`_bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md`.

Mission :
1. Pour chaque remédiation de la P5 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Vérifie aussi, signalé par la P6 de 85-5 : 85-5 a besoin de lire « assujettie en méthode effective » à la date sans recopier la condition — l'AC-8 doit offrir l'accesseur (sur le verdict de service_documents_codes ou sur StatutTva).
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journal>/85-4a-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P6 (ciblée sur la P5) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-4a-validation-prompt-p6-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-4a) : validation P6 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journal>/done/85-4a-validate-p6.md` (en dernier).
