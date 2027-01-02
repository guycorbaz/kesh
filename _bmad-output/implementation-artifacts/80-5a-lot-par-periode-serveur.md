# Story 80-5a : le lot par période, serveur

Status: done (close le 2026-12-27)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `9ac3502c0`. Elle
**remplace la fiche 80-2a**, dont elle garde les décisions Q1 à Q11 (Q1 et Q9 à Q11, encore ouvertes dans cette fiche,
sont tranchées au fichier d'epic du 2026-12-26, § « Décisions en vigueur » ; Q11 a changé d'objet, puisque le locataire
d'un bail ne se change plus) et les remèdes de ses deux passes de validation, mais
pas la boucle : fiche neuve, boucle neuve. Sources : le fichier d'epic (§ 80-5a, § « La période dans la QR-facture »), le
modèle de données (`modele-baux-charges.md`, § 4.1, § 5.1, § 5.2, § 5.4), le code relu à cette tête. Elle suppose les
80-4a et 80-4b fusionnées.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au
tag). Branche : `story/80-5a-lot-par-periode-serveur`, partie de `epic/80-baux-loyers` après la 80-4b. **Une migration
neuve**, `<horodatage>_invoice_lease_link.sql`, non breaking. Dépend de : 80-4b, et de la réponse du contributeur de la
TVA sur la facture de plusieurs mois (un repli est écrit : AC-10). Bloque : 80-5a-bis, 116-1, 116-2.

**Première moitié d'une coupe** (décision du Project Lead du 2026-12-26) : la seconde est la **80-5a-bis** (état du mois,
validation en lot, changement de périodicité, QR-facture). **La 80-5a ne se publie pas sans la 80-5a-bis** : elle se
développe, se teste et se fusionne seule dans la branche d'epic, et l'Epic 116 peut en partir, mais aucune release ne
l'embarque sans l'autre.

## Ce qui est déjà décidé

Les renvois « 80-2a, Q… » désignent les questions de l'ancienne fiche ; « Q… » seul, celles de cette fiche.

- **D1 — Une facture de loyer par bail et par période**, en **brouillon** : rien n'entre dans les livres sans la
  validation. Un bail n'est facturé que le mois où sa période commence.
- **D2 — Mois admis** (80-2a, Q1) : tout mois passé, le mois courant, au plus le suivant, au jour de Zurich.
- **D3 — Une ligne par mois** ; date et échéance au premier jour de la période ; conditions de paiement vides (80-2a, Q4).
- **D4 — Baux pris** (80-2a, Q11) : ceux en vigueur ce mois-là d'après leurs dates, même terminés depuis ; un bail archivé
  n'est jamais pris. Loyer du mois d'entrée : celui du jour de l'entrée (80-2a, Q3).
- **D5 — Mois d'entrée et de sortie facturés entiers** (80-2a, Q7) ; le prorata vient avec l'Epic 117.
- **D6 — Le code TVA du bail se juge à la date du loyer, à la préparation**, par les fonctions existantes. Code refusé :
  aucun brouillon. Année TVA non réglée sous une inscription : aucun brouillon, quel que soit le code
  (80-2a, Q8, `LEASE_VAT_YEAR_NOT_SET`). Loyer hors taxe, type de prix `net`.
- **D7 — Compte rendu bail par bail** : `{ accepted, failed }`, statut 200. Une période déjà facturée revient à chaque
  relance, sous son code (80-2a, Q10). `VAT_DOCUMENT_NOT_CODED` est un avertissement, `VAT_CODE_REQUIRED` un refus de la
  seule facture (80-2a, Q5).
- **D8 — Adresse du locataire incomplète** (80-2a, Q9) : brouillon préparé, avec un avertissement ; **une fois l'adresse
  corrigée, la facture porte la bonne adresse** (exigence du Project Lead : critère et test).
- **D9 — Une période annulée par un avoir reste facturée** ; on la refait à la main.
- **D10 — Validation en lot et état du mois** (80-2a, Q6 et Q2) : à la 80-5a-bis.
- **D11 — Sur un brouillon né du lot, le montant et la désignation se modifient ; aucune ligne ne s'ajoute ni ne se
  retire** (Project Lead, 2026-12-26).
- **D12 — Rien n'est figé dans les montants datés** (Project Lead, 2026-12-26) : une ligne de loyer se change, s'ajoute ou
  se retire même après facturation ; l'audit garde l'avant et l'après. À revoir avec l'epic du décompte, qui lira le
  régime daté.
- **D13 — Un bail archivé compte encore au chevauchement dès qu'il a une facture de loyer non annulée**, brouillon
  compris (Project Lead, 2026-12-26 ; remplace « une facture validée », décidé plus tôt le même jour).
- **D14 — Première et dernière périodes écourtées** : un bail trimestriel entré en cours de trimestre reçoit une facture
  du mois d'entrée à la fin du trimestre ; de même à la sortie (Project Lead, 2026-12-26).
- **D15 — Un code TVA manquant peut s'ajouter** sur une ligne d'un brouillon du lot (Project Lead, 2026-12-26).
- **D16 — Un loyer déjà facturé à la main donne un avertissement, jamais un refus** (Project Lead, 2026-12-26).
- **D17 — La désignation d'une ligne nomme l'immeuble, puis l'objet** (« immeuble, objet »), après la période (Project
  Lead, 2026-12-26 ; AC-12 le disait déjà).

## Story

En tant que bailleur,
je veux préparer d'un geste, pour un mois donné, la facture de loyer de chaque bail dont une période commence,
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
test. La story garde la
migration, une route, l'exception du bail archivé et le verrou des brouillons ; le reste est à la 80-5a-bis.

## Critères d'acceptation

Les noms de codes, de routes et de fonctions sont des propositions ; un nom changé se change partout.

### Base

1. **AC-1 — Migration `<horodatage>_invoice_lease_link.sql`**, horodatage fixé au T0, postérieur à `20261224000002` et à
   toute migration de `main` et des branches ouvertes ; celle du lot B de la 80-6 (`…_company_manages_leases.sql`) prend un
   horodatage **postérieur** à celui-ci. Ajouts seuls :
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
2. **AC-2 — Suites** : ligne d'audit (P5), P6 (`migrations_upgrade_path.rs` : `total`, fenêtre, frontière 34 inchangée, et
   chaque site du `grep`), P7 (rien à trier), empreinte, squash, `test_schema_guard.rs` vert.
   **Le total suit l'ordre de fusion** : 114 si cette story entre avant le lot B de la 80-6 (fenêtre `total - 80`), 115
   sinon, et davantage si la branche a repris les Epics 86 et 87 ; il se recompte depuis `ls crates/kesh-db/migrations`.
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
   facture de février, du 01.02 au 31.03. D14.)*
