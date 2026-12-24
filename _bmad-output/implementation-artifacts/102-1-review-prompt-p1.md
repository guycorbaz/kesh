# 102-1 — revue de code P1 (passe complète, contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e102/102-1/revue-P1.md` ; ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant ; `gh` en lecture ; aucune compilation lourde ni test (la station est chargée).

Objet : la branche `story/102-1-rappel-heure-suisse` (worktree `/home/gcorbaz/devel/kesh-102-1`) contre `origin/epic/102-correctifs-0261` ; diff : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-1/diff-revue-p1.patch`. Fiche `_bmad-output/implementation-artifacts/102-1-rappel-heure-suisse.md` (#2042 : date d'un rappel manuel au jour de Zurich ; refus du futur au début du jour suisse suivant). Règles : `/home/gcorbaz/devel/kesh/CLAUDE.md`. Journal des mutations : `kesh-gate-logs/e102/102-1/mutations.log`.

Axes :
1. Chaque AC et tâche satisfaite ; le correctif (`crates/kesh-api/src/routes/dunning_reminders.rs`) juste aux bornes : minuit de Zurich, changements d'heure (été, hiver), instant extrême (AC 3 bis, aucune panique), horloge de test.
2. Les tests prouvent-ils le correctif : rouges avant (commit `cd5c39db1`), verts après ; mutations M1 à M6 (M5 déclarée équivalente : l'est-elle ?) ; assertion vraie par construction ?
3. Autres sites qui comparent une date de rappel ou une date « du jour » en UTC au lieu du jour suisse (inventaire des sites non résolus : rappels, relances, envois, échéances).
4. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) et `docs/api-external.md` : R1200 à R1204, chaque règle visible écrite, rien de contraire au code ; `docs/testing.md` (le décompte des tests sensibles à `KESH_TEST_INSTANT`, et `s671_a_reissue_at_lower_fees_replaces_the_level` déclaré).
5. Spec Playwright `reminder-fees.spec.ts` modifiée : juste, non jouée par l'agent (le dire).
6. Pas de migration, pas de rupture d'API (release `c`, Q1 de Guy).

Rapport : findings CRITICAL/HIGH/MEDIUM/LOW avec preuve (fichier:ligne, extrait), puis **axes exercés et non exercés**.
