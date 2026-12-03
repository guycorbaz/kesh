# Story 70-1c : droits sur les prix d'un article — le serveur

Status: drafted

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
| Remplacer le prix déjà fixé pour aujourd'hui | non | oui |
| Retirer une entrée de l'historique | non | oui |

« Aujourd'hui » et « passée » s'entendent au **jour de Zurich** (`state.horloge.aujourd_hui()`, la règle de la 70-1a).
Le rôle `Consultation` n'écrit rien, comme avant.

## Modules touchés

**Deux** : `kesh-api` (routes, erreurs, registre, documentation) et `kesh-db` (dépôt `products`, deux variantes de
`DbError`) ; `kesh-i18n` pour les deux messages neufs (quatre locales) — **trois** crates, sous la borne de cinq. Aucun
frontend (l'écran est la 70-1b-1). **Aucune migration** (vérifié : la table et ses colonnes suffisent ; un refus ne
s'écrit pas, les gestes permis le sont déjà) ; `kesh_version_min_required` ne bouge pas.

## Le code actuel (lu à `597175828`, branche `epic/70-factures-recurrentes`)

- `crates/kesh-api/src/lib.rs` : `POST /api/v1/products/{id}/prices` et `DELETE …/prices/{price_id}` sont dans
  **`comptable_routes`** (l. 761-768), à côté de `PUT /products/{id}`. `GET …/prices` est en lectures (Consultation).
- `routes/products.rs` : `add_product_price` (valide le prix, appelle `products::add_price`), `remove_product_price`,
  `update_product` (gardes d'archivage et de `version` du handler, puis `validate_revenue_account`, puis
  `products::update`).
- `kesh-db/.../products.rs` : `add_price` et `remove_price` verrouillent l'article par
  `lock_product_for_price_in_tx` (404, archivé, `version`), puis agissent ; `update` écrit, **sans condition de rôle**,
  `INSERT … ON DUPLICATE KEY UPDATE` à la date du jour quand le prix diffère du prix en vigueur.
- Rôles : `Role` est ordonné (`Consultation < Comptable < Admin`) ; `require_admin_role` + `require_not_pat` en
  `route_layer` sur `admin_routes` (ces deux couches ne s'appliquent qu'aux routes posées **avant** elles, `lib.rs`
  l. 597-615). Un refus de rôle rend `AppError::Forbidden` (403 `FORBIDDEN`).
- **Une clé d'API (PAT) porte le rôle de son créateur** (`CurrentUser.role = creator_role`, `auth/api_key.rs` l. 205) ;
  **mais aucune clé n'atteint une route d'administration** (`require_not_pat` : 403 `API_KEY_ADMIN_FORBIDDEN`, quel que
  soit le rôle du créateur, décision D6 de la 22-4a), et un geste réservé à l'Admin dans une route mixte se juge sur
  `role == Admin && api_key_id.is_none()` (précédent : `reassign_project_handler`, `may_acknowledge`).
- Aucun appelant de `products::add_price` ou `products::update` hors `routes/products.rs` et
  `kesh-db/tests/account_currency_repository.rs` (deux appels de `update`).

## Décisions de la fiche

- **F1 — `DELETE …/prices/{priceId}` passe en `admin_routes`** (au-dessus de la ligne des `route_layer`), même chemin
  que le `POST` : méthodes disjointes, fusion au merge (patron de `DELETE /invoices/{id}`). Effet : un Comptable reçoit
  403 `FORBIDDEN` ; **une clé d'API, de n'importe quel créateur, reçoit 403 `API_KEY_ADMIN_FORBIDDEN`** — ce que le
  code fait déjà pour tout geste Admin d'une route d'administration. La route n'a jamais été publiée (la 70-1a n'est
  pas dans `main`) : **aucune rupture**.
