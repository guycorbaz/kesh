# Story 72-6a-client-reste-client-refus : le rôle client ne se retire pas

Status: done

<!-- Fiche née du découpage de la 72-6 le 2026-12-14 (décision de Guy, après le recyclage de la validation P3). Elle porte
D1 à D10 de la fiche d'origine `72-6-client-reste-client.md` (gardée pour l'historique : validations P1 à P3, rapports
`kesh-gate-logs/s726/validation-P1.md` à `P3.md`). Sa sœur est la 72-6b (`72-6b-validation-pose-role-client.md`) : la
pose du rôle à la validation d'une facture, qui DÉPEND de la 72-6a. Traçabilité : ni la 72-6a ni la 72-6b n'ont d'issue
propre, à dessein ; leurs commits citent `refs #2083`, qui porte la décision de Guy du 2026-12-13 (Q1 de la fiche 72-1) ;
#2083 les rattache au milestone v0.27.1 (le Project Lead rattache). Recherche `gh issue list --state all --search` sur
« 72-6 client », « client reste client » et « case client décocher », 2026-12-14, sans résultat. Sans migration.
Release visée : v0.27.1 (c), avec ⚠️ en tête des notes (décision de Guy du 2026-12-14). -->

## Story

En tant que **Comptable**,
je veux que **la case « Client » d'un contact qui a des factures émises ne puisse pas être décochée**,
afin que le carnet d'adresses ne dise jamais « ce n'est pas un client » d'un contact qui nous doit de l'argent, et que le
compte client (72-1, 72-2), le solde en perte (72-7) et le niveau de confiance (#2103) reposent sur un rôle qui ne
disparaît pas après coup.

**Ce que cette story ne fait pas** : elle ne **pose** jamais le rôle. La pose du rôle « client » à la validation d'une
facture est la **72-6b**, qui dépend de celle-ci.

## Dépendance et découpage

- **La 72-6a ne dépend d'aucune autre story de l'Epic 72** (la 72-1, dont elle réemploie `CHRONOLOGY_INVOICE_SQL`, est
  fusionnée). **La 72-6b dépend de la 72-6a** : celle-ci pose le décompte des factures émises
  (`invoices::count_issued_by_contact`, `count_issued_by_contacts`), la constante partagée `CHRONOLOGY_INVOICE_SQL`
  (`pub(crate)` ou déplacée) et le refus `409 CONTACT_CLIENT_HAS_INVOICES` que la chaîne complète de la 72-6b exerce.
  **Ordre : 72-6a d'abord**, puis 72-6b (écrire à la fiche de la 72-6b qu'elle part de la tête de la 72-6a).
- **Pourquoi deux fiches** (décision de Guy du 2026-12-14) : la fiche d'origine touchait cinq modules (`kesh-db`,
  `kesh-api`, `kesh-i18n`, `frontend/contacts`, `frontend/invoices`), au seuil de la règle de splitting, et sa validation
  a **recyclé** à la passe P3 (défauts nés de la remédiation précédente). Le découpage suit la consigne de la règle :
  d'un côté le refus (ici, quatre modules), de l'autre la pose du rôle à la validation (72-6b, quatre modules).
- **Table de correspondance avec la fiche d'origine** : § *Correspondance avec la fiche d'origine*, en fin de fiche.

## La décision de Guy (2026-12-13, Q1 de la fiche 72-1)

> Un contact qui a des factures client doit rester un client. La case « client » est grisée, et Kesh refuse de la
> décocher tant que le contact a des factures **validées** ; les brouillons ne comptent pas. Aucune correction d'office
> des contacts existants. Sans migration.

## Les décisions de Guy du 2026-12-14 qui portent sur cette story (elles font foi)

1. **Une facture annulée par un avoir compte.** Guy : « si une facture client est tout ou partie remboursée, elle l'est
   automatiquement par un avoir ». Une facture émise reste donc une facture du client, même annulée. La phrase sous la
   case devient « **n factures émises** » (singulier et pluriel). Voir D1, AC 2, M3 et les règles A2 et A3 du manuel.
2. **Release `c`, avec ⚠️ en tête des notes de version**, sur le précédent de la v0.20.1 (`docs/api-external.md:86`). Le
   **champ omis** (`#[serde(default)] is_client: bool`, `routes/contacts.rs:132-133`) **ne change pas dans cette story** :
   **#2106 (P3), déjà ouverte** (« API : un PUT de contact sans isClient ou isSupplier retire le rôle en silence » ; son
   titre couvre aussi `isSupplier`, que la 72-6a ne garde pas : le `PUT /contacts/{id}` est un remplacement complet qui
   efface en silence les champs omis). L'AC 7 décrit ce comportement, sans l'approuver. Voir D8.
3. **Variantes simples retenues après la validation P3** (recyclage) : renvoi au tableau de « Dévalider une facture » pour
   les empêchements à la dévalidation (AC 3, règle A4).
4. *(Hors de cette fiche : la variante A, « valider une facture pose le rôle », est la 72-6b.)*

*Le découpage lui-même est un contenu neuf déclaré au Change Log : il ouvre une boucle de validation neuve.*

## Ce qui se lit au code (prémisses)

