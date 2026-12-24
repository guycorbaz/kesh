# 77-24 — revue de code P5, passe ciblée (contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/revue-P5-ciblee.md` ; ni commit, ni push, ni script mutant ; aucune commande docker.

Objet : le seul commit `8da450d8b` (diff : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/diff-revue-p5-ciblee.patch`), remédiation de `revue-P4-ciblee.md` (même dossier), worktree `/home/gcorbaz/devel/kesh-77-24`.

Lentille unique : **les deux phrases modifiées sont-elles vraies et sûres ?** `depannage.tex:45` (erreur 1045 : renvoi à `sec:mariadb-mdp`, puis arrêt et aide si la recette échoue) : le label existe, la recette traite bien ce cas, l'annexe *Support et communauté* existe. `maintenance.tex` R835 (`.verrou` : aucun dump, et sur Synology aucune restauration) : vrai contre `kesh-restore.sh` et `kesh-dump.sh` (cherche-les dans le dépôt).

Rapport : findings C/H/M/L avec preuve fichier:ligne, puis **axes exercés et non exercés**.
