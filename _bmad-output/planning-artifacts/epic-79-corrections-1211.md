# Epic 79 — Corrections (release suivant la v0.23.1)

*Créé le 2026-12-03, sur décision du Project Lead : deux issues retenues pour la prochaine story de correction.* Branche `epic/79-corrections-1211`, partie de `origin/main` (v0.23.0). Release visée : **la release qui suit la v0.23.1**, numéro et date **provisoires** jusqu'au tag. L'epic n'entre dans `main` que terminé. Sans migration (la 79-2b change la règle de tri et de purge des sauvegardes, sans schéma), sans changement de contrat d'API ; pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## Stories

La règle « une issue de comportement par story » s'applique. La 79-2 s'est **découpée le 2026-12-03 au soir** (Q3 révisée du Project Lead : le nom de société entre dans le nom sur le disque, avec tri et purge par l'instant du nom, domaine P1) en 79-2a et 79-2b, **livrées dans la même release** : trois stories, sous la borne de six. La 79-1 est indépendante ; la 79-2b dépend de la 79-2a.

| Story | Module | Issue | Priorité |
|---|---|---|---|
| 79-1-pain001-schema-six | `kesh-payment` (pain.001), lecture de l'IBAN du compte | #1843 | P2 |
| 79-2a-nom-au-telechargement | `kesh-api` (export manuel et téléchargement des sauvegardes) | #1847 | P3 |
| 79-2b-nom-sur-le-disque-tri-purge | `kesh-api` (noms sur le disque, liste, rétention, avant mise à jour) | #1847 | P3 (défauts de purge : P1) |

*(La fiche mère `79-2-nom-des-sauvegardes` est au statut `split`.)*

La 79-1 part en premier (P2, échelle des priorités). La 79-1 est la story de correction de la règle (§ *Cadence*) ; l'échelle appelle une issue de chaque priorité, mais le Project Lead a limité le périmètre à ces deux issues : aucune P4 retenue ici (à déclarer avant création si le Project Lead en ajoute une).

## Lancement (synchro)

- **Périmètre** : #1843 (le fichier pain.001 doit valider contre le schéma SIX) ; #1847 (nom du `.keshbackup` téléchargé : société, date et heure de Zurich).
- **Modules et fichiers touchés** :
  - 79-1 : `crates/kesh-payment/src/pain001/mod.rs` (bloc `DbtrAgt`, lignes 202-209 sur `main`), `crates/kesh-payment/tests/` (nouveau test de validation XSD, fixtures `pain001_sample.xml` et `pain001_special_chars.xml`), `crates/kesh-payment/examples/gen_golden.rs`, et au besoin `crates/kesh-db/src/repositories/payment_batches.rs` (lecture du compte débiteur, ~l. 892-960) ; `docs/manual/fr/user-manual.tex` (§ *Paiements par fichier pain.001*) et ses trois traductions ; `docs/api-external.md` si le refus nouveau est une réponse d'API.
  - 79-2a : `crates/kesh-api/src/routes/admin.rs` (l. 97-103), `crates/kesh-api/src/util.rs` (réutilise `slugify`), `crates/kesh-api/src/auto_backup.rs` (`instant_du_nom_sauvegarde`), `crates/kesh-api/src/routes/backup_schedule.rs`, `crates/kesh-api/tests/{jour_suisse_nuit_e2e,admin_full_export_e2e,admin_full_import_e2e,admin_auto_backup_e2e}.rs`, `docs/manual/fr/admin-manual.tex` (l. 2505, 2692, 2700).
  - 79-2b : `crates/kesh-api/src/auto_backup.rs` (expressions, rétention, liste, `run_once`), `crates/kesh-api/src/pre_upgrade_backup.rs`, `crates/kesh-api/src/routes/{admin,backup_schedule}.rs`, `crates/kesh-api/tests/admin_auto_backup_e2e.rs`, `scripts/recette-montee.sh`, `docs/manual/fr/admin-manual.tex` (l. 2623, 2678, 2704).
- **Recoupement à signaler — Epic 75, story 75-1 (#1441, arrondi, part dans la v0.23.1)** : la branche `story/75-1-pain001-arrondi` modifie `crates/kesh-payment/src/pain001/mod.rs` (+186 lignes : `instructed_amount`, signature de `write_tx`, `CtrlSum`), `crates/kesh-db/src/repositories/payment_batches.rs`, `docs/manual/fr/user-manual.tex` (§ pain.001) et `docs/api-external.md`. La 79-1 touche le même fichier, juste à côté (`DbtrAgt`) : **pas de conflit de texte attendu, mais la 79-1 ne se développe qu'après l'entrée de la 75-1 dans `main`** ; la branche reprend alors `main` avant le premier `Edit`. Le test XSD de la 79-1 doit valider aussi les montants arrondis de la 75-1 (le XSD admet 2 décimales).
- **Migration** : aucune attendue ni admise (`kesh_version_min_required` inchangé).
- **Dépendances** : la 79-1 dépend de l'entrée de la 75-1 dans `main` (ordre, non fonctionnelle). Ne bloque aucun autre epic. La 79-1 est indépendante des deux autres ; **la 79-2b dépend de la 79-2a** (fonctions pures partagées) et les deux sortent dans la même release. Aucun autre epic ouvert ne déclare `kesh-payment` ni `admin.rs` à ce jour (à recontrôler au démarrage).
- **Issues peu coûteuses des modules touchés** (règle de la § *Cadence*)  : aucune retenue au kickoff ; si le Project Lead en retient, elles se déclarent ici avant la création des fiches. **Déclarée le 2026-12-04, sous réserve de l'accord du Project Lead (Q4 de la 79-2a) : [#1857](https://github.com/guycorbaz/kesh/issues/1857)** (manuel l. 2497, `documentation`, P3), corrigée par la 79-2a.
- **Story de solde** : à ouvrir seulement si l'epic laisse de la dette ; plafond à fixer par le Project Lead.

## Décisions à prendre (Project Lead)

Voir D1 et D2 de la fiche 79-1 : ce que Kesh écrit en `DbtrAgt` pour un compte débiteur qui n'est pas suisse, et la manière de rendre le test XSD obligatoire.

## Décisions du Project Lead du 2026-12-03 (soir) sur la 79-2

- Le nom de la société entre dans le nom sur le disque ; les deux formes sont reconnues ; tri et purge par l'instant lu dans le nom (voir les fiches 79-2a et 79-2b).
- Ancienne forme reconnue **en permanence** pour les sauvegardes d'avant import et d'avant mise à jour (jamais purgées) ; pour les sauvegardes automatiques, le code de transition se retire **six mois après la release** : **issue de dette à ouvrir par l'orchestrateur**.
- Le manuel d'administration demande **un dossier de sauvegardes par instance** et dit que la purge compte ensemble toutes les sauvegardes du dossier.
- Découpage en 79-2a et 79-2b, livrées dans la même release.
