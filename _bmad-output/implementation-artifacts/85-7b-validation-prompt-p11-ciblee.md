Tu es la passe **P11 ciblée** de validation de la story **85-7b — Factures fournisseur codées : l'écran** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P10** (dernier commit « validation P10 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-7b-factures-fournisseur-codees-ecran.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-7b-validate-p10.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `le worktree de l epic`. Fiche :
`_bmad-output/implementation-artifacts/85-7b-factures-fournisseur-codees-ecran.md`.

Mission :
1. Pour chaque remédiation de la P10 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Plutôt que de chercher un testid de plus, dresse l inventaire clos de tout montant ou mention qui n a de sens qu en année effective (part déductible et non déductible, impôt sur les acquisitions, TVA due d une acquisition, notes), au formulaire ET à la fiche, lignes ET totaux, et vérifie que chacun porte un data-testid listé à l AC-19 ; écris cet inventaire dans la fiche (C-7b-13). Les testid oubliés depuis la P8 étaient tous de cette classe.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-7b-validate-p11.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P11 (ciblée sur la P10) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-7b-validation-prompt-p11-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-7b) : validation P11 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-7b-validate-p11.md` (en dernier).