| Quoi | Où |
|---|---|
| Le rôle « client » est une **colonne booléenne** `contacts.is_client` (créée par `20260414000001_contacts.sql`, aucune migration depuis ne la touche) ; indépendante de `is_supplier` (un contact peut être les deux, ou aucun) | `crates/kesh-db/src/entities/contact.rs:181` (`Contact`), `:225` (`NewContact`), `:266` (`ContactUpdate`) |
| Champ d'API : `isClient`, **`#[serde(default)] bool`** sur la création **et sur la modification** : un `PUT` qui omet `isClient` le prend pour `false` (le `PUT` est un remplacement complet) | `crates/kesh-api/src/routes/contacts.rs:64` (filtre de liste), `:90` (`CreateContactRequest`), `:133` (`UpdateContactRequest`), `:180` (`ContactResponse`) |
| Case du formulaire : `formIsClient`, case à cocher libellée `contact-form-is-client` ; envoyée dans la charge utile du `submitForm` | `frontend/src/routes/(app)/contacts/+page.svelte:447` (`openEdit`), `:567` (charge utile), `:1034-1038` (case) |
| **Seul chemin de modification d'un contact existant** : `PUT /api/v1/contacts/{id}` → `update_contact` → `contacts::update`, dont l'`UPDATE contacts SET … is_client = ? …` est, **dans l'état de la tête de la 72-6a**, la seule instruction qui change `is_client` d'une ligne existante (la 72-6b en ajoute une : la pose à la validation) | `routes/contacts.rs:756-822` ; `crates/kesh-db/src/repositories/contacts.rs:524` (`update`), `:578` (l'`UPDATE`), `:590` (`.bind(changes.is_client)`) |
| Verrou de version : `update` lit le contact (`FIND_BY_ID_SQL`), refuse un archivé (`IllegalStateTransition`), puis `c.version != version` → `OptimisticLockConflict` (409), **avant** le court-circuit « rien n'a changé » (`is_no_op_change`, `:496`) ; `is_client` est comparé à `:501` | `repositories/contacts.rs:535-563` |
| Audit : `contact.updated` avec `{before, after}` ; `isClient` est dans l'instantané | `repositories/contacts.rs:54`, `:625-640` (`audit_details`, `insert_in_tx`) |
| Statuts d'une facture client : `draft`, `validated`, `cancelled` (CHECK `chk_invoices_status`) ; **« payée » n'est pas un statut** : `paid_at` posé sur une facture qui reste `validated` | `crates/kesh-db/migrations/20260416000001_invoices.sql:33-34` ; `entities/invoice.rs:44-53` (`paid_at`) |
| `cancelled` ne s'atteint que par l'**émission d'un avoir** (`UPDATE invoices SET status = 'cancelled' … AND status = 'validated'`), refusée si la facture a un règlement | `repositories/credit_notes.rs:846-852` |
| Un avoir est toujours rattaché à **une facture déjà validée** (`credit_notes.invoice_id`) : il n'ajoute aucun contact que ses factures n'ont déjà | `entities/credit_note.rs` ; `credit_notes.rs:429-448` |
| La **dévalidation** (`validated → draft`) existe : le décompte peut retomber à zéro | `repositories/invoices.rs:1665` (`unvalidate`) |
| La dévalidation (`unvalidate`) : motifs de refus, dans l'ordre `INVOICE_HAS_SETTLEMENTS → INVOICE_CREDITED → INVOICE_HAS_REMINDERS → INVOICE_EMAILED → MATCHED_BANK_TRANSACTION → FISCAL_YEAR_CLOSED → LATER_FISCAL_YEAR_CLOSED → ENTRY_IS_REVERSED → PERIOD_LOCKED → ENTRY_LETTERED` ; elle n'accepte qu'une facture `validated` (donc jamais une `cancelled`) | `repositories/invoices.rs:1635-1648` (doc-comment), `:1686-1690` (le statut) |
| La chronologie du compte client (72-1) tient pour « facture du compte » : `validated`, ou `cancelled` avec un avoir émis. La constante est **privée** à `customer_accounts.rs` (alias `i` requis) | `repositories/customer_accounts.rs:212` (`CHRONOLOGY_INVOICE_SQL`) |
| La création d'une facture ne contrôle pas `is_client` du contact | `repositories/invoices.rs:860` (`INSERT`) ; aucune lecture de `is_client` dans `routes/invoices.rs` |
| `contact_response_with_label` sert la liste, la fiche, la création, la modification **et l'archivage** | `routes/contacts.rs:539`, appels `:624`, `:650`, `:750`, `:816`, `:840` |
| `FIND_BY_ID_SQL` ne filtre que sur `id` ; `contacts::update` ne reçoit pas de `company_id` : la société d'un contact se lit sur `before.company_id` | `repositories/contacts.rs:42-45`, `:524` |
| Le schéma n'a **pas** de clé étrangère composite : `fk_invoices_contact` porte sur `contacts(id)` seul, donc une facture d'une société peut (en SQL brut) viser le contact d'une autre | `migrations/20260416000001_invoices.sql:31-32` |
| Refus d'état déjà rendus en `409` avec un code constant et un message des quatre locales | `crates/kesh-api/src/errors.rs:7011` (`ILLEGAL_STATE_TRANSITION`), `:6992-7010` (`PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT` avec `details`) ; `crates/kesh-api/tests/textes_coherents.rs:913` (garde des clés) |
| Précédent du repli i18n d'un indice sous un champ grisé | `contact-form-payment-terms-disabled-hint` (`fr-CH/messages.ftl:602`) ; `+page.svelte:1197-1203` |

### L'inventaire clos des sites qui écrivent `is_client`

*CLAUDE.md § Inventorier les sites NON RÉSOLUS : l'ensemble clos, chaque site résolu ou assumé.* Source : `grep -rn
"is_client"` sur `crates/`, `scripts/`, `frontend/src`, `docs/`, puis `INSERT INTO contacts|UPDATE contacts` (2026-12-14,
tête `e104db8b5`, reprise sur la tête `29d940ec4` à la remédiation du 2026-12-14). Le code de production n'avait **deux**
écritures SQL de la colonne (création, modification) ; la variante A (72-6b) en ajoute **une** : la pose du rôle par la
validation d'une facture (site 11, **traité par la 72-6b**).

| # | Site | Écrit | Traitement |
|---|---|---|---|
| 1 | `contacts::update` (`repositories/contacts.rs:578`), seul appelant de production : `routes/contacts.rs:810` (`PUT /contacts/{id}`) — **et c'est aussi l'API externe** (une clé `read-write` atteint la même route, `docs/api-external.md` § 6) | décoche (et coche) | **Résolu : le refus se pose ici**, dans la transaction du dépôt (AC 1 à 5), donc pour tout appelant présent ou futur. |
| 2 | `contacts::create` (`repositories/contacts.rs:266`) ; appelants : `routes/contacts.rs:744` (`POST /contacts`), `kesh-seed/src/pieges.rs:560-561` (fixtures de test piégées, `#[cfg(feature = "pieges")]` : **ce n'est pas la démonstration**, `seed_demo` ne crée aucun contact) | pose à la création | **Hors règle** : un contact neuf n'a aucune facture ; il peut naître non client (fournisseur seul) ; **la validation de sa première facture lui pose le rôle** (72-6b, site 11). Aucun code ici. |
| 3 | Restauration d'une sauvegarde (`backup.rs`, table `contacts` à `:126`) et import `.keshbackup` (`admin_backup/import.rs`) | recopie la table entière | **Angle mort assumé** : restaurer rend l'état de la source, factures **et** contacts ensemble ; aucune correction d'office (décision de Guy). Une source déjà incohérente (contact décoché avant la 72-6, avec des factures) reste telle quelle. Écrit au manuel (AC 14, règle A6). |
| 4 | Import d'installation et export CSV (`exports/csv_tables.rs:482-514`) | lecture seule / recopie | Idem 3 ; l'export ne fait que lire. |
| 5 | Migrations et `backfill.rs` | `backfill.rs:246-253` ne touche que `client_number` ; aucune migration n'écrit `is_client` | Rien. **La 72-6 (a et b) n'ajoute ni migration ni rattrapage** (« aucune correction d'office »). |
| 6 | MCP (`mcp/outils/contacts.rs`) | **lecture seule** (`kesh_contacts`, portée `ContactsRead` ; aucune portée d'écriture sur les contacts, `grep ContactsWrite` vide) | Rien : la garde de `contacts::update` (site 1) couvre d'ailleurs tout futur outil d'écriture. |
| 7 | Imports bancaires et fournisseurs (Stripe, PayPal, Wise, `imported_supplier_invoices`, `bank_imports`) | aucun n'appelle `contacts::create`/`update` (`grep` : seuls `routes/contacts.rs`, `pieges.rs` et des tests) ; l'écran fournisseur crée par `POST /contacts` avec `isClient: false` (`SupplierCreatePanel.svelte:133`) | Rien. |
| 8 | Fusion de contacts | **n'existe pas** (les occurrences de « fusion/merge » du dépôt portent sur des relevés, l'audit et des utilisateurs, non sur des contacts) | Rien. Si une fusion naît un jour, elle appelle `contacts::update` ou doit reprendre la règle : à écrire alors. |
| 9 | `UPDATE contacts SET active = FALSE …` (`archive`, `:687`) | `active`, jamais `is_client` | Rien. |
| 10 | Tests, fixtures, `test_fixtures.rs:597`, `pre_upgrade_backup/tests.rs:260`, `scripts/seed-dev-db.sql` | insèrent des contacts de test | Hors production ; ceux qui `update` un contact à factures avec `isClient: false` — ou **sans** `isClient`, ce qui revient au même — sont à inventorier à l'étape 0 du développement (tâche 0.2). |
| 11 | `contacts::ensure_client_in_tx` (neuf, `repositories/contacts.rs`), appelée par `invoices::validate_invoice` | coche (jamais ne décoche) | **Traité par la 72-6b** (D1 de la 72-6b, AC 1 à 6 de la 72-6b). Rien dans la 72-6a. |

**Conclusion pour la 72-6a** : un seul site de production modifie le rôle d'un contact existant dans cette story : n° 1
(la décoche, refusée si le contact a des factures émises). Il se pose dans le **dépôt**, non dans la route, pour qu'aucun
chemin futur ne le contourne ; la route ne fait que traduire l'erreur et rendre l'information. *(Avec la 72-6b : deux
sites, n° 1 et n° 11.)*

## Décisions de la fiche

- **D1 — Quelles factures comptent : les factures émises, `validated` et `cancelled` par un avoir** (décision de Guy du
  2026-12-14, point 1). Le critère de Guy est « factures **validées** ; les brouillons ne comptent pas », précisé ainsi :
  « si une facture client est tout ou partie remboursée, elle l'est automatiquement par un avoir » : une facture émise
  reste une facture du client, même annulée. Une facture **validée** compte, **payée ou non** (`paid_at` ne change pas le
  statut) ; une facture **annulée par un avoir** compte aussi. Un brouillon ne compte pas. **Un avoir ne compte pas à
  part** : il est toujours attaché à une facture que D1 compte déjà. **Le critère réemploie la constante
  `CHRONOLOGY_INVOICE_SQL`** (`customer_accounts.rs:212`, qui exige un avoir `issued` pour une `cancelled`), promue
  `pub(crate)` — ou déplacée à côté d'`OPEN_RECEIVABLE_INVOICE_SQL` dans `invoices.rs` — pour qu'il n'y ait **qu'une**
  définition de « facture du compte » (DRY). Le décompte est
  `SELECT COUNT(*) FROM invoices i WHERE i.company_id = ? AND i.contact_id = ? AND {CHRONOLOGY_INVOICE_SQL}`.
  *Au code, les deux lectures coïncident (seule l'émission d'un avoir pose `cancelled`, `credit_notes.rs:849`, et aucun
  `UPDATE credit_notes SET status` n'existe) ; elles divergent sur une donnée restaurée ou ancienne : une `cancelled`
  sans avoir émis ne compte pas, comme à la chronologie (AC 2).* **Le décompte lit la société de `before.company_id`**
  (`contacts::update` ne reçoit pas de `company_id`, `FIND_BY_ID_SQL` ne filtre que sur `id`).
  *Motif (le seul qui tienne) : la facture a été **émise** — elle a eu son numéro et son écriture, elle figure à la
  chronologie du compte client. Ce n'est pas que décocher « casserait » le compte : le compte lit tout contact, client ou
  non (72-1, D11, `services/comptes_clients.rs:86-93`).*
- **D2 — Le refus ne porte que sur la décoche.** Le refus s'applique quand `before.is_client && !changes.is_client` et
  que le décompte de D1 est > 0. Un contact **déjà non client** (avant la 72-6, avec des factures) se modifie comme
  avant : changer son téléphone n'est pas refusé, et on peut **cocher** sa case. *Motif : « aucune correction
  d'office » ; ne pas rendre ces fiches intouchables.* (Un tel contact devient client à la validation de sa prochaine
  facture : 72-6b.)
- **D3 — Le refus se pose dans `contacts::update`, dans la transaction**, après le verrou de version
  (`OptimisticLockConflict` d'abord : inutile de dire pourquoi si l'état lu n'est plus celui du client, comme
  `unvalidate`, `invoices.rs:1690`) et **avant** l'`UPDATE`. Le court-circuit « rien n'a changé » (`is_no_op_change`)
  passe avant : un `PUT` qui laisse `is_client` à `true` n'appelle jamais le décompte. *(La garde
  `before.is_client && !changes.is_client` ne peut de toute façon pas se déclencher sur un changement nul : l'ordre
  entre elle et `is_no_op_change` n'est pas observable ; voir M10.)*
- **D4 — `409 Conflict`, code `CONTACT_CLIENT_HAS_INVOICES`, `details: { "invoiceCount": n }`.** Un refus d'**état**
  se rend en 409 dans tout le dépôt (`ILLEGAL_STATE_TRANSITION`, `PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`,
  `CLIENT_NUMBER_ALREADY_EXISTS`) ; `422` n'est pas la convention de ce refus (les validations de champ sont des
  `400 VALIDATION_ERROR`, et celle-ci ne porte pas sur la forme de la charge utile). Variante de `DbError` neuve
  `ContactClientHasInvoices { count: i64 }`, mappée dans `errors.rs` comme `ProjectReassignmentGroupedSettlement`
  (corps construit à la main, message du catalogue `error-contact-client-has-invoices`, `details`).
- **D5 — Le décompte voyage avec le contact.** `ContactResponse` reçoit `clientInvoiceCount: Option<i64>` (absent, donc
  omis, là où `ContactResponse::from` est appelé sans lecture : `imported_supplier_invoices.rs:440`). La **liste** le
  calcule **par une seule requête groupée** sur les identifiants de la page (`GROUP BY contact_id`, au plus **100** lignes,
  borne de `LIMITE_MAX`, `services/carnet.rs:30`), la **fiche**, la **création**, la **modification** et l'**archivage**
  (`contact_response_with_label` sert aussi `routes/contacts.rs:840`) par une requête simple : l'archivage rend donc le
  décompte, comme la fiche. **La requête groupée porte le même filtre `i.company_id = ?` que le décompte simple** (le schéma
  permet le même `contact_id` dans deux sociétés, `20260416000001_invoices.sql:31-32`) : mutation M7. Un ajout de champ à
  la réponse est une release `c` (§ *Versions de l'API*). **Aucune colonne ne s'ajoute à `contacts`** : ni
  `Contact`, ni `COLUMNS`, ni la projection exhaustive du MCP (`mcp/outils/contacts.rs:151-178`) ne bougent.
- **D6 — L'écran : case grisée, phrase sous la case, pas de bulle.** Quand le contact édité est client et que
  `clientInvoiceCount > 0`, la case est `disabled` (cochée) et une phrase s'affiche **sous elle**, rattachée par
  `aria-describedby` : « Ce contact a { n } factures émises : il reste client. » (« Ce contact a 1 facture émise : il
  reste client. » au singulier, convention `-one` du dépôt). Une
  bulle d'aide ne se lit ni au clavier ni au doigt ; le précédent du dépôt est la phrase sous le champ grisé
  (`contact-form-payment-terms-disabled-hint`). **Un seul état** commande la case, la phrase et sa clé : `lockedInvoiceCount`
  (nombre appris du serveur), initialisé à `c.clientInvoiceCount ?? 0` à `openEdit` et mis à jour au `409` (D7) ; `disabled`,
  la phrase, `aria-describedby` et le choix de la clé `-one` ou plurielle s'en déduisent, **jamais** de
  `editing.clientInvoiceCount` seul (périmé après un `409`). La case reçoit `data-testid="contact-form-is-client"` et la
  phrase `data-testid="contact-form-is-client-locked-hint"` (la garde KF-043 interdit de viser un libellé traduit). La case reste **cochée dans la charge utile** : un champ `disabled`
  ne sort pas de la requête, mais `formIsClient` est lu par `submitForm`, non le DOM.
- **D7 — Le serveur reste maître.** L'écran peut être périmé (une facture validée entre-temps) : le `409` est alors
  traduit par l'écran, qui **recoche** la case, affiche **sous la case** la phrase de D6 avec le nombre du serveur
  (`details.invoiceCount`), émet une **notification d'erreur dont le texte est le message du serveur** (`err.message`,
  `error-contact-client-has-invoices` : « Ce contact a des factures émises : il reste client. »), et recharge la liste ;
  il ne retombe pas dans le `else` générique de `submitForm` (`+page.svelte:631`).
- **D8 — Le `PUT` qui omet `isClient` : constaté, non modifié.** `UpdateContactRequest.is_client` est
  `#[serde(default)] bool` (`routes/contacts.rs:132-133`, comme `is_supplier` et tous les champs facultatifs) : un `PUT`
  qui omet `isClient` le lit `false`, et **retire en silence le rôle** d'un contact sans facture (le `200` ne le dit pas ;
  seul l'audit garde `before/after`). **Cette story ne change pas ce comportement** (décision de Guy du 2026-12-14,
  point 2) : conséquence, un client d'API qui modifie un contact **à factures émises** sans renvoyer `isClient: true`
  recevra le refus de D4. C'est une **conséquence constatée**, non un comportement approuvé : le guide de l'API le dit
  (AC 15) comme un piège à connaître, et il est suivi par **#2106 (P3), déjà ouverte** (« API : un PUT de contact sans
  isClient ou isSupplier retire le rôle en silence » ; son titre couvre aussi `isSupplier`, que la 72-6a ne garde pas),
  hors de cette story.
  Classement de la release : `c`, **avec ⚠️ en tête des notes** (précédent de la v0.20.1, `docs/api-external.md:86`).
