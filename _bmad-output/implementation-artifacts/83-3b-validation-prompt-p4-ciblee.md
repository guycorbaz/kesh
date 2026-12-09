Tu es la passe **P4 ciblée** de validation de la story **83-3b** de l'Epic 83 de Kesh. Contexte frais. Une seule lentille : **la remédiation de la P3** (dernier commit « validation P3 » de la fiche : `git log --oneline -- _bmad-output/implementation-artifacts/83-3b-concordance-corrections-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/83-3b-concordance-corrections-ecran.md`), rapport `<journaux de l'epic>/83-3b-validate-p3.md`.

Lis d'abord en entier `<journaux de l'epic>/consignes-communes.md`. Worktree : `<worktree>`. Fiche : `_bmad-output/implementation-artifacts/83-3b-concordance-corrections-ecran.md`.

Mission :
1. Pour chaque remédiation de la P3 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la fiche et avec les fiches dont elle dépend (83-1a et 83-1b sont `ready-for-dev` : elles font foi), testable ? A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Remédiations de la P3 : constante `ALL` des statuts demandée à 83-3a (et repli : ajout par le développement dans `kesh-core`, sixième module — ne laisse pas un sixième module : 83-3a la livrera, c'est une reprise croisée acquise), trois montants à `null` au PDF, et les neuf LOW.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport : `<journaux de l'epic>/83-3b-validate-p4.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log : « Validation P4 (ciblée sur la P3) », décompte, modèle (« passe ciblée, modèle A »). Si 0 finding au-dessus de LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/83-3b-validation-prompt-p4-ciblee.md` en retirant le préfixe de station des chemins (aucun chemin de station). N'écris pas au registre (nouveaux choix dans la fiche). Commit : `docs(83-3b) : validation P4 ciblée` (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push.

Rapport final court : décompte, une ligne par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA.
