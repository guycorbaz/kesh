# Story 72-6-client-reste-client : un client reste client

> **Remplacée par 72-6a et 72-6b (découpage du 2026-12-14).** Décision de Guy, après le recyclage de la validation P3.
> Cette fiche est **gardée pour l'historique** (validations P1 à P3, rapports `kesh-gate-logs/s726/validation-P1.md` à
> `P3.md`, décisions de Guy) et **ne se développe plus** : voir `72-6a-client-reste-client-refus.md` (le rôle client ne se
> retire pas : D1 à D10) et `72-6b-validation-pose-role-client.md` (valider une facture pose le rôle client : D11 ; dépend
> de la 72-6a). Table de correspondance des anciens numéros (AC, D, M) : § *Correspondance* en fin de fiche.

Status: archived-split

<!-- Fiche rédigée le 2026-12-14 (Opus 5.5), refs #2083 (la CR de l'Epic 72). Traçabilité : la 72-6 n'a PAS d'issue propre,
à dessein ; ses commits citent `refs #2083`, qui porte la décision de Guy du 2026-12-13 (Q1 de la fiche 72-1), et c'est
#2083 qui la rattache au milestone v0.27.1 (le Project Lead rattache). Recherche `gh issue list --state all --search`
sur « 72-6 client », « client reste client » et « case client décocher », 2026-12-14, sans résultat. Sans migration.
Release visée : v0.27.1 (c), avec ⚠️ en tête des notes (décision de Guy du 2026-12-14). -->

## Story

En tant que **Comptable**,
je veux qu'un contact qui a des factures client **reste un client**,
afin que le carnet d'adresses ne dise jamais « ce n'est pas un client » d'un contact qui nous doit de l'argent, et que le
compte client (72-1, 72-2), le solde en perte (72-7) et le niveau de confiance (#2103) reposent sur un rôle qui ne
disparaît pas après coup.

## La décision de Guy (2026-12-13, Q1 de la fiche 72-1)

> Un contact qui a des factures client doit rester un client. La case « client » est grisée, et Kesh refuse de la
> décocher tant que le contact a des factures **validées** ; les brouillons ne comptent pas. Aucune correction d'office
> des contacts existants. Sans migration.

## Les décisions de Guy du 2026-12-14 (elles font foi)

Prises sur les deux questions ouvertes de la première version de la fiche et sur la validation P1 (Opus 5.5, 0/0/6/9).

1. **Variante A : valider une facture client pose le rôle « client ».** Quand on valide une facture pour un contact qui
   n'a pas le rôle client, Kesh le lui pose, **dans la même transaction que la validation, avec une ligne d'audit, et une
   phrase à l'écran qui le dit.** Le rôle n'est **jamais retiré automatiquement** (la dévalidation ne le retire pas). Les
   contacts existants ne sont pas corrigés d'office : seule la validation d'une **nouvelle** facture pose le rôle. Cela
   ferme le trou de la validation P1 (M-1) : un contact facturé est client. Voir D11 et AC 17 à 22.
2. **Une facture annulée par un avoir compte.** Guy : « si une facture client est tout ou partie remboursée, elle l'est
   automatiquement par un avoir ». Une facture émise reste donc une facture du client, même annulée. La phrase sous la
   case devient « **n factures émises** » (singulier et pluriel). Voir D1, AC 2, M2 et les règles 1 et 2 du manuel.
3. **Release `c`, avec ⚠️ en tête des notes de version**, sur le précédent de la v0.20.1 (`docs/api-external.md:86`). Le
   **champ omis** (`#[serde(default)] is_client: bool`, `routes/contacts.rs:132-133`) **ne change pas dans cette story** :
   **#2106 (P3), déjà ouverte** (« API : un PUT de contact sans isClient ou isSupplier retire le rôle en silence » ; son
   titre couvre aussi `isSupplier`, que la 72-6 ne garde pas : le `PUT /contacts/{id}` est un remplacement complet qui
   efface en silence les champs omis). L'AC 7 décrit ce comportement, sans l'approuver. Voir D8.

*La variante A est un contenu neuf décidé en cours de boucle : elle ouvre une boucle de validation neuve (Change Log).*

## Ce qui se lit au code (prémisses)

