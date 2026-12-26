# Story 80-5a : le lot par période, serveur

Status: draft (fiche rédigée, à valider)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `9ac3502c0`. Elle
**remplace la fiche 80-2a**, dont elle garde les décisions Q1 à Q11 (Q1 et Q9 à Q11, encore ouvertes dans cette fiche,
sont tranchées au fichier d'epic du 2026-12-26, § « Décisions en vigueur » ; Q11 a changé d'objet, puisque le locataire
d'un bail ne se change plus) et les remèdes de ses deux passes de validation, mais
pas la boucle : fiche neuve, boucle neuve. Sources : le fichier d'epic (§ 80-5a, § « La période dans la QR-facture »), le
modèle de données (`modele-baux-charges.md`, § 4.1, § 5.1, § 5.2, § 5.4), le code relu à cette tête. Elle suppose les
80-4a et 80-4b fusionnées.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au
tag). Branche : `story/80-5a-lot-par-periode-serveur`, partie de `epic/80-baux-loyers` après la 80-4b. **Une migration
neuve**, `<horodatage>_invoice_lease_link.sql`, non breaking. Dépend de : 80-4b, et de la réponse du contributeur de la
TVA sur la facture de plusieurs mois (un repli est écrit : AC-10). Bloque : 80-5b, 116-1, 116-2.

## Ce qui est déjà décidé

- **D1 — Une facture de loyer par bail et par période**, en **brouillon** : rien n'entre dans les livres sans la
  validation. Un bail n'est facturé que le mois où sa période commence.
- **D2 — Mois admis** (Q1) : tout mois passé, le mois courant, au plus le suivant, au jour de Zurich.
- **D3 — Une ligne par mois** ; date et échéance au premier jour de la période ; conditions de paiement vides (Q4).
- **D4 — Baux pris** (Q11) : ceux en vigueur ce mois-là d'après leurs dates, même terminés depuis ; un bail archivé
  n'est jamais pris. Loyer du mois d'entrée : celui du jour de l'entrée (Q3).
- **D5 — Mois d'entrée et de sortie facturés entiers** (Q7) ; le prorata vient avec l'Epic 117.
- **D6 — Le code TVA du bail se juge à la date du loyer, à la préparation**, par les fonctions existantes. Code refusé :
  aucun brouillon. Année TVA non réglée sous une inscription : aucun brouillon, quel que soit le code (Q8,
  `LEASE_VAT_YEAR_NOT_SET`). Loyer hors taxe, type de prix `net`.
- **D7 — Compte rendu bail par bail** : `{ accepted, failed }`, statut 200. Une période déjà facturée revient à chaque
  relance, sous son code (Q10). `VAT_DOCUMENT_NOT_CODED` est un avertissement, `VAT_CODE_REQUIRED` un refus de la seule
  facture (Q5).
- **D8 — Adresse du locataire incomplète** (Q9) : brouillon préparé, avec un avertissement ; **une fois l'adresse
  corrigée, la facture porte la bonne adresse** (exigence du Project Lead : critère et test).
- **D9 — Une période annulée par un avoir reste facturée** ; on la refait à la main.
- **D10 — Validation en lot** réservée aux factures nées d'un bail (Q6). État du mois sans simulation (Q2).
- **D11 — Sur un brouillon né du lot, le montant et la désignation se modifient ; aucune ligne ne s'ajoute ni ne se
  retire** (Project Lead, 2026-12-26).
- **D12 — Un changement de périodicité ne prend effet qu'à une limite de période** (modèle, I5). Le gel des lignes de
  montants déjà facturées, que propose le modèle (§ 5.4), est rouvert : Q4.

## Story

En tant que bailleur,
je veux préparer d'un geste, pour un mois donné, la facture de loyer de chaque bail dont une période commence, puis les
valider en lot,
afin de facturer mes loyers sans les ressaisir et sans jamais facturer deux fois le même jour d'un même bail.

## État des lieux (relu au code le 2026-12-26, `9ac3502c0`)

- **Cœur** — `crates/kesh-core/src/leases/mod.rs` : `rent_at`, `prochain_loyer_facturable`, `lease_vat_code_issue`, et,
  après la 80-4b, `periode_de_la_grille`. Bornes de dates : `ANNEE_MIN` (`crates/kesh-core/src/dates.rs`). Jour de
  Zurich : `state.horloge.aujourd_hui()`.
- **TVA, à appeler sans modifier** — `premier_refus_de_fond` et `RefusDeCodeDeVente`
  (`crates/kesh-core/src/accounting/vat_lines_documents.rs`) ; `pre_passe_par_positions`, `taux_du_code`,
  `code_lu_de_la_societe` (`crates/kesh-db/src/repositories/vat_lines.rs`) ; `preparer_brouillon`,
  `controler_validation` (`crates/kesh-db/src/repositories/sale_documents_vat.rs`) ; motif `AnneeNonReglee`
  (`crates/kesh-core/src/accounting/vat_settings.rs`) ; `vat_rates::ensure_rates_valid`, par `controler_les_taux`
  (`crates/kesh-api/src/routes/invoices.rs`).
- **Factures, dépôt** — `crates/kesh-db/src/repositories/invoices.rs` : `invoice_columns!`, `invoice_snapshot_json`,
  `LINE_COLUMNS`, `insert_lines`, `fetch_lines`, `create`, `create_avec_avertissements`, `is_no_op_change`,
  `update_avec_avertissements`, `delete`, `validate_invoice`. ⚠️ `update_avec_avertissements` **efface puis réinsère**
  toutes les lignes : une colonne de ligne que l'appelant ne porte pas serait perdue.
- **Factures, routes** — `create_invoice`, `preparer_les_lignes`, `update_invoice`, `validate_invoice_handler`
  (`controler_la_capacite_du_pdf`, puis `retry_on_deadlock`). Effacer un brouillon : Administrateur seulement.
- **Un avoir pose bien `status = 'cancelled'`** sur sa facture (`crates/kesh-db/src/repositories/credit_notes.rs`) ; une
  note de la passe 1 de la 80-2a disait le contraire.
