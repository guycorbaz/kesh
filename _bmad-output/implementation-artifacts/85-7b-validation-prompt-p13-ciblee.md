Tu es la passe **P13 ciblée** de validation de la story **85-7b — Factures fournisseur codées : l'écran** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P12** (dernier commit « validation P12 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-7b-factures-fournisseur-codees-ecran.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-7b-validate-p12.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree>`. Fiche :
`_bmad-output/implementation-artifacts/85-7b-factures-fournisseur-codees-ecran.md`.

Mission :
1. Pour chaque remédiation de la P12 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Si tu ne trouves qu un élément de plus de la même classe (texte ou montant sans data-testid), c est un LOW : la règle de C-7b-13 (inventaire clos) fait foi au développement.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-7b-validate-p13.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P13 (ciblée sur la P12) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-7b-validation-prompt-p13-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-7b) : validation P13 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-7b-validate-p13.md` (en dernier).
