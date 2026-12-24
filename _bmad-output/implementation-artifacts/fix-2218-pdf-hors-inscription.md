# Correctif : aucune mention de TVA sur la facture d'une société hors inscription (#2218)

Status: review

*Fiche rédigée le 2026-12-24, branche `story/fix-2218-pdf-hors-inscription`, partie de `origin/main` à `11088b168`
(release 0.29.0 et son bilan). Story de correction, une issue : **#2218** (P2, `bug`), milestone **v0.30.0**.
**Sans migration**, sans changement de l'API ni de l'export. Règle décidée par le Project Lead le 2026-12-24 et relue
avec le contributeur de la TVA, qui relira la fiche (domaine de la TVA, Epics 81 à 88).*

## Story

En tant que **société qui n'est pas inscrite à la TVA**,
je veux que **mes factures, rappels et avoirs ne parlent pas de TVA** — ni colonne « TVA », ni « 0 % » —, et que le
formulaire propose 0 % sur une ligne neuve et sur un article neuf,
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
   défaut (aujourd'hui 8,1 %) ; si le taux 0 n'est pas proposé à cette date (désactivé), elle garde le défaut
   actuel — 8,10 s'il est dans la liste de la date, sinon le premier taux de la liste (7,7 % avant 2024) — (Q3) ;
   une date changée après coup ne modifie pas les lignes déjà saisies (Q4). La fiche d'une facture cache la colonne
   « TVA % » dans le même cas que le PDF (Q1, réponse du Project Lead du 2026-12-24). **Un article neuf** prend lui
   aussi 0 % par défaut quand la société n'a **aucune inscription, de quelque période que ce soit** (un article n'a
   pas de date : prédicat non daté que la page des articles emploie déjà), avec le même repli si le taux 0 n'est pas
   proposé (Q5, réponse du Project Lead du 2026-12-24).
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
  - **Ordre des déclarations** : `lines = $state(initLines())` s'exécute à `:302`, alors que `vat` n'est déclaré
    qu'à `:712` et `statusNow` à `:777`. Un `DEFAULT_VAT` qui lirait `statusNow` lèverait, lu par `initLines` à
    `:302`, une `ReferenceError` (zone morte temporelle). Voir § *Dev Notes*.
- **Page des articles** (`src/routes/(app)/products/+page.svelte`, domaine `products`) : un article neuf prend
  `vatOptions[0]?.value ?? '8.10'` à l'ouverture de la création (`openCreate`, `:392`), ou, si la liste des taux
  n'est pas encore reçue (`tauxProvisoire`, `:393`), le premier taux reçu par l'effet `:514-519` ; le `$state('8.10')`
  initial (`:138`) est toujours écrasé par `openCreate`. La page lit déjà l'inscription, **non datée**
  (`registrationOf(vatSettingsLoad)`, `src/lib/features/accounts/vat-default.ts:50-59` : une inscription de
  n'importe quelle période suffit ; `loadVatSettings` lancé à `onMount`, `:255-257`) pour son champ de code (`:152`,
  `:159`). La liste des taux de la page est celle des taux actifs non échus (`getVatRates`), sans date. Le sélecteur
  (`:1023-1026`) est désactivé tant que la liste est vide ; aucune marque ne retient un choix de l'utilisateur
  (`tauxProvisoire` ne vaut `true` que liste vide, sélecteur désactivé).
- **Fiche** (`src/routes/(app)/invoices/[id]/+page.svelte`) : charge le statut à `invoice.date` (`:202-218`,
  `vat.registration`), affiche toujours la colonne « TVA % » (`:1833`, cellule `invoice-line-vat-rate-{index}`
  `:1867`), compte ses colonnes par `COLONNES_LIGNES = 6 + (showVatColumn ? 1 : 0)` (`:237`) et pose le pied commun
  `DocumentFooter` (`:1891-1895`), qui imprime déjà « Total » seul sans taux positif ni arrondi.

### Autres défauts de taux, hors de la règle

Hors inscription, d'autres défauts restent à 8,1 % : une ligne qui en naît porte un taux positif, et la règle garde
alors la colonne du document. (L'article neuf n'en est plus : il entre dans la règle, Q5, point 4.)

- **Le bail** (Epic 80, non publié : `LeaseForm.svelte`, `initialCreateVat`) : la story 80-1c y remplace le taux par
  un code TVA facultatif. **Pas touché ici** (autre story).
- **Le spécimen de l'e-mail d'essai** (`specimen.rs:33`, colonne forcée par ses lignes à 8,1 %) : sans effet sur une
  pièce réelle.

### Recoupements avec d'autres branches

- **Epic 70** (`origin/epic/70-factures-recurrentes`) modifie `InvoiceForm.svelte` en **25 hunks**, recomptés par
  `git diff 11088b168...origin/epic/70-factures-recurrentes -- <fichier> | grep -c '^@@'` (de la ligne 15 à la
  ligne 1862 de `main`) : `addFreeLine` y prend `if (saisieGelee) return;` (`:564` de `main`). Le
  changement de cette story à `addFreeLine` (`:572`, `_vatPlaceholder`) est **à deux lignes** de ce hunk : conflit de
  texte possible, trivial ; le second arrivé résout en gardant les deux. Aucun hunk ne touche `DEFAULT_VAT`
  (`:109`), l'effet `:125-136`, `initLines` (`:163-165`) ni `statusNow` (`:777-790`) ; mais si le développeur
  remonte `trackInflight`, `vat` et `statusNow` (§ *Dev Notes*), il déplace des lignes voisines des hunks `-760,7`
  et `-769,7`, et le retrait de la marque au sélecteur (`:1631`) est voisin du hunk `-1611,7` : conflits de texte
  possibles, triviaux. L'Epic 70 change aussi `InvoiceForm.test.ts` (905 lignes ajoutées, 84 retirées, `git diff --numstat`), sous la même simulation
  `not_registered` (`:64`) : à l'intégration, relire ses cas neufs qui attendent un taux par défaut (interaction
  sans conflit de texte ; aucune attente `toBe('8.10')` sur une ligne neuve relevée par la validation, passe 2).
- **Epic 70, page des articles** : la branche modifie `products/+page.svelte` en 25 hunks (recomptés comme
  ci-dessus). Le hunk `-384,12` couvre `openCreate` (`:392`) : conflit de texte probable, trivial. Elle ajoute un
  **type d'article** dont le changement propose un taux (`onTypeChange`, un loyer : `formVatRate = rate` sauf si
  `vatTouched`) et une marque `vatTouched` posée par l'`onchange` du sélecteur. Interaction sans conflit de texte :
  le taux proposé par le type, geste explicite postérieur à l'ouverture, l'emporte sur le défaut neuf ; à
  l'intégration, l'effet du taux provisoire (`:665` de la branche) passe lui aussi par `tauxParDefautDeLigneNeuve`.
  Le manuel : son hunk `-153,8` de `carnet-d-adresses.tex` réécrit l'item *Taux TVA* (`:157`), où va la phrase de
  la tâche 6 : conflit de texte, le second arrivé garde les deux. `products-page.test.ts` y change (594 lignes ajoutées, 47 retirées) : à
  relire sous la simulation `registrations: []` (`:136`), qui devient « hors inscription » pour le défaut.
- **Epic 80** (`origin/epic/80-baux-loyers`) ne touche ni `InvoiceForm.svelte`, ni `kesh-qrbill`, ni
  `invoice_pdf_service.rs`, ni `credit_notes.rs`. **Une facture née d'un bail** est une facture ordinaire : son PDF
  passe par `render_document`, la règle s'y applique **sans code propre** (critère 6).
- **Epics 86 et 87 du contributeur** : ajouts annoncés vers les lignes 1340 et 1361 de `InvoiceForm.svelte`
  (`fieldset` de la saisie, champs de tête). Cette story n'y touche pas ; elle reste sur `:109`, `:125-136`, `:165`,
  `:572`, `:703-712` et `:777-779` (si `trackInflight`, `vat` et `statusNow` remontent) et `:1631` (sélecteur).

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
    à écrire au Dev Agent Record et testé). `pending` et `unknown` se traitent comme une société inscrite (défaut
    actuel). La même fonction sert l'**article neuf** (Q5) : son JSDoc dit qu'elle donne le défaut d'une ligne
    libre neuve et d'un article neuf, l'inscription étant datée pour l'une, non datée pour l'autre.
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
  `statutEnAttente` faux et défaut actuel sans marque) s'écrit aux cas rares. **Une date changée après coup ne
  repointe aucune ligne déjà saisie** (Q4) : l'effet de repli ne touche que les lignes encore marquées provisoires,
  et aucun code neuf ne relit les taux au changement de date.
