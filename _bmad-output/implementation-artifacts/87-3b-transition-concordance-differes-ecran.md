# Story 87-3b : Transition et concordance des comptes différés, l'écran

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception de la TVA opposable). Fiche écrite le
2026-12-10 en mode non interactif, à partir de `epic/tva-7-recu` (tête `061a2389e`), avant la fiche sœur 87-3a (serveur) ;
**réalignée à la validation P1 sur 87-3a telle qu'elle est écrite** (AC-6, AC-7, AC-13, AC-14, AC-16, AC-17, AC-19 de
87-3a ; lignes du code citées à la tête `bdc35ecfb`). Les formes de réponse restent à recontrôler à l'étape 0 (T0) sur le
code livré de 87-3a. Story déjà découpée au kickoff : elle ne se découpe pas davantage (frontend seul). Choix et questions
produit sous C-3b-k et Q-3b-k, à reporter au registre par l'orchestrateur.*

## Story

En tant que **comptable d'une société qui change de mode de décompte (convenu ↔ reçu) en début d'année**,
je veux **voir, quand le mode de l'année change, la proposition d'écritures de transition de l'art. 106 OTVA — pièce par
pièce, créances et dettes ouvertes au 31 décembre —, la confirmer en un geste et suivre les liens vers les écritures ; et
voir à l'écran de concordance si le solde des comptes différés s'explique par les pièces ouvertes**,
afin de **ne pas oublier la correction du changement de mode, de la contrôler avant de la passer, et de repérer un écart des
comptes différés avant de déposer le décompte**.

- Epic **87**, partie écran de la story **7.3** de la conception (§ 2.3, § 3.2, § 12 TVA-7). Serveur : fiche sœur
  `87-3a-transition-concordance-differes-serveur.md`.
