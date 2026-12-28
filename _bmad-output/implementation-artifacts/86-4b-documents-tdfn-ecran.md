# Story 86-4b : Les documents en TDFN et au taux forfaitaire — écran

Status: done

> *(Annotation du 2026-12-24, Story 86-9 : référence légale relue au texte officiel, RS 641.201, état au 1.1.2025.)*
> L'interdiction d'opter sous la TDFN se lit à l'**art. 77 al. 3 OTVA**, non à l'al. 2 (qui dit qui ne peut pas adopter la
> méthode) ; au taux forfaitaire, elle se lit à l'**art. 97 al. 3 OTVA** : l'extension n'est plus « par décision, à
> confirmer » (C-4c-10). Elle vise l'art. 21 al. 2 LTVA, ch. 1 à 24 et 27 à 31 (TDFN), ch. 1 à 24, 27 et 29 à 31
> (forfait). Le texte ci-dessous et son Change Log restent tels qu'écrits à leur date.

> **Encadré (renommage A1, 2026-12-17)** — En TDFN, les documents client (factures, avoirs, soldes, PDF,
> QR-facture) portent toujours les taux légaux de la catégorie du code ; le taux net de l'activité ne sert qu'au
> décompte (art. 37 LTVA). « TDFN » désigne la méthode, jamais un taux de ligne. **Dans les noms et la prose de cette fiche, « TDFN » (`parTdfn`,
> `methodeTdfn`, « en TDFN ») couvre aussi le taux forfaitaire convenu**, qui emploie la même mécanique et le même prédicat
> (`impot_au_decompte`, 86-4a AC-2 ; AC-1) : le nom suit 86-3 et 86-4a, la fiche ne le change pas.

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2, partie écran). Fiche issue du **découpage de
la story 86-4** (registre, **C-0-17**, 2026-12-10), après sa validation P2 ciblée qui a relevé trois défauts recyclés
(contrepartie (2) de C-0-15). Elle porte ce que l'utilisateur voit des documents en TDFN et au taux forfaitaire : avis
des formulaires, sélecteur de code, dialogues d'avoir et de solde, avertissements, i18n de l'écran, manuel, captures,
E2E. **Elle dépend de 86-4a** (serveur : écritures, refus, avertissements, champs `saleForm` et
`saleHasActivityCode`, PDF, API) et ne commence qu'après la clôture de sa revue de code. L'historique des passes de
86-4 reste dans sa fiche (`86-4-documents-tdfn.md`, statut `split`). Les choix gardent leur numéro d'origine (C-4-k,
Q-4-k), à reporter au registre par l'orchestrateur. **L'Epic 85 est dans la branche** (fusion `4e93e7a1a`, tête
`8a8c82df6`) : ses lignes « au code » ont été relues le 2026-12-17 (validation PP6, reprise de l'Epic 85) ; **86-3 et
86-4a n'y sont pas encore** (`tdfn-method.ts`, `saleForm`, `ServiParTdfn` absents), l'étape 0 relit leurs
livraisons.*

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale
nette** (TDFN) ou au **taux forfaitaire**,
je veux **que les formulaires de facture, d'avoir, de solde et de facture fournisseur me disent que l'année se
comptabilise TVA comprise, sans ligne de TVA ni impôt préalable, et me proposent le code d'activité**,
afin que **l'absence de ligne de TVA ne me paraisse pas une erreur et que chaque vente compte à son activité au
décompte TDFN**.

## Contexte

- Ce que le serveur écrit, refuse et avertit est fixé par **86-4a** (règle « TDFN », AC-2 ; écritures,
  AC-3 à AC-18 ; forme de la vente, AC-13 ; champs `saleForm` et `saleHasActivityCode`, AC-22). 86-4b ne change
  aucune écriture : elle les montre.
- **Conception § 1.4** : la facture affiche le taux légal et se comptabilise TVA comprise, sans ligne de TVA ; le
  taux forfaitaire suit la même mécanique. **Droit** (`droit-tva.md` § 1, 1.2) : aucun impôt préalable en TDFN.
- **Registre** : **Q-0-1** (le taux affiché vient de la catégorie du code), **C-0-11** (reçu non servi jusqu'à
  l'Epic 87 : aucun avis en reçu), **C-0-15** et **C-0-17** (découpage de 86-4), **C-0-18** (fin de la cascade :
  signal de découpage déclaré, deux temps), **C-0-21** (taux « 8,1 % ») et **C-0-22** (règle d'interface du 10.12).
- **Ce que l'écran a déjà** (lu au code) : un avis de méthode existe à l'écran d'écriture
  (`journal-entries-vat-notice-net-tax-rate`, `JournalEntryForm.svelte:1878`, prédicat `flatMethod`, `JournalEntryForm.svelte:561-565`),
  sans la condition « contre-prestation convenue » ; `VatMethodNotice` est un composant distinct, pour les documents, qui
  tient la condition de 86-4a AC-2. La reprise de l'écran d'écriture sur un prédicat de méthode commun est **faite par
  86-3** (AC-14b : `methodeTdfn`, `tdfn-method.ts`) : 86-4b s'y branche.
- **Epic 85** (lecture seule ; fiches `85-4b-articles-factures-codes-ecran.md`, `85-5-diminutions-codees.md`,
  `85-7b-factures-fournisseur-codees-ecran.md`) : sélecteur de code sur la ligne de facture et d'article (85-4b AC-1 à
  AC-5 ; **livré**), **mécanisme des avertissements de l'écran** (85-4b AC-8 : table `invoice-warnings.ts`, retenue par pièce,
  bandeau `InvoiceWarnings.svelte`), refus `VAT_CODE_REQUIRED` en dialogue (85-4b AC-9), dialogue d'avoir = simple
  confirmation sans champ (`credit-notes` : `createCreditNote({ invoiceId, date: todayLocal() })`) et dialogue de
  solde `WriteOffDialog.svelte` sans prévisualisation de TVA (85-5 AC-11, C-5-5 ; phrases sous les `data-testid`
  `invoice-credit-note-vat-note` — `routes/(app)/invoices/[id]/+page.svelte:2487` — et `write-off-vat-note` —
  `WriteOffDialog.svelte:183`), formulaire de facture fournisseur codé, ses parts et ses totaux (85-7b AC-7 à AC-11,
  inventaire des `data-testid` à masquer : C-7b-13) ; l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 reste le message des
  années non servies (reçu).
