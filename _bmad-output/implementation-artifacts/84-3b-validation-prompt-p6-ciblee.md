Tu es la passe **P6 ciblée** de validation de la story **84-3b** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P5** (dernier commit « validation P5 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-3b-depot-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-3b-depot-ecran.md`), rapport
`/kesh-gate-logs/epic-tva/epic-84/84-3b-validate-p5.md`.

Lis d'abord en entier `/kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`/kesh-wt/e84-epic`. Fiche : `_bmad-output/implementation-artifacts/84-3b-depot-ecran.md`.

Mission :
1. Pour chaque remédiation de la P5 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Vérifie aussi la cohérence de C-3b-13 avec la fiche 84-4b (`ready-for-dev` : elle étend `VAT_RETURN_NOTICE_CODES` à cinq codes) ; et la décision de l'orchestrateur : `shortHash` (abréviation d'empreinte) appartient à 84-3b, que 84-6b réemploie — la fiche doit la livrer (si elle ne le dit pas, c'est un MEDIUM à remédier). Rapports sous `/kesh-gate-logs/epic-tva/epic-84/` et `done/`.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `/kesh-gate-logs/epic-tva/epic-84/84-3b-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P6 (ciblée sur la P5) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-3b-validation-prompt-p6-ciblee.md` en
   retirant le préfixe de station des chemins (aucun `/home/...`). Commit : `docs(84-3b) : validation P6 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`/kesh-gate-logs/epic-tva/epic-84/done/84-3b-validate-p6.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