- **`NewInvoice` et `NewInvoiceLine` sont construits par `kesh-seed`** (`src/pieges.rs`) : aucun champ ne s'y ajoute. Un
  champ de plus à `Invoice` ou `InvoiceLine` casse des littéraux de test (`kesh-reconciliation/src/matching.rs`,
  `kesh-db/src/repositories/{reconciliation,invoices,credit_notes}.rs`, `kesh-api/src/routes/{invoice_email,
  invoice_pdf_service}.rs`, `exports/csv_tables.rs`) et la déstructuration exhaustive de
  `kesh-api/src/services/factures.rs` : à recompter par le compilateur.
- **PDF et QR** — `crates/kesh-api/src/routes/invoice_pdf_service.rs` : `qr_message_prefix_for`,
  `QR_MESSAGE_MAX_CHARS`, `qr_unstructured_message`, `build_qrbill_inputs`, `adresse_complete` (privée). Le contact se
  lit **au moment du PDF**, non à la création du brouillon ; un brouillon n'a pas de PDF (`InvoiceNotValidated`), et le
  premier PDF rendu d'une facture validée est **figé** (`routes/issued_invoice_pdf.rs`).
- **Marques d'isolation de Fluent** (U+2068, U+2069) : retirées par `qr_message_prefix_for` et par le libellé des
  conditions de paiement (`routes/contacts.rs`). Tout texte stocké ou imprimé les retire.
- **Lots** — `database_error_failed_proposal` (`routes/reconciliation.rs`), seul site du littéral `"DATABASE_ERROR"`,
  tenu par `crates/kesh-api/tests/database_error_garde.rs` (`FICHIERS: [&str; 6]`) ; `blocker_de`
  (`routes/fx_revaluation.rs`) lit déjà `(code, message, details)` d'une `AppError` par sa réponse.
- **Colonnes engendrées** — précédents `singleton_role`, `client_number_uniq`, `active_uniq`, `current_slot`. La
  sauvegarde les exclut (`non_generated_columns`, `backup.rs`).
