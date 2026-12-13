# Story 72-1-fiche-compte-client : la route du compte d'un client

Status: drafted

*Fiche rédigée le 2026-12-13 (Opus 5.5), workflow `bmad-create-story`, sur `story/72-1-fiche-compte-client`, partie de
`epic/72-comptes-clients` après la clôture de la 72-0 (`56873c34e`). Lecture seule, **aucune migration**, trois modules
de production (`kesh-db`, `kesh-report`, `kesh-api`) ; issue **#2083** (CR, milestone v0.27.1). Le développement partira
de la branche `story/72-1-fiche-compte-client`.*

## Story

En tant que Project Lead qui tient les livres de ses locataires et de ses clients, je veux **une route qui me dise, pour
un client, ce qu'il me doit en tout, ce qui est échu et en retard, quelles factures sont ouvertes et dans quel état de
paiement, et la suite de ses factures, règlements, avoirs et rappels avec un solde courant**, pour que l'écran du compte
client (story 72-2), l'imputation répartie (72-3) et, plus tard, le relevé et le plafond de crédit (Epic 105) lisent **le
même solde**, celui de la balance âgée.

## Vérification préalable : est-ce déjà fait ?

Relu au code à `56873c34e` (tête de `epic/72-comptes-clients`) le 2026-12-13. **Non.**

- `gh issue view 2083` : OPEN, `enhancement`, `triage`, milestone **v0.27.1** (lecture seule). Aucune autre issue ne
  couvre la route (recherche du cadrage du 2026-12-12, `--state all`).
- Aucune route `/contacts/{id}/account` : `crates/kesh-api/src/lib.rs:1342-1347` ne monte, côté contacts en lecture, que
  `GET /contacts`, `GET /contacts/{id}` et `GET /contacts/{id}/persons`. Aucun dépôt `customer_accounts` sous
  `crates/kesh-db/src/repositories/` (liste relue).
- La fiche de contact n'a aucun écran de compte : `frontend/src/routes/(app)/contacts/+page.svelte` est une liste
  (cadrage du 2026-12-12).

## Ce qui se lit au code (prémisses)

### Le solde d'un client existe déjà : c'est la ligne de la balance âgée

