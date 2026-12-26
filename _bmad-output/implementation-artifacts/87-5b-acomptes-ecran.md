# Story 87-5b : Les acomptes du décompte annuel, l'écran

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche écrite le 2026-12-10 en
mode non interactif, en même temps que les fiches 87-4 et 87-5a, qui peuvent encore bouger : elle s'appuie sur les
**noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à
la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 85, 86 et 104, pour que la validation
le recontrôle. Story découpée au kickoff : elle ne se découpe pas davantage. **Aucune migration, aucune route.** Les
choix sont sous « Choix autonomes et questions produit » (`C-5b-k`, `Q-5b-k`), à reporter au registre par
l'orchestrateur. **Développement après 87-5a** ; l'Epic 104 (ex-TVA-4b, 104-5 et 104-6 comprises) et l'Epic 85 sont repris
dans la branche depuis le 2026-12-17 (fusions `8fc4dc290`, `a3e000764`) : la fiche se branche sur leur code. Les
doc-comments et repères du code de l'Epic 104 disent encore « tva4b-k » ; ses fiches se nomment `104-k`.*

## Story

En tant que **comptable ou administrateur d'une société au décompte annuel** (et, en lecture, tout utilisateur),
je veux **un écran qui liste les acomptes de l'année et permet de saisir, modifier et supprimer ceux que l'AFC m'a
facturés (montant, échéance, référence RF, note), qui me dit lesquels sont payés avec un lien vers l'écriture de
paiement, qui me montre au rapprochement bancaire le paiement d'un acompte comme une proposition à accepter, et qui
affiche sur le décompte annuel ce qui reste à payer après les acomptes, avec l'avertissement quand ils paraissent trop
bas**,
afin de **suivre mes acomptes de TVA sans tableau à part, de les payer par le chemin ordinaire du rapprochement, et de
savoir ce que je dois encore à l'AFC au moment de déposer le décompte annuel**.

## Contexte

- **Ligne du fichier d'epic** : « liste et saisie des acomptes de l'année, statut payé, proposition au rapprochement,
  reste à payer à l'écran du décompte annuel, avertissement de révocation ; manuel ; captures ; E2E ». Dépend de 87-5a,
  104-5, 104-6. Mission : « réemploie l'affichage de 104-6 » au rapprochement ; « panneau *Paiement* de
  104-5 » pour le reste à payer ; « lien depuis l'échéancier (87-4) ».
- **Conception** § 6.3 (acomptes saisis, payés contre le compte de décompte, imputés par le décompte annuel,
  avertissement de révocation), § 0 principe 6 (un appariement propose, il ne crée jamais) ; `CLAUDE.md` § *Recette
  visuelle* (captures de chaque état touché, thème clair).
