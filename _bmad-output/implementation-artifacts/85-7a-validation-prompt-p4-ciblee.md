Tu es la passe **P4 ciblée** de validation de la story **85-7a — Factures fournisseur codées : serveur** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P3** (dernier commit « validation P3 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-7a-factures-fournisseur-codees-serveur.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-7a-validate-p3.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree de l'epic>`. Fiche :
`_bmad-output/implementation-artifacts/85-7a-factures-fournisseur-codees-serveur.md`.

Mission :
1. Pour chaque remédiation de la P3 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Vérifie aussi que la fiche réemploie le prédicat service_documents_codes (85-4a AC-8) et la fonction d'écriture d'un taux de 85-4a (C-4a-23) sous leurs noms, sans en définir d'autres.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-7a-validate-p4.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P4 (ciblée sur la P3) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-7a-validation-prompt-p4-ciblee.md` en
   retirant le préfixe de station des chemins (aucun `/home/...`). Commit : `docs(85-7a) : validation P4 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-7a-validate-p4.md` (en dernier).