- **F2 — le droit se juge sur `may_rewrite = role == Admin && api_key_id.is_none()`** (précédent ci-dessus), calculé
  **dans le handler** pour les deux gestes à route partagée avec le Comptable (`POST …/prices`, `PUT /products/{id}`) et
  passé au dépôt, qui juge **dans la transaction**, sous le verrou de l'article. *Motif : la règle suit la clé d'API
  comme le fait déjà le code (une clé n'est jamais « administrateur » pour un geste réservé), et le contrôle sous
  verrou ne peut pas être contourné par une course. Cela se dit en tête du manuel d'intégration.* **À soumettre au
  Project Lead** (Q1) : une clé créée par un Admin, en `read-write`, ne corrige donc pas un prix ; elle fait ce que fait
  un Comptable.
- **F3 — `POST …/prices`, `validFrom` antérieure au jour de Zurich, par qui n'a pas `may_rewrite` : 403, code dédié
  `PRODUCT_PRICE_PAST_FORBIDDEN`** (nouvelle variante `DbError::ProductPricePastForbidden`). *Justification du choix
  403 plutôt que 409* : le refus tient au **rôle** (le même geste réussit pour l'Admin, et l'état de l'article n'y est
  pour rien), et le code existant rend 403 pour tout refus de rôle (`FORBIDDEN`, `API_KEY_*_FORBIDDEN`) et 409 pour un
  refus d'**état** (`PRODUCT_PRICE_DATE_TAKEN`, `…LAST_ENTRY`, `ILLEGAL_STATE_TRANSITION`). Le code dédié (non le
  `FORBIDDEN` nu) dit **pourquoi** — la date, non le rôle de façon générale — à un client qui voit ses autres écritures
  réussir. Aujourd'hui exactement (`validFrom == jour`) n'est **pas** rétroactif : permis.
- **F4 — `PUT /products/{id}`, `unitPrice` différent du prix en vigueur aujourd'hui, par qui n'a pas `may_rewrite`**
  (le prix du jour étant celui que la règle de la 70-1a retient à `aujourd'hui`) :
  - **aucune entrée datée d'aujourd'hui n'existe** : comme aujourd'hui, une entrée est écrite à la date du jour ;
  - **une entrée datée d'aujourd'hui existe** : 409 **`PRODUCT_PRICE_TODAY_LOCKED`** (nouvelle variante
    `DbError::ProductPriceTodayLocked`), **rien n'est écrit** — ni le prix, ni le nom, ni la `version` : le `PUT` est
    atomique. Pour corriger, il faut un administrateur ; un prix à une date **future** s'ajoute par `POST …/prices`.
  - un `PUT` dont `unitPrice` **égale** le prix du jour n'est jamais refusé pour ce motif (le no-op et les autres champs
    passent), **même si une entrée du jour existe** ;
  - pour l'Admin (JWT) : comportement **inchangé** (remplace l'entrée du jour).
  - **Ajout au contrat, pas rupture** (§ *Versions de l'API* : « un code d'erreur neuf » est un ajout, `c` ; la
    requête, la réponse et les gestes réussis ne changent pas). Le refus n'atteint que le geste « remplacer le prix du
    jour », dont la 70-1a n'a pas encore été publiée : aucun client de production ne l'a jamais vu réussir pour un
    Comptable. Pas de nouvelle version de l'API.
