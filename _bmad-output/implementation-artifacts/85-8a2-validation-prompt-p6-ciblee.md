Tu es la passe **P6 ciblée** de validation de la story **85-8a2 — Repli du rappel et méthode** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P5** (dernier commit « validation P5 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md` puis `git show <sha> -- <fiche>`), rapport
`<journaux de l epic>/85-8a2-validate-p5.md`.

Lis d'abord en entier `<journaux de l epic>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree e85-epic>`. Fiche :
`_bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md`.

Mission :
1. Pour chaque remédiation de la P5 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : la nuance portée par la P5 (le rappel peut encore recevoir INVOICE_TOO_MANY_LINES_FOR_PDF par le pré-filtre de render_document, invoice_pdf_service.rs:432-433, pour une pièce validée avant la v0.20.0 ou modifiée entre contrôle et validation) est-elle exacte au code et cohérente partout dans la fiche — AC-1 (invariant « si la facture se rend, son rappel se rend »), AC-5, AC-10 (lignes 1119, 3576, 3577), notes de version, mutations, tests ; grepe le jeton INVOICE_TOO_MANY_LINES_FOR_PDF dans toute la fiche ; ligne 3579 pour INVOICE_PDF_HEADER_OVERFLOW ; aucun nom de personne ni de modèle. Les dates 2026-12-17 sont corrigées par l'orchestrateur : ne les compte pas.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journaux de l epic>/85-8a2-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P6 (ciblée sur la P5) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8a2-validation-prompt-p6-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8a2) : validation P6 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journaux de l epic>/done/85-8a2-validate-p6.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
