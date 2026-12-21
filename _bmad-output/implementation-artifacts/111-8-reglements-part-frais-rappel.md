# Story 111-8-reglements-part-frais-rappel : la liste des règlements rend la part de frais de rappel, et l'écran nomme le règlement qui empêche d'annuler un rappel

Status: ready-for-dev

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, sans développement. Code lu dans `kesh-rel0280` (tête `ad81a4500`, branche de la 0.28.0). Fichier d'epic : `_bmad-output/planning-artifacts/epic-111-corrections-bugs.md`. Branche de développement prévue : `story/111-8-reglements-part-frais-rappel`, partie de `main` après l'entrée de la 0.28.0. Issue : **#1826** (P3, `bug`). **Sans migration** ; release visée : celle qui suit la 0.28.0 (numéro provisoire), `c` (ajout d'un champ, aucune rupture).*

## Story

En tant qu'administrateur qui veut annuler un rappel de facture dont les frais sont déjà encaissés, je veux que Kesh me dise **quel règlement** a encaissé ces frais, afin de savoir lequel annuler d'abord, sans fouiller la liste.

## Prémisse (vérifiée au code, #1826 non corrigée)

- `InvoiceSettlementResponse` (`crates/kesh-api/src/routes/invoices.rs:1584-1604`) ne porte pas la part de frais : champs `id`, `journalEntryId`, `amount`, `settledOn`, `settlementType`, `writeOffNature`, `cancellable` et trois `cancelBlocked*`. Le mapping du handler (`:1633-1645`) ne lit pas `s.fee_amount`.
- La donnée existe : `InvoiceSettlement.fee_amount: Decimal` (`crates/kesh-db/src/entities/invoice_settlement.rs:35`), lue par `list_for_invoice` (`invoice_settlements.rs:638`, via `COLUMNS`) et rendue au handler par `services::factures::reglements` (`ReglementFacture.reglement`, `services/factures.rs:200-205`). **Aucun changement de service ni de repository** : un champ à poser dans la réponse.
- Le refus : `invoice_reminders::cancel_guarded_in_tx` (`invoice_reminders.rs:455-486`) refuse en `409 REMINDER_FEE_COLLECTED` quand `collected_fees` (`invoice_settlements.rs:721-737`, `SUM(fee_amount)` de **tous** les règlements de la facture, annulés absents car supprimés avec leur écriture) est > 0. Les règlements en cause sont donc exactement ceux dont `fee_amount > 0`.
- L'écran : `confirmCancelReminder` (`frontend/src/routes/(app)/invoices/[id]/+page.svelte:298-317`) affiche le seul message du serveur dans `data-testid="reminder-cancel-error"` (`:1938`). La page détient déjà `settlements` (`:323`, chargés à `:370`, drapeau `settlementsLoaded`) : **aucun appel de plus**. Le type TS est `InvoiceSettlementResponse` (`frontend/src/lib/features/invoices/invoices.types.ts:353-368`).

## Décision de conception (variante la plus simple)