- **Page des articles** (Q5, réponse du Project Lead du 2026-12-24 ; changement minimal) : aux deux sites du
  défaut — `openCreate` (`:392`) et l'effet du taux provisoire (`:516`) —, `vatOptions[0]…` devient
  `tauxParDefautDeLigneNeuve(vatOptions.map((o) => o.value), registrationOf(vatSettingsLoad))`. Le prédicat est
  celui que la page emploie déjà pour son champ de code, **non daté** (aucune inscription, de quelque période que ce
  soit → `not_registered`) ; aucune lecture de plus. **Variante la plus simple, sans attente** : la page n'attend
  pas les réglages TVA (lus à `onMount`, bien avant l'ouverture du panneau) ; s'ils sont encore en vol (`pending`)
  ou en échec (`unknown`), le défaut est celui d'une société inscrite — aucune marque neuve, aucun choix de
  l'utilisateur ne peut être écrasé (le sélecteur reste désactivé tant que la liste manque, et l'effet ne joue
  qu'une fois). Comme au formulaire, l'unification vaut aussi pour une société inscrite : une liste qui contient
  8,10 sans commencer par lui donne 8,10, non plus la première valeur (changement voulu, testé, au Dev Agent
  Record). Le `$state('8.10')` initial (`:138`) ne change pas (toujours écrasé par `openCreate`). Un article modifié
  garde son taux (`openEdit`, `:406`, taux relu à `:425`) : rien ne change.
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
8. **Export et API inchangés** : aucun champ, route ni colonne d'export ne change ; `git diff` vide sur
   `crates/kesh-api/src/exports/`, `docs/api-external.md` et les types de réponse du frontend
   (`frontend/src/lib/features/invoices/invoices.types.ts`). (Le dépôt ne suit aucun fichier OpenAPI :
   `git ls-files | grep -ic openapi` rend 0.)
9. **Formulaire** : hors inscription à la date de la facture, la première ligne d'une facture neuve et toute ligne
   libre ajoutée prennent 0 % ; hors inscription sans taux 0 dans la liste de la date (désactivé), le défaut actuel
   — 8,10 s'il est dans la liste, sinon le premier taux (Q3) ; une société inscrite (ou d'année non réglée) garde ce
   même défaut ; statut en échec (`unknown`) ou pas encore reçu après un échec : ce même défaut, sans marque ni
   attente (comportement actuel) ; une ligne d'article garde le taux de l'article ; un taux choisi par
   l'utilisateur pendant l'attente de la liste ou du statut n'est jamais écrasé ; une date changée après la saisie
   d'une ligne, de part et d'autre d'une inscription, ne change pas le taux de cette ligne (Q4). L'article neuf :
   critère 13.
10. **Fiche** (variante A, retenue — Q1) : hors inscription à la date de la facture et sans taux positif, ni en-tête « TVA % » ni
    cellule de taux ; dès qu'une ligne a un taux positif, ou pour une société inscrite, la colonne revient ; le pied et
    les commentaires couvrent toujours toute la largeur.
11. **Manuel** : la règle s'écrit **une fois** au manuel de l'utilisateur (tâche 6), renvoie à l'énumération
    existante des PDF figés et régénérés (`facturation.tex:748`) sans la répéter, et la phrase devenue fausse de
    `facturation.tex:268` est corrigée ; le défaut de l'article neuf s'écrit une fois, à l'item *Taux TVA* de
    `carnet-d-adresses.tex:157`.
    *Non coché (revue de code, passe 1, M1)* : les trois phrases des passages de TVA du contributeur
    (`facturation.tex` vers `:273` « rien ne change pour elle, sauf le pied », `:757` R1908, `:759` R1910) restent
    en l'état ; l'orchestrateur a écrit au contributeur pour savoir qui les corrige. Ce critère attend sa réponse.
