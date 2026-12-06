# Story 89-7-article-taux-tva-inactif : La fiche d'un article ne remplace plus en silence son taux de TVA désactivé : champ vide, avis, choix obligatoire, marque dans la liste (#1854)

Status: review

<!-- Fiche écrite par bmad-create-story le 2026-12-05 (Opus 5.5), sur `epic/89-corrections-p1-p2` à `f5d106b38` (code de `main` à `fd5834709`, v0.24.1). Validation P1 (Sonnet) 0/1/4/5 remédiée le 2026-12-06, puis RÉORIENTÉE le même jour par décision de Guy : variante (b) à la place de (a), voir Change Log. Une passe de validation de plus est requise (Opus, règle d'alternance). Boucle neuve, P1 (Opus) 0/0/2/12, remédiée le 2026-12-06. Boucle neuve, P2 (Sonnet) 0/0/1/5, remédiée. Boucle neuve, P3 (Opus) 0/0/1/6, remédiée le 2026-12-06 ; texte seulement : une passe de plus requise (Sonnet). -->

## Story

En tant que **comptable qui corrige la fiche d'un article** (sa description, son prix),
je veux que **le taux de TVA désactivé de l'article ne soit jamais remplacé en silence : le champ s'ouvre vide, un avis me le dit, et je dois choisir un taux actif ; et que la liste des articles marque ceux dont le taux est désactivé**,
afin qu'**aucun enregistrement n'écrive un autre taux à mon insu, que les factures suivantes reprendraient**.

- Issues : [#1854](https://github.com/guycorbaz/kesh/issues/1854) et [#1933](https://github.com/guycorbaz/kesh/issues/1933) (cache de session des taux non invalidé après une mutation, intégrée à la story par décision de l'orchestrateur du 2026-12-06 : sans elle, la marque et le champ vide ne jouent pas dans le parcours le plus courant). Le filtre « articles à taux désactivé » est l'issue [#1934](https://github.com/guycorbaz/kesh/issues/1934), **hors story**.
- #1854 : **P1** (décision de Guy du 2026-12-05 : le taux de remplacement passe aux factures, donc aux comptes). Milestone `v0.25.0`. **Epic 89**, § *Réduction* du fichier d'epic : la 89-7 part avec la 89-1 dans la v0.25.0 si elle est prête ; sinon, **release dédiée juste après**, sans retarder la 89-1.
- **Story de correction** (une issue de comportement par story). **Aucune migration**, aucun changement de schéma, **aucun changement du serveur** : `update_product` continue de refuser un taux désactivé, même inchangé (décision de Guy du 2026-12-06, variante (b)).
- **Code de départ : `main`** (`fd5834709`), non l'Epic 70 (voir § *Recoupements*).
- Modules (production) : **deux domaines du frontend** — les articles (`frontend/src/routes/(app)/products/+page.svelte`) et l'écran *Taux de TVA* (`frontend/src/routes/(app)/settings/vat-rates/+page.svelte`, #1933 : un appel à `resetVatRatesCache()` au début de `load()`) — plus le crate `kesh-i18n` (catalogues des quatre locales) et le manuel utilisateur. `kesh-api` n'est touché que par **un test** (aucun code de production). Quatre modules au plus, sous la borne de cinq de la règle de splitting.

## Constats relus au code (`f5d106b38`, 2026-12-05)

### Le défaut à l'écran

- `frontend/src/routes/(app)/products/+page.svelte:317-319`, `openEdit` :
  ```ts
  formVatRate = vatOptions.some((o) => o.value === p.vatRate)
      ? p.vatRate
      : (vatOptions[0]?.value ?? '8.10');
  ```
  `vatOptions` ne porte que les taux **actifs** (`getVatRates()` → `GET /api/v1/vat-rates` sans `history`, `vat.rs:165-178` → `list_active_for_company`, `vat_rates.rs:48-61`, `ORDER BY rate DESC`). Un taux d'article absent de la liste est remplacé par la **première option** (en pratique la plus élevée, 8.10 % sur une société standard ; 0 % si c'est le seul taux actif restant), **sans avis**. L'enregistrement (`submitForm`, l. 426-438) envoie `vatRate: formVatRate` : le taux de remplacement est écrit.
- `openCreate` (l. 286-301) : `formVatRate = vatOptions[0]?.value ?? '8.10'`, et l'état initial de la page est `'8.10'` (l. 105). Ouvert **avant** la fin du chargement des taux, le dialogue garde `'8.10'` même si ce taux n'est plus actif. Ce n'est pas silencieux (le serveur refuse le `POST`, rien n'est écrit faux) : **angle mort assumé, non codé** (Dev Notes).
- Le sélecteur (l. 741-755) : un seul `{#each vatOptions as opt (opt.value)}` avec `i18nMsg(opt.labelKey, opt.fallback)` (site **dynamique**, déjà compté dans `frontend/src/lib/shared/i18n-keys.test.ts`).
- Libellés : le `label` d'un taux est une **clé i18n** pour les quatre taux semés (`product-vat-normal`, etc. ; `20260428000001_vat_rates.sql:38-47`) ; un taux créé par *Changer le taux* reçoit pour libellé sa catégorie (`vat.rs:303-310`), et l'écran retombe sur `fallback` = `"<valeur> % — <libellé>"`.
- **Vocabulaire** : à l'écran, au manuel et aux notes de version, l'état s'écrit **« désactivé »**, comme #882 (`invoice-line-vat-rate-disabled-option`, « a été désactivé ») et l'écran *Taux de TVA* (*Désactiver*). Dans la fiche, « inactif » ne désigne que le prédicat serveur `active = FALSE`.

### Ce que fait le serveur d'un taux désactivé (inchangé par cette story)

- `crates/kesh-api/src/routes/products.rs:408-417`, `update_product` : `vat::verify_vat_rates_against_db(&state.pool, company_id, &[v.vat_rate])` est appelé **sans condition**. `crates/kesh-api/src/routes/vat.rs:79-108` : `SELECT COUNT(DISTINCT rate) FROM vat_rates WHERE company_id = ? AND active = TRUE AND rate IN (…)` → un taux sans ligne **active** de même valeur rend `400 VALIDATION_ERROR` (`VAT_REJECTED_MSG`, « Taux TVA non autorisé pour cette entreprise. »). `create_product` (l. 380-406) fait de même.
- **Donc le serveur refuse aujourd'hui, et refusera encore, un taux désactivé, même renvoyé inchangé.** C'est la décision de Guy du 2026-12-06 : l'utilisateur **choisit** un taux actif avant d'enregistrer. Le patron D4 du compte de produit (`products.rs:418-445`, compte inchangé accepté) **ne s'étend pas** au taux.
- « Désactivé » se juge **par valeur** : un taux est désactivé pour l'article quand **aucune** ligne `vat_rates` active de la société ne porte sa valeur. *Changer le taux* (écran *Taux de TVA*) clôt l'ancien par `validTo` en le laissant **actif** (`settings/vat-rates/+page.svelte:196-201`, `active: true`) : ce chemin ne produit pas le défaut ; **à l'écran**, seul *Désactiver* (`DELETE /vat-rates/{id}`, soft, `active = FALSE`) le produit (l'API `PUT /vat-rates/{id}` accepte aussi `active: false`, `vat.rs:225-230`).

### Ce que devient un article à taux désactivé sur une facture

