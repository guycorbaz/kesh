# Story tva4b-5 — L'écran du décompte : comptabiliser et payer

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en mode non interactif, sur `epic/tva-4b-comptabiliser`
(tête `61cf2ecb7`, kickoff de l'epic, partie de `75f6a73c5` de `epic/tva-4-depots` : 84-1 à 84-5 développées,
84-6a, 84-6b et 84-7 en `ready-for-dev`). Les fiches sœurs tva4b-1, tva4b-3 et tva4b-6 s'écrivent en même temps et
n'existent pas encore à cette tête : ce que cette story attend d'elles est à la section « Dépendances », sous les noms
partagés du fichier d'epic, et se recontrôle à l'étape 0 (T0). Lignes citées : ce commit, sauf mention. -->

## Story

En tant qu'**assujetti à la TVA (ou son comptable) qui tient ses livres dans Kesh**,
je veux, **sur l'écran d'un décompte déposé, voir l'écriture de décompte que Kesh propose, la confirmer (ou l'annuler),
puis saisir la référence RF et le montant de la partie paiement du PDF du portail et suivre si le décompte est payé,
ouvert ou en retard**,
afin que **le solde de mon compte de décompte dise exactement ce que je dois à l'AFC (ou ce qu'elle me doit), que le
paiement me soit proposé au rapprochement bancaire, et que je sache quand l'intérêt moratoire commence à courir**.

En tant qu'utilisateur en **Consultation** (rôle Lecteur), je vois l'écriture de décompte, la référence, le montant et
le statut du paiement, sans pouvoir rien changer.

- Epic **TVA-4b** (numéro à attribuer, clés provisoires `tva4b-…`), « Comptabiliser et payer le décompte de TVA »,
  #397 ; story **tva4b-5** du découpage du kickoff : l'écran ; le serveur est tva4b-1 (écriture de décompte) et
  tva4b-3 (référence RF et montant). Fichier d'epic : `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`.
- **Aucune migration.** **Aucun changement de contrat de l'API** : l'écran consomme les routes de tva4b-1 et tva4b-3
  (D-1, D-2), et `GET /api/v1/vat-returns/{id}` de 84-3a, enrichi par tva4b-1/tva4b-3 (D-1 (e), D-2 (c)).
  Aucun fichier de `crates/` n'est touché hors des catalogues `crates/kesh-i18n/locales/*/messages.ftl`.
- **Issue** : refs #397 (aucune fermeture : la PR de l'epic la ferme, tva4b-7).

## Ce que la conception demande (recopié, fait foi pour le développement)

- **§ 6.3** : « L'action *Comptabiliser* propose **une** écriture, datée de la fin de la période : en effective, le
  mouvement de la période sur la TVA due et sur l'impôt préalable passe au compte de décompte (rôle `VatSettlement`) ;
  en TDFN et en taux forfaitaire, l'impôt calculé passe au compte de décompte, contre un compte de produit ou de charge
  choisi ; pour un rectificatif ou une concordance, seul le delta se comptabilise. Le PDF du portail est le
  justificatif de cette écriture. Le solde du compte de décompte est la dette envers l'AFC, ou la créance d'un
  remboursement. Le paiement passe par le rapprochement bancaire ordinaire, qui **propose** l'appariement par la
  référence RF et le montant. »
- **§ 6.2** : le PDF du portail porte une partie paiement avec l'IBAN de l'AFC et la référence SCOR « RF… » ; « Kesh
  demande à l'utilisateur la référence RF et le montant, qu'il confirme. Il peut les préremplir si la lecture du texte
  du PDF les trouve : c'est une proposition. »
- **§ 0, principes 5 et 6** : Kesh refuse l'impossible, avertit sur le discutable ; l'écriture du décompte est une
  proposition que l'utilisateur confirme.
- **§ 3.3** : paiement 60 jours après la fin de la période (art. 86 al. 1 LTVA) ; l'intérêt moratoire (art. 87 LTVA)
  est **signalé** avec sa date de départ, **jamais calculé** : l'AFC le facture (registre, Q-0-4).
- **Droit** (`droit-tva.md` § 6) : paiement dans les 60 jours (art. 86 al. 1) ; intérêt moratoire dû sans sommation
  (art. 87 al. 1) ; intérêt rémunératoire dès le 61e jour d'un remboursement (art. 88 al. 4).

## Contexte au code (relevé à la tête `61cf2ecb7`)

- **L'écran du dépôt (84-3b, 84-4b, 84-5 développées)** — dossier `frontend/src/lib/features/vat-returns/`, clés
  `vat-returns-*` (C-3b-1) :
  - `VatFilingSection.svelte` lit la liste de l'année, rend la vue d'ensemble puis `VatFilingPanel` (`:319-332`), la
    vue d'une version passée (`showsVersion`, `:150`, `:268-312`, `VatReturnFiledView vatReturn={version}` `:309`),
    l'historique et la concordance annuelle (`:347`). `canWrite = canWriteVatReturns(role)` (`:58`).
  - `VatFilingPanel.svelte` (657 lignes) : brouillon (`:455-549`, repère `<!-- 84-6b : pièces (brouillon) -->`
    `:527`) ; version courante déposée ou rouverte (`showsFiled`, `:98`, `:551-656`) : `VatReturnFiledView` (`:577`),
    phrase d'immuabilité (`:578-585`), lien vers le verrou (`:586-591`), repère `<!-- 84-4b : rouvrir, historique -->`
    (`:592`), *Rouvrir…*, *Préparer le rectificatif*, puis **repère `<!-- 84-6b : pièces -->` (`:646`)** et la note du
    grand livre (`:647-652`). Props `current: VatReturnDetail | null`, `canWrite`, `onUpdated`, `onStale`, `role`
    (`:44-72`). Traitement d'un échec : `surEchec` (`:230-287`), conflit relu (`PHRASE_CONFLIT`, `:212-216`), issue
    inconnue (`isUnknownOutcome`, `:231`).
  - `VatAnnualReconciliation.svelte` : concordance déposée (`isFiled`, `:90`, branche `:593-603`, repère
    `<!-- 84-6b : pièces (concordance) -->` `:601`) ; le détail d'une concordance déposée **n'est pas lu** (seul le
    brouillon l'est, `loadDraft`, `:115-131`) ; `canWrite` `:86` ; relecture `relire()` `:134-137`.
  - `VatReturnFiledView.svelte` (78 lignes) : vue en lecture seule d'une version déposée, sans geste (réemployée par
    84-4b pour une version passée).
  - `vat-returns.api.ts` (`BASE = '/api/v1/vat-returns'`, `:26` ; gestes en `{ retry: false }`, `:48`, `:64`, `:94`,
    `:103` ; `apiClient.delete(url, body)` `:108`). `vat-returns-access.ts:11` : `canWriteVatReturns(role)` = `Admin`
    ou `Comptable` — **seule** condition d'écriture du dossier.
  - `vat-returns.types.ts` : `VatReturnDetail` (`:85-121`) porte `amountDue`, `rfReference`, `computedAmountDue`,
    `periodStart`, `periodEnd`, `method`, `kind`, `status`, `version` ; **il ne déclare pas `settlementEntryId`**,
    pourtant sérialisé par le serveur (`crates/kesh-api/src/services/depots_tva.rs:753`, `DetailDuDepot` `:727-768`).
  - `vat-returns-labels.ts` : `vatReturnPayablePhrase(payableRounded)` (`:215-223`, « { $amount } à payer à l'AFC »
    / « … à recevoir de l'AFC », négatif par `isNonZeroDelta` de `vat-returns-correction.ts`, montant par
    `formatReportAmount` de `reports/reports.api`), `vatReturnStatusLabel`, `shortHash`.
  - Fixture Vitest : `vat-returns.test-helper.ts` (`rfReference: null`, `:195`).
- **Le symétrique d'une écriture proposée puis confirmée existe** : `lib/features/fiscal-years/RevaluationPanel.svelte`
  (37-5, 537 lignes) — aperçu lu au montage (`load`, `:100-113`), jeton de requête contre les réponses tardives
  (`request`, `:79`, `:101-104`), relecture, `posting`, `postError`, liste des écritures passées (`posted`), date du
  jour de Zurich injectable (`today = todayInZurich()`, `:63-64`), lien de compte `AccountLink`. Cette story en reprend
  le patron (aperçu, jeton, relecture, état de passation), non le code (aucun cours, aucune case).
- **Lien vers une écriture** : `/journal-entries/{id}` (`routes/(app)/journal-entries/[id]/+page.svelte`) ; patron du
  lien d'une écriture de règlement : `routes/(app)/supplier-invoices/[id]/+page.svelte:1262-1269`
  (`data-testid="supplier-invoice-settlement-entry"`, « Voir l'écriture de règlement »).
- **Choix d'un compte** : `lib/features/journal-entries/AccountAutocomplete.svelte` (props `accounts`, `value`,
  `loadError`, `onRetry`, `onSelect`, `allowClear`, `markInvalid`, `requiredAccountType`, `:15-55`) ; liste par
  `fetchAccounts()` (`lib/features/accounts/accounts.api.ts:16`). Patron d'un compte d'arrondi manquant :
  `lib/features/invoices/WriteOffDialog.svelte:190-198` (avis `border-warning bg-warning/10`).
