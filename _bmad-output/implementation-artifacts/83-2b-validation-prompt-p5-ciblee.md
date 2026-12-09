Tu es la passe **P5 ciblée** de validation de la story **83-2b** de l'Epic 83 de Kesh. Contexte frais. Une seule lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche : `git log --oneline -- _bmad-output/implementation-artifacts/83-2b-formulaire-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/83-2b-formulaire-ecran.md`), rapport `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p4.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-83/consignes-communes.md`. Worktree : `kesh-wt/tva-3-xml`. Fiche : `_bmad-output/implementation-artifacts/83-2b-formulaire-ecran.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la fiche et avec les fiches dont elle dépend (83-1a et 83-1b sont `ready-for-dev` : elles font foi), testable ? A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Remédiations de la P4 : garde d'année réservée au sélecteur et jeton de la recherche de la période par défaut (deux tests), ordre C-0-9 appliqué (huit codes d'emblée, 83-4a en amont, repli si `ALL` à six), test d'un code non bloquant de 83-4a, et les trois LOW.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log : « Validation P5 (ciblée sur la P4) », décompte, modèle (« passe ciblée, modèle A »). Si 0 finding au-dessus de LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/83-2b-validation-prompt-p5-ciblee.md` en retirant le préfixe de station des chemins (aucun `/home/...`). N'écris pas au registre (nouveaux choix dans la fiche). Commit : `docs(83-2b) : validation P5 ciblée` (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rapport final court : décompte, une ligne par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA.
