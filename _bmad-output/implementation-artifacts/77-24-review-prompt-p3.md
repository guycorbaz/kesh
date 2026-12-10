# 77-24 — revue de code P3, passe ciblée (contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/revue-P3-ciblee.md` ; ni commit, ni push, ni script mutant ; aucune commande docker.

Objet : le seul commit `da2b7bf08` (diff : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/diff-revue-p3-ciblee.patch`), remédiation des LOW de `revue-P2.md` (même dossier), worktree `/home/gcorbaz/devel/kesh-77-24`.

Lentille unique : **les phrases modifiées sont-elles vraies au code et au manuel, et sûres ?** Vérifie : la ligne `unhealthy` du tableau de `depannage.tex` ; la réserve `KESH_ADMIN_PASSWORD` (`crates/kesh-api/src/bootstrap.rs`) ; la consigne de l'erreur 1045 contre `sec:mariadb-mdp` (configuration.tex ou chapitre qui la porte) — remettre les anciennes valeurs du `.env` ne perd-il rien ? ; les cas de code 1 du script de T4 contre le script tel qu'écrit au manuel et `kesh-dump.sh:15-18` ; supprimer un `.verrou` « quand aucun dump ne tourne » ne peut-il pas couper une sauvegarde en cours ?

Rapport : findings C/H/M/L avec preuve fichier:ligne, puis **axes exercés et non exercés**.
