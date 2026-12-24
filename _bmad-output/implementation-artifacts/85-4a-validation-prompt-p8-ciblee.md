Tu es la passe **P8 ciblée** de validation de la story **85-4a — Articles et factures client codés : serveur** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P7** (dernier commit « validation P7 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-4a-validate-p7.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `le worktree de l'epic`. Fiche :
`_bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md`.

Mission :
1. Pour chaque remédiation de la P7 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. C'est la dernière passe permise (plafond de huit). Si tu trouves un MEDIUM, remédie-le, écris une section « Recontrôle à l'étape 0 du développement » et passe la fiche à ready-for-dev avec cette réserve (règle du CLAUDE.md). Si tu trouves un HIGH ou un CRITICAL, remédie-le mais laisse drafted et dis-le. Écris bien tes deux rapports (dossier de la passe et done/).
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-4a-validate-p8.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P8 (ciblée sur la P7) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-4a-validation-prompt-p8-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-4a) : validation P8 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-4a-validate-p8.md` (en dernier).
