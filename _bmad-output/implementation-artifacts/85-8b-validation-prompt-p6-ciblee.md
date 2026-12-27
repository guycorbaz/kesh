Tu es la passe **P6 ciblée** de validation de la story **85-8b — Solde** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P5** (dernier commit « validation P5 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8b-solde.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-8b-validate-p5.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `le worktree de l'epic`. Fiche :
`_bmad-output/implementation-artifacts/85-8b-solde.md`.

Mission :
1. Pour chaque remédiation de la P5 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : M1 (cancellable, cancelBlockedBy, cancelBlockedLabel préexistants, seule la valeur VAT_PERIOD_FILED neuve ; annulation d'un paiement fournisseur) juste au code et à docs/api-external.md ; points 17 et 18 (DESIGNATED_ACCOUNT_WRONG_TYPE expectedRole/actualRole, VAT_CODE_NOT_FOUND, VAT_CODE_INACTIVE, VAT_CODE_IN_USE, SUPPLIER_LINE_VAT_NOT_BELOW_GROSS, SUPPLIER_LINE_VAT_CODE_KIND) exacts aux lignes citées et introduits par l'Epic 85 et non avant (compare à origin/main) ; liste des changements de contrat enfin close : grepe « Changement de contrat » et « Story 85- » dans docs/api-external.md ; borne « avant la v0.20.0 » aux trois sites ; l'assemblage des notes de version prescrit-il de corriger les notes de 85-6, 85-7a et 85-4a ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-8b-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P6 (ciblée sur la P5) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8b-validation-prompt-p6-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8b) : validation P6 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-8b-validate-p6.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
