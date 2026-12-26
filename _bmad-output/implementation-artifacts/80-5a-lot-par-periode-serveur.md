# Story 80-5a : le lot par période, serveur

Status: draft (fiche rédigée, à valider)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `9ac3502c0`. Elle
**remplace la fiche 80-2a**, dont elle garde les décisions Q1 à Q11 et les remèdes de ses deux passes de validation, mais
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
- **D12 — Un changement de périodicité ne prend effet qu'à une limite de période** (modèle, I5) ; **une ligne de montants
  déjà facturée ne se modifie plus** (modèle, § 5.4).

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
  lit **au moment du PDF**, non à la création du brouillon.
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
routes, deux gardes sur la fiche, un verrou sur les brouillons, la QR). Coupe proposée à la question **Q1**, à appliquer
d'office si la validation recycle.

## Critères d'acceptation

Les noms de codes, de routes et de fonctions sont des propositions ; un nom changé se change partout.

### Base

1. **AC-1 — Migration `<horodatage>_invoice_lease_link.sql`**, horodatage fixé au T0, postérieur à `20261224000002` et à
   toute migration de `main` et des branches ouvertes. Ajouts seuls :
   - `invoices` : `lease_id BIGINT NULL` (`fk_invoices_lease`, `RESTRICT`) ; `lease_kind VARCHAR(16) NULL`
     (`chk_invoices_lease_kind` : `rent`, `statement`) ; `lease_period_start DATE NULL`, `lease_period_end DATE NULL` ;
     `lease_rent_key DATE` engendrée, virtuelle : `lease_period_start` si `lease_kind = 'rent'`, sinon `NULL` ;
     `uq_invoices_lease_rent (lease_id, lease_rent_key)` ; `chk_invoices_lease_all_or_none` (les quatre colonnes toutes
     nulles ou toutes posées) ; `chk_invoices_lease_period_order` (fin `>=` début) ;
   - `invoice_lines` : `lease_nature VARCHAR(24) NULL` ; `chk_invoice_lines_lease_nature` (`rent`, `advance`, `flat`,
     `statement_charges`, `statement_balance`, `statement_consumption`) ; `chk_invoice_lines_unpriced_no_lease_nature`
     (nulle si `line_type <> 'priced'`).

   Les deux listes sont **complètes dès cette migration**, qui sera publiée. En-tête : non breaking (`min_required`
   0.17.6), DDL seul, fenêtre d'import, et SQL de retour **qui a tourné** (T0) : contraintes et clé étrangère, puis index,
   puis colonnes, puis ligne de `_sqlx_migrations`. Ce retour se joue **avant** celui des baux, ce que les deux en-têtes
   disent.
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
   période commence à `mois`. Une période commence donc toujours un 1er et finit un dernier jour de mois. *(Exemple :
   trimestre civil, entrée le 15.02 : première facture de février, du 01.02 au 31.03. Q2.)*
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

   La violation de `uq_invoices_lease_rent` se traduit aussi en `PeriodAlreadyInvoiced`, jamais en `500`. Appel sous
   `retry_on_deadlock`.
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
    `facture_de_plusieurs_mois_admise(code, nombre_de_mois)`, un seul appel, une seule phrase au manuel. « Plusieurs mois »
    se compte sur la période réelle : un trimestre réduit à un mois par la fin du bail passe. Les rangs 7 à 10 se jugent
    à la date de la facture ; si la réponse demande un taux par mois, ces rangs se rejouent par ligne et la date de
    chaque ligne se tire d'AC-5.
11. **AC-11 — Erreur → `(code, details)`.** Un helper partagé, extrait de `blocker_de` et réemployé par
    `fx_revaluation.rs` : toute erreur 4xx propre au bail donne son code et ses détails par la réponse HTTP existante,
    sans seconde table des codes. `ConnectionUnavailable` et les autres 5xx restent **globaux** ; une erreur de base
    propre à un bail (`Sqlx`, `Invariant`) devient `DATABASE_ERROR` par un constructeur commun extrait de
    `database_error_failed_proposal` (texte neutre, `#[track_caller]`, identifiant au journal). Le fichier des routes du
    lot s'ajoute à `FICHIERS` de la garde. Aucun `unreachable!()`.
