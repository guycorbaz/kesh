# 101-8 — revue de code P1 (bmad-code-review), modèle Opus, contexte frais

Lis /home/gcorbaz/devel/kesh/CLAUDE.md (règles ; elles font foi). Worktree `/home/gcorbaz/devel/kesh-101-8`, branche story/101-8-recette-montee-ports (`git pull -q` d'abord) ; diff à revoir : `git diff origin/main...HEAD` (fiche et code).
Fiche : `_bmad-output/implementation-artifacts/101-8-recette-montee-ports.md` (AC-1 à AC-7, D1 à D4, mutations M4 à M7, Dev Agent Record). Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-8/`.
Lecture seule : aucun fichier écrit hors du rapport ; ni `git commit`, ni `git stash`, ni `scripts/prepare-release.sh`, ni `scripts/recette-montee.sh` ni son test (ils lancent des conteneurs), ni script mutant, ni `gh` en écriture, ni redémarrage de MariaDB. `shellcheck` et la lecture sont permis.

Décision de Guy du 2026-12-10 : pas de garde statique des sites d'appel (angle mort assumé, écrit à AC-1).

Axes :
1. Conformité aux AC et décisions D1 à D4 (verrou `flock -n` pris dans le shell principal, `PORT_RESERVE`, `p + 1` contrôlé à `ss` sans verrou, dossier des verrous en mode 700, `KESH_RECETTE_TEST_VERROUS` retirée par l'enveloppe Rust).
2. Correction shell sous `set -euo pipefail` : chaque `flock`/ouverture gardée, descripteurs relâchés (fuite en boucle ?), nettoyage par `fin_du_test`, comportement si le dossier est squatté, course entre `ss` et le lancement des conteneurs, deux copies du test et une recette réelle en même temps.
3. Tests : TP-1 (i) à (v), TP-2 rouge puis vert (journaux), mutations M4 à M7 réellement rouges (journaux, forme refaite de M5 avec `fd=0` : prouve-t-elle encore ce qu'elle doit ?) ; tests qui prouvent moins.
4. Documentation : `docs/testing.md`, `docs/ci.md` vrais au code ; durées et chiffres recomptés ; aucun manuel ne décrit ces ports (AC-7).
5. Enveloppe Rust (`crates/*/tests/recette_montee_script.rs` ou voisin) : `env_remove` effectif, rien d'autre changé.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-8/review-p1.md` — findings CRITICAL/HIGH/MEDIUM/LOW avec preuve (fichier:ligne lue) et remède ; axes **exercés et non exercés** ; décompte. Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.