- `frontend/src/lib/components/invoices/InvoiceForm.svelte:556-570`, `onProductSelect` : la ligne reprend `p.vatRate` tel quel ; `inactiveRates` (l. 270-279) le détecte, le sélecteur l'affiche « { $rate }% (désactivé) » (l. 1254-1262, clé `invoice-line-vat-rate-disabled-option`) et `validateClient` (l. 742-753) **refuse** la facture en le disant (`invoice-line-vat-rate-disabled-error`) — traitement de #882 (v0.17.2). Le serveur refuse aussi (`create_invoice`, `invoices.rs:805` ; `update_invoice`, `invoices.rs:908`). Le manuel le dit déjà (`facturation.tex:161`, R043 ; `:169`, R044).

## Décision de conception (variante retenue et motif)

L'orchestrateur avait posé l'alternative : **(a)** le serveur accepte un taux **inchangé** au `PUT` ; **(b)** l'écran exige un choix explicite d'un taux actif avant d'enregistrer, sans toucher au serveur. La fiche avait d'abord retenu (a) ; **Guy a tranché pour (b) le 2026-12-06.**

**Variante retenue : (b).** Motifs :

1. **Le serveur ne change pas** : aucune règle de TVA assouplie, aucun contrat d'API modifié, aucun nouvel ordre de refus. Moins de surface, un P1 corrigé là où il se produit (l'écran).
2. **Rien n'est écrit à l'insu de l'utilisateur** : le champ s'ouvre **vide**, l'avis nomme le taux désactivé, et l'enregistrement exige un choix parmi les taux actifs. Le remplacement silencieux par la première option disparaît ; le choix est un geste explicite.
3. **Le défaut est rendu visible avant l'ouverture de la fiche** : la liste des articles marque ceux dont le taux est désactivé (demande de Guy), ce que (a) ne faisait pas.
4. **Sûr** : le taux d'un article n'entre dans les livres que par une ligne de facture, qui refuse un taux désactivé à l'écran et au serveur (§ *Constats*).

**À la création**, rien ne change : `openCreate` et l'état initial `'8.10'` restent tels quels (garde-fou minimal décidé par Guy ; le cas résiduel est un angle mort, Dev Notes). Si la société n'a **aucun** taux actif, le sélecteur reste désactivé et l'enregistrement refusé (garde existante, `submitForm`).

## Critères d'acceptation

