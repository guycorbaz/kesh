Tu es la passe **P2 ciblée** de validation de la story **85-2 — Documents codés : schéma et persistance** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P1** (dernier commit « validation P1 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-2-documents-codes-schema.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-2-validate-p1.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree de l’epic>`. Fiche :
`_bmad-output/implementation-artifacts/85-2-documents-codes-schema.md`.

Mission :
1. Pour chaque remédiation de la P1 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Vérifie aussi que les sérialiseurs de l'export de souveraineté et les instantanés d'audit cités existent bien aux lignes dites, et que la dérogation de splitting tient.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-2-validate-p2.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P2 (ciblée sur la P1) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-2-validation-prompt-p2-ciblee.md` en
   retirant le préfixe de station des chemins (aucun `/home/...`). Commit : `docs(85-2) : validation P2 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-2-validate-p2.md` (en dernier).
