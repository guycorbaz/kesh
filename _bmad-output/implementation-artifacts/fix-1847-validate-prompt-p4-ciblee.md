# fix-1847 — validation P4, passe CIBLÉE (Sonnet, contexte frais)

Une seule lentille : **ce que la remédiation `3f50c217c` (de l orchestrateur) a écrit est-il exact au code ?** Périmètre : le seul diff aplati `/home/gcorbaz/devel/kesh-gate-logs/fix1847/diff-P3-remediation.diff` (`2619138f1..3f50c217c`, fiche `_bmad-output/implementation-artifacts/fix-1847-nom-sauvegarde.md` seule). Worktree `/home/gcorbaz/devel/kesh-fix1847`.

Pour chaque affirmation ajoutée ou modifiée par le diff qui porte sur le code (fichier, ligne, fonction, comportement : bornes « heure répétée d automne » et « coupure à 20 caractères » ajoutées à AC-5, R1266 et aux notes de version — cohérentes avec les angles morts ? ; seul échec possible de `build_content_disposition` à `util.rs:129-130` ; `KESH_TEST_INSTANT` et `new_for_tests` → `horloge_de_test` ; `jour_suisse_nuit_e2e.rs:128` `avec_horloge` ; jeton du stub `-en-cours-de-configu` ; inventaire « sélection »), vérifie au code par `grep -nF` ou `sed -n`, sortie copiée. Une affirmation fausse ou invérifiable est un constat (CRITICAL/HIGH/MEDIUM/LOW, fichier:ligne). Vérifie aussi que les décomptes de la fiche (inventaire, AC, mutations) sont cohérents entre ses sections.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni cargo, npm, docker, ni `scripts/prepare-release.sh`, ni `gh` qui écrit.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix1847/validation-P4.md` : bilan C/H/M/L en tête, chaque affirmation vérifiée (vraie/fausse, preuve), axes exercés et non exercés.
