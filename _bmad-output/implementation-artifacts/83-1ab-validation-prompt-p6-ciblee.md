Tu es la passe **P6 ciblée** de validation des stories **83-1a** et **83-1b** de l'Epic 83 de Kesh, prises ensemble. Contexte frais. Une seule lentille : **la remédiation de la P5** (commit `8b9957951`, `git show 8b9957951 -- _bmad-output/implementation-artifacts/83-1a-formulaire-effectif-calcul-pur.md _bmad-output/implementation-artifacts/83-1b-formulaire-effectif-lecture-routes.md`), rapport `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p5.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-83/consignes-communes.md`. Worktree : `kesh-wt/tva-3-xml`.

Mission :
1. Pour chaque remédiation de la P5 (MEDIUM : conversion de `form_box` par `VatCode::form_box_u16`, `Some` non convertible → `DbError::Invariant` testé en mémoire, C-1a-12 ; LOW : feature `test-support` retirée au profit de `cfg(test)` — vérifie que 83-3a et 83-5b, qui comptaient réemployer le générateur, le peuvent encore, et sinon tranche dans 83-1a ; `codes_des_lignes` ; signature de `inscription_a_la_date` ; règle des codes `outside` replacée ; commande de recompte de `services_motif.rs` ; écriture mixte CH/DE en deux groupes) : est-elle juste au code (grep -nF, ligne citée), cohérente entre les deux fiches, testable ? A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans les deux fiches.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans les deux fiches. Change Log de chaque fiche : « Validation P6 (ciblée sur la P5, commune) », décompte, modèle (« passe ciblée, modèle B »). Si 0 finding au-dessus de LOW : statut `ready-for-dev` dans les deux fiches ; sinon `drafted`.
4. Versionne ce prompt : copie-le tel quel dans `_bmad-output/implementation-artifacts/83-1ab-validation-prompt-p6-ciblee.md`. Commit : `docs(83-1) : validation P6 ciblée de 83-1a et 83-1b` (les deux fiches, le prompt et, s'il y a lieu, le registre ; chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rapport final court : décompte, une ligne par MEDIUM+, statuts, SHA.