12. **AC-12 — Le brouillon.** Contact du bail ; date et échéance = premier jour de la période ; conditions de paiement
    vides ; sans projet ; `VatRounding::POUR_UNE_PIECE_NEUVE` ; autoliquidation `None`. Chaque ligne : quantité 1, loyer du
    mois, `net`, compte du loyer, code du bail ou aucun ; désignation « Loyer du 01.02.2027 au 28.02.2027 — <objet> »,
    **le mois de la ligne**, dans la langue du document, sans U+2068 ni U+2069.
13. **AC-13 — `accepted[]`** : `{ leaseId, invoiceId, periodStart, periodEnd, totalNet, standingOrder, warnings }`.
    `warnings` reprend ceux de la préparation et ajoute `LEASE_TENANT_ADDRESS_INCOMPLETE` `{ contactId }`, jugé par
    `adresse_complete` (rendue `pub(crate)`), non recopiée. **L'adresse complétée ensuite dans le carnet d'adresses
    s'imprime sur la facture**, brouillon ou validée, sans relancer le lot.

### État du mois, validation en lot

14. **AC-14 — `GET /api/v1/leases/invoices?month=`** (tout rôle, clé de lecture comprise ; mêmes bornes) :
    `LeaseInvoicesMonth { month, vatYearNotSet, leases: [{ leaseId, unitLabel, buildingName, contact, due, periodStart,
    periodEnd, nextPeriodStart, standingOrder, invoice, vatCodeIssue }] }`. `invoice` est la facture de loyer dont la
    période **couvre** le mois, `{ id, status, invoiceNumber, periodStart, periodEnd }` ou `null` : un trimestre jamais
    facturé se voit donc aussi les deux mois suivants. `vatCodeIssue` : `lease_vat_code_issue` à la date de la période, sans
    règle recopiée, seulement si rien n'est facturé. Pas de simulation : le locataire archivé, un taux manquant, l'adresse
    incomplète et le refus du rang 6 ne se voient qu'au compte rendu.
15. **AC-15 — `POST /api/v1/leases/invoices/validate`**, corps `{ "invoiceIds": [...] }`, 1 à 500, doublons fusionnés,
    sinon `400`. Traitement par identifiant croissant, qui est l'ordre des numéros. Réponse `200`
    `{ accepted: [{ invoiceId, invoiceNumber, warnings }], failed: [{ invoiceId, errorCode, details }] }`. Introuvable →
    `INVOICE_NOT_FOUND` ; sans bail → `LEASE_INVOICE_NOT_FROM_LEASE` ; sinon **le même chemin** que
    `validate_invoice_handler`, factorisé : capacité du PDF, `validate_invoice`, `retry_on_deadlock`. Ses refus
    (`VAT_CODE_REQUIRED`, exercice absent…) vont dans `failed[]` avec leur code, ses avertissements dans `warnings`.

### Garder la cohérence ensuite

16. **AC-16 — Modifier un brouillon né du lot.** Dans `update_avec_avertissements`, sous le verrou de la facture liée :
    seuls changent `description` et `unit_price` de chaque ligne. Tout autre écart → `409 LEASE_INVOICE_FIELD_LOCKED`,
    `details { field, line }` : locataire, date, échéance, conditions, projet, autoliquidation, nombre de lignes,
    quantité, type, compte, code, type de prix, taux. Seule exception : une ligne **sans code** peut en recevoir un, que
    le serveur propose ou que l'utilisateur choisit, et son taux le suit (Q3) — sans quoi `VAT_CODE_REQUIRED` n'aurait
    d'issue qu'en effaçant le brouillon. Les natures se **réappliquent par position** à la réinsertion des lignes. Le
    contrôle est au dépôt : il vaut pour toute porte d'entrée.
17. **AC-17 — Périodicité et lignes facturées**, dans `leases::update`, sous le verrou de la fiche, après lecture
    verrouillante de ses factures `rent` :
    - `billingMonths` ou `billingAnchorMonth` change : admis si le bail n'a aucune facture de loyer, ou si le lendemain de
      la dernière période facturée (tout statut) commence une période de la **nouvelle** grille ; sinon
      `409 LEASE_PERIODICITY_NOT_AT_BOUNDARY`, `details { invoicedThrough }` ;
    - les lignes de montants datées au plus tard de la fin de la dernière période **validée** sont figées : en changer,
      en ajouter ou en retirer une → `409 LEASE_AMOUNT_LOCKED`, `details { validFrom, invoicedThrough }`. La date d'entrée,
      portée par la première ligne, l'est donc aussi. Un brouillon ou une facture annulée ne fige rien (Q4) ;
    - la date de fin se pose toujours, même avant la dernière période facturée ; rien ne se corrige seul.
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
    des refus **globaux** neufs (mois, champ verrouillé, périodicité, ligne figée), quatre locales, et
    `textes_coherents.rs`. Les codes de `failed[]` et de `warnings` n'ont pas de message ici : ils vont à la 80-5b, qui les
    affiche. Aucune chaîne en dur.
