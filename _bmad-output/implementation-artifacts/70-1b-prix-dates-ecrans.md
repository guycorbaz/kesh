# Story 70-1b : prix datés et type de produit — l'écran du catalogue et la saisie d'une facture

Status: drafted

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**, **D6**, **D8**. Issues : **#1832**,
au service de **#223**. **Dépend de la 70-1a** (migration, règle du prix à une date, routes) : elle ne se développe
qu'une fois la 70-1a close et fusionnée dans `epic/70-factures-recurrentes`. Seconde moitié du découpage de la 70-1
(2026-12-02, six modules).

## Story

En tant que comptable,
je veux voir et tenir sur la fiche d'un article son **type** et ses **prix datés**, et que la ligne de facture reprise
du catalogue prenne **le prix en vigueur à la date de la facture**,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-i18n` (textes de l'écran, quatre locales), `frontend/src/lib/features/products` avec
`routes/(app)/products` (le domaine des articles), le domaine des factures du frontend
(`lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte`). Aucun crate serveur.

## Le code actuel (lu à `9beced673`)

- **Écran du catalogue** `frontend/src/routes/(app)/products/+page.svelte` (865 lignes) : tableau (nom, description,
  prix, TVA, actions ; l. 579-608), dialogue de création et de modification (l. 674 et suivantes) avec nom,
  description (`maxlength={1000}`, l. 707), prix, TVA, compte de produit ; `openEdit` (l. 302) remet le prix à deux
  décimales par `fixed.replace(/(\.\d{2})0+$/, '$1')` (l. 311, **#881**) ; sur 409 `OPTIMISTIC_LOCK_CONFLICT`, le
  formulaire se ferme (l. 452-456, **#1371**).
- **Client API et types** : `frontend/src/lib/features/products/products.api.ts`, `products.types.ts`
  (`ProductResponse`, `ListProductsQuery` — sans date ni type), `product-helpers.ts`.
- **Sélecteur d'articles** `frontend/src/lib/components/invoices/ProductPicker.svelte` (125 lignes) : `listProducts({
  search, includeArchived: false, limit: 50 })` (l. 48), sans date ; `onSelect(p)` rend l'article.
- **Formulaire de facture** `frontend/src/lib/components/invoices/InvoiceForm.svelte` : `date` (l. 192, `todayLocal()`
  par défaut), `onProductSelect` (l. 525) recopie nom, prix (`unitPriceFieldValue`), taux, compte dans une **ligne
  neuve**. La ligne ne garde pas le produit : une fois saisie, elle est à l'utilisateur.
- **Manuel FR** `docs/manual/fr/user-manual.tex` : § *Catalogue produits* (l. 1690), *Création d'un produit*
  (l. 1694, prix l. 1703), *Création d'une facture* (l. 1724, bouton *Depuis catalogue* l. 1735).
- **E2E** : `frontend/tests/e2e/products.spec.ts`, `product-revenue-account.spec.ts`, `invoices.spec.ts`,
  `invoice-line-reorder.spec.ts` (créent des articles par l'API).

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend ce prix. La liste du sélecteur affiche le prix **à
  cette date** et dit « prix au <date> ». Sans date saisie, la date du jour (`todayLocal()`).
- **E2 — changer la date ensuite ne réécrit aucune ligne.** Une ligne saisie appartient à l'utilisateur (il a pu
  changer le prix) ; Kesh ne la touche pas en silence. Changer la date de la facture laisse les lignes telles quelles —
  écrit au manuel. (Un avis « les prix du catalogue diffèrent à la nouvelle date » demanderait de garder l'article dans
  la ligne : Q1.)
- **E3 — la fiche d'un article montre son historique.** Dans le dialogue de modification : le **type** (liste des
  types lue par `GET /api/v1/product-types`, libellés i18n ; un code inconnu se lit « Autre » et reste tel quel à
  l'enregistrement), et une section **Prix** : tableau des prix datés (date de validité, montant, le prix **en
  vigueur aujourd'hui** marqué), bouton **Ajouter un prix** (date et montant ; date du jour proposée) et un bouton
  **Retirer** par ligne, grisé sur la dernière avec son motif en infobulle. Le champ prix du formulaire ne s'offre
  qu'à la **création** (premier prix, daté du jour) ; en modification, les prix passent par la section.
- **E4 — le tableau du catalogue** gagne la colonne **Type** ; la colonne **Prix** est le prix en vigueur aujourd'hui,
  et un article qui a un prix **à venir** porte une marque « nouveau prix le <date> ».
- **E5 — la proposition du type (D6).** Choisir « Loyer » **propose** le taux à 0 % s'il est actif — un avis le dit
  (« proposé pour un loyer : TVA exclue, art. 21 LTVA, sauf option ») ; le champ reste modifiable et le taux n'est
  jamais changé sans geste : changer de type **après** avoir choisi un taux ne l'écrase pas.

## Critères d'acceptation

1. **Types et client API** : `ProductResponse` gagne `productType` et `priceDate` ; `ListProductsQuery` gagne
   `priceDate` ; nouvelles fonctions `listProductPrices`, `addProductPrice`, `removeProductPrice`, `listProductTypes` ;
   tests Vitest de la chaîne de requête (`priceDate` présent ou absent).
2. **Sélecteur et formulaire de facture (E1, E2)** : `ProductPicker` reçoit `priceDate` du formulaire ; la ligne
   reprend le prix à cette date. Vitest : facture datée du 2027-01-15, article à 1000.00 dès sa création et 1100.00
   au 2027-01-01 → la ligne porte 1100.00 ; datée du 2026-12-20 → 1000.00 ; changer ensuite la date ne modifie pas la
   ligne.
3. **Fiche de l'article (E3, E5)** : type, section des prix, ajout, retrait, refus de la dernière entrée et de la date
   déjà portée (message du serveur sous le champ, saisie gardée), conflit 409 : **la saisie reste et l'avis de conflit
   s'affiche** (corrige **#1371** sur cet écran, s'il est retenu au kickoff), proposition de TVA du loyer. Vitest pour
   chaque état ; un code de type inconnu reste inchangé à l'enregistrement.
4. **Catalogue (E4)** : colonne Type, prix d'aujourd'hui, marque du prix à venir ; Vitest.
5. **Une facture émise ne change jamais**, vu de l'écran : E2E — facture validée et brouillon montés depuis un article,
   puis un prix rétroactif ajouté sur la fiche → la facture validée et le brouillon rouverts montrent leurs prix
   d'origine.
6. **E2E** `frontend/tests/e2e/product-dated-prices.spec.ts` (neuf) : parcours « annoncer en décembre le loyer de
   janvier » — créer l'article « Loyer, objet A » de type Loyer (montants factices, **aucune donnée réelle**), ajouter un
   prix au 1er janvier, saisir une facture datée de janvier depuis le catalogue (prix de janvier), une autre datée de
   décembre (prix de décembre).
7. **Textes** : chaque texte neuf de l'écran a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/*/messages.ftl`),
   `npm run lint-i18n-ownership` vert, `sitesTotal` de `i18n-keys.test.ts` recompté depuis la source.
