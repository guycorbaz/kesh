# Story tva4b-2 — L'écriture de décompte dans la concordance et comme pièce

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en mode non interactif, sur `epic/tva-4b-comptabiliser`
(tête 61cf2ecb7, kickoff ; le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82,
88-gels, une partie de l'Epic 83, stories 84-1 à 84-5 de l'Epic 84 ; 84-6a, 84-6b, 84-7 non développées). Fiches sœurs
tva4b-1 et tva4b-6 écrites en même temps, non lues à l'écriture (elles n'existaient pas) ; **lues à la validation P1**
(2026-12-10) : la table d'historique de tva4b-1 (C-0-11) et les noms que tva4b-6 attend de cette fiche sont repris
ci-dessous. Ce que cette story attend des fiches sœurs est à la section « Dépendances » et se recontrôle à l'étape 0
(T0). Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti à la TVA qui comptabilise ses décomptes dans Kesh**,
je veux que la **concordance** de la période ne prenne pas l'écriture de décompte pour un écart, mais me signale une
écriture de décompte **datée d'une autre période**, et que l'écriture de décompte montre comme **justificatifs** les
pièces du dépôt (le PDF du portail, le XML envoyé),
afin de garder une concordance qui ne crie qu'à bon escient après chaque comptabilisation, et de retrouver la pièce
légale de chaque écriture de décompte depuis le journal et le grand livre.

- Epic **TVA-4b** (« Comptabiliser et payer le décompte de TVA », #397 ; numéro d'epic à attribuer, clés provisoires
  `tva4b-…`), story **tva4b-2** du découpage du kickoff. Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`, ligne tva4b-2.
- **Serveur seulement** ; l'écran (libellés, lien, captures) est tva4b-6. Deux touches d'écran **mécaniques**, imposées
  par des gardes existantes (G33 (g) et `i18n-keys.test.ts`) : une ligne de table de libellés et sa liste de garde
  (AC-6). Voir « Dérogation à la règle de splitting ».
- **Aucune migration.** Aucune route neuve ; deux routes existantes gagnent des **ajouts** de contrat (concordance : un
  genre d'écart, un champ d'écart `settledVatReturn`, un champ de résultat `settlementEntries` ; justificatifs : un
  genre, deux champs facultatifs `vatReturnId` et `documentKind`).
- Issue : `refs #397` (commits) ; aucune issue fermée par cette story.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 3.2** : « La concordance compare, pour une période, l'impôt du formulaire au **mouvement complet** des
  comptes de TVA due et d'impôt préalable. […] Chaque écart se liste ligne à ligne : […] **une écriture de décompte
  d'une autre période (§ 6.3)** ; […] ».
- **Conception § 6.3** : « L'action “Comptabiliser” propose **une** écriture, datée de la fin de la période : en
  effective, le mouvement de la période sur la TVA due et sur l'impôt préalable passe au compte de décompte (rôle
  `VatSettlement`) ; […] pour un rectificatif ou une concordance, seul le delta se comptabilise. **Le PDF du portail est
  le justificatif de cette écriture.** »
- **Conception § 6.2** : les pièces (`xml_sent`, `portal_pdf`, `other`) « sont emportées par le `.keshbackup`. Elles
  s'affichent comme **justificatifs de l'écriture de décompte** (`GET /api/v1/journal-entries/:id/documents`). »
  Conservation 10 ans, 20 ans pour les immeubles (art. 70 al. 2-3, 42 al. 6 LTVA).
- **Principe 5** (§ 0) : refuser l'impossible, avertir sur le discutable. **Consignes de l'epic** : signaler, jamais
  bloquer, sauf certitude ; générique (toutes périodicités, les trois sortes de dépôt) ; aucun code du jeu suisse en dur.
- **Registre de l'epic** : C-0-3 (lignes tirées de l'instantané), C-0-4 (delta d'un rectificatif ou d'une
  concordance), C-0-5 (annulation par contre-passation, `settlement_entry_id` redevient `NULL`), C-0-8 (date proposée :
  fin de la période, autre date admise avec avertissement), **C-0-11** (la migration de tva4b-1 crée
  `vat_return_settlement_cancellations` : l'écriture annulée et sa contre-passation restent reconnues ; la concordance
  exclut la paire et la nomme).

## Contexte au code (relevé à 61cf2ecb7)

### La concordance de la période (83-3a)

- **Calcul pur** — `crates/kesh-core/src/accounting/vat_concordance.rs` :
  - `LigneDeConcordance` (`:76-95`) : une ligne du grand livre (écriture, date, compte, rôle, débit, crédit, `vat`) ;
    construite par le dépôt (`kesh-db/src/repositories/vat_concordance.rs:142`) et par trois aides de tests
    (`vat_concordance_tests.rs:158`, `:886`, `:945`) — ajouter un champ touche ces quatre sites.
  - `GenreEcartConcordance (5)` (`:178-192`), liste fermée écrite par la macro `liste_fermee!` (`:136-176`) :
    `UNCODED_LINE_ON_VAT_ACCOUNT`, `CODED_LINE_NOT_COUNTED`, `TAX_LINE_OFF_VAT_ACCOUNT`, `TAX_LINE_ON_OTHER_SIDE`,
    `TAX_AMOUNT_DEVIATION`.
  - `CoteTva::du_role` (`:235-241`) : seuls `VatPayable` et `VatRecoverable` comptent ; **le compte de décompte
    (`VatSettlement`) n'est pas lu**.
  - `EcartConcordance` (`:281-317`), `MembreGrandLivre` (`:272-277`), `ConcordanceTva` (`:330-338`),
    `InvariantConcordance` (`:342-358`).
  - `mouvement` (`:414-420`), `classer` (`:461-510` : sur un compte de TVA, une ligne sans code → `LigneSansCode`,
    `:480-482`), `concorder` (`:607-756`) : la boucle `for l in &e.grand_livre` (`:661-698`) ajoute le mouvement de
    **chaque** ligne au membre « grand livre » (`:663-664`) et à `CompteLu` (`:665-678`), puis compare à l'effet au
    formulaire et classe ; l'invariant `difference = Σ effets` (`:707-726`).
  - Garde : la propriété tirée au hasard exige que le tirage atteigne **chaque** genre
    (`vat_concordance_tests.rs:1046-1049`, `GenreEcartConcordance::ALL`) ; aller-retour des listes fermées (`:733-738`).
- **Lecture** — `crates/kesh-db/src/repositories/vat_concordance.rs` : `lignes_de_concordance` (`:48-90`), une requête
  propre (clause (i) : toutes les lignes des comptes `VatPayable`/`VatRecoverable` ; clause (ii) : lignes codées
  suisses `base`/`tax` sur tout autre compte), aucune jointure aux documents ni aux décomptes.
- **Service** — `crates/kesh-api/src/services/concordance_tva.rs:35-79` : un `ReadSnapshot`, le formulaire et son
  entrée (`formulaire_tva_et_entree_sur`), `lignes_de_concordance`, `comptes_designes_et_roles`, puis `concorder` ;
  invariant rompu → `tracing::error!` + `AppError::Internal`. Version tracée : `services/rapports.rs:1038`
  (`report.generated`, `vat-concordance`) ; route `routes/vat_periods.rs:99`.
- **Constat** : aucune occurrence de l'écriture de décompte dans ces trois fichiers (vérifié : `grep -n settlement` ne
  rend rien). Les lignes de l'écriture de décompte sur les comptes de TVA sont **sans code** (D-1.2) : sans cette
  story, elles paraissent en `UNCODED_LINE_ON_VAT_ACCOUNT`, avec pour effet tout le mouvement de la période — le faux
  écart que la conception interdit.
- **La période** : `services/formulaire_tva.rs:92` `periode_du_chemin` refuse le numéro `0` : la concordance de 83-3a ne
  porte que sur une période de l'année (mois, trimestre, semestre, année entière en périodicité annuelle), jamais sur la
  concordance annuelle (`period = 0`).
- **Libellés à l'écran** : `frontend/src/lib/features/vat-form/vat-concordance-labels.ts:17-23`
  (`CONCORDANCE_KIND_LABELS`, une entrée par ligne), lue par la garde G33 (g) de
  `crates/kesh-api/tests/textes_coherents.rs` (en-tête `:38`, test `:5610-5700`) qui exige l'égalité, **dans les deux
  sens**, avec `GenreEcartConcordance::ALL` et la clé `vat-form-concordance-kind-<valeur>` dans les quatre catalogues ;
  liste attendue de `frontend/src/lib/shared/i18n-keys.test.ts:1883-1886` ; un genre inconnu s'affiche par son code brut
  (`vat-concordance-labels.ts:42-46`). Catalogues : `crates/kesh-i18n/locales/fr-CH/messages.ftl:5903` et suivantes
  (de-CH `:5806`, en-CH `:5812`, it-CH `:5807`).

### La concordance annuelle (84-5)

- `crates/kesh-api/src/services/concordance_annuelle.rs` lit le grand livre de l'année par
  `formulaire_tva::entree_de_la_periode_sur` → `kesh_db::repositories::vat_form::lignes_codees_suisses`, dont la requête
  **joint `vat_codes`** (`vat_form.rs`, `JOIN vat_codes c ON c.id = l.vat_code_id`) : elle ne lit **que des lignes
  codées**, compare des **chiffres** (instantanés contre formulaires), jamais le mouvement des comptes de TVA. Les lignes
  sans code de l'écriture de décompte n'y entrent pas : **rien à changer**, un test de non-régression (AC-4).

### Les justificatifs d'une écriture (55-3a)

