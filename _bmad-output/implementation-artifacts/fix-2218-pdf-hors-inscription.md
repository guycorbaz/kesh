# Correctif : aucune mention de TVA sur la facture d'une société hors inscription (#2218)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24, branche `story/fix-2218-pdf-hors-inscription`, partie de `origin/main` à `11088b168`
(release 0.29.0 et son bilan). Story de correction, une issue : **#2218** (P2, `bug`), milestone **v0.30.0**.
**Sans migration**, sans changement de l'API ni de l'export. Règle décidée par le Project Lead le 2026-12-24 et relue
avec le contributeur de la TVA, qui relira la fiche (domaine de la TVA, Epics 81 à 88).*

## Story

En tant que **société qui n'est pas inscrite à la TVA**,
je veux que **mes factures, rappels et avoirs ne parlent pas de TVA** — ni colonne « TVA », ni « 0 % » —, et que le
formulaire propose 0 % sur une ligne neuve,
afin que **mes documents ne laissent pas croire que je facture une taxe à 0 %**.

## La règle (décision du Project Lead, 2026-12-24)

1. **Le PDF** d'une facture, d'un rappel ou d'un avoir **n'imprime ni l'en-tête « TVA » de la colonne ni le taux des
   lignes**, sur toutes ses pages, si **deux conditions** sont réunies :
   - **la société est hors inscription** à la date qui fait foi : le statut de `vat_settings::status_at_on`
     (kesh-db) est `StatutTva::NonAssujetti { motif: MotifNonAssujetti::HorsInscription }`, **et ce seul motif**.
     « Non assujetti » tout court ne suffit pas : `MotifNonAssujetti::AnneeNonReglee` (une inscription couvre la date,
     son année n'est pas réglée) est une société **inscrite**, qui garde sa colonne. De même, les codes de service
     des documents (`service_documents_codes`) ne servent pas de critère : ils couvrent aussi l'année non réglée ;
   - **aucune ligne du document ne porte un taux strictement positif.**
2. **La date qui fait foi** : celle de la facture pour la facture et pour son rappel ; pour un avoir, **celle de la
   facture créditée** (et non celle de l'avoir).
3. **Une société inscrite garde la colonne**, 0 % compris. **Un PDF figé et présent ne change pas** ; prennent la
   forme nouvelle les pièces que le manuel énumère déjà (`facturation.tex:748`) : la facture validée jamais
   téléchargée ni envoyée, le PDF refigé, le rappel (produit à chaque envoi) et l'avoir (produit à chaque
   téléchargement). **L'export et l'API ne changent pas.**
4. **À l'écran** : hors inscription à la date de la facture, une **ligne neuve** du formulaire prend **0 %** par
   défaut (aujourd'hui 8,1 %) ; si le taux 0 n'est pas proposé à cette date (désactivé), elle garde 8,1 % (Q3) ; une
   date changée après coup ne modifie pas les lignes déjà saisies (Q4). La fiche d'une facture cache la colonne
   « TVA % » dans le même cas que le PDF (Q1, réponse du Project Lead du 2026-12-24).
5. **Hors de cette story** : arrêter ou avertir une société hors inscription qui valide une ligne à taux positif
   (choix en attente, noté à l'issue #2218). Ici, une ligne à taux positif **garde** simplement la colonne.

## État des lieux, relu au code (`11088b168`)

### Le PDF (`crates/kesh-qrbill`)

- **Le pied et le total suivent déjà la règle des taux positifs.** `lignes_du_pied` (`src/pdf.rs:3290-3300`) rend
  une liste **vide** quand le pied n'a aucun taux positif et aucun arrondi : ni *Net*, ni ligne de TVA, ni *Brut*.
  `cle_du_total` (`src/pdf.rs:3343-3349`) intitule le total « Total » (`invoice-pdf-total`) sans taux positif, « Total
  TTC » sinon. **Rien à changer au pied ni au total** : ce que l'issue appelle « lignes de TVA au pied » ne s'imprime
  déjà pas pour un document tout à 0 %. Avec un arrondi non nul, le pied imprime *Net*, *Brut*, *Arrondi* — aucun mot
  « TVA » (voir C2, § *Questions pour le contributeur*).
- **Ce qui imprime « TVA » et « 0 % » aujourd'hui** :
  - l'en-tête de colonne `i18n.get("invoice-pdf-vat")` dans `dessiner_en_tetes_de_colonnes`
    (`src/pdf.rs:976-1028`, le texte aux lignes `1009-1015`), appelée pour **chaque page** qui porte le tableau
    (`dessiner_pages`, `src/pdf.rs:650`) — les pages de suite répètent l'en-tête ;
  - le taux de chaque ligne chiffrée, `format_vat_rate(&line.vat_rate, …)` dans `dessiner_ligne`
    (`src/pdf.rs:1100-1106`), appelée à `src/pdf.rs:662`.
- **La géométrie ne dépend pas de la colonne** : `COL_VAT` (`src/pdf.rs:1240`) n'est qu'une abscisse ; la
  hauteur d'une rangée vient de la désignation (`lignes_de_designation`), le plan (`paginer`, `plan_avec_bloc`) ne lit
  pas le taux. Ne pas dessiner deux textes ne change ni la pagination ni le contrôle des lignes de la validation.
- **Les données du rendu** : `InvoicePdfData` (`src/types.rs:123-185`). Le crate est **présentationnel** et ne
  dépend pas de `kesh-db` (DD-14) : il ne peut pas lire le statut ; l'appelant doit lui dire quoi dessiner.
- **Les mentions** : `mentions_du_document` (`kesh-core/src/accounting/mentions_tva.rs:145-162`) n'en rend aucune
  pour un document non assujetti, **sauf** l'autoliquidation si la case figée est cochée (voir C1). Le N° TVA de la
  société n'est rendu qu'à une date assujettie (`status_and_number_at_on`, `kesh-db/src/repositories/vat_settings.rs:
  133-…`). Le **N° TVA du client** (`invoice-pdf-customer-vat-number`, « N° TVA client ») s'imprime dès que la
  facture en porte un figé, quel que soit le statut de la société (voir C1).

### Le service qui prépare les données (`crates/kesh-api`)

- **Facture et rappel** : `render_document` (`src/routes/invoice_pdf_service.rs:351-437`) lit la TVA du document
  **une fois**, à `invoice.date`, par `TvaDuDocument::lire` (`:117-163`, qui appelle
  `vat_settings::status_and_number_at` et calcule `assujetti`), puis `build_qrbill_inputs` (`:480-648`) construit
  `InvoicePdfData` (littéral `:605-645`). Le **rappel** passe par la même fonction (`PdfDocument::Reminder`), avec la
  même date : il hérite de la règle sans code propre. **Un rappel n'est rendu qu'à l'envoi par e-mail**
  (`src/routes/invoice_email.rs:604-612` et `:1433-1441`, seuls sites de production) : aucune route ne sert le PDF
  d'un rappel déjà envoyé, rien n'en est conservé (le manuel le dit : `facturation.tex:806`, `:1152`). La facture
  **figée et présente** ne passe plus par là : `issued_invoice_pdf::get_or_freeze`
  (`src/routes/issued_invoice_pdf.rs:95-113`) sert le fichier tel quel (`serve_frozen`). Passent en revanche par
  `render_document`, donc par la règle nouvelle : la facture **validée jamais téléchargée ni envoyée**, qui se fige
  à son premier rendu (`:95-113`, `render_and_pose` `:139-160`), et le **refigeage** d'une facture figée dont le
  fichier a disparu (`issued_invoice_pdf::refreeze`, `:238-262`).
- **Avoir** : `get_credit_note_pdf` (`src/routes/credit_notes.rs:335-453`) lit à la facture d'origine son numéro, son
  pays, son N° TVA client et sa case (`SELECT … FROM invoices`, `:361-379`, terminée par `.unwrap_or_default()`) —
  **pas sa date** —, puis
  `TvaDuDocument::lire` à **`cn.date`** (`:397-409`, mentions à la date de l'avoir, C-6-13 de la 85-6), et
  `build_credit_note_pdf_data` (`:279-333`) construit `InvoicePdfData`. **Un avoir n'est jamais figé** : il se rend à
  chaque téléchargement.
- **Spécimen de l'e-mail d'essai** : `email_test.rs:193-212` et `email_test/specimen.rs:139-177`, lignes fictives à
  `TAUX = 8.10` (`specimen.rs:33`) : un taux positif, donc colonne gardée par la règle, quel que soit le statut
  (voir § *Autres défauts de taux* et Q5).
- **Autres littéraux `InvoicePdfData`** : `src/qr_decode.rs:1025` (test), et dans `kesh-qrbill` les fixtures, tests et
  exemples (`src/fixtures.rs`, `src/pdf.rs` ×61 dont une partie par `..base`, `tests/*.rs`,
  `examples/capture_qr_facture.rs`). Le compilateur les énumère : **à recompter**, non à supposer.

### Le statut TVA (`crates/kesh-core`, `crates/kesh-db`)

- `StatutTva` et `MotifNonAssujetti` : `kesh-core/src/accounting/vat_settings.rs:530-563` ; `statut_a_la_date`
  (`:578-600`) rend `HorsInscription` quand aucune inscription ne couvre la date, `AnneeNonReglee` quand une
  inscription la couvre sans année réglée.
- Lecteurs : `vat_settings::status_at` / `status_at_on` (`kesh-db/src/repositories/vat_settings.rs:94-113`),
  `status_and_number_at[_on]` (`:119-…`). **Aucun changement à `kesh-db`.**

### L'écran (`frontend`)

- **Formulaire** (`src/lib/components/invoices/InvoiceForm.svelte`) :
  - la règle actuelle du défaut est **double** : `DEFAULT_VAT = vatOptions[0] ?? '8.10'` (`:109`), et l'effet de
    repli ci-dessous, qui préfère `'8.10'` s'il est dans la liste ; une ligne neuve prend `DEFAULT_VAT` à la création de la facture
    (`initLines`, `:163-165`) et à l'ajout d'une ligne libre (`addFreeLine`, `:570-572`), marquée
    `_vatPlaceholder: !listeChargee` tant que la liste des taux de la date n'est pas reçue ;
  - l'effet de repli (`:125-136`) repointe les lignes provisoires sur `'8.10'` s'il est dans la liste, sinon sur la
    première valeur — **sans regarder le statut** ;
  - le statut de la date est déjà chargé par `VatEntry` (`vat.loadStatus(d)`, `:783-790`) ; `statusNow`
    (`:777-779`) ne le rend que s'il est celui de la date du champ ; `registrationOfStatus`
    (`src/lib/features/vat-codes/vat-code-visibility.ts:74-81`) traduit déjà exactement la règle :
    `subject` ou `year_not_set` → `registered`, `not_registered` → `not_registered`. Après un échec, `statusState`
    reste `'error'` pendant la lecture d'une nouvelle date (`vat-entry.svelte.ts`, `loadStatus` ne le remet pas en
    attente) ;
  - `_vatPlaceholder` ne tombe pas quand l'utilisateur choisit lui-même un taux (`bind:value`, `:1632`) : l'effet de
    repli peut écraser ce choix tant que la marque reste.
  - Une ligne venue d'un article (`onProductSelect`) prend le taux de l'article : **hors de la règle** (ce n'est pas
    une ligne neuve « libre »), elle garde son taux.
- **Fiche** (`src/routes/(app)/invoices/[id]/+page.svelte`) : charge le statut à `invoice.date` (`:202-218`,
  `vat.registration`), affiche toujours la colonne « TVA % » (`:1833`, cellule `invoice-line-vat-rate-{index}`
  `:1867`), compte ses colonnes par `COLONNES_LIGNES = 6 + (showVatColumn ? 1 : 0)` (`:236`) et pose le pied commun
  `DocumentFooter` (`:1891-1895`), qui imprime déjà « Total » seul sans taux positif ni arrondi.

### Autres défauts de taux, hors de la règle

Hors inscription, d'autres défauts restent à 8,1 % : une ligne qui en naît porte un taux positif, et la règle garde
alors la colonne du document.

- **L'article neuf** (`src/routes/(app)/products/+page.svelte` : `formVatRate = $state('8.10')` `:138`, et
  `vatOptions[0]?.value ?? '8.10'` à la remise à zéro `:392`). La page lit déjà l'inscription, **non datée**
  (`registrationOf(vatSettingsLoad)`, `src/lib/features/accounts/vat-default.ts:50-59` : une inscription de
  n'importe quelle période suffit) — un article n'a pas de date. Une ligne de facture venue d'un article prend son
  taux. **Q5, ouverte** : option non retenue pour l'instant, rien n'y change dans cette story.
- **Le bail** (Epic 80, non publié : `LeaseForm.svelte`, `initialCreateVat`) : la story 80-1c y remplace le taux par
  un code TVA facultatif. **Pas touché ici** (autre story).
- **Le spécimen de l'e-mail d'essai** (`specimen.rs:33`, colonne forcée par ses lignes à 8,1 %) : sans effet sur une
  pièce réelle.

### Recoupements avec d'autres branches

- **Epic 70** (`origin/epic/70-factures-recurrentes`) modifie `InvoiceForm.svelte` en **25 hunks**, recomptés par
  `git diff 11088b168...origin/epic/70-factures-recurrentes -- <fichier> | grep -c '^@@'` (de la ligne 15 à la
  ligne 1862 de `main`) : `addFreeLine` y prend `if (saisieGelee) return;` (`:564` de `main`). Le
  changement de cette story à `addFreeLine` (`:572`, `_vatPlaceholder`) est **à deux lignes** de ce hunk : conflit de
  texte possible, trivial ; le second arrivé résout en gardant les deux. Aucun autre recoupement : aucun hunk ne
  touche `DEFAULT_VAT` (`:109`), l'effet `:125-136`, `initLines` (`:163-165`) ni `statusNow` (`:777-790`).
- **Epic 80** (`origin/epic/80-baux-loyers`) ne touche ni `InvoiceForm.svelte`, ni `kesh-qrbill`, ni
  `invoice_pdf_service.rs`, ni `credit_notes.rs`. **Une facture née d'un bail** est une facture ordinaire : son PDF
  passe par `render_document`, la règle s'y applique **sans code propre** (critère 6).
- **Epics 86 et 87 du contributeur** : ajouts annoncés vers les lignes 1340 et 1361 de `InvoiceForm.svelte`
  (`fieldset` de la saisie, champs de tête). Cette story n'y touche pas ; elle reste sur `:109`, `:125-136`, `:165`,
  `:572`.

## Décision technique

### Le prédicat, écrit une fois (DRY)

Dans **`kesh-core/src/accounting/mentions_tva.rs`** (règles d'impression d'un document, pur, zéro I/O) :

```rust
/// Story fix-2218 — la société est-elle hors inscription (et seulement cela) ?
/// `AnneeNonReglee` : inscrite, donc `false`.
pub fn hors_inscription(statut: &StatutTva) -> bool;

/// Story fix-2218 — **la** règle : la colonne TVA d'un document s'imprime, sauf si la société est
/// hors inscription à la date qui fait foi ET qu'aucun taux n'est strictement positif.
pub fn colonne_tva_imprimee(hors_inscription: bool, taux: impl IntoIterator<Item = Decimal>) -> bool;
```

(Les noms sont une proposition ; une méthode `StatutTva::hors_inscription()` dans `vat_settings.rs` convient aussi,
pourvu que l'écriture du motif soit unique.)

### Son chemin jusqu'au rendu

1. **`kesh-qrbill`** : `InvoicePdfData` prend un champ **obligatoire** `colonne_tva: bool` (sans défaut : un site
   oublié ne compile pas, comme `LinePdfKind`). `dessiner_pages` le passe à `dessiner_en_tetes_de_colonnes` et à
   `dessiner_ligne` ; à `false`, ni l'en-tête `invoice-pdf-vat` ni le taux ne se dessinent, **sur toutes les pages**.
   Aucune autre colonne ne bouge (variante la plus simple : pas de remise en page). Le crate ne calcule rien.
2. **`kesh-api`, facture et rappel** : `TvaDuDocument` gagne `hors_inscription: bool`, posé par `lire` depuis le
   statut qu'il lit déjà (`hors_inscription(&statut)`) — aucune requête de plus. `build_qrbill_inputs` pose
   `colonne_tva: colonne_tva_imprimee(tva.hors_inscription, lines.iter().map(|l| l.vat_rate))`.
3. **`kesh-api`, avoir** : la requête `:361-379` lit aussi `date` de la facture d'origine ; le statut à cette date se
   lit par `vat_settings::status_at` (qui délègue à `status_at_on`) ; `build_credit_note_pdf_data` reçoit le booléen
   `colonne_tva_imprimee(hors_inscription(&statut_facture), lignes de l'avoir)`. Les mentions de l'avoir restent lues à
   sa propre date (85-6, C-6-13 ; voir C3). La facture d'origine introuvable est exclue par la clé étrangère ; la date
   se lit en **`Option<NaiveDate>`**, et son absence se replie **explicitement** sur `cn.date`, commenté (cas
   impossible, non testé) — jamais par le `.unwrap_or_default()` actuel de la requête, qui donnerait en silence le
   1970-01-01, donc « hors inscription ».
4. **Spécimen** : `colonne_tva: true`, commentaire : ses lignes sont à 8,1 % (`TAUX`), la règle garderait la colonne.
   Pas de lecture de statut de plus.
5. **Factures figées et présentes** : inchangées par construction (`serve_frozen`). Suivent la règle dès la mise à
   jour, par `render_document`, sans code propre : la facture validée jamais téléchargée ni envoyée (figée à son
   premier rendu, sans colonne dans le cas de la règle), le PDF refigé, le rappel neuf (produit à chaque envoi) et l'avoir (produit à chaque
   téléchargement), y compris pour une facture ancienne : l'écart entre une facture figée avec sa colonne et son
  rappel neuf ou son avoir sans colonne est accepté (Q2) et se dit aux Notes de version.

### L'écran

- Un **miroir** du prédicat dans le frontend, pur et testé, dans un fichier neuf
  `src/lib/features/invoices/vat-rate-column.ts` (comparaisons de valeurs en `big.js`, jamais de chaînes) :
  - `colonneTauxVisible(registration: VatRegistrationState, taux: string[]): boolean` — `false` seulement si
    `registration === 'not_registered'` et aucun taux lisible `> 0` ; `pending` et `unknown` : `true` (comportement
    actuel) ;
  - `tauxParDefautDeLigneNeuve(options: string[], registration): string` — hors inscription, l'option de valeur 0
    si la liste en a une ; sinon (taux 0 désactivé à la date, Q3) `'8.10'` s'il y est, sinon la première. Cette fonction **unifie** la règle double
    actuelle sur celle de l'effet : pour une société inscrite dont la liste ne commence pas par 8,10 mais le
    contient, `initLines` et `addFreeLine` prendront désormais 8,10 et non la première valeur (changement voulu,
    à écrire au Dev Agent Record et testé).
  Le miroir est déclaré comme tel dans son JSDoc (précédent : `proposeeParLeMiroir`, 85-6b2) : l'API ne change pas,
  la fiche ne peut lire que le statut.
- **Formulaire** (`InvoiceForm.svelte`, changement minimal) : un `$derived` `statutEnAttente` (date stockable et
  `statusNow === null` alors que `vat.statusState !== 'error'`) ; `DEFAULT_VAT` et le repli de l'effet `:125-136`
  passent par `tauxParDefautDeLigneNeuve(vatOptions, statusNow ? registrationOfStatus('ok', statusNow) : …)` ; une
  ligne reste provisoire tant que la liste **ou** le statut de la date manque (`_vatPlaceholder` aux deux sites,
  `:165` et `:572`, et la garde de l'effet). Le sélecteur de taux reste : l'utilisateur peut choisir un taux positif.
  **Un choix de l'utilisateur retire la marque** (`onchange` du sélecteur, `:1631` : `line._vatPlaceholder = false`) :
  attendre aussi le statut élargit la fenêtre où l'effet de repli écraserait ce choix, et un taux écrasé fausserait
  la TVA de la facture — cela se code. Le cas du statut relu après un échec (`statusState` resté `'error'`, donc
  `statutEnAttente` faux et défaut 8,1 % sans marque) s'écrit aux cas rares. **Une date changée après coup ne
  repointe aucune ligne déjà saisie** (Q4) : l'effet de repli ne touche que les lignes encore marquées provisoires,
  et aucun code neuf ne relit les taux au changement de date.
- **Fiche** (variante A, retenue par le Project Lead le 2026-12-24 — Q1) : la colonne « TVA % » et sa cellule s'affichent si
  `colonneTauxVisible(vat.registration, taux des lignes chiffrées)` ; `COLONNES_LIGNES` en tient compte (le
  `colspan` des commentaires et de `DocumentFooter` suit). Aucun texte neuf. La fiche ne montre pas d'avoir : les
  écrans d'avoir sont hors de cette story.

## Critères d'acceptation

1. **PDF, hors inscription, sans taux positif** : la facture d'une société dont aucune inscription ne couvre la date,
   à un client sans N° TVA, toutes lignes à 0 % : **aucun texte dessiné égal à « TVA » ni à « 0 % »**, ni à la
   première page ni aux pages de suite ; le total s'intitule « Total ». Les autres colonnes et les montants sont
   inchangés. Les assertions de PDF de cette story portent sur le **texte entier d'un élément** (`== "TVA"`,
   `== "0 %"`), jamais sur une sous-chaîne : le N° TVA du client (« N° TVA client: … ») et celui de la société
   (« N° TVA: CHE-… TVA ») contiennent « TVA » sans être la colonne.
2. **PDF, hors inscription, une ligne à taux positif** : la colonne « TVA » et les taux de **toutes** les lignes
   s'impriment (« 8,1 % » et « 0 % ») ; pied et total comme aujourd'hui.
3. **PDF, société inscrite, tout à 0 %** : la colonne et « 0 % » s'impriment (comme aujourd'hui).
4. **PDF, année non réglée** (une inscription couvre la date, son année n'est pas réglée) : la colonne et « 0 % »
   s'impriment.
5. **Rappel et avoir** suivent la règle — le rappel à l'envoi (seul moment où il est produit), l'avoir à chaque
   téléchargement ; **l'avoir lit le statut à la date de la facture créditée** : l'avoir, daté
   pendant l'inscription, d'une facture datée avant l'inscription n'a pas de colonne ; l'avoir, daté après la fin de
   l'inscription, d'une facture datée pendant l'inscription, tout à 0 %, garde sa colonne.
6. **Facture née d'un bail** : aucune ligne de code propre ; elle passe par `render_document` (vérifié par lecture à
   l'intégration de l'Epic 80, consigné au Dev Agent Record).
7. **PDF figé et présent** : une facture figée avant la mise à jour, dont le fichier est présent, se sert à
   l'identique (le test existant `un_pdf_fige_est_servi_tel_quel` reste vert). La facture validée jamais téléchargée
   ni envoyée et le PDF refigé passent par `render_document` et suivent la règle nouvelle, sans code propre (vérifié
   par lecture, consigné au Dev Agent Record).
8. **Export et API inchangés** : aucun champ, route ni colonne d'export ne change ; `git diff` sur `crates/kesh-api/
   src/exports/` et les types OpenAPI vide.
9. **Formulaire** : hors inscription à la date de la facture, la première ligne d'une facture neuve et toute ligne
   libre ajoutée prennent 0 % ; hors inscription sans taux 0 dans la liste de la date (désactivé), 8,1 % (Q3) ; une
   société inscrite (ou d'année non réglée) garde 8,1 % ; statut en échec : 8,1 % (comportement actuel) ; une ligne
   d'article garde le taux de l'article ; un taux choisi par l'utilisateur pendant l'attente de la liste ou du statut
   n'est jamais écrasé ; une date changée après la saisie d'une ligne, de part et d'autre d'une inscription, ne
   change pas le taux de cette ligne (Q4). Le défaut d'un article neuf ne change pas (Q5 ouverte, hors de cette
   story).
10. **Fiche** (variante A, retenue — Q1) : hors inscription à la date de la facture et sans taux positif, ni en-tête « TVA % » ni
    cellule de taux ; dès qu'une ligne a un taux positif, ou pour une société inscrite, la colonne revient ; le pied et
    les commentaires couvrent toujours toute la largeur.
11. **Manuel** : la règle s'écrit **une fois** au manuel de l'utilisateur (tâche 6), renvoie à l'énumération
    existante des PDF figés et régénérés (`facturation.tex:748`) sans la répéter, et la phrase devenue fausse de
    `facturation.tex:268` est corrigée.
12. **Aucune migration**, aucune clé i18n neuve.

## Tests qui rougissent sans le correctif

Chacun se voit **rouge sur `main`** (ou par mutation du correctif, consignée) avant d'être vert.

- **`kesh-core`** (`mentions_tva_tests.rs` ou voisin) : table complète de `colonne_tva_imprimee` × `hors_inscription`
  — `HorsInscription` + tout à 0 → `false` ; `HorsInscription` + un taux positif → `true` ; `AnneeNonReglee` + tout à
  0 → `true` ; `Assujetti` + tout à 0 → `true` ; aucune ligne (que des commentaires) hors inscription → `false`.
  `hors_inscription` pour les trois statuts. Mutation : remplacer le `matches!` par « non assujetti » rougit le cas
  `AnneeNonReglee`. **Implication** (cas rare de la ligne de montant nul) : pour des lignes où
  `colonne_tva_imprimee(true, taux)` vaut `false`, `pied(…)` ne rend aucun groupe à taux positif.
- **Forme des assertions de PDF** (kesh-qrbill et kesh-api) : le texte est la suite des textes dessinés
  (`empreinte::textes`, joints par `|` dans `pdf_pied_mentions_e2e.rs:189-195`) ; la colonne se prouve par **texte
  entier** — `!t.split('|').any(|x| x == "TVA")` et `!…any(|x| x == "0 %")` (patron de `:504`) —, et, si
  `empreinte::textes` rend l'abscisse, par l'absence de tout texte à l'abscisse `COL_VAT`. **Jamais de
  `contains("TVA")`** : le N° TVA de la société (`NUMERO_SOCIETE = "N° TVA: CHE-109.322.551 TVA"`, `:206`) et celui
  du client contiennent la sous-chaîne.
- **`kesh-qrbill`** (`src/pdf.rs`, par `textes_du_pdf`) : `colonne_tva: false` → aucun texte égal à « TVA » ni à
  « 0 % » ; `true` → les deux, comme aujourd'hui ; un document de **plusieurs pages** à `false` → aucun en-tête
  « TVA » sur les pages de suite ; la pagination (nombre de pages, ordonnées du bloc de fin) est la même à `true` et à
  `false`.
- **`kesh-api`, par la base et le HTTP** (`tests/pdf_pied_mentions_e2e.rs`, montage existant `monter`, sans
  inscription par défaut ; un **client suisse sans N° TVA** à ajouter au montage) :
  1. `hors_inscription_sans_taux_positif_aucune_tva` — facture tout à 0 %, sans inscription : aucun texte égal à
     « TVA » ni à « 0 % », total « Total » ; **rouge sur `main`** (les deux y sont) ;
  2. `hors_inscription_avec_taux_positif_garde_la_colonne` — une ligne à 8,1 % sans code (la validation l'accepte
     aujourd'hui), une à 0 % : « 8,1 % » et « 0 % » présents ; vert sur `main`, **mutation** « le prédicat ignore
     les taux » (rend `!hors_inscription`) : rouge ;
  3. `inscrite_a_zero_garde_la_colonne` — `inscrire_du_au(2025-01-01, None)`, tout à 0 % : « 0 % » présent ; vert
     sur `main`, **mutation** « le prédicat ignore le statut » (rend `taux.any(> 0)`) : rouge ;
  4. `annee_non_reglee_garde_la_colonne` — inscription qui couvre la date ; on ne règle **pas l'année** de la facture
     (la retirer de la liste passée à `inscrire`, ou supprimer sa ligne d'année réglée ; plus simple que d'ouvrir un
     exercice 2028) : « 0 % » présent ; **mutation** « non
     assujetti tout court » : rouge ;
  5. `rappel_hors_inscription_sans_colonne` — le rappel de la facture du test 1, rendu par l'envoi (sur le modèle de
     `le_rappel_d_une_facture_cochee_porte_la_mention`) : aucun texte égal à « TVA » ni à « 0 % » ;
  6. `avoir_lit_le_statut_a_la_date_de_la_facture` — inscription dès le 2026-04-01 ; facture du 2026-03-10 tout à
     0 % ; avoir du 2026-04-10 : **sans** colonne (aucun texte égal à « TVA » ni à « 0 % ») ; le N° TVA de la
     société (`NUMERO_SOCIETE`) y est **présent et attendu**, lu à la date de l'avoir (C3) ; **rouge sur `main`** ;
     mutation « date de l'avoir » : rouge ;
  7. `avoir_apres_inscription_d_une_facture_inscrite_garde_la_colonne` — inscription du 2025-01-01 au 2026-03-31 ;
     facture du 2026-03-10 tout à 0 % ; avoir du 2026-04-10 : « 0 % » présent ; mutation « date de l'avoir » : rouge.
- **Inventaire des tests existants**, parti du **symptôme** — tout test qui rend un PDF **sans inscription** avec
  des lignes **toutes à 0 %** et lit son texte ou compare son empreinte — et non d'une liste : énumérer les
  appelants des routes `/pdf`, de `render_document` et de `empreinte::` (relevé de la validation, à refaire à la
  tâche 0 : six fichiers de `crates/kesh-api/tests` emploient `empreinte::` — `email_test_e2e.rs`,
  `invoice_frozen_pdf_e2e.rs`, `invoice_line_types_e2e.rs`, `invoice_pdf_e2e.rs`, `pdf_avant_apres_e2e.rs`,
  `pdf_pied_mentions_e2e.rs` — ; `grep -rln '/pdf' crates/kesh-api/tests | wc -l` en rend 31 à `11088b168`, la validation en comptait 28 sur un
  motif plus étroit). La lecture de la validation n'en trouve aucun qui
  casse (`pdf_avant_apres_e2e.rs` : pièces à 7,70 %, 2,60 % et 8,10 % ; `pdf_pied_mentions_e2e.rs:233` lit « 0 % »
  sous inscription) : constat de lecture, **le gate complet juge**. Chaque site touché se résout (inscription posée
  au montage, ou attente corrigée) et se liste au Dev Agent Record ; aucune référence d'empreinte ne se recapture.
- **Frontend (vitest)** :
  - `vat-rate-column.test.ts` : la table de `colonneTauxVisible` (quatre états d'inscription × taux nuls / positifs /
    illisibles) et de `tauxParDefautDeLigneNeuve` (hors inscription avec et sans option 0 ; inscrite ; liste vide) ;
  - `InvoiceForm.test.ts` (ou `.vat-codes.test.ts`) : statut `not_registered` → la première ligne et une ligne libre
    à 0 ; statut reçu **après** la liste → la ligne provisoire attend et prend 0 (rouge si l'effet ne garde pas le
    statut) ; `year_not_set` → 8.10 ; un taux choisi par l'utilisateur avant l'arrivée du statut n'est pas écrasé
    (rouge sans le retrait de la marque) ; une liste qui contient 8.10 sans commencer par lui → 8.10 (unification) ;
    `not_registered` et une liste sans option 0 → 8.10 (Q3) ; une ligne posée à 0 hors inscription, puis la date
    changée vers une date inscrite (statut `subject` reçu) → la ligne garde 0 (Q4 ; **mutation** « l'effet de repli
    sans la garde de la marque » : rouge) ;
  - `invoice-display-page.test.ts` : `not_registered`, lignes à 0 → pas de `invoice-line-vat-rate-0` ni d'en-tête
    « TVA % » ; une ligne à 8.10 → colonne présente ; `registered` à 0 → présente.
- **E2E (Playwright)** : la société des montages E2E n'a **pas d'inscription** par défaut. Inventorier les specs qui
  créent une ligne **par le formulaire sans choisir de taux** puis attendent un montant TTC à 8,1 %
  (`grep -rn "add-free-line\|invoice-line-vat-rate" frontend/tests/e2e`) : chacune choisit son taux explicitement
  ou pose une inscription ; liste au Dev Agent Record. Les specs qui créent leurs factures par l'API avec
  `vatRate: '8.10'` ne changent pas.

## Tâches

- [ ] **0. Prémisses** : relire au code les lignes citées ci-dessus (elles datent de `11088b168`) ; lancer le grep
      des sites `InvoicePdfData {` et des tests E2E/vitest concernés ; écrire l'inventaire au Dev Agent Record.
- [ ] **1. kesh-core** : `hors_inscription`, `colonne_tva_imprimee`, doc-comments, tests (critères 1 à 4).
- [ ] **2. kesh-qrbill** : champ `colonne_tva`, dessin conditionnel de l'en-tête et du taux ; mise à jour mécanique
      des littéraux (fixtures, tests, exemples : `true`) ; tests de `pdf.rs` (critère 1, pages de suite).
- [ ] **3. kesh-api** : `TvaDuDocument::hors_inscription`, `build_qrbill_inputs`, `get_credit_note_pdf` (date de la
      facture d'origine), `build_credit_note_pdf_data`, spécimen ; tests e2e 1 à 7 ; inventaire des tests existants
      (critères 1 à 8).
- [ ] **4. Frontend, formulaire** : `vat-rate-column.ts` et ses tests ; `DEFAULT_VAT`, effet de repli,
      `_vatPlaceholder`, retrait de la marque au choix de l'utilisateur ; tests de Q3 et de Q4 (critère 9). Le
      défaut de l'article neuf (`products/+page.svelte`) n'est pas touché (Q5 ouverte).
- [ ] **5. Frontend, fiche** (variante A, retenue — Q1) : colonne conditionnelle, `COLONNES_LIGNES` (critère 10).
- [ ] **6. Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) — règles visibles, écrites **une fois**,
      dans § *Le pied et les mentions de TVA du PDF* (`\label{sec:pied-mentions-pdf}`, `:716-726`), un renvoi
      ailleurs :
      - une société hors inscription à la date de la facture n'a **pas de colonne TVA** sur le PDF de la facture, du
        rappel et de l'avoir, tant qu'aucune ligne ne porte un taux supérieur à zéro ; une ligne à taux positif fait
        revenir la colonne ; une société inscrite la garde, 0 % compris, y compris quand l'année n'est pas réglée ;
      - pour un avoir, c'est la date de la facture créditée qui compte ;
      - quelles pièces prennent cette forme : **renvoi** à l'énumération existante de `:748` (« Un PDF figé garde son
        pied et ses mentions d'origine. Prennent la forme actuelle : une facture validée jamais téléchargée ni
        envoyée, un PDF refigé, un rappel et un avoir, produits à la demande »), en étendant cette phrase à la colonne
        (« son pied, ses mentions et sa colonne TVA ») plutôt qu'en écrivant une seconde liste ; aucune phrase ne dit
        qu'un rappel se « télécharge » (il se produit à chaque envoi, `:806`, `:1152`) ;
      - à l'écran : une ligne libre neuve prend 0 % hors inscription (8,1 % sinon, et 8,1 % aussi si le taux 0
        n'est pas proposé à la date de la facture — Q3) ; un taux que vous choisissez n'est jamais remplacé ; changer
        la date après coup ne modifie pas le taux des lignes déjà saisies (Q4) ; la fiche n'a pas de colonne *TVA %*
        dans le même cas que le PDF (Q1) ; rien de neuf sur l'article (Q5 ouverte) ;
      - corriger `:268` (« rien ne change pour elle, sauf le pied ») par un renvoi à la règle ; à `:726` (« Au pied
        et dans la colonne *TVA* des lignes ») et à `:297`, un renvoi à la règle, sans la réécrire ;
      - aucun PDF commité (régénérés à la release) ; DE, IT, EN : manuels non traduits, rien à faire (contrôler par
        `grep` qu'aucune phrase équivalente n'y vit).
- [ ] **7. Recette visuelle** (base de démonstration, thème clair ; captures dans `kesh-gate-logs/fix-2218/`, jointes
      au Dev Agent Record et au prompt de la revue de code) : PDF d'une facture hors inscription tout à 0 % ; la même
      avec une ligne à 8,1 % ; PDF d'une société inscrite à 0 % ; PDF d'un avoir d'une facture antérieure à
      l'inscription ; PDF d'un rappel hors inscription (rendu à l'envoi) ; un PDF de deux pages hors inscription (page de suite) ;
      formulaire d'une facture neuve hors inscription (ligne à 0 %) et d'une société inscrite (8,1 %) ; fiche hors
      inscription sans colonne, et avec une ligne à 8,1 %.
- [ ] **8. Gates** (§ *Test Locally First* du `CLAUDE.md`) : base remise à zéro ; gate complet backend
      (`scripts/test-fast.sh`, puis `scripts/gate-ci.sh` au push), frontend (`check`, `lint-i18n-ownership`,
      `test:unit`, `build`), **E2E complet** au dernier commit de code, jugé fichier par fichier contre
      `docs/testing.md` § *Les échecs attendus* ; sous `scripts/mem-guard.sh` et le verrou de gate. Boucle de revue
      selon la *Review Iteration Rule* ; le prompt de chaque passe **nomme le manuel**, PDF compris.

## Modules de production (règle de splitting)

Quatre modules dont le code de production change : **`kesh-core`** (prédicat), **`kesh-qrbill`** (champ et dessin),
**`kesh-api`** (service du PDF, avoir, spécimen), **frontend, domaine des factures** (`src/lib/features/invoices/`
pour le miroir ; `src/lib/components/invoices/InvoiceForm.svelte` et la route de la fiche, qui ne relèvent d'aucun
autre domaine, comptés avec lui). Quatre ≤ cinq : **pas de découpage**. `kesh-db` n'est que lu. La variante A de la
fiche (Q1, retenue) reste dans le domaine des factures : le compte reste quatre. La page des articles
(`src/routes/(app)/products/+page.svelte`, domaine `products`) n'est pas touchée : Q5 reste ouverte, et son option
n'est pas retenue pour l'instant.

## Cas rares écrits, non codés

Aucun ne fausse les comptes ni les données ; chacun s'écrit en une phrase au manuel ou reste ici comme angle mort.

- **Date changée après coup** (Q4, réponse du Project Lead du 2026-12-24) : une ligne neuve a pris son taux par
  défaut à la date d'alors ; changer ensuite la date de part et d'autre d'une inscription ne change pas le taux des
  lignes déjà là (manuel, une phrase ; test de garde au frontend).
- **Taux 0 absent de la liste de la date** (désactivé par l'administrateur ; Q3, réponse du Project Lead du
  2026-12-24) : la ligne neuve garde 8,1 % (manuel, une phrase).
- **Avoir partiel** d'une facture hors inscription qui portait une ligne à taux positif : si l'avoir ne crédite que
  des lignes à 0 %, il n'a pas de colonne alors que la facture en avait une (C5).
- **Inscription saisie ou corrigée après coup** : un rappel envoyé ou un avoir téléchargé ensuite suit le nouveau
  statut ; une facture figée et présente ne change pas.
- **Statut en échec** à l'écran : la colonne s'affiche et le défaut reste 8,1 % (comportement actuel). Il en va de
  même pendant la relecture d'une nouvelle date après un échec (`statusState` reste `'error'`) : la ligne neuve prend
  8,1 % sans attendre.
- **Ligne de montant nul à taux positif** (par exemple 8,1 % à 0.00) : le prédicat lit les taux des lignes, le pied
  écarte les lignes de montant nul (`kesh-core/src/accounting/pied.rs:438`) ; la colonne reste, sous un total
  intitulé « Total ». Sens inoffensif (colonne en trop, jamais de TVA sans colonne) ; l'implication inverse est
  testée en `kesh-core`.

## Questions au Project Lead

- **Q1 — La fiche d'une facture.** Variante **A** : la fiche cache la colonne « TVA % » dans le même cas que le PDF
  (un miroir de dix lignes, testé, aucun texte neuf). Variante **B** : la fiche ne change pas (elle est un écran de
  travail, et le formulaire montre de toute façon le taux de chaque ligne). **Recommandation : A**, la plus simple
  qui tienne l'« à aligner » du contributeur ; B si l'on veut le plus petit diff.
  **Réponse du Project Lead, 2026-12-24 : oui, variante A** — la fiche d'une facture cache la colonne « TVA % » dans
  le même cas que le PDF (critère 10, tâche 5).
- **Q2 — Pièces produites après la mise à jour pour une facture ancienne** (dans le cas de la règle : hors
  inscription, sans taux positif). Un **avoir** se rend à chaque
  téléchargement : téléchargé de nouveau après la mise à jour, il perd sa colonne. Un **rappel** n'est produit qu'à l'envoi : un rappel déjà envoyé n'est ni conservé ni resservi, il ne
  change donc pas ; seul un rappel **neuf** prend la forme nouvelle. Aucun document déjà envoyé ne change. La
  **facture validée jamais téléchargée ni envoyée** se fige au premier rendu, sans colonne ; un **PDF refigé**
  (fichier figé disparu) se rend lui aussi sans colonne. Seul écart visible : une facture figée avant la mise à jour
  garde sa colonne, et son rappel neuf ou son avoir n'en ont pas. **Recommandation : l'accepter** et le dire aux
  Notes de version (c'est déjà le cas du pied, des mentions, des coordonnées et du N° IDE, `facturation.tex:546`,
  `:748`).
  **Réponse du Project Lead, 2026-12-24 : écart accepté** ; il se dit aux Notes de version (décision 5).
- **Q3 — Taux 0 absent de la liste.** **Recommandation : garder la règle actuelle (8,1 %)**, écrite comme cas rare,
  plutôt que d'imposer une valeur hors liste que la validation refuserait.
  **Réponse du Project Lead, 2026-12-24 : taux 0 désactivé, la ligne neuve garde 8,1 %** (critère 9, cas rares,
  manuel).
- **Q4 — Date changée après le défaut.** **Recommandation : ne pas repointer** les lignes existantes ; une phrase au
  manuel.
  **Réponse du Project Lead, 2026-12-24 : une date changée après coup ne modifie pas les lignes déjà saisies**
  (critère 9, cas rares, manuel, test de garde).
- **Q5 — L'article neuf hors inscription.** Hors inscription, l'article neuf (`products/+page.svelte:138`, `:392`),
  le bail (Epic 80, non publié ; la story 80-1c y remplace le taux par un code TVA facultatif) et le spécimen de
  l'e-mail d'essai restent à 8,1 % par défaut : les factures qui en naissent porteront un taux positif et garderont
  leur colonne. Faut-il que le défaut d'un **article neuf** passe aussi à 0 hors inscription dans cette story ? Un
  article n'a pas de date : le prédicat d'écran disponible est celui que la page emploie déjà pour son champ de code,
  `registrationOf(vatSettingsLoad)` (« aucune inscription, de quelque période que ce soit »), appliqué par
  `tauxParDefautDeLigneNeuve`. **Recommandation : l'inclure** — quelques lignes, aucune règle neuve, et c'est la
  source la plus fréquente d'une ligne à taux positif chez une société jamais inscrite ; coût : un cinquième module,
  à la borne du splitting. **Variante la plus simple** : ne pas coder, écrire la limite au manuel (« un article neuf
  reste proposé à 8,1 % ; choisissez 0 % ») et aux Notes de version. Le bail n'est pas touché ici, dans aucune des
  deux variantes (autre story) ; le spécimen non plus (aucune pièce réelle).
  **Question ouverte au 2026-12-24** (sans réponse du Project Lead). La fiche tient sans elle : l'option « article
  neuf à 0 % hors inscription » **n'est pas retenue pour l'instant**, sans tâche ni test ; le périmètre reste à
  quatre modules. Une réponse favorable ouvrirait une tâche de plus (cinquième module, à la borne du splitting) ; la
  variante la plus simple ajouterait une phrase au manuel et aux Notes de version.

## Questions pour le contributeur (domaine de la TVA)

- **C1 — Ce qui reste du mot « TVA » hors inscription.** Le **N° TVA du client** (« N° TVA client: … ») s'imprime
  s'il est figé sur la facture, et la **mention d'autoliquidation** si la case est cochée (85-6b1 : « quel que soit
  l'assujettissement »). La règle ne les vise pas ; les tests de l'AC 1 prennent un client sans numéro et sans case.
  **Proposition : les garder** (identification du client, geste explicite de l'utilisateur).
- **C2 — L'arrondi.** Avec un arrondi aux 5 centimes non nul, le pied d'une société hors inscription imprime *Net*,
  *Brut*, *Arrondi* puis *Total* (aucun mot « TVA »). **Proposition : garder**, hors du périmètre.
- **C3 — L'avoir, deux dates.** La colonne se lit à la date de la facture créditée (cette règle), les mentions à la
  date de l'avoir (85-6, C-6-13). **Proposition : garder l'asymétrie** dans cette story ; l'aligner serait un autre
  changement de règle. Conséquences visibles : l'avoir daté pendant l'inscription d'une facture d'avant portera le
  N° TVA de la société sans colonne ni taux ; l'avoir daté après la fin de l'inscription d'une facture inscrite
  portera la colonne et « 0 % » sans N° TVA de la société.
- **C4 — La fiche** : le Project Lead a retenu la variante A (Q1, 2026-12-24) ; vous convient-elle comme
  « alignement » ?
- **C5 — Avoir partiel** (cas rare ci-dessus) : acceptable comme angle mort ?

## Notes de version

- **Factures d'une société non inscrite à la TVA** : le PDF d'une facture, d'un rappel ou d'un avoir n'imprime plus la
  colonne « TVA » ni « 0 % » quand la société n'est pas inscrite à la TVA à la date de la facture et qu'aucune ligne
  ne porte de taux positif ; le total s'intitule « Total ». Une société inscrite garde la colonne, 0 % compris. Une
  facture dont le PDF est déjà émis le garde tel quel ; un rappel, produit à chaque envoi, et un avoir, produit à
  chaque téléchargement, suivent la nouvelle présentation, comme une facture validée qui n'a encore été ni
  téléchargée ni envoyée. Il peut donc arriver qu'une facture déjà émise garde sa colonne « TVA » alors que son
  nouveau rappel ou son avoir n'en ont pas : c'est voulu. À l'écran, une ligne neuve d'une société non inscrite prend
  0 % par défaut (8,1 % si le taux 0 n'est pas proposé à cette date) ; changer la date ensuite ne modifie pas les
  lignes déjà saisies ; la fiche de la facture n'affiche plus la colonne du taux dans le même cas que le PDF.
  (#2218)

## Dev Notes

- **Ne pas** recalculer dans `kesh-qrbill` : il reçoit un booléen, comme il reçoit déjà le pied et les mentions.
- **Ne pas** employer `service_documents_codes` ni `matches!(statut, NonAssujetti { .. })` : seul le motif
  `HorsInscription` compte (critère 4).
- **Ne pas** toucher aux PDF figés ni à `issued_invoice_pdf.rs` ; **ne pas** toucher à l'export ni aux réponses JSON.
- Les taux se comparent en valeur (`Decimal` côté Rust, `big.js` côté écran), jamais en chaîne (`8.1` = `8.10`).
- Les lignes de commentaire et de titre portent un taux nul : elles ne comptent pas comme taux positif ; le prédicat
  peut lire toutes les lignes.
- Grep du symptôme après chaque remédiation : `invoice-pdf-vat`, `format_vat_rate`, `DEFAULT_VAT`, `8.10`,
  `colonne_tva`, `hors_inscription`, dans le code, les tests, les quatre catalogues et le manuel.

### Références

- Issue : #2218 (décision du Project Lead et règle relue avec le contributeur, 2026-12-24).
- `crates/kesh-qrbill/src/pdf.rs` (`dessiner_pages` `:611`, en-têtes `:976`, ligne `:1042`, pied `:3290`, total
  `:3343`) ; `crates/kesh-qrbill/src/types.rs:123`.
- `crates/kesh-api/src/routes/invoice_pdf_service.rs` (`TvaDuDocument` `:117`, `render_document` `:351`,
  `build_qrbill_inputs` `:480`) ; `crates/kesh-api/src/routes/credit_notes.rs` (`:279`, `:335`) ;
  `crates/kesh-api/src/routes/email_test/specimen.rs:139` ; `crates/kesh-api/src/routes/invoice_email.rs` (rappel,
  `:604-612`, `:1433-1441`) ; `crates/kesh-api/src/routes/issued_invoice_pdf.rs` (`get_or_freeze` `:95`, `refreeze`
  `:238`).
- `crates/kesh-core/src/accounting/vat_settings.rs:530-600` ; `crates/kesh-core/src/accounting/mentions_tva.rs:145`.
- `crates/kesh-db/src/repositories/vat_settings.rs:94-113`.
- `frontend/src/lib/components/invoices/InvoiceForm.svelte` (`:109`, `:125-136`, `:163-165`, `:570-572`,
  `:777-789`) ; `frontend/src/lib/features/vat-codes/vat-code-visibility.ts:74-81` ;
  `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (`:202-236`, `:1833`, `:1867`, `:1891`) ;
  `frontend/src/routes/(app)/products/+page.svelte` (`:138`, `:392`, Q5) ;
  `frontend/src/lib/features/accounts/vat-default.ts:50-59`.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex` (`:268`, `:297`, `:716-726`, `:748`, `:806`, `:1152`).
- Tests de référence : `crates/kesh-api/tests/pdf_pied_mentions_e2e.rs` (montage, `inscrire_du_au`, `avoir_de`,
  rappel).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-24 — Fiche rédigée (bmad-create-story, sans interaction), à `11088b168`. Questions Q1 à Q4 au Project
  Lead, C1 à C5 au contributeur. Validation à venir.
- 2026-12-24 — **Validation, passe 1 (Fable 5.2)**, contexte frais, rapport `kesh-gate-logs/fix-2218/validation-p1.md` :
  **0 CRITICAL, 0 HIGH, 4 MEDIUM, 10 LOW** (14 findings). Chaque prémisse relue au code du worktree avant correction ;
  **14 corrigés, 0 écarté**, en un lot (fiche seule) :
  - **M1** (un rappel ne se télécharge pas) : prémisse confirmée — `PdfDocument::Reminder` n'est rendu qu'à
    `invoice_email.rs:610` et `:1439` ; « rappel produit à chaque envoi, avoir à chaque téléchargement » à la règle,
    à l'état des lieux, à la décision 5, au critère 5, au manuel (tâche 6), aux Notes de version ; Q2 réécrite ;
  - **M2** (refigeage, facture jamais téléchargée) : confirmée — `refreeze` (`issued_invoice_pdf.rs:238-262`) et
    `render_and_pose` appellent `render_document` ; état des lieux, règle 3, décision 5, critère 7 (« figé et
    présent ») ; le manuel renvoie à l'énumération de `facturation.tex:748`, étendue à la colonne, sans seconde liste ;
  - **M3** (assertions) : confirmée — `NUMERO_SOCIETE = "N° TVA: CHE-109.322.551 TVA"` (`pdf_pied_mentions_e2e.rs:206`) ;
    assertions par texte entier d'un élément (`== "TVA"`, `== "0 %"`), jamais par sous-chaîne, au critère 1 et aux
    tests ; le test 6 attend le N° TVA de la société ;
  - **M4** (inventaire) : confirmée — le grep de la fiche ne rend que `journal_lines_vat_e2e.rs`, `vat_codes_e2e.rs`,
    `pdf_pied_mentions_e2e.rs` ; inventaire reparti du symptôme (appelants de `/pdf`, `render_document`,
    `empreinte::`) ; recompté à `11088b168` : 6 fichiers emploient `empreinte::`, 31 contiennent `/pdf`
    (`grep -rln '/pdf' crates/kesh-api/tests`) ;
  - **L1** : 25 hunks recomptés dans l'Epic 70, aucun sur `:109`, `:125-136`, `:163-165`, `:777-790` ; **L2** : règle
    double écrite, unification sur 8,10 déclarée et testée ; **L3** : retrait de la marque au choix de l'utilisateur
    codé (un taux écrasé fausserait la TVA), relecture après échec aux cas rares ; **L4** : mutations des tests 2 et 3
    nommées ; **L5** : date de la facture d'origine en `Option`, repli explicite ; **L6** : cas rare et test de
    l'implication en `kesh-core` ; **L7** : section *Autres défauts de taux* et **Q5** neuve (article neuf ; bail non
    touché) ; **L8** : renvois de `:726` et `:297` ; **L9** : conséquences de l'asymétrie à C3 ; **L10** : test 4 sans
    année réglée.
  - Questions au Project Lead : Q1 à Q4 toujours sans réponse, non tranchées ; Q2 corrigée ; **Q5** ajoutée (soit
    cinq questions). Modules : quatre, cinq si Q5 retient l'article (≤ cinq, pas de découpage). Une passe de plus
    est due (des MEDIUM ont été corrigés).
- 2026-12-24 — **Réponses du Project Lead** (Q1 à Q4), reportées à chaque question puis propagées (fiche seule,
  aucun code) : **Q1** variante A (règle 4, décision technique, critère 10, tâche 5, manuel, modules ; C4 reste posée
  au contributeur) ; **Q2** écart accepté (décision 5, Notes de version) ; **Q3** taux 0 désactivé → 8,1 % (règle 4,
  décision technique, critère 9, test vitest, cas rares, manuel, Notes de version) ; **Q4** pas de repointage
  (règle 4, décision technique, critère 9, test vitest de garde par mutation, cas rares, manuel, Notes de version).
  **Q5 reste ouverte** : option non retenue pour l'instant, sans tâche ni test ; retirées les mentions « si Q5 retient
  l'article » du critère 9, des tests, des tâches 4 et 6. Décomptes recomptés : **4 modules** de production (≤ 5, pas
  de découpage), **1 issue** (#2218), **0 clé i18n neuve**, tests e2e kesh-api 1 à 7 inchangés, **2 cas vitest**
  ajoutés à `InvoiceForm.test.ts`. Le point 5 de la règle (arrêter ou avertir à la validation) reste en attente, hors
  de cette story. C1 à C5 au contributeur sans réponse. Ces réponses ne changent aucune règle métier déjà validée,
  mais touchent critères, tâches et tests : la passe 2 de validation, déjà due, les couvre.
