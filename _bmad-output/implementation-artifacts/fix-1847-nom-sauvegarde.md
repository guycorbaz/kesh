# Correctif : le fichier de la sauvegarde complète porte l'entreprise, la date et l'heure (#1847)

Status: drafted

*Fiche rédigée le 2026-12-12, branche `fix/1847-nom-sauvegarde`, partie de `origin/main` (v0.26.1, `550077842`).
Correctif hors epic, **non urgent** : il ne passe pas par `hotfix/` et va à la prochaine release planifiée
(v0.27.0). **Aucune migration.** Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847), P3 (changement de
comportement visible, sans effet sur les comptes). Défaut constaté en production par Guy le 2026-12-12 : ses deux
installations produisent le même nom de fichier le même jour.*

## Intention

La sauvegarde complète téléchargée (`GET /api/v1/admin/full-export`, bouton « Exporter toute l'installation ») se
nomme `kesh-installation-AAAA-MM-JJ.keshbackup`. Deux installations, ou deux sauvegardes le même jour, donnent le
même nom : le navigateur renomme (« (1) ») et rien ne dit de quelle entreprise vient l'archive.

**Décision du Project Lead (Guy), du 2026-12-02, confirmée le 2026-12-12** : le nom devient

`kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`

- `<société>` : le nom de l'entreprise réduit à un jeton sûr pour un nom de fichier (minuscules, lettres non
  accentuées, chiffres et tirets), repli sur `installation` si le nom est vide ;
