Tu es la passe **P3 ciblée** de validation de la story **85-3 — Le pied de document : calcul** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P2** (dernier commit « validation P2 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-3-pied-de-document-calcul.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-3-validate-p2.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : celui de l'epic. Fiche :
`_bmad-output/implementation-artifacts/85-3-pied-de-document-calcul.md`.

Mission :
1. Pour chaque remédiation de la P2 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Recoupe en particulier AC-11 avec la fiche 85-1 telle qu'elle est maintenant (fonction partagée C-1-8, lecteur sale_vat_lines et son paramètre expected, ordre des taux).
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-3-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P3 (ciblée sur la P2) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-3-validation-prompt-p3-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(85-3) : validation P3 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-3-validate-p3.md` (en dernier).