- **F5 — l'ordre des contrôles, écrit et testé** (le premier qui échoue répond), pour **chaque** geste :
  1. authentification (401) ; **rôle de la route** (403 `FORBIDDEN` ; 403 `API_KEY_ADMIN_FORBIDDEN` pour une clé sur
     `DELETE`) ;
  2. forme de la requête (400/422 : `version` absente, `validFrom` illisible, prix hors bornes — comme aujourd'hui) ;
  3. article inconnu ou d'une autre société (404) ;
  4. article **archivé** (409 `ILLEGAL_STATE_TRANSITION`) ;
  5. **`version` périmée** (409 `OPTIMISTIC_LOCK_CONFLICT`) ;
  6. le contrôle de **date ou de droit** : `POST` → date passée (403 `PRODUCT_PRICE_PAST_FORBIDDEN`) ; `PUT` →
     entrée du jour (409 `PRODUCT_PRICE_TODAY_LOCKED`, jugé **après** la validation du compte de produit, qui reste
     celle de la 37-1 / 70-1a) ;
  7. l'effet : date déjà portée (409 `PRODUCT_PRICE_DATE_TAKEN`, `POST`) ; `DELETE` : `priceId` inconnu ou d'un autre
     article (404), dernière entrée (409 `PRODUCT_PRICE_LAST_ENTRY`).
  *Motif : un conflit réel (article archivé, `version` périmée) ne se masque pas derrière un refus de droit : le client
  l'apprend d'abord, relit, puis découvre le droit, au lieu de corriger une date qui n'est pas en cause. Le 404 passe en
  premier pour ne rien révéler d'une autre société.*
- **F6 — le verrou du jour vit au dépôt** : `products::update(…, may_rewrite: bool)` et
  `products::add_price(…, may_rewrite: bool)`. Le handler `update_product` n'a pas à relire l'historique. Le dépôt lit
  l'historique **déjà lu** (`history_in_tx`) : « une entrée d'aujourd'hui existe » est `history.iter().any(|e|
  e.valid_from == today)`.
- **F7 — l'audit** : un refus n'écrit rien (aucun `audit_log`) ; les gestes permis gardent leurs actions
  (`product.price_added`, `product.price_removed`, `product.updated` avec `priceEntry`). Le registre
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
   | `POST` à une date déjà portée (jour, futur ou passé, Admin pour le passé) | 403 | 409 `PRODUCT_PRICE_DATE_TAKEN` | 409 `PRODUCT_PRICE_DATE_TAKEN` | 409 `…DATE_TAKEN` | 409 `…DATE_TAKEN` |
   | `PUT` avec nouveau prix, aucune entrée du jour | 403 | 200, entrée du jour écrite | 200 | 200 | 200 |
   | `PUT` avec nouveau prix, une entrée du jour existe | 403 | 409 `PRODUCT_PRICE_TODAY_LOCKED`, **rien écrit** | 200, entrée du jour remplacée | 409 `PRODUCT_PRICE_TODAY_LOCKED` | 409 `PRODUCT_PRICE_TODAY_LOCKED` |
   | `PUT` sans changer le prix (une entrée du jour existe) | 403 | 200 | 200 | 200 | 200 |
   | `DELETE` d'une entrée | 403 | 403 `FORBIDDEN` | 200 | 403 `API_KEY_ADMIN_FORBIDDEN` | 403 `API_KEY_ADMIN_FORBIDDEN` |

   Chaque refus **n'écrit rien** : `version` de l'article, historique et `audit_log` relus identiques ; chaque
   geste permis écrit son audit (`product.price_added`, `product.price_removed`, `product.updated`), `actor_type`
   `api_key` pour une clé.
3. **Le jour de Zurich** : horloge arrêtée à **23:30 UTC** le jour *J* (soit 00:30 le jour *J*+1 à Zurich, en hiver) —
   `validFrom = J` est **passé** (refusé au Comptable), `validFrom = J+1` est **le jour** (permis) ; un second test, à
   l'heure d'été (22:30 UTC, 00:30 Zurich), pose la même frontière. *(Mutation : la date de `Utc::now()` du jour UTC.)*
4. **Ordre des contrôles** (F5), **un test par paire** qui se disputent, chacun prouvant le premier refus par son code :
   Comptable + article d'une autre société + date passée → 404 ; archivé + date passée → 409
   `ILLEGAL_STATE_TRANSITION` ; `version` périmée + date passée → 409 `OPTIMISTIC_LOCK_CONFLICT` ; `PUT` entrée du jour
   + compte de produit invalide → l'erreur de compte (`PRODUCT_REVENUE_ACCOUNT_INVALID`) ; `PUT` entrée du jour +
   `version` périmée → `OPTIMISTIC_LOCK_CONFLICT` ; `DELETE` par un Comptable d'un `priceId` inexistant → 403 (non 404) ;
   `POST` Comptable date passée **déjà portée** → 403 (le droit passe avant la contrainte) ; `POST` Admin date passée
   déjà portée → 409 `PRODUCT_PRICE_DATE_TAKEN`.
5. **Dépôt** (`kesh-db`, tests d'intégration) : `add_price(…, may_rewrite = false)` refuse la date passée **sous le
   verrou** et ne laisse ni ligne ni `version` bumpée ; `update(…, may_rewrite = false)` refuse le remplacement du jour
   (`DbError::ProductPriceTodayLocked`, code `PRODUCT_PRICE_TODAY_LOCKED`) et rend l'article intact ; `may_rewrite =
   true` : comportement inchangé (les tests de la 70-1a passent sans retouche autre que le paramètre). Les deux appels
   de `account_currency_repository.rs` reçoivent `true`.
6. **Erreurs** : `DbError::ProductPricePastForbidden` → 403 `PRODUCT_PRICE_PAST_FORBIDDEN` ;
   `DbError::ProductPriceTodayLocked` → 409 `PRODUCT_PRICE_TODAY_LOCKED`, sur le patron de `ProductPriceLastEntry`
   (`kesh-db/src/errors.rs` : variante et code ; `kesh-api/src/errors.rs` : réponse ; garde des codes d'erreur de la
   suite, si elle s'applique — à lire au T0). Messages `error-product-price-past-forbidden` et
   `error-product-price-today-locked` **dans les quatre locales**, qui disent le **geste permis** : « Seul un
   administrateur ajoute un prix daté d'une date passée. Vous pouvez ajouter un prix à partir d'aujourd'hui. » ;
   « Un prix est déjà fixé pour aujourd'hui. Seul un administrateur le remplace ; vous pouvez ajouter un prix à une
   date future. ». Le garde i18n de la 70-1a (clés présentes dans les quatre catalogues) couvre les deux clés.
7. **Registre d'audit** : `audit_route_registry` toujours vert (la ligne `delete products::remove_product_price` ne
   change pas) ; `admin_pat_denied_e2e` et tout test qui énumère les routes d'administration sont relus au T0 et
   étendus à cette route s'ils en dressent la liste (constat au Change Log, ligne lue citée).
8. **Documentation** (règle du 2026-12-01 : toute règle visible est écrite) :
   - `docs/api-external.md` § « Articles — prix datés et type » : le tableau de DP18 ; sous « Ajouter un prix daté »,
     le refus 403 `PRODUCT_PRICE_PAST_FORBIDDEN` et la date du jour **de Zurich** ; sous « Retirer un prix daté », « réservé
     à l'administrateur ; une clé d'API n'y accède pas (`API_KEY_ADMIN_FORBIDDEN`) » ; sous « Le prix dans `PUT` », le
     409 `PRODUCT_PRICE_TODAY_LOCKED` et le texte « un administrateur remplace le prix du jour ; un comptable ajoute » ;
     une phrase **claire pour les clés** : « une clé d'API se comporte comme un comptable, même créée par un
     administrateur » (F2) ; **l'ordre des contrôles** (F5) ; les deux lignes du tableau des codes d'erreur
     (l. 1705-1706 environ) ; le paragraphe de compatibilité : **ajout de codes d'erreur, pas de rupture** (F4).
   - **Manuel de l'utilisateur FR** (`docs/manual/fr/user-manual.tex`, sous-section du catalogue, **hors** de ce que
     la 70-1b-1 écrit pour l'écran, sous un `\paragraph{Qui peut modifier les prix.}` ; style du guide : **phrases de
     25 mots au plus, aucune mention de version**) : « Un comptable ajoute un prix à partir d'aujourd'hui, ou à une date
     future. Il ne peut pas ajouter un prix à une date passée. Il ne peut pas remplacer le prix déjà fixé pour aujourd'hui.
     Il ne peut pas retirer un prix de l'historique. Ces trois gestes sont réservés à l'administrateur. Un
     administrateur corrige ainsi une erreur de saisie. » ; le refus du comptable et sa cause ; que la facture déjà émise
     ne change jamais ; que la **clé d'API** d'un administrateur se comporte comme un comptable. L'écran lui-même
     (boutons masqués ou grisés, messages) est écrit par la **70-1b-1**, qui renvoie à ce paragraphe.
   - **Manuel d'administration FR** : une phrase au chapitre des rôles (qui peut quoi) si celui-ci énumère les gestes
     du Comptable — à lire au T0 ; sinon renvoi seulement. Pas de PDF commité (§ *Fusions et fichiers communs*).
   - **Notes de version** (ci-dessous).
9. **Mutations** : chacune verte → rouge, journalisée dans `kesh-gate-logs/70-1c/` :
   | # | Mutation | Test qui doit rougir |
   |---|---|---|
   | M1 | le contrôle de date passée retiré de `add_price` | `POST` passé par un Comptable (matrice) |
   | M2 | `valid_from < today` devenu `<=` | `POST` à la date du jour par un Comptable → 201 attendu |
   | M3 | `may_rewrite` calculé `role >= Comptable` | `POST` passé, `PUT` verrouillé |
   | M4 | `may_rewrite` calculé sans `api_key_id.is_none()` | clé créée par un Admin, `POST` passé et `PUT` |
   | M5 | le `DELETE` remis en `comptable_routes` | `DELETE` par un Comptable → 403 attendu |
   | M6 | le contrôle de date placé avant l'archivage et la `version` | paires de l'AC-4 |
   | M7 | le verrou du jour testé hors du `if changes.unit_price != price_before` | `PUT` sans changement de prix → 200 attendu |
   | M8 | le verrou du jour jugé sur le rôle de la route et non `may_rewrite` | Admin, remplacement du jour |
   | M9 | le jour pris à `Utc::now().date_naive()` | frontières de Zurich (AC-3) |
   | M10 | le refus du `PUT` écrit le nom avant de refuser (écriture partielle) | « rien n'est écrit » |
   | M11 | `DELETE` accepté pour la clé d'un Admin | clé créée par un Admin, `DELETE` |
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
- Un test **par case de la matrice** (AC-2), un par paire de l'AC-4, deux pour Zurich (AC-3).
- `crates/kesh-db/tests/` (ou le module de tests du dépôt) : les cas de l'AC-5, sous verrou.
- Les tests de la 70-1a restent verts ; leur appel `add_price`/`update` reçoit `may_rewrite = true`.

## Tâches / sous-tâches

- [ ] **T0 — reprise** : `git fetch` ; relire l'état de `products.rs` (handlers et dépôt), `admin_pat_denied_e2e`
      (liste de routes), `audit_route_registry`, la garde des codes d'erreur, le chapitre des rôles du manuel
      d'administration, `products*.spec.ts` (AC-7, AC-8, AC-10) ; vérifier **aucune migration** (`ls
      crates/kesh-db/migrations/*.sql | wc -l` inchangé) ; **recouvrements** : voir la section ci-dessous ; Change Log.
- [ ] T1 — tests rouges (AC-2 à AC-5) ; commit et push de la branche.
- [ ] T2 — `kesh-db` : variantes d'erreur, `may_rewrite` dans `add_price` et `update` (AC-5, AC-6).
- [ ] T3 — `kesh-api` : `DELETE` en `admin_routes`, handlers, correspondance des erreurs, messages dans les quatre
      locales (AC-1, AC-6, AC-7).
- [ ] T4 — mutations (AC-9).
- [ ] T5 — documentation (AC-8), notes de version.
- [ ] T6 — gates et E2E (AC-10).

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
  modifiée par cette fiche** (consigne) ; son orchestrateur la reprendra.
- **70-1b-2** : lit les prix, n'en écrit aucun : aucun effet.
- **Epic 74 (Beat)** : sa story 74-4 (bulle « partout où un compte s'affiche », #1852) touche l'écran du catalogue et
  la fiche de l'article, pas `kesh-api` ni `products.rs` : **aucun recouvrement côté serveur** avec la 70-1c ; il joue
  contre la 70-1b-1 (déjà déclaré à sa fiche). À reconfirmer au T0 sur `origin/epic/74-*`.
- **Epic 79** : aucune fiche ni mention n'a été trouvée dans `_bmad-output/` hors des fiches 70-1b ; **non établi**,
  contrôle au T0 contre `sprint-status.yaml` et les branches `origin/epic/79-*`.
- **Dépendance** : 70-1a (`product_prices`, routes) ; la 70-1c n'a pas besoin de la 70-2.

## Notes de version

*(À reprendre au CHANGELOG à l'intégration.)*

- Les **prix d'un article** ne se réécrivent plus que par un administrateur. Un comptable **ajoute** un prix à partir
  d'aujourd'hui ou à une date future ; il ne peut ni ajouter un prix à une date passée, ni remplacer le prix déjà fixé
  pour aujourd'hui, ni retirer un prix de l'historique. Un administrateur fait les quatre.
- API : `POST /products/{id}/prices` refuse une date passée à un non-administrateur (`403
  PRODUCT_PRICE_PAST_FORBIDDEN`) ; `PUT /products/{id}` refuse le remplacement du prix du jour à un non-administrateur
  (`409 PRODUCT_PRICE_TODAY_LOCKED`) ; `DELETE /products/{id}/prices/{priceId}` est réservé à l'administrateur. Une
  **clé d'API** se comporte comme un comptable, même créée par un administrateur. Deux codes d'erreur neufs :
  **ajout au contrat**, aucune route ni aucun champ ne change.

## Change Log

- 2026-12-03 — fiche rédigée (`drafted`) depuis DP18 du Project Lead ; contrat lu au code à `597175828`. Validation P1
  à venir (complète, jamais ciblée ; modèle autre que celui de la rédaction).
