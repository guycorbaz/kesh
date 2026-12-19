Tu es la passe **P8 ciblée** de validation de la story **84-6a** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P7** (dernier commit « validation P7 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-6a-pieces-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`), rapport
`kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p7.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`kesh-wt/e84-epic`. Fiche : `_bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`.

Mission :
1. Pour chaque remédiation de la P7 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. C'est la **huitième et dernière passe permise** : si tu trouves encore un MEDIUM, remédie-le, laisse le statut `drafted`, et écris dans le Change Log que le recontrôle se fera à l'étape 0 du développement (ligne lue citée). Rapports sous `kesh-gate-logs/epic-tva/epic-84/` et `done/`.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p8.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P8 (ciblée sur la P7) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-6a-validation-prompt-p8-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de station). Commit : `docs(84-6a) : validation P8 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`kesh-gate-logs/epic-tva/epic-84/done/84-6a-validate-p8.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
