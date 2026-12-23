Tu es la passe **P5 ciblée** de validation de la story **85-4a — Articles et factures client codés : serveur** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-4a-validate-p4.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree de l’epic>`. Fiche :
`_bmad-output/implementation-artifacts/85-4a-articles-factures-codes-serveur.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Vérifie aussi : (a) signalé par la P5 de 85-3 — en per_line, un code à nombreuses lignes peut dépasser tolerance_base_par_taux (0,005 par ligne) et produire un VAT_AMOUNT_DEVIATION parasite sur une pièce juste : la fiche doit le traiter (avertissements de l'écriture d'un document) ; (b) point 16 de kesh-gate-logs/epic-tva/a-reprendre-epic-85.md (codes de vente soumis à la règle ActivityRequired de 86-1b : sans effet ici sauf mention) ; (d) signalé par la P3 de 85-7a : la route de proposition doit accepter `context=purchase_document` et le paramètre de genre avoir son pendant `document_d_achat` (85-7a C-7a-15), et la fonction d’écriture d’un taux par locale (C-4a-23) est celle que 85-4b, 85-5, 85-6, 85-7a et 85-7b réemploient : la fiche en est propriétaire ; (c) le prédicat service_documents_codes et sa cohérence avec la section « Partage avec l'Epic 86 » du fichier d'epic.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-4a-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, « passe ciblée, modèle C ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-4a-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de station). Commit : `docs(85-4a) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-4a-validate-p5.md` (en dernier).
