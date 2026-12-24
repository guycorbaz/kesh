# Story tva1-3 : Réglages TVA par année

Status: done

<!-- Fiche écrite le 2026-12-03 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-tva-1-codes.md`). **Branche** : `story/tva1-3-reglages-tva-par-annee`, partie
de `epic/tva-1-codes` **après la fusion de tva1-1a dans la branche de l'epic**. **Issue** : aucune. **Migration** :
oui, DDL seul, non breaking. **Dépend de** : tva1-1a (énumération `VatMethod`, ordre des migrations, liste des
absences admises de l'import). Ne dépend **pas** de tva1-1b (seuls la page *Paramètres* et les catalogues sont
communs : union à la fusion). **Bloque** : tva1-4 (elle lit le réglage en vigueur à la date d'une ligne).

**Splitting préventif** (§ *Règle de splitting préventif* de `CLAUDE.md`) : le décompte ne compte que les crates Rust
et les paquets npm (les manuels et `docs/` ne sont pas des modules). La story touche **cinq** modules — `kesh-core`,
`kesh-db`, `kesh-api`, `kesh-i18n` (catalogues), `frontend` — soit le seuil, non au-delà : **elle n'est pas découpée**
(décision de l'orchestrateur, validation P1). Les AC sont groupés par couche (schéma, domaine, lecture, API,
sauvegarde, écran) pour une revue file par file.

## Story

En tant qu'**administrateur d'une société assujettie à la TVA**,
je veux **dater mon assujettissement au jour et régler, pour chaque année civile, la méthode, la périodicité, le
mode de décompte (convenu ou reçu) et mes conventions de saisie**, Kesh refusant l'impossible et m'avertissant du
discutable,
afin que **chaque ligne d'écriture puisse être jugée selon le réglage de sa date** (tva1-4, puis le formulaire de
TVA-3) et que mes changements de méthode laissent une trace à l'audit, avec leur motif.

## Contexte

**Principe 3** (conception § 0, principe 4) : *le réglage de l'année gouverne* — méthode, périodicité, convenu ou
reçu, assujettissement et convention de prix se lisent à la date de chaque ligne. **Principe 4** (§ 0, principe 5) :
*Kesh refuse l'impossible, avertit sur le discutable, et écrit l'avertissement à l'audit* ; l'AFC peut accorder des
exceptions que Kesh ne connaît pas. **Principe 5** (§ 0, principe 7) : toutes les valeurs d'énumération (`method`,
`periodicity`, `consideration`) sont déclarées dès cette migration — aucun epic ultérieur n'aura à élargir une
contrainte `CHECK`, ce qui serait une migration breaking à la lettre de P3.

**Le droit, relu à l'article** (`droit-tva.md`, note de droit hors dépôt) :

- la **période fiscale est l'année civile** (art. 34 al. 2 LTVA ; l'al. 3, exercice commercial, n'est pas en vigueur,
  § 3.1) : les réglages se datent par année civile, **indépendamment** des exercices comptables de Kesh
  (`fiscal_years`, `crates/kesh-db/migrations/20260404000001_initial_schema.sql:39-53`), qui peuvent être décalés ;
- l'**assujettissement se date au jour** (art. 14 et 66 LTVA, § 5) ; plusieurs inscriptions successives sont
  possibles (cessation puis reprise) ;
- tout changement de méthode, de périodicité ou de mode prend effet au **1er janvier** (art. 37 al. 4 LTVA, art. 35a
  LTVA, art. 39 al. 3 LTVA ; eCH-0217 TVA-0002, § 4.1) : c'est **structurel** ici, le réglage étant par année ;
- périodicités admises (art. 35 al. 1 LTVA ; eCH-0217 TVA-0003, § 3.2 et § 9.3) : effective en mensuel,
  trimestriel ou annuel ; TDFN en semestriel ou annuel.

**Ce que cette story ne fait pas** : aucune ligne d'écriture n'est encore jugée (tva1-4 lira la fonction de l'AC-9) ;
aucun seuil de chiffre d'affaires n'est calculé (il faut les lignes codées de tva1-4 et le formulaire de TVA-3 : ces
avertissements sont émis « à vérifier », AC-7) ; aucune écriture de transition n'est proposée (§ 2.3 de la
conception : TVA-6.5 et TVA-7.3) ; aucun dépôt n'existe (TVA-4 : le refus « année déposée » a un point d'accroche,
AC-8) ; aucun taux net d'activité (TVA-6.1) ; `prices_include_vat` est enregistré mais ne gouverne encore aucun
document (TVA-5, TVA-8.3).

## Acceptance Criteria

### Schéma

**AC-1 — Migration DDL seule.** Un fichier `crates/kesh-db/migrations/20261203000003_vat_settings.sql` (horodatage
**postérieur** à celui de tva1-1a, `20261203000001_vat_codes.sql` ; `…000002` est laissé libre pour une éventuelle
seconde migration de tva1-1 ; tva1-4 prendra un horodatage supérieur à `…000003` — choix C-3-1) crée deux tables par
`CREATE TABLE <nom> (` **sans** `IF NOT EXISTS` — la forme de toutes les migrations du dépôt et de tva1-1a, et la seule
que reconnaît la garde `absences_admises_epic_37_sont_gardees` (`crates/kesh-db/src/backup.rs:1168`, qui cherche
`CREATE TABLE <TABLE>` dans le SQL normalisé : un `IF NOT EXISTS` intercalé la ferait rougir ; C-3-20). Il ne contient **aucun** `INSERT`, `UPDATE`, `REPLACE` ni `DELETE`, ne relève pas
`kesh_version_min_required` et n'impose aucun bump Cargo (P1, P2, P2-bis). Son en-tête porte le SQL qui la défait
(`DROP TABLE vat_years; DROP TABLE vat_registrations;` puis la ligne de `_sqlx_migrations`), comme les migrations des
Epics 38 et 40 et celle de tva1-1a.

**AC-2 — Table `vat_registrations`.** Colonnes et contraintes, au minimum :

| Colonne | Type | Contrainte |
|---|---|---|
| `id` | `BIGINT AUTO_INCREMENT` | clé primaire |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `registered_from` | `DATE NOT NULL` | premier jour assujetti |
| `registered_to` | `DATE NULL` | **dernier jour assujetti, inclus** (radiation) ; `NULL` = en cours ; `CHECK (registered_to IS NULL OR registered_to >= registered_from)` |
| `vat_number` | `VARCHAR(12) NOT NULL` | forme normalisée `CHE` + 9 chiffres, `CHECK (BINARY vat_number REGEXP '^CHE[0-9]{9}$')` (forme de `companies.ide_number`, `20260404000001_initial_schema.sql:8,21`, durcie par `BINARY` comme `exchange_rates.currency`, `20261114000002_exchange_rates.sql:138` (et `_kesh_fetched_exchange_rates.currency`, `:87`) : la collation `utf8mb4_unicode_ci` rend sinon le `REGEXP` insensible à la casse et admettrait `che109322551`) ; le suffixe `TVA` / `MWST` / `IVA` / `VAT` est d'affichage (C-3-2) |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste |
| `created_at`, `updated_at` | `DATETIME(3)` | patron `vat_rates` |

Index `(company_id, registered_from)`. Le **non-chevauchement** de deux inscriptions d'une même société n'est pas une
contrainte de base (MariaDB n'a pas de contrainte d'exclusion) : il est contrôlé sous le verrou de société
(`bank_accounts::acquire_company_sentinel_lock`, patron `routes/vat.rs:319` et `has_overlap_in_category`).

**AC-3 — Table `vat_years`.** Colonnes et contraintes, au minimum :

| Colonne | Type | Contrainte |
|---|---|---|
| `id` | `BIGINT AUTO_INCREMENT` | clé primaire |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` ; `UNIQUE (company_id, year)` |
| `year` | `SMALLINT NOT NULL` | année civile ; `CHECK (year BETWEEN 1000 AND 9999)` (`kesh_core::dates::ANNEE_MIN`/`ANNEE_MAX`, `crates/kesh-core/src/dates.rs:13,16`) |
| `method` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY method IN (BINARY 'effective', BINARY 'net_tax_rate', BINARY 'flat_rate'))` — les trois valeurs, liste close, même écriture et mêmes jetons que `vat_code_equivalences.method` de tva1-1a et que `chk_accounts_type` |
| `periodicity` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY periodicity IN (BINARY 'monthly', BINARY 'quarterly', BINARY 'half_yearly', BINARY 'yearly'))` — les quatre valeurs |
| `consideration` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY consideration IN (BINARY 'agreed', BINARY 'received'))` — les deux valeurs (`formOfReporting` 1 et 2 d'eCH-0217) |
| `received_authorized_on` | `DATE NULL` | date de l'autorisation de l'AFC (art. 39 al. 2 LTVA) |
| `afc_reference` | `VARCHAR(64) NULL` | `CHECK (afc_reference IS NULL OR CHAR_LENGTH(TRIM(afc_reference)) > 0)` |
| `prices_include_vat` | `BOOLEAN NOT NULL DEFAULT FALSE` | convention de saisie, **non légale** (`droit-tva.md` § 1.2) |
| `round_payable_to_5ct` | `BOOLEAN NOT NULL DEFAULT FALSE` | arrondi facultatif de 500/510 (eCH-0217 TVA-0006) |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste |
| `created_at`, `updated_at` | `DATETIME(3)` | patron `vat_rates` |

**Seules les listes d'énumération sont en `CHECK`** ; les règles croisées (périodicité selon la méthode, champs
d'autorisation réservés au reçu, taux forfaitaire réservé aux associations) vivent dans `kesh-core` et l'API, parce
qu'un point de droit encore à confirmer (périodicité du taux forfaitaire) ne doit pas se figer dans une contrainte
dont l'assouplissement serait une migration breaking (C-3-3). **Aucune clé étrangère vers `fiscal_years`** : l'année
de TVA est civile.

Un test SQL direct (`#[sqlx::test]` sur le squash) établit, pour chaque contrainte des AC-2 et AC-3, qu'une ligne
qui la viole est refusée : `registered_to` avant `registered_from`, numéro `CHE12345678` (8 chiffres),
`CHE-123.456.789` (non normalisé) et `che109322551` (minuscules : `BINARY`), année 999 et 10000, méthode, périodicité et mode inconnus (`'Effective'` compris :
`BINARY`), `afc_reference` blanche, doublon `(company_id, year)` refusé et admis dans une autre société.

### Domaine (`kesh-core`)

**AC-4 — Types et constantes.** Un module `crates/kesh-core/src/accounting/vat_settings.rs` déclare
`VatPeriodicity` (quatre variantes) et `VatConsideration` (deux variantes), avec `as_str` / `FromStr` (patron
`crates/kesh-db/src/entities/line_type.rs:19-80`), et **réutilise** `VatMethod` de tva1-1a
(`kesh-core/src/accounting/vat_codes.rs`) sans le redéclarer. Il déclare, **nommées, documentées avec leur source
et testées**, les constantes de droit ; celles qui ne sont pas confirmées portent la mention « à confirmer » et le
renvoi à `droit-tva.md` § 11 :

