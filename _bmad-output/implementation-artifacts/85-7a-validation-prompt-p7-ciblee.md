Tu es la passe **P7 ciblée** de validation de la story **85-7a — Factures fournisseur codées : serveur** de l'Epic 85 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/85-7a-factures-fournisseur-codees-serveur.md` puis `git show <sha> -- <fiche>`), rapport
`kesh-gate-logs/epic-tva/epic-85/85-7a-validate-p6.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-85/consignes-communes.md` (aucune compilation,
aucun test, aucun script). Worktree : `<worktree de l’epic>`. Fiche :
`_bmad-output/implementation-artifacts/85-7a-factures-fournisseur-codees-serveur.md`.

Mission :
1. Pour chaque remédiation de la P6 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches sœurs, testable ? A-t-elle introduit un défaut ? Grepe la
   VALEUR de chaque symptôme corrigé dans la fiche. Traite en plus ces six points signalés par la P1 de 85-7b : (1) AC-15 : le schéma de achat-vecteurs.json porte les parts par ligne (deductibleVat, nonDeductibleVat, acquisitionTax) ; (2) AC-3 : retirer « l écran l offre en un clic » (contraire à 85-4b C-4b-8 et 85-7b C-7b-9) ; (3) AC-9 : le renvoi « 85-7b AC-5 » devient AC-9 ; (4) AC-5 : vatAmount = 0 saisi vaut une TVA facturée nulle, absent vaut l attendue (écris le choix) ; (5) AC-10 et AC-17 : nommer la forme des details de l avertissement acquisition ou TVA seule en année non servie et le code du refus de compte de TVA ; (6) facultatif : details.lines sur VAT_RATE_NOT_VALID_AT_DATE. Il reste une passe après celle-ci (plafond de huit).
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-85/85-7a-validate-p7.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P7 (ciblée sur la P6) », décompte, « passe ciblée, modèle B ». Si 0 finding au-dessus de LOW :
   statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/85-7a-validation-prompt-p7-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de la station). Commit : `docs(85-7a) : validation P7 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push, jamais de `git commit --amend`.

Rends en fin un rapport court (décompte, une ligne par MEDIUM+, à reprendre ailleurs, statut, SHA) et écris-le aussi
dans `kesh-gate-logs/epic-tva/epic-85/done/85-7a-validate-p7.md` (en dernier).
