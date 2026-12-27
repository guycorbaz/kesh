Tu es la passe **P5 ciblée** de validation de la story **85-7b — Factures fournisseur codées : l'écran** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-7b-factures-fournisseur-codees-ecran.md` puis `git show <sha> -- <fiche>`), rapport
`<journal>/85-7b-validate-p4.md`.

Lis d'abord en entier `<journal>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : la racine du dépôt. Fiche :
`_bmad-output/implementation-artifacts/85-7b-factures-fournisseur-codees-ecran.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Vérifie aussi l AC-4 contre 85-4b après sa P8 (commit aefc19dfb, C-4b-15) : le contexte de document { context: purchase_document } passe par le même paramètre que la vente ; la phrase conditionnelle « s il ne dit que la vente » peut renvoyer directement à C-4b-15.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journal>/85-7b-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-7b-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-7b) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journal>/done/85-7b-validate-p5.md` (en dernier).
