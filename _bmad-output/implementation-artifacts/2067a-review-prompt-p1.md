# Prompt de la revue de code P1 — story 2067a (sessions « rester connecté » côté serveur)

Passe **complète**, **modèle Opus**, **contexte frais** (développement fait par Sonnet). Worktree `/home/gcorbaz/devel/kesh-2067`,
branche `story/2067-rester-connecte`, tête `5dccfad46`. **Porte une migration** (`20261212000001_remember_device.sql`) : elle
touche l'authentification et la base de production de Guy. Diff : `git diff origin/main...HEAD` (71 fichiers).

Lis d'abord : `CLAUDE.md` en entier (en particulier § *Migration breaking policy* P1 à P8, § *Ce qu'impose la production*,
« Kesh se juge comme exposé à Internet », § *Review Iteration Rule*, « Toute règle visible s'écrit au manuel »), la fiche
`2067a-rester-connecte-serveur.md` (AC, décisions, tests T-*, mutations M1-M19, Dev Agent Record) et, pour le contexte, la fiche
mère `2067-rester-connecte.md` et la fiche `2067b-rester-connecte-case.md` (la case, hors de ce diff).

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Sécurité de la session.** Échéance absolue réglable : peut-on la prolonger, la contourner ou la rejouer (refresh qui
   repousse l'échéance, jeton volé, rotation, révocation à la déconnexion, au changement de mot de passe, à la désactivation
   d'un compte, au changement du réglage par l'administrateur, coupure de l'interrupteur) ? Claim `remember` : forgeable,
   accepté d'un client ? Horloge : `NOW()` serveur vs heure applicative, fuseaux, bornes D. Toute faille atteignable par une
   requête est P1 (HIGH ou CRITICAL ici).
2. **Migration.** P1 à P8 de `CLAUDE.md` : breaking ou non, bump `kesh_version_min_required` justifié ou absent à raison,
   ligne de `docs/migrations-idempotence-audit.md` et totaux, P6 (sites positionnels inspectés), P7 (triage backfill),
   schéma de test régénéré, `migrations.sha384`. Version unique : ni `20261214000001` ni `20261215000001` (réservées par
   un contributeur). Les sessions existantes en production restent-elles valides après la mise à jour, sans déconnexion
   surprise ni prolongation indue ?
3. **Sauvegarde et restauration.** Les colonnes ou réglages neufs passent-ils dans `.keshbackup` (liste des absences admises de
   `kesh-db::backup`, import d'une sauvegarde d'avant) ? Les jetons de rafraîchissement ne doivent pas ressusciter une session
   après une restauration.
4. **Routes et contrat.** login, refresh, activity, me, `/health`, réglage admin : codes de retour, RBAC (seul l'administrateur
   règle), verrou optimiste du réglage, champs neufs de l'API décrits dans `docs/api-external.md` (ajout = `c`, rupture = ⚠️).
   Audit : chaque geste journalisé, libellé `admin.session_settings_updated` (« Paramètres de session modifiés ») cohérent dans
   les quatre locales et avec la garde G2 de `textes_coherents.rs`.
5. **Frontend** (`SessionIdleSection`, bouton « Continuer ma session ») : états, erreurs, i18n quatre locales, `sitesTotal`.
6. **Tests et mutations.** Chaque AC a-t-il son test, qui échoue sans le code ? Les 26 variantes du journal
   `kesh-gate-logs/s2067/mutations-2067a.log` sont-elles crédibles ; manque-t-il une mutation sur un chemin de sécurité ?
7. **Manuel, PDF compris** (`docs/manual/fr`, marqueurs R1271-R1277) : compile une COPIE (`make fr` dans une copie de
   `docs/manual` sous ton répertoire temporaire), aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), chaque règle visible
   écrite et exacte au code ; la mise en garde HTTP/proxy décidée par Guy ; rien sur la case (2067b).
8. **Captures** (`kesh-gate-logs/s2067/captures-2067a/`, six PNG) : ouvre-les ; montrent-elles chaque état annoncé ?
9. **Chiffres** du Dev Agent Record : recompte depuis la source.

## Interdits

Lecture seule, hormis ton rapport. Pas de `git commit`, `add`, `checkout`, `stash`, `sed -i` ; pas de `cargo`, `npm`, `docker`,
ni de script mutant (`scripts/prepare-release.sh`…) ; `make` seulement sur une copie ; aucune écriture sur GitHub ; rien vers la
production ; jamais de pkill/killall.

## Livrable

Rapport `/home/gcorbaz/devel/kesh-gate-logs/s2067/review-P1.md` : décompte **C / H / M / L** ; chaque finding avec sévérité,
fichier, ligne, preuve citée et correctif proposé ; axes **exercés** et **non exercés**. Un finding CRITICAL ou HIGH qui affirme
une absence se vérifie par `grep -nF` avant d'être rapporté.