- **D9 — Concurrence : un seul angle mort assumé (E3).** Sous `REPEATABLE READ`, un entrelacement entre la validation
  d'une facture (T1) et la modification du même contact (T2, `contacts::update`) reste possible. *(Les deux autres
  entrelacements de la fiche d'origine, E2 et E5, concernent la lecture du contact **par la pose du rôle** : ils sont
  fermés par la 72-6b, D2 de cette fiche.)*
  - **E3 — angle mort assumé, seul.** T2 compte les factures émises (la facture de T1 est encore un brouillon pour
    lui), T1 valide et commite (aucune pose de rôle ici : si le contact est déjà client, la 72-6b n'écrit rien non plus),
    puis l'`UPDATE … WHERE version = ?` de T2 passe : la facture est validée, le contact décoché (instantané `REPEATABLE
    READ` de la transaction de `update`, qui ne voit jamais la validation de T1). Cela ne fausse ni les comptes ni les
    données (le contact se recoche, ou reçoit le rôle à la validation suivante, 72-6b) : *les cas rares s'écrivent, ils ne
    se codent pas* (CLAUDE.md, décision de Guy du 2026-12-04). Une phrase au manuel (règle A9) ; aucun verrou ajouté à
    `contacts::update`. *(Si Guy le voulait un jour : un `SELECT COUNT(*) … LOCK IN SHARE MODE` dans `update` fermerait E3
    sans cycle ; hors périmètre.)*
  - **Ordre des verrous** (lu avec la 72-6b) : `contacts::update` prend le contact (verrou de ligne de l'`UPDATE`) et
    **lit** le décompte des factures par une lecture cohérente, **sans verrou** : il ne demande **jamais** de verrou sur
    une facture, donc aucun cycle facture → contact → facture avec la validation de la 72-6b.
- **D10 — Ce que la 72-6a ne prépare pas, et ne gêne pas (#2103).** La demande #2103 (niveau de confiance du client :
  normal, paiement d'avance, bloqué ; migration, v0.28.0) dépend de la 72-6 (a et b) et de la 72-7. La 72-6a n'ajoute **ni
  colonne, ni champ d'entité, ni état** : `Contact`, `ContactUpdate`, `is_no_op_change`, `COLUMNS` et `FIND_BY_ID_SQL`
  restent tels quels, de sorte que la #2103 y ajoute sa colonne sans conflit. Le décompte est un champ de **réponse**
  (D5), pas de l'entité. Un client « bloqué » reste un client : la garde ne regarde jamais le niveau.

## Critères d'acceptation

*Littéraux exacts ; chaque AC est un test (tâche 5), vu rouge avant le correctif (§ Mutations).*

**Dépôt (`kesh-db`, `contacts::update`)**

1. **Refus.** Un contact `is_client = true` ayant **une** facture `validated` : `update` avec `is_client = false` rend
   `Err(DbError::ContactClientHasInvoices { count: 1 })` ; **rien n'est écrit** : `is_client` reste `true`, `version`
   inchangée, **aucune ligne** `contact.updated` ajoutée à `audit_log`.
2. **Ce qui compte (D1, décision de Guy du 2026-12-14).** Même refus avec `count: 3` pour trois factures émises (une
   `validated` non payée, une `validated` avec `paid_at` posé, une `cancelled` portant un avoir `issued`) ; un contact
   dont **l'unique** facture est `cancelled` par un avoir `issued` ne se décoche **pas** (`count: 1`). **Ne comptent
   pas** : un brouillon ; la facture d'un autre contact ; **la facture d'une autre société portant le même
   `contact_id`**, insérée **en SQL brut dans le test** (le schéma le permet : `fk_invoices_contact` porte sur
   `contacts(id)` seul, `20260416000001_invoices.sql:31-32`) ; une facture `cancelled` **sans** avoir `issued` (donnée
   restaurée ou ancienne : même définition que la chronologie, `CHRONOLOGY_INVOICE_SQL`). Un contact qui n'a que des
   brouillons se décoche (`Ok`, `is_client = false`, `version + 1`). Le décompte lit la société de `before.company_id`.
3. **Dévalidation.** Après `unvalidate` de sa seule facture validée, le même contact se décoche. *(Les empêchements à la dévalidation et la
   façon de les lever sont au tableau de « Dévalider une facture » (`facturation.tex`, `\ref{sec:suppression-facture}`) ;
   la fiche ne les recopie pas. Seule certitude : l'avoir, l'e-mail envoyé et les rappels rendent une facture définitive,
   et son contact reste alors client.)*
4. **La décoche seule (D2).** Un contact `is_client = false` ayant des factures émises : `update` avec
   `is_client = false` et un autre champ changé (téléphone) réussit ; `update` avec `is_client = true` réussit. Un contact
   `is_client = true` à factures dont on change le téléphone en gardant `is_client = true` réussit.
5. **Ordre des refus (D3).** Version périmée **et** décoche interdite : `OptimisticLockConflict`, pas le refus de la
   72-6a ; contact archivé : `IllegalStateTransition`, comme avant.

**Route (`kesh-api`)**

6. **Le refus rendu.** `PUT /api/v1/contacts/{id}` qui décoche un client à une facture émise rend **`409`**, corps
   `{"error":{"code":"CONTACT_CLIENT_HAS_INVOICES","message":"…","details":{"invoiceCount":1}}}` ; le message vient du
   catalogue (`error-contact-client-has-invoices`, quatre locales, repli compris : garde de `textes_coherents.rs`).
   Le contact lu ensuite par `GET` est inchangé (`isClient: true`, même `version`).
7. **Le `PUT` qui omet `isClient` (D8) : ce que fait le code, sans l'approuver.** Le même contact, `PUT` sans
   `isClient` : le champ omis est lu `false`, donc `409 CONTACT_CLIENT_HAS_INVOICES`. Un contact client **sans** facture
   émise, `PUT` sans `isClient` : `200`, `isClient: false` — le comportement actuel du champ omis, que cette story ne
   modifie pas ; le test le **constate** et porte en commentaire la référence **`#2106`** (commentaire du test), pour qu'on le
   retire quand elle sera traitée.
8. **Le décompte dans les réponses (D5).** `GET /contacts` (liste de deux contacts : l'un à 2 factures émises, l'autre
   à un brouillon seul) rend `clientInvoiceCount: 2` et `0` ; `GET /contacts/{id}`, `POST`, `PUT` et **l'archivage**
   (`PUT /contacts/{id}/archive`, `lib.rs:755-756`) le rendent aussi ; le **dépôt** a un test de `count_issued_by_contacts` (N
   identifiants, **une** requête, une `HashMap` : les contacts sans facture émise y valent `0`) ; la liste n'appelle que
   cette fonction groupée (M13, tuée par lecture) ; **la facture d'une autre société portant le même `contact_id`**, insérée
   en SQL brut, ne compte pas dans la requête groupée (M7). Une réponse de `imported_supplier_invoices` (candidats) n'a pas le
   champ.
9. **API externe.** Une clé `read-write` obtient le même `409` ; le même corps (la route est la même). Une clé `read`
   garde son `403` d'avant (le refus de la 72-6a n'est atteint qu'après les droits).
10. **Audit.** Le refus n'écrit **rien** à l'audit (pas de `contact.updated`) ; un `PUT` accepté qui décoche un contact
    sans facture écrit comme avant `contact.updated` avec `before.isClient = true`, `after.isClient = false`.

**Écran (`frontend/contacts`)**

11. **Case grisée.** Édition d'un contact client dont `clientInvoiceCount = 3` : la case `Client` est `disabled` et
    cochée ; la phrase « Ce contact a 3 factures émises : il reste client. » est sous elle ; `aria-describedby` de la
    case désigne cette phrase. Pour `clientInvoiceCount = 1` : « Ce contact a 1 facture émise : il reste client. »
    (singulier). Pour `clientInvoiceCount = 0`, pour un contact non client (même à factures) et pour la **création** :
    case active, aucune phrase.
12. **Charge utile.** L'enregistrement d'un contact à case grisée envoie `isClient: true`.
13. **Écran périmé (D7).** La liste dit `clientInvoiceCount: 0` mais le serveur répond `409 CONTACT_CLIENT_HAS_INVOICES`
    avec `details.invoiceCount: 2` : le formulaire reste ouvert, la case est recochée et désactivée, la phrase « Ce
    contact a 2 factures émises : il reste client. » s'affiche **sous la case**, **une notification d'erreur** s'affiche
    avec, pour texte, le **message du serveur** (« Ce contact a des factures émises : il reste client. »), le reste de la
    saisie est conservé, la liste est rechargée. Le `409 OPTIMISTIC_LOCK_CONFLICT` garde son dialogue.

**Manuel et documentation**

14. **Le manuel écrit chaque règle (tâche « manuel »).** Les neuf règles A1 à A9 de la section *Manuel* ci-dessous figurent
    au chapitre `carnet-d-adresses.tex` et, pour la question qu'un utilisateur se pose, à la FAQ ; **le chapitre décrit
    d'abord les cases « Client » et « Fournisseur »** (il ne les décrit pas aujourd'hui : sa liste des champs,
    `carnet-d-adresses.tex:14-24`, n'en dit rien).
15. **Le guide de l'API et les notes de version.** `docs/api-external.md` documente, **avec un ⚠️ en tête, sur le modèle
    de la v0.20.1 (`:86`)** : le code `CONTACT_CLIENT_HAS_INVOICES` (409, `details.invoiceCount`) ; le champ
    `clientInvoiceCount` des réponses du carnet ; et le piège du `PUT /contacts/{id}`, **remplacement complet** où
    un champ omis vaut `false` ou s'efface — `isClient` comme tous les autres — de sorte que l'omission de `isClient`
    sur un contact à factures émises est refusée. Les *Notes de version* portent le même ⚠️ **en tête**.
16. **Aucune migration, aucune correction d'office.** `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé ;
    `git diff` ne porte aucune écriture de `is_client` hors de `contacts::update` ;
    `grep -rn "is_client" crates/kesh-db/migrations crates/kesh-db/src/backfill.rs` n'apporte rien de neuf ; un contact
    décoché avant la 72-6, avec des factures, reste non client après la montée de version (test du dépôt sur ce contact,
    AC 4 ; M17 tuée par lecture).

## Tâches

- [x] **Tâche 0 — Étape 0 du développement** (AC: 16)
  - [x] 0.1 Reprendre `main` si la tête de l'Epic 72 a bougé ; relire les lignes citées **contre la tête réelle** (elles ont été
    relevées sur `e104db8b5`, `29d940ec4`, puis `430381836` ; le dépôt a pu changer).
  - [x] 0.2 Inventorier les tests existants qui décochent un client à factures **ou qui l'écrasent sans le dire**. Le grep
    couvre **les deux formes** — Rust `is_client: false` et JSON `"isClient": false` (deux sites dans les tests d'API) — **et
    les `PUT` qui omettent `isClient`** : `grep -rnE "isClient\"?: *false|is_client: *false" crates/*/tests crates/*/src
    frontend/tests` **plus** la liste de tous les `PUT …/contacts/{` de `crates/kesh-api/tests/` (la commande, non un
    décompte, qui se refait à l'étape 0) ; pour chacun, noter s'il porte `isClient` et si le contact a des factures émises. Ceux qui
    attendent un `200` se corrigent, ou se convertissent en tests du refus.
- [x] **Tâche 1 — Dépôt** (AC: 1-5)
  - [x] 1.1 `DbError::ContactClientHasInvoices { count: i64 }` (`kesh-db/src/errors.rs`, avec le code `CONTACT_CLIENT_HAS_INVOICES` à la table des codes, `:3180-3240`).
  - [x] 1.2 `invoices::count_issued_by_contact` (`COUNT(*)`, D1) et `count_issued_by_contacts` (groupée, D5), exécutables sur une
    transaction ; rangées dans `repositories/invoices.rs` à côté de leurs voisines (pas de dépôt neuf). Le prédicat est
    **`CHRONOLOGY_INVOICE_SQL`** (D1), promue `pub(crate)` ou déplacée à côté d'`OPEN_RECEIVABLE_INVOICE_SQL` : une seule
    définition (DRY).
  - [x] 1.3 La garde dans `contacts::update`, entre le court-circuit no-op et l'`UPDATE` (`repositories/contacts.rs:~575`) :
    `if before.is_client && !changes.is_client { count > 0 → rollback, Err }`, société lue sur `before.company_id`.
    Doc-comment de la fonction mis à jour.
- [x] **Tâche 2 — Route** (AC: 6-10)
  - [x] 2.1 `errors.rs` : le bras de `DbError::ContactClientHasInvoices` (409, `details.invoiceCount`, clé `error-contact-client-has-invoices`) ;
    ligne de `textes_coherents.rs` (`("error-contact-client-has-invoices", 1, &[])`).
  - [x] 2.2 `ContactResponse.client_invoice_count: Option<i64>` (`skip_serializing_if`), renseigné par `contact_response_with_label` ou ses appelants
    (liste groupée, fiche, création, modification, **archivage**) ; `contact_response_with_label` (`routes/contacts.rs:539`) reçoit le décompte.
  - [x] 2.3 Ne pas toucher `Contact`, `COLUMNS`, `services/carnet.rs`, `mcp/outils/contacts.rs` (D10). Si la liste passe par
    `carnet::lister`, le décompte se lit dans la route, après la page.
- [x] **Tâche 3 — Catalogues i18n** (AC: 6, 11, 13) : quatre locales, un seul bloc par epic.
  - [x] 3.1 `error-contact-client-has-invoices` (message serveur, sans compteur : « Ce contact a des factures émises : il reste client. »).
  - [x] 3.2 `contact-form-is-client-locked-hint` et `contact-form-is-client-locked-hint-one` (avec `{ $count }`), repli `i18nMsg` dans `+page.svelte`.
  - [x] 3.3 Vérifier `lint-i18n-ownership` et `i18n-keys.test.ts` (`sitesTotal` se recompte depuis la source).
- [x] **Tâche 4 — Écran** (AC: 11-13)
  - [x] 4.1 `contacts.types.ts` : `clientInvoiceCount?: number`.
  - [x] 4.2 `+page.svelte` des contacts : `disabled` de la case, phrase, `aria-describedby`, bras `CONTACT_CLIENT_HAS_INVOICES` de `submitForm` (D7) ;
    état unique `lockedInvoiceCount` et deux `data-testid` (`contact-form-is-client`, `contact-form-is-client-locked-hint`), D6.
  - [x] 4.3 **Recette visuelle** (CLAUDE.md) : captures de **chaque état touché** (case active sans facture ;
    case grisée avec phrase au pluriel ; au singulier ; contact non client à factures, case active ; refus d'un écran périmé),
    thème clair seulement, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue de code.
    **La base de démonstration (`seed_demo`) ne crée ni contact ni facture** (`grep contacts crates/kesh-seed/src/lib.rs` est
    vide ; `pieges.rs` est un module de fixtures de test, non la démonstration) : les captures se prennent sur une base de
    démonstration où l'on **crée à la main des contacts et des factures inventés**.
- [x] **Tâche 5 — Tests** (AC: 1-13), tous **vus rouges** avant le correctif (§ Mutations)
  - [x] 5.1 `kesh-db` : tests `#[sqlx::test]` du dépôt (AC 1-5), dont le contact décoché d'avant (AC 4, 16), l'insertion en SQL
    brut d'une facture d'une autre société portant le `contact_id` d'un contact de A (AC 2, 8) et `count_issued_by_contacts` (AC 8).
  - [x] 5.2 `kesh-api` : `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs` (AC 6-10) ; test unitaire du bras d'`errors.rs`.
  - [x] 5.3 `frontend` : `contacts-page.test.ts` (AC 11-13) ; **E2E Playwright** : un parcours « décocher un client à factures »
    (dernier commit de code, suite complète en local, `docs/testing.md`).
- [x] **Tâche 6 — Manuel** (AC: 14) — voir § *Manuel*. **D'abord** décrire les cases « Client » et « Fournisseur » à la liste des champs
  de `carnet-d-adresses.tex` (`:14-24`, qui n'en dit rien), **puis** les neuf règles et la FAQ.
- [x] **Tâche 7 — Guide de l'API `docs/api-external.md`** (AC: 15) : le guide n'a aucune section sur `PUT /contacts/{id}` (la ligne
  `:237` dit `POST /contacts, …`) ; **créer** `### Modifier un contact — PUT /api/v1/contacts/{id}` (avant `### Le compte d'un
  client`, `:658`), avec en tête le ⚠️ du 409 `CONTACT_CLIENT_HAS_INVOICES` (`details.invoiceCount`) et de l'omission de
  `isClient` (D8), sur le modèle de `:86` ; y dire le champ `clientInvoiceCount` des réponses de `GET /contacts`,
  `GET /contacts/{id}`, `POST`, `PUT` et de l'archivage (absent des candidats de `…/supplier-candidates`, `:1490`) ; la ligne
  des contacts (`:237`) ; relire `:727` (« un contact … qui n'est pas (ou plus) client se lit aussi ») : vrai pour un
  contact décoché avant cette version, son « plus » devient rare.
- [x] **Tâche 8 — Notes de version** (AC: 15) : § *Notes de version* ci-dessous, avec leur ⚠️ en tête, pour le CHANGELOG assemblé à l'intégration.
- [x] **Tâche 9 — Propagation** : grep de la **valeur** `is_client|isClient` sur le dépôt après le patch (code, fiches, i18n des quatre
  locales, fallbacks Svelte, manuels, `docs/api-external.md`, MCP) ; aucun site écrivant le rôle hors de celui de l'inventaire
  (n° 1) ; grep de la **valeur** « factures validées » / « facture validée » dans les phrases de l'écran, du
  message, du manuel et des notes (elles disent désormais « émises »).

## Mutations à jouer

*Chacune doit faire rougir au moins un test nommé ; sinon le test est faux (CLAUDE.md : tests vus rouges). Après chaque
`cp`/`mv` d'une mutation restaurée, `touch` du fichier (cargo garde le binaire muté).*

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | Retirer la garde de `contacts::update` (ou la poser dans la route seulement) | AC 1, 2, 6 |
| M2 | Le prédicat sans la facture annulée (`status = 'validated'` seul) | AC 2 (l'unique facture annulée par un avoir : le contact ne se décoche pas) — **décision de Guy du 2026-12-14 : c'est bien l'ajout du `cancelled` qu'il faut garder** |
| M3 | Le prédicat `status IN ('validated','cancelled')` au lieu de `CHRONOLOGY_INVOICE_SQL` | AC 2 (une `cancelled` sans avoir `issued` ne compte pas) |
| M4 | `status IN ('draft','validated','cancelled')` ou aucun filtre de statut | AC 2 (le brouillon ne compte pas) |
| M5 | Retirer le filtre `contact_id` du décompte | AC 2 (la facture d'un autre contact) |
| M6 | Retirer le filtre `company_id` du décompte | AC 2 (la facture d'**une autre société portant le même `contact_id`**, insérée en SQL brut) |
| M7 | Retirer le filtre `company_id` de la requête **groupée** (`count_issued_by_contacts`) | AC 8 (la facture, en SQL brut, d'une autre société portant le même `contact_id` ne compte pas) |
| M8 | Garde sans `before.is_client` (refuser tout `is_client = false`) | AC 4 (contact non client à factures) |
| M9 | Garde avant le test de version (ordre des refus inversé) | AC 5 |
| M10 | Garde placée **avant** `is_no_op_change` | **Équivalente, déclarée.** La garde est `before.is_client && !changes.is_client` ; un changement nul a `changes.is_client == before.is_client`, donc elle ne se déclenche jamais, quel que soit l'ordre : aucun test ne peut la distinguer, et « sans décompte lu » n'est pas observable. Aucun AC ne la couvre. |
| M11 | Rendre `422` au lieu de `409`, ou changer le code | AC 6 |
| M12 | Omettre `details.invoiceCount` | AC 6, 13 |
| M13 | `clientInvoiceCount` calculé par contact dans la liste (N requêtes) | **Tuée par lecture** (aucun test ne compte les requêtes) : la liste de `routes/contacts.rs` n'appelle que `count_issued_by_contacts`, **une seule fois, hors de toute boucle**, sur tous les identifiants de la page (`grep -n "count_issued_by_contact" crates/kesh-api/src/routes/contacts.rs` : aucune occurrence de la forme au singulier dans la fonction de liste, et l'appel groupé lu hors de tout `for`/`map`/`iter` ; extrait cité au Dev Agent Record) ; la fonction groupée est testée seule (AC 8). *Annotation du 2026-12-15 (gate rouge) : l'appel groupé est passé de la route à `services/carnet.rs` (`carnet::lister`), toujours une seule fois, hors boucle.* |
| M14 | Écran : retirer `disabled`, ou la phrase, ou `aria-describedby`, ou ne jamais choisir la clé `-one` (pluriel à 1) | AC 11 (dont le singulier) |
| M15 | Écran : la charge utile envoie `isClient: formIsClient && !verrou` (la case grisée envoie `false`), ou se construit depuis `FormData`, qui omet un champ `disabled` | AC 12 |
| M16 | Écran : traiter le `409` dans le `else` générique | AC 13 |
| M17 | Écrire `is_client` en base à la montée (correction d'office) | **Tuée par lecture** (un rattrapage dans `backfill.rs` ou au démarrage ne change pas le nombre de migrations, et `#[sqlx::test]` ne l'exécute pas) : AC 16, `grep -rn "is_client" crates/kesh-db/migrations crates/kesh-db/src/backfill.rs` et `git diff` n'y trouvent aucune écriture, relevés cités au Dev Agent Record ; le contact décoché d'avant est gardé par AC 4. |
| M18 | `clientInvoiceCount` absent de l'une des cinq réponses (liste, fiche, création, modification, archivage : surtout l'archivage, qui passe par `contact_response_with_label`, `routes/contacts.rs:840`) | AC 8 |
| M19 | Garde sur `before.is_client` seul, sans `!changes.is_client` (refuse le `PUT` qui garde `is_client = true`) | AC 4 (3e phrase : le client à factures dont on change le téléphone en gardant `is_client = true` réussit) |

## Manuel (règles visibles, à écrire)

*Décision de Guy du 2026-12-01 : toute règle visible s'écrit au manuel. Chapitre `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
(sous-section Contacts, après la liste des champs, `:8-24`) et FAQ `faq-et-depannage-utilisateur.tex`. Les passes de
validation et de revue vérifient que **chacune** figure, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
Le chapitre `carnet-d-adresses` n'est pas encore réécrit en langage clair (story 77-8) : la 72-6a y ajoute ses règles,
et la 77-8 les reprend si elle arrive la seconde. La 72-6b y ajoute les siennes (pose du rôle à la validation) : la
story qui arrive la seconde garde les deux blocs.*

**Préalable (L-6)** : le chapitre ne décrit pas aujourd'hui les cases « Client » et « Fournisseur » (sa liste des champs,
`:14-24`, n'en dit rien ; seule la ligne 6 cite « clients, fournisseurs »). La tâche 6 les y **décrit d'abord** : ce que
chaque case veut dire, qu'elles sont indépendantes (un contact peut être les deux, ou aucun), puis les neuf règles. **Elle dit
aussi** ce que font les cases : la case « Fournisseur » détermine les contacts proposés à la saisie d'une facture fournisseur
(`supplier-invoices/new/+page.svelte:105`, `:134`) ; la case « Client » n'est pas exigée pour créer une facture, le sélecteur
de contact des factures client ne filtrant pas sur `isClient` (`ContactPicker.svelte:166`) : elle se coche à la validation
(72-6b, B1).

A1. **Un contact client qui a des factures émises le reste.** Tant que le contact a des factures émises, la case
   « Client » est **grisée et cochée**, et Kesh refuse de la décocher. *(La pose du rôle à la validation d'une facture
   est la règle B1 de la 72-6b.)*
A2. **Ce qui compte : les factures émises** — validées, payées ou non, **et** annulées par un avoir (toute facture
   remboursée en tout ou en partie l'est par un avoir : elle reste une facture de ce client). **Ce qui ne compte pas** :
   les brouillons ; les avoirs à part (ils suivent leur facture).
A3. **Le refus** : code d'erreur `CONTACT_CLIENT_HAS_INVOICES` et message exact (« Ce contact a des factures émises : il
   reste client. ») ; le nombre figure sous la case (« Ce contact a 3 factures émises : il reste client. », « Ce contact
   a 1 facture émise : il reste client. »).
A4. **Comment redevenir décochable** : seule la **dévalidation de toutes** les factures comptées rend la case décochable
   (supprimer des brouillons n'y change rien ; les factures validées ne se suppriment pas). **Le chapitre ne recopie pas
   la liste des refus de la dévalidation : il renvoie au tableau de « Dévalider une facture »** (`facturation.tex`,
   `\ref{sec:suppression-facture}`), qui dit chaque empêchement et la façon de le lever (variante simple retenue par Guy
   le 2026-12-14). *Revue P1 (2026-12-15) : la phrase qui redisait « avoir, e-mail, rappels = définitive » est retirée
   (consigne de Guy du 2026-12-15, postérieure à la fiche : une règle s'écrit une fois au manuel) ; le chapitre dit
   seulement qu'une facture que le tableau ne laisse pas dévalider laisse son contact client.* La FAQ ne réécrit pas la règle :
   elle renvoie à `\ref{sec:client-reste-client}`.
A5. **Un fournisseur n'est pas concerné** : la case « Fournisseur » se décoche librement ; un contact peut être client
   **et** fournisseur.
A6. **Rien n'est corrigé d'office** : Kesh ne coche jamais d'office : un contact décoché qui a des factures reste tel quel (le corps du manuel ne dit pas « avant cette version ») ; on
   peut le recocher à la main ; il ne se décoche de nouveau que lorsqu'il n'a plus de facture émise (règle A4). Une sauvegarde restaurée rend les contacts
   tels qu'ils étaient : un contact décoché qui avait des factures le reste. *(Il
   devient aussi client à la validation de sa prochaine facture : règle B2 de la 72-6b.)*
A7. **Qui peut** : les rôles qui modifient un contact (le chapitre renvoie au tableau des rôles du manuel d'administration, sans le redire) ; une clé d'API `read-write` est soumise à la
   même règle.
A8. **Une application qui modifie un contact par l'API** : le `PUT` est un **remplacement complet**, un champ omis vaut
   `false` ou s'efface, `isClient` comme les autres ; il faut donc renvoyer `isClient: true`, sans quoi la modification
   d'un contact qui a des factures émises est refusée (guide de l'API). *(Constat, non promesse : cette story ne change
   pas ce comportement.)*
A9. **Cas rare** : si une facture est validée à l'instant même où un autre utilisateur décoche la case d'un contact déjà
   client, la décoche peut passer (D9, E3, seul angle mort) ; recochez la case.

FAQ : « Pourquoi ne puis-je pas décocher la case Client d'un contact ? » → règles A1, A2 et A4 (renvoi au tableau de
« Dévalider une facture »).

## Hors périmètre (angles morts assumés)

- **La pose du rôle à la validation d'une facture** : 72-6b (D11 de la fiche d'origine).
- **Fusion de contacts** : n'existe pas (inventaire n° 8).
- **Restauration d'une sauvegarde** qui porte déjà un contact incohérent : rend la source (inventaire n° 3).
- **Le niveau de confiance** (#2103), **le blocage manuel d'un client** (Epic 105), **le compte client** (72-1, 72-2) : autres stories.
- **Exiger `is_client` pour créer une facture** : hors décision de Guy ; non traité. Un brouillon peut donc exister pour
  un contact non client ; le rôle se pose à sa validation (72-6b).
- **Le `PUT /contacts/{id}` qui efface en silence les champs omis** (D8) : **#2106 (P3), déjà ouverte** ;
  cette story n'y touche pas, et ses tests le constatent sans l'approuver (AC 7).
- **Les contacts existants non clients à factures** : non corrigés (décision de Guy) ; ils le sont à la validation de leur
  prochaine facture (72-6b).
- **Concurrence** : D9.
- **Les traductions DE, IT et EN du manuel** : viendront plus tard (CLAUDE.md § 4-ter).

## Décisions de Guy et classement (plus aucune question ouverte)

1. **Facture annulée par un avoir : elle compte** (D1, AC 2, M2, règles A2 et A3 du manuel, phrase « n factures émises »).
2. **Annonce aux utilisateurs de l'API : release `c`, avec ⚠️ en tête des notes de version et du guide de l'API**
   (précédent de la v0.20.1, `docs/api-external.md:86`). Pas de `b` : la v0.27.1 reste la release `c` de l'Epic 72
   (fichier d'epic : « l'Epic 72 reste une release `c` »), et le milestone v0.28.0 (Epic 105, #2103) n'est pas touché.
3. **Le champ omis** ne change pas (D8) : il est suivi par **#2106 (P3)**, déjà ouverte.
4. **Découpage 72-6a / 72-6b** (2026-12-14, après le recyclage de la validation P3).

## Recoupements

- **Story 72-6b** (même epic) : **dépend de la 72-6a** (décompte, constante partagée, refus). Fichiers communs :
  `repositories/contacts.rs` (la 72-6a y met la garde, la 72-6b `ensure_client_in_tx`) et `repositories/invoices.rs`
  (la 72-6a y met les deux décomptes, la 72-6b y modifie `validate_invoice`) : la seconde arrivée résout en gardant les
  deux côtés.
- **Story 72-1** (fusionnée) : la route du compte lit le contact quel que soit `is_client` (D11 de la 72-1) ; la 72-6a n'y
  touche pas. `customer_accounts.rs:212` fournit la définition de « facture du compte » que D1 reprend.
- **Story 72-2** (écran du compte, backlog) : elle peut lire `clientInvoiceCount`. **Le lien vers le compte peut être
  réservé aux clients** (72-1, Q1) : **à signaler à la 72-2** que les contacts non clients à factures **d'avant** cette
  version (non corrigés d'office) n'auraient pas le lien tant qu'on ne leur a pas validé une nouvelle facture (72-6b) ou
  coché la case. Fichiers voisins (`routes/(app)/contacts/`) : la 72-2 touche `contacts` pour des liens, la 72-6a pour la
  case. Le second arrivé résout en gardant les deux côtés.
- **#2103** (niveau de confiance, v0.28.0, migration) : voir D10 ; elle ajoutera sa colonne à `Contact`/`ContactUpdate`
  après la 72-6a ; `is_no_op_change` et `COLUMNS` n'ont rien à reprendre de la 72-6a.
- **Story 72-7** (solder le compte) : un client soldé en perte reste client ; la garde l'y aide.
- **Epic 77** (manuels en langage clair, story 77-8 « carnet d'adresses ») : le chapitre est partagé ; la story qui
  arrive la seconde reprend les règles de la § Manuel.
- **Epics de Beat** : aucun fichier commun (`routes/contacts.rs`, `repositories/contacts.rs` : à confirmer par le message de
  synchronisation).
- **Module `kesh-db`** : la story touche un repository ; **gate complet obligatoire** en cours de boucle
  (CLAUDE.md, exception `kesh-db`).

## Notes de version (pour le CHANGELOG)

- ⚠️ **Changement de contrat de l'API** *(en tête des notes, sur le modèle de la v0.20.1)* : `PUT /api/v1/contacts/{id}`
  rend désormais **`409 CONTACT_CLIENT_HAS_INVOICES`** (`details.invoiceCount`) quand il décoche `isClient` d'un contact qui
  a des factures émises. **Le `PUT` étant un remplacement complet, un `PUT` qui omet `isClient` le lit `false`** : une
  intégration qui modifiait un tel contact sans renvoyer `isClient: true` recevait `200` et retirait le rôle ; elle reçoit
  `409`. Renvoyez `isClient: true`.
- **Un client qui a des factures émises le reste.** La case « Client » du carnet d'adresses est grisée, et Kesh refuse de
  la décocher, tant que le contact a des factures émises (validées, payées ou non, ou annulées par un avoir) ; les
  brouillons ne comptent pas. Une facture créditée par un avoir, envoyée par e-mail depuis Kesh ou rappelée est
  définitive : son contact reste client. Pour les autres empêchements à la dévalidation et la façon de les lever, voir
  « Dévalider une facture » dans le manuel. Les contacts décochés avant cette version ne sont pas modifiés.
- **API** : les réponses du carnet portent un champ `clientInvoiceCount` (nombre de factures émises). Aucune migration.

## Dev Notes

- **Lignes à relire avant de coder** : `repositories/contacts.rs:496-563` (no-op, verrous), `:578-615` (`UPDATE` et audit) ;
  `routes/contacts.rs:132-133` (défaut serde et champ), `:539` (`contact_response_with_label`), `:756-830` (`update_contact`) ;
  `errors.rs:6992-7011` (modèle d'un bras avec `details`), `:3139` ; `+page.svelte:447`, `:567`, `:631`, `:1034-1038`.
- **Pas de nouveau dépôt, pas de service.** La règle est une garde du dépôt ; le décompte est une requête de
  `repositories/invoices.rs`. Les tests de dépôt `#[sqlx::test]` montent le squash `crates/kesh-db/test-schema/`.
- **Données qui exigent un avoir** : un `credit_notes.status = 'issued'` exige un numéro et une écriture (`CHECK` de
  `credit_notes`) : le test de l'AC 2 (facture `cancelled` portant un avoir `issued`) passe par l'émission réelle d'un avoir
  ou par une écriture en SQL brut complète ; la facture `cancelled` **sans** avoir (M3) s'insère en SQL brut.
- **Piège des types** : `COUNT(*)` rend `i64` en sqlx/MariaDB (`query_scalar::<_, i64>`).
- **Piège de l'écran** : un champ `disabled` est omis de `FormData` (`bind:checked` et `.checked` restent lisibles, eux) ;
  la charge utile se construit depuis l'état `formIsClient`, jamais depuis `FormData` (M15).
- **Standards** : `scripts/test-fast.sh`, puis gate complet avant déclaration de fin (CLAUDE.md § Test Locally First) ; E2E
  complet en local au dernier commit de code ; commits « refs #2083 », sans mot-clé de fermeture.
- **Modules touchés** (module = crate ou domaine du frontend dont le **code de production** change, CLAUDE.md § La passe
  ciblée) : **quatre** — `kesh-db`, `kesh-api`, `kesh-i18n` (les catalogues sont dans le crate), `frontend/contacts`.
  Le guide de l'API et le manuel ne comptent pas (documentation). **Règle de splitting** : « plus de » cinq ; quatre :
  respectée. La 72-6b en compte quatre aussi.

### Fichiers touchés (prévision)

- `crates/kesh-db/src/errors.rs` (variante, code) ; `crates/kesh-db/src/repositories/contacts.rs` (garde, doc-comment) ;
  `crates/kesh-db/src/repositories/invoices.rs` (deux décomptes) ; `crates/kesh-db/src/repositories/customer_accounts.rs`
  (`CHRONOLOGY_INVOICE_SQL` promue ou déplacée) ; tests : dépôt `contacts.rs` (module `tests`) ou `crates/kesh-db/tests/`.
- `crates/kesh-api/src/errors.rs` (bras 409) ; `crates/kesh-api/src/routes/contacts.rs` (`ContactResponse`, réponses,
  route) ; `crates/kesh-api/tests/textes_coherents.rs` (clés) ; `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs`
  (neuf).
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`.
- `frontend/src/lib/features/contacts/contacts.types.ts` ; `frontend/src/routes/(app)/contacts/+page.svelte` ;
  `contacts-page.test.ts` ; `contacts-i18n-realpath.test.ts` si les clés y figurent ; E2E `frontend/tests/e2e/`.
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex` et
  `faq-et-depannage-utilisateur.tex` (les PDF se régénèrent à la release, jamais commités en branche de story).
- `_bmad-output/implementation-artifacts/sprint-status.yaml`.

### Références

- `CLAUDE.md` : § Qualité du code (règle visible au manuel), § Inventorier les sites NON RÉSOLUS, § Les cas rares s'écrivent,
  § Migration breaking policy (sans objet : aucune migration), § Versions de l'API.
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md` (ligne 72-6a du tableau) ;
  `_bmad-output/implementation-artifacts/72-1-fiche-compte-client.md` (D11, Q1) ;
  `_bmad-output/implementation-artifacts/72-6-client-reste-client.md` (fiche d'origine, historique des validations P1 à P3).
- Demande #2103 (niveau de confiance du client, v0.28.0) ; #2106 (le `PUT` qui efface les champs omis).

## Correspondance avec la fiche d'origine

*Fiche d'origine : `72-6-client-reste-client.md` (22 AC, D1 à D11, M1 à M24 avec M2b, M4b, M4c, M16b, M16c). Chaque ancien
numéro se retrouve dans une seule fiche. Ce tableau est la table complète des deux fiches ; la 72-6b en reprend sa part.*

| Ancien | Nouvelle fiche | Nouveau numéro |
|---|---|---|
| AC 1 à 13 | 72-6a | AC 1 à 13 (identiques) |
| AC 14 (manuel) | 72-6a pour A1 à A9 et FAQ ; 72-6b pour B1 à B5 | AC 14 ici ; AC 7 de la 72-6b |
| AC 15 (guide de l'API, notes) | 72-6a pour le 409, `clientInvoiceCount`, le piège du `PUT` ; 72-6b pour `contactMarkedClient` et `version` | AC 15 ici ; AC 8 de la 72-6b |
| AC 16 (aucune migration) | 72-6a (aucune écriture de `is_client` hors de `update`) ; 72-6b (… ni hors de `ensure_client_in_tx`) | AC 16 ici ; AC 9 de la 72-6b |
| AC 17 à 22 | 72-6b | AC 1 à 6 de la 72-6b |
| D1 à D8, D10 | 72-6a | D1 à D8, D10 (identiques) |
| D9 (E3) | 72-6a | D9 |
| D9 (E2, E5) | 72-6b | D2 de la 72-6b |
| D11 | 72-6b | D1 de la 72-6b |
| M1 | 72-6a | M1 |
| M2 | 72-6a | M2 |
| M2b | 72-6a | M3 |
| M3 | 72-6a | M4 |
| M4 | 72-6a | M5 |
| M4b | 72-6a | M6 |
| M4c | 72-6a | M7 |
| M5 | 72-6a | M8 |
| M6 | 72-6a | M9 |
| M7 | 72-6a | M10 |
| M8 | 72-6a | M11 |
| M9 | 72-6a | M12 |
| M10 | 72-6a | M13 |
| M11 | 72-6a | M14 |
| M12 | 72-6a | M15 |
| M13 | 72-6a | M16 |
| M14 | 72-6a | M17 |
| (neuves, validation P1) | 72-6a | M18, M19 |
| M15 à M24 (dont M16b, M16c) | 72-6b | M1 à M12 de la 72-6b |
| Manuel, règles 2 à 5, 7, 8 | 72-6a | A2, A3, A4, A5, A7, A8 |
| Manuel, règle 1 (case grisée) | 72-6a | A1 |
| Manuel, règle 1 (pose du rôle) | 72-6b | B1 |
| Manuel, règle 6 | 72-6a (reste tel quel) ; 72-6b (prochaine facture) | A6 ; B2 |
| Manuel, règle 9 (décoche concurrente) | 72-6a | A9 |
| Manuel, règle 9 (conflit de version) | 72-6b | B3 |
| Manuel, règle 9 bis (archivé) | 72-6b | B4 |
| Manuel, règle 10 (jamais retiré) | 72-6b | B5 |
| Inventaire des écritures, sites 1 à 10 | 72-6a | sites 1 à 10 |
| Inventaire des écritures, site 11 | 72-6b (renvoi ici) | site 11 |
| Inventaire des validations, V1 à V11 | 72-6b | V1 à V11 |

## Change Log

- 2026-12-16 — **Gate complet vert, story close.** Run idefix `20261216-010613` sur 7902ce4f1 : gate-ci 7638 passés, 0 échec ; front vert ; E2E 692 passés, 23 ignorés, 7 échecs, exactement les sept de la KF-029 (`mode-expert:26,:41`, `onboarding-path-b:65,:92`, `onboarding:57,:77,:150`) ; `contact-client-reste-client.spec.ts` passe. Statut `done` ; fusion dans `epic/72-comptes-clients`.
- 2026-12-15 — **Revue de code P3 (Sonnet, complète, la remédiation touchant deux modules) : 0/0/0/4.** Rapport `kesh-gate-logs/s72-6a/revue-P3.md`. P3-2 (fiche périmée : M13 et Dev Agent Record citaient `contact_response_counted`) corrigé par annotation datée, texte seul, vérifié par grep. P3-1 (bloc de décompte répété dans create/update/archive : une aide async dans la route violerait la garde des six `async fn`), P3-3 (une requête de plus côté MCP, sur le pool de lecture, JSON inchangé) et P3-4 (forme `Json({ let n = … })`, cosmétique) : sans changement, consignés ; aucun ne touche les comptes ni les données, et une retouche du code rouvrirait une passe. **Revue terminée** : P1 Opus 0/0/0/6, P2 Haiku ciblée 0/0/0/3, P3 Sonnet complète 0/0/0/4. Reste : gate complet sur 34b39b6d4 et suivants.
- 2026-12-15 — **Gate complet rouge, deux défauts nés de la story, corrigés.** (1) `services_motif` (AC10 i-ii, AC12 iii, AC13 ix) : l'aide `contact_response_counted` lisait `state.pool` et `list_contacts` / `get_contact`, handlers migrés, lisaient le pool pour le décompte (7 `async fn` au lieu de 6). Correction du code, sans toucher aux gardes ni à l'inventaire : le décompte passe par le service (`carnet::lister` rend `nb_factures`, une requête groupée ; `carnet::detail` rend `nb_factures`), l'aide est supprimée, et les trois mutants (create/update/archive, déjà inventoriés sur `state.pool`) lisent le décompte en ligne. (2) `e2e-selecteurs-traduits` : les 4 sites « Annuler » / « Enregistrer » de `contact-client-reste-client.spec.ts` visent `contact-form-cancel` (ajouté au bouton) et `contact-form-submit` (existant) ; rien ajouté à `DETTE_CONNUE`. Gate ciblé vert (fmt, clippy, `services_motif`, `services_rollout`, `contacts_client_reste_client_e2e`, `e2e-selecteurs-traduits`, `npm run check`, `lint-i18n-ownership`) ; gate complet à relancer.
- 2026-12-15 — **Revue de code P1 (Opus) : 0/0/0/6, LOW corrigés en un lot.** Rapport `kesh-gate-logs/s72-6a/revue-P1.md`.
  L1 (manuel : c'est à l'enregistrement que Kesh refuse et recoche, non « d'elle-même ») ; L2 (la consigne de Guy du
  2026-12-15, « dans la mesure du possible, évite les répétitions dans le manuel », postérieure à la fiche, prime sur la
  phrase d'A4 : le chapitre renvoie à `facturation.tex` et au tableau des rôles au lieu de les redire, la FAQ renvoie à
  `sec:client-reste-client` sans réécrire la règle) ; L3 (« avant cette version » retiré du corps) ; L4 (renvoi du guide
  de l'API à la vraie section) ; L5 (ligne à la fiche 72-6b : deux tests à adapter) ; L6 (assertion
  `clientInvoiceCount` absent des candidats fournisseur, `supplier_candidates_by_iban`).

- 2026-12-15 — **Développée** (Sonnet 5.5) : dépôt, route, i18n, écran, manuel, guide de l'API ; mutations M1 à M9, M11, M12, M14 à M16, M18, M19 vues rouges ; gate ciblé vert ; statut `review`.

- 2026-12-14 — **Née du découpage de la 72-6** (décision de Guy après le recyclage de la validation P3) ; **boucle de
  validation neuve ; première passe complète** (jamais ciblée, jamais Haiku ; modèle différent de la dernière passe de la
  fiche d'origine, Opus). Reprend D1 à D10, AC 1 à 16, les dix-sept mutations M1 à M14 de la fiche d'origine (dont M2b, M4b, M4c ;
  renumérotées M1 à M17 ici), les tâches, les règles A1 à A9 du
  manuel et les *Notes de version* qui portent sur le refus. L'historique de la 72-6 (validations P1 à P3, remédiations,
  décisions de Guy) reste dans la fiche d'origine `72-6-client-reste-client.md`. **Modules** : quatre (`kesh-db`,
  `kesh-api`, `kesh-i18n`, `frontend/contacts`), sous le seuil de la règle de splitting. La 72-6b en dépend.

- 2026-12-14 — **Validation P1 (Sonnet) : 0/0/0/9 ; LOW corrigés en un lot, texte seul, vérifiés par grep ; validation terminée.**
  Rapport `kesh-gate-logs/s726/72-6a-validation-P1.md`. Corrigés : L-1 (A9 ne promet plus « validez la facture suivante », geste de
  la 72-6b, B2) ; L-2 (la restauration est décrite à A6) ; L-3 (`data-testid`, état unique `lockedInvoiceCount`) ; L-4 (M15 et sa
  Dev Note réécrites : le piège est `FormData`, non `bind:checked`) ; L-5 (M18, M19, clé `-one` à M14 : dix-neuf mutations) ;
  L-6 (section du guide de l'API à créer) ; L-7 (préalable : ce que font les cases) ; L-8 (tâche 0.2 sans décompte, têtes,
  lignes `:132-133`, `:756-830`) ; L-9 (Dev Note des données d'avoir). Prémisses relues : L-4 (`+page.svelte:567` construit la
  charge utile depuis l'état), L-8 (`#[serde(default)]` à `:132`) : vraies. Aucun faux positif.

## Dev Agent Record

### Agent Model Used

Claude Sonnet 5.5 (2026-12-15).

### Debug Log References

`kesh-gate-logs/s72-6a/` : `mutations-db.txt`, `mutations-api.txt`, `mutations-fe.txt` (journaux des mutations), `gate-cible.txt`, `gate-fe.txt`, `avant-apres.html` et `captures/`.

### Completion Notes List

- **Étape 0** : `git merge --no-ff origin/epic/72-comptes-clients` : « Déjà à jour » (la branche contenait déjà la tête de l'epic). Prémisses relues contre l'arbre : `contacts::update` (verrou de version, puis `is_no_op_change`, puis `UPDATE`) tel que décrit ; `CHRONOLOGY_INVOICE_SQL` privée à `customer_accounts.rs` (promue `pub(crate)`) ; `UpdateContactRequest.is_client` `#[serde(default)]` ; `+page.svelte` construit la charge utile depuis `formIsClient`. Seuls les numéros de ligne ont glissé. **Aucune prémisse fausse.**
- **Tâche 0.2** (grep `isClient: false` / `is_client: false` et liste des `PUT …/contacts/{`) : aucun test existant ne décoche un client à factures ; les occurrences sont des créations de fournisseurs (`NewContact`) ; les `PUT` (`kf004_no_op_e2e`, `contact_payment_terms_e2e`, `contact_client_number_e2e`, `contact_field_lengths_e2e`, `idor_multi_tenant_e2e`) portent sur des contacts sans facture et sont verts.
- **Dépôt** : `DbError::ContactClientHasInvoices { count }` ; `invoices::count_issued_by_contact` (exécuteur générique : pool ou transaction) et `count_issued_by_contacts` (une requête groupée) sur `CHRONOLOGY_INVOICE_SQL` ; garde de `contacts::update` après verrou de version et no-op, avant l'`UPDATE`, société lue sur `before.company_id`.
- **Route** : bras 409 d'`errors.rs` (`details.invoiceCount`), `ContactResponse.clientInvoiceCount` (omis pour les candidats fournisseur), liste par une seule requête groupée ; fiche, création, modification et archivage par `contact_response_counted`. M13 tuée par lecture : `grep -n "count_issued_by_contact" crates/kesh-api/src/routes/contacts.rs` ne rend, dans `list_contacts`, que `count_issued_by_contacts` (une fois, hors boucle : `let counts = invoices::count_issued_by_contacts(&state.pool, company.id, &ids).await?;` suivi d'un `.map(|c| … counts.get(&c.id) …)`) ; la forme au singulier n'apparaît que dans `contact_response_counted`. *Annotation du 2026-12-15 : après le gate rouge (commit 34b39b6d4), `contact_response_counted` est supprimée ; la liste et la fiche reçoivent le décompte de `carnet::lister` / `carnet::detail`, création, modification et archivage le lisent en ligne.*
- **i18n** : trois clés dans les quatre catalogues (bloc de fin) ; `sitesTotal` 4315 → 4317 (relevé par la garde, deux sites).
- **Écran** : état unique `lockedInvoiceCount`, `isClientLocked` dérivé (client édité et nombre > 0), case `disabled`, phrase `aria-describedby`, bras `CONTACT_CLIENT_HAS_INVOICES` de `submitForm` (recoche, nombre du serveur, notification du message du serveur, recharge ; formulaire gardé).
- **Manuel** : `carnet-d-adresses.tex` (cases Client et Fournisseur décrites d'abord, puis A1 à A9 en une sous-section, `\label{sec:client-reste-client}`) et FAQ ; renvoi à `\ref{sec:suppression-facture}` pour les empêchements à la dévalidation (aucune liste recopiée). Greppé avant d'écrire : aucune règle préexistante sur ces cases dans `docs/manual/fr`. **Guide de l'API** : section « Modifier un contact » créée avec ⚠️ en tête ; ligne des contacts et phrase de « Le compte d'un client » ajustées. Notes de version : celles de la fiche, inchangées. Les PDF ne sont pas régénérés ni commités.
- **AC 16** : aucune migration (`ls crates/kesh-db/migrations/*.sql | wc -l` inchangé) ; `git diff origin/epic/72-comptes-clients -- crates/kesh-db/migrations crates/kesh-db/src/backfill.rs` vide ; seul `contacts::update` écrit `is_client` d'une ligne existante (M17 tuée par lecture ; le contact décoché d'avant est gardé par `la_garde_ne_porte_que_sur_la_decoche`).
- **Mutations jouées une à une (restaurées, puis `touch`)**, journaux dans `kesh-gate-logs/s72-6a/mutations-*.txt` : M1, M2, M3, M4, M5, M6, M7, M8, M9, M19 (dépôt), M11, M12, M18 (API), M14 (disabled, aria-describedby, singulier, phrase), M15, M16 (écran) : **toutes rougissent** au moins un test nommé (détail aux journaux). M9 jouée à la main (version testée après la garde). **M10** équivalente déclarée (fiche). M13 et M17 tuées par lecture.
- **Ce qui a tourné** : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ; nextest ciblé 177 tests verts (`binary(contact_client_reste_client)`, `contacts_client_reste_client_e2e`, `textes_coherents`, `kf004_no_op_e2e`, `contact_payment_terms_e2e`, `contact_client_number_e2e`, `contact_field_lengths_e2e`, `idor_multi_tenant_e2e`, `customer_account_e2e`, `customer_accounts`, `test_schema_guard`, `mcp_outils_e2e`) plus le test unitaire `errors::tests::contact_client_has_invoices_rend_409_et_le_nombre` ; vitest `contacts-page.test.ts` et `contacts-i18n-realpath.test.ts` (86 tests) et `i18n-keys.test.ts` (11) verts ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS. **E2E : seulement** `contact-client-reste-client.spec.ts` (3 tests), `contacts.spec.ts` et `contact-client-number.spec.ts` (verts, 2 sautés d'origine) sur `kesh_e2e_72_6a`. **Gate complet et E2E complet non lancés** (à l'orchestrateur).
- **Recette visuelle** : `kesh-gate-logs/s72-6a/avant-apres.html` (cinq états : case active, grisée au singulier et au pluriel, non client à factures, écran périmé), contacts et factures inventés.
- **Écart à la fiche** : aucun sur le comportement. Détail : le test AC 8 de la route vérifie le décompte dans les cinq réponses ; la facture « d'une autre société » est insérée en déplaçant par SQL brut une facture validée vers une seconde société.

### File List

- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/contacts.rs`
- `crates/kesh-db/src/repositories/invoices.rs`
- `crates/kesh-db/src/repositories/customer_accounts.rs`
- `crates/kesh-db/tests/contact_client_reste_client.rs` (neuf)
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/routes/contacts.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/contacts/contacts.types.ts`
- `frontend/src/routes/(app)/contacts/+page.svelte`
- `frontend/src/routes/(app)/contacts/contacts-page.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/contact-client-reste-client.spec.ts` (neuf)
- `docs/api-external.md`
- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
- `docs/manual/fr/chapitres/utilisateur/faq-et-depannage-utilisateur.tex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/72-6a-client-reste-client-refus.md`
- 2026-12-15 : **Revue de code P2 (Haiku, ciblée sur d47a8c526) : 0/0/0/3**, texte seul, corrigés par l'orchestrateur sans passe de plus (règle des LOW de texte, contrôle par grep) : P2-1, « que ce tableau déclare définitive » → « que ce tableau ne laisse pas dévalider » (manuel et A4) ; P2-2, le renvoi au tableau des rôles reste nommé en texte : `securite.tex` est au manuel d'administration, qu'un `\S\ref` du manuel utilisateur ne peut pas viser ; P2-3, la fiche 72-6b nomme la phrase « Kesh ne coche jamais d'office » à revoir dans sa tâche Manuel. **Revue de code terminée** : P1 (Opus) 0/0/0/6, P2 (Haiku, ciblée) 0/0/0/3. Restent, avant `done` : gate complet et E2E complet.