- **Règlement** — `chk_invoices_paid_at_after_date` (`20260419000001_invoice_paid_at.sql`), que l'Epic 116 remplacera.
- **Manuel** — `factures-recurrentes.tex` décrit déjà le lot : R531, R532, R545, R554, R583, R1946, R1949, R1953 à R1957,
  R1964 et l'ouverture du § « Modifier, archiver et réactiver ».

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`. `kesh-reconciliation` ne change que dans un littéral de
test. **Signal de taille** : le nombre de modules tient, mais la story est la plus lourde de l'epic (migration, trois
routes, deux gardes sur la fiche, un verrou sur les brouillons, la QR). La coupe
est proposée à la question **Q1** ; les critères, les tâches et les mutations portent déjà leur partie, **(a)** ou
**(b)**.

## Critères d'acceptation

Les noms de codes, de routes et de fonctions sont des propositions ; un nom changé se change partout.

### Base

1. **AC-1 — Migration `<horodatage>_invoice_lease_link.sql`**, horodatage fixé au T0, postérieur à `20261224000002` et à
   toute migration de `main` et des branches ouvertes. Ajouts seuls :
   - `invoices` : `lease_id BIGINT NULL` (`fk_invoices_lease`, `RESTRICT`) ; `lease_kind VARCHAR(16) NULL`
     (`chk_invoices_lease_kind` : `rent`, `statement`, comparés en binaire comme `chk_invoice_lines_line_type`) ;
     `lease_period_start DATE NULL`, `lease_period_end DATE NULL` ; `lease_rent_key DATE` engendrée, virtuelle :
     `lease_period_start` si `lease_kind = 'rent'`, sinon `NULL` ; `uq_invoices_lease_rent (lease_id, lease_rent_key)` ;
     `chk_invoices_lease_all_or_none` (les quatre colonnes toutes nulles ou toutes posées) ;
     `chk_invoices_lease_period_order` (fin `>=` début) ;
   - `invoice_lines` : `lease_nature VARCHAR(24) NULL` ; `chk_invoice_lines_lease_nature` (`rent`, `advance`, `flat`,
     `statement_charges`, `statement_balance`, `statement_consumption`, en binaire aussi) ;
     `chk_invoice_lines_unpriced_no_lease_nature` (nulle si `line_type <> 'priced'`).

   Les deux listes sont **complètes dès cette migration**, qui sera publiée. En-tête : non breaking (`min_required`
   0.17.6), DDL seul, fenêtre d'import, et SQL de retour **qui a tourné** (T0) : contraintes et clé étrangère, puis index,
   puis colonnes, puis ligne de `_sqlx_migrations`. Ce retour se joue **avant** celui des baux : **ce seul en-tête**
   le dit, avec le manuel d'administration. La story **ne touche pas** `20261224000002_leases.sql`, dont l'empreinte ne
   change plus après la 80-4b.
2. **AC-2 — Suites** : ligne d'audit (P5, 114 migrations), P6 (`migrations_upgrade_path.rs` : `total` 114, fenêtre
   `total - 80`, et chaque site du `grep`), P7 (rien à trier), empreinte, squash, `test_schema_guard.rs` vert.
3. **AC-3 — Sauvegarde, import, export** : cinq `Absence::Colonne` (quatre de `invoices`, une d'`invoice_lines`) ; la
   colonne engendrée n'est ni exportée ni attendue. Une sauvegarde de la dernière version publiée s'importe, colonnes à
   `NULL`. Une facture trimestrielle liée revient à l'identique, nature des lignes comprise. `invoices.csv` et
   `invoice_lines.csv` gagnent leurs colonnes **en fin de ligne**.

### Règles pures (`kesh-core/src/leases/`)

4. **AC-4 — Période d'un bail.** `periode_du_bail(bail, mois)` rend, pour un bail en vigueur au moins un jour du mois, la
   période qui contient ce mois : celle de la grille (80-4b), **bornée** au 1er du mois de l'entrée et au dernier jour du
   mois de la sortie. `rien` si le bail n'est pas en vigueur ce mois-là. Le bail est **à facturer** pour `mois` si la
   période commence à `mois`. « Où commence une période du bail » est écrit **une fois**, à la 80-4b (AC-7) ;
   `periode_du_bail`, `prochain_loyer_facturable` et `nextPeriodStart` appellent cette fonction. Une période commence
   donc toujours un 1er et finit un dernier jour de mois. *(Exemple : trimestre civil, entrée le 15.02 : première
   facture de février, du 01.02 au 31.03. Q2.)*
5. **AC-5 — Lignes.** `lignes_de_la_periode` : une ligne par mois de la période, loyer en vigueur au 1er du mois, ou au
   jour de l'entrée pour le mois d'entrée ; nature `rent`. Régime `flat` ou `advance` rencontré (impossible par l'API,
   possible en base) : refus typé, jamais une panique ni une ligne de moins.

### Dépôt

6. **AC-6 — `invoices::create_for_lease(pool, acteur, new, lien, avertissements)`**, `LienDeBail { lease_id,
   lease_version, kind, period_start, period_end, natures }`. Corps commun factorisé avec `create_avec_avertissements` ;
   `NewInvoice` et `NewInvoiceLine` inchangés. Dans **une** transaction :
   1. verrou du bail (`FOR UPDATE`), scopé par société : autre société → `Invariant` ; archivé ou `version` différente de
      celle qui a servi au calcul → `OPTIMISTIC_LOCK_CONFLICT` dans `failed[]` (la fiche a changé : on relance) ;
   2. lecture **verrouillante** des factures `rent` du bail dont la période touche la nouvelle, **quel que soit leur
      statut** : même début → `PeriodAlreadyInvoiced` ; autre période → `PeriodOverlap` ;
   3. facture, lignes avec leur nature, audit.

   La violation de `uq_invoices_lease_rent` se traduit aussi en `PeriodAlreadyInvoiced`, jamais en `500` ; venu de la
   **contrainte**, ce refus a `details: null` ; venu du **contrôle**, il porte `{ invoiceId, status, invoiceNumber }`.
   Appel sous `retry_on_deadlock` ; un interblocage qui survit aux trois essais va dans `failed[]` (`DATABASE_ERROR`),
   et la relance reprend ce bail.
7. **AC-7 — Une nature n'existe que sur une facture liée** (modèle, I11) : `create` et `update` ordinaires ne peuvent pas
   en poser, et l'API ignore ce champ en entrée. La base ne le garantit pas (deux tables) : écrit au doc-comment.
8. **AC-8 — Entités.** `Invoice` gagne `lease_id`, `lease_kind`, `lease_period_start`, `lease_period_end` ; `InvoiceLine`,
   `lease_nature`. L'instantané d'audit les porte. `lease_kind` et `lease_nature` sont des **énumérations** complètes,
   lues avec le même refus qu'un `line_type` inconnu.

### Préparer

9. **AC-9 — `POST /api/v1/leases/invoices/prepare`**, corps `{ "month": "AAAA-MM" }`. Comptable et Administrateur, clé
   d'API d'écriture comprise. Mois illisible → `400` ; hors de `ANNEE_MIN`-01 … mois suivant → `400
   LEASE_MONTH_NOT_ALLOWED`, `details { month, lastMonth }`. Réponse `200` : `{ month, accepted, failed, notDue }`, par
   identifiant de bail croissant. `notDue` : les baux en vigueur dont aucune période ne commence ce mois-là,
   `{ leaseId, nextPeriodStart }` (`null` s'il n'y en a plus). Un bail sans rapport avec le mois n'apparaît pas. Chaque
   bail a sa propre transaction.
10. **AC-10 — Ordre des contrôles d'un bail** ; le premier refus va dans `failed[]`, `{ leaseId, errorCode, details }` :

    | Rang | Contrôle | Code |
    |---|---|---|
    | 1 | période déjà facturée, tout statut | `LEASE_PERIOD_ALREADY_INVOICED` `{ invoiceId, status, invoiceNumber }` |
    | 2 | période qui en touche une autre | `LEASE_PERIOD_OVERLAP` `{ invoiceId, periodStart, periodEnd }` |
    | 3 | locataire archivé | `LEASE_TENANT_ARCHIVED` |
    | 4 | régime non servi | `LEASE_CHARGES_REGIME_NOT_AVAILABLE` |
    | 5 | année TVA non réglée sous une inscription | `LEASE_VAT_YEAR_NOT_SET` `{ year }` |
    | 6 | **facture de plusieurs mois, bail avec code TVA** | `LEASE_VAT_MULTI_MONTH_UNSUPPORTED` `{ vatCodeId, months }` |
    | 7 | code introuvable | `VAT_CODE_NOT_FOUND` |
    | 8 | `premier_refus_de_fond` | son code `{ vatCodeId, … }` |
    | 9 | catégorie sans taux à la date | `VAT_RATE_MISSING_AT_DATE` |
    | 10 | `pre_passe_par_positions`, `preparer_brouillon`, taux valides à la date | leur code |
    | 11 | écriture (AC-6), qui rejuge 1 et 2 sous verrou | mêmes codes |

    **Rang 6, l'endroit à changer** quand le contributeur aura répondu : une seule fonction pure,
    `facture_de_plusieurs_mois_admise(code, nombre_de_mois)`, un seul appel, une seule phrase au manuel. « Plusieurs
    mois » se compte sur la période réelle : un trimestre réduit à un mois par la fin du bail passe. Les rangs 7 à 10 se
    jugent à la date de la facture ; si la réponse demande un taux par mois, ces rangs se rejouent par ligne et la date de
    chaque ligne se tire d'AC-5.
11. **AC-11 — Erreur → `(code, details)`.** Un helper partagé, extrait de `blocker_de` et réemployé par
    `fx_revaluation.rs` : toute erreur 4xx propre au bail donne son code et ses détails par la réponse HTTP existante,
    sans seconde table des codes. `ConnectionUnavailable` et les autres 5xx restent **globaux** ; une erreur de base
    propre à un bail (`Sqlx`, `Invariant`) devient `DATABASE_ERROR` par un constructeur commun extrait de
    `database_error_failed_proposal` (texte neutre, `#[track_caller]`, identifiant au journal). Le fichier des routes du
    lot s'ajoute à `FICHIERS` de la garde. Aucun `unreachable!()`.
