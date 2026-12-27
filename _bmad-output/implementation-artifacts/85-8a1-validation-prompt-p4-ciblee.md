Tu es la passe **P4 ciblée** de validation de la story **85-8a1 — Code d'achat sur une vente, correctif SANSIP** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P3** (dernier commit « validation P3 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8a1-code-achat-sur-vente.md` puis `git show <sha> -- <fiche>`), rapport
`<journaux-epic-85>/85-8a1-validate-p3.md`.

Lis d'abord en entier `<journaux-epic-85>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree-epic-85>`. Fiche :
`_bmad-output/implementation-artifacts/85-8a1-code-achat-sur-vente.md`.

Mission :
1. Pour chaque remédiation de la P3 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : les trois textes de l'AC-8 (« code d'achat ou d'acquisition », effet sur la base des acquisitions) sont-ils exacts au code (vat_form.rs:1778-1802, signe débit − crédit), sans variable (garde G33 (c)), en quatre locales, et gardent-ils la phrase exigée par le coordinateur « cette vente ne sera pas comptée au chiffre 200 » ; C-8a1-13 ; mutation M-S3 (gel) cohérente avec C-8a1-11 et l'AC-3 ; rôle Base au point d'émission ; aucun nom de personne ni de modèle. Les dates 2026-12-17 sont corrigées par l'orchestrateur : ne les compte pas.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journaux-epic-85>/85-8a1-validate-p4.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P4 (ciblée sur la P3) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8a1-validation-prompt-p4-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8a1) : validation P4 ciblée`

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journaux-epic-85>/done/85-8a1-validate-p4.md` (en dernier).