| Quoi | Où |
|---|---|
| Le rôle « client » est une **colonne booléenne** `contacts.is_client` (créée par `20260414000001_contacts.sql`, aucune migration depuis ne la touche) ; indépendante de `is_supplier` (un contact peut être les deux, ou aucun) | `crates/kesh-db/src/entities/contact.rs:181` (`Contact`), `:225` (`NewContact`), `:266` (`ContactUpdate`) |
| Champ d'API : `isClient`, **`#[serde(default)] bool`** sur la création **et sur la modification** : un `PUT` qui omet `isClient` le prend pour `false` (le `PUT` est un remplacement complet) | `crates/kesh-api/src/routes/contacts.rs:64` (filtre de liste), `:90` (`CreateContactRequest`), `:133` (`UpdateContactRequest`), `:180` (`ContactResponse`) |
| Case du formulaire : `formIsClient`, case à cocher libellée `contact-form-is-client` ; envoyée dans la charge utile du `submitForm` | `frontend/src/routes/(app)/contacts/+page.svelte:447` (`openEdit`), `:567` (charge utile), `:1034-1038` (case) |
| **Seul chemin de modification** du rôle : `PUT /api/v1/contacts/{id}` → `update_contact` → `contacts::update`, dont l'`UPDATE contacts SET … is_client = ? …` est la **seule** instruction qui change `is_client` d'une ligne existante | `routes/contacts.rs:756-822` ; `crates/kesh-db/src/repositories/contacts.rs:524` (`update`), `:578` (l'`UPDATE`), `:590` (`.bind(changes.is_client)`) |
| Verrou de version : `update` lit le contact (`FIND_BY_ID_SQL`), refuse un archivé (`IllegalStateTransition`), puis `c.version != version` → `OptimisticLockConflict` (409), **avant** le court-circuit « rien n'a changé » (`is_no_op_change`, `:496`) ; `is_client` est comparé à `:501` | `repositories/contacts.rs:535-563` |
| Audit : `contact.updated` avec `{before, after}` ; `isClient` est dans l'instantané | `repositories/contacts.rs:54`, `:625-640` (`audit_details`, `insert_in_tx`) |
| Statuts d'une facture client : `draft`, `validated`, `cancelled` (CHECK `chk_invoices_status`) ; **« payée » n'est pas un statut** : `paid_at` posé sur une facture qui reste `validated` | `crates/kesh-db/migrations/20260416000001_invoices.sql:33-34` ; `entities/invoice.rs:44-53` (`paid_at`) |
| `cancelled` ne s'atteint que par l'**émission d'un avoir** (`UPDATE invoices SET status = 'cancelled' … AND status = 'validated'`), refusée si la facture a un règlement | `repositories/credit_notes.rs:846-852` |
| Un avoir est toujours rattaché à **une facture déjà validée** (`credit_notes.invoice_id`) : il n'ajoute aucun contact que ses factures n'ont déjà | `entities/credit_note.rs` ; `credit_notes.rs:429-448` |
| La **dévalidation** (`validated → draft`) existe : le décompte peut retomber à zéro | `repositories/invoices.rs:1665` (`unvalidate`) |
| La chronologie du compte client (72-1) tient pour « facture du compte » : `validated`, ou `cancelled` avec un avoir émis. La constante est **privée** à `customer_accounts.rs` (alias `i` requis) | `repositories/customer_accounts.rs:212` (`CHRONOLOGY_INVOICE_SQL`) |
| La création d'une facture ne contrôle pas `is_client` du contact ; la validation non plus (avant la variante A) | `repositories/invoices.rs:860` (`INSERT`), `:2225` (`validate_invoice`) ; aucune lecture de `is_client` dans `routes/invoices.rs` |
| **`validate_invoice` est l'unique chemin `draft → validated`** : une seule instruction `UPDATE invoices SET status = 'validated'` en production, dans une transaction qui verrouille la facture (`FOR UPDATE`, étape 1), construit l'écriture, fait l'`UPDATE` (étape 8) puis l'audit `invoice.validated` (étape 9) et rend `ValidatedInvoice { invoice, lines, journal_entry }` | `repositories/invoices.rs:2225` (fonction), `:2611` (l'`UPDATE`), `:1904` (`ValidatedInvoice`) ; appelant de production unique : `routes/invoices.rs:990-1015` (`validate_invoice_handler`, rejoué sur interblocage) |
| La réponse de facture se construit par `InvoiceResponse::from_parts(…)` et des compléments facultatifs `with_*` (`with_settlement`, `with_unpaid_reminder_fees`, `with_rounding_preview`) | `routes/invoices.rs:379`, `:784-790` |
| La dévalidation (`unvalidate`) : motifs de refus, dans l'ordre `INVOICE_HAS_SETTLEMENTS → INVOICE_CREDITED → INVOICE_HAS_REMINDERS → INVOICE_EMAILED → MATCHED_BANK_TRANSACTION → FISCAL_YEAR_CLOSED → LATER_FISCAL_YEAR_CLOSED → ENTRY_IS_REVERSED → PERIOD_LOCKED → ENTRY_LETTERED` ; elle n'accepte qu'une facture `validated` (donc jamais une `cancelled`) | `repositories/invoices.rs:1635-1648` (doc-comment), `:1686-1690` (le statut) |
| `contact_response_with_label` sert la liste, la fiche, la création, la modification **et l'archivage** | `routes/contacts.rs:539`, appels `:624`, `:650`, `:750`, `:816`, `:840` |
| `FIND_BY_ID_SQL` ne filtre que sur `id` ; `contacts::update` ne reçoit pas de `company_id` : la société d'un contact se lit sur `before.company_id` | `repositories/contacts.rs:42-45`, `:524` |
| Le schéma n'a **pas** de clé étrangère composite : `fk_invoices_contact` porte sur `contacts(id)` seul, donc une facture d'une société peut (en SQL brut) viser le contact d'une autre | `migrations/20260416000001_invoices.sql:31-32` |
| Refus d'état déjà rendus en `409` avec un code constant et un message des quatre locales | `crates/kesh-api/src/errors.rs:7011` (`ILLEGAL_STATE_TRANSITION`), `:6992-7010` (`PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT` avec `details`) ; `crates/kesh-api/tests/textes_coherents.rs:913` (garde des clés) |
| Précédent du repli i18n d'un indice sous un champ grisé | `contact-form-payment-terms-disabled-hint` (`fr-CH/messages.ftl:602`) ; `+page.svelte:1197-1203` |

### L'inventaire clos des sites qui écrivent `is_client`

*CLAUDE.md § Inventorier les sites NON RÉSOLUS : l'ensemble clos, chaque site résolu ou assumé.* Source : `grep -rn
"is_client"` sur `crates/`, `scripts/`, `frontend/src`, `docs/`, puis `INSERT INTO contacts|UPDATE contacts` (2026-12-14,
tête `e104db8b5`, reprise sur la tête `29d940ec4` à la remédiation du 2026-12-14). Le code de production n'avait **deux**
écritures SQL de la colonne (création, modification) ; la variante A en ajoute **une** : la pose du rôle par la validation
d'une facture (site 11).

| # | Site | Écrit | Traitement |
|---|---|---|---|
| 1 | `contacts::update` (`repositories/contacts.rs:578`), seul appelant de production : `routes/contacts.rs:810` (`PUT /contacts/{id}`) — **et c'est aussi l'API externe** (une clé `read-write` atteint la même route, `docs/api-external.md` § 6) | décoche (et coche) | **Résolu : le refus se pose ici**, dans la transaction du dépôt (AC 1 à 5), donc pour tout appelant présent ou futur. |
| 2 | `contacts::create` (`repositories/contacts.rs:266`) ; appelants : `routes/contacts.rs:744` (`POST /contacts`), `kesh-seed/src/pieges.rs:560-561` (fixtures de test piégées, `#[cfg(feature = "pieges")]` : **ce n'est pas la démonstration**, `seed_demo` ne crée aucun contact) | pose à la création | **Hors règle** : un contact neuf n'a aucune facture ; il peut naître non client (fournisseur seul) ; **la validation de sa première facture lui pose le rôle** (site 11). Aucun code ici. |
| 3 | Restauration d'une sauvegarde (`backup.rs`, table `contacts` à `:126`) et import `.keshbackup` (`admin_backup/import.rs`) | recopie la table entière | **Angle mort assumé** : restaurer rend l'état de la source, factures **et** contacts ensemble ; aucune correction d'office (décision de Guy). Une source déjà incohérente (contact décoché avant la 72-6, avec des factures) reste telle quelle. Écrit au manuel (AC 14). |
| 4 | Import d'installation et export CSV (`exports/csv_tables.rs:482-514`) | lecture seule / recopie | Idem 3 ; l'export ne fait que lire. |
| 5 | Migrations et `backfill.rs` | `backfill.rs:246-253` ne touche que `client_number` ; aucune migration n'écrit `is_client` | Rien. **La 72-6 n'ajoute ni migration ni rattrapage** (« aucune correction d'office »). |
| 6 | MCP (`mcp/outils/contacts.rs`) | **lecture seule** (`kesh_contacts`, portée `ContactsRead` ; aucune portée d'écriture sur les contacts, `grep ContactsWrite` vide) | Rien : la garde de `contacts::update` (site 1) couvre d'ailleurs tout futur outil d'écriture. |
| 7 | Imports bancaires et fournisseurs (Stripe, PayPal, Wise, `imported_supplier_invoices`, `bank_imports`) | aucun n'appelle `contacts::create`/`update` (`grep` : seuls `routes/contacts.rs`, `pieges.rs` et des tests) ; l'écran fournisseur crée par `POST /contacts` avec `isClient: false` (`SupplierCreatePanel.svelte:133`) | Rien. |
| 8 | Fusion de contacts | **n'existe pas** (les occurrences de « fusion/merge » du dépôt portent sur des relevés, l'audit et des utilisateurs, non sur des contacts) | Rien. Si une fusion naît un jour, elle appelle `contacts::update` ou doit reprendre la règle : à écrire alors. |
| 9 | `UPDATE contacts SET active = FALSE …` (`archive`, `:687`) | `active`, jamais `is_client` | Rien. |
| 10 | Tests, fixtures, `test_fixtures.rs:597`, `pre_upgrade_backup/tests.rs:260`, `scripts/seed-dev-db.sql` | insèrent des contacts de test | Hors production ; ceux qui `update` un contact à factures avec `isClient: false` — ou **sans** `isClient`, ce qui revient au même — sont à inventorier à l'étape 0 du développement (tâche 0.2). |
| 11 | **`contacts::ensure_client_in_tx`** (neuf, `repositories/contacts.rs`), appelée par `invoices::validate_invoice` | coche (jamais ne décoche) | **Résolu : la variante A se pose ici** (D11, AC 17 à 22) : un seul endroit du dépôt pose le rôle à la validation. |

**Conclusion** : deux sites de production modifient le rôle d'un contact existant : n° 1 (la décoche, refusée si le
contact a des factures émises) et n° 11 (la coche, posée à la validation d'une facture). Les deux se posent dans le
**dépôt**, non dans la route, pour qu'aucun chemin futur ne les contourne ; la route ne fait que traduire l'erreur et
rendre l'information.

### L'inventaire clos des sites qui valident une facture client

*Même règle (§ Inventorier les sites NON RÉSOLUS) : la variante A se pose au point où une facture devient validée.*
Source : `grep -rn "validate_invoice\|status = 'validated'"` sur `crates/kesh-db/src` et `crates/kesh-api/src`,
`grep -rniE "recurr|récurr|validate_many|batch.*validat"`, `grep -rn "INSERT INTO invoices"`, lecture de
`mcp/outils/factures.rs` et de `docs/api-external.md` (2026-12-14, tête `29d940ec4`).

| # | Site | Traitement |
|---|---|---|
| V1 | `invoices::validate_invoice` (`repositories/invoices.rs:2225`) : l'**unique** `UPDATE invoices SET status = 'validated'` de production (`:2611`) | **Résolu : la règle s'y pose**, une seule fois (D11). Tout appelant présent ou futur en hérite. |
| V2 | `POST /api/v1/invoices/{id}/validate` (`routes/invoices.rs:990`, `validate_invoice_handler`) | Appelant unique de production de V1 : il rend l'information (`contactMarkedClient`). |
| V3 | **API externe** : une clé `read-write` atteint la route V2 (`docs/api-external.md:758`) | Même route, même règle, même réponse, même audit (AC 20). |
| V4 | **MCP** : `mcp/outils/factures.rs` ne porte aucun outil d'écriture de facture (le mot « validated » n'y est qu'un filtre de statut, `:297`) | Rien. Un futur outil de validation passerait par V1. |
| V5 | **Validation en lot** | **N'existe pas** (`grep` vide ; `payment_batches` traite des lots de paiement fournisseurs). Si elle naît, elle appelle V1. |
| V6 | **Factures récurrentes** (Epic 70, demande #223) | **N'existe pas dans le code** (`grep -rniE "recurr\|récurr"` : seuls deux commentaires, `entities/email_template.rs:21` et `mail/mod.rs:59`). L'Epic 70, s'il valide des factures, appelle V1 : la règle s'y applique d'office ; **elle sera rappelée dans #223** (aucune fiche d'epic n'existe encore). |
| V7 | `kesh-seed/src/pieges.rs:590` appelle `validate_invoice` | Fixtures de test (`feature pieges`) ; la signature de V1 ne change pas ; aucune écriture de plus à prévoir. |
| V8 | Création directe d'une facture déjà `validated` | **Aucune en production** : le seul `INSERT INTO invoices` de production (`invoices.rs:860`) ne pose pas de statut (`draft` par défaut) ; les autres sont des tests (`pre_upgrade_backup/tests.rs:274`, `journal_entries.rs:4997`). |
| V9 | Restauration d'une sauvegarde et import d'installation | Recopient les tables ensemble : **angle mort assumé** (inventaire des écritures, n° 3). |
| V10 | Émission d'un avoir, règlement, rapprochement, solde | Portent sur une facture **déjà validée** : ne valident rien, ne posent rien. |
| V11 | Dévalidation (`invoices::unvalidate`) | **Ne retire jamais le rôle** (décision de Guy du 2026-12-14) : AC 21. |

## Décisions de la fiche

- **D1 — Quelles factures comptent : les factures émises, `validated` et `cancelled` par un avoir** (décision de Guy du
  2026-12-14, point 2). Le critère de Guy est « factures **validées** ; les brouillons ne comptent pas », précisé ainsi :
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
  facture : D11.)
- **D3 — Le refus se pose dans `contacts::update`, dans la transaction**, après le verrou de version
  (`OptimisticLockConflict` d'abord : inutile de dire pourquoi si l'état lu n'est plus celui du client, comme
  `unvalidate`, `invoices.rs:1690`) et **avant** l'`UPDATE`. Le court-circuit « rien n'a changé » (`is_no_op_change`)
  passe avant : un `PUT` qui laisse `is_client` à `true` n'appelle jamais le décompte. *(La garde
  `before.is_client && !changes.is_client` ne peut de toute façon pas se déclencher sur un changement nul : l'ordre
  entre elle et `is_no_op_change` n'est pas observable ; voir M7.)*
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
  permet le même `contact_id` dans deux sociétés, `20260416000001_invoices.sql:31-32`) : mutation M4c. Un ajout de champ à la réponse est une release `c` (§ *Versions de l'API*). **Aucune colonne ne s'ajoute à `contacts`** : ni
  `Contact`, ni `COLUMNS`, ni la projection exhaustive du MCP (`mcp/outils/contacts.rs:151-178`) ne bougent.
- **D6 — L'écran : case grisée, phrase sous la case, pas de bulle.** Quand le contact édité est client et que
  `clientInvoiceCount > 0`, la case est `disabled` (cochée) et une phrase s'affiche **sous elle**, rattachée par
  `aria-describedby` : « Ce contact a { n } factures émises : il reste client. » (« Ce contact a 1 facture émise : il
  reste client. » au singulier, convention `-one` du dépôt). Une
  bulle d'aide ne se lit ni au clavier ni au doigt ; le précédent du dépôt est la phrase sous le champ grisé
  (`contact-form-payment-terms-disabled-hint`). La case reste **cochée dans la charge utile** : un champ `disabled`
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
  point 3) : conséquence, un client d'API qui modifie un contact **à factures émises** sans renvoyer `isClient: true`
  recevra le refus de D4. C'est une **conséquence constatée**, non un comportement approuvé : le guide de l'API le dit
  (AC 15) comme un piège à connaître, et il est suivi par **#2106 (P3), déjà ouverte** (« API : un PUT de contact sans
  isClient ou isSupplier retire le rôle en silence » ; son titre couvre aussi `isSupplier`, que la 72-6 ne garde pas),
  hors de cette story.
  Classement de la release : `c`, **avec ⚠️ en tête des notes** (précédent de la v0.20.1, `docs/api-external.md:86`).
- **D9 — Concurrence : un seul angle mort assumé (E3).** Sous `REPEATABLE READ`, trois entrelacements entre la
  validation d'une facture (T1) et la modification du même contact (T2, `contacts::update`) comptent ; les numéros sont
  ceux de la validation P3.
  - **E2 — fermé** (D11). T2 décoche et commite alors que T1 a déjà ouvert son instantané : la lecture de T1 est un
    `SELECT … FOR UPDATE`, une lecture **courante**, qui voit le contact décoché et pose le rôle. Sans verrou, elle aurait
    jugé sur l'instantané périmé et laissé un client facturé non client (mutation M24).
  - **E5 — fermé** (D11). L'audit est écrit à partir de la ligne verrouillée, lue après tout commit concurrent : `before`
    dit l'état réellement remplacé (téléphone et version compris), non un instantané périmé.
  - **E3 — angle mort assumé, seul.** T2 compte les factures émises (la facture de T1 est encore un brouillon pour
    lui), T1 valide et commite **sans rien poser** (le contact est déjà client, donc aucune écriture de T1 sur le contact),
    puis l'`UPDATE … WHERE version = ?` de T2 passe : la facture est validée, le contact décoché (instantané `REPEATABLE
    READ` de la transaction de `update`, qui ne voit jamais la validation de T1). Cela ne fausse ni les comptes ni les
    données (le contact se recoche, ou reçoit le rôle à la validation suivante : D11) : *les cas rares s'écrivent, ils ne
    se codent pas* (CLAUDE.md, décision de Guy du 2026-12-04). Une phrase au manuel (règle 9) ; aucun verrou ajouté à
    `contacts::update`. *(Si Guy le voulait un jour : un `SELECT COUNT(*) … LOCK IN SHARE MODE` dans `update` fermerait E3
    sans cycle ; hors périmètre.)*
  - **Ce n'est plus le seul trou** de l'invariant que la première version de la fiche laissait : un contact non client
    auquel on émettait une facture (fournisseur seul ; client décoché alors qu'il n'avait que des brouillons) restait non
    client sans aucune course. La variante A (D11) le ferme.
- **D10 — Ce que la 72-6 ne prépare pas, et ne gêne pas (#2103).** La demande #2103 (niveau de confiance du client :
  normal, paiement d'avance, bloqué ; migration, v0.28.0) dépend de la 72-6 et de la 72-7. La 72-6 n'ajoute **ni
  colonne, ni champ d'entité, ni état** : `Contact`, `ContactUpdate`, `is_no_op_change`, `COLUMNS` et `FIND_BY_ID_SQL`
  restent tels quels, de sorte que la #2103 y ajoute sa colonne sans conflit. Le décompte est un champ de **réponse**
  (D5), pas de l'entité. Un client « bloqué » reste un client : la garde ne regarde jamais le niveau.
- **D11 — Variante A : la validation d'une facture client pose le rôle « client »** (décision de Guy du 2026-12-14,
  point 1). Le rôle se pose **là où la facture devient validée**, et nulle part ailleurs (inventaire des sites de
  validation : V1 à V11).
  - **Où.** `invoices::validate_invoice` appelle, dans sa transaction, `contacts::ensure_client_in_tx(&mut tx, company_id,
    contact_id, user_id) -> Result<bool, DbError>` (neuve, dans `repositories/contacts.rs`, à côté de `update` : tout ce
    qui écrit `is_client` vit dans ce fichier). Elle prend une **transaction**, jamais le pool : la pose ne peut pas
    survivre à un refus de la validation.
  - **Quand.** Juste après l'`UPDATE invoices … 'validated'` (étape 8) et **avant** l'audit `invoice.validated` (étape 9).
    **Ce n'est pas la position qui protège** : tout se passe dans une seule transaction (`pool.begin()`, `invoices.rs:2237`)
    et chaque erreur du bloc finit par `tx.rollback()` (`:2689-2698`, le bras `Err` à `:2694-2695`) ; une pose placée plus tôt serait donc **annulée
    aussi** par un refus ultérieur (`invoiceTotalZero`, `ConfigurationRequired`). La position ne change que **la durée
    du verrou de ligne du contact** (le plus court possible : après tous les refus) et **l'ordre des lignes d'audit**
    (`contact.updated` d'abord, `invoice.validated` ensuite : AC 17). Rien n'est écrit si la validation échoue, grâce au
    rollback. Voir M15 et M16, déclarées équivalentes pour ce qui est du résultat observable.
  - **Quoi.** Lecture **verrouillante**, prise **après l'étape 8 et juste avant d'écrire** : `SELECT … FROM contacts
    WHERE id = ? AND company_id = ? FOR UPDATE` (la société de la facture : le schéma n'a pas de clé étrangère composite,
    `20260416000001_invoices.sql:31-32`). C'est une lecture **courante** : elle ne juge jamais sur l'instantané de la
    transaction de validation, qui s'ouvre dès la première lecture ordinaire (`fetch_lines`, l'étape 6) et peut être
    périmé (D9, E2 et E5). Le verrou ne dure que de l'étape 8 au commit, quelques millisecondes, après tous les refus
    possibles : il ne sérialise que la queue de deux validations d'un même contact. Contact absent de cette
    société : rien (`Ok(false)`) ; **branche défensive, inatteignable par la route** : l'étape 6 de `validate_invoice`
    (`invoices.rs:2534-2547`, `SELECT name FROM contacts WHERE id = ? AND company_id = ?`, `ok_or_else(… NotFound)`)
    refuse avant, en 404 ; elle se teste **directement** sur la fonction (AC 18). `is_client` déjà vrai dans la ligne verrouillée : rien
    (`Ok(false)`, **ni version ni audit**). Sinon `UPDATE contacts SET is_client = TRUE, version = version + 1 WHERE id = ?
    AND company_id = ?` (la ligne est verrouillée : le rôle est posé, aucune condition de plus) ; l'audit s'écrit **à
    partir de la ligne verrouillée** (`before` = cette ligne, `after` = la ligne relue après l'`UPDATE`) **seulement si
    le rôle y était absent**, et la fonction rend `Ok(true)`. *Motif : la lecture sans verrou suivie d'un `UPDATE`
    conditionnel (forme de la remédiation P2) jugeait sur l'instantané périmé et rouvrait E2 et E5 ; le verrou pris si tard
    coûte moins que ce trou.* **Aucun filtre `active`** : le contact
    archivé qui reçoit une facture est un client de l'histoire (la facture existe, le rôle suit). **Il n'est atteignable
    que par un brouillon antérieur à l'archivage** (la création et la modification d'une facture refusent un contact
    archivé, `routes/invoices.rs:695` ; `contacts::archive` ne regarde pas les brouillons) : le rôle s'y pose quand même
    (sans lui, un contact archivé qui a une facture émise resterait non client), et comme un contact archivé ne se
    modifie pas (`update` le refuse), le rôle ne gêne rien.
  - **Audit.** Une ligne `contact.updated` (entité `contact`, id du contact, auteur : **l'utilisateur de la validation**,
    par `NewAuditLogEntry::user`, **comme `invoice.validated` le fait aujourd'hui**, même quand l'appel vient d'une clé
    d'API : `validate_invoice` ne reçoit que `user_id`, `routes/invoices.rs:1010` ; la conversion vers la clé relève de
    **#431**, que la garde `audit_acteur_garde.rs` suit en `AConvertir`) dont les détails reprennent le format du dépôt, `{ before, after }` par `contact_snapshot_json`, plus
    `cause: "invoice.validated"` et `invoiceId`. Elle s'écrit dans la **même transaction** que l'audit
    `invoice.validated`. **Seul ce détail (`cause`) distingue une pose automatique d'une saisie à la main** : l'écran du
    journal d'audit donne le même libellé aux deux (`audit_labels.rs:115`) ; aucun code d'événement neuf (aucune garde de
    vocabulaire ne bouge).
  - **Un formulaire de contact ouvert pendant la validation.** La pose fait `version + 1` : un utilisateur qui avait
    ouvert la fiche du contact avant la validation et l'enregistre ensuite reçoit `409 OPTIMISTIC_LOCK_CONFLICT`
    (`repositories/contacts.rs:535-563`), alors que rien ne concerne ce qu'il modifiait. C'est acceptable (la mise à jour
    est correcte et le dialogue de conflit existe) ; **écrit au manuel** (règle 9 : rechargez la fiche, ou recochez).
  - **Ce que la route rend.** `ValidatedInvoice` porte `client_role_added: bool` ; `InvoiceResponse` reçoit
    `contactMarkedClient: Option<bool>` (complément `with_contact_marked_client`, comme les `with_*` de la fiche
    `routes/invoices.rs:784-790`) : **présent** (`true` ou `false`) dans la réponse de `POST /invoices/{id}/validate`,
    **omis** partout ailleurs. Un ajout de champ : release `c`. L'API externe, qui n'a pas d'écran, lit ce champ.
  - **L'écran.** Si `contactMarkedClient` vaut `true`, la page de la facture affiche, après « Facture validée », une
    seconde notification : « Le contact de cette facture n'était pas client : Kesh lui a donné le rôle « Client ». »
    (clé `invoice-validate-contact-marked-client`, quatre locales). C'est la lecture minimale de « une phrase à
    l'écran qui le dit » ; la trace durable est l'audit.
  - **Jamais retiré.** Ni la dévalidation, ni la suppression d'un brouillon, ni l'annulation par un avoir ne retirent le
    rôle (AC 21). Seul un utilisateur le décoche, et seulement s'il n'a plus de facture émise (D1).
  - **Ordre des verrous.** `validate_invoice` tient la facture (`FOR UPDATE`, étape 1) puis, **après l'étape 8**, le
    contact (`SELECT … FOR UPDATE`, pris même quand le rôle est déjà posé) ; `contacts::update` prend le contact (verrou
    de ligne de l'`UPDATE`) et **lit** le décompte des factures par une lecture cohérente, **sans verrou** : il ne
    demande jamais de verrou sur une facture, donc aucun cycle facture → contact → facture. La validation est déjà
    rejouée sur interblocage (`retry_on_deadlock`, `routes/invoices.rs:1009`). Un verrou bloqué par un `UPDATE`
    concurrent du contact attend, puis lit l'état courant ; dans l'autre sens, l'`UPDATE` de `update` qui attend la pose
    ne trouve plus sa `version` et rend `409 OPTIMISTIC_LOCK_CONFLICT` (E4, règle 9).
    **Angle mort assumé** : sous `innodb_snapshot_isolation = ON`, une écriture ou une lecture verrouillante d'une ligne
    modifiée depuis la vue rendrait l'erreur 1020, ni rejouée ni traduite (doc-comment de `bank_accounts.rs:1198-1215`) ;
    **sans effet sous MariaDB 10.11**, version de production.
  - **Ce que la règle ne fait pas.** Elle ne corrige pas d'office les contacts existants (décision de Guy) : un contact
    non client qui a déjà des factures émises le reste jusqu'à la validation de sa **prochaine** facture ; on peut aussi
    le cocher à la main (D2). Elle ne bloque jamais une validation : elle pose un rôle, elle ne refuse rien.
  - **Ce que la 72-2 peut lire.** Tout contact dont une facture est émise après cette version est client : le lien vers
    son compte, s'il est réservé aux clients (72-1, Q1), ne le perd pas.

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
   72-6 ; contact archivé : `IllegalStateTransition`, comme avant.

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
   cette fonction groupée (M10, tuée par lecture) ; **la facture d'une autre société portant le même `contact_id`**, insérée
   en SQL brut, ne compte pas dans la requête groupée (M4c). Une réponse de `imported_supplier_invoices` (candidats) n'a pas le
   champ.
9. **API externe.** Une clé `read-write` obtient le même `409` ; le même corps (la route est la même). Une clé `read`
   garde son `403` d'avant (le refus de la 72-6 n'est atteint qu'après les droits).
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

14. **Le manuel écrit chaque règle (tâche « manuel »).** Les dix règles (et la 9 bis) de la section *Manuel* ci-dessous figurent
    au chapitre `carnet-d-adresses.tex` et, pour la question qu'un utilisateur se pose, à la FAQ ; **le chapitre décrit
    d'abord les cases « Client » et « Fournisseur »** (il ne les décrit pas aujourd'hui : sa liste des champs,
    `carnet-d-adresses.tex:14-24`, n'en dit rien). La phrase de la pose du rôle figure aussi à `facturation.tex`
    (« Valider une facture »).
15. **Le guide de l'API et les notes de version.** `docs/api-external.md` documente, **avec un ⚠️ en tête, sur le modèle
    de la v0.20.1 (`:86`)** : le code `CONTACT_CLIENT_HAS_INVOICES` (409, `details.invoiceCount`) ; le champ
    `clientInvoiceCount` des réponses du carnet ; le champ `contactMarkedClient` de la réponse de
    `POST /invoices/{id}/validate` et la pose du rôle ; et le piège du `PUT /contacts/{id}`, **remplacement complet** où
    un champ omis vaut `false` ou s'efface — `isClient` comme tous les autres — de sorte que l'omission de `isClient`
    sur un contact à factures émises est refusée. Les *Notes de version* portent le même ⚠️ **en tête**.
16. **Aucune migration, aucune correction d'office.** `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé ;
    `git diff` ne porte aucune écriture de `is_client` hors de `contacts::update` et de `contacts::ensure_client_in_tx` ;
    `grep -rn "is_client" crates/kesh-db/migrations crates/kesh-db/src/backfill.rs` n'apporte rien de neuf ; un contact
    décoché avant la 72-6, avec des factures, reste non client après la montée de version tant qu'on ne lui valide pas
    une nouvelle facture (test du dépôt sur ce contact, AC 4 ; M14 tuée par lecture).

**Validation d'une facture (D11, variante A)**

17. **Le rôle se pose (`kesh-db`).** Un contact `is_client = false` (fournisseur seul) et un brouillon de facture :
    `validate_invoice` réussit ; le contact lu ensuite est `is_client = true`, `version + 1` ;
    `ValidatedInvoice.client_role_added == true` ; l'audit porte **une** ligne `contact.updated` (entité `contact`, id du
    contact, auteur : l'utilisateur de la validation, **même transaction** que `invoice.validated`) dont les détails
    sont `before.isClient = false`, `after.isClient = true`, `cause = "invoice.validated"`, `invoiceId` ; la ligne
    `invoice.validated` existante est inchangée. **Ordre** : la ligne `contact.updated` a un `id` **inférieur** à celle de
    `invoice.validated` (M16b). **Lecture courante (M24, E2 et E5)** : la transaction de la validation ouvre son
    instantané par une lecture ordinaire du contact, puis une **autre connexion** modifie le téléphone du contact
    (`contacts::update`, commit) ; ensuite `ensure_client_in_tx` s'exécute dans la première transaction : l'audit
    `contact.updated` porte, dans `before`, le **nouveau** téléphone et la **nouvelle** version, et le rôle est posé.
    Même montage avec une décoche concurrente : le rôle est posé (E2).
18. **Rien à poser.** Contact **déjà client** : `client_role_added == false`, `version` du contact **inchangée**, **aucune**
    ligne `contact.updated` ajoutée. Contact **d'une autre société** (facture de la société A visant, en SQL brut dans le
    test, le contact de la société B) : **`validate_invoice` rend `NotFound` (404)** à l'étape 6
    (`invoices.rs:2534-2547`), **aucune pose** : le contact de B est intact (`is_client`, `version`, audit) et rien n'est
    écrit. La branche `Ok(false)` de `contacts::ensure_client_in_tx` pour un contact d'une autre société est
    **défensive, inatteignable par la route** ; elle se teste **directement** (appel de la fonction, dans une
    transaction, avec le `company_id` de A et le `contact_id` de B : `Ok(false)`, B non touché ; tue M19). Contact
    **archivé** non client : le rôle est posé (D11) ; le test archive le contact **après** la création du brouillon
    (seul un brouillon antérieur à l'archivage atteint ce cas).
19. **Atomicité.** Une validation **refusée** (facture dont toutes les lignes sont à zéro : `invoiceTotalZero` ; et
    configuration manquante : `ConfigurationRequired`) laisse le contact non client, `version` inchangée, aucune ligne
    `contact.updated` (**le rollback annule la pose quelle que soit sa position** : M15 est équivalente, voir § Mutations) ;
    une validation réussie puis une seconde validation d'une autre facture du même contact :
    `client_role_added == false` la seconde fois, `version` du contact inchangée.
20. **Route et API externe (`kesh-api`).** `POST /api/v1/invoices/{id}/validate` d'un brouillon d'un contact non client :
    `200`, `contactMarkedClient: true` ; d'un brouillon d'un contact client : `contactMarkedClient: false` ; les autres
    réponses de facture (`GET`, `PUT`, `POST`, `unvalidate`, règlements) **n'ont pas** le champ. Ensuite
    `GET /contacts/{id}` rend `isClient: true`, `clientInvoiceCount: 1`, et le `PUT` qui le décoche rend `409` (chaîne
    complète). Une clé `read-write` obtient la même réponse, la même pose et la même ligne d'audit, attribuée **comme
    `invoice.validated` le fait aujourd'hui** : à l'utilisateur créateur de la clé, `actor_type = user` (site à convertir
    vers la clé, **#431**, que cette story ne traite pas) ; une clé `read` garde son `403`. La garde
    `audit_acteur_garde.rs` reste verte avec sa ligne `SITES` neuve (tâche 1.4).
21. **Le rôle n'est jamais retiré.** Après `unvalidate` de cette facture, le contact **reste** `is_client = true`, sa
    `version` est inchangée, aucune ligne `contact.updated` n'est ajoutée ; après sa suppression comme brouillon, de
    même ; après l'annulation par un avoir d'une autre facture du contact, de même.
22. **L'écran dit la pose (`frontend/invoices`).** `confirmValidate` lit `contactMarkedClient` sur **la réponse de la
    validation** (`updated`), non sur la facture relue ensuite par `getInvoice(updated.id)`, qui n'a pas le champ
    (AC 20, `invoices/[id]/+page.svelte:607-614`) ; le test simule les deux appels. Quand cette réponse porte `contactMarkedClient: true`,
    la page de la facture affiche, par **`notifyInfo`** (notification d'information, non `notifyWarning`, **4 000 ms**, la
    durée des notifications de succès, `frontend/src/lib/shared/utils/notify.ts:22`, contre 6 000 ms pour une erreur,
    `:25`), la notification « Le contact de cette facture n'était pas client : Kesh lui a donné le
    rôle « Client ». » (`invoice-validate-contact-marked-client`) **en plus** de « Facture validée — { $invoiceNumber } » ;
    avec `false` ou sans le champ, **aucune** seconde notification. Quatre locales, repli compris.

## Tâches

- [ ] **Tâche 0 — Étape 0 du développement** (AC: 16)
  - [ ] 0.1 Reprendre `main` si la tête de l'Epic 72 a bougé ; relire les lignes citées (le dépôt a pu changer).
  - [ ] 0.2 Inventorier les tests existants qui décochent un client à factures **ou qui l'écrasent sans le dire**. Le grep
    couvre **les deux formes** — Rust `is_client: false` et JSON `"isClient": false` (deux sites dans les tests d'API) — **et
    les `PUT` qui omettent `isClient`** : `grep -rnE "isClient\"?: *false|is_client: *false" crates/*/tests crates/*/src
    frontend/tests` **plus** la liste de tous les `PUT …/contacts/{` de `crates/kesh-api/tests/` (huit fichiers, dont
    `customer_account_e2e.rs`) ; pour chacun, noter s'il porte `isClient` et si le contact a des factures émises. Ceux qui
    attendent un `200` se corrigent, ou se convertissent en tests du refus. **Et** inventorier les tests qui valident une
    facture d'un contact non client et lisent ensuite `is_client`, `version` ou l'audit du contact (la variante A les
    change).
- [ ] **Tâche 1 — Dépôt** (AC: 1-5, 17-19, 21)
  - [ ] 1.1 `DbError::ContactClientHasInvoices { count: i64 }` (`kesh-db/src/errors.rs`, avec le code `CONTACT_CLIENT_HAS_INVOICES` à la table des codes, `:3180-3240`).
  - [ ] 1.2 `invoices::count_issued_by_contact` (`COUNT(*)`, D1) et `count_issued_by_contacts` (groupée, D5), exécutables sur une
    transaction ; rangées dans `repositories/invoices.rs` à côté de leurs voisines (pas de dépôt neuf). Le prédicat est
    **`CHRONOLOGY_INVOICE_SQL`** (D1), promue `pub(crate)` ou déplacée à côté d'`OPEN_RECEIVABLE_INVOICE_SQL` : une seule
    définition (DRY).
  - [ ] 1.3 La garde dans `contacts::update`, entre le court-circuit no-op et l'`UPDATE` (`repositories/contacts.rs:~575`) :
    `if before.is_client && !changes.is_client { count > 0 → rollback, Err }`, société lue sur `before.company_id`.
    Doc-comment de la fonction mis à jour.
  - [ ] 1.4 **Variante A** : `contacts::ensure_client_in_tx` (D11, `SELECT … FOR UPDATE` du contact), appelée par
    `invoices::validate_invoice` entre l'`UPDATE` de l'étape 8 et l'audit de l'étape 9 ; `ValidatedInvoice.client_role_added`.
    Doc-comments de `validate_invoice` et de `ensure_client_in_tx`. `kesh-seed/src/pieges.rs:590` compile sans
    changement. **Garde des acteurs** (`crates/kesh-api/tests/audit_acteur_garde.rs`, table `SITES`) : ajouter la ligne
    `("crates/kesh-db/src/repositories/contacts.rs", "ensure_client_in_tx", User, 1, AConvertir, "`validate_invoice_handler`
    (lib.rs:888-889) par `invoices::validate_invoice` ; conversion vers la clé : #431")`, faute de quoi la garde rougit
    (le `NewAuditLogEntry::user(` neuf n'y est pas inventorié). Ne pas faire porter la clé par `validate_invoice` ici :
    hors périmètre, #431.
- [ ] **Tâche 2 — Route** (AC: 6-10, 20)
  - [ ] 2.1 `errors.rs` : le bras de `DbError::ContactClientHasInvoices` (409, `details.invoiceCount`, clé `error-contact-client-has-invoices`) ;
    ligne de `textes_coherents.rs` (`("error-contact-client-has-invoices", 1, &[])`).
  - [ ] 2.2 `ContactResponse.client_invoice_count: Option<i64>` (`skip_serializing_if`), renseigné par `contact_response_with_label` ou ses appelants
    (liste groupée, fiche, création, modification, **archivage**) ; `contact_response_with_label` (`routes/contacts.rs:539`) reçoit le décompte.
  - [ ] 2.2 bis `InvoiceResponse.contact_marked_client: Option<bool>` (`skip_serializing_if`, complément `with_contact_marked_client`,
    posé **seulement** par `validate_invoice_handler`, `routes/invoices.rs:1013`) ; test des autres réponses (absent).
  - [ ] 2.3 Ne pas toucher `Contact`, `COLUMNS`, `services/carnet.rs`, `mcp/outils/contacts.rs` (D10). Si la liste passe par
    `carnet::lister`, le décompte se lit dans la route, après la page.
- [ ] **Tâche 3 — Catalogues i18n** (AC: 6, 11, 13, 22) : quatre locales, un seul bloc par epic.
  - [ ] 3.1 `error-contact-client-has-invoices` (message serveur, sans compteur : « Ce contact a des factures émises : il reste client. »).
  - [ ] 3.2 `contact-form-is-client-locked-hint` et `contact-form-is-client-locked-hint-one` (avec `{ $count }`), repli `i18nMsg` dans `+page.svelte`.
  - [ ] 3.2 bis `invoice-validate-contact-marked-client` (page de la facture), repli `i18nMsg`.
  - [ ] 3.3 Vérifier `lint-i18n-ownership` et `i18n-keys.test.ts` (`sitesTotal` se recompte depuis la source).
- [ ] **Tâche 4 — Écran** (AC: 11-13, 22)
  - [ ] 4.1 `contacts.types.ts` : `clientInvoiceCount?: number` ; `invoices` : `contactMarkedClient?: boolean` sur la réponse de `validateInvoice`.
  - [ ] 4.2 `+page.svelte` des contacts : `disabled` de la case, phrase, `aria-describedby`, bras `CONTACT_CLIENT_HAS_INVOICES` de `submitForm` (D7) ;
    `invoices/[id]/+page.svelte` : la seconde notification de `confirmValidate` (D11).
  - [ ] 4.3 **Recette visuelle** (CLAUDE.md) : captures de **chaque état touché** (case active sans facture ;
    case grisée avec phrase au pluriel ; au singulier ; contact non client à factures, case active ; refus d'un écran périmé ;
    validation d'une facture d'un contact non client : les deux notifications), thème clair seulement, hors dépôt
    (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue de code. **La base de démonstration
    (`seed_demo`) ne crée ni contact ni facture** (`grep contacts crates/kesh-seed/src/lib.rs` est vide ; `pieges.rs` est
    un module de fixtures de test, non la démonstration) : les captures se prennent sur une base de démonstration où l'on
    **crée à la main des contacts et des factures inventés**.
- [ ] **Tâche 5 — Tests** (AC: 1-13, 17-22), tous **vus rouges** avant le correctif (§ Mutations)
  - [ ] 5.1 `kesh-db` : tests `#[sqlx::test]` du dépôt (AC 1-5, 17-19, 21), dont le contact décoché d'avant (AC 4, 16), l'insertion en SQL
    brut d'une facture d'une autre société portant le `contact_id` d'un contact de A (AC 2, 8), le **test direct** de
    `contacts::ensure_client_in_tx` sur le contact d'une autre société (AC 18, M19) et `count_issued_by_contacts` (AC 8), le test à deux connexions de la lecture courante (AC 17, M24).
  - [ ] 5.2 `kesh-api` : `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs` (AC 6-10, 20) ; test unitaire du bras d'`errors.rs`.
  - [ ] 5.3 `frontend` : `contacts-page.test.ts` (AC 11-13), `invoice-validate-page.test.ts` (AC 22) ; **E2E Playwright** : un parcours
    « valider une facture d'un fournisseur seul, puis voir sa case Client grisée » et un parcours « décocher un client à factures »
    (dernier commit de code, suite complète en local, `docs/testing.md`).
- [ ] **Tâche 6 — Manuel** (AC: 14, 15) — voir § *Manuel*. **D'abord** décrire les cases « Client » et « Fournisseur » à la liste des champs
  de `carnet-d-adresses.tex` (`:14-24`, qui n'en dit rien), **puis** les dix règles ; la pose du rôle aussi à `facturation.tex`.
- [ ] **Tâche 6 bis — Guide de l'API `docs/api-external.md`** (AC: 15) : le ⚠️ en tête du 409 `CONTACT_CLIENT_HAS_INVOICES` et de
  l'omission de `isClient`, sur le modèle de `:86` ; la ligne des contacts (`:237`, champ `clientInvoiceCount`) ; le § de
  `POST /invoices/{id}/validate` (`:758` : la pose du rôle par la validation et le champ `contactMarkedClient`), **avec,
  sous le ⚠️, la phrase** : la pose incrémente la `version` du contact ; une intégration qui garde cette `version` reçoit
  `409 OPTIMISTIC_LOCK_CONFLICT` à son prochain `PUT` : relire le contact après une validation qui rend
  `contactMarkedClient: true`.
- [ ] **Tâche 7 — Notes de version** (AC: 15) : § *Notes de version* ci-dessous, avec leur ⚠️ en tête, pour le CHANGELOG assemblé à l'intégration.
- [ ] **Tâche 8 — Propagation** : grep de la **valeur** `is_client|isClient` sur le dépôt après le patch (code, fiches, i18n des quatre
  locales, fallbacks Svelte, manuels, `docs/api-external.md`, MCP) ; aucun site écrivant le rôle hors de ceux de l'inventaire
  (n° 1 et n° 11) ; grep de la **valeur** « factures validées » / « facture validée » dans les phrases de l'écran, du
  message, du manuel et des notes (elles disent désormais « émises »).

## Mutations à jouer

*Chacune doit faire rougir au moins un test nommé ; sinon le test est faux (CLAUDE.md : tests vus rouges). Après chaque
`cp`/`mv` d'une mutation restaurée, `touch` du fichier (cargo garde le binaire muté).*

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | Retirer la garde de `contacts::update` (ou la poser dans la route seulement) | AC 1, 2, 6 |
| M2 | Le prédicat sans la facture annulée (`status = 'validated'` seul) | AC 2 (l'unique facture annulée par un avoir : le contact ne se décoche pas) — **décision de Guy du 2026-12-14 : la mutation s'inverse par rapport à la première version, c'est bien l'ajout du `cancelled` qu'il faut garder** |
| M2b | Le prédicat `status IN ('validated','cancelled')` au lieu de `CHRONOLOGY_INVOICE_SQL` | AC 2 (une `cancelled` sans avoir `issued` ne compte pas) |
| M3 | `status IN ('draft','validated','cancelled')` ou aucun filtre de statut | AC 2 (le brouillon ne compte pas) |
| M4 | Retirer le filtre `contact_id` du décompte | AC 2 (la facture d'un autre contact) |
| M4b | Retirer le filtre `company_id` du décompte | AC 2 (la facture d'**une autre société portant le même `contact_id`**, insérée en SQL brut) |
| M4c | Retirer le filtre `company_id` de la requête **groupée** (`count_issued_by_contacts`) | AC 8 (la facture, en SQL brut, d'une autre société portant le même `contact_id` ne compte pas) |
| M5 | Garde sans `before.is_client` (refuser tout `is_client = false`) | AC 4 (contact non client à factures) |
| M6 | Garde avant le test de version (ordre des refus inversé) | AC 5 |
| M7 | Garde placée **avant** `is_no_op_change` | **Équivalente, déclarée.** La garde est `before.is_client && !changes.is_client` ; un changement nul a `changes.is_client == before.is_client`, donc elle ne se déclenche jamais, quel que soit l'ordre : aucun test ne peut la distinguer, et « sans décompte lu » n'est pas observable. Aucun AC ne la couvre. |
| M8 | Rendre `422` au lieu de `409`, ou changer le code | AC 6 |
| M9 | Omettre `details.invoiceCount` | AC 6, 13 |
| M10 | `clientInvoiceCount` calculé par contact dans la liste (N requêtes) | **Tuée par lecture** (aucun test ne compte les requêtes) : la liste de `routes/contacts.rs` n'appelle que `count_issued_by_contacts`, **une seule fois, hors de toute boucle**, sur tous les identifiants de la page (`grep -n "count_issued_by_contact" crates/kesh-api/src/routes/contacts.rs` : aucune occurrence de la forme au singulier dans la fonction de liste, et l'appel groupé lu hors de tout `for`/`map`/`iter` ; extrait cité au Dev Agent Record) ; la fonction groupée est testée seule (AC 8). |
| M11 | Écran : retirer `disabled`, ou la phrase, ou `aria-describedby` | AC 11 |
| M12 | Écran : lire la case dans le DOM au lieu de `formIsClient` (case grisée envoie `false`) | AC 12 |
| M13 | Écran : traiter le `409` dans le `else` générique | AC 13 |
| M14 | Écrire `is_client` en base à la montée (correction d'office) | **Tuée par lecture** (un rattrapage dans `backfill.rs` ou au démarrage ne change pas le nombre de migrations, et `#[sqlx::test]` ne l'exécute pas) : AC 16, `grep -rn "is_client" crates/kesh-db/migrations crates/kesh-db/src/backfill.rs` et `git diff` n'y trouvent aucune écriture, relevés cités au Dev Agent Record ; le contact décoché d'avant est gardé par AC 4. |
| M15 | `ensure_client_in_tx` appelée **avant** les refus de `validate_invoice` (par exemple juste après le verrou de l'étape 1) | **Équivalente quant au résultat observable, déclarée.** Tout est dans une seule transaction et chaque erreur finit par `tx.rollback()` (`invoices.rs:2237`, `:2689-2698`) : un refus ultérieur annule aussi la pose, le contact reste non client, `version` inchangée, aucune ligne d'audit. L'AC 19 passe avec la mutation. La position ne joue que sur la durée du verrou du contact (non observable par un test) ; l'**ordre** des audits est gardé par l'AC 17 (voir M16b). |
| M16 | Rôle posé sans audit, ou sans `version + 1` | AC 17 |
| M16b | Pose et audit `contact.updated` placés **après** l'audit `invoice.validated` | AC 17 (assertion d'ordre : `id` de `contact.updated` < `id` de `invoice.validated`) |
| M16c | Audit écrit **hors de la transaction** (par le pool) | **Équivalente, déclarée** : après l'étape 8 il ne reste aucun refus possible, donc rien ne distingue l'audit par le pool de l'audit par `tx` dans un test ; **tuée par lecture**, pour deux faits : `ensure_client_in_tx` ne reçoit **pas de pool** (elle prend `&mut Transaction`), et `audit_log` n'a **aucune** écriture par pool (`grep -n "pub async fn" crates/kesh-db/src/repositories/audit_log.rs` : seule `insert_in_tx` écrit ; relevés cités au Dev Agent Record). |
| M17 | Rôle posé à **chaque** validation (sans tester `is_client`) : version et audit à chaque fois | AC 18, 19 (contact déjà client : version inchangée, aucune ligne) |
| M18 | La dévalidation, la suppression ou l'avoir retire le rôle | AC 21 |
| M19 | Pose sans filtre `company_id` (contact d'une autre société touché) | AC 18 (**test direct** de `contacts::ensure_client_in_tx` en SQL brut : `company_id` de A, `contact_id` de B ; passer par `validate_invoice` est impossible, l'étape 6 refuse d'abord en 404) |
| M20 | Pose par le pool, hors transaction | **Tuée par lecture** : `ensure_client_in_tx` prend `&mut Transaction`, le compilateur interdit le pool ; relevé de la signature cité au Dev Agent Record. |
| M21 | Route : omettre `contactMarkedClient`, ou le poser hors de la réponse de validation | AC 20 |
| M22 | Écran : seconde notification affichée quand `contactMarkedClient` est `false` ou absent, ou jamais ; ou lue sur la facture relue par `getInvoice` au lieu de la réponse de la validation | AC 22 (le test simule aussi `getInvoice`, dont la réponse n'a pas le champ) |
| M23 | Audit `contact.updated` écrit même quand le rôle était déjà posé (sans tester `is_client` de la ligne verrouillée) | AC 18 (contact déjà client : aucune ligne `contact.updated` ajoutée) |
| M24 | Lecture du contact **sans** `FOR UPDATE` (lecture cohérente, instantané périmé : E2, E5) | AC 17, test à deux connexions : `before` de l'audit porte le téléphone et la version d'avant la validation, et non les nouveaux ; ou, en E2, le rôle n'est pas posé |

## Manuel (règles visibles, à écrire)

*Décision de Guy du 2026-12-01 : toute règle visible s'écrit au manuel. Chapitre `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
(sous-section Contacts, après la liste des champs, `:8-24`) et FAQ `faq-et-depannage-utilisateur.tex`. Les passes de
validation et de revue vérifient que **chacune** figure, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
Le chapitre `carnet-d-adresses` n'est pas encore réécrit en langage clair (story 77-8) : la 72-6 y ajoute ses règles,
et la 77-8 les reprend si elle arrive la seconde.*

**Préalable (L-6)** : le chapitre ne décrit pas aujourd'hui les cases « Client » et « Fournisseur » (sa liste des champs,
`:14-24`, n'en dit rien ; seule la ligne 6 cite « clients, fournisseurs »). La tâche 6 les y **décrit d'abord** : ce que
chaque case veut dire, qu'elles sont indépendantes (un contact peut être les deux, ou aucun), puis les dix règles.

1. **Un contact qui a des factures émises est client.** Quand vous **validez** une facture pour un contact qui n'a pas le
   rôle « Client » (un fournisseur seul, par exemple), Kesh le lui **donne**, dans la même opération, le **dit à
   l'écran** (« Le contact de cette facture n'était pas client : Kesh lui a donné le rôle « Client ». ») et l'inscrit au
   journal d'audit. Tant que le contact a des factures émises, la case « Client » est **grisée et cochée**, et Kesh
   refuse de la décocher.
2. **Ce qui compte : les factures émises** — validées, payées ou non, **et** annulées par un avoir (toute facture
   remboursée en tout ou en partie l'est par un avoir : elle reste une facture de ce client). **Ce qui ne compte pas** :
   les brouillons ; les avoirs à part (ils suivent leur facture).
3. **Le refus** : code d'erreur `CONTACT_CLIENT_HAS_INVOICES` et message exact (« Ce contact a des factures émises : il
   reste client. ») ; le nombre figure sous la case (« Ce contact a 3 factures émises : il reste client. », « Ce contact
   a 1 facture émise : il reste client. »).
4. **Comment redevenir décochable** : seule la **dévalidation de toutes** les factures comptées rend la case décochable
   (supprimer des brouillons n'y change rien ; les factures validées ne se suppriment pas). **Le chapitre ne recopie pas
   la liste des refus de la dévalidation : il renvoie au tableau de « Dévalider une facture »** (`facturation.tex`,
   `\ref{sec:suppression-facture}`), qui dit chaque empêchement et la façon de le lever (variante simple retenue par Guy
   le 2026-12-14). Une seule phrase s'y ajoute : une facture créditée par un avoir, envoyée par e-mail depuis Kesh ou
   avec un historique de rappels est **définitive**, et son contact reste alors client. Même renvoi dans la FAQ.
5. **Un fournisseur n'est pas concerné** : la case « Fournisseur » se décoche librement ; un contact peut être client
   **et** fournisseur.
6. **Rien n'est corrigé d'office** : un contact décoché avant cette version, qui a des factures, reste tel quel — il
   devient client à la validation de sa **prochaine** facture ; on peut aussi le recocher à la main ; il ne se décoche
   de nouveau que lorsqu'il n'a plus de facture émise (règle 4).
7. **Qui peut** : les rôles qui modifient un contact (Comptable et plus) ; une clé d'API `read-write` est soumise à la
   même règle.
8. **Une application qui modifie un contact par l'API** : le `PUT` est un **remplacement complet**, un champ omis vaut
   `false` ou s'efface, `isClient` comme les autres ; il faut donc renvoyer `isClient: true`, sans quoi la modification
   d'un contact qui a des factures émises est refusée (guide de l'API). *(Constat, non promesse : cette story ne change
   pas ce comportement.)*
9. **Cas rare** : si une facture est validée à l'instant même où un autre utilisateur décoche la case d'un contact déjà
   client, la décoche peut passer (D9, E3, seul angle mort) ; recochez la case, ou validez la facture suivante. **Et** : un formulaire de contact resté ouvert pendant
   la validation d'une de ses factures reçoit, à l'enregistrement, un « Conflit de version » (la validation a posé le
   rôle) : rechargez la fiche, ou recochez la case, puis enregistrez de nouveau.
9 bis. **Contact archivé** : un contact archivé depuis qu'on a préparé un brouillon de facture reçoit quand même le rôle
   « Client » à la validation de ce brouillon (la création d'une facture refuse un contact archivé ; seul un brouillon
   antérieur à l'archivage atteint ce cas).
10. **Le rôle n'est jamais retiré par Kesh** : ni la dévalidation d'une facture, ni la suppression d'un brouillon, ni un
    avoir ne retirent le rôle « Client » ; seul un utilisateur le décoche, et seulement quand le contact n'a plus de
    facture émise.

FAQ : « Pourquoi ne puis-je pas décocher la case Client d'un contact ? » → règles 1, 2 et 4 (renvoi au tableau de
« Dévalider une facture »).

## Hors périmètre (angles morts assumés)

- **Fusion de contacts** : n'existe pas (inventaire n° 8).
- **Restauration d'une sauvegarde** qui porte déjà un contact incohérent : rend la source (inventaire n° 3).
- **Le niveau de confiance** (#2103), **le blocage manuel d'un client** (Epic 105), **le compte client** (72-1, 72-2) : autres stories.
- **Exiger `is_client` pour créer une facture** : hors décision de Guy ; non traité. (La **validation**, elle, pose le
  rôle : D11.) Un brouillon peut donc exister pour un contact non client ; le rôle se pose à sa validation.
- **Le `PUT /contacts/{id}` qui efface en silence les champs omis** (D8) : **#2106 (P3), déjà ouverte** ;
  cette story n'y touche pas, et ses tests le constatent sans l'approuver (AC 7).
- **Les contacts existants non clients à factures** : non corrigés (décision de Guy) ; ils le sont à la validation de leur
  prochaine facture (D11).
- **Concurrence** : D9.
- **Les traductions DE, IT et EN du manuel** : viendront plus tard (CLAUDE.md § 4-ter).

## Décisions de Guy et classement (plus aucune question ouverte)

*Les deux questions de la première version de la fiche sont tranchées (2026-12-14) ; elles ne bloquent plus rien.*

1. **Facture annulée par un avoir : elle compte** (D1, AC 2, M2, règles 1 et 2 du manuel, phrase « n factures émises »).
2. **Annonce aux utilisateurs de l'API : release `c`, avec ⚠️ en tête des notes de version et du guide de l'API**
   (précédent de la v0.20.1, `docs/api-external.md:86`). Pas de `b` : la v0.27.1 reste la release `c` de l'Epic 72
   (fichier d'epic : « l'Epic 72 reste une release `c` »), et le milestone v0.28.0 (Epic 105, #2103) n'est pas touché.
3. **Variante A** (D11) : la validation d'une facture pose le rôle.
4. **Le champ omis** ne change pas (D8) : il est suivi par **#2106 (P3)**, déjà ouverte.

## Recoupements

- **Story 72-1** (fusionnée) : la route du compte lit le contact quel que soit `is_client` (D11 de la 72-1) ; la 72-6 n'y
  touche pas. `customer_accounts.rs:212` fournit la définition de « facture du compte » que D1 reprend.
- **Story 72-2** (écran du compte, backlog) : elle peut lire `clientInvoiceCount`. **Le lien vers le compte peut être
  réservé aux clients** (72-1, Q1) : grâce à la variante A, un contact dont on émet une facture après cette version est
  client et ne le perd pas ; **à signaler à la 72-2** que les contacts non clients à factures **d'avant** cette version
  (non corrigés d'office) n'auraient pas le lien tant qu'on ne leur a pas validé une nouvelle facture ou coché la case. Fichiers voisins
  (`routes/(app)/contacts/`) : la 72-2 touche `contacts` pour des liens, la 72-6 pour la case. Le second arrivé résout
  en gardant les deux côtés.
- **#2103** (niveau de confiance, v0.28.0, migration) : voir D10 ; elle ajoutera sa colonne à `Contact`/`ContactUpdate`
  après la 72-6 ; `is_no_op_change` et `COLUMNS` n'ont rien à reprendre de la 72-6.
- **Story 72-7** (solder le compte) : un client soldé en perte reste client ; la garde l'y aide.
- **Epic 77** (manuels en langage clair, story 77-8 « carnet d'adresses ») : le chapitre est partagé ; la story qui
  arrive la seconde reprend les règles de la § Manuel.
- **Epic 70** (factures récurrentes, #223) : s'il valide des factures, il passe par `validate_invoice` et hérite de la pose
  du rôle (V6). **Aucune fiche de l'Epic 70 n'existe** (seule #223 porte la demande) : la règle « valider pose le rôle ;
  `contactMarkedClient` n'a pas d'écran dans un traitement par lot » **sera rappelée dans #223** (commentaire ajouté par
  l'orchestrateur, rien n'est écrit sur GitHub par cette fiche) et reprise au fichier d'epic quand il naîtra.
- **Epics de Beat** : aucun fichier commun (`routes/contacts.rs`, `routes/invoices.rs`, `repositories/invoices.rs` :
  à confirmer par le message de synchronisation).
- **Module `kesh-db`** : la story touche un repository ; **gate complet obligatoire** en cours de boucle
  (CLAUDE.md, exception `kesh-db`).

## Notes de version (pour le CHANGELOG)

- ⚠️ **Changement de contrat de l'API** *(en tête des notes, sur le modèle de la v0.20.1)* : `PUT /api/v1/contacts/{id}`
  rend désormais **`409 CONTACT_CLIENT_HAS_INVOICES`** (`details.invoiceCount`) quand il décoche `isClient` d'un contact qui
  a des factures émises. **Le `PUT` étant un remplacement complet, un `PUT` qui omet `isClient` le lit `false`** : une
  intégration qui modifiait un tel contact sans renvoyer `isClient: true` recevait `200` et retirait le rôle ; elle reçoit
  `409`. Renvoyez `isClient: true`. `POST /api/v1/invoices/{id}/validate` pose le rôle « Client » du contact qui ne
  l'avait pas (`contactMarkedClient` dans la réponse).
- **Un contact qui a des factures client reste un client.** Quand vous validez une facture pour un contact qui n'est pas
  client, Kesh lui donne le rôle « Client », le dit à l'écran et l'inscrit au journal d'audit. La case « Client » du
  carnet d'adresses est ensuite grisée, et Kesh refuse de la décocher, tant que le contact a des factures émises
  (validées, payées ou non, ou annulées par un avoir) ; les brouillons ne comptent pas. Une facture créditée par un
  avoir, envoyée par e-mail depuis Kesh ou rappelée est définitive : son contact reste client. Pour les autres
  empêchements à la dévalidation et la façon de les lever, voir « Dévalider une facture » dans le manuel.
  Les contacts décochés avant cette version ne sont pas modifiés ; le rôle n'est jamais retiré automatiquement.
- **API** : les réponses du carnet portent un champ `clientInvoiceCount` (nombre de factures émises), et la réponse de la
  validation d'une facture un champ `contactMarkedClient`. Aucune migration.

## Dev Notes

- **Lignes à relire avant de coder** : `repositories/contacts.rs:496-563` (no-op, verrous), `:578-615` (`UPDATE` et audit) ;
  `routes/contacts.rs:133` (défaut serde), `:539` (`contact_response_with_label`), `:756-822` (`update_contact`) ;
  `errors.rs:6992-7011` (modèle d'un bras avec `details`), `:3139` ; `+page.svelte:447`, `:567`, `:631`, `:1034-1038`.
- **Pas de nouveau dépôt, pas de service.** La règle est une garde du dépôt ; le décompte est une requête de
  `repositories/invoices.rs`. Les tests de dépôt `#[sqlx::test]` montent le squash `crates/kesh-db/test-schema/`.
- **Piège des types** : `COUNT(*)` rend `i64` en sqlx/MariaDB (`query_scalar::<_, i64>`).
- **Piège de l'écran** : un `<input disabled>` ne se lit pas dans le DOM par `bind:checked` quand on le désactive dynamiquement ;
  garder la valeur dans `formIsClient`, jamais dans l'élément (M12).
- **Standards** : `scripts/test-fast.sh`, puis gate complet avant déclaration de fin (CLAUDE.md § Test Locally First) ; E2E
  complet en local au dernier commit de code ; commits « refs #2083 », sans mot-clé de fermeture.
- **Modules touchés, recomptés après la variante A** (module = crate ou domaine du frontend dont le **code de production**
  change, CLAUDE.md § La passe ciblée) : **cinq** — `kesh-db`, `kesh-api`, `kesh-i18n` (les catalogues sont dans le
  crate), `frontend/contacts`, `frontend/invoices`. Le guide de l'API et le manuel ne comptent pas (documentation) ;
  `kesh-seed` compile sans changement. **Règle de splitting** : le seuil est « **plus de** cinq » ; cinq l'**atteint sans
  le dépasser** (la première version en comptait trois : la variante A ajoute `frontend/invoices`, et `kesh-i18n` compte
  désormais, ce que la première version omettait). La validation P3 a **recyclé** (Change Log) : variantes simples
  retenues par Guy le 2026-12-14 ; **découpage 72-6a / 72-6b proposé, en attente de la décision de Guy**.
- **Variante A : ce qu'il faut savoir en développant.** La pose du rôle est dans la transaction de `validate_invoice`,
  après l'`UPDATE` de l'étape 8, par un `SELECT … FOR UPDATE` du contact (lecture courante, jamais l'instantané) ; la
  fonction est déjà rejouée sur interblocage, et l'ordre des verrous (facture, puis contact) ne forme pas de cycle avec
  `contacts::update` (D11). Écrire l'audit à partir de la ligne verrouillée, avec `NewAuditLogEntry::user` (#431).

### Fichiers touchés (prévision)

- `crates/kesh-db/src/errors.rs` (variante, code) ; `crates/kesh-db/src/repositories/contacts.rs` (garde, `ensure_client_in_tx`,
  doc-comment) ; `crates/kesh-db/src/repositories/invoices.rs` (deux décomptes, appel de `ensure_client_in_tx` et
  `client_role_added` dans `validate_invoice`) ; `crates/kesh-db/src/repositories/customer_accounts.rs`
  (`CHRONOLOGY_INVOICE_SQL` promue ou déplacée) ; tests : dépôt `contacts.rs` (module `tests`) ou `crates/kesh-db/tests/`.
- `crates/kesh-api/src/errors.rs` (bras 409) ; `crates/kesh-api/src/routes/contacts.rs` (`ContactResponse`, réponses,
  route) ; `crates/kesh-api/src/routes/invoices.rs` (`contactMarkedClient`, `validate_invoice_handler`) ;
  `crates/kesh-api/tests/textes_coherents.rs` (clés) ; `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs`
  (neuf) ; **`crates/kesh-api/tests/audit_acteur_garde.rs`** (une ligne de `SITES` pour `contacts.rs` /
  `ensure_client_in_tx`, `User`, `AConvertir`, #431).
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`.
- `frontend/src/lib/features/contacts/contacts.types.ts` ; `frontend/src/routes/(app)/contacts/+page.svelte` ;
  `contacts-page.test.ts` ; `contacts-i18n-realpath.test.ts` si les clés y figurent ;
  `frontend/src/routes/(app)/invoices/[id]/+page.svelte` et `invoice-validate-page.test.ts` ; types et appel
  `validateInvoice` de `frontend/src/lib/features/invoices/` ; E2E `frontend/tests/e2e/`.
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, `facturation.tex` et
  `faq-et-depannage-utilisateur.tex` (les PDF se régénèrent à la release, jamais commités en branche de story).
- `_bmad-output/implementation-artifacts/sprint-status.yaml`.

### Références

- `CLAUDE.md` : § Qualité du code (règle visible au manuel), § Inventorier les sites NON RÉSOLUS, § Les cas rares s'écrivent,
  § Migration breaking policy (sans objet : aucune migration), § Versions de l'API.
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md` (ligne 72-6 du tableau) ;
  `_bmad-output/implementation-artifacts/72-1-fiche-compte-client.md` (D11, Q1).
- Demande #2103 (niveau de confiance du client, v0.28.0).

## Change Log

- 2026-12-14 — Fiche rédigée (Opus 5.5), sans migration, trois modules, 16 AC ; deux questions pour Guy (facture
  annulée par avoir ; classement `c`/`b` du refus d'API). Prochaine étape : validation, première passe complète.
- 2026-12-14 — **Validation P1 Opus : 0/0/6/9** (0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW ; rapport
  `kesh-gate-logs/s726/validation-P1.md`). Prémisses relues au code avant correction, toutes confirmées (dont `LIMITE_MAX`
  = 100 et le classement de `pieges.rs`, faux dans la fiche). Remédiation (Opus 5.5), même jour : M-1 fermé par la
  variante A (ci-dessous) ; M-2 règle 4 du manuel récrite (`invoices.rs:1635-1648`, `:1686-1690`) ; M-3 et M-4 tranchés
  par Guy (point 3) ; M-5 motif « casserait son compte » retiré (D1) ; M-6 M7 déclarée équivalente, M4 scindée en M4 et
  M4b (test en SQL brut), M10 et M14 déclarées tuées par lecture avec leur raison ; L-1 à L-9 corrigés (100 lignes ;
  `pieges.rs` n'est pas la démonstration et la base de démonstration n'a ni contact ni facture ; grep 0.2 aux deux formes
  et aux `PUT` sans `isClient` ; société lue sur `before.company_id` ; D1 réemploie `CHRONOLOGY_INVOICE_SQL` ;
  `carnet-d-adresses.tex` décrit d'abord les deux cases ; fichier d'epic mis à jour ; pas d'issue propre, `refs #2083` ;
  archivage et texte de la notification de l'AC 13 précisés).
- 2026-12-14 — **Décisions de Guy du 2026-12-14** (elles font foi, voir § Les décisions de Guy du 2026-12-14) : (1) variante A
  — valider une facture pose le rôle « client », même transaction, audit, phrase à l'écran, jamais retiré, pas de correction
  d'office ; (2) une facture annulée par un avoir compte (« n factures émises ») ; (3) release `c` avec ⚠️ en tête des
  notes (précédent v0.20.1), champ omis inchangé, suivi par #2106 (P3, déjà ouverte).
  **La variante A est un contenu neuf décidé en cours de boucle : elle ouvre une boucle de validation neuve** (CLAUDE.md,
  § Review Iteration Rule, décision de Guy du 2026-12-04), déclarée ici à l'ouverture ; **la passe suivante est une passe
  complète, sur Sonnet** (modèle différent de la passe Opus ; jamais ciblée ni Haiku). Elle ajoute D11, AC 17 à 22, les
  mutations M2b, M4b, M15 à M22, l'inventaire V1 à V11 et la règle 10 du manuel ; tout le reste de la fiche (AC 1 à 16)
  est modifié par les décisions 2 et 3.
  **Modules et splitting, recomptés** : cinq (`kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/contacts`, `frontend/invoices`)
  contre trois à la rédaction. La règle de splitting dit « plus de cinq » : le seuil est **atteint, non dépassé** ; aucun
  recyclage (défauts d'origine distincts). **Signal au Project Lead** : la story est au plafond de modules ; si la
  validation suivante recycle ses défauts, ou si un sixième module s'ajoute, elle se découpe (story zéro : garde et refus ;
  story suivante : la pose à la validation).
  Passes de la boucle P : P1 Opus 0/0/6/9.
- 2026-12-14 — **Validation P2 Sonnet : 0/0/3/9** (rapport `kesh-gate-logs/s726/validation-P2.md`). Prémisses relues au code
  avant correction, confirmées (`invoices.rs:2237`, `:2534-2547`, `:2698-2702`, `:1635-1648` ; `facturation.tex:1175-1210` ;
  `notify.ts:22-25`). Remédiation (Opus 5.5) : M-1 AC 18 réécrit (404 à l'étape 6, aucune pose ; branche `Ok(false)`
  défensive testée en direct, M19 tuée par ce test) ; M-2 M15 et la moitié « audit hors transaction » de M16 déclarées
  équivalentes (rollback), motif de D11 corrigé, assertion d'ordre à l'AC 17 (M16b) ; M-3 règle 4, AC 3 et notes de
  version distinguent définitif / se lève, avec période verrouillée, écriture contre-passée et lettrage. L-1 à L-10 en un
  lot : #2106 citée ; tâche 6 bis (`api-external.md`) ; conflit de version et angle mort `innodb_snapshot_isolation`
  écrits ; lecture sans verrou, `UPDATE … AND is_client = FALSE` conditionnel ; contact archivé ; type et durée du toast
  (`notifyInfo`, 4 000 ms) ; `cause` seule trace de l'audit ; requête groupée filtrée par société (M4c) ; bloc des AC 14
  à 16 déplacé avant celui des AC 17 à 22, sans renumérotation ; règle de l'Epic 70 à rappeler dans #223 (commentaire
  ajouté par l'orchestrateur). **Passe suivante : complète, sur Opus** (modèle différent de la passe Sonnet).
  Passes de la boucle P : P1 Opus 0/0/6/9, P2 Sonnet 0/0/3/9.
- 2026-12-14 — **Validation P3 Opus : 0/0/3/9 — recyclage** (M-1 né de P2 M-3, M-2 né de P2 L-4), **signalé au Project
  Lead** ; variantes simples retenues par Guy le 2026-12-14 (renvoi au tableau, verrou rétabli, auteur comme
  `invoice.validated`). Rapport `kesh-gate-logs/s726/validation-P3.md`. Prémisses relues au code avant correction,
  confirmées (`lib.rs:755-756` en `PUT` ; `contacts.rs:625-640` ; `invoices.rs:2689-2698` ; `routes/contacts.rs:132-133` ;
  `audit_acteur_garde.rs:334-337` ; `audit_log.rs`, seule `insert_in_tx` écrit). Remédiation (Opus 5.5) : M-1 la règle 4,
  l'AC 3, la règle 6, la FAQ et les notes de version renvoient au tableau de « Dévalider une facture », il ne reste qu'une
  phrase (avoir, e-mail, rappels : définitif) et plus aucun « jamais » ni « pour toujours » sur un cas levable (grep fait
  sur la fiche) ; M-2 `SELECT … FOR UPDATE` du contact après l'étape 8, rôle posé s'il manque, audit à partir de la ligne
  verrouillée, D11 (« Quoi », « Ordre des verrous ») et D9 réécrits (E2 et E5 fermés, E3 seul angle mort), mutation M24
  avec son test à deux connexions (AC 17), ordre des verrous sans cycle avec `contacts::update` (`update` ne verrouille
  aucune facture) ; M-3 AC 20 et D11 « Audit » : l'auteur est l'utilisateur (`NewAuditLogEntry::user`), ligne `SITES` de
  `audit_acteur_garde.rs` en tâche 1.4 et aux fichiers touchés, #431 citée. LOW en un lot : L-1 (`PUT`), L-2 (lignes
  recitées ; l'entrée P2 ci-dessus garde ses anciennes lignes, fausses à sa date), L-3 (raison de M16c), L-4 (M10 : un
  seul appel, hors boucle), L-5 (M23), L-6 (tâche 6 bis : `version + 1`), L-7 (AC 22, M22 : réponse de la validation),
  L-8 (l'écriture contre-passée est retirée avec la copie du tableau), L-9 (D9 couvre E2). **Découpage 72-6a / 72-6b
  proposé, en attente de la décision de Guy** (72-6a : garde et refus, D1 à D10 ; 72-6b : la pose à la validation, D11).
  Passes de la boucle P : P1 Opus 0/0/6/9, P2 Sonnet 0/0/3/9, P3 Opus 0/0/3/9.
- 2026-12-14 — **Fiche scindée en 72-6a et 72-6b** (décision de Guy, après le recyclage de la P3). Statut `archived-split`
  (fiche gardée pour l'historique, plus développée). 72-6a : D1 à D10, le refus de décocher ; 72-6b : D11, la pose du rôle
  à la validation, dépend de la 72-6a. Chacune ouvre une boucle de validation neuve, première passe complète. Aucun AC ni
  aucune mutation ne s'est perdu : table de correspondance de la 72-6a.

## Correspondance (découpage du 2026-12-14)

La table complète (AC 1 à 22, D1 à D11, M1 à M24 avec M2b, M4b, M4c, M16b, M16c, règles du manuel, sites des inventaires)
est à la fin de `72-6a-client-reste-client-refus.md` ; la part de la 72-6b est à la fin de
`72-6b-validation-pose-role-client.md`. En bref : AC 1 à 16 et D1 à D10 vont à la 72-6a (avec la part « refus » des AC 14
à 16) ; AC 17 à 22, D11, M15 à M24 et V1 à V11 vont à la 72-6b (avec la part « pose » des AC 14 à 16).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
