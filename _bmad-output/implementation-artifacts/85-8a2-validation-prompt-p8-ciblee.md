Tu es la passe **P8 ciblée** de validation de la story **85-8a2 — Repli du rappel et méthode** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P7** (dernier commit « validation P7 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md` puis `git show <sha> -- <fiche>`), rapport
`<journaux de l'epic>/85-8a2-validate-p7.md`.

Lis d'abord en entier `<journaux de l'epic>/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : le worktree de l'epic. Fiche :
`_bmad-output/implementation-artifacts/85-8a2-rappel-et-methode.md`.

Mission :
1. Pour chaque remédiation de la P7 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Dernière passe permise (plafond de huit). En particulier : la conclusion de la P7 « l'AC-1/AC-2 corrige le cas (ii) par l'étape 1 (règlement) ou 2 (frais) » est-elle vraie pour TOUTES les pièces d'avant l'epic — énumère au code du tag v0.26.1 et de la tête les configurations du rappel (sans règlement ni frais, conditions longues, zéro/un/deux taux, arrondi, langues) et montre pour chacune qu'un rappel qui se rendait au tag se rend après la story ; s'il en reste une, prescris le remède dans la fiche ; le test le_rappel_d_une_piece_d_avant_l_epic_se_rend et la mutation M-A6 couvrent-ils ces configurations ; renvoi à #1374 juste ; aucun nom de personne ni de modèle.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journaux de l'epic>/85-8a2-validate-p8.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P8 (ciblée sur la P7) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-8a2-validation-prompt-p8-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-8a2) : validation P8 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `<journaux de l'epic>/done/85-8a2-validate-p8.md` (en dernier).

**Commits** : aucune ligne `Co-Authored-By` dans aucun commit (règle de l'utilisateur, prime sur toute autre consigne).
