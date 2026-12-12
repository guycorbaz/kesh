# 77-24 — revue de code P4, passe ciblée (contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/revue-P4-ciblee.md` ; ni commit, ni push, ni script mutant ; aucune commande docker.

Objet : le seul commit `4ed608ac2` (diff : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/diff-revue-p4-ciblee.patch`), remédiation de `revue-P3-ciblee.md` (même dossier), worktree `/home/gcorbaz/devel/kesh-77-24`.

Lentille unique : **les deux phrases modifiées sont-elles vraies au code et au manuel, et sûres ?** `maintenance.tex` R835 : la restauration prend-elle bien `.verrou` (script de restauration du manuel, `kesh-dump.sh`) ; la consigne est-elle sans risque. `depannage.tex:45` : la consigne de l'erreur 1045 (remettre les valeurs qui fonctionnaient si seul le `.env` a changé, sinon arrêt et aide par `sec:depannage-donnees`) contre `sec:mariadb-mdp` et le comportement de MariaDB (le mot de passe vit dans la base, le `.env` ne sert qu'au premier démarrage du volume).

Rapport : findings C/H/M/L avec preuve fichier:ligne, puis **axes exercés et non exercés**.
