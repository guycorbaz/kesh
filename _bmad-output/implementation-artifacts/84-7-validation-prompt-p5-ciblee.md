Tu es la passe **P5 ciblée** de validation de la story **84-7** de l'Epic 84 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la P4** (dernier commit « validation P4 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/84-7-solde.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/84-7-solde.md`), rapport
`kesh-gate-logs/epic-tva/epic-84/84-7-validate-p4.md`.

Lis d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree :
`kesh-wt/e84-epic`. Fiche : `_bmad-output/implementation-artifacts/84-7-solde.md`.

Mission :
1. Pour chaque remédiation de la P4 : est-elle juste au code (grep -nF, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic et avec les fiches dont elle dépend, testable ? A-t-elle introduit un défaut ? Grepe
   la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies restantes. Déroule à la main, au code, chaque étape du scénario du test le_brouillon_orphelin_se_refuse_en_nommant_la_concordance (volets 1 et 2) tel que la fiche l'écrit maintenant : réglage, dépôts T1 à T4, réouverture, création de la concordance, création du brouillon rectificatif, écriture, dépôt accusé de la concordance (regel), dépôt du brouillon → refus not_reopened avec annualReturnId. Chaque étape doit être atteignable par les routes réelles (routes/vat_returns.rs, depots_tva.rs, concordance_annuelle.rs), sans refus intermédiaire non prévu.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `kesh-gate-logs/epic-tva/epic-84/84-7-validate-p5.md`, axes exercés et non exercés.
3. Remédie dans la fiche (et seulement elle ; une incohérence d'une autre fiche se signale au rapport). Change Log :
   « Validation P5 (ciblée sur la P4) », décompte, modèle (« passe ciblée, modèle C »). Si 0 finding au-dessus de
   LOW : statut `ready-for-dev` ; sinon `drafted`.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-7-validation-prompt-p5-ciblee.md` en
   retirant le préfixe de station des chemins (aucun chemin absolu de station). Commit : `docs(84-7) : validation P5 ciblée`
   (fiche et prompt, chemins exacts ; si `index.lock`, attends 10 s). Pas de Co-Authored-By, aucun push. Aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans
`kesh-gate-logs/epic-tva/epic-84/done/84-7-validate-p5.md` (en dernier) : décompte, une ligne
par MEDIUM+, ce que d'autres fiches doivent reprendre, statut, SHA. Rends-le aussi.