- **Issues** : commits `refs` seulement ; aucune issue fermée.
- **Aucune migration, aucune route neuve, aucun Rust** (hors le texte d'un libellé, AC-8) : cette story lit et écrit par
  les routes de 87-3a. Zones : écran des réglages (`features/vat-settings/`), dossier de fonctionnalité neuf
  `features/vat-mode-transition/`, écran du décompte et concordance (`features/vat-form/`), fiche fournisseur
  (`features/supplier-invoices/`, deux cas d'un motif, sites 7 et 8 de l'AC-5, ajoutés à l'étape 0), plus catalogues
  i18n, manuel FR, E2E : **quatre zones de code** (réglages, dossier neuf, décompte et concordance, fiche
  fournisseur), plus catalogues, manuel et E2E, dans la borne de cinq modules ; aucune dérogation (si T0 trouve le
  motif dans la queue d'annulation d'un règlement, site 9, `shared/utils/` en ferait une sixième : dérogation écrite
  alors au Change Log, ajout d'un cas sans logique).

## Contexte

- **La transition est « toujours proposée, jamais passée seule »** (conception § 2.3, § 0 principe 6 ; consignes de
  l'epic : Kesh propose, l'utilisateur confirme). Droit : art. 106 OTVA (`droit-tva.md` § 2) — du reçu au convenu, la
  période suivante impose les créances ouvertes et déduit l'impôt préalable des dettes ouvertes ; du convenu au reçu,
  elle fait l'inverse ; en TDFN ou au taux forfaitaire, et pour tout changement de méthode (art. 79, 81 et 107 OTVA), non servi : `reason = method_not_served` (petit epic dédié après les Epics 86 et 87). Le sens exact des corrections est
  la table du Contexte de 87-3a (C-3a-1).
- **Ce que sert 87-3a** (fiche, AC-6, AC-7, AC-13) :
  - `GET /api/v1/vat-transitions/{year}` (tout rôle) : `{ year, direction (agreed_to_received | received_to_agreed |
    null), reason (null | year_not_set | previous_year_not_set | same_consideration | method_not_served), entryDate,
    posted (null | { postedAt, postedBy, entries[{ journalEntryId, entryNumber, pieceKind, pieceId }] }), proposal (null
    | { fingerprint, pieces[{ kind (invoice | supplierInvoice), id, label, due, lines[{ accountId (nul si non résolu), accountNumber (idem), debit,
    credit, vat { codeId, role, group, baseAmount } }] }], ignored[{ kind, id, label, reason (not_coded |
    already_deferred | inconsistent_remaining) }], totals { taxDue, inputTax } }), blockers[] }` ; `proposal` est nul
    quand `reason` ou `posted` ne l'est pas. `blockers` (liste close, ordre fixe) : `year_not_started`,
    `vat_payable_account_missing`, `vat_recoverable_account_missing`, `deferred_account_missing`,
    `deferred_account_ambiguous`, `fiscal_year_unavailable`, `period_filed`, `not_registered_at_date`.
  - `POST /api/v1/vat-transitions/{year}`, corps `{ "proposalFingerprint": "…" }`, Administrateur et Comptable (clé
    `read-write`) ; **une écriture par pièce**, toutes ou aucune (C-3a-8) ; `201` = la vue du `GET` relue, `posted`
    rempli. Refus : `400 VAT_TRANSITION_NOT_APPLICABLE` (`details.reason`), `409 VAT_TRANSITION_NOT_YET_DUE` (`details {
    year, entryDate }`, avant le 1.1.N de Zurich, C-3a-12), `409 VAT_TRANSITION_ALREADY_POSTED` (`details { year,
    entries }`), `409 VAT_TRANSITION_PROPOSAL_CHANGED` (`details.year`, empreinte périmée, C-3a-7), et ceux de la création
    d'écriture (exercice, verrou de période, `409 VAT_PERIOD_FILED`, `ACCOUNT_FROZEN`, contrôles de l'Epic 81, refus du
    compte différé de 87-1a). Annulation : contre-passation ordinaire de **chaque** écriture (AC-8 de 87-3a) ;
    contre-passer la transition d'une pièce que des règlements ont suivie fausse la TVA (angle mort **A-7** de 87-3a).
  - Bloc **`deferredAccounts`** de `GET /api/v1/vat-periods/{year}/{period}/concordance` (AC-13 de 87-3a), champ
    facultatif de la réponse, présent quand l'année est en reçu ou qu'un compte différé a un solde non nul à la fin de la
    période : `asOf`, `accounts[]` (`accountId`, `number`, `name`, `balance`, et par compte `openPieces` et `difference`),
    `discrepancies[]` (`{ kind (unattributed_line | closed_piece_remaining | negative_remaining | reversed_after_date),
    accountId, amount, entryId?, lineId?, pieces?[{ kind, id }] }`), `status` propre (`balanced` | `discrepancies`) ;
    invariant serveur : `difference` d'un compte = Σ `amount` de ses écarts. Le rapprochement est **structurel**
    (C-3a-14) : il ne recalcule pas la TVA différée attendue d'une pièce (angle mort A-8).
  - **Levée de `ConsiderationNotServed` pour la méthode effective** (AC-19 de 87-3a, C-0-10) : le formulaire, la
    liste des périodes, la concordance et le dépôt servent une année en reçu **en méthode effective** ; la concordance
    d'une telle période est donc atteinte depuis l'écran du décompte. La TDFN et le taux forfaitaire en reçu restent
    refusés (`method_not_served` avant l'Epic 86, `consideration_not_served` après 86-5a1 : AC-19 de 87-3a).
  - **Refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE`** (AC-11 de 87-3a) : rendu **par code** dans les vues de
    lecture des motifs (fiche fournisseur : annulation, repassage en brouillon) ; ses libellés d'écran sont de cette
    story (AC-5, sites 7 à 9).
- **Ce qui existe à l'écran et se réemploie (DRY)** :
  - le **patron « aperçu puis confirmation »** : `lib/features/fiscal-years/RevaluationPanel.svelte` (37-5 ; jeton de
    lecture `const token = ++request` `:102`, `:119`) ; client `fiscal-years.api.ts:64-77` (`previewRevaluation`,
    `postRevaluation`) ;
  - l'**écran des réglages** `features/vat-settings/VatSettingsScreen.svelte` (tableau des années `:441-488`, bouton
    *Modifier* `:474`, formulaire d'année `:500-663`, **encore un dialogue** (`Dialog.Root`) sur la branche, qui
    deviendra le panneau `vat-settings-year-panel` par 87-1b AC-3 bis, non encore fusionnée ; simulation puis enregistrement `:241-250`) — écran réservé à
    l'Administrateur ;
  - l'**écran du décompte** `features/vat-form/VatFormScreen.svelte` (lignes relues à l'étape 0 du 2026-12-17, après
    les Epics 104 et 85) : section de dépôt **`VatFilingSection`** (104-5, `features/vat-returns/VatFilingSection.svelte`,
    montée `:539` sous `{#if year !== null}`, **avant** le bloc de la période : dépôt, pièces `VatReturnDocumentsPanel`,
    écriture de décompte `VatReturnSettlementPanel`, paiement `VatReturnPaymentPanel`), puis bloc d'une période
    `{:else if list && periodInfo && year !== null && period !== null}` (`:555`), refus d'une période `{#if unavailable}`
    / `vat-form-unavailable` (`:603`, branche `consideration_not_served` `:609`), section de concordance montée `:654`
    dans la branche `{:else if form}` ;
  - la **concordance** `features/vat-form/VatConcordanceSection.svelte` (83-3b, 363 lignes depuis 104-6 ; résumé
    `vat-concordance-summary` `:179`, statut `:200`, comptes lus `:205`, avis des comptes désignés `:218`, liste des
    écarts `:230` (`{#if data.discrepancies.length > 0}` ; tableau `vat-concordance-table` `:232`), puis bloc des
    **écritures de décompte écartées** `settlementEntries` de 104-6 (ex-tva4b-6, AC-20, commit `702f838f5` ; la part
    serveur, `settlement_entries`, est de 104-2), `:111`, `:303-350` (commentaire `:303`, `{/if}` `:350`), suivi de
    l'aide `vat-concordance-uncoded-help` `:352-361` (`{#if sansCode}` à `{/if}`), `</section>` `:363`) avec son client `vat-concordance.api.ts` et ses types
    `vat-concordance.types.ts` (`settlementEntries` `:88-121`) ; somme décimale `sumAmounts` (`vat-form-sum.ts:17`) ; lien d'écriture `EntryLink`
    (`lib/shared/navigation/EntryLink.svelte`) ; lien de compte `AccountLink` (`lib/features/reports/AccountLink.svelte`) ;
    formateur `formatReportAmount` (`reports.api.ts:256`) ; date `formatSwissDate` (`lib/shared/utils/swiss-date.ts:69`) ;
    adresse de l'écran du décompte `buildVatFormSearch` (`vat-form-url.ts:62`) ;
  - le droit d'écrire un décompte : `canWriteVatReturns` (`features/vat-returns/vat-returns-access.ts:10`, Administrateur
    et Comptable) — les mêmes rôles que le `POST` de 87-3a (AC-18) ;
  - l'**issue inconnue** d'une écriture qu'un rejeu doublerait : `isSettlementOutcomeUnknown`
    (`lib/shared/utils/unknown-outcome.ts:75` ; réseau, délai, 5xx, erreur qui n'est pas une `ApiError`) ;
  - erreurs : `isApiError` (`api-error.ts:20`), `errorMessageOf` (`error-message.ts:59`).
- **L'avertissement d'Epic 81 `TRANSITION_ENTRIES_NOT_PROPOSED`** (`vat_settings.rs:692`, libellé
  `vat-settings-warning-transition-entries-not-proposed`, `vat-settings-labels.ts:42` : « Année { $year } : Kesh ne
  propose pas encore les écritures de transition du changement de méthode ou de mode. ») : 87-3a (AC-14) cesse de
  l'émettre pour le mode ; il reste émis pour un changement de méthode jusqu'à l'epic dédié aux transitions de
  méthode, qui le retirera. Le **texte** suit ici (AC-8). `CONSIDERATION_TOO_SHORT` (art. 39 al. 3) n'est pas touché.
- **Les transitions de méthode** (ex-86-8, sortie de l'Epic 86, `moved`) vont à un petit epic dédié après les Epics 86
  et 87 (fichier d'epic 87, « Hors epic ») ; son écran prévoyait un dialogue `VatTransitionsDialog.svelte`, un bouton
  de ligne pour un changement de **méthode**, le préfixe i18n `vat-transitions-` et l'E2E `vat-transitions.spec.ts` ;
  87-3a nomme ses messages de refus `vat-transitions-*` (AC-16). Cette story prend donc des noms distincts
  (`vat-mode-transition`, C-3b-7), comme 87-3a son module (`vat_mode_transition.rs`, C-3a-6) ; la coexistence des deux
  écrans est l'affaire de l'epic dédié, non de cette story.

## Critères d'acceptation

### A. Le panneau de transition

1. **AC-1 — Dossier, client et types.** Dossier neuf `frontend/src/lib/features/vat-mode-transition/` (clés
   `vat-mode-transition-*`, règle de propriété du lint) : `vat-mode-transition.api.ts` (`getVatModeTransition(year)`,
   `postVatModeTransition(year, { proposalFingerprint })`), `vat-mode-transition.types.ts` (miroir exact de la réponse de
   87-3a, champs recopiés tels quels, listes fermées avec repli `string` : `direction`, `reason`, `kind`, `ignored.reason`,
   `blockers`, `vat.role`), `vat-mode-transition-labels.ts` (sens, motifs `reason`, genres de pièce, motifs d'une pièce
   ignorée, blocages), `vat-mode-transition-state.ts` (fonction pure `etatDeLaTransition(vue)` → `not_applicable` |
   `proposed` | `posted`, AC-2), `VatModeTransitionPanel.svelte`. Les montants sont des **chaînes décimales**, jamais
   converties en `number`.
2. **AC-2 — Lecture et états.** `VatModeTransitionPanel` (props `year`, `context: 'settings' | 'return'`)
   (`data-testid="vat-mode-transition-panel"`, `id="vat-mode-transition"`, cible du défilement de l'AC-10 et de l'AC-5) lit
   `GET /vat-transitions/{year}` à son montage et à chaque changement de `year` (jeton de la dernière requête, patron de
   `RevaluationPanel` : une réponse tardive d'une autre année est ignorée — test à deux requêtes en vol). États :
   *chargement* (`role="status"`) ; *erreur* (message d'erreur commun, avec un bouton *Réessayer* qui relit ; **le reste de l'écran reste lisible**) ; puis l'état
   dérivé par `etatDeLaTransition` — **`posted` si `posted` est non nul** (même si `reason` l'est aussi), sinon
   **`not_applicable` si `reason` est non nul**, sinon **`proposed`** (`proposal` non nul ; une vue sans aucun des trois,
   contraire au contrat, s'affiche en erreur sans planter).
   - `not_applicable` : en `settings`, une phrase par motif — `year_not_set` (« L'année *N* n'est pas réglée »),
     `previous_year_not_set` (« L'année *N − 1* n'est pas réglée : Kesh ne sait pas si le mode change »),
     `same_consideration` (« Le mode ne change pas : aucune transition à passer pour *N* »), `method_not_served`
     (« La transition d'une année en méthode des taux de la dette fiscale nette ou des taux forfaitaires, ou d'un
     changement de méthode (art. 79, 81 et 107 OTVA), n'est pas encore proposée par Kesh ») ; motif inconnu : code brut.
     En `return`, **rien**, sauf `method_not_served`, signalé par la même phrase (le mode change, Kesh ne le corrige
     pas : le taire cacherait un manque).
   - `posted` : « La transition *du convenu au reçu* au 1er janvier *N* est passée le *postedAt* » (`formatSwissDateTime`,
     `postedAt` étant un horodatage ; `postedBy` n'est affiché que s'il se lit comme un nom, T0 en relit la forme) — **le
     sens ne se lit que si `direction` est non nul** : quand `reason` est aussi non nul (le mode a été rechangé), `direction`
     est nul (87-3a, AC-6 : le sens n'est servi qu'avec une proposition possible) et la phrase se dit sans sens : « La
     transition du changement de mode de *N* au 1er janvier *N* est passée le *postedAt* » (C-3b-10) ; puis la **liste des
     écritures** (`posted.entries[]` : `EntryLink` par `journalEntryId`, libellé `entryNumber`, et la pièce par
     `pieceKind`/`pieceId`, lien vers la facture ou la facture fournisseur) ; **aucun bouton de confirmation** ; une phrase
     dit comment l'annuler — contre-passer **chacune** de ces écritures (C-0-7) — **et la limite A-7** : « À faire avant
     tout règlement de ces pièces : contre-passer la transition d'une pièce déjà réglée depuis fausserait sa TVA. » Si
     `reason` est aussi non nul (le mode a été changé de nouveau depuis), une phrase le **signale** : « Le mode de *N* ne
     diffère plus de celui de *N − 1* : cette transition ne correspond plus aux réglages ; contre-passez-la si le
     changement est abandonné » (signaler, jamais bloquer).
   - `proposed` : voir AC-3.
3. **AC-3 — L'aperçu pièce par pièce.** En `proposed`, le panneau montre : le **sens** (libellé de `direction`), la
   **date de l'écriture** (`entryDate`, format suisse), une phrase d'aide **par sens** — *du convenu au reçu* : « La TVA
   des créances ouvertes au 31 décembre, déjà déclarée, est retirée de la TVA due et portée au compte de TVA différée ;
   l'impôt préalable des dettes ouvertes, déjà déduit, est repris de même. Elle sera déclarée au paiement. » ; *du reçu au
   convenu* : « La TVA encore différée des créances ouvertes est imposée, et l'impôt préalable différé des dettes
   ouvertes est déduit, au 1er janvier : les paiements suivants ne transféreront plus rien. » ; et dans les deux : « Une
   écriture par pièce ; rien n'est passé sans votre confirmation. » Puis un **tableau** par pièce (`proposal.pieces[]`) :
   genre (facture client / facture fournisseur, libellé de `kind`), pièce (`label`, lien `/invoices/{id}` ou
   `/supplier-invoices/{id}` selon `kind`), reste dû (`due`), et sous chaque pièce ses **lignes** (compte
   `accountNumber` par `AccountLink`, période du lien `at={{ date: entryDate }}`, débit, crédit, rôle de ligne, base déclarée `vat.baseAmount`, code par `vat.codeId`
   résolu par la liste des codes de la société lue une fois — `listVatCodes(entryDate)`, `vat-codes.api.ts:31` —,
   identifiant brut s'il ne se résout pas ; aucun code en dur) ; **une ligne dont le compte cible n'est pas résolu**
   (l'un des blocages de compte de l'AC-4 — `vat_payable_account_missing`, `vat_recoverable_account_missing`,
   `deferred_account_missing`, `deferred_account_ambiguous` —, 87-3a AC-6, C-3a-16) arrive avec `accountId` et `accountNumber` à `null` : elle
   s'affiche **sans lien** (`AccountLink` n'est pas monté), le numéro remplacé par « compte à désigner », jamais « null »
   ni un lien cassé ; **pied** : `totals.taxDue` et `totals.inputTax` **lus de la réponse, jamais recalculés** (C-3b-5 ;
   signe affiché tel que servi — **négatifs** du convenu au reçu, positifs du reçu au convenu, 87-3a AC-6 ; aucune
   valeur absolue, aucun signe ajouté). **Aucune pagination** (test de 1 500 pièces simulées, toutes rendues). Puis, si
   `proposal.ignored[]` est non vide, la liste **« Pièces non corrigées »** : genre, pièce (lien), motif — `not_coded` :
   « non codée : recodez-la d'abord » avec le lien *Recoder la TVA des écritures* (`/journal-entries/vat-recoding`) ;
   `already_deferred` : « porte déjà de la TVA différée » ; `inconsistent_remaining` : « reste différé incohérent : voyez
   la concordance » ; motif inconnu : code brut. Une proposition sans pièce (`pieces` vide) : « Aucune créance ni dette
   ouverte à corriger au 31 décembre » (et la liste des ignorées si elle existe) ; **le bouton de confirmation n'est pas
   offert** (aucune écriture à vide). Les libellés de pièce et tout texte de serveur sont rendus comme **texte** (jamais
   en HTML ; test avec `<b>x</b>`).
4. **AC-4 — Les blocages.** Si `blockers` est non vide, chaque blocage s'affiche par une phrase et son remède, **avant**
   le bouton, qui est alors **désactivé** (patron de `RevaluationPanel` : bouton désactivé tant qu'un refus est connu) :
   `year_not_started` : « La transition se confirme à partir du 1er janvier *N* (*entryDate*) ; l'aperçu est déjà
   lisible » ; `vat_payable_account_missing` / `vat_recoverable_account_missing` : compte de TVA due ou d'impôt préalable
   à désigner, lien *Administration → Facturation* (`/settings/invoicing`) ; `deferred_account_missing` /
   `deferred_account_ambiguous` : un seul compte par rôle différé, lien *Plan comptable* (`/accounts`) et *Paramètres →
   TVA* (`/settings/vat`, bloc des comptes différés de 87-1b) ; `fiscal_year_unavailable` : lien *Paramètres → Exercices*
   (`/settings/fiscal-years`) ; `period_filed` : « la période qui contient le 1er janvier *N* est déposée : rouvrez-la
   d'abord », lien vers l'écran du décompte de cette période ; `not_registered_at_date` : « la société n'est pas
   assujettie au 1er janvier *N* » ; blocage inconnu : code brut, bouton désactivé. Les liens d'administration ne sont
   rendus qu'à l'Administrateur ; les autres rôles lisent la phrase.
5. **AC-5 — Les sites de l'écran : inventaire fermé** (où le panneau se monte, et où s'affiche le refus neuf de 87-3a).
   | # | Site | Contexte | Résolution |
   |---|---|---|---|
   | 1 | `VatSettingsScreen.svelte`, tableau des années : un bouton *Transition* (`data-testid="vat-mode-transition-open-{year}"`) dans la cellule *Actions* de chaque ligne dont le mode **diffère** de celui de la ligne de l'année *N − 1* présente au tableau (indication d'affichage ; le serveur reste juge) ; le clic ouvre le panneau de **cette** année **dans la page**, sous le tableau, et le fait défiler dans la vue (patron de `showUncounted`, `VatFormScreen.svelte:432-436`) | `settings` | monté, une balise |
   | 2 | `VatSettingsScreen.svelte`, **après l'enregistrement réel** (non la simulation) d'une année dont le mode diffère de celui de *N − 1* : le panneau s'ouvre de lui-même sur cette année, sous le tableau, avec un message « Le mode change : vérifiez la transition » ; le formulaire d'année (panneau `vat-settings-year-panel`, 87-1b AC-3 bis) se referme d'abord | `settings` | monté (même balise, `year` posé par l'enregistrement) ; **angle mort assumé** : modifier le mode de l'année *N − 1* peut changer la transition de *N* sans rouvrir son panneau — le bouton de ligne de *N* reste le chemin |
   | 3 | `VatFormScreen.svelte`, **première période de l'année** (`period === 1`, quelle que soit la périodicité) : panneau monté sous `{#if year !== null && period === 1}`, **avant** `VatFilingSection` (`:539`, site 3 bis) et donc **hors** du bloc `{:else if list && periodInfo && year !== null && period !== null}` (`:555`) — premier élément sous les sélecteurs **après** le message `returnIdError` (`vat-form-return-id-error`, `:533-536`, une erreur de l'adresse qui doit rester en tête), visible même quand la période est refusée (`{#if unavailable}`, `:603`), que le formulaire est en erreur ou que la liste est en chargement | `return` | monté, une balise |
   | 3 bis | `VatFilingSection.svelte` (104-5 : dépôt, pièces, écriture de décompte, paiement), montée **avant** le bloc de la période (`VatFormScreen.svelte:539`) | `return` | **résolu par l'ordre** : le panneau du site 3 est placé au-dessus, l'utilisateur voit la transition proposée avant de pouvoir déposer ou comptabiliser la période 1 de *N* (après dépôt, la transition serait bloquée par `period_filed`, AC-4) ; aucune balise dans `VatFilingSection`, rien n'y change ; test d'ordre du DOM (panneau avant la section de dépôt) |
   | 4 | concordance de **toute** période de l'année *N* | — | **signal**, non panneau : AC-10 (phrase et lien vers le site 3) |
   | 5 | autres écrans (rapports, journal, tableau de bord) | — | **angle mort assumé** : la transition est une opération du début d'année ; un rappel au tableau de bord est une question produit (Q-3b-2) |
   | 6 | API / clés API | — | hors périmètre : routes de 87-3a (`GET` aux clés, `POST` aux clés `read-write`) |
   | 7 | fiche fournisseur, **annulation** : `features/supplier-invoices/invoice-cancel.ts` (`SupplierInvoiceCancelCode` `:26-43`, `switch` exhaustif `:54-121`, `never` `:117`), appelé par `routes/(app)/supplier-invoices/[id]/+page.svelte:1567` (`supplierInvoiceCancelMessage(invoice.cancelBlockedBy, …)`, motif de la vue de lecture **par code**) | — | **code ajouté** : `VAT_TRANSITION_POSTED_FOR_PIECE` au type et un `case` qui **réemploie la clé de 87-3a** (AC-16 de 87-3a : `supplier-invoices-cancel-blocked-vat-transition-posted-for-piece`, nom et texte fixés là, repli mot pour mot le FTL fr-CH ; T0 la relit) — **aucune clé neuve ici** (règle « un seul texte par motif, mêmes clés que l'écran », `supplier_invoice_cancel_blocked_text`, `kesh-api/src/errors.rs:9744-9748`) ; test du `never` et du texte (patron de `VAT_PERIOD_FILED`, 85-5, revue de code P3 M1). 87-2b ajoute au même type `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` : les deux cas se gardent à la fusion |
   | 8 | fiche fournisseur, **repassage en brouillon** : `features/supplier-invoices/supplier-invoice-unvalidate.ts` (`SUPPLIER_INVOICE_UNVALIDATE_CODES`, `:32-46`, et son message ; `+page.svelte:747`) | — | **code ajouté** à la liste fermée, **à sa place dans la précédence du serveur** (la liste est « dans l'ordre de la précédence du serveur », `supplier-invoice-unvalidate.ts:29` ; 87-3a ne fixe pas ce rang : sa place est relue à T0 dans le code de 87-3a, sur l'ordre réel des refus de `unvalidate_in_tx_with_policy`, motifs de `SupplierUnvalidationBlocker` et de `delete_in_tx` compris, et écrite au Change Log ; l'ordre de la liste est documentaire, le `switch` portant sur le code — aucun test d'ordre à l'écran, la précédence relève du serveur, donc de 87-3a), et un `case` qui réemploie la clé de 87-3a (AC-16 de 87-3a : `error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece`, famille des clés serveur que ce fichier lit déjà, `error-supplier-invoice-unvalidate-blocked-*`) — aucune clé neuve ici. Le code **passe par la table** : l'interception de la page (`+page.svelte:735-743`), qui rend `err.message` pour les codes de doublon, `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED`, ne le reçoit pas ; le test de la liste (`supplier-invoice-unvalidate.test.ts:56`, liste triée `:64-80`) suit |
   | 9 | miroirs de la **queue d'annulation d'un règlement** : `features/invoices/settlement-cancel.ts`, `features/supplier-invoices/settlement-cancel.ts`, `shared/utils/settlement-cancel-blocked.ts` (`SettlementCancelTailCode`, `never` `:155`) | — | **rien à changer, constaté à T0** : le motif de 87-3a entre dans `SettlementCancelBlocker` par `supplier_invoice_cancel_blocker` (annulation de la **facture**, site 7), non dans la queue d'annulation d'un **règlement**, que 87-3a ne touche pas (AC-12 de 87-3a : l'annulation d'un règlement reste résolue par la contre-passation recopiée) ; si T0 trouve le code dans la queue servie, il y est ajouté comme au site 7 et le Change Log le dit |
   | 10 | facture client (**dévalidation**) et **avoir** | — | **message du serveur** (`err.message`, clés serveur `error-invoice-unvalidate-blocked-vat-transition-posted-for-piece` et `error-credit-note-blocked-vat-transition-posted-for-piece` de l'AC-16 de 87-3a) : aucune table de codes de ces refus à l'écran (`grep` de T0 : `INVOICE_HAS_SETTLEMENTS`, `INVOICE_CREDITED` n'ont de cas que dans `settlement-cancel.ts`) ; rien à ajouter, le texte du serveur dit le chemin |
   | 7 bis | fiche fournisseur, **annulation après contre-passation de la transition** : `cancelBlockedBy = VAT_TRANSITION_REVERSED_FOR_PIECE` (`supplier_invoices.rs:3727`, D-19 de 87-3a) | — | **code ajouté** à `SupplierInvoiceCancelCode` et un `case` qui réemploie la clé de 87-3a `supplier-invoices-cancel-blocked-vat-transition-reversed` (sans date : la vue de lecture n'en porte pas) — aucune clé neuve ; sans lui, le `default` rendait le code brut (revue d'intégration de 87-3a, M-1) |
   | 8 bis | fiche fournisseur, **repassage en brouillon après contre-passation** : refus `409 VAT_TRANSITION_REVERSED_FOR_PIECE` (`details { pieceKind, pieceId, reversedOn, journalEntryIds }`, `errors.rs:9058-9078`), annoncé au clic seulement (D-9) | — | **code ajouté** à `SUPPLIER_INVOICE_UNVALIDATE_CODES` (après `VAT_TRANSITION_POSTED_FOR_PIECE`, rang (6 ter) de `unvalidate_in_tx_with_policy`, `supplier_invoices.rs:2250-2266`) et un `case` qui réemploie la clé de 87-3a `error-supplier-invoice-unvalidate-blocked-vat-transition-reversed` avec `{ $date }` = `details.reversedOn` au format suisse ; sans lui, le repli générique « n'a pas pu repasser en brouillon » (revue d'intégration de 87-3a, M-1) |
   | 11 | fiche d'une écriture, **verrou de modification** : `modificationBlockedBy = VAT_TRANSITION_ENTRY` (`kesh-db/src/errors.rs:648`, `journal_entries.rs:1882`, D-18 de 87-3a), sans étiquette (`errors.rs:661`) | — | **code ajouté** à `ModificationBlocker` (`journal-entries.types.ts:272`) et un `case` de `modificationBlockerLabel` (`blocker-messages.ts`) qui réemploie la clé de 87-3a `journal-entries-modify-blocked-vat-transition` ; table des clés de `blocker-messages-keys.test.ts` complétée ; sans lui, verrou sans texte (revue d'intégration de 87-3a, M-1) |
   | 12 | fiche d'une écriture, **contre-passation** : `reversalBlockedBy` d'une écriture de transition ou de sa contre-passation | — | **rien à ajouter, constaté à T0** : `reversal_blockers` (`journal_entries.rs:3923-4000`) ne connaît pas la transition ; il peut rendre `IS_A_REVERSAL` (la contre-passation), `ALREADY_REVERSED` (l'écriture contre-passée) et `ACCOUNT_ARCHIVED`, tous déjà au `switch` de `reversalBlockerLabel` ; une écriture de transition n'a pas de propriétaire (`document_owners`) |
   | 13 | refus de la confirmation propres à la création d'écriture : `FISCAL_YEAR_INVALID` (`errors.rs:9943`), `DESIGNATED_ACCOUNT_WRONG_TYPE` (`details.rejected[]`, phrase qui nomme chaque compte, `errors.rs:4169`), `VAT_TRANSITION_NOT_APPLICABLE` avec `details.reason = not_registered_at_date` (`errors.rs:10179-10203`) | — | **message du serveur** (`errorMessageOf`), puis relecture (AC-7) ; pour `DESIGNATED_ACCOUNT_WRONG_TYPE`, lien *Administration → Facturation* à l'Administrateur |
   Les refus `VAT_TRANSITION_POSTED_FOR_PIECE` et `VAT_TRANSITION_REVERSED_FOR_PIECE` de la **dévalidation d'une facture
   client** et de l'**avoir** (site 10) passent par `err.message` (`routes/(app)/invoices/[id]/+page.svelte:199`, `:709`) :
   texte du serveur, jamais un code brut. L'avoir refusé sous transition vivante (règle reportée à 87-7) n'a rien de plus à
   l'écran. `VAT_TRANSITION_REVERSAL_BLOCKED_BY_CREDIT_NOTE` n'existe plus (D-17 de 87-3a) : non ajouté.
   T0 relit `VatFormScreen.svelte`, `VatFilingSection.svelte`, `VatSettingsScreen.svelte` (Epics 84-6b, 104, 85, 87-1b)
   et les sites 7 à 10, et nomme les lignes exactes au Change Log. *(La clause de coexistence avec 86-8 est retirée à
   l'étape 0 : 86-8 est sortie de l'Epic 86 et va à l'epic dédié aux transitions de méthode, qui se coordonnera avec cet
   écran.)*
6. **AC-6 — La confirmation.** Le bouton *Passer les écritures de transition* (`data-testid="vat-mode-transition-confirm"`)
   n'est offert qu'aux rôles qui écrivent (`canWriteVatReturns` ; le serveur reste juge ; un autre rôle lit l'aperçu et
   voit « Seul un Comptable ou un Administrateur peut passer ces écritures. »), et seulement en `proposed` avec au moins
   une pièce et sans blocage. Il ouvre un **dialogue de confirmation** (composant `Dialog` du dépôt ; simple confirmation,
   conforme à C-0-16) qui rappelle le sens, la date, le nombre de pièces corrigées (pluriel i18n), le nombre de pièces non
   corrigées s'il y en a, et les totaux (`totals`, signés tels que servis, comme au pied de l'AC-3), et dit qu'une transition ne se passe **qu'une fois pour l'année** (elle s'annule
   par contre-passation de ses écritures, avant tout règlement des pièces). Confirmé : `POST /vat-transitions/{year}` avec
   `{ proposalFingerprint: proposal.fingerprint }` **de l'aperçu affiché** ; pendant l'appel, le bouton est inactif (un
   seul envoi, test) ; succès (`201`) → la vue rendue remplace l'état (`posted`, liste des écritures), sans seconde
   lecture ; notification de succès. Toute autre réponse `2xx` (le `200` d'une proposition devenue vide, 87-3a AC-7
   étape 4 : ni écriture ni trace) remplace l'état de même ; la vue, sans `posted`, s'affiche comme `proposed` sans pièce
   ou `not_applicable`, sans notification de succès.
7. **AC-7 — Les refus et le rejeu.** Le dialogue se ferme ; le panneau affiche le texte du refus puis **relit** l'aperçu
   (les blocages relus disent le remède) :
   - `409 VAT_TRANSITION_ALREADY_POSTED` : « Cette transition vient d'être passée » ; la relecture rend `posted` (test :
     aperçu `proposed`, confirmation rendant 409, état final `posted` sans bouton) ;
   - `409 VAT_TRANSITION_PROPOSAL_CHANGED` : « Les créances ou dettes ont changé depuis l'aperçu : vérifiez-le de
     nouveau » ; la relecture montre la proposition fraîche, à confirmer de nouveau ;
   - `409 VAT_TRANSITION_NOT_YET_DUE` : « La transition se confirme à partir du *entryDate* » ;
   - `400 VAT_TRANSITION_NOT_APPLICABLE` : le message du serveur ; la relecture rend `not_applicable` ;
   - les refus de la création d'écriture (`409 VAT_PERIOD_FILED`, verrou de période, exercice clos, `ACCOUNT_FROZEN`,
     refus du compte différé de 87-1a) : message d'erreur commun du serveur (`errorMessageOf`), suivi du remède de
     l'AC-4 quand la relecture rend le blocage correspondant ; **un refus inconnu** s'affiche par le message du serveur,
     sans planter ;
   - **issue inconnue** (`isSettlementOutcomeUnknown` : réseau, délai, 5xx) : « La réponse n'est pas parvenue : l'aperçu
     a été relu » ; la relecture dit si la transition est passée (`posted`) ; **aucun renvoi automatique**, le bouton
     n'est rendu qu'après la relecture (un renvoi après une écriture passée serait de toute façon refusé en 409
     `ALREADY_POSTED`). Test : un `POST` en échec réseau, la relecture rend `posted` → pas de second `POST`.
8. **AC-8 — Le texte d'avertissement des réglages.** Le texte du libellé `vat-settings-warning-transition-entries-not-proposed`
   (repli `vat-settings-labels.ts:42` et quatre locales) devient **neutre** : « Année { $year } : Kesh ne propose pas
   encore les écritures de transition de ce changement. » — vrai à l'AC-14 de 87-3a (émis pour la méthode seule jusqu'à l'epic dédié aux transitions de méthode, qui le retire) ;
   et quel que soit le texte que posera cet epic (C-3b-9).
   Le test G28 (`crates/kesh-api/tests/textes_coherents.rs`) lit ce fichier : la forme du tableau ne change pas (une
   entrée par ligne, clé littérale).

### B. Les comptes différés à la concordance

9. **AC-9 — Le bloc « Comptes différés » de la concordance.** Composant neuf `VatDeferredConcordance.svelte` dans
   `features/vat-form/` (clés `vat-form-concordance-deferred-*`, règle du dossier ; props reçues de la section :
   `deferredAccounts` — le bloc de la réponse — ; `year`, pour la lecture du signal de l'AC-10
   (`getVatModeTransition(year)`, lien `buildVatFormSearch({ year, period: 1, … })`) ; `period`, pour le seul choix du
   geste de ce lien (défilement sur la période 1 elle-même, AC-10) ; `from` et `to`, bornes des liens `AccountLink`,
   passées telles quelles depuis `data.period.calendarFrom` et `data.period.calendarTill` de la réponse, comme pour les
   comptes lus (`VatConcordanceSection.svelte:210-211`) — **aucune borne recalculée à l'écran** (C-3b-5) : le composant
   ne connaît pas la périodicité et ne la déduit pas de `year`/`period`), monté dans
   `VatConcordanceSection.svelte` par **un import et une balise**, **juste avant la liste des écarts** de 83-3b
   (`{#if data.discrepancies.length > 0}`, `:230`) — **ordre des blocs** de la section : résumé
   (`vat-concordance-summary`, `:179`), statut (`:200`), comptes lus (`:205`), avis des comptes désignés (`:218`), puis
   ce bloc des comptes différés, puis la liste des écarts, puis le bloc des écritures de décompte écartées
   (`settlementEntries`, 104-6, `:303-350`), puis l'aide des lignes sans code (`vat-concordance-uncoded-help`,
   `:352-361`), qui reste la dernière —, et
   rendu **seulement si la réponse porte `deferredAccounts`** (type étendu dans `vat-concordance.types.ts` : champ
   facultatif). Il montre : la date `asOf` (format suisse) ; un tableau **par compte différé** — compte (`AccountLink`,
   `number`, `name` ; période du lien = celle de la concordance : props `from`/`to`, les mêmes que les comptes lus de la
   section, `VatConcordanceSection.svelte:210-211`), solde (`balance`), pièces ouvertes (`openPieces`), différence (`difference`, celle de la réponse,
   jamais recalculée ; signe tel que servi) ; une phrase de statut selon `status` (`balanced` : « Le solde des comptes
   différés s'explique par les pièces ouvertes » ; `discrepancies` : « Écarts à examiner ») ; puis, si `discrepancies` est
   non vide, la **liste des écarts** : genre (libellés des quatre genres déclarés ici, `vat-form-concordance-deferred-kind-*`
   — `unattributed_line` « ligne d'un compte différé sans pièce ni transition », `closed_piece_remaining` « pièce soldée
   dont le reste différé n'est pas nul », `negative_remaining` « reste différé de sens contraire »,
   `reversed_after_date` « contre-passation postérieure à la période » —, genre inconnu : code brut), compte, montant
   (`amount`), écriture (`EntryLink` si `entryId`, avec `lineId`), pièces (`pieces[]`, liens par genre et id) ; pied par
   compte = somme décimale (`sumAmounts`) des `amount` de ce compte, **affichée à côté** de la différence servie (elles
   sont égales par l'invariant du serveur ; l'écran n'en tire rien). Une phrase rappelle la nature du rapprochement
   (A-8 de 87-3a) : « Le bloc vérifie que chaque ligne s'explique par une pièce ouverte, une transition ou un règlement ;
   il ne recalcule pas la TVA différée de chaque pièce. » Aucune pagination (même parti que 83-3b), texte rendu comme
   texte.
10. **AC-10 — Le signal de la transition non passée.** Quand le bloc est rendu, `VatDeferredConcordance` lit **une fois**
    `getVatModeTransition(year)` (jeton de lecture ; une erreur de cette lecture ne montre rien de plus et ne casse pas
    le bloc) ; si l'état est `proposed` avec au moins une pièce, il ajoute, **quel que soit le statut du bloc** : « La
    transition du changement de mode de *N* n'est pas passée : les comptes différés et le formulaire ne la contiennent
    pas encore » avec un lien vers le panneau : `/vat?` + `buildVatFormSearch({ year, period: 1, box: null, rate: null })`, **sans ancre** —
    `VatFormScreen.svelte` réécrit l'adresse par `goto('?…', { replaceState })` (`:260`), ce qui retire tout
    fragment : le lien d'une autre période arrive en haut de la page, où le panneau est le premier élément sous les
    sélecteurs, **avant la section de dépôt** `VatFilingSection` (104-5) et avant le bloc de la période (sites 3 et
    3 bis de l'AC-5) ; **sur la
    période 1 elle-même**, le clic (gestionnaire, `preventDefault`) fait défiler `#vat-mode-transition` dans la vue (patron
    de `showUncounted`).
    Aucun signal en `posted` ou `not_applicable`. *Motif* : le rapprochement de 87-3a est structurel (C-3a-14) — une
    transition non passée ne crée **aucun** écart (dans les deux sens, les restes des pièces ouvertes expliquent le
    solde) ; c'est donc l'état de la transition, non l'écart, qui déclenche le signal. Tests : bloc équilibré +
    `proposed` → phrase et lien (adresse sans fragment) ; clic sur la période 1 → `scrollIntoView` appelé ; `posted` →
    rien ; `not_applicable` → rien.
11. **AC-11 — Rien de recopié.** L'écran ne calcule **ni** le solde, **ni** les pièces ouvertes, **ni** la différence :
    tout vient de la réponse. Les lignes de la liste des écarts existante au motif `deferred_role`
    (`vat-concordance.types.ts:25`, ligne codée en rôle différé sur un compte de TVA) gardent le rendu de 83-3b (87-3a ne
    les change pas ; T0 le recontrôle). Une réponse **sans** `deferredAccounts` pour une année en reçu (serveur plus
    ancien) n'affiche rien et ne plante pas (test).

### C. i18n, manuel, captures, tests

12. **AC-12 — i18n quatre locales.** Clés neuves en fr-CH, de-CH, it-CH et en-CH (`crates/kesh-i18n/locales/*/messages.ftl`) :
    familles `vat-mode-transition-*` et `vat-form-concordance-deferred-*`, blocs propres à la story ; **aucune clé pour le motif `VAT_TRANSITION_POSTED_FOR_PIECE`** : les sites 7 et 8 de l'AC-5 réemploient les clés que nomme et écrit 87-3a (AC-16 de 87-3a : `supplier-invoices-cancel-blocked-vat-transition-posted-for-piece`, `error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece`), un seul texte par motif ; aucune clé
    `vat-transitions-*` (ex-86-8, epic dédié aux transitions de méthode, et les messages serveur de 87-3a AC-16) ; repli français à l'appel ; pluriels par la règle
    i18n du dépôt (nombre de pièces) ; libellé de l'AC-8 modifié dans les quatre. `sitesTotal` de
    `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la garde après la fusion (valeur à la validation :
    5173 ; 5490 à `:1738` à l'étape 0 du 2026-12-17, après les fusions des Epics 104 et 85), jamais additionné ; lint de propriété vert (`npm run lint-i18n-ownership`).
13. **AC-13 — Manuel FR** (`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, **`.tex` seulement**, aucun
    PDF). **Partage avec 87-3a** (AC-17 de 87-3a, développée avant) : 87-3a écrit les règles — table des corrections,
    pièces non codées, refus des gestes, angles morts A-7 et A-8, concordance des comptes différés, et la réécriture du
    paragraphe « Ce que la concordance ne lit pas » (`:585`) — sous un `\subsubsection{Changer de mode de
    décompte}\label{sec:recu-transition}` placé dans le sous-chapitre des contre-prestations reçues de 87-1b
    (`sec:recu-tva`) ; **cette story y ajoute l'écran, sans réécrire ce que 87-3a a posé** : (a) où voir la transition
    (bouton de ligne des réglages, après l'enregistrement, première période du décompte, signal de la concordance) ;
    (b) l'aperçu pièce par pièce, les pièces non corrigées et leur remède ; (c) les blocages et leurs remèdes (AC-4) ; (d)
    la confirmation, les écritures passées, l'annulation (contre-passer chaque écriture, **avant** tout règlement) ; (e)
    `\paragraph{…}` du bloc des comptes différés de la concordance avec sa capture ; (f) renvoi depuis
    `\subsection{Paramètres TVA}` (`:495`). T0 relit le texte livré par 87-3a et 87-1b ; si 87-3a n'a pas posé la
    sous-section, cette story la pose et le dit au Change Log.
14. **AC-14 — Captures d'écran** (thème clair seulement, base de démonstration, hors du dépôt, `kesh-gate-logs/`) : panneau
    `proposed` aux réglages (avec une pièce non corrigée) ; blocage `year_not_started` ; panneau à la première période,
    formulaire affiché et période refusée ; dialogue de confirmation ; état `posted` ; `not_applicable` aux réglages ;
    refus `VAT_PERIOD_FILED` ; panneau de la période 1 au-dessus de la section de dépôt ; motif `VAT_TRANSITION_POSTED_FOR_PIECE` sur la fiche fournisseur (annulation et repassage en brouillon) ; motif
    `VAT_TRANSITION_REVERSED_FOR_PIECE` sur la fiche fournisseur (annulation et repassage en brouillon) ; verrou
    `VAT_TRANSITION_ENTRY` sur la fiche d'une écriture de transition ; bloc des comptes différés de la concordance (équilibré, avec écarts, avec le signal de
    l'AC-10).
15. **AC-15 — `docs/api-external.md`** : aucun changement de contrat de cette story (écran seul) ; les routes de transition
    et le bloc `deferredAccounts` sont documentés par 87-3a (AC-15 de 87-3a). T0 le contrôle.
16. **AC-16 — Multi-société, RBAC, audit.** Lectures scopées à la société par les routes de 87-3a ; l'aperçu se lit par
    tout rôle qui lit le décompte ; la confirmation n'est offerte qu'aux rôles qui écrivent (Administrateur, Comptable) ;
    **l'audit est celui de 87-3a** (`vat_transition.posted`, et `journal_entry.created` de chaque écriture), l'écran n'en
    écrit aucun. Test E2E d'isolation : la transition d'une société B n'apparaît pas pour la société A.

## Tâches

- **T0 — Étape 0 (recontrôle des interfaces, avant toute ligne).** Lire sur la branche d'intégration le code livré de
  **87-3a** (forme exacte de `GET` et `POST /vat-transitions/{year}`, priorité de `posted` sur `reason`, signe des
  `totals`, place de `openPieces` et `difference` dans `deferredAccounts`, codes de refus, rôles, sort du motif
  `deferred_role`, état de `TRANSITION_ENTRIES_NOT_PROPOSED`, sous-section du manuel) ; **87-1b** (même
  `VatSettingsScreen.svelte`, bloc des comptes différés, sous-chapitre `sec:recu-tva`) ; **87-1a** (refus du compte
  différé) ; l'absence de 86-8 (sortie de l'Epic 86) ; l'Epic 84 (`VatFormScreen.svelte`, `VAT_PERIOD_FILED`) ;
  l'Epic 104 (**104-6** — ex-tva4b-6, AC-20, commit `702f838f5` — a ajouté à `VatConcordanceSection.svelte` et
  `vat-concordance.types.ts` le bloc des écritures de décompte écartées `settlementEntries` ; 104-2 en est la part
  serveur ; lire l'AC-20 de la fiche 104-6 ; **104-5** monte `VatFilingSection` avant le bloc de la période) ; l'Epic 85
  (`invoice-cancel.ts`, `VAT_PERIOD_FILED` de 85-5) ; 87-2b (`SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` au même type,
  site 7) ; les sites 7 à 10 de l'AC-5 et les clés du motif `VAT_TRANSITION_POSTED_FOR_PIECE` écrites par 87-3a (AC-16).
  **Relire la charte d'interface** (`git show origin/main:_bmad-output/planning-artifacts/charte-interface.md` et
  `charte-interface-ecarts.md`) et l'état de l'Epic 100 (composants `Notice`, `DataTable`, `PagePanel`) : tout écart
  de l'écran à la charte s'écrit au Change Log avec son motif — connus à la remédiation de l'étape 0 : VO4 (bouton
  *Passer les écritures de transition*, cinq mots : un libellé de trois mots au plus, p. ex. *Passer la transition*,
  ou l'écart motivé) ; ME6/VO3 (repli « code brut » d'un motif, blocage, genre ou refus inconnu : un texte générique
  avec le code en détail, ou l'écart motivé) ; VO7 (chemins « Administration → Facturation », « Paramètres → TVA » écrits
  quand le lien suffit) ; ME2/FO4 (refus de l'AC-7 affiché jusqu'à fermeture) ; ME5 (ordre « Annuler » puis l'action
  dans le dialogue de l'AC-6) ; AC7 (état d'erreur du panneau en `role="alert"`) ; TA4 (pagination, écart motivé à
  C-3b-6). Écrire au Change Log chaque écart et sa conséquence.
- **T1 — Tests d'abord** (rouges sans le code) : états du panneau, aperçu, ignorées, blocages, confirmation, refus,
  rejeu, bloc de concordance, signal, sites.
- **T2 — Dossier `vat-mode-transition/`** (client, types, libellés, état) et `VatModeTransitionPanel.svelte`.
- **T3 — Montage aux trois sites de l'AC-5** (réglages : bouton de ligne et après enregistrement ; décompte période 1,
  avant `VatFilingSection`) ; **cas du motif `VAT_TRANSITION_POSTED_FOR_PIECE`** aux sites 7 et 8 (et 9 si T0 l'y
  trouve).
- **T4 — `VatDeferredConcordance.svelte`**, type `deferredAccounts`, montage dans `VatConcordanceSection.svelte`.
- **T5 — Libellé de l'AC-8**, i18n quatre locales, `sitesTotal` recompté.
- **T6 — Manuel FR** (`.tex`), captures.
- **T7 — Gates** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; fmt et clippy du
  workspace en pré-vol (le test G28 lit `vat-settings-labels.ts` : `cargo nextest run -E 'binary(textes_coherents)'`
  ciblé quand le libellé de l'AC-8 change) ; E2E partiel de la story (`vat-mode-transition.spec.ts`, concordance,
  réglages), E2E complet à la fin de l'epic.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

- `vat-mode-transition-state.test.ts` : `posted` l'emporte sur `reason` ; `reason` sans `posted` → `not_applicable` ;
  `proposal` seul → `proposed` ; vue sans aucun des trois → erreur.
- `VatModeTransitionPanel.test.ts` : (a) `proposed` → tableau par pièce et ses lignes, pied = `totals` de la réponse
  (réponse dont les totaux **diffèrent** d'une somme naïve des lignes : le pied montre les totaux servis), bouton
  offert ; (b) `proposed` sans pièce → phrase « aucune créance », **pas de bouton** ; (c) `posted` → liste des écritures
  (deux entrées, deux liens), phrase d'annulation avec la limite A-7, aucun bouton ; (c2) `posted` + `reason` non nul (et `direction` nul) →
  phrase de signal, et phrase « passée » **sans sens** (jamais « null » ni code brut) ; (c3) réponse `200` sans `posted` au
  `POST` → état remplacé, aucune notification de succès ; (d) `not_applicable` → phrase par motif en `settings`, **rien** en `return`, sauf
  `method_not_served` ; (e) deux requêtes en vol (années différentes), la première résolue après la seconde, l'état
  montre la seconde ; (f) confirmation : dialogue, puis `POST` avec l'empreinte de l'aperçu affiché, bouton inactif
  pendant l'appel (un seul `POST`), état `posted` tiré de la réponse `201` sans seconde lecture ; (g) 409
  `VAT_TRANSITION_ALREADY_POSTED` → relecture, `posted` ; (g2) 409 `VAT_TRANSITION_PROPOSAL_CHANGED` → phrase, relecture,
  nouvelle empreinte envoyée au clic suivant ; (g3) 409 `VAT_TRANSITION_NOT_YET_DUE` → phrase avec la date ; (h) refus
  `VAT_PERIOD_FILED` → message, relecture qui rend le blocage `period_filed` et son lien ; (i) échec réseau → relecture
  avant tout second `POST`, aucun renvoi automatique ; (j) rôle `Consultation` → aperçu lisible, bouton absent, phrase
  d'explication ; (k) 1 500 pièces, toutes rendues ; (l) libellé `<b>x</b>` rendu littéralement ; (m) lecture en erreur :
  message, bouton *Réessayer* qui relit, reste de l'écran intact ; (n) blocage `year_not_started` → phrase, bouton désactivé ; chaque blocage connu →
  sa phrase, blocage inconnu → code brut et bouton désactivé ; (o) `ignored[]` → liste « Pièces non corrigées », motif
  `not_coded` avec le lien de recodage ; (p) code de ligne résolu par la liste des codes, code inconnu → identifiant brut ; (q) ligne à `accountId` et `accountNumber` nuls (blocage
  `deferred_account_missing`, puis `vat_payable_account_missing`) → aucun lien, texte « compte à désigner », pas de plantage ; totaux négatifs d'une réponse
  convenu → reçu affichés négatifs, tels quels.
- `VatSettingsScreen.test.ts` (étendu) : bouton *Transition* présent sur une ligne dont le mode diffère de *N − 1*,
  absent sinon et absent sans ligne *N − 1* ; ouverture du panneau de l'année dans la page ; après enregistrement réel
  d'un mode changé, le panneau s'ouvre ; **rien après une simulation** ; non-régression du reste de l'écran.
- `VatFormScreen.test.ts` (étendu) : période 1 → panneau monté, **période 2 → pas de panneau** ; période 1 **refusée**
  (`not_registered`) → panneau monté malgré le refus ; formulaire en erreur → panneau monté ; **ordre du DOM** : le
  panneau précède la section de dépôt `VatFilingSection` (site 3 bis).
- `invoice-cancel.test.ts` (étendu) : `supplierInvoiceCancelMessage('VAT_TRANSITION_POSTED_FOR_PIECE', …)` rend le
  texte de la clé `supplier-invoices-cancel-blocked-vat-transition-posted-for-piece` de 87-3a, **comparé au FTL fr-CH**
  de cette clé (patron `invoice-cancel.test.ts:84-93`, `describe` `:84`, `it` `:85`) ; le `never` du `switch` rougit sans le cas (vérifié par `npm run
  check`) ; `supplier-invoice-unvalidate.test.ts` (étendu) : le code est dans `SUPPLIER_INVOICE_UNVALIDATE_CODES` (liste
  triée de `:64-80` complétée ; le test trie, il n'éprouve donc pas l'ordre, qui reste documentaire — place relue à T0,
  AC-5 site 8), et son message est celui de la clé
  `error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece`, comparé au FTL fr-CH.
- *(T0, revue d'intégration de 87-3a, M-1)* `invoice-cancel.test.ts` : `VAT_TRANSITION_REVERSED_FOR_PIECE` rend la clé
  `supplier-invoices-cancel-blocked-vat-transition-reversed` (FTL fr-CH) ; `supplier-invoice-unvalidate.test.ts` : le code
  est dans la liste, et son message est la clé `error-supplier-invoice-unvalidate-blocked-vat-transition-reversed` avec la
  date de `details.reversedOn` au format suisse ; `blocker-messages.test.ts` et `blocker-messages-keys.test.ts` :
  `VAT_TRANSITION_ENTRY` rend la phrase et la clé `journal-entries-modify-blocked-vat-transition`.
- `VatConcordanceSection.test.ts` (étendu) : ordre des blocs (résumé, statut, comptes lus, avis désignés, comptes
  différés, écarts, écritures de décompte écartées, aide des lignes sans code).
- `VatDeferredConcordance.test.ts` : (a) bloc absent pour une réponse sans `deferredAccounts` ; (b) `balanced` ; (c)
  écarts : pied par compte = somme des `amount`, différence affichée = celle de la réponse (réponse dont la différence
  n'est pas `balance − openPieces` calculé à l'écran) ; (d) signal : `proposed` → phrase et lien (adresse attendue, sans fragment ;
  clic à la période 1 → défilement) quel que soit `status`, `posted` → rien, `not_applicable` → rien, lecture de la transition en erreur → bloc
  intact ; (e) genre inconnu → code brut ; (f) 1 500 écarts ; (g) texte non HTML ; (h) une réponse tardive d'une autre
  période est ignorée (héritée de la section) ; (i) l'`AccountLink` d'un compte différé porte les bornes `from`/`to`
  reçues en props, celles de la période servie (`data.period.calendarFrom`/`calendarTill`), telles quelles.
- Libellé de l'AC-8 : test des quatre catalogues ; test G28 Rust vert (forme du tableau).
- E2E `frontend/tests/e2e/vat-mode-transition.spec.ts` (neuf, données créées par l'API dans la spec) : **N = année
  courante de Zurich** lue au début de la spec (le `POST` est refusé avant le 1.1.N, C-3a-12), *N − 1* réglée en
  convenu, *N* en reçu (réglage posé par l'API, avec le motif qu'exigent ses avertissements), exercice ouvert au 1.1.N,
  société assujettie au 1.1.N (inscription), comptes de TVA due et d'impôt préalable et comptes différés désignés (sinon
  les blocages de l'AC-4 éteignent le bouton), date d'autorisation du reçu posée (`receivedAuthorizedOn`, sinon
  l'avertissement `RECEIVED_NOT_AUTHORIZED`), période du 1.1.N non déposée, une facture validée datée de *N − 1* et ouverte ; aux réglages : bouton *Transition* →
  panneau `proposed` → confirmer → lien vers l'écriture du 1er janvier ; rechargement → `posted` ; la même transition
  rejouée par l'API → 409 ; concordance de la période 1 → bloc des comptes différés équilibré, sans signal ; isolation de
  société (AC-16).

## Mutations prescrites (chacune rougit au moins un test nommé, relevée au Change Log)

1. Le panneau offre la confirmation en `posted` → test (c) rouge.
2. Le panneau se monte à toute période (condition `period === 1` retirée) → test de `VatFormScreen` rouge.
3. Le panneau se monte dans la seule branche « formulaire affiché » → test « période 1 refusée » rouge.
4. Le bouton reste actif pendant l'appel → test (f) rouge.
5. Le 409 `ALREADY_POSTED` n'est pas relu → test (g) rouge.
6. L'échec réseau autorise un second `POST` sans relecture → test (i) rouge.
7. Le pied de l'aperçu est recalculé depuis les lignes au lieu de lire `totals` → test (a) rouge.
8. Le bloc de concordance recalcule la différence au lieu de la lire → test (c) du bloc rouge.
9. Le bloc s'affiche sans `deferredAccounts` → test (a) du bloc rouge.
10. Un blocage n'éteint pas le bouton → test (n) rouge.
11. `reason` l'emporte sur `posted` dans `etatDeLaTransition` → test d'état et test (c2) rouges.
12. Le signal de l'AC-10 n'est montré que sur un écart → test (d) du bloc (`balanced` + `proposed`) rouge.
13. Une ligne à `accountId` nul monte `AccountLink` avec `accountNumber` nul, ou les totaux sont affichés en valeur
    absolue → test (q) rouge.
14. Le panneau de la période 1 est monté après `VatFilingSection` (dans le bloc de la période) → test d'ordre du DOM
    rouge.
15. Le cas `VAT_TRANSITION_POSTED_FOR_PIECE` retiré de `invoice-cancel.ts` → `npm run check` (`never`) et test du
    message rouges.
16. *(T0)* Le cas `VAT_TRANSITION_REVERSED_FOR_PIECE` retiré de `invoice-cancel.ts` → `npm run check` (`never`) et
    test du message rouges.
17. *(T0)* Le cas `VAT_TRANSITION_REVERSED_FOR_PIECE` retiré de `supplierInvoiceUnvalidateMessage` → test du message
    (repli générique) rouge.
18. *(T0)* Le cas `VAT_TRANSITION_ENTRY` retiré de `modificationBlockerLabel` → `npm run check` (`never`) et tests de
    `blocker-messages` rouges.

## Dev Notes

### Ce qui existe et se réemploie (DRY)

- Aperçu puis confirmation : `RevaluationPanel.svelte` (jeton de lecture, refus sous le tableau, bouton conditionné) ;
  `fiscal-years.api.ts:64-77`. Ne pas copier le composant : en tirer, à T0, ce qui se partage (jeton de lecture, rendu
  d'un refus) s'il s'extrait sans toucher à 37-5 ; sinon, le patron seul.
- Issue inconnue : `isSettlementOutcomeUnknown` (`unknown-outcome.ts:75`), non une règle neuve.
- Somme décimale : `sumAmounts`. Montants : `formatReportAmount`. Date : `formatSwissDate`. Liens : `EntryLink`,
  `AccountLink`. Adresse du décompte : `buildVatFormSearch`.
- Droit d'écrire : `canWriteVatReturns` (`vat-returns-access.ts:10`).
- Erreurs : `isApiError`, `errorMessageOf`.

### Pièges

- Le panneau de la première période se monte **avant** `VatFilingSection`, hors du bloc de la période, donc avant
  `{#if unavailable}` (AC-5, sites 3 et 3 bis) : une période peut être refusée (inscription,
  méthode) ou le formulaire en erreur, et la transition doit rester visible. La branche `consideration_not_served` de
  `VatFormScreen.svelte:609`, son libellé (`vat-form-labels.ts:75`) et le test qui le rend (`VatFormScreen.test.ts:447-458`,
  un refus ancien relu) restent tels quels : 87-3a ne rend plus le motif pour la méthode effective, mais il reste au
  contrat et dans `ALL`, et la TDFN en reçu le rendra après l'Epic 86 (AC-19 de 87-3a) ;
  et la garde G33 de `textes_coherents.rs` exige `VAT_FORM_UNAVAILABLE_LABELS` = `ALL` (C-3b-2, C-3a-11). Inventaire des sites du motif `consideration_not_served`
  que cette story laisse en place (reprise de 87-3a P4), chacun à relire à T0 : `vat-form.types.ts:22` (union du
  motif), `vat-form-labels.ts:75` (libellé), `vat-form-labels.test.ts:128` (liste des motifs), `VatFormScreen.svelte:609`
  et `VatFormScreen.test.ts:447-458` (branche et test du refus ancien).
- « Première période » = `period === 1`, **quelle que soit la périodicité** : ne jamais écrire 1 comme janvier.
- Le bouton de ligne des réglages compare le mode de l'année à celui de la ligne *N − 1* : **indication d'affichage
  seulement** ; l'écran ne décide pas si une transition est due (le serveur répond `not_applicable`).
- Une transition passée ne se repropose plus tant qu'une de ses écritures est active (C-3a-5) : après `posted`, aucun
  bouton ; contre-passée en entier, la `GET` la propose de nouveau.
- Aucun nom de code TVA en dur : le code d'une ligne vient de `vat.codeId`, résolu par la liste des codes.
- Aucun taux n'est affiché par cette story ; s'il en venait un, en « 8,1 % » (C-0-15).

### Règle d'interface (C-0-16)

Le panneau de transition n'est pas un formulaire : c'est un aperçu monté **dans la page** (réglages, sous le tableau ;
décompte, dans le bloc de la période), jamais dans une fenêtre. Le seul dialogue est la **confirmation simple** du geste
(AC-6), permise par C-0-16. Le formulaire d'année des réglages (Epic 81, aujourd'hui dans un dialogue de huit champs)
est passé en panneau de la page (`vat-settings-year-panel`) par 87-1b AC-3 bis, règle C-0-16 : cette story ne le
reconvertit pas et n'en touche que les points de contact (la fermeture du panneau avant l'ouverture du panneau de
transition, site 2 de l'AC-5). Le site 2 ne dépend pas du conteneur du formulaire : il lit `year` posé par
l'enregistrement, qu'il soit en panneau ou en dialogue (si 87-1b n'était pas fusionnée avant cette story, ce point
se recontrôle à T0).

### Sécurité, RBAC, multi-société

Aucune route neuve ; toute lecture et écriture passe par les routes de 87-3a, scopées à la société. Aucun `@html`. Le
bouton de confirmation est une commodité d'écran : le serveur refuse tout rôle sans droit. Les liens d'administration
(AC-4) ne sont rendus qu'à l'Administrateur.

### Pas de dérogation à la règle de splitting

Zones de code : réglages, décompte/concordance, dossier neuf, fiche fournisseur (`features/supplier-invoices/`, deux
cas d'un motif, sites 7 et 8) — quatre ; plus catalogues, manuel et E2E ; composants petits montés par une balise.

## Dépendances (à recontrôler à l'étape 0)

- **D-1 — 87-3a (sœur, écrite, `drafted`)** : (a) `GET /api/v1/vat-transitions/{year}` sous la forme de son AC-6
  (recopiée au Contexte) ; **écrit par 87-3a, à recontrôler au code livré (T0)** : `posted` servi même quand `reason` est
  non nul (le mode changé de nouveau après la transition, `direction` nul alors) ; signe des `totals` (négatifs du convenu au
  reçu) ; lignes à `accountId` et `accountNumber` nuls pour un compte cible non résolu (AC-6 de 87-3a, C-3a-16) ; (b) `POST` : corps
  `{ proposalFingerprint }`, `201` = la vue relue, refus `VAT_TRANSITION_NOT_APPLICABLE`, `…_NOT_YET_DUE`,
  `…_ALREADY_POSTED`, `…_PROPOSAL_CHANGED` et ceux de la création d'écriture (AC-7 de 87-3a) ; (c) rôles du `POST` :
  Administrateur et Comptable (AC-18 de 87-3a) ; (d) bloc `deferredAccounts` de la concordance (AC-13 de 87-3a) ;
  `openPieces` et `difference` **par compte, dans `accounts[]`** (AC-13 de 87-3a, écrit ; à recontrôler à T0) ; (e) motif `deferred_role` inchangé ; (f) `TRANSITION_ENTRIES_NOT_PROPOSED` qui ne vise
  plus le mode (restreint à la méthode, AC-14 de 87-3a ; le texte suit à l'AC-8 ici) ; (g) levée de `ConsiderationNotServed` pour la méthode effective (AC-19 de 87-3a) : la
  concordance d'une année en reçu en méthode effective est atteinte depuis l'écran ; (h) sous-section `sec:recu-transition` du manuel posée
  par 87-3a (AC-13 ici) ; (i) transitions de méthode et TDFN en reçu (art. 79, 81 et 107 OTVA) : `reason = method_not_served` (C-3a-18 de 87-3a, ex-`net_tax_rate_epic_86`), aucun écran de plus que la phrase de l'AC-2 ; petit epic dédié après les Epics 86 et 87.
- **D-2 — 87-1b (sœur)** : même `VatSettingsScreen.svelte` (balises distinctes ; bouton de ligne et panneau
  « transition » à cette story, bloc « comptes différés » à 87-1b) ; sous-chapitre `sec:recu-tva` ; le lien des blocages
  `deferred_account_*` renvoie à son bloc.
- **D-3 — 87-1a** : refus du compte différé `VAT_DEFERRED_ACCOUNT_MISSING` / `…_AMBIGUOUS` que la confirmation peut
  rendre (affichés par le message du serveur) ; mode lu à la date de la pièce (C-0-6).
- **D-4 — Epic 84** : `VatFormScreen.svelte` (branche `list && periodInfo`), gel `409 VAT_PERIOD_FILED`, réouverture.
- **D-5 — Epic 83** : `VatConcordanceSection.svelte`, `vat-concordance.types.ts` (extension par `deferredAccounts`) ;
  clé de propriété `vat-form-concordance-*`.
- **D-6 — Epic 104** (ex-TVA-4b) : **104-6** (ex-tva4b-6, AC-20, commit `702f838f5`) a ajouté à
  `VatConcordanceSection.svelte` (`settlementEntries`, `:111`, bloc `:303-350`) et à `vat-concordance.types.ts`
  (`:88-121`) le bloc des écritures de décompte écartées ; **104-2** en est la part serveur (`settlement_entries`) :
  fichiers communs, déjà fusionnés dans la branche de l'epic ; le bloc des différés se place avant la liste des écarts,
  donc avant lui (AC-9). **104-5** monte
  `VatFilingSection` (dépôt, pièces, écriture de décompte, paiement) avant le bloc de la période : site 3 bis de
  l'AC-5, sans balise dans ce composant. *(Étape 0, première remédiation du 2026-12-17 : l'attribution à
  « tva4b-6 » avait été déclarée fausse et remplacée par 104-2 ; c'était l'inverse — l'attribution à tva4b-6, c'est-à-dire
  104-6, était juste pour l'écran, 104-2 est la part serveur. Rétabli à la remédiation de la passe ciblée P1, même
  jour.)* **Epic 85** : `invoice-cancel.ts` (85-5 y a ajouté
  `VAT_PERIOD_FILED`, patron du site 7).
- **D-7 — Transitions de méthode (ex-86-8, sortie de l'Epic 86, `moved`)** : petit epic dédié après les Epics 86 et 87 ;
  noms distincts (C-3b-7) ; texte neutre du libellé de l'AC-8 (C-3b-9). Son préfixe `vat-transitions-` (qu'il posera
  dans `vat-settings/`) sera partagé avec les messages serveur de 87-3a (AC-16) : la règle de propriété du lint
  (`lint-i18n-ownership`) est à vérifier à sa reprise, non par cette story, qui prend `vat-mode-transition-*`. Aucune
  clause de coexistence ici.

## Notes de version

- **Changement de mode de décompte** : aux réglages de TVA et à la première période de l'année, Kesh **propose** les
  écritures de transition (art. 106 OTVA) sur les créances et dettes ouvertes au 31 décembre, pièce par pièce, avec les
  pièces qu'il ne peut pas corriger et ce qui empêche la confirmation ; vous la confirmez, elle se passe au 1er janvier,
  **une seule fois**. Rien ne se passe sans votre confirmation.
- **Concordance en reçu** : un bloc rapproche le solde des comptes de TVA différée des pièces ouvertes, et signale une
  transition proposée non passée.
- (⚠️ les écritures de validation et de règlement des années en reçu — changement de contrat de l'epic — sont portées par
  87-1a, 87-2a et 87-2b ; la route de transition et la levée du refus du reçu au formulaire par 87-3a.)

## Choix autonomes et questions produit

### Choix

- **C-3b-1** — La transition se montre à **deux endroits** (réglages, première période du décompte), par **un seul
  composant** ; la concordance de l'année la **signale** (AC-10) ; elle ne se montre pas ailleurs.
- **C-3b-2** — Le panneau de la première période est monté **hors** de la branche « formulaire affiché » : une période
  peut être refusée (inscription, méthode) ou en erreur. *(Motif réécrit à la validation P1 : `ConsiderationNotServed`
  est levé par 87-3a, AC-19.)* La branche `consideration_not_served` de l'écran, son libellé et son test restent (motif au contrat, plus rendu pour la méthode effective, rendu pour la TDFN en reçu après l'Epic 86 ; garde G33). *(Étape 0 : le panneau est monté avant `VatFilingSection`, hors du bloc de la période, AC-5 site 3 bis.)*
- **C-3b-3** — Aucune confirmation sans pièce à corriger (une écriture à vide ne s'offre pas), ni avec un blocage.
- **C-3b-4** — Une issue **inconnue** de la confirmation relit l'état avant tout rejeu, par `isSettlementOutcomeUnknown` ;
  le serveur refuse de toute façon un second passage (`ALREADY_POSTED`).
- **C-3b-5** — Rien n'est calculé à l'écran : totaux de l'aperçu, solde, pièces ouvertes et différence viennent de la
  réponse (patron de 83-3b) ; seul le pied des écarts du bloc différé est une somme d'affichage, montrée à côté de la
  différence servie.
- **C-3b-6** — Pas de pagination de l'aperçu ni de la liste d'écarts (même parti que 83-3b C-3b-7). **Écart motivé à
  la règle TA4 de la charte d'interface** (« cinquante lignes par page partout ») : l'aperçu prépare un geste atomique
  (toutes les pièces ou aucune, C-3a-8) et tout doit se voir avant de confirmer ; la liste d'écarts est la pièce
  justificative d'un rapprochement, lue d'un tenant (test des 1 500 pièces de l'AC-3).
- **C-3b-7** — Dossier neuf `features/vat-mode-transition/`, clés `vat-mode-transition-*`, composant
  `VatModeTransitionPanel`, E2E `vat-mode-transition.spec.ts` : distincts de 86-8 (`vat-transitions-`,
  `VatTransitionsDialog`, `vat-transitions.spec.ts`) et des messages serveur de 87-3a (`vat-transitions-*`), comme
  87-3a l'a fait pour son module (C-3a-6). *(Remplace, à la validation P1, `features/vat-transitions/`.)*
- **C-3b-8** — E2E `vat-mode-transition.spec.ts`, données par l'API, année courante de Zurich.
- **C-3b-9** — Texte **neutre** de l'avertissement (« … de ce changement ») plutôt qu'un texte « méthode » : il reste vrai
  à l'AC-14 de 87-3a (émis pour la méthode seule) et après l'epic dédié aux transitions de méthode, où il n'est plus
  émis.
- **C-3b-10** — `posted` l'emporte sur `reason` à l'écran : une transition active reste visible, avec un signal, quand le
  mode a été changé de nouveau depuis (signaler, jamais bloquer) ; `direction` étant alors nul, la phrase « passée » se
  dit sans sens.
- **C-3b-11** — Le signal de la concordance (AC-10) se déclenche sur l'état de la transition, non sur un écart : le
  rapprochement de 87-3a est structurel et une transition non passée n'y crée aucun écart.

- **C-3b-12** *(développement)* — Aucun identifiant interne affiché comme un numéro : sans numéro servi, le lien nomme le
  genre de la pièce ou « Voir l'écriture ».
- **C-3b-13** *(développement)* — Le panneau rend `onPosted` à la page : le décompte relit sa période après la transition,
  y compris quand la relecture d'un refus la révèle passée.
- **C-3b-14** *(développement)* — Au décompte, le panneau reste caché pendant sa première lecture et quand il n'a rien à
  dire ; il est monté dans tous les cas.

### Questions produit

- **Q-3b-1** — L'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` : tranché par l'AC-14 de 87-3a (restreint à la méthode,
  retiré par l'epic dédié aux transitions de méthode) et C-3b-9 (texte neutre). *(Close à la validation P1.)*
- **Q-3b-2** — Un rappel « transition à passer » au tableau de bord ou sur l'écran de saisie de janvier ? Proposé : non
  (périmètre ; la concordance le signale, AC-10) ; à relever à la rétrospective si l'usage montre des oublis.
- **Q-3b-3** — Annuler une transition passée : par contre-passation ordinaire de chaque écriture (liens à l'état
  `posted`) ; un geste « annuler » dédié serait une story suivante.
- **Q-3b-4** — Le refus `409 VAT_TRANSITION_POSTED_FOR_PIECE` (AC-11 de 87-3a) aux fiches de facture, d'avoir et de
  facture fournisseur : *(corrigé à l'étape 0, 2026-12-17)* — la réponse d'origine (« s'affiche par le message
  existant du serveur ») était fausse pour la fiche fournisseur, qui lit les motifs **par code** et les traduit à
  l'écran (`invoice-cancel.ts`, `switch` exhaustif ; `supplier-invoice-unvalidate.ts`, liste fermée) : sans cas, le
  motif serait muet (précédent : `VAT_PERIOD_FILED`, 85-5). Tranché : cette story ajoute le code et son libellé aux
  sites 7 et 8 de l'AC-5 ; la dévalidation d'une facture client et l'avoir gardent le message du serveur (site 10) ;
  les queues d'annulation d'un règlement ne reçoivent pas le motif (site 9, constaté à T0). Des liens vers les
  écritures de transition (`details.journalEntryIds`) sur ces fiches seraient une story suivante. Proposé : non dans
  cette story.

## Dev Agent Record

### Agent Model Used

Modèle A.

### Debug Log References

Journaux hors dépôt, dossier `e873b/` des gates de l'epic. Dernier commit de code : `616077568`.

- **À `616077568`** : `front.sh 3b final` vert — `check`, `lint-i18n-ownership`, Vitest **complet 11036 passés (624
  fichiers)**, `build` ; E2E partiel **10 passés, 0 échec** (`vat-mode-transition`, `vat-form`, `vat-concordance`,
  `vat-settings`, `vat-received-screens`, `vat-received-supplier-payment`) ; nextest **ciblée**
  (`textes_coherents`, `i18n_e2e`, crate `kesh-i18n`) **121 passés**.
- `cargo fmt --check` et `cargo clippy --workspace --all-targets -D warnings` verts sur le contenu de `025be0c55` ; aucun
  fichier Rust n'a changé depuis.
- **Non joués** : nextest complète (gate d'intégration) et E2E complet (fin d'epic).
- Rouges rencontrés et corrigés : gardes des textes (le mot « Réglages » pour un menu ; réouverture prescrite sans
  borne), inventaire de `Notice`, compteurs i18n. Un premier passage de la nextest ciblée était rouge derrière un code de
  sortie masqué par un `tail` : lu au journal, non au code de sortie.

### Remédiation de la revue de code P1

- **Dérogation « aucun Rust »** (Story, AC-15), sur décision du coordinateur : sans le numéro des pièces et des écritures,
  l'utilisateur devait ouvrir chaque lien pour savoir de quelle facture il s'agit. Champs **additifs** `pieceLabel`,
  `pieces[].label`, `entryNumber`, `fiscalYearName`, lus par lots de 500 dans l'instantané de lecture, bornés par la
  société, sans migration (`libelles_des_pieces_in`, `numeros_des_ecritures_in`, `nommer_les_ecarts_in`). S'y ajoute
  le correctif M-3 au cœur (`sens_de_la_transition`, code de 87-3a). `docs/api-external.md` suit.
- **M-3 reproduite d'abord** : le test `meme_methode_et_meme_mode_hors_methode_effective` était rouge avant le
  correctif. Le cas « taux forfaitaire, même mode » de `sens_six_cas` (87-3a) affirmait l'ancien motif ; il est
  remplacé par un changement de mode.
- **Gates** : à `385b45e55`, `cargo fmt --check`, `clippy --workspace --all-targets -D warnings` et nextest **complète
  10092 passés**, 39 ignorés. À `8f76735c8`, dernier commit de code : `front.sh 3b final2` vert (Vitest complet 11042
  passés, 624 fichiers) et E2E partiel 11 passés, 0 échec. Entre les deux, aucun fichier Rust, catalogue ni `.tex` n'a
  changé (un écran, une spec E2E, une image du manuel).
- **Mutations** : six jouées (M-1 écran, M-2 relecture et fermeture, L-1, L-2 dans les deux sens), six rouges, témoin
  vert.
- **Limite écrite** (L-1) : sur la contre-passation d'une transition, `IS_A_REVERSAL` masque le motif
  `VAT_TRANSITION_ENTRY` ; les cellules de TVA y restent ouvertes et le serveur refuse.
- **AC-16** : couverte au serveur par `droits_et_societes` (`vat_mode_transitions_e2e.rs:1986` à la revue), qui crée une seconde
  société ; l'affirmation contraire du rapport de développement était fausse.
- PDF du manuel compilé hors du worktree et contrôlé (figure présente) ; non versé.

### Remédiation de la revue de code P2

- **L-1** : `numeros_des_pieces_et_des_ecritures` lit une facture client, une facture fournisseur et une écriture réelles
  pour la société qui les porte (numéros servis), puis pour une autre (aucun numéro). Mutations « filtre `company_id`
  retiré », une par requête : rouges toutes deux, sur les numéros réels qui fuyaient.
- **L-2** : phrase propre aux codes TVA fermés. **L-3** : genre puis numéro. **L-4** : captures prises défilement en haut.
  **L-5** : le mode se coupe après « Contre-prestations ». **L-6** : AC-1 de 87-3a annotée.
- **Défauts de cette remédiation, vus aux captures et corrigés** : *Supprimer* coupé à droite, colonne *Pièces* tronquée.
  L'E2E tient désormais que ces tableaux tiennent dans leur cadre, en français et à 1280 px ; les trois autres langues ne
  sont pas éprouvées.
- **Capture 15** : la réponse réelle est complétée au réseau de deux pièces ; aucun montage simple ne produit cet écart.
- **Gates** : à `716271cf3`, fmt, clippy et nextest **complète 10092 passés**, 39 ignorés. À `48b21aa30`, dernier commit de
  code : `front.sh 3b final3` vert (Vitest complet 11042 passés), E2E partiel 9 passés, 0 échec, nextest ciblée
  `textes_coherents` verte. Entre les deux, seuls deux écrans et une spec E2E ont changé.

### Completion Notes List

- **Mutations 1 à 18 jouées, toutes rouges**, chacune sur son test nommé (Vitest). Pour 15, 16 et 18, seul le test du
  message a été joué ; le rouge du `never` à `npm run check` ne l'a pas été.
- **`reversalBlockedBy`** d'une écriture de transition : `null`, ou `ACCOUNT_ARCHIVED`, ou `ALREADY_REVERSED` une fois
  contre-passée ; de sa contre-passation : `IS_A_REVERSAL`. Tous connus de l'écran (lu au code, `journal_entries.rs`).
- **Ajouts hors de la lettre de la fiche** : (1) une transition passée depuis le décompte relit le formulaire et sa
  concordance (`onPosted`), sinon l'écran montrait dessous des chiffres et un signal périmés ; (2) la garde de
  `kesh-i18n` (`loader.rs`, `mod tests`) exempte `vat-mode-transition-blocker-period-filed` — un décompte de TVA, non un
  exercice — comme ses trois clés sœurs ; (3) une assertion de `vat-received-supplier-payment.spec.ts` accordée au
  texte réécrit par 87-3a (`9dbf338fe`), que la spec n'avait pas suivi.
- **Écarts à la fiche** : (a) *(levé par la remédiation P1, M-1)* AC-2 et AC-9 — le serveur ne sert ni le numéro des pièces dans `posted.entries[]`, ni
  celui des écritures et des pièces dans les écarts du bloc différé : le lien dit « Facture client », « Voir
  l'écriture », sans afficher l'identifiant interne (vu aux captures, « #2 » pour F-2020-0002) ; (b) AC-16 — aucun E2E
  d'isolation à l'écran : l'installation est mono-société, le serveur est couvert ; (c) *(levé par la remédiation P1, M-4)* AC-13 (e) — la figure du manuel pointe
  `tva-concordance-comptes-differes.png`, non versée (repli du manuel sur l'image d'attente) ; (d) AC-4 — valeur
  inconnue : texte générique avec le code entre parenthèses, non le code seul (charte ME6, VO3) ; le genre d'écart
  inconnu du bloc différé reste au code brut, comme le reste de la concordance.
- **Charte** : VO4 suivie (*Passer la transition*, trois mots) ; VO7 suivie en partie (la phrase de deux blocages nomme
  encore « Administration → Facturation ») ; VO7 achevée à la remédiation P1 ; ME2, FO4 (refus gardé jusqu'à *Fermer*), ME5, AC7, BO6 suivies ; TA4 écart
  motivé (C-3b-6) ; tableaux par `ui/table`, montants par `Amount`, erreurs par `Notice`.
- Dépendance neuve à `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` ou `VAT_RATE_FROZEN` : aucune (`VAT_PERIOD_FILED` passe par
  le message du serveur).
- Le message du commit `b19362133` porte `refs #431` par erreur : cette issue (audit) est sans rapport.
- Captures : treize états, hors dépôt.

### File List

- `_bmad-output/implementation-artifacts/87-3b-transition-concordance-differes-ecran.md` (modifié)
- `crates/kesh-api/src/services/concordance_tva.rs` (modifié)
- `crates/kesh-api/src/services/transition_tva.rs` (modifié)
- `crates/kesh-api/tests/vat_mode_transitions_e2e.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_concordance_differes.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_mode_transition.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_mode_transition_tests.rs` (modifié)
- `crates/kesh-db/src/repositories/vat_mode_transitions.rs` (modifié)
- `crates/kesh-i18n/locales/de-CH/messages.ftl` (modifié)
- `crates/kesh-i18n/locales/en-CH/messages.ftl` (modifié)
- `crates/kesh-i18n/locales/fr-CH/messages.ftl` (modifié)
- `crates/kesh-i18n/locales/it-CH/messages.ftl` (modifié)
- `crates/kesh-i18n/src/loader.rs` (modifié)
- `docs/api-external.md` (modifié)
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (modifié)
- `docs/manual/fr/screenshots/tva-concordance-comptes-differes.png` (neuf)
- `frontend/src/lib/components/ui/notice-inventory.test.ts` (modifié)
- `frontend/src/lib/components/ui/notice/NoticeHost.test.svelte` (modifié)
- `frontend/src/lib/components/ui/notice/notice.svelte` (modifié)
- `frontend/src/lib/components/ui/notice/notice.test.ts` (modifié)
- `frontend/src/lib/features/journal-entries/LineAttributesDialog.svelte` (modifié)
- `frontend/src/lib/features/journal-entries/LineAttributesDialog.test.ts` (modifié)
- `frontend/src/lib/features/journal-entries/blocker-messages-keys.test.ts` (modifié)
- `frontend/src/lib/features/journal-entries/blocker-messages.test.ts` (modifié)
- `frontend/src/lib/features/journal-entries/blocker-messages.ts` (modifié)
- `frontend/src/lib/features/journal-entries/journal-entries.types.ts` (modifié)
- `frontend/src/lib/features/journal-entries/line-attributes-offer.test.ts` (modifié)
- `frontend/src/lib/features/journal-entries/line-attributes-offer.ts` (modifié)
- `frontend/src/lib/features/supplier-invoices/invoice-cancel.test.ts` (modifié)
- `frontend/src/lib/features/supplier-invoices/invoice-cancel.ts` (modifié)
- `frontend/src/lib/features/supplier-invoices/supplier-invoice-unvalidate.test.ts` (modifié)
- `frontend/src/lib/features/supplier-invoices/supplier-invoice-unvalidate.ts` (modifié)
- `frontend/src/lib/features/vat-form/VatConcordanceSection.svelte` (modifié)
- `frontend/src/lib/features/vat-form/VatDeferredConcordance.svelte` (neuf)
- `frontend/src/lib/features/vat-form/VatDeferredConcordance.test.ts` (neuf)
- `frontend/src/lib/features/vat-form/VatFormScreen.svelte` (modifié)
- `frontend/src/lib/features/vat-form/VatFormScreen.test.ts` (modifié)
- `frontend/src/lib/features/vat-form/vat-concordance.types.ts` (modifié)
- `frontend/src/lib/features/vat-mode-transition/VatModeTransitionPanel.svelte` (neuf)
- `frontend/src/lib/features/vat-mode-transition/VatModeTransitionPanel.test.ts` (neuf)
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition-labels.ts` (neuf)
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition-state.test.ts` (neuf)
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition-state.ts` (neuf)
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition.api.ts` (neuf)
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition.test-helper.ts` (neuf)
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition.types.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatFilingSection.svelte` (modifié)
- `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte` (modifié)
- `frontend/src/lib/features/vat-settings/VatSettingsScreen.test.ts` (modifié)
- `frontend/src/lib/features/vat-settings/vat-settings-labels.test.ts` (modifié)
- `frontend/src/lib/features/vat-settings/vat-settings-labels.ts` (modifié)
- `frontend/src/lib/shared/i18n-keys.test.ts` (modifié)
- `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts` (modifié)
- `frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts` (modifié)
- `frontend/src/routes/design-system/+page.svelte` (modifié)
- `frontend/tests/e2e/vat-mode-transition.spec.ts` (neuf)
- `frontend/tests/e2e/vat-received-supplier-payment.spec.ts` (modifié)

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), interfaces de 87-3a attendues (non encore écrite).
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  7 MEDIUM, 12 LOW** ; les MEDIUM viennent de la **fiche d'origine** (écrite avant 87-3a ; aucun recyclage, première
  passe). MEDIUM remédiés : (1) contrat de 87-3a non suivi — `status`, `corrections[]`, `entryId`, `deferred`, type
  « avoir », date et code de pièce inexistants ; réaligné sur `direction`/`reason`, `proposal.pieces[].lines[]`,
  `posted.entries[].journalEntryId` (plusieurs écritures), `proposalFingerprint`, `201` = vue relue, `deferredAccounts`
  (Contexte, AC-1 à AC-3, AC-6, AC-9, D-1) ; (2) `blockers` (dont `year_not_started`) et `ignored[]` non affichés,
  bouton offert malgré un blocage, refus `NOT_YET_DUE`, `PROPOSAL_CHANGED`, `NOT_APPLICABLE` non traités (AC-3, AC-4
  neuf, AC-7, tests (g2), (g3), (n), (o), mutation 10) ; (3) AC-10 fondé sur un écart que le rapprochement structurel de
  87-3a ne produit jamais pour une transition non passée — signal réécrit sur l'état de la transition (AC-10, C-3b-11,
  mutation 12, site 4 de l'AC-5) ; (4) texte de remplacement de l'avertissement faux si 86-8 est fusionnée — texte
  neutre (AC-8, C-3b-9, Q-3b-1 close) ; (5) noms en collision avec 86-8 (préfixe `vat-transitions-`, E2E
  `vat-transitions.spec.ts`, bouton de ligne et ouverture après enregistrement) et avec les messages serveur de 87-3a —
  renommage `vat-mode-transition`, coexistence écrite (C-3b-7, AC-5, D-7) ; (6) manuel écrit deux fois (même
  sous-section et même paragraphe `:579` que l'AC-17 de 87-3a) — partage (AC-13) ; (7) phrase d'annulation par
  contre-passation sans la limite A-7 de 87-3a, qui ferait fausser la TVA d'une pièce déjà réglée — limite ajoutée à
  l'état `posted`, au dialogue et au manuel (AC-2, AC-6, AC-13). LOW remédiés : référence `invoice-create-unknown-outcome`
  inexistante → `isSettlementOutcomeUnknown` (`unknown-outcome.ts:77`) ; liens des refus de compte différé en doublon →
  remèdes par blocage (AC-4) ; rôle « Consultant/lecteur » → `Consultation` ; D-6 faux (tva4b-6 touche
  `VatConcordanceSection.svelte` et `vat-concordance.types.ts`) ; D-1 (g), C-3b-2 et le test « période refusée
  `consideration_not_served` » périmés par l'AC-19 de 87-3a → refus `not_registered` ; règle d'interface C-0-16 écrite
  (panneau en page, confirmation simple, site 2 indépendant du conteneur du formulaire d'année) ; pied de l'aperçu lu
  dans `totals` (signe non défini par 87-3a, mutation 7 réécrite) ; E2E sur l'année courante de Zurich (`year_not_started`)
  avec exercice ouvert et période non déposée ; phrase d'aide par sens ; `net_tax_rate_epic_86` signalé au décompte ;
  `posted` prioritaire sur `reason` avec signal (C-3b-10) ; refus `VAT_TRANSITION_POSTED_FOR_PIECE` aux fiches (Q-3b-4).
  Lignes du code recontrôlées à `bdc35ecfb` (`VatFormScreen.svelte:547`, `:595`, `:601`, `:646` ;
  `VatSettingsScreen.svelte:442-486`, `:501` ; `vat-settings-labels.ts:42` ; `vat-returns-access.ts:10` ;
  `rapports-comptables.tex:494`, `:579` ; `i18n-keys.test.ts:1666` = 5173). Statut laissé `drafted` (MEDIUM rendus :
  une passe de plus).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B), sur la remédiation de la P1 (`de6bba0b3`). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW**. MEDIUM : (1) **recyclage de la P1** (C-3b-10, `posted` prioritaire
  sur `reason`) — la phrase « passée » de l'état `posted` nommait le sens (`direction`), nul dès que `reason` ne l'est pas
  (87-3a, AC-6) : réécrite sans sens dans ce cas, test (c2) étendu, C-3b-10 complété ; (2) **fiche d'origine** — le lien du
  signal de l'AC-10 portait l'ancre `#vat-mode-transition`, que `VatFormScreen.svelte` retire en réécrivant l'adresse
  (`goto('?…', { replaceState })`, `:251-253`) et que le panneau, monté après la liste, n'a pas encore : lien sans ancre
  (le panneau est le premier élément du bloc de la période), défilement par gestionnaire sur la période 1, tests adaptés.
  LOW remédiés : `postedAt` en `formatSwissDateTime` et `postedBy` conditionnel ; bouton *Réessayer* de l'état d'erreur ;
  réponse `200` d'une proposition devenue vide ; défilement vers le panneau ouvert aux réglages ; angle mort « modifier
  *N − 1* » (AC-5 site 2) ; mise en place de l'E2E (inscription, comptes de TVA et différés désignés, date
  d'autorisation du reçu) ; reprise croisée « garde G33 » appliquée (Pièges, C-3b-2). Les autres reprises croisées de la
  fiche étaient déjà appliquées (`deferredAccounts`, `direction`, `posted.entries[].journalEntryId`, pas d'avoir, liste
  « attendue / trouvée » non servie, `NOT_YET_DUE`, `year_not_started`). Vérifiés au code et justes : `VatFormScreen.svelte:547,
  595, 601, 646`, `vat-form-url.ts:62`, `vat-returns-access.ts:10`, `unknown-outcome.ts:77`, `vat-codes.api.ts:30`,
  `swiss-date.ts:67`, `vat-settings-labels.ts:42`, `i18n-keys.test.ts:1666` (5173), routes `/vat`, `/settings/vat`,
  `/settings/invoicing`, `/settings/fiscal-years`, `/accounts`, `/journal-entries/vat-recoding`, `/invoices/{id}`,
  `/supplier-invoices/{id}` ; texte neutre de l'AC-8 compatible avec G28 (variable `$year` conservée). Statut laissé
  `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), sur la remédiation de la P2 (`ce15e9f4c`). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**. MEDIUM : (1) **fiche d'origine, reprise croisée non appliquée**
  (87-3a P4) — les sites du motif `consideration_not_served` ne sont pas inventoriés : `vat-form.types.ts:22` et
  `vat-form-labels.test.ts:123` manquaient (Pièges, inventaire ajouté) ; (2) **fiche d'origine, contradiction avec une
  reprise** (87-1b P1, 87-3b depuis 87-1b P1) — la Règle d'interface disait le formulaire d'année non touché, alors que
  87-1b AC-3 bis le passe en panneau `vat-settings-year-panel` (règle C-0-16) ; réécrit, et le site 2 de l'AC-5 nomme ce
  panneau. LOW : `unknown-outcome.ts:77` → `:75` (Contexte, Dev Notes) ; bouton *Modifier* de l'année `:470` → `:474`.
  Vérifiés au code, justes : `VatFormScreen.svelte:547, 595, 601, 646` et `:245-255` (écriture d'adresse par `goto`,
  `replaceState`) ; `VatFormUrlState` (`returnId` facultatif, donc `buildVatFormSearch({ year, period: 1, box: null,
  rate: null })` compile) ; `formatSwissDateTime` (`swiss-date.ts:79`) ; routes `(app)/vat`, `(app)/settings/vat`,
  `(app)/settings/invoicing`, `(app)/settings/fiscal-years`, `(app)/accounts`, `(app)/journal-entries/vat-recoding`,
  `(app)/invoices/[id]`, `(app)/supplier-invoices/[id]` ; `posted` servi avec `reason` non nul dans 87-3a (l. 200),
  ce qui rend l'AC-2 juste. Statut laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), sur la remédiation de la P3 (`5fd5074e7`). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**. MEDIUM : **fiche d'origine, reprise croisée non appliquée**
  (87-3a P5, « une ligne de l'aperçu peut avoir accountId null ») — l'AC-3 montait `AccountLink` sur chaque ligne alors que
  87-3a (AC-6, C-3a-16) sert `accountId` et `accountNumber` nuls pour un compte cible non résolu ; ligne sans lien ajoutée à
  l'AC-3, test (q). Pas un recyclage de la P3 : sa remédiation (inventaire de `consideration_not_served`, panneau
  `vat-settings-year-panel`, `:75`, `:474`) est juste. LOW : signe des `totals` écrit à l'AC-3 et au test (q) (négatifs du
  convenu au reçu) ; D-1 passé de « attendu, à confirmer » à « écrit par 87-3a, à recontrôler à T0 » pour `posted` avec
  `reason`, signe des `totals`, `openPieces` et `difference` dans `accounts[]`. Vérifiés au code et justes : les cinq sites
  de `consideration_not_served` (`vat-form.types.ts:22`, `vat-form-labels.ts:74`, `vat-form-labels.test.ts:123`,
  `VatFormScreen.svelte:601`, `VatFormScreen.test.ts:447`), `VatSettingsScreen.svelte:474` (*Modifier*), `:501`
  (`Dialog.Root`), `unknown-outcome.ts:75`, `VatFormScreen.svelte:247-252` (`write`, `replaceState`), `:424-430`,
  `:547`, `:595`, `:646`, `swiss-date.ts:67` et `:79`, `vat-returns-access.ts:10`, `vat-settings-labels.ts:42`,
  `i18n-keys.test.ts:1666` (5173), `rapports-comptables.tex:494`, `:579` ; règle d'interface (aucun formulaire de quatre
  champs ou plus, seule confirmation en dialogue), taux (aucun affiché). Statut laissé `drafted` (un MEDIUM rendu : une
  passe de plus).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A), sur la remédiation de la P4 (`4fb5c660b`). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**. Remédiation de la P4 relue au contrat de 87-3a et juste :
  `accountId`/`accountNumber` nuls (87-3a l. 206-207, C-3a-16 l. 626-629), signe des `totals` (l. 202-206, exemples
  l. 480-481), `posted` avec `reason` et `direction` nul (l. 200-202), `openPieces`/`difference` dans `accounts[]`
  (l. 322-324) ; `AccountLink` accepte `accountId: number | null` (`AccountLink.svelte:23`), le choix de ne pas le monter
  reste juste. LOW remédiés : (1) **recyclage de la P4** — la cause des comptes nuls était restreinte à
  `deferred_account_missing`, alors que 87-3a (l. 207, « blocker de compte ») la donne pour les quatre blocages de compte :
  AC-3 élargie, test (q) joue aussi `vat_payable_account_missing` ; (2) signe des totaux propagé au dialogue de
  confirmation (AC-6) ; (3) période d'`AccountLink`, exigée par le composant (`from`/`to` ou `at`), non dite : `at={{ date:
  entryDate }}` à l'aperçu (AC-3), période de la concordance au bloc (AC-9, patron `VatConcordanceSection.svelte:173-178`) ;
  (4) mutation 13 (compte nul lié, totaux en valeur absolue → test (q)). Reprises croisées de la fiche toutes appliquées
  (87-3a P1, P2, P4, P5 ; 87-1b P1) ; règle d'interface (seule la confirmation en dialogue) et taux (aucun affiché)
  conformes. Aucun finding au-dessus de LOW : statut passé à **`ready-for-dev`**.
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (branche de l'epic après les fusions
  `8fc4dc290` et `a3e000764` ; rapport de relecture `etape0-relecture-2b-3a-3b`, hors dépôt ; chaque point vérifié au
  code, ligne lue). Points appliqués : **3b-H1 (HIGH)** — site manquant : le motif `VAT_TRANSITION_POSTED_FOR_PIECE` de
  87-3a arrive **par code** à la fiche fournisseur ; AC-5 devenue l'inventaire de tous les sites de l'écran, sites 7
  (`invoice-cancel.ts`, `switch` exhaustif, `never` `:117`, `+page.svelte:1567`), 8 (`supplier-invoice-unvalidate.ts`,
  liste fermée `:32-46`), 9 (`settlement-cancel.ts` client et fournisseur, `settlement-cancel-blocked.ts` : rien à
  changer, motif hors de la queue d'annulation d'un règlement, constaté à T0), 10 (dévalidation client et avoir :
  message du serveur) ; Q-3b-4 corrigée (sa réponse « message existant du serveur » était fausse pour la fiche
  fournisseur) ; clés i18n (AC-12), tests (`invoice-cancel.test.ts`, `supplier-invoice-unvalidate.test.ts`), mutation 15,
  captures, zones (cinq). **3b-M1 (MEDIUM)** — `VatFilingSection` (104-5, `VatFormScreen.svelte:539`, avant le bloc de
  la période `:555`) entre à l'inventaire (site 3 bis) ; le panneau de la période 1 est monté **avant** elle, hors du
  bloc de la période (site 3), pour que la transition se voie avant le dépôt ; phrase de l'AC-10 corrigée ; test
  d'ordre du DOM, mutation 14 ; Pièges, C-3b-2. **3b-L1 (LOW)** — attribution corrigée (le bloc `settlementEntries`
  vient de 104-2, non de « tva4b-6 ») ; ordre des blocs de la concordance écrit (résumé, comptes différés, écarts,
  écritures de décompte écartées) ; D-6, T0. **3b-L2 (LOW)** — lignes citées réalignées (`VatFormScreen.svelte` `:555`,
  `:603`, `:609`, `:654`, `:260`, `:432-436` ; `VatConcordanceSection.svelte` `:179`, `~:205-212` ;
  `vat-concordance.types.ts:25` ; `vat-form-labels.ts:75`, `vat-form-labels.test.ts:128` ; `formatSwissDate` `:69` ;
  `formatReportAmount` `:256` ; `sitesTotal` 5490 à `:1738`, à recompter ; manuel `:585`, `:495`). **3b-L3 (LOW)** —
  préfixe `vat-transitions-` partagé entre l'epic dédié et les messages de 87-3a : écrit à D-7, à vérifier à sa
  reprise. Décisions de l'orchestrateur appliquées : 86-8 sortie (clause de coexistence de l'AC-5 retirée, D-7,
  AC-8, C-3b-9, Q-3b-1, T0) ; `reason = method_not_served` (ex-`net_tax_rate_epic_86`, C-3a-18 de 87-3a) à l'AC-2, aux
  tests, au Contexte et à D-1 ; levée de `ConsiderationNotServed` pour la méthode effective seulement (Contexte, D-1,
  Pièges). Point écarté : aucun. Grep du symptôme (`net_tax_rate_epic_86`, `86-8`, `tva4b-6`, `message existant du
  serveur`, lignes `:547`/`:595`/`:601`) dans la fiche et dans 87-2b, 87-3a : seules restent les entrées historiques du
  Change Log et les mentions réécrites. Statut inchangé : `ready-for-dev`.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-3b-etape0-ciblee-p1`, hors dépôt : 0
  CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW ; chaque point vérifié au code, ligne lue). Points appliqués : **M1 (MEDIUM)** —
  l'entrée précédente avait corrigé l'attribution **à l'envers** : le bloc `settlementEntries` de l'écran vient de
  104-6 (ex-tva4b-6, AC-20 ; `git log -S` → `702f838f5 feat(tva4b-6)`, commentaire `VatConcordanceSection.svelte:303`),
  104-2 en est la part serveur ; rétabli aux six sites (Contexte, AC-9, T0, D-6 et sa note) ; l'entrée précédente du
  Change Log n'est pas réécrite (relevé daté), celle-ci la corrige. **M2 (MEDIUM)** — un seul nom de clé par motif
  `VAT_TRANSITION_POSTED_FOR_PIECE` : les clés sont nommées et écrites par 87-3a (AC-16, même commit,
  `…-vat-transition-posted-for-piece`, une par geste dans la famille serveur du geste) ; ici, sites 7 et 8 réemploient
  `supplier-invoices-cancel-blocked-vat-transition-posted-for-piece` et
  `error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece`, aucune clé neuve (AC-5, AC-12, tests
  comparés au FTL fr-CH, patron `invoice-cancel.test.ts:84-91`), site 10 nomme les deux clés serveur. **L1** — place
  du bloc : juste avant la liste des écarts (`:232`), après statut, comptes lus et avis désignés ; `settlementEntries`
  `:304-351`, aide `vat-concordance-uncoded-help` `:353-362` dernière ; test d'ordre aligné. **L2** — `listVatCodes`
  `:31` ; `VatSettingsScreen.svelte` tableau `:441-488`, `Dialog.Root` `:500-663`, encore un dialogue (87-1b non
  fusionnée) ; test de liste `:56`, `:64-80`. **L3** — quatre zones de code, plus catalogues, manuel et E2E (en-tête et
  « Pas de dérogation »). **L4** — props de `VatDeferredConcordance` (`deferredAccounts`, `year`, `period`) ; place du
  code dans `SUPPLIER_INVOICE_UNVALIDATE_CODES` selon la précédence du serveur ; le code passe par la table, non par
  l'interception `err.message` de la page (`+page.svelte:735-743`). **L5** — T0 relit la charte et l'état de l'Epic
  100, écarts connus listés (VO4, ME6/VO3, VO7, ME2/FO4, ME5, AC7, TA4), à écrire au Change Log du développement.
  **L6** — C-3b-6 écrit comme écart motivé à TA4. **L7** — le panneau suit le message `returnIdError`
  (`VatFormScreen.svelte:533-536`). Point écarté : aucun. Grep (`vat-transition-posted\``, `104-2`, `305-363`,
  `442-486`, `501-664`) dans la fiche : restent les mentions de 104-2 comme part serveur et les entrées historiques.
  Statut inchangé : `ready-for-dev`.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P2** (rapport `87-3b-etape0-ciblee-p2`, hors dépôt : 0
  CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW ; chaque point vérifié au code, ligne lue). Points appliqués : **M1 (MEDIUM)** —
  props de `VatDeferredConcordance` (AC-9) : `deferredAccounts` ; `year` pour le signal de l'AC-10 ; `period` gardé,
  pour le seul choix du geste du lien (défilement sur la période 1, AC-10) ; `from` et `to` tirés tels quels de
  `data.period.calendarFrom`/`calendarTill` (`VatConcordanceSection.svelte:210-211`, lus), aucune borne recalculée à
  l'écran (C-3b-5) ; l'attribution « dont dépendent les liens `AccountLink` » à `year`/`period` est retirée ; test (i)
  ajouté (bornes de l'`AccountLink` = celles de la période servie). L'entrée précédente (L4) n'est pas réécrite.
  **L1 (LOW)** — 87-3a ne fixe pas le rang du motif (AC-11 de 87-3a relue, l. 355-380 ; `grep` « précédence » dans
  87-3a : aucune occurrence) : AC-5 site 8 dit désormais que T0 relit la place dans le code de 87-3a
  (`unvalidate_in_tx_with_policy`, motifs de `SupplierUnvalidationBlocker` et de `delete_in_tx`) et l'écrit au Change
  Log ; l'ordre de la liste est documentaire (le `switch` porte sur le code), et le test existant trie la liste
  (`supplier-invoice-unvalidate.test.ts:64-80`, lu) : aucun test d'ordre prescrit à l'écran, la précédence relève du
  serveur (87-3a) ; le test étendu le dit. **L2 (LOW)** — lignes réalignées au Contexte, à l'AC-9 et à D-6 : liste des
  écarts `:230` (`{#if}`, tableau `:232`), `settlementEntries` `:303-350`, aide `vat-concordance-uncoded-help`
  `:352-361`, `</section>` `:363` ; patron `invoice-cancel.test.ts:84-93` (`describe` `:84`, `it` `:85`) ; les lignes
  des entrées passées du Change Log restent (relevés datés). Point écarté : aucun. Grep (`:232`, `304-351`, `353-362`,
  `85-91`, `que 87-3a fixe`, `dont dépendent les liens`, `~205-212`) dans la fiche et dans les fiches 87-* : restent les
  entrées historiques du Change Log ; aucune autre fiche touchée. Statut inchangé : `ready-for-dev`.
- 2026-12-24 — **Étape 0 du développement (T0), recontrôle sur le code livré de 87-3a** (branche de l'epic à
  `ae2bd38e9`, 87-3a fusionnée ; chaque forme lue au code, ligne citée). **Formes de réponse** :
  `VueTransition` (`kesh-api/src/services/transition_tva.rs:255-264`) = `year`, `direction` (`agreed_to_received` |
  `received_to_agreed`, `kesh-core/.../vat_mode_transition.rs:49-52`), `reason` (`year_not_set`,
  `previous_year_not_set`, `same_consideration`, `method_not_served`, `:73-78`), `entryDate` toujours servi, `posted`
  servi dès qu'une transition est active **quel que soit `reason`** (`vue`, `:287-303`), `proposal` seulement quand le
  sens est servi et qu'aucune n'est active (`:308`), `blockers` vidés quand `proposal` est nul (`:395-399`) ;
  `PasseeVue` (`:244-249`) : `postedAt` horodatage sans fuseau (`NaiveDateTime`), `postedBy` = `actor_label` de l'audit
  (`vat_mode_transitions.rs:371`), `entries[{ journalEntryId, entryNumber, pieceKind, pieceId }]` (`:234-240`) ;
  `PieceVue` `{ kind (invoice | supplierInvoice, vat_mode_transition.rs:130-133), id, label, due, lines }` ;
  `LigneVue` (`:186-193`) : `accountId` et `accountNumber` nuls pour un compte non résolu, **`vat` nul possible**
  (`Option<VatDeLigne>`), `vat { codeId, role (base | tax | base_deferred | tax_deferred), group, baseAmount (nul
  possible) }` ; `ignored[{ kind, id, label, reason (not_coded | already_deferred | inconsistent_remaining,
  vat_mode_transition.rs:213-217) }]` ; `totals { taxDue, inputTax }` chaînes à deux décimales, **signées** (négatives
  du convenu au reçu, `totaux`, `:272-290`) ; montants `Decimal` sérialisés en chaînes (`serde-str`). `blockers` :
  `year_not_started`, `vat_payable_account_missing`, `vat_recoverable_account_missing`, `deferred_account_missing`,
  `deferred_account_ambiguous` (`vat_mode_transitions.rs:868-874`), `fiscal_year_unavailable`, `period_filed`,
  `not_registered_at_date` (`transition_tva.rs:50-57`, ordre `:153-166`). **POST** (`routes/vat_mode_transitions.rs`) :
  rôle Comptable et Administrateur (`EXIGENCE_CONFIRMER_TRANSITION`) ; `201` et la vue relue, `200` et la vue pour une
  proposition vide (`:80-85`) ; refus dans l'ordre : `VAT_TRANSITION_NOT_APPLICABLE` (`details.reason`, dont
  `not_registered_at_date`, `:126-133`), `VAT_TRANSITION_NOT_YET_DUE` (`details { year, entryDate }`),
  `VAT_TRANSITION_ALREADY_POSTED` (`details { year, entries }`), `VAT_TRANSITION_PROPOSAL_CHANGED` (`details.year`),
  puis `FISCAL_YEAR_INVALID` (`:166-168`) et les refus de la création d'écriture ; les messages serveur sont posés
  (`errors.rs:6011-6046`, clés `vat-transitions-*`). **Concordance** : `deferredAccounts`
  (`kesh-core/.../vat_concordance_differes.rs:139-145`) = `{ asOf, status (balanced | discrepancies), accounts[{
  accountId, number, name, balance, openPieces, difference }], discrepancies[{ kind, accountId, amount, entryId?,
  lineId?, pieces?[{ kind, id }] }] }` ; présent si l'année est en reçu ou qu'un compte différé a un solde
  (`concordance_tva.rs:106-113`). Motif `deferred_role` inchangé. **Manuel** : `\label{sec:recu-transition}` posé par
  87-3a (`rapports-comptables.tex:546`), sœur de `sec:recu-tva` (`:524`) ; `\subsection{Paramètres TVA}` `:495`.
  **`docs/api-external.md`** : routes documentées par 87-3a (`:252`, `:1474`, codes `:4484-4486`) — AC-15 vérifiée.
  **87-1b fusionnée** : le formulaire d'année est le panneau `vat-settings-year-panel` (`VatSettingsScreen.svelte`,
  `PagePanel`) ; le site 2 lit l'année posée par l'enregistrement. **Revue d'intégration de 87-3a (M-1) et reprises
  versées** : trois sites manquaient à l'AC-5 — `cancelBlockedBy = VAT_TRANSITION_REVERSED_FOR_PIECE`
  (`supplier_invoices.rs:3727` ; `invoice-cancel.ts:26-46` ne le portait pas, le `default` rendait le code brut), le
  refus `VAT_TRANSITION_REVERSED_FOR_PIECE` du repassage en brouillon (`supplier_invoices.rs:2260` ;
  `supplier-invoice-unvalidate.ts:32-46`, repli générique) et `modificationBlockedBy = VAT_TRANSITION_ENTRY`
  (`journal_entries.rs:1882` ; `journal-entries.types.ts:272`, verrou sans texte) : ajoutés (sites 7 bis, 8 bis, 11),
  avec le site 12 (`reversalBlockedBy`, rien à ajouter : `journal_entries.rs:3923-4000`) et le site 13 (refus de la
  création d'écriture), tests, mutations 16 à 18 et captures. **Place du code au site 8** : rang (6 ter) de
  `unvalidate_in_tx_with_policy` (`supplier_invoices.rs:2245-2266`), après `MATCHED_BANK_TRANSACTION` (5) et le
  pré-contrôle de l'exercice clos d'une annulée (6), avant les refus de `delete_in_tx` : les deux codes vont entre
  `MATCHED_BANK_TRANSACTION` et `FISCAL_YEAR_CLOSED`. `VAT_TRANSITION_REVERSAL_BLOCKED_BY_CREDIT_NOTE` : absent du code,
  non ajouté. Statut inchangé : `ready-for-dev` (développement en cours).
- 2026-12-24 — **Développement** : AC-1 à AC-16 réalisées, écarts et choix (C-3b-12 à C-3b-14) au Dev Agent Record ; gates
  au dernier commit de code `616077568`, dix-huit mutations rouges. Statut : `review`.
- 2026-12-24 — **Revue de code P1** (passe complète, 0 CRITICAL / 0 HIGH / 4 MEDIUM / 9 LOW), remédiée : M-1 numéros des
  pièces et des écritures servis et affichés (dérogation « aucun Rust ») ; M-2 panneau des réglages relu après toute
  mutation, fermé si son année disparaît ; M-3 deux années à la même méthode et au même mode rendent
  `same_consideration` ; M-4 figure du manuel versée ; L-1 à L-9 traités (L-3 : ton `attention` de `Notice`, premier
  emploi). Trend : P1 0/0/4/9. Statut inchangé : `review`.
- 2026-12-24 — **Revue de code P2** (passe complète, 0 CRITICAL / 0 HIGH / 0 MEDIUM / 6 LOW), remédiée en un lot : L-1 à
  L-6. Trend : P1 0/0/4/9 → P2 0/0/0/6. Statut inchangé : `review`.
- 2026-12-24 — **Passe ciblée P3** (modèle C) sur le lot des LOW : 0/0/0/1 (N-1 renvoyé à 87-6). **Intégration** : fusion
  dans `epic/tva-7-recu` (`1f0646282`), puis reprise de la v0.29.0 (`c6ca54fdd`). Gate d'intégration complet unique vert
  (nextest 10187/10187, check, lint, Vitest, build ; XSD 3/3). Revue du code d'intégration des deux fusions :
  0/0/0/3 (LOW renvoyés à 87-6). Statut passé à `done`.

