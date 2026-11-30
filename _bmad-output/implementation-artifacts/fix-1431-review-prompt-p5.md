# Correctif #1431 — revue P5, ciblée (revue d'intégration du mainteneur)

Lentille unique, contexte frais. Périmètre : **le seul commit `763cb72f1`** du worktree du correctif (texte seulement :
`docs/manual/fr/admin-manual.tex`, `docs/manual/fr/user-manual.tex`, `docs/api-external.md`, la fiche
`fix-1431-parent-creation-reactivation.md`). Lire `git show 763cb72f1`.

Contexte : la revue d'intégration du mainteneur a relevé (1) que le paragraphe « Le plan comptable » de la section
« Passer à la 0.20.0 » du manuel d'administration décrivait encore l'ancien comportement (réactivation acceptée sous un
parent désigné par la facturation ou mouvementé, validation refusée ensuite) ; (2) que le correctif sort dans la release
du 4 décembre, probablement 0.22.0, et non en 0.21.0 ; (3) qu'il manquait une ligne ⚠️ de changement de contrat en tête
des notes de version de la fiche.

Axes à exercer, et à déclarer exercés ou non dans le rapport :

1. **Le texte contre le code.** Le paragraphe récrit du manuel d'administration, et les phrases du manuel utilisateur et
   du guide de l'API touchées, contre `refuse_unfit_parent_in_tx`, `guard_parent_change_in_tx`, `create_in_tx`,
   `reactivate` et `apply_groups` (`crates/kesh-db/src/repositories/accounts.rs`) : routes nommées, codes, ordre des
   refus, ce qui est écrit ou non sur un refus, sous-compte qui reste archivé, ce qui valait jusqu'à la 0.21.0.
2. **Les autres sites de l'ancien comportement.** Greper le symptôme, non le site : `docs/manual/fr/*.tex`,
   `docs/api-external.md`, `website/`, `README.md` — toute phrase qui dit encore qu'un parent désigné ou mouvementé est
   accepté à la création ou à la réactivation, que la validation est « ensuite » refusée, que la correction est « suivie »
   avec #1431, ou un écart « assumé en v0.20.0 ». `CHANGELOG.md` est publié et ne se récrit pas : ne pas le signaler.
3. **Les versions.** Aucune mention « 0.21.0 » ne doit rester qui vienne de ce correctif (périmètre
   `git diff origin/main...HEAD`), et aucune mention venue de `main` ne doit avoir été changée. Les comptes rendus datés
   (prompts de revue `-p1` à `-p4`) ne se récrivent pas.
4. **Le PDF.** Le texte aplati des manuels compilés sur une copie est dans le répertoire de journaux donné par
   l'orchestrateur (`admin.txt`, `user.txt`) ; vérifier que les passages récrits y figurent.

Sévérités : CRITICAL / HIGH / MEDIUM / LOW. Chaque finding : fichier, ligne, citation, ligne de code lue.

⛔ N'écrire aucun fichier du dépôt ; aucune commande qui écrit (`scripts/prepare-release.sh`, `git commit`, `git stash`,
`make`, `cargo` hors lecture) ; aucun `gh`, aucun accès réseau.