- date et heure **de Zurich**, comme la date actuelle (#929) ;
- `Content-Disposition` toujours construit par `build_content_disposition`.

**Cette décision remplace celle du 2026-10-31** (heure en temps universel suffixée `Z`, compacte, à la manière des
sauvegardes automatiques : `kesh-installation-20261031T140532Z.keshbackup`), citée dans un commentaire de #1847 et
dans #848 (fermée en doublon). Elle est postérieure, et le Project Lead l'a reconfirmée : il n'y a **pas** de format
à concilier, `HHMM` de Zurich l'emporte. Le manuel et les tests ne doivent donc plus mentionner le format `…Z`
pour ce fichier.

## Prémisses vérifiées au code (`origin/main` `550077842`)

- **Le site du nom** : `crates/kesh-api/src/routes/admin.rs:97-101`, dans `full_export` :
  `format!("kesh-installation-{}.keshbackup", state.horloge.aujourd_hui().format("%Y-%m-%d"))`, puis
  `crate::util::build_content_disposition(&filename, "fr-CH")` (`:102`).
- **L'horloge** : `state.horloge` est un `Arc<dyn Horloge>` ; `Horloge::maintenant()` rend un `DateTime<Utc>`
  (`crates/kesh-core/src/horloge.rs:35`), `aujourd_hui()` le jour de Zurich. **`kesh_core::horloge::heure_suisse(instant)`**
  (`horloge.rs:75`) rend l'heure de Zurich avec son décalage, et `heure_suisse(t).date_naive() == jour_suisse(t)` :
  date et heure se lisent d'**un seul instant**, sans risque qu'un changement de minute ou de jour tombe entre deux
  lectures. À employer : `heure_suisse(state.horloge.maintenant())`, formaté `%Y-%m-%d-%H%M`.
- **La réduction en jeton existe déjà** : `crate::util::slugify(input, fallback)` (`crates/kesh-api/src/util.rs:39`,
  `pub(crate)`), utilisée par les exports de rapports, l'export global (`exports.rs:137`) et le journal d'audit
  (`audit_log.rs:426`). Pipeline : minuscules, diacritiques Latin-1 retirés, tout autre caractère devient `-`, tirets
  répétés fusionnés, **coupé à 20 caractères**, tirets finaux retirés, `fallback` si le résultat est vide. **À
  réutiliser** (DRY), appelée avec le repli `"installation"`. Aucune nouvelle fonction de slug, aucun déplacement vers
  `kesh-core`.
- **L'encodage du nom** : `build_content_disposition` (`util.rs:120`) écrit `filename="…"` (repli ASCII) et
  `filename*=UTF-8'fr-CH'…` (RFC 5987, `percent_encode_filename`). Le nom nouveau est **entièrement ASCII**
  (`[a-z0-9-.]`) : il traverse l'encodage sans transformation, et n'ajoute aucun caractère refusé (`"`, `\`).
- **D'où vient le nom de l'entreprise** : table `companies`, colonne `name`. Les routes d'export lisent la société de
  l'utilisateur connecté : `crate::helpers::get_company_for(&current_user, &state.pool)` (`helpers.rs:104`,
  `company_id` du jeton), comme `audit_log.rs:321` ; l'export global lit `companies::find_by_id(current_user.company_id)`
  (`exports.rs:61`). `full_export` ne lit aujourd'hui aucune société : c'est une lecture **nouvelle** (une requête, hors
  du garde `backup_lock` : le nom n'a pas besoin de l'instantané de l'archive). *Une installation peut porter
  plusieurs sociétés dans l'archive ; le code ne désigne aucune « société de l'installation » : voir la question Q1.*
- **Les tests qui attendent le nom actuel** : un seul côté Rust,
  `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1466` (`filename="kesh-installation-2026-01-01.keshbackup"`, à
  00 h 30 le 1er janvier de Zurich : ce test **distingue Zurich d'UTC**, qui donnerait `2025-12-31-2330`) ; côté
  frontend, `admin-backup.api.test.ts:40` (un en-tête simulé : la fonction `parseContentDispositionFilename` rend ce
  qu'on lui donne, sans dépendre du format).
- **L'import n'impose aucun nom** : `AdminRestorePanel.svelte:152` ne contrôle que l'extension `.keshbackup` ; un
  fichier à l'ancien nom reste importable.
- **Aucun site hors `full_export` ne fabrique ce nom** (inventaire ci-dessous).

### Inventaire clos des sites qui nomment une sauvegarde (13 sites : 4 changent, 9 ne changent pas)

Relevé par `grep -rnF` de `kesh-installation`, `.keshbackup`, `kesh-auto`, `kesh-pre-` sur le dépôt hors `target`,
`node_modules`, `CHANGELOG.md` et `_bmad-output/` (fiches historiques, qui ne se réécrivent pas).

| # | Site | Verdict |
|---|---|---|
| 1 | `crates/kesh-api/src/routes/admin.rs:99-101` (nom du téléchargement) | **change** : le correctif |
| 2 | `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1466` (attend l'ancien nom) | **change** : attend le nom neuf |
| 3 | `frontend/src/lib/features/admin-backup/admin-backup.api.ts:5` (commentaire du format) | **change** : commentaire seul (`kesh-installation-<société>-{AAAA-MM-JJ}-{HHMM}.keshbackup`) |
| 4 | `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex:741` (« kesh-installation-AAAA-MM-JJ.keshbackup ») | **change** : la règle visible, voir « Tâche manuel » |
| 5 | `admin-backup.api.ts:17` et `:48`, `FALLBACK_FILENAME = 'kesh-installation.keshbackup'` | ne change pas : repli du **navigateur** quand l'en-tête manque ou est illisible ; il ne fabrique pas le nom servi, et un nom sans société est exact quand le serveur n'en donne pas |
| 6 | `admin-backup.api.test.ts:40, 64, 102` | ne change pas : en-têtes simulés ; le test vérifie l'extraction du nom, pas son format (`:40` peut prendre le nom neuf par cohérence, au choix du développement, sans effet) |
| 7 | `auto_backup.rs:628` (`kesh-auto-<AAAAMMJJTHHMMSSmmm>Z.keshbackup`, dossier `auto/`) | ne change pas : fichier **du serveur**, jamais téléchargé sous ce nom par un geste de l'utilisateur ; nom UTC trié, retrouvé par expression régulière (`NOM_AUTO`, `:70`) pour la rétention et le contrôle ; changer le format casserait la rétention. Sa **liste** se télécharge via `backup_schedule.rs:290`, qui sert le nom du fichier tel quel |
| 8 | `backup_schedule.rs:290` (téléchargement d'une sauvegarde automatique, `sauvegarde.name`) | ne change pas : sert le nom du fichier du disque (site 7) |
| 9 | `pre_upgrade_backup.rs:344` (`kesh-pre-upgrade-<…>Z-<de>-to-<vers>.keshbackup`, `backup/pre-upgrade/`) | ne change pas : fichier du serveur, écrit avant une migration, nom porteur des versions ; l'ordre se lit au nom et une expression régulière (`:69`) le contrôle |
| 10 | `routes/admin.rs:735` (`kesh-pre-import-<…>.keshbackup`, sauvegarde de sécurité d'avant restauration) | ne change pas : fichier du serveur, jamais téléchargé ; nom retrouvé par `NOM_PRE_IMPORT` (`auto_backup.rs:76`) pour la purge |
| 11 | `scripts/recette-montee.sh:793` (`-o "$D/avant.keshbackup"`), `scripts/tests/recette-montee.test.sh` | ne change pas : le script choisit lui-même son nom de sortie (`curl -o`), indifférent au nom servi |
| 12 | Frontend E2E `backup-restore-new-install.spec.ts:108, 330` et `backup-schedule.spec.ts` | ne change pas : noms de fichiers que le test fabrique pour l'**import** ; aucun n'attend le nom servi par `full-export` |
| 13 | Export de souveraineté `exports.rs:136` (`kesh-export-<société>-<date>.zip`) et journal d'audit (`kesh-journal-audit-…csv`) | ne change pas : autres fichiers (zip, CSV), qui portent déjà la société et la date ; hors du périmètre (la décision vise la sauvegarde complète). **Aucun autre site à suivre pour la cohérence** : le format d'export souverain n'est pas la sauvegarde complète et n'a pas de collision (l'heure n'est demandée que pour la sauvegarde). *Si Guy veut les aligner, c'est une autre story.* |

*Sites sans changement, mais qui citent le mot « `.keshbackup` » sans nom de fichier* (README, site, manuels
d'installation, notes) : aucun format de nom n'y figure, aucun ne change (`grep -rnF kesh-installation` n'en rend pas
d'autre que les sites 1 à 6 ci-dessus ; manuels DE/IT/EN : aucun fichier ne le cite).

## Décision

1. **Le nom** : `kesh-installation-<jeton>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, où `<jeton>` =
   `slugify(&societe.name, "installation")` et `AAAA-MM-JJ-HHMM` = `heure_suisse(maintenant())` formaté `%Y-%m-%d-%H%M`.
2. **Source unique, testable** : une fonction pure `nom_de_la_sauvegarde(nom_societe: &str, instant: DateTime<Utc>)
   -> String` dans `routes/admin.rs` (même place que `build_global_filename` dans `exports.rs`), appelée par
   `full_export` avec `state.horloge.maintenant()`. Elle ne lit ni l'horloge ni la base.
3. **La société** : celle de l'administrateur qui déclenche l'export (`get_company_for`), sous réserve de la
   question Q1. Lecture **avant** la prise du garde `backup_lock` (elle ne doit pas rallonger la section critique) ;
   une société introuvable (cas qui lève `AppError::Internal` dans le helper) n'est pas masquée par un repli : c'est
   une incohérence de l'installation, signalée comme partout ailleurs.
4. **Longueur** : le jeton est coupé à 20 caractères par `slugify` (même plafond que les autres exports ; nom
   complet de 65 caractères au plus : `kesh-installation-` 18 + 20 + `-AAAA-MM-JJ-HHMM` 16 + `.keshbackup` 11 = 65).
   Aucune longueur nouvelle à décider.
5. **Caractères non latins** (« 北京公司 ») : `slugify` rend le repli ; le nom est alors
   `kesh-installation-installation-<date>-<heure>.keshbackup`. Redondant mais sûr et inoffensif ; **non codé
   autrement** (voir « Angles morts »).
6. **Contrat de l'API** : le nom voyage dans l'en-tête `Content-Disposition`, et `docs/api-external.md` **ne le
   documente pas** (aucun renvoi à `full-export`, au nom du fichier ni à son format ; routes réservées à
   l'administrateur, interdites aux clés d'API : `ensure_not_pat`). Ma lecture du CLAUDE.md § *Versions de l'API* :
   ce n'est **pas** un changement de contrat — le contrat de `full-export` est « un fichier `.keshbackup`
   (`application/octet-stream`) avec ses en-têtes `x-kesh-backup-*` », que rien ne change ; le nom est une indication de
   présentation, non une donnée sur laquelle un client puisse compter. Aucune annonce ⚠️, pas de `b` : c'est un
   `c` (v0.27.0 porte d'autres raisons de `b` ou non, indépendamment). Un client qui analyserait le nom aurait à
   s'adapter : on le dit en une ligne aux notes de version, sans ⚠️.
7. **Aucune migration, aucune dépendance neuve, aucun changement de format du `.keshbackup`** (le manifeste et le
   contenu gardent leurs horodatages UTC, #669).

## Critères d'acceptation

1. **AC-1** — Une société nommée « Exemple SA » exportée le 2026-12-02 à 15 h 30 de Zurich donne l'en-tête
   `filename="kesh-installation-exemple-sa-2026-12-02-1530.keshbackup"` (repli ASCII) et le même nom dans
   `filename*`.
2. **AC-2** — **Zurich, non UTC** : à 00 h 30 le 1er janvier 2026 de Zurich (= 23 h 30 UTC le 31 décembre),
   `jour_suisse_nuit_e2e` obtient `…-2026-01-01-0030.keshbackup`, jamais `…-2025-12-31-2330…`. En été (UTC+2) :
   un instant `2026-07-15T13:05Z` donne `…-2026-07-15-1505`.
3. **AC-3** — Jeton : minuscules, diacritiques Latin-1 retirés (« Société Générale Sàrl » →
   `societe-generale-sarl`), tout autre caractère devient `-`, tirets fusionnés, jeton coupé à 20 caractères sans
   tiret final.
4. **AC-4** — Nom vide, blanc ou sans aucun caractère latin (« 北京公司 », « --- ») : jeton `installation`
   (`kesh-installation-installation-AAAA-MM-JJ-HHMM.keshbackup`).
5. **AC-5** — **Deux sauvegardes à des minutes différentes du même jour portent des noms différents** ; deux
   sociétés différentes le même instant portent des noms différents.
6. **AC-6** — `build_content_disposition` reste l'unique constructeur de l'en-tête ; le nom ne contient que
   `[a-z0-9.-]` (aucun `%`, `"`, `\`, espace ni non-ASCII), donc `filename` = `filename*` décodé.
7. **AC-7** — Un fichier produit sous l'ancien nom (`kesh-installation-2026-06-09.keshbackup`) reste importable : le
   contrôle d'import ne dépend que de l'extension (test existant du panneau d'import, non modifié, joué).
8. **AC-8** — Le contenu de l'archive, le manifeste, les en-têtes `x-kesh-backup-*`, l'audit
   `admin.full_export` et le comportement du verrou `backup_lock` sont **inchangés** ; aucun autre fichier de
   sauvegarde (auto, pré-mise-à-jour, pré-import) ne change de nom.
9. **AC-9** — Le manuel d'administration FR dit chaque règle visible (format, jeton, repli, heure de Zurich) ; la
   fiche en liste les marqueurs.

## Tâches

- [ ] **Tests d'abord (rouges)** : tests unitaires de `nom_de_la_sauvegarde` (AC-1 à AC-4, AC-6), dans `admin.rs` :
      cas Exemple SA ; accents ; nom de plus de 20 caractères ; coupure qui tombe sur un tiret ; vide ; blanc ;
      sans caractère latin ; instant d'hiver, instant d'été, instant à minuit de Zurich (`23:30Z` la veille) ;
      nom sans caractère hors `[a-z0-9.-]` ; passage dans `build_content_disposition` (`filename` ASCII =
      `filename*` décodé). Mettre à jour `jour_suisse_nuit_e2e.rs:1466` (AC-2) : rouge sur l'ancien code.
- [ ] `nom_de_la_sauvegarde` (fonction pure, doc `///` qui cite #1847, #929 et la décision du 2026-12-02) ; câblage
      dans `full_export` : lecture de la société (`get_company_for`) avant `backup_lock`, instant pris **une fois** à la
      fin de l'assemblage (`state.horloge.maintenant()`, au même endroit que l'ancienne date, pour que l'heure du nom
      soit celle de la fin de l'export et non de son début).
- [ ] Commentaire de `admin-backup.api.ts:5` (format neuf) ; `admin-backup.api.test.ts:40` repris au nom neuf si le
      développement le juge utile (sans autre effet).
- [ ] Remplacer, dans le commentaire du site (« Le nom porte la date du jour de Zurich… »), la phrase par la règle
      neuve ; **greper le symptôme** sur tout le dépôt (`kesh-installation`, `AAAA-MM-JJ`, `\b2026-01-01\b` de
      `jour_suisse_nuit_e2e`) et traiter tous les sites dans le même patch.
- [ ] **Manuel** (voir ci-dessous), français ; les DE/IT/EN ne citent pas le nom (aucun fichier à tenir).
- [ ] Notes de version (ci-dessous). `CHANGELOG.md` n'est pas écrit dans la story (assemblé à l'intégration).
- [ ] Mutations (voir ci-dessous). Gate ciblé en cours de boucle ; gate complet (`scripts/test-fast.sh`, E2E complet,
      `scripts/gate-ci.sh`) au dernier commit de code, base remise à zéro avant.
- [ ] **Captures** (recette visuelle, § CLAUDE.md) : aucun contrôle visible ne change (le nom ne s'affiche que dans la
      fenêtre « Enregistrer sous » du navigateur et le dossier des téléchargements) ; on joint à la place la ligne
      d'en-tête réelle, relevée par `curl -D -` sur une installation jetable (jamais sur le NAS), au Dev Agent Record.

## Tests et mutations prévues

Mutations à jouer (restaurer, puis **toucher le fichier** pour que cargo reconstruise) ; chacune doit faire rougir au moins un test nommé :

| Mutation | Test qui la tue |
|---|---|
| `heure_suisse(instant)` remplacé par `instant` en UTC | le cas minuit de Zurich, AC-2, `jour_suisse_nuit_e2e` |
| `Europe::Zurich` → `Europe::Paris` | **équivalente** après 1981 (cf. commentaire de `jour_suisse`) : ne se tue pas, et n'est pas un trou |
| `%H%M` → `%H:%M` ou `%I%M` (12 h) | cas 15 h 30 et 13 h 05, AC-1 |
| `slugify(…, "installation")` → `slugify(…, "company")` ou sans repli | cas vide, AC-4 |
| société lue hors de la requête (nom en dur) | deux sociétés différentes, AC-5 |
| `HHMM` omis (retour à la date seule) | AC-1, AC-5 |
| `build_content_disposition` contourné (en-tête construit à la main) | AC-6 |
| séparateur `-` entre date et heure supprimé | AC-1 |

## Tâche « manuel » (règles visibles à écrire)

Fichier : `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, au paragraphe de l'export
(`:741`, qui dit aujourd'hui « kesh-installation-AAAA-MM-JJ.keshbackup »). Chaque règle porte un marqueur `% R…`
libre. Marqueurs relevés **sur toutes les branches distantes** (`git for-each-ref refs/remotes`, `git grep`) : le
plus haut employé est `R1262` ; la fiche réserve **R1263 à R1267**, à **recontrôler au développement** (un autre epic a
pu en prendre depuis).

| Marqueur | Règle visible à écrire |
|---|---|
| `% R1263` | Le fichier de la sauvegarde complète se nomme `kesh-installation-<entreprise>-AAAA-MM-JJ-HHMM.keshbackup` (exemple `kesh-installation-exemple-sa-2026-12-02-1530.keshbackup`). |
| `% R1264` | `<entreprise>` : le nom de l'entreprise en minuscules, sans accents, lettres et chiffres, les autres caractères remplacés par un tiret, coupé à 20 caractères ; entreprise sans nom ou nom sans lettre latine : le mot `installation`. |
| `% R1265` | La date et l'heure sont celles de **Zurich** (celles de la fin de l'export), alors que le contenu garde ses horodatages en temps universel. |
| `% R1266` | Deux sauvegardes à des minutes différentes ou de deux entreprises portent deux noms ; **deux sauvegardes de la même minute portent le même nom** et le navigateur ajoute « (1) » (cas rare, écrit au lieu d'être codé). |
| `% R1267` | Les fichiers de l'ancien nom (`kesh-installation-AAAA-MM-JJ.keshbackup`) se réimportent comme avant : l'import ne regarde que l'extension. |

Les sauvegardes que Kesh écrit seul (`kesh-auto-…Z`, `kesh-pre-upgrade-…Z`, `kesh-pre-import-…`) gardent leur nom en
temps universel : **une phrase** le dit, pour qu'on ne les confonde pas avec le téléchargement. La validation et la
revue vérifient que chacune des cinq règles **figure** au manuel (CLAUDE.md : pas seulement l'absence de
contradiction), PDF compris, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` avant de greper. Le PDF ne se commite pas
(régénéré à la release) ; l'annexe « Ce qui a changé » de la version se tient à la release.

## Notes de version

- **Changed** — Le fichier de la sauvegarde complète porte le nom de l'entreprise, la date et l'heure :
  `kesh-installation-<entreprise>-AAAA-MM-JJ-HHMM.keshbackup`, à l'heure de Zurich. Deux installations, ou deux
  sauvegardes du même jour, ne portent plus le même nom ([#1847](https://github.com/guycorbaz/kesh/issues/1847)).
  Les sauvegardes que Kesh écrit seul gardent leur nom en temps universel ; les anciens fichiers se réimportent
  comme avant. Un script qui lirait le nom de la sauvegarde téléchargée doit en tenir compte (le contenu et les
  en-têtes `x-kesh-backup-*` ne changent pas).

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- **Même minute** : deux sauvegardes de la même entreprise dans la même minute portent le même nom (le navigateur
  ajoute « (1) »). L'archive n'est pas faussée ; dit au manuel (`R1266`).
- **Changement d'heure d'automne** : l'heure de 02 h à 03 h se vit deux fois ; deux sauvegardes à la même heure
  locale, à une heure d'écart, portent le même nom. Cas rare, qui ne fausse ni les comptes ni les données ; non codé
  (un suffixe `+0100`/`+0200` aurait alourdi le nom sans besoin).
- **Nom de l'entreprise sans lettre latine** : repli `installation`, qui rend `installation-installation` ; sûr,
  laid, non traité.
- **Tiret en tête** : `slugify` ne retire pas un tiret initial (« (SA) Exemple » → `-sa-exemple`, d'où `--sa-exemple`
  dans le nom). Le corriger toucherait aussi les cinq autres exports qui se servent de `slugify` : hors périmètre ;
  à l'issue si Guy le veut.
- **Coupure à 20 caractères** : deux entreprises qui ne diffèrent qu'après le vingtième caractère partagent le même
  jeton ; l'heure et le contenu les distinguent seuls. Même plafond que les exports de rapports ; non élargi.
- **Renommage de l'entreprise** : le nom change au prochain export ; sans effet sur l'import.

## Questions au Project Lead

- **Q1 — Quelle entreprise nomme le fichier quand l'installation en porte plusieurs ?** Le code ne définit pas
  une « société de l'installation » : `companies` peut porter plusieurs lignes, et tous les exports de société lisent
  celle de l'utilisateur connecté (`company_id` du jeton). **Recommandation : la société de l'administrateur qui
  exporte** (`get_company_for`), comme le journal d'audit et l'export global ; elle est la seule que le code connaisse
  sans en choisir une arbitrairement, et pour les deux installations de Guy (une société chacune) elle donne le bon
  nom. Alternative écartée : la première de `companies::list` (arbitraire, ordre de l'id) ou une concaténation (nom
  trop long).
- **Q2 — Aligner les autres exports de société ?** `kesh-export-<société>-<date>.zip` et
  `kesh-journal-audit-<société>-<date>.csv` portent la date sans l'heure. **Recommandation : non**, hors de la
  décision et sans collision constatée ; si Guy veut l'heure partout, c'est une story à part.
- **Q3 — Le nom est-il bien hors du contrat de l'API ?** Lecture ci-dessus : oui, donc `c`, sans ⚠️, mais avec une
  ligne aux notes de version. **Recommandation : retenir cette lecture** ; si Guy préfère traiter tout changement
  visible de `Content-Disposition` comme une rupture, la release passerait en `b` sans migration.

## Dev Notes

- **Fichiers touchés (modules : 1, `kesh-api`, plus le frontend en commentaire et le manuel)** :
  `crates/kesh-api/src/routes/admin.rs`, `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs`,
  `frontend/src/lib/features/admin-backup/admin-backup.api.ts` (commentaire), optionnellement `…api.test.ts`,
  `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`. Pas de découpage préventif (≤ 5 modules).
- **État actuel de `full_export`** (lu en entier) : `ensure_not_pat`, `ensure_backup_dir`, garde `backup_lock`
  pris **avant** la lecture de la base et déplacé dans `remplir`, `build_keshbackup`, audit best-effort
  (`emit_full_export_audit`), nom, `build_content_disposition`, corps (`corps_de_l_archive`), en-têtes
  `x-kesh-backup-*`. **À préserver** : l'ordre (garde avant la lecture), l'audit best-effort, l'avertissement du
  plafond d'import ; l'instant du nom se prend **après** l'audit, au même endroit que l'ancienne date.
- **Règle de l'horloge** : jamais `Utc::now()` dans la route (`jour_suisse_nuit_e2e` fige l'instant par
  `KESH_TEST_INSTANT` ; l'horloge de test n'est lue que par `horloge_de_test`, jamais par `main.rs`).
- **Import** : `AdminRestorePanel.svelte:152` ; aucun code à toucher.
- **Frontend** : `parseContentDispositionFilename` préfère `filename*` ; rien à changer.
- **Aucune requête SQL neuve** hors `companies::find_by_id`, déjà dans `get_company_for`.
- **Gate** : base remise à zéro avant le gate complet ; E2E complet au dernier commit de code ;
  `KESH_COOKIE_SECURE=false` (docs/testing.md).
- **Revue** (Review Iteration Rule) : le prompt de chaque passe nomme le manuel (`docs/manual/`, PDF compris, aplati
  avant de greper) et exige la liste des axes exercés / non exercés.

## Change Log

- 2026-12-12 — Fiche rédigée (`bmad-create-story`), statut `drafted`. Validation à lancer (Sonnet puis Opus,
  contexte frais). Inventaire des sites : 13, dont 4 changent. Trois questions au Project Lead (Q1 à Q3), avec
  recommandation ; aucune ne bloque : la réponse par défaut (recommandations) s'applique si Guy ne tranche pas avant
  le développement.
