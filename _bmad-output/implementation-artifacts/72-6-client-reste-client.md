# Story 72-6-client-reste-client : un client reste client

Status: drafted

<!-- Fiche rédigée le 2026-12-14 (Opus 5.5), refs #2083 (la CR de l'Epic 72 ; la 72-6 n'a pas d'issue propre : recherche
`gh issue list --state all --search` sur « 72-6 client », « client reste client » et « case client décocher », 2026-12-14,
sans résultat). Décision de Guy du 2026-12-13 (Q1 de la fiche 72-1). Sans migration. Release visée : v0.27.1 (c). -->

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

## Ce qui se lit au code (prémisses)

| Quoi | Où |
|---|---|
| Le rôle « client » est une **colonne booléenne** `contacts.is_client` (créée par `20260414000001_contacts.sql`, aucune migration depuis ne la touche) ; indépendante de `is_supplier` (un contact peut être les deux, ou aucun) | `crates/kesh-db/src/entities/contact.rs:181` (`Contact`), `:225` (`NewContact`), `:266` (`ContactUpdate`) |
| Champ d'API : `isClient`, **`#[serde(default)] bool`** sur la création **et sur la modification** : un `PUT` qui omet `isClient` le prend pour `false` (le `PUT` est un remplacement complet) | `crates/kesh-api/src/routes/contacts.rs:64` (filtre de liste), `:90` (`CreateContactRequest`), `:133` (`UpdateContactRequest`), `:180` (`ContactResponse`) |
| Case du formulaire : `formIsClient`, case à cocher libellée `contact-form-is-client` ; envoyée dans la charge utile du `submitForm` | `frontend/src/routes/(app)/contacts/+page.svelte:447` (`openEdit`), `:567` (charge utile), `:1034-1038` (case) |
| **Seul chemin de modification** du rôle : `PUT /api/v1/contacts/{id}` → `update_contact` → `contacts::update`, dont l'`UPDATE contacts SET … is_client = ? …` est la **seule** instruction qui change `is_client` d'une ligne existante | `routes/contacts.rs:756-822` ; `crates/kesh-db/src/repositories/contacts.rs:524` (`update`), `:578` (l'`UPDATE`), `:590` (`.bind(changes.is_client)`) |
| Verrou de version : `update` lit le contact (`FIND_BY_ID_SQL`), refuse un archivé (`IllegalStateTransition`), puis `c.version != version` → `OptimisticLockConflict` (409), **avant** le court-circuit « rien n'a changé » (`is_no_op_change`, `:496`) ; `is_client` est comparé à `:501` | `repositories/contacts.rs:535-563` |
| Audit : `contact.updated` avec `{before, after}` ; `isClient` est dans l'instantané | `repositories/contacts.rs:54`, `:603-615` |
| Statuts d'une facture client : `draft`, `validated`, `cancelled` (CHECK `chk_invoices_status`) ; **« payée » n'est pas un statut** : `paid_at` posé sur une facture qui reste `validated` | `crates/kesh-db/migrations/20260416000001_invoices.sql:33-34` ; `entities/invoice.rs:44-53` (`paid_at`) |
| `cancelled` ne s'atteint que par l'**émission d'un avoir** (`UPDATE invoices SET status = 'cancelled' … AND status = 'validated'`), refusée si la facture a un règlement | `repositories/credit_notes.rs:846-852` |
| Un avoir est toujours rattaché à **une facture déjà validée** (`credit_notes.invoice_id`) : il n'ajoute aucun contact que ses factures n'ont déjà | `entities/credit_note.rs` ; `credit_notes.rs:429-448` |
| La **dévalidation** (`validated → draft`) existe : le décompte peut retomber à zéro | `repositories/invoices.rs:1665` (`unvalidate`) |
| La chronologie du compte client (72-1) tient pour « facture du compte » : `validated`, ou `cancelled` avec un avoir émis | `repositories/customer_accounts.rs:212` (`CHRONOLOGY_INVOICE_SQL`) |
| La création d'une facture ne contrôle pas `is_client` du contact ; la validation non plus | `repositories/invoices.rs:860` (`INSERT`), `:2225` (`validate_invoice`) ; aucune lecture de `is_client` dans `routes/invoices.rs` |
| Refus d'état déjà rendus en `409` avec un code constant et un message des quatre locales | `crates/kesh-api/src/errors.rs:7011` (`ILLEGAL_STATE_TRANSITION`), `:6992-7010` (`PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT` avec `details`) ; `crates/kesh-api/tests/textes_coherents.rs:913` (garde des clés) |
| Précédent du repli i18n d'un indice sous un champ grisé | `contact-form-payment-terms-disabled-hint` (`fr-CH/messages.ftl:602`) ; `+page.svelte:1197-1203` |

### L'inventaire clos des sites qui écrivent `is_client`

*CLAUDE.md § Inventorier les sites NON RÉSOLUS : l'ensemble clos, chaque site résolu ou assumé.* Source : `grep -rn
"is_client"` sur `crates/`, `scripts/`, `frontend/src`, `docs/`, puis `INSERT INTO contacts|UPDATE contacts` (2026-12-14,
tête `e104db8b5`). Le code de production n'a **deux** écritures SQL de la colonne.

| # | Site | Écrit | Traitement |
|---|---|---|---|
| 1 | `contacts::update` (`repositories/contacts.rs:578`), seul appelant de production : `routes/contacts.rs:810` (`PUT /contacts/{id}`) — **et c'est aussi l'API externe** (une clé `read-write` atteint la même route, `docs/api-external.md` § 6) | décoche (et coche) | **Résolu : le refus se pose ici**, dans la transaction du dépôt (AC 1 à 5), donc pour tout appelant présent ou futur. |
| 2 | `contacts::create` (`repositories/contacts.rs:266`) ; appelants : `routes/contacts.rs:744` (`POST /contacts`), `kesh-seed/src/pieges.rs:560-561` (démonstration) | pose à la création | **Hors règle** : un contact neuf n'a aucune facture ; il peut naître non client (fournisseur seul). Aucun code. |
| 3 | Restauration d'une sauvegarde (`backup.rs`, table `contacts` à `:126`) et import `.keshbackup` (`admin_backup/import.rs`) | recopie la table entière | **Angle mort assumé** : restaurer rend l'état de la source, factures **et** contacts ensemble ; aucune correction d'office (décision de Guy). Une source déjà incohérente (contact décoché avant la 72-6, avec des factures) reste telle quelle. Écrit au manuel (AC 14). |
| 4 | Import d'installation et export CSV (`exports/csv_tables.rs:482-514`) | lecture seule / recopie | Idem 3 ; l'export ne fait que lire. |
| 5 | Migrations et `backfill.rs` | `backfill.rs:246-253` ne touche que `client_number` ; aucune migration n'écrit `is_client` | Rien. **La 72-6 n'ajoute ni migration ni rattrapage** (« aucune correction d'office »). |
| 6 | MCP (`mcp/outils/contacts.rs`) | **lecture seule** (`kesh_contacts`, portée `ContactsRead` ; aucune portée d'écriture sur les contacts, `grep ContactsWrite` vide) | Rien : la garde de `contacts::update` (site 1) couvre d'ailleurs tout futur outil d'écriture. |
| 7 | Imports bancaires et fournisseurs (Stripe, PayPal, Wise, `imported_supplier_invoices`, `bank_imports`) | aucun n'appelle `contacts::create`/`update` (`grep` : seuls `routes/contacts.rs`, `pieges.rs` et des tests) ; l'écran fournisseur crée par `POST /contacts` avec `isClient: false` (`SupplierCreatePanel.svelte:133`) | Rien. |
| 8 | Fusion de contacts | **n'existe pas** (les occurrences de « fusion/merge » du dépôt portent sur des relevés, l'audit et des utilisateurs, non sur des contacts) | Rien. Si une fusion naît un jour, elle appelle `contacts::update` ou doit reprendre la règle : à écrire alors. |
| 9 | `UPDATE contacts SET active = FALSE …` (`archive`, `:687`) | `active`, jamais `is_client` | Rien. |
| 10 | Tests, fixtures, `test_fixtures.rs:597`, `pre_upgrade_backup/tests.rs:260`, `scripts/seed-dev-db.sql` | insèrent des contacts de test | Hors production ; ceux qui `update` un contact à factures avec `isClient: false` sont à inventorier à l'étape 0 du développement (tâche 1). |

**Conclusion** : un seul site de production modifie le rôle d'un contact existant (n° 1). La garde se pose dans le
**dépôt** (`contacts::update`), non dans la route, pour qu'aucun chemin futur ne la contourne ; la route ne fait que
traduire l'erreur.

## Décisions de la fiche

- **D1 — Quelles factures comptent : `validated` et `cancelled`.** Le critère de Guy est « factures **validées** ; les
  brouillons ne comptent pas ». On le lit ainsi : une facture **validée** compte, **payée ou non** (`paid_at` ne change
  pas le statut) ; une facture **annulée par un avoir** compte aussi (elle a été validée, elle a une écriture, un avoir
  émis, et la chronologie du compte client la montre : `CHRONOLOGY_INVOICE_SQL`). Un brouillon ne compte pas. **Un avoir
  ne compte pas à part** : il est toujours attaché à une facture que D1 compte déjà. Le décompte est
  `SELECT COUNT(*) FROM invoices WHERE company_id = ? AND contact_id = ? AND status IN ('validated', 'cancelled')`.
  *Motif : un client qui a payé, ou dont on a annulé une facture par avoir, reste un client de l'histoire de la
  société ; le décocher casserait son compte et son avoir. Question Q1 à Guy : la facture annulée par avoir.*
- **D2 — Le refus ne porte que sur la décoche.** Le refus s'applique quand `before.is_client && !changes.is_client` et
  que le décompte de D1 est > 0. Un contact **déjà non client** (avant la 72-6, avec des factures) se modifie comme
  avant : changer son téléphone n'est pas refusé, et on peut **cocher** sa case. *Motif : « aucune correction
  d'office » ; ne pas rendre ces fiches intouchables.*
- **D3 — Le refus se pose dans `contacts::update`, dans la transaction**, après le verrou de version
  (`OptimisticLockConflict` d'abord : inutile de dire pourquoi si l'état lu n'est plus celui du client, comme
  `unvalidate`, `invoices.rs:1690`) et **avant** l'`UPDATE`. Le court-circuit « rien n'a changé » (`is_no_op_change`)
  passe avant : un `PUT` qui laisse `is_client` à `true` n'appelle jamais le décompte.
- **D4 — `409 Conflict`, code `CONTACT_CLIENT_HAS_INVOICES`, `details: { "invoiceCount": n }`.** Un refus d'**état**
  se rend en 409 dans tout le dépôt (`ILLEGAL_STATE_TRANSITION`, `PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`,
  `CLIENT_NUMBER_ALREADY_EXISTS`) ; `422` n'est pas la convention de ce refus (les validations de champ sont des
  `400 VALIDATION_ERROR`, et celle-ci ne porte pas sur la forme de la charge utile). Variante de `DbError` neuve
  `ContactClientHasInvoices { count: i64 }`, mappée dans `errors.rs` comme `ProjectReassignmentGroupedSettlement`
  (corps construit à la main, message du catalogue `error-contact-client-has-invoices`, `details`).
- **D5 — Le décompte voyage avec le contact.** `ContactResponse` reçoit `clientInvoiceCount: Option<i64>` (absent, donc
  omis, là où `ContactResponse::from` est appelé sans lecture : `imported_supplier_invoices.rs:440`). La **liste** le
  calcule **par une seule requête groupée** sur les identifiants de la page (`GROUP BY contact_id`, au plus 200 lignes,
  borne de `LIMITE_MAX`), la **fiche**, la **création** et la **modification** par une requête simple. Un ajout de
  champ à la réponse est une release `c` (§ *Versions de l'API*). **Aucune colonne ne s'ajoute à `contacts`** : ni
  `Contact`, ni `COLUMNS`, ni la projection exhaustive du MCP (`mcp/outils/contacts.rs:151-178`) ne bougent.
- **D6 — L'écran : case grisée, phrase sous la case, pas de bulle.** Quand le contact édité est client et que
  `clientInvoiceCount > 0`, la case est `disabled` (cochée) et une phrase s'affiche **sous elle**, rattachée par
  `aria-describedby` : « Ce contact a { n } factures validées : il reste client. » (une facture au singulier). Une
  bulle d'aide ne se lit ni au clavier ni au doigt ; le précédent du dépôt est la phrase sous le champ grisé
  (`contact-form-payment-terms-disabled-hint`). La case reste **cochée dans la charge utile** : un champ `disabled`
  ne sort pas de la requête, mais `formIsClient` est lu par `submitForm`, non le DOM.
- **D7 — Le serveur reste maître.** L'écran peut être périmé (une facture validée entre-temps) : le `409` est alors
  traduit par l'écran, qui **recoche** la case, affiche le message avec le nombre du serveur (`details.invoiceCount`) et
  recharge la liste ; il ne retombe pas dans le `else` générique de `submitForm` (`+page.svelte:631`).
- **D8 — Le `PUT` qui omet `isClient`.** Le défaut serde `false` est conservé (changer le contrat serait une rupture
  autrement plus grave) : un client d'API qui modifie un contact **à factures** sans renvoyer `isClient: true` recevra le
  refus. C'est le comportement voulu (« Kesh refuse de la décocher »), et il s'écrit au guide de l'API (AC 15).
  Question Q2 à Guy : la classer `c` (code d'erreur neuf) ou `b` (⚠️).
- **D9 — Concurrence : angle mort assumé.** Le décompte lit sans verrouiller les factures ; une facture validée **à
  l'instant** où un autre utilisateur décoche la case peut passer. Cela ne fausse ni les comptes ni les données (le
  contact peut être recoché) : *les cas rares s'écrivent, ils ne se codent pas* (CLAUDE.md, décision de Guy du
  2026-12-04). Une phrase au manuel (AC 14) ; aucun verrou ajouté.
- **D10 — Ce que la 72-6 ne prépare pas, et ne gêne pas (#2103).** La demande #2103 (niveau de confiance du client :
  normal, paiement d'avance, bloqué ; migration, v0.28.0) dépend de la 72-6 et de la 72-7. La 72-6 n'ajoute **ni
  colonne, ni champ d'entité, ni état** : `Contact`, `ContactUpdate`, `is_no_op_change`, `COLUMNS` et `FIND_BY_ID_SQL`
  restent tels quels, de sorte que la #2103 y ajoute sa colonne sans conflit. Le décompte est un champ de **réponse**
  (D5), pas de l'entité. Un client « bloqué » reste un client : la garde ne regarde jamais le niveau.

## Critères d'acceptation

*Littéraux exacts ; chaque AC est un test (tâche 5), vu rouge avant le correctif (§ Mutations).*

**Dépôt (`kesh-db`, `contacts::update`)**

1. **Refus.** Un contact `is_client = true` ayant **une** facture `validated` : `update` avec `is_client = false` rend
   `Err(DbError::ContactClientHasInvoices { count: 1 })` ; **rien n'est écrit** : `is_client` reste `true`, `version`
   inchangée, **aucune ligne** `contact.updated` ajoutée à `audit_log`.
2. **Ce qui compte (D1).** Même refus avec `count: 3` pour trois factures (une `validated` non payée, une `validated`
   avec `paid_at` posé, une `cancelled` portant un avoir `issued`) ; **ne comptent pas** : un brouillon, la facture
   d'un autre contact, la facture d'une autre société (même `contact_id` impossible, `company_id` filtré). Un contact
   qui n'a que des brouillons se décoche (`Ok`, `is_client = false`, `version + 1`).
3. **Dévalidation.** Après `unvalidate` de sa seule facture validée, le même contact se décoche.
4. **La décoche seule (D2).** Un contact `is_client = false` ayant des factures validées : `update` avec
   `is_client = false` et un autre champ changé (téléphone) réussit ; `update` avec `is_client = true` réussit. Un contact
   `is_client = true` à factures dont on change le téléphone en gardant `is_client = true` réussit, sans décompte
   lu (`is_no_op_change` et la garde ne s'enchaînent pas).
5. **Ordre des refus (D3).** Version périmée **et** décoche interdite : `OptimisticLockConflict`, pas le refus de la
   72-6 ; contact archivé : `IllegalStateTransition`, comme avant.

**Route (`kesh-api`)**

6. **Le refus rendu.** `PUT /api/v1/contacts/{id}` qui décoche un client à une facture validée rend **`409`**, corps
   `{"error":{"code":"CONTACT_CLIENT_HAS_INVOICES","message":"…","details":{"invoiceCount":1}}}` ; le message vient du
   catalogue (`error-contact-client-has-invoices`, quatre locales, repli compris : garde de `textes_coherents.rs`).
   Le contact lu ensuite par `GET` est inchangé (`isClient: true`, même `version`).
7. **Le `PUT` qui omet `isClient` (D8).** Le même contact, `PUT` sans `isClient` : `409 CONTACT_CLIENT_HAS_INVOICES`.
   Un contact client **sans** facture validée, `PUT` sans `isClient` : `200`, `isClient: false` (comportement d'avant).
8. **Le décompte dans les réponses (D5).** `GET /contacts` (liste de deux contacts : l'un à 2 factures validées, l'autre
   à un brouillon seul) rend `clientInvoiceCount: 2` et `0` ; `GET /contacts/{id}`, `POST` et `PUT` le rendent aussi ;
   la liste fait **une seule** requête de décompte (test sur le nombre de requêtes ou revue de code citée). Une
   réponse de `imported_supplier_invoices` (candidats) n'a pas le champ.
9. **API externe.** Une clé `read-write` obtient le même `409` ; le même corps (la route est la même). Une clé `read`
   garde son `403` d'avant (le refus de la 72-6 n'est atteint qu'après les droits).
10. **Audit.** Le refus n'écrit **rien** à l'audit (pas de `contact.updated`) ; un `PUT` accepté qui décoche un contact
    sans facture écrit comme avant `contact.updated` avec `before.isClient = true`, `after.isClient = false`.

**Écran (`frontend/contacts`)**

11. **Case grisée.** Édition d'un contact client dont `clientInvoiceCount = 3` : la case `Client` est `disabled` et
    cochée ; la phrase « Ce contact a 3 factures validées : il reste client. » est sous elle ; `aria-describedby` de la
    case désigne cette phrase. Pour `clientInvoiceCount = 1` : « Ce contact a 1 facture validée : il reste client. »
    (singulier). Pour `clientInvoiceCount = 0`, pour un contact non client (même à factures) et pour la **création** :
    case active, aucune phrase.
12. **Charge utile.** L'enregistrement d'un contact à case grisée envoie `isClient: true`.
13. **Écran périmé (D7).** La liste dit `clientInvoiceCount: 0` mais le serveur répond `409 CONTACT_CLIENT_HAS_INVOICES`
    avec `details.invoiceCount: 2` : le formulaire reste ouvert, la case est recochée et désactivée, le message « Ce
    contact a 2 factures validées : il reste client. » s'affiche (et une notification d'erreur), le reste de la saisie
    est conservé, la liste est rechargée. Le `409 OPTIMISTIC_LOCK_CONFLICT` garde son dialogue.

**Manuel et documentation**

14. **Le manuel écrit chaque règle (tâche « manuel »).** Les neuf règles de la section *Manuel* ci-dessous figurent
    au chapitre `carnet-d-adresses.tex` et, pour la question qu'un utilisateur se pose, à la FAQ.
15. **Le guide de l'API.** `docs/api-external.md` documente le code `CONTACT_CLIENT_HAS_INVOICES` (409), le champ
    `clientInvoiceCount` et le piège du `PUT` sans `isClient` (D8).
16. **Aucune migration, aucune correction d'office.** `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé ;
    `git diff` ne porte aucune écriture de `is_client` hors de `update` ; un contact décoché avant la 72-6, avec des
    factures, reste non client après la montée de version (garde : test du dépôt sur ce contact, AC 4).

## Tâches

- [ ] **Tâche 0 — Étape 0 du développement** (AC: 16)
  - [ ] 0.1 Reprendre `main` si la tête de l'Epic 72 a bougé ; relire les lignes citées (le dépôt a pu changer).
  - [ ] 0.2 Inventorier les tests existants qui décochent un client à factures : `grep -rn "isClient: false\|is_client: false"
    crates/*/tests frontend/tests` rapporté aux contacts qui ont des factures validées ; les corriger (ils attendent un
    `200`) ou les convertir en tests du refus.
- [ ] **Tâche 1 — Dépôt** (AC: 1-5)
  - [ ] 1.1 `DbError::ContactClientHasInvoices { count: i64 }` (`kesh-db/src/errors.rs`, avec le code `CONTACT_CLIENT_HAS_INVOICES` à la table des codes, `:3180-3240`).
  - [ ] 1.2 `invoices::count_issued_by_contact` (`COUNT(*)`, D1) et `count_issued_by_contacts` (groupée, D5), exécutables sur une
    transaction ; rangées dans `repositories/invoices.rs` à côté de leurs voisines (pas de dépôt neuf).
  - [ ] 1.3 La garde dans `contacts::update`, entre le court-circuit no-op et l'`UPDATE` (`repositories/contacts.rs:~575`) :
    `if before.is_client && !changes.is_client { count > 0 → rollback, Err }`. Doc-comment de la fonction mis à jour.
- [ ] **Tâche 2 — Route** (AC: 6-10)
  - [ ] 2.1 `errors.rs` : le bras de `DbError::ContactClientHasInvoices` (409, `details.invoiceCount`, clé `error-contact-client-has-invoices`) ;
    ligne de `textes_coherents.rs` (`("error-contact-client-has-invoices", 1, &[])`).
  - [ ] 2.2 `ContactResponse.client_invoice_count: Option<i64>` (`skip_serializing_if`), renseigné par `contact_response_with_label` ou ses appelants
    (liste groupée, fiche, création, modification) ; `contact_response_with_label` (`routes/contacts.rs:539`) reçoit le décompte.
  - [ ] 2.3 Ne pas toucher `Contact`, `COLUMNS`, `services/carnet.rs`, `mcp/outils/contacts.rs` (D10). Si la liste passe par
    `carnet::lister`, le décompte se lit dans la route, après la page.
- [ ] **Tâche 3 — Catalogues i18n** (AC: 6, 11, 13) : quatre locales, un seul bloc par epic.
  - [ ] 3.1 `error-contact-client-has-invoices` (message serveur, sans compteur).
  - [ ] 3.2 `contact-form-is-client-locked-hint` et `contact-form-is-client-locked-hint-one` (avec `{ $count }`), repli `i18nMsg` dans `+page.svelte`.
  - [ ] 3.3 Vérifier `lint-i18n-ownership` et `i18n-keys.test.ts` (`sitesTotal` se recompte depuis la source).
- [ ] **Tâche 4 — Écran** (AC: 11-13)
  - [ ] 4.1 `contacts.types.ts` : `clientInvoiceCount?: number`.
  - [ ] 4.2 `+page.svelte` : `disabled` de la case, phrase, `aria-describedby`, bras `CONTACT_CLIENT_HAS_INVOICES` de `submitForm` (D7).
  - [ ] 4.3 **Recette visuelle** (CLAUDE.md) : captures, sur une base de démonstration, de **chaque état touché** (case active sans facture ;
    case grisée avec phrase au pluriel ; au singulier ; contact non client à factures, case active ; refus d'un écran périmé),
    thème clair seulement, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue de code.
- [ ] **Tâche 5 — Tests** (AC: 1-13), tous **vus rouges** avant le correctif (§ Mutations)
  - [ ] 5.1 `kesh-db` : tests `#[sqlx::test]` du dépôt (AC 1-5), dont le contact décoché d'avant (AC 4, 16).
  - [ ] 5.2 `kesh-api` : `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs` (AC 6-10) ; test unitaire du bras d'`errors.rs`.
  - [ ] 5.3 `frontend` : `contacts-page.test.ts` (AC 11-13) ; **E2E Playwright** : un parcours « décocher un client à factures » (dernière
    commit de code, suite complète en local, `docs/testing.md`).
- [ ] **Tâche 6 — Manuel** (AC: 14, 15) — voir § *Manuel*.
- [ ] **Tâche 7 — Notes de version** (AC: 15) : § *Notes de version* ci-dessous, pour le CHANGELOG assemblé à l'intégration.
- [ ] **Tâche 8 — Propagation** : grep de la **valeur** `is_client|isClient` sur le dépôt après le patch (code, fiches, i18n des quatre
  locales, fallbacks Svelte, manuels, `docs/api-external.md`, MCP) ; aucun site écrivant le rôle hors de ceux de l'inventaire.

## Mutations à jouer

*Chacune doit faire rougir au moins un test nommé ; sinon le test est faux (CLAUDE.md : tests vus rouges). Après chaque
`cp`/`mv` d'une mutation restaurée, `touch` du fichier (cargo garde le binaire muté).*

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | Retirer la garde de `contacts::update` (ou la poser dans la route seulement) | AC 1, 2, 6 |
| M2 | `status IN ('validated')` seul, sans `'cancelled'` | AC 2 (facture annulée par avoir) |
| M3 | `status IN ('draft','validated','cancelled')` ou aucun filtre de statut | AC 2 (le brouillon ne compte pas) |
| M4 | Retirer le filtre `company_id` ou `contact_id` du décompte | AC 2 (autre contact, autre société) |
| M5 | Garde sans `before.is_client` (refuser tout `is_client = false`) | AC 4 (contact non client à factures) |
| M6 | Garde avant le test de version (ordre des refus inversé) | AC 5 |
| M7 | Garde placée **avant** `is_no_op_change` (le décompte lu même sans changement) | AC 4 (couverture du chemin sans décompte) |
| M8 | Rendre `422` au lieu de `409`, ou changer le code | AC 6 |
| M9 | Omettre `details.invoiceCount` | AC 6, 13 |
| M10 | `clientInvoiceCount` calculé par contact dans la liste (N requêtes) | AC 8 (une requête) |
| M11 | Écran : retirer `disabled`, ou la phrase, ou `aria-describedby` | AC 11 |
| M12 | Écran : lire la case dans le DOM au lieu de `formIsClient` (case grisée envoie `false`) | AC 12 |
| M13 | Écran : traiter le `409` dans le `else` générique | AC 13 |
| M14 | Écrire `is_client` en base à la montée (correction d'office) | AC 16 |

## Manuel (règles visibles, à écrire)

*Décision de Guy du 2026-12-01 : toute règle visible s'écrit au manuel. Chapitre `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
(sous-section Contacts, après la liste des champs, `:8-24`) et FAQ `faq-et-depannage-utilisateur.tex`. Les passes de
validation et de revue vérifient que **chacune** figure, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
Le chapitre `carnet-d-adresses` n'est pas encore réécrit en langage clair (story 77-8) : la 72-6 y ajoute ses règles,
et la 77-8 les reprend si elle arrive la seconde.*

1. **Un client à factures reste client.** Tant qu'un contact a des factures validées (payées ou non) ou annulées par un
   avoir, la case « Client » est grisée et cochée, et Kesh refuse de la décocher.
2. **Ce qui compte** : factures validées, payées ou non ; factures annulées par un avoir. **Ce qui ne compte pas** : les
   brouillons ; les avoirs à part (ils suivent leur facture).
3. **Le refus** : code d'erreur et message exact (« Ce contact a des factures validées : il reste client. ») ; le
   nombre de factures figure sous la case.
4. **Comment redevenir décochable** : dévalider les factures concernées (ou supprimer les brouillons n'y change rien) ;
   les factures validées ne se suppriment pas.
5. **Un fournisseur n'est pas concerné** : la case « Fournisseur » se décoche librement ; un contact peut être client
   **et** fournisseur.
6. **Rien n'est corrigé d'office** : un contact décoché avant cette règle, qui a des factures, reste tel quel ; on peut
   le recocher, jamais le décocher de nouveau une fois recoché et facturé.
7. **Qui peut** : les rôles qui modifient un contact (Comptable et plus) ; une clé d'API `read-write` est soumise à la
   même règle.
8. **Une application qui modifie un contact par l'API** doit renvoyer `isClient: true` : une modification qui omet le
   champ est lue comme `false`, donc refusée si le contact a des factures (guide de l'API).
9. **Cas rare** : si une facture est validée à l'instant même où un autre utilisateur décoche la case, la décoche peut
   passer ; recochez la case (D9).

FAQ : « Pourquoi ne puis-je pas décocher la case Client d'un contact ? » → règles 1, 2 et 4.

## Hors périmètre (angles morts assumés)

- **Fusion de contacts** : n'existe pas (inventaire n° 8).
- **Restauration d'une sauvegarde** qui porte déjà un contact incohérent : rend la source (inventaire n° 3).
- **Le niveau de confiance** (#2103), **le blocage manuel d'un client** (Epic 105), **le compte client** (72-1, 72-2) : autres stories.
- **Exiger `is_client` pour créer ou valider une facture** : hors décision de Guy ; non traité.
- **Concurrence** : D9.
- **Les traductions DE, IT et EN du manuel** : viendront plus tard (CLAUDE.md § 4-ter).

## Questions pour Guy

*Deux questions ; mes recommandations s'appliquent par défaut si vous ne répondez pas. Aucune ne bloque la fiche.*

1. **Une facture annulée par un avoir compte-t-elle ?** Votre décision dit « factures validées ». Une facture annulée par
   avoir a bien été validée (elle a son écriture et son avoir) et la chronologie du compte client la montre : je
   recommande de la **compter**, pour que le client d'une facture annulée reste client. Variante plus littérale : ne
   compter que les factures encore au statut « validée » ; un client dont l'unique facture a été annulée par avoir pourrait
   alors se décocher, ce qui rend son avoir orphelin d'un rôle. Je recommande la première lecture (D1).
2. **Comment annoncer le refus aux utilisateurs de l'API ?** Un client d'API qui modifie un contact à factures sans
   renvoyer `isClient: true` (le défaut serde le lit `false`) recevra désormais un `409`, là où il décochait la case.
   Je recommande de le traiter comme un **code d'erreur neuf** (ajout, release `c`, v0.27.1), annoncé dans les notes de
   version et au guide de l'API, **sans ⚠️** : c'est exactement ce que votre décision veut. Si vous y voyez une rupture,
   la release devient `b` (migration absente, mais ⚠️ en tête des notes).

## Recoupements

- **Story 72-1** (fusionnée) : la route du compte lit le contact quel que soit `is_client` (D11 de la 72-1) ; la 72-6 n'y
  touche pas. `customer_accounts.rs:212` fournit la définition de « facture du compte » que D1 reprend.
- **Story 72-2** (écran du compte, backlog) : elle peut lire `clientInvoiceCount` ; fichiers voisins
  (`routes/(app)/contacts/`) : la 72-2 touche `contacts` pour des liens, la 72-6 pour la case. Le second arrivé résout
  en gardant les deux côtés.
- **#2103** (niveau de confiance, v0.28.0, migration) : voir D10 ; elle ajoutera sa colonne à `Contact`/`ContactUpdate`
  après la 72-6 ; `is_no_op_change` et `COLUMNS` n'ont rien à reprendre de la 72-6.
- **Story 72-7** (solder le compte) : un client soldé en perte reste client ; la garde l'y aide.
- **Epic 77** (manuels en langage clair, story 77-8 « carnet d'adresses ») : le chapitre est partagé ; la story qui
  arrive la seconde reprend les règles de la § Manuel.
- **Epics de Beat** : aucun fichier commun (`routes/contacts.rs` : à confirmer par le message de synchronisation).
- **Module `kesh-db`** : la story touche un repository ; **gate complet obligatoire** en cours de boucle
  (CLAUDE.md, exception `kesh-db`).

## Notes de version (pour le CHANGELOG)

- **Un contact qui a des factures client reste un client.** La case « Client » du carnet d'adresses est grisée, et Kesh
  refuse de la décocher, tant que le contact a des factures validées (payées ou non) ou annulées par un avoir ; les
  brouillons ne comptent pas. Les contacts décochés avant cette version ne sont pas modifiés.
- **API** : la modification d'un tel contact (`PUT /api/v1/contacts/{id}`) rend `409 CONTACT_CLIENT_HAS_INVOICES` quand elle
  décoche `isClient` ; un `PUT` qui omet `isClient` est lu comme `false` et refusé de la même façon. Les réponses du carnet
  portent un champ `clientInvoiceCount`. Aucune migration.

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
- **Modules touchés** (trois, sous la règle de splitting de cinq) : `kesh-db`, `kesh-api`, `frontend` (`contacts`), plus
  les catalogues i18n, le guide de l'API et le manuel.

### Fichiers touchés (prévision)

- `crates/kesh-db/src/errors.rs` (variante, code) ; `crates/kesh-db/src/repositories/contacts.rs` (garde, doc-comment) ;
  `crates/kesh-db/src/repositories/invoices.rs` (deux décomptes) ; tests : dépôt `contacts.rs` (module `tests`) ou
  `crates/kesh-db/tests/`.
- `crates/kesh-api/src/errors.rs` (bras 409) ; `crates/kesh-api/src/routes/contacts.rs` (`ContactResponse`, réponses,
  route) ; `crates/kesh-api/tests/textes_coherents.rs` (clé) ; `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs`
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
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md` (ligne 72-6 du tableau) ;
  `_bmad-output/implementation-artifacts/72-1-fiche-compte-client.md` (D11, Q1).
- Demande #2103 (niveau de confiance du client, v0.28.0).

## Change Log

- 2026-12-14 — Fiche rédigée (Opus 5.5), sans migration, trois modules, 16 AC ; deux questions pour Guy (facture
  annulée par avoir ; classement `c`/`b` du refus d'API). Prochaine étape : validation, première passe complète.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