- `crates/kesh-report/src/documents.rs` : **une** union de rattachements écrite une fois
  (`union_des_rattachements`, `:163-220`, cinq branches, `BRANCHES = 5`, `:224`, liées par `lier`, `:228-243`), lue par
  `entries_with_documents` (`:249-266` : `hasDocuments` du journal, `journal_report.rs:208`, et du grand livre,
  `general_ledger.rs:957`) et par `documents_of_entry` (`:273-305` : `GET /journal-entries/{id}/documents`). Le même
  constructeur garantit « `hasDocuments` vrai **si et seulement si** la liste est non vide » (en-tête `:16-17`).
  `EntryDocumentKind` (`:55-81` : `Invoice`, `CreditNote`, `SupplierDocument`, codes 0-2, ordre d'affichage),
  `EntryDocument` (`:105-121`), filtre de société sur **chaque** table de chaque branche (KF-002, `:38-41`), gardes
  `l_union_a_autant_de_parametres_que_lier_en_pose`, `chaque_table_porte_le_filtre_de_societe`,
  `genres_dans_l_ordre_d_affichage` (`:317-347`).
- Service : `crates/kesh-api/src/services/ecritures.rs:295-308` (`justificatifs` : `EXIGENCE_JUSTIFICATIFS`, société,
  écriture `404` hors société, puis `documents_of_entry`) ; route `routes/journal_entries.rs:745-757`, montée
  `lib.rs:1421-1422`. Tests : `crates/kesh-report/tests/documents.rs` (matrice des branches) et
  `crates/kesh-api/tests/journal_entry_documents_e2e.rs` (route, rôles, `404`).
- **DRY** : la branche « pièces du décompte → écriture de décompte » est une **sixième branche de la même union** —
  ni requête à part, ni second chemin : `hasDocuments` suit alors par construction. La fiche 84-6a l'a laissée
  expressément à « Comptabiliser et payer » (84-6a, Dev Notes, « Justificatifs d'une écriture »).
- Écran : `frontend/src/lib/features/reports/entry-documents.ts:39-48` (`readerOf`, `switch` sans défaut) et
  `reports.types.ts:571` (`EntryDocumentKind`) ne connaissent pas un quatrième genre : **tva4b-6** (D-6.2).

### Les pièces (84-6a, non développée) et la sauvegarde

- Table `vat_return_documents` (migration `20261211000001_vat_returns.sql:173-200`) : `vat_return_id`, `company_id`,
  `kind` (`xml_sent`, `portal_pdf`, `other`), `storage_path`, `original_filename`, `mime_type`, `size_bytes`, `sha256`,
  `uploaded_at`, `uploaded_by` ; FK `vat_return_id` (index de la FK). `vat_returns.settlement_entry_id` (`:75`, FK
  `fk_vat_returns_settlement_entry`, `:94-95`, index de même nom au squash) ; **pas d'unicité** sur cette colonne à ce commit — tva4b-1 l'ajoute
  (`uq_vat_returns_settlement_entry`, sa migration, AC-1 (i), C-1-15).
- 84-6a (fiche `ready-for-dev`) sert `GET /api/v1/vat-returns/{id}/documents` et `GET …/documents/{docId}` (tout rôle
  authentifié, toute clé ; `404 VAT_RETURN_DOCUMENT_NOT_FOUND`, `410 VAT_RETURN_DOCUMENT_GONE`).
- **`.keshbackup`** (`crates/kesh-db/src/backup.rs`) : les trois tables de l'Epic 84 sont à `TABLES_TO_TRUNCATE`
  (`:67-69`) et aux absences admises (`:289-302`) ; `read_referenced_files` (`:626-…`) lit déjà
  `vat_return_documents.storage_path`/`sha256` (troisième requête, `:651`), et l'import aussi
  (`admin_backup/import.rs:119-121`) ; garde `colonnes_storage_path_inventaire_clos` (`backup.rs:2839`). La sauvegarde
  emporte les tables entières, colonnes comprises : `settlement_entry_id` y est déjà ; la colonne `payment_entry_id` et
  la table d'historique `vat_return_settlement_cancellations` de tva4b-1 (AC-1 et AC-3 de tva4b-1 : absences admises,
  `TABLES_TO_TRUNCATE`, export) y entrent par tva4b-1. **Cette story n'ajoute ni table, ni colonne, ni fichier
  référencé** (AC-8).

### Les autres lecteurs du mouvement des comptes de TVA (inventaire, AC-9)

trois relevés, car un compte de TVA se lit de trois façons. (1) `grep -rln "VatPayable\|VatRecoverable" crates/*/src
| grep -v test` rend **vingt-deux** fichiers (vingt et un `.rs` et l'extrait de rejeu
`kesh-db/src/post_restore/20260722000001_accounts_role_postable.sql` ; sans le filtre, vingt-huit : les six fichiers
de tests en plus), tous triés à la table des Dev Notes : la concordance (traitée ici), le recodage
(`kesh-db/src/repositories/vat_recoding.rs`, Story 82-3b : liste les écritures qui ont une ligne **sans code** sur les
comptes de TVA — l'écriture de décompte y paraîtrait), le bilan (`balance_sheet.rs:505-513`, classement des rôles,
sans effet), le formulaire, le contrôle des lignes et leur générateur de tests (`vat_form*.rs`, `vat_lines*.rs`,
sans effet), l'écriture des factures, avoirs, règlements et leurs désignations (sans effet), l'assistant et la
contrepartie de TVA (`routes/journal_entries.rs:1513`, `routes/contrepartie_tva.rs`, `vat_tax_account.rs`, saisie,
sans effet). (2) Le **compte désigné**, lu sans passer par le rôle (`grep -rln
"default_vat_recoverable_account_id\|default_vat_payable_account_id" crates/*/src | grep -v test`, douze fichiers) :
l'ancien rapport `GET /reports/vat`
(`kesh-report/src/vat_report.rs:12-21` : l'impôt préalable y est le **solde du compte désigné**
`default_vat_recoverable_account_id` sur la période — l'écriture de décompte le fausserait ; retiré par 83-6). Le
premier relevé **ne le trouve pas** : ce rapport lit le réglage, non le rôle. (3) `grep -rn "is_vat_account()"
crates/*/src | grep -v test` (quinze lignes, sept fichiers, tous nommés à la table ci-dessous) : le recodage (traité
plus haut), le contrôle des lignes (`vat_lines.rs:466`), le plan livré (`chart_of_accounts/mod.rs:553`), la désignation
d'un défaut de code (`accounts.rs:967`, `routes/accounts.rs:1177`), l'entité `account.rs` (lignes de tests seulement) :
sans effet sur le mouvement.

## Le modèle (décisions structurantes)

```
Écritures de décompte d'une société (ensemble D), chacune avec son état :
  - vivante  (live)      : toute écriture désignée par vat_returns.settlement_entry_id, quelle que soit la version
                           (initial, correction, annual) et son statut (filed, reopened, superseded) ;
  - annulée  (cancelled) : toute écriture nommée par vat_return_settlement_cancellations.journal_entry_id (C-0-11) ;
  - inverse  (reversal)  : toute écriture nommée par vat_return_settlement_cancellations.reversal_entry_id.
  Chacune porte son décompte : vat_return_id, year, period, periodicity, kind, revision, period_start, period_end.

« À sa place » (écriture vivante seulement) : entry_date ∈ [period_start, period_end] du décompte qu'elle porte
(bornes incluses). L'annulée et l'inverse n'ont pas d'épreuve de place (C-2-12).

Concordance de la période P, ligne l du grand livre :
  - l sans code ET écriture vivante, à sa place   → exclue : ni au membre « grand livre » (totaux, comptes lus), ni aux
                                                     écarts ; son écriture est listée dans `settlementEntries` ;
  - l sans code ET écriture annulée ou inverse    → exclue de même, listée avec son état (la paire s'annule : même
                                                     date, tva4b-1 AC-13) ;
  - l sans code ET écriture vivante, hors place   → comptée au grand livre ; écart de genre
                                                     SETTLEMENT_ENTRY_OF_OTHER_PERIOD (effet : son mouvement entier),
                                                     avec le décompte qu'elle porte (`settledVatReturn`) ;
  - l codée (quelle que soit son écriture)        → chemin ordinaire de 83-3a (la marque est ignorée, C-2-4).
```

- **Pourquoi « à sa place » plutôt que « décompte de la période P »** (C-2-1) : l'écriture d'une concordance annuelle
  (`period = 0`, période = l'année) est datée du 31 décembre (C-0-8), donc dans la dernière période de l'année. Avec la
  règle « décompte de P », elle y paraîtrait en écart alors qu'elle est à sa date. Avec « à sa place », elle est exclue
  de la concordance de cette période comme celle du trimestre. Pour un décompte périodique, les deux règles coïncident
  (une écriture à sa place dans le décompte de P est dans P ; une écriture d'un autre décompte datée dans P est hors de
  sa place).
- **Pourquoi exclure plutôt que lister** : la concordance compare le mouvement au formulaire ; l'écriture de décompte
  n'est pas une opération imposable, elle solde. La lister ferait un écart de tout le mouvement de la période à chaque
  comptabilisation. L'exclusion reste **visible** : `settlementEntries` nomme chaque écriture écartée, son état et son
  effet, si bien que rien n'est retranché en silence.
- **L'invariant tient** : une ligne exclue n'entre ni dans `ledger` ni dans les écarts ; une ligne hors place entre dans
  `ledger` et dans les écarts avec effet = mouvement − 0 (elle n'a aucune contribution au formulaire). `difference =
  ledger − form = Σ effets` reste exact.
- **L'annulation d'une écriture de décompte** (C-0-5, C-0-11, tva4b-1 AC-13) : tva4b-1 contre-passe **à la date de
  l'écriture** (`OriginDate`), remet `settlement_entry_id` à `NULL` et inscrit la paire à
  `vat_return_settlement_cancellations`, dans une seule transaction. L'annulée et son inverse tombent donc le même
  jour, dans la même concordance, et leur somme est nulle sur chaque compte : elles s'excluent toutes deux, sans
  épreuve de place, et se **nomment** (états `cancelled` et `reversal`). Une contre-passation d'une écriture
  **vivante** n'existe pas : l'écriture est possédée par son décompte (`OwnedByVatReturn`, tva4b-1) et ne se
  contre-passe pas à la main ; la concordance n'a donc pas de branche pour elle. Une comptabilisation annulée puis
  refaite montre trois écritures exclues (l'annulée, son inverse, la neuve).

## Acceptance Criteria

### Concordance de la période — `GET /api/v1/vat-periods/{year}/{period}/concordance`

1. **AC-1 — L'ensemble des écritures de décompte, lu une fois.** Une fonction de lecture
   `vat_concordance::ecritures_de_decompte(executor, company_id, du, au) -> Result<HashMap<i64, EcritureDeDecompte>,
   DbError>` (`kesh-db`) rend, pour les écritures de la société **datées de `du` à `au`** (bornes incluses), celles de
   l'ensemble D du modèle et, pour chacune, `EcritureDeDecompte { vat_return: ReferenceDeDecompte, state:
   EtatDEcritureDeDecompte }` (types de `kesh-core`) : `ReferenceDeDecompte { vat_return_id, year, period,
   periodicity: VatPeriodicity, kind: VatReturnKind, revision, period_start, period_end }` (`revision` est le numéro
   de version du décompte de la période, non la colonne `version` du verrou optimiste) ; `state` ∈ `Live`,
   `Cancelled`, `Reversal`. **Une requête**, trois branches réunies par `UNION ALL` d'identifiants, chacune jointe à
   `journal_entries je` (`je.company_id = ? AND je.entry_date BETWEEN ? AND ?`) et à `vat_returns vr` (la référence) :
   (1) `vr.settlement_entry_id = je.id`, `Live` ; (2) `vat_return_settlement_cancellations c ON c.journal_entry_id =
   je.id`, puis `vr.id = c.vat_return_id`, `Cancelled` ; (3) la même table par `c.reversal_entry_id = je.id`,
   `Reversal`. Filtre de société sur **chaque** table jointe (`je`, `vr`, `c` : `vr.company_id = je.company_id`,
   `c.company_id = je.company_id`). Toutes les versions et tous les statuts comptent. Une écriture rendue **deux
   fois** — à la fois vivante et annulée, ou à la fois annulée et inverse (le schéma ne l'interdit pas : deux
   `UNIQUE` distincts, aucune contrainte entre les colonnes), ou désignée par deux décomptes (défense en profondeur
   seulement : `uq_vat_returns_settlement_entry` de tva4b-1 l'interdit) — est un `DbError::Invariant` nommant l'écriture et les décomptes, jamais un choix silencieux
   (la collision se détecte à l'insertion dans la `HashMap`, par la fonction pure `inserer_sans_collision`, C-2-14). Elle se lit sur la connexion du `ReadSnapshot` du
   service (`concordance_tva.rs:44`, `ReadSnapshot::begin`), après `lignes_de_concordance` et **avant**
   `instantane.finish()` : un seul instantané. La fonction `list_settlement_cancellations` de tva4b-1 (AC-15) n'est pas
   employée : sa forme (liste de la société) ne porte ni la borne de dates ni la référence du décompte ; une seule
   requête vaut mieux qu'un tri en Rust (C-2-8).
2. **AC-2 — Exclusion de l'écriture de décompte.** `LigneDeConcordance` gagne `decompte: Option<EcritureDeDecompte>` ;
   le service le pose depuis l'AC-1 (le dépôt rend `None`). Dans `concorder`, une ligne **sans code** dont l'écriture
   est `Cancelled` ou `Reversal`, ou `Live` **à sa place** (`period_start <= entry_date <= period_end`, décidé dans
   `kesh-core`), n'est ajoutée ni à `ledger.tax_due`/`ledger.input_tax`, ni à `ledger.accounts`, ni aux écarts. Le
   résultat gagne `settlement_entries: Vec<EcritureDeDecompteExclue>` (JSON `settlementEntries`), une entrée par
   **écriture** exclue, dans l'ordre de la lecture : `{ entryId, entryNumber, entryDate, state, settledVatReturn,
   effectTaxDue, effectInputTax }` (`state` : `live` | `cancelled` | `reversal` ; `settledVatReturn` : la référence de
   l'AC-3 ; effets : la somme des mouvements de ses lignes exclues, mêmes signes que `mouvement`). Cas éprouvés : une
   période dont le décompte est comptabilisé à la fin de la période rend `status = balanced`, `ledger = form`, une
   entrée dans `settlementEntries` dont les effets égalent l'opposé des totaux du formulaire ; **la même période avant
   la comptabilisation rend exactement le même `ledger` et les mêmes écarts** (la comptabilisation ne change rien à la
   concordance de sa période) ; **après l'annulation de cette comptabilisation, encore le même `ledger` et les mêmes
   écarts**, avec deux entrées (`cancelled`, `reversal`) aux effets opposés l'un de l'autre.
3. **AC-3 — Écart « écriture de décompte d'une autre période ».** `GenreEcartConcordance` gagne
   `EcritureDeDecompteHorsPeriode => "SETTLEMENT_ENTRY_OF_OTHER_PERIOD"` (liste fermée portée à 6, ajoutée **en
   dernier** pour ne pas déplacer les autres valeurs ; nom attendu de tva4b-6, AC-13, C-2-13). Une ligne **sans code**
   sur un compte de TVA dont l'écriture est **`Live` hors de sa place** est comptée au grand livre et rend un écart de
   ce genre (au lieu de `UNCODED_LINE_ON_VAT_ACCOUNT`), effet = son mouvement entier, avec `settledVatReturn:
   { vatReturnId, year, period, periodicity, kind, revision, periodStart, periodEnd }` (champ facultatif de
   `EcartConcordance`, absent pour tout autre genre ; la forme que tva4b-6 lit pour le lien vers le décompte). La
   décision précède celle de `classer`. Cas éprouvés : (a) l'écriture d'un décompte du trimestre 3 datée du 15 octobre
   (date choisie, C-0-8) paraît dans la concordance du trimestre 4 (statut `discrepancies`) et n'est pas lue par celle
   du trimestre 3 (hors de ses dates) ; (b) l'écriture de la concordance annuelle datée du 31 décembre est exclue de la
   concordance de la dernière période (« à sa place ») ; (c) bornes : écriture datée du premier et du dernier jour de
   la période de son décompte → exclue ; du lendemain → écart ; (d) la même écriture du 15 octobre, **annulée** (sa
   contre-passation est datée du 15 octobre, tva4b-1 AC-13) : elle et son inverse sont exclues de la concordance du
   trimestre 4, états `cancelled` et `reversal`, **aucun écart** ; (e) comptabilisation annulée puis refaite à la fin
   de la période : l'annulée, l'inverse et la neuve exclues, trois entrées, `balanced`.
4. **AC-4 — Concordance annuelle inchangée.** `GET /api/v1/vat-returns/annual-reconciliation?year=` rend la même
   réponse avant et après la comptabilisation d'un décompte de l'année (test de non-régression ; aucun code de 84-5
   touché).
5. **AC-5 — Ce qui ne change pas.** Les lignes de l'écriture de décompte sur le compte de décompte (`VatSettlement`) et
   sur le compte d'arrondi ne sont lues par aucune clause (test : `ledger.accounts` ne les nomme pas) ; l'écriture de
   paiement (banque ↔ compte de décompte, tva4b-4) non plus. Les refus, l'audit (`report.generated`, `vat-concordance`)
   et l'ordre des écarts restent ceux de 83-3a. Une ligne **codée** d'une écriture de D suit le chemin ordinaire
   (C-2-4) : test qui pose une telle ligne en SQL direct et constate le genre ordinaire et l'invariant tenu.
6. **AC-6 — Libellés et gardes.** `CONCORDANCE_KIND_LABELS` (`vat-concordance-labels.ts`) gagne
   `SETTLEMENT_ENTRY_OF_OTHER_PERIOD: ['settlement-entry-of-other-period', 'Écriture de décompte d’une autre période']`
   (une ligne, en dernier) ; la liste attendue de `i18n-keys.test.ts:1883-1886` gagne
   `'settlement-entry-of-other-period'` ; la clé `vat-form-concordance-kind-settlement-entry-of-other-period` est dans
   les **quatre** catalogues (§ i18n). G33 (g) verte ; la cardinalité de la famille est **lue** de la table
   (`Object.keys(CONCORDANCE_KIND_LABELS).length`, `:1992`) et `sitesTotal` compte un site par famille : il ne doit pas
   bouger, **relu** à la garde et dit au Change Log avec la valeur lue. Le champ `settledVatReturn` de l'écart et le
   type de `vat-concordance.types.ts` sont de tva4b-6 (AC-13) ; le bloc `settlementEntries` aussi (tva4b-6, AC-20).

### Justificatifs — `GET /api/v1/journal-entries/{id}/documents` et `hasDocuments`

7. **AC-7 — Les pièces du dépôt, justificatifs de l'écriture de décompte.** `union_des_rattachements` gagne une
   **sixième branche** : les pièces (`vat_return_documents`) du décompte dont `settlement_entry_id` est l'écriture
   (`JOIN vat_returns vr ON vr.settlement_entry_id = je.id`, `JOIN vat_return_documents vrd ON vrd.vat_return_id =
   vr.id`), filtre de société sur `vr` **et** `vrd` (`vr.company_id = je.company_id`, `vrd.company_id =
   je.company_id`), **tous les genres** de pièce (C-2-5), tout statut du décompte. `BRANCHES = 6`. Deux colonnes
   s'ajoutent à **chaque** branche (`NULL` hors de la sixième) : `parent_id` (le décompte) et `piece_kind` (genre de la
   pièce). `EntryDocumentKind` gagne `VatReturnDocument` (JSON `vatReturnDocument`, code 3, **dernier** dans l'ordre
   d'affichage) ; `EntryDocument` gagne `vat_return_id: Option<i64>` (JSON `vatReturnId`) et
   `document_kind: Option<String>` (JSON `documentKind` : `xml_sent` | `portal_pdf` | `other`, nom attendu de
   tva4b-6, C-2-13 ; à ne pas confondre avec `kind`, le genre de justificatif), absents
   (`skip_serializing_if`) hors de ce genre ; `id` est celui de la **pièce**, `number` vaut `null`, `fileName` le nom
   d'origine. Lecture de la pièce : `GET /api/v1/vat-returns/{vatReturnId}/documents/{id}` (84-6a). Tri inchangé (genre,
   puis identifiant), dédoublonnage inchangé.
   - **Quelle version** : l'écriture de décompte d'une version montre **les pièces de cette version seulement** (C-2-6).
     Une version antérieure de la période (`superseded`) garde ses pièces, lisibles par
     `GET /vat-returns/{id}/documents` ; si elle a eu sa propre écriture de décompte (encore désignée par son
     `settlement_entry_id`), ce sont les justificatifs de **cette** écriture. L'écriture du rectificatif ne montre pas
     les pièces de la version qu'il remplace.
   - **Écriture annulée et contre-passation** : une écriture de décompte annulée (lien remis à `NULL`, C-0-5) et sa
     contre-passation n'ont **pas** de pièce du dépôt pour justificatif (C-2-7) ; la neuve, passée après l'annulation,
     montre les pièces de son décompte.
   - **`hasDocuments`** : vrai sur l'écriture de décompte au journal et au grand livre dès qu'une pièce existe, absent
     sinon (même union : test aux deux rapports).
   Cas éprouvés, numérotés 13 à 19 aux § Tests prescrits (`crates/kesh-report/tests/documents.rs`) : écriture de
   décompte avec PDF du portail et XML envoyé → deux entrées `vatReturnDocument` triées par identifiant (13) ; sans
   pièce → liste vide et pas de `hasDocuments` (14) ; pièce d'une **autre société** pointant le même décompte (posée en
   SQL direct) → non rendue (15) ; décompte d'une autre société pointant l'écriture → non rendu (16) ; version
   `superseded` avec son écriture → ses pièces seulement, jamais celles de la version qui la remplace (17) ;
   écriture ordinaire → aucune entrée de ce genre, facture et écriture de décompte inchangées dans leurs propres
   branches (18) ; écriture annulée et son inverse → aucune pièce (18 bis) ; `entries_with_documents` rend l'écriture
   de décompte ssi elle a une pièce (19).
8. **AC-8 — `.keshbackup` : rien de neuf à emporter, écrit et éprouvé.** Aucune modification de
   `crates/kesh-db/src/backup.rs` ni de `admin_backup/` par cette story : elle n'ajoute aucune table, aucune colonne,
   aucune colonne `*storage_path*` (la garde `colonnes_storage_path_inventaire_clos` le tient). Un test d'aller-retour
   (export puis import d'installation sur une base neuve) d'une société dont un décompte est comptabilisé et porte un PDF
   du portail, **et dont une autre comptabilisation a été annulée** (une ligne dans
   `vat_return_settlement_cancellations`), rend, après l'import : la même concordance de la période
   (`settlementEntries` compris, états `live`, `cancelled` et `reversal`), la même liste de justificatifs de
   l'écriture de décompte, et la pièce téléchargeable (`200`, octets identiques). Ce qui reste à tva4b-1 : l'absence
   admise de sa colonne `payment_entry_id` et de sa table d'historique (tva4b-1, AC-3) ; si ce test rougit sur la
   table, le défaut est à tva4b-1 (restauration de l'historique), signalé et non corrigé ici.
9. **AC-9 — Inventaire des lecteurs du mouvement des comptes de TVA** (ensemble clos, Dev Notes) : chaque site des
   **trois** relevés (rôles `VatPayable`/`VatRecoverable`, compte désigné, `is_vat_account()`) est soit traité ici, soit
   attribué à sa story, soit écrit comme sans effet ; la table est recomptée au code à l'étape 0 (les trois `grep` de
   la § Propagation) et tout site neuf y entre avant le code.

### Transverses

10. **AC-10 — Contrat et documentation.** `docs/api-external.md` : (a) § concordance (`:2577-2633`) — le genre
    `SETTLEMENT_ENTRY_OF_OTHER_PERIOD`, le champ `settledVatReturn` d'un écart, le champ `settlementEntries` (états
    `live`, `cancelled`, `reversal`) et la règle d'exclusion (`ledger` et `ledger.accounts` hors écritures de décompte à
    leur place, annulées et leurs inverses ; l'invariant inchangé) ; (b) §
    « Les justificatifs d'une écriture » (`:1676-1690`) — le genre `vatReturnDocument`, ses champs (`vatReturnId`,
    `documentKind`), sa lecture, la règle de version ; (c) le paragraphe `hasDocuments` des rapports (`:330`) — l'écriture de décompte. Tous les ajouts sont
    marqués *depuis la release de l'epic TVA-4b*. **Table des codes (§ 10, « Gestion des erreurs »)** : aucune ligne à
    ajouter par cette story — elle ne crée aucun code d'erreur, le genre d'écart est une valeur de liste, non un refus ;
    tva4b-7 (C-7-10) le nomme à son relevé de contrat. Aucun changement de comportement existant : les ajouts sont des
    valeurs de listes fermées et des champs neufs (à dire dans les notes de version : un client qui traite une liste
    fermée strictement rencontre une valeur nouvelle).
11. **AC-11 — Manuel FR** (`.tex`, sans PDF). `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` :
    (a) § Concordance (`sec:decompte-tva-concordance`, `:559-579`) — « Les cinq genres » devient « Les six genres »,
    l'item *Écriture de décompte d'une autre période* (une écriture de décompte datée hors de la période de son
    décompte ; son mouvement entier ; comment la corriger : **annuler la comptabilisation** du décompte puis la repasser
    à une date de la période — l'écriture de décompte ne se contre-passe pas à la main, elle appartient à son
    décompte —, ou laisser l'écart expliqué quand l'annulation est refusée, exercice clos par exemple), et un
    paragraphe *L'écriture de décompte* (elle n'entre pas dans la comparaison quand elle est datée dans la période de
    son décompte — y compris celle de la concordance annuelle au 31 décembre —, ni quand elle a été annulée avec son
    inverse ; l'API les nomme dans `settlementEntries`) ; (b) § Justificatifs (`sec:journal-justificatifs`, `:486`) — l'écriture de décompte montre
    les pièces de son décompte (PDF du portail, XML envoyé, autre pièce). Phrases de comportement seulement ; l'écran et
    les captures sont tva4b-6. `grep -n "cinq genres"` sur le dépôt avant et après (§ Propagation).
12. **AC-12 — RBAC, multi-société, audit.** Aucune route neuve, aucun rang changé : la concordance reste
    `EXIGENCES_FORMULAIRE_TVA.affichage`, les justificatifs `EXIGENCE_JUSTIFICATIFS` (tout rôle authentifié, toute clé),
    ce qui ouvre la **liste** des pièces au même public que `GET /vat-returns/{id}/documents` (84-6a, AC-14) : aucun
    élargissement. Chaque requête neuve filtre la société ; tests : un décompte d'une autre société qui désigne une
    écriture de la société (SQL direct), ou une ligne de `vat_return_settlement_cancellations` d'une autre société qui
    la nomme, ne l'exclut pas de la concordance ni ne lui donne de justificatif. Aucune écriture en base, aucune entrée
    d'audit neuve.

## Tasks / Subtasks

- [ ] **T0 — Recontrôle (étape 0)** : relire au code les fiches et livraisons de tva4b-1 (la table
  `vat_return_settlement_cancellations`, ses colonnes, la date de la contre-passation d'une annulation), 84-6a, 83-6,
  et la fiche de tva4b-6 (noms de l'AC-3 et de l'AC-7) ; cocher chaque point de « Dépendances » au Change Log, ligne
  lue citée ; recompter l'inventaire de l'AC-9 (les trois relevés).
- [ ] **T1 — Tests d'abord** (§ Tests prescrits) : écrire les tests de `kesh-core`, `kesh-db`, `kesh-report`,
  `kesh-api` ; les voir rougir (AC-2, AC-3, AC-7) avant le code.
- [ ] **T2 — `kesh-core`** (AC-2, AC-3, AC-5) : `ReferenceDeDecompte`, `EtatDEcritureDeDecompte`,
  `EcritureDeDecompte`, `EcritureDeDecompteExclue`, champ `LigneDeConcordance::decompte`, genre neuf, champ
  `EcartConcordance::settled_vat_return`, `ConcordanceTva::settlement_entries`, fonction pure
  `est_exclue(&EcritureDeDecompte, NaiveDate) -> bool` (état `Live` : à sa place, bornes incluses ; `Cancelled` et
  `Reversal` : toujours), branche dans `concorder` avant `classer` ;
  doc-comments du module (en-tête `:1-31` : la lecture et l'exclusion) ; générateur de la propriété étendu pour
  atteindre le genre neuf (`vat_concordance_tests.rs:1046`).
- [ ] **T3 — `kesh-db`** (AC-1) : `ecritures_de_decompte` dans `repositories/vat_concordance.rs`, doc-comment (ensemble
  D, trois branches, toutes versions, invariant « une écriture rendue une fois » par `inserer_sans_collision`, filtres) ; les rôles et la juridiction ne s'y écrivent
  pas ; aucune écriture de `vat_return_settlement_cancellations` (insertion seule, à tva4b-1).
- [ ] **T4 — `kesh-api` service** (AC-1, AC-2) : `concordance_tva.rs` lit l'ensemble sur l'instantané (avant
  `instantane.finish()`) et pose `decompte` ligne par ligne (fonction de `kesh-core`
  `marquer_les_ecritures_de_decompte(&mut [LigneDeConcordance], &HashMap<i64, EcritureDeDecompte>)`, une seule écriture
  de la règle de jointure).
- [ ] **T5 — `kesh-report`** (AC-7) : sixième branche, `BRANCHES = 6`, colonnes `parent_id` et `piece_kind`,
  `EntryDocumentKind::VatReturnDocument`, champs de `EntryDocument`, doc-comment de l'en-tête (table des règles de
  rattachement, « cinq colonnes » → six) ; gardes de construction mises à jour (filtres `vr.`, `vrd.`).
- [ ] **T6 — i18n et écran mécanique** (AC-6) : quatre catalogues, `vat-concordance-labels.ts`, `i18n-keys.test.ts`
  (liste attendue), `sitesTotal` relu (inchangé attendu).
- [ ] **T7 — Documentation** (AC-10, AC-11) : `docs/api-external.md`, manuel FR ; propagation (`grep`).
- [ ] **T8 — Gates** : ciblés pendant l'itération ; complet au dernier commit de code (règle du dépôt), E2E complet
  compris (une story qui touche une route et un fichier d'écran).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**`kesh-core` — `vat_concordance_tests.rs`**

1. `ecriture_de_decompte_a_sa_place_exclue` : formulaire d'un trimestre (une vente, un achat), grand livre = ces lignes
   + une écriture de décompte sans code datée du dernier jour (TVA due au débit, impôt préalable au crédit) marquée
   `Live` à sa place → `balanced`, `ledger == form`, `ledger.accounts` sans ses montants, une entrée `settlement_entries`
   aux effets opposés aux totaux. **Rougit sans le code** (`UNCODED_LINE_ON_VAT_ACCOUNT` × 2).
2. `meme_concordance_avant_et_apres_la_comptabilisation` : `concorder(sans l'écriture)` et `concorder(avec)` rendent
   le même `ledger`, les mêmes `discrepancies`, le même `status`.
3. `ecriture_de_decompte_hors_place_en_ecart` : la même écriture marquée `Live` d'un décompte d'une autre période → deux
   écarts `SETTLEMENT_ENTRY_OF_OTHER_PERIOD`, `settled_vat_return` renseigné (année, période, genre, révision, bornes),
   effets = mouvements ; invariant tenu.
4. `a_sa_place_bornes_incluses` : `est_exclue` (état `Live`) vrai au premier et au dernier jour, faux la veille et le
   lendemain.
5. `ecriture_annuelle_au_31_decembre_a_sa_place` : décompte de période `1.1–31.12` (concordance annuelle), écriture du
   31 décembre, concordance du dernier trimestre → exclue.
6. `annulee_et_inverse_exclues_sans_epreuve_de_place` : une écriture marquée `Cancelled` et son inverse `Reversal`, datées
   hors de la période de leur décompte → aucun écart, deux entrées `settlement_entries` (états `cancelled`, `reversal`)
   aux effets opposés, `ledger` identique à celui sans les deux écritures ; une écriture `Live` hors place, elle, reste
   en écart (contraste).
7. `ligne_codee_d_une_ecriture_de_decompte_suit_le_chemin_ordinaire` : une ligne codée suisse `tax` marquée → même
   résultat que sans marque (genre ordinaire, invariant tenu, pas d'`InvariantConcordance`).
8. Aller-retour de la liste fermée portée à 6 (`:733-738`) ; propriété (`:1046`) atteignant le genre neuf.

**`kesh-db` — `tests/vat_concordance_repository.rs`**

9. `ecritures_de_decompte_toutes_versions` : deux versions d'une période (v1 `superseded` avec son écriture, v2
   `filed` avec la sienne) et une concordance annuelle avec la sienne → trois entrées `Live`, chacune sa
   `ReferenceDeDecompte` et ses bornes ; une écriture ordinaire de la période absente ; bornes `du`/`au` incluses,
   écriture hors dates absente.
10. `ecritures_de_decompte_filtre_de_societe` : décompte d'une autre société désignant une écriture de la société (SQL
    direct) → absente ; ligne d'historique d'une autre société nommant une écriture de la société → absente ; écriture
    d'une autre société → absente.
11. `ecriture_rendue_deux_fois_est_un_invariant` : vivante et annulée, ou annulée et inverse (lignes d'historique
    posées en SQL direct) → `DbError::Invariant` nommant l'écriture. Le cas « désignée par deux décomptes » ne se
    construit pas en base (`uq_vat_returns_settlement_entry`, tva4b-1) : il se teste par la fonction pure de collision
    (11 bis, C-2-14).
11 bis. `collision_dans_l_ensemble_est_un_invariant` (`kesh-db`, sans base) : `inserer_sans_collision(&mut
    HashMap<i64, EcritureDeDecompte>, i64, EcritureDeDecompte) -> Result<(), DbError>` rend `Ok` à la première
    insertion d'une écriture et `DbError::Invariant` (nommant l'écriture et les deux décomptes) à la seconde, pour les
    trois formes : vivante et annulée, annulée et inverse, deux décomptes vivants ; la carte garde la première entrée.
12. `ecriture_annulee_et_son_inverse` : une ligne de `vat_return_settlement_cancellations` → deux entrées, `Cancelled`
    (l'écriture annulée) puis `Reversal` (la contre-passation), la même `ReferenceDeDecompte` ; `settlement_entry_id`
    à `NULL` ; une comptabilisation refaite → la troisième, `Live`.

**`kesh-report` — `tests/documents.rs`** (matrice des branches ; chaque cas numéroté est un test) :
13. `ecriture_de_decompte_avec_pdf_et_xml` : deux entrées `vatReturnDocument` triées par identifiant, `vatReturnId`,
    `documentKind` (`portal_pdf`, `xml_sent`), `number` `null`, `fileName` le nom d'origine ;
14. `ecriture_de_decompte_sans_piece` : liste vide ;
15. `piece_d_une_autre_societe_non_rendue` : pièce d'une autre société pointant le même décompte (SQL direct) ;
16. `decompte_d_une_autre_societe_non_rendu` : décompte d'une autre société désignant l'écriture (SQL direct) ;
17. `version_remplacee_montre_ses_pieces_seulement` : v1 `superseded` avec son écriture et ses pièces, v2 avec la
    sienne : chaque écriture ne montre que les pièces de sa version ;
18. `ecriture_ordinaire_sans_entree_de_ce_genre` : facture et écriture de décompte inchangées dans leurs branches, et
    18 bis `annulee_et_inverse_sans_piece` ;
19. `entries_with_documents_suit_l_union` : l'écriture de décompte est rendue ssi elle a une pièce.
Gardes de construction de `documents.rs` : `BRANCHES * 3`, `* 2`, `UNION ALL`, filtres `vr.company_id = je.company_id` et
`vrd.company_id = je.company_id`, ordre d'affichage avec le code 3 (le test `depuis_code(3).is_err()` devient
`depuis_code(4).is_err()`).

**`kesh-api` — de bout en bout** (données écrites par l'application : dépôt 84-3a, comptabilisation tva4b-1, pièce
84-6a)

20. `vat_concordance_e2e.rs` : `la_comptabilisation_ne_change_pas_la_concordance_de_sa_periode` (avant/après,
    `settlementEntries` d'une entrée) ; `ecriture_de_decompte_datee_de_la_periode_suivante` (date choisie au
    `POST …/settlement` → écart `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` dans la période suivante, `settledVatReturn`
    renseigné) ; `annulation_puis_nouvelle_comptabilisation` (`DELETE` puis `POST …/settlement` : concordance
    `balanced` à chaque étape, trois entrées `settlementEntries` à la fin, états `cancelled`, `reversal`, `live`) ;
    `annulation_d_une_ecriture_hors_place_sans_ecart` (écriture du 15 octobre annulée → aucun écart) ; concordance
    annuelle inchangée (AC-4), dans le fichier de 84-5 ou ici.
21. `journal_entry_documents_e2e.rs` : `ecriture_de_decompte_montre_les_pieces_du_depot` (PDF du portail joint par
    `POST /vat-returns/{id}/documents` → `GET /journal-entries/{E}/documents` rend `vatReturnDocument`, `vatReturnId`,
    `documentKind = portal_pdf` ; la pièce se lit par la route de 84-6a ; rôle Consultation et clé `read` → `200`) ;
    `hasDocuments` au journal (`GET /reports/journals`) et au grand livre (`GET /reports/general-ledger`) sur l'écriture de
    décompte.
22. Aller-retour de sauvegarde (AC-8), dans `admin_full_import_e2e.rs` (son harnais) : concordance (une comptabilisation
    vivante et une annulée), justificatifs et téléchargement identiques après l'import.

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

| # | Mutation | Test qui rougit |
|---|---|---|
| M1 | retirer l'exclusion (ligne à sa place comptée comme une autre) | 1, 2, 20 |
| M2 | ranger la ligne hors place en `UNCODED_LINE_ON_VAT_ACCOUNT` | 3, 20 |
| M2 bis | appliquer l'épreuve de place à l'annulée et à son inverse (elles paraissent en écart) | 6 (`kesh-core`), 20 (`annulation_d_une_ecriture_hors_place_sans_ecart`) |
| M3 | bornes exclusives dans `est_exclue` (`<` au lieu de `<=`) | 4, 5 |
| M4 | exclure de `ledger.tax_due` mais pas de `ledger.accounts` | 1 |
| M5 | marque honorée sur une ligne codée | 7 (invariant rompu) |
| M6 | retirer `vr.company_id = je.company_id` ou `vrd.company_id = je.company_id` (documents), ou `c.company_id = je.company_id` (historique) | 10, 15, 16, gardes de construction |
| M7 | ne lire que les versions `filed` (oublier `superseded`) | 9, 17 |
| M8 | sixième branche ajoutée à `documents_of_entry` seul, non à l'union (deux chemins) | 19 (`hasDocuments`) |
| M9 | rendre les pièces de toutes les versions de la période | 17 |
| M10 | omettre les branches de l'historique `vat_return_settlement_cancellations` dans `ecritures_de_decompte` | 12 (`kesh-db`), 20 (`annulation_puis_nouvelle_comptabilisation`, `annulation_d_une_ecriture_hors_place_sans_ecart`), 22 — non 6, qui pose les marques à la main |
| M11 | remplacer `inserer_sans_collision` par `HashMap::insert` (la seconde entrée écrase la première en silence) | 11 bis (les trois formes) |

## Dev Notes

### Ce qui doit être préservé

- 83-3a : l'ordre des écarts, les genres et motifs existants, `designatedAccountMismatches`, les refus, la trace
  `report.generated` ; une concordance sans écriture de décompte rend **exactement** la réponse d'avant, à `settlementEntries: []`
  près (champ neuf, tableau vide).
- 55-3a : les cinq branches, leurs règles et l'équivalence `hasDocuments` ⇔ liste non vide ; le tri et le
  dédoublonnage ; les exports CSV/PDF du journal et du grand livre (inchangés, ils ne portent pas les justificatifs) ;
  l'outil MCP du grand livre (ne porte pas le champ).
- La sauvegarde : aucun changement de format.

### Le service, précisément

```rust
// concordance_tva.rs, après lignes_de_concordance (même instantané)
let mut grand_livre = lignes_de_concordance(/* … */).await?;
let decomptes = vat_concordance::ecritures_de_decompte(instantane.conn(), company_id,
                                                      entree.periode.du, entree.periode.au).await?;
marquer_les_ecritures_de_decompte(&mut grand_livre, &decomptes);
// … puis comptes_designes_et_roles, instantane.finish().await?, concorder(…)
```

La requête de l'AC-1 : réunion (`UNION ALL`) de trois branches **d'identifiants** (aucun texte comparé :
l'avertissement « jamais d'`UNION` » de `backup.rs:610-616` porte sur des chaînes en collation insensible, il ne
s'applique pas ici), chacune jointe à `journal_entries je` bornée par `je.company_id = ? AND je.entry_date BETWEEN ? AND
?` et à `vat_returns vr` : (1) `vr.settlement_entry_id = je.id AND vr.company_id = je.company_id`, état `Live` ;
(2) `vat_return_settlement_cancellations c ON c.journal_entry_id = je.id AND c.company_id = je.company_id`, puis
`vr.id = c.vat_return_id AND vr.company_id = je.company_id`, état `Cancelled` ; (3) la même par `c.reversal_entry_id
= je.id`, état `Reversal`. Index : `fk_vat_returns_settlement_entry`, les `UNIQUE` de l'historique sur `journal_entry_id`
et `reversal_entry_id` (tva4b-1, AC-1), `idx_journal_entries_company_date`. Aucune branche « contre-passation d'une
écriture vivante » : elle n'existe pas (modèle, dernière puce).

### Inventaire de l'AC-9 (à recompter à l'étape 0)

Relevés (relevés à 61cf2ecb7, chacun **une commande** dont la sortie se recompte) : (1) `grep -rln
"VatPayable\|VatRecoverable" crates/*/src | grep -v test` : **22 fichiers** (21 `.rs` et un extrait SQL de rejeu),
tous nommés ci-dessous ; (2) `grep -rln "default_vat_recoverable_account_id\|default_vat_payable_account_id"
crates/*/src | grep -v test` : **12 fichiers**, tous nommés ci-dessous (sept y sont déjà par le relevé (1) ; cinq lui sont propres) ;
(3) `grep -rn "is_vat_account()" crates/*/src | grep -v test` : quinze lignes dans sept fichiers, tous nommés ci-dessous ;
le filtre opère par ligne, non par module : les lignes des tests internes de `entities/account.rs:760-769` (dans
`mod tests`) et `chart_of_accounts/mod.rs:1643-1660` (dans des `#[test]`) y restent, et sont nommées comme telles.

| Site | Lit | Sort |
|---|---|---|
| concordance de la période : `kesh-core/src/accounting/vat_concordance.rs`, `kesh-db/src/repositories/vat_concordance.rs` | mouvement complet des comptes de TVA | **traité ici** (AC-1 à AC-3) |
| concordance annuelle (84-5) | lignes codées seulement | sans effet, test AC-4 |
| ancien rapport `GET /reports/vat` (`kesh-report/src/vat_report.rs:12-21`) — relevé (2), **absent du relevé (1)** | solde du compte d'impôt préalable **désigné** | **faussé** par l'écriture de décompte ; retiré par **83-6** (Epic 83), qui entre dans `main` avant cet epic (D-83.2). Si 83-6 n'est pas livrée au développement de cette story : issue à ouvrir, P2 |
| recodage (82-3b) et appariement (82-4) : `kesh-core/src/accounting/vat_recoding.rs`, `kesh-db/src/repositories/vat_recoding.rs` | écritures à ligne sans code sur les comptes de TVA | l'écriture de décompte y paraît ; la recoder la ferait entrer au formulaire. **Attendu de tva4b-1** : le geste « attributs de TVA » refusé sur une écriture possédée par un décompte (D-1.6). Sinon : issue à ouvrir, P2 |
| bilan : `kesh-report/src/balance_sheet.rs:505-513` | classement des rôles | sans effet |
| formulaire de décompte et contrôle des lignes : `kesh-core/src/accounting/vat_form.rs`, `vat_lines.rs` (`:466`, `:592`), générateur de tests `vat_form_generateur.rs` | lignes **codées** (le formulaire), ou rôle d'un compte à la saisie d'une ligne codée | sans effet : les lignes de l'écriture de décompte sont sans code (D-1.2) |
| saisie des factures, avoirs, règlements, désignations : `kesh-db/src/repositories/invoices.rs`, `supplier_invoices.rs`, `invoice_settlements.rs`, `invoice_settlements_write.rs`, `company_invoice_settings.rs` (relevés (1) et (2)) ; `credit_notes.rs` (relevé (2) seul : réglage `default_vat_payable_account_id`) | rôle ou réglage du compte à l'écriture | sans effet |
| réglages des comptes désignés : `kesh-db/src/entities/company_invoice_settings.rs`, `kesh-api/src/routes/company_invoice_settings.rs`, export `kesh-api/src/exports/csv_tables.rs` (relevé (2) seul) | lecture et écriture du réglage, export de la table | sans effet (aucun mouvement lu) |
| rejeu après restauration : `kesh-db/src/post_restore/20260722000001_accounts_role_postable.sql` (relevé (1) seul, extrait SQL) | rôles posés par `UPDATE` (backfill de 14-3a) | sans effet (ne lit aucun mouvement) |
| plan comptable et comptes : `kesh-core/src/chart_of_accounts/mod.rs`, `kesh-db/src/entities/account.rs`, `kesh-db/src/repositories/accounts.rs`, `kesh-api/src/routes/accounts.rs:1177` (relevé (3)) | rôles, singletons, valeurs par défaut de code | sans effet |
| erreurs : `kesh-api/src/errors.rs`, `kesh-db/src/errors.rs` (le second aussi au relevé (2)) | messages par rôle ou par réglage | sans effet |
| assistant et contrepartie de TVA : `kesh-api/src/routes/journal_entries.rs:1513`, `routes/contrepartie_tva.rs`, `vat_tax_account.rs` (aussi au relevé (2)) | rôle ou réglage d'un compte à la saisie | sans effet |

### Sécurité

- Aucun chemin, aucun `storage_path` rendu par les justificatifs (la lecture de la pièce reste celle de 84-6a, qui
  vérifie l'empreinte).
- Filtre de société sur chaque table de chaque requête neuve (KF-002) ; un décompte d'une autre société ne peut ni
  exclure une ligne ni rattacher une pièce (AC-12).

### Propagation (avant chaque passe et au code)

`grep -rn "cinq genres\|GenreEcartConcordance (5)\|BRANCHES: usize = 5\|cinq colonnes\|cinq branches" crates frontend
docs` ; `grep -rn "UNCODED_LINE_ON_VAT_ACCOUNT" docs crates/kesh-api/tests frontend/src` (chaque liste des genres
gagne le sixième) ; `grep -rn "supplierDocument" docs/api-external.md` (chaque liste des genres de justificatif) ;
les trois relevés de l'inventaire (AC-9) ; `grep -rn "SETTLEMENT_ENTRY\|VAT_SETTLEMENT_ENTRY_OTHER_PERIOD\|vatDocumentKind"
_bmad-output docs crates frontend` (un seul nom du genre d'écart et du champ de pièce dans tout le dépôt : celui de
l'AC-3 et de l'AC-7).

### Modules et taille — Dérogation à la règle de splitting

Modules touchés : `kesh-core` (concordance), `kesh-db` (une lecture), `kesh-api` (service, tests), `kesh-report`
(union), `kesh-i18n` (quatre clés), `frontend` (une ligne de table et une liste de garde) — **six** au sens de la règle,
pour plus de cinq. **Dérogation motivée** : la touche `frontend` est mécanique et imposée par deux gardes qui rougissent
sans elle (G33 (g) et `i18n-keys.test.ts`) ; elle n'a aucune logique. Les deux volets (concordance, justificatifs) sont
indépendants et petits ; le découpage du kickoff les a réunis (« l'écriture de décompte vue par les lecteurs ») et
l'orchestrateur a interdit de redécouper. Risque accepté : si la validation trouve un défaut qui recycle entre les deux
volets, proposer au rapport le découpage tva4b-2a (concordance) / tva4b-2b (justificatifs), sans l'appliquer.
*Jugé à la validation P1* : les défauts trouvés viennent de la concordance (alignement sur C-0-11) et des noms
partagés avec tva4b-6, sans recyclage ni passage d'un volet à l'autre ; **aucun découpage ne s'impose**. Les deux
volets restent indépendants (le premier dépend de tva4b-1, le second de 84-6a) : si la boucle ne converge pas, c'est la
coupe à faire.

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **tva4b-1** (écriture de décompte, serveur ; fiche lue à la validation P1) :
  - **D-1.1** `vat_returns.settlement_entry_id` posé à la comptabilisation (une écriture par décompte et par version ;
    jamais deux décomptes sur la même écriture — `uq_vat_returns_settlement_entry`, tva4b-1 AC-1 (i), C-1-15 ;
    l'AC-1 le redit en invariant), remis à `NULL` à l'annulation (C-0-5).
  - **D-1.2** les lignes de l'écriture de décompte sont **sans code TVA** (`vat_code_id IS NULL`) sur les comptes de
    TVA (et sur le compte de décompte et d'arrondi). Une ligne codée entrerait au formulaire.
  - **D-1.3** *(attendu levé)* l'annulation contre-passe (`journal_entries.reverses_entry_id`) **à la date de
    l'écriture** (`CancellationDating::OriginDate`, tva4b-1 AC-13) : l'annulée et son inverse tombent le même jour.
  - **D-1.4** *(Q-2-1, tranchée par C-0-11)* la table **`vat_return_settlement_cancellations`** (`company_id`,
    `vat_return_id`, `journal_entry_id` = l'écriture annulée, `reversal_entry_id` = sa contre-passation,
    `cancelled_at`, `cancelled_by` ; insertion seule ; `UNIQUE` sur les deux colonnes d'écriture), créée par la
    migration `20261215000001_vat_return_payment.sql` (tva4b-1, AC-1) et écrite par l'annulation (AC-13, AC-15).
    L'AC-1 la lit par les branches (2) et (3).
  - **D-1.5** sa colonne `payment_entry_id` **et** cette table inscrites à la liste close des absences admises de
    `kesh-db::backup` et, pour la table, à `TABLES_TO_TRUNCATE` (tva4b-1, AC-3 ; garde
    `absences_admises_epic_37_sont_gardees`) : le test d'aller-retour de l'AC-8 le contrôle de bout en bout.
  - **D-1.6** le geste « attributs de TVA » (recodage, appariement, `PATCH …/line-attributes`) refusé sur une écriture
    possédée par un décompte (`DocumentKind::VatReturn`, via `edit_permission`).
  - Routes `POST`/`DELETE /vat-returns/{id}/settlement` (`{ version, date?, roundingAccountId? }` ; `DELETE` : `{
    version }`) pour les tests de bout en bout ; date libre (C-0-8).
- **tva4b-6** (écran ; fiche lue à la validation P1) : **D-6.1** le libellé du genre neuf à l'écran de concordance (le
  texte vient de l'AC-6), le lien vers le décompte lu de `settledVatReturn` (tva4b-6, AC-13) ; le bloc
  `settlementEntries` : tva4b-6 le montre (AC-20 : un bloc sous la liste des écarts, présent seulement si la liste est
  non vide, trois états, hors pied et hors statut) — l'exclusion est donc visible à l'écran, non à l'API seule ; **D-6.2** le genre
  `vatReturnDocument` dans `reports.types.ts` et `entry-documents.ts` (lecteur : `GET
  /vat-returns/{vatReturnId}/documents/{id}`, nom : `fileName`, libellé de genre par `documentKind`) — **avant la
  release** : entre tva4b-2 et tva4b-6, un clic sur ce justificatif dans la visionneuse échoue (`readerOf` sans
  branche), défaut interne à la branche d'epic ; captures et E2E d'écran ; manuel de l'écran.
- **Epic 84** : **84-1** (tables, colonnes, entités, sauvegarde des pièces : livré) ; **84-6a** (pièces : table remplie,
  `POST` et `GET …/documents/{docId}`, à fusionner dans `epic/tva-4-depots` puis reprise ici avant le développement,
  C-0-1) ; **84-5** (concordance annuelle : livrée, non touchée) ; **84-4a** (versions `superseded` qui gardent leur
  `settlement_entry_id`).
- **Epic 83** : **D-83.1** 83-3a (concordance, livrée) ; **D-83.2** 83-6 (retrait de `GET /reports/vat`, avant la
  release de cet epic) ; 83-3b (écran de concordance, livré : rend un genre inconnu par son code brut).
- **Epic 86** (TDFN, taux forfaitaire) : la concordance n'est pas servie dans ces méthodes (`motif_d_indisponibilite`) ;
  la règle est générique (aucune méthode lue) et vaudra si l'Epic 86 la sert.
- **Epic 87** (reçu, acomptes) : les acomptes se paient contre le compte de décompte (non lu) ; si l'Epic 87 sert la
  concordance en reçu, la règle s'applique telle quelle (rôles différés hors des totaux, 83-3a).

### Project Structure Notes

- Modifiés : `crates/kesh-core/src/accounting/vat_concordance.rs`, `vat_concordance_tests.rs` ;
  `crates/kesh-db/src/repositories/vat_concordance.rs`, `tests/vat_concordance_repository.rs` ;
  `crates/kesh-api/src/services/concordance_tva.rs`, `tests/vat_concordance_e2e.rs`,
  `tests/journal_entry_documents_e2e.rs`, `tests/admin_full_import_e2e.rs` ; `crates/kesh-report/src/documents.rs`,
  `tests/documents.rs` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
  `frontend/src/lib/features/vat-form/vat-concordance-labels.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` ;
  `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`.
- Aucun fichier neuf de production ; aucune migration ; aucun PDF de manuel ; aucun `CHANGELOG.md`.

### References

- Conception finale § 0 (principe 5), § 3.2, § 6.2, § 6.3, § 12 TVA-4 (lignes 4.2, 4.3) ; `droit-tva.md` § 8
  (conservation).
- Fichier d'epic (noms partagés, ligne tva4b-2, fichiers communs : `kesh-core/src/accounting/`,
  `kesh-report/src/documents.rs`) ; registre `epic-tva4b-choix-autonomes.md` (C-0-3, C-0-4, C-0-5, C-0-8).
- Fiches 83-3a (concordance), 84-5 (concordance annuelle), 84-6a (pièces, Dev Notes « Justificatifs d'une écriture »),
  55-3a (justificatifs) ; entrée 8 des issues à ouvrir de l'Epic 84 (propriété de `settlement_entry_id`, tva4b-1).
- `CLAUDE.md` § Review Iteration Rule (inventaire des sites non résolus, propagation), § Migration breaking policy (aucune
  migration ici), § Règle de splitting préventif (dérogation ci-dessus).

## i18n (quatre locales)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `vat-form-concordance-kind-settlement-entry-of-other-period` | Écriture de décompte d’une autre période | Abrechnungsbuchung einer anderen Periode | Registrazione di rendiconto di un altro periodo | Settlement entry of another period |

Placées à la suite des clés `vat-form-concordance-kind-` de chaque catalogue. Aucun message serveur neuf (aucun code
d'erreur neuf).

## Captures d'écran

Aucun contrôle visible ajouté par cette story (la touche d'écran est un libellé de repli déjà rendu par l'écran de
83-3b) : captures à tva4b-6. Si la validation estime le libellé visible, une capture de l'écart à l'écran de concordance
(thème clair) sur une base de démonstration, jointe au Dev Agent Record.

## Notes de version

- **Ajouté** — La concordance de la TVA d'une période ne compte plus l'écriture de décompte datée dans la période de son
  décompte (celle de la concordance annuelle au 31 décembre comprise), ni une comptabilisation annulée et son
  inverse : elle les nomme à part (`settlementEntries`, avec leur état) ; une écriture de décompte datée d'une autre
  période y paraît comme écart de genre `SETTLEMENT_ENTRY_OF_OTHER_PERIOD`, avec le décompte qu'elle porte
  (`settledVatReturn`).
- **Ajouté** — L'écriture de décompte montre comme justificatifs les pièces de son décompte (PDF du portail, XML
  envoyé, autre pièce) : genre `vatReturnDocument` de `GET /api/v1/journal-entries/{id}/documents`, avec
  `vatReturnId` et `documentKind` ; `hasDocuments` au journal et au grand livre.
- **Contrat** : ajouts seulement — une valeur de plus dans deux listes fermées (genre d'écart, genre de justificatif),
  des champs neufs. Un client qui rejette une valeur inconnue doit les accepter.

## Choix autonomes et questions produit

### Choix

- **C-2-1** — **« À sa place »** (date de l'écriture vivante dans la période de son décompte) décide l'exclusion, et non
  l'égalité de la période du décompte avec celle de la concordance. Motif : l'écriture de la concordance annuelle
  (période = l'année) est datée dans la dernière période ; elle n'est pas « d'une autre période ». Pour un décompte
  périodique, les deux règles coïncident. Alternative : égalité des périodes (faux écart chaque année au dernier
  trimestre). Réversible : une fonction pure.
- **C-2-2** — **Exclure** l'écriture à sa place du membre « grand livre » (totaux **et** comptes lus) et la **nommer**
  dans un champ neuf `settlementEntries`, plutôt que la garder au grand livre avec un écart « neutre ». Motif :
  l'invariant `difference = Σ effets` reste exact et le statut `balanced` reste juste ; rien n'est retranché en silence
  (chaque écriture exclue est nommée avec son état : `live`, `cancelled`, `reversal`).
  Alternative : un genre d'écart « attendu » (statut à redéfinir, invariant à scinder). Réversible avant la release.
- **C-2-3** — Le genre neuf (`SETTLEMENT_ENTRY_OF_OTHER_PERIOD`) s'ajoute **en dernier** de la liste fermée (6e), sa
  décision précède `classer` (le doc-comment de la liste, « dans l'ordre de décision », le dit). Motif : ne
  déplacer aucune valeur existante (tables de l'écran, G33). Alternative : en tête « dans l'ordre de décision »
  (déplace l'ordre de la garde).
- **C-2-4** — Une ligne **codée** d'une écriture de décompte ignore la marque et suit le chemin ordinaire. Motif :
  l'exclure romprait l'invariant (sa contribution au formulaire n'aurait plus de ligne) ; tva4b-1 n'écrit que des lignes
  sans code (D-1.2), le cas n'arrive que par une donnée posée hors de Kesh ; signaler (genre ordinaire) plutôt que
  bloquer (`500`). Alternative : invariant rompu (`500`).
- **C-2-5** — **Tous les genres** de pièce (`xml_sent`, `portal_pdf`, `other`) sont justificatifs de l'écriture de
  décompte, non le seul PDF du portail. Motif : conception § 6.2 (« Elles s'affichent comme justificatifs ») ; le genre
  est rendu (`documentKind`) pour que l'écran les distingue. Alternative : `portal_pdf` seul (principe 5 du fichier
  d'epic, plus étroit).
- **C-2-6** — L'écriture de décompte d'une version ne montre que **les pièces de cette version**. Motif : chaque
  version a son dépôt, son PDF et, s'il y a lieu, sa propre écriture ; le rectificatif porte la période entière, son PDF
  la justifie. Les pièces des versions antérieures restent lisibles par leur décompte. Alternative : toutes les pièces de
  la période (mêlerait le PDF remplacé au justificatif du delta).
- **C-2-7** — Une écriture de décompte **annulée** et sa contre-passation n'ont pas de pièce du dépôt pour
  justificatif ; la branche suit le seul lien vivant `settlement_entry_id`. Motif : simplicité (l'historique
  `vat_return_settlement_cancellations` sert la concordance, non les justificatifs) ; la comptabilisation refaite
  porte les pièces de son décompte, et elles restent lisibles par le décompte. Alternative : suivre aussi l'historique
  (l'écriture annulée garderait ses pièces, utile à qui relit la piste d'audit).
- **C-2-8** — L'ensemble D se lit par **une requête séparée** de `lignes_de_concordance`, sur le même instantané, et la
  marque se pose par une fonction de `kesh-core`. Motif : la requête de 83-3a reste « propre » (C-3-2 de 83-3a) et sans
  jointure aux décomptes ni à l'historique (une ligne de grand livre n'a pas à connaître deux tables de plus) ; la règle de jointure s'écrit une fois. Alternative : une
  jointure dans la requête des lignes. La lecture `list_settlement_cancellations` de tva4b-1 n'est pas employée (elle ne
  porte ni la borne de dates ni la référence du décompte) : signalé au rapport de validation, tva4b-1 peut ne pas
  l'écrire.
- **C-2-9** — Le justificatif rend `number: null` et l'identifiant de la **pièce** dans `id`, avec `vatReturnId` pour
  la route de lecture et `documentKind` pour le genre de pièce. Motif : la pièce n'a pas de numéro ; l'écran (tva4b-6) compose son libellé. Alternative : un
  numéro fabriqué (année, période, version) côté serveur.
- **C-2-10** — Aucune modification de la sauvegarde ; un test d'aller-retour l'éprouve (AC-8). Motif : rien de neuf à
  emporter ; le test ferme le doute sur la restauration des liens et des pièces.
- **C-2-11** — Dérogation à la règle de splitting pour une touche `frontend` mécanique (une ligne et une liste de garde)
  plutôt que de laisser rougir G33 jusqu'à tva4b-6. Alternative : déplacer le genre neuf à tva4b-6 (la concordance
  resterait fausse entre les deux).
- **C-2-12** — L'écriture **annulée** et son **inverse** s'excluent **sans épreuve de place**. Motif : tva4b-1 date
  l'inverse de l'écriture annulée (`OriginDate`), si bien que la paire tombe le même jour dans la même concordance et
  s'annule sur chaque compte ; lui appliquer l'épreuve de place ferait paraître deux écarts qui se détruisent, pour une
  comptabilisation datée hors période puis annulée (C-0-11 : « la concordance exclut la paire »). Alternative :
  l'épreuve de place pour la paire (deux écarts de somme nulle). Réversible : une fonction pure.
- **C-2-14** — *(Validation P4, LOW 2 de la P3.)* La détection de collision de l'AC-1 est une **fonction pure**,
  `inserer_sans_collision` (`kesh-db`, module de la lecture), testée sans base (test 11 bis, mutation M11), au lieu d'une
  branche que nulle base ne peut monter. Motif : le cas « deux décomptes sur une écriture » est interdit par l'unicité
  de tva4b-1 ; seul un test de la fonction l'atteint, pour peu de code. Alternative : branche de défense sans test.
  Réversible : une fonction privée.
- **C-2-13** — **Noms alignés sur ce que tva4b-6 attend** (fiche lue à la validation P1) : genre d'écart
  `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` (et non `VAT_SETTLEMENT_ENTRY_OTHER_PERIOD`), champ d'écart `settledVatReturn`
  (forme de la référence de décompte : `vatReturnId`, `year`, `period`, `periodicity`, `kind`, `revision`,
  `periodStart`, `periodEnd`), champ de pièce `documentKind` (et non `vatDocumentKind`). Motif : un seul jeu de noms
  pour le serveur et l'écran ; le numéro de version du décompte s'appelle `revision` (`version` est le verrou
  optimiste) ; la fiche d'écran l'a repris (tva4b-6, AC-14 : `VatReturnRef.revision`, relu à la validation P4).
  Alternative : garder les noms d'origine et faire reprendre tva4b-6.

### Questions produit (tranchées comme le dirait la conception ; le développement suit la proposition)

- **Q-2-1** — **La trace des écritures de décompte annulées.** *Tranchée par le registre, C-0-11 (orchestrateur,
  2026-12-10), et par la fiche tva4b-1 (AC-1, AC-13, AC-15).* La migration de tva4b-1 crée
  `vat_return_settlement_cancellations` ; l'ensemble D la lit (AC-1, branches (2) et (3)) ; l'annulée et son inverse
  s'excluent (C-2-12). La proposition d'origine (une table d'historique, au lieu d'une colonne sur `journal_entries`) et
  son repli (écriture annulée visible en `UNCODED_LINE_ON_VAT_ACCOUNT`, issue P2) sont **caducs** : aucune issue à
  ouvrir sur ce point.
- **Q-2-2** — **Le libellé et la conduite à tenir** pour une écriture de décompte d'une autre période : la conception ne
  dit que « listée ». **Proposition** : écart ordinaire (statut `discrepancies`), sans refus ni correction proposée ; le
  manuel indique d'**annuler la comptabilisation** du décompte et de la repasser à une date de la période (l'écriture
  de décompte appartient à son décompte et ne se contre-passe pas à la main, tva4b-1 AC-13), ou de laisser l'écart si
  l'annulation est refusée ou voulue (exercice clos, C-0-8).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-84b/e84b2/` : `core-rouge.log`, `core-vert.log`,
`vitest-i18n.log`, `clippy.log`, `complet-1.log`, `mut-M1.log` à `mut-M5.log`, `mut-M2bis.log`, `mut-A.log`,
`mut-B.log`, `mut-M6c.log`, `final.log` (nextest) et le journal de `front.sh 2 final`.

### Completion Notes List

**Étape 0 (T0) — lignes relues au code (tête `6888573dd` de la branche d'epic)** :

- `crates/kesh-db/migrations/20261215000001_vat_return_payment.sql:51` — `uq_vat_returns_settlement_entry UNIQUE
  (settlement_entry_id)` (D-1.1) ; table `vat_return_settlement_cancellations` (`company_id`, `vat_return_id`,
  `journal_entry_id`, `reversal_entry_id`, `cancelled_at`, `cancelled_by`, deux `UNIQUE`) : lue par les branches (2) et
  (3) de l'AC-1 (D-1.4). Conforme.
- `crates/kesh-api/src/routes/vat_returns.rs:1346` — l'annulation contre-passe en `CancellationDating::OriginDate`
  (D-1.3 : l'annulée et l'inverse le même jour). Conforme.
- `crates/kesh-db/src/repositories/vat_returns.rs:1023` — tva4b-1 n'a pas gardé `list_settlement_cancellations` : elle
  a écrit `list_all_settlement_cancellations_by_company` pour l'export global (`exports/global.rs:482`). Non employée
  ici (C-2-8) ; la reprise croisée « la retirer » est soldée par tva4b-1.
- `crates/kesh-db/src/repositories/journal_entries.rs:3535` (`DocumentKind::VatReturn`) et
  `crates/kesh-db/src/repositories/vat_recoding.rs:403-405` (le recodage écarte l'écriture de décompte et la paire
  annulée) : D-1.6 levé ; aucune issue à ouvrir pour la ligne « recodage » de l'inventaire.
- `crates/kesh-db/src/backup.rs:69` et `:312` — la table d'historique est à `TABLES_TO_TRUNCATE` et aux absences admises
  (D-1.5) ; l'AC-8 le contrôle de bout en bout (vert).
- `crates/kesh-core/src/accounting/vat_returns.rs:52` (`VatReturnKind`), `vat_settings.rs:46` (`VatPeriodicity`) :
  aucun `Serialize` ; `ReferenceDeDecompte` les sérialise par `Display` (`en_texte`). `entities/vat_return.rs:46-57` :
  `year`, `period` en `i16`, `revision` en `i32` (lus tels quels, convertis).
- Fiche tva4b-6 (`tva4b-6-rapprochement-ecriture-ecran.md:180`, `:211`, `:238`) : noms `settledVatReturn`,
  `vatReturnDocument`, `vatReturnId`, `documentKind`, `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` — identiques à ceux livrés.
  La mention « tva4b-6 n'en prévoit aucun » bloc `settlementEntries` n'est plus dans la fiche (corrigée à la
  validation P4, L1) ; rien à reprendre.
- 83-6 : `crates/kesh-report/src/vat_report.rs` n'existe plus : la ligne « ancien rapport » de l'inventaire est close,
  aucune issue P2.
- 84-6a livrée : `GET /vat-returns/{id}/documents` et `…/documents/{doc_id}` (`crates/kesh-api/src/lib.rs:1574-1579`).
- Registre C-0-* : aucune contradiction avec la fiche relevée.

**Inventaire de l'AC-9, recompté** : relevé (1) `grep -rln "VatPayable\|VatRecoverable" crates/*/src | grep -v test`
→ **22** fichiers, la liste de la fiche. Relevé (2) `grep -rln "default_vat_recoverable_account_id\|
default_vat_payable_account_id" crates/*/src | grep -v test` → **11** (12 à la fiche : `kesh-report/src/vat_report.rs`
retiré par 83-6). Relevé (3) `grep -rn "is_vat_account()" crates/*/src | grep -v test` → **17** lignes dans **8**
fichiers (15 et 7 à la fiche) : site neuf `crates/kesh-api/src/services/decompte_ecriture.rs:381`, `:513` (tva4b-1,
l'**écrivain** de l'écriture de décompte, qui classe ses lignes par rôle de compte) — sans effet sur la lecture du
mouvement, trié « sans effet ».

**Livré** : AC-1 à AC-12, tâches T0 à T8. **Écarts à la fiche** :

- **E-1** (AC-1) : l'état est rendu par la requête comme son rang dans `EtatDEcritureDeDecompte::ALL`, et les trois
  branches sont une constante (`BRANCHES_DES_ECRITURES_DE_DECOMPTE`) réunie en `UNION ALL` ; chaque branche lit la
  référence du décompte elle-même. Même requête, mêmes filtres.
- **E-2** (tests 20, 21) : un module de test commun neuf, `crates/kesh-api/tests/common/decompte_tva.rs` (montage,
  dépôt, comptabilisation à une date, annulation), employé par `vat_concordance_e2e.rs` et
  `journal_entry_documents_e2e.rs`, plus `common::tva::setup_avec_documents`. Les helpers de même objet de
  `vat_return_settlement_e2e.rs` (tva4b-1) **ne sont pas** remplacés (fichier d'une autre story, risque de conflit avec
  tva4b-3) : doublon de test assumé, à reprendre à la story de solde (texte d'issue prêt, non ouvert : entrée 10
  du registre de l'orchestrateur).
- **E-3** (garde de source `aucune_jointure_a_un_document` de 83-3a) : la lecture neuve nomme `c.journal_entry_id`
  (colonne de l'historique), que la garde prenait pour une clé de document. La garde retire la constante des branches
  du code examiné et exige qu'elle ne nomme que cette clé et l'historique.
- **E-4** (AC-11 b) : le manuel dit que l'écriture de décompte « montre » ses pièces dans la visionneuse ; d'ici
  tva4b-6 (D-6.2), l'écran ne sait pas les ouvrir — défaut interne à la branche d'epic, attendu par la fiche.
- **E-5** (AC-8, test 22) : le test d'aller-retour pose ses données en SQL direct (comme le test 26 de tva4b-1), non
  par l'API ; il lit la concordance, les justificatifs et la pièce par HTTP avant et après l'import. **Écart à
  l'AC-8** (« base neuve ») : l'import se fait sur la même base que l'export, dont les tables sont tronquées par
  l'import (l'historique est à `TABLES_TO_TRUNCATE`) ; aucun second montage n'est écrit.
- **E-6** (process) : deux remplacements de texte (`crates/kesh-api/src/services/concordance_tva.rs`, en-tête
  d'imports de `crates/kesh-db/tests/vat_concordance_repository.rs`) ont été faits par un court script Python au lieu
  de l'outil d'édition, contre la consigne de l'epic ; contenu relu, identique à une édition à l'outil (commit
  `f726c86cb`). Toutes les autres éditions, mutations comprises, sont passées par l'outil d'édition.

**Tests d'abord** : `kesh-core` — tests 1 à 8 écrits avant le calcul, `est_exclue` neutralisée : **7 rouges** sur 37
(`core-rouge.log` : tests 1 à 6 et la propriété ; le test 7 et `la_marque_suit_l_ecriture` verts, attendu — le 7 ne
rougit que sous M5). `kesh-db`, `kesh-report`, `kesh-api` : tests écrits avec le code ; leur pouvoir de détection est
établi par les mutations, non par un rouge préalable.

**Mutations jouées** (chacune restaurée, `git status` vide constaté) :

| # | Mutation | Rouges constatés |
|---|---|---|
| M1 | exclusion neutralisée | 1, 2, 5, 6, propriété |
| M2 | ligne hors place classée par `classer` | 3, 6, propriété |
| M2 bis | épreuve de place pour l'annulée et l'inverse | 6, propriété |
| M3 | bornes exclusives | 1, 2, 4, 5 |
| M4 | exclue des totaux mais comptée à `ledger.accounts` | 1, 2, 5, 6, propriété |
| M5 | marque honorée sur une ligne codée | 7 |
| M6 | `vrd.company_id` retiré (justificatifs) | 15 et la garde `chaque_table_porte_le_filtre_de_societe` |
| M6 | `c.company_id` retiré (historique) | 10 — **après** ajout d'un cas que ce seul filtre écarte (`c7a730cf8`) ; avant, seule la garde de construction `la_requete_porte_ses_filtres` rougissait (`mut-B.log`) |
| M7 | branche vivante limitée à `filed` | 9 |
| M8 | non jouée : une seule fonction d'union lue par les deux appels ; une branche « sur un seul chemin » n'a pas de forme sans dupliquer la requête. Le test 19 compare `hasDocuments` à la liste | — |
| M9 | pièces de toutes les versions de la période | 17 |
| M10 | branches de l'historique vidées (`AND FALSE`) | 11, 12, 20 (`la_comptabilisation_ne_change_pas…`, `annulation_d_une_ecriture_hors_place_sans_ecart`) ; 22 non rejoué |
| M11 | `inserer_sans_collision` remplacée par un `insert` | 11 bis |

**Gates réellement exécutés** :

- `cargo fmt --all -- --check` : vert.
- `lourd.sh 2 clippy … clippy --workspace --all-targets -- -D warnings` : premier passage rouge (`clone_on_copy` dans
  le test neuf de l'AC-8), corrigé ; second passage **vert**.
- `leger.sh 2 core-vert cargo nextest run -p kesh-core` : **948/948**.
- Vitest ciblé (`i18n-keys.test.ts` et `src/lib/features/vat-form`) : **169/169** ; `sitesTotal` relu à la garde :
  **5229**, inchangé.
- `place.sh 1 nextest.sh 2 complet-1` (suite complète, profil ci, commit `4c06ac9f0`) : **8911 passés, 0 échec, 28
  ignorés** ; G33 (g) verte ; les 33 tests neufs ou touchés passés (relevé nominatif au journal).
- **Au dernier commit de code** (arbre de `2963fa00d`, code identique à `c7a730cf8`, cible cargo recréée à froid) :
  `place.sh 1 nextest.sh 2 final` (suite complète, profil ci) : **8911 passés, 0 échec, 28 ignorés** (1605 s),
  `ecritures_de_decompte_filtre_de_societe` compris ; `front.sh 2 final` : `svelte-check` **0 erreur** (31
  avertissements préexistants, 5 fichiers hors périmètre), `lint-i18n-ownership` vert, Vitest **8925/8925** (507
  fichiers), `build` vert.
- E2E Playwright : **non lancé** — aucun écran ni spec ne change (règle de la consigne).

### File List

- `crates/kesh-core/src/accounting/vat_concordance.rs`
- `crates/kesh-core/src/accounting/vat_concordance_tests.rs`
- `crates/kesh-db/src/repositories/vat_concordance.rs`
- `crates/kesh-db/tests/vat_concordance_repository.rs`
- `crates/kesh-api/src/services/concordance_tva.rs`
- `crates/kesh-api/tests/vat_concordance_e2e.rs`
- `crates/kesh-api/tests/journal_entry_documents_e2e.rs`
- `crates/kesh-api/tests/admin_full_import_e2e.rs`
- `crates/kesh-api/tests/common/mod.rs`
- `crates/kesh-api/tests/common/tva.rs`
- `crates/kesh-api/tests/common/decompte_tva.rs` (neuf)
- `crates/kesh-report/src/documents.rs`
- `crates/kesh-report/tests/documents.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/vat-form/vat-concordance-labels.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- `_bmad-output/implementation-artifacts/tva4b-2-concordance-et-pieces.md`

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif ; choix C-2-1 à C-2-11, questions Q-2-1 et Q-2-2, à
  reporter au registre par l'orchestrateur.
- 2026-12-10 — **Validation P1** — passe complète (P1), modèle B. Décompte **avant remédiation** : 0 CRITICAL, 1 HIGH,
  5 MEDIUM, 2 LOW ; tous viennent de la fiche d'origine (aucun recyclage : première passe). Statut laissé à `drafted`
  (MEDIUM+ remédiés, une passe de plus pour le contrôler). Remédié : **(H1)** la fiche n'appliquait pas C-0-11 ni la
  fiche tva4b-1 lue (AC-1, AC-13, AC-15, AC-3) — l'ensemble D lit désormais `vat_return_settlement_cancellations` (trois
  branches `UNION ALL`, états `Live` / `Cancelled` / `Reversal`), la branche « contre-passation d'une écriture vivante »
  (inexistante : écriture possédée par son décompte) et le cas AC-3 (d) « inverse datée d'une période ultérieure »
  (impossible : `OriginDate`) sont retirés, l'annulée et son inverse s'excluent sans épreuve de place (C-2-12), D-1.3 à
  D-1.5, Q-2-1, C-2-7, AC-8 (la table est restaurée), AC-12, tests 6, 9 à 12, 20, 22, M2 bis, M10 ; **(M1)** le manuel et
  Q-2-2 disaient de « contre-passer » l'écriture hors période : geste refusé (propriété `OwnedByVatReturn`), remplacé par
  *annuler la comptabilisation puis repasser à la date de la période* ; **(M2)** noms alignés sur tva4b-6 (C-2-13) :
  `SETTLEMENT_ENTRY_OF_OTHER_PERIOD`, `settledVatReturn` (forme de la référence de décompte, `revision` et non
  `version`), `documentKind` ; clé i18n et libellé de table suivent (AC-6, § i18n) ; **(M3)** inventaire de l'AC-9 clos
  par trois relevés (21 fichiers du rôle, compte désigné, `is_vat_account()`) ; le relevé annoncé ne trouvait pas
  `vat_report.rs` ; **(M4)** tests 13 à 19 de `documents.rs` énumérés, mutations M6/M7 corrigées ; **(M5)** D-6.1 dit que
  tva4b-6 ne prévoit aucun bloc `settlementEntries` (reporté au rapport) ; **(L1)** la lecture
  `list_settlement_cancellations` de tva4b-1 n'est pas employée (C-2-8, reporté au rapport) ; **(L2)** en-tête et
  extrait du service (`mut`, `finish`) mis à jour. Propagation : `grep -n "VAT_SETTLEMENT_ENTRY_OTHER_PERIOD\|vatDocumentKind\|
  est_a_sa_place\|reversal: true\|settlement:"` sur la fiche : seules restent les mentions voulues (C-2-13, § Propagation).
  Signal de splitting jugé : aucun découpage ne s'impose (voir « Dérogation »). `sitesTotal` : non relu (aucun code
  touché), relevé attendu inchangé à l'étape 0. Choix nouveaux : C-2-12, C-2-13 ; Q-2-1 tranchée par C-0-11.
- 2026-12-10 — **Validation P2** — passe ciblée (P2), modèle A, sur la remédiation de la P1 (`faef979b2`). Décompte
  **avant remédiation** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW. Statut laissé à `drafted` (MEDIUM remédiés, une passe
  de plus pour les contrôler). Remédié : **(M1, fiche d'origine, reconduit par la remédiation H1 de la P1)** la fiche
  ignorait `uq_vat_returns_settlement_entry` que tva4b-1 ajoute (AC-1 (i), C-1-15 : « invariant dont tva4b-2, D-1.1,
  dépend ») : « le schéma ne l'interdit pas » (AC-1), cas « désignée par deux décomptes » du test 11 (impossible à
  construire), motif « aucune unicité » de C-2-8, Contexte et D-1.1 corrigés ; la branche d'invariant reste, en défense
  en profondeur, sans test qui la monte ; **(M2, recyclage de la remédiation M3 de la P1)** l'inventaire de l'AC-9 ne
  se recomptait pas : le relevé (1) sans filtre écrit rend 28 fichiers, avec `grep -v test` 22 (et non 21 : l'extrait
  `post_restore/20260722000001_accounts_role_postable.sql` manquait), `credit_notes.rs` était rangé au relevé (1) sans y
  être, le relevé (2) n'était pas une commande — trois commandes écrites, 22 et 12 fichiers tous triés (lignes neuves :
  réglages des comptes désignés, rejeu après restauration) ; **(L1, recyclage H1)** colonnes « test qui rougit » de M2 bis
  (12 retiré : test de lecture) et de M10 (6 retiré : marques posées à la main ; 22 ajouté), M10 replacée en fin de
  table ; **(L2)** C-2-13 disait « sans reprise de la fiche d'écran » alors que `revision` en demande une (tva4b-6
  AC-14). Propagation : `grep -n "unicité\|ne l'interdit pas\|deux décomptes\|doublon de ligne\|vingt et un\|21 fichiers\|
  huit y sont"` sur la fiche : seules restent les mentions voulues et l'entrée de la P1 (non réécrite). Choix nouveaux :
  aucun. Signal de splitting : aucun (défauts de contrat et d'inventaire, sans passage d'un volet à l'autre).
- 2026-12-10 — **Validation P3** — passe ciblée (P3), modèle C, sur la remédiation de la P2 (`20fe6a821`). Décompte
  **avant remédiation** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. Statut passé à `ready-for-dev` (aucun finding au-dessus
  de LOW). Vérifié sans défaut : **M1** (`uq_vat_returns_settlement_entry UNIQUE (settlement_entry_id)` lu dans la fiche
  de tva4b-1, AC-1 (i) ; AC-1, test 11, C-2-8, Contexte et D-1.1 alignés) ; **M2** (les trois relevés recomptés par
  leurs commandes : `grep -rln "VatPayable\|VatRecoverable" crates/*/src | grep -v test` 22 fichiers, sans filtre 28 ;
  `grep -rln "default_vat_recoverable_account_id\|default_vat_payable_account_id" crates/*/src | grep -v test` 12 fichiers,
  les sept et les cinq propres nommés ; `grep -rn "is_vat_account()" … | grep -v test` 15 lignes dans sept fichiers,
  tous nommés) ; **L1** (colonnes de M2 bis et M10 conformes aux tests 6, 12, 20, 22) ; **L2** (C-2-13 et tva4b-6 AC-14 :
  `VatReturnRef` porte `version`, la fiche d'écran devra reprendre `revision`). Propagation : `grep -n "unicité\|ne
  l'interdit pas\|deux décomptes\|doublon de ligne\|vingt et un\|21 fichiers\|huit y sont"` : seules restent les mentions
  voulues et l'entrée de la P1. Remédié : **(LOW 1)** le relevé (3) disait « gardes internes » pour des lignes de tests
  (`mod tests`, `#[test]`) et ne donnait pas son décompte : relevé à quinze lignes, filtre par ligne signalé. **Signalé,
  non remédié (LOW 2)** : la branche d'invariant « désignée par deux décomptes » n'a pas de test (AC-1, test 11) ; une
  fonction pure de collision dans `kesh-core` la testerait sans base — choix à trancher par le mainteneur, non tranché
  ici. Choix nouveaux : aucun. Signal de splitting : aucun. Reprises hors fiche, au rapport de validation (section « À
  reprendre ailleurs ») : tva4b-1 AC-15 prévoit `list_settlement_cancellations` pour tva4b-2, que tva4b-2 n'emploie pas
  (C-2-8) ; le « C-1-15 » de tva4b-1 n'est pas au registre de l'epic.
- 2026-12-10 — **Validation P4** — passe ciblée (P4), modèle B, sur la remédiation de la P3 (`04f2fd90e`). Décompte
  **avant remédiation** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW. Statut `ready-for-dev` conservé (aucun finding au-dessus
  de LOW). Remédiation de la P3 vérifiée au code : le relevé (3) rend quinze lignes dans sept fichiers
  (`grep -rn "is_vat_account()" crates/*/src | grep -v test`), les lignes de `entities/account.rs:760-769` sont dans
  `mod tests` (`:746`) et celles de `chart_of_accounts/mod.rs:1643`, `:1660` dans `mod tests` (`:700`) ; les relevés (1)
  et (2) rendent 22 et 12 ; sans défaut. Remédié : **(L1)** reprise croisée : D-6.1 et l'AC-6 disaient que tva4b-6 ne
  prévoit aucun bloc `settlementEntries` — il le prévoit (tva4b-6, AC-20) ; **(L2)** C-2-13 demandait encore la reprise
  de `VatReturnRef.version` : tva4b-6, AC-14, porte `revision` ; **(L3)** reprise croisée : l'AC-10 dit désormais qu'aucune
  ligne n'est à ajouter à la table des codes du § 10 de `docs/api-external.md` (aucun code d'erreur neuf, tva4b-7 C-7-10
  tient le filet) ; **(L4, LOW 2 de la P3)** la branche « deux décomptes sur une écriture » est testée par une fonction
  pure `inserer_sans_collision` (test 11 bis, mutation M11, C-2-14, AC-1, T3) ; **(L5)** le relevé (3) du Contexte
  reprend la commande exacte, le décompte et l'entité `account.rs`. Règle d'interface et taux : sans objet (fiche
  serveur, aucun formulaire, aucun taux). Propagation : `grep -n "n'en prévoit\|s'il y en a un\|devra reprendre\|sans test
  qui la monte"` : seules restent les entrées des passes passées (non réécrites). Choix nouveau : C-2-14. Signal de
  splitting : aucun.
- 2026-12-12 — **Développement** (`bmad-dev-story`, mode non interactif). Commits : `b3350179c` (kesh-core, tests
  d'abord), `f726c86cb` (kesh-db, service, kesh-report, i18n, écran mécanique, tests 9 à 22), `4c06ac9f0` (API, manuel
  FR), `c7a730cf8` (test du filtre `c.company_id`, mutation M6). Étape 0, inventaire recompté (22 / 11 / 17 lignes dans
  8 fichiers), écarts E-1 à E-6, mutations et gates : Dev Agent Record. Choix nouveaux : aucun `C-2-*` au-delà de
  C-2-14 (les écarts ne changent aucun comportement). **Arrêt sur consigne de l'orchestrateur (disque saturé)** : les
  gates au dernier commit de code `c7a730cf8` — nextest complète (`place.sh 1 nextest.sh 2 final`) et `front.sh 2
  final` — **n'ont pas tourné** (le `front.sh` lancé a été arrêté avant toute sortie). Le dernier gate complet vert est
  celui de `4c06ac9f0` (8911/8911) ; `c7a730cf8` n'ajoute qu'un cas au test 10, vu vert seul par le binaire ciblé
  `vat_concordance_repository` (8 tests, sous mutation : 1 rouge attendu ; sans mutation, non rejoué). Statut laissé à
  `in-progress` jusqu'à ces deux gates.
- 2026-12-12 — **Gates finaux** au dernier commit de code (reprise après la remontée du disque, cible recréée) :
  nextest complète **8911/8911** (28 ignorés) ; `front.sh 2 final` vert (check 0 erreur, lint i18n, Vitest
  8925/8925, build). Statut passé à `review`.
- 2026-12-12 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW. Corrigés en un lot
  (lot relu par une passe ciblée) : **L1** `"vat_return_documents"` ajouté à `DOCUMENTS` de la garde
  `aucune_jointure_a_un_document` (`vat_concordance_e2e.rs`, 6 noms) ; **L6** `unwrap_or_default` remplacé par un
  `expect` motivé (état tiré de la liste fermée `ALL`) dans `requete_des_ecritures_de_decompte`. Déclarés : **L2**
  (écart à l'AC-8 écrit à E-5), **L3** (doublon des aides de test écrit à E-2, déjà au registre des issues de
  l'orchestrateur, entrée 10). Sans suite : **L4** (hors périmètre, recontrôle à tva4b-6), **L5** (constat, aucun
  remède). Aucune issue proposée. Fichier de `kesh-db` touché (L6, sans changement de comportement). Gates au dernier
  commit de code : `cargo fmt --check` vert ; clippy `-D warnings` vert ; nextest complète **8911/8911** (28 ignorés).
  Frontend non touché, E2E non joué (aucun écran changé).
- 2026-12-12 — **Revue de code P2** (passe ciblée sur `9f551d3b6`, prompt versionné hors dépôt
  `epic-84b/prompts/tva4b-2-review-p2.md`) : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 3 LOW. Corrigés par l'orchestrateur, sur
  la fiche seule (aucune ligne de code) : **M1** — l'entrée précédente écrivait « lot relu par une passe ciblée » avant
  que cette passe ait eu lieu ; c'est la présente entrée qui en rend compte (rapport `epic-84b/tva4b-2-review-p2.md`).
  **L1** — journaux des gates de l'entrée précédente : nextest complète `e84b2/review-p1.log` (8911/8911, 28 ignorés),
  clippy `e84b2/clippy-p1.log` (rc 0) ; `cargo fmt --check` sans journal, revérifié à la lecture par la passe. **L3** —
  le doublon E-2 est un texte d'issue prêt au registre de l'orchestrateur (entrée 10), **non encore ouvert sur
  GitHub**. **L2** (`expect` motivé en production, invariant tenu par `liste_fermee!`) : laissé tel quel, remède
  facultatif. Une passe ciblée relit cette entrée (règle : une passe qui rend un MEDIUM appelle une passe de plus).
- 2026-12-12 — **Revue de code P3** (passe ciblée sur `bb3349130`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 3 LOW — **boucle
  close** (aucun finding au-dessus de LOW ; les corrections ne touchent que la fiche). Annotations de l'orchestrateur :
  **L1** — dans l'entrée « Revue de code P1 », « (lot relu par une passe ciblée) » était écrit avant toute passe : la
  relecture indépendante de ce lot est la revue P2 (`9f551d3b6`) ; texte d'origine laissé tel quel. **L2** — le code de
  sortie de clippy cité à l'entrée P2 se lit dans `e84b2/clippy-p1.out` (`CLIPPY_EXIT=0`), non dans `clippy-p1.log`.
  **L3** — E-2 dit désormais « texte d'issue prêt, non ouvert ». Tendance de la revue : P1 complète (modèle A) 0/0/0/6 →
  P2 ciblée 0/0/1/3 → P3 ciblée 0/0/0/3. Statut `done`.
