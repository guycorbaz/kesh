# 84-6a — Validation P3 ciblée (prompt versionné)

Passe ciblée, modèle C, contexte frais. Fiche : `_bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`.
Consignes communes : `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Rapport : `kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p3.md` (puis `done/`).

Tu es la passe **P3 ciblée** de validation de la story **84-6a** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P2** (dernier commit « validation P2 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-6a-pieces-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`), rapport
`kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p2.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`kesh-wt/e84-epic`. Fiche : `_bmad-output/implementation-artifacts/84-6a-pieces-serveur.md`.

Mission :
1. Pour chaque remédiation de la P2 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Vérifie aussi que le retrait C-0-11 (RF, montant, proposition) ne laisse aucune copie dans la fiche (grep -n 'rf_reference\|payment\|ISO 11649\|pdfium\|proposition').
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-84/84-6a-validate-p3.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P3 (ciblée sur la P2) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-6a-validation-prompt-p3-ciblee.md` en
   retirant le préfixe de station des chemins (aucun `/home/...`). Commit : `docs(84-6a) : validation P3 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`kesh-gate-logs/epic-tva/epic-84/done/84-6a-validate-p3.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