- **Sœurs** : **86-2** (écran des activités : le sélecteur montre les codes d'activité ; section du manuel où renvoyer).

## Correspondance des critères (86-4 → 86-4b)

| Ancien AC (86-4) | Nouvel AC (86-4b) | Remarque |
|---|---|---|
| AC-22 (a) | AC-1 | avis des formulaires |
| AC-22 (b) | AC-2 | sélecteur (la règle de proposition est à 86-4a AC-9) |
| AC-22 (c), part écran | AC-3 | dialogue du solde (les champs servis sont à 86-4a AC-22) |
| AC-22 (d) | AC-4 | avertissements affichés (rendus par 86-4a AC-11, AC-13, AC-14) |
| AC-24, part écran | AC-5 | clés de l'avis, du dialogue et des raisons (86-4a AC-24 : aucun message serveur) |
| AC-25 | AC-6 | manuel FR |
| (neuf, validation P1) | AC-7 | facture fournisseur en année TDFN : totaux et lignes sans partage déductible (86-4a AC-16 à AC-18) |
| AC-1 à AC-21, AC-23, AC-26 | — | 86-4a (AC-26 devenu 86-4a AC-25) |

## Acceptance Criteria

1. **AC-1 — Avis de la méthode** (ancien AC-22 (a)). **Prédicat unique côté écran** : une fonction pure
   `parTdfn(status)` (`frontend/src/lib/features/vat-settings/tdfn-method.ts`, **fichier posé par 86-3** — AC-14b,
   C-3-26 : il porte `methodeTdfn(method)`, que 86-4b **appelle** et ne recopie pas ; 86-4b y **ajoute** `parTdfn`
   et étend `tdfn-method.test.ts`) rend `true` si et seulement si la société est assujettie à la date
   (`status.subject`), que l'année est réglée (`status.setting` non nul), que sa méthode passe `methodeTdfn`
   (`net_tax_rate` ou `flat_rate`) **et** que sa contre-prestation est `agreed` — le miroir de 86-4a AC-2 (limite écrite : prédicat recopié du serveur, comme `registrationAt`,
   `vat-code-visibility.ts:61` ; l'E2E (AC-1, test (e)) tient les deux d'accord). **Reçu** (`consideration =
   'received'`), effective, non assujetti, année non réglée, lecture du statut en vol ou en échec : `false`, donc
   aucun avis (l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 y reste, AC-4). Le composant
   `VatMethodNotice.svelte` (`features/vat-settings/`) est **présentatif** : props `status` (`VatStatusResponse |
   null`) et `kind` ; il ne lit rien seul. **Une seule lecture du statut par écran** : le formulaire de facture lui
   passe le statut que le mécanisme de 85-4b AC-3 (`getVatStatus(date)`, `vat-settings.api.ts:34`, tenu par `VatEntry`
   ou ce que l'étape 0 en a extrait) a déjà lu, le formulaire de facture fournisseur celui que 85-7b tient ; aucun
   second appel pour la même date. **Le statut passé est celui que le formulaire garde à la date de son champ**
   (`statusNow` : `InvoiceForm.svelte:777`, `SupplierInvoiceForm.svelte:396-399`, `vat.status` seulement si
   `vat.status.date` est la date du champ), **jamais `vat.status` brut** : pendant la lecture d'une nouvelle date,
   `VatEntry` garde la réponse de la date d'avant (`loadStatus` ne remet pas `status` à zéro, `vat-entry.svelte.ts:68-84`), et l'avis la suivrait. Le dialogue d'avoir (le seul à en avoir besoin : le solde n'a pas d'avis) lit le
   statut **à la date de l'avoir** par une **seconde instance de `VatEntry`** (`loadStatus(todayLocal())` à
   l'ouverture, `vat.status` passé en prop **gardé de même** sur `vat.status.date === todayLocal()` ; `vat-entry.svelte.ts:68-84`, séquence : une réponse périmée est ignorée) —
   **aucun helper neuf** (la fiche en tient déjà une, à la date de la facture, `+page.svelte:202`, qu'elle ne
   réemploie pas : autre date ; C-4b-2). **`data-testid`** de l'avis :
   `vat-method-notice-{kind}` (`vat-method-notice-sale`, `-purchase`, `-credit-note`), absent du DOM quand `parTdfn` est
   faux — c'est ce que lisent les tests et les sondes négatives. **Forme** (charte ME4, VO5) : un bandeau de ton *information*, une icône, **une phrase**, aucune action ; le
   composant `Notice` de la charte (§ 13, « à créer — en premier ») le porte **s'il est livré à l'étape 0**, sinon
   `VatMethodNotice` pose elle-même ce bandeau avec les jetons existants (comme `SupplierInvoiceNotice.svelte`), à
   remplacer par `Notice` quand il existera ; `role="note"`. **Textes** (une clé par `kind`, la méthode nommée par
   `vatMethodLabel`, `lib/shared/utils/vat-method-label.ts:31`, jamais recopiée ; **aucun taux chiffré dans l'avis**,
   C-0-21 ; **la méthode vient après deux-points, jamais dans le fil de la phrase** : son libellé est un groupe nominal
   capitalisé, d'accord et de casse différents dans les quatre langues) : `sale` (formulaire de facture) « Méthode de
   l'année : { $method }. La facture affiche le taux légal ; elle se comptabilise TVA comprise, sans ligne de TVA dans
   l'écriture. » ; `purchase` (facture fournisseur) « Méthode de l'année : { $method }. Aucun impôt préalable ; la TVA
   facturée entre dans la charge. » ; `credit-note` (dialogue d'avoir) « Méthode de l'année : { $method }. L'avoir
   reprend la vente TVA comprise, sans ligne de TVA. » — ce dernier **seulement si** `parTdfn` est vrai à la date de l'avoir (celle qu'envoie le dialogue, `todayLocal()`) **et** que la fiche de la
   facture porte `saleForm === "tdfn"` (86-4a AC-22, cas (a) de AC-13) : pour un cas (b) ou (c) (vente d'une autre
   forme que la date), l'écriture n'est pas celle que dirait l'avis — aucun avis, et l'avertissement
   `sale_method_differs` suit la création (AC-4). L'avis d'avoir **s'ajoute** à la phrase que 85-5 AC-11 (a) pose dans
   ce dialogue sous `data-testid="invoice-credit-note-vat-note"` (clé `credit-notes-confirm-vat-note`, « L'avoir reprend
   la vente à l'identique, codes et taux compris, quand la facture est codée et que la date le permet ; sinon il
   s'écrit sans code, et Kesh le signale après l'émission quand c'est à vérifier. », `+page.svelte:2487-2492` ; vraie
   dans tous les cas, 85-5 C-5-15), sans la remplacer : l'avis se place **sous** elle, sous son propre
   `data-testid`, au cas (a) les deux sont vraies (codes recopiés, TVA comprise). **Le dialogue de solde n'a pas d'avis** : son texte est celui de
   l'AC-3. Date lue : `invoices.date` du formulaire (réactive à son changement), `invoice_date` du formulaire
   fournisseur.
2. **AC-2 — Sélecteur** (ancien AC-22 (b)). Le sélecteur de code de la ligne (composant unique de l'Epic 81/82, ligne
   de facture et d'article de 85-4b, qui ne le modifie pas au-delà de ses extensions) **offre** les codes d'activité à
   une date en TDFN (le filtre de méthode est celui du sélecteur, `offerts` de `optionsDuSelecteur`,
   `vat-code-select.ts:223-230`, qui lit aussi `codeOffertALaMethode`, `:141-143` : le code « sans impôt préalable » de
   85-8a2 n'y est ni offert ni proposé en TDFN ; le libellé d'un code d'activité est celui de 86-2 AC-11) et **place** la proposition
   du serveur (86-4a AC-9 : équivalence de méthode aux rangs « article » et « compte ») avec la provenance que le
   serveur rend (`source = "article"` pour le rang « article » traduit, 86-4a AC-9 et son test 6 ; texte « Selon l'article : { $label } »
   de 85-4b, inchangé : le libellé nommé est celui du code d'activité). **Aucune seconde règle de proposition côté
   écran**, aucune équivalence lue côté écran. La condition de placement de 85-4b AC-4 (taux du code à la date égal au
   taux de la ligne) joue sans changement : le code d'activité porte la catégorie de taux — donc le taux légal — du code
   de vente dont il est l'équivalent (86-4a AC-6). Tests (Vitest, réponse de proposition simulée) : date en TDFN,
   proposition `source = "article"` portant un code d'activité → placé, libellé de 86-2 visible ; date effective →
   aucun code d'activité offert dans les groupes ni dans « Autres codes… ». Tout test qui fige un libellé fr-CH du
   sélecteur portant un taux écrit l'espace ordinaire (« 8,1 % », C-0-27 ; l'insécable de C-0-21 et C-0-24 est abandonnée).
3. **AC-3 — Dialogue du solde** (ancien AC-22 (c), part écran ; C-4-13). `WriteOffDialog.svelte`
   (`features/invoices/`) gagne deux props facultatives, `saleForm` (`"tdfn" | "separate_vat" | null`) et
   `saleHasActivityCode` (`boolean | null`), que la fiche de la facture (`routes/(app)/invoices/[id]/+page.svelte`) lui
   passe depuis la réponse de la facture validée (86-4a AC-22). **La phrase unique que 85-5 AC-11 (b) pose dans le
   dialogue** (clé `invoices-write-off-vat-note` : « La TVA corrigée reprend le code TVA de chaque ligne de la facture ;
   quand ce n'est pas possible, le solde s'écrit sans code et Kesh le signale après l'enregistrement si c'est à
   vérifier. » — 85-5 ne calcule aucune ventilation à l'écran, C-5-5) est **remplacée**, à la même place, sous le même
   `data-testid` **`write-off-vat-note`** (`WriteOffDialog.svelte:183`) et aux **mêmes conditions d'affichage** (déjà
   lues : `nature !== null && natureCorrigeLaTva(nature)`, `WriteOffDialog.svelte:180`, miroir de `corrects_vat`
   — escompte et perte ; 86-4a AC-14 ne ventile que celles-là), par « Aucune ligne de TVA : la vente a été comptabilisée TVA comprise, le solde l'est de même. »
   **quand `saleForm === "tdfn"` et `saleHasActivityCode === true`** (cas (a) et (c) de 86-4a AC-13 et AC-15) ;
   *(Annoté le 2026-12-23, passe ciblée P2 : écart retenu, C-4b-19 — la phrase suit `saleForm === "tdfn" && saleVatIncluded === true`, la même condition que
   l'aide ; une vente en TDFN taxée sans code d'activité prend la phrase « Aucune ligne de TVA… ».)*
   sinon (vente à TVA séparée, vente en TDFN sans code d'activité, champs absents — ancien serveur ou brouillon) la
   phrase de 85-5, inchangée. La clé de la phrase neuve est
   `invoices-write-off-vat-note-tdfn` (la clé de 85-5 reste pour l'autre branche). **L'aide de chaque nature**
   (`writeOffNatureHelp`, `write-off.ts:47-53`, « La TVA due est corrigée au prorata des taux de la facture. » pour
   l'escompte et la perte) est **fausse quand la vente est TVA comprise** : elle prend un second paramètre, `venteSansLigneDeTva`
   (**`saleVatIncluded === true`**, champ de 86-4c AC-20, troisième prop facultative de `WriteOffDialog` ; règle de
   l'**AC-10**, qui remplace le booléen de la phrase écrit ici jusqu'au 2026-12-19 ; **jamais** le prédicat de
   date `parTdfn(status)` de l'AC-1, dont il ne porte pas le nom), et dit alors « L'écart diminue la contre-prestation ; aucune ligne de TVA. »
   (clé `invoices-write-off-help-tdfn`, C-4b-10) ; frais bancaires et reste d'arrondi gardent « Sans correction de
   TVA. ». La phrase ne dit **pas** « aucune correction de TVA » : au cas (a), le
   solde est une diminution de la contre-prestation (art. 41 LTVA, `droit-tva.md` § 7.2) que 86-4a AC-14 code à l'activité
   de la vente et que le décompte TDFN compte ; seul le cas (c) ne l'y compte pas, et l'avertissement `sale_method_differs`
   le dit après le geste (C-4b-8). **L'écran ne déduit jamais la forme de la date de la facture ni de celle du solde** et
   ne relit pas l'écriture. Le dialogue ne calcule aucune TVA.
   *(Annoté le 2026-12-23, passe ciblée P2 : écart retenu, C-4b-19 — pour cette vente, la phrase est « Aucune ligne de TVA… », non celle de 85-5, qui y est
   fausse : le solde s'écrit sans ligne de TVA corrigée.)*
   **Vente en TDFN taxée sans code d'activité** (écriture antérieure au correctif de 86-4c, code importé ou restauré :
   `saleForm = "tdfn"`, `saleHasActivityCode = false`, `saleVatIncluded = true`) : la **phrase** garde celle de 85-5
   (exacte : le solde « s'écrit sans code et Kesh le signale ») — sa condition `saleForm === "tdfn" &&
   saleHasActivityCode === true` ne change pas ; l'**aide** de l'escompte et de la perte dit « L'écart diminue la
   contre-prestation ; aucune ligne de TVA. » (AC-10). *(La limite écrite ici par la passe P9 — aide inexacte pour cette
   vente, faute de champ — est levée par 86-4c AC-20 et l'AC-10, renvoi AC-z de 86-4c.)*
4. **AC-4 — Avertissements et refus** (ancien AC-22 (d)). Les avertissements rendus par 86-4a et 86-3
   (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`, `VAT_DOCUMENT_NOT_CODED`) passent par **le mécanisme de
   85-4b AC-8** (`features/invoices/invoice-warnings.ts` : table `code → clé + gabarit`, un code inconnu s'affiche par
   son code et ses `details` ; `invoice-warnings.svelte.ts` : retenue par clé de pièce `invoice:<id>`,
   `credit-note:<id>`, rétention de la réponse de la validation avant la relecture ; bandeau `InvoiceWarnings.svelte`) —
   **aucun mécanisme, aucun composant d'affichage neuf** (relus à la reprise : `invoice-warnings.ts`,
   tables `INVOICE_WARNING_LABELS`, `UNCOUNTED_LINE_LABELS`, `NOT_CODED_REASON_LABELS`, fonction `texteDAvertissement` ;
   `InvoiceWarnings.svelte`, clés `invoices-warning-…` et `invoices-not-coded-…`). Entrées **neuves de la table** : (i) `VAT_NET_RATE_MISSING` et
   `VAT_NET_RATE_METHOD_MISMATCH` : le texte vient de `vatWarningText` (`vat-entry-warnings.ts`, 86-3 AC-13 : un
   seul site de texte, **aucun second libellé**) ; si la forme de l'avertissement d'un document (`details`) ne
   convient pas à ses paramètres (rang de ligne, `activityId`), l'adaptateur les traduit et c'est tout (l'étape 0 lit la forme rendue par 86-4a AC-11) ; **ces deux codes ne
   s'écrivent pas dans `INVOICE_WARNING_LABELS`** (leur texte n'est pas un gabarit de cette table : un seul site de
   texte, `vatWarningText`) : `texteDAvertissement` les route vers l'adaptateur par un `if` avant la recherche de la
   table, comme il le fait déjà pour `VAT_DOCUMENT_NOT_CODED`, sans toucher aux gardes de forme de `i18n-keys.test.ts`. **Rang de ligne** (C-4b-7) : 86-4a relit ces avertissements de
   l'écriture (86-4a AC-11), dont le `line` est le rang d'une ligne **d'écriture** (créance et arrondi compris) et qui est
   **un par groupe** (86-3 C-3-3) ; or une ligne de base d'écriture réunit **toutes** les lignes du document de même
   (compte, code) (86-4a AC-4) : le rang d'écriture ne désigne aucune ligne du document, et « la ligne du document » n'est
   pas définie quand plusieurs lignes partagent le code. **C'est 86-4a qui convertit** (86-4a AC-11, C-4a-8) : le `line`
   qu'elle rend n'est plus le rang d'écriture mais la **position de document** — facture : règle de 85-4a AC-6 (la plus
   petite position des lignes chiffrées de la facture dont le code est celui du groupe, donc la première) ; avoir : la
   même règle sur les lignes de l'avoir. L'adaptateur de la table recopie ce `line` **tel quel** dans le
   `VatEntryWarning` qu'il passe à `vatWarningSegments(w, [], parId, peutAllerAuxActivites(authState.currentUser?.role))`
   (`parId` : le résolveur de 86-3 AC-13 quand le magasin des activités est chargé, omis sinon). **Règle VO7** (86-3
   AC-14, Q-3-7 ; reprise de la revue d'intégration de 86-3, MEDIUM-2) : le **quatrième argument est obligatoire** —
   omis, il vaut `false` et l'Administrateur lirait « demandez à l'administrateur… ». L'Administrateur lit le chemin
   *Paramètres → TVA → Activités*, ses trois noms **liés** (`/settings`, `/settings/vat`, `/settings/vat#vat-activities`) ;
   les autres rôles lisent « demandez à l'administrateur de saisir le taux net de l'activité », sans lien. Le bandeau
   `InvoiceWarnings.svelte` rend ces deux codes **par morceaux** (`{#each segments}`, `<a href>` pour un morceau qui
   porte `href`), comme `VatAcceptWarnings.svelte` et la liste de l'assistant (`VatAssistant.svelte`) — même composant,
   aucun neuf ; une notification (toast), qui n'a pas de lien, passe par `vatWarningText` avec le même quatrième
   argument (chemin en texte), comme `JournalEntryForm.svelte` et la page de l'écriture. Mêmes gabarits que la saisie
   (`vatWarningSegments` réemploie `vatWarningText`) : aucun second libellé. `sentIndexes` vide, donc la branche
   `index === null` de
   `vat-entry-warnings.ts:43-47` affiche la position telle quelle ; l'écran ne décale, ne retraduit ni ne recalcule aucun
   rang, et ne reconstruit aucune correspondance. **Solde** (aucune ligne propre) : la ligne nommée est la position de la
   **facture soldée** (même règle de 85-4a AC-6, sur les lignes de la facture), sur la fiche de laquelle le geste se fait ;
   le registre l'a arbitré (**C-0-25**) : 86-4a rend `line` pour le solde (AC-11, sa fiche suit l'arbitrage) et l'écran le
   recopie comme pour la facture. Garde d'étape 0 : si l'avertissement de taux net d'un solde arrive pourtant sans `line`
   (86-4a non alignée), son entrée attend (dépendance bloquante pour le solde seul, § Dépendances), à dire au Change Log ;
   aucun texte sans ligne n'est inventé (un second libellé est exclu). L'activité est
   nommée par le résolveur de 86-3 AC-13 quand le magasin des activités est chargé ; sur la fiche de la facture, où
   aucun sélecteur ne l'a chargé, le repli « l'activité de ce code » vaut, sans chargement neuf ; (ii) les **deux raisons neuves** de `VAT_DOCUMENT_NOT_CODED`
   rendues **par l'écran** à partir de `details.reason`, une phrase chacune, comme 85-4b AC-8 le fait pour ses
   raisons : `sale_method_differs` (« La vente d'origine n'a pas la forme de l'année de ce document : l'écriture la
   contre-passe sans code, et cette diminution n'est pas comptée au décompte de sa date. », avec `details.saleForm`
   pour nommer la forme) et `expense_nature_account` (« Le compte de nature est un compte de charge : la ligne de
   nature s'écrit sans code et la diminution n'est pas comptée au décompte. ») ; **les raisons `net_tax_rate` et `flat_rate` sont retirées** de
   `NOT_CODED_REASON_LABELS` (`invoice-warnings.ts`, entrées `net_tax_rate` et `flat_rate`) avec leurs clés
   `invoices-not-coded-net-tax-rate` et `invoices-not-coded-flat-rate` des quatre catalogues : 86-4a ne les rend plus
   (86-4a AC-2 et AC-23 : TDFN et taux forfaitaire convenus sont servis ; en reçu la raison est `received`). `received`
   **reste telle quelle** (elle vaut pour le reçu, y compris TDFN ou forfait en reçu ; 87-1b la retirera) ; les autres
   raisons de l'Epic 85 (`origin_not_coded`, `code_unusable`, `purchase_code_on_sale`, `untaxed_part`) aussi. Un `details.reason`
   retiré qui arriverait d'un serveur plus ancien s'affiche par son jeton brut (`invoices-not-coded-unknown-reason`,
   rien ne se perd). **Tests existants à adapter avec le retrait** (relus le 2026-12-17) : `invoice-warnings.test.ts:133`
   (boucle sur `net_tax_rate`, `flat_rate`, `received` → `received` seule), `:141-150` (liste close des clés de
   `NOT_CODED_REASON_LABELS` : retirer les deux, ajouter `sale_method_differs` et `expense_nature_account`), `:294` et
   `:310` (pièces fournisseur à `uncountedLines` portant `reason: 'net_tax_rate'` / `'flat_rate'` → `received`, la phrase
   attendue suivant) ; `i18n-keys.test.ts:1902-1903` (suffixes `net-tax-rate`, `flat-rate` de la section
   `'invoices-not-coded-'`). `diminutions-textes.test.ts` n'énumère pas ces deux clés (il ne gagne que les clés neuves de
   l'AC-5). Le refus `VAT_CODE_REQUIRED` d'une ligne de vente sans code
   à une date en TDFN (86-4a, C-4-4) se rend par le dialogue existant de 85-4b AC-9 (lignes nommées, code proposé,
   « Modifier la facture ») : aucun écran neuf, le code proposé nommé est le code d'activité.
5. **AC-5 — i18n de l'écran** (ancien AC-24, part écran). Quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`),
   bloc propre à la story (86-4b), **préfixes imposés par `lint-i18n-ownership`** (le premier segment = le dossier) : les
   trois textes de l'avis `vat-settings-method-notice-{sale,purchase,credit-note}` (`features/vat-settings/`) ; la phrase du
   dialogue de solde `invoices-write-off-…` (`features/invoices/`) ; les phrases des deux raisons neuves (`invoices-not-coded-sale-method-differs`, `invoices-not-coded-expense-nature-account` :
   préfixe `invoices-not-coded-` de 85-4b, liste close des suffixes de `i18n-keys.test.ts`, section `'invoices-not-coded-'`,
   à mettre à jour avec le retrait des deux raisons de l'AC-4) ; les clés de l'aide neuve du dialogue de solde ; les textes
   de l'AC-7 `supplier-invoices-…` (`features/supplier-invoices/`). **Décidé : les raisons sont rendues par l'écran** (AC-4
   (ii)), les clés sont donc de cette fiche : **aucun message serveur** n'existe pour ces raisons (86-4a AC-24, reprise du
   2026-12-17 : la réponse ne porte que `details.reason`, le texte est la clé d'écran `invoices-not-coded-<raison>`). `sitesTotal`
   de `i18n-keys.test.ts` **recompté** depuis la source (5340 à la reprise, 2026-12-17 : valeur de départ, jamais recopiée) ; la garde
   `diminutions-textes.test.ts` (clés du dialogue de l'avoir et du solde) suit les clés neuves ; `npm run lint-i18n-ownership` vert ; cardinalité des tables
   littérales (`VAT_METHOD_LABELS` n'est pas modifié).
6. **AC-6 — Manuel FR** (ancien AC-25 ; `.tex` seul, aucun PDF) : `chapitres/utilisateur/facturation.tex`,
   sous-section neuve `\subsection{Facturer en TDFN ou au taux forfaitaire}\label{sec:facturer-tdfn}` après « Valider
   une facture » (`:339`) : taux légal affiché, écriture TVA comprise sans ligne de TVA, code d'activité proposé,
   ligne sans code refusée, avoir et solde (diminutions au débit, code de la vente), avoir ou solde dont la vente est
   d'une autre forme (contre-passation sans code, avertissement, règle à confirmer, Q-4-2), documents déjà validés
   inchangés ; `factures-fournisseurs-et-paiements.tex`, « Saisir une facture fournisseur » (`:10`, et « Le code TVA des lignes », `:171`) : aucun impôt
   préalable, TVA facturée dans la charge, TVA d'importation en charge, acquisition sans écriture de TVA (Q-4-5) ;
   renvoi au chapitre TVA (`rapports-comptables.tex`, `\ref{sec:activites-tva}`, section des activités écrite par
   86-2 AC-17). **Taux écrits « 8,1 % »** (virgule, espace : `8,1~\%` au `.tex`, la forme déjà employée au manuel FR et par 86-2, 86-3, 86-5b), jamais « 8.1 % » (C-0-21). **Phrases de l'Epic 85 que 86-4a rend fausses** (relues le 2026-12-17, à
   corriger dans ce même lot, lignes à relire à l'étape 0) : `facturation.tex:288` (avertissement « année pas encore comptée
   par ce décompte (taux de la dette fiscale nette, taux forfaitaire, contre-prestations reçues) » : ne reste que le
   reçu), `:371` (« l'écriture reste celle d'avant, sans code » en TDFN ou taux forfaitaire), `:1015` (solde) et `:1270`
   (avoir : « année … au taux de la dette fiscale nette, au taux forfaitaire »), `factures-fournisseurs-et-paiements.tex:197`
   et `:233` (« pour une année que le décompte ne compte pas encore, … s'écrit comme une charge ordinaire »). Tout
   compteur de ces fichiers recompté. Le manuel décrit ce que 86-4a écrit (vérifié contre son code et ses tests, non
   contre cette fiche seule). Aucune figure commitée n'est exigée (captures hors dépôt) ; si l'étape 0 produit des
   figures de l'E2E comme 85-4b AC-15 (`KESH_E2E_CAPTURES_DIR`), elles sont référencées sans PDF.
7. **AC-7 — Facture fournisseur en année TDFN** (neuf, validation P1 ; réécrit à la reprise de l'Epic 85 ;
   86-4a AC-16 à AC-18). 86-4a écrit toute la pièce en charge au montant brut, **sans impôt préalable ni part non
   déductible scindée** ; le formulaire et la fiche de 85-7b, eux, montrent la part déductible, la part portée à la
   charge, et pour une acquisition « dû et déduit » (85-7b AC-7, AC-8, AC-10, AC-11) : sans règle ici, l'écran dirait le
   contraire de l'écriture. À une date où `parTdfn` est vrai (AC-1), **les éléments de l'inventaire clos de 85-7b
   C-7b-13 sont masqués** (aucun calcul neuf, aucune table de vecteurs touchée, aucun masque recopié : on vise les
   `data-testid` de l'inventaire) :

   | Écran (fichier) | `data-testid` masqué | Ce qu'il devient en TDFN |
   |---|---|---|
   | ligne du formulaire (`SupplierInvoiceLine.svelte:421-452`) | `supplier-line-deductible`, `supplier-line-non-deductible` | absents |
   | ligne d'acquisition (id., `:433` et `:256`) | `supplier-line-acquisition-tax`, `supplier-line-acquisition-rate` | absents |
   | ligne d'acquisition (id.) | `supplier-line-acquisition-note` | « Acquisition à l'étranger : aucune écriture de TVA dans cette méthode (traitement au décompte à confirmer, Q-4-5). » (même élément, même `data-testid`) |
   | ligne de TVA seule (id., `:355-367`) | `supplier-line-vat-only-note` | « La TVA d'importation payée entre dans la charge. » (réécrit en entier : l'aide « il ne reçoit que la part non déductible » et la phrase des années non comptées tombent) |
   | totaux du formulaire (`SupplierInvoiceForm.svelte:1565-1612`) | `supplier-total-deductible`, `supplier-total-non-deductible`, `supplier-total-acquisition-tax` | absents |
   | fiche, lignes (`routes/(app)/supplier-invoices/[id]/+page.svelte:1337-1349`) | `supplier-line-non-deductible`, `supplier-line-acquisition-tax` | absents |
   | fiche, totaux (id., `:1368-1393`) | les trois `supplier-total-*` ci-dessus | absents |

   **Restent** (valables en toute méthode, 85-7b C-7b-13) : `supplier-total-net`, `supplier-total-vat` (la **TVA
   facturée, marquée « informative »** : clé neuve, un seul élément, en TDFN seulement), `supplier-total-gross` (le
   **brut**, dont le libellé devient **« Charge (brut) »** à la place de « Total TTC des lignes : »
   — `supplier-invoices-sum-ttc`, `SupplierInvoiceForm.svelte:1610` — au formulaire, et de l'en-tête de la colonne
   brute à la fiche, « Brut », `supplier-invoices-detail-col-gross`, `+page.svelte:1300` ; une clé neuve pour « Charge (brut) »,
   les deux clés existantes inchangées hors TDFN), net, TVA facturée et brut de chaque ligne. Les valeurs sont celles que le miroir de 85-7b
   (`purchase-totals.ts`) rend au formulaire et que le serveur rend à la fiche (`lineNet`, `lineVat`, `lineGross`) :
   **aucun calcul neuf**. **Sur la fiche, le prédicat est lu à la date de la pièce** (`vat.status`, tenu par la fiche,
   `+page.svelte:124-133`, gardé sur `status.date === invoice.invoiceDate` comme le `statusNow` du formulaire,
   `SupplierInvoiceForm.svelte:396-399`) :
   une pièce validée avant 86-4a dans une année en TDFN (écrite comme charge ordinaire, `VAT_DOCUMENT_NOT_CODED`)
   se lit alors comme la pièce neuve, ses montants (`deductibleVat` nuls ou non) n'étant pas montrés. Une ligne sans code est
   admise (86-4a AC-17) : aucune colonne *Code* obligatoire n'est signalée ; le code « sans impôt préalable » n'est ni
   offert ni proposé en TDFN (85-8a2, `codeOffertALaMethode`), et `SupplierInvoiceTotal.svelte` (le TTC et son
   avertissement sous le centime) **n'est pas touché**. Hors `parTdfn`, formulaire et fiche sont ceux de 85-7b,
   inchangés. Tests Vitest (`SupplierInvoiceForm.vat.test.ts`, `supplier-invoice-vat-page.test.ts`, test de ligne) :
   mêmes entrées, date effective puis date en TDFN → chaque `data-testid` du tableau présent, puis absent (chacun
   sa ligne) ; le brut identique dans les deux cas ; une société non assujettie et le reçu → comme l'effective.
8. **AC-8 — Le refus « code sans activité » à la validation** (ajouté le 2026-12-19 par l'orchestrateur : renvoi de
   86-4c, AC-2, AC-5, AC-6, C-4c-5, texte de sa section « Renvoi à 86-4b », approuvé). 86-4c refuse à la validation
   d'une facture datée d'une année en TDFN ou au taux forfaitaire (convenu) une ligne dont le code est une vente
   imposable sans activité : `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode, reason:
   "activity_missing" }`. Dans le dialogue de validation de la fiche de facture
   (`routes/(app)/invoices/[id]/+page.svelte`, gestion d'erreur relue le 2026-12-19 à `:736-772` ;
   `REFUS_DE_LIGNE_A_LA_VALIDATION`, `:244-251`, contient déjà ce code : le numéro et la description de la ligne restent
   affichés par `validateRefusedLine`, inchangé), un tel refus **dont `details.reason === "activity_missing"`** se rend
   **selon le rôle** (charte VO7, décision du mainteneur sur Q-3-7 : « un rôle ne voit pas ce qu'il ne peut faire ») :
   - **Administrateur** (`authState.currentUser?.role === 'Admin'`, comme la branche `CONFIGURATION_REQUIRED`,
     `:761-768`) : une phrase qui nomme le code (`details.vatCode`) et donne le chemin à **noms cliquables**
     — *Paramètres* → `/settings`, *Codes TVA* → `/settings/vat-codes` (chemin de l'écran d'aujourd'hui, C-4c-4 de
     86-4c, approuvé par l'orchestrateur ; relu à l'étape 0 : si 86-2 a rangé les codes sous un onglet *TVA*, le chemin
     et les liens suivent l'écran) —, et « ou choisissez un code d'activité » ;
   - **autres rôles** : « Demandez à l'administrateur de donner une activité au code « { $code } ». », sans chemin ni
     lien ;
   - **la notification** (`notifyError`) reprend la phrase du rôle, **sans lien** (texte seul, comme les avertissements
     de saisie de 86-3 AC-14).
   Un refus `VAT_CODE_NOT_VALID_FOR_METHOD` **sans** cette raison ni celle de l'AC-9 (le rang 4 au sens strict, ou une
   raison inconnue) garde l'affichage d'aujourd'hui (`err.message`). Le `err.message` du serveur (clé `error-vat-line-code-without-activity` de 86-4c, qui
   dit « Un administrateur… ») n'est plus affiché pour ce cas : l'écran le remplace par la phrase du rôle. Un
   `details.vatCode` absent (serveur plus ancien) → repli sur `err.message`, rien ne se perd. **Clés neuves** en quatre
   locales, préfixe `invoices-` (dossier de la route ; `lint-i18n-ownership`), par exemple
   `invoices-validate-activity-missing-admin` (avec `{ $code }` et les noms des deux liens, rendus par le composant de
   lien existant, aucune clé ne porte d'URL ni de balise) et `invoices-validate-activity-missing-other` (`{ $code }`) ;
   noms d'écran de chaque locale relus dans les catalogues (« Paramètres », « Codes TVA », jamais inventés) ;
   `sitesTotal` recompté (AC-5). **Rendu** (relu le 2026-12-19) : `validateError` (`:285`) est une chaîne affichée en texte au dialogue (`:2252-2257`) et
   passée à `notifyError` (`:771`) ; la phrase du rôle y entre telle quelle (texte seul, pour la notification et le repli),
   et l'Administrateur obtient en plus, **à la place** de ce paragraphe, un bloc à liens alimenté par un état dédié
   (code nommé) : l'écran ne met jamais de balise dans `validateError`. Le rôle se lit par `isAdmin` (`:136`), le même
   dérivé que le reste de la page ; `/settings/vat-codes` redirige tout autre rôle (`+page.ts`, C-1-14) : c'est la raison
   du texte sans lien des autres rôles. **Composant** : le lien cliquable réemploie le motif de 86-3 AC-13 (chemin à noms
   cliquables de la liste de l'assistant) s'il est livré, sinon `<a href>` simple ; aucun composant neuf (C-4b-6). Rien
   ne change au formulaire de facture ni au sélecteur (le filtre de la proposition et du sélecteur est à 86-3, AC-3b,
   décision Q-4c-3). La raison `option_not_allowed` a son propre rendu (AC-9). **Tests Vitest** (test de la fiche de facture, ou fonction pure extraite si la page n'est pas
   testable en l'état — choix au Change Log) : Administrateur → la phrase, le code nommé, deux liens aux `href`
   `/settings` et `/settings/vat-codes` ; Comptable → « Demandez à l'administrateur… », le code nommé, **aucun lien** ;
   notification des deux rôles sans lien ; `reason` autre ou absente → `err.message` (sonde négative) ; `vatCode`
   absent → `err.message`. **Capture** des deux rôles (dialogue). **E2E** : cas (f) de `invoice-tdfn.spec.ts` (Tests
   prescrits). **Manuel** : une phrase dans la sous-section `sec:facturer-tdfn` (AC-6) — « une ligne dont le code de
   vente n'a pas d'activité est refusée à la validation ; l'administrateur donne une activité au code dans
   *Paramètres → Codes TVA*, ou la ligne prend un code d'activité ».
9. **AC-9 — Le refus de l'option à la validation** (ajouté le 2026-12-19 : renvoi **AC-y** de 86-4c, AC-16 ; sur le
   modèle de l'AC-8). 86-4c refuse à la validation d'une facture datée d'une année en TDFN ou au taux forfaitaire
   (convenu) une ligne chiffrée dont le code est une vente au chiffre de l'option (art. 77 al. 2 OTVA pour la TDFN ; au taux forfaitaire par décision, à confirmer, C-4c-10) : `400
   VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode, reason: "option_not_allowed" }`. Dans le même
   dialogue de validation de la fiche de facture (même gestion d'erreur que l'AC-8, `+page.svelte:736-772` ; le numéro
   et la description de la ligne restent ceux de `validateRefusedLine`, le code figurant déjà dans
   `REFUS_DE_LIGNE_A_LA_VALIDATION`), un tel refus **dont `details.reason === "option_not_allowed"`** se rend par **une
   phrase d'écran qui nomme le code et donne le remède** : « Le code TVA « { $code } » est une vente imposée par option,
   qui n'est pas possible sous la méthode de l'année ; choisissez un code sans option. » — **la même pour tous les
   rôles**, **sans lien ni chemin** : le remède (changer le code de la ligne) est à la portée de qui saisit la facture,
   aucun réglage n'est à faire (C-4b-11). La phrase entre telle quelle dans `validateError` (texte seul) et la
   notification (`notifyError`) la reprend ; aucun bloc à liens, aucun état dédié. `details.vatCode` absent (serveur plus
   ancien) → repli sur `err.message`, rien ne se perd. **Après la réinstallation du jeu suisse** (86-4c AC-18), la
   même ligne est refusée par le rang 4 générique, **sans `reason`** : `err.message`, par la sonde « `reason` absente »
   ci-dessous (86-4c AC-16). **Clé neuve** en quatre locales, préfixe `invoices-` (AC-8 :
   dossier de la route), par exemple `invoices-validate-option-not-allowed` (`{ $code }`), traductions sur le même
   patron, aucune URL ni balise ; `sitesTotal` recompté (AC-5). La phrase dit « la méthode de l'année » et non la TDFN
   seule : le refus vaut aussi au taux forfaitaire (86-4c C-4c-10) — c'est pourquoi l'écran n'affiche pas le message
   du serveur (`error-vat-line-option-not-allowed`, qui ne nomme que la TDFN). **Tests Vitest** (même site que l'AC-8 :
   test de la fiche ou fonction pure extraite) : Administrateur et Comptable → la même phrase, le code nommé, **aucun
   lien** ; notification identique ; `vatCode` absent → `err.message` ; `reason: "activity_missing"` → rendu de l'AC-8
   (non-régression) ; `reason` absente → `err.message`. **Capture** du dialogue (un rôle suffit, le rendu étant
   unique). **E2E** : cas (g) de `invoice-tdfn.spec.ts` (Tests prescrits). **Manuel** : une phrase dans
   `sec:facturer-tdfn` (AC-6) — « une ligne au code de vente imposée par option est refusée à la validation : l'option
   n'est pas possible sous cette méthode ; la ligne prend un code sans option » ; la règle et le geste de
   réinstallation du jeu suisse sont au chapitre TVA (86-4c AC-19), où la phrase renvoie.
10. **AC-10 — L'aide de chaque nature du solde lit `saleVatIncluded`** (ajouté le 2026-12-19 : renvoi **AC-z** de
   86-4c, AC-20 ; lève la limite que la passe P9 avait écrite à l'AC-3). `WriteOffDialog.svelte` gagne une troisième
   prop facultative, **`saleVatIncluded`** (`boolean | null`), passée par la fiche de la facture depuis la réponse de
   la facture validée (86-4c AC-20 : même présence que `saleForm`, absent d'un brouillon) ; `writeOffNatureHelp`
   (`write-off.ts:47-53`) reçoit `venteSansLigneDeTva = saleVatIncluded === true` — **et non plus** `saleForm ===
   "tdfn" && saleHasActivityCode === true`. L'escompte et la perte disent alors « L'écart diminue la
   contre-prestation ; aucune ligne de TVA. » (clé `invoices-write-off-help-tdfn`, inchangée) ; frais bancaires et reste
   d'arrondi gardent « Sans correction de TVA. ». Effet : une vente TDFN **taxée sans code d'activité** (code importé ou
   restauré) reçoit l'aide juste — 86-4c écrit son solde TVA comprise, sans ligne de TVA corrigée. **La phrase**
   *(Annoté le 2026-12-23, passe ciblée P2 : écart retenu, C-4b-19 — la phrase ne garde pas la condition de l'AC-3 : elle suit celle de l'aide ; au cas
   « taxée sans activité » ci-dessous, la phrase attendue est « Aucune ligne de TVA… », non celle de 85-5.)*
   `write-off-vat-note` **garde sa condition** de l'AC-3 (`saleHasActivityCode`), et l'écran ne déduit toujours rien de
   la date. `saleVatIncluded` absent ou `null` → l'aide de 85-5 (« La TVA due est corrigée… »). Aucune clé neuve.
   **Tests Vitest** (`write-off.test.ts` et `WriteOffDialog.test.ts` étendus), les trois cas : vente à code d'activité
   (`saleVatIncluded = true`, `saleHasActivityCode = true`) → aide « L'écart diminue… » et phrase « Aucune ligne de
   TVA… » ; vente **taxée sans activité** (`saleForm = "tdfn"`, `saleHasActivityCode = false`, `saleVatIncluded = true`)
   → aide « L'écart diminue… », **phrase de 85-5** ; vente aux **exportations seules** (`saleForm = "tdfn"`,
   `saleHasActivityCode = false`, `saleVatIncluded = false`) → aide de 85-5 et phrase de 85-5 ; prop absente → aide de 85-5. **Capture** du dialogue
   de solde de la vente taxée sans activité (aide de l'escompte visible).

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle)** : 86-4a est fusionnée dans la branche de l'epic et sa revue de code est close ;
  lire ce qu'ont livré 86-4a et 86-4c (champs `saleForm`, `saleHasActivityCode`, `saleVatIncluded`, refus
  `activity_missing` et `option_not_allowed`, enveloppe des avertissements, textes des
  refus), 85-4b (sélecteur, affichage des avertissements), 85-5 (dialogues d'avoir et de solde, composants extraits ou
  non de `routes/(app)/invoices/[id]/+page.svelte`), 85-7b (formulaire de facture fournisseur), 86-2 (sélecteur et
  codes d'activité, section du manuel) ; citer au Change Log les lignes lues ; **lire la charte d'interface** (`git show
  origin/main:_bmad-output/planning-artifacts/charte-interface.md` et `…-ecarts.md` : ME4 bandeau, ME6 aucun code technique,
  VO1 à VO6, § 13 composants communs) et dire si `Notice` est livré.
- [x] **T1 — Frontend, tests d'abord** (AC-1 à AC-5, AC-7) : `tdfn-method.ts` (`parTdfn` ajouté au fichier de 86-3, qui appelle `methodeTdfn`) et `tdfn-method.test.ts` (étendu) ;
  `VatMethodNotice.svelte` et son test Vitest ; aucun helper de statut (seconde instance de `VatEntry` pour la date de l'avoir) ; branchement dans
  `components/invoices/InvoiceForm.svelte` (statut déjà tenu par 85-4b, gardé à la date du champ : `statusNow`, AC-1), le dialogue d'avoir et de solde
  (`routes/(app)/invoices/[id]/+page.svelte`, où 85-5 les a laissés ; `WriteOffDialog.svelte` : props
  `saleForm`, `saleHasActivityCode`, `saleVatIncluded` (AC-10), aide des natures `write-off.ts`), `features/supplier-invoices/SupplierInvoiceForm.svelte`,
  `SupplierInvoiceLine.svelte` et la fiche `routes/(app)/supplier-invoices/[id]/+page.svelte` (AC-7 ;
  `SupplierInvoiceTotal.svelte` n'est pas touché) ; entrées de la table `invoice-warnings.ts` (AC-4) ; rendu par rôle du refus
  `activity_missing` dans le dialogue de validation de la fiche de facture (AC-8, temps A) et rendu du refus
  `option_not_allowed` (AC-9, temps A) ; prop `saleVatIncluded` de `WriteOffDialog` et aide des natures (AC-10, temps
  B, avec l'AC-3). Catalogues quatre locales,
  `sitesTotal` recompté. **Deux temps (dérogation, § Règle de splitting)** : temps A = `parTdfn`, avis des formulaires de
  facture et fournisseur, sélecteur, AC-7, avertissements ; temps B = dialogues d'avoir et de solde, manuel, captures ;
  chaque temps a son commit et sa revue de code complète.
- [x] **T2 — E2E** (Tests prescrits, Playwright) : `invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts`.
- [x] **T3 — Manuel et captures** (AC-6, Captures) : `.tex` seuls ; captures hors dépôt (`kesh-gate-logs/`), thème
  clair.
- [x] **T4 — Gates** au dernier commit de code (Gates).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest** : `tdfn-method.test.ts` (étendu : les cas de `methodeTdfn` sont ceux de 86-3 ; ici `parTdfn` — TDFN et taux forfaitaire convenus → vrai ; effective, reçu, non assujetti, année
non réglée, statut absent, statut en échec → faux : chaque faux sa ligne) ; `VatMethodNotice.test.ts` (les trois `kind`,
méthode nommée par `vatMethodLabel`, aucun chiffre de taux dans le texte, aucun avis hors `parTdfn`, aucune requête
propre quand `status` est fourni, `role="note"`) ; **sonde de la case d'autoliquidation** (`InvoiceForm.reverse-charge.test.ts`
étendu : en année TDFN la case `invoice-reverse-charge` reste affichée et cochable, l'avis n'en dit rien, C-4b-9) ; dialogue d'avoir (avis seulement si `parTdfn` **et** `saleForm = "tdfn"` ;
vente `separate_vat` ou `saleForm` absent → aucun avis) ; `WriteOffDialog.test.ts` étendu (`saleForm = "tdfn"` et
*(Annoté le 2026-12-23, passe ciblée P2 : écart retenu, C-4b-19 — ici et plus bas, lire `saleVatIncluded = true` en TDFN à la place de
`saleHasActivityCode`, et `tdfn` taxé sans code d'activité → « Aucune ligne de TVA… ».)*
`saleHasActivityCode = true` → « Aucune ligne de TVA… » à la place de la phrase de 85-5, même `data-testid`
`write-off-vat-note`, mêmes natures ; **l'aide de l'escompte et de la perte dit « L'écart diminue la contre-prestation… »
quand `saleVatIncluded = true` (AC-10 : le test pose la prop ; sans elle, l'aide reste celle de 85-5),
celle des frais bancaires et du reste d'arrondi ne change pas** ; date du solde en TDFN et vente `separate_vat` →
l'aide de l'escompte reste « La TVA due est corrigée… » ; le texte ne contient pas « aucune correction » ;
`separate_vat`, ou `tdfn` sans code d'activité, ou props absentes → phrase de 85-5 ; la date du solde ne change
jamais le texte) ; table des avertissements (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH` par `vatWarningSegments` avec le rôle, la ligne
nommée par le `line` reçu, tel quel — avertissement de facture de trois lignes rendu avec `line = 1` → « Ligne 1 »,
avec et sans résolveur ; **règle VO7** (AC-4) : `VAT_NET_RATE_MISSING` au bandeau en **Administrateur** → le chemin,
trois liens aux `href` `/settings`, `/settings/vat`, `/settings/vat#vat-activities`, aucun « demandez… » ; en
**Comptable** → « demandez à l'administrateur… », aucun lien de chemin ; le test se voit rouge quand le quatrième
argument est omis ; avertissement de solde sans `line` → entrée en attente, aucun « Ligne » vide (la conversion
elle-même est testée par 86-4a, test 14) —, deux raisons neuves, raisons de l'Epic 85 inchangées, code inconnu par son code) ; proposition (AC-2) ; facture
fournisseur (AC-7 : chaque `data-testid` du tableau présent en effective, absent en TDFN, formulaire **et fiche**, brut
identique, `supplier-line-acquisition-note` et `supplier-line-vat-only-note` réécrits) ; table `NOT_CODED_REASON_LABELS`
sans `net_tax_rate` ni `flat_rate` (un jeton retiré s'affiche brut) ;
refus `VAT_CODE_REQUIRED` d'une vente sans code : dialogue de 85-4b, ligne nommée ; refus `activity_missing` (AC-8 :
Administrateur avec les deux liens, Comptable sans lien, notification sans lien, `reason` autre ou `vatCode` absent →
`err.message`) ; refus `option_not_allowed` (AC-9 : même phrase pour l'Administrateur et le Comptable, code nommé,
aucun lien, notification identique, `vatCode` absent → `err.message`, `activity_missing` → rendu de l'AC-8, `reason`
absente — rang 4 générique, refus d'après la réinstallation du jeu suisse — → `err.message`) ; aide des
natures sur `saleVatIncluded` (AC-10 : code d'activité, taxé sans activité, exportations seules, prop absente — la
phrase gardant la condition de l'AC-3).

**E2E Playwright** (montage de `invoice-vat-codes.spec.ts` de 85-4b et helpers `vat-form-fixtures.ts`, `vat-settings.ts`) :
- `invoice-tdfn.spec.ts` : (a) année TDFN convenue et activité posées par l'API (86-1b) → article au code de vente suisse
  → la ligne de facture propose le code d'activité (visible, provenance « Selon l'article ») ; avis `sale` visible ;
  (b) **ligne sans code** (compte sans équivalent) → validation refusée, ligne nommée (`VAT_CODE_REQUIRED`) ; (c)
  activité sans taux net pour l'année → validation, bandeau `VAT_NET_RATE_MISSING` ; (d) validation → `GET` de
  l'écriture : aucune ligne de TVA, base TVA comprise → PDF téléchargé → avoir (avis `credit-note` visible) → solde
  d'escompte d'une seconde facture (« Aucune ligne de TVA… ») ; (e) **sondes négatives** : même formulaire dans une
  année effective, puis dans une année TDFN en `received`, puis société non assujettie à la date → **aucun avis** ; chaque
  réglage posé par l'API, l'avis lu au DOM — c'est ce qui tient `parTdfn` d'accord avec 86-4a AC-2 ; (f) **refus « code
  sans activité »** (AC-8) : année TDFN convenue, ligne au code de vente imposable sans activité valide pour la méthode
  (montage par l'API — code existant du jeu ou `PUT …/vat-codes/{id}` qui tolère l'absence d'activité d'un code
  existant (86-1b) ; **jamais de SQL depuis la spec**, le harnais E2E n'en a pas : le texte du renvoi de 86-4c disait
  « par SQL » ; le montage retenu s'écrit au Change Log) → validation en Administrateur : dialogue avec les deux liens,
  clic sur *Codes TVA* → `/settings/vat-codes` ; même refus en Comptable : « Demandez à l'administrateur… », aucun lien
  dans le dialogue ; (g) **refus de l'option** (AC-9) : année TDFN convenue, ligne au code de vente au chiffre de
  l'option, rendu valide pour la méthode **par l'API** (code créé ou modifié par la route des codes, 86-1b ; jamais de
  SQL depuis la spec : le texte du renvoi de 86-4c disait « posé par SQL ») → validation refusée, dialogue : la phrase
  de l'AC-9 avec le code nommé, **aucun lien** ; la facture reste en brouillon. Si l'étape 0 trouve que la route
  refuse un tel code (règle posée par 86-4c ou ailleurs), le cas (g) ne se monte pas par l'API : le dire au Change Log,
  le Vitest de l'AC-9 restant la seule couverture du rendu ;
- `supplier-invoice-tdfn.spec.ts` : avis `purchase` visible, totaux sans part déductible (AC-7), validation, **fiche de
  la pièce sans part déductible** (montage de `supplier-invoice-vat-codes.spec.ts`), écriture sans impôt préalable ; même
  pièce en année effective : part déductible visible, aucun avis (sonde négative).

*(Tests kesh-core, kesh-db, kesh-api et garde de l'AC-19 : 86-4a.)*

## Mutations prescrites

Une mutation par règle d'écran (chacune doit faire rougir le test nommé) :

| N° | Mutation | Test qui rougit |
|---|---|---|
| M1 | `parTdfn` ignore `consideration` (avis en reçu) | `tdfn-method.test.ts` ; sonde négative « reçu » de l'E2E |
| M2 | l'avis d'avoir ne lit pas `saleForm` | test du dialogue d'avoir (vente `separate_vat`) |
| M3 | le dialogue de solde déduit la forme de la date du solde au lieu de `saleForm` | `WriteOffDialog.test.ts` (date en TDFN, vente `separate_vat`) |
| M4 | `VatMethodNotice` appelle `getVatStatus` quand `status` est fourni | `VatMethodNotice.test.ts` (aucune requête propre) |
| M5 | la table des avertissements oublie une raison neuve | test de la table (la raison s'affiche par son code) |
| M6 | le total du formulaire ou de la fiche fournisseur garde la part déductible en TDFN | test AC-7 (formulaire et fiche) |
| M7 | l'adaptateur décale ou retraduit le `line` reçu (`line + 1`, rangs du formulaire) au lieu de le recopier | test de la table (« Ligne 1 » pour `line = 1`) |
| M8 | l'aide des natures reçoit `parTdfn(status)` (date) au lieu de `venteSansLigneDeTva` | `WriteOffDialog.test.ts` (date en TDFN, vente `separate_vat` : aide de 85-5) |
| M9 | l'avis reçoit `vat.status` brut au lieu du statut gardé à la date du champ | `VatMethodNotice` au formulaire : date effective → date en TDFN en vol, aucun avis avant la réponse |
| M10 | le rendu du refus `activity_missing` ignore le rôle (liens montrés au Comptable), ou ne lit pas `details.reason` (tout `VAT_CODE_NOT_VALID_FOR_METHOD` rendu comme « sans activité ») | test AC-8 (Comptable : aucun lien) ; sonde négative « `reason` autre → `err.message` » ; cas (f) de l'E2E |
| M11 | le refus `option_not_allowed` est rendu comme `activity_missing` (liens, phrase de l'administrateur), ou par `err.message` alors que `vatCode` est présent | test AC-9 (aucun lien, phrase de l'option) ; cas (g) de l'E2E |
| M12 | l'aide des natures relit `saleForm === "tdfn" && saleHasActivityCode === true` au lieu de `saleVatIncluded` | test AC-10 (vente taxée sans activité : aide « L'écart diminue… ») |
| M13 | la phrase `write-off-vat-note` suit `saleVatIncluded` au lieu de sa condition de l'AC-3 *(annoté le 2026-12-23, passe ciblée P2, C-4b-19 : mutation réinterprétée — la phrase ne suit plus la même condition que l'aide)* | test AC-10 (vente taxée sans activité : phrase « Aucune ligne de TVA… », non celle de 85-5, C-4b-19) |

## Dev Notes

### État du code lu (worktree `e86-epic`, branche `epic/tva-6-tdfn` ; lignes relues le 2026-12-17 à la tête `4e93e7a1a`, après la fusion de l'Epic 85 — les relevés antérieurs, tête `8c7e02042` puis `688ea255d`, sont périmés)

⚠️ **L'Epic 85 est dans la branche** (ses composants sont cités ci-dessous, lignes lues) ; **86-3 et 86-4a n'y sont
pas** (`tdfn-method.ts`, `saleForm`, `ServiParTdfn`, `impot_au_decompte` absents) : l'étape 0 relit leurs livraisons.

- **Écran** : `GET /api/v1/vat-settings/status?date=` (`getVatStatus`, `frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`,
  réponse `VatStatusResponse` : `subject`, `reason`, `setting` avec `method` et `consideration`,
  `vat-settings.types.ts:58`) ; `vatMethodLabel` (`lib/shared/utils/vat-method-label.ts:31`) ; `vatWarningText`
  (`features/journal-entries/vat-entry-warnings.ts:43`, signature `vatWarningText(w, sentIndexes)` aujourd'hui, étendue par 86-3 AC-13) ; `tauxCourt(rate, locale)` (`vat-codes/vat-code-select.ts:266`,
  simple enveloppe de `formatSwissRate`) ; **`formatSwissRate(rate, locale)`** (`shared/utils/amount-format.ts:76`, le nombre seul ;
  le « % » est celui du gabarit `common-vat-rate`, `libelleTaux`, `features/vat-rates/vat-rates-at-date.svelte.ts:120`) —
  il n'y a plus de `formatVatRate` frontend (garde `shared/ecriture-des-taux.test.ts:118`) ; la table des avertissements
  (`features/invoices/invoice-warnings.ts`, `texteDAvertissement`) ; formulaires `frontend/src/lib/components/invoices/InvoiceForm.svelte`,
  `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`, `SupplierInvoiceLine.svelte`, la fiche `supplier-invoices/[id]/+page.svelte` ; dialogue de
  solde `frontend/src/lib/features/invoices/WriteOffDialog.svelte` (`Dialog.Root` l. 119 ; deux champs saisis, la nature
  et la date, plus le montant en lecture ; phrase de 85-5 l. 180-189) ; dialogue d'avoir dans `routes/(app)/invoices/[id]/+page.svelte` (état
  `creditNoteOpen`, l. 123 ; confirmation, `createCreditNote({ invoiceId, date: todayLocal() })`, l. 171 ; phrase de 85-5 l. 2487) ; E2E voisins
  `invoices.spec.ts`, `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`,
  `supplier-invoices.spec.ts`.
- **Le prédicat de méthode existe déjà deux fois** à l'écran (`JournalEntryForm.svelte:561-565`,
  `LineAttributesDialog.svelte:178`, `net_tax_rate || flat_rate`) : 86-3 (AC-14b, C-3-26) les reprend sur
  `methodeTdfn` (`vat-settings/tdfn-method.ts`, fichier qu'elle crée) ; `parTdfn` de 86-4b **l'appelle** et y
  ajoute assujettissement, année réglée et contre-prestation, sans quatrième copie de la comparaison littérale. Si 86-3 n'est pas
  fusionnée à l'étape 0 : 86-4b crée le fichier avec `methodeTdfn` à la forme de 86-3 AC-14b (même signature, même
  test), pour que 86-3 n'ait qu'à s'y brancher.

### Ce qui doit être préservé

- Effective, non assujetti, reçu : aucun avis, écrans de l'Epic 85 inchangés (specs voisines vertes sans
  modification).
- Le dialogue de solde garde la phrase de 85-5 pour une vente à TVA séparée, ou en TDFN sans code d'activité
  (85-5 ne montre aucune ventilation).
  *(Annoté le 2026-12-23, passe ciblée P2 : écart retenu, C-4b-19 — la phrase de 85-5 reste pour une vente à TVA séparée, une vente en TDFN aux seules
  exportations ou prestations exonérées (`saleVatIncluded = false`) et des champs absents ; une vente en TDFN taxée
  sans code d'activité prend « Aucune ligne de TVA… ».)*
- Le formulaire de facture fournisseur garde ses lignes déductible / non déductible hors `parTdfn` (AC-7).

### Règle de splitting — décompte après le découpage, et dérogation (signal déclaré)

Modules touchés au décompte de l'epic (packages, catalogues i18n, `docs/`) : `frontend`, catalogues, `docs/` — trois.
Au décompte par module métier de CLAUDE.md : `features/vat-settings`, `components/invoices`, `routes/(app)/invoices`,
`features/invoices` (dialogue de solde, table des avertissements), `features/supplier-invoices`, plus catalogues et
manuel — **six ou sept** : au-dessus du seuil de cinq. **Signal déclaré** (validation P1, fiche née d'un découpage :
la P1 de la fiche d'origine avait compté cinq sans `features/invoices`) ; **C-0-18 : aucune story ne sort**, la
dérogation (motif C-0-15, borne de dix stories) prend ses **deux contreparties** — développement en **deux temps
ordonnés** (T1 : temps A puis temps B, § Tâches), chacun avec son commit et sa **revue de code complète** ;
découpage rétabli si un défaut recyclé apparaît. Les six modules sont de l'écran seul (aucune route, aucune règle, aucune
migration) : risque borné. Choix C-4-10 (mis à jour).

### Classement des formulaires et dialogues (C-0-22, règle d'interface du 10.12)

| Surface | Champs saisis | Classe | Décision |
|---|---|---|---|
| Formulaire de facture (page existante) | plus de quatre | page entière, existante | inchangé ; l'avis y est un élément de lecture |
| Formulaire de facture fournisseur (page existante) | plus de quatre | page entière, existante | inchangé ; AC-7 n'ajoute aucun champ |
| Dialogue d'avoir | aucun (la date est posée par l'écran) | confirmation | reste un dialogue ; l'avis s'y lit |
| Dialogue de solde (`WriteOffDialog`) | deux : nature, date (le montant est en lecture) | création rapide, champs indispensables | reste un dialogue ; seule la phrase change (AC-3) |
| Dialogue de validation de la fiche (85-4b AC-9) | aucun | confirmation | inchangé ; sert aussi le refus `VAT_CODE_REQUIRED` |

86-4b **ne crée aucun formulaire ni dialogue** : aucun passage en panneau n'est à faire ici ; si 85-5 ou 85-7b en
ajoutent un de quatre champs ou plus, la règle les concerne, non cette fiche. **Taux (C-0-21, C-0-27)** : l'avis ne porte aucun
taux, et **86-4b n'écrit aucun taux elle-même** ; ceux qu'elle montre (libellé du sélecteur, taux d'une ligne)
passent par ce que l'Epic 85 et 86-2 posent — le **seul formateur de taux de l'écran**, `formatSwissRate(rate, locale)`
(`amount-format.ts:76`) pour le nombre, le gabarit `common-vat-rate` (`libelleTaux`) pour le « % » : « 8,1 % » (fr), « 8.1 % » (de),
« 8.1% » (it, en), **espace ordinaire, aucune espace insécable** (C-0-27, qui prime sur C-0-24). Aucun `tauxCourt` +
« % » écrit ici, aucun formateur neuf, aucun `formatVatRate`. Le manuel, les captures et l'E2E lisent « 8,1 % ».
*(Le manuel FR garde sa forme `8,1~\%` ; elle est celle du `.tex`, non de l'écran.)*

### Sécurité

Aucune route, aucun rôle, aucun champ d'entrée neuf ; l'écran lit le statut TVA et la fiche de facture déjà filtrés
par la société (86-4a AC-25).

### Dépendances (à recontrôler à l'étape 0)

| Story | Ce que 86-4b attend | Si absent à l'étape 0 |
|---|---|---|
| **86-4a** | écritures, refus et avertissements rendus (enveloppe de l'Epic 85) ; champs `saleForm` et `saleHasActivityCode` de la fiche d'une facture validée (86-4a AC-22) ; proposition du code d'activité (86-4a AC-9) ; `line` converti en position de document dans les avertissements de taux net (86-4a AC-11, C-4a-8 : facture et avoir) et, pour le solde, position de la facture soldée (C-0-25 du registre ; à relire à l'étape 0) | bloquant (AC-4 (i) ; pour le solde seul si `line` y manque encore) |
| 85-2 | colonnes de code des lignes (lues par les formulaires) | bloquant |
| 85-4b | sélecteur de code sur la ligne de facture et d'article, filtré par la méthode de la date du document ; statut TVA à la date tenu par `VatEntry` (AC-3) ; table, retenue et bandeau des avertissements (AC-8), dialogue `VAT_CODE_REQUIRED` (AC-9) | AC-2 emploie le filtre sans l'étendre ; AC-1 et AC-4 réemploient le statut et le mécanisme |
| 85-5 | dialogues d'avoir (confirmation, `invoice-credit-note-vat-note`) et de solde (`WriteOffDialog`, phrase unique `write-off-vat-note` sans prévisualisation, C-5-5), mécanisme de retenue `credit-note:<id>` ; **livrés**, restés dans `invoices/[id]/+page.svelte` | AC-1 (avoir) et AC-3 s'y posent |
| 85-7b | formulaire et fiche de facture fournisseur codés, leurs parts et totaux (AC-7 à AC-11) et l'inventaire des `data-testid` à masquer (C-7b-13) ; **livrés** | AC-1 y pose l'avis ; AC-7 masque l'inventaire |
| 86-1b | routes qui posent activité, codes et équivalences (montage E2E) | E2E à monter autrement, à dire au Change Log |
| 86-2 | le libellé d'un code d'activité au sélecteur (AC-11) ; section du manuel `sec:activites-tva` (AC-17) | renvoi du manuel à l'endroit livré |
| 86-3 | avertissements de taux net (codes, `details`), `vatWarningText` (AC-13) ; `methodeTdfn` dans `vat-settings/tdfn-method.ts` (AC-14b) | AC-4 sans ces deux codes, à dire ; sans le fichier : AC-1 le crée à la forme de 86-3 (Dev Notes) |
| **86-4c** | refus `VAT_CODE_NOT_VALID_FOR_METHOD` à `reason: "activity_missing"`, `details { line, vatCodeId, vatCode, reason }`, message `error-vat-line-code-without-activity` (86-4c AC-2, AC-5) ; refus à `reason: "option_not_allowed"`, mêmes `details` (86-4c AC-16) ; champ `saleVatIncluded` de la fiche d'une facture validée (86-4c AC-20) — second temps de 86-4c | bloquant pour l'AC-8 (premier temps de 86-4c), l'AC-9 et l'AC-10 (second temps), chacun seul (les deux stories sortent dans la même release, C-4c-5) |

**Ex-86-7** (epic « Comptabiliser et payer ») et **ex-86-8** (transitions de méthode, Epic 87) : aucune attente.

### Project Structure Notes

- Fichiers touchés : `frontend/src/lib/features/vat-settings/VatMethodNotice.svelte` (neuf) et son test,
  `vat-settings/tdfn-method.ts` et son test (posés par 86-3, étendus), `components/invoices/InvoiceForm.svelte`,
  `features/invoices/{WriteOffDialog.svelte,write-off.ts,invoice-warnings.ts}`, `routes/(app)/invoices/[id]/+page.svelte`,
  `features/supplier-invoices/{SupplierInvoiceForm,SupplierInvoiceLine}.svelte`, `routes/(app)/supplier-invoices/[id]/+page.svelte` ; `crates/kesh-i18n/locales/*/messages.ftl` (clés de l'écran) ;
  `frontend/tests/e2e/{invoice-tdfn,supplier-invoice-tdfn}.spec.ts` (neufs) ;
  `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`.
- Fichiers communs du kickoff : formulaires des documents (**85**, 88), catalogues i18n et `sitesTotal`, manuel.

### Captures d'écran (thème clair, base de démonstration, hors dépôt)

Formulaire de facture en TDFN (avis, code d'activité proposé sur la ligne) ; même formulaire en effective (aucun
avis) ; fiche de la facture validée et son écriture (aucune ligne de TVA) ; PDF (taux légal) ; dialogue d'avoir en
TDFN, et avec `VAT_DOCUMENT_NOT_CODED` (`sale_method_differs`) ; dialogue de solde sur un compte de nature de charge
(`expense_nature_account`) ; dialogue de solde « Aucune ligne de TVA » ; formulaire de facture fournisseur en TDFN
(avis) ; avertissement `VAT_NET_RATE_MISSING` à la validation ; formulaire de facture fournisseur en année effective (part
déductible) et en année TDFN (« Charge (brut) », sans part déductible) ; dialogue d'avoir avec son avis ; société
en `received` (aucun avis) ; refus « code sans activité » au dialogue de validation, en Administrateur (liens) et en
Comptable (« Demandez à l'administrateur… », AC-8) ; refus de l'option au dialogue de validation (AC-9) ; dialogue
de solde d'une vente TDFN taxée sans activité, aide de l'escompte (AC-10). Taux lus « 8,1 % ». Jointes au Dev Agent Record et au prompt de la revue de
code.

### Gates (pour le développement, au dernier commit de code)

`cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` (les catalogues sont dans
`crates/kesh-i18n`), gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), **E2E partiel** :
`invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts` et les specs touchées (`invoices.spec.ts`,
`credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`, `invoice-vat-codes.spec.ts`,
`diminutions-codees.spec.ts` (elle lit `write-off-vat-note`, `:262-264`), `supplier-invoice-vat-codes.spec.ts`).
Pas de nextest complète (aucun fichier de `crates/kesh-db/`) ; si l'étape 0 en fait toucher un, elle redevient
obligatoire. `scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Conception (hors dépôt) § 1.4, § 1.6, § 12 TVA-6 ; `droit-tva.md` § 1, 1.2.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` ;
  `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` (C-0-11, C-0-15, C-0-17, Q-0-1).
- Fiche d'origine : `86-4-documents-tdfn.md` (statut `split`) ; fiche serveur : `86-4a-documents-tdfn-serveur.md`.
- Epic 85 (lecture seule) : `epic-85-documents-codes.md`.

## Notes de version

- Les formulaires de facture et de facture fournisseur d'une année au taux de la dette fiscale nette ou au taux
  forfaitaire, **contre-prestation convenue**, affichent un avis : la facture se comptabilise TVA comprise, sans ligne de
  TVA dans l'écriture (ou : aucun impôt préalable, la TVA facturée entre dans la charge) ; le dialogue d'avoir en dit
  autant quand la vente d'origine est de la même forme ; la ligne de facture propose le code d'activité.
- Le formulaire de facture fournisseur d'une telle année ne montre plus de part déductible ni de part non déductible :
  la pièce entière est une charge, la TVA facturée est informative.
- Le dialogue de solde d'une facture en TDFN comptabilisée TVA comprise (avec ou sans code d'activité) dit qu'aucune
  ligne de TVA n'est écrite, la vente et le solde étant comptabilisés TVA comprise ; l'aide de l'escompte et de la
  perte le dit aussi.
- La fiche et le formulaire d'une facture fournisseur d'une telle année ne montrent plus les parts déductible et non
  déductible ni l'impôt sur les acquisitions ; le total brut se lit « Charge (brut) ».
- Les avertissements de taux net absent ou de méthode du taux différente, et les deux raisons neuves d'une diminution
  non codée (vente d'une autre forme, compte de charge), s'affichent comme les autres avertissements de document.
- Le manuel utilisateur décrit la facturation en TDFN ou au taux forfaitaire.
- Quand la validation d'une telle facture est refusée parce qu'une ligne porte un code de vente sans activité, le
  dialogue le dit : il demande de choisir sur la ligne un code d'activité ; s'il manque, l'Administrateur trouve le lien vers
  *Paramètres → Codes TVA* pour le créer, et les autres rôles lisent de le lui demander.
- Quand la validation d'une telle facture est refusée parce qu'une ligne porte un code de vente imposée par option, le
  dialogue nomme le code et demande de choisir un code sans option.
- L'aide de l'escompte et de la perte du dialogue de solde dit juste aussi pour une vente TDFN taxée sans code
  d'activité : aucune ligne de TVA, l'écart diminue la contre-prestation.

*(Les notes du contrat de l'API — écritures, refus, avertissements, champs — sont à 86-4a.)*

## Choix autonomes et questions produit

*(Les choix `C-4b-k` de cette fiche sont ceux de l'Epic 86 ; les `C-4b-k` de la fiche 85-4b (Epic 85) sont d'autres
choix et se citent « C-4b-k de 85-4b ». Numéros d'origine de 86-4. Ici : C-4-9 ; communs avec 86-4a : C-4-10 (mis à jour) et C-4-13 (part écran). Les
autres choix et les questions Q-4-1 à Q-4-5 sont à 86-4a ; Q-4-2 est citée par le manuel, AC-6.)*

### Choix

- **C-4-9** — **Avis informatif unique** `VatMethodNotice.svelte` sur les formulaires et le dialogue d'avoir (AC-1) :
  sans lui, l'absence de ligne de TVA paraît une erreur. Aucun mot TDFN sur le document remis au client.
- **C-4-10** — **Règle de splitting** (mise à jour au découpage, C-0-17 ; commun avec 86-4a). *Texte d'origine* :
  dérogation, motif **C-0-15** du registre (borne de dix stories) ; deux contreparties : développement en deux temps
  ordonnés (serveur, puis écran, E2E et manuel), chacun avec son commit et sa revue ; découpage rétabli si un défaut
  recyclé apparaît. *Après le découpage* : 86-4b est le second temps, qui commence après la revue de 86-4a ; trois
  modules (Dev Notes) : la dérogation est levée ici. *Annoté à la validation P1 de 86-4b* : au décompte par module
  métier de CLAUDE.md l'écran touche six ou sept modules ; **signal déclaré, dérogation reprise** ici (motif C-0-15,
  C-0-18 : aucune sortie), en deux temps (§ Règle de splitting) ; la levée vaut pour 86-4a seule.
- **C-4-13** — **Forme de la vente exposée à l'écran** (commun avec 86-4a, qui sert les champs, AC-22) : le dialogue
  de solde lit `saleForm` et `saleHasActivityCode` de la fiche de facture (AC-3) au lieu de relire l'écriture côté
  écran ou de déduire la forme de la méthode de la date de la facture (fausse pour une facture validée avant 86-4a) ;
  le dialogue d'avoir lit `saleForm` pour son avis (AC-1). Réversible : oui. *(Annoté le 2026-12-19 : l'aide des
  natures lit en outre `saleVatIncluded`, champ de 86-4c AC-20 — AC-10.)*
- **C-4b-1** — **Prédicat d'écran unique `parTdfn(status)`** (AC-1) : sujet, année réglée, méthode `net_tax_rate` ou
  `flat_rate`, contre-prestation `agreed` ; un avis en reçu dirait ce que l'écriture ne fait pas (C-0-11). Miroir de
  86-4a AC-2, limite écrite ; l'E2E (sondes négatives) le tient d'accord. Alternative : un champ « branche » rendu par
  `GET /vat-settings/status` (écarté : changement de contrat de l'API pour un texte ; reprenable si le prédicat dérive).
  Réversible : oui.
- **C-4b-2** — **Avis présentatif, statut lu une fois** : `VatMethodNotice` ne lit rien seul ; les formulaires lui
  passent le statut que 85-4b / 85-7b tiennent déjà, le dialogue d'avoir une seconde instance de `VatEntry` (sa
  séquence existe : aucun helper neuf, reprise PP6). Motif : DRY, une requête par date. Réversible : oui.
- **C-4b-3** — **Avis d'avoir seulement si la vente est en TDFN** (AC-1) : pour les cas (b) et (c) de 86-4a AC-13
  l'écriture n'est pas « TVA comprise, sans ligne de TVA » ; un avis faux vaudrait moins que le seul avertissement qui
  suit la création (« signaler » : l'avertissement est la voie du conseil). Réversible : oui.
- **C-4b-4** — **Les deux raisons neuves de `VAT_DOCUMENT_NOT_CODED` sont rendues par l'écran** (AC-4, AC-5), comme 85-4b
  rend les siennes, et les clés sont de cette fiche (la fiche d'origine disait « s'ils sont rendus côté écran »).
  Réversible : oui.
- **C-4b-5** — **Facture fournisseur en TDFN : l'écran masque le partage déductible, ne le recalcule pas** (AC-7) :
  86-4a AC-16 écrit tout en charge ; les valeurs (`net`, `tva`, `brut`) sont celles du miroir de 85-7b, aucune table de
  vecteurs nouvelle. Alternative : un second miroir en TDFN (écarté : deuxième calcul). Réversible : oui.
- **C-4b-6** — **Aucun formulaire ni dialogue neuf, classement C-0-22** (Dev Notes) : le dialogue de solde (deux champs)
  reste une fenêtre de création rapide, le dialogue d'avoir une confirmation. Réversible : oui.
- **C-4b-7** — **Rang de ligne d'un avertissement de document** (AC-4 (i), validation P2, **précisé à la P3, aligné à
  la P4**) : la ligne nommée est la position de la **première** ligne du document source dont le code est celui du
  groupe, rendue par 86-4a ; *annoté à la P4* : 86-4a (P2, C-4a-8) la rend dans `line` même, converti par la règle de
  85-4a AC-6, et non dans un champ `documentLine` (nom de la P3, retiré) ; l'écran la recopie ; l'écran ne traduit pas un rang d'écriture (il n'a pas la correspondance, et un rang faux nommerait la
  mauvaise ligne sans rien signaler). *Pourquoi « première ligne du groupe »* : l'avertissement est par groupe et une ligne
  d'écriture réunit plusieurs lignes du document (86-4a AC-4), si bien que « la position de la ligne » (formulation de la
  P2) n'était pas définie. *Solde* : sans lignes propres, il nomme la ligne de la facture soldée (page où se fait le
  geste) ; 86-4a C-4a-8 retirait `line` du solde : divergence **arbitrée par C-0-25** (le serveur rend `line` du solde, la
  même règle de 85-4a AC-6 appliquée aux lignes de la facture soldée, que le serveur a et que l'écran n'a pas sous la
  forme du groupe) ; l'entrée du solde n'attend que si l'étape 0 trouve `line` encore absent (AC-4 (i)). Alternatives : texte sans rang de ligne (écartée : `vatWarningText` nomme toujours la ligne, et un second
  libellé est exclu) ; toutes les positions du groupe (écartée : un second format de texte). Réversible : oui.
- **C-4b-8** — **Phrase du solde en TDFN** (AC-3, validation P2) : « Aucune ligne de TVA : la vente a été
  comptabilisée TVA comprise, le solde l'est de même. » au lieu de « Aucune correction de TVA » — un escompte ou une
  perte en TDFN diminue la contre-prestation, que le décompte TDFN compte à l'activité (cas (a)) ; la phrase vraie
  aux cas (a) et (c), le cas (c) étant dit par l'avertissement qui suit. Réversible : oui (texte).
- **C-4b-9** — **La case « autoliquidation par le preneur » (85-6b2) ne change pas en année TDFN** (reprise
  PP6) : elle reste affichée et cochable, l'avis n'en parle pas. Motif : elle vise la TVA du preneur, indépendante de la
  méthode de l'assujetti ; sa proposition reste la règle de 85-6b2, inchangée (`proposerAutoliquidation`,
  `reverse-charge.ts:51` : un code des lignes porte l'attribut `reverseCharge`, client de l'UE à numéro TVA) ; un code
  d'activité ne le porte que si l'administrateur l'y a posé (absent du corps = `false`, `routes/vat_codes.rs:355-357`),
  si bien qu'en TDFN la case n'est d'ordinaire pas proposée, et se coche à la main. *(Annoté à la validation P7 : la
  rédaction PP6 affirmait que les codes d'activité « ne portent pas » l'attribut, ce qu'aucune règle n'impose.)* Sonde Vitest prescrite. Question pour le décideur TVA au rapport de
  reprise. Réversible : oui.
- **C-4b-10** — **L'aide des natures du dialogue de solde suit la phrase** (AC-3, reprise PP6) : « La TVA due est corrigée
  au prorata des taux de la facture. » (`write-off.ts:47-53`) serait fausse sous la phrase « Aucune ligne de TVA » ; elle
  prend le même booléen. Réversible : oui (texte). *(Annoté le 2026-12-19 : l'aide ne prend plus le booléen de la
  phrase mais `saleVatIncluded === true` (AC-10, renvoi AC-z de 86-4c) ; la phrase garde le sien. Motif : une vente
  TDFN taxée sans activité est écrite TVA comprise, l'aide « au prorata » y était fausse ; la phrase de 85-5, elle, y
  reste exacte.)* *(Annoté le 2026-12-23, revue de code P1, temps B, MEDIUM-1 : la phrase de 85-5 n'y est pas
  exacte — le solde d'une vente TDFN taxée sans activité s'écrit sans ligne de TVA corrigée (`docs/api-external.md`,
  « Le solde en TDFN », cas (c) et story 86-4c) ; phrase et aide suivent désormais **une seule condition**, voir C-4b-19.)*
- **C-4b-11** — **Le refus de l'option se rend par une phrase d'écran unique, sans lien** (AC-9, renvoi AC-y de
  86-4c). *Contexte* : le renvoi proposait d'afficher le message du serveur ; l'AC-8 rend son refus par des clés
  d'écran. *Retenu* : une clé d'écran `invoices-…`, la même pour tous les rôles, qui nomme le code et donne le remède
  (choisir un code sans option), sans lien (aucun réglage à faire), repli sur `err.message` sans `vatCode`. Motifs : un
  seul mode de rendu des refus de ce code (celui de l'AC-8), et le message du serveur ne nomme que la TDFN alors que le
  refus vaut aussi au taux forfaitaire (86-4c C-4c-10). *Alternative* : `err.message` tel quel (moins de clés ; texte
  inexact au taux forfaitaire). *Réversible* : oui (texte).

- **C-4b-12** — **Clés de l'avis `vat-settings-notice-{sale,purchase,credit-note}`**, et non `vat-settings-method-notice-…`
  (AC-5) : la garde de `vat-settings-labels.test.ts` interdit le préfixe `vat-settings-method-` (famille déplacée à
  `vat-method-` par 81-6) ; le préfixe du dossier reste celui qu'exige `lint-i18n-ownership`. Alternative : lever la
  garde (écartée : elle protège la famille partagée). Réversible : oui.
- **C-4b-13** — **`sale_method_differs` nomme la forme de la vente** par deux variantes de la table close
  (`sale_method_differs/tdfn`, `sale_method_differs/separate_vat`, sur le modèle de `code_unusable/<famille>`) ; la
  phrase de la fiche reste celle d'une forme inconnue. Alternative : une table de libellés de forme (écartée : une table
  de plus à garder par `i18n-keys.test.ts`). Réversible : oui.
- **C-4b-14** — **AC-8 et AC-9 par une fonction pure** `refusDeMethodeALaValidation`
  (`features/invoices/validate-method-refusal.ts`, testée seule, la page n'ayant pas de test qui monte ce dialogue) ; la
  page la branche dans la branche `REFUS_DE_LIGNE_A_LA_VALIDATION` ; le chemin *Paramètres → Codes TVA* est une clé
  de chemin (`invoices-validate-vat-codes-path`), coupée comme celle de `vatWarningSegments`. Alternative : un test de la
  page entière (écartée : montage lourd pour un rendu de texte). Réversible : oui.
- **C-4b-15** — **Aucun identifiant de question dans un texte d'écran** : la note d'acquisition en TDFN dit
  « (traitement au décompte à confirmer) », sans « Q-4-5 » (charte ME6, aucun code technique à l'écran). Alternative :
  le texte de la fiche mot pour mot (écartée : « Q-4-5 » ne dit rien à l'utilisateur). Réversible : oui (texte).
- **C-4b-16** — **« Charge (brut) » : deux clés**, `supplier-invoices-sum-gross-charge` (libellé du pied, avec le
  deux-points de chaque locale) et `supplier-invoices-detail-col-gross-charge` (en-tête de la colonne de la fiche), au
  lieu de la clé unique de la fiche : la ponctuation du deux-points diffère selon la langue. La « TVA facturée
  (informative) » n'est qu'au pied du formulaire (un seul élément, AC-7) ; la colonne *TVA* de la fiche garde son
  libellé. Alternative : une clé et un « : » ajouté dans le code (écartée : typographie fausse en allemand et en
  anglais). Réversible : oui.
- **C-4b-17** — **E2E (f) par réponse substituée** (`page.route` sur `…/invoices/{id}/validate`) : la route des codes
  refuse de créer une vente imposable sans activité valide en TDFN (`ActivityRequired`) et ne tolère l'absence
  d'activité que sur un code qui l'était déjà (`regle_toleree`, `routes/vat_codes.rs:518-540`) ; aucune voie d'API ne
  monte le cas sur une base neuve, et la spec n'a pas d'accès SQL. Le refus lui-même est gardé par
  `documents_tdfn_e2e.rs` ; la spec garde le rendu selon le rôle. Le cas (g) est monté par l'API (code 205 valide en
  TDFN, admis par `valider_code`). Alternative : supprimer le cas (f) de l'E2E (écartée : le rendu selon le rôle et le
  clic sur le lien resteraient sans couverture d'écran). Réversible : oui.
- **C-4b-18** — **Le bandeau `InvoiceWarnings.svelte` lit lui-même le rôle** (`peutAllerAuxActivites`, comme
  `VatAcceptWarnings.svelte`) : les trois pages qui l'emploient (facture, avoir, facture fournisseur) appliquent la
  règle VO7 sans câblage propre ; `texteDAvertissement` route les deux codes de taux net vers `vatWarningText` (texte),
  `segmentsDAvertissement` vers `vatWarningSegments` (noms liés). Alternative : une prop de rôle passée par chaque page
  (écartée : un oubli rendrait « demandez à l'administrateur… » à l'Administrateur, le défaut MEDIUM-2 de 86-3).
  Réversible : oui.
- **C-4b-19** — **Une seule condition pour la phrase et l'aide du solde** (revue de code P1, temps B, MEDIUM-1 ; écart
  à l'AC-3 et à l'AC-10, qui distinguaient `saleHasActivityCode` pour la phrase et `saleVatIncluded` pour l'aide) :
  `saleForm === "tdfn" && saleVatIncluded === true` commande les deux. Motif : pour une vente TDFN taxée sans
  activité, l'aide disait « aucune ligne de TVA » et la phrase de 85-5, juste dessous, « la TVA corrigée reprend le
  code TVA… » — contradiction, et la phrase de 85-5 y est fausse (le serveur n'écrit aucune ligne de TVA corrigée).
  `saleHasActivityCode` reste reçu, sans effet sur le texte. Mutation M13 réinterprétée : la phrase suit la même
  condition que l'aide. Alternative : une troisième phrase neutre (écartée : un texte de plus pour un cas que la
  phrase TDFN décrit juste). Réversible : oui.

### Questions produit

Aucune propre à l'écran (Q-4-1 à Q-4-5 : 86-4a).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 86 (passe de développement, modèle A).

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-86/e864b/` (vit-*, check-*, clippy, final-cible, final, final2, e2e-new,
e2e-final, e2e-final2) ; captures sous `kesh-gate-logs/epic-tva/epic-86/86-4b/captures/` (treize, thème clair).

### Completion Notes List

- **Étape 0** : 86-4a, 86-4c, 86-3 fusionnées (tête `ae5114481`). Lus : `tdfn-method.ts` (`methodeTdfn`, 86-3),
  `vat-entry-warnings.ts` (`vatWarningText`, `vatWarningSegments`, `peutAllerAuxActivites`), `VatAcceptWarnings.svelte`
  (modèle VO7), `invoice-warnings.ts` (LOW-1 de la revue d'intégration de 86-3 constaté : `VAT_NET_RATE_*` sans entrée,
  rendus bruts), `routes/invoices.rs:414-423` et `:1068-1070` (`saleForm`, `saleHasActivityCode`, `saleVatIncluded`
  servis), `vat_lines.rs:703-717` (forme à plat `{ code, line, group, activityId, year, rateMethod }`),
  `docs/api-external.md:962-990`, `:1138-1150`, `:1435`, `:1484` (contrat de 86-4a et 86-4c), `vat_codes.rs:518-540`
  (tolérance d'activité), `kesh-core/accounting/vat_codes.rs:480-495`. Charte : `Notice` livré au seul ton `erreur`
  (Story 101-3) → l'avis pose son bandeau d'information avec les jetons `info`. Reprises « Pour 86-4b »
  (`reprises-croisees.md`) : MEDIUM-2 VO7 appliqué (bandeau par `vatWarningSegments` avec le rôle) ; LOW-1 traité ;
  LOW-A/B (rédaction de la fiche) sans objet au code. `issues-a-ouvrir.md` et `REPRISE.md` : aucune entrée propre à
  86-4b. Registre C-0-27 appliqué (aucun taux formaté ici ; « 8,1 % » espace ordinaire aux tests). `/settings/vat-codes`
  existe toujours (86-2 n'a pas rangé les codes sous *TVA*) : chemin et liens gardés.
- **Temps A** (`615a987d3`) : `parTdfn` ; `VatMethodNotice` ; avis au formulaire de facture (`statusNow`) et de facture
  fournisseur ; AC-7 au formulaire, aux lignes et à la fiche ; AC-2 (tests) ; AC-4 (adaptateur, raisons, retrait de
  `net_tax_rate`/`flat_rate`) ; AC-8, AC-9.
- **Temps B** (`0c79bc270`) : avis du dialogue d'avoir (seconde instance de `VatEntry`, date de l'avoir) ; dialogue de
  solde (phrase et aide, AC-3, AC-10) ; types de la fiche.
- **E2E** (`a12aafae1`), **manuel** (`71a558eeb`), garde recomptée (`6ec627875`, dernier commit de code).
- Tests d'abord : chaque fichier de test a été vu rouge avant le code (sauf `invoice-warnings.tdfn.test.ts`, écrit après
  l'adaptateur, vu vert) ; mutation **M9** jouée (avis sur `vat.status` brut → le test de la date en vol rougit). Le
  test M9 prescrit (« date effective → date en TDFN en vol ») ne rougit pas sous la mutation (le statut d'avant est
  effectif) : le sens inverse (TDFN → date en vol) est ajouté, et **seul lui garde M9** ; le sens prescrit, gardé,
  ne garde que l'attente de la réponse de la date nouvelle (annoté à la revue de code P1, temps A, LOW-1).
- **Écarts à la fiche** : C-4b-12 (noms des clés de l'avis), C-4b-16 (deux clés « Charge (brut) »), C-4b-17 (E2E (f)
  par réponse substituée) ; manuel : en plus des lignes nommées, le paragraphe « Les années qui ne sont pas codées » du
  chapitre TVA (`rapports-comptables.tex`), rendu faux par 86-4a AC-16, est corrigé (paragraphe TDFN ajouté) ;
  `docs/api-external.md` inchangé (aucun contrat d'API ne change). Aucun fichier de `crates/kesh-db/` touché.
- **Gates réellement exécutés** (dernier commit de code `6ec627875`) : `cargo fmt --all -- --check` vert ;
  `cargo clippy --workspace --all-targets -D warnings` vert ; nextest **ciblée**
  `package(kesh-i18n) | binary(textes_coherents)` : **115/115** (dev2) ; gate frontend `front.sh 4b final2` :
  check, lint-i18n-ownership, test:unit **623 fichiers, 11042 tests**, build — vert (le premier passage `final`
  rougissait sur la garde « une clé, un repli », 605 pour 600 : recomptée) ; E2E partiel `e2e-final` :
  **66 passés, 1 échec** — `supplier-invoice-vat-codes.spec.ts` (5), `page.goto` du `afterEach` interrompu par une
  redirection `session_expired` (hors périmètre) — rejouée seule (`e2e-final2`) : **7/7** ; specs :
  `invoice-tdfn`, `supplier-invoice-tdfn` (neuves, 7/7 aussi en `e2e-new`), `invoices`, `credit-notes`,
  `invoice-write-off`, `invoice-validation-pdf`, `invoice-vat-codes`, `diminutions-codees`, `supplier-invoice-vat-codes`,
  `supplier-invoices`. Note : `place.sh 1` a servi les E2E sur `kesh-mariadb-dev4`, la nextest sur dev2.
- `sitesTotal` : 5837 → **5851** (relevé par la garde, deux temps) ; garde « une clé, un repli » : 600 → **605**.

### File List

- `frontend/src/lib/features/vat-settings/tdfn-method.ts`, `tdfn-method.test.ts`, `VatMethodNotice.svelte` (neuf),
  `VatMethodNotice.test.ts` (neuf)
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `InvoiceForm.tdfn.test.ts` (neuf),
  `InvoiceForm.reverse-charge.test.ts`, `InvoiceForm.vat-codes.test.ts`
- `frontend/src/lib/features/invoices/invoice-warnings.ts`, `invoice-warnings.test.ts`, `invoice-warnings.tdfn.test.ts`
  (neuf), `InvoiceWarnings.svelte`, `InvoiceWarnings.test.ts` (neuf), `validate-method-refusal.ts` (neuf),
  `validate-method-refusal.test.ts` (neuf), `WriteOffDialog.svelte`, `WriteOffDialog.test.ts`, `write-off.ts`,
  `write-off.test.ts`, `invoices.types.ts`, `diminutions-textes.test.ts`
- `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`, `SupplierInvoiceLine.svelte`,
  `SupplierInvoiceForm.vat.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `invoice-credit-note-tdfn-page.test.ts` (neuf)
- `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte`, `supplier-invoice-vat-page.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-un-repli-par-cle.test.ts`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/tests/e2e/invoice-tdfn.spec.ts` (neuf), `supplier-invoice-tdfn.spec.ts` (neuf)
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `factures-fournisseurs-et-paiements.tex`,
  `rapports-comptables.tex`

## Change Log

- 2026-12-10 — **Découpage (C-0-17)** — fiche née du découpage de la story 86-4 (`86-4-documents-tdfn.md`, dont le
  Change Log garde l'historique entier, non réécrit ici). Historique résumé de 86-4 : fiche créée (mode non
  interactif) ; **validation P1** (passe complète) : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW, remédiés ; **validation P2
  ciblée** sur la remédiation de la P1 : 0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW, remédiés, **trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) — contrepartie (2) de C-0-15, découpage décidé par l'orchestrateur
  (C-0-17). Cette fiche reçoit la partie écran : ancien AC-22 (a), (b), (c) part écran, (d), AC-24 part écran, AC-25
  (table « Correspondance des critères » : 6 AC), Vitest, E2E Playwright, captures, choix C-4-9, et C-4-10, C-4-13
  (communs avec 86-4a). Aucune mutation (toutes à 86-4a). Dépend de 86-4a. Renvois précisés : 86-1 → 86-1b (montage
  E2E) ; ex-86-7 et ex-86-8 dits. Section « Dérogation » retirée (trois modules, C-4-10). Aucune passe de validation
  propre à 86-4b encore. Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète) : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 6 LOW (décompte avant remédiation),
  **tous remédiés**, aucun recyclé (la fiche n'avait pas encore de passe propre). HIGH : l'écran de la facture
  fournisseur aurait montré la part déductible et l'impôt dû d'une acquisition quand 86-4a écrit toute la pièce en
  charge → **AC-7 neuf**. MEDIUM : prémisse fausse de l'AC-3 (aucune « ventilation » au dialogue de solde, 85-5
  C-5-5 : la phrase de 85-5 est remplacée) ; avis d'avoir et de solde formulés pour une facture et faux hors du cas
  (a) (AC-1, C-4b-3) ; prédicat de l'avis sans la contre-prestation convenue, statut lu une seconde fois, troisième
  copie de `net_tax_rate || flat_rate` (`auTauxNet`, C-4b-1, C-4b-2) ; AC-4 sans le mécanisme de 85-4b AC-8 et
  AC-5 indécis sur les raisons neuves (C-4b-4) ; E2E sans sondes négatives, sans refus d'une ligne sans code, sans
  `VAT_NET_RATE_MISSING`, et aucune mutation prescrite (tableau M1 à M6) ; décisions C-0-21 et C-0-22 non appliquées
  (classement des formulaires et dialogues, C-4b-6 ; taux sans chiffre dans l'avis). LOW : tête et lignes citées
  périmées (`:35` → `:34`), AC-2 sans test de proposition, préfixes i18n non nommés, étiquette du manuel, avis de
  l'écran d'écriture non cité, « sans ligne de TVA » ambigu avec le pied. **Signal de splitting** déclaré (six ou sept
  modules métier), dérogation C-0-15 / C-0-18 reprise en deux temps (§ Règle de splitting, C-4-10 annoté). Symptômes
  grepés dans la fiche : « ventilation », `:35`, `403b05fe3`, « trois modules », « aucun avis » (les occurrences
  restantes sont l'historique du Change Log ou voulues). Mode : passe complète. Statut laissé `drafted` (MEDIUM+
  trouvés : une passe de plus).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée : la remédiation du commit `6a41db571`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 5 LOW (décompte avant remédiation), **tous remédiés**. MEDIUM, **deux recyclés** (nés de la
  remédiation P1) et un de la fiche d'origine reformulé par la P1 : (1) la phrase du solde « Aucune correction de TVA »
  (origine « sans correction de TVA », précisée par la remédiation M1) est fausse au cas (a) — l'escompte ou la perte
  diminue la contre-prestation (art. 41 LTVA), que 86-4a AC-14 code à l'activité et que le décompte compte → phrase
  « Aucune ligne de TVA : la vente a été comptabilisée TVA comprise, le solde l'est de même. », mêmes conditions
  d'affichage que la phrase de 85-5 (AC-3, tests, E2E, captures, notes de version, C-4b-8) ; (2) **recyclé (M6 de la
  P1)** : « les taux de l'écran passent par `tauxCourt` » contredit le formateur unique `formatVatRate(d, locale)` de
  85-4b (C-4b-12 de 85-4b) et la reprise croisée (« % » dans la clé de catalogue par locale) → Dev Notes réécrites,
  86-4b n'écrit aucun taux ; (3) **recyclé (M4 de la P1)** : le réemploi de `vatWarningText` laissait le rang de ligne
  à « l'adaptateur les traduit », alors que l'avertissement relu de l'écriture porte un rang **d'écriture** que
  l'écran ne sait pas traduire (la mauvaise ligne aurait été nommée) → position de la ligne du document rendue par
  86-4a, dépendance bloquante sinon (AC-4 (i), Dépendances, test, mutation M7, C-4b-7). LOW : lignes citées périmées
  introduites par la P1 (`vat-method-label.ts:34` → `:31`, `vat-code-visibility.ts:57` → `:61`,
  `JournalEntryForm.svelte:1855` → `:1856`) ; manuel `8{,}1~\%` → `8,1~\%` (forme du manuel et des fiches sœurs) ;
  conditions d'affichage de la phrase du solde non dites ; coexistence de l'avis d'avoir avec la phrase de 85-5 AC-11
  (a) non dite ; homonymie des `C-4b-k` avec ceux de 85-4b (note en tête des choix). Reprises croisées appliquées :
  format des taux (C-0-21, « % » de catalogue). Lignes recontrôlées à la tête `688ea255d` (aucun fichier de
  `frontend/` changé depuis `8c7e02042`). Valeurs grepées dans la fiche : « correction de TVA », `tauxCourt`, `:34`,
  `:57`, `:1855`, `8{,}` — restes voulus (texte écarté cité dans AC-3 et C-4b-8, historique du Change Log).
  **Signal de splitting** déclaré : deux MEDIUM recyclés ; C-0-18, aucune sortie, la dérogation en deux temps tient
  (§ Règle de splitting). Statut laissé `drafted` (MEDIUM trouvés : une passe de plus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée : la remédiation du commit `be4ddbdad`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 4 LOW (décompte avant remédiation), **tous remédiés**. MEDIUM : (1) **recyclé (remédiation M3 de la
  P2)** : « la position de la ligne du document » rendue par 86-4a n'est pas définie — l'avertissement est par groupe
  (86-3 C-3-3), une ligne de base d'écriture réunit toutes les lignes du document de même (compte, code) (86-4a AC-4), et
  un solde n'a pas de lignes → champ `documentLine` = première ligne du document source du groupe (facture soldée pour un
  solde), appel `vatWarningText({ ...w, line: w.documentLine }, [])` (AC-4 (i), Dépendances, test, M7, C-4b-7 précisé) ;
  (2) **recyclé (remédiation M2 de la P2)** : le formateur de taux offrait encore « un gabarit de catalogue dont le % est
  écrit dans la clé de chaque locale », ce que l'arbitrage C-0-24 interdit → `formatVatRate(d, locale)` seul (Dev Notes) ;
  (3) **reprise croisée de 86-3 P7 non appliquée (fiche d'origine)** : 86-4b déclarait `net-rate-method.ts` « neuf » alors
  que 86-3 (AC-14b, C-3-26) le crée avec `methodeAuTauxNet` → 86-4b y ajoute `auTauxNet` qui l'appelle, test étendu,
  Contexte, Dev Notes, T1, Dépendances, fichiers touchés. LOW : `data-testid` de l'avis non nommé
  (`vat-method-notice-{kind}`) ; `data-testid` et condition de nature de la phrase du solde non cités à 85-5 (relus à l'étape
  0, nom de repli `invoices-write-off-vat-note`, 85-5 AC-1) ; AC-3 réécrit lisiblement (phrase soudée) ; citation de la
  provenance `Article` renvoyée au test 6 de 86-4a. Lignes citées de la P2 relues au code (`vat-method-label.ts:31`,
  `vat-code-visibility.ts:61`, `JournalEntryForm.svelte:1856` et `:553`, `vat-entry-warnings.ts:40`, `product-helpers.ts:43`,
  `vat-code-select.ts:126-133` et `:168`, `vat-settings.api.ts:34`, `vat-settings.types.ts:58`, `WriteOffDialog.svelte:118`,
  `+page.svelte:106` et `:154`, `facturation.tex:230`) : justes. Valeurs grepées dans la fiche : « position de la ligne du
  document », `tauxCourt`, « catalogue dont », « neuf, testé », `net-rate-method` — restes voulus (historique, texte écarté
  cité). **Signal de splitting** : deux MEDIUM recyclés ; C-0-18, aucune sortie, dérogation en deux temps maintenue.
  Statut laissé `drafted` (MEDIUM trouvés : une passe de plus).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée : la remédiation du commit `f119fb46b`) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 1 LOW (décompte avant remédiation), **tous remédiés**. MEDIUM : (1) **recyclé (remédiation M1 de la
  P3)** : AC-4 (i), Dépendances, test et M7 attendaient de 86-4a un champ `documentLine`, et rendaient AC-4 (i)
  bloquante sans lui ; or 86-4a (validation P2, `cc6eede52`, AC-11 l. 233-238, C-4a-8) convertit `line` lui-même en
  position de document par la règle de 85-4a AC-6 (`85-4a-articles-factures-codes-serveur.md:242`) et ne rend aucun
  `documentLine` → l'écran recopie `line` tel quel, `vatWarningText(w, [], parId)` ; test et M7 réécrits (« Ligne 1 » pour
  `line = 1`, la conversion testée par 86-4a test 14) ; C-4b-7 annoté (nom `documentLine` retiré). (2) **recyclé
  (remédiation M1 de la P3)** : pour le solde, 86-4b nomme la ligne de la facture soldée, 86-4a C-4a-8 retire `line` →
  divergence déclarée, reprise demandée à 86-4a ; l'entrée du solde attend tant que `line` manque (aucun texte sans ligne,
  pas de second libellé) ; Dépendances et C-4b-7. LOW : l'appel prescrit omettait le résolveur `parId` de 86-3 AC-13
  (signature `vatWarningText(w, rangs, parId?)`, 86-3 l. 454) que la phrase suivante exige → ajouté. Vérifiés justes :
  `vat-entry-warnings.ts:40-46` et `fx-lines.ts:506-509` (`[]` → `null` → `w.line`), 86-3 AC-14b (l. 478-487,
  `methodeAuTauxNet(method: VatMethod | null | undefined)`), C-0-24 (registre l. 142-146), `product-helpers.ts:43`,
  `JournalEntryForm.svelte:1856` et `:553-557`, 85-5 AC-1 (l. 80, `corrects_vat`) et AC-11. Valeur grepée dans la fiche :
  `documentLine` — restes voulus (C-4b-7 annoté, historique du Change Log P3). **Signal de splitting** : deux MEDIUM
  recyclés (croisement avec la P2 de 86-4a) ; C-0-18, aucune sortie, dérogation en deux temps maintenue. Statut laissé
  `drafted` (MEDIUM trouvés : une passe de plus).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée : la remédiation du commit `4f6b94a5d`) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW (décompte avant remédiation), **tous remédiés**. LOW : (1) l'arbitrage **C-0-25** du registre
  (`10abb44ae`, écrit le même jour que la P4) tranche la divergence du solde que la P4 avait seulement « demandée » à
  86-4a : 86-4a rend `line` pour le solde ; AC-4 (i), Dépendances et C-4b-7 disaient encore « reprise demandée » et
  « l'entrée attend » → réécrits : l'écran recopie `line` aussi pour le solde, l'attente ne reste qu'une garde d'étape 0
  si `line` est encore absent. (2) reprise croisée (« tests qui figent un libellé fr-CH du sélecteur avec taux suivent
  l'espace insécable ») non encore appliquée à 86-4b → ajoutée aux tests de l'AC-2. Remédiation de la P4 vérifiée juste
  au code : `vat-entry-warnings.ts:40-46` (`sentIndexes` vide → `formIndexOfServerLine` rend `null` → `w.line` tel quel),
  `fx-lines.ts:506-509`, `JournalEntryForm.svelte:553` et `:1856`, `product-helpers.ts:43` (un paramètre, « 8.10% »), et aux
  fiches : 86-3 AC-13 (l. 454, `vatWarningText(w, rangs, parId?)`) et AC-14b, 85-4a AC-6 (l. 240-242, plus petite position
  des lignes chiffrées du code du groupe), 85-5 AC-1 (l. 80, `corrects_vat`), registre C-0-24 et C-0-25. Valeur grepée dans
  la fiche : `documentLine` (restes voulus : C-4b-7 annoté, Change Log P3 et P4), « reprise demandée » (restes voulus :
  historique P4). Aucun recyclage : les deux LOW viennent d'un arbitrage et d'une reprise postérieurs à la P4, non de sa
  remédiation. **Signal de splitting** : aucun nouveau ; C-0-18, aucune sortie, dérogation en deux temps maintenue. Aucun
  finding au-dessus de LOW : statut passé à `ready-for-dev`.
- 2026-12-17 — **Validation PP6 (reprise de l'Epic 85)** — passe de reprise, modèle B : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 5 LOW
  (décompte avant remédiation), tous remédiés. HIGH : l'AC-7 visait `SupplierInvoiceTotal.svelte` (qui ne rend que le TTC et
  l'avertissement sous le centime, `:33-46`) et omettait la fiche ; les parts sont dans `SupplierInvoiceForm.svelte`,
  `SupplierInvoiceLine.svelte` et `supplier-invoices/[id]/+page.svelte` → AC-7 réécrit sur l'inventaire de 85-7b C-7b-13
  (tableau des `data-testid`). MEDIUM : (1) AC-3, phrase et `data-testid` réels de 85-5 (`write-off-vat-note`,
  `WriteOffDialog.svelte:183`), faux repli `invoices-write-off-vat-note`, et aide des natures fausse au taux net
  (C-4b-10) ; (2) AC-1, phrase et testid de l'avoir de 85-5 (`invoice-credit-note-vat-note`) ; (3) AC-4 gardait les raisons
  `net_tax_rate` et `flat_rate` que 86-4a retire → retrait de la table et des clés ; (4) helper `vat-status-at.svelte.ts`
  doublon de `VatEntry.loadStatus` → seconde instance, aucun helper (C-4b-2) ; (5) textes de l'avis : libellé de méthode
  dans le fil de la phrase → après deux-points, et forme de la charte ME4 (ton information, `Notice` s'il est livré) ;
  (6) manuel : ancre `:230` fausse (→ `:339`) et six phrases de l'Epic 85 rendues fausses par 86-4a (AC-6). LOW : lignes
  citées périmées (`JournalEntryForm.svelte:1878`, `:561-565`, `vat-code-select.ts:223-230` et `:141-143`,
  `vat-entry-warnings.ts:43`, `WriteOffDialog.svelte:119`, `+page.svelte:123`, `:171`) ; `formatVatRate` n'existe plus
  (`formatSwissRate`, C-0-27 appliquée aux Dev Notes) ; renvois 85-7b (AC-3, AC-4, AC-5 → AC-7 à AC-11) ; specs voisines
  de l'E2E incomplètes ; case d'autoliquidation (C-4b-9, sonde). Points transmis : E86-17 sans objet ; E86-18 fait
  (`write-off-vat-note`) ; E86-19 fait (testids de C-7b-13) ; E86-21 fait par l'Epic 85 (`vat_lines.rs:307-322`, source
  `Article`) ; E86-23 fait (testid nommé) ; E86-24/28 `formatSwissRate`. Valeurs grepées : `vat-status-at`,
  `formatVatRate`, `SupplierInvoiceTotal`, `:230`, `net_tax_rate` — restes voulus (historique). Statut `drafted` (une
  passe ciblée suivra).
- 2026-12-17 — **Validation P7 (passe ciblée, modèle A)** (la remédiation du commit `02a7af7fd`, PP6 ; accord avec 86-4a
  vérifié sur son commit `87e18ba76`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW (décompte avant remédiation), **tous remédiés**.
  Remédiation PP6 vérifiée juste au code : AC-7 (inventaire C-7b-13 : `SupplierInvoiceLine.svelte:256`, `:356`, `:423-446`,
  `SupplierInvoiceForm.svelte:1578-1612`, fiche `:1338-1386`), AC-3 (`WriteOffDialog.svelte:180-189`, `write-off.ts:47-53`),
  AC-1 (`+page.svelte:2487`, `:123`, `:171`, `:202` ; `vat-entry.svelte.ts:68-84`), AC-4 (`invoice-warnings.ts:98-109`,
  `:200-216`), AC-6 (`facturation.tex:288`, `:339`, `:371`, `:1015`, `:1270` ; `factures-fournisseurs-et-paiements.tex:197`,
  `:233`), Dev Notes (`amount-format.ts:76`, `vat-rates-at-date.svelte.ts:120`, `ecriture-des-taux.test.ts:118`), charte
  (ME4, VO5, § 13). LOW : (1) l'aide des natures prenait un paramètre nommé `auTauxNet`, homonyme du prédicat de date de
  l'AC-1 → `venteSansLigneDeTva`, test et mutation M8 ; (2) l'avis recevait `vat.status` brut (T1, AC-1), qui garde la date
  d'avant pendant la lecture → statut gardé à la date du champ (`statusNow`, `InvoiceForm.svelte:777`), mutation M9 ;
  (3) retrait des raisons `net_tax_rate`/`flat_rate` sans les tests qui les énumèrent → `invoice-warnings.test.ts:133`,
  `:141-150`, `:294`, `:310`, `i18n-keys.test.ts:1902-1903` nommés (AC-4) ; (4) AC-5 et la table de correspondance
  renvoyaient à des « messages serveur » des raisons que 86-4a AC-24 (`87e18ba76`) déclare inexistants → aligné ;
  (5) AC-7 : ligne de `supplier-line-acquisition-rate` (`:256`) et clé de l'en-tête « Brut » de la fiche
  (`supplier-invoices-detail-col-gross`, `+page.svelte:1300`) nommées ; (6) C-4b-9 affirmait que les codes d'activité ne
  portent pas l'attribut d'autoliquidation, ce qu'aucune règle n'impose (`routes/vat_codes.rs:355-357`) → reformulé ;
  (7) test de l'aide : date au taux net et vente `separate_vat` ajouté. Valeurs grepées dans la fiche : `vat.status`
  (reste : la fiche fournisseur, déjà gardée sur la date, et le dialogue d'avoir, gardé), « messages serveur » (aucun reste),
  paramètre `auTauxNet` (aucun reste). Aucun recyclage au-dessus de LOW. Aucun finding au-dessus de LOW : statut
  `ready-for-dev`.

- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Identifiants : `parTdfn`, `methodeTdfn`, `ServiParTdfn`, `tdfn-method.ts`, `saleForm === "tdfn"`, clés `invoices-write-off-help-tdfn` et `invoices-write-off-vat-note-tdfn` ; prose « en TDFN » / « hors TDFN ». Ajout : encadré en tête. Statut `ready-for-dev` → `drafted`. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).
- 2026-12-17 — Validation P8 (passe ciblée, modèle B), sur le commit de renommage `08af8f06b` : décompte 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW. Axes exercés : chaque hunk du commit sur cette fiche (identifiants, clés `…-tdfn`, `saleForm: "tdfn"`) contre 86-4a (AC-2, AC-9, AC-13, AC-15 à AC-18, AC-22, tests de forme) et 86-3 (AC-14b, `methodeTdfn`) ; grep de la valeur (`taux net`, `net-rate`, `net_rate`, `AuTauxNet`, `auTauxNet`, `NetRate`) sur la fiche : restes hors Change Log tous au sens du taux (`VAT_NET_RATE_*`, avertissements de taux net) ou valeur de méthode `net_tax_rate` ; restes du Change Log voulus (historique) ; cohérence avec le fichier d'epic (paragraphe « Vocabulaire », ligne `saleForm`) et le registre (table des noms) ; décisions Q-3-8 à Q-3-10 sans effet sur cette fiche. Non exercés : code (aucune compilation). LOW remédié : « TDFN » des noms (`parTdfn`, `methodeTdfn`) couvre aussi le taux forfaitaire convenu, sans que la fiche le dise ; phrase ajoutée à l'encadré. Statut `drafted` → `ready-for-dev`.
- 2026-12-19 — **Renvoi de 86-4c approuvé par l'orchestrateur** (86-4c, section « Renvoi à 86-4b », C-4c-5 ; chemin
  « Paramètres → Codes TVA » jugé juste, écran existant, C-4c-4). Ajouté : **AC-8** (rendu par rôle du refus
  `VAT_CODE_NOT_VALID_FOR_METHOD` à `reason: "activity_missing"` dans le dialogue de validation de la fiche de facture :
  Administrateur, chemin à noms cliquables `/settings` et `/settings/vat-codes` ; autres rôles, « Demandez à
  l'administrateur de donner une activité au code « { $code } ». » ; notification sans lien ; repli sur `err.message`
  pour une autre raison ou sans `vatCode` ; clés `invoices-…` en quatre locales, Vitest, capture, phrase du manuel en
  `sec:facturer-tdfn`), cas **(f)** de `invoice-tdfn.spec.ts` (montage par l'API, non par SQL comme le disait le texte
  du renvoi : le harnais E2E n'a pas d'accès SQL), mutation **M10**, T1 (temps A), Tests prescrits Vitest, Captures,
  Dépendances (**86-4c**, bloquante pour l'AC-8 seul), notes de version. Ligne relue : `invoices/[id]/+page.svelte:244-251`,
  `:736-772` (branche par rôle `CONFIGURATION_REQUIRED`, `:761-768`). Le filtre de la proposition et du sélecteur va à
  86-3 (AC-3b, décision Q-4c-3) : rien à l'AC-2 de cette fiche. Statut : **`drafted`** (une passe de validation suivra).
- 2026-12-19 — Validation P9 (passe ciblée, modèle B), sur `36756562c` : décompte 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. Axes exercés : AC-8 contre `invoices/[id]/+page.svelte` (`:136`, `:244-251`, `:285`, `:735-772`, `:2252-2300`), routes `/settings` (carte « Codes TVA », `:1434`) et `/settings/vat-codes` (existent ; redirection non-Admin), charte VO7 (`:143`, Q-3-7), montage de (f) par `PUT …/vat-codes` (`activityId` null admis, `vat_codes.rs:492-499`), dépendance 86-4c, cohérence 86-3 AC-13 ; grep de la valeur `activity_missing` / `Codes TVA`. Non exercés : code (aucune compilation), E2E. LOW remédiés : (1) rendu de AC-8 sous-spécifié (chaîne `validateError` en texte, liens impossibles) : paragraphe « Rendu » ; (2) aide du solde inexacte pour la vente TDFN taxée sans activité (demande de la passe P1 de 86-4c) : limite assumée écrite à l'AC-3. Copies : 86-4c C-4c-6 (déjà énoncée), 86-3 sans objet. Statut `drafted` → `ready-for-dev`.
- 2026-12-19 — **Renvois de 86-4c (AC-y, AC-z)** (section « Renvoi à 86-4b » de 86-4c, second temps : AC-16, AC-20 ;
  commit de 86-4c `9d9eec66b`). Ajoutés : **AC-9** (renvoi AC-y) — rendu du refus `VAT_CODE_NOT_VALID_FOR_METHOD` à
  `reason: "option_not_allowed"` sur le modèle de l'AC-8 : phrase d'écran qui nomme le code et donne le remède
  (« choisissez un code sans option »), la même pour tous les rôles, sans lien ; repli sur `err.message` sans
  `vatCode` ; clé `invoices-…` en quatre locales ; Vitest, capture, cas **(g)** de `invoice-tdfn.spec.ts` (montage par
  l'API, non par SQL comme le disait le renvoi), phrase du manuel ; **C-4b-11** (phrase d'écran plutôt que le message
  du serveur, qui ne nomme que la TDFN). **AC-10** (renvoi AC-z) — `writeOffNatureHelp` reçoit `saleVatIncluded ===
  true` (prop neuve de `WriteOffDialog`) au lieu de `saleForm === "tdfn" && saleHasActivityCode === true` ; la phrase
  `write-off-vat-note` garde sa condition ; Vitest des trois cas (code d'activité, taxé sans activité, exportations
  seules) et prop absente ; capture. **La limite écrite à l'AC-3 par la passe P9 est retirée** (remplacée par le
  renvoi à l'AC-10) ; AC-3 (définition de `venteSansLigneDeTva`), AC-8 (repli « sans cette raison ni celle de
  l'AC-9 »), T0, T1, Tests prescrits, mutations **M11 à M13**, Dépendances (ligne 86-4c), Captures, notes de version,
  C-4-13 et C-4b-10 annotés. Valeurs grepées dans la fiche : `venteSansLigneDeTva`, « Limite assumée »,
  `saleHasActivityCode === true` (restes voulus : condition de la phrase, AC-10 « et non plus », M12, historique).
  Ligne relue : `write-off.ts:47-53` (`writeOffNatureHelp(nature)`, un paramètre aujourd'hui) ; les autres lignes
  citées sont celles de l'AC-8 et de 86-4c. Statut `ready-for-dev` →
  **`drafted`** (une passe de validation suivra).
- 2026-12-19 — **Validation P10 (passe ciblée, modèle B)**, sur `2838e2a7a` : décompte 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  2 LOW, **tous remédiés**. MEDIUM : le test `WriteOffDialog.test.ts` des « Tests prescrits » attendait l'aide
  « L'écart diminue… » sur `saleForm = "tdfn"` et `saleHasActivityCode = true` seuls, alors que l'AC-10 la fait suivre
  `saleVatIncluded` (le test prescrit aurait rougi, ou figé l'ancienne condition) : la prop est posée au test. LOW :
  (1) cas « exportations seules » de l'AC-10 sans `saleHasActivityCode` explicite : posé à `false` ; (2) AC-9 muet sur
  le refus après la réinstallation du jeu suisse (rang 4, sans `reason`, 86-4c AC-16) : une phrase le renvoie à la
  sonde « `reason` absente ». Axes exercés : AC-9 et AC-10 contre 86-4c (AC-16, AC-20, C-4c-10, C-4c-6, section « Renvoi
  à 86-4b », forfait par décision du coordinateur), code `invoices/[id]/+page.svelte:243-251, 736-772`,
  `write-off.ts:47-53` ; grep de la valeur `saleHasActivityCode`, `venteSansLigneDeTva`, `écart diminue`,
  `write-off-help` (autres sites justes) ; charte VO7 (aucun lien, aucun contrôle neuf) ; C-4b-10, C-4b-11, M11 à M13,
  Dépendances. Non exercés : code livré (86-4c non encore développée, `saleVatIncluded` absent du code), E2E, PDF.
  Statut `drafted` (un MEDIUM trouvé : une passe de plus).
- 2026-12-19 — **Validation P11 (passe ciblée, modèle A)**, sur `645dcc8f8` : décompte 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  2 LOW (un remédié ici, un signalé hors fiche). Les trois changements de la P10 sont justes : la phrase de l'AC-9
  (rang 4 sans `reason` après la réinstallation → `err.message`) concorde avec 86-4c AC-16 et le test 11, et avec le
  code (`invoices/[id]/+page.svelte:747` `validateError = err.message`, `:750-754` ligne nommée par
  `REFUS_DE_LIGNE_A_LA_VALIDATION`, `:244-251`) ; `saleHasActivityCode = false` au cas des exportations seules
  concorde avec l'AC-3 et l'AC-10 ; la prop `saleVatIncluded` au test de `WriteOffDialog` concorde avec l'AC-10, les
  mutations M12 et M13. LOW (1), remédié : le résumé des tests de l'AC-9 aux « Tests prescrits » ne portait pas la
  sonde « `reason` absente » sur laquelle s'appuie la phrase neuve de l'AC-9 : ajoutée. LOW (2), hors fiche :
  86-4c (`:236` AC-16, `:512` renvoi AC-y) dit encore que 86-4b rend le message du serveur pour `option_not_allowed`,
  ce que C-4b-11 et l'AC-9 remplacent par une phrase d'écran : signalé à l'orchestrateur. Valeurs grepées :
  `saleVatIncluded`, `écart diminue`, `venteSansLigneDeTva`, `rang 4`, `reason` absente, `message du serveur`.
  Statut `drafted` → **`ready-for-dev`** (rien au-dessus de LOW).
- 2026-12-21 — **Reprise de la revue d'intégration de 86-3** (fusion `1eaa5804d`, MEDIUM-2 ; reprise « Pour 86-4b » de
  `reprises-croisees.md`). L'AC-4 (i) et son test faisaient passer les deux codes de taux net par
  `vatWarningText(w, [], parId)`, sans le quatrième argument (`peutAllerAuxActivites`, défaut `false`) : le bandeau de la
  facture, de l'avoir et du solde aurait dit « demandez à l'administrateur… » à l'Administrateur, contre la règle VO7
  (86-3 AC-14, Q-3-7), que la fiche applique déjà au refus `activity_missing` (AC-8). Amendés : AC-4 (i) —
  `vatWarningSegments(w, [], parId, peutAllerAuxActivites(authState.currentUser?.role))`, rendu par morceaux au bandeau
  (noms du chemin liés), `vatWarningText` avec le même argument pour une notification ; test de la table — Administrateur
  (chemin, trois liens) et Comptable (« demandez… », aucun lien), rouge sans le quatrième argument. Le même défaut,
  au compte rendu d'acceptation (`VatAcceptWarnings.svelte`), est corrigé par le correctif d'epic `fix(86)` de la
  même reprise. Statut inchangé (`ready-for-dev`).

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation) — *appliquée à la reprise PP6 (Dev Notes, taux) ; gardée pour l'historique*

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.

- 2026-12-23 — **Développement** (deux temps, C-4-10) : temps A `615a987d3`, temps B `0c79bc270`, E2E `a12aafae1`,
  manuel `71a558eeb`, garde `6ec627875`. Étape 0 et lignes lues : Dev Agent Record. Choix neufs C-4b-12 à C-4b-18.
  Gates : Dev Agent Record (fmt, clippy, nextest ciblée 115/115, front 11042 tests, E2E partiel 66 + 1 rejoué 7/7).
  Statut `ready-for-dev` → **`review`** (deux revues de code complètes à suivre, une par temps).
- 2026-12-23 — **Remédiation de la revue de code P1** (temps A 0/0/0/3, temps B 0/0/1/3). B-MEDIUM-1 : phrase et aide
  du solde sur une seule condition (`saleForm === "tdfn" && saleVatIncluded === true`, C-4b-19, C-4b-10 annoté) ; test
  « vente taxée sans activité » réécrit, vu rouge avant le correctif ; manuel (`facturation.tex`, solde en TDFN) précisé
  pour la vente taxée sans activité et la vente aux seules exportations. B-LOW-1 : garde de date de l'avis d'avoir
  exercée dans les deux sens (promesse différée, dialogue rouvert le lendemain), vue rouge sans la garde. *(Annoté le
  2026-12-23, passe ciblée P2, LOW-2 : seul le sens TDFN → effective est vu rouge sans la garde ; le sens effective →
  TDFN reste vert sans elle et ne garde que l'attente de la réponse de la date nouvelle.)* A-LOW-1 :
  le test M9 prescrit renommé, Dev Agent Record corrigé (seul le sens TDFN → date en vol garde M9). A-LOW-2 : captures
  11 et 13 refaites en page entière, en-tête collant figé. A-LOW-3 : indentation. B-LOW-2 (avis sous la phrase de 85-5)
  **laissé** : l'AC-1 prescrit sa place, sous la phrase, et les deux sont vraies au cas (a) (codes recopiés, TVA
  comprise) ; un réordonnancement est une décision de texte du décideur, non un défaut. B-LOW-3 : renvoyé à 86-9 par le
  coordinateur, non touché.
- 2026-12-23 — **LOW de la passe ciblée P2** (0/0/0/2, boucle close) : annotations datées, renvoyées à C-4b-19, aux
  endroits de la fiche qui donnaient encore la phrase de 85-5 pour une vente TDFN taxée sans activité (AC-3, AC-10,
  tests prescrits, M13, non-régression) ; note de version réécrite (« comptabilisée TVA comprise, avec ou sans code
  d'activité ») ; commentaire du second test de la garde de l'avoir (ce qu'il garde, paramètre `lendemain` non lu) et
  correction du Change Log (seul le sens TDFN → effective vu rouge). Aucune ligne exécutable. Statut `review`.
