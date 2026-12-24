Tu es la passe **P5 ciblée** de validation de la story **85-8b — Solde** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8b-solde.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-8b-validate-p4.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `le worktree de l’epic (e85-epic)`. Fiche :
`_bmad-output/implementation-artifacts/85-8b-solde.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : la nuance du rappel (pré-filtre à neuf lignes, pièce ancienne, INVOICE_PDF_HEADER_OVERFLOW) est-elle juste et cohérente avec 85-8a2 AC-1 et AC-10 partout dans la fiche (AC-7, AC-9 (2) et (iv), point 13) — grepe le jeton INVOICE_TOO_MANY_LINES_FOR_PDF ; les points 14 à 16 de la liste close des changements de contrat sont-ils exacts au code et aux fiches 85-4a, 85-5, 85-6 (codes d'erreur, champs cancellable/cancelBlockedBy/cancelBlockedLabel, routes), et la liste est-elle maintenant close (compare à docs/api-external.md, chaque « Changement de contrat » daté de l'Epic 85) ; LOW remédiés (gel C-8a1-11 en AC-4 (d), AC-1 b, ligne 688) ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-8b-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, « passe ciblée, modèle A ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8b-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8b) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-8b-validate-p5.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
