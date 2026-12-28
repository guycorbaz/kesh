# Story 77-20 : chapitre « Sauvegarde et restauration » en langage clair (#1507, #2045)

Status: done

*Fiche courte du 2026-12-28, branche `docs/77-20-sauvegarde-restauration`, `main` (v0.31.0) fusionnée. Hors du manuel : le message
final et l'en-tête de `kesh-restore.sh`, et la garde qui cite sa commande. Aucune migration, aucune clé i18n, aucun E2E. Pas de PDF.*

## Motif

L'ancien chapitre (1017 lignes, 164 Ko) mêlait le chemin courant aux cas rares et à l'historique des versions. Une de ses procédures
échouait telle quelle, et aucune ne faisait sauvegarder l'état actuel avant de recharger la base (#2045).

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` | réécrit : vingt et une sections en trois parties |
| `scripts/synology/kesh-restore.sh` | en-tête et message final : `up -d`, et remettre l'ancien numéro d'image pour un retour de version |
| `crates/kesh-api/tests/configuration_transmise.rs` | la garde (f) exige `up -d` au lieu de `start`, comme le manuel et le script |
| `docs/manual/fr/chapitres/administration/a-propos-de-ce-manuel.tex` | une ligne à la note des chapitres réécrits |
| `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex` | branche 77-21 fusionnée ici ; « trois copies », renvois aux nouvelles étiquettes |
| `docs/manual/fr/chapitres/administration/maintenance.tex` | renvoi vers `sec:sauvegarde-avant-import` |

Les onze étiquettes sont gardées. Le chapitre commence par trois tableaux : quoi sauvegarder et quand, comment restaurer, quelle méthode.
Sections 1 à 11 : chemin courant. Sections 12 à 21 : cas particuliers (comparaison, PDF, dump, moteur, Synology, avant mise à jour,
répétition d'une clôture).

**Marqueurs** : R1215, R1263 à R1268 et R1776 gardés ; R2400 à R2549 tous employés. La plage est épuisée : les puces suivantes de la section
Synology et celles des sections 18 à 21 n'ont pas de marqueur. Il faut une plage de plus.

## Report de la 0.32.0 (branche `docs/77-20-sur-0320`)

Base du relevé : `git diff 2e3df367f release/tva-pieces-externes` (9cfc32490) sur les deux anciens chapitres. La structure neuve est gardée.
« S » : `sauvegarde-et-restauration.tex` ; « M » : `mise-a-jour-de-kesh.tex` ; « 0.32 » : M, `sec:maj-0-32-0` ; « Sans code » : M,
`sec:maj-factures-sans-code`, section neuve (le manuel utilisateur cite ce titre). « Repris » : règle reportée du texte de la release, sans
relecture au code.

| Règle neuve | Preuve | Arrivée |
|---|---|---|
| Six migrations, de structure seule ; trois copies d'abord | les six fichiers `20261218000001` à `20270111000001` : ni `UPDATE` ni `INSERT` | 0.32 |
| `kesh_version_min_required` inchangé (0.17.6) | absent des six migrations | non écrit : sans effet pour l'administrateur ; il reste au CHANGELOG |
| Retour par la sauvegarde ; la 0.31.0 refuse une sauvegarde de la 0.32.0 | db `backup.rs`, tables inconnues refusées | 0.32, renvoi à `sec:revenir-version-precedente` |
| Une sauvegarde d'avant vide pièces d'écriture, activités, taux nets, acomptes | db `backup.rs:431-471`, absences admises | 0.32 ; règle générale en S, R2457 |
| Arrêt en 8 secondes | api `arret.rs:23` | déjà en M, `sec:arreter-kesh` (R2595, R2596) |
| Un envoi d'e-mail dont l'utilisateur est parti n'est pas attendu | api `tache_detachee.rs:8` | M, `sec:arreter-kesh` ; les 45 secondes restent dites une fois (R2659) |
| Refus de démarrer si documents et documents à traiter sont le même dossier | api `demarrage.rs:44-62` | détail dans `configuration.tex` (release) ; 0.32 y renvoie |
| Pièces des écritures dans le dossier et dans la sauvegarde, même détachées | db `backup.rs:790` | S, R2401, R2445 et puce suivante |
| Poids des pièces ; effacer ne libère pas de place | api `routes/journal_entry_documents.rs:400` : seule la ligne est effacée | S, `sec:poids-des-pieces` |
| Durées et mémoire mesurées à 2,4 Gio | mesure de la release, reprise ; la mémoire du serveur (100 Mio) n'est pas reportée : sans geste | S, règles de l'export |
| PDF d'origine jamais refigé | api `errors.rs`, `INVOICE_ORIGINAL_PDF_MISSING` | S, `sec:pdf-factures-sauvegarde` ; le bouton est au manuel utilisateur |
| Document d'un fournisseur manquant **ou altéré** : non servi | api `errors.rs:2500`, `SOURCE_DOCUMENT_GONE` | S, même section |
| Messages « Le fichier de ce document manque… » | catalogue `error-source-document-gone` | non cité : S ne citait pas l'ancien |
| Jeu suisse relancé, `OPTION` restreint | db `repositories/vat_codes.rs:639` | 0.32 |
| Jeu suisse : « ne modifie rien » devenu faux | même fichier | phrase retirée de la section 0.29.0 ; le détail est au manuel utilisateur |
| Écritures en TDFN, au forfait, en contre-prestations reçues | db `repositories/sale_documents_vat.rs` ; manuel utilisateur | 0.32 ; « jusqu'à la 0.31.0 » à la section 0.29.0 |
| Factures écrites sans code : liste, non bloquante, jour compté | db `repositories/vat_form.rs:171` | Sans code |
| Brouillon : numéro gardé ; refus si réglée, envoyée, exercice ou période fermés | db `repositories/invoices.rs`, `unvalidate` | Sans code |
| Ligne de TVA refusée au taux de la dette fiscale nette | core `accounting/vat_lines.rs`, `TaxLineNotAllowed` | Sans code, à faire vérifier |
| Tableaux de correction, dates, montants, avoir, escompte, perte | repris (81.00 + 1000.00 à 5,1 % = 55.13 recalculé) | Sans code |
| Origine du PDF, factures émises ailleurs | migrations `20270110000001`, `20270111000001` | 0.32 ; noms de colonnes non reportés |
| Nom de contact de 70 caractères, lots de paiement | api `routes/contacts.rs:44, 469` ; `errors.rs:8705, 8744` ; `routes/payment_batches.rs:303` | 0.32 |
| Ajouts de l'API, `nosniff`, archive CSV | repris | 0.32 |
| Contre-passation d'une transition à sa propre date | manuel utilisateur, `ecritures-comptables.tex` | non reporté : le paragraphe « date du jour de Zurich » d'une vieille version n'est plus dans M |
| Noms techniques des six migrations | sans objet pour l'administrateur | non reporté |

La 0.32.0 portait le chapitre à seize versions : la section « Passer à la 0.21.0 » (R2664 à R2666, sans migration ni geste) est sortie, selon la règle
des quinze dernières ; « depuis la 0.22.0 ». Son étiquette n'était citée nulle part. Les puces neuves n'ont pas de
marqueur `R` : aucune plage ne leur est attribuée.

## Recoupements

- Numéro de version : deux occurrences de `v0.31.0` (`DEPOT`, sections Synology et répétition).
- *Compatibilité* a maintenant sa section (`sec:compatibilite-sauvegarde`). `mise-a-jour-de-kesh.tex` y renvoie ; `le-serveur-mcp.tex`
  renvoie encore à `sec:backup-ui-keshbackup` : le bon chapitre, une page trop tôt. À corriger avec sa réécriture.
- « Contact archivé » : R2481. Si la branche « Réactiver un contact » change ce refus, corriger cette seule puce et `depannage.tex`.

## Relevé des règles

« api » : `crates/kesh-api/src/` ; « db » : `crates/kesh-db/src/`.

| Règle | Sort | Preuve |
|---|---|---|
| R1215 | gardée | avis cité par `mise-a-jour-de-kesh.tex` |
| R2400 à R2406 | regroupées (l'ancien texte les répétait à quatre endroits) | `docker-compose.yml:25, 181, 191` |
| R2407 à R2413, R1776 | gardées | api `auto_backup.rs:62, 204, 211, 571` ; api `routes/backup_schedule.rs` |
| R2414 à R2419 | gardées | api `auto_backup.rs:233, 571` |
| R2420 à R2423 | gardées | api `auto_backup.rs:65, 636` |
| R2424 à R2430 | corrigée (R2424, voir plus bas), sinon gardées | api `routes/backup_schedule.rs` |
| R2431 à R2435 | gardées | api `auto_backup.rs:247, 474, 597` |
| R2436 à R2443, R1263 à R1268 | gardées | api `routes/admin.rs:65, 146, 158` |
| R2444 à R2451 | gardées | db `backup.rs:46, 1403` ; api `admin_backup/export.rs` |
| R2452 à R2455 | neuves ; R2453 (pas de `--delete`) corrige l'ancien exemple, qui propageait les suppressions | droits 0600 : api `auto_backup.rs:636` |
| R2456 à R2461 | corrigées | db `backup.rs:180` ; api `admin_backup/import.rs` |
| R2462 à R2481 | gardées, R2468 corrigée | api `routes/admin.rs:264, 424, 861, 878` |
| R2482 à R2495 | gardées | api `routes/admin.rs:424, 843` ; db `repositories/payment_batches.rs:163` ; db `post_restore.rs` |
| R2496 à R2499 | gardées | api `routes/admin.rs:878` |
| R2500 à R2506 | gardées ; R2501 neuve | api `auth/bootstrap.rs:300` |
| R2507 à R2522 | gardées, critère principal et repli nommés contrôle complet et contrôle simple | commandes reprises sans changement |
| R2523 à R2527 | gardées | api `routes/invoice_pdf.rs:74` ; catalogue `error-invoice-pdf-*` |
| R2528 à R2540 | R2533 à R2535 neuves (#2045), sinon gardées | commandes : voir plus bas |
| R2541 à R2549, et puces Synology | gardées | `scripts/synology/kesh-dump.sh`, `kesh-restore.sh` |
| Section 18 | gardées | api `pre_upgrade_backup.rs:58, 61, 152, 248, 365` |
| Sections 19 à 21 | gardées, procédure resserrée | commandes reprises de l'ancien texte |

## Corrigé

- **Commande qui échouait** : la restauration d'un dump lançait `docker compose stop` hors du dossier du compose.
- **#2045** : première étape neuve, sauvegarder l'état actuel et le copier ailleurs, pour Docker et pour Synology ; et la voie à suivre si la
  base ne répond plus.
- **Dossier jamais créé** : la restauration lisait une copie des documents que le script de sauvegarde ne prenait pas. Le script la prend.
- **Dump tronqué** : une panne laissait un `kesh_*.sql.gz` incomplet. Le script écrit sous un nom provisoire, puis renomme.
- **Faux** : l'import « refuse la moindre différence de tables » (il admet une liste d'absences) ; un second import « échoue après 50 s »
  (il attend la fin du premier) ; « déjà en cours » affiché partout (seulement par *Sauvegarder maintenant*).
- **Retour de version** (relevé par la 77-21) : `docker compose start` relance le conteneur existant, donc la version neuve, qui migre de nouveau
  la base restaurée. `up -d` partout dans ce chapitre, avec l'ancien numéro d'image remis d'abord. `start` reste à deux endroits, voulus :
  `mise-a-jour-de-kesh.tex` (mot de passe MariaDB refusé, même conteneur à relancer) et `scripts/synology/recette.sh` (banc d'essai).
- **Enchaînement** (relevé par la revue de la 77-21) : chaque bloc de restauration nomme son dossier, et la suite ne part pas si l'étape
  a échoué (`&&`, confirmation affichée, contrôle que `kesh-api` est arrêté avant de recharger).
- **Synology, dump écrasé** (même revue) : `kesh-dump.sh` écrit toujours sous le même nom. Pour garder un dump, copier ses deux fichiers dans un
  autre **dossier**, sans les renommer : l'empreinte porte le nom du fichier et `kesh-restore.sh` le cherche sous ce nom.
- **Périmé** : exemples en `0.15.0` ; « quatorze tables » ; renvois à l'exemple Nginx pour la taille et la durée.

- **Revue, H1** : à la restauration Synology, un dump de plus écrasait le dernier bon, même après une copie ratée. L'étape ne garde que la
  copie du dossier. Lu au script : `kesh-restore.sh` prend son dump de sécurité (étape 5) avant tout rechargement (étape 6) et s'arrête s'il
  échoue.
- **Revue, H2** : disque externe débranché, `rsync` écrivait sur le disque du serveur. `mountpoint -q` l'empêche.
- **Revue, M1, M3, M5** : Kesh s'arrête avant la copie de l'état actuel ; la mise en garde sur les dossiers de sécurité plus anciens est
  rendue ; « sauvegarde complète » ne désigne plus que le `.keshbackup`, et la mise à jour demande « trois copies ».

## Angles morts assumés

- `<autre support>` n'est pas contrôlé par `mountpoint` à la restauration, le texte demande de vérifier le montage : le geste est manuel, et ce peut être un partage ou un sous-dossier.
- `kesh-backup.sh` ne cherche pas la ligne `-- Dump completed` ; `pipefail` couvre les pannes ordinaires (revue, LOW 8).
- Solde (escompte, perte) ou avoir écrit sans code sur une ancienne facture client à plusieurs taux : le recodage ne suffit pas et aucun geste n'a été joué.
  Le manuel renvoie à la fiduciaire avant de déposer (revue P8, M1).
- `README.md` et le site disent encore « faites une sauvegarde complète » avant une mise à jour : texte de l'avis, hors du périmètre.

## Retiré

- La seconde mention de la règle de version d'un dump et de la copie à chaud d'une base (section Synology) : dites ailleurs.
- L'automatisation « fournie dans une version ultérieure » : promesse sans objet.
- Les noms de services de stockage et les citations d'articles de loi (renvoi à *Conformité légale suisse*).
- L'historique : sauvegardes de format 1, versions 0.12 à 0.15, liste des reprises rejouées, réparation d'une installation touchée par #528
  (ces sauvegardes ne s'importent plus). Le conseil de corriger à la main les rôles et comptes de produit perdus par une restauration
  d'avant la 0.13 disparaît avec lui.
- L'arrêt hebdomadaire pour copier le volume : seule la règle reste (R2404).
- Répétition d'une clôture : les variantes de suppression avec `sudo` et d'avant le premier démarrage (un seul texte vaut dans tous les cas),
  et la longue liste de ce qui n'avait pas été essayé, réduite à une puce.

## Constats

Aucun défaut de code de production trouvé. Aucune issue préparée.

## Notes de version

Synology : retélécharger `kesh-restore.sh`, dont le message final dit comment redémarrer après un retour de version.

Manuel d'administration : le chapitre « Sauvegarde et restauration » est réécrit. La restauration d'un dump commence par une copie de l'état
actuel, Kesh arrêté. **Le script `kesh-backup.sh` a changé** : qui l'emploie le remplace, pour que les documents soient copiés avec la base.

## Dev Agent Record

- `langage-clair.py` : phrase la plus longue 25 mots, aucune étape au-dessus de 20, glossaire et structure sans erreur.
- Composition du manuel dans une copie hors du dépôt, sur les sources de `c783a5072` : 175 pages, aucune référence indéfinie ; un seul
  débordement (3,2 pt) dans les deux chapitres livrés, les autres étant dans des chapitres non touchés ou les tables. Relues à l'image : premières pages, Synology, avant mise à jour, début de la répétition (avant la
  revue) ; restauration d'un dump et reprise Synology (après la revue).
- **Éprouvé** : le script de dump avec un faux `docker` (réussite, empreinte, tri des 30 jours, panne qui ne laisse aucun dump à son nom,
  document altéré qui ne remplace pas la copie saine) ; le `sed` et l'inventaire de variables de la répétition sur `.env.example`.
- **Éprouvé** aussi avec un faux `docker` : la chaîne de rechargement n'affiche « base rechargee » qu'en cas de réussite, et rien ne se
  recharge si le `cd` échoue.
- **Non éprouvé** : toute commande `docker compose`, le rechargement d'un dump, les commandes sur un NAS, la répétition d'une clôture et la
  suppression de la copie.
- Tests, sur l'arbre de `bc3406789` (0.32.0 fusionnée), station : 164 verts sur 164, `binary(textes_coherents)`, `binary(configuration_transmise)`,
  `binary(mcp_matrice_manuel)`, `binary(audit_route_registry)`, `binary(lexique_sondes)` et `test(manuel)`. Ni gate complet ni E2E : à la release.
- Composition sur le même arbre : 179 pages, aucune référence indéfinie, un débordement de 3,2 pt dans les deux chapitres ; pages de la section
  « Les factures déjà écrites sans code TVA » relues à l'image.
- Après la remédiation de la P4, mêmes tests sur l'arbre remédié : 164 verts sur 164. Composition : manuel d'administration 179 pages, manuel utilisateur
  436 pages, aucune référence indéfinie, aucun débordement neuf sur un paragraphe touché ; pages 103 à 105 relues à l'image.

## Change Log

- 2026-12-27 : fiche ouverte.
- 2026-12-28 : chapitre réécrit, contrôles joués.
- 2026-12-28 : revue terminée en trois passes, la 77-21 (571ccfcb8) étant fusionnée après la première. Findings (CRITICAL/HIGH/MEDIUM/LOW) :
  P1 complète (Opus 5.6) 0/2/5/11 ; P2 complète 0/0/2/5 ; P3 ciblée 0/0/0/4 (modèles des P2 et P3 : non dits à leurs rapports). Tout est corrigé, sauf le LOW 8 de la P1,
  angle mort assumé. Les quatre LOW de la P3, de texte seul, sont vérifiés par grep, sans passe de plus. Aucun reclassement de sévérité.
- 2026-12-28 : release 0.32.0 fusionnée (9cfc32490) et ses règles neuves reportées, voir « Report de la 0.32.0 ». Passe ciblée à suivre.
- 2026-12-28 : P4 ciblée (Sonnet) sur le report, 0/0/5/6. Tout est corrigé en un lot, chaque prémisse lue au code. Le M2 (« en contre-prestations
  convenues » pour la TDFN) se corrige aussi à l'annexe et au chapitre du décompte du manuel utilisateur, et à `docs/api-external.md`. Pour le M3, la
  section « Passer à la 0.21.0 » est sortie. Tendance : P1 0/2/5/11, P2 0/0/2/5, P3 0/0/0/4, P4 0/0/5/6 (contenu neuf de la 0.32.0). Passe ciblée à suivre.
- 2026-12-28 : P5 ciblée (Opus 5.6) 0/0/4/4. Le M1 naît du correctif de la P4 : premier recyclage, donc forme la plus simple, un seul tableau « qui corrige quoi »
  à « Les factures déjà écrites sans code TVA », les autres endroits y renvoyant. Le M4 (`CHANGELOG.md`) se corrige sur la branche de release. Prémisses relues au
  code : `service_documents_codes`, `motif_d_indisponibilite`, `pieces_sans_code`, `sens_de_la_transition`, `parts_de_ligne` (v0.31.0 et arbre). Tests sur
  cet arbre : 164 verts sur 164 ; composition : 180 et 436 pages, aucune référence indéfinie ; tableau relu à l'image. Passe ciblée à suivre.
- 2026-12-28 : P6 ciblée (Sonnet) 0/1/0/2. Le tableau disait « rien » en méthode effective et contre-prestations convenues : les factures validées avant la 0.29.0
  y sont sans code, et se recodent (`vat_recoding.rs`, `raison_d_ecriture` : seuls le mode reçu et la TDFN refusent). Les deux « rien » restants tiennent : aucune
  version ne sert ces décomptes depuis la 0.27.0, la première à les tirer du grand livre. Tests sur cet arbre : 164 verts sur 164 ; composition : 180 et
  436 pages, aucune référence indéfinie ; tableau relu à l'image. Passe ciblée à suivre.
- 2026-12-28 : P7 ciblée (Opus) 0/0/1/4, tout corrigé. Le recodage ne suffit pas à une vente de plusieurs taux sur un compte (v0.28.0 `ht_by_account`), ni à une
  acquisition (`genre_compatible` la refuse) : le texte renvoie à « Choisir la correction », dont le retour en brouillon écrit une base par (compte, code)
  (`PartsDuPied::bases`) et la dette d'acquisition (`assembler_ecriture_achat`). Tests sur cet arbre :
  164 verts sur 164 ; composition : 180 et 436 pages, aucune référence indéfinie ; section relue à l'image. Dernière passe ciblée à suivre.
- 2026-12-28 : P8 ciblée (Sonnet) 0/0/1/2, **boucle close au plafond de huit passes**. Prémisse du M1 vraie à v0.28.0 (`write_off_journal_lines_with_vat` : une seule
  ligne de nature, sans code, pour tous les taux). Il est résolu par retrait de la consigne de recodage pour ce cas, sans marche à suivre neuve ; aucune passe ne
  relit ce retrait, l'orchestrateur le contrôle au code. Les deux LOW sont corrigés.
  **Tendance, relue aux verdicts des huit rapports** (CRITICAL/HIGH/MEDIUM/LOW) : P1 0/2/5/11, P2 0/0/2/5, P3 0/0/0/4 ; puis, sur le report de la 0.32.0, P4 0/0/5/6,
  P5 0/0/4/4, P6 0/1/0/2, P7 0/0/1/4, P8 0/0/1/2. Tests sur cet arbre : 164 verts sur 164 ;
  composition : 180 et 436 pages, aucune référence indéfinie ; section relue à l'image. Ni gate complet ni E2E : à la release.