22. **AC-22 — Manuel** : tâche T8 ; chaque phrase déjà écrite sur le lot est vraie à la livraison, preuve citée au Dev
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
  `bail_fini_la_veille_du_1er_hors_du_mois`, `bail_fini_le_1er_encore_facture`, `trois_lignes_loyer_change_au_deuxieme_mois`,
  `loyer_du_jour_de_l_entree`, `plusieurs_mois_avec_code_refuse`, `trimestre_reduit_a_un_mois_admis`.
- `kesh-db`, `tests/lease_invoices_repository.rs` : `deux_creations_successives_de_la_meme_periode` (déterministe, sans
  lecture préalable), `periode_qui_en_chevauche_une_autre_refusee` (un mois facturé, puis le trimestre qui le contient),
  `la_base_refuse_deux_loyers_au_meme_debut` (SQL direct : c'est la contrainte seule),
  `la_base_admet_un_loyer_et_un_decompte_au_meme_debut`, `quatre_colonnes_ou_aucune`, `nature_sur_un_commentaire_refusee`,
  `bail_d_une_autre_societe_refuse`, `fiche_changee_depuis_le_calcul_refusee`, `periode_annulee_reste_facturee`,
  `brouillon_efface_libere_la_periode`, `natures_gardees_apres_modification`,
  `periodicite_changee_hors_limite_refusee`, `periodicite_changee_a_la_limite_acceptee`, `ligne_facturee_figee`,
  `ligne_libre_apres_avoir`.
- **Concurrence**, `kesh-db` : `deux_preparations_simultanees`, déterministe (une première transaction tient le verrou du
  bail et a inséré ; la seconde attend, puis rend le refus typé) ;
  `changement_de_periodicite_pendant_une_preparation`. Et une fumée par l'API : deux `prepare` en parallèle, une facture
  par bail.
- `kesh-api`, `tests/lease_invoices_e2e.rs` : chaque rang d'AC-10 ; `notDue` d'un trimestre ; mois hors bornes ; relance ;
  désignation relue en base dans les quatre langues, sans marque d'isolation ; `adresse_corrigee_apres_la_preparation`
  (le PDF, refusé d'abord, porte ensuite la nouvelle adresse) ; chaque champ verrouillé d'AC-16 ;
  `code_pose_sur_une_ligne_sans_code` ; validation en lot mêlant succès et refus, facture ordinaire, facture d'une autre
  société ; état du mois ; droits et clés ; **isolation par société** des trois routes ; audit.
- `invoice_pdf_service.rs`, unitaires : la plus longue des quatre langues avec un numéro de 64 caractères ; la période qui
  tombe (entrée artificielle) ; le rappel inchangé.
- Sauvegarde et export (AC-3).

Mutations (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | `uq_invoices_lease_rent` retirée (squash régénéré) | `la_base_refuse_deux_loyers_au_meme_debut` |
| M2 | contrôle de chevauchement retiré d'AC-6 | `periode_qui_en_chevauche_une_autre_refusee` |
| M3 | verrou du bail retiré | `deux_preparations_simultanees` ou `changement_de_periodicite_…` |
| M4 | clé engendrée posée quel que soit le genre | `la_base_admet_un_loyer_et_un_decompte_au_meme_debut` |
| M5 | contrôle du rang 1 limité aux brouillons | `periode_annulee_reste_facturee` |
| M6 | `premier_refus_de_fond` retiré | option en méthode des taux de la dette fiscale nette |
| M7 | rang 5 retiré | bail sans code, année non réglée |
| M8 | rang 6 retiré | bail trimestriel avec code |
| M9 | loyer du premier mois appliqué à toutes les lignes | `trois_lignes_loyer_change_au_deuxieme_mois` |
| M10 | filtre de société retiré de la lecture des baux | isolation |
| M11 | `LEASE_INVOICE_NOT_FROM_LEASE` retiré | facture ordinaire au lot |
| M12 | natures non réappliquées à la modification | `natures_gardees_apres_modification` |
| M13 | verrou des champs retiré | date changée sur un brouillon lié |
| M14 | gel des lignes retiré | `ligne_facturee_figee` |
| M15 | refus d'une facture rendu global à la validation | lot mêlé |
| M16 | numéro coupé avant la période | test unitaire de la QR |
| M17 | bail archivé non filtré | bail archivé absent du lot |

## Tâches

- [ ] **T0 — Départ** : relire les 80-4a et 80-4b livrées ; réponse du contributeur (Q5) ; migrations des branches
  ouvertes, horodatage ; base `kesh_80_5a` jetable ; jouer le DDL, le SQL de retour (celui-ci, puis celui des baux),
  comparer le schéma. Le SQL de l'en-tête est celui qui a tourné.
- [ ] **T1 — Tests rouges** ; commit.
- [ ] **T2 — Migration, entités, suites** (AC-1 à AC-3, AC-8) ; commit.
- [ ] **T3 — Règles pures** (AC-4, AC-5, fonction du rang 6) ; commit.
- [ ] **T4 — Dépôt** (AC-6, AC-7, AC-16 à AC-18) ; commit.
- [ ] **T5 — Préparer** (AC-9 à AC-13) ; registre des routes (`LIB_ROUTES`, deux routes mutantes de plus) ; commit.
- [ ] **T6 — État et validation en lot** (AC-14, AC-15) ; commit.
- [ ] **T7 — QR, réponses, textes, guide de l'API** (AC-19 à AC-21) ; commit.
- [ ] **T8 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté) : sous-section « Préparer les
  factures du mois », dont la 80-5b écrira les étapes d'écran. **Chaque règle une fois**, renvoi ailleurs :
  - mois admis ; baux pris (en vigueur ce mois-là, même terminés depuis ; jamais archivés) ; un bail terminé ne s'archive
    qu'une fois ses factures préparées ;
  - un bail trimestriel, semestriel ou annuel n'est facturé que le mois où sa période commence, et le compte rendu le dit
    les autres mois ; une ligne par mois ; première période écourtée à l'entrée, dernière à la sortie ;
  - date et échéance au premier jour ; conditions de paiement vides ; loyer pris (complète R531) ; mois d'entrée et de
    sortie entiers (renvoi à R583) ;
  - déjà facturé : rien ne se refait, ce n'est pas une erreur ; **Kesh ne voit que les factures nées du lot** : un loyer
    facturé à la main n'empêche pas le brouillon ;
  - période annulée par un avoir : reste facturée, à refaire à la main ; brouillon effacé par un administrateur : période
    libérée ; facture dévalidée : non ;
  - ce qui se modifie sur le brouillon, et ce qui ne se modifie pas ; il ne suit pas la fiche (renvoi à R1957) ;
  - changement de périodicité à une limite de période seulement ; lignes facturées figées, une adaptation se date après
    la dernière période facturée ; fin de bail posée ou repoussée après la facture d'une période : à corriger à la main ;
  - refus et avertissements du compte rendu, au tableau `keshrefus`, dont la **facture de plusieurs mois d'un bail avec
    code TVA** (phrase du repli) et l'adresse incomplète, dont la correction se voit aussitôt sur la facture ;
  - validation en lot : factures de loyer seulement, 500 au plus, numéros par ordre de préparation, chacune acceptée ou
    refusée seule ; exercice à créer avant le lot de son premier mois ;
  - ce que l'état du mois n'annonce pas ; période sur la ligne et dans la QR, non dans le rappel ; droits.

  *Phrases à reprendre* : R531 ; R532 et R583 (vraies : le montant se modifie) ; R554 ; R1946 (« sa facture du
  mois ») ; **R1964**, dernière phrase remplacée par « Le lot applique cette seconde règle : il ne prépare pas la facture
  d'un tel bail. La validation d'une facture, même préparée par le lot, ne la connaît pas encore. », à recontrôler si
  l'Epic 86 raccorde cette règle à la validation.

  Administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.30.0 » (« une migration » → le compte réel ; colonnes ;
  routes, champs, CSV) ; `sauvegarde-et-restauration.tex`, § « Compatibilité » (colonnes neuves) ; `securite.tex` (compte
  du registre).
- [ ] **T9 — Mutations** M1 à M17 et recette du PDF (facture d'un mois, d'un trimestre, facture ordinaire ; captures sur
  données inventées, hors du dépôt) ; commit.
- [ ] **T10 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), contrôles du frontend, E2E
  complet au dernier commit de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Deux gardes du doublon, et pourquoi** : le contrôle sous verrou du bail voit les périodes de longueur différente ; la
  contrainte unique tient même si un futur chemin oublie le verrou. Chacune a son test propre.
- **Ordre des verrous** : société, bail, factures du bail. `leases::update` suit : société, compte, fiche, factures.
  `validate_invoice` ne prend pas le bail.
- **Lectures groupées** avant les transactions : baux du mois avec leurs lignes, codes, statut TVA, factures du mois.
- **Cas rares, écrits et non codés** : une fin de bail repoussée après une dernière période écourtée laisse des mois que
  le lot ne reprend pas ; l'état du mois les montre sans facture, on les facture à la main. Une adaptation de loyer au
  milieu d'un trimestre validé se facture à la main.
- **Angles morts assumés** : une panne au milieu du lot rend une erreur globale après des brouillons créés, la relance
  complète sans doublon ; pas de plafond du nombre de baux ; une date dans le message de la QR peut contenir un numéro de
  facture court (`reference_score`, fausse **proposition**, jamais une écriture) ; pour un bail sans code,
  `preparer_brouillon` pose le code par défaut du compte même sans taux à la date, comme pour toute facture.
- **Périmètre exclu** : écran et PDF du lot (80-5b) ; règlement et rapprochement (Epic 116) ; prorata, forfait, acompte,
  changement de locataire (Epic 117) ; facture de décompte, dont seul le genre est posé ; envoi par e-mail.
- **Recoupements** : `invoice_pdf_service.rs` avec la story de #2218 ; `repositories/invoices.rs` avec les Epics 86 et
  87 ; compteurs, squash et empreintes à l'intégration.

### Écarts entre l'epic et le code

1. Le repli de l'epic (« seulement pour un bail **sans code** ») écarte aussi un loyer **exclu** codé sans taux, cas
   ordinaire d'un bailleur inscrit qui loue des logements. Or un bail sans code reçoit, lui, le code par défaut du
   compte, qui est justement un code sans taux. D'où la seconde partie de Q5.
2. `update_avec_avertissements` réinsère les lignes : la nature serait perdue sans AC-16, ce que l'epic ne dit pas.
3. Le verrou de D11 rend fausse une phrase de la fiche 80-2a (« un brouillon dont on change la date garde sa
   période ») : la date ne se change plus.

## Questions au Project Lead

*La fiche suit la recommandation en attendant la réponse.*

- **Q1 — Couper la story ?** *Recommandation* : la garder entière, et la couper au premier recyclage : **80-5a** (migration,
  préparation, état du mois, verrou du brouillon, gardes de la fiche) et **80-5a-bis** (validation en lot, QR-facture).
  *Variante* : couper dès maintenant ; l'epic passe à onze stories.
- **Q2 — Première période d'un bail trimestriel qui commence en cours de trimestre.** *Recommandation* : une facture
  écourtée, du mois d'entrée à la fin du trimestre ; de même à la sortie. *Variante* : compter les périodes depuis le mois
  d'entrée, sans mois d'ancrage à respecter.
- **Q3 — Poser un code TVA sur une ligne qui n'en a pas ?** La décision dit « montant et désignation seulement ».
  *Recommandation* : l'admettre pour une ligne sans code, sinon un brouillon refusé pour ce motif ne se répare qu'en le
  faisant effacer par un administrateur. *Variante* : s'en tenir au texte strict.
- **Q4 — À partir de quand une ligne de loyer est-elle figée ?** *Recommandation* : à la **validation** de la facture ;
  un brouillon faux se corrige encore à la source, après effacement. Un avoir la rend modifiable. *Variante* : dès le
  brouillon, comme le modèle peut se lire.
- **Q5 — Facture de plusieurs mois et TVA** (posée au contributeur). Repli écrit : bail **sans code** seulement.
  *Recommandation à lui soumettre* : admettre aussi un **code sans taux** (loyer exclu), où aucun changement de taux ne
  peut survenir ; ne garder le refus que pour un code imposable.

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

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
