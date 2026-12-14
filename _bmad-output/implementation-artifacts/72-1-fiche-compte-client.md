# Story 72-1-fiche-compte-client : la route du compte d'un client

Status: done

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
| Frais de rappel non encaissés | `UNPAID_FEES_JOIN_SQL` (alias `uf`, colonne `unpaid_fees`) : `max(0, F − Σ fee_amount)`, `F` = frais du dernier rappel non annulé de chaque niveau ; **hors des livres** ; **une facture payée peut en porter** (libellé « frais de rappel dus », #1809) | `repositories/invoice_reminders.rs:87`, `:116` (`unpaid_fees_joined`, au centime), `:198` |
| Rappels (lignes) | `invoice_reminders` : `level_number`, `fee_amount`, `sent_at` (instant), `channel`, `cancelled_at` | `entities/invoice_reminder.rs:50-73` |
| « En retard » | `is_invoice_overdue(status, paid_at, due_date, today)` = `validated ∧ non payée ∧ due_date < today` | `crates/kesh-api/src/routes/invoices.rs:365` |
| Contact client | drapeaux `is_client` / `is_supplier` indépendants (un contact peut être les deux, ou aucun) ; `active` (archivé = `false`) | `crates/kesh-db/src/entities/contact.rs:181-182`, `:208` |
| Lecture d'un contact scopé société | `contacts::find_by_id_in_company` ; absent ou d'une autre société → `NotFound` (404 sans fuite d'existence) | `crates/kesh-db/src/repositories/contacts.rs:351` ; `services/carnet.rs` (`detail`) |
| Date du jour | `Lecture::aujourd_hui()` (Zurich, horloge de l'état) ; jour d'un instant enregistré : `kesh_core::horloge::jour_suisse` | `services/poignees.rs:62` ; `crates/kesh-core/src/horloge.rs:65` |
| Motif de service | `acces.exiger(EXIGENCE)` en première instruction, `Lecture` seule, lecture **sans trace** rendue directement (R5) ; précédent : `rapports::resume_compte` (`Consultation` / jamais servi au MCP) | `services/mod.rs:34-90`, `services/rapports.rs:1170` |

### Ce qui n'existe pas

- **Aucune vue par client** : ni dépôt, ni route, ni écran. Les plus proches : l'échéancier filtré par `contactId`
  (`GET /invoices/due-dates`, `due_dates_summary`, `invoices.rs:1066`) donne les factures ouvertes et deux totaux, sans
  ventilation par tranche ni chronologie ; la balance âgée donne le solde de **tous** les clients.
- **Le rôle de client n'est pas un état** : rien n'empêche aujourd'hui une facture sur un contact dont `is_client` est
  faux (l'indicateur se décoche après coup ; la story 72-6 refusera de le décocher, Q1).

## Décisions de la fiche

- **D1 — Une seule source du solde : la balance âgée, lue pour un seul contact.** Le solde et sa ventilation du compte
  **sont** les six montants de `AgedBucket` du contact, rendus par **la même fonction** que la balance âgée. Pour cela,
  `kesh-report` gagne `generate_for_contact(pool, company_id, contact_id, as_of) -> AgedBucket` ; `generate` et
  `generate_for_contact` passent par **une seule requête construite par une fonction privée** qui prend un filtre
  facultatif `AND c.id = ?` (le `HAVING` et les tranches ne se recopient pas). Aucun `SUM` du compte client ne recalcule
  une tranche ou un total : **« pas de calcul parallèle »**. Un contact sans reste dû non nul n'a pas de ligne dans la balance
  âgée : `generate_for_contact` rend alors un `AgedBucket` **à zéro** (le compte d'un client à jour montre zéro, il ne
  disparaît pas).
- **D2 — Le prédicat « facture ouverte » s'écrit une fois, et tous ses sites sont inventoriés.** Une constante nouvelle de
  `kesh-db`, `OPEN_RECEIVABLE_INVOICE_SQL = "i.status = 'validated' AND i.paid_at IS NULL"`, vit **à un seul endroit** :
  `crates/kesh-db/src/repositories/invoices.rs`, à côté de `INVOICE_TTC_DERIVED_SQL`, lue par le chemin `kesh_db::repositories::invoices::` sans réexportation (elle ne
  va **pas** dans `invoice_settlements.rs`, que l'epic déclare en lecture seule). Elle est lue par la balance âgée
  (`aged_receivables.rs:151`), par la liste des factures ouvertes du compte (D4) et par l'échéancier (`invoices.rs:1100`). **Inventaire
  clos** des sites qui récrivent le prédicat « ouverte » (sortie de `grep -rn "paid_at IS NULL" crates/*/src/*` au
  `e52e621bb`, sept lignes de code (treize avec les commentaires), la balance âgée comprise ; `routes/reconciliation.rs:3286` parle déjà de « cinq sites »)
  :

  | Site | Sort |
  |---|---|
  | `aged_receivables.rs:151` (balance âgée) | **repris** par la constante (T3) |
  | `invoices.rs:1100` (`due_dates_summary` : `unpaid_total`, `overdue_total` par client ; la 72-2 y met un lien vers le compte) | **repris** par la constante (T2), et confronté à la balance par l'AC 19 |
  | `invoices.rs:439` (filtre « non payées » de la liste des factures) | **laissé en l'état** : son texte est déjà identique à la constante ; bloc `match query.payment_status` de #1984, hors du solde par client |
  | `invoices.rs:449` (filtre « en retard » de la liste) | **laissé en l'état** : même motif (texte identique, suivi de `AND i.due_date < ?`) |
  | `dunning_eligibility.rs:101` (éligibilité au rappel : ajoute `dunning_paused_at IS NULL`, `due_date IS NOT NULL`) | **laissé en l'état** : prédicat d'un autre sujet (le rappel), conditions propres qui ne se composent pas avec la constante sans refonte ; hors des trois modules visés |
  | `reconciliation.rs:797` (candidates du rapprochement : ajoute `journal_entry_id`, date, ancrage de paiement) | **laissé en l'état** : fichier de la 72-3 et de l'Epic 101, conflits de texte assurés ; il rend un reste dû par facture, non un solde par client |
  | `reconciliation_group_candidates.rs:223` (candidates du règlement groupé : mêmes conditions) | **laissé en l'état** : même motif (Epic 101, #2050) |

  Les cinq sites laissés ne calculent aucun solde par client : aucun ne peut s'écarter du compte. Les deux de
  `invoices.rs` (`:439`, `:449`) ont déjà le texte de la constante : les laisser ne change aucun comportement, et le
  bloc qui les porte (`:433-451`, avec son complément `:436`, `paid_at IS NOT NULL`, filtre « payées ») reste en lecture
  seule pour #1984. Si l'un des cinq change un jour de définition de « ouverte », la constante et un grep de
  `paid_at IS NULL` le diront ; **angle mort assumé**, non codé. La constante est donc lue par les trois lectures qui
  calculent un solde par client : la balance âgée, la liste du compte (D4) et l'échéancier (`due_dates_summary`). Les
  deux sites repris sont dans `kesh-db` et `kesh-report`, déjà dans le périmètre : aucun module de plus.
- **D3 — Le solde est une créance, les frais en sont à part.** `balance` = restes dus des factures validées non payées
  (R13 du cadrage : une écriture saisie à la main au compte débiteurs n'y figure pas, comme à la balance âgée). Les
  **frais de rappel non encaissés** sont **hors des livres** (D27 de #401) : ils se totalisent à part (`unpaidFees`) et
  s'ajoutent au **montant à réclamer** (`totalToClaim` = `balance.total + unpaidFees`), jamais au solde. Ils se lisent à
  la **même source** que la fiche de facture (`UNPAID_FEES_JOIN_SQL`, au centime), **sans second calcul ni copie**.
- **D4 — Les frais d'une facture déjà payée comptent** (Q2, **acceptée par Guy le 2026-12-13**). `openInvoices` porte les
  factures **validées** dont le reste dû est non nul **ou** dont les frais non encaissés sont non nuls. Une facture payée
  dont des frais restent dus (libellé « frais de rappel dus ») y figure donc, au statut `feesDue` ; sans cela, le montant
  à réclamer d'un client qui ne doit plus que des frais serait faux. **`WHERE` exact de la liste** (la constante de D2
  seule ne suffit pas, puisqu'une payée y figure) :
  `i.company_id = ? AND i.contact_id = ? AND ( ({OPEN_RECEIVABLE_INVOICE_SQL} AND {INVOICE_AMOUNT_DUE_DERIVED_SQL} <> 0)
  OR (i.status = 'validated' AND COALESCE(uf.unpaid_fees, 0) > 0) )`, sur les mêmes tables dérivées que la balance
  (`amount_due_derived_joins()` et `UNPAID_FEES_JOIN_SQL`). **`amountDue` d'une ligne** : le reste dû **calculé** pour une
  facture ouverte ; **forcé à `"0.0000"`** pour une facture payée (`paid_at` posé), quel que soit son reste dû calculé,
  puisque la balance âgée l'ignore (sans cela, Σ `amountDue` s'écarterait de `balance.total`). Une facture payée
  héritée, à reste dû non nul **et sans frais**, n'entre pas dans la liste (AC 3).
- **D5 — La date du compte est celle du jour, jamais une date au choix.** Comme la balance âgée, la route lit
  `lecture.aujourd_hui()` (Zurich) ; **pas de paramètre `asOf`** : les règlements ne sont pas filtrés par date, un solde
  « à une date passée » serait faux (Q8 de Guy, 2026-12-12 : pas de relevé antidaté). La réponse porte `asOf`. **Le
  service lit lui-même `lecture.aujourd_hui()`**, après avoir lu le contact, comme `rapports::balance_agee`
  (`rapports.rs:991`) : la signature est `fn compte(acces, lecture, contact_id, demande)`, **sans paramètre `as_of`**. Les
  tests fixent l'horloge de la `Lecture`, jamais un paramètre. *Motif : la date se lit une fois, dans le service ; un
  paramètre `as_of` obligerait le handler à lire l'horloge, et le futur outil MCP (R1), qui appelle le service tel quel,
  hériterait d'une porte vers un compte antidaté, que Q8 refuse.*
- **D6 — Le statut d'une facture est dérivé côté serveur, en cinq valeurs.** `unpaid` (ouverte, aucun règlement, non
  échue), `overdue` (aucun règlement, échue), `partial` (réglée en partie, non échue), `partialOverdue` (réglée en partie
  **et** échue, la décision Q6 du 2026-12-12), `feesDue` (reste dû **rendu** nul **et** frais dus : une payée qui porte des frais, ou
  une ouverte à reste dû nul). **Le statut se lit sur le `amountDue` rendu, et une facture payée (`paid_at` posé) est
  toujours `feesDue`** : une payée héritée dont le reste dû calculé est non nul et qui porte des frais dus n'est donc
  jamais `partial` ni `partialOverdue`, avec un `amountDue` à zéro (même priorité que le frontend, qui donne la priorité
  à `paidAt`, `paymentStatusOf`, `invoice-helpers.ts:145`). Un **seul libellé**, « frais de rappel dus », sert `feesDue`, payée ou ouverte à reste dû nul : la réponse ne distingue pas
  les deux cas (R-M3). « Réglée en
  partie » = règlements > 0 **et** reste dû rendu ≠ 0 ; « échue » = `is_invoice_overdue` (une seule définition Rust, `routes/invoices.rs:365`). **Angle mort
  assumé** : le reste dû **négatif** hérité (trop-perçu d'avant la 0.12.1) reçoit le statut que la règle donne (`partial`
  ou `partialOverdue`, puisque règlements > 0 et reste dû ≠ 0), qui peut surprendre ; cas rare qui ne fausse pas les
  livres, écrit au manuel (R-M3), non codé. `daysOverdue` =
  `as_of − due_date` en jours (≥ 1) quand la facture est échue et que son statut est `overdue` ou `partialOverdue`,
  `null` sinon (le « (n jours) » de Q6) ; **`daysOverdue = null` pour `feesDue`**, même échue : il ne reste rien dû
  sur la facture, seulement des frais, et le statut ne dit pas de retard. Le frontend ne
  recalcule rien (même discipline que `isOverdue`, `invoice-helpers.ts:126-148`).
- **D7 — Les factures ouvertes se lisent dans l'ordre d'imputation, par la fonction qui le définit.** Le dépôt **réemploie
  `imputation_order`** (`reconciliation.rs:421-426`, art. 87 CO, générique sur `PayableDocument`) : la ligne de facture
  ouverte implémente `PayableDocument` (`document_id`, `document_date`, `due_date`) et la liste se trie en Rust par
  `imputation_order` ; à défaut, un tri SQL sur `INVOICE_EXIGIBILITY_DATE_SQL`. **Jamais un `COALESCE` recopié** : la date
  d'exigibilité est `max(date, échéance)` (`invoice_exigibility_date`, `reconciliation.rs:336-338`), et non « l'échéance, à
  défaut la date » ; les deux diffèrent pour une facture dont l'échéance précède la date (données d'avant #245). Puis date,
  puis identifiant, comme la fonction. La 72-3 imputera dans le même ordre, par la même fonction : les factures à reste
  dû non nul de la liste suivent l'ordre que la 72-3 emploiera, et ne peuvent pas diverger de l'imputation. **La liste
  montre aussi des factures payées à frais dus** (D4, `feesDue`) : l'imputation de la 72-3 ne les touche pas (une facture
  payée est refusée au règlement, `invoiceAlreadyPaid`). Cet ordre est une règle visible, écrite au manuel (R-M10).
  Aucune règle recopiée : T0 **lit** la fonction, il ne la reprend pas.
- **D8 — La chronologie : cinq natures, un solde courant.** Une ligne par pièce, du plus ancien au plus récent pour le
  calcul, rendue du plus récent au plus ancien par défaut (`order=desc`, `asc` admis) :

  | `kind` | Pièce | Date | Montant signé (`amount`) | Effet sur le solde |
  |---|---|---|---|---|
  | `invoice` | facture **validée**, ou **annulée par un avoir émis** | `i.date` | `+ TTC` | augmente |
  | `creditNote` | avoir émis | `cn.date` | `− TTC de l'avoir` | diminue |
  | `settlement` | règlement (virement, compte interne) | `settled_on` | `− amount` | diminue |
  | `writeOff` | solde d'un reste (escompte, frais bancaires, perte, arrondi) | `settled_on` | `− amount` | diminue |
  | `reminder` | rappel non annulé | `jour_suisse(sent_at)` | `null` ; `feeAmount` du rappel, `levelNumber` | **aucun** (hors des livres) |

  **La date d'un rappel est son jour suisse, calculée avant le tri** : `jour_suisse(sent_at.and_utc())` s'applique dans
  `chronology_rows` (`kesh-db`, qui dépend de `kesh-core` et emploie déjà `kesh_core::horloge`, `audit_log.rs:48`), de
  sorte que `build_chronology` reçoit les rappels **déjà datés** et les range selon ce jour, non selon le jour UTC.

  **Le solde courant** (`runningBalance`) est la somme signée des lignes jusqu'à elle comprise, dans l'ordre
  chronologique, **toutes pièces comprises, sans filtre de date** (comme le solde). **Ordre à date égale** :
  `invoice`, `creditNote`, `settlement`, `writeOff`, `reminder`, puis identifiant croissant ; `desc` rend exactement la
  séquence de `asc`, retournée, et chaque pièce garde son solde courant. Un règlement d'une facture ouverte datée du jour de son
  émission ne passe donc jamais avant elle. **Invariant** : le dernier solde courant (le plus récent) égale
  `balance.total`, sauf donnée héritée incohérente (angle mort, § Hors périmètre). Une facture annulée par avoir
  contribue `+TTC` puis `−TTC` : zéro. Les brouillons et les factures `cancelled` **sans** avoir émis n'y figurent pas.
  Un rappel annulé (`cancelled_at`) n'y figure pas.
  **Ce que la chronologie montre d'un règlement groupé ou d'un écart** (Q4, tranchée par Guy le 2026-12-13 :
  variante (a), une phrase au manuel, sans code) : une ligne de règlement porte la **part imputée à la facture**, c'est-à-dire, dans un règlement groupé
  (`grouped_settlements.rs:880`, `amount: m.raw_due`), **le reste dû entier**, et non le montant effectivement viré. L'écart
  (moins-payé, trop-perçu, arrondi) passe au compte choisi par une ligne d'écriture et **ne laisse aucune ligne
  `invoice_settlements`** : la chronologie ne le montre pas. Le solde, lui, reste juste (il est celui de la balance
  âgée). Aucun code : **écrit au manuel (R-M5)**. **Un règlement peut précéder sa facture** (la fenêtre du rapprochement
  admet `F ≤ D + 1`, `reconciliation.rs`) : la chronologie le montre avant elle, avec un solde courant négatif ; cas rare
  sans effet sur les livres, écrit au manuel (R-M5), non codé.
- **D9 — Le calcul de la chronologie est une fonction pure.** `kesh-db` expose `build_chronology(rows) -> Vec<Ligne>`
  (tri, solde courant, ordre), **sans I/O**, testée sans base ; le dépôt ne fait que lire les quatre ensembles de pièces
  du contact et dater les rappels (`jour_suisse`, D8), par **quatre lectures SQL** (factures avec TTC, règlements, avoirs avec TTC, rappels). Les factures et les
  avoirs réemploient `INVOICE_TTC_DERIVED_SQL` et `credit_note_ttc_sql!` : **aucun TTC recalculé**. `credit_note_ttc_sql!`
  exige la table dérivée `cl_ttc` de `credit_note_ttc_derived_sql!` (`invoice_settlements.rs:85`, prérequis que
  `INVOICE_CREDITED_DERIVED_JOIN_SQL` montre, lignes 120-125).
- **D10 — Pagination de la chronologie, liste des factures ouvertes entière.** `chronology` rend une page :
  `limit` (défaut **50**, bornes 1 à **200**, hors borne ramené, comme `services::carnet`), `offset` (≥ 0, négatif ramené à
  0), `total` (le nombre de lignes, avant pagination). `openInvoices` n'est **pas paginée** : elle explique le solde, qui
  doit se lire en entier (borne assumée : un client n'a pas des centaines de factures ouvertes ; § Hors périmètre). Le
  solde courant se calcule **sur toute la chronologie**, puis la page se découpe : la première ligne d'une page 2 porte le
  solde qu'elle a, pas un solde repartant de zéro.
- **D11 — Contact inconnu : 404 ; contact qui n'est pas (ou plus) un client : 200.** Le contact est lu **avant** toute
  autre lecture, scopé société : absent ou d'une autre société → `404 NOT_FOUND` (aucune fuite d'existence). Un contact dont
  `is_client` est faux **n'est pas refusé** : on lit son compte (vide s'il n'a aucune facture) et la réponse porte
  `contact.isClient` **tel qu'il est en base**. *Motif : un client dont on décoche la case peut encore devoir de l'argent ;
  refuser le cacherait.* **Q1, tranchée par Guy le 2026-12-13** : « un contact qui a des factures client doit rester un
  client ». Pour la 72-1, la route lit donc le compte de tout contact, client ou non. **La règle de refus est décidée et
  hors de la 72-1** : tant que le contact a des factures **validées** (brouillons exclus), la case « client » est grisée
  et le serveur refuse de la décocher ; aucune correction d'office des contacts existants. Elle est la **story 72-6**
  (`72-6-client-reste-client`) ; **non codée ici**, la 72-1 n'en dépend pas (voir § Recoupements).
- **D12 — Droits : tous les rôles, comme la balance âgée ; jamais servie au MCP ; sans trace.** Route en
  `authenticated_routes` (lecture, `Consultation` et plus, clés d'API `read` comprises). Exigence nommée
  `EXIGENCE_COMPTE_CLIENT { role_api: Consultation, portee_mcp: None }` (R3 de `services`) : **ouvrir le compte d'un client
  au serveur MCP est une décision à part**, comme pour `resume_compte` (D6 de la 74-4a). Cette exclusion n'est pas un
  argument de sécurité : **la même ligne par client est déjà servie au MCP** par la balance âgée (outil
  `kesh_balance_agee`, `EXIGENCES_BALANCE_AGEE.affichage.portee_mcp = Some(Portee::InvoicesRead)`, `rapports.rs:184`) ; le
  compte, nominatif et accompagné d'une chronologie, reste hors du MCP jusqu'à une décision de Guy. **Sans trace d'audit** : c'est une
  fiche qui s'ouvre d'un clic (précédent `carnet::detail`, `resume_compte`) ; la balance âgée, un **rapport**, trace. Aucune
  écriture sur ce chemin (R4).
- **D13 — Rien ne se crée, rien ne se propose.** La route lit et ne propose rien : la règle « un appariement automatique
  propose, il ne crée jamais » n'a pas d'objet ici (l'imputation proposée est la 72-3).
- **D14 — Montants.** Créances (`balance`, `total`, `settled`, `amountDue`, `amount`, `runningBalance`) : chaînes
  décimales **à quatre décimales**, comme la balance âgée et la fiche de facture (`"190.0000"`) — le même texte que
  `reports/aged-receivables`, ce que le test de concordance compare **au texte**. **Frais** (`unpaidFees`, `feeAmount`) :
  **deux décimales** (`at_centime`, comme `unpaidReminderFees`). `totalToClaim` : somme des deux, à quatre décimales.
  **Échelle fixée y compris à zéro** : `AgedBucket::zero()` vaut `Decimal::ZERO` (échelle 0, sérialisé `"0"`,
  `aged_receivables.rs:62-70`) et une somme vide de frais donne de même `"0"` ; le service les ramène à l'échelle
  (`rescale(4)` pour une créance, `rescale(2)` pour des frais) avant de sérialiser, pour que le client sans dette rende
  `"0.0000"` et `"0.00"` (AC 11, AC 15). Aucun
  `format!("{:.2}", …)` sur un `Decimal` (garde `arrondi_centime_garde.rs`). Un montant n'est jamais arrondi avant sommation.
- **D15 — La QRR n'est pas servie.** Le CR (#2083) et le cadrage listent « référence » parmi les champs d'une facture
  ouverte. **Cette fiche sert le numéro de facture et ne sert pas la référence QR** : elle dépend du réglage **actuel** du
  compte principal (QR-IBAN ou non, `invoice_pdf_service.rs:437-461`), qu'il faudrait relire pour chaque facture ; l'écran
  du compte n'en a pas l'usage (le paiement se rapproche à la facture ; Q1 de Guy, 2026-12-12 : pas de référence QR par
  ligne au relevé). Si Guy la veut, c'est un champ **facultatif ajouté** (`c`), construit par `build_kesh_qrr` (72-0).
  **Q3, acceptée par Guy le 2026-12-13 : pas de référence QR.**
- **D16 — Où vit le code.** Dépôt `crates/kesh-db/src/repositories/customer_accounts.rs` (lectures, `build_chronology`,
  tri par `imputation_order`) ; constante D2 dans `invoices.rs` ; `kesh-report::aged_receivables` (D1) ; service `crates/kesh-api/src/services/comptes_clients.rs`
  (`compte`, exigence, présentation de la demande, assemblage) ; handler dans `routes/contacts.rs` (présentation seule,
  R1 : le service ne reçoit ni `AppState` ni type d'Axum). Route `GET /api/v1/contacts/{id}/account`.
  **Aucune dépendance de crate nouvelle** (`kesh-api` compile déjà `kesh-report` et `kesh-db`).
- **D17 — Pas de migration.** Les lectures s'appuient sur les index existants (`idx_invoices_contact`,
  `idx_invoice_settlements_invoice`, `idx_credit_notes_contact`, `crates/kesh-db/migrations/20260416000001_invoices.sql:38`,
  `20260827000001_invoice_settlements.sql:67`, `20260627000001_credit_notes.sql:60`). *Migration breaking policy* : sans objet.
  Une route ajoutée est un ajout au contrat : **release `c`** (*Versions de l'API*).
- **D18 — Fichiers de production touchés** : `kesh-db` (`repositories/invoices.rs` : la constante et `due_dates_summary` ;
  `repositories/customer_accounts.rs`, neuf ; `repositories/mod.rs`, déclaration du dépôt entre `credit_notes` (ligne 23) et `dunning_eligibility` (ligne 24)) ; `kesh-report`
  (`aged_receivables.rs` ; `lib.rs`, réexport de `generate_for_contact` à côté de `generate as generate_aged_receivables`,
  lignes 48-49) ; `kesh-api` (`services/comptes_clients.rs`, neuf ; `services/mod.rs` ; `routes/contacts.rs` ; `lib.rs`).
  `routes/mod.rs` n'est pas touché : le handler va dans `contacts.rs`, module existant. `AgedBucket` gagne
  `PartialEq` (T3, AC 1).

## Le contrat de la route

`GET /api/v1/contacts/{id}/account?limit=&offset=&order=`

- **Chemin** : `id` = le contact (`i64`). **Requête** : `limit` (défaut 50, 1 à 200), `offset` (défaut 0), `order`
  (`desc` par défaut, ou `asc`) ; `order` autre → `400 VALIDATION_ERROR`. **Réponse `200`** (camelCase) :

```json
{
  "asOf": "2026-12-13",
  "contact": { "id": 7, "name": "Dupont SA", "clientNumber": "C-0007", "isClient": true, "isSupplier": false, "active": true },
  "balance": { "notDue": "400.0000", "days1To30": "100.0000", "days31To60": "0.0000", "days61To90": "50.0000", "daysOver90": "0.0000", "total": "550.0000" },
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
        "invoiceNumber": "F-2026-0031", "amount": "-250.0000", "feeAmount": null, "levelNumber": null,
        "writeOffNature": null, "runningBalance": "550.0000" }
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
    (identifiant de la pièce de sa nature), `invoiceId` (la facture que la pièce touche), `number` (**numéro de la pièce** :
    celui de la facture pour `invoice`, `settlement`, `writeOff` et `reminder` ; celui de l'**avoir** pour `creditNote`),
    `invoiceNumber` (**toujours le numéro de la facture touchée**, donc égal à `number` hors `creditNote` ; `null` seulement
    si la facture n'en a pas, typé `Option`), `amount` (signé,
    `null` pour `reminder`), `feeAmount` (rappel : frais du niveau ; règlement : part de frais encaissée par ce règlement,
    sinon `null`), `levelNumber` (rappel seulement), `writeOffNature` (la valeur **stockée, en snake_case**, comme
    `InvoiceSettlementResponse` : `discount`, `bank_fees`, `bad_debt`, `rounding` ; pour `writeOff` seulement, `null`
    ailleurs), `runningBalance`. `unpaidFees` et `balance` d'un compte sans dette : `"0.00"` et
    `"0.0000"` (D14).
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
montants inventés. Les AC 1 à 9, 19 et 20 portent la concordance et le calcul ; les AC 10 à 18, le contrat, l'isolement, les droits et la documentation.
**Une concordance ne se prouve qu'entre extracteurs distincts** (CLAUDE.md, *Inventorier les sites NON RÉSOLUS*) : les
AC 3, 4 et 19 confrontent la liste, la chronologie, l'échéancier et la balance âgée, qui ne partagent pas leur requête ; l'AC 2,
dont les deux côtés sortent de la même fonction (D1), ne prouve que la plomberie.*

1. **Un seul calcul du solde (D1).** `kesh_report::aged_receivables::generate_for_contact(pool, company, contact, as_of)`
   rend, pour chaque contact d'un montage de dix factures (non échue, 1-30, 31-60, 61-90, 90+ jours, aux frontières
   30/31, 60/61, 90/91 ; payée en partie ; échéance absente ; suspendue aux rappels), **exactement** la ligne de
   `generate(...)` pour ce contact (`==` sur `AgedBucket`, six champs). Un contact sans reste dû non nul rend un
   `AgedBucket` à zéro (la balance âgée n'a alors pas de ligne). *Rouge aujourd'hui : la fonction n'existe pas.*
2. **Plomberie de la route (filtre, texte, jour).** À travers la route (`GET /contacts/{id}/account`) : pour le même
   contact, le même jour (horloge de test fixée), `balance.total` et chacune des cinq tranches égalent, **au texte**, la
   ligne du contact de `GET /reports/aged-receivables`. **Ce test ne prouve pas la concordance** : `generate` et
   `generate_for_contact` sortent d'une même fonction (D1), donc les deux côtés partagent le prédicat ; il vérifie le
   filtre `c.id = ?`, le texte (quatre décimales) et le jour. La concordance est celle des AC 3, 4 et 19. Le montage
   est celui de l'AC 3. *Mutation M2.*
3. **La liste explique le solde, contre des valeurs écrites à la main.** Montage aux montants inventés : une facture **brouillon**, une **annulée par avoir**, une **payée à reste dû nul**, une **payée à reste dû non nul
   (donnée héritée, d'avant la 0.12.1, sans frais)**, une **d'une autre société**, une **d'un autre contact**, une
   **suspendue** aux rappels (incluse), une **sans lignes** (reste dû 0, hors de la liste), un **reste dû négatif hérité**
   (inclus, comme à la balance âgée), les cinq tranches, et, pour les statuts que ces égalités partagent, une facture
   **d'échéance du jour** (non échue), une **payée en partie non échue**, une **payée en partie échue** et une **sans
   échéance**. **Les totaux attendus sont écrits en littéraux dans le test**
   (calculés à la main, non lus d'une route) : `balance.total` et chaque tranche égalent ces littéraux **et** la ligne de
   `GET /reports/aged-receivables` ; Σ des `amountDue` de `openInvoices` = `balance.total` ; Σ des `amountDue` des factures
   `overdue`, `partialOverdue` = `overdueTotal` ; Σ des `amountDue` des autres = `balance.notDue`. La payée héritée est
   **absente** de la liste et du solde (le littéral change si l'on compte sa dette). Placé dans
   `customer_account_e2e.rs` (le statut, qui fonde ces égalités, se calcule dans le service). *Mutations M1 (la payée
   héritée entre au solde : le littéral rougit), M3 (la facture d'échéance du jour passe en retard : la somme des
   `amountDue` en retard s'écarte de `overdueTotal`).*
4. **La chronologie aboutit au solde (D8).** Sur le montage de l'AC 3 **sans la payée héritée** : le solde courant de la
   ligne **la plus récente** égale `balance.total` (littéral de l'AC 3) ; le sens `asc` rend la séquence exactement inverse
   (mêmes `runningBalance` par pièce) ; la première ligne d'une page 2 (`offset=N`) porte le solde courant qu'elle a sur
   la chronologie entière (non un solde repartant de zéro). **Avec la payée héritée**, le dernier solde courant s'écarte de
   `balance.total` **exactement de son reste dû** : c'est l'écart documenté (§ Hors périmètre), figé par ce test. Le
   montage porte une facture **annulée par un avoir** dont le `rounding_amount` est **non nul** (arrondi à 5 centimes) :
   l'avoir recopie l'arrondi de la facture (`credit_note_ttc_sql!`, Story 25-4-c4-a), sa contribution nette est zéro, et
   le test le fige ; si un écart apparaît, il s'écrit en angle mort (R-M1), non codé. *Mutations M4, M5.*
5. **Chronologie : natures et signes (D8).** Un client dont l'histoire contient : une facture, un règlement partiel, un
   deuxième règlement qui la solde, une facture avec **solde d'un reste** (`writeOff`, nature `discount`), une autre avec un
   solde d'un reste de nature **`bank_fees`** (servi `bank_fees`, en snake_case, et non `bankFees` : `discount` s'écrit
   pareil dans les deux formes et ne prouve rien), une facture
   **annulée par un avoir** (lignes `invoice` puis `creditNote`, net nul), une facture avec **deux rappels** (niveaux 1 et
   2) dont un **annulé**, et un brouillon. La chronologie rend exactement : `invoice` `+TTC`, `settlement` et `writeOff`
   `−amount`, `creditNote` `−TTC`, `reminder` sans `amount` avec `feeAmount` et `levelNumber` et **sans effet sur le solde
   courant** ; le rappel annulé et le brouillon **absents** ; le numéro de l'avoir pour `creditNote`, la nature du solde
   (`writeOffNature`) pour `writeOff`. **Un règlement groupé avec écart** (deux factures, un virement inférieur à leur somme,
   l'écart passé au compte choisi, une part de frais) fige ce que la chronologie montre (Q4) : chaque règlement porte le
   **reste dû entier de sa facture**, l'écart n'y figure pas, le solde courant aboutit à `balance.total`. **Un rappel
   envoyé à 23 h 30 UTC** (`sent_at`) porte la date du **jour suisse suivant** (`jour_suisse`), non celle de l'instant UTC ; **sa position** le confirme : un
   règlement daté de ce jour suisse (E + 1) passe **avant** le rappel (ordre à date égale), et le `runningBalance` du
   rappel est celui de ce règlement (rangé selon son jour UTC E, le rappel passerait avant lui).
   *Mutations M6, M7, M17b.*
6. **Ordre à date égale (D8).** Facture, règlement et avoir datés du même jour : l'ordre est `invoice`, `creditNote`,
   `settlement`, `writeOff`, `reminder`, puis identifiant ; test **de la fonction pure** `build_chronology` (permutation
   des lignes d'entrée : même sortie) **et** de la route. Un règlement du jour d'émission n'a jamais un solde courant
   inférieur à zéro à cause de l'ordre (il passe après sa facture). Un règlement daté **de la veille** de sa facture (fenêtre
   `F ≤ D + 1`) passe avant elle, avec un solde courant négatif : cas figé par le test, écrit au manuel (R-M5), non codé.
7. **Statuts et jours de retard (D6).** Six factures : `unpaid` (aucun règlement, échéance demain), `overdue` (échue hier :
   `daysOverdue = 1`), `partial` (règlement, échéance demain), `partialOverdue` (règlement, échue il y a 73 jours :
   `daysOverdue = 73`), `feesDue` (payée, deux rappels, frais non encaissés > 0, reste dû 0), et une sixième, **payée héritée** (`paid_at` posé,
   sans règlement, reste dû calculé 100,00, échue depuis 40 jours) portant un rappel non encaissé de 10,00 : `feesDue`, `amountDue = "0.0000"`,
   `daysOverdue = null` (tue M20). Échéance **aujourd'hui** :
   non échue (`due_date < today`, comme `is_invoice_overdue`), `daysOverdue = null`. Échéance **absente** : jamais échue.
   Une facture **ouverte, échue, à reste dû nul et frais dus** : statut `feesDue`, `daysOverdue = null` (D6).
   Une facture **payée** à reste dû calculé non nul et frais dus : `feesDue`, `amountDue = "0.0000"` (D6).
   *Mutations M3, M8, M19, M20.*
8. **Frais de rappel (D3, D4), contre des valeurs écrites à la main.** Une facture porte un rappel de niveau 1 à
   **10.00**, un rappel de niveau 2 à **20.00** puis le même niveau **ré-émis à 15.00** (le dernier non annulé du niveau,
   D28 de #401), un rappel **annulé** à 30.00, et un règlement dont la part de frais encaissée (`fee_amount`) vaut
   **5.00** : `unpaidFees` de la facture vaut le littéral **`"20.00"`** (10.00 + 15.00 − 5.00), écrit dans le test. Ce
   littéral se vérifie à deux étages : la lecture du dépôt (`kesh-db/tests/customer_accounts.rs`) et la route
   (`customer_account_e2e.rs`), qui le confronte aussi à la fiche de facture (`GET /invoices/{id}` →
   `unpaidReminderFees`, forme scalaire, extracteur distinct). À la route encore : `unpaidFees` du compte = Σ ;
   `totalToClaim` = `balance.total + unpaidFees` ; **le solde n'inclut jamais les frais** (`balance.total` inchangé quand
   on ajoute un rappel). *Mutations M9 (tous les rappels non annulés lus, et non le dernier de chaque niveau : le littéral passe à 40.00), M10 (part encaissée ignorée :
   25.00).*
9. **Facture payée avec frais dus (D4).** Une facture payée (`paid_at` posé, reste dû 0) dont `unpaidFees > 0` figure à
   `openInvoices` au statut `feesDue`, `amountDue = "0.0000"` ; une facture payée dont les frais sont **entièrement
   encaissés** ou **sans rappel** n'y figure pas ; `balance.total` n'en change pas. *Mutation M11.*
10. **Pagination (D10).** Une chronologie de 120 pièces : `limit` défaut 50 (rend 50 lignes, `total = 120`) ; `limit=0`
    ramené à 1, `limit=500` ramené à 200, `offset=-3` ramené à 0, `offset=500` rend `items = []` avec `total = 120` ;
    `order=desc` par défaut ; `order=zzz` → `400 VALIDATION_ERROR`. `openInvoices` n'est pas paginée (60 factures ouvertes,
    60 lignes).
11. **Contact : 404, 200 (D11).** Contact **absent** → `404 NOT_FOUND` ; **l'identifiant d'un contact de la société B**
    présenté avec le jeton de A (les identifiants sont globaux : deux sociétés ne partagent jamais un identifiant) → `404`,
    **corps identique** à celui du contact absent (aucune fuite) ; contact
    **non client** avec une facture validée → `200`, `isClient = false`, solde et liste fidèles ; contact **archivé** →
    `200` ; contact client **sans aucune facture** → `200`, `balance` à zéro, `openInvoices = []`, `chronology.items = []`,
    `total = 0`, et les montants à **l'échelle fixée** (`"0.0000"` aux six champs de `balance` et à `overdueTotal` et
    `totalToClaim`, `"0.00"` à `unpaidFees` : D14, L-3). Le contact est lu **avant** toute autre lecture : le test de service
    (`services_motif.rs`) le prouve sur sa base de test isolée, où la table `invoices` est **renommée** avant l'appel
    (`RENAME TABLE invoices TO invoices_absente`) : un contact absent rend `NotFound`, et non une erreur SQL, ce qui
    prouve qu'aucune lecture de facture n'a précédé celle du contact. *Mutation M18 (erreur SQL au lieu de `NotFound`).*
12. **Isolement de société.** Deux sociétés, deux clients de **même nom** et d'**identifiants de factures** imbriqués ;
    le compte d'un client ne lit ni facture, ni règlement, ni avoir, ni rappel de l'autre société, **y compris** les frais
    (`UNPAID_FEES_JOIN_SQL` n'a, par construction, aucun lien de société : la jointure se fait sur une facture déjà
    scopée, `invoice_reminders.rs:81-85` ; retirer `i.company_id = ?` à côté de `i.contact_id = ?` serait équivalent, le
    contact étant propre à sa société). Un test d'IDOR sur le modèle de `idor_multi_tenant_e2e.rs` : le jeton de la société
    A, l'identifiant d'un contact de B → `404`. *Mutation M12 (le contact lu hors société).*
13. **Droits (D12).** `Consultation`, `Comptable`, `Admin` : `200` ; clé d'API `read` : `200` ; clé `read` d'une autre
    société : `404` ; sans jeton : `401`. L'exigence `EXIGENCE_COMPTE_CLIENT` est `Consultation` / `portee_mcp: None` ;
    **le MCP ne la sert pas** (test de refus du service avec une portée MCP : refusé avant la lecture, **motif R7 de
    `services_motif.rs`** : refus, contrôle positif, exécution sur une `Lecture` en lecture seule).
14. **Lecture seule, sans trace (D12).** Après un `GET` : aucune ligne nouvelle à `audit_log`, aucune écriture (le test
    de `services_motif` tourne le service sur une `Lecture` `READ ONLY`). Garde lexicale : le service n'emploie `pool`
    qu'à lire (R4, R8).
15. **Montants (D14).** Les créances à **quatre** décimales (`"50.0000"`), les frais à **deux** (`"20.00"`) ; un
    `rounding_amount` d'arrondi à 5 centimes figure dans le TTC et le reste dû (le TTC de la route = `total_ttc` de la
    fiche de facture) ; garde `arrondi_centime_garde.rs` verte sans nouvelle entrée (aucun `{:.2}` sur un `Decimal`). **Les zéros** : un client sans
    dette rend `"0.0000"` et `"0.00"` (échelle fixée, D14), non `"0"`.
16. **Date du jour (D5).** Le service lit `lecture.aujourd_hui()` (aucun paramètre `as_of`) ; une facture d'échéance `E` :
    avec l'horloge de test à **23 h 30 UTC le jour `E`**, le jour suisse est `E + 1` : `asOf = E + 1`, la facture est
    échue d'un jour, `daysOverdue = 1` ; à **22 h 30 UTC le même jour, en hiver** (heure suisse UTC+1), `asOf = E`, la facture
    n'est pas échue (échéance du jour, AC 7), `daysOverdue = null`. **Aucune** des cinq familles de la garde
    `date_du_jour_garde.rs` (1 à 5) ne gagne de site (`jour_suisse(sent_at.and_utc())` pour la date d'un rappel, jamais
    `.date()` sur un instant). *Mutation M17a* (la date d'un rappel, M17b, est à l'AC 5).
17. **Non-régression de la balance âgée.** Tous les tests existants de `crates/kesh-report/tests/aged_receivables.rs`,
    de `reports_e2e.rs` (balance âgée, export CSV) et de `services_motif.rs` (traces `report.generated`) restent verts
    **sans retouche**. L'export CSV de la balance âgée reste identique à l'octet sur un jeu figé.
18. **Documentation de l'API, complète dès cette story.** `docs/api-external.md` gagne la section de la route : contrat,
    erreurs, droits, jamais servie au MCP, sans trace, **et chacune des règles R-M1 à R-M10 et des deux angles morts** (donnée
    héritée, centime d'affichage) du § Manuel, une à une ; **la validation de la story les vérifie une à une**. Le tableau
    des ressources du § 7 (ligne « Contacts », aujourd'hui `GET /contacts`, `GET /contacts/{id}`) gagne
    `GET /contacts/{id}/account`. La route est
    visible d'un intégrateur dès sa livraison : **si la 72-2 sort de l'epic à la coupure, la route part avec sa seule
    documentation d'intégrateur, complète.** La table de `services/mod.rs` (§ « Le résumé d'un compte ») gagne sa ligne.
    **Fait, non à vérifier** : `LIB_ROUTES` de `audit_route_registry.rs` ne liste que les routes mutantes (entrées
    `("post", …)`, assertion `missing.is_empty()` à `audit_route_registry.rs:979-993`) ; un `GET` n'y entre pas, le décompte ne bouge pas. Le décompte des routes de `lib.rs`
    se recompte.
19. **Concordance de l'échéancier (D2).** Sur le montage de l'AC 3, `GET /invoices/due-dates?contactId=…`
    (`due_dates_summary`, site repris par la constante) rend `summary.unpaidTotal` = `balance.total` et `summary.overdueTotal` =
    `overdueTotal`, **au texte** (JSON en camelCase, `DueDatesSummary`). Les extracteurs sont distincts (échéancier, balance âgée) : c'est un vrai test de
    concordance. *Mutation M16 (l'échéancier retire `paid_at IS NULL`).*
20. **Ordre d'imputation de la liste (D7), contre un ordre écrit à la main.** Cinq factures ouvertes d'un même client,
    numéros et dates inventés, **insérées dans l'ordre F1, F2, F3, F5, F4** (identifiants croissants dans cet ordre) :

    | Facture | Date | Échéance | Exigibilité `max(date, échéance)` |
    |---|---|---|---|
    | F1 | 2026-03-10 | 2026-03-01 (antérieure à la date, donnée d'avant #245) | 2026-03-10 |
    | F2 | 2026-03-05 | aucune | 2026-03-05 |
    | F3 | 2026-02-20 | 2026-03-10 | 2026-03-10 |
    | F4 | 2026-02-01 | 2026-03-20 | 2026-03-20 |
    | F5 | 2026-02-01 | 2026-03-20 | 2026-03-20 |

    L'ordre attendu, calculé à la main et écrit **en littéral** dans le test, est **F2, F3, F1, F5, F4** : exigibilité,
    puis date (F3 avant F1), puis identifiant (F5, inséré avant F4). Le test compare la liste à ce littéral, jamais à un
    tri recalculé. Un tri sur l'échéance seule, sur `COALESCE(échéance, date)`, sur la date seule ou l'ordre d'insertion
    rendent chacun un autre ordre. *Mutation M15.*

## Tâches

- [x] **T0 — Base.** Branche `story/72-1-fiche-compte-client` depuis `epic/72-comptes-clients` ; `gh issue view 2083`
  (lecture seule) ; relire les lignes citées et noter tout écart au Dev Agent Record ; **lire** `imputation_order` et
  `PayableDocument` (D7, à réemployer, non à reprendre), la sérialisation JSON d'un `Decimal` de la balance âgée (quatre décimales, D14), le champ `sent_at` (UTC,
  `and_utc()`) et le prérequis de `credit_note_ttc_sql!`, la table dérivée `cl_ttc` de `credit_note_ttc_derived_sql!`
  (`invoice_settlements.rs:85`, D9) ; **grep du symptôme** : `rg "aged_receivables::generate"` pour recenser les appelants que le refactor de
  D1 touche (`services/rapports.rs`, le CSV, le MCP éventuel).
- [x] **T1 — Tests rouges d'abord** (commit à part, sortie rouge citée au Dev Agent Record) :
  - `crates/kesh-report/tests/aged_receivables.rs` : AC 1 (échec de compilation : la fonction n'existe pas) ;
  - `crates/kesh-db/src/repositories/customer_accounts.rs`, module `tests` : AC 6 (fonction pure, permutations), AC 4
    (sens inverse, solde par pièce, sur des lignes données) ;
  - `crates/kesh-db/tests/customer_accounts.rs` (nouveau, `sqlx::test`) : **les seules lectures SQL du dépôt** — AC 5
    (natures et signes des lignes lues), la part dépôt de l'AC 8 (le littéral `"20.00"` de `unpaidFees` par facture) et
    la part dépôt de l'AC 20 (l'ordre littéral F2, F3, F1, F5, F4) ; ce que le dépôt ne peut pas dire (les statuts,
    `totalToClaim`, l'isolement par jeton, calculés ou contrôlés au service) n'y est pas testé ;
  - `crates/kesh-api/tests/customer_account_e2e.rs` (nouveau, sur le modèle de `account_summary_e2e.rs`) : AC 2, **3 et 9
    (qui reposent sur les statuts du service, L-2)**, 4, **5 (volet rappel : un rappel envoyé à 23 h 30 UTC porte la date du jour suisse suivant, M17b)**, **6 (la route)**, 7, **8 (la route : confrontation à
    `GET /invoices/{id}`, Σ et `totalToClaim`)**, 10, 11, **12 (IDOR par jeton, M12)**, 13, 14, 15, 16, 19, 20 ;
  - `crates/kesh-api/tests/services_motif.rs` : le motif R7 du nouveau service (AC 13, 14) et l'ordre « contact d'abord »
    de l'AC 11 (table `invoices` renommée) ;
  - le **rouge** de chaque test est attendu (route absente → `404` de routage, fonctions absentes → compilation).
- [x] **T2 — `kesh-db`** : constante `OPEN_RECEIVABLE_INVOICE_SQL` (D2) **dans `invoices.rs`**, à côté de
  `INVOICE_TTC_DERIVED_SQL`, **un seul endroit** ; `due_dates_summary` (`invoices.rs:1100`) la lit ; les cinq sites
  laissés en l'état, dont `invoices.rs:439` et `:449` (texte déjà identique, bloc de #1984), sont écrits au tableau de
  D2 ; dépôt `customer_accounts.rs` : `open_invoices(pool,
  company, contact)` (D4 : le `WHERE` exact ; D7 : tri par `imputation_order`), `chronology_rows(pool, company,
  contact)` (factures, règlements, avoirs, rappels ; D8 ; **les rappels y sont datés par `jour_suisse`** avant le tri), `build_chronology` pure (D9), types de ligne ; `mod.rs` ;
  doc-comments (`///`) qui disent les invariants (D3, D8).
- [x] **T3 — `kesh-report`** (D1) : `generate_for_contact` ; la requête devient une fonction privée à filtre
  facultatif ; `generate` délègue ; le prédicat lit la constante de T2 ; `AgedBucket` gagne `PartialEq` dans son
  `derive` (aujourd'hui `Debug, Clone, Serialize`, `aged_receivables.rs:45`), pour le `==` de l'AC 1 ; `generate_for_contact`
  réexporté par `kesh-report/src/lib.rs` (lignes 48-49) ; `AgedBucket::zero()` lui-même n'est pas modifié
  (la mise à l'échelle des zéros est faite par le service, D14) ; doc-comments mis à jour ; **aucun** changement
  de comportement de `generate` (AC 17).
- [x] **T4 — `kesh-api`** : `services/comptes_clients.rs` (exigence, demande, assemblage ; la date des rappels (`jour_suisse(sent_at)`) n'est **pas** calculée ici : elle l'est dans `chronology_rows`
  (`kesh-db`), avant le tri (D8, D9) ; `is_invoice_overdue` pour les statuts ; `lecture.aujourd_hui()` lue dans le service, D5) ; `services/mod.rs` (déclaration, ligne de la table) ; handler dans
  `routes/contacts.rs` ; route dans `authenticated_routes` (`lib.rs`, à côté de `contacts/{id}/persons`, ligne 1345) ;
  `docs/api-external.md` (AC 18 : la section de la route et la ligne « Contacts » du tableau du § 7).
- [ ] **T5 (gate ciblé vert ; gate complet à l'orchestrateur, sur idefix) — Tests verts.** Les rouges de T1 verts ; gate ciblé : `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo nextest run -E 'binary(aged_receivables) | binary(customer_accounts) |
  binary(customer_account_e2e) | binary(services_motif)'`. **Exception `kesh-db`** de CLAUDE.md : un dépôt de `kesh-db`
  est touché, **gate complet** (`scripts/gate-ci.sh`) avant tout push et avant `done`, base remise à zéro d'abord.
- [x] **T6 — Mutations** (§ suivant), chacune jouée sur le code vert, constatée rouge, puis le fichier **touché** après
  restauration (`touch`, cargo garde sinon le binaire muté).
- [x] **T7 — Manuel et documentation.** Voir § *Manuel* : **`docs/api-external.md` ici, avec les règles R-M1 à R-M10 et les deux
  angles morts, toutes** (AC 18) ; le chapitre « Compte client » du manuel utilisateur reste à la **72-2** (l'écran), qui
  reprend la même liste dans sa tâche « manuel », sa validation les vérifiant une à une. Aucun PDF commité dans la branche
  d'epic.
- [x] **T8 (fait après le code ; à refaire après les patchs de revue) — Propagation.** Après les patchs de revue : grep de la valeur (`\b50\b`, `\b200\b`, `unpaidFees`, `totalToClaim`,
  `partialOverdue`, `feesDue`) sur code, fiche, `api-external.md`, i18n des quatre locales (aucune clé ajoutée ici),
  manuels.
- [x] **T9 — Compte rendu.** Dev Agent Record : rouges cités, mutations (avec leur sort), gates (avec leurs décomptes
  **recomptés** depuis la source, périmètre écrit), anomalies de T0, **Change Log** final (une entrée).

## Mutations à jouer

| N° | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | La constante « ouverte » perd `paid_at IS NULL` (la payée héritée à reste dû non nul entre au solde et à la liste) | AC 3 (les totaux écrits à la main changent ; les comparaisons des deux côtés d'une même fonction, AC 2, restent vertes : elles ne tuent pas M1) |
| M2 | Le filtre `c.id = ?` de `generate_for_contact` retiré (tous les contacts sommés) | AC 1, AC 2 |
| M3 | `daysOverdue` / échéance : `<` remplacé par `<=` dans le statut (échéance du jour échue) | AC 3, AC 7 |
| M4 | Le solde courant calculé sur la **page** et non sur la chronologie entière | AC 4 (page 2) |
| M5 | Le sens `asc` rend la séquence sans recalculer les soldes par pièce | AC 4 |
| M6 | Un `reminder` ajouté au solde courant (`+feeAmount`) | AC 5 |
| M7 | Le signe d'un `settlement` inversé, ou l'avoir compté en `+` | AC 5 |
| M8 | `partial` l'emporte sur `partialOverdue` (la règle d'avant Q6) | AC 7 |
| M9 | Les frais lus de **tous** les rappels (plus du dernier de chaque niveau) | AC 8 (littéral `"20.00"` → `40.00`) |
| M10 | Les frais non déduits de la part déjà encaissée (`fee_amount` des règlements ignoré) | AC 8 (littéral `"20.00"` → `25.00`) |
| M11 | La liste ne garde que les factures à reste dû non nul (D4 retiré) | AC 9 |
| M12 | Le contact lu hors société (sans `company_id`) | AC 12 |
| M13 | L'ordre à date égale : `settlement` avant `invoice` | AC 6 |
| M14 | `limit` non borné par le haut | AC 10 |
| M15 | Dans le tri Rust de la liste (D7), `imputation_order` remplacé par une comparaison sur `due_date` seule, ou le tri retiré (ordre de lecture SQL). Si le développement retient le repli SQL de D7, la mutation devient `INVOICE_EXIGIBILITY_DATE_SQL` remplacé par `COALESCE(i.due_date, i.date)`, déclarée au Dev Agent Record | AC 20 (l'ordre littéral change) |
| M16 | `due_dates_summary` perd la constante et son `paid_at IS NULL` | AC 19 |
| M17a | `asOf` lu au jour UTC de l'horloge au lieu de `lecture.aujourd_hui()` (jour suisse) | AC 16 |
| M17b | La date d'un rappel prise par `sent_at.date()` (jour UTC) au lieu de `jour_suisse(sent_at.and_utc())`, ou convertie après le tri | AC 5, à la route (`customer_account_e2e.rs`, rappel de 23 h 30 UTC : date **et position**) |
| M18 | La lecture du contact déplacée après celle des factures | AC 11 (`services_motif.rs`, table `invoices` renommée) |
| M19 | `daysOverdue` rempli pour une ligne `feesDue` échue | AC 7 |
| M20 | Une payée n'est pas forcée à `feesDue` et `amountDue` à zéro (statut lu sur le reste dû calculé) | AC 7 |

*Équivalentes possibles à constater (à lire, non à supposer)* : l'ordre d'identifiant à égalité complète (identifiants
uniques dans une nature) ; l'arrondi du `overdueTotal` (somme exacte de décimales) ; retirer `i.company_id = ?` à côté de
`i.contact_id = ?` (le contact est propre à sa société : mutation équivalente, donc non jouée).
Retirer seulement `x.status = 'issued'` de la clause « annulée par un avoir émis » de `CHRONOLOGY_INVOICE_SQL` est une
**mutation équivalente, déclarée** (L-4 de la revue P1, M-1 de la revue P2) : un avoir n'est inséré qu'à l'état `issued`
et ne change d'état nulle part en production ; la facture ne devient `cancelled` que dans la transaction de l'avoir
(`crates/kesh-db/src/repositories/credit_notes.rs:849`). Jouée : 13 tests sur 13 verts (`mut-L4b.log`). Retirer **toute la
branche** n'est pas équivalent : l'AC 4, l'AC 5 et l'AC 6 rougissent (`mut-L4a.log`, 3 échecs sur 13). Un brouillon, lui,
est testé (AC 3 et AC 5).

## Manuel (règles visibles, à écrire)

Ce que cette story rend vrai et que l'utilisateur voudra savoir ; **api-external.md ici**, **chapitre « Compte client » du
manuel utilisateur à la 72-2** (liste reprise par sa fiche, vérifiée par sa validation). Les règles se nomment **R-M1 à
R-M10**, pour ne pas se confondre avec les mutations M1 à M20 :

- **R-M1.** Ce qu'est le solde d'un client : la somme des restes dus de ses factures validées non payées, **égale à sa ligne
  de la balance âgée** ; ce qui n'y figure pas (une écriture saisie à la main au compte débiteurs ; les frais de rappel). **Deux angles morts, une phrase chacun** : une facture marquée payée à reste
  dû non nul (donnée d'avant la 0.12.1) sort du solde, et le dernier solde courant s'en écarte de ce reste dû ; le total
  (somme des restes dus bruts) peut différer d'un centime de la somme des restes dus arrondis un à un.
- **R-M2.** Le montant à réclamer = le solde + les frais de rappel non encaissés ; les frais sont **hors des livres** tant
  qu'ils ne sont pas encaissés.
- **R-M3.** Les cinq statuts d'une facture ouverte et leur définition, dont « partiellement payée · en retard (n jours) » ;
  « frais de rappel dus » (un seul libellé pour `feesDue` : une facture payée est toujours de ce statut, même si un reste dû
  calculé subsiste, et une ouverte à reste dû nul l'est aussi), sans nombre de jours de retard ; échéance du jour : non échue ; sans échéance : jamais en
  retard ; le statut d'un reste dû négatif hérité est celui que la règle donne (angle mort, D6).
- **R-M4.** Les tranches (non échu, 1-30, 31-60, 61-90, plus de 90 jours) et le « en retard » = tout ce qui est échu.
- **R-M5.** La chronologie : ce qu'elle liste (factures, avoirs, règlements, soldes d'un reste, rappels), ce qu'elle ne liste
  pas (brouillons, rappels annulés), l'ordre à date égale, et que les rappels n'y changent pas le solde. **Un règlement montre la part imputée à la facture** :
  dans un règlement groupé, c'est le **reste dû entier** de la facture, non le montant viré ; l'écart passé au compte choisi
  n'y figure pas, le solde restant juste (Q4). Un règlement daté de la veille de sa facture s'affiche avant elle, avec un
  solde courant négatif.
- **R-M6.** Le solde courant se calcule sur **toute** l'histoire, quelle que soit la page lue.
- **R-M7.** Le compte est **celui du jour** ; aucune date au choix ; un règlement daté d'avance compte déjà.
- **R-M8.** Qui peut le lire : tous les rôles ; un contact archivé ou qui n'est pas client se lit aussi, `contact.isClient` étant
  rendu tel qu'en base ; le serveur MCP ne le sert pas (la balance âgée, elle, lui est servie).
- **R-M9.** Les frais d'une facture déjà payée comptent dans le montant à réclamer. Ils restent au montant à réclamer, au
  statut « feesDue », tant qu'ils ne sont ni encaissés ni annulés ; une fois une part encaissée, le rappel ne s'annule
  plus (`ReminderFeeCollected`), et une facture payée ne reçoit plus de règlement. **Seul le détour les solde** : annuler
  d'abord **chacun** des règlements qui ont encaissé une part (la facture se rouvre), puis annuler les rappels. Le détour est
  refusé quand l'annulation d'un de ces règlements est refusée (`SettlementCancelBlocker`, `errors.rs`) ; le refus en donne
  la cause, par exemple une période verrouillée ou un exercice clos ; les frais restent alors dus. Un geste
  direct (rappel du solde des frais, report sur une facture suivante) relève de la CR #1809. Cas visible, conséquence de Q2,
  non codé ici.
- **R-M10.** L'ordre de la liste des factures ouvertes est celui de l'imputation : d'abord la date d'exigibilité (la plus
  tardive de la date et de l'échéance ; sans échéance, la date), puis la date, puis l'ordre d'enregistrement. Une facture
  d'échéance antérieure peut donc se lire après une autre d'échéance plus tardive.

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
  fait foi ; pour une payée héritée, `amountDue` vaut zéro quel que soit `total − settled`. Cas rare qui ne fausse pas les livres : **écrit au manuel (R-M1, une phrase), non codé** (CLAUDE.md, *Les cas
  rares s'écrivent*, décision de Guy du 2026-12-04).
- **Trois lectures sans instantané commun** (`generate_for_contact`, `open_invoices`, `chronology_rows`, chacune sur le
  pool) : un règlement écrit entre deux lectures donne un solde et une chronologie qui divergent d'une pièce. Cas rare,
  sans effet sur les livres : écrit au manuel, non codé.
- **Un centime d'écart d'affichage** : le total (somme des restes dus **bruts**, arrondi à l'affichage) peut différer d'un
  centime de la somme des restes dus **arrondis un à un** d'une liste, quand un reste dû brut a une demi-décimale (le
  reste dû n'est jamais arrondi avant sommation, `amount_due_to_centime`). Cas rare, sans effet sur les livres : écrit au
  manuel (R-M1), non codé.
- **Une facture ouverte sans contact client déclaré** n'est pas un défaut (D11).
- **La liste des factures ouvertes non paginée** : un client qui en a plusieurs centaines n'est pas le cas visé ; la
  chronologie, elle, est paginée. Si le cas gêne à l'usage : issue.
- **Les frais d'une facture annulée par un avoir** : non listés (la facture n'est pas validée). Les frais d'un rappel
  restent hors des livres (D27) ; T0 vérifie ce que fait la fiche de facture d'un avoir ; si une règle y existe, elle
  s'applique, sinon l'angle mort reste écrit.
- **L'accès par le serveur MCP** : décision à part (D12), sans issue tant que Guy ne la demande pas.
- **Un export CSV du compte** : non demandé ; l'échéancier a le sien (Comptable+).

## Questions pour Guy

*Q1 à Q4 sont **tranchées par Guy le 2026-12-13**. Aucune question ouverte.*

1. **Q1 — Un contact qui n'est pas client : refuser ou lire ? Tranchée le 2026-12-13.** Décision de Guy : « un contact qui
   a des factures client doit rester un client ». **Pour la 72-1** : la route lit le compte de tout contact et rend
   `isClient` tel qu'il est en base (D11) ; comportement déjà prévu, conservé. **La règle de refus est décidée** : tant
   que le contact a des factures validées (brouillons exclus), la case « client » est grisée et le serveur refuse de la
   décocher ; aucune correction d'office des contacts existants. **Elle est la story 72-6** (`72-6-client-reste-client`,
   sans migration), hors de la 72-1 ; c'est elle qui écrira sa règle au manuel et à `docs/api-external.md`. Rien de codé
   ici. L'écran (72-2) peut ne proposer le lien que pour les clients.
2. **Q2 — Les frais de rappel d'une facture déjà payée comptent-ils dans ce que le client doit ? Acceptée le 2026-12-13.**
   Oui (D4) : la facture figure à la liste (statut `feesDue`), les frais entrent dans `unpaidFees` et le montant à
   réclamer, **jamais** dans le solde.
3. **Q3 — La référence QR de la facture, au compte client ? Acceptée le 2026-12-13 : pas de référence QR** (D15). Un champ
   **facultatif** pourra s'ajouter plus tard sans rien casser.
4. **Q4 — Règlement groupé et écart : que montre la chronologie ? Tranchée le 2026-12-13 : variante (a), selon la
   recommandation, une phrase au manuel, sans code.** Dans un règlement groupé (#2050) et,
   demain, dans le règlement d'une facture seule avec écart (101-9b), chaque facture reçoit une ligne de règlement égale à
   **tout son reste dû brut** ; le moins-payé ou le trop-perçu passe au compte choisi par une ligne d'écriture et ne laisse
   aucune ligne dans `invoice_settlements` (`grouped_settlements.rs:880`, `:1149-1246`). Exemple : le client vire 990.00
   pour une facture de 1 000.00, l'écart de 10.00 passe au compte choisi ; la chronologie affiche « règlement −1 000.00 »,
   solde 0. **Le solde est juste**, mais le client n'a jamais payé 1 000.00 et rien dans le compte ne montre l'écart ; le
   cas n'est pas rare (tout écart de quelques centimes ou de frais bancaires). **Retenue : variante (a), l'écrire au
   manuel, sans code** (D8, R-M5) : « un règlement montre la part imputée à la facture ; l'écart passé au compte choisi
   n'y figure pas ». Variante écartée (b) : servir l'écart d'un règlement (lecture de la ligne d'écart par
   `journal_entry_line_id` ou par l'écriture) ; elle demandait une lecture de plus et touchait les fichiers de la 72-3.
   L'AC 5 fige l'effet de (a).

## Recoupements

- **72-2** (écran) lit cette route ; elle attend la fusion de la 72-1 dans la branche d'epic (ordre de l'epic) et reprend la
  liste R-M1 à R-M10 pour le manuel.
- **72-3** (imputation répartie, dépend de #2050) : lit l'ordre d'imputation de D7 (même fonction, `imputation_order`) ;
  **aucun fichier commun** avec cette story (`grouped_settlements.rs`, `reconciliation.rs`, lus et non modifiés).
- **Epic 105** : lira `balance`, `unpaidFees` et `openInvoices` pour l'encours (Q11) ; D2 et D1 rendent cet encours
  concordant à la balance âgée.
- **#1984** (filtre par paiement de la liste des factures, v0.27.0) : fichiers voisins, `routes/invoices.rs` et
  `PaymentStatusFilter` ; **lecture seule** pour cette story : ni `is_invoice_overdue`, ni le bloc
  `match query.payment_status` de `kesh-db/src/repositories/invoices.rs` (`:433-451`) ne sont modifiés (D2). Dans ce
  fichier, la 72-1 n'ajoute que la constante (à côté de `INVOICE_TTC_DERIVED_SQL`, `:281`) et ne touche que
  `due_dates_summary` (`:1100`) : un conflit de texte reste possible si #1984 touche ces lignes ; le second arrivé reprend.
- **Epic 103** (modules activables, v0.28.0) : la route se rangera dans le module « Facturation clients » (garde de
  couverture des routes) ; le premier arrivé le dit à l'autre.
- **Fichiers touchés par cette story, non déclarés au kickoff** (ajoutés le 2026-12-13 à la section « Modules et fichiers
  touchés » du lancement, au fichier d'epic, avec le module `kesh-report` ; à annoncer à l'agent de Beat par le message de
  synchronisation) : `crates/kesh-report/src/aged_receivables.rs`, `crates/kesh-report/src/lib.rs` (réexport) et
  `crates/kesh-report/tests/aged_receivables.rs` ; `crates/kesh-api/src/services/mod.rs` et `services/comptes_clients.rs`
  (neuf) ; `crates/kesh-api/tests/services_motif.rs` et `customer_account_e2e.rs` (neuf) ;
  `crates/kesh-db/src/repositories/invoices.rs` (la constante et `due_dates_summary` : D2),
  `crates/kesh-db/src/repositories/mod.rs` (déclaration du dépôt), `crates/kesh-db/tests/customer_accounts.rs` (neuf) ;
  `docs/api-external.md` (section de la route et ligne « Contacts » du § 7). `invoice_settlements.rs` reste **en lecture
  seule**, comme l'epic le déclare. La ligne 393 de l'epic (« quatre statuts ») est corrigée en **cinq** le 2026-12-13.
- **PR #1997 de Beat (ouverte)** : **des conflits de texte seulement, aucun conflit de logique**. Fichiers communs :
  `crates/kesh-api/src/lib.rs` (la route), `services/mod.rs` (l'inventaire des écritures), `tests/services_motif.rs`,
  `docs/api-external.md` et `crates/kesh-report/src/lib.rs`. Ses `credit_notes.rs`, `invoice_settlements.rs` et `invoices.rs`
  sont à +0 −0 : leur contenu ne change pas, et elle ne touche ni `credit_note_ttc_sql!` ni
  `INVOICE_AMOUNT_DUE_DERIVED_SQL`. **Le second arrivé résout, dans sa branche** (CLAUDE.md, *Fusions et fichiers communs*).
- **Epic 101** (`story/101-9-ecart-facture-seule`) : fichiers communs, **`docs/api-external.md` seulement** (conflit de
  texte) ; il touche aussi `routes/reconciliation.rs`, que la 72-1 ne modifie pas. La sémantique est commune sur un point,
  tranché par Q4 : ce que la chronologie montre d'un écart.
- **Story 72-6** (`72-6-client-reste-client`, inscrite au découpage de l'epic le 2026-12-13, Q1) : case « client » grisée
  et refus de la décocher tant que le contact a des factures validées, brouillons exclus ; la 72-1 ne la code pas et
  n'en dépend pas pour sa livraison.
- **Story 72-7** (`72-7-solder-compte-client`, inscrite le 2026-12-13) : solder depuis l'écran du compte client ; elle
  dépend de la 72-2, donc de cette route.
- **Échéancier** : la 72-2 y met un lien vers le compte et **aligne ses statuts sur les cinq du service** (D6, Q6) ; elle ne
  fait pas une troisième écriture de la règle de statut (`paymentStatusOf`, `invoice-helpers.ts:141-148`, dit « une seule
  règle » ; le service Rust en est la seconde, déclarée ici).
- **Règle de splitting** : trois modules de production (`kesh-db`, `kesh-report`, `kesh-api`), loin de la borne de cinq.
  **Premier recyclage à la validation P2** : ses trois MEDIUM sont nés de la remédiation de la P1 ; déclaré au Project
  Lead, qui a retenu le 2026-12-13 les variantes simples (Change Log). **Deuxième recyclage à la validation P4**, déclaré
  au Project Lead le 2026-12-13 (Change Log). Pas de découpage, pas de dérogation.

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
- **Dette (L-6 de la revue P1)** : `is_invoice_overdue` vit dans `routes/invoices.rs` et le service l'importe de `crate::routes`
  (la garde `ac10_vi_services_sans_axum_ni_app_state` ne le voit pas). Son déplacement hors de `routes/` se fera plus tard,
  avec #1984 ; angle mort assumé, sans issue.
- **Ordre du service** : `acces.exiger` ; contact lu et scopé (404) ; `as_of` ; **puis** les lectures. Le service ne reçoit ni
  `AppState` ni type d'Axum (R1).
- **Pureté** : `build_chronology` n'a aucune I/O ; il reçoit des lignes déjà lues (TTC, règlements, avoirs, rappels) et
  l'`as_of` n'y entre pas (les pièces ne sont pas filtrées par date).
- **Exception assumée (L-1)** : `is_invoice_overdue` vit dans `routes/invoices.rs` ; le service du compte l'importe de
  `crate::routes`, premier import de ce sens dans `services/` (`grep -rn "routes::" crates/kesh-api/src/services/*.rs` ne
  trouve aujourd'hui qu'un commentaire). On ne la déplace pas ici : #1984 modifie ce fichier, et la fonction reste la
  **seule définition** de « échue ». Un déplacement vers un module neutre est une dette de nettoyage, non codée.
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
  `crates/kesh-api/src/services/{mod.rs:34-90,rapports.rs:985,1170,carnet.rs,poignees.rs:62}`.
- `crates/kesh-api/tests/{account_summary_e2e.rs,services_motif.rs:1454,date_du_jour_garde.rs,arrondi_centime_garde.rs}`.
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md`, sections « Décisions de Guy du 2026-12-12 », « Lancement
  de l'Epic 72 », R13, Q6, Q8, Q11.

## Change Log

- 2026-12-13 — Fiche créée (Opus 5.5), `drafted` ; validation à partir de la P1 (première passe complète, ni ciblée ni
  Haiku), lancée par l'orchestrateur. Trois questions pour Guy (Q1 à Q3), recommandations suivies par défaut.
- 2026-12-13 — **Validation P1 Opus : 0 CRITICAL / 0 HIGH / 8 MEDIUM / 11 LOW** (rapport
  `kesh-gate-logs/s721/validation-P1.md` ; prémisses relues au code avant correction, toutes confirmées, dont
  `imputation_order` en `max(date, échéance)`, les sept lignes `paid_at IS NULL`, `AgedBucket::zero()` à l'échelle 0,
  `resume_compte` à `rapports.rs:1170`). **Corrigé** : M-1 (l'AC 2 requalifiée en test de plomberie ; les AC 3, 4 et 19
  portent la concordance, avec une payée héritée à reste dû non nul et des totaux écrits à la main ; M1 rattachée à
  l'AC 3) ; M-2 (inventaire clos des sites du prédicat « ouverte » : quatre repris par la constante, trois laissés avec
  leur motif ; constante à un seul endroit, `invoices.rs` ; `WHERE` exact de la liste ; AC 19, M16) ; M-4 (D7 réemploie
  `imputation_order` ; AC 20, M15) ; M-5 (D5 : le service lit `lecture.aujourd_hui()`, sans paramètre `as_of`) ; M-6
  (AC 16 : 23 h 30 UTC le jour de l'échéance, M17) ; M-7 (AC 18 : M1 à M9 et angles morts à `api-external.md` dès cette
  story) ; M-8 (périmètre complet ; recoupements avec la PR #1997 et l'Epic 101 : conflits de texte seulement). **LOW,
  tous en un lot** : L-1 (exception assumée en Dev Notes), L-2 (AC 3 et 9 déplacés au service), L-3 (échelle des zéros),
  L-4 (règlement avant sa facture, au manuel), L-5 (reste dû négatif : angle mort ; `amountDue` forcé à zéro pour une
  payée), L-6 (`number` et `invoiceNumber` par nature, exemple complété), L-7 (recoupement de l'échéancier), L-8 (cinq
  familles), L-9 (fait, non « à vérifier »), L-10 (D12 : la balance âgée est servie au MCP), L-11 (quatre coquilles ;
  « quatre statuts » de l'epic à corriger à la fusion). **Décisions de Guy du 2026-12-13** : Q1 « un contact qui a des
  factures client doit rester un client » (la 72-1 lit tout contact ; la règle de refus est hors fiche, probable story
  72-6, forme soumise à Guy) ; Q2 acceptée ; Q3 acceptée. **Q4 ouverte** (M-3, chronologie d'un règlement groupé :
  montant imputé et non montant viré), recommandation (a) suivie : écrit au manuel, sans code. Une P2 reste due après
  ce lot (huit MEDIUM, règle de relance).
- 2026-12-13 — **Validation P2 Sonnet : 0/0/3/10** (0 CRITICAL / 0 HIGH / 3 MEDIUM / 10 LOW ; rapport
  `kesh-gate-logs/s721/validation-P2.md` ; prémisses relues au code avant correction, toutes confirmées : les textes
  identiques de `invoices.rs:439`, `:449` et `:1100`, le complément `:436` ; `AgedBucket` en `Debug, Clone, Serialize`
  (`aged_receivables.rs:45`) ; le réexport de `kesh-report/src/lib.rs:48-49` ; `credit_note_ttc_derived_sql!` à
  `invoice_settlements.rs:85` ; `invoice_exigibility_date` = date quand l'échéance manque ; la ligne « Contacts » du § 7
  de `api-external.md`). Tendance des MEDIUM : 8 (P1 Opus) → 3 (P2 Sonnet). **Premier recyclage** : les trois MEDIUM
  sont nés de la remédiation de la P1 (M-1 de Q1, M-2 de M-4, M-3 de M-2), comme six des dix LOW ; déclaré au Project
  Lead. **Variantes simples retenues par Guy le 2026-12-13** : M-1 — R-M8 dit seulement qu'un contact non client se lit,
  `isClient` rendu tel qu'en base, sans la décision Q1 ni la 72-6 (la 72-6 écrira son refus) ; M-2 — l'AC 20 écrit l'ordre
  attendu en littéral (F2, F3, F1, F5, F4), M15 reformulée sur le tri Rust retenu ; M-3 — la constante ne reprend que
  `due_dates_summary` ; `invoices.rs:439` et `:449` restent au tableau de D2, laissés en l'état (texte déjà identique),
  et le recoupement #1984 redevient exact. **Q1 tranchée** : tant que le contact a des factures validées (brouillons
  exclus), case « client » grisée et refus du serveur de la décocher, sans correction d'office ; story **72-6**, hors de
  la 72-1. **Q4 tranchée** : variante (a), une phrase au manuel, sans code. **LOW, tous en un lot** : L-1 (`PartialEq`
  sur `AgedBucket`, T3), L-2 (règles du manuel renommées R-M1 à R-M9), L-3 (montage de l'AC 3 complété : échéance du
  jour, payées en partie non échue et échue, sans échéance), L-4 (M17 scindée en M17a, AC 16, et M17b, AC 5), L-5
  (`daysOverdue = null` pour `feesDue`, D6, AC 7, R-M3), L-6 (D9 : quatre lectures ; prérequis `cl_ttc` en T0), L-7
  (D18 : fichiers de production ; `kesh-report/src/lib.rs`, `repositories/mod.rs`, ligne « Contacts » du § 7), L-8
  (AC 8 sur le littéral `"20.00"`), L-9 (AC 4 : avoir à arrondi non nul), L-10 (AC 6, 8 et 12 à la route ; mode de
  preuve de l'AC 11 fixé, mutation M18). Epic : 72-6 et 72-7 inscrites au découpage et à `sprint-status.yaml` ;
  « quatre statuts » → cinq ; `kesh-report` et les fichiers de la fiche ajoutés aux modules touchés. Une P3 reste due
  (trois MEDIUM corrigés, règle de relance).
- 2026-12-13 — **Validation P3 ciblée Haiku : 0/0/1/3**, sur le seul commit `8e4b00327`. MEDIUM-1 : M17b n'avait pas de test ; corrigé par l'orchestrateur, avec l'AC 5 (volet rappel) ajouté à `customer_account_e2e.rs` et le calcul de `jour_suisse` fixé dans le service (T4, D8). LOW-1 : ancre de `repositories/mod.rs` corrigée. LOW-2 : « sept lignes de code, treize avec les commentaires ». LOW-3 : pas de réexportation, le chemin `kesh_db::repositories::invoices::` est écrit. La passe a aussi signalé que la remédiation de P2 changeait une règle métier (`daysOverdue` à `null` pour `feesDue`) : une passe ciblée ne suffit pas, et la **P4 est complète** (Opus). Rapport : `kesh-gate-logs/s721/validation-P3.md`. *(Entrée déplacée ici depuis le Dev Agent Record, P4 L-10 ; à fondre dans l'entrée finale unique à la clôture de la boucle. Le calcul de `jour_suisse` « dans le service » qu'elle mentionne est remplacé par P4 L-2 : dans `chronology_rows`, avant le tri.)*
- 2026-12-13 — **Validation P4 Opus : 0/0/2/12** (0 CRITICAL / 0 HIGH / 2 MEDIUM / 12 LOW ; rapport
  `kesh-gate-logs/s721/validation-P4.md` ; prémisses relues au code avant correction, confirmées :
  `InvoiceSettlementResponse.write_off_nature` en snake_case, `paymentStatusOf` à `invoice-helpers.ts:145`, assertion
  `missing.is_empty()` à `audit_route_registry.rs:979-993`, `kesh-core` dépendance de `kesh-db`). Tendance des MEDIUM :
  8 (P1 Opus) → 3 (P2 Sonnet) → 1 (P3 Haiku, ciblée) → 2 (P4 Opus). **Deuxième recyclage** : L-2 est né du correctif de
  P3 ; L-1 et L-4 portent sur la règle introduite en P2 (D4, D6, `feesDue`, `daysOverdue`) ; M-2 tombe dans la zone de D7
  et de l'AC 20 ; M-1 est d'origine. **Déclaré au Project Lead le 2026-12-13.** **Corrigé** : M-1 (`writeOffNature`
  servi en snake_case, assertion sur `bank_fees` à l'AC 5) ; M-2 (règle R-M10, ordre de la liste ; « R-M1 à R-M10 » à
  l'AC 18, T7, § Manuel, Recoupements). **LOW, tous en un lot, variantes simples** : L-1 (D6 : une payée est toujours
  `feesDue`, comme le frontend ; libellé de R-M3), L-2 (rappels datés par `jour_suisse` dans `chronology_rows`, avant le
  tri ; assertion de position à l'AC 5 ; T4, D8, D9, M17b), L-3 (M6 : AC 5 seul), L-4 (M19, `daysOverdue` d'une ligne
  `feesDue`), L-5 (`summary.unpaidTotal`, `summary.overdueTotal`), L-6 (exemple JSON : tranche 61-90), L-7 (ancre
  `:979-993`), L-8 (R-M9 : frais jamais soldés, renvoi à la CR #1809, aucun code), L-9 (fichier d'epic : lignes 350, 397
  et règle 5), L-10 (entrée de la P3 déplacée ici), L-11 (R-M8 : contact archivé), L-12 (D7 : la liste montre aussi des
  payées à frais dus que la 72-3 n'impute pas). Une P5 est due (règle de relance : la P4 rend des MEDIUM).
- 2026-12-13 — **Validation P5 Sonnet : 0/0/1/5** (0 CRITICAL / 0 HIGH / 1 MEDIUM / 5 LOW ; rapport
  `kesh-gate-logs/s721/validation-P5.md` ; prémisses relues au code : `invoice_settlements_write.rs:1235`,
  `invoice_reminders.rs:433-436`, `reconciliation.rs:421-426`). Tendance des MEDIUM : 8 → 3 → 1 → 2 → 1. **Troisième
  recyclage** : le MEDIUM (R-M9, L-8 de P4) et quatre LOW (libellé de `feesDue`, D9, mutation de la payée, ordre « par
  numéro » de l'epic) sont nés de la remédiation P4. **Corrigé, variantes simples** : MEDIUM-1 (R-M9 écrit le détour qui
  existe, annuler le règlement puis les rappels, et renvoie à la CR #1809 pour un geste direct) ; LOW-1 (un seul libellé
  « frais de rappel dus », D4, D6, R-M3) ; LOW-2 (epic, R9 : « par date puis par identifiant » ; grep de « par numéro » vide
  sur la fiche et l'epic) ; LOW-3 (D9 : le dépôt date les rappels) ; LOW-4 (mutation M20, AC 7 et 9 ; « M1 à M20 ») ; LOW-5
  (R-M1 : `amountDue` d'une payée héritée vaut zéro quel que soit `total − settled`). **La remédiation ne porte que sur du
  texte et une ligne de mutation, sans règle métier changée** ; une **P6 ciblée** suit.
- 2026-12-14 — **Validation P6 ciblée Haiku : 0/0/4/1** (0 CRITICAL / 0 HIGH / 4 MEDIUM / 1 LOW ; rapport
  `kesh-gate-logs/s721/validation-P6.md` ; prémisses relues au code : `SettlementCancelBlocker`, `errors.rs:910-975`
  — `InvoiceCredited`, `WriteOffExists`, `FiscalYearClosed`, rapprochement ; epic, lignes 328, 330 et 404). **Quatrième
  recyclage consécutif** : les quatre MEDIUM et le LOW sont nés de la remédiation P5 (détour de R-M9 sans ses conditions,
  mutation M20 sans fixture, libellé et ordre restés à l'ancien texte dans l'epic). **Remédiation faite par un agent**,
  l'orchestrateur ne remédiant plus dès la sixième passe. **Corrigé** : MEDIUM-1 (R-M9 : le détour vaut pour chaque
  règlement qui a encaissé une part, et il est refusé quand l'annulation d'un règlement l'est ; renvoi à #1809 gardé) ;
  MEDIUM-2 (AC 7 : « Six factures », la sixième, une payée héritée à reste calculé 100,00 et rappel non encaissé de 10,00,
  tue M20) ; MEDIUM-3 (epic, l. 404 : libellé unique « frais de rappel dus ») ; MEDIUM-4 et LOW-1 (epic, R7 : départage
  par identifiant ; R9 : comparaison sur la date d'exigibilité `max(date, échéance)`). **Propagation** (grep des valeurs
  « numéro », « même échéance », « payée, frais ») : les autres sites sont justes (numéro de facture ou de pièce, colonnes
  du relevé, entrées historiques du Change Log) ; aucun autre reste. La remédiation touche un test (AC 7) : **une P7
  ciblée sur Sonnet suit.**
- **Validation P7 ciblée Sonnet : 0/0/1/3.** MEDIUM-1 : la liste des causes de refus du détour (R-M9) restait incomplète
  (période verrouillée, lettrage figé, compte archivé). **Corrigé en variante simple** : R-M9 renonce à une liste fermée ;
  le détour est refusé quand Kesh refuse l'annulation d'un des règlements, le refus en donne la cause, un seul exemple
  introduit par « par exemple » ; grep : aucune liste fermée de ces causes ne reste dans la fiche ni dans l'epic.
  LOW-1 (M20 tuée par l'AC 7 seul), LOW-2 (sixième facture de l'AC 7 échue depuis 40 jours), LOW-3 (epic, R7 : « exigibilité
  (`max(date, échéance)`), date, identifiant »). **Une P8 ciblée suit ; c'est la dernière passe permise.**
- 2026-12-14 — **Validation P8 ciblée Haiku : 0/0/0/1.** Le LOW, une phrase qui tournait en rond à R-M9, est corrigé par l'orchestrateur et vérifié par `grep -nF` : il ne reste qu'une occurrence, dans une entrée historique. **Validation terminée en 8 passes, au plafond, sur une passe sans finding au-dessus de LOW.**
  - **Tendance** (CRITICAL/HIGH/MEDIUM/LOW) : P1 Opus 0/0/8/11 → P2 Sonnet 0/0/3/10 → P3 Haiku ciblée 0/0/1/3 → P4 Opus 0/0/2/12 → P5 Sonnet 0/0/1/5 → P6 Haiku ciblée 0/0/4/1 → P7 Sonnet ciblée 0/0/1/3 → P8 Haiku ciblée 0/0/0/1.
  - **Ni CRITICAL ni HIGH** : le solde est juste par construction à chaque passe, et l'inventaire des sites `paid_at IS NULL` est clos (P2, P4).
  - **Recyclages** : quatre, de P2 à P7, tous sur du texte ou des assertions de test, jamais sur un calcul. Ils ont été déclarés au Project Lead le 2026-12-13, avec la recommandation de ne pas découper (trois modules de production). Variantes simples retenues : R-M8 sans promesse, un ordre littéral à l'AC 20, la reprise réduite à `due_dates_summary`, et R-M9 sans liste fermée de causes.
  - **Décisions de Guy du 2026-12-13** : Q1 à Q4.
  - **Remédiations des passes P6 et P7** faites par des agents, puisque l'orchestrateur ne remédie plus à partir de la sixième passe.
- 2026-12-14 — **Développement (`bmad-dev-story`, Opus 5.5).** La route `GET /api/v1/contacts/{id}/account`, le
  dépôt `customer_accounts`, `generate_for_contact` et `OPEN_RECEIVABLE_INVOICE_SQL` sont livrés, avec
  `api-external.md`. 24 tests ont été ajoutés, et les rouges de T1 sont cités au Dev Agent Record. Les mutations sont
  21 sur 21 rouges. Le gate ciblé est vert (2027 sur 2027) ; le gate complet revient à l'orchestrateur. Aucun écart de
  règle métier : les écarts mineurs sont au Dev Agent Record. Statut : `review`.
- 2026-12-14 — **Revue de code P1 Sonnet : 0/0/1/7.** MEDIUM : `desc` n'était pas « le même ordre » (M-1). **Corrigé** :
  M-1 (`desc` rend la séquence de `asc`, retournée, chaque pièce gardant son solde courant : `api-external.md`, D8) ;
  L-1 (trois lectures sans instantané commun, angle mort écrit) ; L-2 (cinq sites `paid_at IS NULL` listés) ; L-3 (fmt et
  clippy rejoués, gate complet dit exactement) ; L-4 (clause « annulée par un avoir émis » déclarée mutation équivalente) ;
  L-5 (`a_l_echelle(.., 2)` redondant, `Default` et `#[serde(default)]` de `CustomerAccountQuery`, préfixe `s721_`
  retirés) ; L-6 (dette de `is_invoice_overdue`, Dev Notes, sans issue) ; L-7 (« depuis la v0.27.1 » retiré de
  `api-external.md`). **Du code de production change (L-5) : une passe ciblée suit.**
  *Annotation du 2026-12-14 (revue P2, M-1) : la mention « L-4 déclarée mutation équivalente » n'était vraie que du retrait
  de `x.status = 'issued'` ; la clause entière n'est pas équivalente (AC 4, 5 et 6 rougissent). Les deux mutations ont été
  jouées, voir l'entrée suivante.*
- 2026-12-14 — **Revue de code P2 ciblée Haiku : 0/0/1/0.** MEDIUM M-1 : la mutation L-4 était déclarée équivalente à tort,
  et non jouée. **Corrigé** : (a) retrait de toute la branche, 3 tests rouges sur 13 (AC 4, 5, 6 ; `mut-L4a.log`) ;
  (b) retrait de `AND x.status = 'issued'` seul, 13 sur 13 verts, équivalente déclarée (`mut-L4b.log`) ; le paragraphe de la
  table des mutations est réécrit, la référence est `crates/kesh-db/src/repositories/credit_notes.rs:849`. Le brief de la
  passe reposait sur une prémisse fausse : le défaut d'`order` est `desc`. Sans effet sur le code. Aucun code de production
  ne change dans cette remédiation (texte de fiche seulement).


## Dev Agent Record

### Agent Model Used

Opus 5.5 (sous-agent de l'orchestrateur), workflow `bmad-dev-story`, le 2026-12-14, worktree `kesh-e72`, branche
`story/72-1-fiche-compte-client` partie de `5170161d5`.

### Debug Log References

Journaux hors du dépôt, dans `kesh-gate-logs/s721/` : `rouge-*.log` (T1), `vert3.log` (gate ciblé),
`vert-apres-mutations.log`, `mut-M*.log` et `mut-resume*.log` (T6), `clippy.log`, `fmt.log`, `migrate.log`.

### Completion Notes List

**Commits** : `3bcfc2586` (tests rouges, T1), `0da892ce4` (code vert T2 à T4, documentation T7), puis le commit de ce
compte rendu. Chacun poussé sur `story/72-1-fiche-compte-client`.

**Étape 0 (T0).** Toutes les prémisses relues au code à `5170161d5`, **sans écart de règle métier**. Seuls des numéros
de ligne ont bougé : `aged_receivables::generate` en 113 (prédicat en 151, `HAVING` en 153) ;
`INVOICE_AMOUNT_DUE_DERIVED_SQL` en 150 ; `UNPAID_FEES_JOIN_SQL` en 87 ; `due_dates_summary` en 1066 (prédicat en
1100) ; `imputation_order` en 421 ; `jour_suisse` en `kesh-core/src/horloge.rs:65` ; `is_invoice_overdue` en
`routes/invoices.rs:365`. Appelants de `aged_receivables::generate` : `services/rapports.rs:992` (balance âgée et CSV)
et deux tests ; aucun outil MCP. La fiche de facture lit les frais quel que soit le statut (`services/factures.rs:325`)
et rien ne règle les frais d'une facture annulée par avoir : l'angle mort reste écrit.

**La route.** `GET /api/v1/contacts/{id}/account`, dans `authenticated_routes` à côté de `contacts/{id}/persons`.
Le handler `get_customer_account` délègue à `services::comptes_clients::compte` (exigence `Consultation` /
`portee_mcp: None`, aucune trace). Ordre : `exiger`, validation de `order`, contact scopé (404), jour de Zurich, puis
les lectures.

**La source unique.**
- Le solde est la ligne du contact dans la balance âgée. `generate` et `generate_for_contact` passent par la même
  fonction privée `aged_rows`, au filtre `c.id = ?` facultatif.
- Le prédicat « ouverte » est écrit une fois (`OPEN_RECEIVABLE_INVOICE_SQL`, `invoices.rs`). Il est lu par la balance
  âgée, `open_invoices` et `due_dates_summary`.
- Le reste dû, le TTC, les frais et le TTC d'un avoir sont lus par les constantes et macros existantes ; aucun n'est
  recopié.
- L'ordre de la liste est celui de `imputation_order`.
- Le jour de Zurich vient de `lecture.aujourd_hui()`, et la date d'un rappel de `jour_suisse(sent_at.and_utc())`.

**Tests ajoutés : 24.** Recompte par `grep -c` des attributs, sur `5170161d5..HEAD`.

| Fichier | Tests |
|---|---|
| `customer_account_e2e.rs` | 13 |
| `kesh-db/tests/customer_accounts.rs` | 3 |
| Module `tests` de `customer_accounts.rs` | 3 |
| `kesh-report/tests/aged_receivables.rs` | 2 |
| `services_motif.rs` | 2 |
| Module `tests` de `comptes_clients.rs` | 1 |

**Rouges constatés (T1, `3bcfc2586`).**
- `customer_account_e2e` : 13 sur 13 en échec. Douze par le `404` de routage. Le treizième (`ac13`) échouait d'abord
  sur la contrainte `chk_users_password_hash_len` d'une fixture (empreinte `'x'`). La fixture a été corrigée avant le
  commit, et le binaire relancé : 13 échecs, dont 12 sur `left: 404`.
- Les autres binaires ne compilaient pas :
  - `aged_receivables` : E0432, `generate_for_contact` ;
  - `kesh-db --test customer_accounts` : E0425 et E0432 ;
  - lib de `kesh-db` : E0425 et E0422, `build_chronology` et `ChronologyRow` ;
  - `services_motif` : E0432, `comptes_clients`.
- Le littéral CSV de l'AC 17 a été relevé sur le code d'**avant** le refactor, par un binaire temporaire vert, puis
  supprimé.

**Mutations (T6) : 21 sur 21 rouges** (M1 à M20, M17 en deux, a et b). Elles ont été jouées sur le code vert par le
script déclaré `kesh-gate-logs/s721/mut.py`. Pour chacune, le script :
1. pose la mutation par remplacement exact (texte trouvé une seule fois) ;
2. lance nextest sur le test visé ;
3. restaure par le remplacement inverse ;
4. contrôle `git diff --quiet` sur le fichier ;
5. lance `touch`.

Test qui rougit, par mutation :

| Mutation | Test |
|---|---|
| M1 | ac3 |
| M2 | ac3 et `aged_generate_for_contact_is_the_contact_line` |
| M3 | ac3 et ac7 |
| M4 et M5 | ac4 |
| M6 | ac5 (route) |
| M7 | ac5 (dépôt et route) |
| M8 | ac7 |
| M9 et M10 | ac8 (dépôt et route) |
| M11 | ac9 |
| M12 | ac12 |
| M13 | ac6 (route et permutations) |
| M14 | ac10 |
| M15 | ac20 (dépôt) |
| M16 | ac3 (volet AC 19) |
| M17a | ac16 |
| M17b | ac5 (dépôt et route) |
| M18 | `compte_client_lit_le_contact_d_abord` |
| M19 | ac7 |
| M20 | ac7 |

Deux incidents, consignés :
- **M2** a d'abord été tuée au plafond mémoire pendant la compilation (`rc=137`), sans verdict. Rejouée : rouge.
- **M16** a d'abord porté un texte muté qui existait déjà ailleurs dans `invoices.rs` : la restauration a refusé, et
  le fichier est resté muté. Il a été restauré depuis git (`git checkout`, fichier commité), puis `touch`. Le script a
  reçu une garde contre ce cas ; la mutation, rejouée avec un texte unique, est rouge.

Après toutes les mutations, l'arbre est propre et le vert est rejoué : **60 tests, 60 réussis** (`vert-apres-mutations.log`). Binaires : `customer_account_e2e`, `services_motif`, `customer_accounts` (intégration et module du lib) et `aged_receivables`.

**Gates qui ont tourné** (sous `mem-guard` et le verrou ; base `kesh_721`, migrée puis peuplée par
`seed-dev-db.sql`) :
- `cargo fmt --all -- --check` : vert ;
- `cargo clippy --workspace --all-targets -- -D warnings` : vert, après deux corrections (alias de type pour deux
  tuples, `is_multiple_of`) ;
- nextest ciblé, **2027 tests, 2027 réussis, 6 ignorés** (`vert3.log`, résumé de nextest). Binaires :
  - `customer_account_e2e`, `services_motif`, `customer_accounts` ;
  - lib de `kesh-db` (entier), tout `kesh-report`, lib de `kesh-api` ;
  - `textes_coherents`, `test_schema_guard`, `lexique_sondes`, `date_du_jour_garde` ;
  - `reports_e2e`, `invoice_echeancier_e2e`, `services_rollout`, `invoice_ttc_e2e`.
- Un premier passage avait rendu 194 échecs, tous dans le lib de `kesh-db` : ces tests lisent `DATABASE_URL`, et
  `kesh_721` était vide (« Table 'kesh_721.companies' doesn't exist »). La base a été migrée et peuplée, puis tout
  était vert.

**Après la revue de code P1** : `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings`
rejoués sur l'arbre final (les journaux d'avant la dernière retouche ne comptaient pas) ; nextest ciblé (base `kesh_721`, `rem-P1-nextest.log`) : **1459 tests, 1459 réussis, 6 ignorés** (binaires `customer_account_e2e`, `services_motif`, `customer_accounts`, `aged_receivables`, `reports_e2e`, `invoice_echeancier_e2e`, `textes_coherents`, `lexique_sondes`, `arrondi_centime_garde`, `audit_route_registry`, tout `kesh-report`, lib de `kesh-api`). Écart au gate d'origine : `arrondi_centime_garde` et `audit_route_registry` ont tourné ici (verts) ; `mcp_*` n'a pas tourné. Le gate complet (`scripts/gate-ci.sh`, idefix) reste le garant de `mcp_*` et du reste. Avant cette revue, `arrondi_centime_garde`, `audit_route_registry` et `mcp_*` n'ont pas tourné au gate ciblé : ils sont couverts
par le gate complet (`scripts/gate-ci.sh`), lancé sur idefix.

**Non lancés** : le gate complet (`scripts/gate-ci.sh`), exigé par l'exception `kesh-db`, que l'orchestrateur lance
sur idefix ; l'E2E Playwright (aucun écran touché, la 72-2 porte l'écran).

**Écarts à la fiche, aucun de règle métier :**
- `at_centime` passe `pub(crate)` dans `invoice_reminders.rs`, pour que le dépôt rende ses frais sous la même forme.
- `generate_for_contact` rend `AgedBucket::zero()` (échelle 0) ; le service porte chaque montant à quatre décimales
  au moins (`a_l_echelle`, jamais d'arrondi), comme D14 le prévoit.
- `services_motif.rs` : trois gardes lexicales sont amendées, chacune d'une ligne commentée :
  - le nombre de fichiers de `services/` passe de 16 à 17 ;
  - `get_customer_account` entre dans `HANDLERS_MIGRES` ;
  - les fonctions de `routes/contacts.rs` passent de 5 à 6.
- `docs/MULTI-TENANT-SCOPING-PATTERNS.md` gagne une phrase : la route ne lit pas la société, et le contact est lu
  scopé, d'abord. Cette phrase n'est pas prévue par la fiche ; c'est de la propagation.
- La section « File List » de la fiche portait par erreur l'entrée P8 du Change Log : elle est déplacée en fin de
  Change Log, sans modification.
- Les cinq sites `paid_at IS NULL` restants sont `invoices.rs:456` et `:466` (filtres de la liste),
  `reconciliation_group_candidates.rs:223`, `dunning_eligibility.rs:101` et `reconciliation.rs:797`. Ils sont conformes à l'inventaire de D2 : grep T8 refait après le code.

**Scripts employés, déclarés :**
- `sed`, pour l'import de `aged_receivables.rs` ;
- des heredocs, pour les deux tests de `aged_receivables.rs` et la File List ;
- python :
  - l'insertion du littéral CSV, et le binaire temporaire `zz_tmp_csv_fige.rs`, supprimé ;
  - les trois gardes de `services_motif.rs` ;
  - les alias de type de `customer_accounts.rs` ;
  - le déplacement de l'entrée P8 ;
  - `mut.py` ;
- `sed -i`, pour la ligne `is_multiple_of` et une correction de libellé dans `api-external.md` (« échéance
  aujourd'hui ou plus tard »).

### File List
- `crates/kesh-db/src/repositories/customer_accounts.rs` (nouveau) — dépôt du compte client et ses tests unitaires.
- `crates/kesh-db/src/repositories/mod.rs` — déclaration du module.
- `crates/kesh-db/src/repositories/invoices.rs` — `OPEN_RECEIVABLE_INVOICE_SQL` ; `due_dates_summary` la lit.
- `crates/kesh-db/src/repositories/invoice_reminders.rs` — `at_centime` passe `pub(crate)`.
- `crates/kesh-db/tests/customer_accounts.rs` (nouveau) — lectures SQL du dépôt (AC 5, 8, 20).
- `crates/kesh-report/src/aged_receivables.rs` — `aged_rows` privée, `generate_for_contact`, `PartialEq`.
- `crates/kesh-report/src/lib.rs` — réexport `generate_aged_receivables_for_contact`.
- `crates/kesh-report/tests/aged_receivables.rs` — AC 1 et AC 17.
- `crates/kesh-api/src/services/comptes_clients.rs` (nouveau) — le service.
- `crates/kesh-api/src/services/mod.rs` — déclaration et table « Le compte d'un client ».
- `crates/kesh-api/src/routes/contacts.rs` — `CustomerAccountQuery`, `get_customer_account`.
- `crates/kesh-api/src/lib.rs` — la route.
- `crates/kesh-api/tests/customer_account_e2e.rs` (nouveau) — la route, AC 2 à 16, 19, 20.
- `crates/kesh-api/tests/services_motif.rs` — motif R7 et contact d'abord ; trois gardes lexicales amendées.
- `docs/api-external.md` — section de la route (R-M1 à R-M10, deux angles morts), ligne « Contacts » du § 7.
- `docs/MULTI-TENANT-SCOPING-PATTERNS.md` — la route dans l'invariant « company exists ».
- `_bmad-output/implementation-artifacts/72-1-fiche-compte-client.md`, `sprint-status.yaml` — statut.
- 2026-12-14 — **Revue de code P3 ciblée Sonnet : 0/0/0/1**, sur le commit `571d5217e` (rapport `kesh-gate-logs/s721/review-P3.md`). Le LOW, un brouillon qu'on disait testé à l'AC 6 alors qu'il l'est aux AC 3 et 5, est corrigé par l'orchestrateur et vérifié par `grep -nF`.
  - **Revue de code terminée en 3 passes**, sur une passe sans finding au-dessus de LOW.
  - **Tendance** (CRITICAL/HIGH/MEDIUM/LOW) : P1 Sonnet 0/0/1/7 → P2 Haiku ciblée 0/0/1/0 → P3 Sonnet ciblée 0/0/0/1.
  - Le statut reste `review` jusqu'au gate complet sur la tête finale.
- 2026-12-14 — **Story close (orchestrateur).** Gate complet vert sur idefix, tête `eba31e5b3`. La tête n'a pas bougé : le dernier commit de code est `382dbc0b9` ; `571d5217e` et `eba31e5b3` ne touchent que la fiche.
  - **Run 20261214-063543** : gate-ci 7625 réussis, 0 échec ; front-unit vert (425 fichiers).
  - **Son E2E s'est effondré** (87 échecs, `sqlx: pool timed out` en série dans `backend-e2e.log`). Il tournait en même temps que la compilation Rust du gate d'une autre branche : la cause est l'environnement, la story ne touche aucun écran.
  - **E2E rejoué seul (run 20261214-120610)** : 689 réussis, 7 échecs, les seuls KF-029, sans aucun `pool timed out`.

