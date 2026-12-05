# Story 89-7-article-taux-tva-inactif : La fiche d'un article garde son taux de TVA désactivé, et le dit (#1854)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-05 (Opus 5.5), sur `epic/89-corrections-p1-p2` à `f5d106b38` (code de `main` à `fd5834709`, v0.24.1). Validation P1 à venir (règle d'alternance : P1 complète, jamais Haiku). -->

## Story

En tant que **comptable qui corrige la fiche d'un article** (sa description, son prix),
je veux que **le taux de TVA enregistré sur l'article reste affiché et conservé même s'il a été désactivé depuis, avec un avis qui le dit**,
afin qu'**aucun enregistrement n'écrive en silence un autre taux, que les factures suivantes reprendraient**.

- Issue : [#1854](https://github.com/guycorbaz/kesh/issues/1854), **P1** (décision de Guy du 2026-12-05 : le taux de remplacement passe aux factures, donc aux comptes). Milestone `v0.25.0`. **Epic 89**, § *Réduction* du fichier d'epic : la 89-7 part avec la 89-1 dans la v0.25.0 si elle est prête ; sinon, **release dédiée juste après**, sans retarder la 89-1.
- **Story de correction** (une issue de comportement par story). **Aucune migration**, aucun changement de schéma, aucune règle de TVA changée : seul le **contrôle au `PUT` d'un article** devient conditionnel (« inchangé », patron D4 déjà en place pour le compte de produit du même handler).
- **Code de départ : `main`** (`fd5834709`), non l'Epic 70 (voir § *Recoupements*).
- Modules (production) : **deux** — `kesh-api` (`routes/products.rs`) et le frontend des articles (`frontend/src/routes/(app)/products/+page.svelte`), plus les catalogues i18n (quatre locales) et le manuel utilisateur. Sous la borne de la règle de splitting.

## Constats relus au code (`f5d106b38`, 2026-12-05)

### Le défaut à l'écran

- `frontend/src/routes/(app)/products/+page.svelte:317-319`, `openEdit` :
  ```ts
  formVatRate = vatOptions.some((o) => o.value === p.vatRate)
      ? p.vatRate
      : (vatOptions[0]?.value ?? '8.10');
  ```
  `vatOptions` ne porte que les taux **actifs** (`getVatRates()` → `GET /api/v1/vat-rates` sans `history`, `vat.rs:165-178` → `list_active_for_company`, `vat_rates.rs:48-61`, `ORDER BY rate DESC`). Un taux d'article absent de la liste est remplacé par la **première option** (en pratique la plus élevée, 8.10 % sur une société standard ; 0 % si c'est le seul taux actif restant), **sans avis**. L'enregistrement (`submitForm`, l. 426-438) envoie `vatRate: formVatRate` : le taux de remplacement est écrit.
- `openCreate` (l. 286-301) : `formVatRate = vatOptions[0]?.value ?? '8.10'`, et l'état initial de la page est `'8.10'` (l. 105). Ouvert **avant** la fin du chargement des taux, le dialogue garde `'8.10'` même si ce taux n'est plus actif ; rien ne le repointe sur une option active ensuite. Ce n'est pas silencieux (le serveur refuse le `POST`, voir ci-dessous), mais le refus est obscur.
- Le sélecteur (l. 741-755) : un seul `{#each vatOptions as opt (opt.value)}` avec `i18nMsg(opt.labelKey, opt.fallback)` (site **dynamique**, déjà compté dans `frontend/src/lib/shared/i18n-keys.test.ts`).
- Libellés : le `label` d'un taux est une **clé i18n** pour les quatre taux semés (`product-vat-normal`, etc. ; `20260428000001_vat_rates.sql:38-47`), dont le texte porte la valeur (« 8,10 % — Taux normal ») ; un taux créé par *Changer le taux* reçoit pour libellé sa catégorie (`vat.rs:303-310` ; `settings/vat-rates/+page.svelte:196-206` ne passe pas de `label`), et l'écran retombe sur `fallback` = `"<valeur> % — <libellé>"`.

### Ce que fait le serveur d'un taux inactif renvoyé **inchangé**

- `crates/kesh-api/src/routes/products.rs:408-417`, `update_product` : `vat::verify_vat_rates_against_db(&state.pool, company_id, &[v.vat_rate])` est appelé **sans condition**, avant même la lecture de l'état antérieur (`before`, l. 447).
- `crates/kesh-api/src/routes/vat.rs:79-108`, `verify_vat_rates_against_db` : `SELECT COUNT(DISTINCT rate) FROM vat_rates WHERE company_id = ? AND active = TRUE AND rate IN (…)` → un taux sans ligne **active** de même valeur rend `AppError::Validation(VAT_REJECTED_MSG)` (« Taux TVA non autorisé pour cette entreprise. », `400 VALIDATION_ERROR`). (`validate_vat_rate`/`find_active_by_rate`, `vat.rs:59-67`, `vat_rates.rs:65-79`, appliquent le même prédicat `active = TRUE` ; ils ne sont pas appelés par les articles.)
- **Donc aujourd'hui, renvoyer tel quel un taux inactif est refusé.** La correction de l'écran seule ne suffit pas : l'article deviendrait inéditable (ni renommable, ni reprisable) tant qu'on ne change pas son taux — c'est exactement le cas que D4 a écarté pour le compte de produit (commentaire l. 418-445).
- **Vocabulaire** (H1/M-4 de la validation P1) : à l'écran et au manuel, l'état s'écrit **« (désactivé) »**, comme #882 (`invoice-line-vat-rate-disabled-option`, « a été désactivé ») et l'écran *Taux de TVA* (*Désactiver*). Dans la fiche, « inactif » ne désigne que le prédicat serveur `active = FALSE`.
- « Désactivé » se juge **par valeur** : un taux est désactivé pour l'article quand **aucune** ligne `vat_rates` active de la société ne porte sa valeur. *Changer le taux* (écran *Taux de TVA*) clôt l'ancien par `validTo` en le laissant **actif** (`settings/vat-rates/+page.svelte:196-201`, `active: true`) : ce chemin ne produit pas le défaut ; seul *Désactiver* (`DELETE /vat-rates/{id}`, soft, `active = FALSE`) le produit.
- `create_product` (l. 380-406) contrôle le taux **sans condition** : à garder (aucun état antérieur à comparer).