5. **AC-5 — Lignes.** `lignes_de_la_periode` : une ligne par mois de la période, loyer en vigueur au 1er du mois, ou au
   jour de l'entrée pour le mois d'entrée ; nature `rent`. Régime `flat` ou `advance` rencontré (impossible par l'API,
   possible en base) : refus typé, jamais une panique ni une ligne de moins.

### Dépôt

6. **AC-6 — `invoices::create_for_lease(pool, acteur, new, lien, avertissements)`**, `LienDeBail { lease_id,
   lease_version, kind, period_start, period_end, natures }`. Corps commun factorisé avec `create_avec_avertissements` ;
   `NewInvoice` et `NewInvoiceLine` inchangés. Dans **une** transaction :
   1. verrou du bail (`FOR UPDATE`), scopé par société, **sans la jointure sur le contact** de `read_in_tx` : autre
      société → `Invariant` ; archivé ou `version` différente de celle qui a servi au calcul →
      `OPTIMISTIC_LOCK_CONFLICT` dans `failed[]` (la fiche a changé : on relance) ;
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
   `{ leaseId, nextPeriodStart }` (`null` s'il n'y en a plus). Un bail sans rapport avec le mois n'apparaît pas. Un bail
   dont l'objet ou l'immeuble est **archivé** se facture comme les autres (80-4b, D8) : la jointure vers ces deux tables
   ne filtre pas sur `active`. Chaque bail a sa propre transaction.
10. **AC-10 — Ordre des contrôles d'un bail** ; le premier refus va dans `failed[]`,
    `{ leaseId, errorCode, message, details }` :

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
    | 11 | écriture (AC-6), qui rejuge 1 et 2 sous verrou | mêmes codes ; `OPTIMISTIC_LOCK_CONFLICT` si la fiche a changé ou s'est archivée pendant la préparation ; `DATABASE_ERROR` |

    **Rang 6, l'endroit à changer** quand le contributeur aura répondu : une seule fonction pure,
    `facture_de_plusieurs_mois_admise(code, nombre_de_mois)`, un seul appel, une seule phrase au manuel. « Plusieurs
    mois » se compte sur la période réelle : un trimestre réduit à un mois par la fin du bail passe. Les rangs 7 à 10 se
    jugent à la date de la facture ; si la réponse demande un taux par mois, ces rangs se rejouent par ligne et la date de
    chaque ligne se tire d'AC-5.
11. **AC-11 — Erreur → `(code, message, details)`.** Un helper partagé, extrait de `blocker_de` et réemployé par
    `fx_revaluation.rs` : toute erreur 4xx **déjà connue de l'API** (TVA, verrou optimiste, régime non servi, locataire
    archivé) donne son code, son **message déjà traduit** et ses détails par sa réponse HTTP existante, sans seconde table
    des codes ; `failed[]` porte ce `message`, nul pour les quatre refus neufs qui suivent. Les quatre refus
    **neufs** du lot (`LEASE_PERIOD_ALREADY_INVOICED`, `LEASE_PERIOD_OVERLAP`, `LEASE_VAT_YEAR_NOT_SET`,
    `LEASE_VAT_MULTI_MONTH_UNSUPPORTED`) n'existent que dans `failed[]` : ils ne passent ni par `AppError` ni par
    `lease_error_response`. Une énumération typée les porte, qu'une seule fonction au `match` exhaustif traduit en
    `(code, détails)`, codes constants, sans message : l'usage du dépôt (`group_refusal_to_failed_proposal`,
    `routes/reconciliation_group.rs` ; l'écran traduit le code). `ConnectionUnavailable` et les autres 5xx restent
    **globaux** ; une erreur de base propre à un bail (`Sqlx`, `Invariant`) devient `DATABASE_ERROR` par un constructeur
    commun extrait de `database_error_failed_proposal` (texte neutre, `#[track_caller]`, identifiant au journal). Le
    fichier des routes du lot s'ajoute à `FICHIERS` de la garde. Aucun `unreachable!()`.
12. **AC-12 — Le brouillon.** Contact du bail ; date et échéance = premier jour de la période ; conditions de paiement
    vides ; sans projet ; `VatRounding::POUR_UNE_PIECE_NEUVE` ; autoliquidation `None`. Chaque ligne : quantité 1, loyer
    du mois, `net`, compte du loyer, code du bail ou aucun (le taux est alors 0 %) ; désignation « Loyer du 01.02.2027
    au 28.02.2027 — <objet> », où `<objet>` est « immeuble, objet » comme à la 80-4b (AC-15), avec **le mois de la
    ligne**, dans la langue du document, sans U+2068 ni U+2069.
13. **AC-13 — `accepted[]`** : `{ leaseId, invoiceId, periodStart, periodEnd, totalNet, standingOrder, warnings }`.
    `warnings` reprend ceux de la préparation et ajoute `LEASE_TENANT_ADDRESS_INCOMPLETE` `{ contactId }`, jugé par
    `adresse_complete` (rendue `pub(crate)`), non recopiée. **L'adresse complétée ensuite dans le carnet d'adresses
    s'imprime sur la facture**, sans relancer le lot, **tant que son PDF n'a pas été émis** : un PDF émis est figé, mais
    une adresse incomplète empêche justement de l'émettre. Il ajoute aussi `LEASE_OTHER_INVOICE_IN_PERIOD`
    `{ invoiceIds }` (D16), sur ces seules **égalités**, sans texte ni montant comparés : facture de la même société, sans
    bail (`lease_id` nul), brouillon ou validée, au **même contact** que le bail, dont la **date ou l'échéance tombe dans
    la période**, et dont une ligne chiffrée a pour **compte effectif** le compte du loyer. *Compte effectif* : celui de la
    ligne ; à défaut, le compte de produit par défaut de la société, que la validation y écrirait. C'est la règle de
    `compte_de_produit_effectif` (`sale_documents_vat.rs:52`), réemployée : appelée **une fois** sans compte de ligne, elle
    rend le défaut de la société, qui complète les lignes chiffrées sans compte. Une ligne de texte, au compte toujours nul,
    ne compte pas. Sans l'un ni l'autre, la facture n'est pas reconnue. Le brouillon est préparé quand même. Une lecture
    groupée pour tout le lot, dans **une seule fonction**, que la 80-5a-bis réemploie : elle lit par la connexion de
    l'appelant, transaction comprise, **jamais par le pool**, et reçoit pour chaque période le contact, ses deux bornes et
    le ou les comptes du loyer. *Pourquoi l'échéance* : un loyer
    se facture souvent avant son mois, et le but est qu'il ne soit pas compté deux fois. *Son prix* : une facture à la main
    datée d'un mois et payable le suivant touche les deux, sans rien bloquer ; l'orchestrateur en a informé le Project Lead.
    Non vus : une facture datée **et** payable avant la période qu'elle paie ; une facture faite à la
    main pour plusieurs mois, hors des mois de sa date et de son échéance ; une facture faite après la validation du loyer.

