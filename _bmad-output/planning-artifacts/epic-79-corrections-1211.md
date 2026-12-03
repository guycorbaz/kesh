# Epic 79 — Corrections (release suivant la v0.23.1)

*Créé le 2026-12-03, sur décision du Project Lead : deux issues retenues pour la prochaine story de correction.* Branche `epic/79-corrections-1211`, partie de `origin/main` (v0.23.0). Release visée : **la release qui suit la v0.23.1**, numéro et date **provisoires** jusqu'au tag. L'epic n'entre dans `main` que terminé. Sans migration, sans règle métier changée, sans changement de contrat d'API ; pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## Stories

La règle « une issue de comportement par story » s'applique : deux stories, une issue chacune, indépendantes.

| Story | Module | Issue | Priorité |
|---|---|---|---|
| 79-1-pain001-schema-six | `kesh-payment` (pain.001), lecture de l'IBAN du compte | #1843 | P2 |
| 79-2-nom-des-sauvegardes | `kesh-api` (téléchargement de la sauvegarde complète) | #1847 | P3 |

La 79-1 part en premier (P2, échelle des priorités). La 79-1 est la story de correction de la règle (§ *Cadence*) ; l'échelle appelle une issue de chaque priorité, mais le Project Lead a limité le périmètre à ces deux issues : aucune P4 retenue ici (à déclarer avant création si le Project Lead en ajoute une).

## Lancement (synchro)

- **Périmètre** : #1843 (le fichier pain.001 doit valider contre le schéma SIX) ; #1847 (nom du `.keshbackup` téléchargé : société, date et heure de Zurich).
- **Modules et fichiers touchés** :
  - 79-1 : `crates/kesh-payment/src/pain001/mod.rs` (bloc `DbtrAgt`, lignes 202-209 sur `main`), `crates/kesh-payment/tests/` (nouveau test de validation XSD, fixtures `pain001_sample.xml` et `pain001_special_chars.xml`), `crates/kesh-payment/examples/gen_golden.rs`, et au besoin `crates/kesh-db/src/repositories/payment_batches.rs` (lecture du compte débiteur, ~l. 892-960) ; `docs/manual/fr/user-manual.tex` (§ *Paiements par fichier pain.001*) et ses trois traductions ; `docs/api-external.md` si le refus nouveau est une réponse d'API.
  - 79-2 : `crates/kesh-api/src/routes/admin.rs` (l. 97-103), `crates/kesh-api/src/util.rs` (réutilise `slugify`), `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs` (l. 1438), `docs/manual/fr/admin-manual.tex` (l. 2505).
- **Recoupement à signaler — Epic 75, story 75-1 (#1441, arrondi, part dans la v0.23.1)** : la branche `story/75-1-pain001-arrondi` modifie `crates/kesh-payment/src/pain001/mod.rs` (+186 lignes : `instructed_amount`, signature de `write_tx`, `CtrlSum`), `crates/kesh-db/src/repositories/payment_batches.rs`, `docs/manual/fr/user-manual.tex` (§ pain.001) et `docs/api-external.md`. La 79-1 touche le même fichier, juste à côté (`DbtrAgt`) : **pas de conflit de texte attendu, mais la 79-1 ne se développe qu'après l'entrée de la 75-1 dans `main`** ; la branche reprend alors `main` avant le premier `Edit`. Le test XSD de la 79-1 doit valider aussi les montants arrondis de la 75-1 (le XSD admet 2 décimales).
- **Migration** : aucune attendue ni admise (`kesh_version_min_required` inchangé).
- **Dépendances** : la 79-1 dépend de l'entrée de la 75-1 dans `main` (ordre, non fonctionnelle). Ne bloque aucun autre epic. Les deux stories sont indépendantes entre elles. Aucun autre epic ouvert ne déclare `kesh-payment` ni `admin.rs` à ce jour (à recontrôler au démarrage).
- **Issues peu coûteuses des modules touchés** (règle de la § *Cadence*) : aucune retenue au kickoff ; si le Project Lead en retient, elles se déclarent ici avant la création des fiches.
- **Story de solde** : à ouvrir seulement si l'epic laisse de la dette ; plafond à fixer par le Project Lead.

## Décisions à prendre (Project Lead)

Voir D1 et D2 de la fiche 79-1 : ce que Kesh écrit en `DbtrAgt` pour un compte débiteur qui n'est pas suisse, et la manière de rendre le test XSD obligatoire.