- **Registre** : Q-0-4 (acompte trop bas : signalé à l'écran, jamais bloquant).

### Ce qui existe et se réemploie (DRY), lu au code du worktree (branche `epic/tva-7-recu`, lignes relues à la tête `c7572284d`)

- **Les écrans de TVA** : *Mensuel → Décompte TVA* (`frontend/src/routes/(app)/vat/+page.svelte`,
  `VatFormScreen.svelte`, état dans l'adresse par `lib/features/vat-form/vat-form-url.ts`) ; le dossier du dépôt
  `frontend/src/lib/features/vat-returns/` : `VatFilingSection.svelte`, `VatFilingPanel.svelte` (version courante
  déposée, repère `<!-- 84-6b : pièces -->`, puis les panneaux de 104-5), `VatReturnFiledView.svelte`,
  `vat-returns.api.ts` (gestes en `{ retry: false }`, `apiClient.delete(url, body)`), `vat-returns.types.ts`
  (`VatReturnDetail`), `vat-returns-labels.ts` (`vatReturnPayablePhrase`, `vatReturnStatusLabel`),
  **`vat-returns-access.ts:10` `canWriteVatReturns(role)`** (Administrateur ou Comptable — seule condition d'écriture
  du dossier) ; `vat-returns.test-helper.ts` (fixtures).
- **Les réglages par année** : `lib/features/vat-settings/vat-settings.api.ts:29` `getVatSettings()` (années réglées,
  périodicité, méthode) ; libellés `lib/shared/utils/vat-method-label.ts`.
- **Le rapprochement** : `lib/features/reconciliation/ReconciliationProposals.svelte` (affiche `candidates[0]` par
  genre, construit le corps d'*Accepter* par genre ; patron de la facture fournisseur, Story 30-1b),
  `CancelReconciliationDialog.svelte` (dit, selon `kind`, ce que l'annulation défait),
  `failed-proposal-label.ts` (un libellé par code de `failed[]`, inventaire en tête, test qui compte les codes).
- **Saisie d'un montant** : `amountEntryPayload(raw)`, `amountEntryProblem(raw)`
  (`lib/features/journal-entries/balance.ts:173`, `:183` — « 1'250 » → `1250`, « 1.234 » ambigu) ; dates
  `formatSwissDate` (`lib/shared/utils/swiss-date.ts:67`) et le champ de date suisse des autres dialogues (patron
  `WriteOffDialog.svelte`) ; erreurs `ApiError`, `isApiError`, `errorMessageOf`, `isUnknownOutcome`
  (`lib/shared/utils/unknown-outcome.ts:29`), `notifyError`.
- **Lien vers une écriture** : `/journal-entries/{id}` ; patron « Voir l'écriture de règlement »
  (`routes/(app)/supplier-invoices/[id]/+page.svelte:1262-1269`).
- **Menu** : `routes/(app)/+layout.svelte:151` (`nav-vat-form`) ; 87-4 y ajoute `nav-vat-calendar`.
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (`sec:decompte-tva` `:522`,
  `sec:depot-tva` `:605`, `sec:concordance-tva` `:687`, `sec:decompte-tva-comptabiliser` `:733`,
  `sec:decompte-tva-payer` `:761`), `reconciliation-bancaire.tex` (où 104-6 écrit `sec:matching-tva` et complète
  `sec:annuler-rapprochement`).
- **Inventaire des titres d'onglet** : `routes/(app)/titres-d-onglet.test.ts` (toute page neuve pose un `<title>`).

De l'Epic 104, **repris dans la branche** (code lu à l'étape 0 du 2026-12-17 ; les fiches `104-k` en donnent les motifs) :

- **104-5** (`104-5-ecran-comptabiliser-payer.md`) : panneaux *Comptabiliser* et *Paiement* sur le décompte
  déposé (dans `VatFilingPanel.svelte`, la concordance déposée et la vue d'une version passée, C-5-2) ; statut de
  paiement servi (`paymentStatus`, `paymentDueDate`, `interestFrom`, C-5-4) ; saisie RF et montant (C-5-5 : aucun
  contrôle ISO 11649 côté client ; C-5-6 : montant positif et sens) ; ligne 516 : « Les acomptes (`vat_instalments`)
  et le « reste à payer » du décompte annuel : Epic 87 (87-5b) » ; ligne 670 : l'Epic 87 « branche les acomptes et le
  « reste à payer » (87-5b) **ailleurs que dans ces panneaux** » ; aide E2E `settleVatReturnViaApi`
  (`tests/e2e/helpers/vat-form-fixtures.ts:86`, D-4 de 104-6).
- **104-5**, suite : `formatRfReference(rf)` (groupes de quatre, pure) et `vatReturnPaymentStatusLabel` dans
  `vat-returns-labels.ts` (`:276-294`, « Reçu » pour un remboursement payé) et `vatPaymentStatusTone`
  (`vat-return-status-tone.ts`) ; au code, ses panneaux se montent dans `VatFilingPanel.svelte` sous le repère
  `<!-- tva4b-5 : comptabiliser et payer (C-5-2 (a)) -->` (`:655-657`, après `<!-- 84-6b : pièces -->` `:653`), dans
  `VatAnnualReconciliation.svelte` et dans la vue d'une version passée de `VatFilingSection.svelte` (`:313-318` :
  `VatReturnFiledView vatReturn={version}`, les pièces, puis `VatReturnSettlementPanel` en lecture seule et
  `VatReturnPaymentPanel`) (C-5-2) ; phrases du retard de paiement `vat-returns-payment-overdue-*`
  (`VatReturnPaymentPanel.svelte:356-376`) ;
  manuel : « Payer le décompte » (`sec:decompte-tva-payer`), la comptabilisation étant `sec:decompte-tva-comptabiliser`
  (104-1).
- **104-6** (`104-6-rapprochement-ecriture-ecran.md`), **au code** : le module
  `frontend/src/lib/features/reconciliation/vat-liability-label.ts` pose en tête « ⛔ Un seul `switch` sur `target.kind`
  (`vatLiabilityPhrases`) » et annonce « L'Epic 87 (87-5b AC-6) y ajoute le cas `vat_instalment` » (`:5-10`) :
  - `VatLiabilityRefSource { target, vatReturn? }` (`:28-31`), `vatLiabilityTargetLabel(v)` (`:78`, bras `vat_return` et
    repli) — le module a donc **deux** `switch` sur `target.kind` (`:79` et `:94`), tous deux dans ce seul fichier ;
  - `vatLiabilityPhrases(v)` (`:93-235`) rend `linksToVatReturn`, `proposal`, `gap`, `accepted`, `acceptedGap`,
    `noLongerMatches`, `cancelConfirm` et `cancelDone` — variante « décompte » pour `vat_return`, variante **neutre**
    (qui ne nomme jamais un décompte) pour toute autre valeur ; les phrases d'annulation prennent `{ $cible }` (et non
    `{ $period }`, `:127-150`) ;
  - **tous les sites passent par elle** : `ReconciliationProposals.svelte:754` (bilan) et `:1032` (ligne proposée),
    `failed-proposal-label.ts:557-558` (`VAT_LIABILITY_NO_LONGER_MATCHES`), `CancelReconciliationDialog.svelte:249`,
    `reconciliation-cancel.ts:147` (toast) ; **un site compare pourtant `target.kind` hors du module** :
    `ReconciliationProposals.svelte:750` (`relevee.target.kind === v.target.kind && relevee.target.id === v.target.id`,
    égalité d'identité pour relire la candidate du bilan), et l'objet passé à `:754` est codé en dur `{ target, vatReturn }` ;
  - le lien de la référence est `vatReturnHref(vl.target.id)` sous `linksToVatReturn`
    (`ReconciliationProposals.svelte:1046-1051`) ; la ligne porte `data-target-kind` et `data-target-id` (`:1044-1045`),
    aucun `data-vat-return-id` ; le lien « Comptabiliser le décompte » (`:1101`, `settlementPending`) ne vise qu'un
    décompte ;
  - **`VatReturnRef` et `vatReturnRefLabel(ref)`** (`vat-returns-labels.ts`, AC-14, C-6-2), employés aussi par deux sites
    qui ne visent jamais qu'un décompte (bandeau de la fiche d'écriture `vatSettlement`, AC-9 ; écart de concordance
    `settledVatReturn`, AC-13).
- **104-4** (forme du serveur, que 104-6 suit — reprise croisée de l'Epic 104) : candidate `vatLiability: { target:
  { kind, id }, direction, rfReference, amountDue, amountGap, referenceMatched, vatReturn }` (AC-5), corps
  `{ type: "vat_liability", bankTransactionId, target: { kind, id } }` (AC-7), `accepted[].vatLiability: { target,
  direction, amountGap, referenceMatched }` (AC-9), vue et réponse d'annulation `vatLiability: { target, direction,
  vatReturn }` (AC-15), codes communs à toute cible : `VAT_LIABILITY_NO_LONGER_MATCHES` (`details: { target,
  rfReference, amountDue }`), `VAT_SETTLEMENT_ACCOUNT_MISSING`, `RECONCILIATION_TRANSACTION_NOT_DEBIT`, refus de
  l'exercice et du mappage partagé (AC-8). 87-5a ajoute, **frère** de `vatReturn` dans `vatLiability`,
  `vatInstalment: { year, sequence, dueDate }` (`vatReturn: null` pour un acompte).

### Ce qui manque

Aucun écran des acomptes ; la candidate « acompte » n'a pas de branche à l'écran de rapprochement ; le décompte annuel
ne dit pas ce qui reste à payer ; l'échéancier (87-4) n'a pas de lien vers la saisie.

## Acceptance Criteria

### A. L'écran des acomptes — `/vat/instalments`

**AC-1 — La page.** `frontend/src/routes/(app)/vat/instalments/+page.svelte` (`<svelte:head>` : « Acomptes TVA —
Kesh ») et `+page.ts` (`ssr = false`), tous rôles ; **pas d'entrée de menu** (C-5b-1) : on y arrive depuis
l'échéancier (AC-10), depuis le panneau du reste à payer (AC-8) et par l'adresse. Dossier
`frontend/src/lib/features/vat-instalments/` : `vat-instalments.types.ts` (formes des AC-7 à AC-10 de 87-5a),
`vat-instalments.api.ts` (`listVatInstalments(year)`, `createVatInstalment(body)`, `updateVatInstalment(id, body)`,
`deleteVatInstalment(id, version)` — gestes en `{ retry: false }`), `vat-instalments-labels.ts`,
`VatInstalmentsScreen.svelte`, `VatInstalmentPanel.svelte` (création et modification : un **panneau de la page**, C-5b-10),
`VatInstalmentDeleteDialog.svelte` (la confirmation, seule fenêtre de l'écran), et leurs tests.

**AC-2 — L'année et son contexte.** L'année dans l'adresse (`?year=`, entrée d'historique poussée au choix ; sans
`year`, l'année de `todayInZurich()` (`lib/shared/utils/local-date.ts:37`), qui ne sert qu'à choisir l'année à lire —
aucun statut ni aucune date n'en dérive, C-5b-8 : `GET /vat-instalments` et `GET /vat-calendar` exigent tous deux
`year` ; la liste sert bien `today` (87-5a AC-7, C-5a-15), mais seulement avec `year` : il ne dit pas quelle année lire, et
l'écran n'en tire aucun statut) ; sélecteur des années réglées (`getVatSettings`) et de l'année courante.
Sous le titre : le réglage servi (`setting` : méthode, périodicité ; `null` → « Année sans réglage TVA ») et,
pour une année non annuelle ou sans réglage, l'avis d'information « Les acomptes ne concernent que le décompte annuel (art. 86a LTVA) ;
vous pouvez tout de même saisir un acompte facturé par l'AFC. » (la saisie reste offerte, C-5a-1). `?highlight=<id>`
met en évidence une ligne (lien de l'échéancier).

**AC-3 — La liste.** Tableau `data-testid="vat-instalments-table"`, une ligne par acompte
(`data-testid="vat-instalment-row"`, `data-sequence`, `data-status`) : n°, échéance (`formatSwissDate`), montant
(`formatReportAmount`, « 1'500.00 »), référence RF (`formatRfReference` de 104-5, réemployée, valeur servie
entière en `data-value`), note, **statut** servi — pastille commune `StatusBadge`, repère visuel **et** texte ; pour
`open`, `paid` et `overdue`, les libellés et tons **de l'Epic 104** (`vatReturnPaymentStatusLabel(status, false)` :
« Ouvert », « Payé », « En retard » ; `vatPaymentStatusTone`), que 87-4 réemploie aussi (C-5b-5) ; toute autre valeur
rendue brute ; pour « En retard », la phrase du panneau Paiement de l'Epic 104, `vat-returns-payment-overdue-payment`
(« L'échéance du { $date } est passée : un intérêt moratoire court depuis le { $from } (art. 87 LTVA) ; Kesh ne le
calcule pas, l'AFC le facture. », `date` = `dueDate`, `from` = `interestFrom` **servi**, jamais recalculé), réemployée
comme le fait l'échéancier (87-4 C-4-24), aucune seconde copie **ni de la clé ni de son repli** : la phrase est
aujourd'hui écrite en ligne dans `VatReturnPaymentPanel.svelte:356-376` (clé, repli et arguments) ; si 87-4 ne l'a pas
déjà extraite, cette story l'extrait en une fonction `vatPaymentOverduePhrase(direction: string | null, dueDate:
string | null, interestFrom: string | null): string` de `vat-returns-labels.ts` (les trois variantes : `'payment'` →
`-payment`, `'refund'` → `-refund`, qui n'emploie pas `interestFrom`, toute autre valeur ou `null` → `-neutral` ; le
panneau passe son `sensDu(d)` (`'payment' | 'refund' | null`, `VatReturnPaymentPanel.svelte:51`, `:91`), l'échéancier
la `direction` servie par 87-4, et cet écran `'payment'` en constante — un acompte est toujours un paiement et sa vue ne
porte aucune `direction` (étape 0 du développement, L-1 de la passe ciblée P3) ; dates `null` passées comme aujourd'hui, `formatSwissDate(x ?? '')`),
appelée par le panneau *Paiement*, l'échéancier et cet écran (C-5b-13) ; pour « Payé », le lien « Voir l'écriture de
paiement » (`/journal-entries/{paymentEntryId}`, `data-testid="vat-instalment-payment-entry"`), clé **réemployée**
`vat-returns-payment-entry-link` (`messages.ftl:6377`, « Voir l'écriture de paiement »), aucune clé neuve. Les notices d'un
acompte (`notices[].message`, servies) sous sa ligne, avis d'avertissement. Sous le tableau, les acomptes **attendus**
non saisis (`expected` dont la séquence n'est pas saisie) en lignes grisées « Échéance légale — non saisi »
(`data-status="expected"`, libellé « Attendu » de 87-4 — le seul statut d'acompte que 87-4 ajoute, `vat-calendar-labels.ts` :
c'est la catégorie de la ligne, non un statut calculé ;
aucun geste sur elles sauf *Saisir*, qui pré-remplit séquence et échéance, C-5b-3). **Liste vide** (charte TA5) : aucun
acompte saisi **et** aucun attendu (année non annuelle ou sans réglage) → `EmptyState` « Aucun acompte saisi pour
{ $year }. », avec le bouton *Saisir un acompte* (même libellé que l'en-tête) pour un rôle d'écriture ; aucun acompte
saisi mais des attendus → les lignes attendues suffisent (elles portent *Saisir*).

**AC-4 — Le résumé et la révocation.** Encadré `data-testid="vat-instalments-summary"` : total facturé, total payé,
et, si `summary.annualReturnId` n'est pas `null`, l'impôt du décompte annuel et le **reste à payer** (« 7'500.00 à payer
à l'AFC » / « 500.00 à recevoir de l'AFC », réemploi de `vatReturnPayablePhrase`) avec le lien vers le décompte
(`/vat?returnId=…`) ; sinon la phrase « Le reste à payer s'affiche une fois le décompte annuel déposé. ». Les notices
de la liste (`notices`, dont `VAT_INSTALMENTS_TOO_LOW`) en avis d'avertissement `border-warning`, message servi.

**AC-5 — Saisir, modifier, supprimer** (rôle `canWriteVatReturns`, C-5b-2 ; boutons absents pour un Lecteur).
- *Saisir un acompte* ouvre `VatInstalmentPanel` (`data-testid="vat-instalment-panel"`) : **un panneau de la page**,
  inséré entre le résumé et le tableau — le formulaire compte cinq champs, la règle d'interface du 2026-12-10 (C-0-16
  du registre) exclut la fenêtre (C-5b-10) ; un seul panneau à la fois (en ouvrir un autre remplace le premier, sans
  confirmation tant que rien n'est saisi ; si le premier porte une saisie non enregistrée, une confirmation simple, dialogue, C-5b-11), le focus passe à son premier champ, *Annuler* et la touche Échap le ferment (sans confirmation : abandon volontaire), le panneau défile dans la vue à
  l'ouverture, changer d'année le ferme (même confirmation si saisie non enregistrée ; « saisie non enregistrée » = un
  champ différent de sa valeur initiale — séquence et échéance proposées ne comptent pas, C-5b-11),
  le tableau reste lisible et utilisable autour de lui. Champs : séquence (1 à 3, la première libre proposée), échéance (proposée :
  la date légale de la séquence pour la méthode, lue dans `expected` ; vide si `expected` ne porte pas la séquence),
  montant (`amountEntryPayload`,
  `amountEntryProblem` sous le champ ; positif seulement, aucun sens à choisir), référence RF (rognée, envoyée telle
  quelle : aucun contrôle ISO 11649 côté client, le serveur juge et le message `VAT_RF_REFERENCE_INVALID` s'affiche
  **sous le champ** — patron 104-5 C-5-5 ; vide → `null` envoyé explicitement), note (rognée, `maxlength` 500 comme le
  serveur, 87-5a AC-8 ; vide → `null` envoyé explicitement) ; référence RF et note marquées « (facultatif) » (charte
  FO2), les trois autres champs sans mention. Envoi `POST` du corps `{ year, sequence, dueDate, amount,
  rfReference, note }` (87-5a AC-8 ; `year` = l'année de l'écran, jamais saisie), bouton
  désactivé pendant l'envoi et libellé « Enregistrement… » (charte BO6) ; succès : panneau fermé, toast « Acompte
  enregistré. », relecture, **la ligne enregistrée mise en évidence** (même mécanisme que `?highlight=`, charte NA7 ;
  une création n'ouvre pas de fiche, l'acompte n'en a pas, C-5b-10) — les notices de
  l'acompte (`notices`, celles de la réponse, resservies par la liste) paraissent **sous sa ligne** (AC-3), une seule
  source ; `409
  VAT_INSTALMENT_SEQUENCE_TAKEN` : message sous la séquence ; autre erreur : message servi ; issue inconnue
  (`isUnknownOutcome`) : relecture puis phrase « Vérifiez la liste : l'acompte a peut-être été enregistré. ».
- *Modifier* (ligne non payée) : même panneau, séquence affichée non modifiable (C-5a-4), corps `{ version, dueDate,
  amount, rfReference, note }` (forme de 87-5a AC-9 : `dueDate` et `amount` requis, `deny_unknown_fields`) ; ligne
  **payée** : seul le champ note est modifiable, les autres en lecture avec la phrase « Acompte payé : montant,
  échéance et référence ne se modifient plus. » ; le corps reste **complet** — `dueDate`, `amount` et `rfReference`
  recopiés **tels que servis** par la liste (chaînes inchangées, jamais relues d'un champ ; `rfReference` toujours
  envoyé, la chaîne servie ou `null`, jamais omis : une clé absente pourrait se lire comme un changement), `note`
  nouvelle, `version` — car 87-5a refuse en `400` un corps sans `dueDate` ni `amount` et en `409 VAT_INSTALMENT_PAID` un corps
  qui les change (C-5b-9) ; `409 OPTIMISTIC_LOCK_CONFLICT` :
  relecture et phrase de conflit (patron `PHRASE_CONFLIT` de `VatFilingPanel`) ; `409 VAT_INSTALMENT_PAID` : relecture
  et message servi.
- *Supprimer* (ligne non payée seulement ; absent sur une ligne payée) : confirmation, `DELETE` avec `{ version }`,
  `204` → relecture ; mêmes traitements de conflit.
- Aucun calcul d'échéance, de statut, de reste ou de révocation côté client (mutation M-1).

### B. Le rapprochement — la candidate « acompte »

**AC-6 — La proposition.** **Un seul `switch` sur `target.kind`, celui de `vatLiabilityPhrases`**
(`reconciliation/vat-liability-label.ts`, règle écrite en tête du module par 104-6) : cette story y ajoute le
`case 'vat_instalment'`, et dans `vatLiabilityTargetLabel` (`:78`) le bras qui rend `vatInstalmentRefLabel(vatInstalment)`
(cette story, `vat-instalments-labels.ts` : « 2027 n° 2 — échéance 30.08.2027 » ; `vatInstalment` absent ou `null` :
« n° { $id } » par `target.id`, comme le repli d'un décompte) ; `VatLiabilityRefSource` gagne `vatInstalment?:
VatInstalmentRef | null` à côté de `vatReturn?`, **`VatInstalmentRef`** étant défini par cette story dans
`vat-instalments.types.ts` : `{ year: number; sequence: number; dueDate: string }` (forme de `vatLiability.vatInstalment`
de 87-5a AC-12). **Aucun autre `switch` ni aucune autre comparaison sur `target.kind`** ne s'écrit dans
`ReconciliationProposals.svelte`, `CancelReconciliationDialog.svelte`, `failed-proposal-label.ts` ni
`reconciliation-cancel.ts` : ils lisent les phrases rendues (C-5b-4). **Le site existant `ReconciliationProposals.svelte:750`**
(égalité d'identité de la candidate relevée et de la cible acceptée, pour le bilan) passe par une fonction exportée du
module, `sameVatLiabilityTarget(a: { kind: string; id: number }, b: { kind: string; id: number }): boolean` ; et l'objet
construit à `:748-754` porte les **deux** références de la candidate relevée — `{ target: v.target, vatReturn:
relevee.vatReturn, vatInstalment: relevee.vatInstalment }` quand `sameVatLiabilityTarget` est vrai, `{ target: v.target,
vatReturn: null, vatInstalment: null }` sinon —, sans quoi le bilan d'un acompte dirait « n° 7 » au lieu de « 2027 n° 2 ».
Le bras `vat_instalment` de `vatLiabilityPhrases`
rend, dans les quatre langues (clés neuves `reconciliation-vat-liability-instalment-*`, une par phrase : l'article et
l'accord changent avec la cible) :
- **`direction`** : une cible acompte est toujours un paiement (`direction = payment`, 87-5a AC-12), jamais
  « Remboursement » ; toute autre `direction` (jamais servie pour un acompte) rend, pour `proposal` et `accepted` (les
  phrases qui reçoivent `direction` ; `acceptedGap(gap)` ne la reçoit pas, `vat-liability-label.ts:68`, et sa phrase
  d'acompte vaut pour tous les sens), **les phrases du bras neutre** (`default`, avec `{ kind, id }` de `target`) — le `default` s'extrait en une
  fonction privée `phrasesNeutres(v)` que les deux bras appellent, aucune copie —, et `cancelConfirm` / `cancelDone`
  rendent `null`, comme le `default` (le dialogue garde sa phrase générique) ;
- `proposal` : « Paiement de l'acompte TVA { $cible } » ;
- `gap` : **deux clés**, comme le bras du décompte (`gap(g, amountDue)` distingue `g.over`, `vat-liability-label.ts:107-120`) —
  `…-instalment-gap-over` « Le montant de la transaction dépasse de { $gap } le montant de l'acompte ({ $amountDue }) :
  si vous acceptez, l'écart reste au compte de décompte. » et `…-instalment-gap-under` « Le montant de la transaction
  est inférieur de { $gap } au montant de l'acompte ({ $amountDue }) : si vous acceptez, l'écart reste au compte de
  décompte. » ;
- `accepted` / `acceptedGap` : « Acompte TVA { $cible } : paiement rapproché. » (avec l'écart s'il y en a un) —
  `{ $cible }` relu de la candidate affichée **avant** la relecture qui suit le lot (104-6 C-6-10), la candidate
  introuvable donnant « n° { $id } » ;
- `noLongerMatches`, `cancelConfirm`, `cancelDone` : AC-7.
**Le lien de la référence se généralise** (C-5b-12) : le champ `linksToVatReturn: boolean` de `VatLiabilityPhrases`
devient `href: string | null` (l'adresse de la référence, `null` sans lien), rendu par le même `switch` : `vat_return` →
`vatReturnHref(id)` ; `vat_instalment` → `/vat/instalments?year=<vatInstalment.year>&highlight=<id>` (`null` si
`vatInstalment` manque) ; inconnu → `null`. `ReconciliationProposals.svelte:1035-1051` lit `ph.href` au lieu de
`linksToVatReturn` et de `vatReturnHref(vl.target.id)`, sur ce gabarit : `parts = ph.href ?
splitAroundPlaceholder(ph.proposal(vl.direction, MARKER), MARKER) : null` ; avec `parts`, le lien `href={ph.href}` autour
de `vatLiabilityTargetLabel(vl)` ; **sans lien**, `ph.proposal(vl.direction, vatLiabilityTargetLabel(vl))` — la
référence passée en clair (un acompte sans `vatInstalment` dit « Paiement de l'acompte TVA n° 7 », AC-6 ; le bras neutre
ignore l'argument) ; la branche `{:else if ph.linksToVatReturn}` et la cible vide `''` disparaissent. Le doc-comment
du champ (ex-`linksToVatReturn`, `vat-liability-label.ts:63`) et celui du `default` (`:154`, « acompte de l'Epic 87 avant
sa fusion ») sont réécrits. Le lien « Comptabiliser le décompte » (`:1101`, réservé à un
décompte non comptabilisé, `settlementPending`) reste tel quel. La ligne garde les attributs de 104-6,
`data-candidate-type="vat_liability"`, `data-target-kind="vat_instalment"` et `data-target-id="<id>"` (`:1044-1045`) :
**aucun attribut neuf**. Référence RF (si présente, `formatRfReference`), montant, écart (`amountGap`) et
`referenceMatched` rendus par le **même** code que pour un décompte. *Accepter* envoie `{ type: "vat_liability",
bankTransactionId, target: { kind: "vat_instalment", id } }` (corps de 104-4 AC-7, que 104-6 envoie déjà, sans
changement).

**AC-7 — Refus et annulation.** `failed-proposal-label.ts` : libellés de `VAT_INSTALMENT_NOT_FOUND` (« L'acompte de
TVA n'existe plus. ») et `VAT_INSTALMENT_PAID` (« Cet acompte de TVA est déjà payé. ») ; les codes **communs** aux deux
cibles posés par 104-6 passent déjà par `vatLiabilityPhrases` : `VAT_LIABILITY_NO_LONGER_MATCHES`
(`failed-proposal-label.ts:557-558`, `noLongerMatches()` de la cible lue dans `details.target`) gagne la phrase du bras
`vat_instalment` (« La proposition de paiement de l'acompte TVA { $cible } ne correspond plus… » ; `details` ne porte ni
`vatReturn` ni `vatInstalment` : `{ $cible }` vaut « n° { $id } ») ; les autres codes communs
(`VAT_SETTLEMENT_ACCOUNT_MISSING`, refus de sens et d'exercice) sont relus : aucun ne nomme « décompte » pour une cible
acompte. L'inventaire en tête du fichier — relevé par les deux commandes de l'en-tête — `grep -ohE 'error_code:
"[A-Z_]+"' crates/kesh-api/src/routes/reconciliation*.rs | sort -u` (`reconciliation_vat.rs` de 104-4 compris) et, pour
`reconciliation_group.rs`, dont les codes s'écrivent sur une ligne à part, `grep -oE '"[A-Z][A-Z_]{4,}"'` sur le corps de
`group_refusal_to_failed_proposal` —, plus les codes de `DbError::error_code()` que l'en-tête énumère — et le compte des
codes du test **recomptés**. **Annulation** : `cancelConfirm` du bras `vat_instalment` rend « Une écriture inverse datée
du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le paiement de l'acompte TVA
{ $cible } sera retiré et l'acompte redeviendra à payer ; la transaction redeviendra à rapprocher. » (mêmes variables que
la variante du décompte, `{ $cible }` par `vatLiabilityTargetLabel` sur `vatLiability` de la vue) et `cancelDone`
« Rapprochement annulé : l'acompte TVA { $cible } est de nouveau à payer. » ; `CancelReconciliationDialog.svelte:249` et
`reconciliation-cancel.ts:147` les lisent sans changement.

### C. Le décompte annuel — le reste à payer

**AC-8 — Le panneau des acomptes.** Un composant `VatInstalmentsSummary.svelte` (dossier `vat-instalments`), monté
dans `VatFilingPanel.svelte` (branche de la version courante) **après** les panneaux de 104-5 — montés sous le repère
`<!-- tva4b-5 : comptabiliser et payer (C-5-2 (a)) -->` (`:655-657`), après `<!-- 84-6b : pièces -->` (`:653`) ; repère
`<!-- 87-5b : acomptes -->` posé juste après eux, sans modifier ces panneaux, conforme à la fiche 104-5 (l. 670 :
« ailleurs que dans ces panneaux ») — et dans la vue d'une version passée de `VatFilingSection.svelte` (`:313-318`,
après `VatReturnPaymentPanel`), en lecture seule, **seulement** quand le
détail du décompte porte `instalments` non `null` (version initiale de la période unique d'une année annuelle, y
compris l'initiale remplacée — `superseded` —, 87-5a AC-10) : nombre d'acomptes, **impôt du décompte**
(`instalments.annualTax`, servi par 87-5a AC-10, D-5a (c)), total facturé, total payé, **reste à payer** (phrase de
`vatReturnPayablePhrase`), notice de révocation servie, lien « Gérer les acomptes » vers `/vat/instalments?year=…`
(`year` du détail), et la phrase « Le montant calculé du panneau *Paiement* est ce reste à payer : les acomptes payés
en sont déduits. » — car 87-5a fait de `computedAmountDue`, de la comparaison et du statut de paiement le reste à payer
pour ce décompte (87-5a AC-10, T-26), que le panneau de 104-5 affiche comme « montant calculé par Kesh ». La phrase vaut
pour la seule initiale retenue (le panneau n'est monté que pour elle) ; pour un rectificatif, le « montant calculé » du
manuel (`sec:decompte-tva-payer`, `rapports-comptables.tex:761`) reste le total de la période, et cette section reste
juste : la phrase y renvoie (AC-12). Le panneau *Paiement* garde son montant confirmé et
son écart : le serveur compare au reste à payer, l'écran n'ajoute rien à la comparaison. Aucune donnée ne vient d'une
seconde lecture : tout est dans le détail du décompte.

**AC-9 — Les types.** `VatReturnDetail` (`vat-returns.types.ts`) gagne `instalments?: VatReturnInstalments | null`
(`invoicedTotal`, `paidTotal`, `remainingToPay`, `count`, `notices`, et `annualTax` servi par 87-5a AC-10 ;
s'il est absent, la ligne « impôt du décompte » est omise, jamais recalculée) ; les candidates et vues du
rapprochement (`reconciliation.types.ts`) gagnent `vatInstalment: VatInstalmentRef | null` dans
`VatLiabilityCandidate` (`:62`) et `VatLiabilityView` (`:76`), frère de `vatReturn` ; `AcceptedVatLiability` (`:83`), qui
ne porte aucune référence (pas même `vatReturn`), est inchangé ; fixtures de `vat-returns.test-helper.ts`
complétées (`instalments: null` par défaut).

### D. L'échéancier — le lien

**AC-10 — Depuis l'échéancier (87-4).** Dans `VatCalendarScreen.svelte`, section des acomptes (affichée dès que
`instalments` est servi non `null` — y compris hors année annuelle quand un acompte y est saisi, reprise de 87-4 ;
aucun test de périodicité côté client) : avec `source =
"legal"`, la phrase des échéances légales gagne le lien « Saisir les acomptes » (`/vat/instalments?year=…`, rôle
d'écriture ; pour un Lecteur, « Voir les acomptes ») ; avec `source = "recorded"`, chaque ligne mène à
`/vat/instalments?year=…&highlight=<instalmentId>`. Le test Vitest de 87-4 (T-30) est complété, non réécrit.

### E. Transverses

**AC-11 — i18n, quatre locales**, bloc `# Story 87-5b` (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) :
titre, colonnes, phrases (payé, reste, échéance légale, année non annuelle ou sans réglage, issue inconnue,
conflit, montant calculé du panneau *Paiement*), boutons, champs et erreurs du panneau, référence d'acompte
(`vatInstalmentRefLabel`), libellés de la candidate « acompte » (cadre de la ligne, écart, bilan), les deux libellés de
`failed[]`, les phrases du bras `vat_instalment` de `vatLiabilityPhrases` (`reconciliation-vat-liability-instalment-*` :
ligne, écart, bilan, plus de correspondance, confirmation et toast d'annulation). **Aucune** clé de statut d'acompte, de
phrase d'intérêt ni de groupement RF : celles de l'Epic 104 (`vat-returns-payment-status-*`,
`vat-returns-payment-overdue-*`, `formatRfReference`), le lien `vat-returns-payment-entry-link` (« Voir l'écriture de
paiement ») et l'`expected` de 87-4 sont réemployés (C-5b-5, C-5b-7). Traductions réelles. `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` **recompté** ; **`CANDIDATES_ATTENDUES` de
`frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`** (`:684`, 250 à la tête relue, garde qui compte les déclarations
`*Label`, `*Text`, `*Display` par leur nom) **recompté** depuis la garde (« expected N to be 250 ») — `vatInstalmentRefLabel`
et tout autre `*Label` du dossier `vat-instalments` l'augmentent —, avec sa ligne d'historique « Story 87-5b » et les
compteurs `conforme`/`ecartee` relevés, patron des lignes de 104-5 et 104-6 (`:668-680`) ; `npm run lint-i18n-ownership` vert.

**AC-12 — Manuel FR** (`.tex` seulement) : `rapports-comptables.tex`, après `sec:echeancier-tva` (87-4) :
`\subsubsection{Les acomptes du décompte annuel}` (`\label{sec:acomptes-tva}`) — quand l'AFC facture des acomptes
(art. 86a : un quart aux 30 mai, 30 août, 30 novembre en méthode effective et au taux forfaitaire ; une moitié au
30 août en TDFN), les saisir, les payer par le rapprochement (renvoi à `sec:matching-tva` de 104-6), le statut et
l'intérêt signalé, le reste à payer au décompte annuel et le montant calculé du panneau *Paiement* qui en tient compte
(renvoi à `sec:decompte-tva-payer` de 104-5 ; la comptabilisation, `sec:decompte-tva-comptabiliser` de 104-1,
impute les acomptes par le solde du compte de décompte), l'avertissement de révocation (moins de 50 % de l'impôt, 35 % en
TDFN ; Info TVA 15) et ce qu'on ne peut plus modifier d'un acompte payé. `reconciliation-bancaire.tex`,
`sec:matching-tva` : une phrase sur la cible acompte ; `sec:annuler-rapprochement` : une phrase. Renvoi depuis
`sec:echeancier-tva`. Une ou deux figures (captures de l'AC-13 retenues) dans `docs/manual/fr/screenshots/`. Aucun PDF.

**AC-13 — Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`, jointes au Dev Agent
Record et au prompt de revue) : (a) liste avec un acompte payé, un ouvert, un en retard, un attendu non saisi ;
(b) panneau de saisie ouvert dans la page avec le refus RF sous le champ, puis la ligne enregistrée avec sa notice (date inattendue)
sous elle ; (c) acompte payé en
modification (note seule) ; (d) avertissement de révocation dans le résumé ; (e) la candidate « acompte » au
rapprochement ; (f) la confirmation d'annulation ; (g) le panneau du reste à payer sur le décompte annuel ; (h) l'écran
d'un Lecteur (aucun geste).

**AC-14 — RBAC et multi-société.** Les gestes ne s'affichent que pour `canWriteVatReturns` ; le serveur reste juge
(un `403` s'affiche par son message). L'écran ne lit que les routes de la société de l'utilisateur ; aucun identifiant
d'une autre société n'est construit côté client.

**AC-15 — Aucune route, aucune migration, aucun changement de contrat.**

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle, cité au Change Log)** : (a) formes servies par 87-5a (AC-7 à AC-10, AC-12 de sa
  fiche) relues au code, dont `vatLiability.vatInstalment` et `instalments.annualTax` ; (b) 104-5 et 104-6
  reprises : `vat-liability-label.ts` (`vatLiabilityPhrases`, `vatLiabilityTargetLabel`, `VatLiabilityRefSource`) et ses
  cinq lecteurs, lignes relues (Contexte) ; emplacement des panneaux dans `VatFilingPanel` (`:653-657`) et
  `VatFilingSection` (`:313-318`) ; `formatRfReference`, `vatReturnPaymentStatusLabel`, `vatPaymentStatusTone`,
  `vat-returns-payment-overdue-*`, `VatReturnRef`, `vatReturnRefLabel`, `vatReturnHref`, `settleVatReturnViaApi` ;
  libellé `expected` de 87-4 ;
  (c) 87-4 développée : `VatCalendarScreen.svelte` et son test, et la phrase du retard de paiement déjà extraite ou
  non (C-5b-13) ; (d) lignes citées au Contexte ; (e) tests existants qui emploient `vat_instalment` comme genre inconnu
  (`grep -rn "vat_instalment" frontend/src --include=*.test.ts`) comparés à l'inventaire des Fichiers ; compteurs
  `sitesTotal` et `CANDIDATES_ATTENDUES` relevés ; charte relue (`git show
  origin/main:_bmad-output/planning-artifacts/charte-interface.md`). (tous)
- [x] **T1 — Tests d'abord** (section « Tests prescrits ») : écrits avec le code, non constatés rouges avant lui ; rougeur établie par les mutations M-1 à M-12 (Dev Agent Record).
- [x] **T2 — Écran des acomptes** (AC-1 à AC-5).
- [x] **T3 — Rapprochement** (AC-6, AC-7).
- [x] **T4 — Décompte annuel** (AC-8, AC-9).
- [x] **T5 — Échéancier** (AC-10).
- [x] **T6 — i18n** (AC-11), `sitesTotal` recompté.
- [x] **T7 — Manuel et captures** (AC-12, AC-13).
- [x] **T8 — Mutations** (section « Mutations prescrites »).
- [x] **T9 — Gates** au dernier commit de code : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; `cargo
  fmt`/`clippy`/nextest ciblé si un catalogue i18n est lu par une garde Rust ; E2E partiel (`vat-instalments.spec.ts`,
  specs du rapprochement et des décomptes) ; E2E complet et `gate-ci` à la fin de l'epic.

## Dev Notes

### Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest, `frontend/src/lib/features/vat-instalments/`**

- **T-1** `VatInstalmentsScreen.test.ts` : rendu des trois statuts servis d'un acompte saisi (textes de
  `vatReturnPaymentStatusLabel` : « Ouvert », « En retard », « Payé ») et d'une valeur inconnue (texte et `data-status`) et de la ligne attendue (`data-status="expected"`) ; phrase d'intérêt avec
  la date **servie** (fixture dont `interestFrom` n'est pas `dueDate + 1`) ; lien d'écriture d'un acompte payé ;
  notices servies sous la ligne ; attendus non saisis grisés ; résumé avec et sans décompte déposé ; révocation ;
  année non annuelle (avis, saisie offerte) ; Lecteur sans aucun bouton ; `highlight` ; liste vide (`EmptyState`, bouton
  pour un rôle d'écriture seulement) ; lien d'écriture libellé par la clé `vat-returns-payment-entry-link`.
- **T-2** `VatInstalmentPanel.test.ts` (panneau dans la page, aucune fenêtre ; un seul à la fois ; Échap le ferme ; ouvrir un autre panneau ou changer d'année sur une saisie non enregistrée → confirmation ; sur les seules valeurs proposées → aucune, C-5b-11) : corps exact du `POST` (« 1'500.50 » → `"1500.50"`, RF rognée telle quelle,
  note vide → absente ou `null`) ; date proposée = `expected` de la séquence ; « 1.234 » → problème sous le champ,
  bouton désactivé ; `VAT_RF_REFERENCE_INVALID` sous le champ RF ; `VAT_INSTALMENT_SEQUENCE_TAKEN` sous la séquence ;
  modification d'un acompte payé : le corps porte `dueDate`, `amount` et `rfReference` **égaux aux chaînes servies**
  (fixture dont les champs du formulaire, s'ils étaient relus, différeraient), la note nouvelle et `version` ; conflit
  de version → relecture ; issue inconnue → relecture et phrase ; « (facultatif) » sur RF et note seulement ; bouton
  « Enregistrement… » désactivé pendant l'envoi ; ligne enregistrée mise en évidence après le succès.
- **T-3** `VatInstalmentDeleteDialog.test.ts` : corps `{ version }`, `204` → relecture ; absent sur une ligne payée.
- **T-4** `vat-instalments.api.test.ts` : URL et méthodes, `{ retry: false }` sur les gestes.
- **T-5** `vat-instalments-labels.test.ts` : `vatInstalmentRefLabel` (année, séquence, échéance suisse, « 2027 n° 2 —
  échéance 30.08.2027 ») ; aucun
  libellé de statut défini dans le dossier (les statuts passent par `vatReturnPaymentStatusLabel` de l'Epic 104, et
  `expected` par 87-4).
- **T-6** `VatInstalmentsSummary.test.ts` : rendu avec `instalments` et masqué sans ; reste négatif → « à recevoir » ;
  notice de révocation ; lien vers `/vat/instalments?year=` ; phrase du montant calculé du panneau *Paiement* ;
  `annualTax` absent → ligne omise.

**Vitest, rapprochement** (`lib/features/reconciliation/`)

- **T-7** `ReconciliationProposals` : candidate `vat_liability` cible `vat_instalment` → ligne « Paiement de l'acompte
  TVA … » (et non « du décompte »), lien `/vat/instalments?year=…&highlight=…` (lu de `ph.href`), montant, variante de
  la phrase d'écart (`over` et `under`), `data-target-kind="vat_instalment"` et `data-target-id`, aucun attribut neuf ;
  corps d'*Accepter* exact ; bilan « Acompte TVA 2027 n° 2 — … : paiement rapproché. » (référence relue de la candidate
  par `sameVatLiabilityTarget`, `vatInstalment` compris — mutation M-11) ; candidate acompte **sans** `vatInstalment` →
  ligne « Paiement de l'acompte TVA n° 7 », sans lien (L-1 de la passe ciblée) ; cible décompte inchangée (lien
  `/vat?returnId=` par `href`). **Tests existants modifiés, déclarés** : les fixtures de 104-6 qui emploient
  `vat_instalment` comme **genre inconnu** (`ReconciliationProposals.test.ts:3026` et `:3033`, `:3157` avec `:3168`,
  `:3177`, `:3184`) passent à un genre réellement inconnu, `'vat_future'` (assertions « cible « vat_future » n° 7 ») ; les
  cas `vat_instalment` sont des tests neufs.
- **T-8** `vat-liability-label.test.ts` (le test de 104-6, complété et non réécrit) : `vatLiabilityTargetLabel` bras
  `vat_instalment` → `vatInstalmentRefLabel` (`vatInstalment` absent → « n° { $id } ») ; `vatLiabilityPhrases` bras
  `vat_instalment` : chacune des huit sorties (dont `href` : `/vat/instalments?year=2027&highlight=7`, `null` sans
  `vatInstalment`) ; `direction = refund` sur une cible acompte → phrases neutres, `cancelConfirm`/`cancelDone` `null` ;
  `sameVatLiabilityTarget` (même genre et même id → vrai ; même id, autre genre → faux) ; bras `vat_return` (`href` =
  `vatReturnHref(id)`) et inconnu (`href: null`, phrase neutre, jamais celle d'un décompte). **Modification déclarée** :
  le test de 104-6 prend `vat_instalment` comme genre inconnu (`vat-liability-label.test.ts:17`, `inconnu = { target:
  { kind: 'vat_instalment', id: 7 } }`, assertions `:86-87` « cible « vat_instalment » n° 7 ») : la fixture passe à
  `'vat_future'`, ses assertions suivent, rien d'autre ne change ; aucun test ne lit `linksToVatReturn` (relevé : aucun
  site), le renommage en `href` ne touche donc que le module et `ReconciliationProposals.svelte`. **Garde du `switch`
  unique**, définie : un test de lecture des sources parcourt `lib/features/reconciliation/` (fichiers `.ts` et
  `.svelte`, hors `*.test.ts` et hors `vat-liability-label.ts`) et y compte (a) tout `switch` dont l'expression lit
  **`target.kind`** (motif `switch\s*\([^)]*target\.kind` ; un `switch` sur un autre `.kind`, tel `switch (gesture.kind)`
  de `ReconciliationProposals.svelte:545`, n'est pas compté, cas témoin écrit au test), (b) tout `case '<littéral>'` d'un genre de cible (`vat_return`, `vat_instalment`), (c) toute comparaison
  `===`/`!==` dont un côté est `target.kind` (littéral ou non : l'égalité d'identité passe par
  `sameVatLiabilityTarget`) ; l'attribut `data-target-kind={….target.kind}` n'est pas une comparaison et n'est pas compté ;
  le total vaut zéro (mutation M-10). Relevé à la tête `4fc4d376f` (hors tests et hors module) : (a) et (b) rendent
  zéro ; (c) rend la seule comparaison du bilan, `ReconciliationProposals.svelte:750`, que cette story remplace par
  `sameVatLiabilityTarget` (AC-6) — la garde vaut donc zéro après la story, sans autre exclusion.
- **T-9** `failed-proposal-label.test.ts` : les deux codes neufs libellés ; `VAT_LIABILITY_NO_LONGER_MATCHES` avec
  `details.target.kind = "vat_instalment"` rend la phrase de l'acompte, sans « décompte » ; compte des codes recompté.
  **Modification déclarée** : la fixture de genre inconnu `failed-proposal-label.test.ts:204` passe à `'vat_future'`.
- **T-10** `CancelReconciliationDialog` et `reconciliation-cancel` : phrase de la cible acompte (`cancelConfirm`, date et
  exercice) ; toast (`cancelDone`). **Modification déclarée** : les fixtures de genre inconnu
  `CancelReconciliationDialog.test.ts:630` et `reconciliation-cancel.test.ts:230` passent à `'vat_future'` (le cas
  « inconnu » reste éprouvé), les cas `vat_instalment` sont neufs.

**Vitest, décompte et échéancier**

- **T-11** `VatFilingPanel` et `VatFilingSection` (vue d'une version passée) : le panneau des acomptes monté pour un
  détail portant `instalments`, absent sinon ; les panneaux de 104-5 inchangés (leurs tests verts).
- **T-12** `VatCalendarScreen` (87-4, T-30 complété) : lien « Saisir les acomptes » (`legal`) et lien par ligne
  (`recorded`, `highlight`).

**E2E, `frontend/tests/e2e/vat-instalments.spec.ts`** (cinq parcours, T-20 à T-24 ; montage par l'API : année annuelle effective réglée,
inscription, compte de décompte, compte bancaire lié au grand livre ; chaque parcours ouvre l'écran avec `?year=` explicite — l'année par défaut vient de l'horloge du navigateur, non de celle du serveur ; échéances choisies **après** la date du jour
du serveur pour les statuts « Ouvert » attendus, et une échéance passée pour « En retard » — le statut se lit,
l'E2E ne dépend pas de la date du run)

- **T-20** saisir trois acomptes par l'écran (le troisième avec une RF invalide d'abord : message sous le champ, puis
  corrigée) ; la liste les montre « Ouvert » ; modifier le montant du deuxième ; supprimer le troisième.
- **T-21** paiement : un relevé saisi à la main (débit égal au premier acompte, RF dans la référence) → la candidate
  « Acompte TVA … n° 1 » au rapprochement ; *Accepter* → l'écran des acomptes dit « Payé » et le lien d'écriture mène
  à l'écriture banque ↔ compte de décompte ; la suppression n'est plus offerte ; annuler le rapprochement → « Ouvert ».
- **T-22** décompte annuel : dépôt de l'initial (aide de montage existante) → le panneau des acomptes montre le reste
  à payer et le lien « Gérer les acomptes ».
- **T-23** échéancier : le lien « Saisir les acomptes » ouvre l'écran à la bonne année.
- **T-24** Lecteur : l'écran s'affiche sans aucun geste.
Captures de l'AC-13 prises au passage.

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** l'écran calcule le statut « En retard » ou `interestFrom` depuis `dueDate` au lieu de lire la valeur servie
  → T-1.
- **M-2** le panneau relit `amount`, `dueDate` ou `rfReference` d'un champ du formulaire (au lieu des chaînes
  servies) pour un acompte payé → T-2 ; le panneau omet `dueDate`/`amount`/`rfReference` du corps d'un acompte payé → T-2.
- **M-8** la saisie s'ouvre dans une fenêtre modale au lieu du panneau de la page → T-2, T-20.
- **M-3** *Supprimer* offert sur une ligne payée → T-3, T-21.
- **M-4** `canWriteVatReturns` remplacé par un test de rôle recopié qui oublie le Comptable → T-1 (Comptable voit les
  gestes).
- **M-5** le bras `vat_instalment` absent, ou un bras par défaut qui libelle tout comme un décompte → T-8, T-7.
- **M-7** le lien de la candidate « acompte » pointe vers `/vat?returnId=<id>` (ou `href` rendu `vatReturnHref` pour toute
  cible) → T-7, T-8.
- **M-10** un `switch` sur `target.kind` écrit dans `ReconciliationProposals.svelte` (ou un autre lecteur) au lieu du bras
  de `vatLiabilityPhrases`, ou la comparaison de `:750` rétablie en ligne → T-8.
- **M-11** l'objet du bilan (`ReconciliationProposals.svelte:754`) construit sans `vatInstalment` → T-7 (bilan « n° 7 »).
- **M-6** le panneau des acomptes monté sans condition → T-11.
- **M-9** le remplacement du panneau écrase une saisie non enregistrée sans confirmation, ou demande confirmation sur les
  seules valeurs proposées → T-2.

### Inventaire

La story n'écrit aucune donnée par un chemin neuf : tous ses gestes passent par les routes de 87-5a et du
rapprochement (104-4). L'inventaire utile est celui des **branches par genre de cible** à l'écran : après la story,
`grep -rn "target.kind\|'vat_return'\|\"vat_return\"\|'vat_instalment'" frontend/src/lib/features/reconciliation`
ne rend, hors tests, que `vat-liability-label.ts` (ses **deux** `switch`, celui de `vatLiabilityPhrases` et celui de
`vatLiabilityTargetLabel`, la lecture `v?.target.kind` du bras neutre et `sameVatLiabilityTarget`) et l'attribut
`data-target-kind` de `ReconciliationProposals.svelte:1044` (attribut de test, non une comparaison) ; à la tête relue, il
rend aussi `ReconciliationProposals.svelte:750` (égalité d'identité), que cette story remplace par
`sameVatLiabilityTarget` (AC-6) ; tout autre site est nommé au Change Log avec sa raison
(relevé à l'étape 0, recompté à la fin ; T-8 en fait une garde). Second relevé, clos de même :
`grep -rn "vatReturnRefLabel(\|vatReturnHref(" frontend/src` — chaque appel reçoit soit une cible passée par
`vat-liability-label.ts` (le bras `vat_return`), soit une référence qui ne peut être qu'un décompte, gardée, raison écrite :
bandeau `vatSettlement` de la fiche d'écriture (`routes/(app)/journal-entries/[id]/+page.svelte:887`, `:893`), gel
`vatFreeze` de la même fiche (`:785`, le décompte qui gèle l'écriture), `open-items.ts:132` (document de genre décompte),
`VatConcordanceSection.svelte:283` (lien de comptabilisation) et `:339-340` (écart `settledVatReturn`), lien
« Comptabiliser le décompte » `ReconciliationProposals.svelte:1101` ; le site `:1049` (lien de la ligne proposée)
disparaît au profit de `ph.href` (AC-6) ; `vatLiabilityTargetLabel` et `vatLiabilityPhrases`
restent **définis une fois**, par 104-6 (cette story n'y ajoute que le bras `vat_instalment`).

### Charte d'interface (écran neuf, `charte-interface.md` § 14)

Règles exercées par l'écran des acomptes, vérifiées par la revue de code :
- **EP1-EP2** : `PageHeader` (titre « Acomptes TVA », action *Saisir un acompte* pour un rôle d'écriture) ; **EP3**
  (titre = entrée du menu) : **dérogation** — l'écran n'a pas d'entrée de menu (C-5b-1) ; le titre de l'onglet
  « Acomptes TVA — Kesh » et les liens qui y mènent (échéancier, panneau du décompte annuel) portent le même mot,
  « Acomptes TVA », et la garde `titres-d-onglet.test.ts` reçoit la page ;
- **TE5** : `VatInstalmentPanel` monté par le composant commun `PagePanel` (`lib/components/ui/page-panel`), dans le
  flux, 48 rem au plus, un seul ouvert, Échap ferme sans enregistrer (AC-5) ;
- **TA5** : liste vide par `EmptyState` (AC-3) ; **StatusBadge** et montants par le formatage commun (AC-3) ;
- **FO2** : RF et note marquées « (facultatif) » (AC-5) ;
- **BO6** : bouton désactivé, « Enregistrement… » pendant l'envoi (AC-5) ;
- **NA7** : après un enregistrement dans le panneau, retour à la liste, ligne mise en évidence ; une création n'ouvre
  pas de fiche, l'acompte n'en a pas (écart motivé, C-5b-10) ;
- la suppression et la confirmation d'abandon restent des dialogues de confirmation (C-5b-10, C-5b-11) ;
- **FO11** (revue de code P1, M-1) : la garde commune `guardUnsavedChanges` couvre le panneau — menu, liens,
  *Retour*/*Suivant* et changement de `?year=` passent par `UnsavedChangesDialog` ; la confirmation propre ne sert
  plus qu'au remplacement du panneau, qui ne navigue pas ;
- **FO6** : l'échéance se saisit dans `DateInput` (forme suisse `30.08.2027`, valeur `AAAA-MM-JJ`), lue à la sortie
  du champ, à Entrée et à l'envoi ; un texte illisible est refusé à l'envoi sous le champ (`common-err-date-format`) et
  compte comme saisie non enregistrée. *(La dérogation provisoire de la revue de code P1, M-2 — champ de date natif
  faute de `DateInput` sur la branche — est **levée** le 2026-12-21, à la reprise de l'Epic 85 finale, #1897.)*
- **D1** : le numéro et l'année se choisissent dans `NativeSelect` (reprise de l'Epic 85, 2026-12-21).

**Écrans touchés** (rapprochement, décompte déposé, échéancier) : la story n'y ajoute qu'un bras, un composant monté
ou un lien, sans changer leur forme ; ils ne sont pas mis en entier sur la charte ici. **Écarts laissés** : ceux que ces
écrans portaient avant la story, inchangés — l'issue qui les tient est à ouvrir par l'orchestrateur à l'étape 0 si
aucune ne les tient déjà (aucun accès à GitHub pour cette fiche).

### Fichiers

- Neufs : `frontend/src/routes/(app)/vat/instalments/{+page.svelte, +page.ts}`,
  `frontend/src/lib/features/vat-instalments/*` (types, API, libellés, écran, panneau de saisie, dialogue de suppression, résumé, tests),
  `frontend/tests/e2e/vat-instalments.spec.ts`, une ou deux figures sous `docs/manual/fr/screenshots/`.
- Modifiés : `frontend/src/lib/features/reconciliation/{ReconciliationProposals.svelte, CancelReconciliationDialog.svelte,
  failed-proposal-label.ts, vat-liability-label.ts}` et leurs tests (`vatLiabilityPhrases` et `vatLiabilityTargetLabel` de
  104-6 : un bras de plus, `linksToVatReturn` → `href`, `sameVatLiabilityTarget`, `phrasesNeutres` extraite, tests
  complétés ; **tests existants modifiés** : les six fixtures de genre inconnu `vat_instalment` (douze lignes,
  recomptées par `grep -rn "vat_instalment" frontend/src --include=*.test.ts`) passées à `'vat_future'` —
  `vat-liability-label.test.ts:17` (assertions `:86-87`), `ReconciliationProposals.test.ts:3026`, `:3157` (corps et
  assertions `:3033`, `:3168`, `:3177`, `:3184`), `failed-proposal-label.test.ts:204`, `CancelReconciliationDialog.test.ts:630`,
  `reconciliation-cancel.test.ts:230`) ; `vatReturnRefLabel` **inchangé**,
  `frontend/src/lib/features/reconciliation/{reconciliation.types.ts, reconciliation-cancel.ts}`,
  `frontend/src/lib/features/vat-returns/{VatFilingPanel.svelte, VatFilingSection.svelte, vat-returns.types.ts,
  vat-returns.test-helper.ts}` (et leurs tests),
  `frontend/src/lib/features/vat-calendar/VatCalendarScreen.svelte` (+ test), `crates/kesh-i18n/locales/*/messages.ftl`,
  `frontend/src/lib/shared/{i18n-keys.test.ts, i18n-libelle-en-dur.test.ts}` (compteurs recomptés),
  `frontend/src/lib/features/vat-returns/{vat-returns-labels.ts, VatReturnPaymentPanel.svelte}` (phrase du retard extraite
  si 87-4 ne l'a pas fait, C-5b-13), `docs/manual/fr/chapitres/utilisateur/{rapports-comptables.tex,
  reconciliation-bancaire.tex}`.
- Aucune migration, aucune route, aucun PDF, pas de `CHANGELOG.md`.

### Dérogation à la règle de splitting

Non requise : frontend, catalogues i18n et manuel (trois modules). Les écrans touchés sont quatre (acomptes,
rapprochement, décompte, échéancier), mais chacun par une branche ou un composant monté, sans règle métier neuve.

### References

- Conception : § 0 (principe 6), **§ 6.3** ; `droit-tva.md` § 3.2, § 6.
- Fichier d'epic : principe 7, noms partagés, ligne 87-5b, interfaces de l'Epic 104 (« écran du décompte (104-5) où
  s'affiche le reste à payer »).
- Registre : Q-0-4. Fiches 104-5 (C-5-2, C-5-4, C-5-5, C-5-6, l. 516, l. 670), 104-6 (D-4, limite Epic 87).
- `CLAUDE.md` : § Recette visuelle, § E2E (le seul test qui vérifie la frontière HTTP), § Le prompt d'une passe doit
  nommer le manuel.

## Dépendances (ce que la fiche attend, à recontrôler par la validation et à l'étape 0)

- **D-5a — 87-5a (fiche sœur)** : (a) `GET /api/v1/vat-instalments?year=` à la forme de son AC-7 (`today` — non lu —, `setting`,
  `expected`, `instalments[]` avec `status`, `interestFrom`, `paymentEntryId`, `version`, `notices` ; `summary` ;
  `notices`) ; (b) `POST`, `PUT` (`{ version, dueDate, amount, rfReference?, note? }`), `DELETE` (`{ version }`) et
  leurs refus (`400 VALIDATION_ERROR`, `400 VAT_RF_REFERENCE_INVALID`, `404 VAT_INSTALMENT_NOT_FOUND`, `409
  VAT_INSTALMENT_PAID`, `409 VAT_INSTALMENT_SEQUENCE_TAKEN`, `409 OPTIMISTIC_LOCK_CONFLICT`) ; note seule modifiable
  sur un acompte payé — le `PUT` d'un acompte payé porte toujours `dueDate` et `amount` (inchangés) ; (c) champ
  `instalments` du détail `GET /vat-returns/{id}` (AC-10), non `null` aussi pour l'initiale remplacée, **avec
  `annualTax`** (l'impôt de l'initiale, comme `summary.annualTax` de la liste — écrit à 87-5a AC-10, à recontrôler au code à l'étape 0) ; (d) candidate `vatLiability.target = { kind: "vat_instalment", id }` et `vatLiability.vatInstalment: { year,
  sequence, dueDate }` (frère de `vatLiability.vatReturn`, `null`) ; vue et réponse d'annulation de même ; codes
  `VAT_INSTALMENT_NOT_FOUND` (`details: null`) et `VAT_INSTALMENT_PAID` (`details { vatInstalmentId, paymentEntryId
  }`) dans `failed[]` ; (e) `GET /vat-calendar` en `source: "recorded"` avec `instalmentId`.
- **D-4 — 87-4 (fiche sœur)** : `VatCalendarScreen.svelte` et la section des acomptes (phrase des échéances légales
  sans lien, prête à recevoir le lien) ; le libellé du statut `expected` (`vat-calendar-labels.ts`, seul statut
  d'acompte neuf de 87-4) ; pour `open`, `paid`, `overdue` et la phrase du retard, 87-4 réemploie elle-même ceux de
  l'Epic 104 (87-4 AC-14 (3), C-4-24), et cet écran aussi (C-5b-5).
- **D-4b — Epic 104** : (a) 104-5 : `VatFilingPanel.svelte`, `VatFilingSection.svelte` (vue d'une version
  passée) et l'emplacement de ses panneaux (après `<!-- 84-6b : pièces -->`), où monter le panneau des acomptes
  **hors** de ses panneaux ; `vatReturnPayablePhrase`, `formatRfReference`, les champs de paiement du détail ; (b)
  104-6 : la branche `vat_liability` de `ReconciliationProposals.svelte`, son corps d'acceptation (forme de 104-4
  AC-7, `target`), le bilan d'`accepted[]`, `VatReturnRef` et `vatReturnRefLabel` (**inchangés**), et le module
  `vat-liability-label.ts` (**`vatLiabilityPhrases`**, `vatLiabilityTargetLabel`, `VatLiabilityRefSource` ; registre
  C-0-14, C-6-14) — cette story y ajoute le bras `vat_instalment` et généralise le lien (`href`) ; la confirmation
  d'annulation et son toast, `failed-proposal-label.ts` et son compte, qui lisent ses phrases ; `sec:matching-tva` et `sec:annuler-rapprochement` du manuel ;
  (c) 104-5 : `sec:decompte-tva-payer` (104-1 : `sec:decompte-tva-comptabiliser`) ; aide E2E de dépôt et
  `settleVatReturnViaApi`. Si un nom diffère à la reprise, la fiche se réaligne à l'étape 0 et l'écrit au Change Log.
- **D-84 — Epic 84** : lien `/vat?returnId=` (84-4b), `VatFilingSection`, aides E2E de dépôt (`vat-returns.spec.ts`).
- **D-83, D-85, D-86, D-88** : aucune attente propre à l'écran (la méthode TDFN n'agit que par `expected` et les
  notices servies).

## Notes de version

- **Acomptes de TVA à l'écran** (*Échéancier TVA → Acomptes*, ou depuis le décompte annuel) : liste des acomptes de
  l'année avec leur statut (attendu, ouvert, en retard, payé) et le lien vers l'écriture de paiement ; saisie,
  modification et suppression d'un acompte non payé ; paiement proposé au rapprochement bancaire ; reste à payer et
  avertissement de révocation sur le décompte annuel.

## Choix autonomes et questions produit

### Choix

- **C-5b-1** — **Pas d'entrée de menu** pour les acomptes : l'échéancier (menu de 87-4) et le décompte annuel y mènent ;
  le menu *Mensuel* reste court. Alternative : une entrée « Acomptes TVA » (visible aussi pour les sociétés sans
  décompte annuel, sans objet pour elles).
- **C-5b-2** — **Condition d'écriture** : `canWriteVatReturns` réemployée (même rôle que le dépôt, C-5a-8), aucune
  seconde règle de rôle.
- **C-5b-3** — **Attendus non saisis affichés** avec *Saisir* pré-rempli (séquence et date légale) : la saisie suit le
  calendrier légal, l'utilisateur confirme le montant facturé.
- **C-5b-4** — **Le module `vat-liability-label.ts` appartient à 104-6** (registre C-0-14 ; règle du module : un seul
  `switch` sur `target.kind`, `vatLiabilityPhrases`). Cette story **n'écrit ni fichier ni fonction de libellé de cible** :
  elle ajoute le `case 'vat_instalment'` à `vatLiabilityPhrases` et à `vatLiabilityTargetLabel` (`vatInstalmentRefLabel`,
  `vat-instalments-labels.ts`), laisse intacts les bras `vat_return` et inconnu (le `default` extrait en `phrasesNeutres`,
  sans changer ses phrases), et complète le test de 104-6 au lieu de le réécrire — seule modification des tests
  existants : les fixtures qui prenaient `vat_instalment` comme genre inconnu passent à `'vat_future'` (inventaire aux
  Fichiers), puisque ce genre devient connu. Les lecteurs (ligne, bilan, refus, annulation, toast) ne choisissent rien par cible. *(Étape 0 : la rédaction
  d'origine plaçait des `switch` sur `target.kind` dans `ReconciliationProposals`, `CancelReconciliationDialog`,
  `failed-proposal-label.ts` et le toast, contre la règle du module.)*
- **C-5b-5** — **Libellés de statut et phrase du retard communs** avec l'Epic 104 (`vatReturnPaymentStatusLabel`,
  `vatPaymentStatusTone`, `vat-returns-payment-overdue-payment`), comme l'échéancier (87-4) ; seul `expected` (87-4) est
  propre aux acomptes ; les lignes attendues non saisies portent la catégorie `expected` et son libellé.
- **C-5b-6** — **Panneau des acomptes hors des panneaux de 104-5**, monté seulement si le serveur sert
  `instalments` ; aucun test de périodicité côté client.
- **C-5b-7** — **Référence RF** affichée par `formatRfReference` de 104-5 (groupes de quatre, réemployée, aucune
  seconde définition), valeur entière en `data-value`, envoyée inchangée ; aucun contrôle côté client (patron
  104-5 C-5-5).
- **C-5b-8** — **Année par défaut de l'écran** : celle de `todayInZurich()`, pour choisir l'année à lire seulement ;
  les statuts et dates restent servis. Motif : `GET /vat-instalments` et `GET /vat-calendar` exigent `year` ; `today`, que la
  liste sert (87-5a C-5a-15), ne vient qu'avec elle, si bien qu'une lecture de plus pour connaître l'année n'apporterait rien
  (l'écran ne lit pas `today`). Le jour exact de
  Zurich ne change que l'année proposée le 31 décembre ou le 1er janvier, que le sélecteur corrige.
- **C-5b-9** — **Modifier la note d'un acompte payé** : le corps du `PUT` reste complet, `dueDate`, `amount` et
  `rfReference` recopiés des chaînes servies (87-5a AC-9 : corps requis, valeurs identiques admises, changement refusé
  en `409 VAT_INSTALMENT_PAID`) ; aucune route ni forme neuve demandée à 87-5a.

- **C-5b-10** — **Saisie dans un panneau de la page** (règle d'interface du 2026-12-10, registre C-0-16) : le formulaire
  d'un acompte compte cinq champs (séquence, échéance, montant, référence RF, note) ; il s'ouvre dans un panneau inséré
  dans l'écran, non dans une fenêtre. La suppression, simple confirmation, reste un dialogue
  (`VatInstalmentDeleteDialog`). L'écran n'a pas de fiche à historique : pas de page propre par acompte.

- **C-5b-11** — **Remplacement d'un panneau ouvert** (règle d'interface du 2026-12-10, C-0-16) : ouvrir *Saisir* ou *Modifier* sur une autre ligne remplace le panneau courant ; si celui-ci porte une saisie non enregistrée, une confirmation simple (dialogue, `VatInstalmentDeleteDialog`-patron) demande d'abandonner la saisie avant de remplacer, sinon le remplacement est immédiat ; la même règle vaut pour le changement d'année. La confirmation est une seconde
  utilisation du patron de `VatInstalmentDeleteDialog` (primitive `lib/components/ui/dialog`), sans composant de plus
  que son texte. Alternative écartée : griser les autres gestes tant qu'un panneau est ouvert, qui gêne la lecture du tableau.

- **C-5b-12** — **Le lien de la référence d'une cible se lit dans les phrases** : `linksToVatReturn: boolean` devient
  `href: string | null` dans `VatLiabilityPhrases`, rendu par le `switch` unique (décompte : `vatReturnHref` ; acompte :
  l'écran des acomptes à l'année de l'acompte, `highlight` ; inconnu : aucun). Alternative : un second booléen
  `linksToVatInstalment` et un `if` de plus dans `ReconciliationProposals` (second choix par cible hors du module).

- **C-5b-13** — **La phrase du retard de paiement devient une fonction** (`vatPaymentOverduePhrase(direction: string |
  null, dueDate: string | null, interestFrom: string | null): string`, `vat-returns-labels.ts` ; autre valeur ou `null`
  → variante neutre, AC-3) appelée par le panneau *Paiement* de l'Epic 104, l'échéancier (87-4) et l'écran
  des acomptes, au lieu de trois recopies de la clé, du repli et des arguments ; extraite par 87-4 si elle l'a déjà fait,
  sinon par cette story (étape 0). Alternative : réemployer la seule clé et recopier le repli (« aucune seconde copie »
  ne tiendrait que pour la clé).

### Questions produit

- **Q-5b-1** — **Saisie d'un acompte hors année annuelle** : offerte, avec l'avis d'information (C-5a-1 ; l'AFC peut
  facturer autrement). À confirmer.
- **Q-5b-2** — **Faut-il proposer de saisir les trois acomptes d'un coup** (montants égaux, un quart de l'impôt de
  l'année précédente) ? Tranché **non** : l'AFC fixe les montants, Kesh ne les devine pas (principe 6) ; *Saisir*
  pré-remplit seulement séquence et date.

## Dev Agent Record

### Agent Model Used

Modèle A (agent de développement), mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-87/e875b/` : `vitest-recon.log`, `vitest-instal.log`,
`vitest-i18n.log`, `check.log`, `mutations.log`, `page-test.log`, `e2e-1` à `e2e-3`, `fmt.log`, `final.log`
(nextest complète), `final/front-*.log` (`front.sh`), `e2e-final/`. Captures (thème clair, AC-13) :
`kesh-gate-logs/epic-tva/epic-87/87-5b/captures/`.

### Completion Notes List

**Ce qui est livré.**
- Écran `/vat/instalments` (AC-1 à AC-5) : `VatInstalmentsScreen`, `VatInstalmentPanel` (panneau de la page par
  `PagePanel`), `VatInstalmentDeleteDialog` (suppression, et variante « abandonner la saisie » de C-5b-11), types,
  client, libellés, fixtures de test ; page de route et `+page.ts`. Statuts, dates, intérêt, reste et révocation
  servis, jamais calculés ; phrase du retard par `vatPaymentOverduePhrase('payment', dueDate, interestFrom)`.
- Rapprochement (AC-6, AC-7) : bras `vat_instalment` de `vatLiabilityPhrases` et de `vatLiabilityTargetLabel`,
  `linksToVatReturn` devenu `href`, `phrasesNeutres` extraite du `default`, `sameVatLiabilityTarget` (comparaison
  du bilan remplacée, objet du bilan complété de `vatInstalment`), deux refus libellés dans
  `failed-proposal-label.ts` (78 codes, test à 77), garde de lecture des sources « aucun choix par `target.kind`
  hors du module ».
- Décompte annuel (AC-8, AC-9) : `VatInstalmentsSummary`, monté après les panneaux de 104-5 sous le repère
  `<!-- 87-5b : acomptes -->` dans `VatFilingPanel` et dans la vue d'une version passée de `VatFilingSection`,
  seulement si `instalments` est servi ; `VatReturnDetail.instalments`, `vatInstalment` dans
  `VatLiabilityCandidate` et `VatLiabilityView`.
- Échéancier (AC-10) : prop `canWriteInstalments` (passée par la page de l'échéancier, `canWriteVatReturns`),
  lien « Saisir les acomptes » / « Voir les acomptes » en `legal`, lien par ligne en `recorded`.
- i18n (AC-11) : bloc `# Story 87-5b`, 65 clés par locale ; `sitesTotal` 5568 → **5643** et
  `CANDIDATES_ATTENDUES` 255 → **257** (`conforme` 228 → 230, `ecartee` 27), relevés par les gardes.
- Manuel FR (AC-12) : `sec:acomptes-tva` (neuf), renvoi depuis `sec:echeancier-tva`, phrases dans
  `sec:matching-tva` et `sec:annuler-rapprochement` ; deux figures `tva-acomptes.png`, `tva-acomptes-decompte.png`.
  Aucun PDF.

**Gates (réellement exécutés).**
- Vitest ciblé (rapprochement, 5 fichiers) : 407 passés ; (acomptes, échéancier, décomptes, 13 fichiers) : 154
  passés ; page des acomptes : 3 passés.
- Au dernier commit de code (`e62be75c8`) : `cargo fmt --check` vert ; **nextest complète** (`place.sh 2
  nextest.sh 5b final`, base dev4) : **9441 passés, 32 ignorés** ; **`front.sh 5b final`** : `check` 0 erreur
  (31 avertissements, tous antérieurs), `lint-i18n-ownership` vert, `test:unit` **9709 passés (548 fichiers)**,
  `build` vert ; **E2E partiel** (`vat-instalments`, `reconciliation-vat-liability`, `vat-calendar`,
  `vat-returns`, `vat-return-settlement`, `reconciliation-cancel`) : **13 passés**.
- `cargo clippy` non lancé : la story ne touche aucun fichier Rust (catalogues `.ftl` seulement, lus par la
  nextest complète).

**Mutations prescrites, jouées (`mutations.log`, `page-test.log`), chacune rouge puis code rétabli** :
M-1 (intérêt recalculé depuis l'échéance) 1 rouge ; M-2 (montant relu d'un champ) 1 rouge, (champs omis du corps)
2 rouges ; M-3 (*Supprimer* sur une ligne payée) 1 rouge ; M-4 (test de rôle recopié, Admin seul, dans la page)
1 rouge (`instalments-page.test.ts`) ; M-5 (bras absent) 8 rouges ; M-6 (panneau monté sans condition) 1 rouge ;
M-7 (lien `vatReturnHref` pour l'acompte) 3 rouges ; M-8 (fenêtre au lieu du panneau) 2 rouges ; M-9 (remplacement
sans confirmation) 2 rouges, (confirmation sur les seules valeurs proposées) 1 rouge ; M-10 (comparaison en ligne
rétablie) 1 rouge (garde) ; M-11 (bilan sans `vatInstalment`) 1 rouge.

**Écarts et choix de développement** (choix sans effet produit, à reporter au registre par l'orchestrateur) :
- **C-5b-14** — `apiClient.put` et `apiClient.delete` acceptent désormais `call?: CallOptions`, comme `post`, pour
  que les gestes passent `{ retry: false }` (AC-1, T-4). Une méthode non idempotente n'était déjà jamais rejouée :
  aucun changement de comportement.
- **C-5b-15** — la clé `vat-returns-payment-entry-link` est lue par une fonction `vatPaymentEntryLinkLabel()` de
  `vat-returns-labels.ts`, appelée par le panneau *Paiement* et par l'écran : la garde de propriété des clés
  (`lint-i18n-ownership`) refuse qu'un fichier de `vat-instalments/` lise une clé `vat-returns-*`.
- **C-5b-16** — la confirmation d'abandon d'une saisie (C-5b-11) est la variante `mode: 'abandon'` du composant
  `VatInstalmentDeleteDialog`, sans composant de plus. *(Réduite à la revue de code P1, M-1 : elle ne sert plus
  qu'au remplacement du panneau ; le changement d'année et toute navigation passent par la garde commune.)*
- **C-5b-17** — la cellule RF du tableau porte `data-testid="vat-instalment-rf-cell"` (le champ du panneau garde
  `vat-instalment-rf`) : les deux coexistent quand le panneau est ouvert au-dessus de la liste.
- Signature de `vatPaymentOverduePhrase` : 87-4 l'a déjà extraite, typée `'payment' | 'refund' | null` (et non
  `string | null`) ; l'écran passe la constante `'payment'`.
- Capture (a) : trois séquences seulement, si bien qu'une même liste ne montre pas à la fois payé, ouvert, en retard
  **et** attendu ; l'attendu est sur la capture `a0-attendus-non-saisis`.
- La notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` de la candidate (`vatLiability.notices`, 87-5a) n'est pas affichée
  sur la ligne du rapprochement (la fiche ne la prévoit pas) ; elle l'est sous la ligne de l'acompte payé.
- Consigne du décideur (gels) : aucun site de la story ne lève ni ne lit `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`
  ni `VAT_RATE_FROZEN` ; l'écran n'écrit rien qui dépende d'une période déposée figée.
- Règles de l'Epic 110 : la story n'ajoute ni lecture d'export ni écrivain d'audit (aucun code serveur).
- `docs/api-external.md` inchangé : aucun changement de contrat (AC-15).
- ⚠️ Le premier commit porte par erreur `refs #465` (issue de l'Epic 110, sans rapport) ; il ne la ferme pas.

### File List

Neufs :
- `frontend/src/lib/features/vat-instalments/` : `vat-instalments.types.ts`, `vat-instalments.api.ts`,
  `vat-instalments-labels.ts`, `VatInstalmentsScreen.svelte`, `VatInstalmentPanel.svelte`,
  `VatInstalmentDeleteDialog.svelte`, `VatInstalmentsSummary.svelte`, `vat-instalments.test-helper.ts`, et les tests
  `VatInstalmentsScreen.test.ts`, `VatInstalmentPanel.test.ts`, `VatInstalmentDeleteDialog.test.ts`,
  `vat-instalments.api.test.ts`, `vat-instalments-labels.test.ts`, `VatInstalmentsSummary.test.ts`
- `frontend/src/routes/(app)/vat/instalments/+page.svelte`, `+page.ts`, `instalments-page.test.ts`
- `frontend/tests/e2e/vat-instalments.spec.ts`
- `docs/manual/fr/screenshots/tva-acomptes.png`, `tva-acomptes-decompte.png`

Modifiés :
- `frontend/src/lib/features/reconciliation/` : `vat-liability-label.ts`, `ReconciliationProposals.svelte`,
  `failed-proposal-label.ts`, `reconciliation.types.ts` ; tests `vat-liability-label.test.ts`,
  `ReconciliationProposals.test.ts`, `failed-proposal-label.test.ts`, `CancelReconciliationDialog.test.ts`,
  `reconciliation-cancel.test.ts` (six fixtures de genre inconnu passées à `'vat_future'`)
- `frontend/src/lib/features/vat-returns/` : `VatFilingPanel.svelte`, `VatFilingSection.svelte`,
  `VatReturnPaymentPanel.svelte`, `vat-returns-labels.ts`, `vat-returns.types.ts`, `vat-returns.test-helper.ts` ;
  tests `VatFilingPanel.test.ts`, `VatFilingSection.correction.test.ts`
- `frontend/src/lib/features/vat-calendar/VatCalendarScreen.svelte`, `VatCalendarScreen.test.ts`
- `frontend/src/routes/(app)/vat/calendar/+page.svelte`
- `frontend/src/lib/shared/utils/api-client.ts`, `frontend/src/lib/shared/i18n-keys.test.ts`,
  `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `reconciliation-bancaire.tex`
- `_bmad-output/implementation-artifacts/87-5b-acomptes-ecran.md`

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 9 LOW** avant
  remédiation, tous de la fiche d'origine (aucun recyclage). HIGH : la modification d'un acompte payé envoyait la note
  et `version` seules, corps que 87-5a AC-9 refuse (`dueDate`, `amount` requis) — corps complet aux chaînes servies
  (AC-5, T-2, M-2, C-5b-9). MEDIUM : (1) libellé de cible — `vatLiabilityTargetLabel` défini une fois par cette story
  (`reconciliation/vat-liability-label.ts`), qui appelle `vatReturnRefLabel` de tva4b-6, inchangé et toujours sien,
  et ne le remplace qu'aux sites d'une cible (C-5b-4, inventaire, Fichiers) ; (2) candidate « acompte » incomplète
  face à tva4b-6 — lien vers l'écran des acomptes, `data-vat-instalment-id`, phrase d'écart, bilan, toast, codes
  communs sans « décompte », `vatLiability.vatInstalment` frère de `vatReturn` (AC-6, AC-7, AC-9, T-7 à T-10, M-7) ;
  (3) renvoi du manuel `sec:comptabiliser-tva` inexistant → `sec:decompte-tva-payer` (tva4b-5) et
  `sec:decompte-tva-comptabiliser` (tva4b-1) (AC-12, D-4b) ; (4) DRY — libellés de statut, phrase d'intérêt (87-4) et
  `formatRfReference` (tva4b-5) réemployés, aucune clé de statut neuve (AC-3, AC-11, T-5, C-5b-5, C-5b-7) ; (5) année
  par défaut irréalisable (`today` absent de la liste, routes à `year` requis) → `todayInZurich()` pour l'année seule
  (AC-2, C-5b-8) ; (6) panneau du décompte — `computedAmountDue` devenu le reste à payer, dit par une phrase, impôt
  `instalments.annualTax` attendu de 87-5a, montage dans la vue passée de `VatFilingSection.svelte`, initiale
  `superseded` (AC-8, AC-9, T-6, T-11, D-5a, Fichiers). LOW remédiés : ligne attendue `data-status="expected"`,
  emplacement réel des panneaux de tva4b-5, taux forfaitaire au manuel, notices sous la ligne (capture (b)), dates de
  l'E2E indépendantes du jour du run, note vide → `null`, échéance proposée vide hors `expected`, section des acomptes
  de l'échéancier sur `instalments` servi (reprise de 87-4), corps d'acceptation cité de tva4b-4 AC-7, année sans
  réglage. Reprise croisée appliquée (`vatInstalment` frère de `vatReturn`, initiale `superseded`). Statut laissé
  `drafted`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B), lentille : la remédiation de la P1 : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 3 LOW** avant remédiation. HIGH de la P1 (corps complet du `PUT`) vérifié juste à 87-5a AC-8/AC-9 ;
  M-2 à M-6 de la P1 relus, sans défaut. MEDIUM : (1) **recyclage de la remédiation M-1 de la P1** — elle faisait
  définir `vatLiabilityTargetLabel` par cette story dans un fichier neuf, contre la décision du mainteneur (registre
  C-0-14, reprise croisée) : la fonction est posée par tva4b-6 (AC-1, C-6-12), cette story n'y ajoute que le bras
  `vat_instalment` (C-5b-4 réécrit, AC-6, inventaire, Fichiers, D-4b, T-8, M-5) ; (2) **fiche d'origine** — le
  formulaire de cinq champs s'ouvrait dans une fenêtre, contre la règle d'interface du 2026-12-10 (C-0-16) : panneau de
  la page `VatInstalmentPanel`, la suppression restant un dialogue (AC-1, AC-5, AC-11, AC-13, T-2, M-2, M-8, C-5b-10) ;
  (3) **recyclage de la remédiation M-2 de la P1** — le cadre « Paiement du décompte TVA {cible} » de tva4b-6 nomme un
  décompte, et « valeur inconnue → `kind` brut » contredisait la phrase neutre de tva4b-6 (C-6-12) : cadre par genre
  (acompte : toujours un paiement), bilan et annulation en `{ $cible }`, bras inconnu laissé à tva4b-6 (AC-6, AC-7,
  T-7, T-8). LOW remédiés : `rfReference` du `PUT` d'un acompte payé toujours envoyé (jamais omis) ; `maxlength` 500 de la
  note ; E2E ouverts avec `?year=` explicite (horloge du navigateur). Taux : aucun taux dans la fiche (grep `8.1`
  vide). Reprises croisées de la fiche vérifiées (`vatInstalment` frère de `vatReturn`, initiale `superseded`,
  `annualTax` et `year` requis à signaler). Statut laissé `drafted` (MEDIUM rendus ; P3 requise).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), lentille : la remédiation de la P2. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW**. Aucun CRITICAL ni HIGH, donc aucune affirmation de présence ou
  d'absence de texte à vérifier par `grep -nF` ; les textes cités ont été relus au fichier final. Reprises croisées de la fiche vérifiées : `vatInstalment`
  frère de `vatReturn` et initiale `superseded` (87-5a AC-9, AC-10), `vatLiabilityTargetLabel` posée par tva4b-6
  (registre C-0-14, tva4b-6 AC-1 et C-6-12), `year` requis par `GET /vat-calendar` (87-4), `annualTax` servi (87-5a
  AC-10) ; reprises sans objet pour cette fiche (signature du service de l'échéancier, 87-4 : la fiche ne l'appelle pas).
  MEDIUM (recyclage de la remédiation P1, « codes communs sans décompte ») : AC-7 renvoyait à `vatLiabilityTargetLabel`
  « quand `details` la porte », or `details` de `VAT_LIABILITY_NO_LONGER_MATCHES` (tva4b-4 AC-7) ne porte ni `vatReturn`
  ni `vatInstalment` : la condition ne se réalisait jamais. Remédié : formulation neutre seule (AC-7). LOW remédiés :
  (1) AC-5, panneau remplacé sur une saisie non enregistrée — règle laissée floue ; tranchée, C-5b-11, T-2 (recyclage de
  la P2) ; (2) « neuf » parcours E2E contre cinq identifiants T-20 à T-24 — « cinq » (fiche d'origine) ; (3) `annualTax`
  du détail déjà servi par 87-5a AC-10 — AC-8, AC-9, D-5a (c) le disent, la ligne reste omise si absente (reprise de la
  P1 close côté 87-5a) ; (4) inventaire de AC-7 : la commande de l'en-tête de `failed-proposal-label.ts` est nommée, avec
  `reconciliation*.rs` (`reconciliation_vat.rs` compris) ; (5) variable `{ $period }` de tva4b-6 AC-6 notée à reprendre
  là-bas (une seule variable `{ $cible }`) ; (6) bilan : `{ $cible }` relu de la candidate avant la relecture, renvoi à
  tva4b-6 C-6-10. Statut laissé `drafted` (MEDIUM rendu ; passe suivante requise).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), lentille : la remédiation de la P3. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW**. Remédiations de la P3 relues au code des fiches sœurs : formulation
  neutre de `VAT_LIABILITY_NO_LONGER_MATCHES` (juste : `details` ne porte que `{ target, rfReference, amountDue }`, tva4b-4
  AC-7), `annualTax` servi (87-5a AC-10), bilan relu avant la relecture (tva4b-6 C-6-10), cinq parcours E2E T-20 à T-24,
  reprises croisées de la fiche vérifiées. LOW remédiés : (1) C-5b-11 (recyclage de la P3) — « saisie non enregistrée »
  non définie, Échap et changement d'année muets, aucune mutation : définition (champ différent de sa valeur initiale),
  M-9, T-2 ; (2) `»` orphelin laissé par la P3 en D-5a (c) ; (3) recyclage de la P3 — la demande de renommer `{ $period }`
  chez tva4b-6 n'était pas nécessaire (variante propre), repli « n° { $id } » du bras `vat_instalment` et du bilan
  (tva4b-6 AC-1, AC-4), T-8 ; (4) inventaire d'AC-7 : la commande de l'en-tête omettait les codes sur ligne à part de
  `reconciliation_group.rs` ; (5) reprise de 87-5a (C-5a-15) : la liste sert `today`, la fiche disait le contraire (AC-2,
  C-5b-8, D-5a (a)) ; (6) fiche d'origine : corps du `POST` sans `year` (AC-5). Aucun finding au-dessus de LOW : statut
  passé à `ready-for-dev`.
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (relecture `etape0-relecture-4-5a-5b-6`,
  points vérifiés au code de la branche, tête `ca6d3c0db`). Statut laissé `ready-for-dev`. Appliqués : **H-1** l'écran de
  l'Epic 104 passe par `vatLiabilityPhrases` (`reconciliation/vat-liability-label.ts:5-10`, `:93-235` ; lecteurs
  `ReconciliationProposals.svelte:754`, `:1032`, `failed-proposal-label.ts:557-558`, `CancelReconciliationDialog.svelte:249`,
  `reconciliation-cancel.ts:147`) : AC-6 et AC-7 réécrits autour d'un `case 'vat_instalment'` dans `vatLiabilityPhrases` et
  `vatLiabilityTargetLabel`, aucun `switch` dans les lecteurs, lien généralisé (`linksToVatReturn` → `href`,
  `ReconciliationProposals.svelte:1046-1051`), phrases d'annulation sur `{ $cible }` ; T-7 à T-10, garde du `switch` unique
  (M-10), Inventaire, Fichiers, D-4b, C-5b-4, C-5b-12 ; **M-1** attributs `data-target-kind` et `data-target-id`
  (`:1044-1045`), aucun `data-vat-instalment-id` (AC-6, T-7). LOW : **L-1** statuts `open`, `paid`, `overdue` par
  `vatReturnPaymentStatusLabel` et `vatPaymentStatusTone` de l'Epic 104 (`vat-returns-labels.ts:276-294`), phrase du retard
  `vat-returns-payment-overdue-payment` (`VatReturnPaymentPanel.svelte:356-376`), seul `expected` vient de 87-4 (AC-3, AC-11,
  T-1, T-5, D-4, C-5b-5) ; **L-2** lignes recalées (`VatFilingSection.svelte:313-318`, `VatFilingPanel.svelte:653-657`,
  repère `<!-- tva4b-5 : comptabiliser et payer (C-5-2 (a)) -->` cité ; fiche 104-5 l. 516 et l. 670, non 387 et 511) ;
  **L-3** la phrase du panneau des acomptes vaut pour l'initiale retenue et renvoie à `sec:decompte-tva-payer`
  (`rapports-comptables.tex:761`), qui reste juste (AC-8). Transverse : `tva4b-k` → `104-k`, « TVA-4b » → « Epic 104 » hors
  Change Log et hors repères littéraux du code. Aucun point écarté. Propagation : `data-vat-instalment-id`,
  `data-vat-return-id`, `$period`, `switch`, `libellés de 87-4`, `:309`, `l. 387`, `tva4b`, `TVA-4b`, `linksToVatReturn`
  regrepés sur la fiche (restes légitimes : Change Log, citations du code de 104-6 qui disent ce qui change) et sur 87-4,
  87-5a, 87-6.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-5b-etape0-ciblee-p1`, 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 8 LOW ; points vérifiés au code, tête `c7572284d`). Statut laissé `ready-for-dev`. Appliqués : **M-1** « tests de
  104-6 verts sans modification » retiré : les fixtures qui prennent `vat_instalment` comme genre inconnu passent à
  `'vat_future'`, modification déclarée et inventoriée — recompte : **six fixtures, douze lignes** (le rapport disait
  « sept sites ») : `vat-liability-label.test.ts:17` (`:86-87`), `ReconciliationProposals.test.ts:3026`, `:3157` (`:3033`,
  `:3168`, `:3177`, `:3184`), `failed-proposal-label.test.ts:204`, `CancelReconciliationDialog.test.ts:630`,
  `reconciliation-cancel.test.ts:230` ; la phrase « seule `linksToVatReturn` lue comme `href` » retirée (aucun test ne la
  lit) (T-7 à T-10, C-5b-4, T0, Fichiers) ; **M-2** `ReconciliationProposals.svelte:750` remplacé par
  `sameVatLiabilityTarget` du module, objet du bilan `:748-754` complété de `vatInstalment`, garde du `switch` unique
  définie (switch sur `.kind`, `case` d'un genre, `===`/`!==` sur `target.kind`, hors module, hors tests, attribut
  `data-target-kind` non compté), deux `switch` du module dits, Inventaire corrigé, mutation M-11 neuve (Contexte, AC-6,
  T-7, T-8, Inventaire, M-10) ; **M-3** `CANDIDATES_ATTENDUES` de `i18n-libelle-en-dur.test.ts:684` (250) à recompter avec
  sa ligne d'historique (AC-11, T0, Fichiers). LOW : **L-1** gabarit de la ligne sans lien (référence passée en clair,
  branche `linksToVatReturn` retirée) ; **L-2** écart en deux clés `over`/`under` ; **L-3** `direction` autre que
  `payment` → phrases neutres par `phrasesNeutres` extraite du `default`, `cancelConfirm`/`cancelDone` `null` ;
  **L-4** `VatInstalmentRef` défini (`vat-instalments.types.ts`), types `VatLiabilityCandidate` et `VatLiabilityView`
  nommés, `AcceptedVatLiability` inchangé, doc-comments `:63` et `:154` réécrits (AC-6, AC-9) ; **L-5** second relevé :
  `journal-entries/[id]/+page.svelte:785`, `open-items.ts:132`, `VatConcordanceSection.svelte:283` ajoutés ; **L-6** clé
  `vat-returns-payment-entry-link` réemployée (AC-3, AC-11, T-1) ; **L-7** section « Charte d'interface » (EP1-EP3 avec
  dérogation EP3, TE5 par `PagePanel`, TA5, FO2, BO6, NA7, écrans touchés), AC-3, AC-5, T-1, T-2, T0 ; **L-8** phrase du
  retard extraite en `vatPaymentOverduePhrase` (C-5b-13, neuf). Aucun point écarté. Choix neuf : C-5b-13 (à reporter au
  registre). Propagation : `verts sans modification`, `linksToVatReturn`, `target.kind`, `diffère de`, `vat_instalment`
  (genre inconnu), `CANDIDATES_ATTENDUES`, `061a2389e` regrepés sur la fiche (restes : Change Log, citations du code
  qui change) et sur 87-4, 87-5a, 87-6. Reprises vers 87-4 (non touchée) : C-5b-13 — si 87-4 extrait la phrase du retard,
  sous ce nom ; `CANDIDATES_ATTENDUES` à relever par toute story d'écran de l'epic qui ajoute un `*Label`.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P2** (rapport `87-5b-etape0-ciblee-p2`, 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 2 LOW ; points vérifiés au code, tête `4fc4d376f`). Statut laissé `ready-for-dev`. Appliqués : **M-1** critère
  (a) de la garde du `switch` unique restreint à `target.kind` (motif `switch\s*\([^)]*target\.kind`), cas témoin
  `switch (gesture.kind)` (`ReconciliationProposals.svelte:545`) non compté ; garde rejouée à la main sur
  `lib/features/reconciliation/` hors tests et hors module : (a) et (b) zéro, (c) la seule comparaison `:750` que la
  story remplace par `sameVatLiabilityTarget` — zéro après la story (T-8) ; **L-1** `acceptedGap` retirée des phrases
  qui dépendent de `direction` (`acceptedGap(gap: string)`, `vat-liability-label.ts:68`) ; sa phrase d'acompte vaut pour
  tous les sens (AC-6) ; **L-2** `vatPaymentOverduePhrase(direction: string | null, dueDate: string | null,
  interestFrom: string | null): string` typée, `null`/autre → variante neutre, `interestFrom` ignoré par `-refund`,
  `sensDu` du panneau (`VatReturnPaymentPanel.svelte:51`, `:91`) (AC-3, C-5b-13). Aucun point écarté. Propagation :
  `lit \`.kind\``, `acceptedGap`, `vatPaymentOverduePhrase(` regrepés sur la fiche (restes : Change Log) et sur 87-4,
  87-5a, 87-6 (87-6 AC-13 parle déjà de `switch` sur `target.kind` ; aucune signature à reprendre).
- 2026-12-19 — **Étape 0 du développement** (code relu, tête `ef8ea27ae`). Recontrôlés : formes de 87-5a au code
  (`services/acomptes_tva.rs:75-154`, `AcompteRendu`, `AcomptesDeLAnnee`, `AcomptesDuDecompte` avec `annual_tax`,
  `count`, `notices` ; `routes/vat_instalments.rs:91-100`, `UpdateVatInstalmentBody` à `rf_reference` et `note`
  `Option<Option<…>>` : absent garde, `null` efface ; `docs/api-external.md:3959-3962`) ;
  `vatLiability.vatInstalment` frère de `vatReturn` (`api-external.md:1523`) ; `vat-liability-label.ts:79` et `:94`
  (deux `switch`), `ReconciliationProposals.svelte:750` (seule comparaison), `:1035-1051` (lien) ;
  `VatFilingPanel.svelte:653-657`, `VatFilingSection.svelte:313-318` ; `vatPaymentOverduePhrase` déjà extraite par
  87-4 (`vat-returns-labels.ts:301`, typée `'payment' | 'refund' | null`). **L-1 de la passe ciblée P3** corrigé dans
  AC-3 (ligne lue : « l'échéancier et cet écran la `direction` servie » → l'écran passe `'payment'` en constante).
  Reprises croisées de la story : signature de l'échéancier sans objet (l'écran ne l'appelle pas) ; `rfReference`
  du `PUT` toujours envoyé ; clés d'audit sans objet (aucun écrivain). Registre C-0-17 à C-0-26 relu : sans effet sur
  l'écran (C-0-26 : `paidTotal` et le reste servis). Fixtures `vat_instalment` comme genre inconnu recomptées
  (`grep -rn "vat_instalment" frontend/src --include=*.test.ts`) : six, douze lignes, comme l'inventaire.
- 2026-12-19 — **Développement** (statut `review`). Commits `7b70296ca` (code et tests), `e62be75c8` (E2E, dernier
  commit de code), `04ae0a3b9` (manuel). Tests écrits avec le code, rougeur établie par les mutations M-1 à M-11
  (toutes rouges, détail au Dev Agent Record). Gates au dernier commit de code : nextest complète 9441/9441,
  `front.sh` vert (Vitest 9709), E2E partiel 13/13. Choix C-5b-14 à C-5b-17 (à reporter au registre).
- 2026-12-19 — **Revue de code P1** (rapport `87-5b-review-p1`, modèle B : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW),
  remédiée, prémisses vérifiées au code. **M-1** (FO11) : `grep -nF guardUnsavedChanges
  frontend/src/lib/features/vat-instalments/*.svelte` vide, confirmé ; garde commune posée dans
  `VatInstalmentPanel` (patron `RevaluationPanel.svelte:233`, `BankAccountJournalLinkForm.svelte:83`), le changement
  d'année passe par elle (le sélecteur garde l'année affichée tant que la navigation n'a pas lieu), la variante
  `abandon` réduite au remplacement du panneau (C-5b-16 annoté) ; tests (goto, popstate, lien retenus ; valeurs
  proposées laissées partir ; note d'un acompte payé), mutation **M-12** (garde à `false`) : 4 rouges. **M-2**
  (FO6) : `DateInput` absent de la branche, confirmé ; dérogation écrite (section « Charte d'interface »), reprise
  notée à `reprises-croisees.md`, rattachée à #1897. **L-1** libellés sans champ remplacés, erreurs reliées par
  `aria-describedby` ; **L-2** `VALIDATION_ERROR` en tête du formulaire (visible sur un acompte payé) ; **L-3** titre
  du dialogue en question (quatre locales) ; **L-4** panneau d'un acompte supprimé fermé ; **L-5** titre de test
  « 77 codes » ; **L-6** case T1 reformulée ; **L-7** doc-comment de `ReconciliationProposals.svelte:134`. **L-8**,
  **L-9** : issues déjà versées, rien à faire. M-8, M-9a, M-9b rejouées : rouges. Commits de code `157fddf93`,
  puis `95528e9ed` (`sitesTotal` 5643 → **5647**, relevé par la garde : les intitulés en lecture de L-1). Gates
  (consigne commune du 2026-12-20 : pas de nextest complète pendant la boucle ; aucun fichier Rust touché, donc ni
  clippy ni nextest ciblée) : `cargo fmt --check` vert ; `front.sh 5b` au dernier commit de code (`95528e9ed`) :
  check 0 erreur, `lint-i18n-ownership` vert, Vitest **9715 passés (548 fichiers)**, build vert ; E2E partiel
  (`vat-instalments`, `reconciliation-vat-liability`, `vat-calendar`, `vat-returns`, `vat-return-settlement`,
  `reconciliation-cancel`) au commit `157fddf93` : **13 passés** — `95528e9ed` ne change qu'un compteur de test.
- 2026-12-20 — **Story close** (coordinateur) : revue P1 (modèle A) 0/0/2/9 → P2 (modèle B) 0/0/0/2 ; fusionnée dans `epic/tva-7-recu` (`ac454eadd`) ; gate d'intégration vert (fmt, clippy, nextest 9441/9441, check, lint, Vitest 9715/9715, build) ; revue d'intégration 0/0/0/1. Statut `done`.
- 2026-12-21 — **Reprise de l'Epic 85 finale : DateInput/NativeSelect** (#1897, règles FO6 et D1 de la charte). Les
  gardes d'inventaire de l'Epic 85 (`dates-inventory.test.ts`, `formulaires-inventory.test.ts`) refusaient le champ de
  date natif et les deux `<select>` bruts de la story. `VatInstalmentPanel.svelte` : l'échéance passe à `DateInput`
  (lue à la sortie, à Entrée et, par `commit()`, à l'envoi ; texte illisible refusé à l'envoi sous le champ par
  `common-err-date-format`, `aria-invalid` posé, saisie comptée non enregistrée dans `isDirty` de
  `guardUnsavedChanges`) ; le numéro passe à `NativeSelect`. `VatInstalmentsScreen.svelte` : l'année passe à
  `NativeSelect`, liée à `anneeChoisie` qui suit `year` ; le changement d'année retenu par la garde remet la valeur
  liée et la liste à l'année affichée (comportement inchangé). **Dérogation FO6 levée** (section « Charte
  d'interface »). Tests adaptés : texte du champ à la forme suisse (`VatInstalmentPanel.test.ts`,
  `VatInstalmentsScreen.test.ts`, `vat-instalments.spec.ts` : `fill` en `JJ.MM.AAAA`, valeur attendue `30.05.AAAA`) ;
  deux tests neufs du panneau (saisie suisse → POST `AAAA-MM-JJ` ; échéance illisible refusée). Aucune table des deux
  gardes d'inventaire ni aucun catalogue touché ; `sitesTotal` de `i18n-keys.test.ts` 5818 → **5819**, relevé par la
  garde (un appel `i18nMsg` de plus : le refus de l'échéance illisible, clé commune existante). Gates : `front.sh`
  (check 0 erreur, lint vert, Vitest **10842 passés, 606 fichiers**, build vert) ; E2E partiel (`vat-calendar`,
  `vat-instalments`, `sidebar-navigation`) : **32 passés** — joué avant la seule correction du compteur de test.
- 2026-12-21 — **Passe ciblée P1 sur la reprise DateInput/NativeSelect** (`d89303136`, 0/0/1/2). **M-1** : *Enregistrer*
  dépendait de l'échéance lue (`canSave` : `dueDate !== ''`), or `DateInput` ne lit son texte qu'à la sortie du champ, à
  Entrée ou à l'envoi : sans échéance proposée, une date tapée puis un clic direct tombaient sur un bouton encore
  désactivé. Remède : l'échéance sort de `canSave` ; `enregistrer` lit le champ (`commit()`) puis refuse sous le champ
  une échéance illisible (`common-err-date-format`) ou vide — **L-1** : clé propre `vat-instalments-due-date-required`
  (« Saisissez l’échéance de l’acompte. », quatre locales) ; le refus se revalide à la sortie du champ (FO3). Tests
  neufs : panneau sans échéance proposée, saisie suisse puis envoi sans sortie du champ → POST `2027-08-30` ; échéance
  vide refusée avec son message, levé une fois saisie. Mutation : `dueDate !== ''` remis dans `canSave` → 1 rouge
  (« sans échéance proposée… »), code rétabli. **L-2** : le journal des reprises croisées vit hors dépôt, voulu ; les
  entrées passées de ce Change Log ne sont pas réécrites. `sitesTotal` 5819 → **5820**, relevé par la garde. Gates :
  `front.sh` (check 0 erreur, lint vert, Vitest 10843/10844 — seul rouge le compteur, corrigé puis
  `i18n-keys.test.ts` rejoué seul : 11/11 —, build vert) ; nextest ciblée (`textes_coherents`, `i18n_e2e`,
  `kesh-i18n`) **121/121** ; E2E partiel (`vat-calendar`, `vat-instalments`) **5 passés**.
