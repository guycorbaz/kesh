Tu es la passe **P5 ciblée** de validation de la story **84-6b** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-6b-pieces-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-6b-pieces-ecran.md`), rapport
`<kesh-gate-logs>/epic-tva/epic-84/84-6b-validate-p4.md`.

Lis d'abord en entier `<kesh-gate-logs>/epic-tva/epic-84/consignes-communes.md`. Worktree :
`<worktree-e84-epic>`. Fiche : `_bmad-output/implementation-artifacts/84-6b-pieces-ecran.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. La fiche 84-3b livre maintenant `shortHash`, exportée de `vat-returns-labels.ts` (C-3b-14) : la fiche 84-6b doit nommer ce fichier (C-6b-5 et l. 91-92, 242, 412, 471 signalées). Rapports sous `<kesh-gate-logs>/epic-tva/epic-84/` et `done/`.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<kesh-gate-logs>/epic-tva/epic-84/84-6b-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-6b-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu). Commit : `docs(84-6b) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`<kesh-gate-logs>/epic-tva/epic-84/done/84-6b-validate-p5.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