- **La balance âgée** (`crates/kesh-report/src/aged_receivables.rs`) : `generate(pool, company_id, as_of)` (ligne 113)
  rend, **par contact**, six montants (`notDue`, `days1To30`, `days31To60`, `days61To90`, `daysOver90`, `total`,
  `AgedBucket`, lignes 53-77). Une requête agrégée groupée par contact, sur `invoices i INNER JOIN contacts c` et les trois
  tables dérivées de `amount_due_derived_joins()` ; **prédicat** `i.company_id = ? AND i.status = 'validated' AND
  i.paid_at IS NULL` (ligne 151) ; **le contact reste** dès qu'une de ses factures a un reste dû **non nul**
  (`HAVING SUM(CASE WHEN {due} <> 0 …) > 0`, ligne 153 ; un reste dû négatif hérité n'est pas écrêté, ligne 122-128) ;
  tranches sur `DATEDIFF(as_of, due_date)` : non échu = `due_date IS NULL OR DATEDIFF <= 0`, 1-30, 31-60, 61-90, `>= 91`
  (lignes 133-147). **Les règlements ne sont pas filtrés par date** : `as_of` borne les tranches, non les pièces ; la
  route le fixe à aujourd'hui (doc-comment, lignes 106-112). Les factures dont les rappels sont suspendus **restent
  incluses** (D10).
- **Le reste dû** : `INVOICE_AMOUNT_DUE_DERIVED_SQL` (`crates/kesh-db/src/repositories/invoice_settlements.rs:150`),
  `TTC − avoir émis − Σ règlements`, calculé, **jamais stocké**, sur les tables dérivées de `amount_due_derived_joins()`
  (ligne 138 : TTC `lt`, avoir `cnt`, réglé `st`). Forme scalaire `amount_due` (ligne 633), tenue d'accord par
  `invoice_amount_due_parity.rs`. Arrondi : le reste dû **calculé** n'est jamais arrondi, seules les comparaisons et
  l'affichage le sont (`amount_due_to_centime`, ligne 170).
- **La route de la balance âgée** : `GET /api/v1/reports/aged-receivables` (`crates/kesh-api/src/lib.rs:1581`), tous
  rôles, par `rapports::balance_agee` (`crates/kesh-api/src/services/rapports.rs:985`), **à la date du jour de Zurich**
  (`lecture.aujourd_hui()`, `services/poignees.rs:62`), avec une trace d'audit `report.generated` (rapport produit).
- **Pas de filtre par contact** dans `generate` : la balance âgée rend tous les contacts ; aucun appelant n'en veut un
  seul aujourd'hui.

### Les autres sources du compte

| Sujet | Source | Où |
|---|---|---|
| TTC d'une facture | `INVOICE_TTC_DERIVED_SQL` = `COALESCE(lt.ttc,0) + i.rounding_amount` | `crates/kesh-db/src/repositories/invoices.rs:281` |
| Réglé | `INVOICE_AMOUNT_SETTLED_DERIVED_SQL` (`COALESCE(st.settled,0)`) | `invoice_settlements.rs:153` |
| Règlements (lignes) | table `invoice_settlements` : `amount` > 0, `fee_amount` (part de frais, **hors** `amount`), `settled_on`, `settlement_type` (`bank_transfer`, `internal_account`, `write_off`), `write_off_nature` | `crates/kesh-db/src/entities/invoice_settlement.rs:21-56` |
| Avoir | **total seulement**, un par facture, `status = 'issued'`, date `date`, TTC par `credit_note_ttc_sql!` ; l'émission bascule la facture en `cancelled` ; **refusée si la facture a un règlement** (`DbError::CreditNoteBlockedBySettlement`) | `entities/credit_note.rs:1-13`, `repositories/credit_notes.rs:429-448`, `:846` |
| Frais de rappel non encaissés | `UNPAID_FEES_JOIN_SQL` (alias `uf`, colonne `unpaid_fees`) : `max(0, F − Σ fee_amount)`, `F` = frais du dernier rappel non annulé de chaque niveau ; **hors des livres** ; **une facture payée peut en porter** (« Payée, frais de rappel dus », #1809) | `repositories/invoice_reminders.rs:87`, `:116` (`unpaid_fees_joined`, au centime), `:198` |
| Rappels (lignes) | `invoice_reminders` : `level_number`, `fee_amount`, `sent_at` (instant), `channel`, `cancelled_at` | `entities/invoice_reminder.rs:50-73` |
| « En retard » | `is_invoice_overdue(status, paid_at, due_date, today)` = `validated ∧ non payée ∧ due_date < today` | `crates/kesh-api/src/routes/invoices.rs:365` |
| Contact client | drapeaux `is_client` / `is_supplier` indépendants (un contact peut être les deux, ou aucun) ; `active` (archivé = `false`) | `crates/kesh-db/src/entities/contact.rs:181-182`, `:208` |
| Lecture d'un contact scopé société | `contacts::find_by_id_in_company` ; absent ou d'une autre société → `NotFound` (404 sans fuite d'existence) | `crates/kesh-db/src/repositories/contacts.rs:351` ; `services/carnet.rs` (`detail`) |
| Date du jour | `Lecture::aujourd_hui()` (Zurich, horloge de l'état) ; jour d'un instant enregistré : `kesh_core::horloge::jour_suisse` | `services/poignees.rs:62` ; `crates/kesh-core/src/horloge.rs:65` |
| Motif de service | `acces.exiger(EXIGENCE)` en première instruction, `Lecture` seule, lecture **sans trace** rendue directement (R5) ; précédent : `rapports::resume_compte` (`Consultation` / jamais servi au MCP) | `services/mod.rs:34-90`, `services/rapports.rs:1153` |

### Ce qui n'existe pas

- **Aucune vue par client** : ni dépôt, ni route, ni écran. Les plus proches : l'échéancier filtré par `contactId`
  (`GET /invoices/due-dates`, `due_dates_summary`, `invoices.rs:1066`) donne les factures ouvertes et deux totaux, sans
  ventilation par tranche ni chronologie ; la balance âgée donne le solde de **tous** les clients.
- **Le rôle de client n'est pas un état** : rien n'empêche une facture sur un contact dont `is_client` est faux
  (l'indicateur se décoche après coup).

## Décisions de la fiche

- **D1 — Une seule source du solde : la balance âgée, lue pour un seul contact.** Le solde et sa ventilation du compte
  **sont** les six montants de `AgedBucket` du contact, rendus par **la même fonction** que la balance âgée. Pour cela,
  `kesh-report` gagne `generate_for_contact(pool, company_id, contact_id, as_of) -> AgedBucket` ; `generate` et
  `generate_for_contact` passent par **une seule requête construite par une fonction privée** qui prend un filtre
  facultatif `AND c.id = ?` (le `HAVING` et les tranches ne se recopient pas). Aucun `SUM` du compte client ne recalcule
  une tranche ou un total : **« pas de calcul parallèle »**. Un contact sans reste dû non nul n'a pas de ligne dans la balance
  âgée : `generate_for_contact` rend alors un `AgedBucket` **à zéro** (le compte d'un client à jour montre zéro, il ne
  disparaît pas).
- **D2 — Le prédicat « facture ouverte » s'écrit une fois.** Une constante nouvelle de `kesh-db`
  (`OPEN_RECEIVABLE_INVOICE_SQL = "i.status = 'validated' AND i.paid_at IS NULL"`, à côté de
  `INVOICE_AMOUNT_DUE_DERIVED_SQL`) est lue par la balance âgée (ligne 151) **et** par la liste des factures ouvertes du
  compte ; la modifier change les deux, et le test de concordance (AC 2) les confronte sur des montages qui la mettent à
  l'épreuve (brouillon, annulée, payée, suspendue).
- **D3 — Le solde est une créance, les frais en sont à part.** `balance` = restes dus des factures validées non payées
  (R13 du cadrage : une écriture saisie à la main au compte débiteurs n'y figure pas, comme à la balance âgée). Les
  **frais de rappel non encaissés** sont **hors des livres** (D27 de #401) : ils se totalisent à part (`unpaidFees`) et
  s'ajoutent au **montant à réclamer** (`totalToClaim` = `balance.total + unpaidFees`), jamais au solde. Ils se lisent à
  la **même source** que la fiche de facture (`UNPAID_FEES_JOIN_SQL`, au centime), **sans second calcul ni copie**.
- **D4 — Les frais d'une facture déjà payée comptent.** `openInvoices` porte les factures **validées** dont le reste dû
  est non nul **ou** dont les frais non encaissés sont non nuls. Une facture payée dont des frais restent dus (« Payée,
  frais de rappel dus ») y figure donc, au statut `feesDue`, avec un reste dû de 0 ; sans cela, le montant à réclamer
  d'un client qui ne doit plus que des frais serait faux. *Question Q2 pour Guy* (recommandation : oui).
- **D5 — La date du compte est celle du jour, jamais une date au choix.** Comme la balance âgée, la route lit
  `lecture.aujourd_hui()` (Zurich) ; **pas de paramètre `asOf`** : les règlements ne sont pas filtrés par date, un solde
  « à une date passée » serait faux (Q8 de Guy, 2026-12-12 : pas de relevé antidaté). La réponse porte `asOf`. Le service
  prend la date en paramètre interne (`fn compte(acces, lecture, contact_id, demande, as_of)`) pour que les tests la
  fixent ; **la route ne l'expose pas**.
- **D6 — Le statut d'une facture est dérivé côté serveur, en cinq valeurs.** `unpaid` (ouverte, aucun règlement, non
  échue), `overdue` (aucun règlement, échue), `partial` (réglée en partie, non échue), `partialOverdue` (réglée en partie
  **et** échue, la décision Q6 du 2026-12-12), `feesDue` (payée, frais dus). « Réglée en partie » = règlements > 0 **et**
  reste dû ≠ 0 ; « échue » = `is_invoice_overdue` (une seule définition Rust, `routes/invoices.rs:365`). `daysOverdue` =
  `as_of − due_date` en jours (≥ 1) quand la facture est échue, `null` sinon (le « (n jours) » de Q6). Le frontend ne
  recalcule rien (même discipline que `isOverdue`, `invoice-helpers.ts:126-148`).
- **D7 — Les factures ouvertes se lisent dans l'ordre d'imputation.** Échéance (à défaut la date de la facture), puis date,
  puis identifiant : l'ordre que le rapprochement emploie (`imputation_order`, `reconciliation.rs:421-426`, art. 87 CO) ;
  la 72-3 imputera dans cet ordre. T0 relit `invoice_exigibility_date` pour reprendre le même repli.
- **D8 — La chronologie : cinq natures, un solde courant.** Une ligne par pièce, du plus ancien au plus récent pour le
  calcul, rendue du plus récent au plus ancien par défaut (`order=desc`, `asc` admis) :

  | `kind` | Pièce | Date | Montant signé (`amount`) | Effet sur le solde |
  |---|---|---|---|---|
  | `invoice` | facture **validée**, ou **annulée par un avoir émis** | `i.date` | `+ TTC` | augmente |
  | `creditNote` | avoir émis | `cn.date` | `− TTC de l'avoir` | diminue |
  | `settlement` | règlement (virement, compte interne) | `settled_on` | `− amount` | diminue |
  | `writeOff` | solde d'un reste (escompte, frais bancaires, perte, arrondi) | `settled_on` | `− amount` | diminue |
  | `reminder` | rappel non annulé | `jour_suisse(sent_at)` | `null` ; `feeAmount` du rappel, `levelNumber` | **aucun** (hors des livres) |

  **Le solde courant** (`runningBalance`) est la somme signée des lignes jusqu'à elle comprise, dans l'ordre
  chronologique, **toutes pièces comprises, sans filtre de date** (comme le solde). **Ordre à date égale** :
  `invoice`, `creditNote`, `settlement`, `writeOff`, `reminder`, puis identifiant croissant ; il est **le même dans les
  deux sens** (le sens `desc` inverse la séquence entière). Un règlement d'une facture ouverte datée du jour de son
  émission ne passe donc jamais avant elle. **Invariant** : le dernier solde courant (le plus récent) égale
  `balance.total`, sauf donnée héritée incohérente (angle mort, § Hors périmètre). Une facture annulée par avoir
  contribue `+TTC` puis `−TTC` : zéro. Les brouillons et les factures `cancelled` **sans** avoir émis n'y figurent pas.
  Un rappel annulé (`cancelled_at`) n'y figure pas.
- **D9 — Le calcul de la chronologie est une fonction pure.** `kesh-db` expose `build_chronology(rows) -> Vec<Ligne>`
  (tri, solde courant, ordre), **sans I/O**, testée sans base ; le dépôt ne fait que lire les quatre ensembles de pièces
  du contact. Les trois lectures SQL (factures avec TTC, règlements, avoirs avec TTC) réemploient `INVOICE_TTC_DERIVED_SQL`
  et `credit_note_ttc_sql!` : **aucun TTC recalculé**.
- **D10 — Pagination de la chronologie, liste des factures ouvertes entière.** `chronology` rend une page :
  `limit` (défaut **50**, bornes 1 à **200**, hors borne ramené, comme `services::carnet`), `offset` (≥ 0, négatif ramené à
  0), `total` (le nombre de lignes, avant pagination). `openInvoices` n'est **pas paginée** : elle explique le solde, qui
  doit se lire en entier (borne assumée : un client n'a pas des centaines de factures ouvertes ; § Hors périmètre). Le
  solde courant se calcule **sur toute la chronologie**, puis la page se découpe : la première ligne d'une page 2 porte le
  solde qu'elle a, pas un solde repartant de zéro.
- **D11 — Contact inconnu : 404 ; contact qui n'est pas (ou plus) un client : 200.** Le contact est lu **avant** toute
  autre lecture, scopé société : absent ou d'une autre société → `404 NOT_FOUND` (aucune fuite d'existence). Un contact dont
  `is_client` est faux **n'est pas refusé** : on lit son compte (vide s'il n'a aucune facture) et la réponse porte
  `contact.isClient`. *Motif : un client dont on décoche la case peut encore devoir de l'argent ; refuser le cacherait.
  Question Q1 pour Guy* (recommandation : ne pas refuser).
- **D12 — Droits : tous les rôles, comme la balance âgée ; jamais servie au MCP ; sans trace.** Route en
  `authenticated_routes` (lecture, `Consultation` et plus, clés d'API `read` comprises). Exigence nommée
  `EXIGENCE_COMPTE_CLIENT { role_api: Consultation, portee_mcp: None }` (R3 de `services`) : **ouvrir le compte d'un client
  au serveur MCP est une décision à part**, comme pour `resume_compte` (D6 de la 74-4a). **Sans trace d'audit** : c'est une
  fiche qui s'ouvre d'un clic (précédent `carnet::detail`, `resume_compte`) ; la balance âgée, un **rapport**, trace. Aucune
  écriture sur ce chemin (R4).
- **D13 — Rien ne se crée, rien ne se propose.** La route lit et ne propose rien : la règle « un appariement automatique
  propose, il ne crée jamais » n'a pas d'objet ici (l'imputation proposée est la 72-3).
- **D14 — Montants.** Créances (`balance`, `total`, `settled`, `amountDue`, `amount`, `runningBalance`) : chaînes
  décimales **à quatre décimales**, comme la balance âgée et la fiche de facture (`"190.0000"`) — le même texte que
  `reports/aged-receivables`, ce que le test de concordance compare **au texte**. **Frais** (`unpaidFees`, `feeAmount`) :
  **deux décimales** (`at_centime`, comme `unpaidReminderFees`). `totalToClaim` : somme des deux, à quatre décimales. Aucun
  `format!("{:.2}", …)` sur un `Decimal` (garde `arrondi_centime_garde.rs`). Un montant n'est jamais arrondi avant sommation.
- **D15 — La QRR n'est pas servie.** Le CR (#2083) et le cadrage listent « référence » parmi les champs d'une facture
  ouverte. **Cette fiche sert le numéro de facture et ne sert pas la référence QR** : elle dépend du réglage **actuel** du
  compte principal (QR-IBAN ou non, `invoice_pdf_service.rs:437-461`), qu'il faudrait relire pour chaque facture ; l'écran
  du compte n'en a pas l'usage (le paiement se rapproche à la facture ; Q1 de Guy, 2026-12-12 : pas de référence QR par
  ligne au relevé). Si Guy la veut, c'est un champ **facultatif ajouté** (`c`), construit par `build_kesh_qrr` (72-0).
  *Question Q3 pour Guy* (recommandation : sans).
- **D16 — Où vit le code.** Dépôt `crates/kesh-db/src/repositories/customer_accounts.rs` (lectures, `build_chronology`,
  constante D2) ; `kesh-report::aged_receivables` (D1) ; service `crates/kesh-api/src/services/comptes_clients.rs`
  (`compte`, exigence, présentation de la demande, assemblage) ; handler dans `routes/contacts.rs` (présentation seule,
  R1 : le service ne reçoit ni `AppState` ni type d'Axum). Route `GET /api/v1/contacts/{id}/account`.
  **Aucune dépendance de crate nouvelle** (`kesh-api` compile déjà `kesh-report` et `kesh-db`).
- **D17 — Pas de migration.** Les lectures s'appuient sur les index existants (`idx_invoices_contact`,
  `idx_invoice_settlements_invoice`, `idx_credit_notes_contact`, `crates/kesh-db/migrations/20260416000001_invoices.sql:38`,
  `20260827000001_invoice_settlements.sql:67`, `20260627000001_credit_notes.sql:60`). *Migration breaking policy* : sans objet.
  Une route ajoutée est un ajout au contrat : **release `c`** (*Versions de l'API*).

## Le contrat de la route

`GET /api/v1/contacts/{id}/account?limit=&offset=&order=`

- **Chemin** : `id` = le contact (`i64`). **Requête** : `limit` (défaut 50, 1 à 200), `offset` (défaut 0), `order`
  (`desc` par défaut, ou `asc`) ; `order` autre → `400 VALIDATION_ERROR`. **Réponse `200`** (camelCase) :

```json
{
  "asOf": "2026-12-13",
  "contact": { "id": 7, "name": "Dupont SA", "clientNumber": "C-0007", "isClient": true, "isSupplier": false, "active": true },
  "balance": { "notDue": "400.0000", "days1To30": "100.0000", "days31To60": "0.0000", "days61To90": "0.0000", "daysOver90": "50.0000", "total": "550.0000" },
  "overdueTotal": "150.0000",
  "unpaidFees": "20.00",
  "totalToClaim": "570.0000",
  "openInvoices": [
    { "invoiceId": 31, "number": "F-2026-0031", "date": "2026-09-01", "dueDate": "2026-10-01", "total": "300.0000",
      "settled": "250.0000", "amountDue": "50.0000", "unpaidFees": "20.00", "status": "partialOverdue", "daysOverdue": 73 }
  ],
  "chronology": {
    "total": 9, "limit": 50, "offset": 0, "order": "desc",
    "items": [
      { "kind": "settlement", "date": "2026-11-20", "documentId": 12, "invoiceId": 31, "number": "F-2026-0031",
        "amount": "-250.0000", "feeAmount": null, "levelNumber": null, "runningBalance": "550.0000" }
    ]
  }
}
```

- **Champs.**
  - `balance` : les six montants de la balance âgée du contact (D1) ; `overdueTotal` = `total − notDue` (la **ventilation
    non échu / en retard** de la décision du 2026-12-12), calculé une fois côté serveur, sur le seul `AgedBucket` ;
    `unpaidFees` : Σ des `unpaidFees` des factures de `openInvoices` ; `totalToClaim` = `balance.total + unpaidFees`.
  - `openInvoices` (D4, D6, D7) : `invoiceId`, `number` (`null` impossible pour une facture validée, mais typé `Option`),
    `date`, `dueDate` (`null` si absente), `total` (TTC), `settled`, `amountDue`, `unpaidFees`, `status`
    (`unpaid | overdue | partial | partialOverdue | feesDue`), `daysOverdue` (entier ou `null`).
  - `chronology.items[]` (D8) : `kind` (`invoice | creditNote | settlement | writeOff | reminder`), `date`, `documentId`
    (identifiant de la pièce de sa nature), `invoiceId` (la facture que la pièce touche), `number` (numéro de la facture ;
    pour `creditNote`, le **numéro de l'avoir** et `invoiceNumber` celui de la facture), `invoiceNumber`, `amount` (signé,
    `null` pour `reminder`), `feeAmount` (rappel : frais du niveau ; règlement : part de frais encaissée par ce règlement,
    sinon `null`), `levelNumber` (rappel seulement), `writeOffNature` (`discount`, `bankFees`, `badDebt`, `rounding`, pour
    `writeOff` seulement), `runningBalance`.
- **Erreurs.**

  | Cas | Réponse |
  |---|---|
  | Non authentifié | `401` (middleware) |
  | Contact absent ou d'une **autre société** | `404 NOT_FOUND` (même réponse, aucune fuite) |
  | `limit` < 1 ou > 200, `offset` < 0 | **ramenés** aux bornes (pas de refus, comme `services::carnet`) |
  | `order` ∉ {`asc`, `desc`} | `400 VALIDATION_ERROR` |
  | `id` illisible (non entier) | `400` (extracteur d'Axum, corps texte, comme les autres routes) |
  | Contact non client, ou sans facture | `200`, compte à zéro, listes vides, `contact.isClient` fidèle |
  | Contact archivé (`active = false`) | `200` (on lit son compte) |

- **Droits** : tous les rôles authentifiés, clés d'API `read` comprises ; jamais servie au MCP ; sans trace (D12).

## Critères d'acceptation

*Convention de la story : chaque AC a son test **rouge d'abord** (cité au Dev Agent Record), puis vert. Montages sur des
montants inventés. Les AC 1 à 9 portent la concordance et le calcul ; les AC 10 à 18, le contrat, l'isolement, les droits et la documentation.*

1. **Un seul calcul du solde (D1).** `kesh_report::aged_receivables::generate_for_contact(pool, company, contact, as_of)`
   rend, pour chaque contact d'un montage de dix factures (non échue, 1-30, 31-60, 61-90, 90+ jours, aux frontières
   30/31, 60/61, 90/91 ; payée en partie ; échéance absente ; suspendue aux rappels), **exactement** la ligne de
   `generate(...)` pour ce contact (`==` sur `AgedBucket`, six champs). Un contact sans reste dû non nul rend un
   `AgedBucket` à zéro (la balance âgée n'a alors pas de ligne). *Rouge aujourd'hui : la fonction n'existe pas.*
2. **Concordance du compte avec la balance âgée.** À travers la route (`GET /contacts/{id}/account`) : pour le même
   contact, le même jour (horloge de test fixée), `balance.total` et chacune des cinq tranches égalent, **au texte**, la
   ligne du contact de `GET /reports/aged-receivables`. Le montage met à l'épreuve le prédicat commun (D2) : une facture
   **brouillon**, une **annulée par avoir**, une **payée**, une **d'une autre société**, une **d'un autre contact**, une
   **suspendue** aux rappels (incluse), une **sans lignes** (reste dû 0, hors de la liste), un **reste dû négatif hérité**
   (inclus, comme à la balance âgée). *Mutations M1, M2.*
3. **La liste explique le solde.** Pour le montage de l'AC 2 : Σ des `amountDue` de `openInvoices` = `balance.total` ;
   Σ des `amountDue` des factures `overdue`, `partialOverdue` = `overdueTotal` ; Σ des `amountDue` des autres = `balance.notDue`.
   *Mutation M3 (un statut d'échéance décalé d'un jour).*
4. **La chronologie aboutit au solde (D8).** Pour le même montage : le solde courant de la ligne **la plus récente** égale
   `balance.total` ; le sens `asc` rend la séquence exactement inverse (mêmes `runningBalance` par pièce) ; la première
   ligne d'une page 2 (`offset=N`) porte le solde courant qu'elle a sur la chronologie entière (non un solde repartant de
   zéro). *Mutations M4, M5.*
5. **Chronologie : natures et signes (D8).** Un client dont l'histoire contient : une facture, un règlement partiel, un
   deuxième règlement qui la solde, une facture avec **solde d'un reste** (`writeOff`, nature `discount`), une facture
   **annulée par un avoir** (lignes `invoice` puis `creditNote`, net nul), une facture avec **deux rappels** (niveaux 1 et
   2) dont un **annulé**, et un brouillon. La chronologie rend exactement : `invoice` `+TTC`, `settlement` et `writeOff`
   `−amount`, `creditNote` `−TTC`, `reminder` sans `amount` avec `feeAmount` et `levelNumber` et **sans effet sur le solde
   courant** ; le rappel annulé et le brouillon **absents** ; le numéro de l'avoir pour `creditNote`, la nature du solde
   (`writeOffNature`) pour `writeOff`. *Mutations M6, M7.*
6. **Ordre à date égale (D8).** Facture, règlement et avoir datés du même jour : l'ordre est `invoice`, `creditNote`,
   `settlement`, `writeOff`, `reminder`, puis identifiant ; test **de la fonction pure** `build_chronology` (permutation
   des lignes d'entrée : même sortie) **et** de la route. Un règlement du jour d'émission n'a jamais un solde courant
   inférieur à zéro à cause de l'ordre (il passe après sa facture).
7. **Statuts et jours de retard (D6).** Cinq factures : `unpaid` (aucun règlement, échéance demain), `overdue` (échue hier :
   `daysOverdue = 1`), `partial` (règlement, échéance demain), `partialOverdue` (règlement, échue il y a 73 jours :
   `daysOverdue = 73`), `feesDue` (payée, deux rappels, frais non encaissés > 0, reste dû 0). Échéance **aujourd'hui** :
   non échue (`due_date < today`, comme `is_invoice_overdue`), `daysOverdue = null`. Échéance **absente** : jamais échue.
   *Mutations M3, M8.*
8. **Frais de rappel (D3, D4).** `unpaidFees` de chaque facture égale `unpaid_fees_joined` (et la fiche de facture :
   `GET /invoices/{id}` → `unpaidReminderFees`) ; avec deux niveaux de rappel, le **dernier rappel non annulé de chaque
   niveau** compte (D28 de #401), un rappel ré-émis à frais réduits compte une fois ; la part de frais **déjà encaissée**
   par un règlement est déduite ; `unpaidFees` du compte = Σ ; `totalToClaim` = `balance.total + unpaidFees` ; **le solde
   n'inclut jamais les frais** (`balance.total` inchangé quand on ajoute un rappel). *Mutations M9, M10.*
9. **Facture payée avec frais dus (D4).** Une facture payée (`paid_at` posé, reste dû 0) dont `unpaidFees > 0` figure à
   `openInvoices` au statut `feesDue`, `amountDue = "0.0000"` ; une facture payée dont les frais sont **entièrement
   encaissés** ou **sans rappel** n'y figure pas ; `balance.total` n'en change pas. *Mutation M11.*
10. **Pagination (D10).** Une chronologie de 120 pièces : `limit` défaut 50 (rend 50 lignes, `total = 120`) ; `limit=0`
    ramené à 1, `limit=500` ramené à 200, `offset=-3` ramené à 0, `offset=500` rend `items = []` avec `total = 120` ;
    `order=desc` par défaut ; `order=zzz` → `400 VALIDATION_ERROR`. `openInvoices` n'est pas paginée (60 factures ouvertes,
    60 lignes).
11. **Contact : 404, 200 (D11).** Contact **absent** → `404 NOT_FOUND` ; contact **d'une autre société** (même
    identifiant numérique côté test) → `404`, **corps identique** à celui du contact absent (aucune fuite) ; contact
    **non client** avec une facture validée → `200`, `isClient = false`, solde et liste fidèles ; contact **archivé** →
    `200` ; contact client **sans aucune facture** → `200`, `balance` à zéro, `openInvoices = []`, `chronology.items = []`,
    `total = 0`. Le contact est lu **avant** toute autre lecture : le test de service (`services_motif.rs`) le prouve par
    un contact absent qui rend `NotFound` sans qu'aucune facture ne soit lue (mode de preuve au choix du développement,
    cité au Dev Agent Record).
12. **Isolement de société.** Deux sociétés, deux clients de **même nom** et d'**identifiants de factures** imbriqués ;
    le compte d'un client ne lit ni facture, ni règlement, ni avoir, ni rappel de l'autre société, **y compris** les frais
    (`UNPAID_FEES_JOIN_SQL` n'est pas scopée par société : la jointure se fait sur une facture déjà scopée, `invoice_reminders.rs:87`).
    Un test d'IDOR sur le modèle de `idor_multi_tenant_e2e.rs` : le jeton de la société A, l'identifiant d'un contact de B →
    `404`. *Mutation M12.*
13. **Droits (D12).** `Consultation`, `Comptable`, `Admin` : `200` ; clé d'API `read` : `200` ; clé `read` d'une autre
    société : `404` ; sans jeton : `401`. L'exigence `EXIGENCE_COMPTE_CLIENT` est `Consultation` / `portee_mcp: None` ;
    **le MCP ne la sert pas** (test de refus du service avec une portée MCP : refusé avant la lecture, **motif R7 de
    `services_motif.rs`** : refus, contrôle positif, exécution sur une `Lecture` en lecture seule).
14. **Lecture seule, sans trace (D12).** Après un `GET` : aucune ligne nouvelle à `audit_log`, aucune écriture (le test
    de `services_motif` tourne le service sur une `Lecture` `READ ONLY`). Garde lexicale : le service n'emploie `pool`
    qu'à lire (R4, R8).
15. **Montants (D14).** Les créances à **quatre** décimales (`"50.0000"`), les frais à **deux** (`"20.00"`) ; un
    `rounding_amount` d'arrondi à 5 centimes figure dans le TTC et le reste dû (le TTC de la route = `total_ttc` de la
    fiche de facture) ; `garde arrondi_centime_garde.rs` verte sans nouvelle entrée (aucun `{:.2}` sur un `Decimal`).
16. **Date du jour (D5).** Le service prend la date de l'horloge de la `Lecture` ; avec l'horloge de test à 23 h 30 UTC
    la veille de l'échéance, `asOf` est le jour **suisse** (le lendemain UTC) et la facture est échue d'un jour ;
    **aucune** famille de la garde `date_du_jour_garde.rs` (1 à 4) ne gagne de site (`jour_suisse(sent_at.and_utc())` pour
    la date d'un rappel, jamais `.date()` sur un instant).
17. **Non-régression de la balance âgée.** Tous les tests existants de `crates/kesh-report/tests/aged_receivables.rs`,
    de `reports_e2e.rs` (balance âgée, export CSV) et de `services_motif.rs` (traces `report.generated`) restent verts
    **sans retouche**. L'export CSV de la balance âgée reste identique à l'octet sur un jeu figé.
18. **Documentation de l'API.** `docs/api-external.md` gagne la section de la route (contrat, erreurs, droits, jamais
    servie au MCP, sans trace) ; la table de `services/mod.rs` (§ « Le résumé d'un compte ») gagne sa ligne ; le décompte
    des routes de la garde `audit_route_registry.rs` ne bouge pas (lecture : la garde ne compte que les routes
    mutantes) — **à vérifier**, le décompte de `lib.rs` se recompte.

## Tâches

- [ ] **T0 — Base.** Branche `story/72-1-fiche-compte-client` depuis `epic/72-comptes-clients` ; `gh issue view 2083`
  (lecture seule) ; relire les lignes citées et noter tout écart au Dev Agent Record ; relire `invoice_exigibility_date`
  (D7), la sérialisation JSON d'un `Decimal` de la balance âgée (quatre décimales, D14), et le champ `sent_at` (UTC,
  `and_utc()`) ; **grep du symptôme** : `rg "aged_receivables::generate"` pour recenser les appelants que le refactor de
  D1 touche (`services/rapports.rs`, le CSV, le MCP éventuel).
- [ ] **T1 — Tests rouges d'abord** (commit à part, sortie rouge citée au Dev Agent Record) :
  - `crates/kesh-report/tests/aged_receivables.rs` : AC 1 (échec de compilation : la fonction n'existe pas) ;
  - `crates/kesh-db/src/repositories/customer_accounts.rs`, module `tests` : AC 6 (fonction pure, permutations), AC 4
    (sens inverse, solde par pièce) ;
  - `crates/kesh-db/tests/customer_accounts.rs` (nouveau, `sqlx::test`) : AC 3, 5, 8, 9, 12 sur le dépôt ;
  - `crates/kesh-api/tests/customer_account_e2e.rs` (nouveau, sur le modèle de `account_summary_e2e.rs`) : AC 2, 4, 7, 10,
    11, 13, 14, 15, 16 ;
  - `crates/kesh-api/tests/services_motif.rs` : le motif R7 du nouveau service (AC 13, 14) ;
  - le **rouge** de chaque test est attendu (route absente → `404` de routage, fonctions absentes → compilation).
- [ ] **T2 — `kesh-db`** : constante `OPEN_RECEIVABLE_INVOICE_SQL` (D2) à côté de `INVOICE_AMOUNT_DUE_DERIVED_SQL` ;
  dépôt `customer_accounts.rs` : `open_invoices(pool, company, contact)` (D4, D7), `chronology_rows(pool, company,
  contact)` (factures, règlements, avoirs, rappels ; D8), `build_chronology` pure (D9), types de ligne ; `mod.rs` ;
  doc-comments (`///`) qui disent les invariants (D3, D8).
- [ ] **T3 — `kesh-report`** (D1) : `generate_for_contact` ; la requête devient une fonction privée à filtre
  facultatif ; `generate` délègue ; le prédicat lit la constante de T2 ; doc-comments mis à jour ; **aucun** changement
  de comportement de `generate` (AC 17).
- [ ] **T4 — `kesh-api`** : `services/comptes_clients.rs` (exigence, demande, assemblage ; `jour_suisse` pour les
  rappels ; `is_invoice_overdue` pour les statuts) ; `services/mod.rs` (déclaration, ligne de la table) ; handler dans
  `routes/contacts.rs` ; route dans `authenticated_routes` (`lib.rs`, à côté de `contacts/{id}/persons`, ligne 1345) ;
  `docs/api-external.md` (AC 18).
- [ ] **T5 — Tests verts.** Les rouges de T1 verts ; gate ciblé : `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo nextest run -E 'binary(aged_receivables) | binary(customer_accounts) |
  binary(customer_account_e2e) | binary(services_motif)'`. **Exception `kesh-db`** de CLAUDE.md : un dépôt de `kesh-db`
  est touché, **gate complet** (`scripts/gate-ci.sh`) avant tout push et avant `done`, base remise à zéro d'abord.
- [ ] **T6 — Mutations** (§ suivant), chacune jouée sur le code vert, constatée rouge, puis le fichier **touché** après
  restauration (`touch`, cargo garde sinon le binaire muté).
- [ ] **T7 — Manuel et documentation.** Voir § *Manuel* : `docs/api-external.md` ici ; les règles M1 à M9 sont **portées à la
  72-2**, qui écrit le chapitre « Compte client » du manuel utilisateur (story qui livre l'écran) ; le story de la 72-2 les
  reprend dans sa tâche « manuel » et sa validation les vérifie une à une. Aucun PDF commité dans la branche d'epic.
- [ ] **T8 — Propagation.** Après les patchs de revue : grep de la valeur (`\b50\b`, `\b200\b`, `unpaidFees`, `totalToClaim`,
  `partialOverdue`, `feesDue`) sur code, fiche, `api-external.md`, i18n des quatre locales (aucune clé ajoutée ici),
  manuels.
- [ ] **T9 — Compte rendu.** Dev Agent Record : rouges cités, mutations (avec leur sort), gates (avec leurs décomptes
  **recomptés** depuis la source, périmètre écrit), anomalies de T0, **Change Log** final (une entrée).

## Mutations à jouer

| N° | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | Le compte lit son prédicat « ouverte » sans `paid_at IS NULL` | AC 2 (facture payée comptée) |
| M2 | Le filtre `c.id = ?` de `generate_for_contact` retiré (tous les contacts sommés) | AC 1, AC 2 |
| M3 | `daysOverdue` / échéance : `<` remplacé par `<=` dans le statut (échéance du jour échue) | AC 3, AC 7 |
| M4 | Le solde courant calculé sur la **page** et non sur la chronologie entière | AC 4 (page 2) |
| M5 | Le sens `asc` rend la séquence sans recalculer les soldes par pièce | AC 4 |
| M6 | Un `reminder` ajouté au solde courant (`+feeAmount`) | AC 5, AC 8 |
| M7 | Le signe d'un `settlement` inversé, ou l'avoir compté en `+` | AC 5 |
| M8 | `partial` l'emporte sur `partialOverdue` (la règle d'avant Q6) | AC 7 |
| M9 | Les frais lus de **tous** les rappels (plus du dernier de chaque niveau) | AC 8 |
| M10 | Les frais non déduits de la part déjà encaissée (`fee_amount` des règlements ignoré) | AC 8 |
| M11 | La liste ne garde que les factures à reste dû non nul (D4 retiré) | AC 9 |
| M12 | `UNPAID_FEES_JOIN_SQL` joint sans lien de société (ou le contact lu hors société) | AC 12 |
| M13 | L'ordre à date égale : `settlement` avant `invoice` | AC 6 |
| M14 | `limit` non borné par le haut | AC 10 |

*Équivalentes possibles à constater (à lire, non à supposer)* : l'ordre d'identifiant à égalité complète (identifiants
uniques dans une nature) ; l'arrondi du `overdueTotal` (somme exacte de décimales).

## Manuel (règles visibles, à écrire)

Ce que cette story rend vrai et que l'utilisateur voudra savoir ; **api-external.md ici**, **chapitre « Compte client » du
manuel utilisateur à la 72-2** (liste reprise par sa fiche, vérifiée par sa validation) :

- **M1.** Ce qu'est le solde d'un client : la somme des restes dus de ses factures validées non payées, **égale à sa ligne
  de la balance âgée** ; ce qui n'y figure pas (une écriture saisie à la main au compte débiteurs ; les frais de rappel).
- **M2.** Le montant à réclamer = le solde + les frais de rappel non encaissés ; les frais sont **hors des livres** tant
  qu'ils ne sont pas encaissés.
- **M3.** Les cinq statuts d'une facture ouverte et leur définition, dont « partiellement payée · en retard (n jours) » ;
  « payée, frais de rappel dus » ; échéance du jour : non échue ; sans échéance : jamais en retard.
- **M4.** Les tranches (non échu, 1-30, 31-60, 61-90, plus de 90 jours) et le « en retard » = tout ce qui est échu.
- **M5.** La chronologie : ce qu'elle liste (factures, avoirs, règlements, soldes d'un reste, rappels), ce qu'elle ne liste
  pas (brouillons, rappels annulés), l'ordre à date égale, et que les rappels n'y changent pas le solde.
- **M6.** Le solde courant se calcule sur **toute** l'histoire, quelle que soit la page lue.
- **M7.** Le compte est **celui du jour** ; aucune date au choix ; un règlement daté d'avance compte déjà.
- **M8.** Qui peut le lire : tous les rôles ; un contact qui n'est plus (ou pas) un client se lit aussi ; le serveur MCP
  ne le sert pas.
- **M9.** Les frais d'une facture déjà payée comptent dans le montant à réclamer.

## Hors périmètre (angles morts assumés)

- **Le relevé de compte, le plafond de crédit, le blocage d'un client** : Epic 105 (décisions de Guy du 2026-12-12) ; la
  route de cette story est la source de l'encours de Q11 (reste dû + frais non encaissés), qu'il lira.
- **La répartition d'un paiement** : 72-3 ; l'écran : 72-2 et 72-4 ; la QRR du relevé : 105-2.
- **Le solde créditeur d'un client** (trop-perçus #1804, avoir partiel #471, report du moins-payé #2055) : n'existe pas
  en données ; le solde ne descend sous zéro que par un trop-perçu **hérité** (le reste dû négatif de la balance âgée,
  inclus tel quel).
- **Le compte fournisseur miroir** (Q9) : plus tard.
- **Une écriture saisie à la main au compte débiteurs** (solde d'ouverture, journal) : hors du solde, comme à la balance
  âgée (R13) ; **donnée héritée incohérente** (facture marquée payée à reste dû non nul, antérieure à la 0.12.1) : le
  dernier solde courant peut alors s'écarter de `balance.total` ; le solde du compte, qui est celui de la balance âgée,
  fait foi. Cas rare qui ne fausse pas les livres : **écrit au manuel (M1, une phrase), non codé** (CLAUDE.md, *Les cas
  rares s'écrivent*, décision de Guy du 2026-12-04).
- **Un centime d'écart d'affichage** : le total (somme des restes dus **bruts**, arrondi à l'affichage) peut différer d'un
  centime de la somme des restes dus **arrondis un à un** d'une liste, quand un reste dû brut a une demi-décimale (le
  reste dû n'est jamais arrondi avant sommation, `amount_due_to_centime`). Cas rare, sans effet sur les livres : écrit au
  manuel (M1), non codé.
- **Une facture ouverte sans contact client déclaré** n'est pas un défaut (D11).
- **La liste des factures ouvertes non paginée** : un client qui en a plusieurs centaines n'est pas le cas visé ; la
  chronologie, elle, est paginée. Si le cas gêne à l'usage : issue.
- **Les frais d'une facture annulée par un avoir** : non listés (la facture n'est pas validée). Les frais d'un rappel
  restent hors des livres (D27) ; T0 vérifie ce que fait la fiche de facture d'un avoir ; si une règle y existe, elle
  s'applique, sinon l'angle mort reste écrit.
- **L'accès par le serveur MCP** : décision à part (D12), sans issue tant que Guy ne la demande pas.
- **Un export CSV du compte** : non demandé ; l'échéancier a le sien (Comptable+).

## Questions pour Guy

*Chacune porte ma recommandation ; la fiche suit la recommandation tant que Guy n'a pas répondu, et un autre choix ne
change que la route (jamais une migration).*

1. **Q1 — Un contact qui n'est pas client : refuser ou lire ?** Un contact dont la case « client » est décochée, mais qui
   a des factures impayées : la route (D11) **lit son compte** et rend `isClient: false`. *Recommandation : ne pas refuser*
   (un client dont on décoche la case peut encore devoir de l'argent ; un refus le cacherait). Variante : `409` avec un code
   constant. L'écran (72-2) peut, lui, ne proposer le lien que pour les clients.
2. **Q2 — Les frais de rappel d'une facture déjà payée comptent-ils dans ce que le client doit ?** Aujourd'hui une facture
   « Payée, frais de rappel dus » (#1809) existe. *Recommandation : oui* (D4) : la facture figure à la liste (statut
   `feesDue`), les frais entrent dans `unpaidFees` et le montant à réclamer, **jamais** dans le solde ; sans cela, un client
   qui ne doit plus que des frais aurait un compte à zéro. Variante : ne compter que les frais des factures ouvertes.
3. **Q3 — La référence QR de la facture, au compte client ?** Le CR (#2083) cite « référence » parmi les champs d'une
   facture ouverte. *Recommandation : pas de référence QR* (D15) : elle dépend du réglage actuel du compte principal et ne
   sert pas à lire un compte ; le numéro de facture suffit, et un champ **facultatif** peut s'ajouter plus tard sans rien
   casser. Variante : la servir (`null` sans QR-IBAN), construite par `build_kesh_qrr` de la 72-0.

## Recoupements

- **72-2** (écran) lit cette route ; elle attend la fusion de la 72-1 dans la branche d'epic (ordre de l'epic) et reprend la
  liste M1 à M9 pour le manuel.
- **72-3** (imputation répartie, dépend de #2050) : lit l'ordre d'imputation de D7 ; **aucun fichier commun** avec cette
  story (`grouped_settlements.rs`, `reconciliation.rs`).
- **Epic 105** : lira `balance`, `unpaidFees` et `openInvoices` pour l'encours (Q11) ; D2 et D1 rendent cet encours
  concordant à la balance âgée.
- **#1984** (filtre par paiement de la liste des factures, v0.27.0) : fichiers voisins, `routes/invoices.rs` et
  `PaymentStatusFilter` ; **lecture seule** pour cette story (la fonction `is_invoice_overdue` n'y est pas modifiée).
  Si #1984 arrive avant dans `main`, le second arrivé reprend.
- **Epic 103** (modules activables, v0.28.0) : la route se rangera dans le module « Facturation clients » (garde de
  couverture des routes) ; le premier arrivé le dit à l'autre.
- **Epics 81 à 83 (TVA), 85, 104 de Beat** : aucun fichier commun. `kesh-report/src/aged_receivables.rs` entre dans la liste des
  fichiers de l'Epic 72 (déclaration à ajouter à la section « Modules et fichiers touchés » du fichier d'epic, à la
  fusion), **non déclaré au kickoff** : à annoncer à l'agent de Beat par le message de synchronisation.
- **Règle de splitting** : trois modules de production (`kesh-db`, `kesh-report`, `kesh-api`), loin de la borne de cinq ;
  aucun recyclage de défauts à signaler. Pas de dérogation.

## Notes de version (pour le CHANGELOG)

- **Ajouté** — `GET /api/v1/contacts/{id}/account` : le compte d'un client en une réponse. Ce qu'il doit en tout (le
  même solde que la balance âgée, ventilé non échu / en retard et par tranche d'ancienneté), ses factures ouvertes avec
  leur état de paiement (non payée, en retard, partiellement payée, partiellement payée et en retard, payée avec frais
  de rappel dus), les frais de rappel non encaissés à part (hors des livres) et le montant à réclamer, puis la suite de ses
  factures, règlements, soldes d'un reste, avoirs et rappels avec un solde courant, paginée. Lecture seule, ouverte à tous
  les rôles, sans trace au journal d'audit, jamais servie au serveur MCP. Aucune migration. (#2083)

## Dev Notes

- **Ce qui doit rester** : la balance âgée au bit près (AC 17) — son comportement, ses tranches, son `HAVING`, sa trace,
  son export CSV ; le reste dû (`INVOICE_AMOUNT_DUE_DERIVED_SQL`), jamais arrondi avant sommation ; les frais lus par
  `UNPAID_FEES_JOIN_SQL`, **non scopée par société** (D4/AC 12 : la jointure se fait sur une facture déjà scopée).
- **Ordre du service** : `acces.exiger` ; contact lu et scopé (404) ; `as_of` ; **puis** les lectures. Le service ne reçoit ni
  `AppState` ni type d'Axum (R1).
- **Pureté** : `build_chronology` n'a aucune I/O ; il reçoit des lignes déjà lues (TTC, règlements, avoirs, rappels) et
  l'`as_of` n'y entre pas (les pièces ne sont pas filtrées par date).
- **Sérialisation** : réemployer les types `AgedBucket` (renames explicites, `kesh-report`) ; ne pas dupliquer ses champs.
- **Recompter** : tout décompte écrit au Dev Agent Record (tests, mutations, routes de `lib.rs`) se recompte depuis la
  source, avec son périmètre.

### Références

- `crates/kesh-report/src/aged_receivables.rs:1-30`, `:53-77`, `:106-155`.
- `crates/kesh-db/src/repositories/invoice_settlements.rs:36-153`, `:170`, `:585`, `:633`.
- `crates/kesh-db/src/repositories/invoice_reminders.rs:87-124`, `:198`, `:268`.
- `crates/kesh-db/src/repositories/invoices.rs:270-281`, `:1066`.
- `crates/kesh-db/src/repositories/credit_notes.rs:429-448`, `:846`.
- `crates/kesh-db/src/repositories/reconciliation.rs:421-426`.
- `crates/kesh-api/src/lib.rs:1342-1347`, `:1581` ; `crates/kesh-api/src/routes/invoices.rs:365` ;
  `crates/kesh-api/src/services/{mod.rs:34-90,rapports.rs:985,1153,carnet.rs,poignees.rs:62}`.
- `crates/kesh-api/tests/{account_summary_e2e.rs,services_motif.rs:1454,date_du_jour_garde.rs,arrondi_centime_garde.rs}`.
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md`, sections « Décisions de Guy du 2026-12-12 », « Lancement
  de l'Epic 72 », R13, Q6, Q8, Q11.

## Change Log

- 2026-12-13 — Fiche créée (Opus 5.5), `drafted` ; validation à partir de la P1 (première passe complète, ni ciblée ni
  Haiku), lancée par l'orchestrateur. Trois questions pour Guy (Q1 à Q3), recommandations suivies par défaut.

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### File List
