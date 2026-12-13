# fix-1847 — validation P3, passe CIBLÉE (Haiku, contexte frais)

Une seule lentille : **ce que la remédiation `2619138f1` a écrit est-il exact au code ?** Périmètre : le seul diff aplati `/home/gcorbaz/devel/kesh-gate-logs/fix1847/diff-P2-remediation.diff` (`08f91f8cd..2619138f1`, fiche `_bmad-output/implementation-artifacts/fix-1847-nom-sauvegarde.md` seule). Worktree `/home/gcorbaz/devel/kesh-fix1847`.

Pour chaque affirmation ajoutée ou modifiée par le diff qui porte sur le code (fichier, ligne, fonction, comportement : `admin_full_export_e2e.rs` sans horloge arrêtée, motif de `date_du_jour_garde`, `gardes_possedes` dans `auto_backup.rs` et l'assertion `prise < lecture < ouverture`, `insert_stub` vs `companies::create`, `build_content_disposition` qui remplace `"`, `\` et le non-ASCII par `_`, dépendance `regex` de `kesh-api`, 13:05Z = 15 h 05 à Zurich en hiver, inventaire 16 sites dont 5 changent), vérifie au code par `grep -nF` ou `sed -n`, sortie copiée. Une affirmation fausse ou invérifiable est un constat (CRITICAL/HIGH/MEDIUM/LOW, fichier:ligne). Vérifie aussi que les décomptes de la fiche (inventaire, AC, mutations) sont cohérents entre ses sections.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni cargo, npm, docker, ni `scripts/prepare-release.sh`, ni `gh` qui écrit.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix1847/validation-P3.md` : bilan C/H/M/L en tête, chaque affirmation vérifiée (vraie/fausse, preuve), axes exercés et non exercés.
