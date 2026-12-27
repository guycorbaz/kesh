# Story 72-6b-validation-pose-role-client : valider une facture pose le rôle client

Status: done

<!-- Fiche née du découpage de la 72-6 le 2026-12-14 (décision de Guy, après le recyclage de la validation P3). Elle porte
D11 et la variante A de la fiche d'origine `72-6-client-reste-client.md` (gardée pour l'historique : validations P1 à P3,
rapports `kesh-gate-logs/s726/validation-P1.md` à `P3.md`). Sa sœur est la 72-6a (`72-6a-client-reste-client-refus.md`) :
le refus de décocher la case « Client », dont celle-ci DÉPEND. Traçabilité : ni la 72-6a ni la 72-6b n'ont d'issue propre,
à dessein ; leurs commits citent `refs #2083`, qui porte la décision de Guy du 2026-12-13 (Q1 de la fiche 72-1) ; #2083 les
rattache au milestone v0.27.1 (le Project Lead rattache). Recherche `gh issue list --state all --search` sur « 72-6
client », « client reste client » et « case client décocher », 2026-12-14, sans résultat. Sans migration. Release visée :
v0.27.1 (c), avec ⚠️ en tête des notes (décision de Guy du 2026-12-14). -->

## Story

En tant que **Comptable**,
je veux que **valider une facture pour un contact qui n'est pas client lui donne le rôle « Client »**,
afin qu'un contact facturé soit toujours un client dans le carnet d'adresses (le fournisseur à qui l'on émet une facture,
le client décoché qui n'avait que des brouillons), sans que le Comptable ait à y penser, et que le refus de la 72-6a
repose sur un rôle réellement posé.

## Dépendance et découpage

- **Dépend de la 72-6a** (même epic) : celle-ci pose le décompte des factures émises
  (`invoices::count_issued_by_contact`, `count_issued_by_contacts`), la constante partagée `CHRONOLOGY_INVOICE_SQL`
  (`pub(crate)` ou déplacée) et le refus `409 CONTACT_CLIENT_HAS_INVOICES`. La 72-6b part de la **tête de la 72-6a**
  (fusionnée dans la branche de l'epic). Elle l'exerce de bout en bout (AC 4 : validation, puis lecture de
  `clientInvoiceCount`, puis refus de la décoche) et en réemploie les textes (`error-contact-client-has-invoices`, déjà au
  catalogue). Si la 72-6a n'est pas fusionnée, la 72-6b ne démarre pas.
- **Pourquoi deux fiches** (décision de Guy du 2026-12-14) : la fiche d'origine touchait cinq modules (`kesh-db`,
  `kesh-api`, `kesh-i18n`, `frontend/contacts`, `frontend/invoices`), au seuil de la règle de splitting, et sa validation
  a **recyclé** à la passe P3 (le verrouillage de la pose du rôle est né de la remédiation de la P2). La 72-6b est la
  moitié « pose du rôle » : quatre modules.
- **Table de correspondance avec la fiche d'origine** : § *Correspondance avec la fiche d'origine*, en fin de fiche.

## La décision de Guy (2026-12-14) qui porte cette story (elle fait foi)

Prise sur les deux questions ouvertes de la première version de la fiche d'origine et sur la validation P1 (Opus 5.5,
0/0/6/9).

> **Variante A : valider une facture client pose le rôle « client ».** Quand on valide une facture pour un contact qui
> n'a pas le rôle client, Kesh le lui pose, **dans la même transaction que la validation, avec une ligne d'audit, et une
> phrase à l'écran qui le dit.** Le rôle n'est **jamais retiré automatiquement** (la dévalidation ne le retire pas). Les
> contacts existants ne sont pas corrigés d'office : seule la validation d'une **nouvelle** facture pose le rôle. Cela
> ferme le trou de la validation P1 (M-1) : un contact facturé est client.