| Constante | Valeur | Source | Confirmée |
|---|---|---|---|
| `PERIODICITES_EFFECTIVE` | mensuel, trimestriel, annuel | art. 35 al. 1 et 1bis LTVA ; TVA-0003 | oui |
| `PERIODICITES_TDFN` | semestriel, annuel | art. 35 al. 1 LTVA ; TVA-0003 | oui |
| `PERIODICITES_TAUX_FORFAITAIRE` | les quatre | art. 35a LTVA pour l'annuel (`droit-tva.md` § 3.2 : « admis dans les trois méthodes », acomptes « au taux forfaitaire ») | **non** pour le mensuel, le trimestriel et le semestriel (non relus ; Q-3-1) ; l'annuel est confirmé |
| `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` | 3 | art. 37 al. 4 LTVA (« trois ans ») ; Info TVA 12 ch. 2.2.1 (« trois périodes complètes ») | **non** (§ 11.2) |
| `PERIODES_MIN_TDFN_AVANT_EFFECTIVE` | 1 | art. 37 al. 4 LTVA ; art. 81 al. 1 OTVA | oui |
| `PERIODES_MIN_TAUX_FORFAITAIRE` | 1 | art. 98 al. 2 et 4 OTVA | oui |
| `PERIODES_MIN_MODE` (convenu / reçu) | 1 | art. 39 al. 3 LTVA | oui |
| `PERIODES_MIN_ANNUEL` | 1 | art. 35a LTVA | oui |
| `PERIODES_AVANT_RETOUR_ANNUEL` | 3 | art. 35a LTVA | oui |
| `DELAI_ANNONCE_JOURS` | 60 | art. 78 al. 1, 79 al. 1-2, 81 al. 1, 98 OTVA ; art. 76a-76c OTVA | oui |
| `SEUIL_TDFN_CHIFFRE_AFFAIRES` | 5 024 000 CHF | art. 37 al. 1 LTVA | état 2025 (état 2026 non relu, § 11.1) |
| `SEUIL_TDFN_IMPOT` | 108 000 CHF | art. 37 al. 1 LTVA | état 2025 |
| `SEUIL_DECOMPTE_ANNUEL` | 5 005 000 CHF, TVA comprise | art. 35a LTVA ; Info TVA 15 ch. 2.1 | état 2025 |
| `SEUIL_LIBERATION` | 100 000 CHF | art. 10 al. 2 let. a LTVA (entreprises ; le seuil des organisations non lucratives, autre lettre du même alinéa, n'est **pas relu** dans `droit-tva.md` : à confirmer, § 11) | état 2025 |

Les montants sont des `Decimal` (jamais de flottant). Tests unitaires : un par constante (valeur et appartenance), et
un test qui liste les constantes « à confirmer » par leur nom, pour qu'une confirmation se fasse en un seul endroit
(conception § 11, risque 3).

**AC-5 — Notion de « période complète ».** Une année civile `N` est une **période complète** d'un réglage si
`vat_years` porte l'année `N` **et** que la **réunion** des inscriptions couvre **tous** les jours du 1er janvier au 31 décembre `N` (deux inscriptions jointives, la seconde commençant le lendemain de la fin de la première, ne laissent aucun trou ; le même calcul sert à la couverture `full` / `partial` / `none` de l'AC-10)
(art. 78 al. 3 OTVA, « trois périodes complètes »). Fonction pure `periodes_completes_consecutives(annees,
inscriptions, fin, predicat) -> Decompte` qui compte, en remontant depuis l'année `fin`, les années complètes
consécutives satisfaisant le prédicat (ex. « méthode effective ») et dit si le décompte s'est arrêté sur une année
**inconnue** (non réglée ou partiellement couverte : l'historique antérieur à Kesh) ou sur une année qui ne satisfait
pas le prédicat. Tests : trois années effectives complètes ; deux complètes puis une année non réglée (« inconnue ») ;
inscription au 1er juillet de la première année (année partielle, non complète) ; trou d'un jour entre deux
inscriptions (année non complète).

**AC-6 — Refus (l'impossible).** Fonction pure `controler_annee(operation, contexte) -> Result<Vec<Avertissement>,
Refus>` où `operation` vaut `Creation { proposee }`, `Modification { avant, proposee }` ou `Suppression { avant }`
(l'état d'avant est nécessaire à `MID_YEAR_CHANGE` et au refus `VAT_YEAR_FILED`, qui épargne les conventions), et `contexte`
porte les autres années de la société, ses inscriptions, `est_association: bool` (lu de
`companies.org_type`, `crates/kesh-db/src/entities/company.rs:14-21`), la date du jour (horloge de Zurich) et
`annee_deposee: bool` (AC-8). Elle **refuse** :

| Refus | Code | Source |
|---|---|---|
| périodicité hors de la liste admise pour la méthode (AC-4) | `VAT_PERIODICITY_INCOMPATIBLE` | art. 35 al. 1 LTVA ; TVA-0003 (le XML la refuserait) |
| méthode `flat_rate` pour une société qui n'est pas `Association`, **à la création** de l'année ou quand la modification fait **devenir** `flat_rate` la méthode (une année déjà en taux forfaitaire d'une société qui a cessé d'être `Association` reste modifiable, conventions comprises : Q-3-3, C-3-17) | `VAT_FLAT_RATE_NOT_ALLOWED` | art. 37 al. 5 LTVA ; art. 97 OTVA ; conception § 1.4 |
| `received_authorized_on` ou `afc_reference` renseigné en mode `agreed` | `VALIDATION_ERROR` (nomme le champ) | art. 39 al. 2 LTVA (l'autorisation ne vaut que pour le reçu) ; refus d'intégrité des données ajouté à la conception § 2.2 (choix C-3-10) |
| création ou suppression d'une année dont une période est déposée, ou modification de sa méthode, de sa périodicité, de son mode, de `received_authorized_on` ou d'`afc_reference` | `VAT_YEAR_FILED` | eCH-0217 TVA-0002 ; conception § 2.2 et § 6 |

Les deux **conventions** `prices_include_vat` et `round_payable_to_5ct` restent modifiables sur une année déposée :
la première n'est pas légale et ne donne que le défaut des documents (`droit-tva.md` § 1.2), la seconde est
« modifiable au dépôt » (conception § 2.1) — une modification qui ne touche qu'elles n'est pas refusée (C-3-13).

**Ordre des contrôles** (C-3-25), le même en simulation et en mutation réelle, pour que deux règles violées à la fois
rendent toujours le même code : tous les `VALIDATION_ERROR` d'abord (corps illisible, champ hors plage, champs
d'autorisation en `agreed`, fin avant début, numéro invalide), puis `404`, puis `409 OPTIMISTIC_LOCK_CONFLICT` (la
`version` se compare à la ligne lue sous le verrou, **avant** la fonction pure), puis les refus de droit dans l'ordre
`VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, `VAT_FLAT_RATE_NOT_ALLOWED`, `VAT_PERIODICITY_INCOMPATIBLE`, puis, pour
la seule mutation réelle, `VAT_SETTINGS_REASON_REQUIRED` (AC-11). Les `VALIDATION_ERROR` que décident les règles de
`kesh-core` (champs d'autorisation en `agreed`, fin avant début, numéro invalide) sortent donc d'une **fonction pure de
validation des champs**, du même module, appelée par le handler avant toute lecture en base : c'est elle que
désignent, pour ces trois refus, les tables de l'AC-6 et de l'AC-7, et `controler_annee` / `controler_inscription` ne
les refont pas (une seule source, DRY). Laissés dans la fonction de droit, appelée après le `409`, ils rendraient
`409` là où l'ordre promet `400`. Tests : des champs d'autorisation en `agreed` avec une `version` périmée →
`400 VALIDATION_ERROR` ; une année déposée **et** d'une périodicité
incompatible → `VAT_YEAR_FILED` ; une `version` périmée sur une année déposée → `409 OPTIMISTIC_LOCK_CONFLICT`.

Tests unitaires : chaque couple (méthode, périodicité) des douze, admis ou refusé selon la table de l'AC-4 ;
`flat_rate` admis pour une association, refusé pour `Independant` et `Pme` à la création et au passage à `flat_rate`, **admis** à la modification d'une année déjà en `flat_rate` d'une société `Pme` ; `received` combiné à `net_tax_rate`
admis (art. 82 OTVA ; conception § 2.2) ; champs d'autorisation en `agreed` ; `annee_deposee = true` refuse la
création, la suppression et la modification de chacun des cinq champs gouvernés, et admet celle des seules
conventions. ⚠️ **Limite écrite** : les collectivités publiques et les fondations,
qui ont aussi droit au taux forfaitaire, ne sont pas modélisées par `org_type` (conception § 1.4) ; elles ne peuvent
pas le choisir tant qu'une issue (à ouvrir à la fin de la story, « on trace toujours ») ne les modélise pas.

**AC-7 — Avertissements (le discutable).** La même fonction rend, sans refuser, une liste d'avertissements
`{ code, nature, params }`. `nature` vaut :

- `exception` — une règle **calculée sur les données de Kesh** n'est pas respectée : l'enregistrement exige un
  **motif** (AC-11) ; c'est la voie des exceptions accordées par l'AFC (art. 80 et 81 al. 2 OTVA, conception § 2.2) ;
- `to_verify` — la règle dépend de données que Kesh n'a pas encore (chiffre d'affaires, dépôts, notification de
  l'AFC, historique antérieur) : Kesh le dit explicitement, sans exiger de motif (C-3-4) ;
- `information` — conséquence à connaître, sans règle enfreinte.

Avertissements, **tous** couverts par un test unitaire (cas émis et cas non émis) :

| Code | Quand | Nature | Source |
|---|---|---|---|
| `NET_TAX_RATE_TOO_EARLY` | année `N` en TDFN, année `N-1` en effective, moins de `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` périodes complètes effectives consécutives jusqu'à `N-1` | `exception` si le décompte s'arrête sur une année connue non effective ; `to_verify` s'il s'arrête sur une année **inconnue** | art. 37 al. 4 LTVA ; art. 79 al. 1 OTVA |
| `NET_TAX_RATE_THRESHOLDS` | méthode TDFN | `to_verify` (seuils `SEUIL_TDFN_*` sur l'année précédente, non calculables avant TVA-3) | art. 37 al. 1 LTVA ; art. 79 al. 2 OTVA |
| `EFFECTIVE_TOO_EARLY` | année `N` en effective, `N-1` en TDFN, moins de `PERIODES_MIN_TDFN_AVANT_EFFECTIVE` période complète en TDFN | `exception` / `to_verify` (même règle d'arrêt) | art. 37 al. 4 LTVA ; art. 81 al. 1 OTVA |
| `FLAT_RATE_TOO_SHORT` | `N-1` en taux forfaitaire, `N` dans une autre méthode, moins de `PERIODES_MIN_TAUX_FORFAITAIRE` période complète en taux forfaitaire | `exception` / `to_verify` | art. 98 al. 2 et 4 OTVA |
| `FLAT_RATE_PERIODICITY_UNCONFIRMED` | méthode taux forfaitaire, périodicité autre qu'annuelle | `to_verify` (périodicité non confirmée, Q-3-1) | — (l'annuel est confirmé, art. 35a LTVA) |
| `NEW_REGISTRANT_NET_TAX_RATE` | année `N` en TDFN et `N` est l'année du `registered_from` d'**une** inscription de la société — la première, ou une reprise après cessation, nouvel assujettissement (C-3-19) ; une inscription **jointive** à la précédente (son `registered_from` est le lendemain du `registered_to` de l'autre : changement de numéro, sans cessation, AC-5) n'est pas un nouvel assujettissement (C-3-21) | `to_verify` (choix dans les 60 jours de la notification du numéro, que Kesh ne connaît pas) | art. 78 al. 1 et 3 OTVA |
| `ANNOUNCEMENT_DEADLINE_PASSED` | la méthode ou le passage au / depuis l'annuel change par rapport à `N-1` (réglée), et le jour de l'enregistrement est postérieur au 1er janvier `N` + `DELAI_ANNONCE_JOURS` | `to_verify` (Kesh ignore la date réelle de l'annonce à l'AFC : le jour de saisie n'est pas celui de l'annonce ; C-3-4 reste la règle des natures) | art. 79 al. 1, 81 al. 1, 98 OTVA ; art. 76a-76c OTVA |
| `YEARLY_TOO_SHORT` | `N-1` en annuel, `N` non annuel, moins de `PERIODES_MIN_ANNUEL` période complète en annuel | `exception` / `to_verify` | art. 35a LTVA |
| `YEARLY_RETURN_TOO_EARLY` | `N` en annuel, `N-1` **non connue en annuel** (sinon `N` prolonge l'annuel et n'est pas un retour), et l'une des années `N-PERIODES_AVANT_RETOUR_ANNUEL` à `N-1` est connue en annuel suivie d'une année non annuelle ou inconnue | `exception` si l'année qui suit l'annuel est connue non annuelle ; `to_verify` si elle est inconnue. Ici, « connue » veut dire **réglée** (ligne `vat_years`), quelle que soit sa couverture : la périodicité est un réglage, la couverture n'y change rien (à la différence du décompte de périodes complètes de l'AC-5 ; C-3-21) | art. 35a LTVA |
| `YEARLY_CONDITIONS` | périodicité annuelle | `to_verify` (chiffre d'affaires sous `SEUIL_DECOMPTE_ANNUEL`, trois périodes déposées et payées à temps : TVA-4) | art. 35a LTVA ; art. 76a-76c OTVA |
| `MONTHLY_CONDITIONS` | périodicité mensuelle | `to_verify` (excédent régulier d'impôt préalable) | art. 35 al. 1bis LTVA |
| `CONSIDERATION_TOO_SHORT` | le mode change par rapport à `N-1` après moins de `PERIODES_MIN_MODE` période complète dans l'ancien mode | `exception` / `to_verify` | art. 39 al. 3 LTVA |
| `RECEIVED_NOT_AUTHORIZED` | mode `received` sans `received_authorized_on` | `exception` | art. 39 al. 2 LTVA |
| `MID_YEAR_CHANGE` | **modification** d'une année `N` existante dont la méthode, la périodicité ou le mode change, ou **suppression** d'une année `N`, alors que le jour de l'enregistrement est au 1er janvier `N` ou après | `exception` (un changement ne prend effet qu'au 1er janvier ; seule une décision de l'AFC le justifie en cours d'année) | art. 37 al. 4 LTVA ; art. 80, 81 al. 2 OTVA ; TVA-0002 |
| `TRANSITION_ENTRIES_NOT_PROPOSED` | la méthode ou le mode change par rapport à `N-1` | `information` (les écritures de transition du § 2.3 de la conception ne sont pas encore proposées par Kesh) | art. 79 al. 3-4, 81 al. 4-5, 106-107 OTVA |
| `YEAR_NOT_REGISTERED` | la **réunion** des inscriptions ne couvre aucun jour de `N` (couverture `none`, AC-5) | `information` (l'année reste non assujettie, AC-9) | conception § 2.1 |
| `YEAR_PARTIALLY_REGISTERED` | la **réunion** des inscriptions couvre une partie seulement de `N` (couverture `partial`, AC-5 : deux inscriptions jointives qui la couvrent ensemble ne l'émettent pas) | `information` (les jours hors inscription sont non assujettis) | art. 14 LTVA |

Tests de `YEARLY_RETURN_TOO_EARLY` (années entièrement couvertes) : `N-2` annuel, `N-1` trimestriel, `N` annuel →
émis, `exception` ; `N-2` annuel, `N-1` non réglée, `N` annuel → émis, `to_verify` ; `N-3` annuel, `N-2` trimestriel,
`N-1` annuel, `N` annuel → **non émis** pour `N` (`N-1` annuel : `N` prolonge l'annuel ; `N-1` est, lui, averti
`exception`, retour après une seule période) ; `N-4` annuel, `N-3`, `N-2`, `N-1` trimestriels, `N` annuel → non émis
(trois périodes écoulées) ; aucun annuel connu avant `N` → non émis ; `N-2` annuel mais partiellement couvert,
`N-1` trimestriel, `N` annuel → émis, `exception` (« connue » = réglée). Tests de la réunion (C-3-21) : deux
inscriptions jointives qui couvrent `N` à elles deux n'émettent ni `YEAR_PARTIALLY_REGISTERED` ni, pour `N` en TDFN,
`NEW_REGISTRANT_NET_TAX_RATE` au titre de la seconde ; une reprise après un jour de trou l'émet.

Pour une **inscription** (AC-10), une fonction pure `controler_inscription` rend :
`REGISTRATION_YEARS_NOT_SET` (`information` : au moins un jour de la plage couvre une année sans réglage, donc non
assujettie pour Kesh ; `params.years` : la liste triée de ces années ; émis à la création et à la modification, jamais
à la suppression ; la plage est **bornée** — pour une inscription en cours (`registered_to` `NULL`), elle s'arrête au
31 décembre de la plus grande des deux années, celle du jour (horloge de Zurich, portée par le contexte comme pour
`controler_annee`) et celle de `registered_from` : sans borne, la liste irait jusqu'à 9999 (`ANNEE_MAX`) ; une année
future au-delà n'est pas encore à régler ; C-3-29 ; tests : inscription en cours commencée le 1er janvier de l'année
du jour − 3, sans réglage → ces quatre années, l'année du jour comprise, et aucune au-delà ; inscription en cours
commençant l'an prochain → cette seule année), `EXEMPTION_THRESHOLD` (`to_verify` : seuil de libération `SEUIL_LIBERATION` et renonciation d'au moins
une période, art. 10 al. 2 let. a, 11, 14 LTVA ; émis à la création et à la modification qui change `registered_from`,
jamais à la suppression ni quand seuls la fin ou le numéro changent ; un test par cas), et refuse le chevauchement (`VAT_REGISTRATION_OVERLAP`), une fin avant le début
(`VALIDATION_ERROR`), un numéro invalide (`VALIDATION_ERROR` via `CheNumber::new`, contrôle modulo 11,
`crates/kesh-core/src/types/che_number.rs:39`), et toute création, modification ou suppression qui **change la couverture**
(ajout ou retrait d'un jour) d'une année déposée (`VAT_YEAR_FILED`, AC-8) : les années concernées sont celles qui
contiennent un jour de la différence symétrique entre l'ancienne et la nouvelle plage, chacune soumise à
`year_has_filed_period` — **parmi les seules années réglées** : la différence est infinie dès qu'une borne vaut
`NULL` (inscription en cours), et une année déposée est toujours réglée (sa suppression est refusée, AC-6), si bien
que la borne ne laisse rien échapper (C-3-21). Tests unitaires de chaque cas, dont une inscription en cours
raccourcie (différence non bornée, seules les années réglées interrogées).

**Année précédente inconnue.** Les avertissements **de changement** (`NET_TAX_RATE_TOO_EARLY`, `EFFECTIVE_TOO_EARLY`,
`FLAT_RATE_TOO_SHORT`, `YEARLY_TOO_SHORT`, `CONSIDERATION_TOO_SHORT`, `ANNOUNCEMENT_DEADLINE_PASSED`,
`TRANSITION_ENTRIES_NOT_PROPOSED`) comparent `N` à `N-1` **réglée** : si `N-1` n'est pas réglée, aucun changement
n'est connu et ils ne sont pas émis ; une année inconnue rencontrée **plus haut** dans un décompte de périodes
(`N-2`, `N-3`…) rend `to_verify` (AC-5). Tests : `N` en TDFN sans `N-1` réglée n'émet pas `NET_TAX_RATE_TOO_EARLY`.

**Années suivantes.** Toute mutation d'une année `N` (création, modification, suppression) réévalue aussi les années
**réglées** `N+1` à `N+3` — la plus longue remontée des règles (`PERIODES_MIN_EFFECTIVE_AVANT_TDFN`,
`PERIODES_AVANT_RETOUR_ANNUEL`) —, contre l'état **après** la mutation, par les seuls avertissements de changement
ci-dessus et `YEARLY_RETURN_TOO_EARLY` (les autres ne dépendent pas de `N` et seraient du bruit). Ces avertissements
portent `params.year` (l'année évaluée), sont rendus avec les autres, comptent pour l'exigence de motif (AC-11), et ne
produisent **jamais** de refus (un réglage voisin déjà enregistré n'est pas remis en cause). Tests, toutes les années
entièrement couvertes par une inscription : `N-3` en TDFN, `N-2`, `N-1`, `N` en effective et `N+1` en TDFN (aucun
avertissement pour `N+1`) ; la modification de `N-2` en TDFN fait émettre
`NET_TAX_RATE_TOO_EARLY` pour `N+1` (deux périodes effectives complètes, puis une année connue en TDFN : `exception`) ;
la suppression de `N-2` le fait émettre aussi (deux périodes, puis une année inconnue : `to_verify`) ; la suppression
de `N` n'émet rien pour `N+1` (année précédente inconnue, règle ci-dessus).

**Couverture modifiée par une inscription.** Toute création, modification ou suppression d'une inscription réévalue de
même les années réglées qui contiennent un jour de la différence symétrique des plages (AC-6, refus `VAT_YEAR_FILED`)
et, pour chacune, les années réglées des trois suivantes : une année devenue partielle cesse d'être une période
complète (AC-5) et peut rendre un réglage ultérieur prématuré. Mêmes règles (jamais de refus, `params.year`, motif
compté). Test : raccourcir une inscription pour rendre partielle la dernière des trois années effectives qui précèdent
une année en TDFN émet `NET_TAX_RATE_TOO_EARLY` pour celle-ci.

**Par différence** (C-3-24, amendée par C-3-28). Les avertissements d'une mutation sont ceux de l'état **après** la mutation **moins** ceux
déjà présents dans l'état **avant** : la même fonction d'évaluation s'applique aux deux états, et la comparaison porte
sur `(code, params.year, nature)` — **tout** avertissement d'année porte `params.year`, celui de l'année `N` mutée
compris ; la **nature** entre dans la clé parce qu'une mutation peut **confirmer** un écart : `N-1` et `N` effectives
complètes, `N+1` en TDFN, `N-2` non réglée — `NET_TAX_RATE_TOO_EARLY` vaut `to_verify` pour `N+1` (décompte arrêté sur
une année inconnue) ; créer `N-2` en TDFN le rend `exception` (arrêté sur une année connue non effective), et une clé
sans la nature le tiendrait pour « déjà présent », si bien que l'écart confirmé ne serait ni rendu ni motivé (C-3-28).
Un avertissement qui existait déjà n'est ni rendu ni compté pour le motif (AC-11) : sans
cette règle, changer la seule convention `round_payable_to_5ct` d'une année `M` dont l'année suivante porte déjà une
`exception` (ou d'une année en TDFN prématurée) ferait exiger de nouveau un motif pour un écart que la mutation n'a pas
créé. Les avertissements **d'opération** — `MID_YEAR_CHANGE`, et, pour une inscription, `REGISTRATION_YEARS_NOT_SET`
et `EXEMPTION_THRESHOLD` —, qui dépendent de l'opération et non du seul état, n'ont pas d'« avant » : ils se jugent
comme à leur table (conditions d'émission ci-dessus), hors différence ; la différence ne porte que sur les
avertissements d'année. Pour une création, l'état
d'avant est l'année absente (tous les avertissements de l'année sont rendus) ; pour une suppression, l'état d'après est
l'année absente (restent `MID_YEAR_CHANGE` et ceux des années suivantes, par différence). Tests : une modification de
`round_payable_to_5ct` seule, sur une année en TDFN qui portait déjà `NET_TAX_RATE_TOO_EARLY` (`exception`), ne rend
aucun avertissement et n'exige aucun motif ; la même modification sur une année `M` dont `M+1` porte déjà
`NET_TAX_RATE_TOO_EARLY` ne rend rien pour `M+1` ; la modification de la méthode de `N-2` (effective → TDFN, cas de « Années suivantes »)
le fait en revanche émettre pour `N+1` (absent avant, présent après) ; la création de `N-2` en TDFN, `N-1` et `N`
effectives, `N+1` en TDFN, fait rendre `NET_TAX_RATE_TOO_EARLY` pour `N+1` en `exception` (présent avant en
`to_verify`) et exige le motif (C-3-28) ; la modification du seul numéro d'une inscription rend
`REGISTRATION_YEARS_NOT_SET` si une année de sa plage n'est pas réglée (avertissement d'opération).

**AC-8 — Point d'accroche des dépôts (TVA-4).** Les dépôts n'existent qu'en TVA-4.1 (`vat_returns`). Le refus
`VAT_YEAR_FILED` est donc **décidé** par la fonction pure (AC-6, AC-7), testée avec `annee_deposee = true`, et
**alimenté** par un seul site, `kesh_db::repositories::vat_settings::year_has_filed_period(executor, company_id,
year) -> Result<bool, DbError>`, qui rend aujourd'hui `Ok(false)` et porte en commentaire le renvoi à TVA-4.1. Une
**garde** l'empêche d'être oubliée : un test lit `information_schema.TABLES` et **échoue** dès qu'une table
`vat_returns` existe au schéma tant que ce site n'a pas été réécrit (marqueur textuel `ACCROCHE-TVA-4` lu dans la
source par `include_str!`, retiré par la story qui branche la requête). Choix C-3-5.

### Lecture

**AC-9 — Réglage en vigueur à une date.** Fonction pure `statut_a_la_date(inscriptions, annees, date) ->
StatutTva` avec `StatutTva::NonAssujetti { motif }` (`HorsInscription` ou `AnneeNonReglee`) ou
`StatutTva::Assujetti { inscription, reglage }` ; et son pendant en base
`kesh_db::repositories::vat_settings::status_at(executor, company_id, date)`, générique en exécuteur (appelable dans
la transaction d'une écriture par tva1-4), qui charge l'inscription couvrant la date et l'année `date.year()` en **deux
requêtes indexées** et applique la fonction pure. Une année réglée hors de toute inscription, ou une date d'une année
non réglée, est **non assujettie** (conception § 2.1). Un chargeur `load_for_company` (toutes les inscriptions et
années) sert les contrôles et l'écran. Tests : date avant la première inscription ; premier et dernier jour inclus
d'une inscription ; lendemain de `registered_to` ; inscription en cours (`NULL`) ; année non réglée dans une
inscription ; année réglée sans inscription ; deux inscriptions successives avec un trou.

### API

**AC-10 — Routes `/api/v1/vat-settings`.**

| Route | Rôle | Effet |
|---|---|---|
| `GET /vat-settings` | tout rôle authentifié, clés d'API comprises | `{ registrations, years, rules }`, triées par date et par année ; `rules` = `{ periodicitiesByMethod, flatRateAllowed }`, tiré des constantes de l'AC-4 et d'`org_type` (C-3-15) |
| `GET /vat-settings/status?date=AAAA-MM-JJ` | idem | le statut de l'AC-9 ; sans `date`, le jour de Zurich |
| `POST /vat-settings/registrations` | Administrateur | crée une inscription ; `201` |
| `PUT /vat-settings/registrations/{id}` | Administrateur | remplace `registeredFrom`, `registeredTo`, `vatNumber`, avec `version` |
| `DELETE /vat-settings/registrations/{id}` | Administrateur | supprime ; corps `{ version, reason? }` |
| `PUT /vat-settings/years/{year}` | Administrateur | crée l'année si elle est absente (`version` omise, `201`), la remplace sinon (`version` exigée, `200`) |
| `DELETE /vat-settings/years/{year}` | Administrateur | supprime le réglage (l'année redevient non assujettie) ; corps `{ version, reason? }` |

Représentation JSON en camelCase : inscription `{ id, registeredFrom, registeredTo, vatNumber` (normalisé,
`CHE109322551`), `vatNumberFormatted` (`CHE-109.322.551`, `CheNumber::formatted`), `version }` ; année `{ year,
method, periodicity, consideration, receivedAuthorizedOn, afcReference, pricesIncludeVat, roundPayableTo5ct,
version, registration` (`full`, `partial` ou `none`) `}` ; jamais `companyId`. Toute réponse de mutation porte en
plus `warnings: [{ code, nature, params }]`. Le corps de **toute** mutation (`POST`, `PUT`, `DELETE`) accepte
`reason?` (AC-11). Le suffixe `TVA` / `MWST` / `IVA` / `VAT` est ajouté à l'affichage, dans la langue de l'interface
(C-3-2) ; `CheNumber` apprend à retirer `VAT` comme les trois autres (`che_number.rs:70`, un test), pour qu'un numéro
copié de l'écran anglais se ressaisisse (C-3-16). Les mutations sont montées dans `admin_routes` (`crates/kesh-api/src/lib.rs:325-618`,
bloc borné compté par `admin_pat_denied_e2e`), donc fermées aux clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`) ; les deux
`GET` avec les lectures (à côté de `lib.rs:1314`). Toute mutation exige l'onboarding terminé (le garde
`assert_onboarding_complete`, `routes/vat.rs:199`, **réutilisé** — tva1-1a l'expose pour `routes/vat_codes.rs` ;
jamais recopié), prend le verrou de société, lit `org_type`, les autres années, les inscriptions et
`year_has_filed_period` **sous ce verrou**, et écrit son audit dans la même transaction. Fichier neuf
`crates/kesh-api/src/routes/vat_settings.rs` (C-3-6).

**AC-11 — Simulation, motif et audit.**
- `?dryRun=true` sur toute mutation exécute **les mêmes** contrôles (même code, DRY) et rend `200 { warnings }`
  sans rien écrire ni auditer ; un refus (`VAT_*`, `VALIDATION_ERROR`, `409`) y rend le même code d'erreur que la
  mutation réelle. **Le motif n'y est jamais exigé** : sans `reason`, une simulation dont un avertissement est de
  nature `exception` rend `200 { warnings }` (c'est ainsi que l'écran apprend qu'il doit le demander), et non
  `VAT_SETTINGS_REASON_REQUIRED`, réservé à la mutation réelle (C-3-22). Le paramètre se lit en `Option<String>`
  analysé à la main (`true` / `false`, absent = `false`), comme le `date` de `GET /status` (AC-12) : un `Query<bool>`
  rendrait un `400` en texte brut sur `dryRun=oui`, non le JSON `VALIDATION_ERROR`. L'écran s'en sert pour montrer les
  avertissements avant d'enregistrer.
- Une mutation réelle dont un avertissement **rendu** (par différence, AC-7, C-3-24, C-3-28) est de nature `exception` exige `reason` (texte non blanc, 500
  caractères au plus) ; sans motif → `400 VAT_SETTINGS_REASON_REQUIRED`, `details.warnings` portant la liste, rien
  n'est écrit. Les avertissements `to_verify` et `information` n'exigent pas de motif ; un motif fourni est
  toujours enregistré.
- Chaque mutation réussie écrit **une** entrée `vat_settings.changed`, type d'entité `vat_registration` ou
  `vat_year`, identifiant de la ligne, détails `{ operation` (`created`, `updated`, `deleted`), `before`, `after`,
  `warnings`, `reason }` (patron `audit_log::insert_in_tx` + `NewAuditLogEntry::for_actor`, `routes/vat.rs:354-366`). Cinq routes écrivant deux types d'entité : l'écriture se
  factorise (DRY), mais un type d'entité passé en variable rend le site **indirect** pour
  `tests/audit_label_registry.rs` — soit un assistant par type d'entité (littéraux à la position d'argument), soit un
  assistant commun **inscrit à `SITES_INDIRECTS`** avec ses trois codes (`vat_settings.changed`, `vat_registration`,
  `vat_year`) ; la garde `tests/audit_acteur_garde.rs` reste verte parce que l'acteur vient de `for_actor(user_id,
  api_key_id, …)` (jamais `None`).
  L'action et les deux types d'entité entrent dans `kesh_api::audit_labels` (`ACTIONS`, `ENTITY_TYPES`,
  `crates/kesh-api/src/audit_labels.rs:58,239-241` pour le patron) et leurs libellés dans les **quatre** catalogues
  (`audit-log-action-vat-settings-changed`, `audit-log-entity-vat-registration`, `audit-log-entity-vat-year`,
  `message_key`, `audit_labels.rs:260`) ; `audit_label_registry` reste vert.

**AC-12 — Refus de l'API.** `400 VALIDATION_ERROR` qui nomme le champ : dates hors de la plage de la base
(`dates_recues::borner`, `crates/kesh-api/src/dates_recues.rs:55`), année de chemin hors de 1000-9999, numéro TVA
invalide, énumération inconnue, `afcReference` blanche ou de plus de 64 caractères, champs d'autorisation en
`agreed`, `reason` de plus de 500 caractères. `400 VAT_PERIODICITY_INCOMPATIBLE`, `400 VAT_FLAT_RATE_NOT_ALLOWED`
(messages qui disent la règle et sa source). `409 VAT_REGISTRATION_OVERLAP`, `409 VAT_YEAR_FILED`,
`409 OPTIMISTIC_LOCK_CONFLICT` (code existant) sur `version` périmée ou omise pour une année existante, et sur `version` fournie pour une année absente (supprimée entre-temps) ; `400 VALIDATION_ERROR` pour un `date` de `GET /status` mal formé ou hors plage. `404` pour
une inscription d'une autre société ou absente, et pour le `DELETE` d'une année non réglée. Messages en français littéral, comme `routes/vat.rs` (pas d'i18n
côté serveur) ; l'écran traduit par le code les refus `VAT_*` de sa table de libellés et montre le message du serveur
pour les autres (AC-15, C-3-26).

**Extraction — ce qui rend ces `400` atteignables.** Le patron `routes/vat.rs` lit ses corps par `Json<…>` nu
(`:296`, `:379`, `:466`) : un corps illisible y rend le `422` natif d'Axum, et une énumération inconnue désérialisée
en `enum` aussi. Les cinq corps de cette story se lisent donc par un extracteur déclaré avec
`crate::extractors::impl_validation_extractor!` (`crates/kesh-api/src/extractors.rs:18`, patron
`routes/exchange_rates.rs:96`, `routes/fiscal_years.rs:380`) : tout rejet du corps rend `400 VALIDATION_ERROR`. Pour
que le refus **nomme le champ**, `method`, `periodicity` et `consideration` se reçoivent en `String` et se lisent par
`FromStr` (AC-4) dans le handler, et les dates par `borner` / `borner_opt` (`dates_recues.rs:55,66`) avec le nom
camelCase du champ. Le `date` de `GET /status` se reçoit en `Option<String>` et s'analyse à la main (patron `asOf`,
`routes/letterings.rs:312`) : un `Query<…>` daté rendrait un `400` en texte brut, non le JSON `VALIDATION_ERROR`
promis. Tests : une méthode `'Effective'`, une date `2026-13-01`, un `dryRun=oui` et un corps non JSON, chacun `400 VALIDATION_ERROR`.

**Garde des dates reçues.** `crates/kesh-api/tests/dates_recues_garde.rs` tient l'inventaire clos des champs datés
des items `Deserialize` de `src/routes` : un champ `NaiveDate` sans `deserialize_with = dates_recues::…` doit figurer
à sa liste `EXCEPTIONS` (`:60`) avec son motif. `registeredFrom`, `registeredTo` et `receivedAuthorizedOn`
(`NaiveDate` du corps) y entrent en **classe B** (`borner(…, "<champ>")` dans le même fichier, motif cherché par la
garde, `:454-461`) ; une date mal formée y rend le `400 VALIDATION_ERROR` de l'extracteur. Un test par champ
(quatre valeurs hors plage et un témoin valide) s'ajoute à `crates/kesh-api/tests/dates_bornes_e2e.rs`, comme pour
toute route datée depuis la Story 33-4.

**AC-13 — Tests d'intégration** `crates/kesh-api/tests/vat_settings_e2e.rs` : CRUD des inscriptions et des années ;
chaque refus de l'AC-12 ; RBAC (Comptable et Consultation lisent, ne modifient pas ; clé d'API lit, mutation →
`403 API_KEY_ADMIN_FORBIDDEN` pour une clé `read-write` créée par un Administrateur, `403 API_KEY_READ_ONLY` pour une
clé `read`, arrêtée avant, `docs/api-external.md` § 4) ; `dryRun` n'écrit rien et ne trace rien (comptage de `audit_log` avant et après) ;
motif exigé pour une `exception` (non exigé par `dryRun`), non exigé pour un `to_verify` ; entrée d'audit complète (avant, après,
avertissements, motif) ; horloge de l'état de test fixée par `crates/kesh-api/tests/common/horloge.rs::avec_horloge` (patron des stories 35-5 ; **jamais** `KESH_TEST_INSTANT`, variable de processus que tous les tests du binaire partageraient sous `cargo test`) pour
`ANNOUNCEMENT_DEADLINE_PASSED` (`to_verify`, sans motif exigé) et `MID_YEAR_CHANGE` (`exception`, motif exigé) ; `flat_rate` d'une société `Association` admis, d'une `Pme`
refusé ; `GET /status` aux bornes d'une inscription ; isolation entre deux sociétés.

### Sauvegarde, export, garde-fous de migration

**AC-14 — `.keshbackup`, export, P5 à P8, schéma de test.**
- `vat_years` puis `vat_registrations` entrent dans `TABLES_TO_TRUNCATE` (`crates/kesh-db/src/backup.rs:46`, à côté
  de `vat_rates`, `:125`, et des tables de tva1-1a), enfants de `companies` ; `backup_inventory_matches_schema` reste
  vert. Les deux tables entrent dans `ABSENCES_ADMISES_EPIC_37` (`backup.rs:170`) avec la version
  `20261203000003` (patron C-1-7 de tva1-1a) : une sauvegarde antérieure se réimporte, tables vides — la société est
  alors non assujettie jusqu'à ce que l'Administrateur la règle. Cette inscription est aussi ce qui garde ouverte
  la fenêtre d'import : `post_restore::creates_application_table` (`crates/kesh-db/src/post_restore.rs:992-1012`)
  ignore les tables admises absentes ; sans elle, la migration fermerait la fenêtre et
  `registry_entries_are_within_import_window` rougirait. **La remise à zéro d'une démonstration les vide** (dérivé :
  `reset_cleared_tables`) ; le test 4 de `crates/kesh-api/tests/onboarding_audit_e2e.rs` tient une **liste close** des
  tables vides avant la remise à zéro (`EMPTY_BEFORE_RESET`, `:2068`), égale à l'ensemble relevé (`:2125-2133`) :
  l'onboarding n'écrivant rien dans les deux tables (AC-18) et le montage n'en peuplant aucune, `vat_registrations` et
  `vat_years` y **entrent** (avec celles de tva1-1a) — rouge constaté d'abord, sauf si le montage en pose une ligne,
  auquel cas elles entrent à la liste des tables peuplées (`:2101-2118`). Tests : aller-retour export → import d'une société
  portant deux inscriptions et deux années, identiques — dans `crates/kesh-api/tests/admin_backup_e2e.rs`, dont le seed
  riche (`seed_mcp` pour le patron) peuple les deux tables et dont la liste des tables « à baseline > 0 »
  (`admin_backup_e2e.rs:725-736`, dix noms, pour que l'équivalence ne passe pas à vide) les reçoit, son commentaire
  (`:719`, « les 10 tables ») **recompté** ; la boucle `TABLES_TO_TRUNCATE` couvre déjà leur comptage ; l'identité
  se prouve **colonne par colonne** par `column_snapshot` (`:220`, patron du test des tables MCP, `:322`) — dates,
  booléens et jetons d'énumération compris —, un comptage égal ne suffisant pas ; import
  d'une sauvegarde sans les deux tables, accepté, tables vides.
- Export CSV global (données de la tenue des livres, C-3-7) : les deux tables entrent dans **tous** les sites de
  l'export de `crates/kesh-api/src/exports/global.rs` — `TABLES_EXPORTEES` (`:124-158`), le chargeur (patron du bloc
  `exchange_rates_rows`, `:404`), l'assemblage `push_csv!` (patron `exchange_rates.csv`, `:557`), le commentaire de
  `TABLES_HORS_EXPORT` qui compte les tables — et leurs sérialiseurs dans `exports/csv_tables.rs` (patron
  `serialize_exchange_rates_csv`, `:937`) avec leur ligne d'en-tête au test des colonnes (`entete`, `:2914`). Les
  tests qui lisent le registre (`exports_global_e2e.rs:914,934,991,1377,1471,2717`) se vérifient un à un : ceux qui
  exigent des données par table reçoivent les fixtures des deux tables ; `admin_full_export_e2e.rs:282` porte un
  **total codé en dur** (`45` fichiers `data/*.ndjson`), à **recompter** depuis la source avec les tables de tva1-1a
  (l'export complet suit `TABLES_TO_TRUNCATE`).
- P5 : ligne au tableau de `docs/migrations-idempotence-audit.md` (verdict `tracked-by-sqlx` : deux `CREATE TABLE`
  sans `IF NOT EXISTS`, une re-exécution hors sqlx échouerait en erreur 1050 ; patron de la ligne `exchange_rates` et
  de tva1-1a ; C-3-20) et
  compteurs **recomptés depuis le tableau** (en-tête `## Table d'audit (N migrations)` et ligne `Total`, partition) —
  N vaut 101 si tva1-1a est fusionnée, sinon on recompte à la fusion.
- P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` exécuté, **chaque** site inspecté et déclaré au
  Dev Agent Record. Sites relevés à la validation (base `fb291efc2`, à recompter) : `kesh-api/tests/sauvegarde_avant_migration.rs:28,43`,
  `kesh-api/src/pre_upgrade_backup/tests.rs:187,194,509`, `kesh-db/tests/{accounts_role_backfill,
  closing_accounts_backfill, audit_log_company_id_backfill, lettering_documents_backfill,
  invoice_lines_revenue_account_backfill, grouped_settlements}.rs`, `kesh-db/tests/common/mod.rs:15,50` et
  `kesh-db/tests/migrations_upgrade_path.rs` (une trentaine de sites). ⚠️ Ce dernier porte un **total codé en dur** —
  `assert_eq!(total, 99, …)` (`:142`, 99 migrations à la base) : il **rougit** dès la première migration ajoutée ; chaque
  story de l'epic le relève d'un cran et ajoute sa ligne de généalogie (commentaire `+ <migration> = N`), le total se
  **recomptant** à la fusion (`ls crates/kesh-db/migrations/*.sql | wc -l`). ⚠️ **Et le soustracteur de la fenêtre
  d'upgrade bouge du même pas** : `let n_before_upgrade_window = total - 65;` (`:245`, avec le commentaire
  `:146-238` qui porte une ligne de généalogie par story, le doc-comment `:68-69` et le message
  d'`apply_migrations_up_to` `:49`, le message `:51` qui cite `total == 99`, et l'`expect("apply_migrations_up_to(total
  - 65) failed")` de `:248`, tous à recompter) garde la frontière à
  la 35ᵉ migration (99 − 65 = 34) ; il passe à `total - 66` avec tva1-1a et à `total - 67` avec tva1-3 (101 − 67 =
  34). Relever `total` seul ferait glisser la fenêtre et rougir le test sur `COUNT(accounts)`, un échec sans rapport
  apparent avec sa cause (le commentaire `:240-244` le raconte). Les autres sites sont à classer « résolu par
  version » ou « couplage assumé avec garde-fou », jamais supposés tels.
- **Listes et totaux codés en dur hors P6**, à mettre à jour d'abord (rouges constatés) et à **recompter** à la
  fusion : `kesh-api/src/pre_upgrade_backup/tests.rs:53` (`TABLES_EN_ATTENTE` : les tables créées après
  `PREMIERE_EN_ATTENTE`, absentes de la base partielle — les deux tables y entrent, comme celles de tva1-1a) ;
  `kesh-api/tests/audit_route_registry.rs` — `LIB_ROUTES.len()` (`:1212`, 167 à la base), `traced` (`:1269`, 159),
  `sans_ecriture` (`:1739`, 135) et `tout.len()` (`:1787`, 171), chacun **+ 5** pour cette story avec sa ligne de
  généalogie.
- P7 : la migration n'écrit aucune donnée ; `every_data_backfill_migration_is_triaged` reste vert **sans** entrée au
  registre ni à `EXEMPT_MIGRATIONS`.
- P8 : la migration ne change plus après son premier passage dans une base persistante d'un autre agent.
- Schéma de test `crates/kesh-db/test-schema/0001_schema_squash.sql` resynchronisé (par `scripts/regen-test-schema.sh`,
  l'outil que nomme le message de la garde ; il exige un client MariaDB (`mariadb-dump` ou `mysqldump`) et un
  `DATABASE_URL` — celui du serveur de **sa** place de gate, jamais celui d'un autre agent ni du dev partagé),
  `test_schema_guard.rs` vert ; la régénération se fait **après** la fusion de tva1-1a dans la branche, le squash
  étant un fichier généré que les deux stories réécrivent ;
  `crates/kesh-db/tests/migrations_fresh_install.rs` liste les deux tables.
- **Le manuel d'administration dit le compte du registre** : `le_manuel_dit_le_compte_du_registre`
  (`crates/kesh-api/tests/audit_route_registry.rs:1335`) lit `docs/manual/fr/admin-manual.tex` et exige, **une seule
  fois chacune**, les phrases « N des M routes à verbe mutant » et « N + E + R = M » avec `traced` et `LIB_ROUTES.len()`
  (`admin-manual.tex:3703` : « 159 des 167 routes à verbe mutant », « 159 + 4 + 4 = 167 » à la base). Les cinq routes
  neuves (+ 5 à `traced` et à `LIB_ROUTES.len()`, **plus** celles de tva1-1a) les font **rougir** : le `.tex` se met à
  jour **dans cette story** (aucun PDF commité), les deux nombres se **recomptant** depuis le registre à la fusion
  (`the_registry_partition_is_what_the_story_declares`), jamais ajoutés de confiance.
- `crates/kesh-api/tests/audit_route_registry.rs` (à côté de `:504-506`) et `crates/kesh-api/tests/admin_pat_denied_e2e.rs`
  inscrivent les **cinq** constructeurs mutants (`Traced`, `SansEcritureAuJournal`) ; le compte du bloc borné
  (`lib.rs:328`, 57 à `fb291efc2`, plus ceux de tva1-1a) est **recompté** depuis la source.

### Écran, textes, manuel

**AC-15 — Écran *Paramètres → TVA*.** Route `frontend/src/routes/(app)/settings/vat/`, réservée à l'Administrateur
(patron `settings/vat-rates/+page.ts`), feature `frontend/src/lib/features/vat-settings/` (types, client API,
libellés, validation). La page *Paramètres* porte une carte « TVA » avec *Gérer*, voisine des cartes « Taux de TVA »
(`settings/+page.svelte:1266-1275`) et « Codes TVA » (tva1-1b). L'écran :
- en tête, le **statut du jour** (`GET /status`) : « Assujettie — méthode effective, trimestriel, convenu » ou « Non
  assujettie (aucune inscription / année non réglée) » ;
- section **Inscriptions** : tableau (du, au ou « en cours », numéro `CHE-109.322.551 TVA`), créer, modifier,
  supprimer dans un dialogue ;
- section **Années** : une ligne par année réglée (méthode, périodicité, mode, autorisation, prix TTC, arrondi,
  couverture `full` / `partial` / `none`), *Régler une année* ; le dialogue propose les **seules** périodicités
  admises pour la méthode choisie (lues dans `rules` de `GET /vat-settings`, jamais recopiées des constantes de
  l'AC-4 : DRY), n'offre le taux forfaitaire qu'à une société `Association` (avec la phrase
  qui dit pourquoi sinon), et ne montre les champs d'autorisation qu'en mode reçu ;
- à l'enregistrement : appel `dryRun` ; s'il rend des avertissements, ils s'affichent groupés par nature (« Exception
  — un motif est exigé », « À vérifier », « À savoir »), avec un champ *Motif* obligatoire si une `exception` est
  présente ; puis l'enregistrement réel ;
- montre chaque refus (400, 409) : le libellé traduit de son **code** quand il figure à la table des libellés de
  l'AC-16 (les `VAT_*`, avec la règle et sa source dans la langue de l'interface), sinon le message du serveur par
  `errorMessageOf` (`VALIDATION_ERROR`, qui nomme le champ ; `OPTIMISTIC_LOCK_CONFLICT`) — C-3-26 ; recharge au conflit
  de version ; toute erreur attrapée passe par `errorMessageOf` (garde `erreurs-en-texte.test.ts`) ;
- affiche les dates par `formatSwissDate` (jamais un horodatage tronqué) et, s'il lui faut le jour du jour, le prend de `todayLocal`
  (garde `local-date-guard.test.ts`, qui parcourt aussi les sources de l'écran) ; le suffixe du numéro TVA vient d'une
  clé par langue, non d'un littéral.

**AC-16 — Textes.** Clés i18n dans les quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`),
dans un bloc propre à la story, **toutes les clés de l'écran préfixées `vat-settings-`** (nom du dossier de la feature : `lint-i18n-ownership.js` n'admet dans `features/vat-settings/` que les clés `vat-settings-*` ou d'un espace global `common-`, `error-`…, `keyBelongsToFeature` `:184-193` ; la carte de `settings/+page.svelte` et la route, hors de `features/`, ne sont pas lues par la lint) : méthodes, périodicités, modes, natures et codes d'avertissement (un libellé par code
de l'AC-7, paramétré), codes de refus, messages de l'écran, suffixe du numéro TVA par langue (`TVA`, `MWST`, `IVA`,
`VAT`). `npm run lint-i18n-ownership` vert ; `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis la source. Les codes
d'avertissement et de refus forment une **liste close** de `kesh-core` — les dix-sept codes d'avertissement de
l'AC-7 et les deux de `controler_inscription`, et les **cinq** refus `VAT_*` (`VAT_PERIODICITY_INCOMPATIBLE`,
`VAT_FLAT_RATE_NOT_ALLOWED`, `VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, et `VAT_SETTINGS_REASON_REQUIRED`, qui
y figure bien que l'API le décide, AC-11, pour que l'écran le traduise aussi) ; un test lit cette liste et exige, pour chaque
code, sa clé dans les **quatre** catalogues, et une table de l'écran (code → clé) qui a exactement les mêmes codes,
dans les deux sens (patron de la garde G24, `textes_coherents.rs:2701`) : un code sans libellé s'afficherait brut.
L'extracteur de G24, `cles_de_la_table_des_reason` (`textes_coherents.rs:2618`), est lié à la constante
`OUVERTURE_DES_REASON` : il se **paramètre** par l'ouverture de la table (ses témoins gardés), jamais ne se recopie.

**Les gardes Vitest de l'i18n, que la fiche ne nommait pas** (C-3-27) — chacune rougit sur une forme de libellé, et
se tient par la même tâche (T6) :
- **Forme des tables** : comme `MANUAL_STATEMENT_REASON_LABELS` (`manual-statement-reason-label.ts`, lu par un test
  Rust), un seul objet `export const … = {` par table, **une entrée par ligne**, clé littérale en début de ligne, repli
  compris, **aucun commentaire dans le bloc** ; deux tables (avertissements, refus), donc deux familles dynamiques
  (`vat-settings-warning-`, `vat-settings-refusal-`). Les méthodes, périodicités, modes et natures s'écrivent en clés
  **littérales** (un `i18nMsg` par valeur), sans famille dynamique.
- **`i18n-keys.test.ts`** : en plus de `sitesTotal` (recompté), chaque famille dynamique entre à `MOTIFS_DYNAMIQUES`
  (valeurs écrites en dur), à `CARDINALITES` (longueur de la table importée), à `SITES_GABARIT_ATTENDUS` (fichier et
  préfixe), et `ATTENDU.sitesGabarit` passe de 12 à 14 (à recompter à la fusion : les stories de l'epic y touchent
  aussi) ; `sitesNonResolus` (31 à la base) ne bouge pas si aucun premier argument n'est ni littéral ni gabarit — un
  relais local d'`i18nMsg` le ferait changer, et se déclare alors (les « 6 relais » sont comptés).
- **`i18n-libelle-en-dur.test.ts`** : une fonction `*Label`, `*Text` ou `*Display` qui retourne un littéral sans passer
  par `i18nMsg` est refusée ; **`i18n-entrees-a-variables.test.ts`** : un repli et un catalogue qui portent `{ $year }`
  s'accordent avec l'appel qui passe `year`, dans les quatre locales — ⚠️ **pour les seuls sites à clé littérale**
  (`sitesAVariables`, `i18n-entrees-a-variables.test.ts:125` : `if (site.arg?.kind !== 'literal') continue;`) : les
  libellés **paramétrés** des avertissements, servis par la table et un site à gabarit, échappent aux maillons
  site ↔ repli et repli ↔ catalogue (seul l'accord entre locales les voit). Leur garde est donc écrite par la story
  (C-3-30) : `kesh-core` déclare, pour chaque code d'avertissement, le nom de ses paramètres (`year`, `years`…) ; le
  test Rust de la liste close exige que l'entrée des **quatre** catalogues porte exactement ces variables, et un test
  Vitest rend chaque libellé de la table avec ses paramètres dans les quatre locales sans qu'aucun `{ $x }` ne survive
  (patron « aucun placeholder ne survit au rendu » du même fichier, `:243`) ; `params.years`, une liste, se met en texte
  (années jointes) avant l'appel, Fluent ne prenant que des variables plates ; **`i18n-un-repli-par-cle.test.ts`** et
  **`i18n-repli-divergent-actif.test.ts`** : une clé n'a qu'un repli.

**AC-17 — Manuel et API.**
- `docs/manual/fr/user-manual.tex` : une section *Paramètres TVA* — du nom de l'écran (*Paramètres → TVA*), **jamais**
  « Réglages » : la garde G2 `aucun_renvoi_au_menu_reglages` (`tests/textes_coherents.rs:168`) refuse le mot
  capitalisé « Réglages » sous toute forme dans les trois manuels français, le `README.md` et `.env.example`
  (C-3-23) — (assujettissement daté au jour, année civile et non
  exercice, méthodes, périodicités admises, convenu et reçu, conventions de saisie, ce que Kesh refuse, ce dont il
  avertit, le motif et l'audit, « non assujettie » par défaut), renvoi depuis la ligne `\textbf{Taux TVA}` (`:1704`)
  et depuis `\subsection{Décompte TVA}` (`:5066`) ; les points de droit à confirmer y sont dits comme tels.
  ⚠️ La ligne `\textbf{Taux TVA}` est lue par la garde G1 `le_manuel_cite_les_taux_poses_par_kesh`
  (`crates/kesh-db/src/repositories/vat_rates.rs:386`) : le renvoi s'y ajoute **sur la même ligne de source**, sans
  la couper ni en retirer les quatre taux ; et aucun taux d'avant 2024 (2,5 %, 3,7 %, 7,7 %, toute graphie) ne paraît
  dans la section neuve, fût-ce en exemple historique (la même garde lit tous les `.tex` de `docs/manual/fr`). La
  section ne dit pas non plus « autre société », « toutes les sociétés » ni `companies` (motif `MULTI_SOCIETE` de la
  garde G18, `textes_coherents.rs:1462`, qui lit aussi le catalogue `fr-CH` par G18-ter : les libellés neufs y sont
  soumis de même) ;
- `docs/api-external.md` : ligne *Paramètres TVA* au tableau du § 7 (`:241`), note des mutations réservées (patron de la
  note ¹, `:1587`), les réglages TVA ajoutés à la liste des opérations d'administration fermées aux clés du § 4
  (« création et modification des taux de TVA… », `:82`), `dryRun`, avertissements et codes d'erreur neufs au § 10 ;
- gardes de texte : `tests/textes_coherents.rs` rejoué à cette tâche (G4-bis et G4-ter : aucun numéro de compte cité en
  exemple hors d'un plan livré ; G25 : « compte analytique » ; G26 : aucun nom tiers — l'exemple de numéro TVA est
  celui, à somme de contrôle valide, de la documentation de `CheNumber`) ;
- **aucun PDF** commité (régénérés à la release).

**AC-18 — Non-régression.** Une société sans inscription ni année se comporte exactement comme avant (aucune route
existante ne lit encore ces tables) ; l'onboarding n'écrit rien dans les deux tables (aucun réglage par défaut :
l'assujettissement se déclare, C-3-8) ; les tests d'onboarding et de comptage de tables restent verts.

**AC-19 — E2E et recette visuelle.**
- E2E Playwright neuve `frontend/tests/e2e/vat-settings.spec.ts`, sur l'**année courante** (calculée dans la spec
  depuis le jour de Zurich — `todayInZurich()` de `tests/e2e/helpers/api-fixtures.ts:527`, jamais `new Date()` ni
  `Date.now()`, que la garde `src/lib/shared/utils/local-date-guard.test.ts` refuse dans les specs ; sélecteurs par
  `data-testid`, non par libellé français, que `src/lib/shared/e2e-selecteurs-traduits.test.ts` refuse —, jamais écrite en dur : le serveur E2E tourne sur l'horloge réelle, et une année figée
  rendrait le statut du jour « non assujettie » dès l'année suivante) ; `seedTestState('with-company')` en
  `beforeAll`, patron des 145 specs (`helpers/test-state.ts`) : `truncate_all` vide les deux tables (elles entrent à
  `TABLES_TO_TRUNCATE`, AC-14) et pose la société du seed CI en `Independant`
  (`crates/kesh-db/src/test_fixtures.rs:69,112`) — aucune spec ne laisse l'`org_type` changé : seules les specs
  d'onboarding le choisissent, sur le preset `fresh`, et toute spec réensemence le sien ; déclarer une inscription couvrant l'année
  courante ; régler cette année en effective, trimestriel, convenu (statut du jour « assujettie ») ; en changer la
  méthode pour la TDFN, en semestriel (le trimestriel n'y est pas admis) → avertissement `MID_YEAR_CHANGE`, motif
  exigé, enregistré ; la liste des périodicités suit la méthode ;
  le taux forfaitaire n'est pas offert, avec sa phrase d'explication (société du seed CI, non association) — le refus
  `400 VAT_FLAT_RATE_NOT_ALLOWED` lui-même se vérifie par l'API (`authedApiContext`), l'écran ne permettant pas de le
  provoquer ; une inscription qui chevauche la première → refus `409 VAT_REGISTRATION_OVERLAP` affiché ; supprimer
  l'année (en cours d'année : `MID_YEAR_CHANGE`, motif exigé) ; un Comptable (utilisateur créé par `createUser`, `helpers/api-fixtures.ts:37`) est redirigé. La
  base E2E persiste d'un passage à l'autre : la spec **supprime ses inscriptions et ses années** en tête et en fin de
  test (`afterEach` par l'API, même en cas d'échec), une inscription laissée par un passage interrompu rendant le
  suivant `409 VAT_REGISTRATION_OVERLAP` ; le nettoyage supprime **les années d'abord, avec un `reason`** (la
  suppression d'une année en cours émet `MID_YEAR_CHANGE`, `exception` : sans motif, `400
  VAT_SETTINGS_REASON_REQUIRED` et rien n'est supprimé), puis les inscriptions, et échoue bruyamment s'il ne vide
  pas tout.
- Vitest : client API, validation du dialogue (périodicités par méthode, champs du reçu), regroupement des
  avertissements, page.
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva1-3/captures/` ; chemin aligné sur le dépôt réel des
  captures à la revue de code P1, L9) : la carte de *Paramètres* ; l'écran
  vide (non assujettie) ; le dialogue d'inscription ; l'écran avec une inscription et deux années ; le dialogue d'une
  année en effective puis en TDFN (périodicités filtrées) ; le mode reçu (champs d'autorisation) ; les
  avertissements avec motif exigé ; un refus (le chevauchement d'inscriptions).

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [x] **T0 — Étape 0** : relire au code chaque ligne citée (elles valent à `fb291efc2`, plus tva1-1a fusionnée) ;
  écart déclaré au Change Log, ligne lue citée. Relire la fiche et le code de tva1-1a : `VatMethod`, garde
  d'onboarding exposée, horodatage de sa migration, entrées de `ABSENCES_ADMISES_EPIC_37`.
- [x] **T1 — Domaine** (AC-4 à AC-7, AC-9) : tests des constantes, des périodes complètes, des refus, de chaque
  avertissement (émis et non émis) et du statut à une date ; puis `kesh-core/src/accounting/vat_settings.rs`.
- [x] **T2 — Migration et schéma** (AC-1 à AC-3, AC-14) : tests de contraintes sur le squash (rouges : tables
  absentes), puis migration, squash, `migrations_fresh_install`, ligne d'audit et compteurs recomptés, P6 inspecté
  (`total` et soustracteur de la fenêtre du même pas), listes et totaux codés en dur de l'AC-14 mis à jour (`EMPTY_BEFORE_RESET` de `onboarding_audit_e2e.rs` compris).
- [x] **T3 — Dépôt** (AC-8, AC-9) : tests du dépôt (CRUD scopé, verrou optimiste, `status_at`, chargeur) et de la
  garde `ACCROCHE-TVA-4` ; puis `entities/vat_settings.rs`, `repositories/vat_settings.rs`.
- [x] **T4 — API** (AC-10 à AC-13) : `crates/kesh-api/tests/vat_settings_e2e.rs`, puis `routes/vat_settings.rs`,
  erreurs neuves (`errors.rs`), montage dans `lib.rs`, `audit_labels`, registre d'audit, `admin_pat_denied_e2e`,
  extracteurs `impl_validation_extractor!`, ordre des contrôles (AC-6, C-3-25), `EXCEPTIONS` de `dates_recues_garde.rs` et tests de
  `dates_bornes_e2e.rs` (AC-12), `admin-manual.tex` (« N des M routes », AC-14).
- [x] **T5 — Sauvegarde et export** (AC-14) : tests d'aller-retour et d'import ancien, puis inventaire, absences
  admises, export CSV.
- [x] **T6 — Écran** (AC-15, AC-16) : Vitest, puis feature et route, carte de *Paramètres*, clés i18n ×4,
  `sitesTotal` et les déclarations de familles de `i18n-keys.test.ts` (AC-16).
- [x] **T7 — Manuel et API** (AC-17) ; le compte du registre dans `docs/manual/fr/admin-manual.tex:3703` (AC-14), de pair avec T4.
- [x] **T8 — E2E et captures** (AC-19) ; non-régression (AC-18).
- [x] **T9 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-db`), gate frontend, E2E
  partiel des specs touchées et neuves ; ne déclarer que ce qui a tourné, avec ses chiffres.
- [x] **T10 — Traçage** : ouvrir (ou faire ouvrir par l'orchestrateur, aucun accès GitHub pour l'agent) l'issue des
  collectivités publiques et fondations (AC-6, limite, Q-3-4) et celle du changement d'`org_type` d'une société
  qui a une année en taux forfaitaire (Q-3-3, refus proposé) ; les citer au Change Log.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

- **`companies.org_type`** : `VARCHAR(20)`, `CHECK (BINARY org_type IN (BINARY 'Independant', BINARY 'Association', BINARY 'Pme'))`
  (`crates/kesh-db/migrations/20260404000001_initial_schema.sql:9,16`) ; entité `OrgType`
  (`crates/kesh-db/src/entities/company.rs:14-40`). ⚠️ Il **se modifie** (`repositories/companies.rs:916,932`) : une
  société qui cesse d'être `Association` garde ses années en taux forfaitaire — cette story ne touche pas la route
  des sociétés (Q-3-3).
- **`companies.ide_number`** : forme normalisée `CHE[0-9]{9}` (`initial_schema.sql:8,21`), même forme que
  `vat_registrations.vat_number`. Le numéro TVA est l'IDE suivi de `TVA` : on ne le **dérive** pas de
  `ide_number` (une inscription passée peut porter un autre numéro ; l'IDE est facultatif) ; l'écran pré-remplit
  le numéro avec l'IDE de la société s'il existe (C-3-2).
- **`CheNumber`** (`crates/kesh-core/src/types/che_number.rs:30-80`) : normalise (`CHE-109.322.551 TVA` → `CHE109322551`,
  suffixes `MWST`/`TVA`/`IVA` retirés, `VAT` ajouté par cette story, C-3-16), vérifie le modulo 11, `formatted()` ; à réutiliser, jamais recopier.
- **`fiscal_years`** (`initial_schema.sql:39-53`) : exercices comptables, sans lien avec l'année de TVA (civile).
- **Audit** : `audit_log::insert_in_tx` + `NewAuditLogEntry::for_actor(user_id, api_key_id, action, entity_type,
  entity_id, details)` dans la transaction (`routes/vat.rs:354-366`) ; liste close des actions et types
  (`crates/kesh-api/src/audit_labels.rs`, clés `audit-log-<préfixe>-<code>`, `:260`) gardée par
  `tests/audit_label_registry.rs` (diff bilatéral, extracteur de littéraux : écrire l'action **en littéral** à la
  position d'argument, sans quoi le site devient « indirect » et doit être inscrit à `SITES_INDIRECTS`).
- **Patron de route admin** : `routes/vat.rs` — `assert_onboarding_complete` (`:199`, privé à `fb291efc2`, exposé
  par tva1-1a), verrou `bank_accounts::acquire_company_sentinel_lock` (`:319`), validations en messages littéraux,
  audit dans la transaction ; montage `lib.rs:325-618` (bloc `KESH-ADMIN-ROUTES-BEGIN/END`, compté à `:328`) et
  `:1314` (lectures).
- **Horloge** : `state.horloge.aujourd_hui()` (`crates/kesh-api/src/services/poignees.rs:62`), jour de Zurich,
  injectable en test : l'état de test reçoit une horloge fixe par `tests/common/horloge.rs::avec_horloge` (le
  serveur E2E servi, lui, n'est jamais sourd à l'heure réelle). ⛔ La garde `tests/date_du_jour_garde.rs` (listes
  closes, égalité stricte) rougit sur toute forme qui tire le jour d'ailleurs que de l'horloge — `.date_naive(`,
  `CURDATE(`, `UTC_DATE(`, et, dans `crates/*/src`, `DATE(` en SQL et `.date()` en Rust (famille 4) : le code neuf ne
  les emploie pas (l'année d'une date se lit par `Datelike::year`, la date du jour par `state.horloge`).
- **Plage des dates** : `kesh_core::dates` (`ANNEE_MIN`, `ANNEE_MAX`, `:13,16`) et `dates_recues::borner` (`:55`).
- **Sauvegarde** : `crates/kesh-db/src/backup.rs` — `TABLES_TO_TRUNCATE` (`:46`), `ABSENCES_ADMISES_EPIC_37` (`:170`,
  garde : entrée ≥ `PREMIERE_MIGRATION_EPIC_37` `:239` dont le SQL la crée).
- **Export global** : `crates/kesh-api/src/exports/global.rs:124-175` (`TABLES_HORS_EXPORT` `:175`).
- **Écran** : patron de page de paramètres groupée `frontend/src/routes/(app)/settings/vat-rates/` et de feature
  récente `frontend/src/lib/features/exchange-rates/` (écran, client API, libellés, tests).

### Décisions propres à la story

Consignées au registre `_bmad-output/implementation-artifacts/epic-tva-1-choix-autonomes.md`, entrées C-3-1 à
C-3-30 (C-3-10 à C-3-12 : validation P1 ; C-3-13 à C-3-16 : validation P2 ; C-3-17 à C-3-19 : validation P3 ;
C-3-20 et C-3-21 : validation P4 ; C-3-22 : validation P5 ; C-3-23 : validation P6 ;
C-3-24 à C-3-27 : validation P7 ; C-3-28 à C-3-30 : validation P8, C-3-28 amendant C-3-24). L'essentiel : migration `20261203000003` (C-3-1) ; numéro normalisé, suffixe d'affichage (C-3-2) ; listes
d'énumération seules en `CHECK` (C-3-3) ; trois natures d'avertissement, motif exigé pour les seules exceptions
(C-3-4) ; point d'accroche des dépôts gardé (C-3-5).

### Pièges

- **Ne pas dériver la méthode de l'exercice** : l'année de TVA est civile ; un exercice décalé (1.7-30.6) chevauche
  deux années de TVA.
- **`registered_to` est inclusif** (dernier jour assujetti) ; `vat_rates.valid_to` est **exclusif** : ne pas
  recopier la comparaison de `has_overlap_in_category` telle quelle.
- **Les contrôles lisent l'état sous le verrou** (années voisines, inscriptions, `org_type`, dépôts) : deux
  enregistrements simultanés ne doivent pas se valider l'un contre l'état d'avant l'autre.
- **`dryRun` et l'enregistrement partagent la même fonction** : une divergence ferait accepter ce que la simulation
  a annoncé refusé.
- **Les avertissements se jugent par différence** (AC-7, C-3-24, C-3-28) : un écart déjà présent avant la mutation,
  **à la même nature**, n'exige pas de nouveau un motif ; un `to_verify` devenu `exception` l'exige. **Les refus ont un ordre** (AC-6, C-3-25).
- **Avertissements calculés contre l'année `N-1` telle qu'elle est en base** ; les années réglées `N+1` à `N+3`
  sont réévaluées, et de même après une mutation d'inscription, selon les règles « Années suivantes » et
  « Couverture modifiée par une inscription » de l'AC-7 (jamais de refus, motif compté).
- **Fichiers communs** avec tva1-1a/1b (migrations, `backup.rs`, `global.rs`, `audit_labels`, `settings/+page.svelte`,
  catalogues) et tva1-4 (lecture de l'AC-9) : un bloc par story, compteurs recomptés à la fusion.

### Project Structure Notes

Fichiers neufs : `crates/kesh-core/src/accounting/vat_settings.rs`,
`crates/kesh-db/migrations/20261203000003_vat_settings.sql`, `crates/kesh-db/src/entities/vat_settings.rs`,
`crates/kesh-db/src/repositories/vat_settings.rs`, `crates/kesh-api/src/routes/vat_settings.rs`,
`crates/kesh-api/tests/vat_settings_e2e.rs`, `frontend/src/lib/features/vat-settings/`,
`frontend/src/routes/(app)/settings/vat/`, `frontend/tests/e2e/vat-settings.spec.ts`. Modifiés : ceux cités ci-dessus.

### References

- Conception finale de la TVA opposable (hors dépôt) : § 0 (principes 4, 5, 7), § 1.4 (taux forfaitaire et
  `org_type`), § 2.1, § 2.2, § 2.3 (pour mémoire : hors TVA-1), § 9.1, § 11 (risque 3), § 12 (TVA-1, ligne 1.3).
- Note de droit (hors dépôt) : § 1, § 2, § 3.1, § 3.2, § 4.1, § 5, § 9.3, § 11.
- `_bmad-output/planning-artifacts/epic-tva-1-codes.md` ; fiche `tva1-1a-codes-tva-serveur.md` (choix C-1-1, C-1-7,
  C-1-14).
- `CLAUDE.md` : *Migration breaking policy* (P1 à P8), *Review Iteration Rule*, *Recette visuelle*.

## Notes de version

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents) : la release porte des
  migrations, non breaking.
- **Paramètres TVA** : *Paramètres → TVA* date l'assujettissement au jour (inscriptions successives, numéro
  `CHE-…-TVA`) et règle chaque année civile : méthode (effective, taux de la dette fiscale nette, taux forfaitaire),
  périodicité, convenu ou reçu, autorisation de l'AFC, prix saisis TVA comprise, arrondi aux 5 centimes. Kesh refuse
  une périodicité que la méthode n'admet pas et le taux forfaitaire hors des associations ; il avertit sur les durées
  minimales, les délais d'annonce et les seuils, et exige un motif pour s'écarter d'une règle — tout est écrit au
  journal d'audit. Une société sans réglage reste non assujettie.
- **Sauvegarde antérieure** : une sauvegarde d'avant cette release se réimporte, mais sans réglages TVA ; l'Administrateur
  les ressaisit (*Paramètres → TVA*), la société restant non assujettie d'ici là.
- **API** : routes neuves `/api/v1/vat-settings` (lecture pour toute clé, écriture réservée à l'Administrateur dans
  l'interface), avec simulation `dryRun`.

## Questions produit

Reportées au registre `epic-tva-1-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-3-1** — Périodicités du taux forfaitaire (la note de droit ne confirme que l'annuel, § 3.2). *Proposition* : les quatre
  admises, avertissement `to_verify` pour les trois non annuelles, constante unique à corriger.
- **Q-3-2** — Durée avant le passage de l'effective à la TDFN : « trois ans » (loi) ou « trois périodes complètes »
  (Info TVA 12) ? *Proposition* : trois périodes complètes, constante nommée, avertissement seulement.
- **Q-3-3** — Une société qui cesse d'être `Association` alors qu'une année est en taux forfaitaire : faut-il refuser
  le changement d'`org_type`, ou avertir ? *Proposition* : rien dans cette story ; issue à ouvrir, refus proposé.
- **Q-3-4** — Collectivités publiques et fondations (taux forfaitaire) non modélisées par `org_type`. *Proposition* :
  limite écrite et issue (T10).
- **Q-3-5** — Retrait rétroactif d'une autorisation par l'AFC (art. 80 OTVA) sur une année **déposée** : le refus
  `VAT_YEAR_FILED` le bloque ; la voie serait la réouverture du dépôt (TVA-4.4). *Proposition* : garder le refus, la
  réouverture le levant.
- **Q-3-7** — Radiation en cours d'année après le dépôt d'une période : `registered_to` avant la fin de l'année
  change la couverture d'une année qui porte une période déposée, donc `VAT_YEAR_FILED` (le refus se juge par année,
  non par période). *Proposition* : garder le refus par année, la réouverture du dépôt (TVA-4.4) le levant ; un refus
  par période (la période qui contient un jour modifié) se décidera en TVA-4 avec `vat_returns`.
- **Q-3-6** — Motif exigé pour les seuls avertissements de nature `exception` (non pour les « à vérifier »).
  *Proposition* : oui, pour ne pas exiger un motif à chaque réglage en TDFN ou en annuel.

## Dev Agent Record

### Agent Model Used

Agent de développement (`bmad-dev-story`, mode non interactif), le 2026-12-04.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/tva1/tva13/` : `t2-rouge.log` (rouge du schéma), `regen.log`
(squash), `t2-cible2.log` (gate ciblé), `final.log` (nextest complète), `final2/`, `final3/` (gate frontend),
`e2e-final2/` (E2E partiel). Captures sous `kesh-gate-logs/epic-tva/tva1/tva1-3/captures/` (onze, thème clair).

### Completion Notes List

**Étape 0 (T0) — points « à recontrôler », lignes lues :**
- `frontend/src/lib/shared/i18n-entrees-a-variables.test.ts:125` : `if (site.arg?.kind !== 'literal') continue;` ;
  `:243` : `it('aucun placeholder ne survit au rendu, dans les quatre locales', () => {` — prémisses de C-3-30 vraies.
- `crates/kesh-api/tests/textes_coherents.rs:2610` : `const OUVERTURE_DES_REASON: &str = "export const
  MANUAL_STATEMENT_REASON_LABELS";` ; `:2618` : `fn cles_de_la_table_des_reason(source: &str)` — paramétré par
  `cles_d_une_table(source, ouverture)`, l'ancienne fonction devenue son appel ; `g24_l_extracteur_de_la_table_des_reason`
  vert (gate ciblé et complet).
- `crates/kesh-db/src/test_fixtures.rs:69` (« org_type `Independant` »), `:112` (`… 'CH', 'Independant', 'FR', 'FR')`),
  `:432` (`for table in TABLES_TO_TRUNCATE {`) ; `crates/kesh-api/src/routes/test_endpoints.rs:192` (`truncate_all(&state.pool)`) — sans écart.
- `crates/kesh-core/src/dates.rs:16` : `pub const ANNEE_MAX: i32 = 9999;` — sans écart.
- Règle de différence (C-3-28) : prouvée par `difference_un_ecart_confirme_est_rendu_et_exige_le_motif`, **constaté
  rouge** sous une clé sans la nature (mutation temporaire de `Avertissement::cle`), vert une fois rétablie.
- Ordre de l'AC-6 : `validation_avant_version` (`vat_settings_e2e.rs`) — champs d'autorisation en `agreed` et `version`
  périmée → `400 VALIDATION_ERROR`, en mutation et en `dryRun` ; version périmée et périodicité incompatible → `409`.
- tva1-1a relue : `VatMethod` (`vat_codes.rs:97`), garde d'onboarding `pub(crate)` (`routes/vat.rs`), migration
  `20261203000001`, absences admises `vat_code_equivalences`, `vat_codes` — sans écart.

**Ce qui est livré** (AC-1 à AC-19) : domaine `kesh-core::accounting::vat_settings` (énumérations, quatorze constantes
dont six « à confirmer » listées par `CONSTANTES_A_CONFIRMER`, couverture par la réunion, périodes complètes, refus
dans l'ordre de l'AC-6, dix-neuf avertissements, différence à la clé `(code, année, nature)`, années suivantes et
couverture modifiée, statut à une date) ; migration `20261203000003_vat_settings` ; dépôt `vat_settings` (CRUD scopé,
verrou optimiste, `load_for_company`, `status_at` générique et sur connexion, `year_has_filed_period` marqué
`ACCROCHE-TVA-4` et gardé) ; routes `/api/v1/vat-settings` (sept, dont cinq mutations Administrateur, `dryRun`, motif,
audit `vat_settings.changed`) ; `.keshbackup` (inventaire, absences admises), export global (deux CSV) ; écran
*Paramètres → TVA* et carte de *Paramètres* ; textes des quatre langues ; manuel utilisateur, guide d'API, ordre des
verrous. `CheNumber` retire le suffixe `VAT`.

**Tests ajoutés** (de `037ef9d28`, base de la branche, à `d9ffb62ef`) : `kesh-core` 63 (`vat_settings_tests.rs`) + 1
(`che_number`) ; `kesh-db` 4 (`vat_settings_schema.rs`) + 4 (`vat_settings_repository.rs`) ; `kesh-api` 11
(`vat_settings_e2e.rs`) + 2 (unitaires de `routes/vat_settings.rs`) + 2 (G28, `textes_coherents.rs`) + 3
(`dates_bornes_e2e.rs`) + 1 (`admin_backup_e2e.rs`) + 1 (`admin_full_import_e2e.rs`) ; Vitest 19 (quatre fichiers) ;
Playwright 2 (`vat-settings.spec.ts`).

**Rouge d'abord, ce qui a été constaté** : le domaine (`che_number` `VAT`, la liste « à confirmer », C-3-28 par
mutation) ; le schéma (trois tests rouges sur le squash d'avant, tables absentes — le quatrième passait **à vide**,
d'où un témoin positif ajouté) ; les garde-compteurs i18n (« expected 4198 to be 4114 », « expected 187 to be 178 ») et
la garde des titres d'onglet ; l'E2E (avertissement attendu à tort, corrigé). Les tests d'API et d'écran ont été
écrits avec le code, non constatés rouges un à un : écart à la consigne « tests d'abord », déclaré.

**Gates réellement exécutés** :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (sous mem-guard,
  env.sh 3), au dernier commit de code Rust.
- nextest ciblé (place 2, dev4), 23 binaires et les bibliothèques des trois crates : 2379 exécutés, 2378 passés,
  1 échec (`q_taux_tva_date`, ci-dessous), 7 ignorés.
- **nextest complète** (`place.sh 2 nextest.sh 3 final`, profil ci, base remise à zéro) au commit `ccb630032` :
  **7444 exécutés, 7443 passés, 1 échec, 20 ignorés**. L'échec : `kesh-api::dates_bornes_e2e q_taux_tva_date`
  (deux essais) — **hors périmètre, préexistant sur la branche de l'epic** : depuis le lot P2/P3 de la revue de
  tva1-1a, `GET /vat-rates?date=` hors plage rend un `400` JSON « paramètre « date » invalide » (enveloppe `requete()`
  de `routes/vat.rs`) là où le test attend la classe `CRequete` (400 en texte avec le marqueur de plage). Déterministe
  (vu au ciblé et au complet) ; diagnostiqué, non corrigé (code de tva1-1a) ; issue proposée. Les deux commits
  suivants (`3965bb57f`, `d9ffb62ef`) ne touchent que trois fichiers du frontend, qu'aucun test Rust ne lit.
- **Gate frontend** (`front.sh 3`) : `final2` au commit `3965bb57f` et `final3` au dernier commit de code
  `d9ffb62ef` : check 0, lint-i18n-ownership 0, test:unit **6589/6589 (375 fichiers)**, build 0. (`final` à
  `ccb630032` : 1 échec, la garde des titres d'onglet, corrigé par `3965bb57f`.)
- **E2E partiel** (`place.sh 2 e2e.sh 3 e2e-final2 3463`) au code de `d9ffb62ef` : `vat-settings.spec.ts` (2),
  `homepage-settings.spec.ts` (3, la page *Paramètres* touchée), `vat-rates-form.spec.ts` (2, la carte voisine) et la
  spec temporaire des captures (1, non versionnée) : **8/8 passés**. Premier passage (`e2e-final`) : 2 échecs de la
  story (attente d'un avertissement qui ne vient pas pour une année entièrement couverte ; touche Échap qui fermait le
  dialogue dans la spec des captures), corrigés.

**P1 à P8** : P1/P2/P2-bis — DDL seul, non breaking, aucun bump. P3 — sans objet. P5 — ligne d'audit
(`tracked-by-sqlx`) et compteurs **recomptés** : 101 fichiers, 101 lignes, `yes` 14 + `tracked-by-sqlx` 87 = 101.
P6 — `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` inspecté : `migrations_upgrade_path.rs`, couplage
positionnel assumé avec garde-fou, `total` 100 → 101 **et** soustracteur 66 → 67 (frontière 34), généalogie,
doc-comment, messages `:49`, `:51`, `:248` ; `sauvegarde_avant_migration.rs:28,43`, `pre_upgrade_backup/tests.rs:195,
202,517`, `grouped_settlements.rs:1304` et les tests de backfill (`common::migrations_before`) : résolus par version.
P7 — DDL seul, `every_data_backfill_migration_is_triaged` vert sans entrée. P8 — la migration n'a pas changé après son
premier passage ; son empreinte est inscrite à `migrations.sha384`. Squash régénéré (`scripts/regen-test-schema.sh`,
client `skip-ssl` par `MYSQL_HOME`), `test_schema_guard` vert ; `migrations_fresh_install` liste les deux tables.

**Listes et totaux codés en dur, recomptés** : `TABLES_EN_ATTENTE` (+2) ; `audit_route_registry.rs` — `LIB_ROUTES`
171 → 176, `traced` 163 → 168, `sans_ecriture` 139 → 144, `tout` 175 → 180, registre 175 → 180 ; manuel
d'administration « 168 des 176 », « 168 + 4 + 4 = 176 » ; `admin_pat_denied_e2e` 61 → 66 couples, répartition
(15, 46) → (15, 51) ; `dates_recues_garde` 75 → 78 ; `admin_full_export_e2e` 47 → 49 ; `EMPTY_BEFORE_RESET` +2 ;
`admin_backup_e2e` 10 → 12 tables « baseline > 0 » ; `i18n-keys.test.ts` `sitesTotal` 4114 → 4198, `sitesGabarit`
12 → 14, deux familles ; `i18n-libelle-en-dur.test.ts` 178 → 187 (`conforme` 157 → 166). Tous à recompter à la
fusion avec les autres stories de l'epic.

**Écarts à la fiche** : (1) le refus `VAT_*` en JSON n'est pas traduit côté serveur (fiche : « français littéral »),
conforme ; (2) l'aller-retour colonne par colonne est dans `admin_backup_e2e.rs` (fiche) et l'import d'une sauvegarde
sans les tables dans `admin_full_import_e2e.rs` (patron de tva1-1a) ; (3) la garde Rust de la liste close s'appelle
G28 (C-3-35) ; (4) le dépôt expose une forme sur connexion en plus de la forme générique (C-3-31) ;
(5) écart de processus : deux remplacements de texte faits par script (une ligne de `accounting/mod.rs`, trois clés
de `VatSettingsScreen.svelte` alors neuf) au lieu de l'outil d'édition, contraire à la consigne commune ; sans effet
sur le contenu.

**Choix** : C-3-31 à C-3-36 au registre. **Questions produit** : aucune nouvelle (Q-3-1 à Q-3-7 suivies).
**Issues à ouvrir** (T10, textes dans `kesh-gate-logs/epic-tva/tva1/issues-a-ouvrir.md`, n° 9 à 11) : le rouge
`q_taux_tva_date` (tva1-1a) ; Q-3-3 (changement d'`org_type` avec une année en taux forfaitaire) ; Q-3-4
(collectivités publiques et fondations).

### File List

Neufs : `crates/kesh-core/src/accounting/vat_settings.rs`, `crates/kesh-core/src/accounting/vat_settings_tests.rs`,
`crates/kesh-db/migrations/20261203000003_vat_settings.sql`, `crates/kesh-db/src/entities/vat_settings.rs`,
`crates/kesh-db/src/repositories/vat_settings.rs`, `crates/kesh-db/tests/vat_settings_schema.rs`,
`crates/kesh-db/tests/vat_settings_repository.rs`, `crates/kesh-api/src/routes/vat_settings.rs`,
`crates/kesh-api/tests/vat_settings_e2e.rs`, `frontend/src/lib/features/vat-settings/` (`VatSettingsScreen.svelte`,
`VatSettingsScreen.test.ts`, `vat-settings-labels.ts`, `vat-settings-labels.test.ts`, `vat-settings.api.ts`,
`vat-settings.api.test.ts`, `vat-settings.types.ts`, `vat-settings.validate.ts`, `vat-settings.validate.test.ts`),
`frontend/src/routes/(app)/settings/vat/+page.svelte`, `frontend/src/routes/(app)/settings/vat/+page.ts`,
`frontend/tests/e2e/vat-settings.spec.ts`.

Modifiés : `crates/kesh-core/src/accounting/mod.rs`, `crates/kesh-core/src/types/che_number.rs`,
`crates/kesh-db/migrations.sha384`, `crates/kesh-db/src/backup.rs`, `crates/kesh-db/src/entities/mod.rs`,
`crates/kesh-db/src/repositories/mod.rs`, `crates/kesh-db/test-schema/0001_schema_squash.sql`,
`crates/kesh-db/tests/migrations_fresh_install.rs`, `crates/kesh-db/tests/migrations_upgrade_path.rs`,
`crates/kesh-api/src/audit_labels.rs`, `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/exports/csv_tables.rs`,
`crates/kesh-api/src/exports/global.rs`, `crates/kesh-api/src/lib.rs`, `crates/kesh-api/src/pre_upgrade_backup/tests.rs`,
`crates/kesh-api/src/routes/mod.rs`, `crates/kesh-api/tests/admin_backup_e2e.rs`,
`crates/kesh-api/tests/admin_full_export_e2e.rs`, `crates/kesh-api/tests/admin_full_import_e2e.rs`,
`crates/kesh-api/tests/admin_pat_denied_e2e.rs`, `crates/kesh-api/tests/audit_route_registry.rs`,
`crates/kesh-api/tests/dates_bornes_e2e.rs`, `crates/kesh-api/tests/dates_recues_garde.rs`,
`crates/kesh-api/tests/exports_global_e2e.rs`, `crates/kesh-api/tests/onboarding_audit_e2e.rs`,
`crates/kesh-api/tests/textes_coherents.rs`, `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`,
`docs/MULTI-TENANT-SCOPING-PATTERNS.md`, `docs/api-external.md`, `docs/manual/fr/admin-manual.tex`,
`docs/manual/fr/user-manual.tex`, `docs/migrations-idempotence-audit.md`, `frontend/src/lib/shared/i18n-keys.test.ts`,
`frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`, `frontend/src/routes/(app)/settings/+page.svelte`,
`_bmad-output/implementation-artifacts/epic-tva-1-choix-autonomes.md`,
`_bmad-output/implementation-artifacts/sprint-status.yaml`, cette fiche.

## Change Log

- 2026-12-03 — Fiche écrite (agent de fiche, `bmad-create-story`, mode non interactif) : 19 AC, 11 tâches ; signal de
  splitting préventif déclaré (six crates ou paquets), découpe tva1-3a / tva1-3b proposée ; choix C-3-1 à C-3-9 et
  questions Q-3-1 à Q-3-6 au registre. Statut `drafted`.
- 2026-12-03 — **Validation P1** (passe de validation, contexte frais ; rapport `tva1-3-validate-p1.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW. Remédiés tous les onze : signal de splitting retiré (cinq modules, décompte
  de l'orchestrateur) ; liste des sites P6 complétée (total codé en dur `migrations_upgrade_path.rs:142`) ; sites de
  l'export CSV complétés (chargeur, assemblage, en-tête, total `45` d'`admin_full_export_e2e.rs:282`) ; contrôle de
  l'année `N+1` promu du Pièges à l'AC-7 avec ses tests ; `ANNOUNCEMENT_DEADLINE_PASSED` passé d'`exception` à
  `to_verify` (donnée absente de Kesh) ; exemple de numéro TVA à somme de contrôle valide ; `CHECK` à la forme du
  dépôt (`BINARY 'x'`) ; `version` pour une année absente et date mal formée au contrat de l'API ; couverture d'une
  inscription (ajout ou retrait) liée au refus d'année déposée ; seuil de libération limité à la lettre a ; refus des
  champs d'autorisation en convenu inscrit au registre (C-3-10).
- 2026-12-03 — **Validation P2** (passe de validation, contexte frais ; rapport `tva1-3-validate-p2.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 7 MEDIUM, 12 LOW. Remédiés tous les dix-neuf : P6 — le soustracteur `total - 65` de
  `migrations_upgrade_path.rs:245` bouge avec `total` (67 avec tva1-1a et tva1-3) ; listes et totaux codés en dur
  ajoutés à l'AC-14 (`TABLES_EN_ATTENTE` de `pre_upgrade_backup/tests.rs:53` ; `audit_route_registry.rs:1212`,
  `:1269`, `:1739`, `:1787`, + 5 chacun) ; `VAT_YEAR_FILED` n'interdit plus les conventions `prices_include_vat` et
  `round_payable_to_5ct` (conception § 2.1, C-3-13) ; test « année suivante » contradictoire avec la table
  (suppression de `N` sur `N-1` inconnue) remplacé par une règle « année précédente inconnue » et des cas vérifiables ;
  réévaluation étendue à `N+1`…`N+3` et aux mutations d'inscription (C-3-14) ; E2E sur l'année courante et non 2026
  écrite en dur ; refus du taux forfaitaire vérifié par l'API (l'écran ne l'offre pas), refus affiché à l'écran
  remplacé par le chevauchement. LOW : annuel confirmé pour le taux forfaitaire (Q-3-1, constante et avertissement) ;
  `reason?` dans tout corps de mutation ; signature `controler_annee(operation, contexte)` ; suffixe `VAT` retiré par
  `CheNumber` (C-3-16) ; citation du `CHECK` d'`org_type` ; fenêtre d'import gardée par `ABSENCES_ADMISES_EPIC_37`
  (`post_restore.rs:992-1012`) ; § 4 de `docs/api-external.md` ; test reçu + TDFN admis ; `rules` dans
  `GET /vat-settings` (DRY, C-3-15) ; `MID_YEAR_CHANGE` à la suppression ; `scripts/regen-test-schema.sh` nommé ;
  `YEARLY_RETURN_TOO_EARLY` sur année inconnue (`to_verify`).
- 2026-12-03 — **Validation P3** (passe de validation, contexte frais ; rapport `tva1-3-validate-p3.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW. Remédiés tous les douze : la liste close `EMPTY_BEFORE_RESET` du test de
  remise à zéro rougit sur les deux tables neuves (AC-14, T2) ; `YEARLY_RETURN_TOO_EARLY` réavertissait une année
  annuelle qui prolonge l'annuel de `N-1` (condition « `N-1` non connue en annuel », cinq cas de test, C-3-18) ;
  l'horloge de test des tests d'intégration est `tests/common/horloge.rs::avec_horloge`, non la variable de processus
  `KESH_TEST_INSTANT` (AC-13, Dev Notes, avec les formes que refuse `date_du_jour_garde.rs`). LOW : couverture par la
  réunion des inscriptions (AC-5, AC-10) ; `VAT_FLAT_RATE_NOT_ALLOWED` à la création et au passage à `flat_rate`
  seulement (C-3-17) ; `NEW_REGISTRANT_NET_TAX_RATE` pour toute inscription (C-3-19) ; assistant d'audit et
  `SITES_INDIRECTS` (AC-11) ; `404` du `DELETE` d'une année absente (AC-12) ; sites P6 `:51` et `:248` ; prérequis et
  ordre de `scripts/regen-test-schema.sh` ; garde des libellés (liste close ↔ quatre catalogues ↔ écran) ; gardes de
  `textes_coherents.rs` ; nettoyage de l'E2E et `createUser` ; note de version sur la sauvegarde antérieure ; Q-3-7.
  Symptômes grepés dans la fiche et le registre (`KESH_TEST_INSTANT`, `EMPTY_BEFORE_RESET`, `première`, `total - 65`).
- 2026-12-03 — **Validation P4** (passe de validation, contexte frais ; rapport `tva1-3-validate-p4.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW. Remédiés tous les dix : la migration crée ses tables par `CREATE TABLE` sans
  `IF NOT EXISTS`, verdict P5 `tracked-by-sqlx` — la forme conditionnelle faisait rougir la garde
  `absences_admises_epic_37_sont_gardees` (`backup.rs:1168`) (AC-1, AC-14, C-3-20) ; contrat d'extraction de l'AC-12 :
  `impl_validation_extractor!`, énumérations en `String` lues par `FromStr`, `date` de `GET /status` analysé à la main
  (le `Json` nu du patron `routes/vat.rs` rendait `422`, un `Query` daté un `400` en texte) ; inventaire clos
  `EXCEPTIONS` de `dates_recues_garde.rs` (classe B) et tests de `dates_bornes_e2e.rs` (AC-12, T4). LOW : `CHECK`
  du numéro en `BINARY` (collation insensible à la casse) ; réunion propagée à `YEAR_NOT_REGISTERED`,
  `YEAR_PARTIALLY_REGISTERED` et `NEW_REGISTRANT_NET_TAX_RATE` (inscription jointive), « connue » = réglée dans
  `YEARLY_RETURN_TOO_EARLY`, refus `VAT_YEAR_FILED` d'une inscription borné aux années réglées (C-3-21) ; codes
  `403` de la clé `read` et de la clé `read-write` (AC-13) ; E2E : méthode cible TDFN semestriel, suppression de
  l'année avec motif, nettoyage années d'abord et avec `reason` ; T10 : issue de Q-3-3. Les cinq cas de
  `YEARLY_RETURN_TOO_EARLY`, l'horloge `avec_horloge`, `date_du_jour_garde`, `EMPTY_BEFORE_RESET` et les lignes
  d'`exports_global_e2e.rs` relus au code, sans écart. Symptômes grepés dans la fiche et le registre
  (`IF NOT EXISTS`, `verdict`, `REGEXP`, `une inscription couvre`, `C-3-19`).
- 2026-12-03 — **Validation P5** (passe de validation, contexte frais ; rapport `tva1-3-validate-p5.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. Remédiés tous les six : `le_manuel_dit_le_compte_du_registre`
  (`audit_route_registry.rs:1335`) lit `admin-manual.tex:3703` (« 159 des 167 », « 159 + 4 + 4 = 167 ») et rougit sur
  les cinq routes neuves : le `.tex` du manuel d'administration entre à l'AC-14 (MEDIUM). LOW : `dryRun` n'exige jamais
  le motif et se lit à la main (C-3-22) ; clés de l'écran préfixées `vat-settings-` (lint d'ownership) ; fichier de
  l'aller-retour de sauvegarde nommé (`admin_backup_e2e.rs`) ; citation du `CHECK` `BINARY` de `exchange_rates`
  (`:138`) ; le P4 relu au code (extracteur, `EXCEPTIONS`, classe B, `403`, réunion, `CHECK BINARY`) sans autre écart.
  Symptômes grepés dans la fiche et le registre (`159`, `167`, `dryRun`, `:87`, `vat-settings-`).
- 2026-12-03 — **Validation P6** (passe de validation, contexte frais ; rapport `tva1-3-validate-p6.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW. Remédiés tous les cinq : la section du manuel utilisateur et la ligne du
  § 7 du guide d'API s'appelaient « Réglages TVA », que la garde G2 `aucun_renvoi_au_menu_reglages`
  (`textes_coherents.rs:168`) refuse dans les trois manuels et le `README.md` — renommées « Paramètres TVA », du nom
  de l'écran, notes de version comprises (AC-17, C-3-23 ; MEDIUM). LOW : la ligne `\textbf{Taux TVA}` que touche le
  renvoi est lue par la garde G1 `le_manuel_cite_les_taux_poses_par_kesh` (`vat_rates.rs:386`), et le texte neuf est
  soumis au motif `MULTI_SOCIETE` de G18 / G18-ter ; l'E2E prend l'année de `todayInZurich()` et des `data-testid`
  (gardes `local-date-guard.test.ts`, `e2e-selecteurs-traduits.test.ts`) ; l'aller-retour de `admin_backup_e2e.rs`
  compare colonne par colonne (`column_snapshot`) et recompte le commentaire « les 10 tables ». Prémisses de la P5
  relues au code sans écart (`audit_route_registry.rs:1335,1344`, `admin-manual.tex:3703`, `lint-i18n-ownership.js:184-193`,
  `admin_backup_e2e.rs:725-736`, `exchange_rates.sql:87,138`) ; gardes qui lisent un manuel ou `docs/` inventoriées
  (`textes_coherents.rs`, `audit_route_registry.rs`, `vat_rates.rs`, `reports_e2e.rs`, `mcp_matrice_manuel.rs`,
  `configuration_transmise.rs`) ; `exports_global_e2e.rs` relu (le test des colonnes `DECIMAL`, `:2717`, n'est pas
  touché : aucune colonne `DECIMAL` neuve). Symptômes grepés dans la fiche et le registre (`Réglages`, `dix noms`,
  `todayInZurich`).
- 2026-12-03 — **Validation P7** (passe de validation, contexte frais ; rapport `tva1-3-validate-p7.md` hors dépôt) :
  0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW. Remédiés tous les sept : les avertissements d'une mutation se jugent **par
  différence** (état après moins état avant) — par état seul, la modification d'une convention ou d'une année voisine
  faisait réexiger un motif pour une `exception` déjà enregistrée (AC-7, AC-11, C-3-24 ; MEDIUM) ; l'AC-16 ne nommait
  pas les déclarations de familles dynamiques de `i18n-keys.test.ts` (`MOTIFS_DYNAMIQUES`, `CARDINALITES`,
  `SITES_GABARIT_ATTENDUS`, `sitesGabarit` 12 → 14), la forme imposée des tables (patron G24) ni les gardes
  `i18n-libelle-en-dur`, `i18n-entrees-a-variables`, `i18n-un-repli-par-cle`, `i18n-repli-divergent-actif` (C-3-27 ;
  MEDIUM) ; l'AC-15 (« le message du serveur ») contredisait l'AC-12 et l'AC-16 (« l'écran traduit par le code »)
  (C-3-26 ; MEDIUM). LOW : ordre des contrôles d'une mutation (AC-6, C-3-25) ; conditions d'émission de
  `REGISTRATION_YEARS_NOT_SET` et d'`EXEMPTION_THRESHOLD` (AC-7) ; dates de l'écran par `formatSwissDate` et
  `todayLocal`, erreurs par `errorMessageOf` (AC-15) ; renvoi du registre des choix (C-3-1 à C-3-27) rendu à jour dans
  les Dev Notes. Prémisses de la P6 relues au code sans écart (G1 `vat_rates.rs:387`, G2 `textes_coherents.rs:168`,
  G18 `:1462`, spec E2E et ses deux gardes Vitest, `column_snapshot` `admin_backup_e2e.rs:220`) ; AC-7 relu cas par cas
  contre `droit-tva.md` § 1, 2, 3.2, 4.1, 5, 11, sans écart de droit ; RBAC et multi-société des sept routes relus sans
  écart. Symptômes grepés dans la fiche et le registre (`message du serveur`, `traduit par le code`, `C-3-22`,
  `sitesGabarit`).
- 2026-12-03 — **Validation P8** (huitième et dernière passe permise, contexte frais ; rapport
  `tva1-3-validate-p8.md` hors dépôt) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW. Remédiés tous les huit dans la fiche et
  le registre (C-3-28 à C-3-30). MEDIUM : (1) la différence des avertissements sur la clé `(code, params.year)` tenait
  pour « déjà présent » un `to_verify` devenu `exception` (cas refait à la main : `N-2` non réglée puis créée en TDFN
  devant `N-1`, `N` effectives et `N+1` en TDFN) — clé `(code, params.year, nature)`, `params.year` sur tout
  avertissement d'année, test ajouté (AC-7, C-3-28) ; (2) `REGISTRATION_YEARS_NOT_SET` d'une inscription en cours
  listait les années jusqu'à 9999 — plage bornée à l'année du jour ou à celle de `registered_from` (AC-7, C-3-29) ;
  (3) la règle de différence contredisait l'émission « à la modification » de `REGISTRATION_YEARS_NOT_SET` et
  d'`EXEMPTION_THRESHOLD` (clé sans `params.year`) — ils sont, avec `MID_YEAR_CHANGE`, des avertissements d'opération,
  hors différence (AC-7) ; (4) l'AC-16 attribuait à `i18n-entrees-a-variables.test.ts` la garde des libellés
  paramétrés, qu'il ne voit pas (sites à clé littérale seuls) — garde propre (paramètres déclarés par code, variables
  des quatre catalogues, rendu sans `{ $x }`) (AC-16, C-3-30). LOW : les `VALIDATION_ERROR` de `kesh-core` sortent
  d'une fonction pure de validation appelée avant la base, sans quoi l'ordre de l'AC-6 rendait `409` avant `400` ;
  `seedTestState('with-company')` en `beforeAll` de l'E2E (société `Independant` ; aucune spec ne laisse l'`org_type`
  changé : seules les specs d'onboarding le choisissent, sur `fresh`, et toute spec réensemence) ; liste close
  nommée (dix-neuf avertissements, cinq refus `VAT_*` dont `VAT_SETTINGS_REASON_REQUIRED`) ; extracteur de G24
  paramétré, non recopié. Prémisses de la P7 relues au code sans autre écart : `i18n-keys.test.ts:1376-1385`
  (`sitesTotal` 4114, `sitesNonResolus` 31, `relais` 6, `sitesGabarit` 12), `MOTIFS_DYNAMIQUES` `:1417`,
  `CARDINALITES` `:1500`, `SITES_GABARIT_ATTENDUS` `:1591`, assertions `:1796-1806` ; G24 `textes_coherents.rs:2701`
  ; `errorMessageOf` `error-message.ts:59`, `formatSwissDate` `swiss-date.ts:67`, `todayLocal` `local-date.ts:13` ;
  quatre cas de « Années suivantes » et de « Par différence » refaits à la main, justes. Symptômes grepés dans la
  fiche et le registre (`params.year)`, `C-3-24`, `C-3-27`, `entrees-a-variables`).
  **À recontrôler à l'étape 0 du développement (T0), ligne lue citée au Change Log** — remédiations écrites après la
  dernière passe permise, relues par personne :
  - `frontend/src/lib/shared/i18n-entrees-a-variables.test.ts:125` filtre toujours `site.arg?.kind !== 'literal'`
    (prémisse du MEDIUM 4) et `:243` porte le test « aucun placeholder ne survit au rendu » (patron de C-3-30) ;
  - `crates/kesh-api/tests/textes_coherents.rs:2610` (`OUVERTURE_DES_REASON`) et `:2618`
    (`cles_de_la_table_des_reason`) : l'extracteur se paramètre sans casser `g24_l_extracteur_de_la_table_des_reason` ;
  - `crates/kesh-db/src/test_fixtures.rs:69,112` (`org_type` `Independant` du preset `with-company`), `:432` (boucle
    de `truncate_all` sur `TABLES_TO_TRUNCATE`) et `crates/kesh-api/src/routes/test_endpoints.rs:192` (le seed
    tronque d'abord) ;
  - `crates/kesh-core/src/dates.rs:16` (`ANNEE_MAX`, la borne que C-3-29 évite d'atteindre) ;
  - la règle de différence de l'AC-7 (clé avec la nature, avertissements d'opération hors différence) se prouve par
    les tests unitaires de T1 avant le code — en particulier le cas de C-3-28, à constater rouge sous une clé sans la
    nature ;
  - l'ordre de l'AC-6 : un corps aux champs d'autorisation en `agreed` **et** à `version` périmée rend `400
    VALIDATION_ERROR`, non `409` (test à ajouter à T4).
- 2026-12-04 — **Développement** (agent de développement, `bmad-dev-story`, mode non interactif). Étape 0 : les six
  points « à recontrôler » relus, lignes citées au Dev Agent Record (`i18n-entrees-a-variables.test.ts:125,243`,
  `textes_coherents.rs:2610,2618`, `test_fixtures.rs:69,112,432`, `test_endpoints.rs:192`, `dates.rs:16`, C-3-28 constaté
  rouge sous une clé sans la nature, ordre de l'AC-6 testé) — sans écart. T1 à T10 faits ; commits `f66208f8c`
  (serveur), `5f9e0de18` (écran, E2E), `ccb630032` (documentation), `3965bb57f` et `d9ffb62ef` (écran : titre
  d'onglet, colonnes ; E2E). Gates : fmt et clippy verts ; nextest complète **7444 exécutés, 7443 passés, 1 échec hors
  périmètre** (`dates_bornes_e2e::q_taux_tva_date`, préexistant depuis la revue de tva1-1a, issue proposée), 20
  ignorés, au commit `ccb630032` ; gate frontend au dernier commit de code `d9ffb62ef` (`final3`) : check, lint,
  **6589/6589 Vitest (375 fichiers)**, build verts ; E2E partiel **8/8** (`vat-settings`, `homepage-settings`,
  `vat-rates-form`, captures). Choix C-3-31 à C-3-36 au registre ; onze captures hors dépôt. Statut `review`.
- 2026-12-04 — **Revue de code P1** (passe complète, trois lentilles, modèle A ; rapport hors dépôt
  `tva1-3-review-p1.md`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW**, tous dans le périmètre. Remédiation (agent de
  remédiation), chaque prémisse relue au code avant correctif :
  - **M1 corrigé** — prémisse confirmée (`git diff epic/tva-1-codes...` du squash : 103 insertions, 56 suppressions,
    préambules `/*!40101 SET character_set_client` et `NOTE_VERBOSITY` d'un autre client). Squash repris de
    `epic/tva-1-codes` et réduit à l'en-tête (100 → 101 migrations) et aux deux blocs `vat_registrations` et
    `vat_years`, dans la forme `/*!50503 …*/` des autres tables, à leur place alphabétique après `vat_rates` (patron
    du L-1 de tva1-1a) : le diff du squash contre la branche de l'epic ne compte plus que 1 suppression et 47 ajouts.
    Vérifié par `test_schema_guard` (`squash_matches_real_schema_structure` et les cinq autres, verts).
  - **M2 corrigé** — prémisse confirmée (`vat_settings.rs:693`, `fr-CH/messages.ftl:4947,4988`, leurs trois
    traductions, les deux replis, `user-manual.tex:5074,5080`, `api-external.md:1655,1775`). La règle légale
    (collectivités publiques, associations, fondations ; art. 37 al. 5 LTVA, art. 97 OTVA) puis la limite de Kesh
    (sociétés de type Association seulement) sont dites séparément dans le message du refus, l'aide de l'écran (quatre
    locales et replis), le doc-comment de `Refus`, le commentaire d'en-tête de l'écran, le manuel et le guide d'API.
    Tests : `refus_du_taux_forfaitaire_dit_la_loi_puis_la_limite_de_kesh` (Rust) et « le taux forfaitaire : la règle
    de la loi, puis la limite de Kesh » (Vitest, repli = catalogue FR), rouges sur l'ancien texte par construction.
    Le comportement ne change pas (Q-3-4, issue n° 11 déjà proposée). C-3-39.
  - **L1 corrigé** — l'E2E relit l'année par l'API (`net_tax_rate`, `half_yearly`) au lieu d'un texte non vide, et
    compare le refus du chevauchement au texte traduit de `VAT_REGISTRATION_OVERLAP`.
  - **L2 corrigé** — prémisse confirmée (`VatSettingsScreen.svelte:249-251` rechargeait sans toucher `dialogue`).
    Après un `409 OPTIMISTIC_LOCK_CONFLICT`, `rafraichirDialogue` reprend la ligne à jour (sa `version`), garde la
    saisie et refait la simulation ; une ligne disparue ferme le dialogue (refus en notification). Test Vitest : le
    nouvel essai porte la version 3 relue. C-3-40.
  - **L3 corrigé** — `offeredMethods(rules, current)` garde la méthode courante de l'année modifiée ; deux tests
    (logique pure, écran : la liste montre et sélectionne `flat_rate`). C-3-40.
  - **L4 corrigé** — prémisse confirmée (`vat_settings.rs:748` comptait la valeur brute, `routes/vat_settings.rs:363`
    rognait après). `valider_champs_annee` rogne une seule fois, contrôle la longueur rognée et rend la référence
    rognée, que la route enregistre. Test `reference_afc_rognee_avant_le_controle_de_longueur`.
  - **L5 corrigé** (second remède du rapport) — le doc-comment de `CONSTANTES_A_CONFIRMER` nomme les sites de texte
    qui recopient « trois périodes » (`PERIODES_MIN_EFFECTIVE_AVANT_TDFN`) et « 100 000 francs » (`SEUIL_LIBERATION`) ;
    « 60 jours » (`DELAI_ANNONCE_JOURS`) est confirmé, hors liste.
  - **L6 corrigé** — `MID_YEAR_CHANGE` se lit « changement d'une année déjà commencée » (quatre locales, repli,
    manuel) ; comportement de l'AC-7 inchangé. C-3-41.
  - **L7 corrigé** — `REGISTRATION_YEARS_NOT_SET` borné à `ANNEES_NON_REGLEES_MAX` = 50 premières années. Une
    première borne à 10 a fait rougir `vat_settings_e2e::crud_des_inscriptions_et_des_annees` (onze années d'un cas
    réel, `rp1-full.log`) : relevée à 50, cas réel de onze années ajouté au test
    `registration_years_not_set_bornee_vers_le_passe`. C-3-38.
  - **L8 corrigé** — `year_has_filed_period` générique en exécuteur (`Acquire`), comme l'AC-8 et `status_at` ; test du
    dépôt appelé sur la transaction et sur le pool ; note sur le patron `status_at_on` si le corps rendait un handler
    non `Send` (C-3-31). C-3-37 remplace C-3-32.
  - **L9 corrigé** — chemin des captures de la fiche aligné sur `kesh-gate-logs/epic-tva/tva1/tva1-3/captures/`.
  - Rejetés : aucun. Renvoyés en issue : aucun.
  - Symptômes grepés sur le dépôt (code, tests, quatre catalogues, replis, manuel, `docs/`) : « réservé(e) aux
    associations », « Vereinen vorbehalten », « riservato alle associazioni », « reserved for associations », « hors
    d'une association », « en cours d'année » et ses traductions ; restent la fiche (ligne 106, Dev Notes) et l'entrée
    C-3-3 du registre, qui nomment la règle telle que Kesh l'applique ; relevés datés laissés tels quels.
  - Tests neufs (de `4cf3565c2` à ce commit) : 3 Rust (`kesh-core`), 4 Vitest ; un test Rust et un E2E modifiés.
  - Gates : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert (0 avertissement) ; nextest **complète**
    (kesh-db touché), place 2, `rp1-full2` : **7447 exécutés, 7446 passés, 1 échec hors périmètre**
    (`dates_bornes_e2e::q_taux_tva_date`, préexistant, issue n° 9 proposée), 20 ignorés ; gate frontend `rp1-front`
    (check, lint-i18n-ownership, **6593/6593 Vitest, 375 fichiers**, build) vert ; E2E partiel `rp1-e2e`, port 3463 : **7/7**
    (`vat-settings`, `homepage-settings`, `vat-rates-form` ; la spec temporaire des captures, non versionnée, non
    rejouée). Un premier passage nextest (`rp1-full`, borne de L7 à 10) rendait 2 échecs, dont celui de L7 corrigé
    ci-dessus.
- 2026-12-05 — **Revue de code P2** (passe ciblée, une lentille, modèle B ; rapport hors dépôt
  `kesh-gate-logs/epic-tva/tva1/tva1-3-review-p2.md`) : CRITICAL 0 · HIGH 0 · MEDIUM 0 · LOW 5.
  - **L-1 corrigé** — l'aide « le taux forfaitaire n'est pas offert » est conditionnée à
    `!methods.includes('flat_rate')` (prémisse lue : l. 550 testait `rules.flatRateAllowed`, alors que la liste reçoit
    la méthode courante) ; assertion d'absence de l'aide ajoutée au test L3 de l'écran.
  - **L-2 corrigé** — la troncature à 50 années de `REGISTRATION_YEARS_NOT_SET` est dite au manuel FR (« la liste
    s'arrête aux cinquante premières ») ; `docs/api-external.md` ne décrit pas ce code : rien à y changer.
  - **L-3 corrigé** — test d'API `reference_afc_enregistree_rognee` (`vat_settings_e2e`) : `"  AFC-1  "` relu
    `AFC-1`, 64 caractères entourés d'espaces admis et stockés rognés.
  - **L-4 corrigé** — entrée C-3-32 du registre annotée « remplacé par C-3-37 ».
  - **L-5 rejeté** — prémisse fausse : `main`, l'epic et la story ont la même forme d'en-têtes du squash ; les comptes
    `/*!50503` et `/*!40101` ne diffèrent que des tables ajoutées. Renvoyé en issue : aucun.
  - Fichiers de production : `VatSettingsScreen.svelte` seulement (L-1) ; kesh-db non touché.
  - Gates : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert ; nextest ciblée `binary(vat_settings_e2e)`
    **12/12** (place 2, `review-p2`) ; frontend : check 0 erreur, lint-i18n-ownership, Vitest **6593/6593** (6 tranches,
    375 fichiers), build verts ; E2E partiel `vat-settings`, port 3463 : **2/2**.
- **Revue de code P3** (passe ciblée sur `c0a070575`, modèle C) : 0 CRITICAL, 0 HIGH, **0 MEDIUM**, 2 LOW — boucle close.
  L-P3-1 consigné au registre comme choix d'affichage (C-3-42) ; L-P3-2 (date d'une annotation du registre) corrigé.
  Aucune ligne de production touchée. Tendance : P1 complète 0/0/2/9 → P2 ciblée 0/0/0/5 → P3 ciblée 0/0/0/2. Statut
  `done` (2026-12-05). Écran : les réglages TVA iront dans l'onglet TVA de *Paramètres* (`/settings/vat`), qu'un epic
  interne prépare (décision du mainteneur du 2026-12-04) ; l'écran de cette story s'y rangera.
