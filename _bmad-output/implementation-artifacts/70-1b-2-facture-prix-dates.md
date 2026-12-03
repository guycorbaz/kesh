# Story 70-1b-2 : la facture prend le prix à sa date — sélecteur d'articles et avis au changement de date

Status: drafted

*(Née le 2026-12-03 du découpage de la 70-1b, `70-1b-prix-dates-ecrans.md`, qui garde son historique de validation.
En attente d'une validation P1 complète.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**. Issues : **#1832**, au service de
**#223**. **Dépend de la 70-1a** (règle du prix à une date, routes), close et fusionnée dans
`epic/70-factures-recurrentes`. **Indépendante de la 70-1b-1** (la fiche de l'article) : les deux partagent le client
API des articles (T0). **Dépend aussi, pour son manuel, de l'Epic 77** (Q8, **sous réserve de l'arbitrage du Project
Lead**) : elle se développe **après** l'entrée de la 77-1a et de la 77-0.

## Story

En tant que comptable,
je veux que la ligne de facture reprise du catalogue prenne **le prix en vigueur à la date de la facture**, et qu'un
changement de date me **propose** les prix de la nouvelle date,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-i18n` (textes, quatre locales ; seuls les catalogues `.ftl` changent), le domaine des factures du
frontend (`lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte`, `lib/features/invoices/invoice-lines.ts`),
et `frontend/src/lib/features/products` pour le seul client API (`products.api.ts`, `products.types.ts` : `priceDate`).
Borne de cinq respectée.

## Le code actuel (lu à `epic/70-factures-recurrentes` = `e23c3e9ad` — v0.23.0 et 70-1a)

*Les numéros de ligne sont ceux de cette base ; ils se relisent au développement (les désignations par titre ou par
nom de fonction font foi).*

- **Sélecteur d'articles** `frontend/src/lib/components/invoices/ProductPicker.svelte` (125 lignes) : `listProducts({
  search, includeArchived: false, limit: 50 })` (l. 48), sans date ; `onSelect(p)` rend l'article ; aucun texte
  traduit.
- **Formulaire de facture** `frontend/src/lib/components/invoices/InvoiceForm.svelte` : `date` (l. 193, `todayLocal()`
  par défaut), `onProductSelect` (l. 526) recopie nom, prix (`unitPriceFieldValue`, l. 531), taux, compte dans une
  **ligne neuve** ; `removeLine` refusé pendant `submitting`, `conflictOpen` ou `reloading` (l. 551-552) ;
  `reloadFromServer` (l. 871-890) écrit `date = fresh.date` et remplace `lines` par `ligneDepuisReponse`.
- **Lignes** `features/invoices/invoice-lines.ts` : `LigneFormulaire` (l. 31-43) sans champ d'article, avec `_uiKey`
  (jamais envoyé) ; `initLines`, `addFreeLine`, `addCommentLine`, `ligneDepuisReponse`.
- **Client API** : `frontend/src/lib/features/products/products.api.ts`, `products.types.ts` (`ProductResponse`,
  `ListProductsQuery` sans date). Le serveur (70-1a F8) accepte `priceDate` sur la liste et sur `GET
  /api/v1/products/{id}` et rend la `priceDate` **demandée** dans la réponse (le jour de Zurich si absente).
- **Dates** : `estDateStockable` (`shared/utils/date-filtre.ts` l. 19-25 : format, année ≥ 1000, date réelle) ;
  `formatSwissDate`.
- **Tests Vitest** : le mock de `products.api` d'`InvoiceForm.test.ts` (l. 55-57) n'exporte que `listProducts`.
- **i18n** : `i18n-keys.test.ts` (`sitesTotal: 4114`, l. 1376) ; `lint-i18n-ownership.js` : les composants de
  `lib/components` n'ont pas de feature, donc des clés `invoice-…` y passent.
- **Manuel FR** `docs/manual/fr/user-manual.tex` : § *Création d'une facture* (bouton *Depuis catalogue* ; « la ligne
  ne reste pas liée à lui »). **Avant l'Epic 77** (Q8). Sections désignées **par leur titre**.
- **E2E** : `frontend/tests/e2e/invoices.spec.ts`, `invoice-line-reorder.spec.ts` (créent des articles par l'API).

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend ce prix. La liste du sélecteur affiche le prix
  **à cette date** et l'étiquette « prix au <date> » (date par `formatSwissDate`, texte par `i18nMsg`, clé
  `invoice-…`). La date n'est envoyée que si elle est **stockable** au sens d'`estDateStockable`, jamais par une
  expression réécrite à la main ; vide ou incomplète, le paramètre est **omis**, le serveur prend le jour de Zurich, et
  l'étiquette reprend la `priceDate` **de la réponse** (jamais `todayLocal()`). Avant le premier prix d'un article,
  le premier prix (DP4).
- **E2 — changer la date d'un brouillon ne réécrit aucune ligne ; un avis propose (DP6).** Une ligne saisie appartient
  à l'utilisateur ; Kesh ne la touche pas sans geste.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` gagne `_productId?: number` et
    `_pickedPrice?: string`, jamais envoyés au serveur (comme `_uiKey`) ; `onProductSelect` les pose ; `addFreeLine`,
    `addCommentLine` et `ligneDepuisReponse` ne les posent pas. La ligne ne garde pas l'article côté serveur
    (70-1a F6, F8) : **les lignes déjà enregistrées d'un brouillon rouvert n'ont plus de lien** et ne sont jamais
    proposées. Une ligne prise au catalogue **après** la réouverture a son lien et peut l'être. Limite **assumée et
    écrite au manuel** (DP11) ; la colonne `invoice_lines.product_id` est à étudier avec la 70-2.
  - **Ligne éligible** : chiffrée, `_productId` posé, prix inchangé depuis le choix (`unitPrice` égal à
    `_pickedPrice`, comparé en `Big`). Une ligne dont le prix a été retapé sort de l'avis ; la description ne compte
    pas. Un `unitPrice` illisible pour `Big` ne lève pas d'exception : la ligne est inéligible.
  - **Déclencheur** : le seul geste sur le champ date (`onchange`), après la garde d'E1 (`estDateStockable`), un
    délai de 300 ms et une garde de séquence contre les réponses tardives ; **jamais** un `$effect` sur `date`
    (l'ouverture d'un brouillon et `reloadFromServer`, qui écrit `date = fresh.date`, ne proposent rien).
  - **Annulation d'un calcul en vol** : `reloadFromServer`, « Reprendre ces prix » et « Garder les prix actuels »
    annulent la minuterie en attente et font avancer la séquence : une réponse arrivée ensuite n'affiche rien.
    `reloadFromServer` efface en outre l'avis affiché.
  - **Calcul** : un `GET /api/v1/products/{id}?priceDate=<nouvelle date>` par article distinct des lignes éligibles ;
    avis pour les seules lignes dont le prix rendu diffère ; aucun avis sinon ; un échec de lecture n'affiche pas
    d'avis et ne bloque jamais l'enregistrement.
  - **Contenu** : bandeau `role="status"` sous la date : « Au <date>, le catalogue donne d'autres prix » et la liste
    (ligne, description, prix actuel → prix du catalogue, montants affichés par le formatage des montants des
    lignes) ; boutons **Reprendre ces prix** (en bloc : n'écrit que `unitPrice` et `_pickedPrice` des lignes listées,
    jamais description, taux ni compte) et **Garder les prix actuels** (écarte l'avis **jusqu'au prochain changement
    de date**, qui propose de nouveau). Rien sans geste.
  - **Reprendre, au clic** : les lignes listées se retrouvent par leur `_uiKey` (jamais par leur rang : les lignes se
    déplacent par ↑/↓) ; seules celles **encore présentes et encore éligibles** sont réécrites ; la valeur écrite dans
    `unitPrice` et `_pickedPrice` est `unitPriceFieldValue(<prix rendu>)` (la forme d'`onProductSelect`). Le geste est
    refusé, comme `removeLine`, pendant `submitting`, `conflictOpen` ou `reloading`.
  - Une facture validée n'est pas éditable (le formulaire ne sert qu'aux brouillons) et l'avoir n'a pas de sélecteur
    d'articles : l'avis ne les concerne pas.

## Critères d'acceptation

1. **Client API** : `ProductResponse` gagne `priceDate` (la date **demandée**, 70-1a F8) ; `ListProductsQuery` et
   `getProduct` gagnent `priceDate?`. Tests Vitest de la chaîne de requête (`priceDate` présent, absent). La garde
   « omis s'il est incomplet » appartient à l'**appelant**, non au client API, qui envoie ce qu'on lui donne. Le mock
   de `products.api` d'`InvoiceForm.test.ts` est étendu (`getProduct`) ; le mock de `listProducts` et de `getProduct`
   **applique la règle du prix à une date** sur `priceDate` (DP4 compris), sans quoi N1 ne mordrait pas. Partage avec
   la 70-1b-1 : T0.
2. **Sélecteur (E1)**, Vitest (`describe` à part, en fin d'`InvoiceForm.test.ts`) :
   - facture datée du 2027-01-15, article à 1000.00 dès sa création et 1100.00 au 2027-01-01 → la ligne porte 1100.00
     **et** `listProductsMock.mock.calls[…][0].priceDate === '2027-01-15'` ;
   - datée du 2026-12-20 → 1000.00 ; datée d'avant le premier prix → le premier prix ;
   - date incomplète (année 0202) ou vide → paramètre omis, aucun toast d'erreur ;
   - étiquette « prix au <date> » : date valide → cette date, formatée par `formatSwissDate` ; date vide ou incomplète
     → la `priceDate` **de la réponse** (mock rendant une date distincte du jour de l'horloge simulée, pour que
     `todayLocal()` ne passe pas).
3. **L'avis (E2)**, Vitest :
   - (a) deux lignes prises au catalogue (1000.00 ; article à 1100.00 au 2027-01-01), puis date changée au
     2027-01-15 : l'avis liste les deux lignes, **les lignes restent à 1000.00** ;
   - (b) « Reprendre ces prix » met 1100.00 dans `unitPrice` seulement (description, taux et compte inchangés) ; un
     nouveau changement de date propose de nouveau ;
   - (c) une ligne dont le prix a été retapé n'est pas listée ; (d) une ligne libre ou de commentaire non plus ;
   - (e) un brouillon ouvert (`invoice` fourni) n'affiche **aucun** avis et n'appelle **aucun** `getProduct`, ni à
     l'ouverture ni après `reloadFromServer` ; (e') dans ce brouillon, une ligne **ajoutée** depuis le catalogue puis
     un changement de date → seule cette ligne est listée ;
   - (f) date vide ou incomplète (`0202`) : aucun appel ;
   - (g) deux changements de date **espacés de plus de 300 ms** (minuteries simulées), la réponse du premier résolue
     **après** celle du second (promesses différées) : seul l'avis du second s'affiche ;
   - (h) « Garder les prix actuels » écarte l'avis ; un changement de date suivant le propose de nouveau ;
   - (i) échec du `GET` : pas d'avis, enregistrement possible ;
   - (k) prix d'une ligne listée retapé **après** l'affichage de l'avis, puis « Reprendre » : cette ligne n'est pas
     réécrite, les autres le sont ;
   - (l) une ligne listée supprimée, une autre déplacée par ↑/↓, puis « Reprendre » : seules les lignes encore
     présentes, retrouvées par `_uiKey`, sont réécrites ;
   - (m) `reloadFromServer` efface l'avis ; « Reprendre » refusé pendant `submitting` ;
   - (n) calcul **en vol** (minuterie en attente, puis réponse différée en vol), puis `reloadFromServer` : aucun avis
     ne paraît ensuite ; de même après « Garder les prix actuels » ;
   - (j) **renvoyé à la revue du code d'intégration** (la 75-2 n'est pas dans la base de départ, T0) : si la 75-2 y
     est, l'avis et « Reprendre » sont inactifs quand l'issue de l'enregistrement est inconnue (`unknownOutcome`),
     comme les autres gestes de saisie qu'elle gèle.
