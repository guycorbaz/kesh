# Story 70-1b-4 : un bouton « Remplacer » sur le prix daté du jour, pour l'administrateur et le comptable

Status: drafted

*Fiche courte rédigée le 2026-12-10 (`bmad-create-story`, esquisse), worktree `/home/gcorbaz/devel/kesh-70-1b-4`, branche `story/70-1b-4-remplacer-prix-du-jour`, partie de `origin/epic/70-factures-recurrentes` (`075201d27`). À développer plus tard : elle se **complète et se valide** avant `ready-for-dev`. Rien n'est écrit sur GitHub.*

## Origine

- **Décision de Guy du 2026-12-10** (réponse à la question ouverte de la fiche `70-1b-1-fiche-article-prix-dates.md`, § *Questions au Project Lead*, **Q2** de la fiche, citée « Q12 » dans la demande : la fiche n'a pas de Q12 ; le Project Lead l'a numérotée ainsi à sa page de décision) : branche *(ii)* retenue. Sur la fiche d'un article, un bouton **« Remplacer »** sur l'entrée de prix datée **du jour**, ouvert à l'**administrateur et au comptable**, **jamais sur un prix passé**.
- **Issues de la 70-1b-1** (lues à `70-1b-1-fiche-article-prix-dates.md:3-6` et `:359`) : **#1832** (principale, au service de #223), **#881** (zéros de fin du prix, ouverte à ce jour, **milestone** non attribué à sa dernière lecture) et **#1371**. Cette story est une **suite** de la 70-1b-1, non une de ses issues : les commits portent `refs #881` (issue de la fiche, demandée) ; le défaut ou la demande propre à ce bouton n'a **pas d'issue** : à ouvrir par l'orchestrateur si le Project Lead veut la tracer.
- **Pourquoi** : aujourd'hui le comptable ne peut pas corriger un prix saisi par erreur le jour même ; l'administrateur doit ajouter un prix daté de la veille puis retirer l'entrée fautive (`70-1b-1`, Q2 ; manuel `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex:173`). Le prix corrigé porte alors la date de la veille, ce qui est faux.

## Ce que le code fait aujourd'hui (lu à `075201d27`)

