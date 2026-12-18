Tu es la passe **P3 ciblée** de validation de la story **83-4a** de l'Epic 83 de Kesh. Contexte frais. Une seule lentille : **la remédiation de la P2** (dernier commit « validation P2 » de la fiche : `git log --oneline -- _bmad-output/implementation-artifacts/83-4a-corrections-impot-prealable-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/83-4a-corrections-impot-prealable-serveur.md`), rapport `kesh-gate-logs/epic-tva/epic-83/83-4a-validate-p2.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-83/consignes-communes.md`. Worktree : `kesh-wt/tva-3-xml`. Fiche : `_bmad-output/implementation-artifacts/83-4a-corrections-impot-prealable-serveur.md`.

Mission :
1. Pour chaque remédiation de la P2 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la fiche et avec les fiches dont elle dépend (83-1a et 83-1b sont `ready-for-dev` : elles font foi), testable ? A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Remédiations de la P2 : T4 `kesh-db` retirée (83-1b D-1b-4), clés `vat-form-warning-non-deductible-not-split` et `-correction-negative` posées par 83-4a sans variable, et les LOW.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-4a-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log : « Validation P3 (ciblée sur la P2) », décompte, modèle (« passe ciblée, modèle A »). Si 0 finding au-dessus de LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/83-4a-validation-prompt-p3-ciblee.md` en retirant le préfixe de station des chemins (aucun chemin absolu de station). N'écris pas au registre (nouveaux choix dans la fiche). Commit : `docs(83-4a) : validation P3 ciblée` (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rapport final court : décompte, une ligne par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA.
