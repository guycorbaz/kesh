# 101-8 — validation P4 (passe complète, Sonnet, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni `scripts/prepare-release.sh`, ni `scripts/recette-montee.sh`, ni son test, ni aucun script mutant, ni `cargo`/`npm` qui écrive dans le worktree, rien sur GitHub.

Fiche : `/home/gcorbaz/devel/kesh-101-8/_bmad-output/implementation-artifacts/101-8-recette-montee-ports.md` (#1499 : deux exécutions simultanées de `recette-montee.test.sh` prennent les mêmes ports). Conception d'origine : `49-5-lot-c-reporte-1499.md` (commit `22b24fd55`, `git show`), et ses validations V3 qui avaient recyclé. Lis `/home/gcorbaz/devel/kesh/CLAUDE.md` (Review Iteration Rule, cas rares, plafonds mémoire).

Axes (d'abord la remédiation des P1 à P3 (codes de `flock` vérifiés par l'orchestrateur : dossier absent 66, verrou tenu 10 avec `-E 10`, libre 0 ; décision de Guy du 2026-12-10 : garde statique retirée) : rapports `/home/gcorbaz/devel/kesh-gate-logs/e101/101-8/validation-P1.md` et `validation-P2.md`, Change Log ; chaque finding juste, complet, sans défaut né de lui) :
1. **Prémisses au code** : chaque ligne citée de `scripts/recette-montee.sh` et de son test existe et dit ce que la fiche en dit ; le `trap` existant (#1547) ; les ports en jeu et leur origine.
2. **Le remède** : le verrou (`flock` ou autre) ferme-t-il vraiment la collision, pour tous les ports et tous les chemins (sortie normale, échec, interruption, `set -e`) ? Interblocage possible avec le verrou des gates (`.gate.lock`) ou `mem-guard` ?
3. **Recyclage** : la simplification de T5 (processus de fond supprimés) évite-t-elle les défauts V3-1 à V3-4 de la 49-5 sans en créer d'autres ? Le test prouve-t-il la collision avant correctif (rouge) et sa disparition après (vert), sans être vrai par construction ?
4. **AC ↔ tâches ↔ tests ↔ mutations**, et documentation (`docs/testing.md` § recette de montée) : ce que la fiche change d'une règle visible pour qui lance la recette.
5. **Cohérence interne** (numéros, sprint-status, fichier d'epic).
Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-8/validation-P4.md` — décompte C/H/M/L, findings avec preuve et remède, puis **axes exercés et non exercés**.
