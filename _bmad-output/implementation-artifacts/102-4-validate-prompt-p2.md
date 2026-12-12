# 102-4 — validation P2 (Sonnet, contexte frais)

Lecture seule : n'écris aucun fichier hors du rapport, ni commit, ni push ; ne lance ni `scripts/prepare-release.sh`, ni `sqlx migrate`, ni `scripts/kesh-restore.sh`, ni aucun script mutant, ni `gh` en écriture (lecture `gh issue view` permise). Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/validation-P2.md`.

Fiche : `/home/gcorbaz/devel/kesh-102-4/_bmad-output/implementation-artifacts/102-4-restauration-sauvegarde-prealable.md` (#2045, P1, v0.26.1 : sauvegarder l'état présent avant de restaurer). Lis `/home/gcorbaz/devel/kesh/CLAUDE.md`.

Axes :
1. **Vrai au code** : ce que Kesh fait seul (import `.keshbackup` par l'écran : `kesh-pre-import-…`, refus si elle échoue ; `pre-upgrade/` ; `kesh-restore.sh` : base sans `documents/`) ; chaque affirmation de la fiche relue au code, ligne citée.
2. **Le geste prescrit protège-t-il vraiment** : l'étape 0 sauvegarde-t-elle base, `.keshbackup` et dossier des documents avant toute écriture, dans l'ordre où l'administrateur lit la procédure ? Commande donnée exacte (conteneurs, chemins, droits) et éprouvable sur une installation jetable, jamais sur le NAS ?
3. **Manuel** : la phrase est-elle claire pour un non-informaticien (langage clair de l'Epic 77, `manuel-concis`) ; marqueurs R1215-R1216 ; aucun autre lieu du manuel (admin, utilisateur, `.tex` et PDF aplatis : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ne décrit une restauration sans cette étape ; cohérence avec `mise-a-jour-de-kesh.tex`.
4. **Recoupements** : 77-24 (`depannage.tex`), 77-20 (réécriture future du chapitre), 102-1 à 102-3 (marqueurs, fichiers).
5. Tâches, AC, contrôle (grep, PDF), Change Log, Notes de version.

Rapport : findings C/H/M/L avec preuve (fichier:ligne) et correctif proposé, puis **axes exercés et non exercés**. Tout CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.

## Contexte de cette passe

Passe complète, Sonnet, après la P1 Opus 0/0/4/5 remédiée par le commit `34aa2fa11` (variante simple : bouton « Exporter toute l'installation » quand Kesh fonctionne ; sinon « pas de restauration à la main sans copie complète ; sinon arrêtez, ne touchez à rien, demandez de l'aide » ; inventaire de 8 procédures). Rapport précédent : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/validation-P1.md`. Vérifie au code que le bouton emporte base **et** documents, et que l'inventaire des procédures est clos (grep des restaurations dans tout `docs/manual/`).
