# Epic 84 — Les décomptes TVA déposés

*Kickoff du 2026-12-07.* Ex-TVA-4 de la conception de la TVA opposable. Branche `epic/tva-4-depots`, partie de la tête
de `epic/tva-3-xml` (`e01e7419b` : Epic 81 et quatre stories de l'Epic 83 fusionnées) ; la tête de
`epic/82-saisie-recodage` (`828a010ad`, `ready-for-release`, qui contient l'Epic 81, la partie « gels » de l'Epic 88
et `main` v0.25.1) y est fusionnée au kickoff (C-0-1). La suite de l'Epic 83 (83-2b à 83-6) se reprend à la fin de
l'Epic 83, puis avant les gates de fin d'epic. L'epic n'entre dans `main` que terminé.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0, § 4 (corrections), § 5 (types de
dépôt du XML), **§ 6.1 et § 6.2** (dépôt, gel, réouverture, pièces), § 7.2 (le plus strict l'emporte), § 9.1 et
§ 9.2, § 11 (risque 5), § 12 section *TVA-4* — et ses notes de droit (art. 70 et 72 LTVA, art. 129 OTVA). Les fiches
recopient ce qu'elles en retiennent : elles font foi pour le développement.

**Type de release** : `b` — **une migration** (DDL seul, non breaking, `kesh_version_min_required` inchangé) et
⚠️ **un changement de contrat de l'API** : une écriture comptée dans un décompte déposé refuse le `PUT` et le
`DELETE` (`409 VAT_RETURN_FROZEN`) ; une ligne codée datée d'une période déposée est refusée à la création, à la
modification et au recodage (`409 VAT_PERIOD_FILED`) ; un taux qui couvre une ligne comptée ne se modifie plus
(`409 VAT_RATE_FROZEN`). Routes neuves `/api/v1/vat-returns…`. L'epic sort après les Epics 81, 82, 83 et la partie
« gels » de l'Epic 88, ou avec eux.

## Principes retenus de la conception

1. **Un décompte déposé ne se réécrit jamais.** Le dépôt fige un instantané par valeur (chiffres et lignes comptées).
   Une correction crée une version nouvelle de la période entière ; l'ancienne passe `superseded` et reste lisible
   avec son XML et ses pièces. « La dernière version déposée fait foi. »
2. **Le dépôt gèle ce qu'il compte** : les écritures comptées, **quelle que soit leur date** (`409 VAT_RETURN_FROZEN`),
   et les lignes codées datées de la période (`409 VAT_PERIOD_FILED`). Une contre-passation datée d'une période
   ouverte reste permise ; les attributs hors TVA restent modifiables par le geste « attributs de ligne ». Une
   erreur se corrige donc par une écriture correctrice datée d'une période ouverte, qui entre dans le décompte de
   cette période, par le décompte rectificatif de sa période (réouverture), ou par la concordance annuelle (C-0-7).
3. **Un seul moteur de gels** : le décompte déposé est le cinquième gel de `edit_permission` (Epic 88, 88-2 ;
   variante `Gel::VatReturnFiled` inerte jusqu'ici), « le plus strict l'emporte », sans seconde table de décision.
4. **La réouverture** (Administrateur, motif, audit) dégèle la période et seulement elle ; le dépôt suivant la refige.
5. **Kesh propose, l'utilisateur confirme** : avancer le verrou de période à la fin de la période déposée (proposé,
   jamais imposé : le gel tient sans lui) ; la référence RF et le montant lus dans le PDF du portail (proposés).
6. **Générique** : méthode effective servie, TDFN et taux forfaitaires branchés par l'Epic 86 sans migration (valeurs
   déclarées dès la migration) ; toutes les périodicités ; convenu et reçu.
7. **Conservation** : aucun dépôt ni aucune pièce ne se supprime (art. 70 al. 2-3 LTVA).

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Migration** (84-1, une seule) : `crates/kesh-db/migrations/20261211000001_vat_returns.sql`.

- **`vat_returns`** — un dépôt ou un brouillon de dépôt : `id`, `company_id`, `year` (année de TVA), `period`
  (numéro de la période dans l'année selon la périodicité, comme `…/vat-periods/:year/:period` ; `0` pour la
  concordance annuelle), `period_start`, `period_end` ; `kind` (`initial`, `correction`, `annual`) ; `revision`
  (numéro de version du décompte de la période : 1, puis +1 par rectificatif) ; `status` (`draft`, `filed`,
  `reopened`, `superseded`) ; instantané des réglages `method`, `periodicity`, `consideration` (mêmes listes que
  `vat_years`) ; `figures` (JSON, par chiffre) ; `rounding_5ct` ; `xml_sha256` ; `rf_reference` ; `amount_due`
  (signé : dû à l'AFC positif, remboursement négatif) ; `filed_at`, `filed_by` ; `supersedes_id` ;
  `settlement_entry_id` (déclaré, écrit par la story « Comptabiliser et payer », hors de cet epic) ; `reopened_at`,
  `reopened_by`, `reopen_reason` ; `version` (verrou optimiste, convention de Kesh — **à ne pas confondre** avec
  `revision`) ; `created_at`, `created_by`, `updated_at`.
- **`vat_return_lines`** — instantané **par valeur** de chaque ligne comptée : `vat_return_id`, `company_id`,
  `journal_entry_id`, `journal_entry_line_id`, `entry_date`, `account_id`, `account_number`, `vat_code_id`,
  `vat_code`, `vat_role`, `amount`, `base_amount`, `form_box` (chiffre), `rate`. Pas de clé étrangère vers les lignes
  d'écriture : une ligne réécrite après une réouverture n'emporte pas l'instantané d'une version passée.
- **`vat_return_documents`** — pièces d'un dépôt : `vat_return_id`, `company_id`, `kind` (`xml_sent`, `portal_pdf`,
  `other`), `storage_path` (dans le dossier des documents), `original_filename`, `mime_type`, `size_bytes`,
  `sha256`, `uploaded_at`, `uploaded_by`. Aucune suppression.

**Refus** (409, codes stables) : `VAT_RETURN_FROZEN` (écriture comptée par un décompte déposé), `VAT_PERIOD_FILED`
(ligne codée datée d'une période déposée et non rouverte), `VAT_RATE_FROZEN` (taux couvrant une ligne comptée),
`VAT_RETURN_ALREADY_FILED`, `VAT_RETURN_NOT_REOPENABLE`, `VAT_RETURN_STALE` (brouillon dont les chiffres ne sont plus
ceux du grand livre — voir 84-3a ; refus ou avertissement selon la fiche), `VAT_RETURN_IMMUTABLE` (suppression d'un
dépôt ou d'une pièce). L'alignement des noms de l'Epic 88 (`Gel::VatReturnFiled`, cause `VAT_RETURN_FILED`) sur ces
codes se décide dans 84-2 (C-2-11 de l'Epic 88).

**Routes** (préfixe `/api/v1/vat-returns`) : `GET /` (liste, filtre `year`), `POST /` (brouillon depuis
`{year, period, kind}`), `GET /{id}`, `GET /{id}/lines`, `GET /{id}/xml` (XML de l'instantané, `typeOfSubmission`
selon `kind`), `POST /{id}/file` (« J'ai déposé ce décompte »), `DELETE /{id}` (brouillon seulement),
`POST /{id}/reopen` (Administrateur, motif), `POST /{id}/corrections` (brouillon rectificatif de la période),
`GET|POST /{id}/documents`, `GET /{id}/documents/{docId}`, `PUT /{id}/payment` (référence RF et montant confirmés).
Les fiches précisent formes, rôles et refus.

**Audit** : `vat_return.created`, `vat_return.draft_deleted`, `vat_return.filed`, `vat_return.reopened`,
`vat_return.document_added`, `vat_return.payment_set`.

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 84-1 — Décomptes déposés : schéma et persistance | migration des trois tables (toutes les valeurs) ; entités et dépôt `kesh-db` (créer un brouillon avec son instantané, déposer, lire, lister ; transitions de statut gardées) ; inventaire du `.keshbackup`, triage P7, squash, audit des migrations, `sha384` ; aucune route | — | **oui** | Epic 83 (83-1 : calcul du formulaire) |
| 84-2 — Le gel des décomptes déposés | `GelFacts.vat_returns_filed` alimenté ; variante(s) alignées ; refus `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` sur **tous** les chemins d'écriture (création, `PUT`, `DELETE`, `PATCH …/line-attributes`, recodage, assistant, rapprochement, imports qui écrivent des lignes codées — inventaire des sites non résolus) ; `VAT_RATE_FROZEN` ; cause montrée par `editPermission` ; réouverture prise en compte | — | non | 84-1, Epic 88 (88-2), Epic 82 |
| 84-3a — Le dépôt, côté serveur | routes `…/vat-returns` (brouillon, détail, lignes, XML de l'instantané, « J'ai déposé », suppression d'un brouillon) ; brouillon périmé signalé ; proposition du verrou de période ; audit ; RBAC ; `docs/api-external.md` | — | non | 84-1, 84-2, 83-5b (XML) |
| 84-3b — Le dépôt, l'écran | depuis l'écran du décompte (83-2b) : préparer le dépôt, télécharger le XML de l'instantané, « J'ai déposé ce décompte » (confirmation), proposition d'avancer le verrou ; liste des décomptes de l'année et statut de chaque période ; décompte déposé en lecture seule ; cause « décompte déposé » au formulaire d'écriture ; manuel ; captures ; E2E | — | non | 84-3a, 83-2b |
| 84-4a — Le décompte rectificatif, côté serveur | réouverture (Administrateur, motif, audit) ; dégel de la période ; brouillon rectificatif de la période entière (`kind = correction`, `revision` + 1, `supersedes_id`), `typeOfSubmission = 2` ; au dépôt, l'ancienne version `superseded` ; historique ; delta par chiffre calculé et exposé (comptabilisé plus tard) | — | non | 84-3a |
| 84-4b — Le décompte rectificatif, l'écran | rouvrir (dialogue, motif), historique des versions (lecture d'une version passée, son XML), préparer et déposer le rectificatif, delta affiché ; manuel ; captures ; E2E | — | non | 84-4a, 84-3b |
| 84-5 — La concordance annuelle | dernière version déposée de chaque période contre le grand livre de l'année, chiffre par chiffre ; date limite (période qui contient le 180e jour après la fin de l'exercice, finalisation au 240e) signalée ; delta seul en `typeOfSubmission = 3` (le refus `VAT_XML_SUBMISSION_TYPE_NOT_SERVED` de 83-5b levé) ; avertissement « une concordance ne se corrige plus » ; serveur et écran (découpage à la fiche si plus de cinq modules) | — | non | 84-4a, 84-4b |
| 84-6a — Les pièces du dépôt, côté serveur | dépôt d'une pièce (XML envoyé, PDF du portail, autre) dans le dossier des documents, `sha256`, aucune suppression ; pièces emportées par le `.keshbackup` et restaurées ; audit | réf. #1609 (modèle des pièces) | non | 84-1, 84-3a |
| 84-6b — Les pièces du dépôt, l'écran | ajout et liste des pièces d'un décompte, téléchargement ; manuel ; captures ; E2E | — | non | 84-6a, 84-3b, 84-4b, 84-5 (panneau monté aussi sur la concordance) |
| 84-7 — Solde | dette des stories de l'epic (plafond ci-dessous) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | — | non | toutes |

**Hors de l'epic** (conception § 12, TVA-4.3) : **comptabiliser et payer** (#397) — l'écriture de décompte proposée
et le paiement proposé par la référence RF au rapprochement, avec la saisie de la référence RF et du montant confirmés et leur proposition par la lecture du PDF du portail (C-0-11). La colonne `settlement_entry_id` est déclarée par 84-1 ;
la story suit dans un epic à part, dans la même release ou la suivante (proposition au mainteneur, C-0-3). Les pièces
s'affichent donc à l'écran du décompte, et deviendront aussi les justificatifs de l'écriture de décompte quand elle
existera.

**Ordre de développement** : 84-1, 84-2, puis 84-3a dès que 83-5b (route XML) est dans `epic/tva-3-xml` (84-6a dépend de
84-3a et ne peut pas passer avant ; arbitrage A10 de l'harmonisation), 84-3b (après 83-2b), 84-4a, 84-4b, 84-5, 84-6a, 84-6b, 84-7. Les fiches se valident en parallèle ; le
développement va l'un après l'autre (un seul travail lourd sur la station, partagé avec l'Epic 83). Dix stories,
solde compris ; aucune fiche ne se découpe davantage sans accord de l'orchestrateur.

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant l'epic).
Le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff : pas d'accès à GitHub pour ce travail. Demandée au mainteneur dans le message de
début ; si elle arrive, 84-7 en prend une ou deux parmi les P3 et P4 du journal des écritures (gardes de
modification), de la sauvegarde (`.keshbackup`) et des écrans de TVA.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md` | 84-1 | tout epic à migration (81, 88 ; 86, 87 à venir) ; compteurs recomptés après fusion |
| `crates/kesh-db/src/repositories/journal_entries.rs` (`modification_guard`, faits des gels) | 84-2 | 81, 82, 88 ; 51 |
| `crates/kesh-core/src/accounting/freezes.rs` (`Gel`, `edit_permission`) | 84-2 | 88 |
| `crates/kesh-db/src/repositories/vat_rates.rs`, routes des taux | 84-2 (taux figés) | 81, 82 |
| `PATCH …/line-attributes`, recodage, assistant TVA (`routes/journal_entries.rs`, `vat_recoding.rs`) | 84-2 | 82 |
| `crates/kesh-api/src/services/formulaire_tva.rs`, routes `…/vat-periods/…`, XML (83-5b) | 84-3a, 84-4a, 84-5 | 83 |
| `crates/kesh-api/src/routes/admin_backup*`, `post_restore.rs`, dossier des documents | 84-1, 84-6a | 81, 88 ; 41, #1609 |
| `crates/kesh-api/src/lib.rs` (registres de routes), `audit_route_registry.rs`, `audit_labels.rs` | 84-3a, 84-4a, 84-5, 84-6a | 82, 83 |
| `frontend/src/lib/features/vat…/`, écran du décompte (83-2b), formulaire d'écriture (cause de gel) | 84-3b, 84-4b, 84-5, 84-6b | 83, 82, 88 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | 81, 82, 83, 88 : un bloc par story, compteur recompté |
| `docs/manual/fr/…` (chapitre TVA, administration), `docs/api-external.md` | toutes | 81, 82, 83, 88 ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*Assemblées par la Story 84-7 (AC-19) depuis les « Notes de version » des dix fiches (84-1 à 84-7), dédoublonnées ;
le `CHANGELOG.md` s'écrit à la release, depuis ce texte.*

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup` **et** dossier des documents). La release
  porte une migration, `20261211000001_vat_returns` : trois tables neuves (décomptes de TVA, lignes comptées, pièces),
  DDL seul, non breaking, `kesh_version_min_required` inchangé ; comme toute migration, la version précédente refuse
  de démarrer sur une base qui la porte. Retour : la sauvegarde, ou le SQL en tête de la migration.
- ⚠️ **Import d'une sauvegarde antérieure à la migration** : la restauration complète **vide** les trois tables et
  recrée l'installation sans décompte déposé ni pièce — le seul chemin, hors du dépôt, qui fasse disparaître des
  décomptes déposés. Sur une installation qui a déjà déposé des décomptes, n'importer qu'une sauvegarde postérieure à
  leur dépôt, et garder le dossier des documents. Une version antérieure refuse une sauvegarde qui porte ces tables
  (`INVALID_BACKUP_STRUCTURE`) ; phrase à porter au manuel d'administration (*Compatibilité*) avec le numéro de la
  release.
- ⚠️ **Changement de contrat de l'API** : une écriture comptée dans un décompte de TVA déposé refuse le `PUT` qui
  change ses montants ou ses codes TVA, et la suppression (`409 VAT_RETURN_FROZEN`) ; une ligne codée datée d'une
  période déposée et non rouverte est refusée à la création, à la modification, au recodage et à la suppression
  (`409 VAT_PERIOD_FILED`, dans les lots en `failed[]`) ; un taux qui couvre une ligne comptée ne change plus de
  validité et ne se désactive plus (`409 VAT_RATE_FROZEN`). Journal, libellé et comptes analytiques restent
  modifiables ; une écriture sans code TVA reste permise, une contre-passation datée d'une période ouverte aussi. Le
  refus `409 VAT_YEAR_FILED` (Epic 81) devient atteignable dès qu'un décompte est déposé.
- ⚠️ **Le type 3 du XML est servi**, depuis une concordance annuelle (fin de la limite de l'Epic 83) ; la route XML du
  grand livre garde son refus du type 3 et renvoie à la concordance.

### Ajouté

- **Déposer un décompte de TVA**, à l'écran (*Mensuel* → *Décompte TVA*) et par l'API (`/api/v1/vat-returns`) : le
  statut de chaque période de l'année (non déposée, brouillon, déposée, rouverte) ; *Préparer le dépôt* fige les
  chiffres d'une période terminée dans un brouillon, dont le fichier XML eCH-0217, toujours le même, se télécharge
  pour le portail de l'AFC ; *J'ai déposé ce décompte* l'enregistre après une confirmation qui dit ce que le dépôt
  gèle, signale un brouillon devenu différent des livres (accusé explicite) et propose d'avancer le verrou de période,
  sans l'imposer. Un décompte déposé se lit tel qu'il a été déposé et ne se supprime jamais (`409
  VAT_RETURN_IMMUTABLE`, art. 70 LTVA). Lecture : tous rôles ; dépôt : Comptable et Administrateur, clés `read-write`.
  Actions d'audit `vat_return.created`, `.filed`, `.draft_deleted`.
- **Corriger un décompte déposé** : l'Administrateur rouvre la dernière version déposée, avec un motif inscrit au
  journal d'audit (`vat_return.reopened`) ; la période et les écritures que cette version comptait sont dégelées, et
  elles seules ; Kesh dit ce qui reste à faire (verrou de période, exercice clôturé, concordance déjà déposée,
  prescription probable ou absolue). Le **décompte rectificatif** de la période entière se prépare, montre l'écart
  chiffre par chiffre avec la version déposée, se télécharge en XML (`typeOfSubmission = 2`) et se dépose ; l'ancienne
  version passe « Remplacée » et reste lisible avec son XML et ses pièces. L'**historique** d'une période liste chaque
  version et celle qui fait foi. La fiche d'une écriture gelée mène au décompte et dit comment la corriger.
- La **concordance annuelle** : Kesh compare, chiffre par chiffre, la dernière version déposée de chaque période au
  grand livre de l'année, liste les écarts par chiffre, par période et par ligne, signale le délai de l'art. 72 LTVA
  (période du 180e jour après la fin de l'exercice, finalisation au 240e) et prépare le **seul delta** en XML
  `typeOfSubmission = 3`. Une erreur se corrige à sa date dans sa période rouverte, et la concordance la déclare. Son
  dépôt est **irréversible** (accusé `acknowledgeIrreversible`) ; une période encore rouverte à son dépôt est regelée
  par lui ; rouvrir ensuite une période reste permis, avec un avertissement (le rectificatif pourrait redéclarer ce
  que la concordance a déjà déclaré, montant affiché).
- Les **pièces d'un décompte déposé** : le XML envoyé, le PDF rendu par le portail et toute autre pièce se joignent au
  décompte (et à la concordance), se listent et se téléchargent ; leur type est contrôlé par leur contenu ; un XML
  envoyé qui n'est pas celui du dépôt est signalé ; un fichier déjà joint ne se joint pas deux fois ; elles ne se
  suppriment pas (conservation légale) et la sauvegarde complète les emporte et les vérifie. Audit
  `vat_return.document_added`.
- Export de souveraineté : trois fichiers neufs, `vat_returns.csv`, `vat_return_lines.csv`, `vat_return_documents.csv`.
- **API** (ajouts) : routes `…/reopen`, `…/corrections`, `…/documents`, `…/annual-reconciliation`, filtre `period` de
  la liste, champ `delta` du détail d'un rectificatif ; codes `VAT_RETURN_NOT_REOPENABLE`, `VAT_RETURN_NOT_CORRECTABLE`,
  `VAT_ANNUAL_RECONCILIATION_NOT_READY`, `VAT_ANNUAL_IRREVERSIBLE` et ceux des pièces ; notices
  `ANNUAL_RECONCILIATION_FILED` (avec `declaredDelta`), `PERIOD_REOPENED` et `CORRECTION_DRAFT_ORPHANED` ;
  `basisChanged` et `blocking` de `VAT_RETURN_STALE` ; `details.annualReturnId` de `VAT_RETURN_NOT_CORRECTABLE` quand la
  concordance a regelé la version remplacée.

- Au dépôt de la concordance annuelle, Kesh signale les brouillons rectificatifs devenus sans objet (période regelée
  par la concordance) et dit de les supprimer ; leur dépôt est refusé avec un message qui nomme la concordance.
- Le dépôt d'un décompte et une écriture saisie au même instant aboutissent tous deux : celle des deux opérations qui
  perd l'interblocage est rejouée, jamais une erreur serveur.

### Modifié

- Le formulaire d'une écriture comptée dans un décompte déposé grise ses montants et ses codes TVA, et dit pourquoi.
- ⚠️ **Changement de contrat de l'API** : sous verrou de période, le code TVA d'une ligne est figé, comme le formulaire le montrait déjà. Un Administrateur reçoit désormais `400 PERIOD_LOCKED` (et, dans les lots de recodage et d'appariement, un élément `failed[]` à `PERIOD_LOCKED`) là où l'accusé d'un changement de code TVA sous verrou donnait 200 ; `acknowledgeClosedPeriods` reste accepté, sans effet pour ce geste. Les autres attributs de ligne restent modifiables avec l'accusé.

### Sécurité

- Rouvrir un décompte déposé est réservé à l'Administrateur, avec un motif inscrit au journal d'audit, et fermé aux
  clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`) ; déposer, préparer un rectificatif ou une concordance et joindre une
  pièce : Comptable et Administrateur, clés `read-write` du même rang ; lectures : tous les rôles.
- Un décompte déposé et ses pièces ne se suppriment jamais (art. 70 LTVA) ; le type d'une pièce se juge à ses octets,
  jamais à son nom ; chaque geste qui écrit s'inscrit au journal d'audit, au nom de la clé d'API le cas échéant.

### Limites

- Une année en méthode des taux de la dette fiscale nette ou des taux forfaitaires ne se dépose pas encore (Epic 86) ;
  le décompte d'une période en cours non plus.
- Une réouverture ne s'annule pas sans déposer de rectificatif (ou la concordance de l'année) ; les prescriptions (5
  et 10 ans) sont signalées, non contrôlées ; les avertissements ne s'affichent qu'au geste qui les rend.
- Une concordance ne se corrige plus et ne se dépose qu'une fois par année ; une période déposée hors de Kesh l'empêche ;
  un delta nul ne se dépose pas ; l'import du type 3 au portail n'est confirmé par aucune page de l'AFC (le tableau
  des différences, imprimé, sert alors de modèle à une saisie manuelle).
- La comptabilisation et le paiement du décompte, du rectificatif et de la différence annuelle (motif « J<année> »)
  suivent avec « Comptabiliser et payer » (#397).

## Décisions du mainteneur

- Conception (2026-12-03) et décisions transmises au kickoff : un décompte déposé gèle ses écritures ; la correction
  passe par une écriture correctrice dans le décompte suivant ou par la concordance annuelle ; un rectificatif de
  période dégèle puis regèle, avec l'historique ; chaque dépôt est conservé avec ses PDF du portail (quittance et
  bulletin de versement), sur le modèle des pièces de l'Epic 41 ; conception générique ; le gel de comptes est
  l'Epic 88, articulé par « le plus strict l'emporte » ; signaler, jamais bloquer, sauf certitude.

## Choix du kickoff (orchestrateur)

Reportés au registre `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` : C-0-1 (fusion de l'Epic 82
au kickoff), C-0-2 (une seule migration pour les trois tables), C-0-3 (comptabiliser et payer hors de l'epic),
C-0-4 (`revision` et `version`), C-0-5 (pièces : table propre, l'Epic 41 n'étant pas livré), C-0-6 (dix stories).
