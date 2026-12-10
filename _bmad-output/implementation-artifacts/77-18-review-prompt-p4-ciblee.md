# 77-18 — revue de code P4, passe ciblée (Haiku, contexte frais)

Lecture seule : n'écris que ton rapport ; ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant, ni `make` dans le worktree (une copie dans le scratchpad si tu construis le PDF).

Objet : **le seul commit `4cbbe5523`** (remédiation de la revue P3) du chapitre `docs/manual/fr/chapitres/administration/configuration.tex`, worktree `/home/gcorbaz/devel/kesh-77-18`. Diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-18/diff-p4-ciblee.patch`. Rapport P3 : `revue-P3.md` du même dossier.

Une seule lentille : **chaque phrase changée est-elle vraie au code et lisible ?**
- Critère des deux compose (décision de Guy du 2026-12-10 : présence du service `mariadb:`) : vérifie `docker-compose.yml` et `docker-compose.prod.yml` (grep `-nF "mariadb:"`), la procédure Synology d'`installation.tex`, et que chaque consigne (`:34`, `:334`, `:451`, tout site touché) s'applique au bon lecteur.
- L1 à L4 de la P3 : bien corrigés, sans défaut neuf ?
- Langage clair : phrases de 25 mots au plus, termes du glossaire ; le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) rend-il les phrases touchées ?
Tout finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-18/revue-P4-ciblee.md` — findings CRITICAL/HIGH/MEDIUM/LOW avec preuve, puis **axes exercés et non exercés**.