### Garder la cohérence ensuite

14. **AC-14 — Modifier un brouillon né du lot.** Dans `update_avec_avertissements`, sous le verrou de la facture liée :
    seuls changent `description` et `unit_price` de chaque ligne. Tout autre écart → `409 LEASE_INVOICE_FIELD_LOCKED`,
    `details { field, line }` : locataire, date, échéance, conditions, projet, autoliquidation, nombre de lignes,
    quantité, type, compte, code, type de prix. Le taux d'une ligne codée n'est pas jugé : il **suit le code**, le serveur
    le recalcule à chaque enregistrement ; celui d'une ligne sans code ne change pas. Seule exception : une ligne **sans
    code** peut en recevoir un, que le serveur propose ou que l'utilisateur choisit (D15) — sans quoi `VAT_CODE_REQUIRED`
    n'aurait d'issue qu'en effaçant le brouillon. Les natures se **réappliquent par position** à la réinsertion des
    lignes. Le contrôle est au dépôt : il vaut pour toute modification qui passe par
    `update_avec_avertissements`. Le **projet** se change encore par la réaffectation
    (`project_reassignment::reassign_invoice`), même sur un brouillon : aucun montant n'en dépend, rien n'est codé.
15. **AC-15 — Bail archivé, montants, dates.**
    - *Bail archivé* (D13) : au contrôle de chevauchement de la 80-4b (création, `PUT`, réactivation), un bail archivé
      compte encore dès qu'il a une facture `rent` **non annulée** (`status <> 'cancelled'`), brouillon compris. Ses
      factures se lisent par une lecture **verrouillante**, après les baux de l'objet : la pré-lecture de l'objet a ouvert
      l'instantané (80-4b, AC-9), et une lecture simple manquerait un brouillon validé en base pendant l'attente. Le refus
      reste `409 LEASE_UNIT_OVERLAP`, toujours pour le premier bail en conflit par date d'entrée, archivé ou non ; ses
      `details` gagnent `archived` (booléen) et `invoiceId` (du bail archivé, la facture non annulée dont la période
      commence le plus tôt ; `null` si le bail n'est pas archivé). La classe est close : un bail archivé ne reçoit plus de facture (D4), et une facture annulée ne redevient jamais valide.
    - *Montants* (D12) : **rien n'est figé**. Changer, ajouter ou retirer une ligne reste admis par les règles de la
      80-4b ; aucune facture n'en change, puisque ses montants y sont copiés. L'audit `lease.updated` porte l'avant et
      l'après.
    - *Date de fin* : elle se pose toujours, même avant la dernière période facturée ; rien ne se corrige seul.
16. **AC-16 — Effacer, dévalider.** Effacer un brouillon (Administrateur) libère sa période ; dévalider ou annuler par un
    avoir ne la libère pas.

### Réponses, textes

17. **AC-17 — Réponses des factures** : le détail porte `leaseId`, `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`, et
    `leaseNature` par ligne (`null` ailleurs). La liste des factures ne change pas. `docs/api-external.md` : la route de
    préparation, codes, `details` (dont ceux de `LEASE_UNIT_OVERLAP`), champs, CSV, reprise par relance.
18. **AC-18 — Textes** : la clé lue par le serveur `lease-invoice-line-rent` et les messages des refus **globaux** neufs
    (mois, champ verrouillé), quatre locales, et `textes_coherents.rs`. Le message de `LEASE_UNIT_OVERLAP` dit aussi le
    cas du bail archivé. Les quatre codes neufs de `failed[]` (AC-11) et ceux de `warnings` n'ont pas de message au
    serveur : leurs libellés viennent avec l'écran, à la 80-5c. Aucune chaîne en dur.
19. **AC-19 — Manuel** : tâche T7 ; chaque phrase déjà écrite sur la **préparation** du lot est vraie à la livraison,
    preuve citée au Dev Agent Record ; celles qui parlent de la validation en lot reviennent à la 80-5a-bis. Exception
    déclarée : « le compte rendu demande de régler l'année » (R1955) n'est vraie qu'avec l'écran de la 80-5c.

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
  lecture préalable), `periode_qui_en_chevauche_une_autre_refusee` (février facturé, puis le trimestre de janvier à mars :
  jamais le premier mois, sinon c'est « déjà facturée » qui répond ; le bail passe au trimestre en SQL direct),
  `la_base_refuse_deux_loyers_au_meme_debut` (SQL direct : c'est la contrainte seule),
  `la_base_admet_un_loyer_et_un_decompte_au_meme_debut`, `quatre_colonnes_ou_aucune`, `nature_sur_un_commentaire_refusee`,
  `bail_d_une_autre_societe_refuse`, `fiche_changee_depuis_le_calcul_refusee`, `periode_annulee_reste_facturee` (exige
  `details.status = "cancelled"` et `invoiceId`),
  `brouillon_efface_libere_la_periode`, `natures_gardees_apres_modification`,
  `montant_change_ne_touche_pas_la_facture`, `bail_archive_et_facture_bloque_son_objet`,
  `bail_archive_avec_brouillon_bloque_son_objet` (exige `archived` et `invoiceId`), `brouillon_efface_libere_l_objet`,
  `bail_archive_libere_par_l_avoir`. `bail_archive_et_facture_bloque_son_objet` joue les **trois** gestes : création,
  `PUT` qui déplace les dates, réactivation d'un autre bail du même objet.
- **Concurrence**, `kesh-db`, déterministe : `deux_preparations_simultanees` (une première transaction tient le bail et a
  inséré ; la seconde attend, puis rend le refus typé) ; `changement_de_periodicite_pendant_une_preparation` (une
  transaction a changé la fiche, `version` comprise, sans valider ; `create_for_lease`, lancé avec l'ancienne `version`,
  doit **attendre**, puis rendre `OPTIMISTIC_LOCK_CONFLICT`) ; `brouillon_du_bail_archive_vu_apres_l_attente` (montage
  de la 80-4b : le bail A est archivé, sans facture ; une première transaction tient l'objet `FOR UPDATE` et insère en
  SQL direct un brouillon `rent` de A, sans valider ; la création de B est lancée, on constate qu'elle attend, donc que
  sa pré-lecture est faite ; on valide la première, on exige `LEASE_UNIT_OVERLAP` avec `archived` et `invoiceId`). Et
  une fumée par l'API : deux `prepare` en parallèle, une facture par bail.
- `kesh-api`, `tests/lease_invoices_e2e.rs` : chaque rang d'AC-10, dont `option_en_tdfn_refusee`,
  `annee_non_reglee_sans_code_refusee`, `trimestre_avec_code_refuse` ; `bail_archive_absent_du_lot` ;
  `objet_archive_bail_encore_facture` (l'objet archivé seul, puis l'immeuble seul : le brouillon est préparé) ; `notDue`
  d'un trimestre ; mois hors bornes ; relance ; désignation relue en base dans les quatre langues, sans marque
  d'isolation ; `adresse_corrigee_apres_la_preparation` (facture validée ; le PDF, refusé d'abord, porte ensuite la
  nouvelle adresse) ;
  `locataire_archive_refuse` ; `mois_apres_le_suivant_refuse` ; `facture_a_la_main_dans_la_periode_avertit` (datée du
  dernier jour de la période, **sans échéance**) et ses trois négatifs (autre compte ; autre contact ; date et échéance hors
  de la période, à la veille du début puis au lendemain de la fin) ; `ligne_de_texte_sans_compte_ignoree` (une ligne
  chiffrée sur un autre compte, un commentaire, et le compte du loyer pour défaut : non reconnue) ;
  `echeance_dans_la_periode_avertit` (datée du 20 du mois précédent, payable le 1er) ;
  `brouillon_sans_compte_suit_le_defaut` (ligne sans compte : reconnue si le compte par défaut est celui du loyer ; non si
  c'est un autre, ni s'il n'y en a pas) ; chaque champ verrouillé d'AC-14, dont
  `date_d_un_brouillon_lie_verrouillee` ;
  `code_pose_sur_une_ligne_sans_code` ; droits et clés ; **isolation par société**, dont
  `prepare_ne_voit_pas_l_autre_societe` ; audit.
- Sauvegarde et export (AC-3).

Mutations (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | `uq_invoices_lease_rent` retirée (squash régénéré) | `la_base_refuse_deux_loyers_au_meme_debut` |
| M2 | contrôle de chevauchement retiré d'AC-6 | `periode_qui_en_chevauche_une_autre_refusee` |
| M3 | `FOR UPDATE` du bail retiré | `changement_de_periodicite_pendant_une_preparation` (et lui seul : l'autre test attend déjà sur la facture insérée) |
| M4 | contrôle de `version` d'AC-6 retiré | `fiche_changee_depuis_le_calcul_refusee` |
| M5 | clé engendrée posée quel que soit le genre | `la_base_admet_un_loyer_et_un_decompte_au_meme_debut` |
| M6 | contrôle « même début » d'AC-6 limité aux brouillons (la contrainte refuse encore, mais avec `details: null`) | `periode_annulee_reste_facturee` |
| M7 | rang 3 retiré | `locataire_archive_refuse` |
| M8 | borne « mois suivant » retirée | `mois_apres_le_suivant_refuse` |
| M9 | `premier_refus_de_fond` retiré | `option_en_tdfn_refusee` |
| M10 | rang 5 retiré | `annee_non_reglee_sans_code_refusee` |
| M11 | rang 6 retiré | `trimestre_avec_code_refuse` |
| M12 | loyer du premier mois appliqué à toutes les lignes | `trois_lignes_loyer_change_au_deuxieme_mois` |
| M13 | filtre de société retiré de la lecture des baux | `prepare_ne_voit_pas_l_autre_societe` (exige l'absence des trois listes) |
| M14 | bail archivé non filtré | `bail_archive_absent_du_lot` (exige l'absence des **trois** listes) |
| M15 | natures non réappliquées à la modification | `natures_gardees_apres_modification` |
| M16 | verrou des champs retiré | `date_d_un_brouillon_lie_verrouillee` |
| M17 | égalité du compte retirée de `LEASE_OTHER_INVOICE_IN_PERIOD` | négatif « autre compte » de `facture_a_la_main_dans_la_periode_avertit` |
| M18 | exception du bail archivé et facturé retirée | `bail_archive_et_facture_bloque_son_objet` |
| M19 | condition ramenée de « non annulée » à « validée » | `bail_archive_avec_brouillon_bloque_son_objet` |
| M20 | lecture des factures du bail archivé rendue simple | `brouillon_du_bail_archive_vu_apres_l_attente` |
| M21 | filtre `active` posé sur l'objet, puis sur l'immeuble, à la lecture des baux du mois | `objet_archive_bail_encore_facture` |
| M22 | compte par défaut ignoré pour une ligne sans compte | `brouillon_sans_compte_suit_le_defaut` |
| M23 | échéance ignorée, seule la date jugée | `echeance_dans_la_periode_avertit` |

## Tâches

- [x] **T0 — Départ** : relire les 80-4a et 80-4b livrées ; réponse du contributeur (Q5) ; migrations des branches
  ouvertes, horodatage, annoncé au lot B de la 80-6 ; code des Epics 86 et 87 relu s'il est dans `main` ; base `kesh_80_5a` jetable ; jouer le DDL, le SQL de retour (celui-ci, puis celui des baux),
  comparer le schéma. Le SQL de l'en-tête est celui qui a tourné.
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Migration, entités, suites** (AC-1 à AC-3, AC-8) ; commit.
- [x] **T3 — Règles pures** (AC-4, AC-5, fonction du rang 6) ; commit.
- [x] **T4 — Dépôt** (AC-6, AC-7, AC-14 à AC-16) ; commit.
- [x] **T5 — Préparer** (AC-9 à AC-13) ; registre des routes (`LIB_ROUTES`, une route mutante) ; commit.
- [x] **T6 — Réponses, textes, guide de l'API** (AC-17, AC-18) ; commit.
- [x] **T7 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté) : sous-section
  « Préparer les factures du mois », dont la 80-5c écrira les étapes d'écran. **Chaque règle une fois**, renvoi
  ailleurs ; la 80-5a-bis y ajoute les siennes :
  - mois admis ; baux pris (en vigueur ce mois-là, même terminés depuis ; jamais archivés) ; un bail terminé ne s'archive
    qu'une fois ses factures préparées (écrite **ici seulement**) ; un lot relancé pour un mois passé emploie la
    périodicité actuelle de la fiche ;
  - un bail trimestriel, semestriel ou annuel n'est facturé que le mois où sa période commence, et le compte rendu le dit
    les autres mois ; une ligne par mois ; première période écourtée à l'entrée, dernière à la sortie ;
  - date et échéance au premier jour ; conditions de paiement vides ; loyer pris (complète R531) ; mois d'entrée et de
    sortie entiers (renvoi à R583) ;
  - déjà facturé : rien ne se refait, ce n'est pas une erreur ; un loyer facturé à la main n'empêche pas le
    brouillon : le compte rendu avertit quand il le reconnaît (renvoi : la règle s'écrit à la 80-5a-bis, T5) ; une facture refaite à la main n'est pas
    une facture de loyer pour Kesh ;
  - période annulée par un avoir : reste facturée, à refaire à la main ; brouillon effacé par un administrateur : période
    libérée ; facture dévalidée : non ;
  - ce qui se modifie sur le brouillon, et ce qui ne se modifie pas ; il ne suit pas la fiche (renvoi à R1957) ;
  - une ligne de loyer changée ou ajoutée ne modifie aucune facture, le complément se facture à la main (complète
    R529) ; entrée avancée ou fin repoussée après la première facture : les mois manquants se facturent à la main ;
  - **fin posée avant la fin d'une période déjà facturée** : « Kesh ne corrige pas la facture déjà faite. Si un nouveau
    bail du même objet commence avant la fin de cette période, les mois communs sont facturés aux deux locataires :
    baissez le montant du brouillon de l'ancien bail ou, si sa facture est validée, annulez-la par un avoir et
    refaites-la à la main pour les seuls mois dus. Si l'ancien bail ne doit aucun mois de ce brouillon, faites-le
    effacer par un administrateur : un brouillon à zéro ne se valide pas. Un règlement déjà enregistré sur la facture
    s'annule avant l'avoir. » (renvoi à la FAQ, `faq-et-depannage-utilisateur.tex`) ;
  - mois offert, sous R532 : une facture au total nul ne se valide pas, elle reste en brouillon ;
  - une facture de plusieurs mois à cheval sur deux exercices est comptabilisée en entier à sa date ; un résultat exact
    demande une écriture de fin d'année à la main ;
  - un bail archivé qui a une facture de loyer non annulée, même en brouillon, occupe encore son objet. **Pour refaire une
    fiche fausse** : effacer d'abord son brouillon — seul l'**administrateur** le peut (renvoi à R474), jamais une clé
    d'API —, ou annuler sa facture validée par un avoir (un règlement s'annule d'abord, même renvoi) ; puis archiver la fiche fausse et créer la neuve. Un bail
    juste, archivé sans date de fin : le réactiver, poser la fin, l'archiver de nouveau ;
  - refus et avertissements du compte rendu, au tableau `keshrefus`, dont la **facture de plusieurs mois d'un bail avec
    code TVA** (phrase du repli, et sa suite : si l'on pose soi-même un code sur un brouillon de plusieurs mois, le taux
    est celui de la date de la facture pour toutes les lignes ; à contrôler si un taux change dans la période), la fiche
    changée pendant la préparation (on relance le lot) et l'adresse incomplète, dont la correction s'imprime tant que le
    PDF n'est pas émis ;
  - période sur la ligne ; droits : Comptable et Administrateur préparent.

  *Phrases à reprendre* : R531 ; R532 et R583 (vraies : le montant se modifie) ; R554 ; R1946 (« sa facture du
  mois ») ; **R1964**, dernière phrase remplacée par « Le lot applique cette seconde règle : il ne prépare pas la facture
  d'un tel bail. La validation d'une facture, même préparée par le lot, ne la connaît pas encore. », à recontrôler si
  l'Epic 86 raccorde cette règle à la validation.

  Administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.31.0 » (« une migration » → le compte réel ; colonnes ;
  routes, champs, CSV) ; `sauvegarde-et-restauration.tex`, § « Compatibilité » (colonnes neuves) ; `securite.tex` (compte
  du registre).
- [x] **T8 — Mutations** M1 à M23, et recette du PDF, bornée à la désignation des lignes (facture d'un mois, d'un
  trimestre ; le message de la QR est à la 80-5a-bis) ; captures sur données inventées, hors du dépôt ; commit.
- [x] **T9 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), contrôles du frontend, E2E
  complet au dernier commit de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Deux gardes du doublon, et pourquoi** : le contrôle sous verrou du bail voit les périodes de longueur différente ; la
  contrainte unique tient même si un futur chemin oublie le verrou. Chacune a son test propre.
- **Ordre des verrous** : bail, factures du bail, puis, à l'`INSERT`, partagés par les clés étrangères, la société, le
  contact et le **compte du loyer**. `leases::update` prend société, compte, objet, fiche **et contact** (`read_in_tx`
  verrouille la jointure), factures. Le compte vient donc
  après le bail d'un côté, avant de l'autre : une garde du plan comptable qui tient le compte et lit `leases` peut
  s'interbloquer avec le lot ; `retry_on_deadlock` le rejoue. `validate_invoice` ne prend pas
  le bail, mais prend la facture puis le contact (`ensure_client_in_tx`), à l'inverse de `leases::update` : même
  interblocage possible, même rejeu.
- **Lectures groupées** avant les transactions : baux du mois avec leurs lignes, codes, statut TVA, factures
  liées dont la période touche celles à préparer, factures sans bail des mêmes contacts (AC-13).
- **Cas rares, écrits et non codés** : une fin de bail repoussée après une dernière période écourtée laisse des mois que
  le lot ne reprend pas, et une entrée avancée après la première facture aussi ; l'état du mois (80-5a-bis) les montre
  sans facture, on les facture à la main. Un complément de loyer au milieu d'un trimestre validé se facture à la main.
- **Angles morts assumés** : une panne au milieu du lot rend une erreur globale après des brouillons créés, la relance
  complète sans doublon ; pas de plafond du nombre de baux ; pour un bail sans code,
  `preparer_brouillon` pose le code par défaut du compte même sans taux à la date, comme pour toute facture ; un code
  imposable posé **à la main** sur les lignes d'un brouillon de plusieurs mois (D15) contourne le rang 6, et son taux est
  celui de la date de la facture : faux seulement si un taux change dans la période, comme pour toute facture ordinaire de
  plusieurs mois ; joint à Q5 ; une facture validée ancienne peut garder une ligne chiffrée sans compte (`invoices.rs`,
  étape 2 quater) : l'AC-13 la juge sur le défaut d'aujourd'hui, un avertissement au plus.
- **Périmètre exclu** : état du mois, validation en lot, changement de périodicité, message de la QR-facture
  (80-5a-bis) ; PDF du lot (80-5b) ; écran (80-5c) ; règlement et rapprochement (Epic 116) ; prorata, forfait, acompte,
  changement de locataire (Epic 117) ; facture de décompte, dont seul le genre est posé ; envoi par e-mail.
- **Recoupements** : avec les Epics 86 et 87, cette story **modifie** `insert_lines`, `create_avec_avertissements` et
  `update_avec_avertissements` : à annoncer au contributeur par le message de synchronisation, avant le développement ;
  compteurs, squash et empreintes à l'intégration.

### Écarts entre l'epic et le code

1. Le repli de l'epic (« seulement pour un bail **sans code** ») écarte aussi un loyer **exclu** codé sans taux, cas
   ordinaire d'un bailleur inscrit qui loue des logements. Or un bail sans code reçoit, lui, le code par défaut du
   compte, qui est justement un code sans taux. D'où la seconde partie de Q5.
2. `update_avec_avertissements` réinsère les lignes : la nature serait perdue sans AC-14, ce que l'epic ne dit pas.
3. Le verrou de D11 rend fausse une phrase de la fiche 80-2a (« un brouillon dont on change la date garde sa
   période ») : la date ne se change plus.

## Questions

**Tranchées par le Project Lead le 2026-12-26** (« oui » aux recommandations) :

- **Q1 — Couper la story** : oui, 80-5a et 80-5a-bis ; l'epic passe à onze stories.
- **Q2 — Première période écourtée** : oui, à l'entrée comme à la sortie (D14).
- **Q3 — Poser un code TVA sur une ligne qui n'en a pas** : admis (D15, AC-14).
- **Q4 — Figer les lignes de loyer déjà facturées** : non, rien n'est figé (D12, AC-15) ; à revoir avec l'epic du
  décompte, qui lira le régime daté.
- **Q6 — Un mois déjà facturé à la main** : un avertissement, jamais un refus (D16, AC-13).

**Ouverte** :

- **Q5 — Facture de plusieurs mois et TVA** (posée au contributeur). Repli écrit : bail **sans code** seulement.
  *Recommandation à lui soumettre* : admettre aussi un **code sans taux** (loyer exclu), où aucun changement de taux ne
  peut survenir ; ne garder le refus que pour un code imposable. Ce second point n'a pas été posé au Project Lead.
  *Cas joint* : un code imposable posé à la main sur les lignes d'un brouillon de plusieurs mois (D15) prend le taux de la
  date de la facture ; est-ce admis, ou faut-il le refuser comme à la préparation ?

## Notes de version

- **Factures de loyer** : pour un mois donné, Kesh prépare le brouillon de la facture de chaque bail dont une période
  commence — mois, trimestre, semestre ou année —, avec une ligne par mois. Chaque bail refusé l'est seul, avec sa raison.
- **Limite** : une facture de plusieurs mois n'est pas préparée pour un bail qui porte un code TVA.
- **Guide de l'API** : route `/api/v1/leases/invoices/prepare` ; les factures portent `leaseId`, `leaseKind`,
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

- 2026-12-26 — **Décisions du Project Lead** : Q1 à Q4 et Q6 tranchées ; un bail archivé compte dès qu'il a une facture
  non annulée (D13). **Coupe appliquée** : l'état du mois, la validation en lot, le changement de périodicité et la
  QR-facture partent à la 80-5a-bis, avec leurs tests, leurs mutations et leurs phrases du manuel. Anciens numéros :
  AC-16 → AC-14, AC-17 → AC-15 (bail archivé, montants) et 80-5a-bis, AC-18 → AC-16, AC-20 à AC-22 → AC-17 à AC-19 ; T11 →
  T7. Après la coupe : 19 critères, 10 tâches (T0 à T9), 19 mutations, 1 question ouverte.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`),
  sur la fiche d'avant la coupe : CRITICAL 0, HIGH 0, MEDIUM 1 (M1), LOW 7 (L8 à L14). Aucun réfuté, tous corrigés.
  **Recyclage déclaré au Project Lead** : M1 (deux brouillons du même loyer, par un bail archivé) est né du correctif de
  la passe 1 ; la variante la plus simple, « facture non annulée, brouillon compris », a été **décidée par lui le même
  jour**, et la consigne du manuel comme le « cas rare » sont retirés. LOW : contact dans l'ordre des verrous (L8) ;
  projet réaffectable (L9) ; bail archivé dans l'état du mois (L10, à la 80-5a-bis) ; exception du bail archivé et
  phrases du manuel à leur moitié (L11, par la coupe) ; entrée avancée (L12) ; codes du rang 11 (L13) ; panne au milieu
  de la validation en lot (L14, à la 80-5a-bis). Tendance : passe 1, 4 MEDIUM et 15 LOW ; passe 2, 1 MEDIUM et 7 LOW.
  Après la passe : 19 critères, 10 tâches, 19 mutations, 1 question ouverte (Q5).

- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  CRITICAL 0, HIGH 0, MEDIUM 0, LOW 6 (A1 à A6), aucun réfuté, tous corrigés en un lot. Sans changement de règle : lecture
  verrouillante des factures du bail archivé, test déterministe et M20 (A1) ; bail d'un objet ou d'un immeuble archivé
  encore facturé, test et M21 (A2) ; restes de la coupe (A5). Écrit, non codé : code posé à la main sur plusieurs mois,
  joint à Q5 et au manuel (A3). **Précisions** : quatre refus neufs sans message au serveur, selon l'usage du dépôt (A4) ;
  désignation « immeuble, objet », bail et facture que nomme le refus, trois gestes testés (A6). La phrase du manuel sur
  la fin posée avant la fin d'une période facturée dit le double loyer et le geste. Tendance : passe 1, 4 MEDIUM et
  15 LOW ; passe 2, 1 et 7 (fiche d'avant la coupe) ; passe 3, 0 et 6 (et 7 à la 80-5a-bis). Après la passe : 19 critères,
  10 tâches, 21 mutations, 1 question ouverte (Q5).

- 2026-12-26 — **Validation, passe 4** (ciblée sur `94bc29ab2`, contexte frais, Sonnet 5.6 ; rapport hors dépôt).
  CRITICAL 0, HIGH 0, MEDIUM 0, LOW 1 (C1, texte du manuel à T7 : règlement à annuler avant l'avoir, brouillon à zéro à
  effacer), corrigé par l'orchestrateur. **Validation terminée.** Modèles : Fable 5.2, Opus 5.6, Fable 5.2, Sonnet 5.6.

- 2026-12-26 — **Décision du Project Lead** : la convention « immeuble, objet » de la désignation est confirmée (D17). AC-12
  la portait depuis la passe 3 : aucun critère, test ni mutation ne change, et la validation reste terminée. 19 critères,
  10 tâches, 21 mutations, 1 question ouverte (Q5).
- 2026-12-26 — **Remédiation de la passe 1 de la 80-5a-bis** (Opus 5.6, finding A2), une phrase d'AC-11 et la forme de
  `failed[]` à l'AC-10 : le helper partagé rend aussi le `message`, que `blocker_de` lit déjà, et `failed[]` le porte ; des causes distinctes partagent un code, que
  l'écran ne saurait dire autrement. 19 critères, 10 tâches, 21 mutations, 1 question ouverte (Q5).
- 2026-12-26 — **Release visée : 0.31.0** (décision du Project Lead) ; la 0.30.0 devient une release de TVA seule. Conséquences
  portées : le code des Epics 86 et 87 sera dans `main` avant la fin des baux (T0) ; ordre des migrations avec le lot B de la
  80-6 et total selon l'ordre de fusion (AC-1, AC-2). Aucune règle ne change. 19 critères, 10 tâches, 21 mutations,
  1 question ouverte (Q5).

- 2026-12-26 — **AC-13 corrigé après la validation**, sur la boucle neuve de la 80-5a-bis (passe 1, Opus 5.6, finding A1 ;
  remédié par Opus 5.6). C'est le défaut d'une règle déjà validée, non un contenu neuf : un brouillon fait à la main sans
  toucher au compte n'était pas reconnu, alors que sa validation lui aurait donné le compte du loyer. Le compte **effectif**
  se compare désormais (relu : `InvoiceForm.svelte`, ligne libre à compte nul ; `invoices.rs`, compte écrit à la
  validation). **Aussi** : une échéance dans la période suffit, comme une date. C'est un choix de l'orchestrateur, pour
  éviter un loyer compté deux fois, conforme à la décision du Project Lead (D16) : un avertissement de plus, jamais un
  refus. Deux tests, M22 et M23. **La fiche repasse une passe ciblée, sur ce seul commit**, avant son développement.
  19 critères, 10 tâches, 23 mutations, 1 question ouverte (Q5).

- 2026-12-26 — **Passe ciblée sur `97a782269`** (AC-13, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6. CRITICAL 0, HIGH 0, MEDIUM 0, LOW 5 (A1 à A5), aucun réfuté. Texte et
  tests nommés, contrôlés au `grep` : ligne de texte ignorée, un test (A1) ; bornes et facture sans échéance (A2) ;
  `compte_de_produit_effectif` réemployée, connexion de l'appelant (A3) ; ligne ancienne sans compte, angle mort (A4) ;
  l'échéance est gardée, et l'orchestrateur a informé le Project Lead qu'une facture à la main peut toucher deux mois, sans
  blocage (A5). La règle s'écrit au manuel par la seule 80-5a-bis. **Validation terminée.** Tendance (MEDIUM, LOW) : 4 et
  15 ; 1 et 7 ; 0 et 6 ; 0 et 1 ; passe ciblée, 0 et 5. Modèles : Fable 5.2, Opus 5.6, Fable 5.2, Sonnet 5.6, Fable 5.2.
  19 critères, 10 tâches, 23 mutations, 1 question ouverte (Q5).

- 2026-12-26 — **Développement** (Opus 5.6), T0 à T8 ; écarts et contrôles au Dev Agent Record. Q5 ouverte : le repli de
  l'AC-10 est en place. T9 reste à faire : gate complet, contrôles du frontend, E2E complet.

- 2026-12-27 — **Revue de code, passe 1** (complète, contexte frais, Sonnet 5.6, sur `466992940` ; rapport hors dépôt,
  `kesh-gate-logs/e80/`). CRITICAL 0, HIGH 0, MEDIUM 2, LOW 4 ; aucun réfuté. **Remédiation en un lot** (Opus 5.6), textes
  et un test, aucune règle changée. M1 : R2039 dit le geste que l'écran permet (valider, puis « Changer le compte
  analytique »), exception posée à R025. M2 : `error-lease-unit-overlap-archived` donne d'abord la voie du bail juste
  (réactiver, poser la fin, archiver), dans les quatre langues et au repli ; l'ordre est tenu par
  `bail_archive_et_facture_nomme_dans_le_refus` ; manuel (R2050 avant R2049, R2060) et guide de l'API alignés. L1 :
  refus du compte du loyer au manuel (R2061) et au guide. L2 : exception à R051 de la facturation. L3 : R2038 nomme tous
  les champs verrouillés. L4 : code laissé ; `amount_entry` n'échoue que sur un régime hors des quatre de
  `chk_lease_amounts_regime`, les mêmes que ceux de `ChargesRegime::parse` : inatteignable. **Hors revue** : R1946
  récrite, texte relu avec le contributeur chargé de la TVA (local mixte, option sur le tout ou sur une partie délimitée).
  Contrôles joués à `80b8f423e` : fmt, clippy (workspace), `kesh-i18n` 45/45, `lease_invoices_e2e`, `leases_e2e`,
  `textes_coherents` et `audit_route_registry` 181/181 ; frontend : `lint-i18n-ownership`, `check`, vitest filtré sur
  « i18n » 394/394 ; manuel utilisateur construit sans renvoi cassé. Gate complet et E2E complet à venir.

- 2026-12-27 — **Revue de code, passe 2** (ciblée, contexte frais, Opus 5.6, sur `80b8f423e` ; rapport hors dépôt).
  CRITICAL 0, HIGH 0, MEDIUM 0, LOW 5 : **la boucle se clôt**. Tendance (MEDIUM, LOW) : passe 1, 2 et 4 (Sonnet 5.6) ;
  passe 2, 0 et 5 (Opus 5.6). **LOW portés par la 80-5a-bis**, dans son premier commit, sans changer ni règle ni code de
  production : ordre du tableau des refus au guide (L1), geste complet et champs verrouillés au manuel (L2, L3), le geste
  du bail archivé joué de bout en bout (L4), le refus du compte du loyer archivé testé (L5). Au même commit, **R2060 et
  R2061 deviennent R2130 et R2131** : la 116-6 a pris les deux premiers numéros.

- 2026-12-27 — **Clôture liée à la 80-5a-bis**, qui contient cette story : le gate complet de la 80-5a-bis
  vaut pour les deux. Cinq tests de `kesh-db` que la migration `20261226000001` rompait (`grouped_settlements`, trois de
  `lettering_documents_backfill`, `open_items`) y sont corrigés, en un commit de tests séparé, assertions inchangées.

- 2026-12-27 — **Revue de la 80-5a-bis terminée**, qui relit aussi les LOW portés d'ici : passe 1, 0/0/2/4 (Sonnet 5.6) ;
  passe 2, 0/0/0/3 (Opus 5.6). Gate complet en file sur la tête poussée de la 80-5a-bis ; il vaut pour les deux stories.
- 2026-12-27 — **clôture** : gate complet et E2E complet verts, communs à la réunion des loyers : `gate-ci.sh` 10 364 passés, 0 échec, 43 ignorés sur `c9837f7df` ; E2E 926 passés, 28 ignorés, 7 échecs, tous de la KF-029, sur `7e04451b4` (la fiche de la 80-5b seule les sépare).

## Dev Agent Record

### Agent Model Used

Opus 5.6 (développement), 2026-12-26.

### Debug Log References

Journaux des contrôles ciblés et des mutations : hors dépôt. PDF de recette et captures : `kesh-gate-logs/s80-5a/`,
données inventées.

### Completion Notes List

**T0.**
- Migration `20261226000001_invoice_lease_link.sql`, 114e ; aucune autre migration dans l'arbre après
  `20261224000002`. **Le lot B de la 80-6 prend un horodatage postérieur à `20261226000001`.** Epics 86 et 87 absents de
  l'arbre : rien à relire. DDL et SQL de retour joués sur `kesh_80_5a`, schéma revenu égal.
- `compte_de_produit_effectif` exige `&mut Transaction`, non une connexion quelconque. La fiche l'emploie une fois, sans
  compte de ligne, « par la connexion de l'appelant » : `autres_factures`, `factures_de_loyer` et `leases::list_in_force`
  prennent donc une transaction, et le lot ouvre une transaction de lecture, annulée avant toute écriture. Aucun
  comportement n'en change ; la 80-5a-bis passe la sienne.
- **Q5 reste ouverte** : le repli de l'AC-10 est en place, en une fonction pure (`facture_de_plusieurs_mois_admise`), un
  appel (`preparer`), une phrase au manuel (R2054).

**Écarts à la fiche, sans effet sur le comportement voulu.**
- `VAT_RATE_MISSING_AT_DATE` n'existait que comme avertissement, sans réponse d'erreur ni message : le rang 9 est porté
  par `RefusDuLot::TauxAbsent`, `message` nul. C'est donc un **cinquième** code sans message : la 80-5c l'écrit avec les
  quatre autres.
- Rang 8 : le refus passe par `DbError::VatLineRefused`, au rang de ligne 1 ; ses détails reçoivent `vatCodeId` et, hors
  méthode, `reason`.
- Rang 6 : la fonction reçoit le code lu, absent s'il est introuvable ; le rang 7 répond alors, comme l'ordre le veut
  pour un code inconnu.
- `create_for_lease` rend `Result<Result<_, RefusDePeriode>, DbError>` ; les énumérations du genre et de la nature vivent
  dans `kesh-db`, à côté de leurs implémentations sqlx.
- L'audit `invoice.created` porte les avertissements de TVA, non les deux avertissements de bail, qui ne vont qu'à la
  réponse.
- Le contrôle de chevauchement verrouille aussi, en partage, les baux archivés de l'objet, pour en lire les factures.
- Un compte analytique inconnu se refuse avant le verrou des champs ; un compte connu, par le verrou.
- Les commentaires de colonnes de la migration ne portent aucun `;` : `split_statements`, qui sert aux gardes et au
  triage P7, coupe à tout point-virgule, littéraux compris.
- `services_motif.rs` : le détecteur des aides voit aussi `pub(super)` et `pub(crate)`, deux aides de `routes/invoices.rs`
  étant désormais partagées avec le lot.

**AC-19, phrases du manuel et leur preuve** : R531, `trois_lignes_loyer_change_au_deuxieme_mois` et
`loyer_du_jour_de_l_entree` ; R532 et R583, `date_d_un_brouillon_lie_verrouillee` (le montant se modifie) ; R545,
`periode_qui_en_touche_une_autre_refusee` (périodicité actuelle) ; R554, `brouillon_d_un_mois` ; R1946, une facture par
bail, `deux_lots_en_parallele` ; R1949, `code_pose_sur_une_ligne_sans_code` ; R1953 et R1957, `code_inutilisable_refuse` ;
R1954 et R1955, `annee_non_reglee_sans_code_refusee` (sauf « le compte rendu demande », qui attend l'écran) ; R1956,
`categorie_sans_taux_refusee` et `taux_zero_inactif_refuse` ; R1964, `option_en_tdfn_refusee`. Règles neuves : R2030 à
R2059, dans « Préparer les factures du mois ». R521 et R2012 complétées : une fiche archivée et facturée occupe encore
son objet.

**Mutations M1 à M23** (M21 en deux : objet, puis immeuble), appliquées une à une par un script, fichier restauré et
touché : **toutes rouges** sur le test nommé. M3 fait rougir aussi `deux_preparations_simultanees`, contrairement à ce que
dit la fiche : ce test guette le texte de la requête `FOR UPDATE`, que la mutation retire.

**Recette du PDF** : facture d'un mois et d'un trimestre, désignations relues à l'œil ; `avant-apres.html`. Le manuel
utilisateur se construit (copie hors du dépôt), sans renvoi cassé.

**Contrôles joués** (gates ciblés seulement) : `cargo fmt --check` et `cargo clippy --workspace --all-targets` verts
au dernier commit de code (`b70b9b8b6`) ; `kesh-api`, au même commit, 2439 tests verts (factures, baux, services, gardes,
import, export, réévaluation, rapprochement, tests unitaires) ; `kesh-db`, 1149 verts (factures, baux, migrations, squash,
tests unitaires), et `kesh-core` avec `kesh-i18n`, 1196 verts, à `6c76ccf02`, ces trois crates n'ayant pas changé depuis.
Le premier passage de `kesh-api` avait cinq rouges, corrigés : quatre inventaires de colonnes ou de clés, et le journal
d'un `DATABASE_ERROR`, où l'extraction avait perdu `bank_transaction_id=…`.

**Non joué** : gate complet, contrôles du frontend (aucun fichier du frontend ne change, mais trois clés d'erreur et une
clé de désignation entrent dans les quatre catalogues), E2E complet, `gate-ci.sh`.

### File List

- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/exports/csv_tables.rs`
- `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/routes/fx_revaluation.rs`
- `crates/kesh-api/src/routes/invoice_email.rs`
- `crates/kesh-api/src/routes/invoice_pdf_service.rs`
- `crates/kesh-api/src/routes/invoices.rs`
- `crates/kesh-api/src/routes/lease_invoices.rs`
- `crates/kesh-api/src/routes/leases.rs`
- `crates/kesh-api/src/routes/mod.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`
- `crates/kesh-api/src/services/factures.rs`
- `crates/kesh-api/tests/admin_full_import_e2e.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/database_error_garde.rs`
- `crates/kesh-api/tests/exports_global_e2e.rs`
- `crates/kesh-api/tests/invoice_line_types_e2e.rs`
- `crates/kesh-api/tests/lease_invoices_e2e.rs`
- `crates/kesh-api/tests/leases_e2e.rs`
- `crates/kesh-api/tests/services_motif.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-core/src/leases/mod.rs`
- `crates/kesh-core/src/leases/tests.rs`
- `crates/kesh-db/migrations.sha384`
- `crates/kesh-db/migrations/20261226000001_invoice_lease_link.sql`
- `crates/kesh-db/src/backup.rs`
- `crates/kesh-db/src/entities/invoice.rs`
- `crates/kesh-db/src/entities/lease.rs`
- `crates/kesh-db/src/entities/mcp_prompt.rs`
- `crates/kesh-db/src/entities/mod.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/credit_notes.rs`
- `crates/kesh-db/src/repositories/invoices.rs`
- `crates/kesh-db/src/repositories/lease_invoices.rs`
- `crates/kesh-db/src/repositories/leases.rs`
- `crates/kesh-db/src/repositories/mod.rs`
- `crates/kesh-db/src/repositories/reconciliation.rs`
- `crates/kesh-db/test-schema/0001_schema_squash.sql`
- `crates/kesh-db/tests/lease_invoices_repository.rs`
- `crates/kesh-db/tests/migrations_upgrade_path.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `crates/kesh-reconciliation/src/matching.rs`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`
- `docs/manual/fr/chapitres/administration/securite.tex`
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`
- `docs/migrations-idempotence-audit.md`