1. **Champ `feeAmount`** (décimal en chaîne, **au centime** : la colonne est `DECIMAL(19,2)`, `migrations/20261130000001_dunning_fee_collection.sql:36`, alors qu'`amount` est `DECIMAL(19,4)` et sort sur quatre décimales ; `"0.00"` sans frais) ajouté à chaque élément de `GET /api/v1/invoices/{id}/settlements`. Ajout sans rupture : `c`.
2. **L'écran nomme le règlement dans la confirmation d'annulation du rappel**, sous le message du serveur : une ligne par règlement dont `feeAmount > 0` (date, mode, frais encaissés), tirée de `settlements` déjà chargée. Pas de colonne nouvelle dans la table des règlements, pas de bouton de renvoi : c'est le texte qui nomme.
3. **Les soldes (`write_off`) portent `feeAmount = "0.00"`** si la colonne le dit ; la fiche ne code aucune règle de plus (la règle D12 existe).

## Critères d'acceptation

- **AC1** — `GET /invoices/{id}/settlements` rend `feeAmount` pour chaque règlement : la part de frais encaissée (`"0.00"` pour un règlement sans frais ou un solde). Test d'API : une facture avec un règlement à frais (`fee_amount` > 0) et un sans frais ; le champ vaut la valeur écrite, au centime.
- **AC2** — **Cohérence avec le refus** : sur la même facture, l'annulation du rappel rend `409 REMINDER_FEE_COLLECTED` si et seulement si au moins un `feeAmount` de la liste est > 0 ; après annulation du règlement à frais, la liste ne le porte plus et l'annulation du rappel passe. Test d'API couvrant les deux états.
- **AC3** — Le champ ne change aucun autre champ de la réponse (`cancellable` et compagnons intacts) ; un client qui l'ignore ne voit rien changer (test : les clés existantes restent présentes avec leurs valeurs).
- **AC4** — À l'écran, sur un refus `REMINDER_FEE_COLLECTED`, la confirmation reste ouverte, affiche le message du serveur **et** nomme chaque règlement qui porte des frais : date du règlement et montant des frais, dans un bloc `data-testid="reminder-cancel-collected-by"`, une ligne `data-testid="reminder-cancel-collected-row"` par règlement. Deux règlements à frais : deux lignes.
- **AC5** — Si la liste des règlements n'est pas chargée (`settlementsLoaded` faux) ou ne contient aucun règlement à frais, le bloc est absent et le message du serveur seul s'affiche (comportement actuel) : rien ne casse, rien n'est inventé.
- **AC6** — Les textes existent dans les quatre locales (clé neuve `reminders-cancel-collected-by`, et la ligne), avec leur repli Svelte français ; `npm run lint-i18n-ownership` vert.
- **AC7** — Le guide de l'API (`docs/api-external.md`) décrit `feeAmount` à la liste des règlements ; le manuel dit que la confirmation nomme le règlement (tâche « Manuel »).

## Tâches (tests d'abord)

1. **Tests rouges.** (a) `crates/kesh-api/tests/` : test d'API de la liste des règlements avec un règlement à frais (AC1, AC2, AC3) — le monter sur le modèle des tests qui lisent `cancelBlockedDocumentId` (`reconciliation_e2e.rs:4373`) ; la mise en place d'un règlement à frais existe dans `crates/kesh-db/tests/dunning_fee_collection.rs` (à réutiliser, non à réinventer). (b) `frontend/src/routes/(app)/invoices/[id]/invoice-reminder-fees-page.test.ts` : étendre le test « refus REMINDER_FEE_COLLECTED » (`:646-658`) — règlements à frais présents (AC4), absents ou non chargés (AC5).
2. **API.** Ajouter `pub fee_amount: Decimal` à `InvoiceSettlementResponse` (`invoices.rs:1584`) avec sa doc (`///` : part de frais de rappel encaissée par ce règlement ; n'entre pas dans `amount`), et le poser dans le `.map` (`:1633`) : `fee_amount: s.fee_amount`.
3. **Types et écran.** `feeAmount: string` dans `invoices.types.ts:353` (JSDoc) ; dans `+page.svelte`, sous `reminder-cancel-error` (`:1936-1942`), le bloc des règlements à frais, calculé depuis `settlements` ; i18n des quatre locales (`crates/kesh-i18n/locales/*/messages.ftl`, près de `reminders-cancel-*`, FR : `fr-CH/messages.ftl:5593-5598`), `i18n-keys.test.ts` (compteur `sitesTotal` à recompter).
4. **E2E.** Compléter `frontend/tests/e2e/reminder-fees.spec.ts` : refus d'annulation d'un rappel à frais encaissés, le bloc nomme le règlement ; contrôles par `data-testid` uniquement.
5. **Manuel** (`.tex` seulement, règle unique, § ci-dessous).
6. **Guide de l'API** : `docs/api-external.md:1106` (liste des règlements), une phrase ; et la ligne `:3777`/`:1437` du refus renvoie à ce champ sans le répéter.
7. **Recette visuelle** : captures, base de démonstration, thème clair, hors dépôt (`kesh-gate-logs/e111/`) : confirmation d'annulation refusée avec un règlement à frais, avec deux règlements à frais, sans bloc (liste non chargée simulée si possible).

## Mutations (production)

- **M1** — retirer `fee_amount: s.fee_amount` du mapping (ou le fixer à zéro) : AC1 rougit.
- **M2** — le bloc de l'écran filtre mal (inversé, ou `>= 0`) ; le filtre se fait par **comparaison décimale** (`Big(feeAmount).gt(0)`), jamais par comparaison de chaînes (`!== "0.00"` deviendrait faux en silence si la colonne changeait d'échelle) : AC4 et AC5 rougissent (le règlement sans frais se nommerait).
- **M3** — le bloc ignore `settlementsLoaded` et affiche une liste périmée : le test AC5 rougit.

## Modules touchés

`kesh-api` (routes/invoices.rs), `frontend` (features/invoices, route `(app)/invoices/[id]`), `kesh-i18n` (catalogues). Trois : sous la règle de splitting. `kesh-db` en lecture seule.

## Manuel (une règle, une fois)

Fichier : `docs/manual/fr/chapitres/utilisateur/facturation.tex`, section de l'historique des rappels (`:1076-1092`), où la liste `keshrefus` porte déjà le refus R433 (`:1090`). Règle à ajouter, **à cet endroit seulement** : quand l'annulation d'un rappel est refusée parce que des frais sont encaissés, la confirmation reste ouverte et nomme le ou les règlements qui les ont encaissés (date et frais) ; il faut annuler ces règlements d'abord (renvoi à `\S\ref{sec:annuler-reglement}`). Dire aussi : si la liste des règlements ne s'est pas chargée, le message seul s'affiche. Ne rien répéter dans la section des règlements (`:916`).

## Notes de version (pour le CHANGELOG)

- **Rappels** : quand l'annulation d'un rappel est refusée parce que ses frais sont encaissés, la fenêtre nomme maintenant le règlement qui les a encaissés.
- **API** : `GET /invoices/{id}/settlements` rend un champ `feeAmount` par règlement (ajout, sans rupture).

## Angles morts assumés (écrits, non codés)

- Les règlements sont lus par la page à son chargement ; un règlement à frais saisi dans un autre onglet après coup n'apparaît dans le bloc qu'après relecture de la fiche. Le serveur refuse de toute façon avec son message ; rien ne fausse les comptes.
- Aucun lien de la ligne du bloc vers la ligne du règlement dans la table : le texte nomme, il ne guide pas (variante simple ; à rouvrir si l'usage le demande).

## Dépendances

Dépend de la 0.28.0 dans `main`. Recoupe l'Epic 112 par les catalogues i18n et `i18n-keys.test.ts` (compteurs à recompter après fusion ; le second arrivé résout).

## Questions pour Guy

Aucune bloquante. Recommandation : variante simple ci-dessus (texte dans la confirmation, pas de colonne ni de lien).

## Change Log

*(à tenir par le développement et les passes de revue)*

- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (V1-111-8-1) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `20261130000001_dunning_fee_collection.sql:36` (`fee_amount DECIMAL(19,2)`) contre `20260827000001_invoice_settlements.sql:54` (`amount DECIMAL(19,4)`). Corrigé : « comme `amount` » retiré, filtre de l'écran par comparaison décimale.
- **2026-12-21 — Passe P2 (Sonnet) : aucun finding sur cette fiche.** **Validation terminée** (P1 Opus 5.5 remédiée, P2 Sonnet sans finding au-dessus de LOW). Statut : ready-for-dev.
