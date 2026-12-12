Tu es la passe **P6 ciblée** de validation de la story **84-4a** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P5** (dernier commit « validation P5 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-4a-rectificatif-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-4a-rectificatif-serveur.md`), rapport
`84-4a-validate-p5.md`.

Lis d'abord en entier `consignes-communes.md`. Worktree :
le worktree de l'epic. Fiche : `_bmad-output/implementation-artifacts/84-4a-rectificatif-serveur.md`.

Mission :
1. Pour chaque remédiation de la P5 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Vérifie aussi que la fiche dit que `vat_return.reopened` consigne l'instant et le motif remplacés d'une version regelée qui se rouvre (registre C-0-16 annoté ; à ajouter si absent). Rapports sous `` et `done/`.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `84-4a-validate-p6.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P6 (ciblée sur la P5) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-4a-validation-prompt-p6-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(84-4a) : validation P6 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`done/84-4a-validate-p6.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
