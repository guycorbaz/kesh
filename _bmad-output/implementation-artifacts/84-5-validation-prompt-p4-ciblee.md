Tu es la passe **P4 ciblée** de validation de la story **84-5** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P3** (dernier commit « validation P3 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-5-concordance-annuelle.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-5-concordance-annuelle.md`), rapport
`<journaux>/84-5-validate-p3.md`.

Lis d'abord en entier `<journaux>/consignes-communes.md`. Worktree :
`<worktree>`. Fiche : `_bmad-output/implementation-artifacts/84-5-concordance-annuelle.md`.

Mission :
1. Pour chaque remédiation de la P3 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Applique aussi C-0-17 (audit des versions regelées dans les details de `vat_return.filed` de la concordance) et C-0-18 (instants lus après les verrous) du registre, et la forme `entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280)` de 84-3a C-3a-22 (l. 215, 389, 769, 1142 citent encore trois arguments). Rapports sous `<journaux>/` et `done/`.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<journaux>/84-5-validate-p4.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P4 (ciblée sur la P3) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-5-validation-prompt-p4-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin de station). Commit : `docs(84-5) : validation P4 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`<journaux>/done/84-5-validate-p4.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
