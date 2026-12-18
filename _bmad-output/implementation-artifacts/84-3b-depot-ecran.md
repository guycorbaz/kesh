# Story 84-3b — Le dépôt, l'écran

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie, sur `epic/tva-4-depots` (tête 680a8a9b3 : Epics
81, 82, 88-gels et 83-1a, 83-1b, 83-2a, 83-4a, 83-5a fusionnés). L'écran du décompte (83-2b) et la route XML (83-5b)
n'y sont PAS encore : `frontend/src/lib/features/vat-form/` et `frontend/src/routes/(app)/vat/` n'existent pas à cette
tête (`ls frontend/src/lib/features/ | grep vat` : `vat-codes`, `vat-rates`, `vat-recoding`, `vat-settings`). Ce que
cette story en attend est à la section « Dépendances » (D-6, D-7), et se recontrôle à l'étape 0 (T0). Les fiches
sœurs 84-1, 84-2, 84-3a, 84-4a, 84-6a existent (`drafted`) ; 84-4b, 84-5, 84-6b non. Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti à la TVA (ou son comptable) qui tient ses livres dans Kesh**,
je veux, **depuis l'écran du décompte, voir où en est chaque période de l'année, préparer le dépôt d'une période
terminée, en télécharger le fichier XML, puis dire à Kesh « j'ai déposé ce décompte » en sachant ce que ce geste
gèle**,
afin que **ce que j'ai envoyé à l'AFC reste lisible tel quel, que Kesh me prévienne si mes livres ont changé depuis
le brouillon, et qu'il me propose de verrouiller la période sans me l'imposer**.

- Epic **84** (« Les décomptes TVA déposés », TVA-4 de la conception), story **84-3b** du découpage du kickoff
  (C-0-6) : l'écran du dépôt ; le serveur est 84-3a. Fichier d'epic : `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`.
- **Aucune migration**. **Aucun changement de contrat de l'API** (l'écran consomme les routes de 84-3a, le verrou
  de période existant et `editPermission` de 84-2) ; tout ce qu'il lit (libellés d'auteur, périodicité, refus) est
  livré par 84-3a (D-1). Aucun fichier de `crates/kesh-api/` ni `docs/api-external.md` n'est touché (seuls
  les catalogues de `kesh-i18n` côté `crates/`).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Contrôles visibles** : oui — captures d'écran de chaque état (AC-14).
- Modules : voir « Règle de splitting » (deux modules, aucune dérogation).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt) : § 0, **§ 6.1**, § 7.2, § 11 risque 5, § 12 TVA-4 ; fichier
d'epic (noms partagés, principes 1, 2, 4, 5, 7) ; fiche 84-3a (routes, réponses, refus).

1. **« J'ai déposé ce décompte »** gèle : les écritures comptées (`PUT`, `DELETE` refusés, `409 VAT_RETURN_FROZEN`),
   la période pour toute ligne codée (`409 VAT_PERIOD_FILED`), les taux qui couvrent une ligne comptée
   (`409 VAT_RATE_FROZEN`). Une contre-passation datée d'une période ouverte reste permise ; les attributs hors TVA
   restent modifiables (§ 6.1, § 7.2).
2. Kesh **propose** d'avancer le verrou de période (`books_locked_through`) à la fin de la période déposée ; il ne
   l'impose pas : le gel tient sans lui (§ 6.1, principe 5 de l'epic).
