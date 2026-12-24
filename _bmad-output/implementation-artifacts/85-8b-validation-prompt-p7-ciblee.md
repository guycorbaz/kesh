Tu es la passe **P7 ciblée** de validation de la story **85-8b — Solde** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8b-solde.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-8b-validate-p6.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `le worktree de l'epic`. Fiche :
`_bmad-output/implementation-artifacts/85-8b-solde.md`.

Mission :
1. Pour chaque remédiation de la P6 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : le nouvel AC-9 (viii) (compléter les notes de 85-4a et 85-7a par les points 17 et 18) est-il testable et cohérent avec (iv) et la liste close ; DESIGNATED_ACCOUNT_WRONG_TYPE ajouté à l'AC-9 (2) et expectedRole/actualRole à l'AC-7 — vérifie par grep -nF dans docs/api-external.md et crates/kesh-api ; aucun nom de personne ni de modèle. Tout finding CRITICAL ou HIGH doit être adossé à un grep -nF cité.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-8b-validate-p7.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P7 (ciblée sur la P6) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8b-validation-prompt-p7-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8b) : validation P7 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-8b-validate-p7.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
