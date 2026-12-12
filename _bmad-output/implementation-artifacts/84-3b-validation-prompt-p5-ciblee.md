Tu es la passe **P5 ciblée** de validation de la story **84-3b** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-3b-depot-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-3b-depot-ecran.md`), rapport
`<journaux de l'epic>/84-3b-validate-p4.md`.

Lis d'abord en entier `<journaux de l'epic>/consignes-communes.md`. Worktree :
`<worktree>`. Fiche : `_bmad-output/implementation-artifacts/84-3b-depot-ecran.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Rapports des passes : sous `<journaux de l'epic>/` et `.../done/`. Table des interfaces partagées : `<journaux de l'epic>/interfaces-partagees.md` ; registre C-0-1 à C-0-16.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journaux de l'epic>/84-3b-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-3b-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(84-3b) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`<journaux de l'epic>/done/84-3b-validate-p5.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