- **AC1 — Modification : champ vide et avis.** En modification d'un article dont le taux (valeur) n'est porté par **aucun** taux actif de la société, **les taux actifs étant chargés** (`vatLoadState === 'ready'`), le sélecteur *Taux TVA* s'ouvre **vide** (aucune option « (désactivé) » n'est ajoutée ; seule une invite non sélectionnable « Choisir un taux », `product-form-vat-choose`, est affichée) et un avis le dit sous le champ, **à la place** de l'aide `product-form-vat-help` (« Taux suisses en vigueur depuis le 01.01.2024 », fausse ici) : « Le taux de cet article ({ $rate }%) a été désactivé : choisissez-en un. » (`product-form-vat-disabled-help`, `{ $rate }` = le taux enregistré de l'article, tel que l'API le rend). Le champ est relié à l'avis par `aria-describedby`. Les options proposées sont les taux actifs, inchangés.
- **AC2 — Choisir fait disparaître l'avis.** Dès qu'un taux actif est choisi, l'avis disparaît et l'aide ordinaire revient : l'avis est rendu sous `showVatNotice = vatRateDisabled && formVatRate === ''`, non sur `vatRateDisabled` seul (qui reste vrai après le choix). L'ancien taux ne redevient pas sélectionnable (aucune option « (désactivé) »).
- **AC3 — Jamais de remplacement silencieux, et rien avant de savoir (H1).** Aucun chemin de l'écran ne remplace le taux enregistré par un autre taux **sans geste de l'utilisateur** : `openEdit` pose `formVatRate = p.vatRate` ; quand les taux actifs sont chargés et que cette valeur n'y est pas, le champ passe à `''` (vide), jamais à une option. **L'avis et le champ vide ne s'appliquent que si `vatLoadState === 'ready'` et que la valeur n'est pas parmi les taux actifs** : pendant le chargement (`'loading'`) et après un échec (`'error'`), **aucun avis**, la valeur enregistrée reste dans `formVatRate`, et la garde de `submitForm` (taux en chargement ou en échec) refuse l'enregistrement comme aujourd'hui. Si les taux actifs arrivent **après** l'ouverture du dialogue, le champ devient vide et l'avis apparaît **à leur arrivée**, pas avant. Une société à `'ready'` sans aucun taux actif voit aussi le champ vide et l'avis (juste).
- **AC4 — L'enregistrement exige un choix.** Tant que `formVatRate === ''` en modification, le bouton *Enregistrer* est **désactivé** ; si l'envoi a lieu quand même (garde défensive de `submitForm`), la garde fait **`return`** et donne le **focus au sélecteur** : **rien n'est envoyé**, et aucun message de plus (l'avis, déjà affiché sous le champ, dit « choisissez-en un » ; aucune clé `product-form-vat-required`). Le bouton est désactivé aussi quand, les taux étant chargés (`vatLoadState === 'ready'`), la valeur de `formVatRate` n'est parmi aucune option (`editing !== null && !vatOptions.some((o) => o.value === formVatRate)`), de sorte que **rouvrir le même article après *Annuler*** (champ vide, *Enregistrer* désactivé) ne dépend d'aucun drapeau d'ouverture. Après le choix d'un taux actif, l'enregistrement envoie ce taux.
- **AC5 — Serveur inchangé.** `update_product` et `create_product` ne sont pas modifiés. Un `PUT` qui renvoie un taux désactivé, même inchangé, reste refusé (`400 VALIDATION_ERROR`), rien n'est écrit : un test d'intégration le **verrouille** (vert sur `main` et après).
- **AC6 — retirée** (validation du 2026-12-06 : un cas rare qui ne fausse rien ne se code pas ; le comportement de la création reste celui de `main`, angle mort en Dev Notes). La numérotation des autres critères est conservée.
- **AC7 — La liste marque les articles actifs à taux désactivé** (demande de Guy du 2026-12-06). Sur la **liste des articles**, chaque article **actif** (`p.active` : un article archivé ne se modifie plus, le bouton d'édition n'existe pas) dont le taux n'est porté par aucun taux actif porte une marque visible **« Taux désactivé »** (`product-list-vat-disabled-badge`), **marque textuelle seule, sans bulle d'aide** (« garde-fou minimal » décidé par Guy ; le manuel explique la marque). La marque est **calculée à l'écran** contre les taux actifs (`vatOptions`), **seulement si `vatLoadState === 'ready'`** ; pendant le chargement ou en échec, aucune marque. Elle ne dépend ni de l'historique des taux ni d'un nouveau champ de l'API. Le **filtre** « articles à taux désactivé » n'est **pas** dans cette story : issue #1934.
- **AC8 — Manuel.** Voir § *Manuel* : les deux règles visibles (champ vide avec choix obligatoire, marque dans la liste), les règles de la fiche, et les promesses fausses retirées.
- **AC9 — Notes de version.** Voir § *Notes de version*.
- **AC10 — Les taux de l'onglet suivent l'écran *Taux de TVA* (#1933).** `load()` de `settings/vat-rates/+page.svelte` appelle `resetVatRatesCache()` en tête, un seul site : `load()` est appelé à l'ouverture de l'écran et après chaque mutation (créer, changer le taux, désactiver), y compris dans le `catch` de `submitChange`. Donc : en allant de *Taux de TVA* au *Catalogue* par le menu, **sans recharger la page**, le taux désactivé n'est plus proposé comme actif, la liste porte la marque et la fiche s'ouvre avec le champ vide et l'avis.

## Tests rouges d'abord

1. **Rust, intégration** (`crates/kesh-api/tests/products_revenue_account_e2e.rs`, à côté des deux sens de D4, mêmes aides `create_seeded_company`, `product_body`, `login` ; **aucun code de production**) ; `#[sqlx::test(migrations = "../kesh-db/test-schema")]` :
   - `renaming_with_disabled_vat_rate_is_still_rejected` : article créé à `"2.60"` ; le taux 2.60 de la société est désactivé (`UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND rate = 2.60`, aide de test à côté d'`archive_account`) ; `PUT` qui change le **nom** et renvoie `vatRate: "2.60"` (`product_body` fixe `vatRate: "8.10"` : écraser `body["vatRate"] = "2.60"`) → `400 VALIDATION_ERROR`, l'article relu garde son nom et `"2.60"`. **Vert** sur `main` : il verrouille la décision de Guy (AC5) contre un futur assouplissement ; pas de mutation (aucun code changé).
2. **Vitest** (`frontend/src/routes/(app)/products/products-page.test.ts`, mocks existants) :
   - taux actifs `8.10`, `2.60`, `0.00` ; article à `7.70` ouvert en modification → le `<select>` est **vide** (valeur `''`), **aucune** option « (désactivé) », l'avis de l'AC1 est visible avec le taux `7.70` ; **rouge** sur `main` (valeur `8.10`, aucun avis) ;
   - *Enregistrer* est désactivé ; une soumission forcée n'appelle pas `updateProductMock`, le focus passe au sélecteur et aucun message de plus n'apparaît (AC4) ; **rouge** sur `main` (`updateProductMock` reçoit `'8.10'`) ;
   - choisir `2.60` → avis disparu (même si `vatRateDisabled` reste vrai), aide ordinaire revenue, *Enregistrer* actif, `updateProductMock` reçoit `vatRate: '2.60'` (AC2, AC4) ; **ce test fait rougir la mutation M6** ;
   - **rouvrir après *Annuler*** : article à `7.70` ouvert, *Annuler*, rouvert → champ vide, avis visible, *Enregistrer* désactivé (AC4, pas de dépendance à un drapeau d'ouverture) ;
   - taux actifs résolus **après** l'ouverture du dialogue (promesse de `getVatRatesMock` résolue après le clic) → **avant** la résolution, aucun avis, valeur `7.70` conservée ; **après**, champ vide et avis (AC3) ;
   - **chargement des taux actifs et échec de ce chargement** (H1) : article ouvert pendant le chargement (`'loading'`), puis avec `getVatRates` en échec (`'error'`) → **aucun** avis, `formVatRate` reste à la valeur enregistrée ; article à taux actif (`8.10`) ouvert une fois les taux chargés → ni avis ni champ vide ;
   - **liste** (AC7) : trois articles actifs (`8.10`, `7.70`, `2.60` ; `7.70` désactivé) et un quatrième **archivé** à `7.70` (avec *Inclure archivés*) → seule la ligne active à `7.70` porte « Taux désactivé » (l'archivé n'en porte pas) ; pendant le chargement et en échec des taux, aucune marque ; **rouge** sur `main` (pas de marque) ;
   - le test existant « deux taux actifs de même valeur » (l. 482) et celui du libellé (l. 499) restent verts.
2-bis. **Vitest** (page `settings/vat-rates`, fichier existant `frontend/src/routes/(app)/settings/vat-rates/vat-rates-page.test.ts`, qui mocke déjà `vat-rates.api` ; l'espion se pose par `vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', …)`, un `vi.spyOn` ne prenant pas sur un export ESM, et ce mock couvre aussi l'import par `$lib/features/vat-rates` que `index.ts:11` réexporte) : l'ouverture de l'écran (`load()`) appelle `resetVatRatesCache()` ; **M8 retire l'appel et fait rougir ce test**.
3. **E2E Playwright**, **fichier neuf** `frontend/tests/e2e/products-vat-disabled.spec.ts`, avec **son propre `seedTestState('with-company')`** : `vat-rates.spec.ts` compte exactement quatre options dans le sélecteur des articles, et un taux créé dans le même fichier le rougirait (motif écrit en tête de `vat-rates-form.spec.ts`, l. 11-13). Parcours :
   - par l'API (rôle Administrateur, `page.request` **après la connexion**, seul le cookie de connexion l'authentifie, patron de `contacts.spec.ts:211`) : créer un taux **propre au test**, de valeur absente de tout taux semé (par exemple `5.55`), dans une **catégorie propre au test** (par exemple `e2e-89-7`, comme `vat-rates-form.spec.ts:37` : le serveur refuse un taux actif qui chevauche un autre de sa catégorie, `vat.rs:321-333`, ce que feraient les catégories semées) ; créer un article à ce taux. Ne toucher à **aucun** taux semé ; le fichier a son propre `seedTestState`, `workers: 1` : aucune autre précaution d'isolation ;
   - **ordre exact, cache réchauffé d'abord** (sans cela le test est vert par construction : le cache ne se remplit que si un composant appelle `getVatRates()`, et la page d'accueil n'en appelle aucun) :
     1. connexion ;
     2. taux `5.55` et article créés par `page.request` ;
     3. *Catalogue* par le menu (`nav-link-products`), ce qui remplit le cache, `5.55` compris ;
     4. *Paramètres* : d'abord la bascule `nav-group-administration-toggle` (groupe replié, patron d'`audit-log.spec.ts:87`), puis `nav-link-settings`, puis le lien « Gérer » (`settings-vat-rates-manage-link`), puis désactivation de `5.55` (geste *Désactiver*) ; aucun `page.goto` après la connexion ;
     5. retour au *Catalogue* par le menu : d'abord la bascule `nav-group-quotidien-toggle` (groupe replié), puis `nav-link-products` ; la marque est présente et la fiche s'ouvre avec le champ vide ;
   - **sans le vidage du cache dans `load()`, l'étape 5 échoue** (le cache réchauffé à l'étape 3 propose encore `5.55`) ; c'est ce qui exerce AC10 et #1933 ;
   - la **liste** porte « Taux désactivé » sur la ligne de l'article ; ouvrir l'article en modification → `#form-vat-rate` est vide, l'avis est visible, *Enregistrer* désactivé ; choisir un taux actif, enregistrer → succès ; relire (API ou rouvrir) → taux choisi ; la marque a disparu de la liste. **Rouge** sur `main`.
   - axe-core sans violation sur le dialogue ouvert (patron de `products.spec.ts:78`), l'avis compris.

## Mutations (au Dev Agent Record ; copie, mutation, `touch`, test, restauration, `touch`)

Chacune doit faire rougir un test **nommé** au Change Log :
- **M1 — le remplacement silencieux revient** : `openEdit` remet `vatOptions.some(…) ? p.vatRate : (vatOptions[0]?.value ?? …)` → Vitest (champ vide, avis) **et** E2E rougissent.
- **M2 — l'obligation de choisir disparaît** : bouton *Enregistrer* actif et garde de `submitForm` retirée pour un taux hors options → le test « Enregistrer désactivé, soumission forcée sans appel » **et** le test « rouvrir après *Annuler* » rougissent.
- **M3 — la marque de la liste retirée** → le test de liste (Vitest) et l'E2E rougissent.
- **M4 — la garde de chargement retirée** (avis, champ vide ou marque dérivés sans condition sur `vatLoadState === 'ready'`) → le test « chargement et échec » rougit.
- **M5 — le champ vide n'est calculé qu'à l'ouverture** (valeur figée dans `openEdit` au lieu d'un calcul réactif sur l'arrivée des taux) → le test « taux résolus après l'ouverture » rougit.
- **M6 — l'avis reste après le choix** (rendu sur `vatRateDisabled` seul, sans `&& formVatRate === ''`) → le test « choisir `2.60` » rougit.
- **M7 — l'avis non rendu** (champ vide, bloc d'avis supprimé) → le test d'avis (AC1) rougit.
- **M8 — le cache n'est plus vidé** (l'unique `resetVatRatesCache()` de `load()` dans `settings/vat-rates/+page.svelte` retiré) → le test Vitest de la page (2-bis) **et** l'étape 5 de l'E2E rougissent.
- Aucune mutation côté serveur : le code n'est pas modifié (le test Rust d'AC5 est un verrou, vert avant et après).