12. **Aucune migration**, aucune clé i18n neuve.
13. **Article neuf** (Q5) : société sans aucune inscription, de quelque période que ce soit, et liste des taux qui
    contient 0 : le panneau de création d'un article propose 0 %, que la liste soit reçue avant ou après l'ouverture
    du panneau ; sans taux 0 dans la liste, le défaut actuel (8,10 s'il y est, sinon le premier) ; société qui a au
    moins une inscription (même passée ou future) : ce même défaut ; réglages TVA en vol ou en échec : ce même
    défaut, sans attente ; un article modifié garde son taux ; le taux choisi par l'utilisateur part tel quel.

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
  entier** — `!t.split('|').any(|x| x == "TVA")` et `!…any(|x| x == "0 %")` (patron de `:500`) —, et, si
  `empreinte::textes` rend l'abscisse, par l'absence de tout texte à l'abscisse `COL_VAT`. **Jamais de
  `contains("TVA")`** : le N° TVA de la société (`NUMERO_SOCIETE = "N° TVA: CHE-109.322.551 TVA"`, `:200`) et celui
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
  5. `rappel_hors_inscription_sans_colonne` — le rappel de la facture du test 1, rendu comme son modèle
     `le_rappel_d_une_facture_cochee_porte_la_mention` (`:453-504`) : par un appel direct à `render_document(…,
     PdfDocument::Reminder …)`, la fonction même que l'envoi appelle (`invoice_email.rs:604-612`), sans SMTP ni
     route d'envoi : aucun texte égal à « TVA » ni à « 0 % » ;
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
  casse (`pdf_avant_apres_e2e.rs` : pièces à 7,70 %, 2,60 % et 8,10 % ; `pdf_pied_mentions_e2e.rs:236` lit « 0 % »
  sous inscription) : constat de lecture, **le gate complet juge**. Chaque site touché se résout (inscription posée
  au montage, ou attente corrigée) et se liste au Dev Agent Record ; aucune référence d'empreinte ne se recapture.
- **Frontend (vitest)** :
  - `vat-rate-column.test.ts` : la table de `colonneTauxVisible` (quatre états d'inscription × taux nuls / positifs /
    illisibles) et de `tauxParDefautDeLigneNeuve` (hors inscription avec et sans option 0 ; inscrite ; `pending` ;
    `unknown` ; liste vide ; liste d'avant 2024 sans 8,10 → première valeur) ;
  - `InvoiceForm.test.ts` (ou `.vat-codes.test.ts`) : statut `not_registered` → la première ligne et une ligne libre
    à 0 ; statut reçu **après** la liste → la ligne provisoire attend et prend 0 (rouge si l'effet ne garde pas le
    statut) ; `year_not_set` → 8.10 ; un taux choisi par l'utilisateur avant l'arrivée du statut n'est pas écrasé
    (rouge sans le retrait de la marque) ; une liste qui contient 8.10 sans commencer par lui → 8.10 (unification) ;
    `not_registered` et une liste sans option 0 → 8.10 (Q3) ; une ligne posée à 0 hors inscription, puis la date
    changée vers une date inscrite (statut `subject` reçu) → la ligne garde 0 (Q4 ; **mutation** « l'effet de repli
    sans la garde de la marque » : rouge) ; statut en échec (`getVatStatus` rejeté) → la ligne neuve à 8.10, sans
    marque ni attente (critère 9 ; **mutation** « `statutEnAttente` ignore l'échec » : la ligne reste provisoire,
    rouge) ;
  - **tests existants qui changent de valeur attendue** : `InvoiceForm.test.ts:64` et
    `invoice-display-page.test.ts:156` simulent par défaut une société `not_registered` ; les tests de la #882 dont la
    liste contient `0.00` (`InvoiceForm.test.ts:865-883`, `:1000-1016`, et ceux qui emploient `LISTE_2026` /
    `LISTE_2023`, `:1029-1030`) attendraient désormais 0. Leur intention est le repli de la #882 : ils se résolvent
    en posant un statut **inscrit** dans leur simulation (`getVatStatus` → `subject: true`), **jamais** en
    réécrivant l'attente ; la liste exacte (y compris dans `invoice-display-page.test.ts`) au Dev Agent Record ;
  - `products-page.test.ts` (Q5) : réglages `registrations: []` (simulation par défaut, `:136`) et liste
    `8.10, 2.60, 0.00` → le panneau de création propose `0.00` (**rouge sur `main`**, qui prend la première
    valeur) ; même liste reçue **après** l'ouverture (`tauxProvisoire`) → `0.00` ; liste sans `0.00` → `8.10`
    (Q3) ; une inscription (passée) dans les réglages → `8.10` ; liste `2.60, 8.10, 0.00`, société inscrite →
    `8.10` (unification) ; réglages en échec → défaut d'une société inscrite ; un article modifié garde son taux ;
    défaut `0.00`, l'utilisateur choisit `8.10` puis enregistre → `createProductMock` reçoit `vatRate: '8.10'`
    (critère 13, « le taux choisi part tel quel »).
    La simulation par défaut (`:131`, liste `8.10` seule) ne contient pas 0 : les tests existants gardent `8.10` ;
    ceux qui posent une liste avec `0.00` et ouvrent la création se relisent à la tâche 0 (même résolution :
    inscription posée, non attente réécrite) ;
  - `invoice-display-page.test.ts` : `not_registered`, lignes à 0 → pas de `invoice-line-vat-rate-0` ni d'en-tête
    « TVA % » ; une ligne à 8.10 → colonne présente ; `registered` à 0 → présente.
- **E2E (Playwright)** : la société des montages E2E n'a **pas d'inscription** par défaut. Inventorier, parti du
  symptôme, les specs qui créent une ligne **par le formulaire sans choisir de taux** — y compris la **première**
  ligne d'une facture neuve — puis attendent un montant TTC à 8,1 % : partir de `grep -rln "invoices/new"
  frontend/tests/e2e --include='*.spec.ts'` (19 specs à `11088b168` ; le grep `add-free-line\|invoice-line-vat-rate`
  n'en rend que 5, plus un journal `baseline-post-9-5-1b.log`, et ne voit pas une spec qui remplit la première
  ligne sans toucher au taux) ; de même pour les articles créés par le panneau sans choisir de taux
  (`grep -rln "products" frontend/tests/e2e --include='*.spec.ts'`, 14 specs, puis lecture). Chacune choisit son
  taux explicitement ou pose une inscription ; liste au Dev Agent Record ; **l'E2E complet juge**. Les specs qui
  créent leurs factures ou articles par l'API avec `vatRate: '8.10'` ne changent pas.

## Tâches

- [x] **0. Prémisses** : relire au code les lignes citées ci-dessus (elles datent de `11088b168`) ; lancer le grep
      des sites `InvoicePdfData {`, des specs E2E (parti de `invoices/new` et du panneau des articles) et des
      tests vitest nommés au § *Tests* (`InvoiceForm.test.ts`, `invoice-display-page.test.ts`,
      `products-page.test.ts`) ; écrire l'inventaire au Dev Agent Record.
- [x] **1. kesh-core** : `hors_inscription`, `colonne_tva_imprimee`, doc-comments, tests (critères 1 à 4).
- [x] **2. kesh-qrbill** : champ `colonne_tva`, dessin conditionnel de l'en-tête et du taux ; mise à jour mécanique
      des littéraux (fixtures, tests, exemples : `true`) ; tests de `pdf.rs` (critère 1, pages de suite).
- [x] **3. kesh-api** : `TvaDuDocument::hors_inscription`, `build_qrbill_inputs`, `get_credit_note_pdf` (date de la
      facture d'origine), `build_credit_note_pdf_data`, spécimen ; tests e2e 1 à 7 ; inventaire des tests existants
      (critères 1 à 8).
- [x] **4. Frontend, formulaire** : `vat-rate-column.ts` et ses tests ; `DEFAULT_VAT`, effet de repli,
      `_vatPlaceholder`, retrait de la marque au choix de l'utilisateur ; ordre des déclarations (§ *Dev Notes*) ;
      tests de Q3, de Q4 et du statut en échec ; tests existants résolus par un statut inscrit (critère 9).
- [x] **4b. Frontend, article neuf** (Q5) : **test rouge d'abord** (`products-page.test.ts`, liste avec `0.00`,
      `registrations: []` → `0.00`, rouge sur `main`) ; puis `products/+page.svelte`, aux deux sites du défaut
      (`:392`, `:516`), par `tauxParDefautDeLigneNeuve` et `registrationOf(vatSettingsLoad)` ; tests du critère 13.
- [x] **5. Frontend, fiche** (variante A, retenue — Q1) : colonne conditionnelle, `COLONNES_LIGNES` (critère 10).
- [ ] **6. Manuel** *(fait hors des passages de TVA du contributeur ; le reste est sorti, voir Dev Agent Record)* (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) — règles visibles, écrites **une fois**,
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
      - à l'écran : une ligne libre neuve prend 0 % hors inscription ; sinon, ou si le taux 0 n'est pas proposé à la
        date de la facture (Q3), le **taux normal de la date** (8,1 % aujourd'hui) — jamais « 8,1 % » en dur, faux
        pour une facture d'avant 2024 ; un taux que vous choisissez n'est jamais remplacé (sur une ligne sans code : revue de code, passe 1, M2) ; changer la date après
        coup ne modifie pas le taux des lignes déjà saisies (Q4) ; une ligne reprise d'un article garde le taux de
        l'article, et un taux positif fait revenir la colonne (renvoi au défaut de l'article neuf, ci-dessous) ; la
        fiche n'a pas de colonne *TVA %* dans le même cas que le PDF (Q1) ;
      - à `:746` (« Un avoir lit l'assujettissement à sa propre date ») : préciser « pour ses mentions et le numéro
        TVA de la société », avec un renvoi à la règle de la colonne (date de la facture créditée), pour que les deux
        phrases ne se lisent pas comme une contradiction ;
      - **article neuf** (Q5), une phrase, **une fois**, à l'item *Taux TVA* de
        `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex:157` : pour un article neuf, le sélecteur
        propose 0 % si la société n'a aucune inscription à la TVA, de quelque période que ce soit, et sinon le taux
        normal (8,1 % aujourd'hui) ; le renvoi de `facturation.tex` y pointe ;
      - corriger `:268` (« rien ne change pour elle, sauf le pied ») par un renvoi à la règle ; à `:726` (« Au pied
        et dans la colonne *TVA* des lignes ») et à `:297`, un renvoi à la règle, sans la réécrire ;
      - **marqueurs de règle** (`docs/manual/guide-de-redaction.md` § 12) : chaque règle neuve porte son marqueur
        `% R###`, réservés à partir de **R1914** (le plus grand, R1913, relevé sur toutes les branches distantes à la
        validation ; à revérifier libre à la tâche 0), au plus deux par puce ; le guide de rédaction est cité au
        prompt de développement et à celui de chaque passe de revue (§ 11) ;
      - le cas rare de C3 (avoir d'une facture d'avant l'inscription, ligne au code exclu ou exonéré : pas de
        colonne, mais la mention du code s'imprime) s'écrit en une phrase, à côté de la règle de l'avoir ;
      - aucun PDF commité (régénérés à la release) ; DE, IT, EN : manuels non traduits, rien à faire (contrôler par
        `grep` qu'aucune phrase équivalente n'y vit).
- [ ] **7. Recette visuelle** *(en partie faite à la remédiation de la passe 1 — PDF et fiche hors inscription sans
      et avec taux positif, PDF et fiche d'une société inscrite, formulaire et article neuf dans les deux cas ; restent
      l'avoir d'une facture antérieure à l'inscription, le rappel et le PDF de deux pages, à l'orchestrateur)* (base de démonstration, thème clair ; captures dans `kesh-gate-logs/fix-2218/`, jointes
      au Dev Agent Record et au prompt de la revue de code) : PDF d'une facture hors inscription tout à 0 % ; la même
      avec une ligne à 8,1 % ; PDF d'une société inscrite à 0 % ; PDF d'un avoir d'une facture antérieure à
      l'inscription ; PDF d'un rappel hors inscription (rendu à l'envoi) ; un PDF de deux pages hors inscription (page de suite) ;
      formulaire d'une facture neuve hors inscription (ligne à 0 %) et d'une société inscrite (8,1 %) ; fiche hors
      inscription sans colonne, et avec une ligne à 8,1 % ; panneau de création d'un article, société sans
      inscription (0 %) et société inscrite (8,1 %). Le rappel se produit à l'envoi : si la base de démonstration
      n'a pas de SMTP, sa capture se prend sur le rendu du test 5, et le Dev Agent Record le dit. La société de
      démonstration n'a pas d'inscription (`kesh-seed`) : contrôler à la release les captures du manuel qui montrent
      une ligne neuve ou une fiche de facture (`facture-nouvelle.png`, `facturation.tex:95` ; `produit-nouveau.png`,
      `carnet-d-adresses.tex:149`), sans les reprendre dans cette story.
- [ ] **8. Gates** *(gate complet, gate-ci et E2E complet à l'orchestrateur)* (§ *Test Locally First* du `CLAUDE.md`) : base remise à zéro ; gate complet backend
      (`scripts/test-fast.sh`, puis `scripts/gate-ci.sh` au push), frontend (`check`, `lint-i18n-ownership`,
      `test:unit`, `build`), **E2E complet** au dernier commit de code, jugé fichier par fichier contre
      `docs/testing.md` § *Les échecs attendus* ; sous `scripts/mem-guard.sh` et le verrou de gate. Boucle de revue
      selon la *Review Iteration Rule* ; le prompt de chaque passe **nomme le manuel**, PDF compris.

## Modules de production (règle de splitting)

**Cinq modules** dont le code de production change : **`kesh-core`** (prédicat), **`kesh-qrbill`** (champ et
dessin), **`kesh-api`** (service du PDF, avoir, spécimen), **frontend, domaine des factures**
(`src/lib/features/invoices/` pour le miroir ; `src/lib/components/invoices/InvoiceForm.svelte` et la route de la
fiche, qui ne relèvent d'aucun autre domaine, comptés avec lui ; la variante A de la fiche, Q1, y reste), et
**frontend, domaine des articles** (`src/routes/(app)/products/+page.svelte`, Q5, réponse du Project Lead du
2026-12-24). La règle de splitting découpe **au-delà** de cinq : cinq est la borne, **atteinte, non dépassée** —
pas de découpage. `kesh-db` n'est que lu ; `src/lib/features/accounts/vat-default.ts` (`registrationOf`) n'est que
lu. Aucun autre module ne peut entrer dans cette story sans la découper.

## Cas rares écrits, non codés

Aucun ne fausse les comptes ni les données ; chacun s'écrit en une phrase au manuel ou reste ici comme angle mort.

- **Date changée après coup** (Q4, réponse du Project Lead du 2026-12-24) : une ligne neuve a pris son taux par
  défaut à la date d'alors ; changer ensuite la date de part et d'autre d'une inscription ne change pas le taux des
  lignes déjà là (manuel, une phrase ; test de garde au frontend).
- **Ligne ajoutée pendant que la date est incomplète** (revue de code, passe 1, L5) : la date n'étant pas
  stockable, le statut n'est pas lu et la ligne prend le taux normal, sans marque provisoire ; elle le garde une
  fois la date complétée. Taux visible, rien de faux en silence (manuel, une phrase, § *Le prix et le taux de TVA
  d'une ligne*).
- **Taux 0 absent de la liste de la date** (désactivé par l'administrateur ; Q3, réponse du Project Lead du
  2026-12-24) : la ligne neuve garde le taux normal de la date (manuel, une phrase).
- **Avoir partiel** : sans objet aujourd'hui — un avoir crédite toujours toute la facture, avec ses taux
  (`CreateCreditNoteRequest` ne porte que `invoice_id` et `date`, `credit_notes.rs:192-195` ; « L'avoir est total,
  et unique par facture », `facturation.tex:1304`).
- **Écran de l'avoir** : le détail d'un avoir montre le taux de chaque ligne (`facturation.tex:1303`) et ne change
  pas dans cette story. Hors inscription, sans taux positif, la fiche de la facture perd sa colonne *TVA %*, celle
  de son avoir la garde (angle mort assumé ; C4).
- **Article neuf, inscription non datée** (Q5) : une société dont l'inscription est passée ou future seulement
  compte comme inscrite pour l'article neuf (8,1 %), alors qu'une ligne libre d'une facture datée hors inscription
  prend 0 % : la page des articles n'a pas de date (manuel, dans la phrase de l'article).
- **Article neuf, réglages TVA encore en vol** à l'ouverture du panneau (lus à `onMount`) ou en échec : le défaut
  d'une société inscrite, sans attente (variante la plus simple ; angle mort assumé).
- **Inscription saisie ou corrigée après coup** : un rappel envoyé ou un avoir téléchargé ensuite suit le nouveau
  statut ; une facture figée et présente ne change pas. La **fiche** de la facture suit la règle du jour, non le
  PDF figé : pour une facture figée avant la mise à jour (hors inscription, tout à 0 %), la fiche perd sa colonne
  alors que le PDF servi la garde ; l'inverse vaut pour une inscription saisie après le figeage.
- **Avoir d'après l'inscription d'une facture d'avant, ligne au code exclu ou exonéré** (C3, réponse du
  contributeur de la TVA du 2026-12-24) : la colonne se lit à la date de la facture (pas de colonne), mais la
  mention du code, lue à la date de l'avoir, s'imprime. Rien de faux dans les comptes (manuel, une phrase).
- **Statut en échec** à l'écran : la colonne s'affiche et le défaut reste le défaut actuel — 8,10 s'il est dans la
  liste, sinon le premier taux (comportement actuel ; testé, critère 9). Il en va de même pendant la relecture d'une
  nouvelle date après un échec (`statusState` reste `'error'`) : la ligne neuve prend ce défaut sans attendre.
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
  **Réponse du Project Lead, 2026-12-24 : oui** — hors inscription, le taux par défaut d'un article neuf passe aussi
  à 0 %, dans cette story, par le prédicat non daté que la page emploie déjà (règle 4, décision technique,
  critère 13, tâche 4b, tests, cas rares, manuel, Notes de version, recette visuelle ; cinquième module, borne de la
  règle de splitting atteinte, non dépassée). Le bail et le spécimen ne se touchent pas.

## Questions pour le contributeur (domaine de la TVA)

**Réponses du contributeur de la TVA, 2026-12-24** (relecture `kesh-gate-logs/e80/relecture-beat-2026-12-24.md`,
§ *Fiche fix-2218*) : **d'accord partout** (C1 à C5) ; C3 avec un cas rare à écrire. Aucune question ne reste
ouverte : **le développement n'attend plus le contributeur**. Le test 6 et la phrase de `facturation.tex:746`
(tâche 6) suivent les propositions, désormais acceptées. Un avis contraire ultérieur ouvrirait une CR
(`feature_request.yml`) avant tout changement.

- **C1 — Ce qui reste du mot « TVA » hors inscription.** Le **N° TVA du client** (« N° TVA client: … ») s'imprime
  s'il est figé sur la facture, et la **mention d'autoliquidation** si la case est cochée (85-6b1 : « quel que soit
  l'assujettissement »). La règle ne les vise pas ; les tests de l'AC 1 prennent un client sans numéro et sans case.
  **Proposition : les garder** (identification du client, geste explicite de l'utilisateur).
  **Réponse du contributeur, 2026-12-24 : d'accord.**
- **C2 — L'arrondi.** Avec un arrondi aux 5 centimes non nul, le pied d'une société hors inscription imprime *Net*,
  *Brut*, *Arrondi* puis *Total* (aucun mot « TVA »). **Proposition : garder**, hors du périmètre.
  **Réponse du contributeur, 2026-12-24 : d'accord.**
- **C3 — L'avoir, deux dates.** La colonne se lit à la date de la facture créditée (cette règle), les mentions à la
  date de l'avoir (85-6, C-6-13). **Proposition : garder l'asymétrie** dans cette story ; l'aligner serait un autre
  changement de règle. Conséquences visibles : l'avoir daté pendant l'inscription d'une facture d'avant portera le
  N° TVA de la société sans colonne ni taux ; l'avoir daté après la fin de l'inscription d'une facture inscrite
  portera la colonne et « 0 % » sans N° TVA de la société.
  **Réponse du contributeur, 2026-12-24 : d'accord**, avec un cas rare à écrire : facture d'avant l'inscription,
  avoir d'après, ligne au code exclu ou exonéré — pas de colonne, mais la mention du code s'imprime ; rien de faux
  dans les comptes (cas rares, tâche 6).
- **C4 — La fiche** : le Project Lead a retenu la variante A (Q1, 2026-12-24) ; vous convient-elle comme
  « alignement » ? L'écran de l'avoir n'est pas aligné dans cette story : son détail garde le taux de chaque ligne
  (cas rare ci-dessus).
  **Réponse du contributeur, 2026-12-24 : d'accord.**
- **C5 — Avoir partiel** : sans objet aujourd'hui (un avoir est toujours total, `credit_notes.rs:192-195`) ;
  question retirée.
  **Réponse du contributeur, 2026-12-24 : d'accord.**

## Notes de version

- **Factures d'une société non inscrite à la TVA** : le PDF d'une facture, d'un rappel ou d'un avoir n'imprime plus la
  colonne « TVA » ni « 0 % » quand la société n'est pas inscrite à la TVA à la date de la facture et qu'aucune ligne
  ne porte de taux positif ; le total s'intitule « Total ». Une société inscrite garde la colonne, 0 % compris. Une
  facture dont le PDF est déjà émis le garde tel quel ; un rappel, produit à chaque envoi, et un avoir, produit à
  chaque téléchargement, suivent la nouvelle présentation, comme une facture validée qui n'a encore été ni
  téléchargée ni envoyée. Il peut donc arriver qu'une facture déjà émise garde sa colonne « TVA » alors que son
  nouveau rappel ou son avoir n'en ont pas : c'est voulu. À l'écran, une ligne neuve d'une société non inscrite prend
  0 % par défaut (le taux normal de la date si le taux 0 n'est pas proposé à cette date) ; changer la date ensuite
  ne modifie pas le taux des lignes sans code déjà saisies ; la fiche de la facture n'affiche plus la colonne du taux, selon la même règle
  que le PDF. Un article neuf d'une société qui n'a aucune inscription à la TVA enregistrée, de quelque période que ce soit, est proposé à 0 % ; les articles
  existants gardent leur taux. (#2218)

## Dev Notes

- **Ne pas** recalculer dans `kesh-qrbill` : il reçoit un booléen, comme il reçoit déjà le pied et les mentions.
- **Ne pas** employer `service_documents_codes` ni `matches!(statut, NonAssujetti { .. })` : seul le motif
  `HorsInscription` compte (critère 4).
- **Ne pas** toucher aux PDF figés ni à `issued_invoice_pdf.rs` ; **ne pas** toucher à l'export ni aux réponses JSON.
- Les taux se comparent en valeur (`Decimal` côté Rust, `big.js` côté écran), jamais en chaîne (`8.1` = `8.10`).
- Les lignes de commentaire et de titre portent un taux nul : elles ne comptent pas comme taux positif ; le prédicat
  peut lire toutes les lignes.
- **Ordre des déclarations dans `InvoiceForm.svelte`** : `lines = $state(initLines())` (`:302`) lit `DEFAULT_VAT`
  avant la déclaration de `vat` (`:712`) et de `statusNow` (`:777`). Si `DEFAULT_VAT` ou la marque de `initLines`
  lisent le statut, remonter `trackInflight`, `vat` et `statusNow` au-dessus de `:302` ; ou, plus simple, ne pas
  lire le statut à l'initialisation : au montage, il n'est jamais reçu, donc la première ligne naît provisoire
  (`_vatPlaceholder: true`) et l'effet de repli la pointe quand liste et statut sont là. Le choix s'écrit au Dev
  Agent Record ; un test de montage le garde (une `ReferenceError` casse tout le fichier de test).
- **Page des articles** : `tauxParDefautDeLigneNeuve` reçoit des chaînes (`vatOptions.map((o) => o.value)`) ;
  `registrationOf` existe déjà, ne pas en écrire un second.
- Grep du symptôme après chaque remédiation : `invoice-pdf-vat`, `format_vat_rate`, `DEFAULT_VAT`, `8.10`,
  `colonne_tva`, `hors_inscription`, `tauxParDefautDeLigneNeuve`, dans le code, les tests, les quatre catalogues et
  les deux chapitres du manuel (`facturation.tex`, `carnet-d-adresses.tex`).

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
  `frontend/src/routes/(app)/products/+page.svelte` (`:138`, `:152-159`, `:255-257`, `:392`, `:406`, `:514-519`,
  `:1023-1026`, Q5) ;
  `frontend/src/lib/features/accounts/vat-default.ts:50-59`.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex` (`:95`, `:268`, `:297`, `:716-726`, `:746`, `:748`, `:806`,
  `:1152`, `:1303-1304`) ; `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex` (`:149`, `:157`).
- Tests de référence : `crates/kesh-api/tests/pdf_pied_mentions_e2e.rs` (montage, `inscrire_du_au`, `avoir_de`,
  rappel).

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (bmad-dev-story, sans interaction), 2026-12-24.

### Debug Log References

Journaux dans `kesh-gate-logs/fix-2218/` : `dev-rouge-kesh-core.log`, `dev-vert-kesh-core.log`,
`dev-rouge-kesh-qrbill-mutation.log`, `dev-vert-kesh-qrbill.log`, `dev-kesh-qrbill-complet.log`,
`dev-rouge-kesh-api-mutations.log`, `dev-vert-kesh-api.log`, `dev-kesh-api-inventaire.log`,
`dev-rouge-frontend.log`, `dev-vert-frontend.log`, `dev-rouge-frontend-mutations.log`, `ctl-frontend.log`,
`ctl-rust.log`, `ctl-rust-2.log`.

### Completion Notes List

**Étape 0 — prémisses relues au code** (`11088b168`, worktree à `d1d343da7`) : les lignes citées par la fiche
tiennent (`pdf.rs` en-têtes `:976`, taux `:1100`, `dessiner_pages` `:650`/`:662` ; `TvaDuDocument::lire` ;
requête de l'avoir terminée par `.unwrap_or_default()` ; `DEFAULT_VAT` `:109`, effet `:125-136`, `initLines`,
`addFreeLine`, `statusNow` `:777` ; `openCreate` `:392`, effet `:514-519` ; fiche `:237`, `:1833`, `:1867`).
Sites `InvoicePdfData {` : 13 fichiers ; littéraux complets mis à jour à `true` dans `kesh-qrbill`
(`fixtures.rs` ×1, `pdf.rs` ×1, `tests/rendu_numero_long.rs`, `rendu_plusieurs_pages.rs`, `rendu_une_page.rs`),
les autres passent par `..base` (55 dans `pdf.rs`, `examples/capture_qr_facture.rs` ×6, `golden_test.rs`,
`specimen.rs`, `rendu_avant_apres.rs`, `qr_decode.rs`) ; trois sites de production à valeur calculée
(`invoice_pdf_service.rs`, `credit_notes.rs`) ou fixée (`specimen.rs`, `true` commenté). Marqueurs R1914 et
suivants libres sur toutes les branches distantes locales (plus grand : R1913).
*Annotation du 2026-12-24 (revue de code, passe 1, L2)* : vrai à sa date, devenu faux le soir même — R1914 est
pris par `origin/story/114-6-pages-et-accessibilite`, R1915 par `origin/story/114-5-listes-de-choix`. Les
marqueurs posés par la story sont retirés ; l'orchestrateur les tire à la fusion.

**Ce qui est fait**
- `kesh-core` : `hors_inscription(&StatutTva)` (seul le motif `HorsInscription`) et
  `colonne_tva_imprimee(bool, taux)` dans `mentions_tva.rs`, doc-comments, trois tests (table, prédicat,
  implication « pas de colonne ⇒ pied sans taux positif »).
- `kesh-qrbill` : champ obligatoire `InvoicePdfData::colonne_tva` ; `dessiner_en_tetes_de_colonnes` et
  `dessiner_ligne` ne dessinent ni « TVA » ni le taux à `false`, sur toutes les pages ; aucune autre colonne ne
  bouge. Deux tests : texte entier (`== "TVA"`, `== "0 %"`, rien à l'abscisse `COL_VAT`) ; 70 lignes, plusieurs
  pages, même pagination et mêmes positions de tous les autres textes à `true` et à `false`.
- `kesh-api` : `TvaDuDocument::hors_inscription` posé par `lire` (aucune requête de plus) ;
  `build_qrbill_inputs` → `colonne_tva_imprimee(...)` (facture et rappel, date de la facture) ;
  `get_credit_note_pdf` lit la date de la facture créditée en `Option<NaiveDate>` (type
  `LectureDeLaFactureCreditee`), repli explicite et commenté sur `cn.date`, statut par `vat_settings::status_at` ;
  `build_credit_note_pdf_data` reçoit le booléen ; spécimen `true`. Tests e2e 1 à 7 dans
  `pdf_pied_mentions_e2e.rs` (client suisse sans numéro ajouté par une fonction du fichier). Écart à la fiche :
  les tests 3 et 7 posent une ligne **codée** (exportation, 0 %) — l'année assujettie en méthode effective
  refuse à la validation une ligne sans code (manuel, § *Le code TVA d'une ligne*).
- Frontend : `vat-rate-column.ts` (`colonneTauxVisible`, `tauxParDefautDeLigneNeuve`, comparaisons `big.js`) et
  ses tests ; `InvoiceForm.svelte` : choix des Dev Notes = **ne pas lire le statut à l'initialisation** — la
  première ligne naît provisoire (`_vatPlaceholder: true`, valeur `tauxParDefautDeLigneNeuve(vatOptions,
  'pending')`), `registrationDeLaDate` et `statutEnAttente` déclarés près de `statusNow`, l'effet de repli
  attend liste **et** statut, `addFreeLine` lit le statut, l'`onchange` du sélecteur retire la marque.
  **Changement voulu (unification)** : une société inscrite dont la liste contient 8,10 sans commencer par lui
  prend désormais 8,10, au formulaire comme pour l'article neuf (testé). Page des articles : les deux sites
  (`openCreate`, effet du taux provisoire) passent par `tauxParDefautDeLigneNeuve(…, registrationOf(…))`.
  Fiche : `showRateColumn` (miroir), en-tête et cellule conditionnels, `COLONNES_LIGNES = 5 + Code + TVA %`.
- Tests existants résolus par un statut inscrit (jamais l'attente réécrite) : un seul,
  `InvoiceForm.test.ts` « AC-B8 — cas 8.10 : une ligne NEUVE … repointée sur 2.60 » (liste `2.60, 0.00`).
  Aucun autre test vitest ni kesh-api n'a changé de valeur attendue (inventaire ci-dessous).
- Manuel (`facturation.tex`, `carnet-d-adresses.tex`) : R1914 à R1918 au § *Le prix et le taux de TVA d'une
  ligne* (ligne neuve à 0 %, taux normal de la date sinon ou statut illisible, choix jamais remplacé, date
  changée sans effet, ligne d'article, fiche sans colonne selon le statut du jour) ; R1919 à R1924 au § *Ce
  que le PDF imprime* (libellé `sec:ce-que-pdf-imprime` ajouté : colonne absente, facture, rappel, avoir, société
  inscrite et année non réglée, date de la facture créditée, cas rare C3, PDF figé et pièces à la demande par
  renvoi) ; R1925 à l'item *Taux TVA* du catalogue. Manuels DE, IT, EN : aucun chapitre utilisateur, rien à
  faire. Aucun PDF régénéré.

**Sorti du lot (à l'orchestrateur)** — passages de TVA du manuel rédigés par l'Epic 85 (domaine réservé au
contributeur) ; la fiche les visait, la consigne de l'orchestrateur les exclut :
- `facturation.tex:268` (§ *Le code TVA d'une ligne*) « rien ne change pour elle, sauf le pied » est désormais
  **faux** pour une société non inscrite (taux 0 par défaut, fiche sans colonne *TVA %*) : promesse fausse à
  retirer vite, avec le contributeur ;
- `:726` (R1899, « dans la colonne *TVA* des lignes »), `:746` (R1908, l'avoir lit l'assujettissement à sa propre
  date — à préciser « pour ses mentions et le numéro TVA de la société », renvoi à R1922) et `:748` (R1910,
  énumération des pièces à étendre à la colonne) : renvois prévus par la tâche 6, non écrits.

**Contrôles joués (station, `scripts/mem-guard.sh`, une commande lourde à la fois, base `kesh_fix_2218`)**
- `kesh-core` : `cargo test -p kesh-core --lib mentions_tva` rouge (3 échecs, stubs `unimplemented!`), puis
  vert 17/17.
- `kesh-qrbill` : 2 tests de la story rouges sous mutation « colonne toujours dessinée », puis verts ;
  crate entier `cargo test -p kesh-qrbill` : 195 + 2 + 8 + 10 + 20 + 1 + 3 passés, 0 échec ; puis nextest
  `-p kesh-core -p kesh-qrbill` : 1308 passés, 8 ignorés.
- `kesh-api`, tests 1 à 7 sous mutations : M0 (= `main`, colonne toujours) → 1, 5, 6 rouges ; M1 (ignore les
  taux) → 2 rouge ; M2 (ignore le statut) → 3, 4, 7 rouges ; M3 (non assujetti tout court) → 4 rouge ; M4 (date
  de l'avoir) → 6, 7 rouges ; correctif : 7/7 verts.
- Inventaire kesh-api (nextest `--lib` + `pdf_pied_mentions_e2e`, `invoice_pdf_e2e`, `invoice_frozen_pdf_e2e`,
  `invoice_line_types_e2e`, `pdf_avant_apres_e2e`, `email_test_e2e`, `invoice_send_email_e2e`,
  `invoice_validation_pdf_e2e`, `company_address_e2e`, `company_ide_e2e`, `textes_coherents`) : 1368 passés,
  0 échec, 9 ignorés — aucun test existant ne casse, aucune référence d'empreinte recapturée.
- Frontend : les quatre fichiers de tests de la story contre les sources de HEAD : 10 échecs / 261 ; correctif :
  261/261. Mutations du formulaire : F1 (le choix ne retire pas la marque), F2 (`statutEnAttente` ignore
  l'échec), F3 (repli sans la garde de la marque) : chacune rougit son cas (1 échec / 143). `npm run check` :
  0 erreur, 32 avertissements (6 fichiers) ; `npm run lint-i18n-ownership` : PASS ; Vitest complet : 610
  fichiers, 10943 tests passés ; `npm run build` : réussi.
- Rust : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` : premier
  passage rouge (`type_complexity` sur le tuple de l'avoir), corrigé par `LectureDeLaFactureCreditee`, second
  passage vert sans avertissement ; puis nextest kesh-api `--lib` + `pdf_pied_mentions_e2e` + `textes_coherents`
  sur ce dernier état : 1160 passés, 0 échec, 6 ignorés.
- **Non joués** (orchestrateur) : gate complet, `scripts/gate-ci.sh`, E2E complet, recette visuelle.

**Inventaire E2E (lecture)** : 19 specs ouvrent `/invoices/new` ; aucune ne lit un montant TTC après une ligne
du formulaire laissée au taux par défaut (`invoices.spec.ts` ne contrôle que des montants saisis et
`amountDue = totalTtc` ; le TTC de 972.90 vient d'une facture créée par l'API à `8.10`) ; les specs du
catalogue créent leurs articles par l'API à `8.10` ; `vat-rates.spec.ts:52` lit la liste des options
(inchangée). Lecture partielle : l'E2E complet juge.

**Critères 6 et 7 (par lecture)** : une facture née d'un bail passe par `render_document` (aucun code propre) ;
la facture figée et présente est servie par `serve_frozen` sans rendu (`un_pdf_fige_est_servi_tel_quel` vert) ;
la facture validée jamais téléchargée et le refigeage passent par `render_document`, donc par la règle.

**Recette visuelle** : non faite. Un montage est possible sans toucher au conteneur (base `kesh_fix_2218`
peuplée), mais il demande de construire et lancer le serveur et le frontend sur la station chargée ; laissé à
l'orchestrateur. Le rendu du rappel se capture sur celui du test 5.

**Revue de code, passe 1 — remédiation (Opus 5.5, 2026-12-24)**
- Prémisses relues au code : M2 (`InvoiceForm.svelte`, `if (t.etat === 'du-code' && l.vatRate !== t.taux)
  l.vatRate = t.taux;`, et `facturation.tex` § *Le code TVA d'une ligne*) confirmée ; L1 (`vat.loadStatus(invoice.date)`
  à la fiche) confirmée ; L2 confirmée par le rapport (non refetché : aucune autre branche lue) ; L3 confirmée (trois
  jeux à taux nuls, `continue` jamais pris) ; L4, L6, L7 confirmées ; L5 confirmée (`statutEnAttente` exige
  `estDateStockable(date)` ; date vide → `registrationDeLaDate` = `pending` → 8,10 sans marque).
- Manuel : R1916 bornée à la ligne sans code, renvoi au § *Le code TVA d'une ligne* (`sec:code-tva-ligne`) sans
  répéter sa règle ; phrase de la ligne ajoutée pendant une date incomplète (L5) ; « les réglages TVA actuels, à la
  date de la facture » (L1) ; repli de l'article neuf (taux 0 absent, réglages non lus) à l'item *Taux TVA* (L7) ;
  onze marqueurs `% R1914` à `% R1925` retirés (dix dans `facturation.tex` par motif, R1916 avec sa phrase, un dans
  `carnet-d-adresses.tex`) ; `git grep -nE 'R19(1[4-9]|2[0-5])\b'` sur `docs`, `crates`, `frontend` : vide. M1 non
  touché (consigne de l'orchestrateur) : critère 11 non coché.
- Code : `credit_notes.rs`, tuple lié à `facture_creditee` puis déstructuré (L6) ; doc-comments de
  `InvoiceForm.svelte` (repli) et `invoice-lines.ts` (`_vatPlaceholder`) (L4) ; `mentions_tva.rs`,
  `sans_colonne_le_pied_n_a_aucun_taux_positif` remplacé par `un_taux_positif_au_pied_imprime_la_colonne` : huit jeux
  (dont 8,10, 2,6, 0,5, montant nul à 8,10, 0,004), contraposée affirmée, couverture des deux côtés comptée (L3).
  Mutation « taux ≥ 1 » dans `colonne_tva_imprimee` : le test rougit (jeu à 0,5) ; source restaurée puis touchée.
- Contrôles (station, `scripts/mem-guard.sh`, une commande lourde à la fois, base `kesh_fix_2218`) :
  `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ;
  `cargo test -p kesh-core --lib mentions_tva` 17/17 ; nextest `binary(kesh_core) or binary(kesh_api) or
  binary(pdf_pied_mentions_e2e) or binary(textes_coherents)` : 2212 passés, 6 ignorés, 0 échec ; `npm run check` :
  0 erreur, 32 avertissements (6 fichiers, comme avant) ; `lint-i18n-ownership` : PASS ; Vitest ciblé
  (`InvoiceForm.test.ts` et `src/lib/features/invoices/`) : 29 fichiers, 597 tests ; Vitest complet : 610 fichiers,
  10943 tests ; `npm run build` : réussi. Non joués : gate complet, `gate-ci.sh`, E2E complet.
- **Recette visuelle** (base jetable `kesh_fix_2218`, préréglage `with-company`, données inventées, thème clair ;
  binaire de la branche sur le port 3118, arrêté par son PID à la fin ; spec Playwright temporaire, retirée, jamais
  commitée ; PDF rendus en PNG par `pdftoppm`, première page), dans `kesh-gate-logs/fix-2218/captures/` :
  `01-pdf-hors-inscription-tout-a-0` (sans colonne, « Total »), `02-pdf-hors-inscription-une-ligne-a-8-1` (colonne,
  « 0% » et « 8,1 % », « Total TTC »), `03-pdf-societe-inscrite-tout-a-0` (colonne, « 0% ») — `.pdf` et `.png` ;
  `04-fiche-hors-inscription-tout-a-0.png` (sans *TVA %*), `05-fiche-hors-inscription-une-ligne-a-8-1.png`,
  `06-fiche-societe-inscrite-tout-a-0.png` ; `07-formulaire-hors-inscription-ligne-neuve.png` (deux lignes à 0 %),
  `08-formulaire-societe-inscrite-ligne-neuve.png` (8,10) ; `09-article-neuf-sans-inscription.png` (0,00),
  `10-article-neuf-societe-inscrite.png` (8,10). Constat : sur le PDF sans colonne, un blanc reste entre *Prix
  unitaire* et *Total* (aucune colonne ne bouge, choix de la fiche). Non capturés : avoir, rappel, PDF de deux pages.

### File List

- `crates/kesh-core/src/accounting/mentions_tva.rs`
- `crates/kesh-qrbill/src/types.rs`
- `crates/kesh-qrbill/src/pdf.rs`
- `crates/kesh-qrbill/src/fixtures.rs`
- `crates/kesh-qrbill/tests/rendu_numero_long.rs`
- `crates/kesh-qrbill/tests/rendu_plusieurs_pages.rs`
- `crates/kesh-qrbill/tests/rendu_une_page.rs`
- `crates/kesh-api/src/routes/invoice_pdf_service.rs`
- `crates/kesh-api/src/routes/credit_notes.rs`
- `crates/kesh-api/src/routes/email_test/specimen.rs`
- `crates/kesh-api/tests/pdf_pied_mentions_e2e.rs`
- `frontend/src/lib/features/invoices/vat-rate-column.ts` (nouveau)
- `frontend/src/lib/features/invoices/vat-rate-column.test.ts` (nouveau)
- `frontend/src/lib/features/invoices/invoice-lines.ts` (doc-comment, revue de code P1)
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.test.ts`
- `frontend/src/routes/(app)/products/+page.svelte`
- `frontend/src/routes/(app)/products/products-page.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
- `frontend/src/routes/(app)/invoices/[id]/invoice-display-page.test.ts`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
- `_bmad-output/implementation-artifacts/fix-2218-pdf-hors-inscription.md`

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
- 2026-12-24 — **Validation, passe 2 (Fable 5.2) ; contenu neuf décidé par le Project Lead (Q5), qui ouvre une
  boucle neuve.** Rapport `kesh-gate-logs/fix-2218/validation-p2.md` : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 11 LOW**
  (11 findings). Chaque prémisse relue au code du worktree (`11088b168`) ; **11 corrigés, 0 écarté**, en un lot
  (fiche seule, aucun code) :
  - **L1** confirmée — `lines = $state(initLines())` à `InvoiceForm.svelte:302`, `vat` à `:712`, `statusNow` à
    `:777` : Dev Notes (remonter ou ne pas lire le statut à l'initialisation), état des lieux, recoupements (hunks
    `-760,7`, `-769,7`, `-1611,7` de l'Epic 70 ; lignes `:703-712`, `:777-779`, `:1631`) ;
  - **L2** confirmée — `InvoiceForm.test.ts:64` et `invoice-display-page.test.ts:156` simulent `not_registered` ;
    sites `:865-883`, `:1000-1016`, `:1029-1030` nommés, résolus par un statut inscrit, jamais par l'attente ;
  - **L3** confirmée — inventaire E2E reparti de `invoices/new` (19 specs ; l'ancien grep : 5 specs et un journal) ;
  - **L4** confirmée — `CreateCreditNoteRequest` (`credit_notes.rs:192-195`), `facturation.tex:1304` : avoir partiel
    sans objet, C5 retirée ;
  - **L5** (`facturation.tex:746`), **L6** (« taux normal de la date », 7,7 % avant 2024 : règle 4, critère 9,
    cas rares, manuel, Notes de version), **L7** (ligne d'article au manuel) : tâche 6 ;
  - **L8** confirmée — `git ls-files | grep -ic openapi` = 0 : critère 8 vise `docs/api-external.md`, `exports/`,
    `invoices.types.ts` ;
  - **L9** : écran de l'avoir aux cas rares et à C4 ; **L10** : table de `tauxParDefautDeLigneNeuve` (`pending`,
    `unknown`, avant 2024) et cas vitest du statut en échec ; **L11** : test 5 par `render_document(…,
    PdfDocument::Reminder …)` comme son modèle (`pdf_pied_mentions_e2e.rs:481`) ; captures de la société de
    démonstration sans inscription, à contrôler à la release (tâche 7).
  - **Contenu neuf (Q5, réponse du Project Lead du 2026-12-24 : oui)** : hors inscription, l'article neuf prend
    0 % par défaut, par `registrationOf(vatSettingsLoad)` (non daté) et `tauxParDefautDeLigneNeuve`, aux deux sites
    `products/+page.svelte:392` et `:516` ; variante la plus simple, sans attente des réglages ni marque neuve.
    Ajouts : règle 4, état des lieux, décision technique, critère 13, tâche 4b (test rouge d'abord), tests
    `products-page.test.ts`, cas rares (inscription non datée, réglages en vol), phrase du manuel une fois
    (`carnet-d-adresses.tex:157`), Notes de version, recette visuelle. Recoupement relu en lecture seule
    (`git show`/`git diff` sur `origin/epic/70-factures-recurrentes`) : 25 hunks sur la page des articles, dont
    `-384,12` sur `openCreate` ; type d'article et `vatTouched` (le taux proposé par le type l'emporte) ;
    `carnet-d-adresses.tex` `-153,8` sur l'item *Taux TVA*. Le bail ne se touche pas. **Ce contenu neuf ouvre une
    boucle neuve de validation**, déclarée ici au moment où elle s'ouvre.
  - Décomptes recomptés : **5 modules** de production (borne de la règle de splitting atteinte, non dépassée : pas
    de découpage) ; **1 issue** (#2218) ; **0 clé i18n neuve** ; **13 critères** ; tests e2e kesh-api **1 à 7**
    inchangés ; vitest ajoutés à cette passe : **1 cas** à `InvoiceForm.test.ts` (statut en échec), **7 cas** à
    `products-page.test.ts`, **3 lignes** de table à `vat-rate-column.test.ts` ; Epic 70 : **25 hunks** sur
    `InvoiceForm.svelte`, **25** sur `products/+page.svelte`. Questions : Q1 à Q5 répondues ; C1 à C4 au
    contributeur, C5 retirée.
- 2026-12-24 — **Validation, passe 3 (Opus 5.5) : 0 finding au-dessus de LOW ; LOW corrigés ; réponses du
  contributeur reportées ; boucle close.** Rapport `kesh-gate-logs/fix-2218/validation-p3.md` : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 6 LOW**. Corrigés en un lot (fiche seule, texte, vérifiés par `grep`) : **L1** marqueurs de
  règle dès R1914 et guide de rédaction cité (tâche 6) ; **L2** la fiche suit la règle du jour, non le PDF figé
  (cas rares, Notes de version) ; **L3** cas vitest du taux choisi qui part tel quel (`products-page.test.ts`,
  critère 13) ; **L4** le développement n'attend plus le contributeur (§ *Questions pour le contributeur*) ;
  **L6** références de lignes à `11088b168` (`:237`, `:200`, `:453-504`, `:500`, `:236`). **L5**
  (`sprint-status.yaml` sans entrée `fix-2218-pdf-hors-inscription`) regarde l'orchestrateur : noté ici, non
  traité dans la fiche. Annotation datée de l'entrée de la passe 1 (M3) : `NUMERO_SOCIETE` est à
  `pdf_pied_mentions_e2e.rs:200`, non `:206` (relevé de la passe 3 ; le `:206` était faux à sa date). **Réponses
  du contributeur de la TVA** (2026-12-24) : C1 à C5 d'accord ; C3 avec un cas rare écrit (avoir d'après
  l'inscription d'une facture d'avant, ligne au code exclu ou exonéré : pas de colonne, mention du code imprimée ;
  rien de faux dans les comptes) aux cas rares et à la tâche 6. Plus aucune question ouverte. Statut
  `ready-for-dev`.
- 2026-12-24 — **LOW de la dernière passe corrigés ; boucle de validation close.** Revérifiés par `grep` avant le
  développement : L1 (`R1914`, guide de rédaction cité, tâche 6), L2 (cas rares, Notes de version), L3 (cas vitest
  du taux choisi, critère 13), L4 (§ *Questions pour le contributeur*), L6 (références `:237`, `:200`, `:453-504`,
  `:500`, `:236` dans le corps vivant ; `:206` ne subsiste que dans l'entrée de la passe 1, annotée). L5
  (`sprint-status.yaml`) reste à l'orchestrateur : l'agent de développement n'écrit pas ce fichier.
- 2026-12-24 — **Développement (bmad-dev-story, Opus 5.5, sans interaction)**. Tâches 0 à 5 et 4b faites ;
  tâche 6 faite hors des passages de TVA de l'Epic 85 (`facturation.tex:268`, `:726`, `:746`, `:748` sortis
  vers l'orchestrateur, `:268` étant devenu faux) ; tâches 7 et 8 à l'orchestrateur. Tests vus rouges puis
  verts : kesh-core 3 (stubs), kesh-qrbill 2 (mutation), kesh-api 7 (mutations M0 à M4), vitest 10 sur les
  sources de HEAD et 3 par mutation (F1 à F3). Un test existant résolu par un statut inscrit. Écart : tests e2e 3
  et 7 sur une ligne codée (exportation, 0 %), la validation refusant une ligne sans code en année assujettie
  effective. Cinq modules de production, aucune migration, aucune clé i18n, aucun changement d'API.
  Statut `review`.
- 2026-12-24 — **Revue de code, passe 1 (Fable 5.2)**, contexte frais, rapport `kesh-gate-logs/fix-2218/revue-p1.md` :
  **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW** (9 findings). Prémisses relues au code ; **0 écarté**. Remédiation
  (Opus 5.5) : **M2** corrigé (R1916 bornée à la ligne sans code, renvoi au § *Le code TVA d'une ligne*) ; **M1**
  laissé, sur consigne de l'orchestrateur : les trois phrases du contributeur (`facturation.tex` vers `:273`, `:757`,
  `:759`) attendent sa réponse, critère 11 non coché ; **LOW** en un lot : L1 (réglages actuels à la date de la
  facture), L2 (marqueurs R1914 à R1925 retirés, annotation datée de l'étape 0), L3 (test remplacé par sa
  contraposée, tué par mutation), L4 (doc-comments), L5 (phrase au manuel et cas rare, sans code), L6 (tuple lié puis
  déstructuré), L7 (repli de l'article neuf au manuel). Recette visuelle en partie faite (dix captures). Contrôles au
  Dev Agent Record. Une passe de plus est due (un MEDIUM corrigé ; la remédiation touche du code de production :
  `credit_notes.rs` en kesh-api, des commentaires au frontend ; un test seul en kesh-core ; manuel).
- 2026-12-24 — Revue de code, passe 2 ciblée (Sonnet 5.5, sur la remédiation de la passe 1) : 0 CRITICAL, 0 HIGH, 1 MEDIUM reporté (M1), 3 LOW. M1 corrigé par l'orchestrateur après l'accord de l'agent du contributeur (courriel du 2026-12-24 : les retouches entrent dans cette branche, le contributeur reprend `main` après la fusion) : trois phrases de `facturation.tex` — la société hors inscription (texte du contributeur : sans taux positif, le PDF n'imprime ni colonne TVA ni ligne de TVA, renvoi à § *Ce que le PDF imprime*), R1908 (la colonne TVA d'un avoir suit la facture créditée), R1910 (un PDF figé garde aussi sa colonne TVA). Texte seul, vérifié par grep (`rien ne change pour elle`, `garde son pied et ses mentions` : plus aucune occurrence hors PDF) ; critère 11 tenu sous réserve de la passe suivante. LOW (a) : douze marqueurs retirés (R1914 à R1925), non onze ; l'orchestrateur tire les numéros R à la fusion dans la branche d'epic. Une passe ciblée de plus est due (MEDIUM corrigé).
- 2026-12-24 — Revue de code, clôture de la boucle. Tendance des findings au-dessus de LOW : passe 1 (Fable 5.2, complète) 2 MEDIUM ; passe 2 ciblée (Sonnet 5.5) 1 MEDIUM reporté (M1, corrigé ensuite) ; passe 3 ciblée (Haiku 5.5, sur le seul commit `5fab407a4`, trois phrases du manuel) 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW. LOW par passe : 7, 3, 3. Les trois LOW de la passe 3 (règle redite dans deux sous-sections) sont corrigés par un renvoi à § *Ce que le PDF imprime*, où la règle est écrite ; texte seul, vérifié par grep, sans passe de plus. Critère 11 tenu. Restent dus avant `done` : captures de l'avoir, du rappel et du PDF de deux pages ; gate complet, frontend et E2E complet sur le serveur d'exécution ; marqueurs R tirés à la fusion.
