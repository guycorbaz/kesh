Tu es la passe **P5 ciblée** de validation de la story **85-8a2 — Repli du rappel et méthode** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-8a2-validate-p4.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `le worktree de l epic`. Fiche :
`_bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : les trois retouches exactes de docs/api-external.md prescrites par l'AC-10 (lignes 1119, 3576, 3577) sont-elles justes et complètes au regard du code (errors.rs, pdf.rs, route reminders/send et lot send-batch) — après 85-8a2, quels refus restent possibles pour un rappel (INVOICE_PDF_HEADER_OVERFLOW, INVOICE_NOT_PDF_READY) ; le verdict sur facturation.tex:528 ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-8a2-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, « passe ciblée, modèle A ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8a2-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8a2) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-8a2-validate-p5.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