*La variante A est un contenu neuf décidé en cours de boucle (celle de la fiche d'origine) : elle ouvrait une boucle de
validation neuve ; le découpage en ouvre une autre (Change Log).*

Release `c`, avec ⚠️ en tête des notes de version, sur le précédent de la v0.20.1 (`docs/api-external.md:86`) : le champ
`contactMarkedClient` est un ajout (`c`), mais la pose du rôle et l'incrément de `version` du contact sont des effets que
l'API externe doit connaître.

## Ce qui se lit au code (prémisses)

| Quoi | Où |
|---|---|
| Le rôle « client » est une **colonne booléenne** `contacts.is_client`, indépendante de `is_supplier` | `crates/kesh-db/src/entities/contact.rs:181` (`Contact`), `:225` (`NewContact`), `:266` (`ContactUpdate`) |
| Audit d'un contact : `contact.updated` avec `{before, after}` (`contact_snapshot_json`) ; `isClient` est dans l'instantané | `crates/kesh-db/src/repositories/contacts.rs:54`, `:625-640` (`audit_details`, `insert_in_tx`) |
| Verrou de version d'un contact : `update` compare `c.version != version` → `OptimisticLockConflict` (409) | `repositories/contacts.rs:535-563` |
| La création d'une facture ne contrôle pas `is_client` du contact ; la validation non plus (avant cette story) | `repositories/invoices.rs:860` (`INSERT`), `:2225` (`validate_invoice`) ; aucune lecture de `is_client` dans `routes/invoices.rs` |
| **`validate_invoice` est l'unique chemin `draft → validated`** : une seule instruction `UPDATE invoices SET status = 'validated'` en production, dans une transaction qui verrouille la facture (`FOR UPDATE`, étape 1), construit l'écriture, fait l'`UPDATE` (étape 8) puis l'audit `invoice.validated` (étape 9) et rend `ValidatedInvoice { invoice, lines, journal_entry }` | `repositories/invoices.rs:2225` (fonction), `:2611` (l'`UPDATE`), `:1904` (`ValidatedInvoice`) ; appelant de production unique : `routes/invoices.rs:990-1015` (`validate_invoice_handler`, rejoué sur interblocage) |
| La réponse de facture se construit par `InvoiceResponse::from_parts(…)` et des compléments facultatifs `with_*` (`with_settlement`, `with_unpaid_reminder_fees`, `with_rounding_preview`) | `routes/invoices.rs:379`, `:784-790` |
| La dévalidation (`unvalidate`) n'accepte qu'une facture `validated` (donc jamais une `cancelled`) ; ses motifs de refus sont au tableau de « Dévalider une facture » | `repositories/invoices.rs:1635-1648` (doc-comment), `:1686-1690` (le statut) |
| Le schéma n'a **pas** de clé étrangère composite : `fk_invoices_contact` porte sur `contacts(id)` seul, donc une facture d'une société peut (en SQL brut) viser le contact d'une autre | `migrations/20260416000001_invoices.sql:31-32` |
| L'étape 6 de `validate_invoice` lit le contact de la société de la facture et refuse en 404 s'il n'existe pas | `repositories/invoices.rs:2534-2547` (`SELECT name FROM contacts WHERE id = ? AND company_id = ?`, `ok_or_else(… NotFound)`) |
| La création et la modification d'une facture refusent un contact archivé ; `contacts::archive` ne regarde pas les brouillons | `routes/invoices.rs:695` ; `repositories/contacts.rs:687` |
| L'audit `invoice.validated` s'écrit par `NewAuditLogEntry::user` avec l'utilisateur de la validation, même quand l'appel vient d'une clé d'API ; la conversion vers la clé relève de **#431**, que la garde `audit_acteur_garde.rs` suit en `AConvertir` | `routes/invoices.rs:1010` ; `crates/kesh-api/tests/audit_acteur_garde.rs:334-337` |
| `audit_log` n'a qu'une fonction d'écriture, `insert_in_tx` (aucune écriture par le pool) | `repositories/audit_log.rs` |
| L'écran du journal d'audit donne le même libellé à toute ligne `contact.updated` | `audit_labels.rs:115` |
| Notifications : `notifyInfo` 4 000 ms (durée des succès), erreur 6 000 ms | `frontend/src/lib/shared/utils/notify.ts:22`, `:25` |
| `confirmValidate` : valide, puis relit la facture par `getInvoice(updated.id)` (qui n'a pas le champ de la validation) | `frontend/src/routes/(app)/invoices/[id]/+page.svelte:607-614` |

### L'inventaire clos des sites qui écrivent `is_client` (rappel et site 11)

*CLAUDE.md § Inventorier les sites NON RÉSOLUS.* L'inventaire complet des écritures est à la **72-6a** (sites 1 à 10 :
`contacts::update` résolu par le refus ; création, restauration, import, migrations, MCP, imports bancaires, fusion,
archivage, tests : hors règle ou angle mort assumé). La 72-6b traite le **site 11** :

| # | Site | Écrit | Traitement |
|---|---|---|---|
| 11 | **`contacts::ensure_client_in_tx`** (neuf, `repositories/contacts.rs`), appelée par `invoices::validate_invoice` | coche (jamais ne décoche) | **Résolu : la variante A se pose ici** (D1, AC 1 à 6) : un seul endroit du dépôt pose le rôle à la validation. |

**Conclusion** : avec la 72-6a, deux sites de production modifient le rôle d'un contact existant : n° 1 (la décoche,
refusée si le contact a des factures émises) et n° 11 (la coche, posée à la validation d'une facture). Les deux se posent
dans le **dépôt**, non dans la route, pour qu'aucun chemin futur ne les contourne ; la route ne fait que traduire l'erreur
et rendre l'information.

### L'inventaire clos des sites qui valident une facture client

*Même règle (§ Inventorier les sites NON RÉSOLUS) : la variante A se pose au point où une facture devient validée.*
Source : `grep -rn "validate_invoice\|status = 'validated'"` sur `crates/kesh-db/src` et `crates/kesh-api/src`,
`grep -rniE "recurr|récurr|validate_many|batch.*validat"`, `grep -rn "INSERT INTO invoices"`, lecture de
`mcp/outils/factures.rs` et de `docs/api-external.md` (2026-12-14, tête `29d940ec4`).

| # | Site | Traitement |
|---|---|---|
| V1 | `invoices::validate_invoice` (`repositories/invoices.rs:2225`) : l'**unique** `UPDATE invoices SET status = 'validated'` de production (`:2611`) | **Résolu : la règle s'y pose**, une seule fois (D1). Tout appelant présent ou futur en hérite. |
| V2 | `POST /api/v1/invoices/{id}/validate` (`routes/invoices.rs:990`, `validate_invoice_handler`) | Appelant unique de production de V1 : il rend l'information (`contactMarkedClient`). |
| V3 | **API externe** : une clé `read-write` atteint la route V2 (`docs/api-external.md:758`) | Même route, même règle, même réponse, même audit (AC 4). |
| V4 | **MCP** : `mcp/outils/factures.rs` ne porte aucun outil d'écriture de facture (le mot « validated » n'y est qu'un filtre de statut, `:297`) | Rien. Un futur outil de validation passerait par V1. |
| V5 | **Validation en lot** | **N'existe pas** (`grep` vide ; `payment_batches` traite des lots de paiement fournisseurs). Si elle naît, elle appelle V1. |
| V6 | **Factures récurrentes** (Epic 70, demande #223) | **N'existe pas dans le code** (`grep -rniE "recurr\|récurr"` : seuls deux commentaires, `entities/email_template.rs:21` et `mail/mod.rs:59`). L'Epic 70, s'il valide des factures, appelle V1 : la règle s'y applique d'office ; **elle sera rappelée dans #223** (aucune fiche d'epic n'existe encore). |
| V7 | `kesh-seed/src/pieges.rs:590` appelle `validate_invoice` | Fixtures de test (`feature pieges`) ; la signature de V1 ne change pas ; aucune écriture de plus à prévoir. |
| V8 | Création directe d'une facture déjà `validated` | **Aucune en production** : le seul `INSERT INTO invoices` de production (`invoices.rs:860`) ne pose pas de statut (`draft` par défaut) ; les autres sont des tests (`pre_upgrade_backup/tests.rs:274`, `journal_entries.rs:4997`). |
| V9 | Restauration d'une sauvegarde et import d'installation | Recopient les tables ensemble : **angle mort assumé** (inventaire des écritures de la 72-6a, n° 3). |
| V10 | Émission d'un avoir, règlement, rapprochement, solde | Portent sur une facture **déjà validée** : ne valident rien, ne posent rien. |
| V11 | Dévalidation (`invoices::unvalidate`) | **Ne retire jamais le rôle** (décision de Guy du 2026-12-14) : AC 5. |

## Décisions de la fiche

- **D1 — Variante A : la validation d'une facture client pose le rôle « client »** (décision de Guy du 2026-12-14). Le
  rôle se pose **là où la facture devient validée**, et nulle part ailleurs (inventaire des sites de validation : V1 à
  V11).
  - **Où.** `invoices::validate_invoice` appelle, dans sa transaction, `contacts::ensure_client_in_tx(&mut tx, company_id,
    contact_id, invoice_id, user_id) -> Result<bool, DbError>` (neuve, **`pub`** : les tests directs et le test à deux
    connexions vivent dans `crates/kesh-db/tests/` ; dans `repositories/contacts.rs`, à côté de `update` : tout ce qui
    écrit `is_client` vit dans ce fichier ; `invoice_id` sert au seul audit, qui porte `invoiceId`). Elle prend une **transaction**, jamais le pool : la pose ne peut pas
    survivre à un refus de la validation.
  - **Quand.** Juste après l'`UPDATE invoices … 'validated'` (étape 8) et **avant** l'audit `invoice.validated` (étape 9).
    **Ce n'est pas la position qui protège** : tout se passe dans une seule transaction (`pool.begin()`, `invoices.rs:2237`)
    et chaque erreur du bloc finit par `tx.rollback()` (`:2689-2698`, le bras `Err` à `:2694-2695`) ; une pose placée plus tôt serait donc **annulée
    aussi** par un refus ultérieur (`invoiceTotalZero`, `ConfigurationRequired`). La position ne change que **la durée
    du verrou de ligne du contact** (le plus court possible : après tous les refus) et **l'ordre des lignes d'audit**
    (`contact.updated` d'abord, `invoice.validated` ensuite : AC 1). Rien n'est écrit si la validation échoue, grâce au
    rollback. Voir M1 et M2, déclarées équivalentes pour ce qui est du résultat observable.
  - **Quoi.** Lecture **verrouillante**, prise **après l'étape 8 et juste avant d'écrire** : `SELECT … FROM contacts
    WHERE id = ? AND company_id = ? FOR UPDATE` (la société de la facture : le schéma n'a pas de clé étrangère composite,
    `20260416000001_invoices.sql:31-32`). C'est une lecture **courante** : elle ne juge jamais sur l'instantané de la
    transaction de validation, qui s'ouvre dès la première lecture ordinaire (`fetch_lines`, juste après l'étape 1,
    `invoices.rs:2260`) et peut être périmé (D2, E2 et E5). Le verrou ne dure que de l'étape 8 au commit, quelques millisecondes, après tous les refus
    possibles : il fait attendre les écritures qui posent un verrou sur le contact (`contacts::update`, `contacts::archive`, l'`INSERT`
    d'une facture, d'un avoir, d'une facture fournisseur ou d'une personne de contact : les tables `credit_notes`,
    `supplier_invoices` et `contact_persons` ont une clé étrangère vers `contacts(id)`). L'avoir ne forme pas de cycle :
    `create_credit_note` prend `company_invoice_settings` `FOR UPDATE` (`credit_notes.rs:488`) bien avant son `INSERT`
    (`:788`), donc la validation, qui tient cette ligne dès l'étape (2), le sérialise avant tout verrou du contact ; les
    deux autres peuvent attendre le contact, et deux cycles rares en découlent (voir « Cycles par les factures fournisseurs »). Deux validations d'une même société sont déjà sérialisées à
    l'étape (2), où `company_invoice_settings` est lu `FOR UPDATE` (`invoices.rs:2137`, `:2187`). Contact absent de cette
    société : rien (`Ok(false)`) ; **branche défensive, inatteignable par la route** : l'étape 6 de `validate_invoice`
    (`invoices.rs:2534-2547`, `SELECT name FROM contacts WHERE id = ? AND company_id = ?`, `ok_or_else(… NotFound)`)
    refuse avant, en 404 ; elle se teste **directement** sur la fonction (AC 2). `is_client` déjà vrai dans la ligne verrouillée : rien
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
    (`repositories/contacts.rs:535-563`), alors que rien ne concerne ce qu'il modifiait. **Au code** (`contacts/+page.svelte:607-609`, `:1273-1290`, `:678-681`) :
    sur ce 409, le formulaire **se ferme** (les saisies sont perdues) et le dialogue « Conflit de version » (clé
    `contact-conflict-title`) n'a qu'un bouton, *Recharger*, qui recharge la liste ; il n'y a donc aucune case à recocher.
    Le seul chemin : *Recharger*, rouvrir le contact, refaire sa modification. **Même effet sur l'archivage** :
    `contacts::archive` (`repositories/contacts.rs:687`, `WHERE id = ? AND version = ?`) rend le même 409 s'il attend la
    pose. C'est acceptable (aucune donnée fausse, le dialogue de conflit existe) ; **écrit au manuel** (règle B3).
  - **Ce que la route rend.** `ValidatedInvoice` porte `client_role_added: bool` ; `InvoiceResponse` reçoit
    `contactMarkedClient: Option<bool>` (complément `with_contact_marked_client`, comme les `with_*` de la fiche
    `routes/invoices.rs:784-790`) : **présent** (`true` ou `false`) dans la réponse de `POST /invoices/{id}/validate`,
    **omis** partout ailleurs. Un ajout de champ : release `c`. L'API externe, qui n'a pas d'écran, lit ce champ.
  - **L'écran.** Si `contactMarkedClient` vaut `true`, la page de la facture affiche, après « Facture validée », une
    seconde notification : « Le contact de cette facture n'était pas client : Kesh a coché sa case « Client ». »
    (clé `invoice-validate-contact-marked-client`, quatre locales). C'est la lecture minimale de « une phrase à l'écran qui
    le dit » ; la trace durable est l'audit.
  - **Jamais retiré.** Ni la dévalidation, ni la suppression d'un brouillon, ni l'annulation par un avoir ne retirent le
    rôle (AC 5). Seul un utilisateur le décoche, et seulement s'il n'a plus de facture émise (72-6a, D1).
  - **Verrou partagé de clé étrangère (cas rare, sans perte).** `invoices::create` (`INSERT`, `invoices.rs:860`) pose un
    verrou **partagé** sur le contact ; `invoices::update` (`UPDATE invoices SET contact_id = ?`, `invoices.rs:1437`) peut
    en poser un (InnoDB ne contrôle la clé étrangère que sur une valeur modifiée : à vérifier, non rejoué). Un cycle est
    possible **seulement** si l'administrateur a désigné comme compte d'arrondi un compte de **produit**
    (`company_invoice_settings.rs:799` : « charge ou produit ») et si une ligne de brouillon vise ce compte (un compte de
    produit de ligne doit être de type `Revenue`) : la création tient le contact et attend ce compte (`insert_lines`,
    `invoices.rs:578-596`), la validation tient ce compte à l'étape (2 bis') et attend le contact. **Inatteignable avec les
    plans standard** : leur compte d'arrondi est le 6940, de type `Expense` (`kesh-core/assets/charts/pme.json:77`,
    `association.json:74`, `independant.json:77`). Les trois routes sont rejouées sur interblocage
    (`routes/invoices.rs:877`, `:944`, `:1009`) : aucune perte, rien à coder (*Les cas rares s'écrivent*).
  - **Cycles par les factures fournisseurs (cas rares, sans perte, non codés ; revue de code P1, L-1).** (a) Un contact
    à la fois client et fournisseur : `supplier_invoices::lock_supplier_in_tx` (`supplier_invoices.rs:610`, appelée à la
    création et à la modification) prend le contact `FOR UPDATE`, puis l'`INSERT` des lignes demande un verrou partagé sur
    chaque compte de charge ; la validation tient le compte d'arrondi `FOR UPDATE` (étape 2 bis') puis demande le contact.
    Conditions réunies : un écart d'arrondi, et une ligne de facture fournisseur sur le compte d'arrondi (6940 des trois
    plans livrés, de type `Expense`, donc possible). (b) Le repassage d'une facture fournisseur annulée tient l'exercice N
    puis le fournisseur, puis balaie les exercices postérieurs `FOR UPDATE` ; une validation datée dans N+1 tient
    l'exercice (`find_open_covering_date`) puis demande le contact : cycle possible selon le plan d'exécution, non rejoué.
    Toutes les routes concernées sont rejouées sur interblocage (`routes/invoices.rs`, `routes/supplier_invoices.rs`,
    `routes/imported_supplier_invoices.rs`) : aucune perte, rien à coder (*Les cas rares s'écrivent*). Aucun chemin ne
    verrouille un contact puis une facture **client** : pas de cycle facture, contact, facture.
  - **Ordre des verrous.** `validate_invoice` tient la facture (`FOR UPDATE`, étape 1) puis, **après l'étape 8**, le
    contact (`SELECT … FOR UPDATE`, pris même quand le rôle est déjà posé) ; `contacts::update` (72-6a) prend le contact
    (verrou de ligne de l'`UPDATE`) et **lit** le décompte des factures par une lecture cohérente, **sans verrou** : il ne
    demande jamais de verrou sur une facture, donc aucun cycle facture → contact → facture. La validation est déjà
    rejouée sur interblocage (`retry_on_deadlock`, `routes/invoices.rs:1009`). Un verrou bloqué par un `UPDATE`
    concurrent du contact attend, puis lit l'état courant ; dans l'autre sens, l'`UPDATE` de `update` qui attend la pose
    ne trouve plus sa `version` et rend `409 OPTIMISTIC_LOCK_CONFLICT` : même chemin que ci-dessus, Recharger puis refaire sa modification (E4, règle B3).
    **Angle mort assumé** : sous `innodb_snapshot_isolation = ON`, une écriture ou une lecture verrouillante d'une ligne
    modifiée depuis la vue rendrait l'erreur 1020, ni rejouée ni traduite (doc-comment de `bank_accounts.rs:1198-1215`) ;
    **sans effet sous MariaDB 10.11**, version de production.
  - **Ce que la règle ne fait pas.** Elle ne corrige pas d'office les contacts existants (décision de Guy) : un contact
    non client qui a déjà des factures émises le reste jusqu'à la validation de sa **prochaine** facture ; on peut aussi
    le cocher à la main (72-6a, D2). Elle ne bloque jamais une validation : elle pose un rôle, elle ne refuse rien.
  - **Ce que la 72-2 peut lire.** Tout contact dont une facture est émise après cette version est client : le lien vers
    son compte, s'il est réservé aux clients (72-1, Q1), ne le perd pas.
- **D2 — Concurrence : E2 et E5 fermés par la lecture courante.** Sous `REPEATABLE READ`, deux entrelacements (E2 et E5) entre la
  validation d'une facture (T1) et la modification du même contact (T2, `contacts::update`) concernent la pose du rôle ;
  les numéros sont ceux de la validation P3 de la fiche d'origine. *(Le troisième, E3, est l'angle mort assumé de la
  72-6a, D9 : il porte sur le décompte de `update`, non sur la pose.)*
  - **E2 — fermé** (D1). T2 décoche et commite alors que T1 a déjà ouvert son instantané : la lecture de T1 est un
    `SELECT … FOR UPDATE`, une lecture **courante**, qui voit le contact décoché et pose le rôle. Sans verrou, elle aurait
    jugé sur l'instantané périmé et laissé un client facturé non client (mutation M12).
  - **E5 — fermé** (D1). L'audit est écrit à partir de la ligne verrouillée, lue après tout commit concurrent : `before`
    dit l'état réellement remplacé (téléphone et version compris), non un instantané périmé.
  - **E4 — accepté** : `update` ou `archive` du contact lit la version avant la pose, puis attend le verrou ; son
    `UPDATE … WHERE version = ?` ne trouve plus la ligne et rend `409 OPTIMISTIC_LOCK_CONFLICT` (D1, règle B3).
  - **Ce n'est plus le seul trou** de l'invariant que la première version de la fiche d'origine laissait : un contact non
    client auquel on émettait une facture (fournisseur seul ; client décoché alors qu'il n'avait que des brouillons) restait
    non client sans aucune course. La variante A (D1) le ferme.

## Critères d'acceptation

*Littéraux exacts ; chaque AC est un test (tâche 5), vu rouge avant le correctif (§ Mutations).*

**Validation d'une facture (D1, variante A)**

1. **Le rôle se pose (`kesh-db`).** Un contact `is_client = false` (fournisseur seul) et un brouillon de facture :
   `validate_invoice` réussit ; le contact lu ensuite est `is_client = true`, `version + 1` ;
   `ValidatedInvoice.client_role_added == true` ; l'audit porte **une** ligne `contact.updated` (entité `contact`, id du
   contact, auteur : l'utilisateur de la validation, **même transaction** que `invoice.validated`) dont les détails
   sont `before.isClient = false`, `after.isClient = true`, `cause = "invoice.validated"`, `invoiceId` ; la ligne
   `invoice.validated` existante est inchangée. **Ordre** : la ligne `contact.updated` a un `id` **inférieur** à celle de
   `invoice.validated` (M3). **Lecture courante (M12, E2 et E5)** : la transaction de la validation ouvre son
   instantané par une lecture ordinaire du contact, puis une **autre connexion** modifie le téléphone du contact
   (`contacts::update`, commit) ; ensuite `ensure_client_in_tx` s'exécute dans la première transaction : l'audit
   `contact.updated` porte, dans `before`, le **nouveau** téléphone et la **nouvelle** version, et le rôle est posé.
   Même montage avec une décoche concurrente : le rôle est posé (E2).
2. **Rien à poser.** Contact **déjà client** : `client_role_added == false`, `version` du contact **inchangée**, **aucune**
   ligne `contact.updated` ajoutée. Contact **d'une autre société** (facture de la société A visant, en SQL brut dans le
   test, le contact de la société B) : **`validate_invoice` rend `NotFound` (404)** à l'étape 6
   (`invoices.rs:2534-2547`), **aucune pose** : le contact de B est intact (`is_client`, `version`, audit) et rien n'est
   écrit. La branche `Ok(false)` de `contacts::ensure_client_in_tx` pour un contact d'une autre société est
   **défensive, inatteignable par la route** ; elle se teste **directement** (appel de la fonction, dans une
   transaction, avec le `company_id` de A, le `contact_id` de B et l'`invoice_id` de la facture de A : `Ok(false)`, B non touché ; tue M7). Contact
   **archivé** non client : le rôle est posé (D1) ; le test archive le contact **après** la création du brouillon
   (seul un brouillon antérieur à l'archivage atteint ce cas).
3. **Atomicité.** Une validation **refusée** (facture dont toutes les lignes sont à zéro : `invoiceTotalZero` ; et
   configuration manquante : `ConfigurationRequired`) laisse le contact non client, `version` inchangée, aucune ligne
   `contact.updated` (**le rollback annule la pose quelle que soit sa position** : M1 est équivalente, voir § Mutations) ;
   une validation réussie puis une seconde validation d'une autre facture du même contact :
   `client_role_added == false` la seconde fois, `version` du contact inchangée.
4. **Route et API externe (`kesh-api`).** `POST /api/v1/invoices/{id}/validate` d'un brouillon d'un contact non client :
   `200`, `contactMarkedClient: true` ; d'un brouillon d'un contact client : `contactMarkedClient: false` ; les autres
   réponses de facture (`GET`, `PUT`, `POST`, `unvalidate`, règlements) **n'ont pas** le champ. Ensuite
   `GET /contacts/{id}` rend `isClient: true`, `clientInvoiceCount: 1` (72-6a), et le `PUT` qui le décoche rend `409`
   (chaîne complète avec le refus de la 72-6a). Une clé `read-write` obtient la même réponse, la même pose et la même
   ligne d'audit, attribuée **comme `invoice.validated` le fait aujourd'hui** : à l'utilisateur créateur de la clé,
   `actor_type = user` (site à convertir vers la clé, **#431**, que cette story ne traite pas) ; une clé `read` garde son
   `403`. La garde `audit_acteur_garde.rs` reste verte avec sa ligne `SITES` neuve (tâche 1.3).
5. **Le rôle n'est jamais retiré.** Après `unvalidate` de cette facture, le contact **reste** `is_client = true`, sa
   `version` est inchangée, aucune ligne `contact.updated` n'est ajoutée ; après sa suppression comme brouillon, de
   même ; après l'annulation par un avoir d'une autre facture du contact, de même.
6. **L'écran dit la pose (`frontend/invoices`).** `confirmValidate` lit `contactMarkedClient` sur **la réponse de la
   validation** (`updated`), non sur la facture relue ensuite par `getInvoice(updated.id)`, qui n'a pas le champ
   (AC 4, `invoices/[id]/+page.svelte:607-614`) ; le test simule les deux appels. Quand cette réponse porte `contactMarkedClient: true`,
   la page de la facture affiche, par **`notifyInfo`** (notification d'information, non `notifyWarning`, **4 000 ms**, la
   durée des notifications de succès, `frontend/src/lib/shared/utils/notify.ts:22`, contre 6 000 ms pour une erreur,
   `:25`), la notification « Le contact de cette facture n'était pas client : Kesh a coché sa
   case « Client ». » (`invoice-validate-contact-marked-client`) **en plus** de « Facture validée — { $invoiceNumber } » ;
   avec `false` ou sans le champ, **aucune** seconde notification. Quatre locales, repli compris.

**Manuel et documentation**

7. **Le manuel écrit chaque règle (tâche « manuel »).** Les cinq règles B1 à B5 de la section *Manuel* ci-dessous figurent
   au chapitre `carnet-d-adresses.tex` (à la suite des règles A1 à A9 de la 72-6a et de la description des cases « Client »
   et « Fournisseur ») et, pour B1, à `facturation.tex` (« Valider une facture »).
8. **Le guide de l'API et les notes de version.** `docs/api-external.md` documente, **avec un ⚠️ en tête, sur le modèle
   de la v0.20.1 (`:86`)** : le champ `contactMarkedClient` de la réponse de `POST /invoices/{id}/validate` et la pose du
   rôle ; **et** que la pose incrémente la `version` du contact : une intégration qui garde cette `version` reçoit
   `409 OPTIMISTIC_LOCK_CONFLICT` à son prochain `PUT` ; relire le contact après une validation qui rend
   `contactMarkedClient: true` ; **et** l'effet croisé avec la 72-6a (un `PUT` sans `isClient: true` d'un contact devenu
   client par la pose est refusé en `409 CONTACT_CLIENT_HAS_INVOICES`) ; la réponse de la dévalidation (`:769`) n'a pas
   le champ. Les *Notes de version* portent le même ⚠️ **en tête**.
9. **Aucune migration, aucune correction d'office.** `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé ;
   `git diff` ne porte aucune écriture de `is_client` hors de `contacts::update` (72-6a) et de
   `contacts::ensure_client_in_tx` ;
   `grep -rn "is_client" crates/kesh-db/migrations crates/kesh-db/src/backfill.rs` n'apporte rien de neuf ; un contact
   décoché avant la 72-6, avec des factures, reste non client après la montée de version tant qu'on ne lui valide pas
   une nouvelle facture (relevés du `grep` et du `git diff` cités au Dev Agent Record ; le test du dépôt sur ce contact
   est celui de l'AC 4 de la 72-6a).

## Tâches

- [x] **Tâche 0 — Étape 0 du développement** (AC: 9)
  - [x] 0.1 Vérifier que la 72-6a est fusionnée dans la branche de l'epic et partir de sa tête ; reprendre `main` si la tête de
    l'Epic 72 a bougé ; relire les lignes citées (le dépôt a pu changer).
  - [x] 0.2 Inventorier les tests existants qui **valident une facture d'un contact non client et lisent ensuite `is_client`,
    `version` ou l'audit du contact**, **ou qui comptent ou listent des lignes d'audit toutes actions confondues** (`FROM
    audit_log` sans filtre d'action, routes `/audit-log*`, exports : `homepage_summary_e2e.rs:1479`, `:1631`, `:1827` ;
    `mcp_outils_e2e.rs:416`, `:438`), **ou qui comparent des `version` de contact** : la pose ajoute une ligne
    `contact.updated` à tout décompte pris après la validation d'une facture d'un contact non client (94 appels à
    `validate_invoice(` hors `repositories/invoices.rs`, à recompter) ; risque signalé, non prouvé (la variante A les change) ; les corriger, ou les convertir en tests de la pose.
- [x] **Tâche 1 — Dépôt** (AC: 1-3, 5)
  - [x] 1.1 **`contacts::ensure_client_in_tx`** (D1, `SELECT … FOR UPDATE` du contact), appelée par
    `invoices::validate_invoice` entre l'`UPDATE` de l'étape 8 et l'audit de l'étape 9.
  - [x] 1.2 `ValidatedInvoice.client_role_added`. Doc-comments de `validate_invoice` et de `ensure_client_in_tx` ; **ajouter
    au tableau canonique des verrous** du doc-comment de `validate_invoice` (`invoices.rs:2132-2163`) la ligne
    « (8 bis) `contacts` `FOR UPDATE`, après l'`UPDATE` de la facture ».
    `kesh-seed/src/pieges.rs:590` compile sans changement.
  - [x] 1.3 **Garde des acteurs** (`crates/kesh-api/tests/audit_acteur_garde.rs`, table `SITES`) : ajouter la ligne
    `("crates/kesh-db/src/repositories/contacts.rs", "ensure_client_in_tx", User, 1, AConvertir, "`validate_invoice_handler`
    (lib.rs:888-889) par `invoices::validate_invoice` ; conversion vers la clé : #431")`, faute de quoi la garde rougit
    (le `NewAuditLogEntry::user(` neuf n'y est pas inventorié). Ne pas faire porter la clé par `validate_invoice` ici :
    hors périmètre, #431.
- [x] **Tâche 2 — Route** (AC: 4)
  - [x] 2.1 `InvoiceResponse.contact_marked_client: Option<bool>` (`skip_serializing_if`, complément `with_contact_marked_client`,
    posé **seulement** par `validate_invoice_handler`, `routes/invoices.rs:1013`) ; test des autres réponses (absent).
- [x] **Tâche 3 — Catalogues i18n** (AC: 6) : quatre locales, un seul bloc par epic.
  - [x] 3.1 `invoice-validate-contact-marked-client` (page de la facture), repli `i18nMsg`.
  - [x] 3.2 Vérifier `lint-i18n-ownership` et `i18n-keys.test.ts` (`sitesTotal` se recompte depuis la source).
- [x] **Tâche 4 — Écran** (AC: 6)
  - [x] 4.1 `invoices` : `contactMarkedClient?: boolean` sur la réponse de `validateInvoice` (types et appel de
    `frontend/src/lib/features/invoices/`).
  - [x] 4.2 `invoices/[id]/+page.svelte` : la seconde notification de `confirmValidate` (D1).
  - [x] 4.3 **Recette visuelle** (CLAUDE.md) : captures de **chaque état touché** (validation d'une facture d'un contact non
    client : les deux notifications ; validation d'un contact déjà client : une seule), thème clair seulement, hors dépôt
    (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue de code. **La base de démonstration
    (`seed_demo`) ne crée ni contact ni facture** : les captures se prennent sur une base de démonstration où l'on
    **crée à la main des contacts et des factures inventés**.
- [x] **Tâche 5 — Tests** (AC: 1-6), tous **vus rouges** avant le correctif (§ Mutations)
  - [x] 5.1 `kesh-db` : tests `#[sqlx::test]` du dépôt (AC 1-3, 5), dont le **test direct** de `contacts::ensure_client_in_tx`
    sur le contact d'une autre société (AC 2, M7) et le test à deux connexions de la lecture courante (AC 1, M12).
  - [x] 5.2 `kesh-api` : tests de la route de validation (AC 4), dans `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs`
    (créé par la 72-6a) ou un fichier voisin ; `audit_acteur_garde.rs` (ligne `SITES`).
  - [x] 5.3 `frontend` : `invoice-validate-page.test.ts` (AC 6) ; **E2E Playwright** : un parcours « valider une facture d'un
    fournisseur seul, puis voir sa case Client grisée » (dernier commit de code, suite complète en local, `docs/testing.md`).
- [x] **Tâche 6 — Manuel** (AC: 7) — voir § *Manuel* : les règles B1 à B5 ; la pose du rôle aussi à `facturation.tex`. **À revoir** : la phrase de la 72-6a « Kesh ne coche jamais d'office un contact » (`carnet-d-adresses.tex`, puce « Rien n'est corrigé d'office ») devient inexacte avec la pose du rôle à la validation (B2) : la réécrire dans la même tâche (revue de code P2 de la 72-6a, 2026-12-15).
  - `facturation.tex` est déjà réécrit en langage clair : B1 y entre comme un `\item` de `\keshregles` de la sous-section
    « Valider une facture » (`:235`), en langage clair, suivi de son marqueur `% Rnnn` (marqueur de fin de ligne, comme
    ses voisins). Le numéro est le premier libre de l'ensemble des chapitres : à lire au `grep -rhoE "% R[0-9]+"
    docs/manual/fr/chapitres` au moment d'écrire, jamais deviné ; `python3 scripts/langage-clair.py structure` compte les
    marqueurs et doit rester vert.
- [x] **Tâche 7 — Guide de l'API `docs/api-external.md`** (AC: 8) : **créer un `###` « Valider une facture — le contact
  devient client » après la section des lignes du PDF (`:762`)** (les sections `:758` et `:762` ne bougent pas ; `:86` est
  le précédent du ⚠️) : la pose du rôle par la validation et le champ `contactMarkedClient`, **avec, sous le ⚠️, la phrase** : la pose incrémente la
  `version` du contact ; une intégration qui garde cette `version` reçoit `409 OPTIMISTIC_LOCK_CONFLICT` à son prochain
  `PUT` : relire le contact après une validation qui rend `contactMarkedClient: true`. **Et une seconde phrase** (effet
  croisé avec la 72-6a) : après la pose, le contact a une facture émise ; un `PUT` qui envoie `isClient: false`, ou qui
  l'omet (#2106, D8 de la 72-6a), est alors refusé en `409 CONTACT_CLIENT_HAS_INVOICES` ; une intégration qui tient ses
  fournisseurs par `PUT` sans `isClient` échoue donc après leur première facture de vente (renvoi à l'avertissement sur `CONTACT_CLIENT_HAS_INVOICES` plus haut).
  **Aussi `:769`** (dévalidation) : « Réponse : la facture, même forme que la validation » devient inexact ; écrire que la
  réponse de la dévalidation n'a pas `contactMarkedClient` (le `grep` de la tâche 9 ne trouve pas ce site).
- [x] **Tâche 8 — Notes de version** (AC: 8) : § *Notes de version* ci-dessous, avec leur ⚠️ en tête, pour le CHANGELOG assemblé à l'intégration.
- [x] **Tâche 9 — Propagation** : grep de la **valeur** `is_client|isClient|contactMarkedClient` sur le dépôt après le patch
  (code, fiches, i18n des quatre locales, fallbacks Svelte, manuels, `docs/api-external.md`, MCP) ; aucun site écrivant le
  rôle hors de ceux de l'inventaire (n° 1 et n° 11).

## Mutations à jouer

*Chacune doit faire rougir au moins un test nommé ; sinon le test est faux (CLAUDE.md : tests vus rouges). Après chaque
`cp`/`mv` d'une mutation restaurée, `touch` du fichier (cargo garde le binaire muté).*

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `ensure_client_in_tx` appelée **avant** les refus de `validate_invoice` (par exemple juste après le verrou de l'étape 1) | **Équivalente quant au résultat observable, déclarée.** Tout est dans une seule transaction et chaque erreur finit par `tx.rollback()` (`invoices.rs:2237`, `:2689-2698`) : un refus ultérieur annule aussi la pose, le contact reste non client, `version` inchangée, aucune ligne d'audit. L'AC 3 passe avec la mutation. La position ne joue que sur la durée du verrou du contact (non observable par un test) ; l'**ordre** des audits est gardé par l'AC 1 (voir M3). |
| M2 | Rôle posé sans audit, ou sans `version + 1`, ou audit sans `cause` ou sans `invoiceId`, ou d'un autre auteur que l'utilisateur de la validation | AC 1 |
| M3 | Pose et audit `contact.updated` placés **après** l'audit `invoice.validated` | AC 1 (assertion d'ordre : `id` de `contact.updated` < `id` de `invoice.validated`) |
| M4 | Audit écrit **hors de la transaction** (par le pool) | **Équivalente, déclarée** : après l'étape 8 il ne reste aucun refus possible, donc rien ne distingue l'audit par le pool de l'audit par `tx` dans un test ; **tuée par lecture**, pour deux faits : `ensure_client_in_tx` ne reçoit **pas de pool** (elle prend `&mut Transaction`), et `audit_log` n'a **aucune** écriture par pool (`grep -n "pub async fn" crates/kesh-db/src/repositories/audit_log.rs` : seule `insert_in_tx` écrit ; relevés cités au Dev Agent Record). |
| M5 | Rôle posé à **chaque** validation (sans tester `is_client`) : version et audit à chaque fois | AC 2, 3 (contact déjà client : version inchangée, aucune ligne) |
| M6 | La dévalidation, la suppression ou l'avoir retire le rôle | AC 5 |
| M7 | Pose sans filtre `company_id` (contact d'une autre société touché) | AC 2 (**test direct** de `contacts::ensure_client_in_tx` en SQL brut : `company_id` de A, `contact_id` de B, `invoice_id` de la facture de A ; passer par `validate_invoice` est impossible, l'étape 6 refuse d'abord en 404) |
| M8 | Pose par le pool, hors transaction | **Tuée par lecture** : `ensure_client_in_tx` prend `&mut Transaction`, le compilateur interdit le pool ; relevé de la signature cité au Dev Agent Record. |
| M9 | Route : omettre `contactMarkedClient`, ou le poser hors de la réponse de validation | AC 4 |
| M10 | Écran : seconde notification affichée quand `contactMarkedClient` est `false` ou absent, ou jamais ; ou lue sur la facture relue par `getInvoice` au lieu de la réponse de la validation | AC 6 (le test simule aussi `getInvoice`, dont la réponse n'a pas le champ) |
| M11 | Audit `contact.updated` écrit même quand le rôle était déjà posé (sans tester `is_client` de la ligne verrouillée) | AC 2 (contact déjà client : aucune ligne `contact.updated` ajoutée) |
| M12 | Lecture du contact **sans** `FOR UPDATE` (lecture cohérente, instantané périmé : E2, E5) | AC 1, test à deux connexions : `before` de l'audit porte le téléphone et la version d'avant la validation, et non les nouveaux ; ou, en E2, le rôle n'est pas posé |
| M13 | Pose filtrée sur `active = TRUE` (D1 l'exclut : « Aucun filtre `active` ») | AC 2 (cas du contact archivé : le rôle est posé) |

## Manuel (règles visibles, à écrire)

*Décision de Guy du 2026-12-01 : toute règle visible s'écrit au manuel. Chapitre `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
(sous-section Contacts, après la liste des champs et les règles A1 à A9 de la 72-6a) et `facturation.tex` (« Valider une
facture »). Les passes de validation et de revue vérifient que **chacune** figure, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
Le chapitre `carnet-d-adresses` n'est pas encore réécrit en langage clair (story 77-8) : la 72-6b y ajoute ses règles,
et la 77-8 les reprend si elle arrive la seconde. La story qui arrive la seconde, de la 72-6a et de la 72-6b, garde les
deux blocs.*

B1. **Valider une facture coche la case « Client » de son contact.** Quand vous **validez** une facture pour un contact dont
   la case « Client » n'est pas cochée (un fournisseur seul, par exemple), Kesh la lui **coche**, dans la même opération, le **dit à
   l'écran** (« Le contact de cette facture n'était pas client : Kesh a coché sa case « Client ». ») et l'inscrit au
   journal d'audit. *[note de rédaction, ne pas recopier : la case grisée et le refus de la décocher, tant que le contact a des factures
   émises, sont la règle A1 de la 72-6a.]*
B2. **Rien n'est corrigé d'office** : un contact décoché avant cette version, qui a des factures, devient client à la
   validation de sa **prochaine** facture. *[note de rédaction, ne pas recopier : la règle A6 de la 72-6a dit le reste, on peut aussi le recocher à la main.]*
B3. **Si vous enregistrez ou archivez un contact dont la case « Client » vient d'être cochée par la validation d'une
   facture**, Kesh répond « Conflit de version » et n'enregistre rien (cas fréquent : la fiche était ouverte avant la
   validation) : cliquez sur *Recharger*, rouvrez le contact et refaites
   votre modification.
B4. **Contact archivé** : un contact archivé depuis qu'on a préparé un brouillon de facture reçoit quand même le rôle
   « Client » à la validation de ce brouillon (la création d'une facture refuse un contact archivé ; seul un brouillon
   antérieur à l'archivage atteint ce cas).
B5. **Kesh ne décoche jamais la case « Client »** : ni la dévalidation d'une facture, ni la suppression d'un brouillon, ni un
   avoir ne la décochent ; seul un utilisateur le décoche, et seulement quand le contact n'a plus de
   facture émise.

## Hors périmètre (angles morts assumés)

- **Le refus de décocher la case, le décompte et la case grisée** : 72-6a.
- **Restauration d'une sauvegarde** qui porte déjà un contact incohérent : rend la source (inventaire des écritures de la
  72-6a, n° 3).
- **Exiger `is_client` pour créer une facture** : hors décision de Guy ; non traité. La **validation**, elle, pose le rôle
  (D1). Un brouillon peut donc exister pour un contact non client ; le rôle se pose à sa validation.
- **Les contacts existants non clients à factures** : non corrigés (décision de Guy) ; ils le sont à la validation de leur
  prochaine facture.
- **Conversion de l'auteur de l'audit vers la clé d'API** : #431, hors de cette story.
- **Concurrence** : D2 (E2 et E5 fermés) ; E3 est l'angle mort assumé de la 72-6a (D9).
- **Les traductions DE, IT et EN du manuel** : viendront plus tard (CLAUDE.md § 4-ter).

## Recoupements

- **Story 72-6a** (même epic) : **la 72-6b en dépend** (décompte, constante partagée, refus, texte
  `error-contact-client-has-invoices`). Fichiers communs : `repositories/contacts.rs` (la 72-6a y met la garde, la 72-6b
  `ensure_client_in_tx`) et `repositories/invoices.rs` (la 72-6a y met les deux décomptes, la 72-6b y modifie
  `validate_invoice`) : la seconde arrivée résout en gardant les deux côtés.
- **Story 72-1** (fusionnée) : la route du compte lit le contact quel que soit `is_client` (D11 de la 72-1) ; la 72-6b n'y
  touche pas.
- **Story 72-2** (écran du compte, backlog) : voir « Ce que la 72-2 peut lire » (D1) et le recoupement de la 72-6a : les
  contacts non clients à factures **d'avant** cette version n'auraient pas le lien vers le compte tant qu'on ne leur a pas
  validé une nouvelle facture ou coché la case.
- **Epic 70** (factures récurrentes, #223) : s'il valide des factures, il passe par `validate_invoice` et hérite de la pose
  du rôle (V6). **Aucune fiche de l'Epic 70 n'existe** (seule #223 porte la demande) : la règle « valider pose le rôle ;
  `contactMarkedClient` n'a pas d'écran dans un traitement par lot » **sera rappelée dans #223** (commentaire ajouté par
  l'orchestrateur, rien n'est écrit sur GitHub par cette fiche) et reprise au fichier d'epic quand il naîtra.
- **#431** (auteur des audits : clé d'API) : la ligne `SITES` de `audit_acteur_garde.rs` suit la pose en `AConvertir`.
- **Epic 77** (manuels en langage clair, story 77-8 « carnet d'adresses ») : le chapitre est partagé ; la story qui
  arrive la seconde reprend les règles de la § Manuel.
- **Epics de Beat** : aucun fichier commun (`routes/invoices.rs`, `repositories/invoices.rs` : à confirmer par le message
  de synchronisation).
- **Module `kesh-db`** : la story touche un repository ; **gate complet obligatoire** en cours de boucle
  (CLAUDE.md, exception `kesh-db`).

## Notes de version (pour le CHANGELOG)

- ⚠️ **Changement de comportement de l'API** *(en tête des notes, sur le modèle de la v0.20.1)* :
  `POST /api/v1/invoices/{id}/validate` **coche la case « Client »** du contact qui ne l'avait pas, et la réponse porte
  `contactMarkedClient`. **La pose incrémente la `version` du contact** : une intégration qui garde cette `version` reçoit
  `409 OPTIMISTIC_LOCK_CONFLICT` à son prochain `PUT` ; relisez le contact après une validation qui rend
  `contactMarkedClient: true`. **Effet croisé** : le contact ayant alors une facture émise, un `PUT` qui envoie
  `isClient: false` ou omet le champ est refusé en `409 CONTACT_CLIENT_HAS_INVOICES` (voir l'avertissement sur `CONTACT_CLIENT_HAS_INVOICES` plus haut).
- **Valider une facture coche la case « Client » du contact.** Quand vous validez une facture pour un contact qui n'est pas client, Kesh
  coche sa case « Client », le dit à l'écran et l'inscrit au journal d'audit. Le rôle n'est jamais retiré
  automatiquement (ni par la dévalidation, ni par la suppression d'un brouillon, ni par un avoir). Les contacts décochés
  avant cette version ne sont pas modifiés : ils reçoivent le rôle à la validation de leur prochaine facture.
- **API** : la réponse de la validation d'une facture porte un champ `contactMarkedClient`. Aucune migration.

## Dev Notes

- **Lignes à relire avant de coder** : `repositories/invoices.rs:2225-2698` (`validate_invoice`, de l'étape 1 au
  `rollback`), `:1904` (`ValidatedInvoice`) ; `repositories/contacts.rs:54`, `:625-640` (audit) ;
  `routes/invoices.rs:379`, `:784-790` (`from_parts`, les `with_*`), `:990-1015` (`validate_invoice_handler`) ;
  `invoices/[id]/+page.svelte:607-614` (`confirmValidate`).
- **Deux tests de la 72-6a à adapter** (revue P1 de la 72-6a, L5) : `la_garde_ne_porte_que_sur_la_decoche`
  (`crates/kesh-db/tests/contact_client_reste_client.rs`, helper `facture`) et le test 3 de
  `frontend/tests/e2e/contact-client-reste-client.spec.ts` (« un contact non client à factures reste modifiable »)
  fabriquent un contact **non client** à factures **en validant** une facture ; dès que la validation pose le rôle,
  ce contact devient client. Le fabriquer en SQL brut (`UPDATE contacts SET is_client = FALSE` après la validation, et
  relire la `version`).
- **Variante A : ce qu'il faut savoir en développant.** La pose du rôle est dans la transaction de `validate_invoice`,
  après l'`UPDATE` de l'étape 8, par un `SELECT … FOR UPDATE` du contact (lecture courante, jamais l'instantané) ; la
  fonction est déjà rejouée sur interblocage, et l'ordre des verrous (facture, puis contact) ne forme pas de cycle avec
  `contacts::update` (D1). Écrire l'audit à partir de la ligne verrouillée, avec `NewAuditLogEntry::user` (#431).
- **Pas de nouveau dépôt, pas de service.** La règle est une fonction de `repositories/contacts.rs` appelée par
  `validate_invoice`. Les tests de dépôt `#[sqlx::test]` montent le squash `crates/kesh-db/test-schema/`.
- **Standards** : `scripts/test-fast.sh`, puis gate complet avant déclaration de fin (CLAUDE.md § Test Locally First) ; E2E
  complet en local au dernier commit de code ; commits « refs #2083 », sans mot-clé de fermeture.
- **Modules touchés** (module = crate ou domaine du frontend dont le **code de production** change, CLAUDE.md § La passe
  ciblée) : **quatre** — `kesh-db`, `kesh-api`, `frontend/invoices`, et `kesh-i18n` (une clé neuve dans les catalogues,
  qui sont dans le crate). Le guide de l'API et le manuel ne comptent pas (documentation). **Règle de splitting** : « plus
  de » cinq ; quatre : respectée.

### Fichiers touchés (prévision)

- `crates/kesh-db/src/repositories/contacts.rs` (`ensure_client_in_tx`) ; `crates/kesh-db/src/repositories/invoices.rs`
  (appel de `ensure_client_in_tx` et `client_role_added` dans `validate_invoice`) ; tests : dépôt ou
  `crates/kesh-db/tests/`.
- `crates/kesh-api/src/routes/invoices.rs` (`contactMarkedClient`, `validate_invoice_handler`) ;
  **`crates/kesh-api/tests/audit_acteur_garde.rs`** (une ligne de `SITES` pour `contacts.rs` / `ensure_client_in_tx`,
  `User`, `AConvertir`, #431) ; `crates/kesh-api/tests/textes_coherents.rs` si une clé s'y inventorie ;
  `crates/kesh-api/tests/contacts_client_reste_client_e2e.rs` (créé par la 72-6a).
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (`invoice-validate-contact-marked-client`).
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte` et `invoice-validate-page.test.ts` ; types et appel
  `validateInvoice` de `frontend/src/lib/features/invoices/` ; E2E `frontend/tests/e2e/`.
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex` et `facturation.tex` (les PDF se
  régénèrent à la release, jamais commités en branche de story).
- `_bmad-output/implementation-artifacts/sprint-status.yaml`.

### Références

- `CLAUDE.md` : § Qualité du code (règle visible au manuel), § Inventorier les sites NON RÉSOLUS, § Les cas rares s'écrivent,
  § Migration breaking policy (sans objet : aucune migration), § Versions de l'API.
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md` (ligne 72-6b du tableau) ;
  `_bmad-output/implementation-artifacts/72-6a-client-reste-client-refus.md` (dépendance) ;
  `_bmad-output/implementation-artifacts/72-6-client-reste-client.md` (fiche d'origine, historique des validations P1 à P3).
- #2083 (la CR de l'Epic 72), #431 (auteur des audits), #223 (factures récurrentes).

## Correspondance avec la fiche d'origine

*Fiche d'origine : `72-6-client-reste-client.md`. La table complète (ancien numéro → nouvelle fiche) est à la 72-6a ; la
partie de la 72-6b se lit ici.*

| Ancien | Nouveau numéro de la 72-6b |
|---|---|
| AC 17 | AC 1 |
| AC 18 | AC 2 |
| AC 19 | AC 3 |
| AC 20 | AC 4 |
| AC 21 | AC 5 |
| AC 22 | AC 6 |
| AC 14 (part : pose, règles 1, 6, 9, 9 bis, 10) | AC 7 |
| AC 15 (part : `contactMarkedClient`, `version`) | AC 8 |
| AC 16 (part : aucune écriture hors de `ensure_client_in_tx`) | AC 9 |
| D11 | D1 |
| D9 (E2 et E5) | D2 |
| M15 | M1 |
| M16 | M2 |
| M16b | M3 |
| M16c | M4 |
| M17 | M5 |
| M18 | M6 |
| M19 | M7 |
| M20 | M8 |
| M21 | M9 |
| M22 | M10 |
| M23 | M11 |
| M24 | M12 |
| Manuel, règle 1 (pose du rôle) | B1 |
| Manuel, règle 6 (prochaine facture) | B2 |
| Manuel, règle 9 (conflit de version) | B3 |
| Manuel, règle 9 bis | B4 |
| Manuel, règle 10 | B5 |
| Inventaire des écritures, site 11 | site 11 (ici) |
| Inventaire des validations, V1 à V11 | V1 à V11 |
| Tâches 0.2 (part : tests qui valident), 1.4, 2.2 bis, 3.2 bis, 4.1 (part : `contactMarkedClient` de `validateInvoice`), 4.2 (part : notification), 4.3 (part), 5.1-5.3 (parts), 6 (part), 6 bis (part), 7 (part), 8 | tâches 0.2, 1.1 à 1.3, 2.1, 3.1, 4.1, 4.2, 4.3, 5.1 à 5.3, 6, 7, 8, 9 |

## Change Log

- 2026-12-14 — **Née du découpage de la 72-6** (décision de Guy après le recyclage de la validation P3) ; **boucle de
  validation neuve ; première passe complète** (jamais ciblée, jamais Haiku ; modèle différent de la dernière passe de la
  fiche d'origine, Opus). Reprend D11 (devenue D1), la part de D9 qui concerne E2 et E5 (devenue D2), les AC 17 à 22
  (devenus AC 1 à 6), les parts « pose » des AC 14 à 16 (devenues AC 7 à 9), les douze mutations M15 à M24 de la fiche
  d'origine (dont M16b et M16c ; renumérotées M1 à M12 ici), l'inventaire V1 à V11, les règles B1 à B5 du manuel et les
  *Notes de version* qui portent sur la pose. L'historique de la 72-6 (validations P1 à P3, remédiations, décisions de Guy)
  reste dans la fiche d'origine `72-6-client-reste-client.md`. **Modules** : quatre (`kesh-db`, `kesh-api`,
  `frontend/invoices`, `kesh-i18n`), sous le seuil de la règle de splitting. **Dépend de la 72-6a.**

- 2026-12-14 — **Validation P1 (Opus) : 0/0/1/10 ; remédiés ; passe P2 complète (Sonnet) à lancer.** Rapport
  `kesh-gate-logs/s726/72-6b-validation-P1.md`. Prémisses relues au code : M-1 (`contacts/+page.svelte:607-609` ferme le
  formulaire, `:1273-1290` un seul bouton *Recharger*, `:678-681` recharge la liste ; catalogue fr-CH `:588-589`
  « Conflit de version » / « Ce contact a été modifié ailleurs. Voulez-vous recharger la version actuelle ? ») ; L-2
  (`invoices.rs:2260`, `fetch_lines` suit l'étape 1) ; L-5 (`api-external.md:769`) : toutes vraies. **M-1** : B3, D1 et E4
  réécrits (Recharger, rouvrir, refaire ; enregistrement **et** archivage) ; `grep recochez` : plus aucun site dans les
  fiches 72-6a et 72-6b *[annotation du 2026-12-15 : faux à sa date ; `72-6a-client-reste-client-refus.md:417` (règle A9, E3) porte « recochez », usage légitime ; plus aucun site du conflit de version]* ; la fiche d'origine 72-6 (`:259`, `:570`, `:572`) garde son historique. **LOW L-1 à L-10
  corrigés en un lot** : signature `pub` avec `invoice_id` (D1, AC 2, M7) ; D1 (instantané, verrou) ; paragraphe du verrou
  partagé de clé étrangère et ligne « (8 bis) » à la tâche 1.2 ; `api-external.md:769` et ⚠️ croisé avec la 72-6a (tâche
  7, AC 8, Notes de version) ; M13 (filtre `active`) ; format `\keshregles` et marqueur `% Rnnn` (tâche 6 : numéro à lire
  au `grep`, dernier numéro de `facturation.tex` R1208, plus haut global R1600) ; B1 et B5 en « case Client » (le
  glossaire du manuel n'a aucune entrée « client » ni « rôle » ; la phrase de la notification, littéral de l'AC 6, garde
  « rôle ») ; ligne « 4.1 » de la correspondance. Texte seul, aucune remédiation de code de production.

- 2026-12-15 — **Passe P2 (Sonnet) : 0/0/0/9 (LOW de texte seulement) ; LOW corrigés en un lot, contrôlés par grep, sans
  passe de plus (CLAUDE.md, LOW de texte) ; validation terminée.** Rapport `kesh-gate-logs/s726/72-6b-validation-P2.md`.
  Prémisses relues au code avant chaque correction. L-1 (renvoi « 72-6a » dans les notes destinées à l'utilisateur :
  remplacé par un renvoi à l'avertissement ; B1 et B2 marquées « note de rédaction, ne pas recopier ») ; L-2 (annotation
  de l'entrée P1) ; L-3 (liste des verrous : trois autres tables ont une clé étrangère vers `contacts(id)`, pas de cycle
  pour l'avoir) ; L-4 (cycle du compte d'arrondi : seulement avec un compte de produit, inatteignable avec le 6940 des
  plans standard ; `invoices.rs:1437` sans tilde) ; L-5 (E4 défini à D2) ; L-6 (tâche 0.2 élargie aux décomptes d'audit :
  `homepage_summary_e2e.rs:1479`, `:1631`, `:1827`, `mcp_outils_e2e.rs:416`, `:438`) ; L-7 (« Kesh a coché sa case
  « Client » » partout : D1, AC 6, B1, Notes de version) ; L-8 (tâche 7 : section neuve après `:762`) ; L-9 (amorce de B3) ;
  L-10 (M2 étendue). Contrôles : voir le message du commit (greps).

- 2026-12-16 — **Revue de code P1 (Opus) : 0/0/0/9, LOW corrigés en un lot.** Rapport `kesh-gate-logs/s72-6b/revue-P1.md`. Prémisses relues au code avant correction (`supplier_invoices.rs:610`, `invoices.rs:2209`, `pme.json:77`). L-1 : cycles par les factures fournisseurs écrits (D1, doc-comment « 8 bis »), non codés ; L-2, L-3 : manuel (« avant cette version » retiré ; une seule puce « fiche ouverte pendant une validation » à deux branches, la phrase redondante de la 72-6a retirée) ; L-4 : test `une_configuration_manquante_ne_pose_rien` ; L-5 : mutations manquantes rejouées et portées au journal ; L-6 : boîte vide = artefact de svelte-sonner, captures reprises (repliée et dépliée) ; L-7 : clé i18n dans le bloc de l'Epic 72 ; L-8 : couverture du non-client à factures déclarée (test de dépôt et `contacts-page.test.ts`), capture renommée ; L-9 : E2E ciblé par `data-sonner-toast`/`data-type` et `data-testid`. Contrôles ciblés : fmt, clippy, binaires touchés (98 tests), vitest, `check`, `e2e-selecteurs-traduits`, E2E des deux specs.
- 2026-12-16 — **Revue de code P2 (Sonnet, complète, la remédiation touchant plusieurs modules) : 0/0/0/4**, corrigés par l'orchestrateur sans passe de plus (texte seul, aucun code de production, vérifiés par grep) : L-P2-1, renvoi de D1 vers « Cycles par les factures fournisseurs » ; L-P2-2, Dev Agent Record aligné sur `mutations.log` ; L-P2-3, `carnet-d-adresses.tex` : la puce « Fiche ouverte pendant une validation » ne parle plus que de l'enregistrement (l'archivage passe, seule la décoche est refusée) ; L-P2-4, `waitForTimeout(600)` de la spec E2E ne sert qu'à la capture « dépliée » de la recette visuelle, sans assertion : gardé, écrit ici comme limite de la recette. **Revue de code terminée** : P1 (Opus) 0/0/0/9, P2 (Sonnet) 0/0/0/4. Restent, avant `done` : gate complet et E2E complet.

## Dev Agent Record

### Agent Model Used

Claude Sonnet 5.5 (développement du 2026-12-16).

### Debug Log References

- Étape 0 : `git fetch origin` ; tête de la branche d'epic inchangée pour le code (seule la ligne `sprint-status.yaml` diffère). Lignes relues : `validate_invoice` (étape 8 `UPDATE invoices … 'validated'`, puis audit étape 9), `ValidatedInvoice`, `validate_invoice_handler`, `contacts::update` (garde 72-6a) : conformes à la fiche (les numéros de ligne ont bougé de quelques lignes depuis la 72-6a).
- M4/M8 tuées par lecture : `ensure_client_in_tx(tx: &mut Transaction<…>, …)` ne reçoit aucun pool ; `audit_log` n'a que `insert_in_tx`.
- Mutation M12 jouée (retrait de `FOR UPDATE`) : rougissent `la_pose_juge_sur_la_ligne_courante_pas_sur_l_instantane` et `une_decoche_concurrente_n_empeche_pas_la_pose` ; fichier restauré puis `touch`. Mutation M10 (`!== undefined` au lieu de `=== true`) : rougit le test `false`. Les autres mutations de la fiche n'ont pas été rejouées une à une.
- **Mutations jouées une à une (2026-12-16)**, appliquées, test vu rouge, fichier restauré puis `touch` ; journal `kesh-gate-logs/s72-6b/mutations.log`. Commandes : `mem-guard.sh cargo nextest run -p kesh-db -E 'binary(contact_valide_pose_role)'` (dépôt), `-p kesh-api -E 'binary(contacts_client_reste_client_e2e)'` (route), `npx vitest run …/invoice-validate-page.test.ts` (écran). Aucun test neuf exigé.
  - M1 (pose avant les refus) : **verte, comme la fiche le déclare** (équivalente : rollback).
  - M2 (sans `version + 1` ; sans `cause` ; sans `invoiceId` ; auteur `user_id + 1` ; sans audit) : rouge, `valider_pose_le_role_avec_audit_et_ordre` (sans audit, et sans `version + 1` : `la_pose_juge_sur_la_ligne_courante…`, seul rouge au journal pour ces deux variantes ; revue P2, L-P2-2).
  - M3 (pose après l'audit facture) : rouge, `valider_pose_le_role_avec_audit_et_ordre`.
  - M4 et M8 (pose par le pool au lieu de la transaction) : rouge **à la compilation** (`cargo check -p kesh-db`, `E0308`/`E0614`).
  - M5 : rouge, `un_contact_deja_client_n_est_pas_touche`, `la_seconde_validation_ne_repose_rien`, `le_role_n_est_jamais_retire`. M11 : rouge, `un_contact_deja_client_n_est_pas_touche`, `le_role_n_est_jamais_retire`.
  - M6 (dévalidation, puis suppression, retirent le rôle) : rouge, `le_role_n_est_jamais_retire`.
  - M7 (sans filtre société) : rouge, `le_contact_d_une_autre_societe_n_est_pas_touche`. M12 : rouge, `une_decoche_concurrente_n_empeche_pas_la_pose` et `la_pose_juge_sur_la_ligne_courante…`. M13 : rouge, `un_contact_archive_recoit_quand_meme_le_role`.
  - M9 (route omet `contactMarkedClient`) : rouge, `ac4_*` de `contacts_client_reste_client_e2e`.
  - M10 (jamais affichée ; lue sur `getInvoice` ; affichée à `false`/absent) : rouge, `invoice-validate-page.test.ts`.
- Écart : la route de validation reste dans `routes/invoices.rs` (écriture, pas de service) ; aucun `async fn` ni usage de `state` ajouté (gardes `services_motif`/`services_rollout`).
- Tâche 0.2 : le seul test existant touché est `la_garde_ne_porte_que_sur_la_decoche` (72-6a), qui fabrique désormais le non-client à factures en SQL brut ; le test 3 de `contact-client-reste-client.spec.ts` devient « un brouillon seul » (le non-client à factures n'est plus fabricable par l'API).
- Manuel : B1 à B5 réunies dans la liste de `\ref{sec:client-reste-client}` (une seule fois) ; `facturation.tex` renvoie par `\ref` (marqueur R1601) ; la puce « Rien n'est corrigé d'office » de la 72-6a est réécrite. `langage-clair.py structure` : 0 erreur.
- Captures : `kesh-gate-logs/s72-6b/avant-apres.html` (thème clair, base `kesh_72_6b`, contacts inventés). **La boîte blanche vide de la première capture est un artefact de svelte-sonner, non un défaut de l'écran** : replié (état par défaut), le toast le plus ancien se cache derrière le plus récent ; le survol déplie la pile et les deux textes se lisent (captures `…-repliees.png` et `…deux-notifications.png`). Aucun correctif.
- Revue P1 : le non-client qui a des factures émises n'est plus fabricable par l'API ; il reste couvert par `la_garde_ne_porte_que_sur_la_decoche` (`kesh-db`, SQL brut) et par `contacts-page.test.ts` (case active, `clientInvoiceCount: 4`). Les mutations M2 (version), M4/M8, M6 (avoir), M9 (champ posé sur le GET) et M10 (jamais affichée) sont au journal `mutations.log` (section « Rejeu complémentaire »).

### Completion Notes List

- Gates ciblés verts : `binary(services_motif)`, `binary(services_rollout)`, `binary(textes_coherents)`, `binary(homepage_summary_e2e)`, `binary(mcp_outils_e2e)`, `binary(audit_log_e2e)`, vitest `src/lib/shared` (664), `binary(contact_valide_pose_role)`, `binary(contact_client_reste_client)`, `binary(contacts_client_reste_client_e2e)`, `binary(audit_acteur_garde)` ; fmt et clippy `--workspace --all-targets` verts ; vitest `invoice-validate-page`, `i18n-keys`, `e2e-selecteurs-traduits` verts ; `npm run check` 0 erreur, `lint-i18n-ownership` PASS ; E2E des deux specs touchées (5 tests) verts sur `kesh_72_6b`. Gate complet et E2E complet : non lancés (orchestrateur).
- `sitesTotal` de `i18n-keys.test.ts` : 4317 → 4318.

### File List

`crates/kesh-db/src/repositories/{contacts,invoices}.rs` ; `crates/kesh-db/tests/{contact_valide_pose_role,contact_client_reste_client}.rs` ; `crates/kesh-api/src/routes/invoices.rs` ; `crates/kesh-api/tests/{audit_acteur_garde,contacts_client_reste_client_e2e}.rs` ; `crates/kesh-i18n/locales/*/messages.ftl` ; `frontend/src/lib/features/invoices/invoices.types.ts` ; `frontend/src/routes/(app)/invoices/[id]/{+page.svelte,invoice-validate-page.test.ts}` ; `frontend/src/lib/shared/i18n-keys.test.ts` ; `frontend/tests/e2e/{facture-validation-pose-client,contact-client-reste-client}.spec.ts` ; `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/{carnet-d-adresses,facturation}.tex` ; `sprint-status.yaml`.
- 2026-12-16 : **Close (done).** Gate complet rejoué sur idefix, run `20261216-122814` sur `2367695d1` : gate-ci 7651 passés / 0 échoué (dont `customer_account_e2e::ac11_contact_404_et_200`, corrigé à `3da16bf28`), front vert, E2E 692 passés, 23 sautés, 8 échecs : les sept de la KF-029 plus `fx-entries.spec.ts:457` (délai dépassé sur le bouton d'enregistrement). Ce huitième est classé pollution, preuve à l'appui : le run précédent sur `3aa4e22ac`, au même code de production (seul `customer_account_e2e.rs` diffère, 8 lignes de test Rust), l'avait vert ; il rougit aussi dans 10 autres runs d'idefix sur 273, d'autres branches.
