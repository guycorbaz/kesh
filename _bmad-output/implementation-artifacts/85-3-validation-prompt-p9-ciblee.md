Tu es la passe **P9 ciblée** de validation de la story **85-3 — Le pied de document : calcul** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P8** (dernier commit « validation P8 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-3-pied-de-document-calcul.md` puis `git show <sha> -- <fiche>`), rapport
`<journal>/85-3-validate-p8.md`.

Lis d'abord en entier `<journal>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree>`. Fiche :
`_bmad-output/implementation-artifacts/85-3-pied-de-document-calcul.md`.

Mission :
1. Pour chaque remédiation de la P8 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Passe P9 : DÉROGATION au plafond de huit, décidée par l orchestrateur sur instruction du coordinateur, parce qu un HIGH corrigé à la P8 ne doit pas partir au développement sans relecture. Lentille unique : la correction du HIGH de la P8 (contrat sur total, borne |écart| ≤ p, « de 0 à n centimes », RefusPied, deux tests). Écris au Change Log « Validation P9 (ciblée sur la P8) — dérogation au plafond de huit, décidée par l orchestrateur : un HIGH corrigé à la P8 ne part pas au développement sans relecture ». Si tu ne trouves que des LOW : statut ready-for-dev. Si tu trouves un MEDIUM ou plus : remédie, laisse drafted, et complète la section « Recontrôle à l étape 0 du développement ».
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journal>/85-3-validate-p9.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P9 (ciblée sur la P8) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-3-validation-prompt-p9-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-3) : validation P9 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journal>/done/85-3-validate-p9.md` (en dernier).