12. **AC-12 — Le brouillon.** Contact du bail ; date et échéance = premier jour de la période ; conditions de paiement
    vides ; sans projet ; `VatRounding::POUR_UNE_PIECE_NEUVE` ; autoliquidation `None`. Chaque ligne : quantité 1, loyer
    du mois, `net`, compte du loyer, code du bail ou aucun ; désignation « Loyer du 01.02.2027 au 28.02.2027 — <objet> »,
    **le mois de la ligne**, dans la langue du document, sans U+2068 ni U+2069.
13. **AC-13 — `accepted[]`** : `{ leaseId, invoiceId, periodStart, periodEnd, totalNet, standingOrder, warnings }`.
    `warnings` reprend ceux de la préparation et ajoute `LEASE_TENANT_ADDRESS_INCOMPLETE` `{ contactId }`, jugé par
    `adresse_complete` (rendue `pub(crate)`), non recopiée. **L'adresse complétée ensuite dans le carnet d'adresses
    s'imprime sur la facture**, sans relancer le lot, **tant que son PDF n'a pas été émis** : un PDF émis est figé, mais
    une adresse incomplète empêche justement de l'émettre. Il ajoute aussi `LEASE_OTHER_INVOICE_IN_PERIOD`
    `{ invoiceIds }` (Q6), sur ces seules **égalités**, sans texte ni montant comparés : facture de la même société, sans
    bail (`lease_id` nul), brouillon ou validée, au **même contact** que le bail, dont la **date tombe dans la
    période**, et dont une ligne chiffrée porte le **compte du loyer** du bail. Le brouillon est préparé quand même. Une
    lecture groupée pour tout le lot. Non vus : une facture datée hors de la période, et un brouillon dont la ligne n'a
    pas de compte.

### État du mois, validation en lot

14. **AC-14 — `GET /api/v1/leases/invoices?month=`** (tout rôle, clé de lecture comprise ; mêmes bornes) :
    `LeaseInvoicesMonth { month, vatYearNotSet, leases: [{ leaseId, unitLabel, buildingName, contact, due, periodStart,
    periodEnd, nextPeriodStart, standingOrder, invoice, vatCodeIssue }] }`. `invoice` est la facture de loyer dont la
    période **couvre** le mois, `{ id, status, invoiceNumber, periodStart, periodEnd }` ou `null` : un trimestre jamais
    facturé se voit donc aussi les deux mois suivants. `vatCodeIssue` : `lease_vat_code_issue` à la date de la période,
    sans règle recopiée, seulement si rien n'est facturé. Pas de simulation : le locataire archivé, un taux manquant,
    l'adresse incomplète et le refus du rang 6 ne se voient qu'au compte rendu.
15. **AC-15 — `POST /api/v1/leases/invoices/validate`**, corps `{ "invoiceIds": [...] }`, 1 à 500, doublons fusionnés,
    sinon `400`. Comptable et Administrateur, clé d'API d'écriture comprise, comme `validate_invoice_handler` ; clé de
    lecture : `403`. Traitement par identifiant croissant, qui est l'ordre des numéros. Réponse `200`
    `{ accepted: [{ invoiceId, invoiceNumber, warnings }], failed: [{ invoiceId, errorCode, details }] }`. Introuvable →
    `INVOICE_NOT_FOUND` ; sans bail → `LEASE_INVOICE_NOT_FROM_LEASE` ; sinon **le même chemin** que
    `validate_invoice_handler`, factorisé : capacité du PDF, `validate_invoice`, `retry_on_deadlock`. Ses refus
    (`VAT_CODE_REQUIRED`, exercice absent…) vont dans `failed[]` avec leur code, ses avertissements dans `warnings`.

### Garder la cohérence ensuite

16. **AC-16 — Modifier un brouillon né du lot.** Dans `update_avec_avertissements`, sous le verrou de la facture liée :
    seuls changent `description` et `unit_price` de chaque ligne. Tout autre écart → `409 LEASE_INVOICE_FIELD_LOCKED`,
    `details { field, line }` : locataire, date, échéance, conditions, projet, autoliquidation, nombre de lignes,
    quantité, type, compte, code, type de prix. Le taux d'une ligne codée n'est pas jugé : il **suit le code**, le serveur
    le recalcule à chaque enregistrement ; celui d'une ligne sans code ne change pas. Seule exception : une ligne **sans
    code** peut en recevoir un, que le serveur propose ou que l'utilisateur choisit (Q3) — sans quoi `VAT_CODE_REQUIRED`
    n'aurait d'issue qu'en effaçant le brouillon. Les natures se **réappliquent par position** à la réinsertion des
    lignes. Le contrôle est au dépôt : il vaut pour toute porte d'entrée.
17. **AC-17 — Périodicité, objet d'un bail archivé, montants.**
    - *Périodicité*, dans `leases::update`, sous le verrou de la fiche, après lecture verrouillante de ses factures
      `rent` : `billingMonths` ou `billingAnchorMonth` ne change que si le bail n'a aucune facture de loyer, ou si le
      lendemain de la dernière période facturée, **quel que soit le statut** de la facture, commence une période de la
      **nouvelle** grille ; sinon `409 LEASE_PERIODICITY_NOT_AT_BOUNDARY`, `details { invoicedThrough }`.
    - *Bail archivé et facturé* (**selon la réponse à Q5 de la 80-4b**) : au contrôle de chevauchement de la 80-4b, un
      bail archivé compte encore s'il a au moins une facture `rent` **validée**, lue sous verrou ; un avoir le libère,
      puisque la facture devient annulée. Le refus reste `LEASE_UNIT_OVERLAP`, avec `archived: true` dans ses `details`.
    - *Montants* (Q4) : **rien n'est figé**. Changer, ajouter ou retirer une ligne reste admis par les règles de la
      80-4b ; aucune facture n'en change, puisque ses montants y sont copiés. L'audit `lease.updated` porte l'avant et
      l'après.
    - La date de fin se pose toujours, même avant la dernière période facturée ; rien ne se corrige seul.
