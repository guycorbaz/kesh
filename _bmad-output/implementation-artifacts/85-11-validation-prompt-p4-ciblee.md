Tu es la passe **P4 ciblée** de validation de la story **85-11 — Le pied codé dans la pagination de main** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P3** (dernier commit « validation P3 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-11-pied-code-pagination.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-11-validate-p3.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `kesh-wt/e85-epic`. Fiche :
`_bmad-output/implementation-artifacts/85-11-pied-code-pagination.md`.

Mission :
1. Pour chaque remédiation de la P3 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. En particulier : C-11-6 réécrit (TexteMesure::boite, textes_mesures pdf.rs:5104, chemins_du_pdf pdf.rs:4962, étendue verticale seule) — ces symboles existent-ils sous ces noms et donnent-ils bien la boîte d'un texte et le rectangle de la section ; matrice et AC-8 aux quatre langues sur les cas à conditions, lignes_des_conditions, test les_mentions_tiennent_sur_une_ligne_dans_les_quatre_langues ; T5 et C-11-14 (deux tests de capture neufs, une-page-avant-1374 intouché) ; borne « une trentaine » (33) cohérente partout dans la fiche ; C-11-13 sans API publique changée ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-11-validate-p4.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P4 (ciblée sur la P3) », décompte, « passe ciblée, modèle A ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-11-validation-prompt-p4-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-11) : validation P4 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-11-validate-p4.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
