Tu es la passe **P5 ciblée** de validation de la story **85-11 — Le pied codé dans la pagination de main** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-11-pied-code-pagination.md` puis `git show <sha> -- <fiche>`), rapport
`<dossier de l epic>/85-11-validate-p4.md`.

Lis d'abord en entier `<dossier de l epic>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree>`. Fiche :
`_bmad-output/implementation-artifacts/85-11-pied-code-pagination.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : les lecteurs par page (textes_mesures_par_page, chemins_du_pdf_par_page sur empreinte::operations_par_page, empreinte.rs:181) — operations_par_page existe-t-il et rend-il bien les opérations page par page ; les fonctions actuelles deviennent leur version aplatie sans changer leurs appelants (liste-les) ; l'AC-2 « même page » décidable ; longueur des mentions 14 à 67 caractères recomptée dans les quatre catalogues ; C-11-13 : rendre_qr_facture privée reçoit notes des generate_*_with_date publiques, aucune API publique changée (vérifie la visibilité au code) ; aucun nom de personne ni de modèle. Note : « story 8.3 de l'Epic 88 » est le nom employé partout dans le fichier d'epic, ce n'est pas un finding.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<dossier de l epic>/85-11-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-11-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-11) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<dossier de l epic>/done/85-11-validate-p5.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
