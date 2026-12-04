# Story 70-1c : droits sur les prix d'un article — le serveur

Status: done (clôturée le 2026-12-04, gate complet vert sur idefix) — validation terminée le 2026-12-03, réserves DP19 à DP23 levées le 2026-12-03 (section « Décisions du Project Lead »)

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — décision **DP18** du Project Lead
(2026-12-03). Issue : **#1832** (historique daté des prix), au service de **#223**.

**Place dans l'epic.** Côté serveur de DP18. La **70-1a** (close) a posé la table `product_prices` et les routes ; la
**70-1c précède la 70-1b-1** (écran de l'article), dont la fiche suit DP18 côté écran (voir T0). Aucune migration.

## Story

En tant qu'administrateur,
je veux que le comptable puisse **allonger** l'historique des prix d'un article, sans pouvoir le réécrire ni l'effacer,
afin qu'un prix déjà appliqué, ou une facture qui s'en est servie, ne change pas sous les pieds de la comptabilité.

## La décision (DP18, 2026-12-03)

*L'historique des prix ne fait que s'allonger pour un comptable.*

| Geste | Comptable | Administrateur |
|---|---|---|
| Ajouter un prix daté d'aujourd'hui ou d'une date future, à une date encore libre | oui | oui |
| Ajouter un prix daté d'une date passée (rétroactif) | non | oui |
| Remplacer le prix déjà fixé pour aujourd'hui (**sauf le jour de la création de l'article**, DP20) | non | oui |
| Retirer une entrée de l'historique | non | oui |

« Aujourd'hui » et « passée » s'entendent au **jour de Zurich** (`state.horloge.aujourd_hui()`, la règle de la 70-1a).
Le rôle `Consultation` n'écrit rien, comme avant.

**Critère des refus de rôle (contrat, M6).** *Un geste permis à l'Administrateur et refusé au rôle donne 403* ; un
refus d'**état** de l'article, que l'Administrateur subit aussi, donne 409. Les deux refus de cette fiche
(`PRODUCT_PRICE_PAST_FORBIDDEN`, `PRODUCT_PRICE_TODAY_LOCKED`) sont donc des **403**, avec un code dédié chacun.

## Décisions du Project Lead (2026-12-03)

Les réserves de la rédaction sont levées : les questions Q1 à Q6 de la validation sont tranchées (Q1 à Q3 le 2026-12-03, Q4 à Q6 le soir du 2026-12-03).

- **DP19 (ex-Q1) — une clé d'API agit comme un comptable, jamais comme un administrateur**, même créée par un
  administrateur (F2). C'est la règle du code ailleurs (`require_not_pat`, D6 de la 22-4a ; `reassign_project_handler`),
  et elle protège d'une clé volée. Conséquence : une clé d'Admin en `read-write` ne corrige pas un prix.
- **DP20 (ex-Q2) — la variante simple.** Un comptable peut remplacer le prix du jour **seulement le jour de la création
  de l'article** (`created_at` de l'article, converti au jour de Zurich, égal à aujourd'hui) ; aucune lecture des
  factures. La conversion s'écrit **`kesh_core::horloge::jour_suisse(created_at.and_utc())`** : `created_at` est un
  `NaiveDateTime` en UTC (le pool force `time_zone = '+00:00'`), jamais `created_at.date()`. Défaut connu : si une
  facture validée du jour porte déjà le prix, un comptable peut encore le remplacer le jour même (la facture ne
  change pas) ; le lendemain, le verrou joue. Ce défaut connu est tracé : issue **#1855** (P4).
- **Q3 (borne de l'epic)** — tranchée par le découpage de l'Epic 70 du 2026-12-03 : « prix datés » (70-1a, 1c, 1b-1,
  1b-2, 70-5) reste l'Epic 70 ; les factures récurrentes passent à l'Epic 80 (voir le fichier d'epic).
- **DP21 (ex-Q4) — le changement du `PUT` est une simple correction**, annoncée ⚠️ en tête des notes de version, release
  `b` (la migration de la 70-1a), **sans `/api/v2`** (§ *Versions de l'API* : correction d'un comportement contraire au
  contrat que DP18 pose). La route des prix de la 70-1a n'est pas publiée ; le `PUT` est le seul geste de la 0.23.x touché.
- **DP22 (ex-Q5) — le `PUT` est atomique** (F4) : un refus du `PUT` pour le prix du jour **n'enregistre rien**, ni le
  nom ni les autres champs ni la `version`.
- **DP23 (ex-Q6) — la 70-1c part dans la même release que la 70-1b-1** : sans l'écran, un comptable verrait un 403 non
  géré (T0 a).

## Modules touchés

**Trois crates**, sous la borne de cinq : `kesh-api` (routes, erreurs, registre, documentation), `kesh-db` (dépôt
`products`, deux variantes de `DbError`) et `kesh-i18n` (les deux messages neufs, quatre locales). Aucun frontend
(l'écran est la 70-1b-1). **Aucune migration** (vérifié : la table et ses colonnes suffisent ; un refus ne s'écrit pas,
les gestes permis le sont déjà) ; `kesh_version_min_required` ne bouge pas.

## Le code actuel (lu à `597175828`, branche `epic/70-factures-recurrentes`)

- `crates/kesh-api/src/lib.rs` : `POST /api/v1/products/{id}/prices` et `DELETE …/prices/{price_id}` sont dans
  **`comptable_routes`** (l. 751-768, à relire au T0), à côté de `PUT /products/{id}`. `GET …/prices` est en lectures (Consultation).
- `routes/products.rs` : `add_product_price` (valide le prix, appelle `products::add_price`), `remove_product_price`,
  `update_product` (gardes d'archivage et de `version` du handler, puis `validate_revenue_account`, puis
  `products::update`).
- `kesh-db/.../products.rs` : `add_price` et `remove_price` verrouillent l'article par
  `lock_product_for_price_in_tx` (404, archivé, `version`), puis agissent ; `update` écrit, **sans condition de rôle**,
  `INSERT … ON DUPLICATE KEY UPDATE` à la date du jour quand le prix diffère du prix en vigueur.
- Rôles : `Role` est ordonné (`Consultation < Comptable < Admin`) ; `require_admin_role` + `require_not_pat` en
  `route_layer` sur `admin_routes` (ces deux couches ne s'appliquent qu'aux routes posées **avant** elles, `lib.rs`
  l. 590-612 environ, à relire au T0). Un refus de rôle rend `AppError::Forbidden` (403 `FORBIDDEN`).
- **Une clé d'API (PAT) porte le rôle de son créateur** (`CurrentUser.role = creator_role`, `auth/api_key.rs` l. 205) ;
  **mais aucune clé n'atteint une route d'administration** (`require_not_pat` : 403 `API_KEY_ADMIN_FORBIDDEN`, quel que
  soit le rôle du créateur, décision D6 de la 22-4a), et un geste réservé à l'Admin dans une route mixte se juge sur
  `role == Admin && api_key_id.is_none()` (précédent : `reassign_project_handler`, `may_acknowledge`).
- **Inventaire clos des sites d'écriture de l'historique des prix** (établi par `grep`, validation P1) :

  | Site | Situation |
  |---|---|
  | `create` (`products.rs` l. 377) | écrit l'entrée **du jour** : voir DP20 (le jour de la création, un comptable remplace) |
  | `update` (l. 707) | traité : F4, F6 |
  | `add_price` (l. 902) | traité : F3, F6 |
  | `remove_price` (l. 975) | traité : F1 |
  | restauration `backup.rs` l. 126, `full-import` | réservé à l'Admin et fermé aux clés : hors périmètre |
  | backfill `post_restore` | à l'import seulement |
  | `test_fixtures.rs` | tests seulement |

  Aucun outil MCP, aucune proposition d'agent ni `kesh-seed` n'écrit de prix. Appelants de `products::update` hors
  `routes/products.rs` : **trois** appels dans `kesh-db/tests/account_currency_repository.rs` (l. 1234, 1246, 1268),
  plus, dans le module de tests de `products.rs` (à partir de la l. 1034), **11** appels de `update` et **6** de
  `add_price`, soit **17** (les **2** de `remove_price` ne reçoivent pas `may_rewrite`). Ces 20 appels reçoivent
  `may_rewrite = true`.
- **Défaut connu #431 (ouvert)** : les cinq écritures du dépôt `products` (l. 390, 736, 813, 915, 986) écrivent l'audit
  par `NewAuditLogEntry::user(…)`, y compris pour une clé d'API ; `audit_acteur_garde.rs` (l. 348-356) les classe
  `User, AConvertir`. La conversion en `Acteur` est **hors périmètre** de cette fiche.

## Décisions de la fiche

- **F1 — `DELETE …/prices/{priceId}` passe en `admin_routes`** (au-dessus de la ligne des `route_layer`). Le chemin
  `/prices/{price_id}` est **propre au `DELETE`** : aucune fusion avec le `POST` (le précédent `DELETE /invoices/{id}`
  ne s'applique pas). Effet : un Comptable reçoit 403 `FORBIDDEN` ; **une clé d'API `read-write`, de n'importe quel
  créateur, reçoit 403 `API_KEY_ADMIN_FORBIDDEN`** — ce que le code fait déjà pour tout geste Admin d'une route
  d'administration (une clé `read` reçoit `API_KEY_READ_ONLY`, par le gate de portée, avant). La route n'a jamais été
  publiée (la 70-1a n'est pas dans `main`) : **aucune rupture**. *(DP19 pour la clé d'un Admin.)*
- **F2 — le droit se juge sur `may_rewrite = role == Admin && api_key_id.is_none()`** (précédent ci-dessus), calculé
  **dans le handler** pour les deux gestes à route partagée avec le Comptable (`POST …/prices`, `PUT /products/{id}`) et
  passé au dépôt, qui juge **dans la transaction**. *Motif : la règle suit la clé d'API comme le fait déjà le code (une
  clé n'est jamais « administrateur » pour un geste réservé). Cela se dit en tête du manuel d'intégration.* **DP19** : une clé créée par un Admin, en `read-write`, ne corrige donc pas un prix ; elle fait ce que fait
  un Comptable. **Concurrence** : le `PUT` ne prend pas de `FOR UPDATE` sur l'article (`update`, l. 629-653) ; la
  protection réelle est le `AND version = ?` de l'`UPDATE` (l. 683), et toute écriture de l'historique fait monter la
  `version`. `add_price` et `remove_price` verrouillent l'article (`lock_product_for_price_in_tx`) ; le contrôle de
  `update` se fait donc **dans la transaction, protégé par la `version`**, non « sous le verrou ».
- **F3 — `POST …/prices`, `validFrom` antérieure au jour de Zurich, par qui n'a pas `may_rewrite` : 403, code dédié
  `PRODUCT_PRICE_PAST_FORBIDDEN`** (nouvelle variante `DbError::ProductPricePastForbidden`). *Critère du 403 (M6)* : un
  geste permis à l'Administrateur et refusé au rôle donne 403, hors des états que F5 juge avant le droit (étapes 3 à 5 :
  introuvable, archivé, `version` périmée) ; le choix du code (403, non 409) ne dépend pas de l'état
  de l'article, l'ordre des contrôles étant celui de F5 ; le code existant
  rend 403 pour tout refus de rôle (`FORBIDDEN`, `API_KEY_*_FORBIDDEN`) et 409 pour un refus d'**état** que
  l'Administrateur subit aussi (`PRODUCT_PRICE_DATE_TAKEN`, `…LAST_ENTRY`, `ILLEGAL_STATE_TRANSITION`). Le code dédié
  (non le `FORBIDDEN` nu) dit **pourquoi** — la date, non le rôle de façon générale — à un client qui voit ses autres
  écritures réussir. Aujourd'hui exactement (`validFrom == jour`) n'est **pas** rétroactif : permis.
- **F4 — `PUT /products/{id}`, `unitPrice` différent du prix en vigueur aujourd'hui, par qui n'a pas `may_rewrite`**
  (le prix du jour étant celui que la règle de la 70-1a retient à `aujourd'hui`) :
  - **aucune entrée datée d'aujourd'hui n'existe** : comme aujourd'hui, une entrée est écrite à la date du jour ;
  - **une entrée datée d'aujourd'hui existe, et l'article n'a pas été créé aujourd'hui** (DP20) : 403
    **`PRODUCT_PRICE_TODAY_LOCKED`** (nouvelle variante `DbError::ProductPriceTodayLocked`), **rien n'est écrit** — ni
    le prix, ni le nom, ni la `version` : le `PUT` est atomique. Pour corriger, il faut un administrateur ; un prix à
    une date **future** s'ajoute par `POST …/prices` ;
  - **l'article a été créé aujourd'hui** (`created_at` converti au jour de Zurich = `aujourd'hui`) : le comptable
    remplace l'entrée du jour, comme en 0.23.0 (DP20) ;
  - un `PUT` dont `unitPrice` **égale** le prix du jour n'est jamais refusé pour ce motif (le no-op et les autres champs
    passent), **même si une entrée du jour existe** ;
  - pour l'Admin (JWT) : comportement **inchangé** (remplace l'entrée du jour).
  - **Changement de comportement pour un client jusqu'à la 0.23.x** (H2 de la validation P1). Jusqu'à la 0.23.x, `PUT
    /products/{id}` réécrit `unit_price` sans restriction, autant de fois qu'on veut dans la journée, pour tout rôle
    écrivant. Après la 70-1c, un Comptable ou une clé qui change le prix une seconde fois le même jour, sur un article
    créé un jour antérieur et qui porte déjà une entrée du jour, reçoit 403 `PRODUCT_PRICE_TODAY_LOCKED`. Ce n'est **pas un
    simple ajout de code d'erreur** : le geste « remplacer le prix du jour » réussissait ; il est désormais refusé. Le
    changement est annoncé **⚠️ en tête des notes de version** (la release est `b` de toute façon, par la migration de la
    70-1a), écrit au manuel (AC-8) et couvert par la matrice (AC-2). **Classement (DP21, décision du Project Lead)** : correction d'un comportement contraire au contrat que DP18 pose, annoncée ⚠️ en tête, `b`, sans nouvelle
    version de l'API (§ *Versions de l'API*). Le contrat publié de la 0.23.0 laissait pourtant ce geste libre : le
    classement est une décision, non un constat.