- **Montant saisi** : `amountEntryPayload(raw)` et `amountEntryProblem(raw)` (`lib/features/journal-entries/balance.ts:173`,
  `:183`, Story 36-18a : « 1'250 » → `1250`, « 1.234 » ambigu) — le seul lecteur des montants saisis hors journal.
- **Dates** : `formatSwissDate`, `formatSwissDateTime` (`lib/shared/utils/swiss-date.ts:67`, `:79`) ;
  `todayInZurich` (`lib/shared/utils/local-date.ts:37`).
- **Erreurs** : `ApiError { code, message, details?, status }` ; `isApiError`, `errorMessageOf` (le message traduit
  par le serveur) ; `isUnknownOutcome` (`lib/shared/utils/unknown-outcome.ts:29`) ; `notifyError` (`lib/shared/utils/notify.ts`).
- **Échéance au serveur** : `echeance_de_remise` (`crates/kesh-core/src/accounting/vat_annual.rs:865-873`) et
  `JOURS_DE_REMISE = 60` (`:55`) — 60 jours après la fin d'une période infra-annuelle, dernier jour de février pour la
  périodicité annuelle. L'écran ne recalcule **aucune** échéance (C-5-4).
- **Rôle de compte** : `VatSettlement` (`crates/kesh-core/src/chart_of_accounts/mod.rs:80` ;
  `frontend/src/lib/features/accounts/accounts.types.ts:16`).
- **i18n** : `sitesTotal: 5173` (`frontend/src/lib/shared/i18n-keys.test.ts:1666`) ; règle de propriété des clés
  (`frontend/scripts/lint-i18n-ownership.js`) : ce dossier emploie `vat-returns-*`.
- **E2E** : `fileVatReturnViaApi(ctx, year, period)` (`frontend/tests/e2e/helpers/vat-form-fixtures.ts:66`),
  `compteDeRole`, `creerCompte`, `saisir`, `codesDeRecette` (même fichier, `:27-47`) ; `capturePath` et
  `KESH_E2E_CAPTURES_DIR` (`frontend/tests/e2e/vat-returns.spec.ts:38-40`) ; spec du dépôt `vat-returns.spec.ts`
  (`:110`).
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\subsection{Décompte TVA}`
  (`sec:decompte-tva`, `:521`), `\subsubsection{Déposer un décompte}` (`sec:depot-tva`, `:597`), « Corriger un
  décompte déposé » (`sec:decompte-tva-corriger`, `:643`), « La concordance annuelle » (`sec:concordance-tva`, `:679`) ;
  84-6b y ajoute « Les pièces du dépôt » (`sec:pieces-depot-tva`, 84-6b AC-14).

## Choix autonomes et questions produit

*(À reporter au registre par l'orchestrateur ; aucun ne change le comportement décrit par la conception.)*

- **C-5-1 — Deux composants autonomes, montés une ligne chacun.** `VatReturnSettlementPanel.svelte` (comptabiliser) et
  `VatReturnPaymentPanel.svelte` (paiement), dans `vat-returns/`, props `returnId`, `canWrite`, `readOnly`,
  `onStale` ; **chacun lit ses propres données** (`GET /vat-returns/{id}` pour la `version` et les champs de paiement ;
  `GET …/settlement`), comme le panneau des pièces de 84-6b (prop `returnId`). Motif : la concordance déposée n'a pas
  de détail chargé (`VatAnnualReconciliation.svelte:115-131`), et la `version` change après chaque geste
  (comptabiliser, annuler, payer) : un détail tenu par l'hôte serait périmé. Alternative : recevoir `current` de
  `VatFilingPanel` (impossible pour la concordance sans la modifier davantage). Réversible.
- **C-5-2 — Où ils se montent.** (a) `VatFilingPanel.svelte`, branche de la version courante, juste après le repère
  `<!-- 84-6b : pièces -->` (`:646`) — ou après le panneau des pièces si 84-6b l'y a inséré —, `returnId = current.id` ;
  (b) `VatAnnualReconciliation.svelte`, concordance déposée, après le repère `<!-- 84-6b : pièces (concordance) -->`
  (`:601`), `returnId = filedId` ; (c) la vue d'une version passée de `VatFilingSection.svelte` (`:309`) : panneau de
  comptabilisation en `readOnly` (lien, aucun bouton), panneau de paiement **modifiable** (C-5-13). Jamais sur un brouillon.
  Repère laissé pour tva4b-6 : aucun (tva4b-6 travaille au rapprochement, à la fiche d'écriture et à la concordance).
- **C-5-3 — Le serveur décide ce qui est offert.** Le panneau de comptabilisation n'affiche *Comptabiliser* que si
  `GET …/settlement` rend une proposition (`state = "proposed"`, `proposal` non nul, D-1 (a)), *Annuler la
  comptabilisation* que si elle rend une écriture passée (`state = "settled"`) dont `settled.cancellable` est vrai ;
  aucune règle de statut ni de méthode n'est recopiée côté client (pas de `method === 'effective'` à l'écran). Ce que
  le serveur refuserait avec la même proposition (`proposal.blockers[]`) se lit tel quel et désactive *Confirmer* :
  l'écran ne recalcule aucun de ces cas. Le serveur reste juge de tout geste : un refus s'affiche par son
  message traduit (`errorMessageOf`).
- **C-5-4 — L'échéance, le statut du paiement et la date de départ de l'intérêt viennent du serveur** (D-2 (c)),
  calculés par une fonction de `kesh-core` qui réemploie `echeance_de_remise` (`vat_annual.rs:865`) et l'horloge de
  Zurich du serveur. Motif : une seule règle (l'échéancier de l'Epic 87, 87-4, la lira aussi) ; la périodicité
  annuelle (fin février) se calculerait faux par un « + 60 jours » côté client. Alternative : fonction pure côté
  client (deux règles à tenir). Réversible.
- **C-5-5 — Aucun contrôle ISO 11649 côté client.** Le champ RF est seulement rogné ; espaces intérieurs et casse
  partent tels quels, le serveur normalise et juge (`400 VAT_RF_REFERENCE_INVALID`, message affiché **sous le
  champ**). Motif : une seule règle (tva4b-3) ; un second contrôle divergerait (DRY). Alternative : contrôle
  mod 97 en TypeScript (doublon).
- **C-5-6 — Le montant se saisit positif, avec son sens.** Deux boutons radio *À payer à l'AFC* / *À recevoir de
  l'AFC* et un montant positif lu par `amountEntryPayload` ; la charge envoyée est signée (`amountDue` négatif pour un
  remboursement, colonne `amount_due` : « dû positif, remboursement négatif », migration de l'Epic 84). Le sens par
  défaut suit le signe du montant confirmé s'il existe, sinon celui de `computedAmountDue` pour un décompte `initial`
  ou une concordance ; pour un rectificatif (`kind = correction`), dont le serveur compare le montant à l'**écart** avec
  la version remplacée (tva4b-3 AC-9, `basis = "delta"`) et non au total, **aucun sens n'est prérempli** (sauf celui
  du montant confirmé ou de la proposition du PDF) et *Enregistrer* reste inactif tant qu'il n'est pas choisi. Motif :
  un signe moins tapé à la main est l'erreur la plus probable. Réversible.
- **C-5-7 — L'écart au montant calculé vient du serveur, jamais de l'écran.** Le serveur compare le montant au
  « montant de comparaison » (`computed_amount_due` du total pour un `initial` ou une concordance, **écart** avec la
  version remplacée pour un rectificatif, tva4b-3 AC-9) et rend `notices[]` (`VAT_AMOUNT_DUE_DIFFERS`,
  `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`, `VAT_RF_REFERENCE_MISSING`) à la réponse de `PUT …/payment` et de
  `GET …/payment/proposal`. L'écran les affiche par leur message serveur (composant `VatReturnNotices` réemployé
  avec la phrase de C-5-14, DRY) ; il ne
  compare aucun montant (un écart calculé à la frappe contre `computedAmountDue` serait faux pour un rectificatif et
  doublerait l'avis du serveur). Motif : une seule règle. Jamais un refus. Alternative : avis à la frappe (écartée,
  deux règles).
- **C-5-8 — *Proposer depuis le PDF du portail* préremplit, n'enregistre rien.** Le bouton appelle `GET …/payment/proposal`
  et remplit les champs encore modifiables avec ce qui a été trouvé, marqués « proposé, à vérifier » ; seul
  *Enregistrer* écrit (principe « Kesh propose, l'utilisateur confirme »). Aucun champ trouvé, ou plusieurs candidats (`ambiguous`) : une phrase le dit, les
  candidats se listent en lecture, et les champs restent tels quels.
- **C-5-9 — La date se juge au serveur, par l'aperçu.** Un changement de date ou de compte d'arrondi relit la
  proposition par `GET …/settlement?date=…&roundingAccountId=…` (D-1 (a) : l'aperçu d'un choix), avec **les deux**
  choix en cours (changer la date garde le compte d'arrondi choisi, et l'inverse) ; l'écran affiche les
  `warnings[]` et `blockers[]` rendus (`VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD`, `VAT_SETTLEMENT_DATE_MOVED`…) et se sert du
  `fingerprint` rendu pour cette date et ces lignes. Aucune comparaison de dates côté client (une seule règle) ; la
  relecture est une lecture sans trace, annulable par jeton (dernière réponse seule retenue). Les verrous restent au
  serveur.
- **C-5-10 — Annuler : confirmation, sans motif.** tva4b-1 retient une annulation **sans motif** (C-1-11, AC-13 :
  corps `{ version }`) : le dialogue se confirme sans champ de saisie ; `reason` n'est jamais envoyé.
- **C-5-11 — Libellés de statut par `switch` littéral** (quatre valeurs servies : `open`, `paid`, `overdue`, `nothing_due`, tva4b-3 AC-22), sans clé composée (patron C-3b-8) : aucun site de gabarit
  neuf (`MOTIFS_DYNAMIQUES`, `CARDINALITES`, `SITES_GABARIT_ATTENDUS` inchangés) ; valeur inconnue affichée brute
  avec un `console.warn`.
- **C-5-12 — Spec E2E neuve `vat-return-settlement.spec.ts`**, distincte de `vat-returns.spec.ts` : elle comptabilise
  et paie, donc écrit au grand livre ; mise en place par les aides de `vat-form-fixtures.ts`, enrichies d'une aide
  `settleVatReturnViaApi(ctx, id, version)` réemployée par tva4b-6.
- **C-5-13 — Version passée.** Une version `superseded` montre son écriture de décompte (lien ; la comptabilisation y
  est en lecture seule : ni *Comptabiliser* ni *Annuler*) ; son **paiement reste modifiable** : le serveur admet la
  référence et le montant sur `filed`, `reopened` et `superseded` (tva4b-3 AC-6, un décompte remplacé peut rester à
  payer), et un paiement qu'on ne pourrait plus enregistrer ne serait jamais proposé au rapprochement. Le panneau de
  paiement reçoit donc `readOnly = false` dans la vue d'une version passée ; celui de comptabilisation, `readOnly`.
  Limite assumée : annuler la comptabilisation d'une version passée ne se fait pas à l'écran (issue à ouvrir par
  l'orchestrateur).
- **C-5-14 — La phrase d'un avertissement ou d'un blocage : le `message` du serveur.** `VatReturnNotices` (84-4b)
  rend par défaut `vatReturnNoticeLabel` (`vat-returns-labels.ts:104`), un `switch` sur les codes du dépôt dont le
  `default` affiche une phrase générique (« Kesh signale un point à vérifier sur ce dépôt… », `:143-147`) : réemployé
  tel quel, il rendrait cette phrase générique pour **tous** les codes de tva4b-1 et tva4b-3. Les deux panneaux lui
  passent donc sa prop existante `label` (`VatReturnNotices.svelte`, prop `label?`) avec une fonction neuve et pure
  `vatReturnServedNoticeLabel(n)` de `vat-returns-labels.ts` : `n.message` s'il est non vide (texte traduit par le
  serveur, `VatReturnNotice.message`, `vat-returns.types.ts:183`), sinon `vatReturnNoticeLabel(n)` (la phrase
  générique, avec son `console.warn`). Écart motivé à C-4b-8 (« l'écran garde ses phrases ») : les listes de codes de
  tva4b-1 et tva4b-3 sont closes et servies traduites ; recopier côté client la phrase de chaque code de leurs `warnings`, `blockers` et `notices` doublerait la règle
  de leurs paramètres. Les **blocages** exigent `role="alert"`, que le composant n'offre pas (bloc en `role="status"`
  ou rôle par élément, `statusPerItem`) : une prop facultative `alert?: boolean` (défaut `false`, appels existants
  inchangés) lui est ajoutée, qui pose `role="alert"` sur le bloc. Les `data-testid` se passent par `testId` et
  `itemTestId` (le défaut `vat-return-reopen-notices` n'est jamais gardé). Alternative : un bloc propre aux panneaux
  (doublon du rendu et du lien d'action). Réversible.
- **C-5-15 — Règle d'interface du mainteneur (2026-12-10), appliquée aux formulaires de l'écran.** Le dialogue de
  comptabilisation ne porte que **deux champs** (date, compte d'arrondi : l'aperçu est une lecture, *Confirmer* un
  bouton), sous la borne de quatre : il reste un dialogue, et la confirmation d'annulation (sans champ) aussi. Le
  formulaire du paiement (référence RF, sens, montant : **trois champs**, plus *Proposer depuis le PDF du portail*) se
  déploie **dans le panneau de la page** (« formulaire en place », AC-9), jamais en fenêtre. Un champ neuf qui porterait
  l'un de ces formulaires à quatre champs ou plus le déplace dans un panneau de la page (le dialogue de comptabilisation
  devient alors un panneau sous le bouton *Comptabiliser…*, sans changer ses `data-testid`). Aucun écran de cette
  story n'a d'historique : pas de page entière. Motif : décision du mainteneur, comptage écrit pour que le
  développement ne le refasse pas. Réversible.

*Choix du développement (2026-12-12) :*

- **C-5-16 — Le client dans un module à part, `vat-return-settlement.api.ts`** (et non dans `vat-returns.api.ts`,
  T2). Contexte : les tests des trois hôtes simulent `vat-returns.api` avec des réponses ordonnées ; une lecture de
  plus par les panneaux les aurait consommées. Option retenue : patron de `vat-return-documents.api.ts` (84-6b) —
  les hôtes simulent le module neuf d'un bloc ; `readVatReturnPayment` y délègue à `getVatReturn` (une ligne, pas de
  seconde adresse). `PUT` et `DELETE` n'acceptent pas d'options dans `api-client.ts` (`:686`, `:704`) et ne sont
  jamais rejoués (méthodes non idempotentes, `:414-431`) : seul le `POST` porte `{ retry: false }`. Alternative :
  enrichir `vat-returns.api.ts` et réécrire les simulations des hôtes. Réversible.
- **C-5-17 — La relecture croisée par un signal partagé** (`vat-return-refresh.svelte.ts`), réponse au point 3 de la
  Séquence : le `{#key}` de `VatFilingSection.svelte` ne couvre ni la concordance ni la vue d'une version passée, et
  un jeton `refreshKey` aurait exigé un état neuf dans chacun des trois hôtes. Option retenue : un compteur par
  décompte, lu par l'`$effect` de lecture de chaque panneau, incrémenté après un geste réussi, un conflit ou une
  issue inconnue ; une lecture ne l'incrémente jamais (aucune boucle). L'hôte est relu par `onStale()` comme avant.
  Alternative : `refreshKey` passé par les hôtes. Réversible.
- **C-5-18 — Le delta d'une concordance sans écriture précédente** : la phrase « cette écriture porte le décompte
  entier » (AC-4 (c)) serait fausse pour une concordance, dont les lignes sont déjà la différence de l'année
  (`docs/api-external.md`, § Comptabiliser, « Une concordance annuelle porte ses propres lignes, qui sont déjà le delta
  de l'année ») ; elle dit donc « la concordance ne porte que les différences de l'année avec les décomptes déposés ».
  Réversible.
- **C-5-19 — La pastille du statut de paiement passe par `StatusBadge`** (garde `pastilles-inventory.test.ts`, Story
  98-1) avec une table de tons `vatPaymentStatusTone` (`open` info, `paid` succès, `overdue` danger, `nothing_due`
  neutre) dans `vat-return-status-tone.ts`. Le mot reste toujours écrit. Réversible.
- **C-5-20 — Le formulaire de paiement ne préremplit pas le montant calculé** : vide sans montant confirmé (la
  proposition du PDF ou la saisie le remplissent), pour ne pas faire enregistrer un montant que l'utilisateur n'a pas
  lu sur le PDF du portail (« Kesh propose, l'utilisateur confirme »). Réversible.

**Questions produit (tranchées comme le dirait la conception ; le développement suit la proposition) :**

- **Q-5-1 — Échéance d'une concordance annuelle.** La loi ne donne pas, dans nos notes, l'échéance du solde d'une
  concordance (art. 72 LTVA ; finalisation au 240e jour). Proposition : pour `kind = annual`, aucune échéance ni
  statut « en retard » ; l'écran dit « L'AFC fixe l'échéance du solde de la concordance dans sa facture. » (le serveur
  rend `paymentDueDate: null`, D-2 (c)) ; une concordance au solde nul (statut servi `nothing_due`) dit la phrase du
  montant nul de l'AC-8, non celle-ci. Signaler, jamais bloquer : un « en retard » faux à chaque concordance serait
  du bruit.
- **Q-5-2 — Échéance d'un rectificatif.** Proposition : pour un supplément, celle de la période (fin + 60 jours, ou
  fin février en périodicité annuelle) ; pour un remboursement, le dépôt + 60 jours (tva4b-3 AC-21, art. 88 al. 4) ;
  un rectificatif de supplément déposé après l'échéance paraît donc d'emblée « en retard ». Le serveur tranche
  (D-2 (c)) ; l'écran affiche. Le sens d'un rectificatif sans montant confirmé n'est pas connu de l'écran (le serveur
  le juge sur l'écart, que le détail ne sert pas ; `computedAmountDue` y est le total de la période) : la phrase de
  retard y est neutre — « L'échéance du { $date } est passée : un intérêt court depuis le { $from } (moratoire sur un
  supplément, art. 87 LTVA ; rémunératoire sur un remboursement, art. 88 al. 4 LTVA) ; Kesh ne le calcule pas. » ;
  le montant confirmé posé, son signe choisit la phrase du paiement ou celle de Q-5-3.
- **Q-5-3 — Remboursement en retard.** Proposition : un remboursement non reçu après l'échéance se dit « remboursement
  attendu depuis le … ; l'AFC doit un intérêt rémunératoire dès le 61e jour (art. 88 al. 4 LTVA) », sans calcul,
  comme l'intérêt moratoire (Q-0-4).
- **Q-5-4 — TDFN et taux forfaitaire.** Le panneau de comptabilisation affiche le message du refus
  `VAT_SETTLEMENT_METHOD_NOT_SERVED` (tva4b-1, C-0-6) dans un avis d'information, suivi de « Passez l'écriture à la
  main depuis le journal en attendant ; le paiement se suit ci-dessous comme pour tout décompte. » ; le panneau de
  paiement reste entier (la référence et le montant valent pour toute méthode).
- **Q-5-5 (développement) — La date de « remboursement attendu depuis le … » (Q-5-3)** : l'échéance servie
  (`paymentDueDate`, dépôt + 60 jours), non `interestFrom` ; la phrase dit ensuite « dès le 61e jour ». Tranché ainsi
  parce que c'est la date que l'utilisateur lit à la ligne *Échéance* juste au-dessus.

## Critères d'acceptation

### Le panneau de comptabilisation

1. **AC-1 — Place et lecture.** `VatReturnSettlementPanel.svelte` (`data-testid="vat-return-settlement"`), monté aux
   trois places de C-5-2 (une ligne chacune), lit au montage `GET /api/v1/vat-returns/{returnId}/settlement`
   (fonction `getVatSettlement(id, { date?, roundingAccountId? })` de `vat-returns.api.ts`) ; une réponse arrivée pour
   un `returnId` ou un aperçu précédent est ignorée (jeton de lecture, patron `RevaluationPanel.svelte:79`,
   `:101-104`). États : chargement (`role="status"`), erreur (`role="alert"`, `errorMessageOf`, bouton *Relire*), et
   les états de l'AC-2 à l'AC-6. `409 VAT_RETURN_NOT_FILED` à la lecture (version rouverte non comptabilisée : le
   panneau est monté sur la version courante rouverte comme sur la déposée) n'est **pas** une erreur : avis
   d'information `data-testid="vat-return-settlement-not-filed"`, message du serveur, ni bouton ni *Relire* ; de même
   pour une version passée (`superseded`) jamais comptabilisée, dans la vue d'une version passée (tva4b-1 AC-11 :
   statut autre que `filed` et non comptabilisé). Vitest :
   les états, la réponse périmée ignorée, le montage dans les trois hôtes (fixture déposée → panneau présent ;
   brouillon → absent), `NOT_FILED` rendu en avis.
2. **AC-2 — Non comptabilisé : *Comptabiliser…*.** Si la réponse porte `state = "proposed"`, le panneau dit
   « Ce décompte n'est pas encore comptabilisé. » et, pour `canWrite` sans `readOnly` et si `proposal.nothingToPost`
   est faux, offre *Comptabiliser…* (`data-testid="vat-return-settle"`). Pour le Lecteur ou en `readOnly` : la phrase
   seule. `nothingToPost` vrai : « L'écart avec les écritures déjà passées est nul : rien à comptabiliser. », aucun
   bouton. Vitest : les deux rôles, `nothingToPost`.
3. **AC-3 — Le dialogue de comptabilisation : l'aperçu.** *Comptabiliser…* relit la proposition (un nouvel appel de
   l'AC-1, jamais une lecture ancienne) puis ouvre un dialogue (`$lib/components/ui/dialog`,
   `data-testid="vat-return-settle-dialog"`) qui montre, tels que servis (`proposal`, tva4b-1 AC-11) :
   (a) le libellé de l'écriture (`label`, unique) et un tableau des lignes proposées (compte : `accountNumber` et
   `accountName` ; débit ; crédit ; montants par `formatReportAmount`), la ligne du compte de décompte comprise,
   `data-testid="vat-return-settle-line"` portant `data-kind` (`vat`, `settlement`, `rounding`, `previous`) ;
   (b) le total débit = total crédit servi (`totals`) ; (c) la phrase de sens : « Solde au compte de décompte : { $amount } à
   payer à l'AFC » ou « … à recevoir de l'AFC » (`vatReturnPayablePhrase(proposal.settlementAmount)` réemployée) ;
   (d) les `warnings[]` (composant `VatReturnNotices` réemployé, phrase `vatReturnServedNoticeLabel` de C-5-14,
   `testId="vat-return-settle-warnings"`) et les `blockers[]` (même composant, même phrase,
   `testId="vat-return-settle-blockers"`, prop `alert` : `role="alert"`) ; un blocage
   `VAT_SETTLEMENT_ACCOUNT_MISSING` est suivi du lien *Plan comptable* (`href="/accounts"`), comme son refus à l'AC-7. Aucun montant recalculé côté client. Vitest :
   lignes, `data-kind`, totaux, sens dans les deux signes, avertissements et blocages rendus par leur `message`
   serveur (un code neuf, absent de `vatReturnNoticeLabel`, ne rend pas la phrase générique), `role="alert"` des
   blocages.