### Ce que devient un article à taux inactif sur une facture (pourquoi le garder est sûr)

- `frontend/src/lib/components/invoices/InvoiceForm.svelte:556-570`, `onProductSelect` : la ligne reprend `p.vatRate` tel quel ; `inactiveRates` (l. 270-279) le détecte, le sélecteur l'affiche « { $rate }% (désactivé) » (l. 1254-1262, clé `invoice-line-vat-rate-disabled-option`) et `validateClient` (l. 742-753) **refuse** la facture en le disant (`invoice-line-vat-rate-disabled-error`) — traitement de #882 (v0.17.2). Le serveur refuse aussi (`verify_vat_rates_against_db` sans exemption sur les factures).
- Garder le taux inactif sur l'article ne peut donc **jamais** écrire une facture à ce taux : l'utilisateur choisit un taux actif sur la ligne, en le voyant. Le manuel le dit déjà (`facturation.tex:161`, R043 ; `:169`, R044).

## Décision de conception (variante retenue et motif)

L'orchestrateur a posé l'alternative : **(a)** le serveur accepte un taux **inchangé** au `PUT` (règle F14 de la 80-1a, patron D4 de ce même handler) ; **(b)** l'écran exige un choix explicite d'un taux actif avant d'enregistrer, sans toucher au serveur.

**Variante retenue : (a).** Motifs :

