Tu es la passe **P2 ciblée** de validation de la story **84-7** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P1** (dernier commit « validation P1 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-7-solde.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-7-solde.md`), rapport
`kesh-gate-logs/epic-tva/epic-84/84-7-validate-p1.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`<worktree de l'epic>`. Fiche : `_bmad-output/implementation-artifacts/84-7-solde.md`.

Mission :
1. Pour chaque remédiation de la P1 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Points : AC-6 (paires admises du test probabiliste), AC-10 (détection de l'orphelin après lock_for_filing_in_tx et avant le recalcul, champ annual au variant d'erreur, second volet de test), AC-3 et inventaire élargis aux rangs 2 à 5 de C-0-13 et aux routes de l'epic non Rejouee.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-84/84-7-validate-p2.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P2 (ciblée sur la P1) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-7-validation-prompt-p2-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de station). Commit : `docs(84-7) : validation P2 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`kesh-gate-logs/epic-tva/epic-84/done/84-7-validate-p2.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