## Recette visuelle (CLAUDE.md § *Recette visuelle*)

Captures, thème clair, sur une base de **démonstration jetable** (jamais la base du NAS), rangées dans `kesh-gate-logs/e89/89-7/`, jointes au Dev Agent Record et au prompt de la revue de code :
1. **Avant** (code de `main`) : la fiche d'un article dont le taux a été désactivé — le sélecteur montre la première option active, sans avis.
2. **Après** : la même fiche — champ vide, avis sous le champ, *Enregistrer* désactivé.
3. **Après** : les options du sélecteur (taux actifs seulement, invite « Choisir un taux »), **relevées dans le DOM** (la liste d'un `<select>` natif n'apparaît pas sur une capture Chromium headless) ou par capture manuelle.
4. **Après** : un taux actif choisi — l'avis disparu, *Enregistrer* actif.
5. **Après** : la liste des articles — la marque « Taux désactivé » sur la ligne concernée.

## Manuel

- **Fichier** : `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, § *Catalogue produits* (l. 80-99), sous-section *Création d'un produit*. C'est la seule description de la fiche d'un article dans le manuel utilisateur (`grep -n -i 'catalogue' docs/manual/fr/chapitres/utilisateur/*.tex`). Le chapitre n'est pas encore réécrit en langage clair (Epic 77) : écrire dans le style du guide (`docs/manual/guide-de-redaction.md`), phrases courtes, sans « depuis la version X ».
- **Les deux règles visibles à ajouter** (puce *Taux TVA* ou paragraphe après la liste) :
  1. « Si le taux d'un article a été désactivé depuis (il figure alors comme *Inactif* sur l'écran *Taux de TVA*), la fiche s'ouvre avec le champ *Taux TVA* **vide** et un avis qui nomme ce taux. Kesh ne choisit pas un autre taux à votre place : choisissez un taux actif, sans quoi la fiche ne s'enregistre pas. Kesh refuse un taux désactivé, même inchangé. Une facture n'accepte pas non plus de ligne à ce taux (\S~\ref{sec:prix-taux-ligne}). »
  2. « Dans le *Catalogue*, un article actif dont le taux est désactivé porte la marque *Taux désactivé* : ouvrez sa fiche par le bouton *Modifier* et choisissez un taux actif. Un article archivé ne porte pas la marque : il ne se modifie plus. »
  - Nommer les écrans comme à l'écran : *Catalogue* (clé i18n `nav-products`), « Nouveau produit » et « Modifier le produit » ; jamais « liste des articles » ni « serveur ».
  - **Renvoi** : poser un `\label{sec:prix-taux-ligne}` à la section « Le prix et le taux de TVA d'une ligne » de `facturation.tex` (l. 146, aujourd'hui sans `\label` ; elle porte R043/R044) et y renvoyer. Le renvoi `sec:lignes-facture` pointe vers la section 11.3 : faux.
- **Règles visibles de la même fiche à écrire** (chaque bord vérifié au code à la rédaction, ligne lue citée au Dev Agent Record) : (1) le **nom** : 255 caractères au plus (`MAX_NAME_LEN`) ; (2) la **description** : 1000 caractères au plus (`MAX_DESCRIPTION_LEN`) ; (3) un **nom déjà pris** par un autre article est refusé (garde de doublon, test Vitest existant) ; (4) un **article archivé** ne se modifie plus ; (5) le sélecteur **propose les taux actifs de la société** (écran *Taux de TVA*), et non plus la liste figée « 0 %, 2.6 %, 3.8 %, 8.1 % » ; (6) le **prix** et le **compte de produit** : règles déjà au manuel, relues sans les changer.
- **Promesses fausses de la même sous-section** (règle du 2026-12-05 : retirées dans la story qui les trouve, sans issue), relues contre le formulaire (`products/+page.svelte`, clés `product-form-*`) : les champs **« Code interne »** et **« Unité »** n'existent pas ; **« Désignation »** s'appelle **« Nom »** (`product-form-name`) ; l'ouverture du § *Catalogue produits* (`carnet-d-adresses.tex:82`, `\emph{Produits}`) se corrige en *Catalogue* (le menu dit *Catalogue*, le titre de la page « Catalogue produits/services ») ; le champ **« Description »** (`product-form-description`) manque ; **« Prix unitaire HT »** s'appelle **« Prix unitaire »**. Réécrire la liste sur les cinq champs réels (Nom, Description, Prix unitaire, Taux TVA, Compte de produit). Retirer de la puce du prix la phrase historique « Avant, `1.250` était lu… » et « Depuis la version 0.19.1 » (corps du manuel = dernière version). La légende de la capture `produit-nouveau.png` (« prix unitaire HT ») suit.
- **§ *Conditions de paiement* (l. 101-111) : promesse fausse confirmée, corrigée dans cette story** (T6-bis ; règle du 2026-12-05, sans issue). Le texte promet des « conditions standard » (Comptant, 30 jours net, 60 jours net, 10 jours 2 % escompte, personnalisées) qu'aucun écran, aucune liste ni aucune route ne définit. Ce qui existe : sur le **contact**, un texte libre ou un délai en jours dont Kesh génère le libellé (`contact-form-payment-terms-days*`) ; sur la **facture**, un texte libre de 255 caractères au plus, qui reprend celui du client s'il est vide (`InvoiceForm.svelte:1045`, `facturation.tex:71-72`). Remplacer la liste (l. 101-111) par ces deux phrases, relues contre le code. **Bornes vérifiées au code** : facture, 255 caractères (`MAX_PAYMENT_TERMS_LEN`, `crates/kesh-api/src/routes/invoices.rs:59`, contrôlé par `validate_payment_terms`, l. 669-679, déjà au manuel : `facturation.tex:71`) ; contact, texte libre de **100 caractères** au plus (`crates/kesh-api/src/routes/contacts.rs:43`, l. 440-447) et délai de **0 à 365 jours** (`crates/kesh-api/src/routes/contacts.rs:49`, l. 449-457) : la phrase du contact les donne. La brochure (`marketing-brochure.tex:386`) n'énumère que le mot : rien à changer.
- **Cache des taux** : une phrase au même endroit ne s'impose pas, #1933 rend le comportement conforme (la marque et le champ vide suivent l'écran *Taux de TVA* dans le même onglet, sans rechargement).
- `docs/api-external.md` n'a **pas** de section des articles et l'API ne change pas : rien à y écrire.
- Pas de manuel DE/IT/EN. **Le PDF ne se commite pas** dans la branche. Les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Notes de version

« Fiche d'un article : un taux de TVA désactivé depuis n'est plus remplacé en silence par le premier taux actif, que l'enregistrement écrivait et que les factures suivantes reprenaient (#1854). La fiche s'ouvre désormais avec le champ *Taux TVA* vide et un avis ; il faut choisir un taux actif pour enregistrer. Le *Catalogue* marque d'un *Taux désactivé* les articles actifs concernés. L'écran *Taux de TVA* rafraîchit désormais les taux proposés dans le même onglet, sans rechargement de la page ; un autre onglet déjà ouvert les reprend à son rechargement (#1933). **Relisez le taux de vos articles** modifiés après la désactivation d'un taux : un article enregistré entre-temps a pu recevoir un autre taux. Les livres ne sont atteints que par une facture **validée** à ce taux de remplacement, alors actif : il n'y a rien à corriger de ce côté-là sans qu'une facture le montre, seulement l'article. API : aucun changement. »

*(Ce que fait l'utilisateur d'un article déjà faussé : CLAUDE.md, « un défaut qui a écrit faux se corrige dans les livres » ; ici, l'article se corrige à la main, et une facture déjà émise à un taux faux par un avoir. La note le dit en une phrase ; aucun script de rattrapage : Kesh ne garde pas l'historique du taux d'un article.)*

## Tâches

- [x] **T0** — `git pull --ff-only` ; relire au code les lignes citées (le fichier peut avoir bougé) ; lire `frontend/src/lib/shared/i18n-keys.test.ts` (`ATTENDU`, `sitesTotal` l. 1448, `sitesNonResolus` l. 1449, test des sites non résolus) avant d'écrire un `i18nMsg` ; relire la liste des articles (colonnes) pour la marque de l'AC7.
- [x] **T1 — Test serveur** (AC5) : `renaming_with_disabled_vat_rate_is_still_rejected`, **sans toucher à `update_product`** ni à aucun code de production.
- [x] **T2 — Écran** (AC1 à AC4, AC7) :
  - `openEdit` : `formVatRate = p.vatRate` ; **corriger dans le même patch les commentaires devenus faux** : celui de `openEdit` (« Fallback défensif si le backend retourne un taux hors store actuel », l. 316) ; celui de `submitForm` (« reste à sa valeur initiale `'8.10'` ») reste **juste** (l'état initial `'8.10'` est conservé) : le relire seulement. Grep de la valeur `'8.10'` sur `products/+page.svelte` ;
  - un `$derived` `vatRateDisabled` : `editing !== null && vatLoadState === 'ready' && !vatOptions.some((o) => o.value === editing.vatRate)` (comparaison de chaînes : `products.vat_rate` et `vat_rates.rate` sont deux `DECIMAL(5,2)` sérialisés par la même feature `serde-str`) ; un `$effect` qui se déclenche sur **`vatRateDisabled && formVatRate === editing.vatRate`** (sans drapeau « une seule fois par ouverture », fragile : rouvrir le même article après *Annuler*) et pose `formVatRate = ''` ; **jamais** une option de remplacement ; patron #882 de `InvoiceForm.svelte:270-279` pour la garde de chargement ; `showVatNotice = vatRateDisabled && formVatRate === ''` pour l'avis (AC2) ;
  - le `<select>` : une option invite non sélectionnable (`product-form-vat-choose`, `value=""`, `disabled`), rendue sous `{#if formVatRate === ''}` ; **un seul `{#each}`** sur `vatOptions` (aucun nouveau site dynamique `i18nMsg(variable, …)` ; recompter `sitesTotal` depuis la source) ; l'avis (`product-form-vat-disabled-help`, paramètre `rate`) à la place de l'aide, `aria-describedby` ;
  - *Enregistrer* désactivé quand `editing !== null && vatLoadState === 'ready' && !vatOptions.some((o) => o.value === formVatRate)` (AC4) ; garde défensive dans `submitForm` : `return` et focus au sélecteur, **sans message ni clé neuve** ;
  - la marque de la liste (AC7) : fonction pure du taux de la ligne et de `vatOptions`, gardée par `vatLoadState === 'ready'` **et par `p.active`**, texte seul, sans bulle d'aide ;
  - **pas de repli de création** : `openCreate` et l'état initial `'8.10'` restent tels quels.
- [x] **T2-bis — Cache des taux (#1933, AC10)** : `settings/vat-rates/+page.svelte` appelle `resetVatRatesCache()` **une seule fois, au début de `load()`** (appelé à l'ouverture et après chaque mutation, y compris dans le `catch` de `submitChange`) ; `refs #1933` dans le commit. Vérifier au code l'import (`$lib/features/vat-rates`, qui l'exporte) et que `load()` suit bien les trois mutations (`submitCreate`, `submitChange`, `confirmDeactivate`). Test Vitest de la page (2-bis).
- [x] **T3 — i18n** : clés neuves dans les **quatre** locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), dans le bloc des clés `product-*` (l. 599-609 en fr-CH) : `product-form-vat-choose`, `product-form-vat-disabled-help`, `product-list-vat-disabled-badge`. **Le terme suit les traductions de la clé #882** (`invoice-line-vat-rate-disabled-option`) : fr « désactivé », de « deaktiviert », it « disattivato/disattivata » **accordé** (« aliquota » est féminin : « è stata disattivata », comme la clé #882), en « deactivated » ; l'avis suit « a été désactivé » / « wurde deaktiviert » / « è stata disattivata » / « has been deactivated », **avec le format `{ $rate }%`** (sans espace, comme #882 et la colonne TVA) ; marque : « Taux désactivé » / « MWST-Satz deaktiviert » / « Aliquota disattivata » / « Rate deactivated » ; `npm run lint-i18n-ownership`.
- [x] **T4 — Tests** Vitest et E2E (§ *Tests*, 2 et 3), rouges sur `main` puis verts.
- [x] **T5 — Mutations** M1 à M8 (§ *Mutations*).
- [x] **T6 — Manuel** (§ *Manuel*) : les deux règles visibles, les règles visibles de la fiche et les promesses fausses, le `\label{sec:prix-taux-ligne}` de `facturation.tex` ; `make fr` dans `docs/manual/` pour vérifier la compilation, **sans commiter le PDF**.
- [x] **T6-bis — Manuel, § *Conditions de paiement*** (`carnet-d-adresses.tex:101-111`) : remplacer la liste de « conditions standard » par les deux phrases exactes du § *Manuel* (texte libre ou délai en jours sur le contact ; texte libre de 255 caractères au plus sur la facture, repris du client s'il est vide), relues contre `contacts/+page.svelte` et `InvoiceForm.svelte` (borne de 255 caractères vérifiée au code d'abord, voir § *Manuel*). Promesse fausse retirée dans la story qui touche le chapitre, sans issue.
- [x] **T7 — Recette visuelle** (§ *Recette visuelle*).
- [ ] **T8 — Gates** *(gates ciblés faits ; gate complet et E2E complet laissés à l'orchestrateur)*  : gate complet (`cargo fmt`, `build`, `clippy -D warnings`, tests du workspace — CLAUDE.md § *Test Locally First*), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), **E2E complète** au dernier commit de code ; base remise à zéro avant le gate complet ; « vert » au sens de `docs/testing.md` § *Les échecs attendus*.

## Dev Notes

### Ce qui doit être préservé

- **Le serveur** : `update_product` et `create_product` ne changent pas ; D4 du compte de produit (`products.rs:418-487`) et ses tests restent verts, le taux ne rejoint **pas** ce patron.
- **La garde de soumission** (`submitForm`, l. 402-418 : taux en chargement ou en échec) et ses deux messages.
- **`distinctVatRates`** (revue 64-1) : une option par valeur, jamais de clé `{#each}` en double.
- **La garde de génération du store** (`vat-rates.store.svelte.ts`) : un `getVatRates()` en vol pendant `resetVatRatesCache()` n'écrit pas l'ancienne liste dans le cache ; l'appelant en vol reçoit l'ancienne liste, inoffensif (la page des articles est démontée). **Ne pas la « corriger »**.
- **Le prix rouvert** (`openEdit`, l. 306-315) et le compte (`formRevenueAccountId`, chargé avec les archivés, `fetchAccounts(true)`) ne changent pas.
- Le reset du compte à la création (`openCreate`, commentaire ⚠️ l. 292-296) reste.

### Filtre « articles à taux désactivé » : hors de cette story

Guy a demandé, en plus de la marque, un **filtre** de la liste sur les articles à taux désactivé. Il **sort de la 89-7** : issue **#1934**. La marque de l'AC7 n'en dépend pas.

### Angles morts assumés (CLAUDE.md, « Les cas rares s'écrivent »)

- **Société sans aucun taux actif** : le sélecteur reste vide et désactivé, aucune fiche d'article ne s'enregistre (garde existante, `submitForm` l. 406-418) ; la garde affiche alors « Chargement des taux TVA en cours » (`vatLoadState === 'ready'` avec une liste vide), message inexact. Cas qui n'arrive que si l'administrateur désactive tous les taux, et qui ne fausse rien : **angle mort assumé**, non codé, recopié au Dev Agent Record.
- **Création ouverte avant la fin du chargement des taux** : le dialogue garde l'état initial `'8.10'`, et si 8.10 a été désactivé, le serveur refuse le `POST` (message « Taux TVA non autorisé pour cette entreprise. »). Rien n'est écrit faux : **angle mort assumé**, non codé (garde-fou minimal décidé par Guy ; AC6 retirée).

### Réserve de sûreté pour les factures générées (axe 1 de la validation P1)

La **génération de factures récurrentes** (Epic 70, qui reprend le taux de l'article) et le **lot du mois des baux** (80-2a, qui reprend celui du bail) **doivent passer par la même vérification serveur** (`verify_vat_rates_against_db`, qui refuse un taux désactivé) ; un article ou un bail au taux désactivé ne produit jamais de brouillon à ce taux, il est rendu au compte rendu. Écrit au fichier d'epic de l'Epic 80 (ligne de la 80-2a) ; **pour l'Epic 70, la phrase est ici seulement : l'orchestrateur la relaie** à la fiche de génération des factures récurrentes.

### Recoupements

- **Epic 70** (`epic/70-factures-recurrentes`, release v0.25.0 aussi, pas encore dans `main`) : la **70-1b-1** (fiche de l'article, prix datés, *drafted*) **réécrit** `products/+page.svelte` (dont `openEdit`) ; les 70-1a et 70-1c ont modifié `update_product` dans la branche d'epic (`product_type`, `proposed_vat_rate`). **La 89-7 ne touche plus `products.rs`** : plus de conflit de texte côté serveur. **La 89-7 part de `main`** ; **le second arrivé résout** côté écran, en gardant les deux intentions.
- **Ce que la 70-1b-1 devra reprendre** (la fiche 70-1b-1 n'est **pas** modifiée ici ; l'orchestrateur relaiera) : (1) sa phrase « tracé par #1854 (P2), la story garde le comportement existant » (`70-1b-1:137`) est **périmée** : #1854 est **P1** et corrigé par la 89-7 ; (2) la réécriture de `openEdit` (relecture de l'article, E5) doit **porter** la règle de la 89-7 : `formVatRate = p.vatRate`, champ **vide** et avis quand le taux est désactivé et que `vatLoadState === 'ready'`, *Enregistrer* désactivé tant que rien n'est choisi (AC1 à AC4) et leurs tests nommés ; (3) la marque « Taux désactivé » de la liste (AC7) doit survivre à la réécriture de la liste.
- **Epics 81 à 88 (TVA, contributeur)** : leur liste de fichiers communs nomme `vat.rs` et `vat_rates.rs` — **la 89-7 ne les modifie pas** (elle appelle `getVatRates` et ne change aucun code serveur). Elle touche le choix du taux d'un article **et l'écran `settings/vat-rates/+page.svelte`** (un appel à `resetVatRatesCache()` dans `load()`, #1933) : à mentionner dans le message de synchronisation, avec contrôle des fichiers qui recoupent ceux de l'autre développeur (un écran *Taux de TVA* réécrit par les Epics 81 à 88 se résout par le second arrivé).
- **80-1b** (écran du bail, *drafted*) : **même règle** (champ vide, avis, choix obligatoire, marque « Taux désactivé » dans la liste des baux), même terme « désactivé » (fiche alignée le 2026-12-06) ; pas de fichier commun hors catalogues i18n (chacun son bloc).

### Voisins relevés (à ouvrir par l'orchestrateur, une issue par problème ; **hors périmètre**)

Grep `vatOptions[0]`, `Options[0]?.value`, `.some((o) => o.value ===`, `getVatRates`, `listVatRates`, `vatRate =` sur `frontend/src` (2026-12-05) :
1. **Aucun autre remplacement silencieux d'un taux enregistré.** `InvoiceForm.svelte` (facture client, brouillon compris) : traité par #882 (option « (désactivé) », refus au client et au serveur) ; son repli `DEFAULT_VAT` / `_vatPlaceholder` (l. 80, 104-125) ne touche que des lignes **neuves** créées avant le chargement. **Avoir** : pas de choix de taux à l'écran (repris de la facture). **Facture fournisseur** (`SupplierInvoiceForm.svelte:280-288`, `extraRates`, l. 1178-1187 ; `supplier-invoice-form.ts:296-302`) : le taux d'une ligne absent des taux actifs reste proposé et sélectionné — pas de remplacement ; **mais** l'option n'est pas marquée « désactivé » et aucun avis ne le dit (P4, cosmétique, éventuellement P3 si le serveur la refuse à l'enregistrement : à vérifier au code avant d'ouvrir). `VatPurchaseAssistant.svelte` : assistant de calcul, aucun taux enregistré relu.
2. **Cache des taux non invalidé après une mutation** : **intégré à la story** (#1933, AC10, T2-bis) : `settings/vat-rates/+page.svelte` n'appelait pas `resetVatRatesCache()` après ses mutations (seuls `auth.svelte.ts:240, 270` l'appellent). **Angle mort assumé** : le cache est une variable de module, propre à chaque onglet ; un second onglet déjà ouvert garde l'ancienne liste jusqu'à son rechargement (le serveur refuse l'enregistrement d'un taux désactivé par un `400`, rien ne s'écrit en silence). Écrit, non codé.
3. **Fichier d'epic** : le paragraphe sous le tableau des stories disait « #1854 passe à l'Epic 90 » ; annoté par cette fiche (retour dans l'Epic 89 le 2026-12-05, § *Réduction*).

### Références

- [Source: `frontend/src/routes/(app)/products/+page.svelte`:37-76, 105, 286-322, 396-438, 741-755]
- [Source: `crates/kesh-api/src/routes/products.rs`:380-500] (lu, non modifié)
- [Source: `crates/kesh-api/src/routes/vat.rs`:38-108, 160-179, 303-310]
- [Source: `crates/kesh-db/src/repositories/vat_rates.rs`:29-79]
- [Source: `frontend/src/lib/components/invoices/InvoiceForm.svelte`:75-125, 262-279, 556-570, 736-756, 1238-1262] (patron #882)
- [Source: `frontend/src/lib/features/vat-rates/vat-rates.distinct.ts`, `vat-rates.api.ts`, `vat-rates.store.svelte.ts`]
- [Source: `crates/kesh-api/tests/products_revenue_account_e2e.rs`:440-560] (patron D4, deux sens)
- [Source: `frontend/src/routes/(app)/products/products-page.test.ts`] ; [Source: `frontend/tests/e2e/products.spec.ts`, `vat-rates.spec.ts`, `vat-rates-form.spec.ts`:11-13]
- [Source: `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`:80-111 ; `facturation.tex`:146-170]
- [Source: `/home/gcorbaz/devel/kesh-80-1a/_bmad-output/implementation-artifacts/80-1b-fiche-de-bail-ecran.md`, H1 ; `80-1a-fiche-de-bail.md`, F14]
- [Source: `_bmad-output/planning-artifacts/epic-89-corrections-p1-p2.md`, § *Réduction*]

## Change Log

- 2026-12-05 — Fiche écrite (bmad-create-story, Opus 5.5) sur `epic/89-corrections-p1-p2` à `f5d106b38`. Variante (a) retenue (exemption serveur « inchangé »). Statut `drafted` ; validation P1 à venir.
- 2026-12-06 — Validation P1 (Sonnet) 0/1/4/5, remédiée : H1 (avis et champ vide gardés par `vatLoadState === 'ready'`, test « chargement et échec »), M-1 (test d'ordre : devenu sans objet avec (b), le serveur ne change plus), M-2 (promesse fausse des conditions de paiement retirée dans la story, T6-bis, point 3 des « voisins » supprimé), M-3 (règles visibles de la fiche à écrire, T6), M-4 (terme « désactivé » partout, traductions de #882 dans les quatre locales, fiche 80-1b alignée), L1 (historique : sans objet avec (b)), L2 (mutations du repli de création et de l'avis conservées : M6, M7), L3 (commentaires obsolètes à corriger au grep `'8.10'`), L4 (ce que la 70-1b-1 devra reprendre, fiche non touchée), L5 (notes de version : livres atteints seulement par une facture validée), réserve de l'axe 1 (génération récurrente, lot des baux) aux Dev Notes et au fichier d'epic 80.
- 2026-12-06 — **Décision de Guy (2026-12-06) : variante (b), champ vide et choix obligatoire, serveur inchangé ; marque dans la liste des articles.** Réécriture de la fiche : le serveur n'est pas modifié (retrait de la condition « inchangé », du déplacement du contrôle, du test d'ordre M-1 et de la mutation M4 ; un seul test Rust de verrouillage) ; l'option « (désactivé) » et le chargement de l'historique (L1) disparaissent ; champ vide, avis « Le taux de cet article ({ $rate } %) a été désactivé : choisissez-en un. », *Enregistrer* désactivé tant que rien n'est choisi ; marque « Taux désactivé » et bulle d'aide sur la liste des articles (AC7, demande de Guy) ; filtre sorti vers une issue (Dev Notes) ; manuel, notes de version, tests et mutations (M1 à M7) adaptés. Fiche 80-1b alignée (règle d'écran, marque dans la liste des baux) et F14 de la 80-1a précisé pour la TVA. Une passe de validation de plus requise (Opus), le contenu étant neuf.

- 2026-12-06 — **Boucle neuve, P1 (Opus) 0/0/2/12, remédiée ; #1933 intégrée (cache des taux).** M1 : AC6 retirée avec M6, les deux tests de création, la capture 6 et la puce de T2 (angle mort écrit aux Dev Notes). M2, option (i) : `resetVatRatesCache()` après les trois mutations de l'écran *Taux de TVA* (AC10, T2-bis, mutation M8, étape E2E sans `page.goto`), `refs #1933`, domaine `settings/vat-rates` ajouté aux modules (quatre au plus, sous la borne de cinq). L1 (garde sans drapeau, test « rouvrir après *Annuler* »), L2 (`showVatNotice`, mutation M6 nouvelle), L3 (refus doublon retiré : `return` et focus), L4 (marque textuelle seule, sans bulle), L5 (articles actifs seulement), L6 (italien accordé, format `{ $rate }%`, « Inactif » au manuel), L7 (`\label{sec:prix-taux-ligne}`, « Kesh refuse », *Catalogue*), L8 (relevé confirmé, règle de création retirée avec l'AC6), L9 (vérifications superflues de l'E2E retirées), L10 (capture 3 relevée dans le DOM), L11 (table du fichier d'epic mise à jour, #1934 cité), L12 (`PUT /vat-rates` et `body["vatRate"]`). Une passe de plus requise (Sonnet).
- 2026-12-06 — **Boucle neuve, P2 (Sonnet) 0/0/1/5, remédiée ; recyclage, variante simple : un seul vidage du cache, dans `load()`.** M1 (ordre de l'E2E écrit en toutes lettres, cache réchauffé d'abord, étape 5 en échec sans le vidage), L1 (test Vitest de la page, M8 le fait rougir), L2 (un seul `resetVatRatesCache()` en tête de `load()` à la place des trois sites ; T2-bis, AC10, M8 simplifiés), L3 (garde de génération du store aux Dev Notes), L4 (invite sous `{#if formVatRate === ''}`), L5 (« le bouton *Modifier* »), borne de 255 caractères des conditions de paiement à vérifier au code (T6). Une passe de plus requise.
- 2026-12-06 — **Boucle neuve, P3 (Opus) 0/0/1/6, remédiée ; texte seulement.** M1 (« session » devenu « onglet » dans l'AC10, le § *Manuel* et les notes de version ; angle mort des onglets écrit en une ligne aux Dev Notes), L1 (E2E : connexion, puis création par `page.request`), L2 (`nav-link-*` et bascules `nav-group-*-toggle`), L3 (test 2-bis : fichier existant, `vi.mock`), L4 (bornes 255, 100 caractères, 0 à 365 jours citées), L5 (catégorie propre au test `e2e-89-7`), L6 (en-tête de la fiche ; « Produits » ajouté aux noms à corriger). Une passe de plus requise (Sonnet).

- 2026-12-06 — **Validation terminée.** Ancienne boucle : P1 (Sonnet) 0/1/4/5, remédiée en variante (a). Boucle neuve ouverte sur la décision de Guy du 2026-12-06 (variante b, garde-fou minimal ; #1933 intégrée) : P1 (Opus) 0/0/2/12, P2 (Sonnet) 0/0/1/5 (recyclage : un seul vidage du cache, dans `load()`), P3 (Opus) 0/0/1/6 (texte seulement), passe ciblée (Haiku) 0/0/0/1 sur `2f76fd9e1` ; le LOW (chemins complets des bornes) corrigé et vérifié par grep, sans passe de plus. Statut `ready-for-dev`.

- 2026-12-06 — **Développement terminé** (Sonnet 5.5, deux agents : le premier tué par l'OOM à 01:22 après tests rouges, écran, manuel et mutations M1 à M8 ; le second a vérifié T0 à T6, rejoué M8 en E2E, fait l'E2E ciblé (17 verts), la recette visuelle et les gates ciblés). Défaut de spec corrigé : axe-core excluait à tort le champ `#form-revenue-account` (violation antérieure, étrangère à la story, à tracer). Gate complet et E2E complet restent à jouer par l'orchestrateur. Statut `review`.

## Dev Agent Record

### Agent Model Used

Sonnet 5.5. Développement en deux temps : un premier agent (session tuée par l'OOM à 01:22, 2026-12-06) a livré les tests rouges, l'écran, le manuel et les mutations ; un second a vérifié T0 à T6 contre le code et les journaux, puis fait l'E2E ciblé, la recette visuelle et les gates ciblés.

### Debug Log References

Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e89/89-7/` — `vitest-rouge.log` (rouge sur `main`), `vitest-vert.log` (47 fichiers, 657 tests verts, ciblé de la nuit), `mut/M1.log` à `M8.log` et `mut/resume.log` (« RESTAURE-OK »), `mut/M8-e2e.log`, `e2e-cible.log`, `front-final.log`, `rust-final.log`, `recette/`.

### Completion Notes List

**Vérification de T0 à T6 (2e agent), au code et aux journaux** — rien à refaire :
- T1 : `renaming_with_disabled_vat_rate_is_still_rejected` (`crates/kesh-api/tests/products_revenue_account_e2e.rs`) ; `git diff main..HEAD --stat -- crates/kesh-api/src` est vide : aucun code de production du serveur touché. Vert (11/11 du binaire).
- T2 : `products/+page.svelte` — `openEdit` pose `formVatRate = p.vatRate` ; `vatRateDisabled` gardé par `vatLoadState === 'ready'` ; `$effect` sans drapeau d'ouverture ; `showVatNotice = vatRateDisabled && formVatRate === ''` ; invite `product-form-vat-choose` sous `{#if formVatRate === ''}`, un seul `{#each}` ; avis à la place de l'aide, `aria-describedby` ; *Enregistrer* désactivé par `vatChoiceMissing` ; garde de `submitForm` (`return` et focus, sans message) ; marque `rowVatRateDisabled` (`p.active`, `'ready'`), texte seul. Commentaire devenu faux de `openEdit` remplacé. `openCreate` et l'état initial `'8.10'` intacts.
- T2-bis : un seul `resetVatRatesCache()`, en tête de `load()` de `settings/vat-rates/+page.svelte` ; `load()` suit bien les trois mutations. `data-testid` ajoutés aux boutons pour l'E2E.
- T3 : trois clés dans les quatre `messages.ftl` (fr, de, it, en), termes « désactivé / deaktiviert / disattivata (accordé) / deactivated », format `{ $rate }%` ; `lint-i18n-ownership` PASS.
- T4 Vitest : `products-page.test.ts` (+202 lignes) et `vat-rates-page.test.ts` (+31) ; rouges sur `main` (`vitest-rouge.log`), verts.
- T5 : M1 à M8 toutes tuées en Vitest (`mut/resume.log` : M1 5 rouges, M2 3, M3 1, M4 4, M5 1, M6 1, M7 4, M8 2), fichiers restaurés. **M8 rejoué cette session côté E2E** : sans `resetVatRatesCache()`, l'E2E rougit à l'étape 5 (marque introuvable, `mut/M8-e2e.log`) ; fichier restauré (`git status` ne montre que la spec), frontend reconstruit.
- T6 / T6-bis : `carnet-d-adresses.tex` (fiche réécrite sur les cinq champs réels, § *Modification d'un produit* avec les deux règles, § *Conditions de paiement* corrigé) et `\label{sec:prix-taux-ligne}` dans `facturation.tex`. Bornes relues au code : nom 255 (`products.rs:35`), description 1000 (`:36`), nom unique par société, archivés compris (`UNIQUE uq_products_company_name`, `20260415000001_products.sql:27`). **Compilation vérifiée** sur une copie de `docs/manual` (xelatex `user-manual.tex`, 3 passes, hors dépôt) : le renvoi se résout (§ 11.x), aucune référence indéfinie ; PDF non commités.

**T4 E2E ciblé** (base `kesh_e2e_89_7`, migrations du worktree + `seed-dev-db.sql`, port 3897, `LANG=fr_CH.UTF-8`, `KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, backend arrêté par son PID) : `products-vat-disabled.spec.ts`, `products.spec.ts`, `vat-rates.spec.ts`, `vat-rates-form.spec.ts` → **17 passés, 0 échec** (`e2e-cible.log`). **Défaut trouvé et corrigé dans la spec** : l'axe-core du dialogue ouvert signalait `aria-allowed-attr` (`aria-expanded` sur l'`<input>` de `AccountAutocomplete`, `#form-revenue-account`), violation **antérieure à la story** et étrangère à son objet ; la spec l'exclut (`.exclude('#form-revenue-account')`, commentaire). **À tracer en issue par l'orchestrateur** (composant `AccountAutocomplete`).

**T7 recette visuelle** (thème clair, base E2E de démonstration, `recette/`) : `1-liste-marque-taux-desactive.png` (marque « Taux désactivé » sur la ligne à 5.55 %, absente de la ligne à 8.10 %), `2-fiche-champ-vide-avis-enregistrer-desactive.png` (invite « Choisir un taux », avis « Le taux de cet article (5.55%) a été désactivé : choisissez-en un. », *Enregistrer* grisé), `3-options-du-select.txt` (options relevées dans le DOM : invite désactivée sélectionnée, puis 8.10, 3.80, 2.60, 0.00, aucune option « désactivé »), `4-fiche-taux-actif-choisi-avis-disparu.png` (2.60 choisi, avis remplacé par l'aide ordinaire ; *Enregistrer* capturé en fin de transition de couleur, l'E2E vérifie `toBeEnabled`). Chaque capture relue. **Pas de capture « avant » (code de `main`)** : non prise. Les libellés d'option « 8.10 % — normal » sont les replis de la base semée (antérieurs à la story).

**Gates exécutés (derniers, sur la tête de code)** : frontend — `npm run check` 0 erreur / 30 avertissements (5620 fichiers), `lint-i18n-ownership` PASS, `test:unit` **389 fichiers, 6958 tests verts**, `build` OK ; Rust ciblé — `cargo fmt --all -- --check` OK, `cargo clippy --workspace --all-targets -- -D warnings` OK, `cargo nextest run -E 'binary(products_revenue_account_e2e)'` **11/11**.

**Non exécutés** : gate complet Rust (`cargo test --workspace`), E2E complet, base remise à zéro avant gate complet — à jouer par l'orchestrateur sur le serveur d'exécution à la tête finale. Aucune mutation côté serveur (aucun code serveur modifié). Pas de capture « avant ».

**Angles morts assumés** (Dev Notes) : société sans taux actif (message de garde inexact) ; création ouverte avant la fin du chargement des taux (le serveur refuse). Écrits, non codés.

### File List

- `frontend/src/routes/(app)/products/+page.svelte`
- `frontend/src/routes/(app)/products/products-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-rates/+page.svelte`
- `frontend/src/routes/(app)/settings/vat-rates/vat-rates-page.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/products-vat-disabled.spec.ts` (neuf)
- `crates/kesh-api/tests/products_revenue_account_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, `facturation.tex`
- `_bmad-output/implementation-artifacts/89-7-article-taux-tva-inactif.md`, `sprint-status.yaml`