1. **C'est la règle déjà décidée** pour le même problème (80-1b, H1 ; 80-1a, F14) : en modification, le taux enregistré reste affiché, marqué « (désactivé) », et **renvoyé tel quel**. (b) contredirait cette règle et ferait diverger deux écrans voisins.
2. **(b) force l'utilisateur à changer un taux qu'il ne voulait pas toucher** pour corriger une faute de frappe ; sous contrainte, il prend la première option venue — c'est le défaut même, déplacé d'un clic. D4 a écarté ce raisonnement pour le compte de produit (`products.rs:418-430`).
3. **(a) est sûr** : le taux d'un article n'entre dans les livres que par une ligne de facture, qui refuse un taux inactif à l'écran et au serveur (§ *Constats*). Aucun chemin n'écrit une écriture au taux inactif.
4. **(a) est petit** : `before` est déjà lu par le handler (l. 447) ; le changement est de déplacer le contrôle du taux **après** la lecture et les deux gardes (archivé, version), et de le conditionner à `v.vat_rate != before.vat_rate` (`Decimal` : comparaison insensible à l'échelle, `8.1` = `8.10`).
5. **Contrat de l'API** : un `PUT` autrefois refusé (`400`) est accepté — un **assouplissement**, sans rupture (`c`). Le nouvel ordre des refus (archivé, puis version, puis taux s'il change, puis compte s'il change) rend un message plus juste dans les cas croisés ; aucun code d'erreur neuf.

**À la création**, rien ne retombe sur un taux inactif : la proposition par défaut est la **première option active** une fois les taux chargés (elle est visible, active, et l'utilisateur la voit avant d'enregistrer) ; jamais la constante `'8.10'`. Si la société n'a **aucun** taux actif, le sélecteur reste désactivé et l'enregistrement refusé par la garde existante (`submitForm`, l. 406-418). Pas de champ vide imposé (contrairement à la 80-1b, où le défaut proposé était 0 % et pouvait ne pas exister) : ici la proposition est toujours un taux actif réel.

## Critères d'acceptation

- **AC1 — Modification : le taux désactivé reste affiché.** En modification d'un article dont le taux (valeur) n'est porté par **aucun** taux actif de la société, **les taux actifs étant chargés** (`vatLoadState === 'ready'`), le sélecteur *Taux TVA* montre **ce taux, sélectionné**, sous forme d'une option ajoutée en fin de liste, marquée **« (désactivé) »**. Son libellé vient de `GET /api/v1/vat-rates?history=true`, **chargé à la demande** par `openEdit`, et seulement quand la valeur n'est pas déjà dans les taux actifs (le représentant de la valeur par `distinctVatRates`, même formule que les options actives : `i18nMsg(labelKey, fallback)`) ; si l'historique est indisponible (échec réseau) ou ne porte pas la valeur, le libellé est la valeur seule (`"7.70 %"`), toujours suivi de « (désactivé) ». Les options actives restent proposées, inchangées. **Pendant le chargement des taux actifs et en cas d'échec de ce chargement** (`'loading'`, `'error'`), **aucune** option « (désactivé) » ni aucun avis : l'écran n'affirme pas qu'un taux est désactivé tant qu'il ne le sait pas ; la valeur enregistrée reste dans `formVatRate`, et la garde de `submitForm` (taux en chargement ou en échec) refuse l'enregistrement comme aujourd'hui.
- **AC2 — Un avis sous le champ.** Tant que l'option « (désactivé) » est **sélectionnée**, un avis s'affiche sous le sélecteur, **à la place** de l'aide `product-form-vat-help` (« Taux suisses en vigueur depuis le 01.01.2024 », fausse pour un taux désactivé) : « Ce taux a été désactivé. L'article le garde tant que vous ne le changez pas ; une facture n'accepte pas de ligne à ce taux. » Le champ est relié à l'avis par `aria-describedby`. Choisir un taux actif fait disparaître l'avis ; revenir à l'option « (désactivé) » le rend (l'option reste dans la liste tant que le dialogue modifie cet article).
- **AC3 — Jamais de remplacement silencieux.** Aucun chemin de l'écran ne remplace le taux enregistré d'un article par un autre sans geste de l'utilisateur : `openEdit` pose `formVatRate = p.vatRate` **toujours** ; l'option « (désactivé) » est **dérivée** (`$derived`) de `editing`, de `vatLoadState` et des taux actifs — si les taux actifs arrivent **après** l'ouverture du dialogue (chargement lent), l'option apparaît **à leur arrivée** (`'ready'`), pas avant, sans que `formVatRate` soit réécrit. Le `disabled` du sélecteur et la garde de `submitForm` restent portés par les taux **actifs** (`vatOptions.length`), non par la liste affichée. Une société à `'ready'` sans aucun taux actif marque bien l'article « (désactivé) » (juste).
- **AC4 — Enregistrer renvoie le taux tel quel.** Enregistrer la fiche sans toucher au taux envoie **la valeur enregistrée** (`vatRate` identique) ; le serveur l'accepte (AC5) ; la fiche relue porte toujours le taux inactif.
- **AC5 — Serveur : le taux ne se recontrôle au `PUT` que s'il change.** Dans `update_product`, `verify_vat_rates_against_db` n'est appelé que si `v.vat_rate != before.vat_rate`, **après** la lecture de `before` et les gardes « archivé » et « version ». Un taux **inchangé** inactif passe (`200`) ; un taux **changé** vers une valeur inactive ou inconnue est refusé comme aujourd'hui (`400 VALIDATION_ERROR`, `VAT_REJECTED_MSG`), rien n'est écrit. `create_product` est inchangé (contrôle sans condition). Le commentaire D4 du handler est complété (le taux suit le même patron, renvoi à #1854) ; le commentaire du module de tests (l. 534-538) reste vrai.
- **AC6 — Création.** L'état initial de `formVatRate` n'est plus `'8.10'` : vide tant que les taux ne sont pas chargés ; `openCreate` pose la première option active si elle existe ; si le dialogue de création est ouvert **avant** la fin du chargement, la première option active est posée **dès leur arrivée**, et seulement si l'utilisateur n'a rien choisi (le motif `_vatPlaceholder` d'`InvoiceForm.svelte:104-125`, en plus simple : `formVatRate === ''` et `editing === null`). Aucune option inactive n'est jamais proposée à la création. La garde `vatOptions.length === 0` de `submitForm` reste.
- **AC7 — Manuel.** Voir § *Manuel* : la règle visible (AC1, AC2, AC4, et le refus au serveur d'un taux changé vers un taux désactivé) est écrite au chapitre du catalogue ; les promesses fausses relevées dans la même sous-section sont retirées.
- **AC8 — Notes de version.** Voir § *Notes de version*.

## Tests rouges d'abord

1. **Rust, intégration** (`crates/kesh-api/tests/products_revenue_account_e2e.rs`, à côté des deux sens de D4, mêmes aides `create_seeded_company`, `product_body`, `login`) — ou un fichier voisin `products_vat_rate_unchanged_e2e.rs` si le développement le juge plus lisible ; `#[sqlx::test(migrations = "../kesh-db/test-schema")]` :
   - **sens 1** `renaming_succeeds_when_unchanged_vat_rate_became_inactive` : article créé à `"2.60"` ; le taux 2.60 de la société est désactivé (`UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND rate = 2.60`, aide de test à côté d'`archive_account`) ; `PUT` qui change le **nom** et renvoie `vatRate: "2.60"` → `200`, nom changé, `vatRate` relu `"2.60"`. **Rouge** sur `main` (`400`).
   - **sens 2** `changing_vat_rate_to_inactive_is_rejected` : article à `"8.10"` ; 2.60 désactivé ; `PUT` avec `vatRate: "2.60"` → `400 VALIDATION_ERROR`, l'article relu garde `"8.10"`. Vert sur `main`, il garde la mutation M2 (prédicat inversé ou contrôle retiré).
   - **échelle** : sens 1 rejoué avec `vatRate: "2.6"` → `200` (comparaison `Decimal`, non textuelle).
   - **ordre** (le `PUT` doit **changer** le taux, sinon la condition « change » saute le contrôle quelle que soit sa place et le test est vide par construction) : (i) article **archivé**, `PUT` qui change le taux vers un taux **désactivé** → `ILLEGAL_STATE_TRANSITION`, non `VALIDATION_ERROR` ; (ii) article actif, `version` périmée, même `PUT` → `OPTIMISTIC_LOCK_CONFLICT` ; (iii) cas croisé (patron D4 du compte) : `PUT` qui change le taux vers un taux désactivé **et** le compte vers un compte invalide → le refus de **TVA** (`400 VALIDATION_ERROR`, `VAT_REJECTED_MSG`), le taux se contrôlant avant le compte. Un `PUT` qui **renvoie** un taux désactivé inchangé sur un article archivé ou à version périmée est aussi écrit, mais il ne prouve que l'absence de régression, non l'ordre.
2. **Vitest** (`frontend/src/routes/(app)/products/products-page.test.ts`, mocks existants ; ajouter `listVatRates` au mock de `$lib/features/vat-rates` — ou de `vat-rates.api` selon l'import retenu ; **sans cet ajout il est `undefined`**, l'échec est avalé et le test d'échec d'historique ne se distinguerait plus du cas nominal : le mock rend l'historique par défaut et le test d'échec le fait rejeter) :
   - taux actifs `8.10`, `2.60`, `0.00` ; historique avec en plus `7.70` (`label: 'normal'`, `active: false`) ; article à `7.70` ouvert en modification → le `<select>` a pour valeur `7.70`, l'option `7.70` porte « (désactivé) », l'avis de l'AC2 est visible ; **rouge** sur `main` (valeur `8.10`, aucun avis) ;
   - « Enregistrer » sans rien toucher → `updateProductMock` reçoit `vatRate: '7.70'` (AC4) ; **rouge** sur `main` (`'8.10'`) ;
   - choisir `2.60` → avis disparu ; revenir à `7.70` → avis revenu (AC2) ;
   - taux actifs résolus **après** l'ouverture du dialogue (promesse de `getVatRatesMock` résolue après le clic) → **avant** la résolution, aucune option « (désactivé) » et aucun avis ; **après**, valeur `7.70`, option « (désactivé) » présente (AC3) ;
   - **chargement des taux actifs et échec de ce chargement** (H1) : article ouvert pendant le chargement (`'loading'`), puis avec `getVatRates` en échec (`'error'`) → **aucune** option « (désactivé) », aucun avis, `formVatRate` reste à la valeur enregistrée ; même article ouvert une fois les taux chargés, valeur active (`8.10`) → aucune option « (désactivé) » ;
   - historique en échec → option « 7.70 % (désactivé) » (AC1, repli) ; historique **non demandé** quand la valeur est active (`listVatRates` non appelé à l'ouverture d'un article à `8.10`) ;
   - création : aucune option « (désactivé) », valeur = première option active ; création ouverte avant le chargement → première option active posée à l'arrivée (AC6) ;
   - le test existant « deux taux actifs de même valeur » (l. 482) et celui du libellé (l. 499) restent verts.
3. **E2E Playwright**, **fichier neuf** `frontend/tests/e2e/products-vat-inactive.spec.ts`, avec **son propre `seedTestState('with-company')`** : `vat-rates.spec.ts` compte exactement quatre options dans le sélecteur des articles, et un taux créé dans le même fichier le rougirait (motif écrit en tête de `vat-rates-form.spec.ts`, l. 11-13). Parcours :
   - par l'API (rôle Administrateur, `page.request` après connexion) : créer un taux **propre au test** — catégorie unique par exécution (`e2e-89-7-<horodatage>`), valeur absente de tout taux semé, actif ou non (par exemple `5.55`, et le test **vérifie la précondition** sur `GET /vat-rates?history=true` : aucune ligne **active** à cette valeur ; `validate_vat_rate` juge par valeur et `distinctVatRates` fusionne les doublons, sans quoi le test ne prouverait rien) ; créer un article à ce taux ; **désactiver** le taux (`DELETE /vat-rates/{id}` avec sa `version`). Ne toucher à **aucun** taux semé ;
   - **recharger** la page (`page.goto('/products')`) **après** la désactivation : le cache de session de `getVatRates` (`vat-rates.store.svelte.ts`) n'est pas invalidé par une mutation (§ *Voisins*, point 2) ;
   - ouvrir l'article en modification → `#form-vat-rate` a la valeur `5.55`, l'option porte « (désactivé) », l'avis est visible ; changer la description, enregistrer → succès ; relire (API ou rouvrir) → taux `5.55`. **Rouge** sur `main`.
   - axe-core sans violation sur le dialogue ouvert (patron de `products.spec.ts:78`).

## Mutations (au Dev Agent Record ; copie, mutation, `touch`, test, restauration, `touch`)

Chacune doit faire rougir un test **nommé** au Change Log :
- **M1 — le remplacement silencieux revient** : `openEdit` remet `vatOptions.some(…) ? p.vatRate : (vatOptions[0]?.value ?? …)` → Vitest (valeur et envoi) **et** E2E rougissent.
- **M2 — l'exemption serveur disparaît** : `verify_vat_rates_against_db` sans la condition « change » → le test Rust sens 1 rougit ; **M2-bis** : prédicat inversé (`==`) → le sens 2 rougit.
- **M3 — l'option « (désactivé) » n'est calculée qu'à l'ouverture** (valeur figée dans `openEdit` au lieu d'un `$derived`) → le test « taux résolus après l'ouverture » rougit.
- **M4 — l'ordre** : contrôle du taux replacé **avant les gardes** (après le `find_by_id`), condition « change » conservée → les cas (i) archivé (`ILLEGAL_STATE_TRANSITION` attendu) et (ii) version périmée (`OPTIMISTIC_LOCK_CONFLICT` attendu) rougissent, puisque leur `PUT` change le taux ; le cas croisé (iii) rougit si le compte est contrôlé avant le taux.
- **M5 — comparaison textuelle** (`to_string()` au lieu de `Decimal`) → le cas d'échelle `"2.6"` rougit.
- **M6 — la garde de chargement retirée** (l'option « (désactivé) » dérivée sans condition sur `vatLoadState === 'ready'`) → le test « chargement et échec » rougit.
- **M7 — le repli de création retiré** (plus de `$effect` qui pose la première option active, ou état initial remis à `'8.10'`) → le test « création ouverte avant le chargement » rougit.
- **M8 — l'avis non rendu** (option présente, bloc d'avis supprimé) → le test d'avis (AC2) rougit.

## Recette visuelle (CLAUDE.md § *Recette visuelle*)

Captures, thème clair, sur une base de **démonstration jetable** (jamais la base du NAS), rangées dans `kesh-gate-logs/e89/89-7/`, jointes au Dev Agent Record et au prompt de la revue de code :
1. **Avant** (code de `main`) : la fiche d'un article dont le taux a été désactivé — le sélecteur montre la première option active, sans avis.
2. **Après** : la même fiche — le taux enregistré sélectionné, « (désactivé) », l'avis sous le champ.
3. **Après** : la liste déroulante ouverte (options actives puis l'option « (désactivé) » en fin de liste).
4. **Après** : un taux actif choisi — l'avis disparu.
5. **Après** : le dialogue de création — aucune option « (désactivé) ».

## Manuel

- **Fichier** : `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, § *Catalogue produits* (l. 80-99), sous-section *Création d'un produit*. C'est la seule description de la fiche d'un article dans le manuel utilisateur (`grep -n -i 'catalogue' docs/manual/fr/chapitres/utilisateur/*.tex`). Le chapitre n'est pas encore réécrit en langage clair (Epic 77) : écrire dans le style du guide (`docs/manual/guide-de-redaction.md`), phrases courtes, sans « depuis la version X ».
- **Règle à ajouter** (puce *Taux TVA* ou paragraphe après la liste) : « Un taux désactivé depuis (écran *Taux de TVA*) reste affiché sur la fiche de l'article, suivi de *(désactivé)*, avec un avis. L'article garde ce taux tant que vous ne le changez pas : enregistrer la fiche pour une autre correction ne le remplace pas. Une facture n'accepte pas de ligne à ce taux (\S~\ref{sec:lignes-facture}) : choisissez un taux actif sur la ligne, ou changez le taux de l'article. Changer le taux d'un article pour un taux désactivé est refusé. »
- **Règles visibles de la même fiche à écrire** (M-3 ; chaque bord vérifié au code à la rédaction, ligne lue citée au Dev Agent Record) : (1) le **nom** : 255 caractères au plus (`MAX_NAME_LEN`) ; (2) la **description** : 1000 caractères au plus (`MAX_DESCRIPTION_LEN`) ; (3) un **nom déjà pris** par un autre article est refusé (garde de doublon, test Vitest existant) ; (4) un **article archivé** ne se modifie plus ; (5) le sélecteur **propose les taux actifs de la société** (écran *Taux de TVA*), et non plus la liste figée « 0 %, 2.6 %, 3.8 %, 8.1 % » ; (6) le **prix** et le **compte de produit** : règles déjà au manuel, relues sans les changer.
- **Promesses fausses de la même sous-section** (règle du 2026-12-05 : retirées dans la story qui les trouve, sans issue), relues contre le formulaire (`products/+page.svelte`, clés `product-form-*`) : les champs **« Code interne »** et **« Unité »** n'existent pas ; **« Désignation »** s'appelle **« Nom »** (`product-form-name`) ; le champ **« Description »** (`product-form-description`) manque ; **« Prix unitaire HT »** s'appelle **« Prix unitaire »**. Réécrire la liste sur les cinq champs réels (Nom, Description, Prix unitaire, Taux TVA, Compte de produit). Retirer de la puce du prix la phrase historique « Avant, `1.250` était lu… » et « Depuis la version 0.19.1 » (corps du manuel = dernière version). La légende de la capture `produit-nouveau.png` (« prix unitaire HT ») suit.
- **§ *Conditions de paiement* (l. 101-111) : promesse fausse confirmée, corrigée dans cette story** (M-2, T6-bis ; règle du 2026-12-05, sans issue). Le texte promet des « conditions standard » (Comptant, 30 jours net, 60 jours net, 10 jours 2 % escompte, personnalisées) qu'aucun écran, aucune liste ni aucune route ne définit. Ce qui existe : sur le **contact**, un texte libre ou un délai en jours dont Kesh génère le libellé (`contact-form-payment-terms-days*`) ; sur la **facture**, un texte libre de 255 caractères au plus, qui reprend celui du client s'il est vide (`InvoiceForm.svelte:1045`, `facturation.tex:71-72`). Remplacer la liste (l. 101-111) par ces deux phrases, relues contre le code. La brochure (`marketing-brochure.tex:386`) n'énumère que le mot : rien à changer.
- `docs/api-external.md` n'a **pas** de section des articles (seule la ligne du tableau des droits, l. 236) : rien à y écrire ; l'assouplissement va aux notes de version.
- Pas de manuel DE/IT/EN. **Le PDF ne se commite pas** dans la branche. Les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Notes de version

« Fiche d'un article : un taux de TVA désactivé depuis reste affiché, marqué *(désactivé)*, avec un avis ; il n'est plus remplacé en silence par le premier taux actif, que l'enregistrement écrivait et que les factures suivantes reprenaient (#1854). **Relisez le taux de vos articles** modifiés après la désactivation d'un taux : un article enregistré entre-temps a pu recevoir un autre taux. Les livres ne sont atteints que par une facture **validée** à ce taux de remplacement, alors actif : il n'y a rien à corriger de ce côté-là sans qu'une facture le montre, seulement l'article. API : `PUT /api/v1/products/{id}` accepte désormais un `vatRate` **inchangé** devenu désactivé (il était refusé en `400`) ; un taux **changé** reste contrôlé contre les taux actifs. »

*(Ce que fait l'utilisateur d'un article déjà faussé : CLAUDE.md, « un défaut qui a écrit faux se corrige dans les livres » ; ici, l'article se corrige à la main, et une facture déjà émise à un taux faux par un avoir. La note le dit en une phrase ; aucun script de rattrapage : Kesh ne garde pas l'historique du taux d'un article.)*

## Tâches

- [ ] **T0** — `git pull --ff-only` ; relire au code les lignes citées (le fichier peut avoir bougé) ; lire `frontend/src/lib/shared/i18n-keys.test.ts` (`ATTENDU`, `sitesTotal` l. 1448, `sitesNonResolus` l. 1449, test des sites non résolus) avant d'écrire un `i18nMsg`.
- [ ] **T1 — Serveur** (AC5) : `update_product` — déplacer `verify_vat_rates_against_db` après `before` et les deux gardes ; le conditionner à `v.vat_rate != before.vat_rate` ; compléter le commentaire D4. Tests Rust rouges puis verts (§ *Tests*, 1).
- [ ] **T2 — Écran** (AC1 à AC4, AC6) :
  - **charger l'historique à la demande** (L1), dans `openEdit`, seulement quand la valeur de l'article n'est pas dans les taux actifs (`listVatRates(true)`, hors du cache de session ; échec avalé en repli « valeur seule », sans `notifyError`) : pas de requête de plus à chaque visite du catalogue, et pas de course entre l'historique et l'ouverture ;
  - `openEdit` : `formVatRate = p.vatRate` sans condition ; **corriger dans le même patch les commentaires devenus faux** (L3) : celui de `openEdit` (« Fallback défensif si le backend retourne un taux hors store actuel », l. 316) et celui de `submitForm` (« reste à sa valeur initiale `'8.10'` », l. 404), par un grep de la valeur `'8.10'` sur `products/+page.svelte` ;
  - un `$derived` des options **affichées** : les options actives, plus, **si `vatLoadState === 'ready'`**, `editing` et que sa valeur n'est pas active (comparaison de chaînes : `products.vat_rate` et `vat_rates.rate` sont deux `DECIMAL(5,2)` sérialisés par la même feature `serde-str`), une entrée `{ value, labelKey, fallback, inactive: true }` ; **`disabled` et la garde de `submitForm` restent sur `vatOptions.length`** (taux actifs), non sur la liste affichée ; patron #882 de `InvoiceForm.svelte:270-279` (`vatOptions.length === 0 ? [] : …`) ;
  - **un seul `{#each}`** dans le `<select>`, qui rend le suffixe « (désactivé) » par une clé **littérale** (`product-form-vat-inactive-option = { $label } (désactivé)`) : ne pas ajouter de second site dynamique `i18nMsg(variable, …)` ; recompter `sitesTotal` depuis la source après le changement ;
  - l'avis (`product-form-vat-inactive-help`), `aria-describedby` ;
  - création : état initial `''`, `openCreate`, `$effect` de repli (AC6).
- [ ] **T3 — i18n** : deux clés neuves (`product-form-vat-inactive-option`, `product-form-vat-inactive-help`) dans les **quatre** locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), dans le bloc des clés `product-form-*` (l. 599-609 en fr-CH) ; **le terme suit les traductions de la clé #882** (`invoice-line-vat-rate-disabled-option`) : fr « (désactivé) », de « (deaktiviert) », it « (disattivato) », en « (deactivated) » ; l'avis suit « a été désactivé » / « wurde deaktiviert » / « è stato disattivato » / « has been deactivated » ; les identifiants de clé gardent `inactive` ; `npm run lint-i18n-ownership`.
- [ ] **T4 — Tests** Vitest et E2E (§ *Tests*, 2 et 3), rouges sur `main` puis verts.
- [ ] **T5 — Mutations** M1 à M8 (§ *Mutations*).
- [ ] **T6 — Manuel** (§ *Manuel*) : règle visible, règles visibles de la fiche (M-3) et promesses fausses ; `make fr` dans `docs/manual/` pour vérifier la compilation, **sans commiter le PDF**.
- [ ] **T6-bis — Manuel, § *Conditions de paiement*** (`carnet-d-adresses.tex:101-111`, M-2) : remplacer la liste de « conditions standard » par les deux phrases exactes du § *Manuel* (texte libre ou délai en jours sur le contact ; texte libre de 255 caractères au plus sur la facture, repris du client s'il est vide), relues contre `contacts/+page.svelte` et `InvoiceForm.svelte`. Promesse fausse retirée dans la story qui touche le chapitre, sans issue.
- [ ] **T7 — Recette visuelle** (§ *Recette visuelle*).
- [ ] **T8 — Gates** : gate complet (`cargo fmt`, `build`, `clippy -D warnings`, tests du workspace — CLAUDE.md § *Test Locally First*), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), **E2E complète** au dernier commit de code ; base remise à zéro avant le gate complet ; « vert » au sens de `docs/testing.md` § *Les échecs attendus*.

## Dev Notes

### Ce qui doit être préservé

- **D4 du compte de produit** (`products.rs:418-487`) : condition « compte change », et les tests `renaming_succeeds_when_unchanged_account_became_invalid` / `changing_account_to_invalid_is_rejected` restent verts ; le taux rejoint ce patron, il ne le remplace pas.
- **L'ordre des erreurs** commenté l. 452-472 (archivé, puis version, puis contrôles de champs) : le taux entre **après** ces gardes, comme le compte.
- **La garde de soumission** (`submitForm`, l. 402-418 : taux en chargement ou en échec) et ses deux messages.
- **`distinctVatRates`** (revue 64-1) : une option par valeur ; l'option inactive n'existe que si sa valeur n'est **pas** dans les options actives, il n'y a donc jamais de clé `{#each}` en double.
- **Le prix rouvert** (`openEdit`, l. 306-315) et le compte (`formRevenueAccountId`, chargé avec les archivés, `fetchAccounts(true)`) ne changent pas.
- Le reset du compte à la création (`openCreate`, commentaire ⚠️ l. 292-296) reste.

### Angles morts assumés (CLAUDE.md, « Les cas rares s'écrivent »)

- **Société sans aucun taux actif** : le sélecteur reste désactivé et aucune fiche d'article ne s'enregistre (garde existante, `submitForm` l. 406-418) ; la garde affiche alors « Chargement des taux TVA en cours » (`vatLoadState === 'ready'` avec une liste vide), message inexact. Cas qui n'arrive que si l'administrateur désactive tous les taux, et qui ne fausse rien : **angle mort assumé**, non codé, recopié au Dev Agent Record.
- **Cache de session périmé** (§ *Voisins*, point 2) : un taux désactivé dans la même session reste proposé comme actif jusqu'au rechargement ; un `PUT` qui le **garde** passe (AC5), un `PUT` ou `POST` qui le **choisit** est refusé par le serveur avec son message. Rien n'est écrit faux.

### Recoupements

- **Epic 70** (`epic/70-factures-recurrentes`, release v0.25.0 aussi, pas encore dans `main`) : la **70-1b-1** (fiche de l'article, prix datés, *drafted*) **réécrit** `products/+page.svelte` (dont `openEdit`) ; les 70-1a et 70-1c ont déjà modifié `update_product` dans la branche d'epic (l. 627-700 de la branche : `product_type` entre `validate_common` et `verify_vat_rates_against_db`, même appel sans condition). **La 89-7 part de `main`** (règle : une fiche dont le code change dans un epic absent de `main` se valide après son entrée ; ici, c'est l'Epic 70 qui réécrit, la 89-7 corrige le code de `main`). **Le second arrivé résout**, en gardant les deux intentions : l'exemption « inchangé » du taux et l'option inactive dérivée doivent survivre à la réécriture de la 70-1b-1. **À signaler à l'orchestrateur pour la fiche 70-1b-1** : elle doit reprendre AC1 à AC4 et AC6, et ses tests nommés ici.
- **Ce que la 70-1b-1 devra reprendre** (L4 ; la fiche 70-1b-1 n'est pas modifiée ici, l'orchestrateur relaiera) : (1) sa phrase « tracé par #1854 (P2), la story garde le comportement existant » (`70-1b-1:137`) est **périmée** : #1854 est **P1** et corrigé par la 89-7 ; (2) la réécriture de `openEdit` (relecture de l'article, E5) doit **porter** la réconciliation de la 89-7 : `formVatRate = p.vatRate` **inconditionnel**, option « (désactivé) » **dérivée** (`$derived`, seulement à `vatLoadState === 'ready'`), avis (AC2) et chargement de l'historique à la demande ; elle reprend AC1 à AC4 et AC6 et leurs tests nommés ; (3) côté serveur, l'exemption « taux inchangé » (AC5) doit survivre dans `update_product` de la branche d'epic (l. 627-700 : `product_type` entre `validate_common` et le contrôle du taux).
- **Réserve de sûreté pour les factures générées** (axe 1 de la validation P1) : l'assouplissement du `PUT` d'un article ne protège **aucun** chemin qui reprend ce taux sans passer par une facture saisie. La **génération de factures récurrentes** (Epic 70, qui reprend le taux de l'article) et le **lot du mois des baux** (80-2a, qui reprend celui du bail) **devront passer par la même vérification serveur** (`verify_vat_rates_against_db`, qui refuse un taux désactivé) ; un article ou un bail au taux désactivé ne produit jamais de brouillon à ce taux, il est rendu au compte rendu. Écrit au fichier d'epic de l'Epic 80 (ligne de la 80-2a) ; **pour l'Epic 70, la phrase est ici seulement : l'orchestrateur la relaie** à la fiche de génération des factures récurrentes.
- **Epics 81 à 88 (TVA, contributeur)** : leur liste de fichiers communs nomme `vat.rs` et `vat_rates.rs` — **la 89-7 ne les modifie pas** (elle appelle `verify_vat_rates_against_db` et `listVatRates`, sans en changer le code). Elle touche le choix du taux d'un article : à mentionner dans le message de synchronisation.
- **80-1b** (écran du bail, *drafted*) : même règle H1, **même terme « (désactivé) »** (fiche alignée le 2026-12-06) ; pas de fichier commun hors catalogues i18n (chacun son bloc).

### Voisins relevés (à ouvrir par l'orchestrateur, une issue par problème ; **hors périmètre**)

Grep `vatOptions[0]`, `Options[0]?.value`, `.some((o) => o.value ===`, `getVatRates`, `listVatRates`, `vatRate =` sur `frontend/src` (2026-12-05) :
1. **Aucun autre remplacement silencieux d'un taux enregistré.** `InvoiceForm.svelte` (facture client, brouillon compris) : traité par #882 (option « (désactivé) », refus au client et au serveur) ; son repli `DEFAULT_VAT` / `_vatPlaceholder` (l. 80, 104-125) ne touche que des lignes **neuves** créées avant le chargement. **Avoir** : pas de choix de taux à l'écran (repris de la facture). **Facture fournisseur** (`SupplierInvoiceForm.svelte:280-288`, `extraRates`, l. 1178-1187 ; `supplier-invoice-form.ts:296-302`) : le taux d'une ligne absent des taux actifs reste proposé et sélectionné — pas de remplacement ; **mais** l'option n'est pas marquée « inactif » et aucun avis ne le dit (P4, cosmétique, éventuellement P3 si le serveur la refuse à l'enregistrement : à vérifier au code avant d'ouvrir). `VatPurchaseAssistant.svelte` : assistant de calcul, aucun taux enregistré relu.
2. **Cache de session des taux non invalidé après une mutation** : `settings/vat-rates/+page.svelte` (créer, changer, désactiver) n'appelle pas `resetVatRatesCache()` (seuls `auth.svelte.ts:240, 270` l'appellent) ; un taux désactivé reste proposé comme actif sur les articles et les factures jusqu'au rechargement, et le serveur refuse ensuite le choix. Comportement faux sans effet sur les comptes (refus visible) : P2 ou P3, à l'arbitrage de l'orchestrateur.
3. **Fichier d'epic** : le paragraphe sous le tableau des stories disait « #1854 passe à l'Epic 90 » ; annoté par cette fiche (retour dans l'Epic 89 le 2026-12-05, § *Réduction*).

### Références

- [Source: `frontend/src/routes/(app)/products/+page.svelte`:37-76, 105, 286-322, 396-438, 741-755]
- [Source: `crates/kesh-api/src/routes/products.rs`:380-500]
- [Source: `crates/kesh-api/src/routes/vat.rs`:38-108, 160-179, 303-310]
- [Source: `crates/kesh-db/src/repositories/vat_rates.rs`:29-79]
- [Source: `frontend/src/lib/components/invoices/InvoiceForm.svelte`:75-125, 262-279, 556-570, 736-756, 1238-1262] (patron #882)
- [Source: `frontend/src/lib/features/vat-rates/vat-rates.distinct.ts`, `vat-rates.api.ts`, `vat-rates.store.svelte.ts`]
- [Source: `crates/kesh-api/tests/products_revenue_account_e2e.rs`:440-560] (patron D4, deux sens)
- [Source: `frontend/src/routes/(app)/products/products-page.test.ts`] ; [Source: `frontend/tests/e2e/products.spec.ts`, `vat-rates.spec.ts`, `vat-rates-form.spec.ts`:11-13]
- [Source: `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`:80-99 ; `facturation.tex`:146-170]
- [Source: `/home/gcorbaz/devel/kesh-80-1a/_bmad-output/implementation-artifacts/80-1b-fiche-de-bail-ecran.md`, H1 ; `80-1a-fiche-de-bail.md`, F14]
- [Source: `_bmad-output/planning-artifacts/epic-89-corrections-p1-p2.md`, § *Réduction*]

## Change Log

- 2026-12-05 — Fiche écrite (bmad-create-story, Opus 5.5) sur `epic/89-corrections-p1-p2` à `f5d106b38`. Variante (a) retenue (exemption serveur « inchangé », patron D4/F14), motifs au § *Décision de conception*. Statut `drafted` ; validation P1 à venir.
- 2026-12-06 — Validation P1 (Sonnet) 0/1/4/5, remédiée en un lot (Opus 5.5) : **H1** option « (désactivé) » conditionnée à `vatLoadState === 'ready'` (AC1, AC3, T2, test « chargement et échec », M6) ; **M-1** test d'ordre : le `PUT` change le taux (archivé, version, cas croisé avec le compte), M4 reformulée ; **M-2** promesse fausse des conditions de paiement retirée dans la story (T6-bis), point 3 des « voisins » supprimé ; **M-3** règles visibles de la fiche ajoutées à T6 (255, 1000, doublon, archivé, taux proposés) ; **M-4** terme « (désactivé) » partout, traductions de #882 dans les quatre locales, fiche 80-1b alignée (commit séparé, refs #223) ; **L1** historique chargé à la demande ; **L2** mutations M7 (repli de création) et M8 (avis) ; **L3** commentaires obsolètes à corriger (grep `'8.10'`) ; **L4** ce que la 70-1b-1 devra reprendre (Dev Notes, fiche non touchée) ; **L5** notes de version complétées ; **réserve de l'axe 1** (génération récurrente, lot des baux) écrite aux Dev Notes et au fichier d'epic 80. Une passe de plus requise (Opus, règle d'alternance).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
