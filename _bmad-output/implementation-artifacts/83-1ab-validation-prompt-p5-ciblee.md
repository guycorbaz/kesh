Tu es la passe **P5 ciblée** de validation des stories **83-1a** et **83-1b** de l'Epic 83 de Kesh, prises ensemble. Contexte frais. Une seule lentille : **la remédiation de la P4** (commit `6aba1972f`, `git show 6aba1972f -- _bmad-output/implementation-artifacts/83-1a-formulaire-effectif-calcul-pur.md _bmad-output/implementation-artifacts/83-1b-formulaire-effectif-lecture-routes.md`), rapport `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p4.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-83/consignes-communes.md`. Worktree : `kesh-wt/tva-3-xml`.

Mission :
1. Pour chaque remédiation de la P4 (M1 taux relus pour toute ligne à catégorie, D-1b-4 ; M2 contrat consommé de 1b et `motif_d_indisponibilite` ; M3 `vat_form_generateur.rs` sous feature `test-support` ; M4 noms des champs de `period` ; et les LOW : `chiffre`/`serde(rename = "box")`, effet `(0,0)`, 383 agrégé par `kesh-vat`, `label` de `CodeDuFormulaire`, types des paramètres, `i16`→`u16`) : est-elle juste au code (grep -nF, ligne citée), cohérente entre les deux fiches et avec le reste de chaque fiche, testable ? A-t-elle introduit un défaut (contradiction, nom divergent, test impossible, feature mal déclarée, DRY) ? Grepe la VALEUR de chaque symptôme corrigé dans les deux fiches pour trouver les copies restantes.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans les deux fiches. Change Log de chaque fiche : « Validation P5 (ciblée sur la P4, commune) », décompte, modèle (« passe ciblée, modèle A »). Si 0 finding au-dessus de LOW : statut `ready-for-dev` dans les deux fiches ; sinon `drafted`.
4. Versionne ce prompt : copie-le tel quel dans `_bmad-output/implementation-artifacts/83-1ab-validation-prompt-p5-ciblee.md`. Commit : `docs(83-1) : validation P5 ciblée de 83-1a et 83-1b` (les deux fiches, le prompt et, s'il y a lieu, le registre ; chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rapport final court : décompte, une ligne par MEDIUM+, statuts, SHA.
