# 101-8 — validation P5, passe ciblée (Haiku, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni `scripts/recette-montee.sh` ni son test, ni script mutant, ni `cargo`/`npm`, rien sur GitHub.

Objet : **le seul commit `cdbbd00c4`** (lot des LOW de la P4) de la fiche `/home/gcorbaz/devel/kesh-101-8/_bmad-output/implementation-artifacts/101-8-recette-montee-ports.md`. Diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-8/diff-p5-ciblee.patch`. Rapport précédent : `validation-P4.md` du même dossier.

Une seule lentille : **chaque phrase changée est-elle vraie au code et sans défaut neuf ?** Attentes de M4 et M6 contre le test décrit ; témoin `git grep` d'AC-1 et son filtre des commentaires (le motif `':[0-9]*: *#'` exclut-il bien les commentaires et seulement eux ?) ; angle mort de D2 cohérent avec `fin_du_test` (`scripts/` et son test, lignes citées) ; mode 700 de D3.
Tout finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-8/validation-P5-ciblee.md` — findings C/H/M/L avec preuve, puis **axes exercés et non exercés**.
