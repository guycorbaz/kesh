# Story 85-2 — Validation P7 ciblée (prompt versionné)

Passe ciblée sur la remédiation de la P6, modèle C, contexte frais. Le prompt est versionné à côté de la fiche
pour pouvoir être rejoué et contesté. Les chemins de station sont notés `<station>/`.

---

Tu es la passe **P7 ciblée** de validation de la story **85-2 — Documents codés : schéma et persistance** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-2-documents-codes-schema.md` puis `git show <sha> -- <fiche>`), rapport
`<station>/kesh-gate-logs/epic-tva/epic-85/85-2-validate-p6.md`.

Lis d'abord en entier `<station>/kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<station>/kesh-wt/e85-epic`. Fiche :
`_bmad-output/implementation-artifacts/85-2-documents-codes-schema.md`.

Mission :
1. Pour chaque remédiation de la P6 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<station>/kesh-gate-logs/epic-tva/epic-85/85-2-validate-p7.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P7 (ciblée sur la P6) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-2-validation-prompt-p7-ciblee.md` en
   retirant le préfixe de station des chemins (aucun `/home/...`). Commit : `docs(85-2) : validation P7 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<station>/kesh-gate-logs/epic-tva/epic-85/done/85-2-validate-p7.md` (en dernier).
