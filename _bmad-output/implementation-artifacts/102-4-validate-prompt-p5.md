# 102-4 — validation P5, passe ciblée (Haiku, contexte frais)

Lecture seule : n'écris aucun fichier hors du rapport, ni commit, ni push ; aucun script mutant ; `gh` en lecture seulement. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/validation-P5-ciblee.md`.

Objet : le seul commit `1d5eb33b1` (diff : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/diff-validation-p5-ciblee.patch`) de la fiche `/home/gcorbaz/devel/kesh-102-4/_bmad-output/implementation-artifacts/102-4-restauration-sauvegarde-prealable.md` (#2045). Rapport précédent : `validation-P4.md` du même dossier.

Une seule lentille : **l'avis final (cinq phrases) est-il vrai au code et au manuel, et cohérent avec chaque AC, tâche et note de version de la fiche ?** Vérifie par `grep -nF` : les labels cités (`sec:backup-ui-keshbackup`, `sec:restauration-machine-neuve`, `sec:mise-a-jour`, et `sec:sauvegarde-et-restauration` que T1 doit poser), le libellé « Restaurer une sauvegarde » (`frontend/src/lib/i18n/…/messages.ftl` ou équivalent), la chaîne « n'a pas pu inclure » ; `mise-a-jour-de-kesh.tex:903` et `:907` non contredites ; « dans la version qui l'a écrit » vrai (`IMPORT_SCHEMA_MISMATCH`). Ne propose pas de réintroduire une étape par procédure.

Rapport : findings C/H/M/L avec preuve (fichier:ligne), puis **axes exercés et non exercés**.
