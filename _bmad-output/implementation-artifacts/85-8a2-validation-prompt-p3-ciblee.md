Tu es la passe **P3 ciblée** de validation de la story **85-8a2 — Repli du rappel et méthode** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P2** (dernier commit « validation P2 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-8a2-validate-p2.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `kesh-wt/e85-epic`. Fiche :
`_bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md`.

Mission :
1. Pour chaque remédiation de la P2 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : l'AC-10 étendue couvre-t-elle bien docs/api-external.md (ligne 1119 et toute autre mention de INVOICE_TOO_MANY_LINES_FOR_PDF pour un rappel, dans les quatre locales et le manuel) ; les deux tests HTTP de contrepartie_tva_e2e.rs (GET /api/v1/paypal/review, GET /api/v1/reconciliation/proposals) existent-ils sous ces routes et ce fichier ; les LOW remédiés (étapes 1, 3 et 4, place de « déjà réglé », marque % R059) ne contredisent-ils pas la garde du coordinateur (montant dû, échéance de l'en-tête, frais, section de paiement jamais perdus) ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-8a2-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P3 (ciblée sur la P2) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8a2-validation-prompt-p3-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8a2) : validation P3 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-8a2-validate-p3.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