4. **AC-4 — Date, compte d'arrondi, delta, confirmation.**
   (a) **Date** : champ `type="date"` prérempli par `proposal.date` ; la modifier relit la proposition avec
   `?date=` (C-5-9) : les avertissements (hors période, date déplacée) viennent du serveur ; vide : *Confirmer*
   inactif. `proposal.dateMoved` non nul : le motif est dit par le `warning` `VAT_SETTLEMENT_DATE_MOVED`.
   (b) **Compte d'arrondi** : si `proposal.rounding` est non nul, un `AccountAutocomplete` prérempli par
   `rounding.accountId` (le choix en cours, sinon `proposedAccountId`) ; le changer relit la proposition avec
   `?roundingAccountId=` ; le blocage `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING` ou `…_INVALID` s'affiche par le
   composant de blocages de l'AC-3 (patron d'avis `WriteOffDialog.svelte:190-198`) et désactive *Confirmer* : aucune
   règle de compte côté client ; `rounding` nul : aucun champ. Liste des comptes par `fetchAccounts()` ; échec de
   lecture : `loadError` et *Réessayer* (props existantes).
   (c) **Delta** : si `proposal.basis` vaut `correction` ou `annual`, un encadré
   `data-testid="vat-return-settle-delta"` : « Seul l'écart est comptabilisé : la version { $revision } (ou les
   décomptes de l'année) a déjà été comptabilisée par l'écriture n° { $number } du { $date }. » — une ligne par
   `proposal.previousEntries[]` (`revision`, `entryNumber`, `entryDate`, lien `/journal-entries/{entryId}` en nouvel
   onglet) ; si `previousEntries` est vide : « Aucune version précédente n'est comptabilisée : cette écriture porte le
   décompte entier. » (C-0-4 ; le `warning` `VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED` s'ajoute par AC-3 (d)). Une ligne
   `kind = previous` se légende « ancien compte : contre-passé ».
   (d) **Confirmer** (`data-testid="vat-return-settle-confirm"`) envoie `POST …/settlement`
   `{ version, date, roundingAccountId?, fingerprint }` — `version`, `date`, `roundingAccountId` et `fingerprint`
   **de la dernière proposition lue et affichée** (la `version` est celle de cette même réponse : une seule lecture,
   aucune relecture séparée du détail ; **seule exception**, un aperçu remplacé par `409 VAT_SETTLEMENT_PROPOSAL_CHANGED`, qui ne porte aucune `version` : elle reste celle de la lecture précédente, AC-7) ; `roundingAccountId` seulement si `proposal.rounding` est non nul ;
   `{ retry: false }`, bouton inactif pendant l'envoi et tant qu'un aperçu est en vol ou qu'un blocage existe.
   Succès (`200 { vatReturn, entry, warnings }`) : dialogue fermé, toast « Écriture de décompte passée. » (les
   `warnings` de la réponse affichés par `VatReturnNotices`, phrase `vatReturnServedNoticeLabel` de C-5-14), relecture du panneau, `onStale()`. Vitest : chaque cas ;
   corps exact envoyé (date modifiée, compte d'arrondi changé, sans compte d'arrondi quand il n'y a pas d'écart,
   `fingerprint` de la dernière réponse et non de la première).
5. **AC-5 — Comptabilisé : lien et *Annuler la comptabilisation…*.** Si `state = "settled"`, le panneau dit
   « Comptabilisé par l'écriture n° { $number } du { $date } » (`settled.entry`) avec le lien *Voir l'écriture de
   décompte* (`href="/journal-entries/{entry.id}"`, `data-testid="vat-return-settlement-entry"`), pour tous les rôles et
   en `readOnly`. Pour `canWrite` sans `readOnly` et `settled.cancellable` vrai : *Annuler la comptabilisation…*
   (`data-testid="vat-return-settlement-cancel"`) ouvre une confirmation **sans champ de saisie** (C-5-10) :
   « L'écriture n° { $number } sera contre-passée : elle reste au journal avec son écriture inverse, et le décompte
   pourra être comptabilisé à nouveau. » ; *Confirmer* envoie `DELETE …/settlement` `{ version }` (`apiClient.delete`
   avec corps), `version` de la réponse du panneau, `{ retry: false }`. `cancellable` faux : le bouton est remplacé par
   la raison dite par `cancelBlockedBy` (`VAT_SETTLEMENT_PAID` : « Le paiement est rapproché : annulez d'abord le
   rapprochement, à l'écran de rapprochement. » ; `VAT_SETTLEMENT_LATER_VERSION_SETTLED` : « Une version plus récente
   est comptabilisée : annulez d'abord la sienne. » ; valeur inconnue : rendue brute avec un `console.warn`, C-5-11).
   Les gels ne sont pas dans `cancelBlockedBy` (tva4b-1 AC-11) : opposés par le `DELETE`, leur refus s'affiche dans
   la confirmation, qui reste ouverte avec son seul bouton *Fermer* actif (rien n'y est modifiable). Succès (`200 { vatReturn, reversalEntry }`) : toast
   « Comptabilisation annulée. », relecture, `onStale()`. Vitest : lien, rôle Lecteur sans bouton, corps envoyé,
   `cancellable` faux pour chacune des deux raisons.
6. **AC-6 — TDFN et taux forfaitaire.** Sur `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` à la lecture (le seul cas : tva4b-1
   AC-11 ne rend pas d'état `method_not_served`), le panneau affiche un avis d'information
   (`data-testid="vat-return-settlement-not-served"`) : le message du serveur puis la phrase de Q-5-4 ; aucun bouton,
   aucun état d'erreur ni *Relire*. Vitest.
7. **AC-7 — Refus et courses.** Tout refus d'un geste s'affiche par son message traduit (`errorMessageOf`) ; en
   particulier : `409 VAT_RETURN_ALREADY_SETTLED`, `409 VAT_RETURN_NOT_SETTLED`, `409 VAT_RETURN_NOT_FILED`
   (relecture du panneau et `onStale()`, dialogue fermé) ; `409 VAT_SETTLEMENT_PAID` et
   `409 VAT_SETTLEMENT_LATER_VERSION_SETTLED` (dialogue fermé, message suivi de la phrase de l'AC-5) ;
   `409 VAT_SETTLEMENT_PROPOSAL_CHANGED { proposal }` (la proposition a changé depuis l'aperçu : l'écran **remplace**
   l'aperçu par la proposition rendue, dialogue ouvert, message dit « La proposition a changé : vérifiez-la avant de
   confirmer. », rien n'est rejoué ; le champ date reprend la `date` de la proposition rendue, qui est la date envoyée, le serveur recalculant avec elle, et le `fingerprint` envoyé ensuite est le sien ; la `version` reste celle de la dernière lecture, le refus n'en portant aucune (le serveur l'a jugée avant, `OPTIMISTIC_LOCK_CONFLICT` précédant ce code, tva4b-1 AC-12) ; l'autre cause de ce code — une date non reçue devenue proposable après la lecture, tva4b-1 AC-14 — ne se produit pas depuis l'écran, qui envoie toujours la date, et n'a pas de cas de test ici) ; `409 VAT_SETTLEMENT_NOTHING_TO_POST` (dialogue fermé, relecture) ;
   `400 VALIDATION_ERROR` (refus de forme des routes `…/settlement`, JSON, tva4b-1 C-1-17 : corps mal formé, `date` mal formée ou hors de la plage de la base, `roundingAccountId` illisible ; message du serveur dans le dialogue, qui reste ouvert, jamais l'état d'erreur du panneau ; sur la **relecture d'un aperçu** (`?date=`), le message se lit sous le champ date (`data-testid="vat-return-settle-date-error"`, `aria-invalid` sur le champ), la dernière proposition valide reste affichée et *Confirmer* est inactif tant que la date n'a pas été relue sans refus ; le même refus à la **première lecture** de l'AC-1 est l'état d'erreur avec *Relire*) ; `409 VAT_SETTLEMENT_DATE_UNAVAILABLE` (défensif : la date étant toujours envoyée, ce refus ne vient pas de l'écran ; la proposition sans date le dit par son blocage, AC-3 (d), et *Confirmer* reste inactif sur une date vide, AC-4 (a)) et `400 VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING` / `…_INVALID` (message dans
   le dialogue, qui reste ouvert) ; `400 VAT_SETTLEMENT_ACCOUNT_MISSING` (message, suivi du lien *Plan comptable*
   `href="/accounts"`) ; refus des gels (`PERIOD_LOCKED`, exercice clos, `ACCOUNT_FROZEN`…) : message dans le
   dialogue, qui reste ouvert (la date peut changer) ; conflit de version (`409 OPTIMISTIC_LOCK_CONFLICT`) : phrase
   `vat-returns-conflict-reloaded` existante, relecture, dialogue fermé ; issue inconnue (`isUnknownOutcome`) : phrase
   `vat-returns-unknown-outcome` existante et relecture, **aucun rejeu** ; `404 VAT_RETURN_NOT_FOUND` : `onStale()`.
   Vitest : un test par famille, dont `VALIDATION_ERROR` à la relecture d'un aperçu (message sous la date, lu par `vat-return-settle-date-error`, `aria-invalid` posé, *Confirmer* inactif) et `PROPOSAL_CHANGED` (aperçu remplacé, date reprise, puis *Confirmer* : corps envoyé portant le `fingerprint` de la proposition rendue et la `version` de la lecture précédente).

### Le panneau de paiement

8. **AC-8 — Lecture.** `VatReturnPaymentPanel.svelte` (`data-testid="vat-return-payment"`), monté à côté du panneau
   de comptabilisation (C-5-2), lit `GET /vat-returns/{returnId}` (jeton contre les réponses tardives) et montre :
   le **montant calculé par Kesh** (`computedAmountDue`, phrase `vatReturnPayablePhrase` ; pour un rectificatif,
   étiqueté « total de la période : le montant du rectificatif est l'écart avec la version remplacée »), la
   **référence RF** confirmée (groupée par quatre caractères à l'affichage, valeur entière en `data-value`) ou « non
   saisie » ; le **montant confirmé** (`amountDue`, même phrase) ou « non saisi » ; le **statut** (AC-10) ;
   l'**échéance** (`paymentDueDate`, `formatSwissDate`) ; `paymentDueDate` nul (D-2 (c)) : statut servi
   `nothing_due` (montant nul pour le serveur, **quel que soit le `kind`**, concordance comprise : tva4b-3 AC-22), ou
   décompte autre qu'une concordance, « Aucune échéance : le montant à payer ou à recevoir est nul. » ; concordance
   (`kind = annual`) d'un autre statut, la phrase de Q-5-1 — le choix entre les deux phrases se fait sur
   `paymentStatus` et `kind` servis, jamais sur un montant lu à l'écran (une concordance au solde nul ne dit pas que
   l'AFC fixera une échéance qui n'existe pas) ; si payé, le lien *Voir l'écriture de paiement* (`href="/journal-entries/{paymentEntryId}"`,
   `data-testid="vat-return-payment-entry"`). Vitest : chaque champ, rempli et vide ; `paymentDueDate` nul sur une
   concordance et sur un décompte `initial` (deux phrases distinctes), et sur une concordance `nothing_due` (phrase du
   montant nul, non celle de Q-5-1), et sur un rectificatif `nothing_due` dont `computedAmountDue` (total de la période) n'est pas nul (écart nul : la phrase du montant nul s'affiche sans contredire l'étiquette « total de la période »).
9. **AC-9 — Saisir la référence et le montant (Comptable, Administrateur).** Pour `canWrite`, sans `readOnly`, tant
   que le décompte n'est pas payé : *Saisir la référence et le montant* (ou *Modifier…* s'ils existent) ouvre un
   formulaire en place : champ **Référence RF** (`data-testid="vat-return-payment-rf"`, facultatif : rogné à l'envoi,
   vide envoyé `null`, C-5-5) ; **sens** (C-5-6, `data-testid="vat-return-payment-direction"`) ; **montant** positif
   (`data-testid="vat-return-payment-amount"`, `amountEntryProblem` affiché sous le champ : « ambigu », « illisible ») ;
   *Proposer depuis le PDF du portail* (`data-testid="vat-return-payment-propose"`, C-5-8) ; *Enregistrer*
   (`data-testid="vat-return-payment-save"`), inactif tant que le montant est illisible, ambigu ou vide, que le sens
   n'est pas choisi (C-5-6), et pendant l'envoi — **la référence vide ne bloque pas** : le serveur l'admet
   (tva4b-3 AC-5, `rfReference` vide = `null`) et signale `VAT_RF_REFERENCE_MISSING` (signaler, jamais bloquer ; un
   remboursement n'en a pas besoin) ; *Annuler* referme sans rien écrire. *Enregistrer* envoie `PUT …/payment`
   `{ version, rfReference, amountDue }` (`amountDue` en chaîne décimale signée, `rfReference` `null` si vide),
   `{ retry: false }`. Succès (`200`, le détail et `notices`) : formulaire fermé, toast « Référence et montant
   enregistrés. », `notices` affichées (`VatReturnNotices`, phrase de C-5-14, C-5-7), le détail rendu remplace l'état du panneau (la
   `version` rendue est celle à renvoyer ensuite ; des valeurs identiques ne l'incrémentent pas, tva4b-3 AC-8),
   `onStale()`. Vitest : corps exact pour un paiement et pour un remboursement (« 1'250.50 » à recevoir →
   `"-1250.50"`), référence vide → `null`, garde-fous du bouton, `notices` affichées.
10. **AC-10 — Statut et échéance.** Le statut servi (`paymentStatus`, tva4b-3 AC-22) s'affiche par
    `vatReturnPaymentStatusLabel` (C-5-11) : `open` « Ouvert », `paid` « Payé » (« Reçu » pour un remboursement),
    `overdue` « En retard », `nothing_due` « Rien à payer » (montant nul pour le serveur : ni échéance ni intérêt, tva4b-3 C-3-19 ; `paid` l'emporte) ; badge `data-testid="vat-return-payment-status"` portant `data-status`. Le sens (paiement
    ou remboursement) est celui du signe de `amountDue` s'il est posé, sinon de `computedAmountDue` pour un `initial`
    ou une concordance ; un rectificatif sans `amountDue` est **sans sens** (libellé « Payé », phrase de retard neutre
    de Q-5-2). Pour `overdue` : dû à l'AFC, « L'échéance du { $date } est passée : un intérêt moratoire
    court depuis le { $from } (art. 87 LTVA) ; Kesh ne le calcule pas, l'AFC le facture. » ; remboursement, la phrase
    de Q-5-3 ; rectificatif sans montant confirmé, la phrase neutre de Q-5-2. `paymentDueDate` et `interestFrom` servis par le serveur, jamais
    calculés. Vitest : les quatre statuts (`nothing_due` sans échéance ni phrase d'intérêt, sans sens) × les deux sens pour `paid`, rectificatif sans montant confirmé en retard (phrase neutre,
    aucune mention du seul intérêt moratoire), la concordance sans échéance, valeur inconnue rendue brute.
11. **AC-11 — *Proposer depuis le PDF du portail*.** Le bouton appelle `GET …/payment/proposal` (forme de tva4b-3
    AC-17 : `rfReference` et `amountDue` portent chacun `status` ∈ `proposed`, `ambiguous`, `not_found`) ; pour un
    statut `proposed`, `value` remplit le champ — pour le montant, sa **valeur absolue** (`value` est signé, tva4b-3
    AC-15 règle 3 : un remboursement y est négatif ; le `-` de tête est retiré, le champ ne portant que des montants
    positifs) et le sens tiré de `amountDue.direction` (`refund` → *À recevoir de l'AFC*), jamais du signe —, marqué
    « proposé depuis le PDF du portail : vérifiez avant d'enregistrer » (`data-testid="vat-return-payment-proposed"`) ; `ambiguous` : les
    `candidates` sont listés en lecture, **rien n'est rempli**, la phrase dit de choisir à la main ; `not_found` pour
    les deux champs, ou `VAT_PAYMENT_NO_PORTAL_PDF` dans `notices` : la notice s'affiche par son message servi (phrase de C-5-14 ;
    le texte « Kesh n'a trouvé ni référence ni montant… » est celui de tva4b-3, à qui il revient de le rédiger, non
    d'un libellé de l'écran) et les champs restent tels quels. Les `notices` de la proposition (pièce illisible
    comprise) s'affichent de même. La `version` rendue n'est pas reprise (le `PUT` envoie celle du
    panneau, relue : une version plus récente que celle affichée signifie un changement que l'utilisateur n'a pas
    vu, et le `409 OPTIMISTIC_LOCK_CONFLICT` qui suit le fait relire — écart voulu à « la `version` à renvoyer au
    `PUT` » de tva4b-3 AC-17). Rien n'est enregistré. Vitest : trouvé (deux champs, un seul), remboursement proposé
    (`value` `"-1250.00"`, `direction` `refund` → champ « 1250.00 », sens *À recevoir*, corps envoyé `"-1250.00"`),
    ambigu, rien trouvé, aucun PDF.
12. **AC-12 — Refus du paiement.** `400 VAT_RF_REFERENCE_INVALID` : message du serveur **sous le champ RF**
    (`data-testid="vat-return-payment-rf-error"`, `aria-invalid`, focus rendu au champ), formulaire ouvert ;
    `400 VALIDATION_ERROR` sur `amountDue` : message sous le champ montant ; `409 VAT_RETURN_PAID` : formulaire fermé,
    message, relecture ; `409 VAT_RETURN_NOT_FILED` : message, relecture, `onStale()` ; conflit de version, issue
    inconnue, `404` : comme l'AC-7. Vitest : chacun.
13. **AC-13 — Payé : lecture seule.** Payé (`paymentEntryId` non nul), aucun formulaire ni *Modifier* ; une phrase
    « Pour changer la référence ou le montant, annulez d'abord le rapprochement du paiement. » (Q-0-2). Vitest.

### Accès, textes, documentation, preuves

14. **AC-14 — RBAC à l'écran.** Les boutons d'écriture (*Comptabiliser…*, *Annuler la comptabilisation…*, *Saisir…*,
    *Modifier…*, *Proposer…*) ne paraissent que pour `canWriteVatReturns(role)` (seule condition, `vat-returns-access.ts:11`)
    et jamais en `readOnly`. Le Lecteur voit tout le reste. Le serveur reste juge (`403` affiché par son message).
    Vitest : pour chacun des trois rôles (`Admin`, `Comptable`, `Consultation` — `Role`, `lib/shared/types/user.ts:3`), présence et
    absence de chaque bouton.
15. **AC-15 — i18n quatre locales.** Clés `vat-returns-settlement-*` et `vat-returns-payment-*` dans les quatre
    catalogues (`fr-CH`, `de-CH`, `it-CH`, `en-CH` de `crates/kesh-i18n/locales/`), aucune phrase en dur hors du repli
    `i18nMsg` ; `sitesTotal` de `i18n-keys.test.ts` **recompté depuis la source** par le test (jamais incrémenté de
    confiance) ; aucune clé composée (C-5-11) ; `npm run lint-i18n-ownership` vert. Terminologie : « écriture de
    décompte », « compte de décompte », « référence RF », « intérêt moratoire » (fr) — reprendre, en allemand et en
    italien, les termes déjà employés par les catalogues pour le décompte de TVA (grep avant d'écrire).
16. **AC-16 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** Dans `rapports-comptables.tex`, on **complète** la sous-section (`\subsubsection`, comme celle de tva4b-1 AC-23)
    « Comptabiliser le décompte » de tva4b-1 (`\label{sec:decompte-tva-comptabiliser}`, après `sec:concordance-tva`,
    dont elle retire la mention « par l'API ») de ce que l'écran offre, et l'on ajoute une sous-section sœur
    **« Payer le décompte »** (`\label{sec:decompte-tva-payer}`) ; aucune seconde section « Comptabiliser ». Contenu : l'écriture proposée (lignes, compte de décompte, date de
    fin de période modifiable et son avertissement, compte d'arrondi), le cas du rectificatif et de la concordance (seul
    l'écart), annuler la comptabilisation (contre-passation ; refus si le paiement est rapproché), la référence RF et le
    montant (sens, proposition depuis le PDF, avertissements du serveur), le statut (ouvert, payé, en retard, rien à payer), l'échéance (60 jours, art. 86 al. 1 LTVA ; fin
    février en périodicité annuelle ; aucune pour la concordance) et l'intérêt moratoire signalé non calculé
    (art. 87), TDFN et taux forfaitaire (pas encore), le rôle Lecteur ; les formulaires y sont décrits tels que C-5-15 les place (dialogue de comptabilisation à deux champs, confirmation d'annulation sans champ, formulaire de paiement en place dans le panneau) et tout taux d'exemple s'écrit « 8,1 % » (décision du mainteneur du 2026-12-10). Le paiement **proposé au rapprochement** n'est
    qu'annoncé, en une phrase et un renvoi (`\ref{sec:matching-tva}`, posé par tva4b-6 ; s'il n'est pas encore
    fusionné, le renvoi s'écrit à son intégration) : tva4b-6 l'écrit. Renvois depuis `sec:depot-tva`, `sec:decompte-tva-corriger`
    et `sec:concordance-tva`. Figures : les captures de l'AC-18 retenues (deux au plus), au dossier des figures du
    chapitre ; PDF régénéré à la release seulement.
17. **AC-17 — `docs/api-external.md`.** Non modifié par cette story ; T0 vérifie que les sections de tva4b-1 et
    tva4b-3 décrivent les champs que l'écran lit (D-1, D-2) ; un écart s'écrit au rapport, non ici.
18. **AC-18 — Captures d'écran (thème clair).** Prises par la spec E2E dans `KESH_E2E_CAPTURES_DIR` (patron
    `capturePath`), jointes au Dev Agent Record et au prompt de la revue : (1) non comptabilisé ; (2) dialogue
    d'aperçu ; (3) date hors période ; (4) compte d'arrondi manquant (Vitest + capture d'un rendu de composant si la
    E2E ne s'y prête pas) ; (5) delta d'un rectificatif ; (6) comptabilisé, avec lien ; (7) confirmation
    d'annulation ; (8) refus `VAT_SETTLEMENT_PAID` ; (9) TDFN : non servi ; (10) paiement vide ; (11) formulaire
    avec proposition du PDF ; (12) écart signalé ; (13) RF refusée ; (14) ouvert, en retard, payé, rien à payer ; (15) vue du Lecteur ;
    (16) concordance déposée avec ses deux panneaux.
19. **AC-19 — E2E** (`vat-return-settlement.spec.ts`, C-5-12). Mise en place par l'API : société, réglage TVA de
    l'année, comptes de rôle (`compteDeRole` : TVA due, impôt préalable, `VatSettlement`), écritures codées d'une
    période terminée, dépôt (`fileVatReturnViaApi`). Parcours à l'écran : (a) *Comptabiliser…* → aperçu (une ligne par
    compte de TVA et le compte de décompte) → *Confirmer* → lien *Voir l'écriture de décompte* qui ouvre
    `/journal-entries/{id}`, l'écriture portant les lignes de l'aperçu ; (b) *Annuler la comptabilisation…* →
    confirmer → le lien disparaît, *Comptabiliser…* revient, l'écriture inverse existe au journal ; (c) saisir une RF
    invalide (`RF19539007547034`) → message sous le champ, rien d'enregistré ; (d) saisir `RF18 5390 0754 7034` et le
    montant → affichés après relecture (référence normalisée), statut « Ouvert » ou « En retard » selon l'échéance
    servie (référence vide acceptée avec son avertissement) ; (e) Lecteur (`createUser(page, 'Consultation')`, `api-fixtures.ts:37`) : aucun bouton
    d'écriture, lien et paiement lisibles. *Proposer depuis le PDF* : en E2E seulement si tva4b-3 livre un PDF de
    fixture (D-2 (d)) ; sinon Vitest seul, écrit au Dev Agent Record. Captures de l'AC-18 prises au passage.

## Tâches

- [x] **T0 — Étape 0 : recontrôle des dépendances** (D-1 à D-6) au code de la branche : routes, corps, champs et codes
  de tva4b-1 et tva4b-3 tels que livrés ; panneau des pièces de 84-6b ; choix C-5-10 tranché ; écarts écrits au Change
  Log, ligne lue citée. Un nom qui diffère suit le code livré (la fiche s'annote).
- [x] **T1 — Tests d'abord** (rouges sans le code) : `vat-returns.api.test.ts` (nouvelles fonctions),
  `vat-returns-labels.test.ts` (libellés de statut, groupement RF), `VatReturnSettlementPanel.test.ts`,
  `VatReturnPaymentPanel.test.ts`, tests de montage dans `VatFilingPanel.test.ts`, `VatAnnualReconciliation.test.ts`,
  `VatFilingSection.test.ts`. (AC-1 à AC-14)
- [x] **T2 — Types et client** : `vat-returns.types.ts` (`VatSettlement` (`state`, `version`, `proposal`, `settled`), `VatSettlementProposal`,
  `VatSettlementLine` (`kind`), `VatSettlementRequest` (avec `fingerprint`), `VatPaymentProposal` (forme d'AC-17 de tva4b-3),
  `VatPaymentRequest`, `VatPaymentStatus` ; `VatReturnDetail` +
  `settlementEntryId`, `paymentEntryId`, `paymentDueDate`, `paymentStatus`, `interestFrom`) ; `vat-returns.api.ts` :
  `getVatSettlement(id, aperçu?)`, `settleVatReturn`, `cancelVatSettlement`, `getVatPaymentProposal`, `setVatReturnPayment`
  (gestes en `{ retry: false }`) ; fixture `vat-returns.test-helper.ts` enrichie. (AC-1, AC-4, AC-5, AC-8, AC-9, AC-11)
- [x] **T3 — Libellés** : `vat-returns-labels.ts` : `vatReturnPaymentStatusLabel(status, refund)`, `formatRfReference(rf)`
  (groupes de quatre, pure), `vatReturnServedNoticeLabel(n)` (C-5-14) ; `VatReturnNotices.svelte` : prop `alert?`
  (C-5-14). (AC-3, AC-8, AC-10)
- [x] **T4 — `VatReturnSettlementPanel.svelte`** et son dialogue (`VatReturnSettleDialog.svelte`,
  `VatReturnSettlementCancelDialog.svelte`). (AC-1 à AC-7)
- [x] **T5 — `VatReturnPaymentPanel.svelte`.** (AC-8 à AC-13)
- [x] **T6 — Montage** : `VatFilingPanel.svelte` (après `<!-- 84-6b : pièces -->`), `VatAnnualReconciliation.svelte`
  (après `<!-- 84-6b : pièces (concordance) -->` de la branche déposée), `VatFilingSection.svelte` (vue d'une version
  passée, `readOnly`) — une ligne d'import et une balise par panneau et par hôte. (AC-1, AC-8, C-5-2)
- [x] **T7 — i18n** quatre locales, `sitesTotal` recompté. (AC-15)
- [x] **T8 — Manuel FR** (`.tex`), renvois, figures. (AC-16)
- [x] **T9 — E2E** `vat-return-settlement.spec.ts`, aide `settleVatReturnViaApi` dans `vat-form-fixtures.ts`,
  captures. (AC-18, AC-19)
- [x] **T10 — Gates** : frontend complet (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ; E2E partiel
  (les specs `vat-*`) par story, complet en fin d'epic ; aucun backend touché hors catalogues (le gate backend tourne
  pour les catalogues : la garde i18n Rust les lit).

## Dev Notes

### Ce que cette story ne fait pas

- Aucune route, aucun calcul de lignes, d'échéance ou de statut : tout vient de tva4b-1 et tva4b-3.
- Le paiement proposé au rapprochement, la fiche d'écriture (« écriture de décompte de la période … », pièces comme
  justificatifs) et l'écart de concordance « écriture de décompte d'une autre période » : **tva4b-6**.
- Les acomptes (`vat_instalments`) et le « reste à payer » du décompte annuel : Epic 87 (87-5b).
- TDFN et taux forfaitaire : Epic 86 lève le refus ; l'écran n'a rien à changer (C-5-3).

### Séquence

1. Montage : panneau de comptabilisation → `GET …/settlement` ; panneau de paiement → `GET /vat-returns/{id}`.
2. *Comptabiliser…* : relire la proposition à l'ouverture du dialogue (elle porte la `version`, un seul appel : la
   proposition peut avoir changé, rectificatif déposé, écriture annulée ailleurs) ; chaque changement de date ou de
   compte d'arrondi la relit (aperçu) ; puis `POST` avec la `version` et le `fingerprint` de la dernière réponse (après `PROPOSAL_CHANGED`, le `fingerprint` de la proposition rendue et la `version` de la lecture précédente, AC-7).
3. Après tout geste réussi : relire le panneau qui l'a fait, appeler `onStale()` (l'hôte relit la liste et le détail ;
   l'autre panneau se relit par son `returnId`, re-rendu par le `{#key}` de l'hôte ou par un jeton `refreshKey` passé
   par l'hôte — choisir le second si le `{#key}` ne couvre pas la concordance, et le dire au Change Log).

### Pièges

- **`version` du décompte** : comptabiliser et payer l'incrémentent (écriture de `settlement_entry_id`,
  `rf_reference`, `amount_due`) — si tva4b-1/tva4b-3 l'incrémentent ; T0 le vérifie. Ne jamais renvoyer une
  `version` lue avant le geste précédent (patron 84-4b `versionRefusee`, `VatFilingPanel.svelte:207-208`).
- **Le montant signé** : `amountDue` part en chaîne décimale (celle d'`amountEntryPayload`, précédée de `-` pour un
  remboursement) ; aucun montant n'est comparé ni calculé côté client (C-5-7) — jamais `Number`.
- **Le dialogue et le `{#key}` de `VatFilingSection.svelte:318`** (`{#key `${year}/${period}`}`) : un changement de période détruit le panneau ; une
  réponse en vol doit être ignorée (jeton), un dialogue ouvert se ferme sans geste.
- **Deux panneaux, un seul détail relu** : éviter deux lectures concurrentes du même décompte dans une boucle
  (`onStale` → hôte → `{#key}` → re-montage → lecture) ; aucun `$effect` qui relit sur sa propre écriture.
- **Lecteur** : `GET …/settlement` doit lui être ouvert (D-1 (a)) ; s'il ne l'est pas au code livré, le panneau
  affichera un `403` : à remonter à tva4b-1 au T0, non à contourner.
- **Concordance** : le détail de la concordance déposée n'était pas lu (`VatAnnualReconciliation.svelte:115-131`) : le
  panneau de paiement le lit lui-même (C-5-1) ; ne pas ajouter de lecture à l'hôte.

### Fichiers

- Neufs : `frontend/src/lib/features/vat-returns/{VatReturnSettlementPanel.svelte, VatReturnSettleDialog.svelte,
  VatReturnSettlementCancelDialog.svelte, VatReturnPaymentPanel.svelte}` et leurs `.test.ts` ;
  `frontend/tests/e2e/vat-return-settlement.spec.ts`.
- Modifiés : `vat-returns.types.ts`, `vat-returns.api.ts` (+ test), `vat-returns-labels.ts` (+ test),
  `VatReturnNotices.svelte` (prop `alert`, C-5-14 ; + test),
  `vat-returns.test-helper.ts`, `VatFilingPanel.svelte`, `VatAnnualReconciliation.svelte`, `VatFilingSection.svelte`
  (+ tests de montage) ; `frontend/tests/e2e/helpers/vat-form-fixtures.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts`
  (`sitesTotal`) ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (+ figures).

### Tests prescrits (tests d'abord : chacun rougit sans le code)

- **Vitest — api** : URL, méthode, corps et `{ retry: false }` de chaque fonction ; `DELETE` avec corps.
- **Vitest — libellés** : `formatRfReference("RF18539007547034")` → `"RF18 5390 0754 7034"`, longueur impaire, vide ;
  `vatReturnPaymentStatusLabel` : quatre statuts, deux sens (`paid`), inconnu brut + `console.warn` ;
  `vatReturnServedNoticeLabel` : `message` non vide rendu tel quel, vide ou absent → `vatReturnNoticeLabel` (phrase
  générique + `console.warn`).
- **Vitest — panneaux** : un test par AC (1 à 14), `fetch` simulé, horloge non requise (aucun calcul ni aucune
  comparaison de date côté client : C-5-4, C-5-9).

### Mutations prescrites (règles critiques ; chaque mutation doit faire rougir au moins un test)

1. Envoyer `amountDue` non signé pour un remboursement → AC-9 rouge.
2. Afficher *Comptabiliser…* au Lecteur, ou en `readOnly` → AC-2/AC-14 rouges.
3. Envoyer `roundingAccountId` sans écart d'arrondi, ou l'omettre avec écart → AC-4 rouge.
4. Rejouer `POST …/settlement` après une issue inconnue → AC-7 rouge.
5. Enregistrer la proposition du PDF sans clic sur *Enregistrer* → AC-11 rouge.
6. Calculer l'échéance côté client (`periodEnd + 60`) au lieu de lire `paymentDueDate` → AC-10 rouge (fixture dont
   l'échéance servie diffère de fin + 60, ex. périodicité annuelle).
7. Offrir *Modifier…* sur un décompte payé → AC-13 rouge.
8. Envoyer une `version` relue avant le geste précédent → AC-4/AC-7 rouges.
9. Envoyer le `fingerprint` de la première proposition après un changement de date ou de compte d'arrondi, ou l'omettre
   → AC-4 rouge ; renvoyer celui de l'aperçu remplacé après `PROPOSAL_CHANGED` → AC-7 rouge.
10. Bloquer *Enregistrer* sur une référence vide, ou afficher un écart calculé à la frappe → AC-9 rouge.
11. Traiter `409 VAT_RETURN_NOT_FILED` à la lecture comme une erreur → AC-1 rouge.
12. Recopier le `value` signé d'un remboursement proposé dans le champ montant (ou en déduire le sens par le signe
    plutôt que par `direction`) → AC-11 rouge (le corps envoyé deviendrait `"1250.00"`).
13. Rendre un avertissement, un blocage ou une notice neuve par `vatReturnNoticeLabel` sans la phrase de C-5-14 → AC-3,
    AC-4, AC-9 et AC-11 rouges.
14. Afficher la phrase de la concordance (Q-5-1) pour un `paymentDueDate` nul hors concordance ou pour une concordance
    `nothing_due`, ou la phrase de
    l'intérêt moratoire pour un rectificatif sans montant confirmé → AC-8/AC-10 rouges.
15. Poser les blocages sans la prop `alert` (`role="status"` au lieu de `role="alert"`) → AC-3 rouge.

### Inventaire des sites non résolus

L'AC-14 ferme une classe (« aucun geste d'écriture hors `canWriteVatReturns` et hors `readOnly` ») : l'inventaire
clos des boutons qui écrivent dans les deux panneaux est **cinq** — *Comptabiliser…* (et son *Confirmer*), *Annuler
la comptabilisation…* (et son *Confirmer*), *Saisir la référence et le montant* / *Modifier…*, *Proposer depuis le
PDF du portail*, *Enregistrer* ; le test de l'AC-14 les énumère par `data-testid` et rougit si un bouton neuf
(`<button>` dans ces fichiers) n'est pas dans la liste (assertion sur le nombre de boutons rendus par rôle). Aucun
autre chemin d'écriture n'est ouvert par cette story ; les gels restent au serveur (`edit_permission`, Epic 88), que
l'écran ne recopie pas.

### Multi-société, audit

- Aucun identifiant de société à l'écran : les routes lisent la société de la session (tva4b-1, tva4b-3 ; `404
  VAT_RETURN_NOT_FOUND` pour une autre société, C-0-10 de l'Epic 84). Rien à tester côté écran au-delà du `404`
  (AC-7).
- Audit : écrit par le serveur (`vat_return.settled`, `vat_return.settlement_cancelled`, `vat_return.payment_set`) ;
  l'écran n'écrit rien. L'E2E vérifie la présence des entrées au journal d'audit par l'API (`GET /api/v1/audit-log`,
  filtre d'action), une assertion par geste.

### Règle de splitting — aucune dérogation nécessaire

Modules touchés : `frontend/src/lib/features/vat-returns/` (un dossier), les catalogues `kesh-i18n`, le manuel FR,
les E2E — quatre, sous la borne de cinq ; aucune règle métier neuve côté client.

## Dépendances (à recontrôler à l'étape 0)

- **D-1 — tva4b-1 (écriture de décompte, serveur ; forme fixée par sa validation P1, AC-11 à AC-13, C-1-13)** :
  (a) `GET /api/v1/vat-returns/{id}/settlement[?date=&roundingAccountId=]` (l'aperçu d'un choix), **ouverte à tout
  rôle** (`EXIGENCE_LIRE_DEPOT`), rendant `{ vatReturnId, version, state: "proposed" | "settled", proposal, settled }` ;
  `proposal` (non nul pour `proposed`) : `date`, `defaultDate`, `dateMoved`, `periodFrom`, `periodTill`, `label`,
  `basis` (`initial` | `correction` | `annual`), `previousEntries[]` (`entryId`, `entryNumber`, `entryDate`,
  `returnId`, `revision`), `lines[]` (`accountId`, `accountNumber`, `accountName`, `kind` ∈ `vat`, `settlement`,
  `rounding`, `previous`, `debit`, `credit`), `totals`, `settlementAmount` (signé, dû positif), `rounding` (`amount`,
  `accountId`, `proposedAccountId`) ou `null`, `nothingToPost`, `fingerprint`, `warnings[]` et `blockers[]`
  (`code`, `params`, `message`) ; `settled` (non nul pour `settled`, quel que soit le statut du décompte) : `entry`
  (`id`, `number`, `date`), `cancellable`, `cancelBlockedBy` (`null`, `VAT_SETTLEMENT_PAID`,
  `VAT_SETTLEMENT_LATER_VERSION_SETTLED`). Refus de lecture : `409 VAT_RETURN_NOT_FILED { status }` (brouillon,
  rouvert ou remplacé non comptabilisé), `409 VAT_SETTLEMENT_METHOD_NOT_SERVED { method }`, `404`. Aucun état
  `method_not_served`, aucun libellé par ligne.
  (b) `POST …/settlement` `{ version, date?, roundingAccountId?, fingerprint? }` (Comptable, Administrateur) → `200
  { vatReturn, entry, warnings }` ; refus : ceux de l'AC-7.
  (c) `DELETE …/settlement` `{ version }`, **sans motif** (C-1-11) → `200 { vatReturn, reversalEntry }`.
  (d) Codes : `VAT_RETURN_NOT_FILED`, `VAT_RETURN_ALREADY_SETTLED`, `VAT_RETURN_NOT_SETTLED`, `VAT_SETTLEMENT_PAID`,
  `VAT_SETTLEMENT_LATER_VERSION_SETTLED`, `VAT_SETTLEMENT_METHOD_NOT_SERVED`, `VAT_SETTLEMENT_ACCOUNT_MISSING`,
  `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING`, `…_INVALID`, `VAT_SETTLEMENT_DATE_UNAVAILABLE`,
  `VAT_SETTLEMENT_NOTHING_TO_POST`, `VAT_SETTLEMENT_PROPOSAL_CHANGED { proposal }`, `OPTIMISTIC_LOCK_CONFLICT`, refus
  des gels, tous traduits côté serveur (le `message` du corps).
  (e) `GET /vat-returns/{id}` continue de sérialiser `settlementEntryId` (`depots_tva.rs:753`) et y ajoute
  `paymentEntryId` (colonne de la migration `20261215000001`).
  (f) La `version` du décompte s'incrémente à la comptabilisation et à l'annulation (tva4b-1 AC-15).
- **D-2 — tva4b-3 (référence RF et montant, serveur ; forme fixée par sa validation P1, AC-5 à AC-23)** :
  (a) `PUT …/payment` `{ version, rfReference?, amountDue }` (montant signé en chaîne ; RF normalisée par le serveur,
  vide = `null`), réponse `200` : le détail et `notices[]` (`code`, `params`, `message` : `VAT_AMOUNT_DUE_DIFFERS`,
  `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`, `VAT_RF_REFERENCE_MISSING`) ; des valeurs identiques ne changent pas la
  `version` ; refus `400 VAT_RF_REFERENCE_INVALID { reason }`, `400 VALIDATION_ERROR` (montant), `409 VAT_RETURN_PAID`,
  `409 VAT_RETURN_NOT_FILED`, conflit de version, `404`. Statuts admis : `filed`, `reopened`, `superseded`.
  (b) `GET …/payment/proposal` (Comptable, Administrateur) : `{ vatReturnId, version, current, comparison,
  rfReference: { status, value, formatted, source, documentId, candidates }, amountDue: { status, value, direction,
  … }, documents, notices }` ; `status` ∈ `proposed`, `ambiguous`, `not_found` ; l'absence de PDF du portail est une
  notice `VAT_PAYMENT_NO_PORTAL_PDF` (réponse `200`), non un refus ; `409 VAT_RETURN_NOT_FILED` sur un brouillon.
  (c) **Échéance et statut au serveur (C-5-4, C-0-13 du registre)** : `GET /vat-returns/{id}` et toute réponse de
  détail servent `paymentDueDate` (`null` pour `annual` et pour un montant nul, Q-5-1 ; remboursement : dépôt + 60
  jours), `paymentStatus` (`open` | `paid` | `overdue` | `nothing_due`) et `interestFrom` (lendemain de l'échéance, `null` hors
  `overdue`), `null` tous trois sur un brouillon, calculés en `kesh-core` depuis `echeance_de_remise` et l'horloge de
  Zurich (tva4b-3 AC-21 à AC-23). L'écran ne calcule aucune échéance (mutation 6).
  (d) Facultatif : un PDF de fixture lisible par `GET …/payment/proposal` pour l'E2E (AC-19).
- **D-3 — tva4b-4 (rapprochement, serveur)** : `payment_entry_id` posé à l'acceptation, retiré à l'annulation du
  rapprochement ; `paymentStatus = paid` en découle (D-2 (c)). L'écran ne lit rien d'autre de tva4b-4.
- **D-4 — tva4b-6 (écran du rapprochement)** : attend de cette story le panneau de paiement (lien vers l'écriture de
  paiement), la sous-section `sec:decompte-tva-payer` du manuel (cible de son renvoi depuis `sec:matching-tva` de
  `reconciliation-bancaire.tex`, tva4b-6 AC-16 ; la phrase d'annonce du rapprochement de l'AC-16 renvoie à
  `sec:matching-tva`) et
  l'aide E2E `settleVatReturnViaApi`. tva4b-6 ne modifie pas les deux panneaux ; si elle doit le faire, elle le dit.
- **D-5 — Epic 84** : 84-3b, 84-4b, 84-5 livrées (composants cités) ; **84-6b** (`ready-for-dev`) : son panneau des
  pièces au repère `<!-- 84-6b : pièces -->` et sa sous-section `sec:pieces-depot-tva` ; si 84-6b n'est pas encore
  fusionnée au développement de cette story, les panneaux se montent juste après le repère ; le manuel, lui, ne
  dépend pas de 84-6b : ses deux sous-sections suivent `sec:concordance-tva` (AC-16, tva4b-1 AC-23). `VatReturnDetail` de 84-3b (`vat-returns.types.ts:85-121`) s'étend, non se récrit.
- **D-6 — Epics 83, 86, 87, 88** : 83 (concordance) — rien d'attendu ici (tva4b-2/tva4b-6) ; **86** lève
  `VAT_SETTLEMENT_METHOD_NOT_SERVED` sans changement d'écran (C-5-3) ; **87** branche les acomptes et le « reste à
  payer » (87-5b) ailleurs que dans ces panneaux, et lit l'échéance au même calcul serveur (C-5-4) ; **88** : les gels
  restent au serveur (`edit_permission`), aucun recopié à l'écran.

## Notes de version (à assembler à la release)

- **Ajouté** — Sur l'écran d'un décompte de TVA déposé : *Comptabiliser* propose l'écriture de décompte (aperçu des
  lignes, date de fin de période modifiable, compte d'arrondi), seul l'écart pour un rectificatif ou une concordance ;
  lien vers l'écriture passée ; *Annuler la comptabilisation* (contre-passation).
- **Ajouté** — Panneau *Paiement* : référence RF et montant à payer (ou à recevoir) depuis la partie paiement du PDF
  du portail, proposés par la lecture du PDF, écart au montant calculé signalé ; statut ouvert, payé, en retard ou rien à payer ;
  échéance à 60 jours (art. 86 al. 1 LTVA) ; intérêt moratoire signalé, jamais calculé.
- TDFN et taux forfaitaire : l'écriture de décompte n'est pas encore proposée (message à l'écran).

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), `bmad-dev-story` en mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-84b/e84b5/` : `rouge-t1.log` (tests rouges), `vert-1.log`,
`cible2.log`, `mutations-1-2.log`, `e2e-1/`, `final.log` (nextest), `final/` (gate frontend).

### Completion Notes List

**Étape 0 (T0) — lignes lues au code de la branche (tête `515bd7132`), et ce qu'on en fait :**

- Routes : `crates/kesh-api/src/lib.rs:796-809` (`POST`/`DELETE …/settlement`, `PUT …/payment`,
  `GET …/payment/proposal`, Comptable et Administrateur) et `:1579-1580` (`GET …/settlement` aux
  `authenticated_routes`, tout rôle : le Lecteur la lit, D-1 (a) tenu, aucun `403` à remonter).
- Formes : `VueComptabilisation` `crates/kesh-api/src/services/decompte_ecriture.rs:822-829`, `Proposition`
  `:274-292` (**`date` et `defaultDate` nullables** : typés `string | null`, *Confirmer* inactif sur date vide),
  `Comptabilise` `:813-817`, `LigneVue` `:245-252`, `ArrondiVue` `:265-268`, `Constat` `:212-216` (`message` toujours
  servi) ; `details` de `PROPOSAL_CHANGED` = `{ proposal }` (`:177`) ; corps `SettleVatReturnBody`
  `routes/vat_returns.rs:1050-1059`, `CancelSettlementBody` `:1069-1071` (sans motif, C-5-10 confirmé),
  `SetPaymentBody` `:1440-1445` ; `PropositionDuPaiement` `services/paiement_tva.rs:346-354`, `MontantRendu`
  `:306-313` (`direction` toujours servie), `ReferenceRendue` `:294-300`. Types de `vat-returns.types.ts` alignés.
- Détail : `DetailDuDepot` `services/depots_tva.rs:733-787` sert `settlement_entry_id` (`:759`), `payment_entry_id`
  (`:762`), `payment_due_date` (`:765`), `payment_status` (`:769`), `interest_from` (`:772`) : ajoutés, facultatifs
  pour les fixtures anciennes.
- `400 VALIDATION_ERROR` des routes `…/settlement` : `crate::routes::vat::requete(query)?` (`vat_returns.rs:1084`)
  avant toute lecture → traité (AC-7 : sous la date à la relecture d'un aperçu ; état d'erreur à la première lecture).
- `PROPOSAL_CHANGED` au POST quand une date devient proposable : l'écran envoie toujours la date (rien à faire).
- `VAT_PAYMENT_NO_PORTAL_PDF` : message servi par tva4b-3 (`fr-CH/messages.ftl:6023`), affiché par
  `vatReturnServedNoticeLabel` ; `nothing_due` intégré (AC-8, AC-10).
- `RouteNonDepose` (`errors.rs:2325-2350`) : trois messages de `VAT_RETURN_NOT_FILED`, affichés par `errorMessageOf`.
  Refus du compte d'arrondi renvoyé à l'administrateur (`515bd7132`) : message serveur affiché tel quel ; le manuel
  le disait déjà.
- `PUT …/payment` et comptabilisation partagent la `version` : l'écran relit (signal C-5-17) et dit le conflit
  (`vat-returns-conflict-reloaded`) ; manuel : paragraphe « Deux gestes sur le même décompte ».
- `unsignedAmountString` absente de `vat-returns-labels.ts` : **créée ici** (tva4b-6 la réemploiera) ;
  `vatReturnPayablePhrase` l'emploie (DRY).
- Lignes de la fiche périmées : repère des pièces `VatFilingPanel.svelte:648-649` (fiche `:646`),
  `VatAnnualReconciliation.svelte:603-605` (fiche `:601`), vue d'une version `VatFilingSection.svelte:311-313`
  (fiche `:309`) ; `sitesTotal` valait **5230** (fiche : 5173) ; `api-client.ts` : `put` et `delete` sans options
  (`:686`, `:704`), jamais rejoués (`:414-431`) → seul le `POST` porte `{ retry: false }` (C-5-16).
- `\ref{sec:matching-tva}` n'existe pas encore (tva4b-6) : la phrase d'annonce du rapprochement est écrite sans
  renvoi ; **le renvoi s'ajoute à l'intégration de tva4b-6** (AC-16).
- AC-17 : `docs/api-external.md` (§ Comptabiliser `:3064-3174`, § Référence de paiement `:3176-3256`) décrit tous les
  champs lus par l'écran ; non modifié. Écart voulu déjà écrit (AC-11) : l'écran n'envoie pas la `version` de la
  proposition du PDF.
- Registre : aucune contradiction avec C-0-1 à C-0-19 ; C-0-18 (deux champs au dialogue, trois en place au paiement)
  et C-0-17 (aucun taux écrit dans les textes) tenus.

**Réalisé :** client `vat-return-settlement.api.ts` ; types ; libellés (`vatReturnPaymentStatusLabel`,
`formatRfReference`, `vatReturnServedNoticeLabel`, `vatSettlementCancelBlockedLabel`, `unsignedAmountString`) ;
prop `alert` de `VatReturnNotices` ; `VatReturnSettlementPanel` + `VatReturnSettleDialog` +
`VatReturnSettlementCancelDialog` ; `VatReturnPaymentPanel` ; ton `vatPaymentStatusTone` ; signal
`vat-return-refresh.svelte.ts` ; montage aux trois places (C-5-2) ; 69 clés × 4 locales ; manuel FR ; spec E2E,
aide `settleVatReturnViaApi`.

**Tests d'abord :** commit `2b8e98221`, constatés rouges (`rouge-t1.log` : 8 fichiers, 11 tests rouges, modules absents),
puis verts au code (`vert-1.log` : 23 fichiers, 394 tests du dossier `vat-returns`).

**Gates réellement exécutés** (code au commit `06f7e4821`, dernier commit de code ; nextest et frontend sur `b171f6924`,
qui n'ajoute que le manuel et la fiche) :
- nextest complète, place 2 (dev4), base remise à zéro : **8966 exécutés, 8966 passés, 29 ignorés** (`final.log`).
- gate frontend (`front.sh 5 final`) : `check` 0 erreur, 31 avertissements (autant qu'au gate de tva4b-3, aucun dans
  `vat-returns/`) ; `lint-i18n-ownership` vert ; Vitest **9019 tests, 512 fichiers, tous verts** ; `build` vert.
- E2E partiel, place 2, port 3875, au commit `06f7e4821` : `vat-return-settlement.spec.ts` (neuf),
  `vat-returns.spec.ts`, `vat-return-documents.spec.ts` — **8 passés, 0 échec** (`e2e-1/e2e.log`).
- `cargo fmt` et `clippy` : non lancés, aucun fichier Rust modifié (seuls les `.ftl`, couverts par la nextest).

**Gardes recomptées depuis la source :** `sitesTotal` 5230 → **5315** (relevé par la garde) ; garde des libellés en dur
242 → **245** candidates (`conforme` 218) ; inventaire `AccountAutocomplete` 10 → **11** balises (8 avec `loadError`,
9 fichiers) ; garde des pastilles : le statut de paiement passe par `StatusBadge` (C-5-19).

**Mutations jouées** (`mutations-1-2.log`) : (1) `amountDue` non signé pour un remboursement → 2 tests rouges (AC-9,
AC-11) ; (2) `writable = canWrite || !readOnly` (*Comptabiliser…* offert au Lecteur et en lecture seule) → 3 tests
rouges (AC-2, AC-5, AC-14). Ce qu'elles prouvent : le signe du montant et la garde des boutons d'écriture sont tenus
par des tests. **Non jouées** : les mutations 3 à 15 — l'outil a refusé l'injection d'un défaut par l'édition au-delà
des deux premières ; chacune a un test nommé dans les fichiers de test (corps exact avec et sans compte d'arrondi,
`fingerprint` de la dernière réponse et après `PROPOSAL_CHANGED`, aucun rejeu après issue inconnue, proposition non
enregistrée sans *Enregistrer*, échéance servie en périodicité annuelle, *Modifier* absent si payé, référence vide non
bloquante, `NOT_FILED` en avis, valeur absolue et sens par `direction`, phrase servie, `role="alert"`).

**Captures (thème clair)** sous `kesh-gate-logs/epic-tva/epic-84b/tva4b-5/captures/` : `01-non-comptabilise`,
`02-apercu`, `03-date-hors-periode`, `05-delta-rectificatif`, `06-comptabilise`, `07-confirmation-annulation`,
`10-paiement-vide`, `12-ecart-signale`, `13-rf-refusee`, `14-statut-paiement` (en retard), `15-lecteur` ;
`j-concordance-deposee` (prise par `vat-return-documents.spec.ts`, montre la concordance déposée avec ses deux
panneaux : capture 16). **Non prises** : (4) compte d'arrondi manquant, (8) refus `VAT_SETTLEMENT_PAID`, (9) TDFN,
(11) proposition du PDF — états non atteignables en E2E sans rapprochement (tva4b-4), sans année TDFN déposable ni
pièce de fixture lisible (D-2 (d) non livrée) ; couverts par Vitest. (14) : seul « en retard » est capturé (ouvert,
payé, rien à payer : Vitest).

**Écarts à la fiche :** C-5-16 (module d'API à part), C-5-17 (signal partagé), C-5-18 (phrase du delta d'une
concordance), C-5-19 (pastille commune), C-5-20 (montant non prérempli) ; renvoi `sec:matching-tva` différé ;
*Proposer depuis le PDF* en Vitest seul. Une insertion dans `vat-returns-labels.test.ts` a été faite par un script
d'ajout en fin de fichier plutôt que par l'outil d'édition (contenu identique ; écart à la consigne, signalé).

**Revue de code P1 — remédiation (2026-12-13).** Écart déclaré à l'AC-16 : le paragraphe « Le paiement au
rapprochement » de `rapports-comptables.tex` se réduit à une phrase d'annonce (« Le paiement sera proposé au
rapprochement bancaire, jamais rapproché d'office. ») suivie de la phrase de l'AC-13 sur le décompte payé ; le critère
d'appariement et le renvoi `\ref{sec:matching-tva}` reviennent à tva4b-4 et tva4b-6, qui le posent à leur intégration.
Captures (4) compte d'arrondi manquant et (11) proposition du PDF **prises** en E2E, par une réponse du serveur modifiée
dans le test (`page.route`, le reste de la page réel, rien enregistré) ; 12 et 13 reprises, panneau centré (titre
visible) ; dossier `kesh-gate-logs/epic-tva/epic-84b/tva4b-5/captures-p1/`. (8) et (9) restent en Vitest seul.

**Mutations (règles critiques) — table complète.** Jouées dans un worktree détaché jetable (créé puis retiré, jamais
dans celui de la story), une à la fois, restaurée aussitôt par `git checkout -- <fichier>`, Vitest ciblé ; journaux
`kesh-gate-logs/epic-tva/epic-84b/e84b5/mutations-p1/` (1 et 2 : `mutations-1-2.log`, au développement). Aucune refusée.

| Mutation | Défaut injecté | Résultat |
|---|---|---|
| 1 | `amountDue` non signé (remboursement) | rouge, 2 tests (développement) |
| 2 | `writable = canWrite \|\| !readOnly` | rouge, 3 tests (développement) |
| 3a | `roundingAccountId` toujours envoyé (sans écart) | rouge, 3 tests (corps exact, date modifiée, `PROPOSAL_CHANGED`) |
| 3b | `roundingAccountId` omis avec écart | rouge, 1 test (compte d'arrondi changé puis envoyé) |
| 4 (POST) | rejeu du `POST` après issue inconnue | rouge, 2 tests (coupure, 5xx) |
| 4 (DELETE) | rejeu du `DELETE` après issue inconnue | rouge, 2 tests (coupure, 5xx) |
| 5 | proposition du PDF enregistrée sans clic | rouge, 2 tests (AC-11) |
| 6 | échéance calculée à l'écran (fin + 60) | rouge, 1 test (« 01.03.2026 » au lieu de « 28.02.2026 ») |
| 7 | *Modifier…* offert sur un décompte payé | rouge, 1 test (AC-13) |
| 8 | `version` de l'aperçu non reprise | rouge, 1 test (date modifiée) |
| 9a | empreinte de la première proposition gardée | rouge, 2 tests (date, compte d'arrondi) |
| 9b | empreinte remplacée renvoyée après `PROPOSAL_CHANGED` | rouge, 1 test |
| 10a | référence vide bloquante | rouge, 11 tests |
| 10b | écart calculé à la frappe | **vert au premier jeu** (aucun test) ; test ajouté (« aucun écart calculé à la frappe »), rejouée : rouge, 1 test |
| 11 | `NOT_FILED` à la lecture traité en erreur | rouge, 1 test (AC-1) |
| 12 | valeur signée recopiée, sens par le signe | rouge, 1 test |
| 13 | `vatReturnServedNoticeLabel` rend la phrase générique | rouge, 6 tests (AC-3, AC-4, AC-9, AC-11) |
| 14a | phrase de la concordance pour une échéance nulle hors concordance | rouge, 1 test (AC-8) |
| 14b | sens imposé à un rectificatif sans montant confirmé | rouge, 2 tests (AC-9, phrase neutre de l'AC-10) |
| 15 | blocages sans `alert` | rouge, 1 test (AC-3) |
| M-2 (ajout) | phrase de raison omise au refus du `DELETE` | rouge, 2 tests (`PAID`, `LATER_VERSION`) |
| S (ajout) | signal partagé non émis (C-5-17) | rouge, 1 test (`vat-return-refresh.test.ts`) |

Les huit tests visant les correctifs de la passe (L-1, L-2, L-3, L-4 au `POST`, au `DELETE` et au `PUT`, L-9 ×2)
ont été constatés rouges sur le code d'avant la remédiation (`p1-rouge-sans-correctif.log` : 8 rouges, 77 verts).

### File List

Neufs : `frontend/src/lib/features/vat-returns/VatReturnSettlementPanel.svelte`,
`VatReturnSettleDialog.svelte`, `VatReturnSettlementCancelDialog.svelte`, `VatReturnPaymentPanel.svelte`,
`vat-return-settlement.api.ts`, `vat-return-refresh.svelte.ts`, `VatReturnSettlementPanel.test.ts`,
`VatReturnPaymentPanel.test.ts`, `VatReturnNotices.test.ts`, `vat-return-settlement.api.test.ts`,
`vat-return-refresh.test.ts` (revue de code P1) (même dossier) ;
`frontend/tests/e2e/vat-return-settlement.spec.ts` ; `docs/manual/fr/screenshots/tva-decompte-comptabiliser-apercu.png`,
`docs/manual/fr/screenshots/tva-decompte-paiement.png`.

Modifiés : `frontend/src/lib/features/vat-returns/{vat-returns.types.ts, vat-returns-labels.ts,
vat-returns-labels.test.ts, vat-return-status-tone.ts, vat-return-status-tone.test.ts, VatReturnNotices.svelte,
vat-returns.test-helper.ts, VatFilingPanel.svelte, VatFilingPanel.test.ts, VatFilingPanel.correction.test.ts,
VatFilingSection.svelte, VatFilingSection.test.ts, VatFilingSection.correction.test.ts,
VatAnnualReconciliation.svelte, VatAnnualReconciliation.test.ts}` ;
`frontend/src/lib/features/accounts/account-autocomplete-retry-inventory.test.ts` ;
`frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts` ;
`frontend/tests/e2e/helpers/vat-form-fixtures.ts` ;
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` ; cette fiche.

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, mode non interactif) ; statut `drafted`.
- 2026-12-10 — Validation P1 (passe complète (P1), modèle B) : 0 CRITICAL, 3 HIGH, 8 MEDIUM, 1 LOW. Remédié : forme de
  `GET …/settlement` alignée sur tva4b-1 (`proposal`/`settled`, `kind`, `fingerprint`, `blockers`, `cancellable`, D-1)
  et AC-1 à AC-7 réécrits ; `fingerprint` renvoyé au `POST`, aperçu par `?date=&roundingAccountId=` (C-5-9),
  `VAT_SETTLEMENT_PROPOSAL_CHANGED` traité ; `409 VAT_RETURN_NOT_FILED` à la lecture d'une version rouverte rendu en
  avis ; formes de tva4b-3 (`notices`, proposition structurée, `ambiguous`) et référence RF facultative (C-5-5, AC-9) ;
  écart calculé au serveur seulement (C-5-7), sens non prérempli pour un rectificatif (C-5-6) ; annulation sans motif
  (C-5-10 tranchée par tva4b-1) ; paiement modifiable sur une version passée (C-5-13) ; section du manuel : complète
  `sec:decompte-tva-comptabiliser` de tva4b-1 et ajoute `sec:decompte-tva-payer` (plus de `sec:comptabiliser-tva`) ;
  `VatReturnNotices` réemployé. Statut laissé à `drafted` (MEDIUM+ remédiés : une passe de plus requise).
- 2026-12-10 — Validation P2 (passe ciblée (P2), modèle A, lentille : la remédiation de la P1) : 0 CRITICAL,
  0 HIGH, 6 MEDIUM, 5 LOW, dont cinq MEDIUM nés de la remédiation P1 ou de sa propagation incomplète. Remédié :
  `VatReturnNotices` réemployé rendait la phrase générique de `vatReturnNoticeLabel` pour tous les codes neufs et
  n'offrait pas `role="alert"` (C-5-14 neuf : phrase `vatReturnServedNoticeLabel` = `message` du serveur, prop `alert`,
  AC-3, T3, fichiers, mutation 13) ; résidus de M2/M3 retirés (Pièges : « `Big` pour la comparaison de l'écart » ;
  tests : « comparaison de bornes servies ») ; valeur absolue du montant proposé et sens par `direction` (AC-11,
  mutation 12) ; `paymentDueDate` nul hors concordance (montant nul) avec sa phrase propre (AC-8) ; phrase de retard
  neutre pour un rectificatif sans montant confirmé, échéance d'un rectificatif de remboursement au dépôt + 60 jours
  (Q-5-2, AC-10, mutation 14) ; D-5 (manuel placé après `sec:concordance-tva`, non après `sec:depot-tva`) et D-4
  (tva4b-6 renvoie depuis `sec:matching-tva`, ne complète pas nos sous-sections) ; LOW : version passée jamais
  comptabilisée rendue en avis (AC-1), gels et valeur inconnue de `cancelBlockedBy` (AC-5), lien *Plan comptable*
  sous le blocage `VAT_SETTLEMENT_ACCOUNT_MISSING` (AC-3), aperçu avec les deux choix (C-5-9), `version` de la
  proposition non reprise motivée (AC-11). Statut laissé à `drafted` (MEDIUM remédiés : une passe de plus requise).
- 2026-12-10 — Validation P3 (passe ciblée (P3), modèle C, lentille : la remédiation de la P2) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 4 LOW. Deux MEDIUM, tous deux de la remédiation ou de la fiche P1 rendus contradictoires par
  C-5-14 : (1) la propagation de C-5-14 était incomplète — les `warnings` du succès de l'AC-4 (d), les `notices` du
  succès de l'AC-9 et celles de la proposition de l'AC-11 ne nommaient pas la phrase `vatReturnServedNoticeLabel`,
  donc rendues par défaut en phrase générique (recyclage de la P2) : nommée aux trois endroits, mutation 13 étendue
  aux AC-4, AC-9, AC-11 ; (2) l'AC-11 écrivait en français, à l'écran, la phrase de `VAT_PAYMENT_NO_PORTAL_PDF`, ce que
  C-5-14 interdit (fiche P1) : la notice s'affiche par son message servi, le texte étant à rédiger par tva4b-3. LOW
  remédiés : « sous-section » précisée (`\subsubsection`, comme tva4b-1 AC-23) ; test de `vatReturnServedNoticeLabel`
  ajouté à « Vitest — libellés » ; le compte « dix-sept phrases » (non recompté, périmètre absent) remplacé par la
  liste des codes ; mutation 15 (blocage sans `alert`). Statut laissé à `drafted` (MEDIUM remédiés : une passe de plus
  requise). Reprise ailleurs : tva4b-3 doit rédiger le message de `VAT_PAYMENT_NO_PORTAL_PDF` (voir rapport P3).
- 2026-12-10 — Validation P4 (passe ciblée (P4), modèle B, lentille : la remédiation de la P3) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 2 LOW. La remédiation de la P3 est juste (C-5-14 propagé aux AC-3, AC-4, AC-9, AC-11 et à la
  mutation 13 ; `VatReturnNotices` offre `label`, `testId`, `itemTestId`, `statusPerItem`, `vatReturnNoticeAction`
  rend `null` pour un code inconnu) ; aucun recyclage. Les deux MEDIUM viennent de la fiche d'origine, non d'une
  remédiation : (1) `nothing_due`, quatrième statut servi (tva4b-3 AC-22, C-3-19, reprise croisée), absent de
  l'AC-10, de C-5-11, de D-2 (c) et des tests (« trois statuts ») : ajouté, libellé « Rien à payer » ; (2) refus de
  forme `400 VALIDATION_ERROR` des routes `…/settlement` (tva4b-1 C-1-17, reprise croisée) sans traitement à
  l'écran, surtout à la relecture d'un aperçu : message sous la date, dernière proposition valide gardée, *Confirmer*
  inactif (AC-7). LOW : `PROPOSAL_CHANGED` précisé (date reprise de la proposition rendue ; le cas « date devenue
  proposable » ne vient pas de l'écran, qui envoie toujours la date) ; règle d'interface du 2026-12-10 écrite (C-5-15 :
  dialogue à deux champs et formulaire de paiement à trois champs en place, sous la borne de quatre). Taux : aucune
  occurrence dans la fiche. Statut laissé à `drafted` (MEDIUM remédiés : une passe de plus requise).
- 2026-12-10 — Validation P5 (passe ciblée (P5), modèle A, lentille : la remédiation de la P4) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 4 LOW. La remédiation de la P4 est juste au code des fiches sœurs (`nothing_due` : tva4b-3 AC-22,
  C-3-19 ; `400 VALIDATION_ERROR` : tva4b-1 AC-11, AC-12, C-1-17 ; C-5-15 : deux champs au dialogue de
  comptabilisation, aucun à la confirmation d'annulation, trois au formulaire de paiement en place). MEDIUM, né de la
  remédiation de la P4 (propagation incomplète de `nothing_due`) : une concordance au solde nul est servie
  `nothing_due` (tva4b-3 AC-22, quel que soit le `kind`) mais l'AC-8 lui faisait dire la phrase de Q-5-1 (« L'AFC fixe
  l'échéance… dans sa facture »), le choix se faisant sur `kind` seul : choix fait désormais sur `paymentStatus` et
  `kind` servis (AC-8, Q-5-1, test de l'AC-8, mutation 14). LOW remédiés : `PROPOSAL_CHANGED` — la `version` reste
  celle de la dernière lecture et le `fingerprint` est celui de la proposition rendue, renvoi corrigé (tva4b-1 AC-14,
  non AC-9) ; `DATE_UNAVAILABLE` dit défensif (la date est toujours envoyée) ; `data-testid` et `aria-invalid` du
  message sous la date ; notes de version : « rien à payer ». Taux : aucune occurrence. Statut laissé à `drafted`
  (MEDIUM remédié : une passe de plus requise).
- 2026-12-10 — Validation P6 (passe ciblée (P6), modèle B, lentille : la remédiation de la P5) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 6 LOW, tous remédiés. La remédiation de la P5 est juste au code des fiches sœurs
  (`nothing_due` : tva4b-3 AC-21, AC-22, C-3-19 ; `OPTIMISTIC_LOCK_CONFLICT` jugé avant `PROPOSAL_CHANGED` : tva4b-1
  AC-12 ; date non reçue devenue proposable : tva4b-1 AC-14 ; blocage `VAT_SETTLEMENT_DATE_UNAVAILABLE` : tva4b-1
  AC-11) ; aucun recyclage au-dessus de LOW. LOW remédiés : propagation du « `version` reste celle de la lecture
  précédente » de l'AC-7 à l'AC-4 (d) et à la Séquence (contradiction apparente) ; test et mutation 9 de l'AC-7 pour
  le corps envoyé après `PROPOSAL_CHANGED` ; `data-testid` et `aria-invalid` du message sous la date ajoutés au test ;
  rectificatif `nothing_due` à total de période non nul (écart nul) ajouté au test de l'AC-8 ; capture (14) avec
  « rien à payer » ; AC-16 : statuts énumérés, règle d'interface (C-5-15) et « 8,1 % » (reprises croisées). Taux :
  aucune occurrence dans les textes à l'écran. Statut passé à `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-12 — Développement (`bmad-dev-story`, non interactif), sur `story/tva4b-5-ecran-comptabiliser-payer` partie
  de `515bd7132` : étape 0 (lignes lues au Dev Agent Record) ; tests d'abord (`2b8e98221`, rouges), code
  (`06f7e4821`), manuel et fiche (`b171f6924`). Choix C-5-16 à C-5-20, Q-5-5. Gates : nextest complète 8966/8966
  (29 ignorés) ; frontend vert (Vitest 9019 tests, 512 fichiers ; check 0 erreur ; build) ; E2E partiel 8/8. Statut
  `review`.
- 2026-12-13 — Revue de code P1 (passe complète (P1), modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 12 LOW (dont 2 hors
  périmètre). Prémisses vérifiées au code avant correction. Corrigé : **M-1** — le manuel annonçait comme un fait le
  paiement proposé au rapprochement (critère d'appariement compris), absent de la branche : réduit à une phrase
  d'annonce, écart déclaré au Dev Agent Record ; **M-2** — un test par famille de refus du `DELETE …/settlement`
  (issue inconnue par coupure et par 5xx : un seul appel, phrase, relecture ; conflit ; 404 → `onStale` ;
  `VAT_SETTLEMENT_PAID` et `LATER_VERSION_SETTLED` : message suivi de la phrase de raison ; `VAT_RETURN_NOT_SETTLED` :
  relecture et hôte). LOW du périmètre, en un lot : L-1 aperçu en échec → *Confirmer* inactif jusqu'à un aperçu
  valide (`previewFailed`) ; L-2 refus effacé au changement de date ou de compte d'arrondi ; L-3 `VALIDATION_ERROR`
  qui nomme `roundingAccountId` affiché sous le champ du compte d'arrondi (`vat-return-settle-rounding-error`) ; L-4
  5xx au `POST` traité en issue inconnue (`isSettlementOutcomeUnknown`), propagé au `DELETE` et au `PUT …/payment`
  (même symptôme, grep) ; L-5 intitulé « trois boutons » ; L-6 E2E : lignes de l'écriture vérifiées (comptes et
  montants), écriture inverse vérifiée (`reversedByEntryId`, lignes miroir), référence vide jouée (avertissement
  `VAT_RF_REFERENCE_MISSING`) ; L-7 test Vitest du signal partagé d'un panneau à l'autre (`vat-return-refresh.test.ts`) ;
  L-8 captures (4) et (11) prises, 12 et 13 reprises sans barre sur le titre ; L-9 `proposer()` relit sur 404
  (`onStale`) et `NOT_FILED` (message, relecture, hôte). Rien à faire : L-10 (fichier relu juste), (8) et (9) en Vitest.
  Hors périmètre, renvoyés au registre de l'orchestrateur : L-11 (entrée 13), L-12 (entrée 2). Mutations : les 13
  prescrites non jouées et le versant `DELETE` de la 4, plus deux ajoutées, toutes jouées (table au Dev Agent Record) ;
  une survivante (10b, écart calculé à la frappe) → test ajouté, rejouée rouge. Les huit tests des correctifs constatés
  rouges sur le code d'avant. L'E2E a d'abord rougi sur le montant prérempli servi « 64.8500 » (assertion corrigée :
  valeur numérique). Commits `6dbd0b498`, `847f9cc20`, `f61cc716d`. Gates réellement passés : `front.sh 5 review-p1`
  (check 0 erreur, 31 avertissements ; `lint-i18n-ownership` PASS ; Vitest **9036 tests, 513 fichiers**, tous verts ;
  build vert) ; `npm run check` relancé sur l'arbre final (0 erreur, 31 avertissements) ; E2E partiel, place 2, port
  3875 (`vat-return-settlement.spec.ts`, `vat-returns.spec.ts`, `vat-return-documents.spec.ts`) : **8 passés,
  0 échec** (`e2e-p1b`). Ni Rust ni `.ftl` touchés : ni fmt, ni clippy, ni nextest. Statut laissé à `review`.
- 2026-12-13 — Revue de code P2 (passe ciblée, une lentille : régressions de la remédiation P1) : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 4 LOW (tous du périmètre). Prémisses lues au code. Corrigé, en un lot : **L-1** — l'E2E modifie aussi
  `lines`, `totals` et `settlementAmount` de la réponse (table vide, comme `CompteDArrondiManquant` au serveur), capture
  (4) refaite par le rejeu ; **L-4** — mutation S étendue à l'émission du signal par le panneau de paiement, tests du
  refus du `DELETE` pour `VAT_RETURN_NOT_FILED` et `VAT_RETURN_ALREADY_SETTLED`. Deux corrections décidées par le
  coordinateur (issues proposées 14 et 15, non ouvertes) : **14** — `VatFilingPanel` (geste qui écrit) et
  `VatReturnDocumentsPanel` traitent un 5xx en issue inconnue (`isSettlementOutcomeUnknown` : relire, ne pas rejouer,
  ne pas annoncer d'échec), un test par panneau ; la lecture du verrou à l'ouverture de la réouverture (`lecture`)
  garde l'ancien critère (un 5xx y reste un refus), son test P1 inchangé ; **15** — montant confirmé prérempli à deux
  décimales (`amountTwoDecimals`, jamais `Number`), montant envoyé inchangé, test. Rejeté : L-2 et L-3 (rien ; L-3 :
  fermer et rouvrir relit). Renvoyé en issue : rien. Mutations (worktree détaché jetable, créé puis retiré ; journaux
  `e84b5/mutations-p2/`) : 14 filing rouge (1), 14 documents rouge (2, les deux 5xx), 14 lecture rouge (1), 15 rouge (1),
  S côté paiement rouge (1), `DELETE` à `relire(false)` rouge (3). Gates réellement passés : `front.sh 5 review-p2`
  (check 0 erreur, 31 avertissements ; `lint-i18n-ownership` PASS ; Vitest **9042 tests, 513 fichiers** verts ; build
  vert) ; E2E partiel place 2, port 3875 (`vat-return-settlement`, `vat-returns`, `vat-return-documents`) : **8 passés,
  0 échec** (`e2e-p2`). Ni Rust ni `kesh-db` touchés : ni clippy, ni nextest.
- 2026-12-13 — Revue de code P3 (passe ciblée, une lentille : régressions du lot P2) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  3 LOW. Prémisses lues au code. **M-1** (capture (4) non refaite) : réglé par l'orchestrateur, sans code — la capture
  du rejeu E2E de 02:50 (table vide, Total 0.00, refus qui renvoie à l'administrateur) est copiée dans
  `captures-p1/04-arrondi-manquant.png` et vérifiée à l'œil ; l'entrée du lot P2, qui la déclarait « refaite » alors
  qu'elle n'avait pas été copiée, est laissée telle quelle. Corrigé : **L-1** — commentaire de
  `vat-return-documents.api.ts` aligné sur `isSettlementOutcomeUnknown` (grep `isUnknownOutcome` du dossier
  `vat-returns` : seule autre occurrence, la lecture du verrou, légitime) ; **L-2** — test 503 pour *Préparer un
  rectificatif* (issue inconnue, un seul appel, relecture), rouge sans le correctif (mutation du critère de
  `surEchec` dans un worktree détaché jetable, retiré : 2 rouges dont le nouveau test ; journal
  `e84b5/mutations-p2/m14-rectificatif-p3.log`). Hors périmètre, rien à faire : **L-3** (préremplissage depuis la
  proposition du PDF sans `amountTwoDecimals`, sans effet visible). Renvoyé en issue : rien. Gates réellement passés :
  Vitest ciblé (`VatFilingPanel.correction.test.ts` 30 verts ; `VatReturnDocumentsPanel*` 50 verts) puis
  `front.sh 5 review-p3` (check 0 erreur ; `lint-i18n-ownership` PASS ; Vitest **9043 tests, 513 fichiers** verts ;
  build vert). Pas d'E2E (aucun écran ne change), ni Rust, ni `kesh-db` : ni clippy, ni nextest.
- 2026-12-13 — **Revue de code P4** (passe ciblée sur `f07c41717`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 3 LOW — **boucle
  close** (aucun finding au-dessus de LOW). L-1 (le commentaire de `vat-return-documents.api.ts` omet le cas d'une
  erreur qui n'est pas une `ApiError`, que `isSettlementOutcomeUnknown` couvre aussi) : laissé tel quel, sans effet sur
  le comportement. L-2 (réponse simulée de la capture (4) sans garde du catalogue) : texte d'issue prêt, non ouvert
  (registre de l'orchestrateur, entrée 16). L-3 (mutation jouée dans le worktree jetable, déclarée) : rien. Tendance de
  la revue : P1 complète (modèle A) 0/0/2/12 → P2 ciblée 0/0/0/4 → P3 ciblée 0/0/1/3 → P4 ciblée 0/0/0/3. Statut
  `done`.
