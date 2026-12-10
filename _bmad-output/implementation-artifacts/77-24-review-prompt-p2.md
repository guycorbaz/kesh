# 77-24 — revue de code P2 (passe complète, contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/revue-P2.md` ; ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant ; `gh` en lecture ; aucune commande docker sur une installation réelle (`~/kesh/` est en lecture seule).

Objet : la branche `story/77-24-admin-depannage-maintenance` (worktree `/home/gcorbaz/devel/kesh-77-24`) contre `origin/main` ; diff : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/diff-revue-p2.patch`. Fiche `_bmad-output/implementation-artifacts/77-24-admin-depannage-maintenance.md`, inventaire `77-24-inventaire-regles.md`. Règles : `/home/gcorbaz/devel/kesh/CLAUDE.md` (Epic 77, manuel en langage clair, toute règle visible au manuel, promesse fausse = défaut).

Axes :
1. Chaque AC et tâche satisfaite ; chaque ligne D/M de l'inventaire présente (ou omise avec raison) au texte, marqueur à l'appui.
2. **Le manuel contre le code** : chaque commande, message, variable, durée, chemin et comportement affirmés vrais au code (`crates/kesh-api/src/` : `main.rs`, `bootstrap.rs`, `arret.rs`, config ; `docker-compose.yml`, `.env.example`, scripts). Lis aussi le **PDF** : copie hors dépôt (`/tmp/claude-1000/s/832623881637/scratchpad/77-24-revue/`) ou le journal `kesh-gate-logs/e77/77-24/pdf-controle.log` ; aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
3. **Sûreté des consignes** : aucune consigne qui puisse perdre ou écraser des données (arrêt pendant une migration, `restart` avec `KESH_ADMIN_PASSWORD`, suppression de volumes, purge) ; S6 (arrêter, ne rien toucher, demander de l'aide) appliqué à toute anomalie de la base ; refus de configuration renvoyés à `sec:refus-demarrage`.
4. Recontrôle de l'étape 0 (M1 à M5 de `validation-P8.md`) : réellement traités dans le texte.
5. Cohérence avec les autres chapitres (Configuration, Mise à jour, Sauvegarde, Premier démarrage) ; aucun renvoi cassé ; note des chapitres réécrits.
6. Langage clair (Epic 77) : phrases, termes du glossaire.

Rapport : findings CRITICAL/HIGH/MEDIUM/LOW avec preuve (fichier:ligne, extrait), puis **axes exercés et non exercés**.

Passe précédente : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/revue-P1.md` (0/0/5/10), remédiée au commit `64586c420`. 7. Vérifie que chaque finding de P1 est réellement traité, et que la remédiation n'introduit ni contradiction ni consigne dangereuse.