3. **Un décompte déposé ne se réécrit jamais** ; il reste lisible (chiffres de l'instantané, XML). Un dépôt ne se
   supprime pas ; un brouillon, si (principes 1 et 7).
4. **Signaler, jamais bloquer, sauf certitude** : le brouillon devenu différent du grand livre se signale ; le dépôt
   se fait **toujours** sur l'instantané, avec un **accusé explicite** (C-0-15 : le dépôt enregistre un fait) ; aucun
   refus pour cause de brouillon périmé, **sauf le réglage de l'année changé ou supprimé**, qui refuse sans accusé
   possible (C-0-20, `acknowledgeable: false`) ; refus seulement de certitude (version optimiste périmée, décompte qui
   n'est plus un brouillon, période déjà déposée, réglage changé).
5. **RBAC** : lecture par tous les rôles ; brouillon, dépôt, suppression par le Comptable et l'Administrateur
   (84-3a AC-1). Le Lecteur (rôle `Consultation`) voit, ne dépose pas.
6. **Générique** : toutes les périodicités, les deux modes ; aucun nom de code du jeu suisse en dur ; les chiffres se
   libellent par les tables de l'écran du décompte (83-2b), jamais par un nombre écrit dans ce dossier.

## Contexte au code (relevé à la tête 680a8a9b3)

- **Écran du décompte (83-2b)** : absent de la branche (D-6). Sa fiche
  (`_bmad-output/implementation-artifacts/83-2b-formulaire-ecran.md`, `ready-for-dev`) pose : la page
  `routes/(app)/vat/` (AC-1), la vue `lib/features/vat-form/VatFormScreen.svelte`, l'état dans l'adresse
  (`vat-form-url.ts`, `year`, `period`, `box`, `rate` ; AC-2 : réponses tardives ignorées, aucune relecture de
  `…/form` hors changement du couple), la liste des périodes de `GET /api/v1/vat-periods/{year}` (AC-3 :
  `provisional`, `available`, `unavailableReason`), les libellés par `vat-form-labels.ts` (`vatFormPeriodLabel`,
  `VAT_FORM_BOX_LABELS`, renvoi à `formBoxLabel` de `vat-codes-labels.ts:59`), les trois sections du formulaire
  (AC-4, rendues **dans** `VatFormScreen.svelte`), les exports par `apiClient.getBlob` et `triggerDownload` (AC-10), le
  repère `<!-- 83-3b : section Concordance -->` dans la branche servie (AC-11). 83-5b y ajoute le bouton *XML* et le
  compte rendu de l'en-tête `Kesh-Vat-Xml-Report` (fiche `83-5b-route-xml.md` AC-13, `:452-475`).
- **Formulaire d'écriture** : `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`.
  `amountsFrozen` (`:209-213`) = `isEdit && editPermission.amounts.verdict !== 'allowed'` ; avis
  `journal-entries-form-amounts-frozen` (`:1325-1332`) dans le `<fieldset>` (`:1320-1324`) ; date, comptes, montants,
  ajout de ligne `disabled={amountsFrozen}` (`:1345`, `:1446`, `:1488`, `:1504`, `:1516`, `:1659`, `:1676`, `:1826`).
  **Les champs de TVA ne lisent pas `vatAttributes`** : `VatCodeSelect` (`:1559-1580`, `disabled` seulement pour un
  compte de TVA différée, `:1570`), la base déclarée (`Input`, `:1588-1596`, sans `disabled`), *Ajouter la ligne de
  TVA* (`:1613-1624`, `disabled={!canWriteEntry(phase)}`). L'assistant TVA est absent en modification (`{#if
  !isEdit}`, commentaire `:937-938`). Patron de test : `JournalEntryForm.amounts-frozen.test.ts`.
- **Causes de gel** : `EditPermission`, `GestureVerdict`, `FreezeCause`, `FreezeCauseCode` (`journal-entries.types.ts:262-305`
  ; `VAT_RETURN_FILED` réservé, `:261`, remplacé par `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` en 84-2 AC-10) ;
  `freezeCauseLabel` (`edit-permission-messages.ts:17`, `switch` exhaustif ; bras de 84-2) et `editPermissionNotice`
  (`:104`). **84-2 attend de cette story** que le formulaire grise aussi les champs de TVA quand
  `editPermission.vatAttributes.verdict !== 'allowed'` (fiche 84-2, `:459-461`).
- **Verrou de période** : `lockBooks(through)` (`lib/features/settings/settings.api.ts:74`,
  `POST /api/v1/companies/current/books-lock`, Admin et Comptable, `crates/kesh-api/src/lib.rs:762`), rend la société
  (`CompanyJson`, `booksLockedThrough`). Écran existant : *Paramètres* → *Verrou de période*
  (`routes/(app)/settings/+page.svelte:686-745`, `:1164-1222`), borne maximale la veille du jour de Zurich (`:694`).
  Refus serveur : `BOOKS_LOCK_BOUND_NOT_PAST`, borne non postérieure à l'actuelle.
- **Dialogues** : `$lib/components/ui/dialog` ; patron récent d'une confirmation, `lib/features/vat-recoding/VatRecodingAcknowledgeDialog.svelte`
  (80 lignes : `Dialog.Root open`, `Dialog.Header/Title`, corps, `Dialog.Footer` Annuler/Confirmer, `data-testid`).
- **Téléchargement** : `apiClient.getBlob(url, { retry: false })` (`lib/shared/utils/api-client.ts:655`, `CallOptions.retry`
  `:80`), `parseContentDispositionFilename` et `triggerDownload` (`lib/shared/utils/download.ts:26`, `:65`), patron
  `lib/features/audit-log/audit-log.api.ts:43-52`. `apiClient.delete(url, body)` (`:704`) porte un corps.
- **Erreurs** : `ApiError { code, message, details?, status }` (`lib/shared/types/api.ts:9-14`) ; `isApiError`
  (`lib/shared/utils/api-error.ts:20`) ; `errorMessageOf` (`lib/shared/utils/error-message.ts:59`) affiche le message
  traduit par le serveur (les refus de 84-3a sont traduits côté serveur, 84-3a AC-16).
- **Rôles** : `authState.currentUser?.role` (`$lib/app/stores/auth.svelte`), patron `canWrite`
  (`lib/features/open-items/OpenItemsScreen.svelte:107-109` : `Admin` ou `Comptable`). Type `Role`
  (`lib/shared/types/user.ts:3`).
- **Dates** : `formatSwissDate`, `formatSwissDateTime` (`lib/shared/utils/swiss-date.ts:67`, `:79`) ;
  `todayInZurich` côté E2E (`tests/e2e/helpers/api-fixtures.ts:527`).
- **i18n** : règle de propriété des clés (`frontend/scripts/lint-i18n-ownership.js`) — un dossier `vat-returns/`
  emploie des clés `vat-returns-*` ; les libellés d'un autre dossier s'obtiennent par ses fonctions exportées.
  `sitesTotal` (`lib/shared/i18n-keys.test.ts:1606`, **4798** à cette tête), `sitesGabarit` (`:1639`),
  `MOTIFS_DYNAMIQUES` (`:1689`), `CARDINALITES` (`:1851`), `SITES_GABARIT_ATTENDUS` (`:1967`).
- **E2E** : `seedTestState('with-company')` vide la base (liste `backup::TABLES_TO_TRUNCATE`, réemployée par
  `crates/kesh-db/src/test_fixtures.rs:475` — 84-1 y inscrit les trois tables) ; `createUser(page, role)`
  (`api-fixtures.ts:37`), `createFiscalYearViaApi` (`:535`), capture `capturePath` (patron
  `journal-entry-vat-codes.spec.ts:34-37`, `KESH_E2E_CAPTURES_DIR`).
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` § `sec:decompte-tva` (`:521`, réécrit
  par 83-2b ; 84-3a y pose une sous-section « Déposer un décompte » minimale, 84-3a AC-18) ;
  `ecritures-comptables.tex` § `sec:modifier-ecriture` (`:235`) et § `sec:ecriture-lecture-seule` (`:332`, la phrase
  du gel de TVA `:359`, reprise par 84-2).

## Décisions de la fiche (C-3b-k : à reporter au registre par l'orchestrateur)

- **C-3b-1 — Un dossier propre, `lib/features/vat-returns/`, branché sur l'écran du décompte par une balise.**
  `VatFormScreen.svelte` (83-2b) reçoit un import et une balise, `VatFilingSection`, qui lit la liste de l'année une
  fois et rend la vue d'ensemble (`VatFilingYearOverview`) puis le panneau de la période (`VatFilingPanel`)
  *(validation P1 : deux balises laissaient la liste sans propriétaire, lue deux fois)*. Clés `vat-returns-*`. Motif : la règle de
  propriété des clés, et le même patron que 83-3b (une ligne d'import, une balise). Alternative : écrire dans
  `vat-form/` (clés mêlées, fichier déjà gros). Réversible.
- **C-3b-2 — Les statuts se lisent dans une vue d'ensemble, non dans les options du sélecteur.** Une liste des
  périodes de l'année, chacune avec son statut (`none`, `draft`, `filed`, `reopened`), cliquable (même adresse que le
  sélecteur de 83-2b, par `buildVatFormSearch`). Le sélecteur de 83-2b reste tel quel. Alternative : suffixer les
  options (« 2e trimestre 2025 — déposé ») ; écartée (modifie la fonction de libellé de 83-2b, seul site de son
  gabarit, et une option ne se lit pas d'un coup d'œil). Réversible.
- **C-3b-3 — Le panneau est rendu hors de la branche « formulaire servi ».** Un décompte déposé reste lisible même si
  le formulaire de la période n'est plus servi (réglage changé, `409 VAT_FORM_UNAVAILABLE`) : le panneau lit ses
  propres données (`GET /vat-returns?year=`, `GET /vat-returns/{id}`) et reçoit de la vue l'état du formulaire
  (servi, avertissement bloquant, provisoire) pour décider du bouton *Préparer le dépôt*.
- **C-3b-4 — Les chiffres d'un dépôt se rendent par le même composant que le formulaire.** Les trois sections du
  formulaire sont extraites de `VatFormScreen.svelte` dans un composant de présentation `VatFormFigures.svelte`
  (`vat-form/`), **sans changement de comportement** (tests de 83-2b verts sans changement d'assertion), avec une
  propriété `interactive` (boutons de détail de l'AC-7 de 83-2b) : `true` pour le formulaire, `false` pour un
  instantané. La réponse de `GET /vat-returns/{id}` porte la même forme (`figures`, `suppliesPerRate`,
  `acquisitions`, `totals`, `roundPayableTo5ct` ; même sérialisation que `FormulaireTva`, `MontantDuChiffre` et
  `TotauxDuFormulaire`, `crates/kesh-core/src/accounting/vat_form.rs:749`, `:771`). Si 83-2b a déjà livré un tel
  composant, il est réemployé. Motif : DRY ; un instantané rendu par un second gabarit divergerait du formulaire.
  La vue d'une version déposée est un composant propre, `VatReturnFiledView.svelte` (`vat-returns/`, prop
  `vatReturn`), livré ici et réemployé par 84-4b pour une version passée (arbitrage A4 de l'harmonisation, AC-8).
- **C-3b-5 — Le panneau d'un brouillon est générique sur `kind`.** Télécharger, déposer, supprimer valent pour tout
  brouillon (`initial` ici, `correction` créé par 84-4b) : 84-4b n'ajoute que la réouverture, *Préparer le
  rectificatif*, le delta et l'historique. Le panneau laisse deux repères (`<!-- 84-4b : rouvrir, historique -->`,
  `<!-- 84-6b : pièces -->`). Alternative : panneau réservé à `initial` ; écartée (84-4b recopierait le dépôt).
- **C-3b-6 — Le brouillon périmé se découvre au geste « J'ai déposé ».** Le serveur ne le signale qu'au dépôt (84-3a
  AC-10) : le dialogue envoie sans accusé ; sur `409 VAT_RETURN_STALE`, il passe à l'état « brouillon périmé » qui
  liste les écarts et offre **toujours** une case explicite « J'ai déposé les chiffres du brouillon ; je les enregistre
  tels quels. » qui seule active le bouton *Enregistrer le dépôt* (renvoi avec `acknowledgeStale: true` ; textes de
  l'AC-7) — **C-0-15** (registre de l'epic : le dépôt
  enregistre un fait ; un brouillon dont le XML est parti au portail se dépose sur son instantané, que le grand livre
  ou le réglage de l'année ait changé ; le serveur écrit l'avertissement à l'audit). Le champ `acknowledgeable` reste
  au corps de `VAT_RETURN_STALE`, toujours `true` (C-0-15, arbitrage A5 de l'harmonisation ; *amendé par C-0-20 : `false` pour `settings_changed`, voir l'encadré ci-dessous*) ; l'écran **ne le lit
  pas** (*amendé par C-0-20 : il le lit*), et un refus qui suit l'accusé s'affiche comme toute autre erreur, sans boucle. Aucune comparaison recalculée côté client. Réversible (une route de
  contrôle préalable pourrait s'ajouter).
  **Amendé par C-0-20** (registre de l'epic, revue de code P1 de 84-3a ; prime sur ce qui précède) : quand le corps
  porte `acknowledgeable: false` (seul cas livré : `reason: { code: "settings_changed" }`, réglage de l'année changé
  ou supprimé depuis le brouillon), l'écran **lit** `acknowledgeable` : il n'offre **ni case ni bouton** *Enregistrer
  le dépôt*, affiche la phrase de la clé livrée par 84-3a `error-vat-return-stale-settings-changed` (fr-CH : « Le réglage
  TVA de l’année a changé depuis le brouillon : rétablissez-le avant de déposer, ou supprimez le brouillon et recréez-le
  selon le réglage actuel. », `errors.rs`, validation ciblée C-0-20) et ne renvoie rien. Cette phrase est le **`message` du corps d'erreur** (le serveur la rend dans la locale de l'instance, `init_error_i18n` au démarrage, comme tout message d'erreur, et non par session ; côté client, `err.message` de l'`ApiError`, rendu par `errorMessageOf` — règle 1 —, `acknowledgeable` lu sur `err.details`) : l'écran l'affiche tel quel, **sans clé de catalogue frontend neuve** ; le test fournit le `message` dans le corps simulé et vérifie son affichage (*amendé par C-0-20, passe (2)*). `acknowledgeable: true` (grand livre, en-tête) garde la case et le bouton ci-dessus.
- **C-3b-7 — Le verrou proposé une fois, juste après le dépôt.** Si la réponse porte `booksLock.canAdvance`, le
  dialogue passe à l'étape « Avancer le verrou de période jusqu'au … ? » : *Avancer le verrou* appelle `lockBooks`
  (route existante, auditée `books.locked`), *Pas maintenant* ferme. La proposition n'est pas reproposée plus tard
  (le serveur ne la porte qu'à la réponse du dépôt) ; le panneau d'un dépôt renvoie à *Paramètres* → *Verrou de
  période*. Alternative : la recalculer côté client à chaque lecture ; écartée (seconde règle à tenir).
- **C-3b-8 — Les libellés de statut par un `switch` littéral**, sans clé composée : aucun site de gabarit neuf
  (`MOTIFS_DYNAMIQUES`, `CARDINALITES`, `SITES_GABARIT_ATTENDUS`, `sitesGabarit` inchangés) ; une valeur inconnue
  (bundle périmé) s'affiche brute. Patron `freezeCauseLabel`.
- **C-3b-9 — *Préparer le dépôt* : désactivé avec sa raison, le serveur reste juge.** Désactivé pour une période
  provisoire (« la période n'est pas terminée »), indisponible (motif de 83-2b), ou au formulaire portant un
  avertissement bloquant (« à corriger avant le dépôt », lien vers les lignes non comptées de 83-2b) ; un refus du
  serveur (`VAT_RETURN_PERIOD_NOT_ENDED`, `VAT_XML_FORM_NOT_FILEABLE`, `VAT_XML_REJECTED`,
  `VAT_RETURN_DRAFT_EXISTS`, `VAT_RETURN_ALREADY_FILED`, et les refus du formulaire `VAT_FORM_UNAVAILABLE`,
  `VAT_PERIOD_NOT_FOUND`, 84-3a AC-2) s'affiche par son message traduit et relit la liste.
- **C-3b-10 — L'arrondi du brouillon est celui de l'année.** Aucune case à l'écran : `roundPayableTo5ct` n'est pas
  envoyé (défaut serveur = réglage de l'année, 84-3a C-3a-9), comme 83-5b n'a pas de sélecteur d'arrondi (C-5b-2).
- **C-3b-11 — L'auteur se lit par un libellé rendu par le serveur** (`filedByLabel`, D-1 (b)), patron `actorLabel` du
  journal d'audit (`lib/features/audit-log/audit-log.types.ts:15`). Aucune lecture de la liste des utilisateurs
  (fermée au Lecteur).
- **C-3b-13 — 84-3b livre `vatReturnNoticeLabel` réduit au repli ; 84-4b l'étend** (validation P5). 84-3b précède
  84-4b dans l'epic : le cas nominal est donc « 84-4b pas encore là », non une éventualité. `vat-returns-labels.ts`
  porte ici `vatReturnNoticeLabel(notice)` — `switch` littéral sans aucun cas de code, donc toute notice prend la phrase
  générique `vat-returns-notice-unknown` (quatre locales) et un `console.warn` — et `VAT_RETURN_NOTICE_CODES` (liste
  vide). 84-4b ajoute ses cinq cas, leurs clés et les codes de la liste, sans récrire la fonction ni la clé du repli
  (84-4b : « étendu », à reprendre dans sa fiche). Aucun libellé de code n'est écrit ici : ils relèvent de 84-4b et
  de 84-5. Réversible : le repli est le seul comportement écrit.
- **C-3b-14 — `shortHash` est livrée par 84-3b** (validation P6 ; 84-6b C-6b-5 la réemploie sans la recréer). Fonction
  pure exportée de `vat-returns-labels.ts` : une valeur de plus de douze caractères devient ses douze premiers suivis de
  « … », une valeur plus courte reste inchangée ; l'empreinte entière va en `title` et dans le libellé accessible (AC-8).
  Test Vitest dans `vat-returns-labels.test.ts` : valeur longue (douze caractères et « … »), valeur de douze caractères
  et moins (inchangée). Réversible : aucun effet sur les données.
- **C-3b-12 — Spec E2E neuve `vat-returns.spec.ts`**, distincte de `vat-form.spec.ts` (83-2b) : elle dépose, donc
  gèle ; la base est vidée par `seedTestState` en tête de chaque spec. Mise en place partagée avec `vat-form.spec.ts`
  par un module d'aides (D-6 (e)).

## Critères d'acceptation

### Le dossier, la page, les données

**AC-1 — Dossier et branchement.** `frontend/src/lib/features/vat-returns/` : `vat-returns.types.ts` (miroir des
réponses de 84-3a AC-5, AC-7, AC-9, AC-10 ; les types de chiffres réemploient ceux de `vat-form.types.ts`),
`vat-returns.api.ts` (`listVatReturns(year)`, `getVatReturn(id)`, `createVatReturn(year, period)`,
`fileVatReturn(id, version, acknowledgeStale)`, `deleteVatReturn(id, version)`, `downloadVatReturnXml(id)`),
`vat-returns-labels.ts` (`vatReturnStatusLabel`, `vatReturnKindLabel` — `switch` littéraux, C-3b-8 ; `vatReturnNoticeLabel` réduit au repli, `VAT_RETURN_NOTICE_CODES` vide, C-3b-13 ; `shortHash`, C-3b-14),
`VatFilingSection.svelte`, `VatFilingYearOverview.svelte`, `VatFilingPanel.svelte`, `VatReturnFiledView.svelte`,
`VatReturnFileDialog.svelte`, `VatBooksLockProposal.svelte`, `VatReturnDeleteDialog.svelte`, `vat-returns-access.ts`.
`VatFormScreen.svelte` (83-2b) monte **une** balise `VatFilingSection` (C-3b-1, C-3b-3), seul propriétaire de la liste
de l'année (AC-2), qui rend la vue d'ensemble sous les sélecteurs dès qu'une année réglée est choisie, puis le
panneau dès qu'une période est choisie, **hors** de la branche du formulaire servi, avec les propriétés `year`,
`period`, `formState: { served: boolean, blocking: boolean, provisional: boolean, unavailableReason:
string | null }` (la périodicité se lit en tête de la réponse de `listVatReturns`, D-1 (c)). Aucun `{@html}` dans le dossier (`grep -rn '@html' frontend/src/lib/features/vat-returns` vide, au
Dev Agent Record).
**Surfaces laissées aux fiches sœurs** *(validation P1 ; attendues par 84-4b D-3, 84-5 D-5, 84-6b « Dépendances »)*,
chacune testée en Vitest : `canWriteVatReturns(role)`, **exporté** de `vat-returns-access.ts` (`Admin` ou
`Comptable`), **seule** condition d'écriture du dossier (aucune copie en ligne du test de rôle) ;
`VatReturnFiledView.svelte` (prop `vatReturn`, AC-8), vue en lecture seule d'une version déposée, réemployée par
84-4b pour une version passée (arbitrage A4) ; `vatReturnStatusLabel` couvre aussi
`superseded` (« Remplacée », pour l'historique de 84-4b) et `vatReturnKindLabel` les trois `kind` (`annual` :
« Concordance annuelle ») ; `VatBooksLockProposal.svelte` (props `booksLock`, `onDone`), l'étape 3 de l'AC-7,
réemployable par 84-4b et 84-5 ; `VatReturnFileDialog` accepte un `notice` facultatif (snippet rendu à l'étape 1,
pour la phrase du rectificatif de 84-4b) ; `VatFilingPanel` passe aux panneaux insérés aux repères (84-6b) les
rappels `onUpdated(vatReturn)` (remplace le décompte affiché) et `onStale()` (relit la liste puis le décompte) ;
l'aide E2E `fileVatReturnViaApi(ctx, year, period)` (module d'aides de D-6 (e), `frontend/tests/e2e/helpers/vat-form-fixtures.ts`, où 84-4b, 84-5 et 84-6b l'importent), qui prépare et dépose un décompte par
l'API et rend son identifiant — **seule** aide E2E « décompte déposé » de l'epic (aucun `helpers/vat-returns.ts`).

**AC-2 — La liste de l'année, lue une fois par année.** `listVatReturns(year)` (`GET /api/v1/vat-returns?year=`) à
chaque changement d'**année** de l'état, et après chaque geste réussi ou refusé d'une manière qui change l'état
(création, dépôt, suppression, `409 VAT_RETURN_DRAFT_EXISTS`, `409 VAT_RETURN_ALREADY_FILED`,
`409 VAT_RETURN_IMMUTABLE`, `409 OPTIMISTIC_LOCK_CONFLICT`, et **tout `404`** d'une route `…/vat-returns/{id}` :
décompte disparu, supprimé dans un autre onglet — 84-3a rend `404 VAT_RETURN_NOT_FOUND`, D-1 (e) ; l'écran ne
dépend pas du code) ; jamais au changement de période seule ni à l'ouverture d'un détail de chiffre.
**Réponse tardive ignorée** : une réponse dont l'année n'est plus celle de l'état est ignorée (jeton de requête,
patron `listSeq` de `OpenItemsScreen.svelte:103`). `getVatReturn(id)` lit le décompte courant de la période
(`currentReturnId`, ou `draftId` pour le brouillon) quand la période change ou après un geste ; même garde. Tests
Vitest : changer de période ne relit pas la liste ; deux changements d'année rapides, la première réponse arrivant la
dernière → seule la seconde s'affiche ; un geste réussi relit la liste puis le décompte.

### La vue d'ensemble de l'année

**AC-3 — Le statut de chaque période.** `VatFilingYearOverview` liste les `periods` de la réponse (84-3a AC-7), dans
leur ordre : le libellé de la période (`vatFormPeriodLabel(periodicity, number, year)`, fonction exportée de 83-2b,
périodicité lue au champ de tête `periodicity` de la réponse de `GET /vat-returns?year=`, D-1 (c)), le statut
(`filing.status` : `none` → « Non déposée », `draft` → « Brouillon », `filed` → « Déposée », `reopened` →
« Rouverte » ; une valeur inconnue s'affiche brute), la date du dépôt (`filedAt`, forme suisse) pour `filed` et
`reopened`, la révision quand elle dépasse 1 (« version 2 », même mot que 84-4b), et la mention « brouillon en cours » quand
`draftId` existe sur une période `reopened`. Une période indisponible (`available: false`) porte son motif (libellé
de 83-2b). La période choisie est marquée (`aria-current="true"`) ; chaque ligne est un lien vers l'adresse de cette
période (`buildVatFormSearch({ year, period })`, sans `box` ni `rate`), qui **pousse** une entrée d'historique comme
le sélecteur. Chaque statut a un repère visuel **et** un texte (aucune information portée par la seule couleur).
Année sans période (TDFN, aucune inscription) : liste vide, phrase `vat-returns-overview-empty`. Tests Vitest : année
trimestrielle (T1 déposé, T2 brouillon, T3 et T4 sans rien) ; mensuelle (douze lignes) ; semestrielle (deux) ;
annuelle (une) ; `reopened` avec
`draftId` ; statut inconnu brut ; clic → adresse de la période.

### Le panneau de la période

**AC-4 — Période sans dépôt : *Préparer le dépôt*.** Statut `none`, rôle `Admin` ou `Comptable` : un bouton
*Préparer le dépôt* (`vat-returns-prepare`) et une phrase qui dit ce qu'il fait (« fige les chiffres de la période
dans un brouillon, dont vous téléchargerez le fichier XML à déposer sur le portail de l'AFC »). Désactivé, avec la
raison sous le bouton (C-3b-9) : `formState.provisional` (« La période n'est pas terminée : le dépôt se prépare dès
le lendemain de son dernier jour. »), `!formState.served` (motif de 83-2b), `formState.blocking` (« Le formulaire
porte un avertissement à corriger avant le dépôt. » et le lien de 83-2b vers les lignes non comptées). Clic →
`createVatReturn(year, period)` (`POST /api/v1/vat-returns`, corps `{ year, period }`, `retry: false`), bouton
désactivé pendant l'appel ; succès → liste et décompte relus, le panneau passe au brouillon (AC-5) ; refus → message
du serveur (`errorMessageOf`) sous le bouton, `role="alert"`, et liste relue pour `VAT_RETURN_DRAFT_EXISTS` et
`VAT_RETURN_ALREADY_FILED`. Rôle `Consultation` : aucun bouton, la phrase « Aucun dépôt pour cette période. ».
Tests Vitest : bouton actif (période close, servie, sans bloquant) ; désactivé et raison pour chacun des trois cas ;
appel et corps ; succès ; chaque refus affiché ; Lecteur sans bouton. **Mutation prescrite** : retirer la condition
`provisional` → le test « désactivé, période non terminée » rougit.

**AC-5 — Le brouillon.** Statut `draft` (ou `reopened` avec `draftId`, C-3b-5) : titre « Brouillon de dépôt »
(`kind` `correction` : « Brouillon du rectificatif — version { $revision } »), créé le (`createdAt`, date et heure suisses),
les **chiffres du brouillon** en lecture seule par `VatFormFigures` (`interactive: false`, C-3b-4) dans une section
dépliable (repliée par défaut, intitulé « Chiffres figés dans le brouillon »), le montant dû ou à recevoir de
l'instantané (`totals.payableRounded`, au signe dit en toutes lettres : « à payer à l'AFC » / « à recevoir de
l'AFC » ; `amountDue` reste nul dans tout l'epic et n'est pas affiché ici : C-0-9, le montant confirmé ne s'écrit
qu'à la confirmation de l'utilisateur, et C-0-11, cette confirmation appartient à la story « Comptabiliser et payer »,
hors epic). Actions, rôle `Admin` ou `Comptable` :
- *Télécharger le XML* (AC-6) — aussi pour le Lecteur ;
- *J'ai déposé ce décompte* (AC-7) ;
- *Supprimer le brouillon* (AC-9).
Une phrase rappelle que le brouillon fige les chiffres au moment de sa création : « Si vous modifiez la période
ensuite, Kesh vous le signalera au dépôt. » Tests Vitest : chaque élément ; Lecteur : seulement le téléchargement ;
`correction` : titre à la révision.

**AC-6 — Le XML de l'instantané.** *Télécharger le XML* (`vat-returns-download-xml`) appelle
`downloadVatReturnXml(id)` : `apiClient.getBlob('/api/v1/vat-returns/{id}/xml', { retry: false })` (chaque succès
écrit une trace côté serveur, 84-3a C-3a-13), enregistre le fichier **sous le nom du serveur**
(`parseContentDispositionFilename` puis `triggerDownload` ; repli constant `kesh-vat-return.xml` si l'en-tête
manque), puis décode `Kesh-Vat-Xml-Report` par **la fonction de décodage de 83-5b** (dont le type de rapport s'étend d'un champ facultatif `matchesFiledSha256:
boolean | null`, sans changer le comportement du formulaire ; le décodage tolère les champs inconnus) et en affiche le
compte rendu par **le composant de 83-5b** (avertissements, remarque du portail sur 500/510 toujours présente) — D-7 : réemployés,
jamais recopiés. Si le compte rendu porte `matchesFiledSha256: false` (dépôt relu après une mise à jour qui change
les octets, 84-3a C-3a-17) : avertissement `role="status"` « Ce fichier n'a plus exactement l'empreinte de celui que
vous avez déposé (Kesh a été mis à jour depuis) ; le fichier que vous avez envoyé à l'AFC fait foi — gardez-le, ou
joignez-le au dépôt comme pièce. » (la pièce `xml_sent` n'est jointe que par l'utilisateur, 84-6a AC-1 ; Q-3a-3). Bouton désactivé pendant
l'appel ; échec → `errorMessageOf`. **Le XML se télécharge toujours depuis le décompte** (`…/vat-returns/{id}/xml`),
jamais depuis le formulaire du grand livre (`…/vat-periods/…/xml` de 83-5b, qui reste un aperçu, Q-3b-1). Tests
Vitest : URL appelée (`/vat-returns/{id}/xml`, jamais `/vat-periods/`), nom du serveur, repli, compte rendu affiché,
`matchesFiledSha256: false` → avertissement, `true` ou `null` → rien. **Mutation prescrite** : appeler l'URL du
formulaire (`…/vat-periods/{year}/{period}/xml`) → le test de l'URL rougit.

**AC-7 — « J'ai déposé ce décompte » : le dialogue.** `VatReturnFileDialog.svelte` (patron
`VatRecodingAcknowledgeDialog.svelte`), un seul dialogue à trois étapes :
1. **Confirmation** — titre « J'ai déposé ce décompte » ; il dit, dans cet ordre : « Confirmez seulement après avoir
   déposé le fichier XML sur le portail de l'AFC. » ; ce que le dépôt **gèle** : (a) « les écritures comptées dans ce
   décompte : ni leurs montants ni leurs codes TVA ne se modifient, et elles ne se suppriment plus, quelle que soit
   leur date » ; (b) « la période du { $start } au { $end } : aucune ligne codée n'y entre plus, ne s'y modifie ni ne
   s'y recode » ; (c) « les taux de TVA appliqués à ces écritures » ; ce qui **reste permis** : « le journal, le
   libellé, les comptes analytiques et le lettrage ; une écriture correctrice datée d'une période ouverte » ; et comment
   corriger : « en cas d'erreur, un administrateur peut rouvrir le décompte pour déposer un rectificatif ». Boutons
   *Annuler* et *J'ai déposé ce décompte* (`fileVatReturn(id, version, false)`, `retry: false`, bouton désactivé
   pendant l'appel).
2. **Brouillon périmé** (sur `409 VAT_RETURN_STALE`, C-3b-6) — titre « Vos livres ont changé depuis le brouillon » ;
   la liste des écarts de `details` (84-3a AC-10) : chaque chiffre qui diffère (`figures[]`, libellé du chiffre par
   la fonction exportée de 83-2b, montants « brouillon » et « grand livre » en forme suisse), les lignes par taux qui
   diffèrent (`rates`), les nombres de lignes ajoutées, retirées, modifiées (`linesAdded`, `linesRemoved`,
   `linesChanged` : leurs comptes, à la forme que rend 84-3a AC-10 — comptes et au plus vingt identifiants —, relevée à
   T0), l'en-tête (`header.uid`, `header.organisationName` sont des **booléens** : chacun vrai se dit « numéro TVA », « nom de la
   société »). **Réglage changé** (`details.settingsChanged: true`, le serveur ne recalcule alors rien : `figures`,
   `rates` et les comptes peuvent être vides ou absents, l'écran ne s'y attend pas) ou **recalcul impossible**
   (`details.reason` présent, libellé de 83-2b) : le motif, à la place de la liste des écarts ; le réglage changé
   (`settingsChanged`, `acknowledgeable: false`) n'a pas cette issue (**`acknowledgeable: false` se teste en premier** : son `reason.code` `settings_changed` ne passe pas par le libellé de 83-2b ; *amendé par C-0-20, passe (2)*), il montre la phrase de la clé
   `error-vat-return-stale-settings-changed` sans case ni bouton (C-0-20, AC-7 ci-dessus). Hors réglage changé,
   **la même issue** (C-0-15) : une
   case (`vat-returns-stale-ack`) « J'ai déposé les chiffres du brouillon ; je les enregistre tels quels. » et le
   bouton *Enregistrer le dépôt*, **désactivé tant que la case n'est pas cochée**, qui renvoie avec
   `acknowledgeStale: true` ; un avertissement `role="status"` (`vat-returns-stale-rectificatif-probable`) : « Ces
   chiffres diffèrent de vos livres : un décompte rectificatif sera probablement nécessaire. Gardez une copie du
   fichier que vous avez envoyé à l'AFC. » ; et la phrase « Les écarts entreront dans le décompte d'une période
   suivante, ou se corrigeront par un rectificatif. » (omise quand `settingsChanged`, branche sans bouton depuis C-0-20 : la phrase ne se dit plus que dans la branche accusable). *Annuler* ferme sans rien
   écrire ; le brouillon peut aussi se supprimer ensuite (AC-9).
3. **Verrou proposé** (après un `200` dont `booksLock.canAdvance`, C-3b-7) — « Le décompte est enregistré comme
   déposé. Avancer aussi le verrou de période jusqu'au { $date } ? Les livres seront fermés à toute écriture datée
   jusqu'à ce jour ; ce n'est pas nécessaire au gel du décompte, qui tient sans lui. » ; la borne actuelle si elle
   existe (« Verrou actuel : { $current } ») ; *Avancer le verrou* → `lockBooks(booksLock.proposedThrough)`
   (`settings.api.ts:74`), puis fermeture et message de succès (« Livres verrouillés jusqu'au … ») ; refus →
   message du serveur dans le dialogue, *Avancer* reste disponible ; *Pas maintenant* → fermeture, rien d'écrit.
   Sans `canAdvance`, le dialogue se ferme sur le succès — **sauf** si la réponse porte `staleAcknowledged: true`
   (C-0-15) : il montre alors, avant de se fermer (et au-dessus de la proposition du verrou quand `canAdvance`),
   l'avertissement `vat-returns-stale-rectificatif-probable` de l'étape 2 et *Fermer*, pour que l'utilisateur le lise.
   **Avis du dépôt** : quand la réponse du dépôt porte des `notices` non vides (forme `[{ code, params }]`, rendues
   par 84-4a pour un rectificatif et par 84-5 pour une concordance), le dialogue les affiche de la même façon
   (`role="status"`, avant de se fermer, au-dessus de la proposition du verrou), chacune par `vatReturnNoticeLabel`
   (`switch` sur le code) de `vat-returns-labels.ts`, **livrée par cette story** (C-3b-13) ; un code inconnu prend la
   phrase générique `vat-returns-notice-unknown` et un `console.warn`, comme 84-4b l'écrit — jamais le code brut, et
   jamais un `message` que le contrat `[{ code, params }]` ne porte pas.
Tout `409 OPTIMISTIC_LOCK_CONFLICT`, `409 VAT_RETURN_ALREADY_FILED` ou `404` (brouillon disparu, D-1 (e)) ferme le
dialogue sur le message du serveur et relit la liste (AC-2) ; toute autre erreur reste dans le dialogue
(`role="alert"`). Fermer le dialogue (Échap,
*Annuler*) n'envoie rien. Tests Vitest : textes de l'étape 1 (les trois gels et le « reste permis ») ; envoi sans
accusé ; 409 périmé → écarts listés, bouton désactivé puis actif après la case, renvoi avec
`acknowledgeStale: true` ; 409 périmé `settingsChanged: true` (listes vides ou absentes) et 409 avec `reason` →
phrase du réglage ou motif ; **(amendé par C-0-20)** 409 périmé `acknowledgeable: false`, `reason.code` `settings_changed` → phrase du réglage, aucune case, aucun bouton, aucun renvoi ; `acknowledgeable: true` → case et bouton ; refus
après l'accusé → message dans le dialogue, pas de nouvel envoi ; 200 avec `staleAcknowledged: true`
→ avertissement visible (avec et sans `canAdvance`) ; 200 avec des `notices` → chacune affichée avant la fermeture
(toute notice, aucun code de 84-4b encore livré, C-3b-13 → phrase générique `vat-returns-notice-unknown`, `console.warn`, sans clé brute), `notices` vide → rien ; 200 avec `canAdvance` → étape 3,
*Avancer* appelle `lockBooks` avec `proposedThrough`, *Pas maintenant* n'appelle rien ; 200 sans `canAdvance` →
fermeture ; refus de `lockBooks` affiché ; `404` → dialogue fermé, liste relue. **Mutations prescrites** : (a) envoyer `acknowledgeStale: true` dès la
première demande → le test « envoi sans accusé » rougit ; (b) activer *Enregistrer le dépôt* sans la case → le test
du bouton désactivé rougit ; (c) appeler `lockBooks` à la réussite du dépôt sans passer par l'étape 3 → le test
« *Pas maintenant* n'appelle rien » rougit ; (d) (C-0-20) ignorer `acknowledgeable` → le test « `settings_changed` : aucune case » rougit.

**AC-8 — Le décompte déposé, en lecture seule.** Statut `filed` (et `reopened`, AC-10) : `VatFilingPanel` rend
`VatReturnFiledView.svelte` (prop `vatReturn` : le détail de `GET /vat-returns/{id}` ; arbitrage A4), vue en lecture
seule d'une **version déposée**, sans appel réseau propre hors le téléchargement, réemployée telle quelle par 84-4b
pour une version passée. Elle porte : le statut (`vatReturnStatusLabel`, donc aussi « Remplacée ») ; le titre
« Décompte déposé »
(révision > 1 : « Rectificatif déposé — version { $revision } ») ; « Déposé le { $date } par { $author } » (`filedAt`
date et heure suisses, `filedByLabel` rendu par 84-3a au détail, D-1 (b), C-3b-11 ; libellé nul — utilisateur supprimé — : « Déposé le { $date } »,
clé à part, jamais un identifiant brut) ; empreinte du fichier (`xmlSha256`, police à chasse fixe, raccourcie par
`shortHash` (C-3b-14 : douze premiers caractères suivis de « … ») avec la valeur entière en `title` et lisible au lecteur d'écran) ; les **chiffres de
l'instantané** par `VatFormFigures` (`interactive: false`), **dépliés**, sous l'intitulé « Chiffres déposés » ; le
montant de l'instantané (comme AC-5) ; *Télécharger le XML* (AC-6) pour tous les rôles. Autour de la vue, le
panneau ajoute, pour la version courante seulement : la phrase « Ce décompte ne
se modifie plus et ne se supprime pas. Les écritures qu'il compte sont gelées. » et un renvoi « Verrou de période :
*Paramètres* → *Verrou de période* » (lien rendu aux seuls rôles qui ont accès à la page des paramètres, condition
relevée au code à l'étape 0). Aucun bouton d'écriture (ni dépôt, ni suppression). Repères `<!-- 84-4b : rouvrir,
historique -->` et `<!-- 84-6b : pièces -->` à la suite. Le formulaire du grand livre de 83-2b reste affiché
au-dessous (il peut différer : c'est l'état courant des livres) ; une phrase `vat-returns-filed-ledger-note` le dit
au-dessus du formulaire : « Le formulaire ci-dessous est calculé depuis vos livres actuels ; les chiffres déposés
sont ceux ci-dessus. ». Tests Vitest (`VatReturnFiledView.test.ts` pour la vue, `VatFilingPanel` pour l'entourage) :
chaque élément ; la vue rendue seule avec un `vatReturn` `superseded` (usage de 84-4b) ; aucun bouton d'écriture pour
aucun rôle ; chiffres de
l'instantané rendus (et non ceux du formulaire, fixture aux valeurs différentes). **Mutation prescrite** : rendre les
chiffres du formulaire au lieu de ceux de l'instantané → le test aux valeurs différentes rougit.

**AC-9 — Supprimer un brouillon.** *Supprimer le brouillon* (`Admin`, `Comptable`) ouvre
`VatReturnDeleteDialog.svelte` : pour un brouillon `initial` « Supprimer ce brouillon ? Rien n'a été déposé ; vous
pourrez en préparer un autre. » ; pour un brouillon `correction` (période `reopened`, C-3b-5) « Supprimer ce brouillon
de rectificatif ? Le décompte déposé reste inchangé ; vous pourrez préparer un autre rectificatif. » (clé à part,
jamais le texte de l'`initial`, qui serait faux) ; *Supprimer* → `deleteVatReturn(id, version)` (`DELETE
/api/v1/vat-returns/{id}`, corps `{ version }`) ; succès → liste relue, le panneau retombe sur le statut que rend la
liste (`none` après un `initial`, `reopened` après un `correction`) ; `409 VAT_RETURN_IMMUTABLE`,
`OPTIMISTIC_LOCK_CONFLICT` ou `404` → message du serveur, dialogue fermé, liste relue. Le bouton se décide sur le
statut **du décompte lu** (`getVatReturn(draftId ?? currentReturnId)`), non sur celui de la période : il n'existe que
pour un décompte au statut `draft` (jamais sur un dépôt, un `filed` ou un `superseded`). Tests Vitest : dialogue
`initial` et `correction` (textes distincts), appel et corps, succès (statut relu `none`, puis `reopened`), refus ;
aucun bouton de suppression sur `filed`, ni sur la version rouverte d'une période `reopened` (seul son brouillon
porte le bouton).

**AC-10 — Période rouverte (affichage seul).** Statut `reopened` (posé par 84-4a) : badge « Rouverte », la version
rouverte en lecture seule par `VatReturnFiledView` comme l'AC-8, plus « Rouverte le { $date } par { $author } : { $reason } » (`reopenedAt`,
`reopenedByLabel` — rendu par 84-3a au détail, D-1 (b) ; nul : variante sans auteur, comme l'AC-8 —, `reopenReason`
rendu échappé) et « Les écritures de la période se corrigent ; le dépôt du
rectificatif la refigera. » ; un brouillon présent (`draftId`) s'affiche au-dessus par l'AC-5 (C-3b-5). Aucun geste
de réouverture ni de rectificatif ici (84-4b). Tests Vitest : fixture `reopened` sans et avec `draftId`.

### Le formulaire d'écriture

**AC-11 — Les champs de TVA suivent `editPermission.vatAttributes`.** Dans `JournalEntryForm.svelte` : `vatFrozen =
isEdit && initialEntry?.editPermission !== undefined && initialEntry.editPermission.vatAttributes.verdict !==
'allowed'` (même forme qu'`amountsFrozen`, `:209-213`, voisine, doc-comment). Sous `vatFrozen` : `VatCodeSelect`
désactivé (condition ajoutée par `||` à celle de la TVA différée, `:1570`, sans la remplacer), base déclarée
désactivée, *Ajouter la ligne de TVA* non offert ; un avis `journal-entries-form-vat-frozen` dans le `<fieldset>`,
après celui des montants : « Les codes TVA de cette écriture ne se modifient pas : { $cause } » où `cause` =
`freezeCauseLabel(editPermission.vatAttributes.cause)` (84-2 : phrase du décompte déposé, dates suisses) ; cause
nulle → la phrase sans « : … ». Les deux gels se combinent : écriture **comptée** (`VAT_RETURN_FROZEN`) → montants et
TVA figés, journal, libellé et comptes analytiques modifiables ; écriture **sans code** datée d'une période déposée
(`VAT_PERIOD_FILED`, `lignes_codees: false`, 84-2 AC-2) → montants **modifiables**, TVA figée. Le serveur reste juge.
**Hors des gels de TVA, rien ne change** : la forme `!== 'allowed'` fige aussi la TVA sous verrou de période ou gel
complet, que le serveur refuse déjà pour un écrivain (84-2 AC-4 : « verrou de période (accusé = refus) ») — le test
du verrou le constate. Tests Vitest (`JournalEntryForm.vat-frozen.test.ts`, patron `…amounts-frozen.test.ts`) :
comptée → sélecteur de code, base déclarée désactivés, bouton absent, avis à la cause du décompte, champs de montant
désactivés, libellé actif ; sans code dans une période déposée → montants actifs, sélecteur désactivé ; sans gel →
rien de désactivé ; le `PUT` d'un libellé changé part sous `VAT_RETURN_FROZEN`. **Mutation prescrite** : retirer
`vatFrozen` du `disabled` du sélecteur → le test de l'écriture comptée rougit.

### Libellés, documentation, preuves

**AC-12 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc `# Story 84-3b`) :
toutes les clés `vat-returns-*` de l'écran (titres, statuts, boutons, phrases, dialogues, écarts, verrou proposé,
avertissement d'empreinte, `vat-returns-notice-unknown`) et `journal-entries-form-vat-frozen`. Repli Svelte égal à la valeur fr-CH
(`i18n-repli-divergent-actif.test.ts`) ; clés à variables aux mêmes variables dans les quatre locales
(`lib/shared/i18n-entrees-a-variables.test.ts`). Aucune clé composée (C-3b-8). `sitesTotal` (`i18n-keys.test.ts:1606`)
**relevé depuis le rouge de la garde** au gate de `front.sh`, commentaire daté de la story au patron des entrées
voisines (jamais additionné de confiance : l'ordre de fusion avec 83-2b, 83-3b, 83-5b et 84-2 décide du nombre) ;
`npm run lint-i18n-ownership` vert. Textes allemands vérifiés en Vitest (un rendu du panneau avec le catalogue
`de-CH`, patron de 83-2b AC-4). Aucun nom de code du jeu suisse ni numéro de chiffre écrit dans les textes ni dans
le dossier (chiffres libellés par les fonctions de 83-2b ; `grep -rnE "\b[2-9][0-9]{2}\b" frontend/src/lib/features/vat-returns/*.ts frontend/src/lib/features/vat-returns/*.svelte`
hors tests trié au Dev Agent Record).

**AC-13 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** `rapports-comptables.tex`, sous-section « Déposer un
décompte », `\label{sec:depot-tva}`, sous `sec:decompte-tva` (créée par 84-3a avec ses règles ; complétée ici
avec l'écran, sous ce seul titre et ce seul label — vérifié à l'étape 0, T0) : le statut des périodes ; préparer le dépôt (période terminée,
avertissements à corriger d'abord) ; le brouillon fige les chiffres ; télécharger le XML **du brouillon** et le
déposer sur le portail (le bouton *XML* du formulaire n'est qu'un aperçu des livres actuels, Q-3b-1) ; « J'ai déposé
ce décompte » et **ce que le dépôt gèle** (écritures comptées quelle que soit leur date, période pour les lignes
codées, taux) et ce qui reste permis ; le brouillon devenu différent des livres et l'accusé (l'accusé est possible quand le grand livre a changé, l'avertissement « rectificatif probable », C-0-15 ; refusé sans accusé quand le réglage de l'année a changé, C-0-20) ; le verrou de période
proposé (accepter ou ignorer, le gel tient sans lui, renvoi à `sec:verrou-periode` s'il existe, sinon au chapitre des
paramètres — relevé à l'étape 0) ; le décompte déposé en lecture seule ; la suppression d'un brouillon, jamais d'un
dépôt ; le Lecteur voit sans déposer ; l'empreinte qui peut différer après une mise à jour. Figures par
`\keshscreenshot{tva-depot-<état>.png}{légende}` (au moins `02`, `04`, `05`, `06`, `07` de l'AC-14), PNG copiés dans
`docs/manual/fr/screenshots/` (données de démonstration). `ecritures-comptables.tex` § `sec:modifier-ecriture`
(`:235`) : une phrase — sous gel d'un décompte déposé, le formulaire grise aussi les codes TVA et la base déclarée,
et le dit (renvoi à `sec:depot-tva` et à `sec:ecriture-lecture-seule`). Gardes G25, G26, G29
(`crates/kesh-api/tests/textes_coherents.rs`) vertes. Le prompt de la revue de code nomme le manuel et exige le
contrôle du PDF régénéré localement (non commité), aplati avant `grep` (règle du `CLAUDE.md`).

**AC-14 — Captures (thème clair).** Prises par la spec E2E (AC-15, fonction locale `capturePath`), une par état :
`01-statuts-de-l-annee`, `02-periode-a-deposer`, `03-preparer-desactive-periode-en-cours`, `04-brouillon`,
`05-confirmation-du-depot`, `06-brouillon-perime`, `07-verrou-propose`, `08-decompte-depose`,
`09-ecriture-comptee-formulaire`, `10-lecteur-decompte-depose` ; rangées dans
`kesh-gate-logs/epic-tva/epic-84/e843b/captures/`, jointes au Dev Agent Record et au prompt de revue. L'état
« rouverte » se capture seulement si 84-4a est fusionnée au moment du développement (`11-periode-rouverte`) ; sinon
84-4b la prend, et Vitest couvre l'AC-10 (écrit au Dev Agent Record).

**AC-15 — E2E neuf `frontend/tests/e2e/vat-returns.spec.ts`.** Mise en place par l'API, par les aides partagées avec
`vat-form.spec.ts` (D-6 (e)) : `seedTestState('with-company')` en `beforeAll` ; jeu suisse, inscription, et **deux**
années de TVA en méthode effective, trimestrielle, convenue — l'année **précédente** (`todayInZurich` − 1 an,
périodes terminées) et l'**année du jour** (période en cours, provisoire : parcours (1), capture 03), comme la mise
en place de 83-2b (AC-14) ; les **exercices** qui couvrent les dates des écritures (année précédente) et l'année du
jour ; codes retrouvés **par genre, chiffre et catégorie** (`GET /vat-codes`), jamais par leur nom. Écritures codées au
**quatrième trimestre** de l'année précédente (période terminée) : une vente au taux normal avec sa ligne de TVA, un
achat avec impôt préalable ; une écriture **sans code** datée du même trimestre ; au troisième trimestre, une vente
codée (suppression puis dépôt du brouillon, et verrou). **Aucun nettoyage des réglages TVA en `afterAll`** : un
décompte déposé les fige (`409 VAT_YEAR_FILED`) ; la spec suivante repart de `seedTestState`. Un **seul test
séquentiel** (`workers: 1`, état partagé). **Ordre imposé** : le verrou de période ne s'avance qu'**après** les gestes
sur les écritures du T4 — un verrou jusqu'à la fin du T4 rendrait le `PUT` du libellé refusé (`PERIOD_LOCKED` :
verrou = attributs « avec accusé », que l'écrivain refuse, `crates/kesh-core/src/accounting/freezes.rs:359`, doc
`:50`) et ferait du parcours (7) un test du verrou, non du gel du décompte. Parcours :
(1) `/vat?year=<précédente>&period=4` : vue d'ensemble, T4 « Non déposée » ; *Préparer le dépôt* actif ; la période
en cours de l'année du jour → *Préparer* désactivé avec sa raison (capture 03) ;
(2) *Préparer le dépôt* → brouillon ; vue d'ensemble « Brouillon » ;
(3) *Télécharger le XML* (`page.waitForEvent('download')`) : nom `suggestedFilename()` égal au `Content-Disposition` de
`GET /vat-returns/{id}/xml` lu par l'API dans le même test, contenu gardé ;
(4) par l'API, modification du montant de la vente comptée (permise avant le dépôt) ; *J'ai déposé ce décompte* →
étape 1 (texte des gels vérifié), confirmer → étape « brouillon périmé » : chiffre 200 listé, *Enregistrer le dépôt*
désactivé, case cochée, avertissement « rectificatif probable » visible → actif → enregistré (la réponse porte
`staleAcknowledged: true`, l'avertissement reste lu avant la fermeture) ;
(5) étape du verrou : la borne proposée = fin du T4 (capture 07) ; *Pas maintenant* → `GET /companies/current` porte
`booksLockedThrough` **inchangé** (nul) — rien d'écrit ;
(6) panneau « Décompte déposé » : date, auteur (`admin`), chiffres de l'instantané **égaux** au `figures` de
`GET /vat-returns/{id}` ; `sha256` du fichier téléchargé en (3) **égal** à `xmlSha256` du décompte (le XML est
celui de l'instantané) ; vue d'ensemble « Déposée » ;
(7) la vente comptée : fiche de l'écriture → *Modifier* → montants et code TVA désactivés, avis
`journal-entries-form-vat-frozen` à la cause du décompte (capture 09) ; `PUT` par l'API d'un montant changé → `409
VAT_RETURN_FROZEN` ; `PUT` du seul libellé → `200` ;
(8) T3 : *Préparer* → brouillon → *Supprimer le brouillon* → confirmer → « Non déposée » ; puis *Préparer* de
nouveau → *J'ai déposé ce décompte* → confirmer (aucun écart) → étape du verrou, borne proposée = fin du T3 →
*Avancer le verrou* → `GET /companies/current` porte `booksLockedThrough` égal à la fin du T3 (les écritures du T4,
postérieures, restent hors du verrou) ;
(9) rôle `Consultation` (`createUser`) : la vue d'ensemble et le décompte déposé s'affichent, *Télécharger le XML*
présent, aucun bouton *Préparer*, *J'ai déposé*, *Supprimer* (capture 10) ;
(10) axe à zéro violation sur le panneau déposé et sur le dialogue de l'étape 1.
Spec ajoutée à la liste de `e2e.sh` du gate ; `docs/testing.md` § des échecs attendus inchangé. Aucune donnée
personnelle ni nom réel dans les fixtures.

## Tâches

- [x] **T0 — Étape 0 : recontrôle des dépendances** (Change Log, ligne lue citée) : D-1 à D-7 ; si 83-2b n'est pas
      fusionnée dans `epic/tva-4-depots` : **arrêt**, signalé à l'orchestrateur (la story ne s'écrit pas sur la
      fiche seule). Relever la condition d'accès à *Paramètres* (AC-8), l'existence de `sec:verrou-periode` et celle
      de la sous-section « Déposer un décompte », `\label{sec:depot-tva}`, posée par 84-3a (AC-13).
- [x] **T1 — Tests d'abord** : Vitest du dossier `vat-returns/` (AC-2 à AC-10), `JournalEntryForm.vat-frozen.test.ts`
      (AC-11), test de non-régression de `VatFormFigures` (AC-4 de 83-2b inchangé) ; spec E2E (AC-15) ; tous rouges
      sans le code.
- [x] **T2 — Extraction `VatFormFigures.svelte`** (C-3b-4), sans changement de comportement ; tests de 83-2b verts sans
      changement d'assertion (déclaré au Change Log, nombre de tests aux deux bornes).
- [x] **T3 — Dossier `vat-returns/`** : types, API, libellés, vue d'ensemble, panneau, vue en lecture seule
      `VatReturnFiledView` (AC-8), dialogues (AC-1 à AC-10, avis du dépôt de l'AC-7) ; `vatReturnNoticeLabel` réduit au repli (C-3b-13), `shortHash` (C-3b-14) ;
      branchement dans `VatFormScreen.svelte` (une balise, un import) ; surfaces laissées aux fiches sœurs (AC-1).
- [x] **T4 — Formulaire d'écriture** (AC-11).
- [x] **T5 — i18n** quatre locales, `sitesTotal` relevé par la garde (AC-12).
- [x] **T6 — Manuel** (`.tex`, PNG) (AC-13).
- [x] **T7 — E2E et captures** (AC-14, AC-15).
- [x] **T8 — Mutations** des AC-4, AC-6, AC-7 (a, b, c), AC-8, AC-11 jouées et consignées (rouge constaté, code
      rétabli).
- [x] **T9 — Gates** au dernier commit de code : `front.sh 3b final` ; gate ciblé `binary(textes_coherents)` par
      `lourd.sh` (manuel, G25/G26/G29) ; E2E partiel `vat-returns.spec.ts`, `vat-form.spec.ts` (non-régression de
      l'extraction) et `journal-entry*.spec.ts` touchés par le formulaire, sous `place.sh 2` (`e2e.sh 3b final <port>
      …`) ; **`nextest.sh 3b final` complet exigé** : les catalogues `.ftl` de `kesh-i18n` (`crates/kesh-i18n/locales/`) sont lus par des tests Rust (comme 84-4b T11) et le dernier commit de code d'une story passe la nextest complète (consignes communes). Chiffres déclarés tels qu'ils ont tourné. Notes de version reportées.

## Dev Notes

### Ce que cette story ne fait pas
- Aucune route, aucun calcul serveur (84-3a), aucun gel (84-2), aucune réouverture ni rectificatif ni historique
  (84-4b), aucune concordance (84-5), aucune pièce ni référence RF (84-6b), aucune écriture de décompte (hors epic,
  C-0-3).
- Aucun calcul de chiffres côté client : l'écran affiche ce que rendent les routes ; les écarts du brouillon périmé
  viennent du serveur.
- `books_locked_through` ne s'écrit que par le geste existant `lockBooks`, sur un clic explicite (C-3b-7).

### Séquence de l'écran
```text
année choisie → listVatReturns(year)          (garde : jeton d'année)
période choisie → filing = periods[n].filing
  none     → bouton Préparer (rôle, formState) → POST / → relire
  draft    → getVatReturn(draftId) → panneau brouillon (XML, J'ai déposé, Supprimer)
  filed    → getVatReturn(currentReturnId) → lecture seule (XML)
  reopened → getVatReturn(currentReturnId) [+ draftId → panneau brouillon]
J'ai déposé → POST /{id}/file {version}
  409 STALE → étape 2 (ack ?) → POST /{id}/file {version, acknowledgeStale: true}
  200 → booksLock.canAdvance ? étape 3 (lockBooks | rien) : fermer → relire
```

### Pièges
- **`revision` ≠ `version`** (C-0-4) : `version` (verrou optimiste) part dans les corps ; `revision` s'affiche.
- La garde de réponse tardive vaut aussi pour `getVatReturn` (une période quittée pendant la lecture).
- Montants : chaînes de l'API, formatées comme l'écran du décompte (`formatReportAmount`) ; jamais de `number`.
- Le dialogue ne se ferme pas sur une erreur autre que celles de l'AC-7 : la saisie (case d'accusé) ne se perd pas.
- `reopenReason`, `filedByLabel` : données de l'utilisateur, rendues échappées (aucun `{@html}`).
- L'extraction de `VatFormFigures` ne change ni les `data-testid` ni les rôles ARIA de 83-2b (la spec `vat-form`
  les lit).
- Le formulaire d'écriture : ajouter `vatFrozen` **à côté** des conditions existantes ; ne pas toucher le parcours de
  création (`isEdit` faux : rien ne change).

### Fichiers
- Neufs : `frontend/src/lib/features/vat-returns/{vat-returns.types.ts, vat-returns.api.ts, vat-returns-labels.ts,
  vat-returns-access.ts, VatFilingSection.svelte, VatFilingYearOverview.svelte, VatFilingPanel.svelte,
  VatReturnFiledView.svelte, VatReturnFileDialog.svelte, VatBooksLockProposal.svelte, VatReturnDeleteDialog.svelte}` et leurs tests ; `frontend/src/lib/features/vat-form/VatFormFigures.svelte` (extrait, C-3b-4) ;
  `frontend/src/lib/features/journal-entries/JournalEntryForm.vat-frozen.test.ts` ;
  `frontend/tests/e2e/vat-returns.spec.ts` ; PNG `docs/manual/fr/screenshots/tva-depot-*.png`.
- Modifiés : `frontend/src/lib/features/vat-form/VatFormScreen.svelte` (extraction, import, une balise) ;
  `JournalEntryForm.svelte` ; `crates/kesh-i18n/locales/*/messages.ftl` ; `frontend/src/lib/shared/i18n-keys.test.ts`
  (`sitesTotal`) ; `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `ecritures-comptables.tex` ; le
  module d'aides E2E (D-6 (e) ; `fileVatReturnViaApi`).
- Non touchés : `crates/kesh-api/` (libellés d'auteur, périodicité, `404 VAT_RETURN_NOT_FOUND` livrés par 84-3a, D-1)
  et `docs/api-external.md`.

### Tests
- Vitest : `i18nMsg` simulé par son repli (patron des tests du formulaire) ; API simulée par `vi.mock` du module
  `vat-returns.api` ; `authState.login({ …, role })` pour chaque rôle ; dialogues rendus par `@testing-library/svelte`.
- E2E : montage du `CLAUDE.md` (§ *E2E*, `KESH_COOKIE_SECURE=false`) par `e2e.sh` ; aucune date en dur
  (`todayInZurich`).

## Dépendances (à recontrôler à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 84-3a | **Dépendances satisfaites par la fiche 84-3a** (harmonisation de l'epic ; à recontrôler au code à l'étape 0). (a) Les routes et réponses de ses AC-1, AC-2, AC-5, AC-7, AC-9, AC-10, AC-13 : `GET /?year=` → `{ year, periodicity, periods: [{ number, calendarFrom, calendarTill, from, till, provisional, available, unavailableReason, filing: { status, currentReturnId, revision, filedAt, draftId } }], returns: [...] }` ; `GET /{id}` → le décompte (camelCase, `figures`, `suppliesPerRate`, `acquisitions`, `totals`, `roundPayableTo5ct` **à la même forme que `…/form`**, `kind`, `revision`, `status`, `version`, `createdAt`, `filedAt`, `filedBy`, `filedByLabel`, `xmlSha256`, `reopenedAt`, `reopenedBy`, `reopenedByLabel`, `reopenReason`) ; `POST /` corps `{ year, period }` → 201 ; `POST /{id}/file` corps `{ version, acknowledgeStale? }` → `200 { vatReturn, staleAcknowledged, booksLock: { current, proposedThrough, canAdvance }, notices }` (`notices` = `[{ code, params }]`, vide pour un dépôt initial, rempli par 84-4a et 84-5 ; affichées par l'AC-7) ; `409 VAT_RETURN_STALE` `details { figures: [{ box, snapshot, ledger }], rates, linesAdded, linesRemoved, linesChanged, header: { uid, organisationName }, settingsChanged, reason?, acknowledgeable }` (`figures`, `rates` et comptes éventuellement vides si `settingsChanged`). **C-0-15, arbitrage A5, amendés par C-0-20** : `acknowledgeable` reste au corps ; il vaut `false` pour `reason.code` `settings_changed` (84-3a C-3a-27, code livré `depots_tva.rs` `Ecarts::acknowledgeable`), `true` sinon, et l'écran le **lit** (C-3b-6, amendé) ; `POST /{id}/file` avec `acknowledgeStale: true` est accepté **quel que soit le motif du périmé, sauf le réglage de l'année changé ou supprimé** (recalcul impossible, inscription retirée, en-tête changé) ; le refus de certitude (version optimiste périmée, décompte non brouillon, période déjà déposée) reste celui de 84-3a ; `200` du dépôt : `staleAcknowledged` lu (AC-7) ; `DELETE /{id}` corps `{ version }` → 204 ; `GET /{id}/xml` avec `Content-Disposition` et `Kesh-Vat-Xml-Report` portant `matchesFiledSha256`. (b) **Libellé de l'auteur** : `filedByLabel` et `reopenedByLabel` (nom d'utilisateur, patron `actorLabel` de l'audit, nuls pour un utilisateur supprimé) sont rendus par 84-3a au détail `GET /{id}` (et à la liste `returns[]` par 84-4a) ; 84-3b n'écrit rien côté serveur. (c) La **périodicité** de l'année est le champ de tête `periodicity` de `GET /?year=` : l'écran libelle les périodes sans second appel. (d) Les messages des refus traduits côté serveur dans les quatre locales (84-3a AC-16). (e) Introuvable ou d'une autre société : 84-3a rend `404 VAT_RETURN_NOT_FOUND { vatReturnId }` (C-0-10) ; l'écran traite tout `404` de ces routes comme « décompte disparu » et relit la liste, sans dépendre du code. |
| **D-2** | 84-2 | `editPermission.vatAttributes` porte le verdict et la cause des gels de TVA (`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `details { vatReturnId, periodStart, periodEnd }`, plus `attempted` au refus HTTP de `VAT_PERIOD_FILED`, 84-2 AC-7) ; `FreezeCauseCode` et `freezeCauseLabel` (`edit-permission-messages.ts`) en ont les bras (84-2 AC-10) ; table de 84-2 AC-2 (écriture sans code dans une période déposée : `amounts` permis, `vatAttributes` refusé) ; `PUT` d'un montant d'une écriture comptée → `409 VAT_RETURN_FROZEN`, `PUT` du seul libellé → 200 (84-2 C-2-3). Si 84-2 n'est pas fusionnée au développement : AC-11 et le parcours (7) de l'E2E attendent (arrêt partiel signalé). |
| **D-3** | 84-1 | Les trois tables inscrites à `TABLES_TO_TRUNCATE` (le `seedTestState` des E2E les vide) ; rien d'autre. |
| **D-4** | 84-4a | Le statut `reopened`, `reopenedAt`, `reopenReason`, et un brouillon `correction` rendu par `filing.draftId` sur une période rouverte (84-3a AC-7) ; le dépôt d'un `correction` par `POST /{id}/file` (84-3a D-5). Cette story n'appelle aucune route de 84-4a. |
| **D-5** | 84-4b, 84-6b | **Ce que 84-3b laisse** : le panneau générique sur `kind` (C-3b-5), les repères `<!-- 84-4b : rouvrir, historique -->` et `<!-- 84-6b : pièces -->` dans `VatFilingPanel.svelte` ; `VatReturnFiledView.svelte` (prop `vatReturn`, rendue par `VatFormFigures` `interactive: false`) pour lire une version passée, sans extraction par 84-4b (arbitrage A4) ; `VatReturnFileDialog` réemployé pour déposer un rectificatif (84-4b n'en écrit pas un second ; prop `notice` ; il affiche les `notices` de la réponse du dépôt par `vatReturnNoticeLabel` de 84-4b dès qu'elle existe) ; les surfaces de l'AC-1 (`canWriteVatReturns` exporté de `vat-returns-access.ts`, libellés de statut et de `kind` complets, `VatBooksLockProposal` — aussi pour 84-5 —, rappels `onUpdated(vatReturn)`/`onStale()` passés par `VatFilingPanel`, aide E2E `fileVatReturnViaApi(ctx, year, period)` de `frontend/tests/e2e/helpers/vat-form-fixtures.ts`, seule aide « décompte déposé »). 84-6b ajoute ses pièces à l'endroit du repère. Les décomptes `annual` (période `0`, 84-5) de `returns[]` ne sont pas affichés ici (aucune période ne les porte) : 84-5 les montre. |
| **D-6** | 83-2b | Fusionnée dans la branche avant le développement (reprise de `epic/tva-3-xml`). Attendus exacts : (a) `VatFormScreen.svelte` et la page `/vat` ; (b) `vat-form-url.ts` exportant `buildVatFormSearch` et `parseVatFormUrl` ; (c) `vat-form-labels.ts` exportant `vatFormPeriodLabel(periodicity, number, year)`, une fonction de libellé de **tout** chiffre (si seule la table `VAT_FORM_BOX_LABELS` et le renvoi interne à `formBoxLabel` existent, une fonction `vatFormBoxLabel(box)` s'y ajoute, dans `vat-form/`, sans clé neuve), et le libellé d'un motif d'indisponibilité (`VAT_FORM_UNAVAILABLE_LABELS` ou sa fonction) ; (d) `vat-form.types.ts` exportant les types de chiffres (`figures`, `suppliesPerRate`, `acquisitions`, `totals`) et de période ; (e) une mise en place E2E réutilisable (jeu suisse, inscription, année, exercice, écritures codées, codes par genre et chiffre) — si elle vit dans `vat-form.spec.ts`, elle en est extraite dans `frontend/tests/e2e/helpers/vat-form-fixtures.ts`, sans changer `vat-form.spec.ts` d'autre façon ; (f) l'état de la vue connu pour `formState` (servi, avertissement bloquant, provisoire, motif) et le lien vers les lignes non comptées (AC-6 de 83-2b) réemployable ; (g) le formulaire rendu par un bloc extractible en `VatFormFigures` (C-3b-4). |
| **D-7** | 83-5b | Fusionnée avant le développement : la fonction de décodage de l'en-tête `Kesh-Vat-Xml-Report` et le composant (ou bloc) qui affiche le compte rendu (avertissements, remarque du portail), réemployés pour le XML d'un décompte (le type du rapport reçoit le champ facultatif `matchesFiledSha256` de 84-3a, AC-6 ci-dessus) ; si le compte rendu est écrit en ligne dans `VatFormScreen.svelte`, il en est extrait (`VatXmlReport.svelte`, `vat-form/`) sans changement de comportement (tests de 83-5b verts). Le bouton *XML* du formulaire reste celui de 83-5b (Q-3b-1). |

## Inventaire des sites non résolus (AC qui ferment une classe)

- **XML déposé tiré d'ailleurs que de l'instantané** (AC-6) : les sites de l'écran qui téléchargent un XML pour un
  décompte sont clos à un — `downloadVatReturnXml` — appelé par le panneau (brouillon, déposé, rouvert) ;
  `grep -rn "vat-periods" frontend/src/lib/features/vat-returns` attendu vide (hors libellé de période par la fonction
  de 83-2b), au Dev Agent Record. Angle mort assumé : le bouton *XML* du formulaire (83-5b), aperçu des livres, que
  le manuel distingue (Q-3b-1).
- **Champs de TVA modifiables sous gel** (AC-11) : ensemble clos des contrôles du formulaire qui écrivent un attribut
  de TVA en modification — sélecteur de code (`VatCodeSelect`), base déclarée, *Ajouter la ligne de TVA* ; l'assistant
  TVA est absent en modification. Relevé à l'étape 0 par `grep -n "chooseCode\|setDeclaredBase\|addTaxLine\|line.vat" JournalEntryForm.svelte`,
  chaque site classé « figé sous `vatFrozen` » ou « hors modification » au Dev Agent Record. Angle mort assumé : le
  geste « Modifier les attributs » (`LineAttributesDialog`, Epic 82) suit sa propre offre (`line-attributes-offer.ts`,
  `vatOpen`), à vérifier au code qu'elle lit `vatAttributes` (relevé, non modifié ici sauf écart, alors écrit).

## Règle de splitting — aucune dérogation nécessaire

*(Récrit à la validation P1, sur le décompte des reprises croisées de l'epic.)* Au sens de la règle (crates Rust,
paquets npm), la story touche `frontend` (un paquet npm : dossiers `vat-returns/`, `vat-form/`, `journal-entries/`,
spec E2E) et `kesh-i18n` (catalogues) — **deux modules** ; `docs/` n'est pas un
module. Sous le seuil de cinq : ni dérogation ni découpage. La dispersion dans le frontend (trois dossiers) reste un
point d'attention de la revue de code (passes ciblées par fichier en fin de boucle). *(La rédaction d'origine comptait
les dossiers du frontend comme des modules — « cinq, six au repli » — et proposait un découpage 84-3b1 / 84-3b2,
retiré.)*

## Notes de version (à assembler à la release)

- **Déposer un décompte de TVA depuis l'écran** : *Mensuel* → *Décompte TVA* montre le statut de chaque période de
  l'année (non déposée, brouillon, déposée, rouverte). *Préparer le dépôt* fige les chiffres d'une période terminée ;
  le fichier XML du brouillon se télécharge pour le portail de l'AFC ; *J'ai déposé ce décompte* l'enregistre après
  une confirmation qui dit ce que le dépôt gèle, signale un brouillon devenu différent des livres (accusé explicite)
  et propose d'avancer le verrou de période, sans l'imposer. Un décompte déposé se lit tel qu'il a été déposé (chiffres,
  date, auteur, fichier). Le Lecteur voit, ne dépose pas.
- Le formulaire d'une écriture comptée dans un décompte déposé grise aussi ses codes TVA, et dit pourquoi.

## Choix autonomes et questions produit

Choix : C-3b-1 à C-3b-14 ci-dessus (à reporter au registre).

- **Q-3b-1** — Le bouton *XML* du formulaire (83-5b), tiré des livres actuels, reste à côté du XML du brouillon ;
  faut-il le retirer ou le libeller « aperçu » une fois le dépôt possible, pour qu'on ne dépose pas le mauvais
  fichier ? Suivi : gardé tel quel (il sert de contrôle avant le brouillon, et pour un dépôt hors Kesh) ; le manuel dit
  lequel déposer ; proposé de le libeller « aperçu » dans 84-7 si le mainteneur le veut. La case *Décompte
  rectificatif* du même bouton (83-5b AC-13, type 2 tiré des livres) relève du même aperçu ; le rectificatif à
  déposer est celui de l'instantané (84-4b).
- **Q-3b-2** — Le verrou de période n'est proposé qu'une fois, juste après le dépôt (C-3b-7) ; faut-il le reproposer
  à chaque ouverture d'un décompte déposé tant que le verrou est en deçà ? Suivi : non (proposer, jamais insister ;
  le renvoi aux paramètres suffit).
- **Q-3b-3** — Le dialogue de dépôt n'exige pas de confirmation saisie (taper la période, par exemple) : la
  confirmation et la liste des gels suffisent-elles, sachant que seule une réouverture par l'administrateur défait le
  geste ? Suivi : oui (patron des autres confirmations de Kesh).
- **Q-3b-4** — Un brouillon périmé dont seul l'en-tête a changé (nom de la société) exige aussi l'accusé (84-3a
  AC-10 (iv)) ; l'écran le présente comme les autres écarts. Convient-il ? Suivi : oui (le serveur décide).
- **Q-3b-5** *(validation P1, tranchée par C-0-15 à la validation P2)* — Un brouillon périmé dont le réglage de
  l'année a changé n'est plus refusé : le dépôt enregistre un fait (le fichier est déjà parti au portail), il se fait
  avec l'accusé, sur l'instantané, avec l'avertissement « rectificatif probable » (écrit à l'audit par le serveur,
  repris depuis par 84-3a, arbitrage A5). Phrase `vat-returns-stale-already-sent` retirée au profit de
  `vat-returns-stale-rectificatif-probable` ; plus de branche « non accusable » à l'écran. *(Amendé par C-0-20 : la branche « non accusable » revient pour le seul réglage de l'année changé ou supprimé, `acknowledgeable: false`, clé `error-vat-return-stale-settings-changed` ; AC-7.)*

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), en autonomie, skill `bmad-dev-story` non chargée (le prompt de
l'orchestrateur et la fiche suffisaient ; même déroulé : T0, tests, code, gates, record).

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-84/e843b/` : `check.log`, `check2.log` (svelte-check,
lint), `vitest1.log` à `vitest5.log` (Vitest ciblé), `mutations.log` (T8), `front1/`, `final/` et `final2/`
(`front.sh`), `final.log` et `final2.log` (nextest complète), `nx-i18n.log`, `clippy.log`, `e2e1/` à `e2e3/` et
`e2e-final/` (Playwright). Captures : `kesh-gate-logs/epic-tva/epic-84/84-3b/captures/` (et `captures-final/`
du dernier passage E2E ; `captures/vat-form-non-regression/` : celles de `vat-form.spec.ts`, non-régression).

### Completion Notes List

**Étape 0 (T0)** — lignes lues, ce que j'en fais :
- D-6 (83-2b) : fusionnée — `frontend/src/lib/features/vat-form/VatFormScreen.svelte`, `routes/(app)/vat/+page.svelte`,
  `vat-form-url.ts` (`buildVatFormSearch`, `parseVatFormUrl`), `vat-form-labels.ts` (`vatFormPeriodLabel`,
  `vatFormBoxLabel`, `vatFormUnavailableLabel`, `vatFormRateLineLabel` déjà exportées : aucune fonction ajoutée),
  `vat-form.types.ts` (types de chiffres et de période). Mise en place E2E **dans** `vat-form.spec.ts` : extraite dans
  `tests/e2e/helpers/vat-form-fixtures.ts` (`creerCompte`, `compteDeRole`, `saisir`, `codesDeRecette`), la spec
  ne change pas autrement (import, appels). D-7 (83-5b) : fusionnée — `decodeVatXmlReport` (`vat-xml.api.ts`) ; le
  compte rendu était écrit en ligne dans `VatFormXmlExport.svelte` : extrait dans `vat-form/VatXmlReport.svelte`
  (avec `vatXmlFindingMessage`), tests de 83-5b verts sans changement (10 tests aux deux bornes).
- D-1 (84-3a) : relu au code — `services/depots_tva.rs` (`DepotsDeLAnnee` avec `periodicity` en tête, `StatutDepot`,
  `DetailDuDepot` avec `filedByLabel`/`reopenedByLabel`, `Ecarts` : `linesAdded/Removed/Changed` **nombres**,
  `lineIds`, `rates[].list` ∈ `suppliesPerRate | acquisitions`, `reason { code, reason? }`, `acknowledgeable` posé par
  `errors.rs:5289`) ; `routes/vat_returns.rs` (réponse du dépôt `{ vatReturn, staleAcknowledged, booksLock, notices }`,
  `notices: []`) ; `CompteRenduDuDepot.matchesFiledSha256`. Les types de `vat-returns.types.ts` les recopient.
- D-2 (84-2) : fusionnée — `FreezeCauseCode` porte `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` ; `freezeCauseLabel`
  (`edit-permission-messages.ts`) en a les bras ; l'E2E (7) constate `409 VAT_RETURN_FROZEN` et `200` du libellé.
- D-3 (84-1) : le `seedTestState` vide les trois tables (constaté : la spec repart d'une base sans décompte).
- D-4 (84-4a) : **non fusionnée** dans `epic/tva-4-depots` à la tête de développement → la capture
  `11-periode-rouverte` n'est pas prise (84-4b la prendra) ; l'AC-10 est couverte par Vitest (`VatFilingPanel.test.ts`).
- AC-8, accès à *Paramètres* : `routes/(app)/+layout.svelte:176` met `/settings` dans les entrées de tous les rôles, et la
  section *Verrou de période* (`settings/+page.svelte:1163`) n'est pas conditionnée au rôle → lien rendu à tous.
- AC-13 : `\label{sec:verrou-periode}` existe (`ecritures-comptables.tex:658`) ; la sous-section « Déposer un
  décompte », `\label{sec:depot-tva}`, posée par 84-3a (`rapports-comptables.tex:597`), est complétée sous ce seul titre.
- `reprises-croisees.md` (l. 14, 20, 29, 30, 36, 37, 39, 40, 44, 45, 49, 53, 58, 62, 64, 65) et `interfaces-partagees.md`
  § 3 et § 7 : noms livrés tels quels (`canWriteVatReturns`, `VatFilingSection`, `VatFilingPanel` avec `onUpdated`/
  `onStale`, `VatReturnFileDialog` avec `notice`, `VatBooksLockProposal`, `VatReturnDeleteDialog`,
  `VatReturnFiledView`, `vatReturnStatusLabel`, `vatReturnKindLabel`, `vatReturnNoticeLabel` + `VAT_RETURN_NOTICE_CODES`
  vide, `shortHash` dans `vat-returns-labels.ts`, `fileVatReturnViaApi` dans `helpers/vat-form-fixtures.ts`) ; repère
  `<!-- 84-6b : pièces (brouillon) -->` ajouté dans la branche brouillon (reprise l. 40). La table de l'harmonisation
  écrit encore `acknowledgeable` « toujours `true` » (§ 3) : C-0-20 l'emporte (consigne du prompt), l'écran le lit.
- Inventaire des sites qui écrivent un attribut de TVA en modification
  (`grep -n "chooseCode\|setDeclaredBase\|addTaxLine\|line.vat" JournalEntryForm.svelte`) : `VatCodeSelect` (`onchoose`
  → `chooseCode`) — **figé sous `vatFrozen`** (`disabled`) ; base déclarée (`setDeclaredBase`) — **figée** ;
  *Ajouter la ligne de TVA* (`addTaxLine`) — **non offert** sous `vatFrozen` ; la proposition de code au changement de
  compte (`chooseCode` interne, l. 583) — hors d'atteinte sous gel des montants (comptes figés), et sous le seul gel de
  période (`VAT_PERIOD_FILED`, écriture sans code) un changement de compte peut proposer un code : le serveur le refuse
  (`409 VAT_PERIOD_FILED`), angle mort assumé ; l'Assistant TVA est absent en modification. `LineAttributesDialog` :
  `line-attributes-offer.ts:90` lit `vatAttributes` (`vatOpen`), non modifié.

**Ce qui a été livré** : AC-1 à AC-15, dans l'ordre de la fiche (dossier `vat-returns/`, extraction de
`VatFormFigures.svelte` et de `VatXmlReport.svelte`, branchement par une balise et un import dans
`VatFormScreen.svelte`, formulaire d'écriture, i18n, manuel, E2E, captures).

**Gates réellement exécutés** (chiffres tels qu'ils ont tourné) :
- `cargo fmt --all -- --check` : vert (à `92d747dc9`).
- `svelte-check` : 0 erreur (`check2.log`, 5829 fichiers) ; `lint-i18n-ownership` : rouge au premier passage (clé
  `vat-form-warnings-show-uncounted` employée depuis `vat-returns/`), corrigé par une clé propre
  `vat-returns-prepare-show-uncounted`, vert ensuite (`front.sh`).
- Vitest ciblé : `vitest1` 291/293 (deux rouges corrigés : relecture de liste à la mise à jour des propriétés,
  simulation d'un rejet après `mockReset`), puis `vitest5` 146/146 (gardes i18n et dossier).
- **T8, mutations** (`mutations.log`, toutes appliquées ensemble puis rétablies par `git checkout` des fichiers et une
  édition) : AC-4 (`provisional` retiré) → « désactivé, période non terminée » rouge ; AC-6 (URL du formulaire) →
  « XML : URL du décompte » rouge ; AC-7 (a) accusé dès la première demande → « envoi sans accusé » rouge ; (b) bouton
  actif sans la case → « écarts listés ; bouton désactivé… » rouge ; (c) `lockBooks` à la réussite → « Pas maintenant :
  rien d'écrit » rouge ; (d) `acknowledgeable` ignoré → « `acknowledgeable: false` … aucune case » rouge ; AC-8
  (chiffres de l'instantané remplacés) → « chiffres de l'instantané, et non ceux du formulaire » rouge ; AC-11
  (`vatFrozen` retiré du sélecteur) → trois tests de `JournalEntryForm.vat-frozen.test.ts` rouges. 10 rouges, 81 verts.
- `front.sh 3b front1` : check, lint, build verts ; test:unit 8268/8272 (les compteurs `sitesTotal` 4938 → **5019**,
  `CANDIDATES_ATTENDUES` 229 → **232** / `conforme` 203 → **206**, et la garde du soulignement — lien de la vue
  d'ensemble — relevés ou corrigés). `front.sh 3b final` (à `1356829a1`) : **check 0, lint vert, test:unit vert, build
  vert**.
- nextest complète `final` (à `1356829a1`) : **8646 exécutés, 8642 passés, 4 échecs, 27 ignorés** — les quatre gardes
  de `kesh-i18n/src/loader.rs` sur mes valeurs (lieu « Blocco del periodo » non réel en it-CH, verbe du panneau
  « geschlossen » en de-CH, phrase de réouverture d'un décompte sans ordre ni borne). Corrigés à `92d747dc9`.
- `cargo nextest run -p kesh-i18n` (à `92d747dc9`) : 43/43.
- **Au dernier commit de code (`92d747dc9`)** : `cargo clippy --workspace --all-targets -- -D warnings` **vert** ;
  nextest complète `final2` (place 1, profil ci) : **8646 exécutés, 8646 passés, 27 ignorés** ; `front.sh 3b final2` :
  **check 0 erreur, lint-i18n-ownership vert, test:unit 8272/8272 (465 fichiers), build vert**. Le gate ciblé
  `binary(textes_coherents)` (G25, G26, G29) est compris dans la nextest complète.
- E2E partiel `e2e-final` (à `1356829a1`, place 1, port 3844) : `vat-returns.spec.ts`, `vat-form.spec.ts`,
  `journal-entry-vat-codes.spec.ts`, `journal-entry-freezes.spec.ts`, `journal-entries.spec.ts` : **30 passés, 6
  ignorés, 0 échec**. Le dernier commit (`92d747dc9`) ne change que des valeurs it-CH/de-CH et un test Rust : l'E2E
  (fr-CH) n'est pas rejoué.
- Greps de l'AC-1, de l'AC-12 et de l'inventaire : `grep -rn '@html' vat-returns` → une seule ligne, un commentaire
  (« aucun `{@html}` ») ; `grep -rn "vat-periods" vat-returns` → seulement `vat-returns.api.test.ts` (le test qui
  l'interdit) ; `grep -rnE "\b[2-9][0-9]{2}\b"` hors tests → codes HTTP (200, 204, 404, 409) dans des commentaires
  et des gardes, et classes de couleur (`amber-500`, `green-600`…) : aucun numéro de chiffre.

**Écarts à la fiche** :
1. Tests et code écrits dans la même étape et commités ensemble (`075c06c49`) : le rouge « sans le code » n'a pas été
   constaté avant le code ; il l'a été par les mutations de T8 (dix rouges), qui couvrent chaque mutation prescrite.
2. Composant de plus, `VatReturnXmlButton.svelte` (seul site de téléchargement d'un décompte, partagé par le brouillon et
   `VatReturnFiledView`) — DRY ; la fiche ne le nommait pas.
3. `VatFormFigures` reçoit une propriété `testIdPrefix` (défaut `vat-form`) et un snippet `afterTax` (la part non
   déductible de 83-4a reste entre les sections II et III) : les `data-testid` du formulaire sont inchangés, ceux d'un
   instantané se distinguent (`vat-returns-draft-figures-*`, `vat-returns-filed-figures-*`).
4. `crates/kesh-i18n/src/loader.rs` touché (la fiche ne prévoyait que les catalogues) : `vat-returns-file-how-to-correct`
   ajoutée aux deux listes `EXEMPTEES` (21) des gardes de réouverture, comme les refus de 84-3a — un décompte, non un
   exercice. ⚠️ 84-4a touche les mêmes listes : union à la fusion, taille recomptée.
5. `vat-returns-books-lock-link` : « Blocco di periodo » (it-CH), nom réel de la section exigé par la garde.
6. La cause nulle du gel de TVA prend une clé à part, `journal-entries-form-vat-frozen-no-cause` (phrase sans « : … »).
7. L'avis du gel de TVA porte `data-testid="journal-entry-vat-frozen"` (patron `journal-entry-amounts-frozen`) ; la clé
   est `journal-entries-form-vat-frozen`.
8. Mise en place E2E : l'arrondi, le verrou et le sha256 vérifiés comme prescrit ; la réponse de
   `GET /companies/current` est `{ company: { booksLockedThrough } }` (lu ainsi).

**Choix (C-3b-15 à C-3b-18, à reporter au registre)** :
- C-3b-15 — `VatReturnXmlButton.svelte`, seul site de téléchargement du XML d'un décompte (écart 2). Réversible.
- C-3b-16 — Une réponse d'année identique ne relit pas la liste : la section garde l'année demandée (`lastYear`), une
  mise à jour des propriétés à la même année (formulaire relu) ne relance rien. Réversible.
- C-3b-17 — Le bandeau « Dépôt enregistré » (étape 3) ne paraît que si la réponse porte un accusé, une notice ou une
  proposition de verrou ; sinon le dialogue se ferme directement (AC-7). Le message de succès du verrou est un toast.
- C-3b-18 — Lien de la vue d'ensemble : seul le libellé de la période est le lien (souligné, garde du soulignement
  léger) ; le statut et les mentions sont du texte à côté. Réversible.

**Questions produit** : aucune nouvelle. Q-3b-1 à Q-3b-5 suivies comme la fiche l'écrit (le bouton *XML* du
formulaire reste un aperçu, le manuel le dit).

**Issues à ouvrir (proposées)** : voir le rapport `done/dev-3b.md` (une : la proposition de code au changement de
compte d'une écriture sans code d'une période déposée n'est pas désactivée à l'écran — le serveur refuse).

**Notes de version** : celles de la fiche (section « Notes de version »), inchangées.

### File List

Neufs : `frontend/src/lib/features/vat-returns/{vat-returns.types.ts, vat-returns.api.ts, vat-returns-labels.ts,
vat-returns-access.ts, VatFilingSection.svelte, VatFilingYearOverview.svelte, VatFilingPanel.svelte,
VatReturnFiledView.svelte, VatReturnFileDialog.svelte, VatBooksLockProposal.svelte, VatReturnDeleteDialog.svelte,
VatReturnXmlButton.svelte, vat-returns.test-helper.ts, vat-returns.api.test.ts, vat-returns-labels.test.ts,
VatFilingSection.test.ts, VatFilingYearOverview.test.ts, VatFilingPanel.test.ts, VatReturnFiledView.test.ts,
VatReturnFileDialog.test.ts}` ; `frontend/src/lib/features/vat-form/{VatFormFigures.svelte, VatFormFigures.test.ts,
VatXmlReport.svelte}` ; `frontend/src/lib/features/journal-entries/JournalEntryForm.vat-frozen.test.ts` ;
`frontend/tests/e2e/vat-returns.spec.ts` ; `frontend/tests/e2e/helpers/vat-form-fixtures.ts` ;
`docs/manual/fr/screenshots/tva-depot-{02-periode-a-deposer, 04-brouillon, 05-confirmation-du-depot,
06-brouillon-perime, 07-verrou-propose}.png`.
Modifiés : `frontend/src/lib/features/vat-form/{VatFormScreen.svelte, VatFormScreen.test.ts (mock de la section, sans
changement d'assertion), VatFormXmlExport.svelte, vat-xml.api.ts}` ;
`frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` ; `frontend/src/lib/shared/{i18n-keys.test.ts,
i18n-libelle-en-dur.test.ts}` ; `frontend/tests/e2e/vat-form.spec.ts` ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ;
`crates/kesh-i18n/src/loader.rs` ; `docs/manual/fr/chapitres/utilisateur/{rapports-comptables.tex, ecritures-comptables.tex}`.
Non touchés : `crates/kesh-api/`, `docs/api-external.md`, `sprint-status.yaml`, PDF des manuels.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`), en autonomie.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 4 MEDIUM, 13 LOW**, tous de la
  fiche d'origine (aucun recyclage). Remédiés : **H1** parcours E2E — le verrou avancé jusqu'à la fin du T4 en (5)
  rendait impossible le `PUT` du libellé → 200 du parcours (7) (`PeriodLocked` = attributs « avec accusé », refusés par
  l'écrivain, `freezes.rs:359`) : le T4 se ferme sur *Pas maintenant* (rien d'écrit), le verrou s'avance au dépôt du
  T3 (parcours (8)), ordre imposé écrit ; **M1** mise en place E2E — année de TVA du jour ajoutée (période en cours,
  capture 03), exercices précisés, aucun nettoyage des réglages en `afterAll` (`VAT_YEAR_FILED`) ; **M2** un `404`
  (décompte disparu, D-1 (e)) ferme le dialogue et relit la liste (AC-2, AC-7, AC-9), au lieu de rester « autre
  erreur » ; **M3** surfaces attendues par 84-4b, 84-5, 84-6b ajoutées à l'AC-1 (`VatFilingSection` seul propriétaire
  de la liste — une balise —, `canWriteVatReturns`, libellés `superseded` et `annual`, `VatBooksLockProposal`, prop
  `notice` du dialogue, rappels `onUpdated`/`onStale`, aide E2E `fileVatReturnViaApi`) ; C-3b-1, T3, D-5, Fichiers
  suivent ; **M4** brouillon périmé non accusable après un envoi au portail : phrase `vat-returns-stale-already-sent`
  et **Q-3b-5** (question de fond renvoyée à 84-3a). LOW : renvoi « AC-15 » corrigé (D-1 (b)) ; dérogation de
  splitting retirée (deux modules) ; « version { $revision } » au lieu de « rectificatif n° » ; lettrage dans le
  « reste permis » ; forme de `linesAdded…` et booléens de `header` ; `attempted` de `VAT_PERIOD_FILED` ; phrase de
  l'empreinte (la pièce `xml_sent` n'est jointe que par l'utilisateur) ; auteur nul ; périodicités semestrielle et
  annuelle aux tests ; refus du formulaire à C-3b-9 ; décomptes `annual` non affichés ; case *Décompte rectificatif*
  de 83-5b à Q-3b-1. Statut laissé `drafted` (MEDIUM+ trouvés : une passe de plus).
- 2026-12-07 — **Validation P2** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW**, aucun
  recyclage (M1 vient d'une décision d'epic postérieure à la P1, C-0-15 ; M2 de la fiche d'origine, C-3b-5 non répercutée
  à l'AC-9). Remédiés : **M1** C-0-15 appliquée — le brouillon périmé se dépose toujours avec l'accusé, y compris
  réglage changé ou recalcul impossible (même case, même bouton, `acknowledgeable` non lu, listes d'écarts éventuellement
  vides), avertissement « rectificatif probable » (`vat-returns-stale-rectificatif-probable`) à l'étape 2 et après un
  dépôt `staleAcknowledged` ; phrase `vat-returns-stale-already-sent` et branche « non accusable » retirées (conception
  point 4, C-3b-6, AC-7, tests, manuel AC-13, Q-3b-5 tranchée, D-1) ; **M2** AC-9 — suppression d'un brouillon
  `correction` d'une période rouverte : texte distinct, statut relu `reopened` (non `none`), bouton décidé sur le statut
  du décompte lu ; LOW : champ facultatif `matchesFiledSha256` au type du rapport de 83-5b (AC-6, D-7) ; emplacement de
  `fileVatReturnViaApi` écrit (`helpers/vat-form-fixtures.ts`, que 84-6b ne nommait pas) ; E2E (4) vérifie
  l'avertissement. Axes P1 revérifiés justes : E2E réordonné (`freezes.rs:359`), mise en place, `404`, surfaces des
  sœurs, `:209-213`, `:74`, `lib.rs:762`, `:1606`, `vat_form.rs:749`/`:771`. Statut passé à `ready-for-dev`.
- 2026-12-07 — **Validation P3** (passe ciblée sur la P2, modèle C) : contexte frais, une lentille, braquée sur les remédiations M1, M2 et L1 à L3 de la P2. **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW.** MEDIUM : la remédiation M1 (C-0-15, dépôt toujours possible avec accusé) change le contrat attendu de `POST /{id}/file` par 84-3a, sans que D-1 le formule comme une exigence de 84-3a (qui écrit encore le refus `acknowledgeable: false`, C-3a-6). Remédié : D-1 (a) énonce l'exigence (accusé accepté quel que soit le motif du périmé ; refus de certitude seul conservé) et son renvoi à 84-3a avant fusion. Vérifié sans écart : C-0-15 au registre (`epic-84-choix-autonomes.md:82`) ; ancienne phrase `vat-returns-stale-already-sent` et branche « non accusable » absentes de la fiche hors historique ; `acknowledgeable` lu nulle part (C-3b-6, AC-7, tests, D-1) ; `rectificatif-probable` cohérent entre AC-7, E2E (4) et Q-3b-5 ; AC-9 cohérent avec C-4a-6 et le statut `reopened` (84-4a AC-3). Axes non exercés : grep de la phrase du réglage dans les `.ftl` (pas de compilation, pas de test) ; contenu réel de 83-2b et 83-5b. Hors fiche, à reprendre : 84-3a (C-3a-6, Q-3a-4, AC-10, audit de l'avertissement) et 84-5 (C-5-8, `acknowledgeable: false` lignes 350, 357, 359, 671). Statut repassé à `drafted` (MEDIUM trouvé : une passe de plus).
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — alignement sur la table des interfaces de l'harmonisation. **D-1** récrite au présent comme dépendances satisfaites par 84-3a : `acknowledgeable` reste au corps de `VAT_RETURN_STALE`, toujours `true` (C-0-15, arbitrage A5), non lu ; `filedByLabel`/`reopenedByLabel` rendus au détail `GET /{id}` (et à `returns[]` par 84-4a) — le repli qui faisait écrire 84-3b dans le service de dépôt et `docs/api-external.md` est retiré (en-tête, Fichiers, T9 sans nextest, règle de splitting à deux modules) ; `periodicity` en tête de `GET /?year=` (AC-1 sans prop `periodicity`, AC-3) ; `404 VAT_RETURN_NOT_FOUND` (C-0-10 ; AC-2) ; `notices` dans la réponse du dépôt. **AC-5** : `amountDue` nul justifié par C-0-9 et C-0-11. **Arbitrage A4** : `VatReturnFiledView.svelte` (prop `vatReturn`) livrée ici, rendue par `VatFilingPanel` pour une période déposée ou rouverte, réemployée par 84-4b (C-3b-4, AC-1, AC-8, AC-10, D-5, T3, Fichiers, tests). **AC-7** : `VatReturnFileDialog` affiche les `notices` `[{ code, params }]` de la réponse du dépôt (84-4a, 84-5) par `vatReturnNoticeLabel` de 84-4b s'il existe, repli sur `message` ou code brut ; test ajouté ; le test « `acknowledgeable: false` traité comme `true` » devient « non lu ». **C-3b-6** alignée sur l'AC-7 (case « J'ai déposé les chiffres du brouillon ; je les enregistre tels quels. », bouton *Enregistrer le dépôt*) ; repère de C-3b-5 écrit `<!-- 84-4b : rouvrir, historique -->`. Exports nommés confirmés : `canWriteVatReturns` exporté de `vat-returns-access.ts`, rappels `onUpdated(vatReturn)`/`onStale()` de `VatFilingPanel`, `fileVatReturnViaApi(ctx, year, period)` seule aide E2E « décompte déposé ». Manuel : « Déposer un décompte », `\label{sec:depot-tva}`, créée par 84-3a et complétée ici (AC-13, T0). Q-3b-5 : reprise par 84-3a constatée. Statut inchangé (`drafted`).
- 2026-12-07 — **Validation P4 (ciblée sur l'harmonisation)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'harmonisation (commit `5bad6c58a`) et sur la table des interfaces partagées. **Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW.** MEDIUM 1 : T9 retirait la nextest complète au motif que la story ne touche pas `crates/` ; or AC-12 écrit les catalogues `.ftl` de `kesh-i18n`, lus par des tests Rust, et 84-4b T11 exige la nextest complète pour ce cas ; les consignes communes la veulent au dernier commit de code. Remédié : T9 rétablit `nextest.sh 3b final` complet. MEDIUM 2 : AC-7 replie une `notice` sur un `message` que le contrat `[{ code, params }]` ne porte pas, puis sur le code brut ; 84-4b interdit la clé brute (phrase générique `vat-returns-notice-unknown`). Remédié : même repli que 84-4b, et l'ordre de fusion si 84-4b n'est pas encore là. LOW (corrigé dans le même patch) : le test de l'AC-7 écrivait « une `notice` » au singulier, alors que le contrat porte `notices`. Vérifié sans écart : `periodicity` en tête de `GET /?year=` (table, 84-3a l. 404-406) ; `filedByLabel`/`reopenedByLabel` au détail (table §3, 84-3a l. 388-390) ; `404 VAT_RETURN_NOT_FOUND` (C-0-10, 84-3a C-3a-15) ; `acknowledgeable` toujours `true`, non lu (A5, 84-3a l. 505) ; `notices` vide pour un initial (84-3a l. 480) ; `sec:depot-tva` créée par 84-3a (table §3, manuel) ; `canWriteVatReturns`, `VatReturnFiledView`, `fileVatReturnViaApi` conformes à la table §7 ; C-0-9 et C-0-11 cités justes pour `amountDue` ; C-3b-6 et AC-7 écrivent la même case et le même bouton. Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl` ; fiches 84-4a et 84-5 lues seulement sur ce qui touche l'écran. Hors fiche, à reprendre : 84-3a l. 155 (« Certitude (refus sans accusé possible, `acknowledgeable: false`) », reste de C-3a-6) et l. 526 (mutation « rendre `acknowledgeable: false` ») ; 84-5 : `acknowledgeable: true` partout (l. 407 à 492) ; seule mention de `false` l. 869, historique, à garder. Statut : `drafted` (deux MEDIUM trouvés : une passe de plus).
- 2026-12-07 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de la P4 (commit `e1179d2aa`). **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW.** MEDIUM : la remédiation M2 de la P4 faisait dépendre 84-3b de l'état de fusion de 84-4b (« si 84-4b n'est pas fusionnée… »), alors que 84-3b précède 84-4b (cas nominal, non éventualité) ; la fonction `vatReturnNoticeLabel` et la clé `vat-returns-notice-unknown` n'étaient ni aux Fichiers, ni à T3, ni à l'AC-12, donc non livrables ni testables en l'état. Remédié : C-3b-13 (84-3b livre `vatReturnNoticeLabel` réduit au repli et `VAT_RETURN_NOTICE_CODES` vide, 84-4b l'étend), clé ajoutée à l'AC-12, fonction ajoutée aux Fichiers et à T3, test de l'AC-7 réécrit sur le repli. LOW (corrigé) : « ordre de fusion, C-0-6 » citait à tort C-0-6 (dix stories) ; renvoi remplacé par C-3b-13. Vérifié sans écart : T9 avec `nextest.sh 3b final` complet (cohérent avec les consignes et 84-4b T11) ; la phrase du repli et `console.warn` conformes à 84-4b (l. 202) ; aucune copie restante de `message`/code brut dans la fiche (grep de `message`, `code brut`, `repli`). Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl`. Hors fiche, à reprendre : 84-4b (l. 186, 492-493 : `vatReturnNoticeLabel` et `VAT_RETURN_NOTICE_CODES` sont à étendre, non à créer ; le test de la liste part d'une liste vide livrée par 84-3b) ; 84-3a l. 155 et 526, 84-5 (`acknowledgeable: false`), déjà signalés en P4. Statut : `drafted` (un MEDIUM trouvé : une passe de plus).
- 2026-12-07 — **Validation P6 (ciblée sur la P5)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de la P5 (commit `53765db94`). **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW.** MEDIUM : `shortHash` (abréviation de l'empreinte) n'était livrée par aucune fiche en amont de 84-6b. 84-6b la réemploie « exportée par 84-3b » (C-6b-5) et écrit qu'elle ne la nomme pas encore ; 84-3b AC-8 disait « raccourcie aux douze premiers caractères » sans fonction, sans Fichiers, sans test. Remédié : C-3b-14 (fonction exportée de `vat-returns-labels.ts`, test Vitest), AC-8, AC-1, T3. LOW (corrigé) : AC-7 gardait « 84-4b absente », condition que C-3b-13 a retirée ; reformulé. Vérifié sans écart : C-3b-13 contre 84-4b (T2, AC-5, C-4b-8 : liste de 84-3b « étendue », cinq codes, repli `vat-returns-notice-unknown` et `console.warn`, l. 202) ; clé `vat-returns-notice-unknown` aux quatre locales (AC-12) ; grep de `84-4b`, `vatReturnNoticeLabel`, `VAT_RETURN_NOTICE_CODES`, `vat-returns-notice-unknown`, `console.warn` et `shortHash` : aucune condition « si 84-4b … » restante. Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl`, code réel (84-3b non développée) ; `vat-return-documents.ts` de 84-6b non relu au code. Hors fiche, à reprendre : 84-6b (C-6b-5, l. 91-92, 242, 412, 471) doit nommer `vat-returns-labels.ts`, lieu livré par C-3b-14 ; le registre `epic-84-choix-autonomes.md` n'a ni C-3b-13 ni C-3b-14 (à reporter par l'orchestrateur). Statut : `drafted` (un MEDIUM trouvé : une passe de plus).
- 2026-12-07 — **Validation P7 (ciblée sur la P6)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de la P6 (commit `7325c37a6`). **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW.** LOW (corrigé) : la ligne « Choix : C-3b-1 à C-3b-13 ci-dessus (à reporter au registre) » n'avait pas suivi l'ajout de C-3b-14 ; relevée à C-3b-14. Vérifié sans écart : C-3b-14 (fonction pure exportée de `vat-returns-labels.ts`, douze premiers caractères suivis de « … », test dans `vat-returns-labels.test.ts`) cohérente avec AC-8, AC-1 (Fichiers, `vat-returns-labels.ts`), T3, et avec 84-6b (AC-3 et C-6b-5 : « 12 premiers caractères suivis de … », réemploi sans recréation, pas de test propre) ; les tests de `vat-returns-labels` relèvent de « leurs tests » des Fichiers ; AC-7 sans résidu de « 84-4b absente » (grep de `84-4b`, `shortHash`, `C-3b-1[0-9]`, `douze`, `empreinte`) ; ordre de C-3b-14 avant C-3b-12 sans conséquence (renvois par numéro). Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl`, code réel (84-3b non développée). Hors fiche, à reprendre : 84-6b (C-6b-5 et l. 91-92, 242, 412, 471) nomme `shortHash` sans nommer `vat-returns-labels.ts`, lieu livré par C-3b-14 ; le registre `epic-84-choix-autonomes.md` n'a ni C-3b-13 ni C-3b-14 (orchestrateur). Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-09 — **Validation ciblée C-0-20** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `84f267a90` (propagation de C-0-20 à 84-3b). **Décompte : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 0 LOW.** MEDIUM remédiés, dans la fiche, par des amendements « amendé par C-0-20 » ou des reformulations : D-1 (`acknowledgeable` lu par l'écran, `false` pour `settings_changed`, et non plus « toujours `true` ») ; la phrase du réglage changé alignée sur la clé livrée `error-vat-return-stale-settings-changed` (fr-CH, `errors.rs`) ; le principe 4 et AC-7 (« la même issue » hors réglage changé) ; Q-3b-5 (branche « non accusable » revenue pour le seul réglage changé). Vérifié sans écart : la branche de C-3b-6 contre `depots_tva.rs` (`settings_changed`) et `errors.rs` (clé et message). Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl`. Statut inchangé (`ready-for-dev`).
- 2026-12-09 — **Validation ciblée C-0-20 (2)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `c4e384c35`. **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW.** MEDIUM remédié : la source de la phrase du réglage changé n'était pas dite (clé de catalogue serveur citée, écran à clés frontend propres) et la précédence de `acknowledgeable: false` sur la branche « `reason` → libellé de 83-2b » manquait (`reason.code` `settings_changed` est présent aussi) ; l'écran affiche le `message` du corps, sans clé frontend neuve, et teste `acknowledgeable` en premier. LOW remédié : deux formules de C-3b-6 (« toujours `true` », « ne le lit pas ») portent désormais la marque « amendé par C-0-20 » ; la parenthèse « omise quand `settingsChanged` » est annotée. Vérifié sans écart : la phrase fr-CH citée contre `messages.ftl` (ligne `error-vat-return-stale-settings-changed`) et `errors.rs` (`acknowledgeable()` choisit la clé) ; `Ecarts::acknowledgeable` et `reason: { code: "settings_changed" }` dans `depots_tva.rs`. Grep des formules périmées dans les cinq fiches : les copies restantes sont des historiques datés ou portent une marque « amendé par C-0-20 ». Axes non exercés : pas de compilation, pas de test. Statut inchangé.
- 2026-12-09 — **Validation ciblée C-0-20 (3)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `22f64e48b`. **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW.** MEDIUM remédié : C-3b-6 disait que le serveur rend la phrase « dans la langue de la session » ; le message d'erreur suit la locale de l'instance (`init_error_i18n` au démarrage, `main.rs:360`, `errors.rs`), non la session — l'écran n'y change rien, mais un test qui supposerait une locale par session serait faux. Précisé : côté client, `err.message` de l'`ApiError` rendu par `errorMessageOf` (règle 1 de `error-message.ts`), `acknowledgeable` lu sur `err.details` (`api-client.ts`). Vérifié sans écart : la phrase fr-CH citée contre `messages.ftl` (ligne `error-vat-return-stale-settings-changed`) et `errors.rs` ; la branche `settings_changed` contre `depots_tva.rs`. Axes non exercés : pas de compilation, pas de test ; écran non développé (dans le code frontend, `VAT_RETURN_STALE` n'apparaît que dans une liste de codes de `vat-refusals.test.ts`). Statut inchangé.
- 2026-12-09 — **Validation ciblée C-0-20 (4)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `40fd02d43`. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW.** Aucun amendement. Vérifié : la locale du `message` de `VAT_RETURN_STALE` est celle de l'instance (`init_error_i18n(…, config.locale)`, `main.rs:360` ; `errors.rs:28`, `:81` formate avec la locale stockée), non celle de la session — l'amendement de C-3b-6 est juste ; la phrase fr-CH citée est celle de `messages.ftl` (`error-vat-return-stale-settings-changed`) ; grep des formules périmées : les copies restantes (`toujours true` de D-1/C-3b-6, « même case, même bouton » de la P2) sont amendées en ligne ou historiques datées. Axes non exercés : aucune compilation ni test.
- 2026-12-09 — **Développement** (agent de développement, modèle A) : T0 à T9 (étape 0 et lignes lues au Dev Agent
  Record). Extraction de `VatFormFigures.svelte` et de `VatXmlReport.svelte` sans changement de comportement :
  `VatFormScreen.test.ts` 47 tests et `VatFormXmlExport.test.ts` 10 tests aux deux bornes, verts, sans changement
  d'assertion (seul un `vi.mock` de la section du dépôt ajouté à `VatFormScreen.test.ts`). Mutations de T8 jouées,
  dix rouges. Gates, écarts (huit) et choix C-3b-15 à C-3b-18 au Dev Agent Record. Commits `075c06c49` (feat),
  `df1a5e504` (fix), `1356829a1` (docs et spec E2E), `92d747dc9` (fix, gardes de `kesh-i18n`). Statut `review`.
- 2026-12-09 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 10 LOW**. Prémisses
  relues au code ; remédiation au commit `231d57e51` (production touchée), captures du manuel au commit suivant.
  - **M1** (prémisse juste : `VatReturnFileDialog.svelte`, *Annuler* sans `disabled`, `surFermeture` sans garde,
    `VatFilingPanel.svelte` démonte le dialogue) — corrigé : pendant l'envoi, *Annuler* est désactivé et sans effet
    (`annuler()`), Échap, le clic hors du dialogue et la croix ne ferment plus (`onEscapeKeydown`,
    `onInteractOutside`, `showCloseButton={!busy}`, `surFermeture` gardée). Test « pendant l'envoi, Annuler est inactif
    et Échap ne ferme pas » : **rouge constaté** sans la garde d'`annuler` (`vitest-p1-mut`), vert avec.
  - **L1** corrigé : un refus du recalcul sans motif de 83-2b (`VAT_PERIOD_NOT_FOUND`) prend la phrase
    `vat-returns-stale-reason-other` (quatre locales), jamais le code brut ; test.
  - **L2** corrigé : `formState.error` (facultatif, posé par `VatFormScreen` sur une lecture du formulaire en erreur)
    → raison `vat-returns-prepare-form-error` sous *Préparer* ; le chargement seul reste sans texte ; test.
  - **L3** corrigé (l'issue proposée au développement est retirée) : `requestProposal` ne propose rien sous `vatFrozen`.
    Tests « période déposée : aucune proposition sur une ligne ajoutée » (**rouge constaté** sans la garde,
    `vitest-p1-mut2`) et son témoin sans gel.
  - **L4** corrigé : au changement d'étape, le focus va au titre de l'étape (`data-step-title`, `tabindex=-1`) ; test.
  - **L5** corrigé : `VatXmlReport.svelte` prend un `testIdPrefix` (défaut `vat-form-xml`, inchangé pour le formulaire) ;
    le bouton du décompte rend `vat-returns-xml-*` ; Vitest et E2E suivent. Grep de `vat-form-xml-report` : seuls les
    sites du formulaire restent.
  - **L6** corrigé : manuel — « un clic sur le nom d'une période » ; « (par l'API seulement : l'écran n'offre pas ce
    choix) ».
  - **L7** corrigé : l'E2E dépose le 1er trimestre par `fileVatReturnViaApi` et lit « Déposée » dans la vue d'ensemble.
  - **L8** corrigé : captures 05, 06, 07 du dialogue seul (`dialogue.screenshot`), recopiées au manuel.
  - **L9** rejeté (motif) : les deux avis disent deux choses distinctes — la liste de ce qui est figé (montants) et la
    cause du gel de TVA ; l'un sans l'autre ne dit pas tout pour une écriture sans code d'une période déposée (montants
    libres, TVA figée), où seul le second paraît.
  - **L10** traité : E2E partiel rejoué au dernier commit de code (ci-dessous).
  - Gates à `231d57e51` : `cargo fmt --check` vert ; clippy workspace vert ; **nextest complète** (`.ftl` touchés) :
    **8646/8646, 27 ignorés** ; `front.sh 3b review-p1` : check 0, lint vert, **test:unit 8278/8278** (465 fichiers),
    build vert ; `sitesTotal` 5019 → **5021**, relevé par la garde ; **E2E partiel** des cinq specs (`vat-returns`,
    `vat-form`, `journal-entry-vat-codes`, `journal-entry-freezes`, `journal-entries`) : **30 passés, 6 ignorés, 0 échec**.