- **F5 — l'ordre des contrôles, écrit et testé** (le premier qui échoue répond), pour **chaque** geste :
  1. authentification (401) ; **rôle de la route** (403 `FORBIDDEN` ; 403 `API_KEY_READ_ONLY` pour une clé `read`, par
     le gate de portée, sur tout geste d'écriture ; 403 `API_KEY_ADMIN_FORBIDDEN` pour une clé `read-write` sur
     `DELETE`) ;
  2. forme de la requête (400/422 : `version` absente, `validFrom` illisible, prix hors bornes — comme aujourd'hui) ;
  3. article inconnu ou d'une autre société (404) ;
  4. article **archivé** (409 `ILLEGAL_STATE_TRANSITION`) ;
  5. **`version` périmée** (409 `OPTIMISTIC_LOCK_CONFLICT`) ;
  6. le contrôle de **date ou de droit** : `POST` → date passée (403 `PRODUCT_PRICE_PAST_FORBIDDEN`) ; `PUT` →
     entrée du jour (403 `PRODUCT_PRICE_TODAY_LOCKED`, jugé **après** la validation du compte de produit, qui reste
     celle de la 37-1 / 70-1a) ;
  7. l'effet : date déjà portée (409 `PRODUCT_PRICE_DATE_TAKEN`, `POST`) ; `DELETE` : `priceId` inconnu ou d'un autre
     article (404), dernière entrée (409 `PRODUCT_PRICE_LAST_ENTRY`).
  *Motif : un conflit réel (article archivé, `version` périmée) ne se masque pas derrière un refus de droit : le client
  l'apprend d'abord, relit, puis découvre le droit, au lieu de corriger une date qui n'est pas en cause. Le 404 passe en
  premier pour ne rien révéler d'une autre société.* **Conséquence assumée** : un `POST` sur une date passée déjà
  portée reçoit 403 (étape 6) et non 409 (étape 7) ; le droit passe avant la contrainte, et le comptable apprend moins
  qu'un 409 ne lui aurait dit.
- **F6 — le verrou du jour vit au dépôt** : `products::update(…, may_rewrite: bool)` et
  `products::add_price(…, may_rewrite: bool)` ; `update` **reçoit déjà `today`** (7 paramètres, `products.rs` l. 601) :
  avec `may_rewrite` il passe à 8 et déclenche `clippy::too_many_arguments` sous `-D warnings` : lui poser
  `#[allow(clippy::too_many_arguments)]`, comme `add_price` le porte déjà. Le handler `update_product` n'a pas à
  relire l'historique. Le dépôt lit l'historique **déjà lu** (`history_in_tx`) : « une entrée d'aujourd'hui existe »
  est `history.iter().any(|e| e.valid_from == today)` ; « l'article a été créé aujourd'hui » est
  **`kesh_core::horloge::jour_suisse(created_at.and_utc()) == today`** (fonction existante, `horloge.rs` l. 67 ;
  `kesh-db` dépend déjà de `kesh-core`, aucun crate de plus). **Place du contrôle dans `update`** : **après** le bloc
  `revenue_refusal` (jugé en transaction) et **avant** l'`UPDATE products`, donc après les gardes d'archivage et de
  `version`, et après le compte (F5).
- **F7 — l'audit** : un refus n'écrit rien (aucun `audit_log`) ; les gestes permis gardent leurs actions
  (`product.price_added`, `product.price_removed`, `product.updated` avec `priceEntry`), avec `actor_type = user` même
  pour une clé (défaut connu **#431**, hors périmètre). Le registre
  `audit_route_registry` ne change pas de classe : `DELETE` reste `Traced, SansEcritureAuJournal` (la ligne est déjà au
  registre ; la route change de groupe, non de nom) — à vérifier à l'exécution du test.

## Critères d'acceptation

1. **Routes** : `DELETE /api/v1/products/{id}/prices/{price_id}` est dans `admin_routes`, **au-dessus** de la ligne des
   `route_layer` (l'invariant que contrôle `admin_pat_denied_e2e`, qui s'étend à cette route) ; `POST …/prices` et
   `PUT /products/{id}` restent en `comptable_routes` ; `GET …/prices` reste lisible en `Consultation`.
2. **Matrice, rôle par rôle** (chaque case est un test, sur une société peuplée à l'horloge fixe) :

   | Geste | Consultation | Comptable | Admin (JWT) | Clé, créateur Comptable | Clé, créateur Admin |
   |---|---|---|---|---|---|
   | `POST` prix à la date du jour, libre | 403 `FORBIDDEN` | 201 | 201 | 201 | 201 |
   | `POST` prix futur, libre | 403 | 201 | 201 | 201 | 201 |
   | `POST` prix passé | 403 | 403 `PRODUCT_PRICE_PAST_FORBIDDEN` | 201 | 403 `PRODUCT_PRICE_PAST_FORBIDDEN` | 403 `PRODUCT_PRICE_PAST_FORBIDDEN` |
   | `POST` à une date déjà portée, **jour ou futur** | 403 | 409 `PRODUCT_PRICE_DATE_TAKEN` | 409 `PRODUCT_PRICE_DATE_TAKEN` | 409 `…DATE_TAKEN` | 409 `…DATE_TAKEN` |
   | `POST` à une date **passée** déjà portée | 403 | 403 `PRODUCT_PRICE_PAST_FORBIDDEN` | 409 `PRODUCT_PRICE_DATE_TAKEN` | 403 `PRODUCT_PRICE_PAST_FORBIDDEN` | 403 `PRODUCT_PRICE_PAST_FORBIDDEN` |
   | `PUT` avec nouveau prix, aucune entrée du jour | 403 | 200, entrée du jour écrite | 200 | 200 | 200 |
   | `PUT` avec nouveau prix, une entrée du jour existe, article **créé un jour antérieur** | 403 | 403 `PRODUCT_PRICE_TODAY_LOCKED`, **rien écrit** | 200, entrée du jour remplacée | 403 `PRODUCT_PRICE_TODAY_LOCKED` | 403 `PRODUCT_PRICE_TODAY_LOCKED` |
   | `POST /products` puis `PUT` nouveau prix, **même jour** (article créé aujourd'hui ; DP20) | 403 | 200, entrée du jour remplacée | 200 | 200 | 200 |
   | `PUT` sans changer le prix (une entrée du jour existe) | 403 | 200 | 200 | 200 | 200 |
   | `PUT` avec nouveau prix, **prix futur existant, aucune entrée du jour** (montage : **fixture SQL**, voir ci-dessous) | 403 | 200, entrée du jour écrite | 200 | 200 | 200 |
   | `DELETE` d'une entrée | 403 | 403 `FORBIDDEN` | 200 | 403 `API_KEY_ADMIN_FORBIDDEN` | 403 `API_KEY_ADMIN_FORBIDDEN` |

   **Montage de `created_at` (DP20)** : l'horloge est fixe, mais `products.created_at` est posé par MariaDB à l'heure
   **réelle** (`DEFAULT CURRENT_TIMESTAMP(3)`). Les tests (e2e et dépôt) **posent donc `created_at` par SQL**
   (`UPDATE products SET created_at = ?`, UTC) : pour « créé aujourd'hui », à l'instant de l'horloge fixée ; pour
   « créé un jour antérieur », à une veille. **Tout cas où le verrou du jour doit mordre (ou mordrait sous mutation :
   M7, M13) pose `created_at` à une veille**, jamais au `created_at` réel (le jour fixé est le 2026-06-15, le
   `created_at` réel est d'un autre jour par hasard). Poser l'horloge à l'heure réelle est interdit (`date_du_jour_garde.rs`,
   instable à minuit de Zurich). La ligne « `POST /products` puis `PUT` même jour » se monte ainsi : création, puis
   `UPDATE` de `created_at` à l'instant fixé. **La ligne « prix futur existant, aucune entrée du jour »** (M13) se monte
   par **fixture SQL**, non par l'horloge (fixe pour tout le serveur, elle ne peut produire le cas) : créer l'article,
   ajouter l'entrée future, `UPDATE product_prices SET valid_from = <veille>` sur l'entrée de création, et
   `created_at` posé à une veille.
   *(Une clé `read` reçoit `API_KEY_READ_ONLY` sur tout geste d'écriture, dont le `DELETE` : une case de plus, F5
   étape 1.)* Chaque refus **n'écrit rien** : `version` de l'article, **nom et autres champs du corps du `PUT`**, historique et `audit_log` relus identiques ;
   chaque geste permis écrit son audit (`product.price_added`, `product.price_removed`, `product.updated`),
   **`actor_type = user` pour une clé** (défaut connu **#431**, hors périmètre : la conversion des écritures du dépôt
   `products` en `Acteur` est une autre story ; `audit_acteur_garde.rs` les classe `User, AConvertir`).
3. **Le jour de Zurich** : horloge arrêtée à **23:30 UTC** le jour *J* (soit 00:30 le jour *J*+1 à Zurich, en hiver) —
   `validFrom = J` est **passé** (refusé au Comptable), `validFrom = J+1` est **le jour** (permis) ; un second test, à
   l'heure d'été (22:30 UTC, 00:30 Zurich), pose la même frontière. **Dates fixées** : *J* = **2026-01-15** en hiver et
   **2026-06-15** en été, loin des deux changements d'heure (fin mars, fin octobre). *(Mutation : le jour pris à `horloge.maintenant().date_naive()`, le jour UTC, au lieu de `aujourd_hui()`.)* **Étendu au `PUT`** (qui a son propre site
   `state.horloge.aujourd_hui()`, `routes/products.rs` l. 713) : horloge à 23:30 UTC le jour *J*, entrée datée *J*+1
   (le jour de Zurich), article créé la veille (`created_at` posé par SQL à *J*−1 à 12:00 UTC, soit le jour *J*−1 à
   Zurich), nouveau prix par un Comptable → `PRODUCT_PRICE_TODAY_LOCKED` ; et la même frontière à l'heure d'été
   (22:30 UTC). **Frontière de `created_at` (M15)**, quatre cas ; Zurich = UTC+1 en hiver, UTC+2 en été :

   | Saison | Horloge (UTC) | `created_at` (UTC) | Jour de Zurich de `created_at` | Attendu du Comptable (`PUT`, nouveau prix, entrée du jour) |
   |---|---|---|---|---|
   | Hiver | 23:30, jour *J* | 23:15, jour *J* | *J*+1 à 00:15, **aujourd'hui** | 200 (remplace) ; **tue M15** |
   | Hiver | 23:30, jour *J* | 22:45, jour *J* | *J* à 23:45, **hier** | 403 `PRODUCT_PRICE_TODAY_LOCKED` |
   | Été | 22:30, jour *J* | 22:15, jour *J* | *J*+1 à 00:15, **aujourd'hui** | 200 (remplace) ; **tue M15** |
   | Été | 22:30, jour *J* | 21:45, jour *J* | *J* à 23:45, **hier** | 403 `PRODUCT_PRICE_TODAY_LOCKED` |

   Les deux cas à 200 tuent M15 (le jour UTC de `created_at` est *J*, l'horloge est au *J*+1 de Zurich : la mutation
   répond 403). Les deux cas à 403 fixent la borne basse et ne tuent pas M15.
4. **Ordre des contrôles** (F5), **un test par paire** qui se disputent, chacun prouvant le premier refus par son code :
   Comptable + article d'une autre société + date passée → 404 ; archivé + date passée → 409
   `ILLEGAL_STATE_TRANSITION` ; `version` périmée + date passée → 409 `OPTIMISTIC_LOCK_CONFLICT` ; `PUT` entrée du jour
   + compte de produit invalide → l'erreur de compte (`PRODUCT_REVENUE_ACCOUNT_INVALID`) ; `PUT` entrée du jour +
   `version` périmée → `OPTIMISTIC_LOCK_CONFLICT` ; `DELETE` par un Comptable d'un `priceId` inexistant → 403 (non 404) ;
   `POST` Comptable date passée **déjà portée** → 403 (le droit passe avant la contrainte) ; `POST` Admin date passée
   déjà portée → 409 `PRODUCT_PRICE_DATE_TAKEN`.
5. **Dépôt** (`kesh-db`, tests d'intégration) : `add_price(…, may_rewrite = false)` refuse la date passée **sous le
   verrou** et ne laisse ni ligne ni `version` bumpée ; `update(…, may_rewrite = false)` refuse le remplacement du jour
   (`DbError::ProductPriceTodayLocked`, code `PRODUCT_PRICE_TODAY_LOCKED`) et rend l'article intact, sauf pour un
   article créé le jour même (DP20) ; **paires de dépôt pour `update(may_rewrite = false)`** (le handler garde
   l'archivage et la `version` avant le dépôt : ces tests seuls prouvent l'ordre du dépôt) : article archivé + entrée
   du jour → l'erreur d'archivage ; `version` périmée + entrée du jour → `OptimisticLockConflict` ; compte de
   produit refusé en transaction (`revenue_refusal`) + entrée du jour → l'erreur de compte ; `created_at` posé par
   SQL (voir AC-2) ; `may_rewrite = true` : comportement inchangé (les tests de la 70-1a passent sans
   retouche autre que le paramètre). **Tous les appels de `update` et `add_price`** de l'inventaire (« Le code actuel » :
   3 `update` dans `account_currency_repository.rs` ; 11 `update` et 6 `add_price`, soit 17, dans le module de tests de
   `products.rs` : 20 en tout) reçoivent `true` ; les 2 `remove_price` n'ont pas ce paramètre.
6. **Erreurs** : `DbError::ProductPricePastForbidden` → 403 `PRODUCT_PRICE_PAST_FORBIDDEN` ;
   `DbError::ProductPriceTodayLocked` → **403** `PRODUCT_PRICE_TODAY_LOCKED`, sur le patron de `ProductPriceLastEntry`
   (`kesh-db/src/errors.rs` : variante et code ; `kesh-api/src/errors.rs` : réponse ; garde des codes d'erreur de la
   suite, si elle s'applique — à lire au T0). Messages `error-product-price-past-forbidden` et
   `error-product-price-today-locked` **dans les quatre locales**, qui disent le **geste permis** : « Seul un
   administrateur connecté (pas une clé d'API) ajoute un prix daté d'une date passée. Vous pouvez ajouter un prix à
   partir d'aujourd'hui. » ; « Un prix est déjà fixé pour aujourd'hui. Seul un administrateur connecté (pas une clé
   d'API) le remplace ; vous pouvez ajouter un prix à une date future. ». **Message existant à réécrire**
   (`error-product-price-date-taken`, 409) : il dit « retirez ce prix, puis ajoutez-en un autre », geste que ni un
   comptable ni une clé ne peuvent plus faire, et l'Administrateur reçoit aussi ce 409. Le réécrire par **un texte
   valable pour les deux rôles** : « Cet article a déjà un prix à cette date. Choisissez une autre date ; seul un
   administrateur connecté corrige un prix déjà saisi. » (équivalent dans les trois autres langues), **dans les quatre
   locales** (`messages.ftl` fr l. 609, it, en, de l. 615) **et le repli Rust de `errors.rs`** (l. 5475-5476 ; G9 :
   égal au fr-CH). **Gardes** : `parity_between_locales` (`kesh-i18n/src/loader.rs` l. 854) ne contrôle que la
   **présence** des clés, non leur texte ; G9 (`les_replis_rust_suivent_le_catalogue`, `textes_coherents.rs`
   l. 752) est une **table fermée** de clés par fichier (entrée `errors.rs`, l. 804 et suivantes) où aucune clé
   `error-product-price-*` ne figure : **ajouter à cette entrée** `error-product-price-past-forbidden`,
   `error-product-price-today-locked` et `error-product-price-date-taken` (une occurrence chacune), pour que les trois
   replis soient comparés au catalogue fr-CH. **Grep de l'ancien texte** dans les quatre locales et le repli, vide
   après le patch : `retirez ce prix`, `rimuovete`, `entfernen Sie`, `remove that price` (à ajuster à la lettre de
   chaque `.ftl` lu). Le garde i18n de la 70-1a ne couvre que `product-type-*` et ne s'applique pas.
7. **Registre d'audit et gardes existantes** : `audit_route_registry` toujours vert (la ligne `delete
   products::remove_product_price` ne change pas). **Trois fichiers, gestes attendus** (validation P1, M2) :
   - `idor_multi_tenant_e2e.rs` l. 497-509 : bob est Comptable (rôle par défaut, l. 121) et attend 404 sur le `DELETE` ;
     il recevra 403, le test rougit. **Ne pas se contenter d'attendre 403** (la couverture anti-IDOR du `DELETE`
     disparaîtrait) : créer un **Admin de la société B** et garder l'attente 404 ;
   - `admin_pat_denied_e2e.rs` : ajouter le couple de la route à `ADMIN_COUPLES` ; corriger le décompte « 57
     constructeurs » (écrit aux l. 46 et 808, en commentaire, et dans `ADMIN_COUPLES`) ; le compteur
     `(reached_layer, stopped_by_scope)` du test read-only gagne 1 côté **`stopped_by_scope`** (le `DELETE` n'est pas un
     `GET`, le gate de portée l'arrête) ;
   - `audit_acteur_garde.rs` l. 354 : `remove_price` passe de `AConvertir` à `AdminSansCle`, avec sa liste de
     références : **deux entrées de `REFERENCES`** à écrire — `products::remove_price`, avec sa référence dans
     `routes/products.rs` (`remove_product_price`, 1), et `routes::products::remove_product_price` avec
     `(LIB, ROUTEUR, 1)` ; les quatre autres écritures restent `AConvertir` (#431).
   Constat au Change Log, ligne lue citée.
8. **Documentation** (règle du 2026-12-01 : toute règle visible est écrite) :
   - `docs/api-external.md` § « Articles — prix datés et type » : le tableau de DP18 ; sous « Ajouter un prix daté »,
     le refus 403 `PRODUCT_PRICE_PAST_FORBIDDEN` et la date du jour **de Zurich** ; sous « Retirer un prix daté », « réservé
     à l'administrateur ; une clé d'API `read-write` n'y accède pas (`API_KEY_ADMIN_FORBIDDEN`), une clé `read` reçoit
     `API_KEY_READ_ONLY` » ; sous « Le prix dans `PUT` », le 403 `PRODUCT_PRICE_TODAY_LOCKED`, le cas de l'article créé
     aujourd'hui (DP20) et le texte « un administrateur remplace le prix du jour ; un comptable ajoute » ; une phrase
     **claire pour les clés** : « une clé d'API se comporte comme un comptable, même créée par un administrateur » (F2,
     DP19) ; **l'ordre des contrôles** (F5) ; les deux lignes du tableau des codes d'erreur
     (l. 1705-1706 environ) ; le paragraphe de compatibilité : **changement de comportement pour un client jusqu'à la 0.23.x**
     (F4 : le remplacement du prix du jour, libre jusqu'à la 0.23.x, est refusé au non-administrateur) ; **deux sites
     supplémentaires** : le tableau des ressources (l. 236), qui range `DELETE /products/{id}/prices/{priceId}` parmi
     les gestes d'une clé `read-write` — faux après la 70-1c — et la l. 1482 (« Les dates sont libres, passées comme
     futures ») ; **sites de la validation P2 (M1, M2)** : l. 1469 (« changement additif » devient faux) ; l. 1484
     (« Pour corriger une entrée, on la retire puis on en ajoute une autre ») et l. 1705 (« Pour corriger un prix,
     retirer l'entrée puis en ajouter une »), qui disent le geste que le comptable n'a plus ; l. 1495 (« (ou remplace
     celle du jour, s'il y en a une) », à conditionner au rôle) ; **§4 (l. 76 à 88)** : « la permission effective est
     l'intersection du rôle du créateur et de la portée » : DP19 y fait exception pour deux gestes, à marquer ⚠️ comme
     pour `/profile/mode` (précédent : l. 768, `PROJECT_REASSIGNMENT_..._ADMIN_ONLY`).
   - **Manuel d'administration FR, sites supplémentaires** : `admin-manual.tex` l. 3691, § « Les prix datés des
     articles, pour les intégrations » (il dit que les prix « s'ajoutent et se retirent » et que le `PUT` « remplace
     celle du jour » : à réécrire selon DP18 à DP20) ; l. 3667, la liste des routes d'administration fermées aux
     clés, qui doit nommer le retrait d'un prix.
   - **Grep de la valeur au T5**, sur `docs/` et les `.ftl` : `corrig`, `remplace celle du jour`, `se retirent`,
     `additif`, `retire`, `libres`, `ou passé` ; chaque occurrence traitée ou justifiée. **Sites de la validation P3
     (L4)** : `api-external.md` l. 1495 et `admin-manual.tex` l. 3691 disent « un prix futur ou passé se saisit par la
     route des prix datés » : la date passée est désormais réservée à l'administrateur, à réécrire.
   - **Manuel de l'utilisateur FR** (`docs/manual/fr/user-manual.tex`, sous-section du catalogue, **hors** de ce que
     la 70-1b-1 écrit pour l'écran, sous un `\paragraph{Qui peut modifier les prix.}` ; style du guide : **phrases de
     25 mots au plus, aucune mention de version**) : « Un comptable ajoute un prix à partir d'aujourd'hui, ou à une date
     future. Il ne peut pas ajouter un prix à une date passée. Il ne peut pas remplacer le prix déjà fixé pour aujourd'hui,
     sauf le jour où l'article a été créé. Il ne peut pas retirer un prix de l'historique. Ces trois gestes sont réservés à l'administrateur. Un
     administrateur corrige ainsi une erreur de saisie. » (les trois gestes : date passée, remplacement du prix du
     jour hors jour de création, retrait) ;
     **un refus du `PUT` n'enregistre rien, nom compris** (atomicité, F4) ; le refus du comptable et sa cause ; que la facture déjà émise
     ne change jamais ; que la **clé d'API** d'un administrateur se comporte comme un comptable ; que « aujourd'hui » est
     le **jour civil en Suisse** ; **le cas de l'article créé aujourd'hui** (son prix du jour reste remplaçable par un
     comptable le jour même, DP20) ; **un prix futur saisi par erreur ne se corrige que par un administrateur** (DP18 :
     le comptable ne remplace ni ne retire) ; **la limite connue** (#1855), en 25 mots au plus et sans numéro d'issue :
     « Le jour de la création, un comptable peut encore remplacer un prix déjà porté par une facture validée du jour. »
     L'écran lui-même
     (boutons masqués ou grisés, messages) est écrit par la **70-1b-1**, qui renvoie à ce paragraphe.
   - **Manuel d'administration FR** : le tableau des rôles (l. 1780-1781) énumère les gestes du Comptable : **la phrase
     à ajouter**, au Comptable : « ajout de prix datés à partir d'aujourd'hui (le retrait, le rétroactif et le
     remplacement du prix du jour, hors jour de création, restent à l'Admin) ». Pas de PDF commité (§ *Fusions et fichiers communs*).
   - **Notes de version** (ci-dessous).
9. **Mutations** : chacune verte → rouge, journalisée dans `kesh-gate-logs/70-1c/` :
   | # | Mutation | Test qui doit rougir |
   |---|---|---|
   | M1 | le contrôle de date passée retiré de `add_price` | `POST` passé par un Comptable (matrice) |
   | M2 | `valid_from < today` devenu `<=` | `POST` à la date du jour par un Comptable → 201 attendu |
   | M3 | `may_rewrite` calculé `role >= Comptable` | `POST` passé, `PUT` verrouillé |
   | M4 | `may_rewrite` calculé sans `api_key_id.is_none()` | clé créée par un Admin, `POST` passé et `PUT` |
   | M5 | le `DELETE` remis en `comptable_routes` | `DELETE` par un Comptable → 403 attendu |
   | M6 | le contrôle de date placé avant l'archivage et la `version` | paires de l'AC-4 pour `add_price` ; pour `update`, les **paires de dépôt** de l'AC-5 (le handler garde l'archivage et la `version` avant le dépôt : les paires de l'AC-4 ne suffisent pas) |
   | M7 | le verrou du jour testé hors du `if changes.unit_price != price_before` | `PUT` qui change **le nom** avec **le même prix**, une entrée du jour existante, par un Comptable → 200 attendu (un `PUT` à corps identique est un no-op : `is_no_op_change`, l. 661, répond avant tout verrou, la mutation y survivrait) |
   | M8 | le verrou du jour jugé sur le rôle de la route et non `may_rewrite` | Admin, remplacement du jour |
   | M9 | le jour pris à `horloge.maintenant().date_naive()` (jour UTC), **appliquée à chacun des deux sites** : `POST` et `PUT` (`routes/products.rs` l. 713) | frontières de Zurich (AC-3, `POST` et `PUT`) |
   | M10 | le refus du `PUT` écrit le nom **et commite** avant de refuser (écriture partielle) | « rien n'est écrit ». *(Une erreur rendue sans `commit` détruit la transaction : la variante « sans commit » est équivalente et n'est pas retenue.)* |
   | M11 | le `DELETE` remis en `comptable_routes`, avec un contrôle de handler `role == Admin` **sans** `api_key_id.is_none()` (distincte de M5) | clé créée par un Admin, `DELETE` → 403 `API_KEY_ADMIN_FORBIDDEN` attendu |
   | M12 | le verrou du jour retiré de `update` | `PUT` nouveau prix, entrée du jour, article ancien, Comptable → 403 attendu |
   | M13 | `e.valid_from == today` devenu `>=` (une entrée future compte comme entrée du jour) | `PUT`, prix futur existant et aucune entrée du jour, Comptable → 200 attendu |
   | M14 | l'exception « article créé aujourd'hui » (DP20) retirée | `POST /products` puis `PUT`, même jour (`created_at` posé par SQL à l'instant fixé), Comptable → 200 attendu |
   | M15 | `created_at.date()` (jour UTC) au lieu de `jour_suisse(created_at.and_utc())` | les deux cas à **200** de la frontière de `created_at` (AC-3, hiver et été) : seuls ils tuent M15 ; les deux cas à 403 fixent la borne basse |
10. **Gates** : `scripts/test-fast.sh` puis `scripts/gate-ci.sh` verts au dernier commit de code (exception
    `kesh-db` : tout patch du dépôt passe le gate complet) ; frontend non touché (`npm run check`/`build` non requis) ;
    **E2E complet** en local avant tout `git push` de code, « vert » = seulement les échecs attendus ; aucun scénario
    Playwright ne crée de prix rétroactif par un comptable (grep au T0 : `products*.spec.ts`).

## Tests d'intégration (rouges d'abord)

- Nouveau fichier `crates/kesh-api/tests/products_price_rights_e2e.rs`, sur le montage de
  `products_dated_prices_e2e.rs` (serveur de test, `HorlogeFixe`) **paramétré par l'horloge** et par un **login par
  rôle** : un Comptable et un Consultation créés par `users::create` (patron de `rbac_e2e.rs`) ; **une clé d'API par
  créateur** (patron de `api_keys_e2e.rs`, `read-write`). Le montage commun (`spawn_app`, `TestApp`) s'extrait plutôt
  que de se copier si la place le permet (DRY) — décision du développeur, au Change Log.
- Un test **par case de la matrice** (AC-2), un par paire de l'AC-4, ceux de Zurich (AC-3, `POST`, `PUT` et
  frontière de `created_at`). `created_at` se pose par SQL (AC-2), jamais par l'horloge réelle.
- `crates/kesh-db/tests/` (ou le module de tests du dépôt) : les cas de l'AC-5, sous verrou.
- Les tests de la 70-1a restent verts ; leur appel `add_price`/`update` reçoit `may_rewrite = true`.

## Tâches / sous-tâches

- [x] **T0 — reprise** : `git fetch` ; **relire DP19 et DP20 (réponses du Project Lead du 2026-12-03)** ; relire l'état de
      `products.rs` (handlers et dépôt), **`idor_multi_tenant_e2e.rs`, `admin_pat_denied_e2e.rs`,
      `audit_acteur_garde.rs`** (gestes de l'AC-7), `audit_route_registry`, la garde des codes d'erreur, le chapitre des
      rôles du manuel d'administration, `products*.spec.ts` (AC-7, AC-8, AC-10) ; relire l'inventaire des sites
      d'écriture (« Le code actuel ») ; vérifier **aucune migration** (`ls
      crates/kesh-db/migrations/*.sql | wc -l` inchangé) ; **défaut connu de DP20 : issue #1855 (P4)**, à citer à la
      clôture de la fiche et dans le Dev Agent Record ; **recouvrements** : voir la section ci-dessous ; Change Log.
      **Constats de la validation P2, à relire** : (a) **la 70-1c ne sort pas sans la 70-1b-1** : elles partent dans
      la **même release** (l'écran de la 0.23.0 envoie un `PUT` avec `unitPrice` à chaque enregistrement : sans
      la 70-1b-1, un comptable verrait un 403 non géré) ; (b) **`created_at` à la restauration et à l'import
      complet** — vérifié au code à la rédaction : `restore_tables_in_tx` (`backup.rs`) insère les colonnes du
      manifeste telles qu'exportées, `created_at` compris (seul `audit_log` écarte `id`) ; le backfill de
      `post_restore` n'écrit l'entrée d'historique que pour un article **sans** historique, à `DATE(created_at)`.
      L'import conserve donc `created_at` : DP20 ne s'ouvre pas à tous les articles le jour d'un import ; **à
      reconfirmer au T0** si `backup.rs` a changé ; (c) la ligne `70-1c` de `sprint-status.yaml` (l. 1441) : P1, P2 et P3 faites
      et remédiées (mise à jour faite à la remédiation P3) ; (d) les numéros de ligne cités
      se relisent (`lib.rs`, `products.rs`, `api-external.md`, `.tex`).
- [x] T1 — tests rouges (AC-2 à AC-5) ; commit et push de la branche.
- [x] T2 — `kesh-db` : variantes d'erreur, `may_rewrite` dans `add_price` et `update` (AC-5, AC-6).
- [x] T3 — `kesh-api` : `DELETE` en `admin_routes`, handlers, correspondance des erreurs, messages dans les quatre
      locales (AC-1, AC-6, AC-7).
- [x] T4 — mutations (AC-9).
- [x] T5 — documentation (AC-8), notes de version.
- [ ] T6 — gates et E2E (AC-10) : **gate ciblé fait** (voir le Dev Agent Record) ; `test-fast`, `gate-ci` et E2E complet **non lancés** (sur idefix, après la release, consigne de l'orchestrateur).

## Dev Notes

- Worktree et base propres au développeur (`docs/agents-orchestration.md`) ; ne pas redémarrer le conteneur MariaDB.
- **Un LOW se corrige dans la story** (CLAUDE.md) ; un défaut propre à la 70-1a trouvé en chemin se corrige ici s'il
  tient dans les mêmes fichiers, sinon en issue.
- Le dépôt compare `valid_from` (NaiveDate) à `today` (NaiveDate de Zurich, passé par le handler) : **jamais** de lecture
  d'horloge dans le dépôt.

## Recouvrements et dépendances (T0 à confirmer)

- **70-1b-1** (dépend de la 70-1c) : son AC « Droits (DP13) » ne distingue que `Consultation` de `Comptable`/`Admin` ;
  elle devra, selon DP18, **masquer ou désactiver** pour un Comptable « Retirer » et le geste « remplacer le prix du
  jour », et **refuser côté écran** une date passée avec le message de la 70-1c ; elle rend le code
  `PRODUCT_PRICE_PAST_FORBIDDEN` / `PRODUCT_PRICE_TODAY_LOCKED` par le message du serveur. **La fiche 70-1b-1 n'est pas
  modifiée par cette fiche** (consigne) ; son orchestrateur la reprendra. **Exigences à lui transmettre** (P2, L6) :
  masquer ou désactiver « Retirer » pour un comptable, et le remplacement du prix du jour (sauf article créé
  aujourd'hui) ; refuser côté écran une date passée ; rendre les deux codes 403 par le message du serveur ;
  `createdAt` est un `NaiveDateTime` UTC **sans suffixe `Z`** dans `ProductResponse` : l'écran le convertit en jour
  de Zurich, non en jour du navigateur (DP20) ; les scénarios Playwright des deux fiches jouent un **comptable**.
  **La 70-1c ne sort pas sans la 70-1b-1** (même release).
- **70-1b-1, à reprendre** : quand l'écran du retrait existe, remettre ce geste dans la liste de `api-external.md` §4
  (« ces opérations se font dans l'interface web »), d'où la 70-1c l'a retiré (le retrait n'a pas d'écran avant elle).
- **70-1b-2** : lit les prix, n'en écrit aucun : aucun effet.
- **Epics 71 et 73** : ils touchent `errors.rs`, `lib.rs` et `api-external.md` (recouvrements de **texte**
  seulement, à résoudre par le second arrivé, en gardant les deux côtés) ; **à reconfirmer** au T0.
- **Epic 74 (Beat)** : sa story 74-4 (bulle « partout où un compte s'affiche », #1852) touche l'écran du catalogue et
  la fiche de l'article, pas `kesh-api` ni `products.rs` : **aucun recouvrement côté serveur** avec la 70-1c ; il joue
  contre la 70-1b-1 (déjà déclaré à sa fiche). À reconfirmer au T0 sur `origin/epic/74-*`.
- **Epic 79** : `origin/epic/79-corrections-1211` existe mais ne touche **aucun fichier** de la 70-1c (validation P1) ;
  à reconfirmer au T0.
- **Dépendance** : 70-1a (`product_prices`, routes) ; la 70-1c n'a pas besoin de la 70-2.

## Notes de version

*(À reprendre au CHANGELOG à l'intégration.)*

- ⚠️ **Changement de comportement (en tête des notes de version).** Jusqu'à la 0.23.x, un comptable ou une clé d'API réécrit
  le prix d'un article autant de fois qu'il veut dans la journée par `PUT /products/{id}`. Désormais, le prix déjà
  fixé pour aujourd'hui ne se remplace plus que par un administrateur connecté (le jour de la création de l'article
  excepté) : un second changement de prix le même jour reçoit `403 PRODUCT_PRICE_TODAY_LOCKED`. Le
  comptable ajoute un prix à une date future.
- Les **prix d'un article** ne se réécrivent plus que par un administrateur. Un comptable **ajoute** un prix à partir
  d'aujourd'hui ou à une date future ; il ne peut ni ajouter un prix à une date passée, ni remplacer le prix déjà fixé
  pour aujourd'hui (sauf le jour de la création de l'article), ni retirer un prix de l'historique. Un administrateur
  peut tout cela.
- API : `POST /products/{id}/prices` refuse une date passée à un non-administrateur (`403
  PRODUCT_PRICE_PAST_FORBIDDEN`) ; `PUT /products/{id}` refuse le remplacement du prix du jour à un non-administrateur
  (`403 PRODUCT_PRICE_TODAY_LOCKED`) ; `DELETE /products/{id}/prices/{priceId}` est réservé à l'administrateur. Une
  **clé d'API** se comporte comme un comptable, même créée par un administrateur. Deux codes
  d'erreur neufs ; **aucune route ni aucun champ ne change**, mais le refus du `PUT` change un comportement jusqu'à la 0.23.x
  (voir ⚠️).

## Dev Agent Record

Développement du 2026-12-04, modèle Opus 5.5, worktree `kesh-70-1c`, base `kesh_701c` (voie 1), journaux dans
`kesh-gate-logs/s701c/`. Ressources bornées : `station-place nice -n 19 scripts/mem-guard.sh`, `CARGO_BUILD_JOBS=2`, un seul
build lourd à la fois. **Ni `test-fast`, ni `gate-ci`, ni E2E Playwright** (consigne de l'orchestrateur : ils viennent sur
idefix après la release) ; ce que la fiche exige là est **non lancé**.

### T0 (reprise)
- `git fetch` : `origin/epic/70-factures-recurrentes` à `ad84bc4a2`. Migrations : `ls crates/kesh-db/migrations/*.sql | wc -l` = **100**, inchangé (aucune migration ajoutée).
- `backup.rs` conserve `created_at` (colonnes du manifeste telles qu'exportées) : DP20 ne s'ouvre pas à tous les articles le jour d'un import (constat de la fiche reconduit ; non rejoué).
- Playwright : `grep -n "prices\|validFrom" frontend/tests/e2e/products*.spec.ts` rend **vide** : aucun scénario ne crée de prix rétroactif.
- Recouvrements, `git diff --name-only origin/epic/70-…...origin/epic/<n>` sur les fichiers de la 70-1c : 71 (`errors.rs`, `lib.rs`, `textes_coherents.rs`, quatre `.ftl`, `api-external.md`, deux `.tex`), 73 (`lib.rs`, quatre `.ftl`, `api-external.md`, `user-manual.tex`), 75 (quatre `.ftl`, `api-external.md`, `user-manual.tex`), 76 (`textes_coherents.rs`, `api-external.md`, deux `.tex`) : **recouvrements de texte seulement**, aucun ne touche `products.rs` (routes ou dépôt) ; 72 et 79 : aucun fichier commun. `origin/epic/74-*` n'existe pas encore (rien à confirmer).
- Défaut connu de DP20 : **#1855** (P4) ; défaut connu #431 (audit `actor_type = user` pour une clé), inchangé.

### T1 : tests rouges (vus rouges)
- Montage : `crates/kesh-api/tests/products_price_rights_e2e.rs` (**28 tests**), serveur de test paramétré par l'horloge (`common::horloge::avec_horloge`), cinq acteurs (Consultation, Comptable, Admin JWT, clé d'un Comptable, clé d'un Admin) et une clé `read` ; `created_at` posé par SQL. Le montage n'est pas extrait en `common` : les deux fichiers voisins (`products_dated_prices_e2e.rs`, `api_keys_e2e.rs`) ont des `TestApp` différents ; décision du développeur, à reprendre si une troisième suite s'en sert (DRY).
- Dépôt : 8 tests ajoutés au module de `products.rs`, 1 à `account_currency_repository.rs` (paire du compte refusé avant le verrou du jour).
- Échafaudage nécessaire pour que le rouge soit **de comportement** et non de compilation (commit `f6cde1bc3`) : paramètre `may_rewrite` accepté et ignoré, deux variantes de `DbError`, correspondance 403, `DELETE` encore en `comptable_routes`.
- Rouge 1, `red-1-artefact-config.log` : **35 échecs sur 175**, dont 22 de l'e2e à cause d'un défaut de mon montage (`rate_limit_max_attempts` à 1000, borne 100 : « artefact », corrigé) ; les 4 tests de dépôt rouges (`add_price_refuse_une_date_passee_sans_droit`, `add_price_sans_droit_jour_et_futur_permis_passe_porte_refuse`, `update_refuse_le_remplacement_du_jour_sans_droit`, `update_article_cree_aujourdhui_remplacable_frontiere_de_zurich`) et les trois gardes (`admin_pat_denied_e2e` : `every_admin_couple_denies_a_read_write_pat`, `block_declares_exactly_the_listed_couples` ; `idor_multi_tenant_e2e::idor_products_cross_company_returns_404`) sont des rouges valides.
- Rouge 2, `red-2-e2e.log` (montage corrigé) : **13 échecs sur 28** (`28 tests run: 15 passed, 13 failed`). Les 15 verts d'alors sont les cases que le code actuel tient déjà (cases « permises », ordre des 404, 409) : ils gardent les mutations M2, M6, M7, M13, M14. Un test d'e2e (`matrice_put_sans_changer_le_prix`) était faux (même nom, no-op) : corrigé avant le vert (le nom change : « (modifié) »).
- Commit `f6cde1bc3`, poussé.

### T2, T3, T5 : le correctif
- `kesh-db` (`repositories/products.rs`) : `add_price(…, may_rewrite)` refuse `valid_from < today` sous le verrou, après `lock_product_for_price_in_tx` (F5 : 404, archivé, `version` avant le droit), avant l'`INSERT` ; `update(…, may_rewrite)` (`#[allow(clippy::too_many_arguments)]`) refuse le remplacement du prix du jour **après** le bloc `revenue_refusal` et **avant** l'`UPDATE products` : `!may_rewrite && unit_price != price_before && history_before.any(valid_from == today) && jour_suisse(created_at.and_utc()) != today`. Un refus fait `rollback` : rien n'est écrit, nom compris (DP22). Les **20** appels existants (3 + 11 + 6) reçoivent `true` ; relevé par script, recompté : 17 dans `products.rs`, 3 dans `account_currency_repository.rs`.
- `kesh-db/src/errors.rs` : `ProductPricePastForbidden` et `ProductPriceTodayLocked` (codes `PRODUCT_PRICE_PAST_FORBIDDEN`, `PRODUCT_PRICE_TODAY_LOCKED`).
- `kesh-api` : `may_rewrite_prices` = `role == Admin && api_key_id.is_none()` (calculé dans le handler, F2/DP19) ; `DELETE …/prices/{price_id}` passe en `admin_routes`, au-dessus des `route_layer` (F1) ; `errors.rs` : 403 pour les deux variantes, repli Rust égal au fr-CH, repli de `error-product-price-date-taken` réécrit.
- i18n : `error-product-price-past-forbidden`, `error-product-price-today-locked` (nouveaux) et `error-product-price-date-taken` (réécrit) dans les **quatre locales** ; grep des anciens textes (`retirez ce prix`, `rimuovete ce prix`…, `remove that price`, `entfernen Sie diesen Preis`) **vide** après le patch ; G9 (`les_replis_rust_suivent_le_catalogue`) : trois clés ajoutées à l'entrée `errors.rs`.
- Gardes (AC-7) : `idor_multi_tenant_e2e.rs` : Bob (Comptable) reçoit 403, un **Admin de la société B** (`bobadmin`) garde l'attente 404 ; `admin_pat_denied_e2e.rs` : couple `("DELETE", "/api/v1/products/1/prices/1")`, décompte 57 → 58 (doc l. 46 et 808, commentaire de `lib.rs`), `(reached_layer, stopped_by_scope)` = `(15, 42)` → `(15, 43)` ; `audit_acteur_garde.rs` : `remove_price` en `AdminSansCle`, deux entrées de `REFERENCES`, les quatre autres écritures restent `AConvertir` (#431). `audit_route_registry` : vert sans retouche (la ligne `delete products::remove_product_price` ne change pas).
- Documentation (AC-8) : `docs/api-external.md` (tableau de DP18, ordre des contrôles F5, clé = comptable, §4, tableaux des ressources et des codes, compatibilité ⚠️), `docs/manual/fr/admin-manual.tex` (liste des routes fermées aux clés, paragraphe des prix datés, tableau des rôles), `docs/manual/fr/user-manual.tex` (`\paragraph{Qui peut modifier les prix.}`, phrases ≤ 25 mots, sans numéro de version). Aucun PDF touché.
- Grep de la valeur au T5 (`remplace celle du jour`, `se retirent`, `additif`, `libres`, `ou passé`, `retirez ce prix`, `remove that price`) sur `docs/`, `crates/`, `website/` : seules occurrences restantes justifiées (`admin-manual.tex` l. 3691 « se retirent par `DELETE` » : la phrase suivante le réserve à l'Administrateur ; le reste est sans rapport avec les prix).
- Commit `a5461a6cb`, poussé. Vert : **189 tests sur 189** (`green-2.log`, périmètre : `products_price_rights_e2e`, `admin_pat_denied_e2e`, `idor_multi_tenant_e2e`, `audit_acteur_garde`, `textes_coherents`, `account_currency_repository`, `audit_route_registry`, tests de `products::` du dépôt). Un premier vert (`green-1.log`) avait 2 échecs de **test** (compte d'audit comptant la ligne de la fixture ; reliquat de nom d'une exécution rouge sur la base persistante `kesh_701c`), corrigés dans les tests.

### T4 : mutations (AC-9)
Chaque mutation est appliquée au source, le test visé lancé (`kesh-gate-logs/s701c/mutations/M*.log`, script `mutate.py`), puis le source est restauré et touché (`git status` propre contrôlé après les 16 cas). **Toutes rougissent.**

| # | Mutation | Test rouge | Journal |
|---|---|---|---|
| M1 | contrôle de date passée retiré de `add_price` | `matrice_post_prix_passe` ; `add_price_refuse_une_date_passee_sans_droit` (2/2) | `M1.log` |
| M2 | `<` devenu `<=` | `matrice_post_date_du_jour_libre` ; `add_price_sans_droit_jour_et_futur_permis_passe_porte_refuse` (2/2) | `M2.log` |
| M3 | `may_rewrite` = `role >= Comptable` | `matrice_post_prix_passe`, `matrice_put_entree_du_jour_article_ancien` (2/2) | `M3.log` |
| M4 | sans `api_key_id.is_none()` | les deux mêmes (2/2) | `M4.log` |
| M5 | `DELETE` remis en `comptable_routes` | `matrice_delete_une_entree`, `admin_pat_denied_e2e` (2 tests) : 3 rouges | `M5.log` |
| M6a | date contrôlée avant 404, archivage et `version` (`add_price`) | `ordre_archive_…`, `ordre_autre_societe_…`, `ordre_version_…` (e2e) + paire de dépôt : 4/4 | `M6a.log` |
| M6b | verrou du jour avant les gardes (`update`) | paire de dépôt `update_ordre_archive_et_version_…` et `article_compte_refuse_avant_le_verrou_du_jour` : 2/2 | `M6b.log` |
| M7 | verrou hors du `if` du prix | `matrice_put_sans_changer_le_prix` ; `update_sans_changement_de_prix_…` (2/2) | `M7.log` |
| M8 | verrou jugé sur le rôle de la route (toujours refusé) | `matrice_put_entree_du_jour_article_ancien` ; `update_refuse_…` (2/2) | `M8.log` |
| M9a | jour UTC au `POST` | `zurich_post_hiver`, `zurich_post_ete` (2/2) | `M9a.log` |
| M9b | jour UTC au `PUT` | `zurich_put_hiver_article_ancien`, `zurich_put_ete_article_ancien` (2/2) | `M9b.log` |
| M10 | le refus écrit le nom et commite | `matrice_put_entree_du_jour_article_ancien` ; `update_refuse_…` (2/2) | `M10.log` |
| M11 | `DELETE` en comptable + contrôle `role == Admin` sans la clé | `matrice_delete_une_entree` (1/1, rouge sur **deux** cases après la revue P1 : clé d'un Comptable, 403 `FORBIDDEN` au lieu de `API_KEY_ADMIN_FORBIDDEN` ; clé d'Admin, 200 au lieu de 403 et écriture faite ; rejouée sous `ligne()` qui collecte tous les écarts, `kesh-gate-logs/s701c-l/m11.txt` ; journal complet des deux cases rouges : `kesh-gate-logs/s701c-l/m11-complet.log`) | `M11.log` (première passe : seule la case clé de Comptable était montrée) |
| M12 | verrou retiré de `update` | `matrice_put_entree_du_jour_article_ancien` ; `update_refuse_…` (2/2) | `M12.log` |
| M13 | `==` devenu `>=` | `matrice_put_prix_futur_seul` ; `update_sans_changement_…` (2/2) | `M13.log` |
| M14 | exception « créé aujourd'hui » retirée | `matrice_put_article_cree_aujourdhui`, `zurich_created_at_{hiver,ete}_aujourdhui`, `update_article_cree_…` (4/4) | `M14.log` |
| M15 | `created_at.date()` au lieu de `jour_suisse(…)` | les deux cas à 200 de la frontière (hiver, été) et `update_article_cree_…` (3/3) | `M15.log` |

M9 est jouée en **deux mutations** (un site chacune), pour prouver que chaque site est tué seul ; M6 en deux (`add_price`, `update`). M1 a tourné sur un premier lot (build de tous les binaires, interrompu à M2 par ma main, source restauré) ; M2 à M15 sur des cibles limitées (`--test products_price_rights_e2e`, `--lib`).

### Écarts par rapport à la fiche
- **M6** : jouée en deux mutations, `M6a` (`add_price`, paires de l'AC-4) et `M6b` (`update`, paires de dépôt de l'AC-5) ; la fiche n'en comptait qu'une.
- **Compte invalide** (AC-4) : testé avec un identifiant de compte inexistant (`987654321`), qui rend `PRODUCT_REVENUE_ACCOUNT_INVALID` par le handler ; la paire de **dépôt** (compte refusé en transaction avant le verrou du jour) est dans `account_currency_repository.rs` (compte en devise).
- **`actor_type`** : l'audit d'un geste permis par une clé est contrôlé à `user` (défaut #431), sur `POST` ; non contrôlé pour `DELETE` (inaccessible à une clé).
- La suite `products_price_rights_e2e` n'extrait pas son montage dans `common` (voir T1).
- Gates : `scripts/test-fast.sh`, `scripts/gate-ci.sh` et l'E2E Playwright complet : **non lancés** (consigne ; idefix après la release). Frontend non touché.

### Gates de fin de développement (commit `a5461a6cb`, source propre)
- `cargo fmt --all -- --check` : exit 0 (`fin-fmt.log`).
- `cargo clippy --workspace --all-targets -- -D warnings` (`CARGO_BUILD_JOBS=2`) : exit 0, `Finished dev profile … in 2m 19s` (`fin-clippy.log`).
- `cargo nextest run -p kesh-api -p kesh-db -p kesh-i18n` ciblé (`fin-tests.log`) : **276 tests, 276 verts**, 503 ignorés par le filtre. Binaires : `products_price_rights_e2e`, `admin_pat_denied_e2e`, `idor_multi_tenant_e2e`, `audit_acteur_garde`, `textes_coherents`, `account_currency_repository`, `audit_route_registry`, `date_du_jour_garde`, `products_dated_prices_e2e`, `api_keys_e2e`, `rbac_e2e`, tests `products::` de la lib `kesh-db`, lib `kesh-i18n` (dont `parity_between_locales`).
- **Non lancés** : `scripts/test-fast.sh`, `scripts/gate-ci.sh`, E2E Playwright complet, frontend (non touché).

### Gate complet sur idefix (tête `ad2d4bf39`)
- Run `20261204-142918-story_70-1c-droits-prix-serveur-tout`, journaux dans `kesh-gate-logs/idefix/20261204-142918-story_70-1c-droits-prix-serveur-tout/` (`tete.txt` = `ad2d4bf39`, tête de la branche).
- `gate-ci` : **7389 passés, 0 échoué**. Frontend : code 0.
- E2E Playwright complet : **622 passés, 7 échecs, exactement les 7 attendus de la KF-029** (`mode-expert` 26/41, `onboarding-path-b` 65/92, `onboarding` 57/77/150).

## Change Log

- 2026-12-03 — fiche rédigée (`drafted`) depuis DP18 du Project Lead ; contrat lu au code à `597175828`. Validation P1
  à venir (complète, jamais ciblée ; modèle autre que celui de la rédaction).
- 2026-12-03 — validation P1 (Opus) 0/2/7/10, remédiée en un lot (rapport `kesh-gate-logs/701/70-1c-validation-P1.md`) :
  H1 (`actor_type = user` pour une clé, défaut connu #431, hors périmètre) ; H2 (changement de comportement 0.23.0 :
  F4 réécrit, annonce ⚠️, manuel, matrice) ; M1 (section « Questions au Project Lead », Q1 et Q2, fiche rédigée selon
  la recommandation, sous réserve ; ligne 60 de l'epic réécrite en proposition) ; M2 (trois fichiers de tests/gardes à
  l'AC-7 et au T0) ; M3 (`api-external.md` l. 236 et 1482 à l'AC-8) ; M4 (corps du test de M7, M10 reformulée,
  M12 à M14) ; M5 (inventaire des sites d'écriture dans « Le code actuel ») ; M6 (les deux refus alignés sur **403**,
  critère écrit) ; M7 (Q3 : proposition de découper l'epic en deux, en attente du Project Lead) ; L1 à L10 appliqués
  (verrou du `PUT`, chemin du `DELETE`, gardes i18n, mutation M9, message de la clé, cases de matrice, manuel
  d'administration, `API_KEY_READ_ONLY`, modules et recouvrements, « jour civil en Suisse »). Passe suivante
  nécessaire : le lot change une règle métier (variante DP20, 403).
- 2026-12-03 — décisions du Project Lead : Q1 et Q2 tranchées (DP19 : une clé d'API agit comme un comptable ; DP20 : variante simple, le comptable remplace le prix du jour le seul jour de la création de l'article) ; Q3 tranchée par le découpage de l'Epic 70 (Epic 80 pour les factures récurrentes). Réserves levées ; rien d'autre ne change dans la fiche.
- 2026-12-03 — validation P2 (Sonnet) 0/1/4/9, remédiée en un lot (rapport `kesh-gate-logs/701/70-1c-validation-P2.md`) :
  H1 (formule `jour_suisse(created_at.and_utc())`, `created_at` posé par SQL dans les tests, M15, AC-3 étendu au `PUT`) ;
  M1 (message `error-product-price-date-taken` réécrit, quatre locales et repli, l. 1484 et 1705 de `api-external.md`) ;
  M2 (sites de documentation ajoutés à l'AC-8, grep de la valeur au T5) ; M3 devenue **Q4** au Project Lead (classement
  du `PUT`, rédigé selon la recommandation, sous réserve, « jusqu'à la 0.23.x ») ; M4 (paires de dépôt pour `update`,
  place du contrôle à F6) ; L1 (`too_many_arguments`), L2 (ligne de matrice scindée), L3 (deux entrées de
  `REFERENCES`, compteur), L4 (exception de création au manuel, atomicité), L5 (M11 définie), L6 (70-1c non
  livrable sans 70-1b-1, exigences d'écran), L7 (issue à ouvrir par l'orchestrateur), L8 (`sprint-status.yaml` :
  constat au T0), L9 (numéros de ligne). Point non exercé levé : la restauration
  conserve `created_at` (`backup.rs`, `restore_tables_in_tx`, colonnes du manifeste telles qu'exportées). Passe P3
  complète nécessaire (le lot change la règle de conversion et les tests).
- 2026-12-03 — validation P3 (Opus) 0/1/1/9, remédiée en un lot (rapport `kesh-gate-logs/701/70-1c-validation-P3.md`) ;
  **H1 né de la remédiation P2** (sens des cas de frontière de `created_at` inversé) : les quatre cas réécrits en
  tableau (conversions vérifiées : hiver UTC+1, été UTC+2 ; seuls les deux cas à 200 tuent M15), `PUT` à une heure
  explicite ; M1 (G9 : table fermée, trois clés à ajouter, grep de l'ancien texte) ; L1 (11 + 6 = 17 appels, plus 3) ;
  L2 (`created_at` à une veille pour M7 et M13) ; L3 (relecture du nom) ; L4 (`ou passé`) ; L5 (message valable pour
  les deux rôles, prix futur au manuel) ; L6 (DP19 et DP20 ôtés des notes de version) ; L7 (epic l. 63-64, `sprint-status`) ;
  L8 (phrase du tableau des rôles) ; L9 (Q4 au statut). Passe P4 complète nécessaire (modèle autre qu'Opus).
- 2026-12-03 — validation P4 (Sonnet) 0/0/0/8 ; LOW corrigés en un lot, passe ciblée à suivre (rapport
  `kesh-gate-logs/701/70-1c-validation-P4.md`) : L1 (notes de version, exception de création) ; L2 (montage M13 par
  fixture SQL, « horloge à J-1 » retiré) ; L3 (dates *J* de l'AC-3) ; L4 (#1855 citée à DP20 et au T0, limite au
  paragraphe du manuel) ; L5 (F3 : critère du code et ordre de F5) ; L6 (epic l. 58-62, exception de DP20) ; L7 (Q5
  atomicité du `PUT`, Q6 couplage de release, recommandations : les garder, sous réserve) ; L8 (motif à F5).
- 2026-12-03 — Passe ciblée P5 (Haiku) sur `33c529bb7` : 0/0/0/3 (L5 partiel : critère du 403 borné aux états que F5 juge avant le droit ; décompte « trois gestes » / « les quatre » incohérent ; #1855 étiquetée `enhancement`, choix assumé : limite d'une règle décidée, aucun montant faux). Les trois LOW, texte seul, corrigés par l'orchestrateur et vérifiés par grep, sans passe de plus. **Boucle de validation terminée** : P1 Opus 0/2/7/10 → P2 Sonnet 0/1/4/9 → P3 Opus 0/1/1/9 → P4 Sonnet 0/0/0/8 → P5 ciblée Haiku 0/0/0/3. Restent ouvertes au Project Lead : Q4, Q5, Q6 (réserves, sans effet sur la validation).
- 2026-12-03 (soir) — décisions du Project Lead : Q4 à Q6 tranchées, écrites en DP21 (simple correction annoncée ⚠️, sans `/api/v2`), DP22 (le `PUT` refusé n'enregistre rien) et DP23 (70-1c et 70-1b-1 dans la même release) ; section « Questions au Project Lead » retirée, réserves levées, plus aucune question en attente ; statut `ready-for-dev`. Aucune règle de la fiche ne change : les recommandations sont devenues des décisions.
- 2026-12-04 — développement (Opus 5.5) : T1 à T5 faits, statut `review`. Rouge puis vert, 16 mutations rouges, documentation FR et API écrites ; gates complets et E2E non lancés (idefix, après la release). Voir le Dev Agent Record.
- 2026-12-04 — revue P1 (Opus) 0/0/0/9 ; LOW corrigés en un lot, passe ciblée à suivre (rapport `kesh-gate-logs/s701c-rev/revue-P1.md`) : L1 (`ligne()` collecte les écarts, M11 rejouée, Dev Agent Record corrigé) ; L2 (jour de Zurich attendu passé à `zurich_put`) ; L3 (appels de nettoyage en double) ; L4 à L8 (documentation : retrait d'un prix daté, formulations de version, `createdAt` en UTC, « session web ou jeton de connexion ») ; L9 (doc-comments).
- 2026-12-04 — passe ciblée sur `1c9adacc1` : MEDIUM-1 (retrait d'un prix daté sorti de la liste « interface web » de `api-external.md` §4, cité comme route réservée à l'Administrateur connecté ; reprise notée aux recouvrements de la 70-1b-1) ; LOW-1 (« dès que le prix change et qu'une entrée datée d'aujourd'hui existe ») ; LOW-2 (« Certains gestes », sans nombre) ; LOW-3 (M11 rejouée seule, journal complet `kesh-gate-logs/s701c-l/m11-complet.log`, source restaurée).
- 2026-12-04 — story close : gate complet vert sur idefix (gate-ci 7389/0, front 0, E2E 622 passés, 7 échecs attendus KF-029), statut `done`, fusion dans `epic/70`. Issue #1832.