8. **Test rouge d'abord** : AC-2 (la ligne à 1100.00) rouge au premier commit, hash et sortie au Dev Agent Record.
9. **Mutations** : N1 le sélecteur n'envoie pas `priceDate` → AC-2 rouge ; N2 `onProductSelect` relit le prix du jour
   → AC-2 rouge ; N3 le changement de date réécrit les lignes → AC-2 rouge ; N4 le bouton Retirer actif sur la dernière
   entrée → Vitest rouge ; N5 le type Loyer écrase un taux déjà choisi → Vitest rouge.
10. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
    Record et au prompt de la revue de code) : catalogue avec colonne Type et marque de prix à venir ; fiche d'un
    article avec historique ; dialogue d'ajout ; refus de la dernière entrée ; proposition de TVA du loyer ; sélecteur
    d'articles montrant « prix au <date> » ; ligne de facture reprise au prix de la date.
11. **Manuel FR** (`docs/manual/fr/user-manual.tex`, § *Catalogue produits*, *Création d'un produit*, *Création d'une
    facture*) — **toute règle visible écrite** (règle du Project Lead du 2026-12-01) : le type et sa liste ; le prix
    en vigueur à une date (l'entrée la plus récente au plus tard à cette date ; avant le premier prix, le premier
    prix) ; le prix repris à la **date de la facture** au choix de l'article, et non réécrit si la date change ensuite ;
    l'ajout et le retrait d'un prix, leurs refus (dernière entrée, date déjà portée, article archivé) ; la proposition
    de TVA du loyer ; « une facture émise, comme un brouillon, garde ses prix » ; la reprise à la mise à jour (prix
    daté de la création de l'article, type « autre »). Captures `\keshscreenshot` à jour. PDF non commités. DE, IT,
    EN : selon Q4 de la 70-1a.
12. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (les catalogues
    `kesh-i18n` changent : `cargo test -p kesh-i18n` et le gate complet au push), **E2E complet** en local avant tout
    push de code et au dernier commit de code.

## Tâches / sous-tâches

- [ ] **T0 — reprise** : la 70-1a fusionnée dans l'epic ; l'Epic 71 publiée ou non (recoupement sur
      `InvoiceForm.svelte`, +28/−5 à `origin/epic/71-corrections-0204`) ; P3/P4 retenues au kickoff (#881, #1371,
      #1340 pour le seul site des articles) ; Change Log.
- [ ] T1 — test rouge (AC-8).
- [ ] T2 — types et client API (AC-1).
- [ ] T3 — sélecteur et formulaire de facture (AC-2).
- [ ] T4 — fiche de l'article et catalogue (AC-3, AC-4).
- [ ] T5 — textes et catalogues (AC-7).
- [ ] T6 — E2E (AC-5, AC-6) ; mutations (AC-9).
- [ ] T7 — recette visuelle (AC-10) ; manuel (AC-11) ; notes de version.
- [ ] T8 — gates (AC-12).

## Dev Notes

### Ressources

Worktree `/home/gcorbaz/devel/kesh-70-1` (ou un worktree propre à la 70-1b si la 70-1a y est encore ouverte), **port
3701**, bases **`kesh_701`** et **`kesh_e2e_701`**. Montage Playwright : `docs/testing.md` § *Prérequis Playwright
local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Hors périmètre

Le contrat récurrent et la date de **période** (70-2, 70-3 : la période facturée, non la date de la facture, y fixe le
prix). Le prix propre au contrat (D7). L'avis de prix divergent après changement de date (Q1).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: frontend/src/routes/(app)/products/+page.svelte] ; [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: docs/manual/fr/user-manual.tex#Catalogue produits]

## Questions au Project Lead

- **Q1** — changer la date d'une facture après avoir choisi des articles : rien ne bouge (E2). Voulez-vous un avis qui
  propose de reprendre les prix du catalogue à la nouvelle date ? Il demande de garder dans la ligne, à l'écran
  seulement, l'article d'origine. → **tranchée : DP6** (un avis propose).
- **Q2** — le prix ne se modifie plus dans le formulaire d'un article existant, seulement par la section des prix
  (E3). D'accord ? → **tranchée : DP5** (le prix de la fiche reste modifiable et vaut à partir d'aujourd'hui ; un prix
  futur ou passé passe par la section des prix datés).
- **Q3** — P3/P4 du même écran à retenir : #881, #1371, et le site des articles de #1340 (à scinder d'abord). →
  **ouverte** (non tranchée le 2026-12-02).

## Décisions du Project Lead (2026-12-02)

Inscrites telles quelles ; numérotées comme dans la consigne du Project Lead (les décisions 1 à 3 sont au fichier
d'epic, D9 à D11). Les mêmes figurent à la fiche 70-1a.

- **DP4 — Une facture datée avant le premier prix reçoit ce premier prix.**
- **DP5 — Un prix modifié dans la fiche du produit (`PUT /products/{id}`) vaut à partir d'aujourd'hui. Un prix futur ou
  passé se saisit dans la section des prix datés.**
- **DP6 — Changer la date d'une facture en brouillon ne réécrit pas ses lignes, mais un avis propose de reprendre les
  prix en vigueur à la nouvelle date.** C'est la règle « propose, ne crée jamais ».
- **DP7 — La colonne `products.unit_price` reste.** Son retrait, une migration breaking, est tracé par l'issue
  **#1833**.
- **DP8 — Aucun compte de produits n'est proposé selon le type de produit.**
- **DP9 — Seul le manuel FR se met à jour dans ces stories** ; les traductions DE, IT et EN viennent plus tard.

## Notes de version

- La fiche d'un article montre son **type** et ses **prix datés** ; on y annonce un nouveau prix à une date future.
- Une ligne de facture reprise du catalogue prend **le prix en vigueur à la date de la facture** ; changer la date
  ensuite ne modifie pas les lignes déjà saisies.
- Les factures émises et les brouillons gardent leurs prix.

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted`, sur `9beced673`. Seconde moitié du découpage de la 70-1.
  Validation à venir (P1 complète).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
