Tu es la passe **P7 ciblée** de validation de la story **85-8a2 — Repli du rappel et méthode** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-8a2-validate-p6.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `kesh-wt/e85-epic`. Fiche :
`_bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md`.

Mission :
1. Pour chaque remédiation de la P6 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Le dernier commit de la fiche n'est pas une validation : c'est l'ajout de l'AC-9-bis par l'orchestrateur (« docs(85-8a2) : AC-9-bis »). Relis cet ajout : (a) au code du tag publié avant l'epic (git tag ; git show <tag>:crates/kesh-api/src/routes/invoice_pdf_service.rs et kesh-qrbill/src/pdf.rs), établis dès maintenant si le rappel d'une pièce d'avant l'epic peut être refusé après l'epic alors qu'il passait (pied, mentions, format codé appliqué à une pièce sans code ?) — une pièce sans code garde-t-elle l'ancien récapitulatif au rappel ? ; (b) l'AC est-il testable (forme d'une pièce du tag, limite d'alors), la mutation conditionnelle juste ; (c) cohérence avec AC-1, AC-9, AC-10 et les notes de version ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-8a2-validate-p7.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P7 (ciblée sur la P6) », décompte, « passe ciblée, modèle A ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8a2-validation-prompt-p7-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8a2) : validation P7 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-8a2-validate-p7.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
