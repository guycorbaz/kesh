# Story 70-1b-3 : le bouton « Prix du catalogue à cette date »

Status: drafted (sortie de la 70-1b-2 le 2026-12-10, variante A, décision de Guy ; validation à faire **après** la 70-1b-2)

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` (sixième et dernière story avant la borne ; avec
la 70-5). Issues : **#1832**, au service de **#223** (Epic 80). **Dépend de la 70-1b-2** (sélecteur au prix de la date,
`priceDate` de la liste, `getProduct(id, priceDate?)` de la 70-1b-1) et de la **75-2** (`fieldset` et gardes, dans `main`
depuis la v0.23.1). **Cette fiche est un report** : elle reprend, du texte de la 70-1b-2 d'avant la variante A, ce qui ne
sert que le bouton ; **rien n'est encore revalidé**. Elle se **relit au code** à son tour (numéros de ligne de
`InvoiceForm.svelte`, `invoice-lines.ts`, `facturation.tex`) avant sa validation, qui repart à P1 en contexte frais.

## Story

En tant que comptable,
je veux, **d'un clic**, reprendre les prix du catalogue à la nouvelle date de ma facture pour les lignes prises au
catalogue et non retouchées,
afin de préparer en décembre une facture de janvier sans retirer ni reprendre chaque ligne.

## Objectif

Un bouton « Prix du catalogue à cette date » (DP17) relit, au clic, les prix des articles des lignes éligibles à la date
affichée. Changer la date ne déclenche rien (E2 de la 70-1b-2). Tout ou rien ; lecture bloquante (DP17-bis) qui réemploie le
gel de la 75-2.

## Modules touchés (à confirmer)

`kesh-i18n` (six clés, quatre locales), le domaine des factures du frontend (`InvoiceForm.svelte`,
`features/invoices/invoice-lines.ts`), le manuel FR et les tests. Ni `kesh-api` ni `kesh-db`. Le client API des produits
n'est pas touché (la 70-1b-2 a posé `priceDate` de la liste).

## Décisions reportées (texte d'origine, à valider)

- **E2 — changer la date ne déclenche rien ; un bouton relit les prix au clic (DP17, qui remplace DP6).**
  - **Changer la date** (champ `invoice-date`) : aucune lecture, aucun message, aucune minuterie. Les lignes gardent
    leur prix. Aucun gestionnaire n'est attaché au champ date pour cette story, et aucun `$effect` sur `date`.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` gagne `_productId?: number` et
    `_pickedPrice?: string | null` (`null` ou absent : « non posé » ; c'est le type que rend `unitPricePayload`), jamais
    envoyés au serveur (comme `_uiKey` ; `ligneAEnvoyer` construit un objet explicite) ; `onProductSelect` pose
    `_productId` et `_pickedPrice = unitPricePayload(<valeur écrite dans le champ>)` ; `addFreeLine`, `addCommentLine`
    et `ligneDepuisReponse` ne les posent pas. La ligne ne garde pas l'article côté serveur (70-1a F6, F8) : **les lignes
    déjà enregistrées d'un brouillon rouvert n'ont pas de lien** et ne sont jamais éligibles ; une ligne prise au
    catalogue **après** la réouverture a son lien. Limite **assumée et écrite au manuel** (DP11) ; la colonne
    `invoice_lines.product_id` est à étudier avec l'Epic 80.
  - **Ligne éligible** : ligne chiffrée, `_productId` posé et `_pickedPrice` non nul, prix **non retapé** :
    `unitPricePayload(unitPrice)` n'est pas `null` et **égale** `_pickedPrice`. Les deux charges sont lisibles par
    `Big` par construction ; elles se comparent en `Big` (`eq`), si bien que « 1'000 » retapé sur « 1000.00 » n'est
    pas un prix retapé, et qu'une ligne retapée puis **remise** à la valeur d'origine redevient éligible. Une saisie
    vide, ambiguë ou illisible rend la ligne inéligible, sans exception. **La description ne compte pas** : une ligne
    dont seule la description a changé reste éligible. À l'étape 5, c'est **le prix rendu** qu'on compare à
    `_pickedPrice` (la charge du prix tel qu'écrit à la dernière prise ou mise à jour), **jamais** au texte du champ.
  - **Le bouton « Prix du catalogue à cette date »** se place avec les boutons d'ajout, sous le tableau des lignes,
    **dans le `fieldset` de la 75-2** (il est donc gelé comme eux). Il est **inactif** (`disabled`, visible) quand : une
    lecture est en cours ; `submitting`, `conflictOpen` ou `reloading` ; la saisie est gelée (`saisieGelee`, ci-dessous) ;
    la date affichée n'est pas stockable (`estDateStockable`) ; aucune ligne n'est éligible.
  - **Au clic** : le gestionnaire revérifie ces conditions (il ne fait rien si l'une manque), puis :
    1. **efface le message du clic précédent**, lit **la date affichée à cet instant** (`date`), la mémorise
       (`dateDuClic`) et **bloque le formulaire** (`lectureCatalogue = true`, voir *Lecture bloquante*). Il n'y a ni
       jeton de clic, ni empreinte des lignes, ni comparaison de date à la réponse : rien ne peut changer pendant la
       lecture (DP17-bis) ;
    2. dans **un seul `try { … } catch { … } finally { … }`** : appelle `GET /api/v1/products/{id}?priceDate=<dateDuClic>`
       (`getProduct(id, dateDuClic)`) **une fois par article distinct** des lignes éligibles, toutes les lectures
       ensemble ;
    3. **tout ou rien** : si une seule lecture échoue, **aucune ligne ne change** et le `catch` écrit le message
       d'échec ;
    4. sinon, **toutes les nouvelles valeurs se calculent d'abord** (une exception de `Big` ou de
       `unitPriceFieldValue` va au `catch` et ne laisse aucune ligne à moitié changée), **puis** s'écrivent : pour chaque
       ligne éligible dont le prix rendu **diffère** (en `Big`) de `_pickedPrice`, retrouvée par son `_uiKey` :
       `unitPrice = unitPriceFieldValue(<prix rendu>)` et `_pickedPrice = unitPricePayload(unitPrice)`. Rien d'autre ne
       change (ni description, ni quantité, ni taux, ni compte). Le message dit le nombre de lignes **dont le prix a
       changé** : « N lignes mises à jour au <date> » (`<date>` = `formatSwissDate(dateDuClic)`), ou « Aucune ligne à
       mettre à jour » si ce nombre est nul ;
    5. `finally` : `lectureCatalogue = false` (le formulaire se réactive, **succès ou échec**), puis `await tick()` et
       le **focus revient sur le bouton**, par **`bouton?.focus()`** (après « Annuler » pendant la lecture, la
       page est partie et la référence `bind:this` vaut `null`, comme dans `moveLine`) : le bouton cliqué était
       inactif, et sans cela le focus tombe sur `body`.
    - **Pluriel : deux clés plates, pas de sélecteur Fluent.** `i18nMsg` lit un dictionnaire que le serveur
      pré-résout **sans arguments** : un `select` y est figé sur sa branche `*[other]` (piège établi par
      `i18n.svelte.test.ts`, « un sélecteur Fluent arrive AMPUTÉ »). Deux clés : `invoice-catalog-prices-updated-one`
      (« 1 ligne mise à jour au { $date } ») et `invoice-catalog-prices-updated-other` (« { $count } lignes mises à jour
      au { $date } ») ; le code choisit la clé selon le nombre (1 ou autre).
    - **Défense en profondeur** : les revérifications du gestionnaire (conditions de l'état inactif) ne sont pas
      atteignables **par un clic réel** (le bouton est alors inactif) ; elles se testent comme les gardes de la 75-2, par
      `fireEvent.click` sur le bouton lui-même (AC-3 (j'''), qui ne retire aucun attribut). De même la condition
      `lineType`.
    - **Un échec de lecture** ne change aucune ligne et affiche le message d'échec **dans la zone `role="status"`,
      jamais dans un toast** (« Annuler » reste actif pendant la lecture : un échec arrivant après la navigation
      s'écrit dans un composant démonté, sans effet, et ne doit pas faire surgir un toast sur une autre page) ; le
      formulaire se réactive dans tous les cas.
  - **Lecture bloquante (DP17-bis), par le gel de la 75-2.** Un seul état dérivé, **`saisieGelee = unknownOutcome ||
    lectureCatalogue`** (`$derived`), remplace `unknownOutcome` **dans le `disabled` du `fieldset` existant** et **dans
    chacune de ses gardes de fonction** (`onContactSelect`, `addFreeLine`, `addCommentLine`, `onProductSelect`,
    `removeLine`, `moveLine`, la sélection du compte de ligne, l'`onclick` de « Depuis catalogue », `onSubmit`, et
    `verrouille` pour ↑, ↓ et la poubelle). **Aucun second `fieldset`** ; l'étendue, les classes (`min-w-0`,
    `space-y-6`, `disabled:opacity-60`) et le `data-testid="invoice-fields"` restent ceux de la 75-2. Ce que le
    `fieldset` **ne couvre pas**, par construction de la 75-2 :
    - **« Annuler »** (`invoice-form-cancel`) reste actif : il est dans le pied, **hors** du `fieldset`, et reste **hors**
      de toute expression de gel (c'est une navigation, non une modification) ;
    - **« Enregistrer » / « Créer la facture »** (`create-invoice-button`) est aussi dans le pied : son `disabled` gagne
      `|| lectureCatalogue` (le `{#if !unknownOutcome}` qui l'entoure reste), et `onSubmit` rend la main sous
      `saisieGelee` (garde **après** `e.preventDefault()`, la forme de la 75-2 : l'envoi implicite par Entrée dans un
      champ n'ouvre jamais l'envoi natif) ;
    - le **bandeau** « Configurez les comptes de facturation » reste un lien actif, comme « Annuler » (le manuel dit
      « sauf Annuler et les liens ») ;
    - le sélecteur d'article et la modale de conflit sont hors du `<form>` (dialogues en portail) : le premier ne
      s'ouvre que par « Depuis catalogue » (gelé), la seconde que par un 409 (impossible, « Enregistrer » étant gelé).
    L'indicateur « lecture des prix… » (texte neuf, `invoice-…`) s'affiche près du bouton. La lecture dure quelques
    centaines de millisecondes, bornées par le délai du client API (`REQUEST_TIMEOUT_MS` = 30 000, `api-client.ts`
    l. 42) : voir *Charge des lectures*. Ni l'enregistrement, ni la modale de conflit, ni le rechargement, ni un
    changement de date ou de ligne ne peuvent donc survenir pendant elle ; **aucune réponse n'est jamais à écarter**. Il
    n'y a pas de raccourci à garder : Ctrl+S envoie `kesh:save`, que seul `JournalEntryForm` écoute. **Le gel grise le
    formulaire** (`disabled:opacity-60`, hérité de la 75-2) : c'est un état visible, écrit au manuel et à Q10.
  - **Message** : une zone `role="status"` près du bouton, présente avant tout clic (vide), comme la zone d'annonce de
    la 49-2. Un nouveau clic remplace le message ; `reloadFromServer` l'efface, sans condition.
  - **Identifiants de test** : `data-testid="invoice-catalog-prices-button"` (bouton),
    `data-testid="invoice-catalog-prices-status"` (zone `role="status"`),
    `data-testid="invoice-catalog-prices-reading"` (indicateur) et `data-testid="invoice-product-price-date"`
    (étiquette « prix au <date> » du sélecteur) ; sous la modale de conflit, la bibliothèque de dialogue masque le reste
    de la page, et une requête par rôle n'y trouve pas le bouton.

## Critères d'acceptation (reportés de la 70-1b-2, ex AC-3, AC-6 en partie, AC-8, AC-9 en partie, AC-10 en partie)

**Mocks et aides de test** : ceux de la 70-1b-2 (articles A 501 et B 502 posés par la 70-1b-2, mock de `listProducts` qui applique
la règle du prix à une date, aides remontées au niveau du fichier ; la règle du mock de `getProduct` s'écrit ici, voir ci-dessous). Le mock de `products.api` exporte `getProduct`.

**Restes reportés de la 70-1b-2 (validation v2-P1, L1 et L2)** : (a) le helper E2E `archiveProductViaApi` (absent d'`helpers/api-fixtures.ts`, seul AC-11 l'emploie : « article archivé » avant le clic) s'écrit ici ; (b) le mock de `getProduct` de la 70-1b-2 n'y est qu'un espion : **la règle du prix à une date au mock de `getProduct`**, et l'emploi de l'article B (502), s'écrivent ici, là où le bouton les lit.

3. **Le bouton (E2)**, Vitest. Sauf mention, deux lignes prises au catalogue le 2026-12-20 (A, puis A de nouveau) à
   `1000.00`, puis la date changée au 2027-01-15. Les réponses de `getProduct` sont des promesses différées quand le
   test le demande. **Une ligne retapée, puis remise à la valeur d'origine, redevient éligible** (règle visible, (c)).
   - (a) **changer la date ne déclenche rien** : après le changement (événements `input` et `change`) et le rendu,
     `getProductMock` n'a pas été appelé, **`listProductsMock` n'a pas été rappelé depuis son dernier état** (nombre
     d'appels relevé avant le changement), les deux lignes restent à `1000.00`, la zone de message est vide ;
     (a') **identifiants** : le bouton et la zone se retrouvent par `invoice-catalog-prices-button` et
     `invoice-catalog-prices-status` ;
   - (b) **clic** : `getProductMock` est appelé **une seule fois** (un article distinct), avec `(501, '2027-01-15')` ;
     les deux lignes passent à `1100.00` (forme du champ, depuis « 1100.0000 ») ; description, quantité, **taux** et
     compte inchangés ; message « 2 lignes mises à jour au 15.01.2027 », **avec un dictionnaire servi comme le
     serveur** : le test charge le dictionnaire par `loadI18nMessages`, `apiClient.get` **espionné** (`vi.spyOn`, non
     mocké au niveau du module : `isApiError`, du même module, sert au formulaire), avec les deux clés `-one` et
     `-other` pré-résolues **sans arguments** ; `_messages`, état du module, est **remis à vide** en `afterEach`
     (`loadI18nMessages` sur `{}`) pour ne pas fuir vers les tests suivants du fichier ; le test vérifie la forme
     plurielle. Puis date remise au 2026-12-20 et nouveau clic, sans retoucher les prix : les deux lignes reviennent
     à `1000.00` (preuve que `_pickedPrice` a suivi) ; (b') même dispositif, mais **une seule ligne A** (non le
     montage par défaut à deux lignes) → « 1 ligne mise à jour au 15.01.2027 » (et non « 1 lignes ») : le test est
     rouge si le code n'a qu'une clé ;
   - (c) une ligne A retapée à `1050` avant le clic n'est **pas** touchée, l'autre l'est ; message « 1 ligne mise à
     jour au 15.01.2027 » ; **puis la ligne retapée est remise à `1000.00`** : elle redevient éligible, un nouveau clic
     la met à `1100.00` ;
   - (c') une ligne A retapée à `1'000` (même montant, autre forme) **reste éligible** et passe à `1100.00` ;
   - (d) une ligne A dont **seule la description** a changé (« Loyer janvier ») reste éligible et passe à `1100.00` ;
     sa description reste « Loyer janvier » ;
   - (e) une ligne libre et une ligne de commentaire ne sont jamais éligibles : avec elles seules, le bouton est
     inactif ; avec une ligne A en plus, le clic ne touche qu'elle ;
   - (f) un brouillon ouvert (`invoice` fourni, lignes enregistrées) : bouton **inactif**, aucun `getProduct`, à
     l'ouverture, après un changement de date, et après `reloadFromServer` ; (f') dans ce brouillon, une ligne
     **ajoutée** depuis le catalogue → bouton actif ; date changée, clic → `getProduct` n'est appelé que pour
     l'article de cette ligne, seule elle change, les lignes enregistrées gardent leur prix ; (f'') même règle après
     un « Recharger » (`reloadFromServer` ne pose aucun lien) ;
   - (g) date vide ou incomplète (`0202`) → bouton inactif, aucun appel ;
   - (h) **aucun écart** : clic à une date où le catalogue donne les prix affichés (2026-12-20) → lignes inchangées,
     message « Aucune ligne à mettre à jour » ;
   - (i) **tout ou rien** : une ligne A et une ligne B ; la date est **changée avant le clic** (sans écart de prix,
     N20 ne serait pas tuée) ; la lecture de B échoue → aucune des deux ne change, message d'échec ;
   - (j) **pendant la lecture** (montage par défaut, promesse différée, formulaire bloqué, DP17-bis) : le bouton est
     `toBeDisabled()` (sous un `fieldset`, l'attribut n'est pas porté par chaque contrôle : `toBeDisabled()` et
     `:disabled` lisent aussi le `fieldset`) et l'indicateur « lecture des prix… » est présent ; **le message d'un clic
     précédent** (« 2 lignes mises à jour… », obtenu avant) **a disparu** dès le clic suivant, pendant la lecture ;
   - (j') **assertion générique** : **avant le clic**, le test relève l'ensemble des `input`, `select`, `textarea` et
     `button` du `<form>` qui sont **actifs** (`!gele(el)`) **sauf « Annuler »** (`invoice-form-cancel`) ; ↑ de la ligne 1
     et ↓ de la dernière sont déjà inactifs et n'en font pas partie. **Pendant la lecture, tout cet ensemble est
     `gele`** (il attrape un contrôle oublié, Contact, Échéance, Conditions et Projet compris, ainsi que
     « Enregistrer » qui est **hors** du `fieldset` : son propre `disabled`). Le test vérifie que l'ensemble relevé n'est
     pas vide et contient « Enregistrer », la date, le prix d'une ligne et les gestes de ligne ; **« Annuler » est
     asserté `not.toBeDisabled()`** (la règle « Annuler reste actif » a son test, et sa mutation N46) ; le bandeau-lien
     « Configurez les comptes de facturation » n'est pas dans l'ensemble (il reste actif) ;
   - (j'') **la réponse résolue** : tout l'ensemble relevé en (j') est de nouveau actif (`!gele`), l'indicateur
     disparaît, le **focus est sur le bouton** (`document.activeElement`) et les lignes sont à `1100.00` ; **même chose
     quand la lecture échoue** (promesse rejetée) : contrôles réactivés, focus sur le bouton, lignes inchangées, message
     d'échec **dans la zone `role="status"`, aucun toast** (`notifyError` non appelé) ; **« Annuler » pendant la
     lecture** (`goto` mocké, la lecture résolue ensuite) : aucune exception non rattrapée (`?.focus()`) ;
   - (j''') **gardes de fonction, dans un test à part de (j'')** et **sans retirer aucun attribut** (précédent de la
     75-2, l. 2611) : pendant la lecture, `fireEvent.click` **sur le bouton lui-même** (jamais son icône) — (1) la
     poubelle d'une ligne ne la retire pas (`removeLine`), (2) ↓ ne la déplace pas (`moveLine`), (3) « Depuis
     catalogue » n'ouvre pas le sélecteur (garde de l'`onclick`, `listProductsMock` non appelé), (4) « Ligne libre » et
     « Commentaire » n'ajoutent rien, (5) un clic sur le bouton « Prix du catalogue » lui-même n'ajoute **aucune
     seconde lecture** (revérification de `lectureCatalogue` au gestionnaire : `getProductMock` reste à un appel) ;
     (6) **un `submit` sur un formulaire envoyable** (contact choisi, lignes valides, réglages de facturation complets,
     comme le montage de la 75-2) n'appelle ni `getInvoiceSettings` ni `createInvoice` ni `updateInvoice` (`onSubmit`,
     Entrée dans un champ), **et le même `submit` envoyé après la fin de la lecture appelle bien
     `getInvoiceSettings`** (témoin positif : sans lui, un formulaire non envoyable rendrait (6) vert à vide) ; la garde
     de `onSubmit` est **après `e.preventDefault()`** ;
   - (k) dans un brouillon ouvert, une ligne A ajoutée depuis le catalogue, date changée, clic (message affiché) ;
     puis enregistrement : bouton inactif pendant `submitting` ; réponse 409 → bouton inactif pendant la modale de
     conflit ; « Recharger » avec une relecture différée → bouton inactif pendant le rechargement ; après la relecture,
     la zone de message est **vide** (harnais du `describe` de la 49-2) ; **« Annuler » pendant le rechargement**
     (`reloading` seul, la modale fermée, comme le test « AC5 (L10) » de la 49-2) → bouton **toujours inactif** (N26) ;
     le gel de la lecture ne couvre pas ces trois états, d'où N24 à N26 ;
   - (l) **issue inconnue (75-2, dans `main`)** : le bouton est inactif quand `unknownOutcome` est vrai (même `fieldset`,
     même `saisieGelee`) et **se réactive à « reprendre la saisie »** ; test ordinaire de cette story (la 75-2 y est) ;
     témoin : sous `unknownOutcome`, `lectureCatalogue` est faux et l'indicateur « lecture des prix… » **absent** ;
   - (m) **charge envoyée** : `ligneAEnvoyer` d'une ligne portant `_productId` et `_pickedPrice` rend un objet
     strictement égal à celui d'une ligne sans ces champs (égalité stricte) : ils ne partent jamais au serveur ;

6. **Textes** (les six clés du bouton ; l'étiquette du sélecteur est à la 70-1b-2) : `invoice-catalog-prices-button`
   (libellé), `invoice-catalog-prices-updated-one`, `invoice-catalog-prices-updated-other`, `invoice-catalog-prices-none`,
   `invoice-catalog-prices-failed`, `invoice-catalog-prices-reading`, dans les **quatre** catalogues ; deux clés plates
   pour le pluriel, sans sélecteur Fluent ; les `data-testid` d'E2 reprennent les mêmes noms. `sitesGabarit`,
   `sitesNonResolus` et `sitesTotal` **recomptés depuis la source** après les ajouts.
8. **Mutations** (reportées de la 70-1b-2, N6 y reste ; chacune nomme le test qui la tue) :
   - N7 le clic lit la date de la facture au choix de l'article au lieu de la date affichée → AC-3 (b) (appel avec
     `2026-12-20`) ;
   - N8 la garde `estDateStockable` retirée de l'état inactif du bouton → AC-3 (g) ;
   - N9 les lignes à prix retapé ne sont pas exclues → AC-3 (c) ;
   - N10 la comparaison du prix retapé faite sur le texte brut (`unitPrice === _pickedPrice`) au lieu des charges en
     `Big` → AC-3 (c') ;
   - N11 l'éligibilité compare aussi la description → AC-3 (d) ;
   - N12 `onProductSelect` ne pose pas `_productId` → AC-3 (b) (bouton inactif) ;
   - N13 `ligneDepuisReponse` pose un `_productId` (par exemple l'`id` de la ligne) et `_pickedPrice` (la charge du
     prix enregistré) → AC-3 (f) (bouton actif, `getProduct` appelé) ;
   - N14 la condition « aucune ligne éligible » retirée de l'état inactif du bouton → AC-3 (e) (lignes libre et de
     commentaire seules : bouton actif) ;
   - N15 une lecture par ligne au lieu d'une par article distinct → AC-3 (b) (deux appels) ;
   - N16 la mise à jour écrit aussi la description de l'article → AC-3 (d) (« Loyer janvier » remplacé par le nom de
     l'article) ;
   - N17 la valeur écrite est le prix brut du serveur, sans `unitPriceFieldValue` → AC-3 (b) (« 1100.0000 » au lieu de
     `1100.00`) ;
   - N18 `_pickedPrice` n'est pas mis à jour après la mise à jour → AC-3 (b), second clic (les lignes, devenues
     « retapées », restent à 1100.00) ;
   - N19 le message compte les lignes éligibles au lieu des lignes changées → AC-3 (h) (« 2 lignes mises à jour ») ;
   - N20 les lectures réussies sont appliquées malgré un échec (`Promise.allSettled` appliqué ligne à ligne) → AC-3 (i) ;
   - N23 `saisieGelee` perd `lectureCatalogue` (`unknownOutcome` seul) → AC-3 (j') (assertion générique : un contrôle au
     moins reste actif). **Une seule mutation pour le gel** : retirer `lectureCatalogue` de l'expression `disabled` d'un
     contrôle pris isolément (le bouton, la date, le prix, un geste, le sélecteur) ne change rien tant que le `fieldset`
     le couvre : ces mutations seraient équivalentes et ne sont pas écrites ;
   - N47 « Enregistrer » perd `|| lectureCatalogue` de son `disabled` (il est hors du `fieldset`) → AC-3 (j') ;
   - N46 « Annuler » déplacé dans le `fieldset`, ou gelé par `saisieGelee` → AC-3 (j') (`not.toBeDisabled()`) ;
   - N24 `submitting` retiré de l'état inactif → AC-3 (k) ; N25 `conflictOpen` retiré → AC-3 (k) ; N26 `reloading` retiré
     → AC-3 (k) (« Annuler » pendant le rechargement : `reloading` seul) ;
   - N27 `reloadFromServer` n'efface pas le message → AC-3 (k) (le message d'un clic préalable reste après
     « Recharger ») ;
   - N30 une seule clé de message (pluriel par sélecteur, ou clé unique) → AC-3 (b') (dictionnaire servi sans
     arguments : « 1 lignes ») **et** AC-5 (dictionnaire réel : « 1 ligne mise à jour ») ;
   - N31 `ligneAEnvoyer` reprend la ligne par spread (`_productId` et `_pickedPrice` partent au serveur) → AC-3 (m) ;
   - **Gardes de fonction (DP17-bis)**, chacune → AC-3 (j''') (`fireEvent.click` sur le bouton lui-même) : N40
     `saisieGelee` remplacé par `unknownOutcome` dans la garde de `removeLine` ; N41 dans celle de `moveLine` ; N42 la
     garde de `onSubmit` retirée ou placée **avant** `e.preventDefault()` (le témoin positif de (6) la fait mordre) ; N48
     dans l'`onclick` de « Depuis catalogue » ; N49 dans `addFreeLine` ou `addCommentLine` ; N50 la revérification de
     `lectureCatalogue` du gestionnaire du bouton retirée (double clic) ;
   - N38 `lectureCatalogue` non remis à faux après la réponse → AC-3 (j'') ; N39 non remis à faux après un échec de
     lecture (`finally` remplacé par le seul chemin de succès) → AC-3 (j'') ;
   - N43 le message du clic précédent n'est pas effacé à l'étape 1 → AC-3 (j) ; N44 le focus ne revient pas sur le
     bouton → AC-3 (j'') ; N45 l'échec de lecture passe par un toast (`notifyError`) au lieu de la zone
     `role="status"` → AC-3 (j'') ; N51 `bouton.focus()` sans `?.` → AC-3 (j'') (« Annuler » pendant la lecture) ;
   - *Numéros retirés, non réutilisés* : N21, N22, N28, N29 et N32 portaient sur la comparaison de date, l'empreinte
     et les états de rejet, que DP17-bis supprime ; **N33 à N37** (un contrôle laissé actif, un par contrôle),
     équivalentes sous le gel, remplacées par N23.
   *Défense en profondeur, sans mutation* : la condition `lineType` (lignes libres et de commentaire), structurelle
   (`_productId` n'est posé que par `onProductSelect`, `deplacerLigne` conserve les objets, aucune affectation de
   `lineType` n'existe dans le formulaire ; AC-3 (e) la garde comme témoin) ; **les revérifications du gestionnaire**
   au clic autres que `lectureCatalogue` (N8, N14, N24 à N26 : elles ne sont pas atteignables par un clic réel, le
   bouton étant alors inactif ; seule celle de `lectureCatalogue` se teste, par (j''') (5)).
9. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`) : bouton actif et bouton
   inactif (date incomplète, brouillon rouvert) ; message après une mise à jour au pluriel et au singulier (« 1 ligne mise à
   jour ») ; message « Aucune ligne à mettre à jour » ; message d'échec ; formulaire **grisé** avec l'indicateur « lecture des
   prix… » et « Annuler » actif (lecture ralentie pour la capture).
10. **Manuel FR** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, dans la sous-section de la 70-1b-2 ou une
    sœur, mêmes contraintes de forme, marqueurs `% Rnnn` à créer). **Règles visibles à écrire** :
    - le bouton « Prix du catalogue à cette date » relit les prix **à la date affichée au moment du clic** ;
    - les lignes concernées : celles prises au catalogue pendant la saisie et dont le prix n'a pas été retapé ; une
      ligne au prix retapé n'est pas touchée ; le même montant écrit autrement (« 1'000 ») ne compte pas comme
      retapé ; une ligne retapée puis remise au prix d'origine redevient concernée ; **la description ne compte pas** ;
    - seul le prix change, jamais la description, la quantité, le taux ni le compte ;
    - le message dit combien de lignes ont changé, ou qu'aucune n'était à mettre à jour ; en cas d'échec, il s'affiche
      dans la page et ne disparaît pas tout seul ;
    - le bouton est inactif quand la date est vide ou incomplète, quand aucune ligne n'est concernée, et pendant une
      lecture, un enregistrement, un conflit ou un rechargement ;
    - l'article repris peut être archivé depuis : le bouton relit son prix quand même (règle testée en AC-5) ;
    - **tout ou rien** : si la lecture échoue pour un article, aucune ligne ne change, et un message le dit ;
    - pendant la lecture des prix, la facture ne se modifie pas : les champs, les lignes et l'enregistrement sont
      inactifs et grisés, **sauf « Annuler » et les liens** ; ils se réactivent à la réponse, réussie ou non ;
    - les lignes déjà enregistrées d'un brouillon rouvert, ou rechargées après un conflit, ne sont pas concernées :
      elles se corrigent à la main, ou en reprenant l'article au catalogue ; une ligne prise au catalogue après la
      réouverture l'est ;
    - la ligne reprise reste une copie (R047) : le bouton ne change que le prix.
    **Texte périmé** : la règle R047 (« La copie a lieu une fois~: la ligne ne reste pas liée à l'article ») est à nuancer
    pour le bouton ; elle reste vraie pour la description, le taux et le compte.
11. **E2E** : étendre `invoice-dated-prices.spec.ts` de la 70-1b-2 : dans la facture datée de D_tôt, la date passe à D_tard,
    clic sur le bouton : 1100.00 et le message « 1 ligne mise à jour au <D_tard> » (dictionnaire **réel** du serveur :
    second test qui tue N30) ; **article archivé** avant le clic : le bouton relit quand même le prix (`GET
    /products/{id}?priceDate=…` ne filtre pas sur `active`), la ligne passe à 1100.00, aucun message d'échec ; dans la
    facture émise ou le brouillon de l'AC-4 de la 70-1b-2, le bouton est inactif (brouillon rouvert) et un clic sur une
    ligne ajoutée relève **une** requête `/api/v1/products/<id>?priceDate=<date>`. Lecture à `axe` (bouton, zone
    `role="status"`, formulaire gelé).

## Tâches / sous-tâches

- [ ] T0 — reprise : la 70-1b-2 est fusionnée ; relire chaque ligne citée ; vérifier la 75-2 (`fieldset`, gardes).
- [ ] T1 — test rouge : AC-3 (b) rouge.
- [ ] T2 — `LigneFormulaire` (`_productId`, `_pickedPrice`), `onProductSelect`, éligibilité (`invoice-lines.ts`).
- [ ] T3 — bouton, `saisieGelee`, gardes, message, focus (`InvoiceForm.svelte`).
- [ ] T4 — textes et catalogues (AC-6).
- [ ] T5 — E2E (AC-11) ; mutations (AC-8).
- [ ] T6 — recette visuelle (AC-9) ; manuel (AC-10) ; notes de version ; contrôle de forme comme à la 70-1b-2.
- [ ] T7 — gates (frontend, `cargo test -p kesh-i18n`, E2E complet).

## Dev Notes

### Charge des lectures

Le bouton lance jusqu'à 200 lectures simultanées (`MAX_LINES`, `InvoiceForm.svelte` l. 654 ; 200 articles distincts) ; l'API n'a pas de limiteur
de débit, aucun défaut à ce jour. Le formulaire restant **bloqué** pendant la lecture (DP17-bis), il l'est jusqu'à
la dernière réponse ou, au plus, jusqu'au délai du client API (`REQUEST_TIMEOUT_MS` = 30 000 ms, `api-client.ts`
l. 42) ; « Annuler » reste le recours de l'utilisateur.

### Recoupements propres au bouton

  - **98-7 (erreurs qui restent)** : un `notifyError` devient persistant jusqu'à sa fermeture. L'échec du bouton reste
    dans **sa zone `role="status"`** (jamais un toast, E2) ; l'échec de chargement du sélecteur garde son `notifyError`
    d'origine (non modifié par cette fiche).
- **89-8** : la garde `features/accounts/account-autocomplete-retry-inventory.test.ts` compte les balises
  `<AccountAutocomplete`. Cette fiche **n'en ajoute aucune** ; si le développement en ajoutait une, la garde s'étend dans
  le même commit (`loadError=` et `onRetry=`, ou entrée à `SANS_LOAD_ERROR` avec motif).
- **89-7 (taux désactivé)** : le bouton ne relit **que le prix** ; une ligne au taux désactivé le garde, avec sa marque
  « (désactivé) » et le refus à l'enregistrement (`validateClient`). Rien à coder ; AC-3 (b) vérifie « taux inchangé ».

### Findings de recyclage hérités (validation P1 à P6 du 2026-12-03, rapports `kesh-gate-logs/701/70-1b-2-validation-P*.md`)

Le second recyclage de la 70-1b-2 venait de **la lecture bloquante** (DP17-bis) et non du sélecteur : M1 de la P4 (réponse
écartée, jeton), M2 de la P5 (mutations équivalentes du `fieldset`, N33 à N37), M4 de la P6 (`removeAttribute` dans les tests
de gel), M1 et M2 de la P6 (fusion avec le `fieldset` de la 75-2, « Annuler » sans test), M3 de la P6 (garde de `onSubmit`
non tuée, N42). Réponses déjà écrites ci-dessus : un seul état `saisieGelee` dans le `fieldset` de la 75-2, « Enregistrer »
au `disabled` propre, « Annuler » hors du gel, gardes de fonction testées par `fireEvent.click` sur le bouton lui-même
(précédent de la 75-2 l. 2611), garde de `onSubmit` après `e.preventDefault()` avec témoin positif. **Si cette fiche recycle
encore**, la variante B de l'ancien signal est la suivante : garder le bouton **sans lecture bloquante** (un refus plutôt
qu'un blocage : bouton inactif pendant sa lecture, n'écrit que les lignes dont le prix est encore, à la réponse, celui du clic).

## Questions au Project Lead

- **Q10 (reportée, ouverte, sans bloquer)** — choix de produit que la fiche a tranchés seule, à confirmer ; recommandation de
  l'orchestrateur : les garder, tous conformes à « rien ne change sans geste ». Douze choix (le treizième, `Amount`, est à la
  70-1b-2) :
  1. « 1'000 » retapé sur « 1000.00 » **ne compte pas comme retapé** (comparaison en `Big`) ;
  2. le message compte les lignes **dont le prix a changé**, non les lignes éligibles ;
  3. la **description ne compte pas** dans l'éligibilité : une ligne dont seule la description a changé est mise à
     jour ;
  4. **la lecture est bloquante** (DP17-bis) : pendant elle, les champs, les lignes et « Enregistrer » sont inactifs et
     le bouton aussi ;
  5. **le bouton relit le prix d'un article archivé depuis la prise au catalogue**, comme le fait le serveur (il ne
     filtre pas sur `active`) ; l'alternative serait d'écarter cet article ou de le signaler à l'écran ;
  6. **le bouton est toujours visible**, inactif quand rien n'est éligible, au lieu d'apparaître au besoin ;
  7. **seul le prix est relu** : ni le taux de TVA ni le compte de l'article ne suivent (E2, AC-10) ;
  8. **« Annuler » reste actif** pendant la lecture (une navigation, non une modification), et **les liens du formulaire
     aussi** (le bandeau « Configurez les comptes de facturation ») ;
  9. **le blocage reprend le gel de la 75-2** (un seul `fieldset`, un seul état `saisieGelee`) : Contact, Échéance,
     Conditions de paiement et Projet compris ; « Enregistrer », hors du `fieldset`, a son propre `disabled` ;
  10. **une ligne retapée puis remise à la valeur d'origine redevient éligible** (conséquence de la comparaison en
      `Big`) ; écrit au manuel ;
  11. **l'échec de lecture ne passe jamais par un toast** : il s'écrit dans la zone `role="status"` du bouton (le
      formulaire emploie `notifyError` ailleurs) ;
  12. **le formulaire entier est grisé** pendant la lecture (`disabled:opacity-60`, hérité de la 75-2) : c'est un état
      visible, écrit au manuel ;

## Décisions du Project Lead (reportées)

- **DP17 (2026-12-03)** — Un bouton explicite remplace l'avis automatique de DP6.
  - Le sélecteur d'article prend le prix à la date de la facture, avec l'étiquette « prix au <date> » (E1, inchangé).
  - Changer la date ne déclenche rien : aucune lecture, aucun avis, aucune minuterie. Les lignes gardent leur prix.
  - Un bouton « Prix du catalogue à cette date », près des lignes, n'agit qu'au clic. Il lit la date au moment du
    clic, celle affichée, et ne fait rien si elle n'est pas stockable (bouton inactif).
  - Il relit les prix à cette date pour les lignes prises au catalogue (`_productId`) dont le prix n'a pas été retapé
    (`unitPricePayload(unitPrice)` égale `_pickedPrice`), met à jour ces lignes, puis affiche « N lignes mises à jour
    au <date> » ou « aucune ligne à mettre à jour ».
  - Tout ou rien : si une lecture échoue, aucune ligne ne change, et un message d'échec s'affiche.
  - Le bouton est inactif pendant la lecture, l'enregistrement, un conflit ou un rechargement, et quand aucune ligne
    n'est éligible.
  - Si la date ou les lignes changent pendant la lecture, la réponse est écartée (jeton de clic) et un message invite
    à recommencer. *(Texte d'origine, **remplacé par DP17-bis ci-dessous** : plus aucune réponse n'est écartée.)*
  - Après la mise à jour, `_pickedPrice` prend le nouveau prix.
  - Les lignes d'un brouillon rouvert ne portent pas de lien d'article (DP11) : elles ne sont pas éligibles, et le
    manuel le dit.
  - Q9 devient sans objet, sauf « une ligne au prix retapé n'est pas touchée », qui devient la règle ; « la
    description ne compte pas » reste une règle écrite au manuel.
- **DP17-bis (2026-12-03) — décision de conception de l'orchestrateur, signalée au Project Lead.** *Elle précise le
  mécanisme de DP17 sans en changer le principe ni le comportement visible, sauf qu'on ne peut plus rien modifier
  pendant la lecture.* La lecture du bouton est **bloquante** : pendant elle, le formulaire entier est inactif
  (« Enregistrer », date, lignes, sélecteur d'article, bouton) et un indicateur « lecture des prix… » s'affiche ; il
  se réactive à la réponse, réussie ou non. La date et les lignes ne pouvant plus changer pendant la lecture, ni
  l'enregistrement, ni le conflit, ni le rechargement ne pouvant y survenir, **la réponse n'est plus jamais écartée** :
  l'empreinte des lignes, la comparaison de date, les états de rejet (`submitting`, `conflictOpen`, `reloading` à
  l'arrivée) et le message « recommencer » disparaissent ; `reloadFromServer` efface simplement le message.
  *Motif : trois MEDIUM de la validation P4 (M1, M2, M3) naissaient des remédiations successives de ce mécanisme.*
  Le texte de DP17 ci-dessus reste celui d'origine : sa ligne sur la réponse écartée est remplacée par DP17-bis.

## Notes de version

- Le bouton « Prix du catalogue à cette date » reprend, au clic, les prix du catalogue à la date affichée. Il concerne les
  lignes prises au catalogue pendant la saisie, dont le prix n'a pas été retapé.
- Les lignes déjà enregistrées d'un brouillon rouvert ne sont pas concernées. Pendant la lecture des prix, la facture
  ne se modifie pas. Si la lecture échoue, aucune ligne ne change.

## Change Log

- 2026-12-10 — née du report de la 70-1b-2 (variante A, décision de Guy, premier recyclage de la 70-1b-2). Texte reporté
  tel quel depuis la fiche du 2026-12-10 (`075201d27`), **non revalidé** ; la validation repart à P1 après celle de la 70-1b-2.
  Statut `drafted`.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