18. **AC-18 — Effacer, dévalider.** Effacer un brouillon (Administrateur) libère sa période ; dévalider ou annuler par un
    avoir ne la libère pas.

### PDF, réponses, textes

19. **AC-19 — Message de la QR** d'une facture `rent` : `Facture F-2027-0001, loyer du 01.02.2027 au 28.02.2027` — la
    période **entière**, dans la langue du document, ASCII seulement. Au-delà de 140 caractères, la période tombe, puis le
    préfixe se raccourcit ; **le numéro ne se coupe jamais**. Un rappel et une facture ordinaire sont inchangés. Une
    facture `statement` garde le message ordinaire.
20. **AC-20 — Réponses des factures** : le détail porte `leaseId`, `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`, et
    `leaseNature` par ligne (`null` ailleurs). La liste des factures ne change pas. `docs/api-external.md` : trois routes,
    codes, `details`, champs, CSV, reprise par relance.
21. **AC-21 — Textes** : deux clés lues par le serveur (`lease-invoice-line-rent`, `lease-qr-period-rent`) et les messages
    des refus **globaux** neufs (mois, champ verrouillé, périodicité), quatre locales, et
    `textes_coherents.rs`. Les codes de `failed[]` et de `warnings` n'ont pas de message ici : ils vont à la 80-5b, qui
    les affiche. Aucune chaîne en dur.
22. **AC-22 — Manuel** : tâche T11 ; chaque phrase déjà écrite sur le lot est vraie à la livraison, preuve citée au Dev
    Agent Record. Exception déclarée : « le compte rendu demande de régler l'année » (R1955) n'est vraie qu'avec l'écran
    de la 80-5b.

## Ce que la story donne à l'Epic 116

| Besoin | Appui posé ici |
|---|---|
| 116-1 : règlement daté jusqu'à un mois avant la facture | `invoices.lease_kind`, dans la **même table** que `date` et `paid_at` : le `CHECK` neuf peut le lire ; champ présent dans l'entité `Invoice`, que lisent règlement et rapprochement |
| 116-2 : paiement partiel, jamais la perte par défaut | même champ, à porter dans les candidats du rapprochement (à faire par la 116-2) |
| les deux | `lease_kind = 'rent'` vaut pour **toute** facture de loyer, quel que soit le nombre de mois ; une facture de décompte (`statement`) n'en profite pas |

La 80-5a **ne touche ni** `chk_invoices_paid_at_after_date`, **ni** le rapprochement. Un loyer reçu avant le jour de la
facture suit donc encore la règle ordinaire à la fin de cette story.

## Tests et mutations

Tests rouges d'abord. Noms proposés :

- `kesh-core` : `trimestre_civil_entree_en_fevrier_commence_en_fevrier`, `periode_bornee_au_mois_de_la_sortie`,
  `bail_fini_la_veille_du_1er_hors_du_mois`, `bail_fini_le_1er_encore_facture`,
  `trois_lignes_loyer_change_au_deuxieme_mois`, `loyer_du_jour_de_l_entree`, `plusieurs_mois_avec_code_refuse`,
  `trimestre_reduit_a_un_mois_admis`.