- **Ajout** — `kesh_db::repositories::products::add_price` (`crates/kesh-db/src/repositories/products.rs:~913`) : une date passée n'est permise qu'avec `may_rewrite` (administrateur connecté, jamais une clé d'API : `may_rewrite_prices`, `crates/kesh-api/src/routes/products.rs:~437`) ; aujourd'hui et le futur le sont à tous les rôles qui écrivent. Une date déjà portée est refusée par `uq_product_prices_product_date` (409 `PRODUCT_PRICE_DATE_TAKEN`) : **ajouter un prix à la date du jour quand il y en a déjà un est donc impossible**, d'où le besoin d'un geste de remplacement.
- **Retrait** — `remove_price` (`products.rs:~975`), route `DELETE /api/v1/products/{id}/prices/{price_id}` dans `admin_routes` (`crates/kesh-api/src/lib.rs:~605`) : administrateur connecté, clé exclue ; la dernière entrée n'est pas retirable (`ProductPriceLastEntry`).
- **Écran** — `frontend/src/lib/features/products/ProductPricesDialog.svelte` : `peutAjouter` (`:79`, Admin ou Comptable), boutons `price-remove`, panneau `price-remove-panel` (`:432-461`) ; client `products.api.ts`, règles `product-prices.ts`.
- **Journal d'audit — vérifié au code** : **oui, les deux gestes sont journalisés aujourd'hui**, dans la même transaction que l'écriture (un échec d'audit annule tout) : `product.price_added` (`validFrom`, `unitPrice`) et `product.price_removed` (`validFrom`, `unitPrice`), via `audit_log::insert_in_tx` ; les libellés vivent dans `crates/kesh-api/src/audit_labels.rs`, gardés par `crates/kesh-api/tests/audit_route_registry.rs` et `products_price_rights_e2e.rs`. L'acteur s'écrit par `NewAuditLogEntry::user(...)` : un appel par clé d'API s'y journalise **sous son créateur** (même défaut que #431, story 101-6 : à ne pas aggraver ni corriger ici).

## Objectif et critères d'acceptation (esquissés)

1. **AC-1** — La fenêtre des prix d'un article (`ProductPricesDialog`) montre **« Remplacer »** sur l'entrée dont `validFrom` est le jour de Zurich, pour les rôles Administrateur et Comptable ; **aucun** bouton « Remplacer » sur une entrée passée, ni pour Consultation ; la date du jour se relit à l'ouverture (précédent : la date proposée à l'ajout).
2. **AC-2** — Le geste ouvre un montant à saisir (même validation que l'ajout : `validate_unit_price`) et **remplace le montant de l'entrée du jour**, sa date inchangée. **Serveur** : une opération atomique, jugée sous le verrou de l'article (version optimiste, article actif), qui refuse toute entrée dont `valid_from` n'est pas le jour de Zurich (erreur dédiée, jamais un 500) et une entrée d'un autre article (404). Route probable : `PUT /api/v1/products/{id}/prices/{price_id}` (à décider à la fiche complète), hors `admin_routes`, rôle Comptable ou plus.
3. **AC-3** — **Journal d'audit** : l'action est journalisée dans la même transaction, **avec l'ancien et le nouveau montant** (`validFrom`, `previousUnitPrice`, `unitPrice`), sous une action propre (`product.price_replaced`, libellé dans `audit_labels.rs`, entrée au registre `audit_route_registry.rs`) plutôt qu'un couple retrait/ajout qui ne dirait pas qu'il s'agit d'une correction ; à confirmer à la fiche complète. Le journal se vérifie par un test.
4. **AC-4** — Le miroir `products.unit_price` et la `version` de l'article se mettent à jour comme pour l'ajout et le retrait ; une facture déjà validée ne bouge pas (elle fige son prix : lire `70-1b-2`).
5. **AC-5** — **Clés d'API** : à trancher à la fiche complète (l'ajout du jour est ouvert aux clés d'écriture, le retrait est fermé à toute clé) ; proposition : même règle que l'ajout du jour.
6. **AC-6** — **Manuel** (règle « toute règle visible s'écrit ») : `carnet-d-adresses.tex` (`:173`, la procédure par l'administrateur disparaît) et la phrase sur les droits (`:140`) ; guide de l'API `docs/api-external.md` pour la route neuve ; catalogues i18n des quatre locales ; vérification du manuel, PDF aplati compris.
7. **AC-7** — Recette visuelle (thème clair, base de démonstration) : l'entrée du jour avec son bouton, une entrée passée sans, le dialogue de remplacement, le refus.

## Rôles

| Rôle | Entrée du jour | Entrée passée |
|---|---|---|
| Administrateur | Remplacer | aucun bouton « Remplacer » (il garde Ajouter une date passée et Retirer) |
| Comptable | Remplacer | rien |
| Consultation | rien | rien |

## Fichiers probables

`crates/kesh-db/src/repositories/products.rs` (opération de remplacement, `DbError` neuf), `crates/kesh-api/src/routes/products.rs` et `crates/kesh-api/src/lib.rs` (route), `crates/kesh-api/src/audit_labels.rs` et ses gardes (`tests/audit_route_registry.rs`, `tests/products_price_rights_e2e.rs`), `crates/kesh-i18n/locales/*` (quatre locales), `frontend/src/lib/features/products/{ProductPricesDialog.svelte,product-prices.ts,products.api.ts,products.types.ts}` et leurs tests, `frontend/tests/e2e/` (articles), `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, `docs/api-external.md`. **Au moins cinq modules** (`kesh-db`, `kesh-api`, `kesh-i18n`, frontend, manuel) : la règle de splitting préventif est **déclarée** ; à la fiche complète, scinder serveur et écran si le recyclage se montre (précédent : 70-1c puis 70-1b-1).

## Limite connue, à consigner (remarque de Guy, 2026-12-10)

Remplacer le prix du jour réécrit une entrée de l'historique **sans laisser de trace sur ce que les autres ont déjà vu** : aujourd'hui, aucun document ne dépend du prix d'un article (la facture fige le sien à la saisie). **Si Kesh gère un jour les offres et les commandes des clients**, ce geste sera à revoir. Pistes : le remplacement est journalisé (AC-3), et chaque document fige son prix. À écrire au manuel en une phrase et à la fiche complète comme angle mort assumé.

## Questions à trancher à la fiche complète

- Q-a : action d'audit propre (`product.price_replaced`) ou couple `price_removed` + `price_added` dans la même transaction ? (recommandation : action propre).
- Q-b : clés d'API (AC-5).
- Q-c : le minuit : une fenêtre ouverte au passage de minuit tient une entrée « du jour » devenue passée ; le serveur refuse (AC-2), l'écran relit le jour à l'ouverture.
- Q-d : milestone : cette story entre-t-elle dans la release de l'Epic 70 (v0.27.0 provisoire) ou après ? Décision du Project Lead.

## Dev Agent Record

(à venir)

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-10 | Esquisse rédigée, statut `drafted`. Sprint-status et fichier d'epic mis à jour. |