4. **Une facture émise ne change jamais**, vu de l'écran : E2E — facture validée et brouillon montés depuis un
   article, puis un prix rétroactif ajouté **par l'API** (`POST …/prices`, indépendant de l'écran de la 70-1b-1) → la
   facture validée et le brouillon rouverts montrent leurs prix d'origine, et le brouillon rouvert n'affiche **aucun
   avis**. Dates dans un exercice ouvert (le test crée l'exercice de l'année suivante s'il en a besoin) ; dates par
   `todayInZurich()` (`tests/e2e/helpers/api-fixtures.ts`) et `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais
   `new Date()`.
5. **E2E** `frontend/tests/e2e/invoice-dated-prices.spec.ts` (neuf) : parcours « préparer en décembre la facture de
   janvier » — article « Loyer, objet A » et ses deux prix (décembre, 1er janvier) créés par l'API (montants factices,
   **aucune donnée réelle**) ; une facture datée de janvier depuis le catalogue (prix de janvier, étiquette « prix
   au ») ; une autre datée de décembre (prix de décembre) ; dans celle-ci, changer la date en janvier : l'avis propose
   le prix de janvier, « Reprendre ces prix » l'applique. Dates relatives au jour par les mêmes helpers.
6. **Textes** : chaque texte neuf a sa clé dans les **quatre** catalogues ; textes de `ProductPicker.svelte` et de
   l'avis en `invoice-…` par `i18nMsg` ; `npm run lint-i18n-ownership` vert ; `sitesGabarit`, `sitesNonResolus` et
   `sitesTotal` (4114 à `e23c3e9ad`) **recomptés depuis la source** après les ajouts, puis à la fusion de la branche
   de release. Dates affichées par `formatSwissDate` (`local-date-guard.test.ts`).
7. **Test rouge d'abord** : AC-2 (la ligne à 1100.00) et AC-3 (a) rouges au premier commit, hash et sortie au Dev
   Agent Record.
8. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré puis touché) :
   - N1 le sélecteur n'envoie pas `priceDate` → AC-2 rouge (assertion sur l'appel) ;
   - N2 le sélecteur reçoit `todayLocal()` au lieu de la date de la facture → AC-2 rouge ;
   - N3 la garde `estDateStockable` retirée de `priceDate` → AC-2 (`0202`) et AC-3 (f) rouges ;
   - N4 l'étiquette « prix au <date> » lue de `todayLocal()` → AC-2 (étiquette) rouge ;
   - N5 le changement de date réécrit les lignes sans geste → AC-3 (a) rouge ;
   - N6 les lignes à prix retapé ne sont pas exclues → AC-3 (c) rouge ;
   - N7 pas de garde de séquence → AC-3 (g) rouge ;
   - N8 « Reprendre » réécrit aussi la description → AC-3 (b) rouge ;
   - N9 « Reprendre » ne revérifie pas l'éligibilité au clic → AC-3 (k) rouge ;
   - N10 « Garder les prix actuels » écarte l'avis pour de bon → AC-3 (h) rouge ;
   - N11 `reloadFromServer` n'annule ni la minuterie ni la séquence → AC-3 (n) rouge.
   *Pas de mutation pour un `$effect` sur `date`* : aucune ligne d'un brouillon ouvert ou relu n'a de `_productId`, la
   propriété « rien à l'ouverture » est structurelle ; AC-3 (e) la garde comme témoin.
9. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
   Record et au prompt de la revue de code) : sélecteur d'articles montrant « prix au <date> » ; ligne de facture
   reprise au prix de la date ; avis affiché ; après « Reprendre ces prix » ; après « Garder les prix actuels ».
   *Sous réserve de l'arbitrage de Q8* : les captures du **manuel** ne se font plus à la main (D11 de l'Epic 77) ;
   `facture-nouvelle.png` n'existe pas dans `docs/manual/fr/screenshots/`. Elle passe par le mécanisme de la 77-1b
   une fois livré ; d'ici là, le manuel garde sa ligne sous `% TODO capture`.
10. **Manuel FR** — *sous réserve de l'arbitrage de Q8* : écrit **après** l'entrée de la 77-1a et de la 77-0, **dans
    le chapitre réécrit**, au style du guide de rédaction de l'Epic 77, section *Création d'une facture*, désignée
    par son titre. **Forme** (D17) : phrases de **25 mots au plus** ; **aucune mention de version, de numéro d'issue
    ni de décision** dans le corps. **Règles visibles à écrire** (règle du Project Lead du 2026-12-01) :
    - le prix repris à la **date de la facture** au choix de l'article ; l'étiquette « prix au <date> » du
      sélecteur ; une date de facture vide ou incomplète donne le prix du jour (Zurich) ; avant le premier prix d'un
      article, le premier prix ;
    - changer ensuite la date ne réécrit rien ; **un avis propose** de reprendre les prix ; rien sans geste ;
    - les lignes proposées : celles prises au catalogue pendant la saisie et dont le prix n'a pas été retapé ; les
      lignes déjà enregistrées d'un brouillon rouvert ne sont pas proposées, et leurs prix se reprennent ligne par
      ligne ;
    - « Reprendre ces prix » ne change que le prix, et seulement des lignes encore inchangées ;
    - « Garder les prix actuels » écarte l'avis jusqu'au prochain changement de date ;
    - une facture émise, comme un brouillon, garde ses prix.
    **Texte périmé corrigé dans la même passe** (même section, PDF aplati compris :
    `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la phrase « la ligne ne reste pas liée à lui » du paragraphe des lignes, à nuancer pour l'avis.
    Captures : AC-9. PDF non commités. **Seul le manuel FR** (DP9).
11. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (`cargo test -p
    kesh-i18n`, gate complet au push), **E2E complet** en local avant tout push de code et au dernier commit de code.

## Tâches / sous-tâches

- [ ] **T0 — reprise.** La 70-1a est fusionnée dans l'epic. **Base de départ** : la branche de l'epic telle qu'elle
      est (v0.23.0 et 70-1a), non `main` après l'Epic 73 ni la story 75-2. **Partage avec la 70-1b-1** : les deux
      étendent `products.types.ts` et `products.api.ts` (`ProductResponse.priceDate`, `getProduct(id, priceDate?)`) ;
      la première fusionnée dans l'epic écrit ces ajouts, la seconde les reprend après avoir repris l'epic (DRY), sans
      les réécrire. Les deux touchent aussi les quatre catalogues, `i18n-keys.test.ts` (`sitesTotal`, chacune dans
      son bloc, recompté après la fusion) et le même chapitre du manuel. **Epic 77 (Q8, sous réserve de
      l'arbitrage)** : la story se développe après l'entrée de la 77-1a et de la 77-0 ; captures et manuel suivent
      AC-9 et AC-10. Recouvrements relevés :
      - **Epic 77** : 77-1a réécrit `\section{Facturation QR Bill}` (dont *Création d'une facture* et le paragraphe
        des lignes) ; 77-1b génère les captures du manuel (`facture-nouvelle.png`) ; 77-0 découpe le manuel ;
      - **Epic 78, story 78-5** : touche les quatre catalogues, `i18n-keys.test.ts` (`sitesTotal`) et
        `user-manual.tex` ;
      - **Epic 74, story 74-4 (#1852, Beat)** : pose une bulle « partout où un compte s'affiche », dont les lignes
        d'`InvoiceForm` ; aucune branche visible sur `origin` au découpage ;
      - `origin/epic/71-corrections-0204` modifie `InvoiceForm.svelte` (+28/−5 : bandeau vers l. 189,
        `clientErrorShown`/`showClientError` et son `$effect` vers l. 724-745, `onSubmit`, libellé Contact
        `id="invoice-contact"` vers l. 952, à dix lignes du champ date), `InvoiceForm.test.ts` (+82 en fin de
        fichier), `invoices.spec.ts` et `invoice-line-reorder.spec.ts` ; ni `date`, ni `onProductSelect`, ni l'ajout
        de ligne, ni le chargement d'un brouillon ;
      - `origin/story/75-2-facture-reponse-perdue` (tête `7cad1b23e` au relevé) modifie `InvoiceForm.svelte` (+134 :
        `unknownOutcome`, `<fieldset disabled={unknownOutcome}>` autour des champs, date comprise, gardes dans
        `onProductSelect` et le bouton « Depuis catalogue », `catch` borné autour de `createInvoice`) : l'avis se
        place hors du `fieldset` ou y est gardé explicitement (AC-3 (j), à la revue du code d'intégration) ;
      - `origin/epic/73-corrections-suite` et les stories 75-3 et 75-4 touchent `user-manual.tex` hors de la section
        de la facture ;
      - tests neufs dans des `describe` à part, en fin de fichier.
- [ ] T1 — test rouge (AC-7).
- [ ] T2 — client API (AC-1).
- [ ] T3 — sélecteur et formulaire de facture (AC-2).
- [ ] T4 — avis au changement de date (AC-3).
- [ ] T5 — textes et catalogues (AC-6).
- [ ] T6 — E2E (AC-4, AC-5) ; mutations (AC-8).
- [ ] T7 — recette visuelle (AC-9) ; manuel (AC-10) ; notes de version. **Contrôle de forme avant la revue** : sur le
      `.tex` neuf et sur le PDF aplati, aucune phrase de plus de 25 mots, et `grep -nE '#[0-9]{3,}|[Vv]ersion|DP[0-9]'`
      vide sur le texte neuf ou retouché.
- [ ] T8 — gates (AC-11).

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal ; si la 70-1b-1 se développe en même temps, des ressources
distinctes des siennes (port, bases `kesh_<clé>`) : par exemple **port 3702**, bases **`kesh_702`** et
**`kesh_e2e_702`**. Montage Playwright : `docs/testing.md` § *Prérequis Playwright local*
(`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Hors périmètre

- La fiche de l'article (type, section Prix, droits, concurrence) : 70-1b-1.
- Le contrat récurrent et la date de **période** (70-2, 70-3 : la période facturée, non la date de la facture, y fixe
  le prix) ; le prix propre au contrat (D7).
- Le lien persistant d'une ligne de facture à son article (colonne `invoice_lines.product_id`), qui étendrait l'avis
  aux brouillons rouverts : à étudier avec la 70-2 (DP11).
- Les manuels DE, IT, EN (DP9).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: _bmad-output/implementation-artifacts/70-1b-prix-dates-ecrans.md] (fiche mère, découpée)
- [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: docs/manual/fr/user-manual.tex#Création d'une facture]

## Questions au Project Lead

- **Q8 — recouvrement avec l'Epic 77, ordre de développement, à arbitrer (ouverte).** La 77-1a (statut `review`)
  réécrit tout `\section{Facturation QR Bill}`, dont la section *Création d'une facture* que modifie AC-10 ; D11
  (2026-12-02) veut des captures du manuel **générées, jamais faites à la main** (la 77-1b les génère) ; D17 retire
  des manuels les numéros d'issue et les mentions de version ; la 77-0 découpera le manuel en un fichier par
  chapitre. **Recommandation de l'orchestrateur** (la fiche est écrite ainsi, **sous réserve de l'arbitrage**) :
  - la story se développe **après** l'entrée de la 77-1a et de la 77-0 ;
  - son texte s'écrit dans le chapitre réécrit, au style du guide de rédaction (25 mots au plus, ni version ni
    issue), section désignée par son titre ;
  - ses captures de recette restent dans `kesh-gate-logs/` ; celles du manuel passent par la 77-1b, ou restent en
    `% TODO capture`.
  Alternative : développer sur la forme actuelle du manuel et laisser l'Epic 77 reprendre sa section (coût : un second
  passage de réécriture ; captures à la main interdites par D11).

## Décisions du Project Lead

Inscrites telles quelles depuis la fiche mère (numérotation de la fiche mère conservée) :

- **DP4 (2026-12-02)** — Une facture datée avant le premier prix reçoit ce premier prix.
- **DP6 (2026-12-02)** — Changer la date d'une facture en brouillon ne réécrit pas ses lignes, mais un avis propose de
  reprendre les prix en vigueur à la nouvelle date. C'est la règle « propose, ne crée jamais ».
- **DP9 (2026-12-02)** — Seul le manuel FR se met à jour dans ces stories.
- **DP11 (2026-12-02)** — Option (a) : la limite de l'avis de DP6 s'écrit au manuel ; une ligne déjà enregistrée ne
  garde pas son article. L'option (c), la colonne `invoice_lines.product_id`, est à étudier avec la 70-2.
- **2026-12-03** — Découper la 70-1b ; la facture forme une story indépendante de la fiche de l'article.

## Notes de version

- Une ligne de facture reprise du catalogue prend **le prix en vigueur à la date de la facture** ; le sélecteur
  d'articles le dit (« prix au <date> »).
- Changer la date d'un brouillon ne modifie pas les lignes déjà saisies ; un avis propose de reprendre les prix du
  catalogue à la nouvelle date, pour les lignes prises au catalogue pendant la saisie. Les lignes déjà enregistrées
  d'un brouillon rouvert ne sont pas proposées.
- Les factures émises et les brouillons gardent leurs prix.

## Change Log

- 2026-12-03 — née du découpage de la 70-1b le 2026-12-03 (signal de splitting déclaré au Project Lead, décision de
  simplifier : pas de fusion, verrou renvoyé à #1821). Rédigée par Opus depuis la fiche mère
  (`70-1b-prix-dates-ecrans.md`, à `6fc59a0d5`) : E1 (sélecteur et étiquette « prix au <date> ») et E2 (l'avis de
  DP6). Reprend deux correctifs du rapport de la validation P3 du 2026-12-03 de la fiche mère
  (`kesh-gate-logs/701/70-1b-validation-P3.md`) : l'annulation d'un calcul en vol par `reloadFromServer`, « Reprendre »
  et « Garder » (E2, AC-3 (n), N11) ; la règle exacte du brouillon rouvert — ses lignes déjà enregistrées ne sont pas
  proposées, une ligne ajoutée ensuite l'est (E2, AC-3 (e'), AC-10, notes de version). Complète aussi AC-3 (h) (la
  nouvelle proposition au changement suivant, N10). L'E2E de la facture crée l'article et ses prix par l'API, pour ne
  pas dépendre de l'écran de la 70-1b-1. Les étiquettes de findings repartent à zéro. AC, tests et mutations
  renumérotés depuis 1. **Borne de l'epic** : le découpage porte l'Epic 70 à sept stories, une de plus que la borne de
  six ; à arbitrer par le Project Lead. Statut `drafted`, en attente d'une validation P1 complète.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