- `kesh-db`, `tests/lease_invoices_repository.rs` : `deux_creations_successives_de_la_meme_periode` (déterministe, sans
  lecture préalable), `periode_qui_en_chevauche_une_autre_refusee` (février facturé, puis le trimestre de janvier à mars
  : jamais le premier mois, sinon c'est « déjà facturée » qui répond ; le bail passe au trimestre en SQL direct),
  `la_base_refuse_deux_loyers_au_meme_debut` (SQL direct : c'est la contrainte seule),
  `la_base_admet_un_loyer_et_un_decompte_au_meme_debut`, `quatre_colonnes_ou_aucune`, `nature_sur_un_commentaire_refusee`,
  `bail_d_une_autre_societe_refuse`, `fiche_changee_depuis_le_calcul_refusee`, `periode_annulee_reste_facturee` (exige
  `details.status = "cancelled"` et `invoiceId`),
  `brouillon_efface_libere_la_periode`, `natures_gardees_apres_modification`,
  `periodicite_changee_hors_limite_refusee`, `periodicite_changee_a_la_limite_acceptee`,
  `montant_change_ne_touche_pas_la_facture`, `bail_archive_et_facture_bloque_son_objet`,
  `bail_archive_libere_par_l_avoir`.
- **Concurrence**, `kesh-db`, déterministe : `deux_preparations_simultanees` (une première transaction tient le bail et a
  inséré ; la seconde attend, puis rend le refus typé) ; `changement_de_periodicite_pendant_une_preparation` (une
  transaction a changé la fiche, `version` comprise, sans valider ; `create_for_lease`, lancé avec l'ancienne `version`,
  doit **attendre**, puis rendre `OPTIMISTIC_LOCK_CONFLICT`). Et une fumée par l'API : deux `prepare` en parallèle, une
  facture par bail.
- `kesh-api`, `tests/lease_invoices_e2e.rs` : chaque rang d'AC-10, dont `option_en_tdfn_refusee`,
  `annee_non_reglee_sans_code_refusee`, `trimestre_avec_code_refuse` ; `bail_archive_absent_du_lot` ; `notDue` d'un
  trimestre ; mois hors bornes ; relance ; désignation relue en base dans les quatre langues, sans marque d'isolation ;
  `adresse_corrigee_apres_la_preparation` (facture validée ; le PDF, refusé d'abord, porte ensuite la nouvelle adresse)
  ; `locataire_archive_refuse` ; `mois_apres_le_suivant_refuse` ; `facture_a_la_main_dans_la_periode_avertit` et ses
  trois négatifs (autre compte, autre contact, date hors de la période) ; chaque champ verrouillé d'AC-16, dont
  `date_d_un_brouillon_lie_verrouillee` ;
  `code_pose_sur_une_ligne_sans_code` ; `validation_melant_succes_et_refus`, `facture_ordinaire_refusee_au_lot`, facture
  d'une autre société ; état du mois ; droits et clés ; **isolation par société** des trois routes, dont
  `prepare_ne_voit_pas_l_autre_societe` ; audit.
- `invoice_pdf_service.rs`, unitaires : la plus longue des quatre langues avec un numéro de 64 caractères ;
  `qr_la_periode_tombe_avant_le_numero` (entrée artificielle) ; le rappel inchangé.
- Sauvegarde et export (AC-3).

Mutations (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Partie | Mutation | Test qui rougit |
|---|---|---|---|
| M1 | a | `uq_invoices_lease_rent` retirée (squash régénéré) | `la_base_refuse_deux_loyers_au_meme_debut` |
| M2 | a | contrôle de chevauchement retiré d'AC-6 | `periode_qui_en_chevauche_une_autre_refusee` |
| M3 | a | `FOR UPDATE` du bail retiré | `changement_de_periodicite_pendant_une_preparation` (et lui seul : l'autre test attend déjà sur la facture insérée) |
| M4 | a | contrôle de `version` d'AC-6 retiré | `fiche_changee_depuis_le_calcul_refusee` |
| M5 | a | clé engendrée posée quel que soit le genre | `la_base_admet_un_loyer_et_un_decompte_au_meme_debut` |
| M6 | a | contrôle « même début » d'AC-6 limité aux brouillons (la contrainte refuse encore, mais avec `details: null`) | `periode_annulee_reste_facturee` |
| M7 | a | rang 3 retiré | `locataire_archive_refuse` |
| M8 | a | borne « mois suivant » retirée | `mois_apres_le_suivant_refuse` |
| M9 | a | `premier_refus_de_fond` retiré | `option_en_tdfn_refusee` |
| M10 | a | rang 5 retiré | `annee_non_reglee_sans_code_refusee` |
| M11 | a | rang 6 retiré | `trimestre_avec_code_refuse` |
| M12 | a | loyer du premier mois appliqué à toutes les lignes | `trois_lignes_loyer_change_au_deuxieme_mois` |
| M13 | a | filtre de société retiré de la lecture des baux | `prepare_ne_voit_pas_l_autre_societe` |
| M14 | a | bail archivé non filtré | `bail_archive_absent_du_lot` |
| M15 | a | natures non réappliquées à la modification | `natures_gardees_apres_modification` |
| M16 | a | verrou des champs retiré | `date_d_un_brouillon_lie_verrouillee` |
| M17 | a | égalité du compte retirée de `LEASE_OTHER_INVOICE_IN_PERIOD` | négatif « autre compte » de `facture_a_la_main_dans_la_periode_avertit` |
| M18 | b | contrôle de la limite de période retiré | `periodicite_changee_hors_limite_refusee` |
| M19 | b | exception du bail archivé et facturé retirée | `bail_archive_et_facture_bloque_son_objet` |
| M20 | b | `LEASE_INVOICE_NOT_FROM_LEASE` retiré | `facture_ordinaire_refusee_au_lot` |
| M21 | b | refus d'une facture rendu global à la validation | `validation_melant_succes_et_refus` |
| M22 | b | numéro coupé avant la période | `qr_la_periode_tombe_avant_le_numero` |

## Tâches

- [ ] **T0 — Départ** : relire les 80-4a et 80-4b livrées ; réponse du contributeur (Q5) ; migrations des branches
  ouvertes, horodatage ; base `kesh_80_5a` jetable ; jouer le DDL, le SQL de retour (celui-ci, puis celui des baux),
  comparer le schéma. Le SQL de l'en-tête est celui qui a tourné.

*Partie (a) — migration, préparation, brouillon*

- [ ] **T1 — (a) Tests rouges** ; commit.
- [ ] **T2 — (a) Migration, entités, suites** (AC-1 à AC-3, AC-8) ; commit.
- [ ] **T3 — (a) Règles pures** (AC-4, AC-5, fonction du rang 6) ; commit.
- [ ] **T4 — (a) Dépôt** (AC-6, AC-7, AC-16, AC-18) ; commit.
- [ ] **T5 — (a) Préparer** (AC-9 à AC-13) ; registre des routes (`LIB_ROUTES`, une route mutante) ; commit.
- [ ] **T6 — (a) Réponses, textes, guide de l'API** (AC-20, AC-21, pour ce qui précède) ; commit.

*Partie (b) — état du mois, validation en lot, gardes de la fiche, QR-facture*

- [ ] **T7 — (b) Tests rouges** ; commit.
- [ ] **T8 — (b) Gardes de la fiche** (AC-17) ; commit.
- [ ] **T9 — (b) État et validation en lot** (AC-14, AC-15) ; registre des routes (une route mutante) ; commit.
- [ ] **T10 — (b) QR-facture, textes, guide de l'API** (AC-19 et le reste d'AC-20, AC-21) ; commit.

*À la fin de chaque partie si la story est coupée, une seule fois sinon*

- [ ] **T11 — (a) puis (b) — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté) : sous-section
  « Préparer les factures du mois », dont la 80-5b écrira les étapes d'écran. **Chaque règle une fois**, renvoi
  ailleurs ; les règles marquées **(b)** suivent la seconde partie :
  - mois admis ; baux pris (en vigueur ce mois-là, même terminés depuis ; jamais archivés) ; un bail terminé ne s'archive
    qu'une fois ses factures préparées (écrite **ici seulement**) ; un lot relancé pour un mois passé emploie la
    périodicité actuelle de la fiche ;
  - un bail trimestriel, semestriel ou annuel n'est facturé que le mois où sa période commence, et le compte rendu le dit
    les autres mois ; une ligne par mois ; première période écourtée à l'entrée, dernière à la sortie ;
  - date et échéance au premier jour ; conditions de paiement vides ; loyer pris (complète R531) ; mois d'entrée et de
    sortie entiers (renvoi à R583) ;
  - déjà facturé : rien ne se refait, ce n'est pas une erreur ; un loyer facturé à la main n'empêche pas le
    brouillon : le compte rendu avertit quand il le reconnaît, et à quoi (AC-13) ; une facture refaite à la main n'est pas
    une facture de loyer pour Kesh (ni période dans la QR, ni validation en lot) ;
  - période annulée par un avoir : reste facturée, à refaire à la main ; brouillon effacé par un administrateur : période
    libérée ; facture dévalidée : non ;
  - ce qui se modifie sur le brouillon, et ce qui ne se modifie pas ; il ne suit pas la fiche (renvoi à R1957) ;
  - une ligne de loyer changée ou ajoutée ne modifie aucune facture, le complément se facture à la main (complète
    R529) ; fin de bail posée ou repoussée après la facture d'une période : à corriger à la main ;
  - mois offert, sous R532 : un total nul ne se valide pas, le brouillon le reste et revient en refus ;
  - une facture de plusieurs mois à cheval sur deux exercices est comptabilisée en entier à sa date ; un résultat exact
    demande une écriture de fin d'année à la main ;
  - **(b)** changement de périodicité à une limite de période seulement ; bail archivé déjà facturé (Q5 de la 80-4b),
    et brouillon laissé par un bail archivé : le faire effacer avant de préparer le bail neuf ;
  - refus et avertissements du compte rendu, au tableau `keshrefus`, dont la **facture de plusieurs mois d'un bail avec
    code TVA** (phrase du repli) et l'adresse incomplète, dont la correction s'imprime tant que le PDF n'est pas émis ;
  - **(b)** validation en lot : factures de loyer seulement, 500 au plus, numéros par ordre de préparation, chacune
    acceptée ou refusée seule ; exercice à créer avant le lot de son premier mois ;
  - période sur la ligne ; droits : préparer et valider, Comptable et Administrateur ; lire l'état, tout rôle ;
  - **(b)** ce que l'état du mois n'annonce pas ; période dans la QR, non dans le rappel.

  *Phrases à reprendre* : R531 ; R532 et R583 (vraies : le montant se modifie) ; R554 ; R1946 (« sa facture du
  mois ») ; **R1964**, dernière phrase remplacée par « Le lot applique cette seconde règle : il ne prépare pas la facture
  d'un tel bail. La validation d'une facture, même préparée par le lot, ne la connaît pas encore. », à recontrôler si
  l'Epic 86 raccorde cette règle à la validation.

  Administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.30.0 » (« une migration » → le compte réel ; colonnes ;
  routes, champs, CSV) ; `sauvegarde-et-restauration.tex`, § « Compatibilité » (colonnes neuves) ; `securite.tex` (compte
  du registre).
- [ ] **T12 — Mutations** M1 à M22, chacune à sa partie, et recette du PDF (facture d'un mois, d'un trimestre, facture
  ordinaire ; captures sur données inventées, hors du dépôt) ; commit.
- [ ] **T13 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), contrôles du frontend, E2E
  complet au dernier commit de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Deux gardes du doublon, et pourquoi** : le contrôle sous verrou du bail voit les périodes de longueur différente ; la
  contrainte unique tient même si un futur chemin oublie le verrou. Chacune a son test propre.
- **Ordre des verrous** : bail, factures du bail, puis, à l'`INSERT`, partagés par les clés étrangères, la société, le
  contact et le **compte du loyer**. `leases::update` prend société, compte, objet, fiche, factures. Le compte vient donc
  après le bail d'un côté, avant de l'autre : une garde du plan comptable qui tient le compte et lit `leases` peut
  s'interbloquer avec le lot ; `retry_on_deadlock` le rejoue. `validate_invoice` ne prend pas le bail.
- **Lectures groupées** avant les transactions : baux du mois avec leurs lignes, codes, statut TVA, factures
  liées dont la période touche celles à préparer, factures sans bail des mêmes contacts (AC-13).
- **Cas rares, écrits et non codés** : une fin de bail repoussée après une dernière période écourtée laisse des mois que
  le lot ne reprend pas ; l'état du mois les montre sans facture, on les facture à la main. Un complément
  de loyer au milieu d'un trimestre validé se facture à la main. Un bail archivé qui garde un brouillon ne bloque pas son
  objet : le brouillon, validé plus tard, ferait double emploi avec le bail neuf — le manuel dit de le faire effacer.
- **Angles morts assumés** : une panne au milieu du lot rend une erreur globale après des brouillons créés, la relance
  complète sans doublon ; pas de plafond du nombre de baux ; une date dans le message de la QR peut contenir un numéro de
  facture court (`reference_score`, fausse **proposition**, jamais une écriture) ; pour un bail sans code,
  `preparer_brouillon` pose le code par défaut du compte même sans taux à la date, comme pour toute facture.
- **Périmètre exclu** : écran et PDF du lot (80-5b) ; règlement et rapprochement (Epic 116) ; prorata, forfait, acompte,
  changement de locataire (Epic 117) ; facture de décompte, dont seul le genre est posé ; envoi par e-mail.
- **Recoupements** : `invoice_pdf_service.rs` avec la story de #2218 ; avec les Epics 86 et 87, cette story **modifie**
  `insert_lines`, `create_avec_avertissements`, `update_avec_avertissements` et factorise `validate_invoice_handler` : à
  annoncer au contributeur par le message de synchronisation, avant le développement ; compteurs, squash et empreintes à
  l'intégration.

### Écarts entre l'epic et le code

1. Le repli de l'epic (« seulement pour un bail **sans code** ») écarte aussi un loyer **exclu** codé sans taux, cas
   ordinaire d'un bailleur inscrit qui loue des logements. Or un bail sans code reçoit, lui, le code par défaut du
   compte, qui est justement un code sans taux. D'où la seconde partie de Q5.
2. `update_avec_avertissements` réinsère les lignes : la nature serait perdue sans AC-16, ce que l'epic ne dit pas.
3. Le verrou de D11 rend fausse une phrase de la fiche 80-2a (« un brouillon dont on change la date garde sa
   période ») : la date ne se change plus.

## Questions au Project Lead

*La fiche suit la recommandation en attendant la réponse.*

- **Q1 — Couper la story ?** *Recommandation* : oui, maintenant. Elle porte plus que la 80-2a, qui avait recyclé, et
  deux des quatre MEDIUM de sa première passe viennent de l'ancienne boucle. Les tâches sont rangées pour que la coupe
  soit mécanique :
  - **80-5a** : AC-1 à AC-13, AC-16, AC-18, et leur part d'AC-20 à AC-22 — migration, préparation, verrou du brouillon.
    L'Epic 116 n'attend que cela ;
  - **80-5a-bis** : AC-14, AC-15, AC-17, AC-19, et leur part d'AC-20 à AC-22 — état du mois, validation en lot, gardes de
    la fiche, QR-facture. La 80-5b attend celle-ci.

  L'epic passe à onze stories. *Variante* : la garder entière, et couper au premier recyclage.
- **Q2 — Première période d'un bail trimestriel qui commence en cours de trimestre.** *Recommandation* : une facture
  écourtée, du mois d'entrée à la fin du trimestre ; de même à la sortie. *Variante* : compter les périodes depuis le mois
  d'entrée, sans mois d'ancrage à respecter.
- **Q3 — Poser un code TVA sur une ligne qui n'en a pas ?** La décision dit « montant et désignation seulement ».
  *Recommandation* : l'admettre pour une ligne sans code, sinon un brouillon refusé pour ce motif ne se répare qu'en le
  faisant effacer par un administrateur. *Variante* : s'en tenir au texte strict.
- **Q4 — Figer les lignes de loyer déjà facturées ?** Le modèle (§ 5.4) le propose, et l'epic dit que le loyer change
  « par une ligne datée, jamais en récrivant le passé ». *Recommandation* : **ne rien figer**. Les montants sont copiés
  sur la facture à la préparation, et les gardes de période empêchent une seconde facture, même si la date d'entrée ou
  l'historique change : les livres n'en dépendent pas. L'audit garde l'avant et l'après, et le manuel conseille la ligne
  datée. *Réserve* : le futur décompte des charges lira le **régime** daté ; s'il faut alors figer un régime passé, c'est
  sa story qui le fera. *Variante* : refuser la modification et le retrait d'une ligne dont la date est couverte par une
  facture de loyer validée **ou annulée** ; l'ajout d'une ligne reste libre, un brouillon ne fige rien.
- **Q5 — Facture de plusieurs mois et TVA** (posée au contributeur). Repli écrit : bail **sans code** seulement.
  *Recommandation à lui soumettre* : admettre aussi un **code sans taux** (loyer exclu), où aucun changement de taux ne
  peut survenir ; ne garder le refus que pour un code imposable.
- **Q6 — Un mois déjà facturé à la main.** Au premier lot, un loyer déjà facturé par une facture ordinaire donne un
  brouillon de plus. *Recommandation* : un **avertissement** au compte rendu, jamais un refus, fondé sur des égalités
  seulement (AC-13 : même contact, compte du loyer sur une ligne, date dans la période). *Variante* : rien au compte
  rendu, une phrase au manuel.

## Notes de version

- **Factures de loyer** : pour un mois donné, Kesh prépare le brouillon de la facture de chaque bail dont une période
  commence — mois, trimestre, semestre ou année —, avec une ligne par mois, puis les valide en lot. Chaque facture refusée
  l'est seule, avec sa raison. La période figure sur les lignes et dans le message de la QR-facture.
- **Limite** : une facture de plusieurs mois n'est pas préparée pour un bail qui porte un code TVA.
- **Guide de l'API** : trois routes sous `/api/v1/leases/invoices` ; les factures portent `leaseId`, `leaseKind`,
  `leasePeriodStart`, `leasePeriodEnd` (ajout, sans rupture).
- **Migration** (non breaking) : colonnes ajoutées aux factures et à leurs lignes. Sauvegarde complète d'avant la mise à
  jour obligatoire (base, `.keshbackup`, dossier des documents), en tête des notes.

## Change Log

- 2026-12-26 — Fiche rédigée, sur `9ac3502c0`, en remplacement de la 80-2a. Quatre modules, 22 critères, 11 tâches
  (T0 à T10), 17 mutations, 5 questions. Validation à lancer.

- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  CRITICAL 0, HIGH 0, MEDIUM 4, LOW 15. Prémisses relues au code et au modèle, aucune réfutée. **MEDIUM** : M1 et M2, le
  gel des lignes est retiré de la fiche et devient la recommandation « ne rien figer » de Q4 ; M3, chaque mutation nomme
  un test qui rougit, `details: null` quand la contrainte refuse ; M4, la migration des baux ne se récrit pas une
  troisième fois. **LOW** : L1 → Q6 et avertissement d'AC-13 ; L2 PDF émis ; L3 une seule fonction du début de période ;
  L4 mutations ajoutées ; L5 à l'epic, pour la 80-5b ; L6 taux qui suit le code ; L7, L11, L12, L14 au manuel ; L8
  droits ; L9 verrous et interblocage épuisé ; L10 comparaison binaire ; L13 sources des décisions ; L15 annonce au
  contributeur. **Contenu ajouté** : l'exception du bail archivé et facturé (AC-17), selon la réponse à Q5 de la 80-4b.
  Q1 récrite avec la coupe conseillée, non appliquée. Après la passe : 22 critères, 14 tâches (T0 à T13), 22 mutations,
  6 questions.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
