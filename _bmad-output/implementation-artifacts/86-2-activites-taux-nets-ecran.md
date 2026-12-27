# Story 86-2 — Activités et taux nets, l'écran

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête `403b05fe3` : kickoff de l'Epic 86 sur `75f6a73c5` — Epics 81, 82, 88-gels, 83 jusqu'à 83-5b, 84-1 à 84-5).
Aucune fiche sœur n'existait à l'écriture (`ls _bmad-output/implementation-artifacts/ | grep '^86-'` : vide) : ce que
cette story attend de 86-1 et laisse à 86-3 est écrit à la section « Dépendances » sur la foi des **noms partagés** du
fichier d'epic, et se recontrôle à l'étape 0 (T0). Lignes citées : ce commit. Préparation seule : rien n'a été
compilé ni exécuté. -->

**Issue portée** : #2166 (cache des taux de TVA non vidé entre sociétés, P2) — corrigée par `viderCachesDeSociete()` (C-2-4) ; commits `refs #2166` seulement, le mot-clé de fermeture va dans la PR (décision du coordinateur, 2026-12-17).

## Story

En tant qu'**administrateur d'une société assujettie qui décompte (ou va décompter) selon la méthode des taux de la
dette fiscale nette (TDFN) ou des taux forfaitaires**,
je veux, **dans *Paramètres → TVA*, déclarer les activités de la société (numéro de l'AFC et libellé), leur taux net
de chaque année tel que l'AFC l'applique, accepter les codes TVA d'activité que Kesh me propose, et retrouver
l'activité de chaque code partout où je choisis un code**,
afin que **mes ventes puissent être codées par activité et que le décompte TDFN se calcule plus tard sans que Kesh
devine rien à ma place**.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-2** du découpage du kickoff
  (C-0-5) : l'écran des activités ; le serveur est 86-1, découpée (C-0-16) en **86-1a** (tables, règles pures,
  dépôts) et **86-1b** (routes, formes JSON, proposition et confirmation des codes, audit). Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`.
- **Aucune migration. Aucun changement de contrat de l'API** : l'écran consomme les routes de 86-1b (`vat-activities`,
  taux nets, `code-proposal`, `POST …/codes`) et le champ `activityId` de `vat-codes` posé par 86-1b (AC-3) (fiches
  86-1a et 86-1b relues à la validation P2 : les formes de la section « Dépendances » en sont recopiées). `docs/api-external.md` n'est pas touché par cette
  story (relu seulement, AC-17).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Contrôles visibles** : oui — captures d'écran de chaque état (AC-16).
- Modules : voir « Règle de splitting » (cinq modules métier au sens de la règle, à la limite sans la dépasser : aucune dérogation).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt) : § 0, § 1.1, **§ 1.4**, § 2.2, § 12 *TVA-6*, addendum du
2026-12-05 ; fichier d'epic (principes 1 à 5, noms partagés) ; registre (C-0-7, C-0-8, C-0-9, Q-0-1) ; `droit-tva.md`
§ 1.1, § 4.1.

1. **Activités** (§ 1.4) : `vat_activities` recense les activités de la société, avec le numéro à cinq chiffres de
   l'élément `activityID` d'eCH-0217 (ou un code technique `T` suivi de quatre chiffres, nom partagé). Une activité
   employée par un code **ne se supprime pas : elle se désactive**.
2. **Taux nets** (§ 1.4, C-0-7) : `vat_net_rates` donne le taux de **l'année civile**, tel que l'AFC l'a accordé, pour
   la méthode `net_tax_rate` ou `flat_rate`. **Plusieurs taux sont admis depuis 2025** (un par activité). Le taux est
   **annuel** : le changement décidé par l'AFC en cours d'année (art. 81 al. 2 OTVA) n'est pas modélisé — limite écrite
   au manuel, issue ouverte par 86-1b.
3. **Taux propre ou non** (C-0-8) : chaque taux porte `own_rate` — le taux propre accordé à l'activité, ou le taux
   d'une autre activité que l'AFC lui applique ; Kesh ne déduit **aucun** taux d'une règle de droit qu'il ne connaît
   pas. Date et référence de la décision de l'AFC, facultatives.
4. **Un code n'est pas un taux** (principe 3) : un code d'activité dit l'activité (`activity_id`) et le taux **légal
   affiché** sur la facture (`rate_category`, Info TVA 12, ch. 1.2) ; le taux net se lit dans `vat_net_rates`.
5. **Kesh propose, l'utilisateur confirme** (principe 5, C-0-9 ; CLAUDE.md § « Un appariement automatique propose, il
   ne crée jamais ») : à la création d'une activité, Kesh propose un code d'activité (`ACT<numéro>`, suffixes `RED`,
   `HEB`, libellé « Ventes — <libellé> ») et les équivalences avec le code de vente suisse de même catégorie ;
   l'utilisateur **confirme, renomme ou refuse**. Rien n'est écrit d'office.
6. **Sélecteur de code unique** (addendum, Epic 82) : un seul composant pour l'écran des codes, le code par défaut d'un
   compte, la ligne d'écriture ; un code d'activité y montre son activité.
7. **Signaler, jamais bloquer, sauf certitude** (principe 4) : le taux net d'une autre méthode que celle de l'année
   **avertit** (`VAT_NET_RATE_METHOD_MISMATCH`) ; seuls se refusent l'impossible (`VAT_NET_RATE_TECHNICAL_MISMATCH`,
   numéro ou libellé invalides, numéro déjà pris, suppression d'une activité employée). Un taux net changé après un
   dépôt **n'est jamais refusé** : 86-5a2 avertit (`VAT_NET_RATE_CHANGED_AFTER_FILING`) et ajoute l'avis à cet écran,
   AC-14 de 86-5a2 (décision du décideur TVA sur les périodes déposées, 2026-12-17). Les parts des activités
   et leurs avertissements (dépassement régulier et caducité, chacun sur trois années civiles closes de suite, décision
   Q-3-1 du décideur TVA) sont **la 86-3** : cette story n'en réserve que l'emplacement.
8. **Générique** : aucune règle propre à un utilisateur ; **aucun nom de code du jeu suisse en dur** — un code
   d'activité se reconnaît à `activityId`, jamais au préfixe `ACT` de son nom (C-0-9 : « Kesh ne lit jamais le nom
   d'un code »).

## Contexte au code (relevé à la tête `403b05fe3` ; lignes relues à `4e93e7a1a`, après la reprise de l'Epic 85, validation P7)

### État du code lu

- **Page *Paramètres → TVA*** : `frontend/src/routes/(app)/settings/vat/+page.svelte` (14 lignes) monte
  `VatSettingsScreen` ; `+page.ts:10` redirige tout rôle autre qu'`Admin` (`authState.currentUser?.role !== 'Admin'`).
- **`frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte`** (663 lignes) : statut du jour, section
  *Inscriptions*, section *Années* (titre `vat-settings-years-title`, l. 431 ; tableau des années avec méthode,
  `data.years`), lien vers le recodage, un `Dialog` unique piloté par l'union `Dialogue` (inscription, année,
  suppressions), simulation `dryRun` puis enregistrement, conflit de version → `rafraichirDialogue`. **Le fichier est
  déjà long** : les activités vont dans un composant neuf (C-2-1), monté après la section *Années*, qui reçoit
  `data.years` (méthode de chaque année) en prop.
- **Libellés** : `vat-settings-labels.ts` — tables `VAT_SETTINGS_WARNING_LABELS` et `VAT_SETTINGS_REFUSAL_LABELS` à
  **forme imposée** (une entrée par ligne, clé littérale, aucun commentaire dans le bloc), lues par la garde **G28** de
  `crates/kesh-api/tests/textes_coherents.rs` qui les égale aux listes closes de `kesh-core`
  (`CodeAvertissement::ALL`, `CODES_REFUS`, `vat_settings.rs:755`) ; `refusalText(err)` (l. 74) : libellé traduit du
  code s'il est à la table, sinon le message du serveur. **Patron réemployé** pour les tables des activités (AC-12).
- **Libellé d'une méthode** : `frontend/src/lib/shared/utils/vat-method-label.ts` (`vatMethodLabel`, l. 31, gardé par
  G32) — réemployé, aucune clé neuve de méthode.
- **Validation d'un taux** : `frontend/src/lib/features/vat-rates/vat-rates.validate.ts:25` (`validateRateInput` :
  vide, non nombre, hors `[0, 100]`, plus de deux décimales jugées sur le texte) et `decimalOf`
  (`shared/utils/number-input.ts`) — réemployés ; le taux net ajoute seulement « strictement positif » (AC-5).
- **Codes TVA** :
  - types `frontend/src/lib/features/vat-codes/vat-codes.types.ts:33` (`VatCodeResponse` : pas d'`activityId`) ;
    `VatCodePayload` (l. 77 ; il porte depuis 85-6b2 `reverseCharge`, **toujours envoyé**) ;
  - client `vat-codes.api.ts` : ⚠️ **le `PUT` remplace tout** (en-tête du module), **sauf** les champs à valeur gardée quand ils sont absents — `reverseCharge` (C-6b1-3 de 85-6b1) et, après 86-1b, `activityId` (Q-1b-1 : absent = valeur enregistrée gardée, `null` = activité retirée) ; `payloadOf(c)` (`vat-codes.api.ts:91`) recopie les
    valeurs reçues pour la désactivation et la réactivation (`settings/vat-codes/+page.svelte:147`) — **un champ
    oublié s'efface**, sauf ceux à valeur gardée (ci-dessus) ; 85-6b2 y recopie déjà `reverseCharge`, l. 103 : patron du
    champ `activityId`, toujours envoyé ;
  - dialogue `VatCodeDialog.svelte` : champs code, libellé, genre, chiffre, catégorie, méthodes, part déductible,
    case *Actif* (`vat-codes-field-active`, l. 410), équivalences (sélecteur `VatCodeSelect`) ; code employé (`inUse`) → genre, chiffre, catégorie et méthodes figés
    (`frozen`, l. 87) ; corps construit l. 264 (appels l. 280-281) ; case d'autoliquidation (85-6b2, `autoliquidationAdmise`, `vat-codes.rules.ts:111` : jamais offerte sans chiffre, donc jamais pour un code d'activité) ;
  - règles `vat-codes.rules.ts` : `VAT_CODE_RULES`, **miroir exact** de `valider_code`, gardé par **G31** (forme
    imposée) ;
  - page `routes/(app)/settings/vat-codes/+page.svelte` (498 lignes) : codes groupés par genre, colonnes Code,
    Libellé, Chiffre, Catégorie, Méthodes, Part déductible, État (`vat-codes-col-status`, l. 255), Actions.
- **Sélecteur de code** (81-1d, Epic 82) : `VatCodeSelect.svelte` (un seul composant, combobox) et ses fonctions pures
  `vat-code-select.ts` : `optionsDuSelecteur` (filtres genre, méthode, juridiction), `libelleOption` (l. 276 : « nom,
  taux % (CODE · chiffre) » ; un code d'une autre juridiction porte la juridiction **à la place du chiffre**),
  `correspond` (l. 340 : recherche par nom, description, code, chiffre), `texteDeValeur`. Les codes viennent
  de `CodesALaDate` (`vat-codes-at-date.svelte.ts`, `GET /vat-codes?includeInactive=true&date=`) **ou**, sur plusieurs
  écrans, de `listVatCodes()` appelé directement (`journal-entries/+page.svelte:168`, `journal-entries/[id]/+page.svelte:313`,
  `ReconciliationProposals.svelte:246`, `ProviderReviewPage.svelte:317` ; avec date : `credit-notes/[id]/+page.svelte:80`) ; `listVatCodes(date?)` (`vat-codes.api.ts:31`) lit toujours `includeInactive=true`. **Lecteurs de `libelleOption` hors du sélecteur** (Epic 85) : `VatCodeLabel.svelte` (85-4b : fiche facture, liste des articles, fiche d'avoir), `supplier-invoices/[id]/+page.svelte:168`, `accounts/vat-defaults/+page.svelte:93` (inventaire de la fin de fiche) : la réponse de `vat-codes` ne rend que
  `activityId` (86-1b, AC-3), non un résumé de l'activité — d'où le magasin des activités de C-2-4, chargé par le
  composant `VatCodeSelect` lui-même.
- **i18n** : catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (91 clés `vat-settings-`
  chacun) ; `frontend/scripts/lint-i18n-ownership.js` : une clé de feature ne s'emploie que dans le dossier qui porte
  son préfixe — d'où le dossier neuf `features/vat-activities/` et ses clés `vat-activities-*`, et des clés
  `vat-codes-*` pour ce qui vit dans `vat-codes/` ; `frontend/src/lib/shared/i18n-keys.test.ts:1718`
  (`sitesTotal: 5340` à `4e93e7a1a`, après l'Epic 85 ; 5173 à `75f6a73c5`) se **recompte** à la fin, depuis la valeur lue à T0.
- **Écriture des taux** (Epic 85, 85-4b) : garde Vitest `frontend/src/lib/shared/ecriture-des-taux.test.ts` — inventaire clos des clés à taux (`INVENTAIRE`, l. 41-61), « % » du gabarit selon la locale, aucune espace insécable (l. 83), aucun `formatVatRate` sous `frontend/src`. `formatSwissRate` (`amount-format.ts:76`) rend le nombre seul ; `tauxCourt` (`vat-code-select.ts:266`) l'enveloppe pour le sélecteur ; `libelleTaux` (`vat-rates-at-date.svelte.ts:119`) rend le taux seul avec son « % ».
- **E2E** : `frontend/tests/e2e/vat-settings.spec.ts` (inscription et année sur l'année de Zurich, nettoyage en tête
  et en fin, captures dans `KESH_E2E_CAPTURES_DIR`) — patron de la spec neuve.
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — `\subsection{Paramètres TVA}`
  (`sec:parametres-tva`, l. 494), `\subsection{Codes TVA}` (`sec:codes-tva`, l. 701), `\paragraph{Le sélecteur de
  code TVA.}` (`sec:selecteur-code-tva`, l. 775).
- **Côté serveur, rien de 86-1a ni de 86-1b n'existe encore** : pas de route `vat-activities` (`grep -n vat-activities
  crates/kesh-api/src/lib.rs` vide), pas de `vat_codes.activity_id`. Cette story ne se développe qu'après 86-1b.

### Ce qui doit être préservé

- Le comportement complet de `VatSettingsScreen` (inscriptions, années, simulation, motif, conflits) : la section
  neuve n'y ajoute qu'un montage et une prop ; ses tests (`VatSettingsScreen.test.ts`) restent verts sans retouche
  autre que l'éventuel bouchon du client neuf.
- Le sélecteur : libellés, filtres, valeurs gardées, recherche des codes **sans** activité inchangés (tests
  `vat-code-select.test.ts`, `VatCodeSelect.test.ts` verts) ; seules les branches « code d'activité » s'ajoutent.
- G28, G31, G32 verts : aucune table gardée existante ne change de forme ; `VAT_CODE_RULES` (couples genre, chiffre,
  catégorie) **ne change pas** : les règles de 86-1b (AC-2 : activité, méthodes, `ActivityRequired`) portent sur
  `VatCodeRules.activity` et se reflètent dans `validateVatCodeForm`, hors du tableau que G31 égale (relu à T0 : si
  86-1b ajoute un couple au tableau, miroir).

## Décisions de la fiche (C-2-k : à reporter au registre par l'orchestrateur)

- **C-2-1** — **Composant neuf** `frontend/src/lib/features/vat-activities/VatActivitiesSection.svelte`, monté par
  `VatSettingsScreen` sous la section *Années* (titre « Activités (TDFN et taux forfaitaires) »), avec sa propre
  fenêtre d'activité et ses panneaux (C-2-17). Alternative : un onglet, ou tout dans `VatSettingsScreen` (663 lignes déjà ; une troisième famille de
  dialogues dans l'union `Dialogue` l'alourdirait). Réversible : oui.
- **C-2-2** — **La section est toujours affichée**, même sans année réglée en TDFN ou au taux forfaitaire : on prépare
  ses activités avant de régler l'année. Une phrase d'aide le dit (« Les activités servent aux années réglées en TDFN
  ou au taux forfaitaire »). Alternative : n'afficher la section qu'avec une telle année (cacherait les activités
  d'une société revenue à l'effective). Réversible : oui.
- **C-2-3** — **Les taux nets se lisent par activité** (`GET /vat-activities/{id}/net-rates`), en parallèle au
  chargement (une société a peu d'activités), et s'affichent sous chaque activité (sous-tableau par année).
  Alternative : chargement à l'ouverture d'une activité (un clic de plus pour voir l'essentiel). Réversible : oui.
- **C-2-4** — **L'activité d'un code se lit par `activityId` dans un magasin des activités, chargé par le sélecteur
  lui-même.** 86-1b (AC-3) ne rend que `activityId` dans `vat-codes` — aucun résumé `activity`. Le sélecteur est reçu de
  tous les écrans, dont plusieurs appellent `listVatCodes()` sans `CodesALaDate` : le magasin vit donc **dans le
  composant unique** `VatCodeSelect.svelte`, pas dans un chargeur. Fichier neuf `vat-activities/vat-activities-store.svelte.ts` :
  `ActivitesDeLaSociete` (module à instance partagée, un seul `GET /vat-activities?includeInactive=true` en vol ou en
  cache, `charger()`, `recharger()`, `parId(id)`), lisible par **tous les rôles** (lecture ouverte, 86-1b AC-4) ;
  `VatCodeSelect` l'appelle seulement si la liste de ses options porte un `activityId` non nul. Les fonctions du sélecteur restent pures
  (paramètre résolveur, ci-dessous). **Activité
  introuvable** (chargement échoué ou en cours) : le libellé du code d'activité s'affiche sans la partie activité, sans
  erreur, et le sélecteur se relibelle au chargement. **Invalidation** : `charger()` rend le résultat gardé (un seul `GET` partagé) ; `recharger()` force la relecture. **Tout
  geste qui écrit une activité appelle `recharger()`** — création, modification, désactivation, réactivation, suppression
  (AC-3, AC-4) et confirmation des codes (AC-9) —, et les deux écrans qui **montrent** les activités (la section et la
  page des codes) appellent `recharger()` à leur montage, `VatCodeSelect` seulement `charger()` : sans cela un libellé
  renommé ou une activité désactivée resterait périmé au sélecteur et à la colonne d'une visite à l'autre. **Remise à zéro** : le module exporte `reinitialiserActivites()` (vide le cache et invalide un chargement en vol, sur le patron de `resetVatRatesCache`, `vat-rates.store.svelte.ts:96`, compteur de génération `:39`), appelée par `auth.svelte.ts` **à chaque changement d'identité**, par une fonction locale unique `viderCachesDeSociete()` qui appelle `resetVatRatesCache()` puis `reinitialiserActivites()` et remplace les deux appels directs actuels (le commentaire d'en-tête de `vat-rates.store.svelte.ts:16`, « Cache invalidé au logout », suit) : (1) `clearSession()` (`auth.svelte.ts:240`) ; (2) `logout()` (`:270`) ; (3) `login()` (`:186`, en tête), **seulement si l'identité change** — `_currentUser?.userId !== payload.userId`, l'état nul comptant comme un changement —, car `login()` sert aussi au renouvellement silencieux de la session (`api-client.ts:174`, `{ broadcast: false }`, même utilisateur, périodique) : y vider les caches ferait perdre leurs libellés d'activités aux écrans montés (le magasin vidé n'est pas relu avant un nouveau montage) et relirait les taux à chaque renouvellement ; (4) la réception de la diffusion `auth-change` d'un autre onglet (`:442-448`, avant `hydrate()`). Kesh n'a pas de changement de société sans déconnexion (la société est celle de l'utilisateur, portée par son jeton, `middleware/auth.rs:41`) : une autre société n'entre dans un onglet que par une connexion, dans cet onglet (`login()`) ou dans un autre (diffusion, puis `hydrate()` qui lit `/me` sans passer par `clearSession()` ni `login()`) — sans les sites (3) et (4), les libellés d'activités d'une société resteraient lus par la suivante dans la même session du navigateur. Les sites (3) et (4) manquaient aussi aux taux de TVA (défaut voisin de même cause, corrigé par la même fonction ; aucun autre effet qu'une relecture des taux après une connexion d'un autre utilisateur). La restauration d'installation recharge la page (`window.location.replace`, `AdminRestorePanel.svelte`) et vide tout module (`AdminRestorePanel.svelte:304`). `reinitialiserActivites()` est aussi appelée par chaque fichier de tests qui touche le magasin (`beforeEach`). `parId(id)` rend l'`activity` entière du serveur (`{ id, activityNumber,
  label, active, inUse, version, … }`) ou `undefined` (86-3 en lit `activityNumber` et `label`) ; les fonctions pures
  du sélecteur (`libelleOption`, `libelleMarque`, `texteDeValeur`, `correspond`) reçoivent **un seul paramètre
  facultatif** `activite: (id: number) => Activity | undefined`, propagé tel quel, absent = libellé sans activité.
  Le même magasin sert la colonne de la page des codes et les
  avertissements de saisie de 86-3 (AC-13 de 86-3 : `ActivitesDeLaSociete.parId(id)`). Alternatives : un résumé
  `activity` rendu par `vat-codes` (proposé à 86-1 au rapport de validation P1, non retenu : 86-1b AC-3 rend `activityId`
  seul) ; charger les activités dans chaque écran appelant (sept sites, états d'erreur multipliés). Réversible :
  oui.
- **C-2-5** — **Libellé d'un code d'activité au sélecteur** : « <nom>, <taux> % (<CODE> · act. <numéro> <libellé de
  l'activité>) » — l'activité prend la place du chiffre, comme la juridiction d'un code étranger (C-1d-2) ; le taux
  affiché reste le **taux légal** de la catégorie à la date (`atDate.rate`), jamais le taux net (principe 3 ; test A4 et mutation M11, AC-11), écrit
  selon C-2-19 : le **nombre** par `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts:76`, qui ne rend que le nombre : « 8,1 » en `fr-CH`, « 8.1 » ailleurs) et le **« % » par le gabarit** de chaque locale (`{ $rate } %` en `fr-CH` et `de-CH`, espace ordinaire ; `{ $rate }%` en `it-CH` et `en-CH`) ; un taux affiché seul passe par `libelleTaux(taux, locale)` (`features/vat-rates/vat-rates-at-date.svelte.ts:119`, clé `common-vat-rate`) — règle livrée par 85-4b (AC-18, C-4b-12 ; fiche d'epic de l'Epic 85, « Écriture des taux » ; C-0-27 du registre) ; le gabarit neuf porte donc `{ $rate } %` (fr, de) ou `{ $rate }%` (it, en), comme
  `vat-codes-select-option` (`fr-CH/messages.ftl:5257`). Une
  activité désactivée ajoute la marque « (activité inactive) ». La recherche trouve aussi le numéro et le libellé de
  l'activité. Alternative : afficher le taux net de l'année (écarté : « un code n'est pas un taux » ; le sélecteur n'a
  pas l'année fiscale, seulement la date ; Q-2-1). Réversible : oui.
- **C-2-6** — **Proposition : lue du serveur, présentée, confirmée par un seul appel.** Après la création d'une activité,
  la réponse du `POST` porte `codeProposal` (86-1b, AC-6) ; l'écran ouvre le **panneau de proposition** (dans la page,
  non une fenêtre : C-2-17) qui la montre **telle que le serveur la rend** : pour chaque code proposé (`code`, `label` modifiables ; `rateCategory`, méthodes en lecture), une
  case **initialement cochée selon `selected`** du serveur (`normal` cochée, `reduced` et `special` non cochées : l'écran
  ne tranche pas à sa place) ; `codeTaken: true` → case décochée et grisée tant que le code court n'est pas changé ;
  l'équivalence du code proposé vers le code de vente suisse (`equivalences`) et celles que le code de vente recevrait
  (`reverseEquivalences`), **une case chacune, cochée**, grisées si le code proposé est décoché ;
  `equivalenceCandidates` (zéro ou plusieurs candidats : aucune équivalence proposée) → phrase « plusieurs codes de vente
  possibles : rattachez à l'écran des codes » ; les codes nommés par une équivalence se résolvent par leur identifiant
  dans la liste des codes que le panneau lit à son ouverture (`listVatCodes()`, qui lit toujours les inactifs, `vat-codes.api.ts:31` ; lecture seule ;
  identifiant non résolu → « code n° <id> ») ; `existingEquivalences` → ligne « déjà rattaché à <code> ; inchangé ».
  Boutons *Annuler* puis *Créer les codes cochés* (charte BO1, VO2 ; le nom *Plus tard* de la rédaction d'origine est
  retiré, Q-2-7), avec la phrase « Vous pourrez les proposer de nouveau par *Proposer les codes*. ». **Rien n'est écrit
  avant le clic ; *Annuler* n'écrit rien.** *Proposer
  les codes* rouvre la proposition d'une activité **active** par `GET /vat-activities/{id}/code-proposal` (le serveur dit
  `codeTaken` et ne propose rien de déjà fait ; une activité **inactive** n'a aucune proposition, `codes: []`, C-1b-4 de
  86-1b : l'action est désactivée, C-2-20). Les noms de code et de catégorie
  viennent du serveur : l'écran n'écrit ni `ACT` ni catégorie. Réversible : oui.
- **C-2-7** — **Acceptation : `POST /vat-activities/{id}/codes`, tout ou rien.** 86-1b livre la route atomique (AC-7) que
  la première rédaction de cette fiche ne connaissait pas : l'écran envoie `{ codes: [{ code, label, rateCategory,
  equivalences, reverseEquivalences }] }` **réduit à ce qui est coché et confirmé** (une équivalence dont le code est
  décoché n'est pas envoyée), et c'est le serveur qui crée les codes, pose les équivalences, **refuse de remplacer** une
  équivalence existante (`400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]`) et audite. Un refus annule
  tout (`409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR`) : le message du serveur s'affiche dans le panneau, qui reste
  ouvert, rien n'est créé. Aucun `PUT` du code suisse par l'écran, aucun `payloadOf` dans ce parcours (le risque « champ
  oublié » ne s'y pose donc pas). Réponse `201 { codes, updatedCodes }` (86-1b AC-4, AC-7, C-1-14) : compte rendu lu
  **de la réponse** — « N codes créés » (`codes.length`) et, par code de `updatedCodes`, l'équivalence rattachée ; les
  codes de vente de `updatedCodes` ont une **nouvelle `version`** : l'écran ne garde aucun code lu avant la confirmation
  (la liste du panneau est jetée à sa fermeture, le magasin des activités et la page des codes relisent), si bien
  qu'aucun `PUT` ne part d'une version périmée (`409 OPTIMISTIC_LOCK_CONFLICT` sinon, 86-1b AC-7). Alternative
  écartée : les routes `vat-codes` en plusieurs appels (non atomique). Réversible : oui.
- **C-2-8** — **Avertissement de méthode** : `VAT_NET_RATE_METHOD_MISMATCH` est **lu du serveur** (86-1a, AC-10 ;
  rendu par 86-1b, AC-4 : `warnings` de chaque taux à la lecture, `{ netRate, warnings }` à l'écriture) et affiché dans
  la ligne du taux et, après un enregistrement dont la réponse porte un avertissement, dans le panneau du taux (étape
  d'information, *Fermer* ; elle montre tout avertissement du `PUT`, AC-7) — une seule source, le serveur. Le texte lit **les `params` du serveur** `{ year, method, yearMethod }`
  (86-1b AC-4), les deux méthodes libellées par `vatMethodLabel` ; `years` n'y sert pas (aucune seconde source).
  Aucun calcul client du cas. Réversible : oui.
- **C-2-9** — **Méthode proposée** dans le panneau d'un taux : celle de l'année si elle est `net_tax_rate` ou
  `flat_rate`, sinon `net_tax_rate` ; `flat_rate` n'est offert que si l'année est au taux forfaitaire ou si le taux
  reçu l'est déjà (le serveur reste l'autorité, `VAT_NET_RATE_INVALID`). La règle « taux forfaitaire réservé aux
  associations » n'est pas recopiée ici : ex-86-6 (epic de suite) la complétera si elle le veut, sans promesse de
  cette story. Année proposée : celle du jour (Zurich) si
  l'activité n'a pas de taux pour elle, sinon la suivante après le plus grand taux saisi. Réversible : oui.
- **C-2-10** — **Activité dans le dialogue des codes** : champ *Activité* (liste des activités **actives**, plus
  l'activité reçue si elle est désactivée, marquée), offert pour le genre `sale` ; une activité choisie fixe le genre
  `sale`, masque le chiffre (`null`) et la part déductible (100), exige la catégorie et restreint les méthodes à
  `net_tax_rate`, `flat_rate` (cases `effective` désactivées et décochées). Code employé (`inUse`) : le champ est en
  lecture seule, comme genre, catégorie et méthodes (86-1b, AC-3 : `change_le_sens` compare `activity_id`, `409
  VAT_CODE_IN_USE`). **Règle de l'epic** (86-1b, AC-2.3, C-1-7) : une vente imposable sans chiffre valide en TDFN ou au
  taux forfaitaire **exige une activité** — le dialogue le dit avant l'envoi (`activity-required`), **avec les deux
  bornes du serveur**, sans quoi l'écran bloquerait ce que le serveur admet : (a) la règle ne vaut que pour un code de
  juridiction `CH` (86-1b C-1-16 ; un code étranger ne reçoit ni l'erreur ni le champ *Activité*, `ActivityNotSwiss`) ;
  (b) en **modification**, elle ne s'applique pas à un code lu **déjà** dans ce cas (vente, sans chiffre, sans
  activité, valide pour au moins une des deux méthodes) tant que les méthodes `net_tax_rate`/`flat_rate` du formulaire
  sont incluses dans celles du code lu (tolérance de l'existant, 86-1b AC-3, C-1-11) — elle ne juge que ce qui **ajoute** une de ces méthodes ou crée le code. Réversible : oui.
- **C-2-11** — **Aucune figure neuve au manuel** : les captures vont aux journaux de la story (`kesh-gate-logs/`) ; le
  manuel décrit la section en texte. Alternative : une figure PNG sous `docs/manual/fr/screenshots/` (possible à la
  86-9 si le mainteneur la veut). Réversible : oui.
- **C-2-12** — **Désactiver une activité ne touche pas ses codes** : **la fenêtre de confirmation de désactivation** le dit
  avant le geste (« ses codes restent actifs ; désactivez-les à l'écran des codes » ; et les décomptes à venir changent), et
  l'avis qui suit la désactivation confirmée nomme l'activité désactivée, sans redire les codes (`vat-activities-deactivated`, Q-2-9, décision du mainteneur) ; aucune
  désactivation en cascade (un geste n'en fait pas un autre d'office). Réversible : oui.
- **C-2-13** — **Emplacement des parts (86-3)** : une zone vide `<div data-testid="vat-activities-shares-slot">` de
  `VatActivitiesSection`, sous la liste ; **aucune prop ni `{#snippet}`** (une prop sans appelant dans 86-2 serait du code
  mort). 86-3 y monte lui-même son panneau (`<VatActivitySharesPanel {years} />`, fichier du même répertoire ; `years`
  est déjà une prop de la section, AC-1) sans déplacer la mise en page. Alternative écartée : un snippet `parts` passé
  par `VatSettingsScreen` (une indirection de plus, et un montage à retoucher hors du répertoire). Aucune cellule de parts par ligne (le panneau de 86-3 est un
  tableau à lui : une cellule vide par ligne serait du balisage mort). Réversible : oui.
- **C-2-14** — **Adresse de l'écran** (attente de 86-5b, D-2) : `vat-activities/vat-activities.href.ts` exporte
  `VAT_ACTIVITIES_HREF = '/settings/vat#vat-activities'` et `vatActivitiesHref(activityId?, year?)` qui rend
  `/settings/vat?activity=<id>&year=<année>#vat-activities` (la requête **avant** l'ancre ; sans paramètre, la
  constante elle-même) ; la section porte `id="vat-activities"` et, si les deux paramètres sont là au
  chargement, **ouvre le panneau du taux de cette activité et de cette année** (création ou modification ; panneau de
  la page, C-2-17), sans rien écrire. Réversible : oui.
- **C-2-15** — **Quels refus l'écran traduit lui-même** : `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
  `VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_TECHNICAL_MISMATCH` (leur libellé dépend de la fenêtre ou du panneau : proposition de désactiver,
  recharger…). `VAT_ACTIVITY_INVALID` et `VAT_NET_RATE_INVALID` portent chacun plusieurs raisons (`details.reason`) que
  le serveur dit déjà en quatre locales (86-1b, AC-4) : l'écran montre **le message du serveur** (repli de `refusalText`),
  sans seconde table de raisons. Réversible : oui.
- **C-2-16** — **Pas de garde Rust** : 86-1b n'expose aucune liste close des codes de refus de ces routes dans
  `kesh-core` (elle ne pose que le mappeur d'`errors.rs`), et le numéro G34 est déjà pris (83-5b) : la fiche d'origine
  prévoyait un G34 « si 86-1 expose les listes ». La garantie est un test Vitest qui fige les codes exacts des tables
  et leurs clés dans les quatre catalogues (AC-12) ; le Change Log le dit. Si 86-1b livre des listes closes, une garde
  au prochain numéro libre de `textes_coherents.rs`, lu à T0 (G35 est pris depuis, #1864), les égale aux tables (réemploi de `cles_d_une_table`). Réversible : oui.
- **C-2-17** — **Règle d'interface du 10.12 (C-0-22), chaque formulaire et dialogue classé** :

  | Formulaire ou dialogue | Champs | Classe | Forme retenue |
  |---|---|---|---|
  | Activité, création et modification (`vat-activities-dialog`) | 2 (numéro, libellé) | moins de quatre champs | **fenêtre** (dialogue) : ce sont les seuls champs d'une activité, l'état *active* passe par *Désactiver* / *Réactiver* |
  | Taux net d'une année (`vat-activities-rate-panel`) | 6 (année, méthode, taux, taux propre, date, référence) | quatre champs ou plus | **panneau de la page**, ouvert sous la ligne de l'activité, avec son étape d'information (AC-7) |
  | Proposition des codes (`vat-activities-proposal-panel`) | 3 par code proposé (case, code court, libellé) + une case par équivalence, jusqu'à trois codes | quatre champs ou plus | **panneau de la page**, sous la ligne de l'activité, avec son compte rendu (AC-9) |
  | Désactiver une activité (`vat-activities-deactivate-confirm`) | 0 | confirmation (geste coûteux : les décomptes à venir changent, charte ME5, Q-2-9) | **fenêtre de confirmation** ; titre en question, corps (codes restés actifs, décomptes à venir changés), *Annuler* puis *Désactiver* |
  | Supprimer une activité (avec *Désactiver plutôt*) | 0 | confirmation (geste irréversible) | **fenêtre de confirmation** ; *Désactiver plutôt* est le choix confirmé dans cette fenêtre (pas de seconde fenêtre) |
  | Code TVA (`VatCodeDialog`, Epic 81, existant) | 11 avec le champ *Activité* (dix existants : la case *Actif* et la case d'autoliquidation de 85-6b2 comprises, les équivalences comptées pour un) | quatre champs ou plus | **inchangé dans cette story** (C-2-18) |

  **Composant du panneau : `PagePanel`** (`$lib/components/ui/page-panel`, posé par 85-4b, employé par
  `routes/(app)/products/+page.svelte:722` et `contacts/+page.svelte`) — rendu dans le flux, titre `h2`, largeur bornée
  à 48 rem, **Échap qui ferme sans enregistrer, focus au premier champ à l'ouverture et rendu au déclencheur à la
  fermeture**, tout cela porté par le composant (charte TE5, FO10, DE3) : la story **l'emploie, sans réécrire ni Échap
  ni focus** ; elle ne garde à sa charge que « un seul panneau ouvert à la fois » et le pied « Annuler » puis l'action
  (BO1). *(Rédaction d'origine, antérieure à 85-4b : patron `LetteringGroupPanel`, dont la suite du paragraphe garde
  la description pour mémoire.)* Ancien patron : composant rendu dans le flux de la page, non dans un `Dialog` — comme
  `LetteringGroupPanel` (`features/open-items/OpenItemsScreen.svelte:483`, `LetteringGroupPanel.svelte:55-65` : une
  `<section>` bordée, un titre `h2`, un bouton *Fermer*). **Ce que le patron n'a pas et que cette story prescrit** (le
  patron ne gère ni Échap ni focus : `grep -n "Escape\|focus" LetteringGroupPanel.svelte` vide) : touche Échap qui
  ferme, focus porté au premier champ à l'ouverture et rendu au bouton qui l'a ouvert à la fermeture — **portés par
  `PagePanel`**, constatés par un test du montage (non réécrits) ; un seul panneau ouvert
  à la fois dans la section (en ouvrir un autre ferme le premier, sans rien écrire). L'activité n'est pas une « fiche à
  historique » au sens de la règle : ses taux par année se lisent déjà dans la page, sous sa ligne (C-2-3) — aucune page
  entière (Q-2-6). Réversible : oui.
- **C-2-18** — **Le dialogue des codes reste un dialogue dans cette story** : 86-2 n'y ajoute qu'un champ (*Activité*) ;
  le passer en panneau (règle C-0-22, onze champs avec *Activité*) changerait l'écran des codes de l'Epic 81 et ses tests et E2E
  (`vat-codes.spec.ts`), hors du sujet des activités. Le point est **tracé** : une issue à ouvrir par l'orchestrateur
  (« écran des codes TVA : formulaire en panneau, règle du 10.12 »), « À reprendre ailleurs » du rapport de validation
  P2 ; Q-2-6 le pose au mainteneur. Alternative : la conversion dans cette story (troisième dossier lourd touché).
  Réversible : oui.
- **C-2-20** — **Activité inactive : pas de proposition** (86-1b C-1b-4 et AC-7, reprise croisée). Le serveur rend
  `codes: []` pour une activité inactive (lecture de `…/code-proposal` et réponse du `POST /vat-activities`) et refuse sa
  confirmation (`400 VALIDATION_ERROR` nommant `activityId`). L'action *Proposer les codes* est donc **désactivée** sur
  une activité inactive, avec l'infobulle « Réactivez l'activité pour proposer ses codes. » (`vat-activities-proposal-inactive-hint`),
  portée par un `<span class="inline-flex" title=…>` qui enveloppe le bouton désactivé, et par le `title` du bouton (un
  bouton désactivé ne reçoit pas le survol : patron de `settings/fiscal-years/+page.svelte:551-557`) ;
  une proposition reçue **vide** (activité créée inactive par `POST` avec `active: false`, ou devenue inactive entre deux lectures) montre la phrase « Aucun code à
  proposer pour cette activité. » (`vat-activities-proposal-empty`), sans bouton de création (*Annuler* seul, qui ferme le panneau) ; un refus de confirmation
  d'une activité devenue inactive montre le message du serveur dans le panneau (AC-9), qui reste ouvert. Alternative
  écartée : offrir l'action et laisser le serveur refuser (un écran qui propose ce qui est voué au refus). Réversible : oui.
- **C-2-19** — **Écriture des taux — rétabli à la validation P7** (reprise de l'Epic 85 ; C-0-27 et la forme livrée
  par 85-4b ; retiré en P4 au profit de C-0-24, qui ne vaut plus). La rédaction de P2-P3 (« % » porté par le gabarit, mais
  espace insécable et alignement par 86-2 des trois gabarits existants du sélecteur) et celle de P4-P6 (C-0-24) ne valent
  plus : les gabarits existants sont ceux de 85-4b, à espace ordinaire. Ce qui vaut désormais : **tout taux montré
  par cette story** (taux net de la liste et du panneau, taux légal du sélecteur, taux attendu d'un refus
  `VAT_NET_RATE_TECHNICAL_MISMATCH`) s'écrit selon la règle livrée par l'Epic 85 (relue à la validation P7, au code) :
  le **nombre** par `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts:76`, qui ne rend que le nombre : « 8,1 » en `fr-CH`, « 8.1 » ailleurs) et le **« % » par le gabarit** de chaque locale (`{ $rate } %` en `fr-CH` et `de-CH`, espace ordinaire ; `{ $rate }%` en `it-CH` et `en-CH`) ; un taux affiché seul passe par `libelleTaux(taux, locale)` (`features/vat-rates/vat-rates-at-date.svelte.ts:119`, clé `common-vat-rate`) — règle livrée par 85-4b (AC-18, C-4b-12 ; fiche d'epic de l'Epic 85, « Écriture des taux » ; C-0-27 du registre). Locale lue par `i18nLocale()` comme `VatCodeSelect.svelte:94`. Les gabarits neufs qui portent un
  taux (`vat-codes-select-option-activity`, le refus `{ $expectedRate }`) écrivent le « % » selon la locale et
  **s'ajoutent à l'`INVENTAIRE` de `ecriture-des-taux.test.ts`** (variables à taux nommées) ; aucune espace insécable ;
  ni nouvelle fonction de format, ni `formatVatRate` (la garde l'interdit), ni « % » écrit dans le code. *(La
  rédaction P4 à P6 — « % » rendu par la fonction, gabarits à `{ $rate }` sans « % », `formatSwissRate` déplacé par
  85-4b — décrivait une forme que 85-4b n'a pas livrée : `formatSwissRate` est resté dans `amount-format.ts` et rend le
  nombre seul.)* L'API reste au point (`"7.80"`) : la valeur envoyée vient de `decimalOf`, jamais de la chaîne affichée.

- **C-2-21** — **Charte d'interface** (`charte-interface.md` de `main`, relue à la validation P7 ; le composant commun
  est employé quand il existe dans la branche, sinon l'écart est déclaré). Règles exercées : **TE5/FO10/DE3**
  (`PagePanel`, C-2-17) ; **TE6** (fenêtre d'activité, deux champs) ; **BO1** (« Annuler » en contour puis l'action
  pleine, à droite, dans la fenêtre d'activité, les panneaux et les confirmations) ; **BO2** (un seul bouton plein par
  zone) ; **BO4** (*Supprimer* en rouge plein derrière sa confirmation ; les boutons de la ligne *Désactiver* et *Réactiver*, et
  *Désactiver plutôt* de la fenêtre de suppression (où le seul plein est *Supprimer*), en contour neutre ; le bouton *Désactiver* de la fenêtre de désactivation, plein non rouge par BO1) ; **BO7** (*Proposer les codes* désactivée dit pourquoi, C-2-20) ; **ME5** (deux confirmations, chacune
  titrée en question, une phrase sur la conséquence, « Annuler » puis le verbe du titre : la **suppression**, irréversible —
  « Supprimer l'activité 12345 Conseil ? » — ; la **désactivation**, coûteuse au sens de ME5 parce qu'elle change le calcul
  des décomptes à venir — « Désactiver l'activité 12345 Conseil ? », corps : ses codes restent actifs, les décomptes à venir
  changent ; *Annuler* puis *Désactiver* — : Q-2-9, décision du mainteneur ; la *Réactiver* de la ligne, qui rétablit sans
  rien perdre, part sans fenêtre) ; **FO2** (date et référence de la décision marquées
  « (facultatif) ») ; **FO4** (refus qui vise un champ sous ce champ : numéro d'activité pour `VAT_ACTIVITY_DUPLICATE`,
  taux pour `VAT_NET_RATE_TECHNICAL_MISMATCH` ; refus de tout le formulaire en tête du panneau, jusqu'à correction ou
  fermeture) ; **TA1/TA2** (tableaux par `ui/table`, existant ; taux à droite) ; **TA5** (`EmptyState` existant :
  « Aucune activité. » ; le bouton « + Nouvelle activité » de l'en-tête de la section, AC-2, est l'action de création ; voir l'écart `EmptyState` ci-dessous) ; **TA7** (erreur de chargement :
  message et « Réessayer », jamais une liste vide) ; **TA12** (activité inactive : `StatusBadge` existant, texte
  atténué lisible) ; **VO2** (*Annuler*, *Fermer*, *Créer*, *Enregistrer*, Q-2-7) ; **AC8** (titre de la section en
  `<h2>`). **Écarts laissés** (charte § 14, composants absents de la branche ou hors du sujet) : **FO6** — la date de
  la décision se saisit par le champ de date de la branche (`Input type="date"`, comme
  `VatSettingsScreen.svelte:516`) faute de `DateInput` (Epic 100, non fusionné) ; **ME2** — les erreurs d'un geste en
  notification passent par le `notifyError` de la branche (`shared/utils/notify.ts:58`) et les réussites par `notifySuccess`
  (l. 33, ME1), jamais par `toast.error` / `toast.success` directs comme le reste de l'écran (`VatSettingsScreen.svelte:253`,
  `:312`) — l'écart restant est la durée : il dure six secondes, celui de 98-7, qui reste jusqu'à fermeture, n'est pas
  fusionné ; le passage par `notifyError` le rendra conforme sans toucher la section ; **TA5, action dans l'état vide** — `EmptyState` ne porte ni bouton ni
  action (« Ni titre, ni icône, ni bouton », `empty-state.svelte`) : le bouton de l'en-tête reste l'unique action de création,
  jusqu'à ce que le composant la porte ; **ME5, confirmation** — `ConfirmDialog` (charte § 14) n'existe pas dans la branche :
  les deux confirmations (suppression, désactivation) sont faites sur `Dialog` (`components/ui/dialog`), au patron de la
  charte, jusqu'à ce que le composant commun existe ; **TA9/BO5, actions de ligne** (revue de code P1, L7) — les
  actions d'une activité et d'un taux sont des boutons texte en contour, non des icônes à bulle : `RowActions` et
  `IconLink` sont absents de la branche ; l'écart se lève quand ils y entrent. **ME5, désactivation : conforme** (confirmation retenue, Q-2-9, décision
  du mainteneur) ; **VO2, avis de désactivation : sans objet** (l'avis est un simple `notifySuccess`, sans bouton) ; **TE5** pour le dialogue des
  codes (onze champs avec *Activité*, C-2-18, issue à ouvrir) ; les écarts propres à `VatSettingsScreen` et à la page des codes (`<h1>`
  fait main, en-tête) restent à l'epic de l'interface qui passera ces écrans (charte, Q4 : les écrans de la TVA attendent
  son entrée). Réversible : oui.

## Critères d'acceptation

### La section et ses données

1. **AC-1 — Montage et accès.** `VatSettingsScreen` monte `VatActivitiesSection` après la section *Années*
   (`data-testid="vat-activities-section"`), en lui passant `years` (`data.years`) ; la page reste réservée à
   l'Administrateur (`+page.ts` inchangé). La section charge `GET /api/v1/vat-activities?includeInactive=true`
   (D-1) puis les taux nets de chaque activité (C-2-3) ; chargement, erreur (`vat-activities-load-error`) et liste vide
   (`vat-activities-empty`, « Aucune activité. ») ont chacun leur état ; une erreur de la section n'empêche pas le
   reste de l'écran. Phrase d'aide (C-2-2). *Test* : Vitest du composant (bouchon du client) — les quatre états ; un
   échec du chargement des activités laisse les sections *Inscriptions* et *Années* rendues.
2. **AC-2 — Liste.** En tête de la section, le bouton **« + Nouvelle activité »** (`vat-activities-new`, le seul bouton plein de la zone, charte VO2, BO2) ouvre la fenêtre de création (AC-3). *Test* : Vitest — le bouton est présent liste vide comprise et ouvre la fenêtre. Une ligne par activité (`vat-activities-row`, `data-activity-number`), triée par numéro :
   numéro, libellé, état (*active* / *inactive*, la case « afficher les inactives » décochée par défaut filtre côté
   client), marque *employée* si `inUse`, actions *Modifier*, *Désactiver* / *Réactiver*, *Supprimer*, *Ajouter un taux* et
   *Proposer les codes* (C-2-6 ; désactivée si l'activité est inactive, C-2-20) ; *Ajouter un taux*, *Modifier* d'un taux et *Proposer les codes* ouvrent leur
   **panneau sous la ligne de l'activité** (C-2-17). Sous la liste, la zone réservée aux parts (C-2-13). Sous chaque ligne, le sous-tableau
   des taux (AC-5).

### Créer, modifier, désactiver, supprimer une activité

3. **AC-3 — Créer et modifier.** Fenêtre (`vat-activities-dialog` ; deux champs : C-2-17) : numéro (`vat-activities-number`) et libellé
   (`vat-activities-label`). Validation client avant envoi (`vat-activities.validate.ts`, fonction pure
   `validateActivityForm`) : numéro vide, ou ni cinq chiffres ni `T` suivi de quatre chiffres (`^\d{5}$|^T\d{4}$`,
   jugé sur le texte sans espaces de tête et de queue) ; libellé vide ou de plus de **128 caractères** (86-1a, AC-2 : `VARCHAR(128)` ; 86-1b AC-4 : « libellé 128 caractères » ; constante `ACTIVITY_LABEL_MAX_LEN`
   du module de validation, **miroir** de la borne du serveur, son test la nomme). Création : `POST /vat-activities` ; modification : `PUT /vat-activities/{id}` avec `version` (corps plein :
   `activityNumber`, `label`, `active`). Refus serveur (`VAT_ACTIVITY_INVALID` : message du serveur ; `409 VAT_ACTIVITY_DUPLICATE` : numéro déjà pris, champ
   numéro signalé ; `409 VAT_ACTIVITY_IN_USE` : le numéro d'une activité employée ne change pas, 86-1b Q-1-3 — le champ
   numéro est **en lecture seule** quand `inUse`, et le refus reste traduit si l'activité est devenue employée entre
   deux lectures ; `400 VAT_NET_RATE_TECHNICAL_MISMATCH` d'un `PUT` qui passe le numéro à un code technique alors qu'un
   taux existant diffère ; `404 VAT_ACTIVITY_NOT_FOUND`) affichés par `refusalText` des activités (AC-12) ; conflit de version ou activité disparue → message, liste
   relue, dialogue repris sur la ligne à jour ou fermé (patron `rafraichirDialogue`). Après une création réussie (`201 { activity, codeProposal }`), la
   fenêtre se ferme et le panneau de proposition s'ouvre sous la ligne de l'activité (AC-8) si `codeProposal.codes`
   n'est pas vide. **Chaque écriture réussie (création, modification) relit le magasin des activités** (`recharger()`,
   C-2-4). *Tests* : Vitest de
   `validateActivityForm` (libellé de 128 caractères ✓, 129 ✗ ; table : `12345` ✓, `T0001` ✓, `1234` ✗, `123456` ✗, `t0001` ✗, `T12345` ✗, `ABCDE` ✗,
   ` 12345 ` ✓ envoyé `12345`) ; Vitest de la fenêtre (corps envoyé, version au `PUT`, relecture du magasin après succès).
4. **AC-4 — Désactiver, réactiver, supprimer.** *Désactiver* / *Réactiver* : `PUT` plein des valeurs reçues avec
   `active` inversé et `version`. *Désactiver* passe par une **fenêtre de confirmation** (`vat-activities-deactivate-confirm` ;
   charte ME5 : geste coûteux, il change le calcul des décomptes à venir ; Q-2-9, décision du mainteneur) : titre en question
   (`vat-activities-deactivate-confirm-title`, « Désactiver l'activité { $number } { $label } ? »), corps
   (`vat-activities-deactivate-confirm-body` : les codes de l'activité restent actifs, à désactiver à l'écran des codes, C-2-12 ;
   les décomptes à venir ne compteront plus cette activité — *annoté le 2026-12-27 : faux, corrigé dans les quatre langues ; les décomptes continuent de compter ses lignes*), boutons **« Annuler »** (contour, ferme sans rien écrire) puis
   **« Désactiver »** (`vat-activities-deactivate-confirm-submit`, bouton plein de la variante par défaut, **non rouge** : charte BO1 — l'action de la fenêtre est le seul bouton plein, BO2 — et BO4, le rouge plein étant réservé à l'irréversible ; le bouton *Désactiver* de la ligne, qui ouvre la fenêtre, reste en contour neutre). *Désactiver* confirmé envoie le
   `PUT`, ferme la fenêtre, annonce le succès par un simple **`notifySuccess`** (`vat-activities-deactivated`) et relit le magasin
   (M9) ; un refus (409 de version, activité disparue) reste dans la fenêtre (`refusalText`), liste relue. *Réactiver* (ligne
   d'une activité inactive) n'a pas de fenêtre (rien ne se perd) et s'annonce par `notifySuccess` (`vat-activities-reactivated`).
   *Désactiver plutôt* (refus de suppression, ci-dessous) est la désactivation choisie **dans** la fenêtre de suppression, qui
   montre alors le même corps de conséquence (`vat-activities-deactivate-confirm-body`) au-dessus du bouton : pas de seconde
   fenêtre ; même `PUT`, même avis.
   *Supprimer* : confirmation, `DELETE /vat-activities/{id}` avec `{ version }` ; `409 VAT_ACTIVITY_IN_USE` → message
   traduit qui **propose la désactivation** (bouton *Désactiver plutôt* dans la même fenêtre de confirmation) ; le bouton
   *Supprimer* reste offert même si `inUse` (le serveur décide ; l'infobulle dit « employée : se désactive »). Chaque écriture réussie (désactivation, réactivation,
   suppression) relit le magasin des activités (`recharger()`, C-2-4). *Tests* :
   Vitest — le clic sur *Désactiver* ouvre la fenêtre (`role="dialog"`, titre, corps, *Annuler* avant *Désactiver*) **sans
   rien envoyer** ; *Annuler* ferme sans `PUT` ; un 409 de version au `PUT` confirmé laisse la fenêtre ouverte avec le refus (`refusalText`) et relit le magasin ; *Désactiver* confirmé envoie tous les champs reçus avec `active: false` et la
   `version`, puis `notifySuccess` (espion, clé `vat-activities-deactivated`, sans action) et relecture du magasin ; *Réactiver*
   envoie le `PUT` sans fenêtre ; 409 `VAT_ACTIVITY_IN_USE` → texte, corps de conséquence et bouton de repli, qui envoie le `PUT`
   de désactivation et montre le même avis ; magasin relu après chaque écriture réussie (*Mutation M9*, *Mutation M10*).

### Les taux nets par année

5. **AC-5 — Lire, saisir, modifier, supprimer un taux.** Sous-tableau par activité (`vat-activities-rates-<id>`) :
   année, méthode (`vatMethodLabel`), taux (`libelleTaux(rate, locale)` : « 7,8 % » en `fr-CH`, C-2-19),
   *taux propre* (Oui/Non), date de la décision (`formatSwissDate`), référence, avertissements (AC-7), actions
   *Modifier*, *Supprimer*. **Panneau** du taux (`vat-activities-rate-panel`, sous la ligne de l'activité ; six
   champs : C-2-17) : année (entier, figée en modification), méthode (C-2-9), taux, case *Taux propre de
   l'activité* (cochée par défaut, C-0-8) avec une phrase d'aide (« décochez si l'AFC applique à cette activité le
   taux d'une autre »), date de la décision (facultative), référence (facultative, **64 caractères** au plus, 86-1a AC-3, miroir `AFC_REFERENCE_MAX_LEN`). Année : entier de 1000 à 9999, jugé par le client avant l'envoi ; une année du chemin que le serveur refuse rend `400 VALIDATION_ERROR` qui nomme `year` (86-1b AC-4 et C-1b-3 : **aucune raison `year_invalid`** de `VAT_NET_RATE_INVALID`), dont l'écran montre le message du serveur.
   Validation client `validateNetRateInput` = `validateRateInput` (réemployé, **sans copie**) + « strictement positif »
   (`0` refusé). Envoi `PUT /vat-activities/{id}/net-rates/{year}` (corps `{ method, rate, ownRate, grantedOn,
   afcReference, version? }`, `version` en modification seulement, date et référence vides envoyées `null` ; réponse
   `201` à la création, `200` au remplacement, `{ netRate, warnings }`).
   Suppression : `DELETE …/net-rates/{year}` avec `{ version }`. Refus : `VAT_NET_RATE_INVALID` (message du serveur, C-2-15), `VAT_NET_RATE_TECHNICAL_MISMATCH` (« le code technique de
   cette activité impose le taux de la norme, { $expectedRate } » (le « % » au gabarit de la locale, C-2-19) — `details.expectedRate` est une chaîne décimale en
   pour-cent, `"3.00"`, 86-1b AC-4 ; nombre écrit par `formatSwissRate`, « % » par le gabarit, « 3 % » en `fr-CH`, C-2-19). **Aucun
   refus lié aux décomptes déposés**, ni à cette story ni plus tard : un taux changé ou supprimé après un dépôt
   s'enregistre ; 86-5a2 ajoute aux `warnings` du `PUT` l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`, que l'étape
   d'information de l'AC-7 affiche, avec son libellé à `VAT_ACTIVITIES_WARNING_LABELS` et son test (AC-14 de 86-5a2) ;
   le `DELETE` reste `204` et n'affiche rien de neuf. Un code de refus inconnu de la table montre le message du serveur.
   *Tests* : Vitest de `validateNetRateInput` (`0` ✗, `0.01` ✓, `100` ✓, `100.01` ✗, `6.234` ✗, vide ✗) ;
   Vitest du panneau (corps, `null` des facultatifs, version, taux envoyé `"7.8"` à point quelle que soit la locale) ;
   refus `VAT_NET_RATE_TECHNICAL_MISMATCH` affiché avec « 3 % » (fr-CH), panneau ouvert ; ligne de la liste affichée
   « 7,8 % » en `fr-CH`.
6. **AC-6 — Taux annuel, limite écrite.** Le panneau d'un taux porte la phrase « Un taux vaut pour toute l'année
   civile ; un changement décidé par l'AFC en cours d'année n'est pas pris en charge (voir le manuel). » Aucune date de
   début dans l'année n'est saisie (C-0-7).
7. **AC-7 — Avertissements du taux (méthode, et tout autre du `PUT`).** Un taux dont la réponse porte `VAT_NET_RATE_METHOD_MISMATCH` (C-2-8) montre
   dans sa ligne une marque (`vat-activities-rate-warning`, `data-code`) et le texte traduit (« Année { $year } : ce
   taux est de la méthode { $method }, l'année est réglée en { $yearMethod }. », valeurs lues des `params` de
   l'avertissement, `{ year, method, yearMethod }`, 86-1b AC-4, méthodes libellées par `vatMethodLabel`, C-2-8) ; un
   enregistrement dont la réponse porte un avertissement passe le panneau du taux à une étape d'information (*Fermer*) au lieu de le
   fermer. **Jamais bloquant** : l'enregistrement est déjà fait. *Test* : Vitest — réponse `PUT` avec l'avertissement
   (`params` dont `yearMethod` diffère de la méthode de `years` du composant : le texte suit les `params`) → étape
   d'information, taux affiché dans la liste ; réponse sans avertissement → panneau fermé. *Mutation M5.* L'étape
   d'information montre **tout** avertissement des `warnings` du `PUT` (texte par `warningText` et la table
   `VAT_ACTIVITIES_WARNING_LABELS` ; un code inconnu de la table montre son code, comme `refusalText` montre le message
   du serveur), non le seul `VAT_NET_RATE_METHOD_MISMATCH` : 86-5a2 y fait passer `VAT_NET_RATE_CHANGED_AFTER_FILING`
   (taux changé après un dépôt, rendu au `PUT` seulement, jamais à la lecture) en ajoutant sa seule entrée de table
   (décision du décideur TVA du 2026-12-17). *Test* complémentaire : réponse `PUT` portant un code fictif
   `VAT_UNKNOWN_WARNING_FOR_TEST` → étape d'information qui le montre, jamais un refus.

### Les codes proposés

8. **AC-8 — Proposition, rien d'office.** Panneau de proposition (`vat-activities-proposal-panel`, sous la ligne de
   l'activité, C-2-6, C-2-17), alimenté
   par `codeProposal` de la réponse du `POST /vat-activities` ou par `GET …/{id}/code-proposal` : une ligne par code
   proposé (case `vat-activities-proposal-code`, **état initial = `selected` du serveur**, champs code court et libellé
   modifiables, catégorie et méthodes en lecture ; `codeTaken` → case décochée et grisée jusqu'au changement du code
   court) ; sous chaque code, ses équivalences (`equivalences`, `reverseEquivalences` : case
   `vat-activities-proposal-equivalence`, texte « <code> → <code> pour la méthode <méthode> », les codes nommés par
   leur identifiant résolu dans la liste des codes que le panneau lit à son ouverture — `listVatCodes()`, lecture seule ; non résolu → « code n° <id> », C-2-6) ; `equivalenceCandidates` plusieurs → phrase de rattachement
   manuel ; `existingEquivalences` → « déjà rattaché ; inchangé ». **Aucun appel d'écriture** à l'ouverture ni à
   *Annuler*. Proposition **vide** (`codes: []`, activité créée inactive ou devenue inactive) → phrase « Aucun code à proposer pour cette activité. », aucun bouton de création (C-2-20). Une équivalence dépendant d'un code décoché se décoche et se grise. *Tests* : Vitest — ouverture puis
   *Annuler* : zéro appel d'écriture après la création de l'activité (espion du client ; *Mutation M3*) ; état initial lu
   de `selected` (normal cochée, les autres non) ; `codeTaken` décoché ; code décoché → ses équivalences grisées ; activité inactive → *Proposer les codes* désactivée avec son infobulle, proposition vide → phrase et aucun bouton de création.
9. **AC-9 — Acceptation.** *Créer les codes cochés* envoie **un seul** `POST /vat-activities/{id}/codes` (C-2-7), corps
   `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` construit par la fonction pure
   `corpsDeConfirmation(proposition, etat)` de `vat-activities-proposal.ts` : seulement les codes cochés, avec leurs
   noms éventuellement modifiés, et seulement les équivalences cochées dont le code l'est aussi ; aucune case cochée →
   bouton désactivé (le serveur exige 1 à 3 codes). Succès (`201 { codes, updatedCodes }`, 86-1b AC-4, C-1-14) →
   compte rendu lu de la réponse (« N codes créés » = `codes.length` ; une ligne par équivalence de chaque code de `updatedCodes` dont `equivalentCodeId` est l'identifiant d'un code de
   `codes`, « <code> rattaché à <code créé> » : aucune lecture supplémentaire), la liste des codes du panneau jetée (les `version` de `updatedCodes` l'ont
   périmée, C-2-7), puis relecture du magasin des activités (`recharger()`) et de la section. Refus (`409
   VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR`) : message du serveur dans le panneau, qui reste
   ouvert avec les cases telles quelles ; **rien n'est créé** (tout ou rien, 86-1b AC-7). *Tests* : Vitest du module pur
   (`corpsDeConfirmation` : code décoché → absent et ses équivalences aussi ; nom modifié repris ; *Mutation M2* : une
   équivalence d'un code décoché est envoyée) ; Vitest du panneau : un seul appel, corps exact, refus affiché et
   panneau ouvert, succès → compte rendu tiré de `codes` et `updatedCodes` de la réponse (bouchon : deux codes créés,
   un code mis à jour → « 2 codes créés » et une ligne de rattachement).

### L'activité à l'écran des codes et au sélecteur

10. **AC-10 — Écran des codes.** `VatCodeResponse` reçoit `activityId: number | null` (aucun résumé : C-2-4) ; `VatCodePayload` reçoit `activityId: number | null` ; **`payloadOf` le recopie** (86-1b AC-3 et Q-1b-1 : un `PUT` **sans** `activityId` garde
    l'activité enregistrée, `null` la retire ; le champ est **toujours envoyé**, comme `reverseCharge` de 85-6b2, pour
    qu'un corps plein dise la valeur voulue — celle du code lu pour la désactivation et la réactivation (le verrou de
    version protège d'une lecture périmée), celle du formulaire pour le dialogue — sans compter sur la règle de l'absence) ; le corps du dialogue (`VatCodeDialog.svelte`,
    l. 264, à côté de `reverseCharge`) l'envoie. La page `settings/vat-codes` ajoute la colonne *Activité* (`vat-codes-col-activity` ;
    « <numéro> <libellé> » lus du magasin des activités par `activityId` (C-2-4), « — » sans activité, marque si
    l'activité est inactive ;
    `data-testid="vat-codes-activity-<code>"`). Le dialogue ajoute le champ *Activité* (C-2-10 ;
    `data-testid="vat-codes-activity-select"`), alimenté par le magasin des activités (C-2-4).
    Validation client des règles d'un code d'activité (`validateVatCodeForm` étendu d'un champ `activityId` : méthode
    `effective` cochée, chiffre posé, catégorie absente → erreurs `activity-methods`, `activity-form-box`,
    `category-required` ; **et** une vente sans chiffre ni activité dont les méthodes comprennent `net_tax_rate` ou
    `flat_rate` → `activity-required`, règle de l'epic, 86-1b AC-2.3 — **seulement** pour un code de juridiction `CH`,
    et, en modification, seulement si le formulaire **ajoute** `net_tax_rate` ou `flat_rate` aux méthodes du code lu,
    C-2-10, 86-1b C-1-11 et C-1-16 : `validateVatCodeForm` reçoit aussi `jurisdiction` — `juridiction` du dialogue,
    `VatCodeDialog.svelte:189` — et `original`, `{ kind, formBox, activityId, methods }` du code lu, `null` à la création :
    la tolérance suppose un code lu **déjà** vente sans chiffre ni activité, ce que les seules méthodes ne disent pas) ; le refus serveur de
    ces règles est le refus
    existant **`400 VALIDATION_ERROR` nommant le champ** (86-1b, C-1-2 : `VAT_CODE_ACTIVITY_RULES` n'est pas créé) :
    le dialogue montre le message du serveur comme pour tout refus de règle, aucune table neuve. *Tests* : Vitest `payloadOf`
    (code d'activité → `activityId` recopié ; *Mutation M1*) ; Vitest du dialogue (activité choisie → genre `sale`,
    chiffre masqué, cases `effective` désactivées ; corps envoyé avec `activityId` ; vente sans activité cochée
    `net_tax_rate` → `activity-required` ; **code lu déjà vente sans activité valide en TDFN, libellé seul changé →
    aucune erreur** ; ce même code auquel on ajoute `flat_rate` → `activity-required` ; **code lu achat (méthodes dont `net_tax_rate`) dont on change le genre en vente, méthodes inchangées → `activity-required`** (la tolérance ne vaut que pour un code lu déjà vente sans activité) ; code de juridiction `DE` sans
    activité valide en TDFN → aucune erreur ; code employé → champ en lecture seule) ; test de la page (colonne).
11. **AC-11 — Sélecteur.** `libelleOption` (`vat-code-select.ts:276`, reçoit l'activité résolue par le magasin, C-2-4) : un code dont `activityId
    !== null` est libellé selon C-2-5 (clés littérales `vat-codes-select-option-activity` et `…-activity-no-rate` ; **activité
    non résolue** → libellé sans la partie activité, aucune erreur) ; un code
    d'activité **renommé** (code court quelconque) l'est aussi — **la reconnaissance passe par `activityId`, jamais par
    le nom** (*Mutation M4*). `libelleMarque` ajoute « (activité inactive) » (`vat-codes-select-activity-inactive-mark`)
    si `activity.active === false`. `correspond` (l. 340) trouve un code par le numéro (début) et le libellé
    (sous-chaîne) de son activité. Taux écrit comme les autres options du sélecteur (`tauxCourt`, `vat-code-select.ts:266`, qui appelle
    `formatSwissRate`, C-2-19) ; les gabarits neufs `vat-codes-select-option-activity` portent le « % » selon la locale
    (`{ $rate } %` fr et de, `{ $rate }%` it et en) et entrent à l'`INVENTAIRE` de `ecriture-des-taux.test.ts` ; **les gabarits existants du sélecteur et les tests qui figent leur libellé ne sont pas
    touchés par cette story** (forme livrée par 85-4b, AC-18, gardée par `ecriture-des-taux.test.ts`). **`VatCodeLabel.svelte`** (85-4b, lecture
    seule) passe le résolveur du magasin à `libelleOption` comme `VatCodeSelect` (même condition : le magasin n'est lu que
    si le code porte une `activityId`), pour que la fiche d'une facture ou d'un avoir et la liste des articles nomment
    l'activité (Q-2-8). Aucun autre comportement
    du sélecteur ne change. *Tests* : `vat-code-select.test.ts`
    — libellé avec et sans taux (« 8,1 % » en `fr-CH`, espace ordinaire, « 8.1% » en `it-CH`), code renommé `XYZ` d'activité,
    marque inactive, recherche « 123 » et « conseil » ; tests existants verts dans la forme posée par 85-4b ;
    `VatCodeLabel.test.ts` (activité nommée, magasin non lu sans `activityId` ; double d'`i18nMsg` et `i18nLocale` rendant `fr-CH` comme celui de `VatCodeSelect.test.ts`) ; **chaque test commence par `reinitialiserActivites()` et `vi.clearAllMocks()`** (le magasin est un module à instance partagée : un cache laissé par un test précédent rendrait vide l'assertion « le magasin n'est pas lu » et fausserait « un seul appel »). **Test A4** (renommage A1, 2026-12-17),
    **au niveau des composants**, seul niveau où le taux net est atteignable (`libelleOption` est pure et synchrone,
    D-1 : `activity` ne porte aucun taux ; un test de la fonction pure ne peut pas rougir si un composant lit le taux
    net) : dans `VatCodeSelect.test.ts` (par `VatCodeSelectHarness.svelte`) **et** dans `VatCodeLabel.test.ts`, le
    module `vat-activities.api` est simulé (`vi.mock`) — `listVatActivities` rend l'activité `123`, `listNetRates` est
    un espion qui rend un taux net de `6.20` pour l'année — ; un code d'activité dont le taux légal de la catégorie à la
    date (`atDate.rate`) vaut `8.10` est rendu ; **sonde positive**, attendue par `waitFor` : le texte (la valeur du champ, `VatCodeSelect` ; le texte de l'étiquette, `VatCodeLabel`) contient « act. 123 » (le chemin du
    magasin a tourné) ; les assertions négatives (« 6,2 », `listNetRates`) se lisent **après** cette sonde et un tour de la boucle d'événements ; il contient « 8,1 % » en `fr-CH`, **jamais** « 6,2 », et **`listNetRates` n'est jamais
    appelé** (*Mutation M11*). `vat-code-select.test.ts` garde seulement, en non-régression, le libellé « 8,1 % » d'un
    code d'activité à taux légal `8.10` (la fonction pure ne figure pas comme test de M11). 85-4b est dans la branche (fusion
    `4e93e7a1a`) : la condition d'arrêt de la rédaction P4 est levée ; la story ne réécrit ni `formatSwissRate` ni les
    gabarits existants.

### Libellés, documentation, preuves

12. **AC-12 — Libellés et i18n.** `frontend/src/lib/features/vat-activities/vat-activities-labels.ts` : table
    `VAT_ACTIVITIES_REFUSAL_LABELS` (code → `[suffixe, repli]` : `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
    `VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_TECHNICAL_MISMATCH` — les deux `…_INVALID` montrent le message du serveur,
    C-2-15) et table `VAT_ACTIVITIES_WARNING_LABELS` (`VAT_NET_RATE_METHOD_MISMATCH` tel que le rend la route des taux nets ;
    86-3 y ajoute ses deux avertissements **annuels**, `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` (dépassement régulier) et
    `VAT_NET_RATE_LAPSED` (caducité), trois années civiles closes de suite (décision Q-3-1), AC-12 et AC-15 de 86-3 :
    clés `vat-activities-warning-share-above-threshold` et `vat-activities-warning-net-rate-lapsed`, dont les textes
    portent `{ $activity }`, `{ $threshold }`, `{ $periods }`, `{ $first }`, `{ $last }` et `{ $from }` — variables que
    `warningText` de cette story **ne lit pas** (patron de `vat-settings-labels.ts:59` : `year` et `years` seulement ; 86-2
    ne l'étend pas) : ces deux textes sont rendus par `vatActivityWarningText` de 86-3, qui lit la table pour la clé ; les avertissements **de saisie** `VAT_NET_RATE_MISSING` et le `VAT_NET_RATE_METHOD_MISMATCH` d'une
    écriture vont à `VAT_ENTRY_WARNING_LABELS` de 86-3, AC-13, non à cette table), **à la forme imposée de G28** (une entrée par ligne, clé littérale, aucun
    commentaire dans le bloc) ; `refusalText` et `warningText` au patron de `vat-settings-labels.ts`. Aucun libellé de
    refus de règle de code (refus existant, C-2-15). Clés neuves de la confirmation et de l'avis de désactivation (Q-2-9, décision du mainteneur) : `vat-activities-deactivate-confirm-title` (« Désactiver l'activité { $number } { $label } ? »), `vat-activities-deactivate-confirm-body` (« Ses codes TVA restent actifs ; désactivez-les à l'écran des codes. Les décomptes à venir ne compteront plus cette activité. »), `vat-activities-deactivate-confirm-submit` (fr « Désactiver », de « Deaktivieren », it « Disattiva », en « Deactivate »), `vat-activities-deactivated` (« Activité { $number } { $label } désactivée. » : l'avis nomme la chose, charte ME1), `vat-activities-reactivated` (« Activité { $number } { $label } réactivée. ») ; le bouton *Annuler* de la fenêtre emploie la même clé que les autres *Annuler* de la section. Toutes les clés neuves (`vat-activities-*`, `vat-codes-*`) dans les
    **quatre** catalogues, aux mêmes variables ; `lint-i18n-ownership` vert ; `sitesTotal` (`i18n-keys.test.ts:1718`)
    **recompté** depuis la source et la ligne de commentaire qui l'accompagne écrite (« Story 86-2 : <valeur lue à T0> → N », N
    mesuré ; base 5340 à `4e93e7a1a`, relue à T0). Les clés neuves à taux entrent à l'`INVENTAIRE` de
    `ecriture-des-taux.test.ts` (C-2-19). **Garde** : un test Vitest `vat-activities-labels.test.ts` fige les codes exacts des deux tables, leurs
    clés dans les quatre catalogues, aux mêmes variables, et le repli au message du serveur d'un code inconnu (exemple :
    un code fictif `VAT_UNKNOWN_FOR_TEST`, jamais un code réel de l'epic — `VAT_NET_RATE_CHANGED_AFTER_FILING` entre à
    la table des **avertissements** avec 86-5a2, AC-14 ; aucun code de 86-5a2 n'entre à la table des refus) ; **pas de garde Rust** (C-2-16, écrit au Change Log).
13. **AC-13 — Audit.** Chaque geste qui écrit passe par une route de 86-1b qui écrit son entrée (AC-7, AC-8) (`vat_activity.created`,
    `.updated`, `.deleted`, `vat_net_rate.set`, `.deleted` ; codes : `vat_code.created`, `.updated`) ; l'écran n'écrit
    rien à l'audit lui-même. L'E2E vérifie une entrée `vat_activity.created` et une `vat_net_rate.set` par
    `GET /api/v1/audit-log` (AC-15).
14. **AC-14 — RBAC et multi-société.** La section n'est rendue que dans la page réservée à l'Administrateur ; aucun
    identifiant de société n'est envoyé (la société vient de la session, 86-1b AC-9). L'E2E vérifie qu'un Comptable est
    redirigé hors de *Paramètres → TVA* (patron de `vat-settings.spec.ts`) et que le sélecteur d'une écriture lui montre
    l'activité d'un code (lecture de `vat-codes`, tous rôles).
15. **AC-15 — E2E du parcours** : spec neuve `frontend/tests/e2e/vat-activities.spec.ts`, sur l'**année de Zurich**,
    numéro d'activité **unique par passage** (cinq chiffres tirés de l'horloge, jamais un numéro en dur), base persistante nettoyée en tête et en fin (**dans l'ordre des clés** : équivalence ajoutée au code suisse retirée
    par `PUT` (code relu juste avant, pour partir de la `version` que la confirmation a incrémentée, 86-1b AC-7 ; sinon
    le code créé est « employé » et sa suppression refusée), puis codes créés supprimés, taux, activité,
    année et inscription supprimées ; la spec échoue si elle ne vide pas tout). Mise en place par
    l'API : jeu suisse (idempotent), inscription couvrant l'année, année réglée en TDFN **annuel** (`yearly`, avec motif) : c'est la seule périodicité admise à la fois en TDFN et en effective (`PERIODICITES_TDFN` = semestrielle, annuelle ; `PERIODICITES_EFFECTIVE` = mensuelle, trimestrielle, annuelle, `vat_settings.rs:209-218`) — un TDFN semestriel ne pourrait pas passer en effective à l'étape (3), `400 VAT_PERIODICITY_INCOMPATIBLE`. Parcours
    à l'écran : (1) créer l'activité (fenêtre) → panneau de proposition sous sa ligne → garder l'état proposé (code `normal` coché, les deux autres
    non), *Créer les codes cochés* → compte rendu « 1 code créé » ; le même panneau rouvert par *Proposer les codes* dit
    `codeTaken` et « déjà rattaché » ; (2) *Paramètres → Codes TVA* : la ligne du code montre l'activité ; désactiver puis réactiver le code →
    l'activité reste (vérification de l'écran ; **ce n'est plus une preuve de M1** : le serveur garde l'activité d'un corps sans le champ, Q-1b-1) ; (3) saisir un taux TDFN de l'année (taux propre) dans le panneau du taux, `7.8` saisi, la ligne affiche
    « 7,8 % » (`fr-CH`) ; puis régler
    l'année en méthode effective par l'API (motif fourni, **périodicité `yearly` conservée**), relire l'écran : la ligne du taux porte l'avertissement de
    méthode (AC-7), sans rien bloquer ; remettre l'année en TDFN annuel (par l'API) ; (4) tenter de supprimer
    l'activité employée → message, corps de conséquence et *Désactiver plutôt* (non cliqué) ; *Annuler* ; puis *Désactiver* sur la ligne : la fenêtre de confirmation s'ouvre (titre en question, corps qui dit que les codes restent actifs et que les décomptes à venir changent, *Annuler* avant *Désactiver*), *Annuler* ne change rien (activité toujours active), *Désactiver* la désactive et l'avis le dit ; *Réactiver* la rétablit, sans fenêtre (Q-2-9) ; (5) le sélecteur de code d'une écriture datée de l'année
    montre « act. <numéro> » (Comptable) ; (6) audit (AC-13). Captures à chaque état (AC-16).
16. **AC-16 — Captures** (thème clair, base de démonstration, `KESH_E2E_CAPTURES_DIR`, hors dépôt) : section vide ;
    liste avec une activité et deux taux ; fenêtre d'activité (création, refus de numéro) ; panneau de proposition
    (cochée, une équivalence « déjà rattachée ») ; compte rendu d'acceptation (et refus d'une acceptation, tout ou rien) ; panneau de taux (création, refus
    `VAT_NET_RATE_TECHNICAL_MISMATCH` obtenu par l'API sur une activité `T…`) ; étape d'avertissement de méthode ; fenêtre de
    confirmation de désactivation ; avis de désactivation ; refus de suppression avec *Désactiver plutôt* ; écran des codes avec la colonne *Activité* ;
    *Proposer les codes* désactivée sur une activité inactive, avec son infobulle, et panneau d'une proposition vide (C-2-20) ;
    dialogue de code avec le champ *Activité* ; sélecteur ouvert sur un code d'activité. Jointes au Dev Agent Record
    et au prompt de la revue de code.
17. **AC-17 — Manuel et documentation.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (`.tex`
    seulement, **aucun PDF**) : sous `sec:parametres-tva`, un `\paragraph{Les activités et leurs taux nets.}`
    (`\label{sec:activites-tva}`) — numéro de l'AFC (cinq chiffres ou code technique), libellé, désactivation plutôt
    que suppression (après confirmation : les codes restent actifs, les décomptes à venir changent), taux par année et par méthode, taux propre ou non (et pourquoi Kesh ne déduit aucun taux),
    décision de l'AFC, avertissement de méthode, refus (code technique ; un taux changé après un dépôt n'est jamais refusé — l'avis qui le signale viendra avec 86-5a2, qui l'écrit au manuel), **limite :
    taux annuel, changement en cours d'année non pris en charge (issue de 86-1b, numéro cité)**, codes proposés et leur
    confirmation (tout ou rien ; **les codes rattachés par la confirmation sont aussitôt employés** — ni supprimables ni changeables de genre, chiffre, catégorie, méthodes ou activité tant que l'équivalence existe —, **et un code employé ne change pas d'activité** ; une activité inactive n'a pas de proposition), emplacement des parts « à venir » non écrit (86-3 l'écrira) ; sous `sec:codes-tva`, la colonne et le
    champ *Activité* et les règles d'un code d'activité ; sous `sec:selecteur-code-tva`, le libellé d'un code
    d'activité (le taux montré est le taux légal affiché, non le taux net). Tout taux écrit au manuel l'est à la
    virgule, « 8,1~\% » (le `~` est l'espace LaTeX du manuel, C-0-28 / C-9-12 ; l'écran écrit une espace ordinaire,
    C-0-27), comme à l'écran. `docs/api-external.md` relu : aucune
    modification par cette story (contrat de 86-1b, AC-10) ; écrit au Dev Agent Record.
18. **AC-18 — Adresse de l'écran** (C-2-14, attente de 86-5b). `vat-activities.href.ts` exporte `VAT_ACTIVITIES_HREF` et
    `vatActivitiesHref(activityId?, year?)` ; la section porte `id="vat-activities"` ; `?activity=<id>&year=<année>` au
    chargement ouvre le panneau du taux de cette activité et de cette année (création si le taux n'existe pas,
    modification sinon), **sans rien écrire**, et se vide de l'adresse à la fermeture ; un identifiant inconnu n'ouvre
    rien. *Tests* : Vitest — la constante et la fonction (forme exacte : `vatActivitiesHref(7, 2026)` rend
    `/settings/vat?activity=7&year=2026#vat-activities`) ; section montée avec les deux paramètres → panneau ouvert,
    année pré-remplie ; activité inconnue → rien.

## Tâches

- [x] **T0 — Étape 0** (AC tous) : relire au code les dépendances D-1 à D-4 (routes, formes, proposition et confirmation,
  `activityId` de `vat-codes`) contre ce que 86-1a et 86-1b ont **réellement livré** (leurs fiches ont été relues à la validation P2 ;
  le code peut s'en écarter) ; recontrôler les lignes citées par cette fiche à la tête du développement ; noter
  chaque écart et la décision prise au Change Log, ligne lue citée ; relever le numéro de l'issue de limite de 86-1b
  (manuel, AC-17).
- [x] **T1 — Types et client** (AC-1, 3, 4, 5, 10) : `vat-activities.types.ts`, `vat-activities.api.ts` (`listVatActivities`,
  `createVatActivity`, `updateVatActivity`, `deleteVatActivity`, `listNetRates`, `putNetRate`, `deleteNetRate`, et
  `getVatActivity`, `getCodeProposal`, `confirmCodes`) ; `vat-activities-store.svelte.ts` (C-2-4) ;
  `vat-activities.href.ts` (C-2-14) ; `vat-codes.types.ts` (`activityId`), `payloadOf`. Tests d'abord.
- [x] **T2 — Validation et proposition pures** (AC-3, 5, 9) : `vat-activities.validate.ts` (`validateActivityForm`,
  `validateNetRateInput` sur `validateRateInput`), `vat-activities-proposal.ts` (`corpsDeConfirmation`, état initial depuis `selected`). Tests d'abord, mutations M2, M6.
- [x] **T3 — Libellés** (AC-12) : `vat-activities-labels.ts` ; clés `vat-codes-*` neuves dans `vat-code-select.ts` et
  `VatCodeDialog.svelte` (champ *Activité*, erreurs `activity-*`).
- [x] **T4 — Section** (AC-1 à 9, 13 côté écran, 18) : `VatActivitiesSection.svelte` (liste, fenêtre d'activité, panneaux de taux
  et de proposition, compte rendu, confirmations de suppression et de désactivation, avis par `notifySuccess` ; C-2-17, Q-2-9), montage dans `VatSettingsScreen.svelte` ; emplacement des parts (C-2-13).
- [x] **T5 — Écran des codes et sélecteur** (AC-10, 11) : colonne, champ *Activité*, `validateVatCodeForm` étendu,
  `libelleOption`, `libelleMarque`, `correspond`, `VatCodeLabel.svelte` ; tout taux selon C-2-19 (`formatSwissRate`
  pour le nombre, « % » du gabarit, `libelleTaux` pour un taux seul) ; `INVENTAIRE` de `ecriture-des-taux.test.ts`.
- [x] **T6 — i18n** (AC-12) : quatre catalogues, `lint-i18n-ownership`, `sitesTotal` recompté ; test Vitest des tables
  (pas de garde Rust, C-2-16).
- [x] **T7 — E2E et captures** (AC-14, 15, 16).
- [x] **T8 — Manuel** (AC-17) ; `docs/api-external.md` relu.
- [x] **T9 — Gates** (ci-dessous) ; Dev Agent Record (décomptes recomptés depuis la source, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Aucune route, aucune règle serveur, aucune migration (86-1a, 86-1b). Aucun calcul de part ni avertissement de dépassement
  régulier ou de caducité, trois années consécutives (86-3 : emplacement seulement). Aucune proposition de code à la saisie (86-3). Aucun avertissement du taux changé après un dépôt (`VAT_NET_RATE_CHANGED_AFTER_FILING`, 86-5a2 ; jamais un refus). Aucun formulaire TDFN
  (86-5a1, 86-5b). Aucune écriture de transition (ex-86-8, transitions, Epic 87). Aucun passage en panneau du dialogue
  des codes (C-2-18). Aucun changement des réglages par année (Epic 81).

### Séquence de l'écran

1. `VatSettingsScreen` charge ses données comme aujourd'hui ; `VatActivitiesSection years={data.years}` se monte
   quand `data` est là.
2. La section charge les activités, puis `Promise.all` des taux par activité ; une erreur d'un taux marque l'activité
   (« taux non chargés », relire) sans masquer les autres.
3. Création d'une activité → réponse `{ activity, codeProposal }` → panneau de proposition (AC-8) → un seul
   `POST …/codes` (AC-9) → compte rendu tiré de `{ codes, updatedCodes }` → relecture des activités (magasin, section).
4. Taux : panneau → `PUT` → réponse `{ netRate, warnings }` → fermeture ou étape d'information (AC-7) → relecture des taux de
   l'activité seule.

### Pièges

- **`PUT` plein des codes** : tout champ neuf de `VatCodePayload` doit passer par `payloadOf` **et** par le corps du
  dialogue (pour `activityId`, un champ omis garderait la valeur enregistrée — Q-1b-1 de 86-1b —, mais un `null`
  envoyé par erreur retirerait l'activité : la valeur envoyée est toujours celle du code lu ou du formulaire) ; c'est l'objet de M1 (Vitest ; l'étape (2) de l'E2E ne le prouve plus, le serveur gardant l'activité d'un corps sans le champ). L'acceptation des codes proposés n'en fait pas partie
  (route de 86-1b, C-2-7).
- **Aucun nom de code en dur** : ni `ACT`, ni `TVA`, ni `TVARED` dans le code de production de cette story ; le code suisse cible d'une équivalence vient de la proposition (identifiant du serveur), jamais d'une recherche par nom.
  Vérification : `grep -rnE "'ACT|\"ACT|'TVA(RED|HEB)?'" frontend/src/lib/features/vat-activities frontend/src/lib/features/vat-codes`
  attendu vide hors tests, au Dev Agent Record.
- **Taux décimal** : le taux part en **chaîne** (`decimalOf`, point décimal), jamais `parseFloat` ; affiché par
  selon C-2-19 **seulement** — nombre par `formatSwissRate` (ou `tauxCourt` au sélecteur), « % » par le gabarit de
  la locale, `libelleTaux` pour un taux seul ; jamais d'espace insécable, ni « % » écrit dans le code, ni second
  `Intl.NumberFormat` (C-0-27, garde `ecriture-des-taux.test.ts`).
- **Svelte 5** : `<input type="number">` lié par `bind:value` donne un nombre ou `null` (`number-input.ts`) : passer par
  `decimalOf`/`integerOf`.
- **`lint-i18n-ownership`** : une clé `vat-activities-*` ne s'emploie que sous `features/vat-activities/` ; le montage
  dans `VatSettingsScreen` n'emploie aucune de ces clés.
- **E2E** : l'équivalence ajoutée au code suisse survit au passage si le nettoyage l'oublie, et la proposition
  suivante la dira « déjà rattaché » — le nettoyage la retire **avant** de supprimer le code créé, et vérifie.

### Fichiers

| Fichier | Nature |
|---|---|
| `frontend/src/lib/features/vat-activities/` : `VatActivitiesSection.svelte`, `vat-activities.types.ts`, `vat-activities.api.ts`, `vat-activities.validate.ts`, `vat-activities-proposal.ts`, `vat-activities-labels.ts`, `vat-activities-store.svelte.ts`, `vat-activities.href.ts`, et leurs `.test.ts` | neufs |
| `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte` (+ test) | montage |
| `frontend/src/lib/features/vat-codes/vat-codes.types.ts`, `vat-codes.api.ts`, `VatCodeDialog.svelte`, `vat-codes.validate.ts`, `vat-code-select.ts`, `VatCodeSelect.svelte` (magasin, C-2-4), `VatCodeLabel.svelte` (résolveur, AC-11) (+ tests : `VatCodeLabel.test.ts` (neuf), `vat-code-select.test.ts`, `VatCodeSelect.test.ts`, `VatCodeDialog.test.ts`, `vat-codes.api.test.ts`, `vat-codes.validate.test.ts`) | modifiés |
| `frontend/src/routes/(app)/settings/vat-codes/+page.svelte` (+ `vat-codes-page.test.ts`) | colonne, chargement des activités |
| `frontend/src/lib/app/stores/auth.svelte.ts` (+ `auth.svelte.test.ts`) | `viderCachesDeSociete()` (taux de TVA et magasin des activités) à chaque changement d'identité : `clearSession()`, `logout()`, `login()`, réception d'`auth-change` (quatre sites, `login()` seulement si l'identité change ; C-2-4) ; commentaire d'en-tête de `frontend/src/lib/features/vat-rates/vat-rates.store.svelte.ts` mis à jour (commentaire seul) |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal` recompté |
| `frontend/src/lib/shared/ecriture-des-taux.test.ts` | `INVENTAIRE` complété des clés neuves à taux (C-2-19) |
| `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` | clés neuves |
| `frontend/tests/e2e/vat-activities.spec.ts` | neuf |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` | `.tex` seulement |

### Tests prescrits (tests d'abord : chacun rougit sans le code)

Vitest : `vat-activities.validate.test.ts`, `vat-activities-proposal.test.ts`, `vat-activities.api.test.ts` (URL,
verbes, corps, `version`), `vat-activities-labels.test.ts` (tables, repli au message serveur),
`VatActivitiesSection.test.ts` (états, fenêtre et panneaux — un seul panneau ouvert à la fois, focus —, refus,
avertissement, proposition, compte rendu),
`vat-codes.api.test.ts` (`payloadOf`), `VatCodeDialog.test.ts` (champ *Activité*), `vat-code-select.test.ts`,
`vat-codes-page.test.ts` (colonne), `VatSettingsScreen.test.ts` (montage), `vat-activities-store.test.ts` (un seul appel
partagé, relecture, activité introuvable, remise à zéro : relecture après `reinitialiserActivites()`, chargement en vol invalidé), `auth.svelte.test.ts` (chaque changement d'identité remet à zéro le magasin des activités et le cache des taux : `logout()`, `clearSession()`, `login()` d'un autre utilisateur — précédé d'un `login()` d'un premier utilisateur et d'une lecture du magasin —, et la diffusion `auth-change` postée par un second `BroadcastChannel('kesh:auth')` du test (le `BroadcastChannel` global de Node 22 reste disponible sous jsdom), `fetch` simulé pour le `hydrate()` qui suit, canal fermé à la fin, la remise attendue par `waitFor` ; à l'inverse, `login()` du même utilisateur, le cas du renouvellement silencieux, laisse le magasin et le cache des taux en place. Le commentaire du fichier de tests qui dit le chemin de la diffusion intestable — « il dépend de `BroadcastChannel`, que jsdom ne garantit pas », `auth.svelte.test.ts:289` — est mis à jour en même temps (commentaire seul)), `VatCodeSelect.test.ts` (le magasin n'est appelé que si un code porte une
activité ; test A4 : « 8,1 % », jamais « 6,2 », aucun appel à `listNetRates`), `VatCodeLabel.test.ts` (neuf ; activité
nommée, magasin non lu sans `activityId`, test A4). E2E : `vat-activities.spec.ts`. Aucun test Rust (C-2-16).

### Mutations prescrites (règles critiques ; chacune doit rendre au moins un test rouge, relevé au Dev Agent Record)

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `payloadOf` ne recopie pas `activityId` | `vat-codes.api.test.ts` (le corps de désactivation porte `activityId`, valeur lue) |
| M2 | `corpsDeConfirmation` envoie l'équivalence d'un code décoché (ou ignore `selected` du serveur) | `vat-activities-proposal.test.ts` |
| M3 | le panneau de proposition écrit à l'ouverture (ou à *Annuler*) | `VatActivitiesSection.test.ts` |
| M4 | `libelleOption` reconnaît un code d'activité au préfixe `ACT` au lieu d'`activityId` | `vat-code-select.test.ts` (code renommé `XYZ`) |
| M5 | un avertissement du `PUT` (de méthode, ou tout autre) ferme le panneau du taux sans le montrer, ou l'enregistrement est bloqué par lui | `VatActivitiesSection.test.ts` |
| M6 | `validateNetRateInput` admet `0` (ou recopie `validateRateInput` au lieu de l'appeler — vérifié par lecture) | `vat-activities.validate.test.ts` |
| M7 | le corps du `VatCodeDialog` omet `activityId` | `VatCodeDialog.test.ts` |
| M8 | `activity-required` ignore la juridiction ou la tolérance de l'existant (refuse un code lu déjà sans activité dont seul le libellé change) | `vat-codes.validate.test.ts` |
| M9 | une écriture d'activité (création, modification, désactivation, suppression, confirmation des codes) ne relit pas le magasin | `VatActivitiesSection.test.ts` (le magasin espionné est relu), `vat-activities-store.test.ts` |
| M10 | *Désactiver* envoie le `PUT` sans passer par la fenêtre de confirmation (ou dès son ouverture, ou sur *Annuler*) | `VatActivitiesSection.test.ts` (aucun `PUT` avant *Désactiver* confirmé ; aucun après *Annuler*) |
| M11 | le sélecteur lit le taux net de l'année (`listNetRates`, passé au résolveur ou à `libelleOption`) et l'écrit au lieu du taux légal `atDate.rate` (renommage A1, test A4) | `VatCodeSelect.test.ts` et `VatCodeLabel.test.ts` (`vat-activities.api` simulé, taux légal 8,1, taux net 6,2 : « 6,2 » rendu au lieu de « 8,1 % », ou `listNetRates` appelé pendant le rendu ; sonde positive « act. 123 ») |
| M12 | un changement d'identité (`logout()`, `clearSession()`, `login()` d'un autre utilisateur, diffusion `auth-change`) ne remet pas le magasin des activités à zéro, ou `login()` du même utilisateur (renouvellement) le vide | `auth.svelte.test.ts` (après chacun des quatre, le `GET` des activités repart à la lecture suivante ; après `login()` du même utilisateur, aucun nouveau `GET`) |

### Gates (au dernier commit de code de la story)

- Backend : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **nextest
  complète** (catalogues `kesh-i18n` touchés — les gardes G28 à G34 de `textes_coherents.rs` les lisent ; la story ne
  touche pas `crates/kesh-db/`) — `scripts/test-fast.sh`, base remise à zéro avant.
- Frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`.
- E2E **partiel** : `vat-activities.spec.ts`, `vat-settings.spec.ts`, `vat-codes.spec.ts`,
  `journal-entry-vat-codes.spec.ts`, `account-vat-defaults.spec.ts` (sélecteur touché). gate-ci et E2E complet : fin
  d'epic.
- Le Dev Agent Record n'affirme que ce qui a tourné (CLAUDE.md § *Test Locally First*).

## Dépendances (à recontrôler à l'étape 0)

Fiches 86-1a (`86-1a-activites-taux-nets-domaine.md` : tables, règles pures, avertissement de méthode) et 86-1b
(`86-1b-activites-taux-nets-routes.md`, AC-3 à AC-10 : routes, formes JSON, proposition, confirmation, audit) relues
à la validation P2 — 86-1 a été découpée (C-0-16) ; les formes ci-dessous en sont recopiées ; à l'étape 0, les relire
**au code** livré par 86-1a et 86-1b.

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1b (formes, routes), 86-1a (bornes, règles) | (a) **Routes** (86-1b AC-4) : `GET /api/v1/vat-activities?includeInactive=true` (tout rôle, clés comprises ; **sans le paramètre : les actives seulement**, d'où `includeInactive=true` partout dans cette story) → activités triées par numéro (octet), chacune avec `inUse` ; `GET /{id}` ; `POST` corps `{ activityNumber, label, active? }` → `201 { activity, codeProposal }` ; `PUT /{id}` corps `{ activityNumber, label, active, version }` → `200`, `activity` ; `DELETE /{id}` corps `{ version }` → `204` ou `409 VAT_ACTIVITY_IN_USE` ; `GET /{id}/net-rates` → taux par année décroissante, chacun avec `warnings` ; `PUT /{id}/net-rates/{year}` corps `{ method, rate, ownRate?, grantedOn?, afcReference?, version? }` → `201` (création, `version` omise) / `200` (remplacement, `version` exigée), `{ netRate, warnings }` ; `DELETE /{id}/net-rates/{year}` corps `{ version }` → `204` ; `GET /{id}/code-proposal` (tout rôle) ; `POST /{id}/codes`. Mutations : Administrateur seul, fermées aux clés ; lectures : tout rôle. **Noms JSON** (86-1b AC-4, « Formes JSON ») : `activity` = `{ id, activityNumber, label, active, inUse, version, createdAt, updatedAt }` ; `netRate` = `{ id, activityId, year, method, rate, ownRate, grantedOn, afcReference, version, createdAt, updatedAt }`, `rate` en **chaîne décimale à point** (`"7.80"`), `grantedOn` `AAAA-MM-JJ` ou `null`, `afcReference` `null` (le vide est refusé) ; `warnings` = `[{ code, params }]`. Longueurs : numéro 5, libellé **128** (86-1a AC-2, 86-1b AC-4), référence **64** (86-1a AC-3). (b) **Proposition** (86-1b AC-6) : `codeProposal.codes[]` : `{ code, label, kind, rateCategory, methods, activityId, selected, codeTaken, equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }], equivalenceCandidates: [id], existingEquivalences: [{ codeId, method }] }` ; **confirmation** (86-1b AC-7) : `POST /{id}/codes` corps `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` (1 à 3 entrées), tout ou rien, `409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]` si l'équivalence existe déjà ; réponse **`201 { codes, updatedCodes }`** (86-1b C-1-14) — codes créés et codes de vente qui ont reçu une équivalence, à leur **nouvelle `version`**, chacun dans la forme de `GET /vat-codes`. (c) **`vat-codes`** (86-1b AC-3) : chaque code rend **`activityId`** (nombre ou `null`, toujours présent) ; **aucun résumé `activity`** (d'où C-2-4) ; `POST`/`PUT` acceptent `activityId` ; un `PUT` sans `activityId` **garde** l'activité enregistrée, `activityId: null` la retire (refusé `400` nommant `activityId` si la règle `ActivityRequired` le veut) — **Q-1b-1** de 86-1b, sur le patron de `reverseCharge` (C-6b1-3) ; l'écran envoie toujours le champ (M1) ; un code employé ne change pas d'activité (`409 VAT_CODE_IN_USE`). (d) **Refus** (86-1b AC-4) : `400 VAT_ACTIVITY_INVALID` (`details.field`, `details.reason` : `invalid_format`, `unknown_technical_id`, `label_required`, `label_too_long`, 86-1a AC-8), `409 VAT_ACTIVITY_DUPLICATE`, `404 VAT_ACTIVITY_NOT_FOUND`, `409 VAT_ACTIVITY_IN_USE` (suppression, et changement du numéro d'une activité employée), `400 VAT_NET_RATE_INVALID`, `400 VAT_NET_RATE_TECHNICAL_MISMATCH` (aussi au `PUT` d'activité ; `details: { activityNumber, expectedRate, rate }`, **chaînes décimales en pour-cent**, `"3.00"`) ; messages traduits côté serveur en quatre locales ; **aucun refus lié aux décomptes déposés** (86-5a2 rend un avertissement, `VAT_NET_RATE_CHANGED_AFTER_FILING`, dans les `warnings` du `PUT`). Règles d'un code d'activité (86-1b AC-2) : refus existant `400 VALIDATION_ERROR` nommant le champ (`activityId`, `methods`) ; `VAT_CODE_ACTIVITY_RULES` n'existe pas (C-1-2) ; `ActivityRequired` ne vaut que pour un code `CH` (C-1-16) et tolère au `PUT` un code déjà dans ce cas qui n'élargit pas ses méthodes (C-1-11). Avertissement : `VAT_NET_RATE_METHOD_MISMATCH` (86-1a AC-10), `params` **`{ year, method, yearMethod }`** (86-1b AC-4). (e) Audit des cinq actions (86-1b AC-8) et des codes (AC-7). (f) L'issue de la limite du taux annuel, ouverte par 86-1b : son numéro, cité au manuel (T0). |
| **D-2** | 86-3 | **Ce que 86-2 laisse** : la zone vide `vat-activities-shares-slot` de `VatActivitiesSection`, **sans prop ni snippet** — 86-3 y monte lui-même `VatActivitySharesPanel` avec `years`, prop déjà reçue par la section (C-2-13) ; le magasin des activités (`vat-activities-store.svelte.ts`, `ActivitesDeLaSociete.parId(id)`, C-2-4), que 86-3 réemploie pour nommer l'activité d'un avertissement de saisie (AC-13 de 86-3) ; la table `VAT_ACTIVITIES_WARNING_LABELS` à compléter des deux avertissements **annuels** `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` et `VAT_NET_RATE_LAPSED` (et le test des tables à suivre) — **`VAT_NET_RATE_MISSING` n'y entre pas** : avertissement de saisie, il va à `VAT_ENTRY_WARNING_LABELS` de 86-3 (AC-13), comme le `VAT_NET_RATE_METHOD_MISMATCH` d'une écriture ; le `VAT_NET_RATE_METHOD_MISMATCH` de la route des taux nets reste à la table de 86-2 (AC-12) ; le client `vat-activities.api.ts` et ses types, où 86-3 ajoute `getVatActivityShares` ; le libellé d'un code d'activité au sélecteur (AC-11). 86-3 ne recrée ni client ni types des activités. |
| **D-3** | 86-5a2, 86-5b ; ex-86-6 (epic de suite), ex-86-8 (transitions, Epic 87) | 86-5b réemploie `VAT_ACTIVITIES_HREF` / `vatActivitiesHref` (C-2-14, AC-18) — l'adresse ouvre le **panneau** du taux (C-2-17), non une fenêtre ; 86-5a2 ajoute l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` aux `warnings` du `PUT` des taux de 86-1b **et** son libellé à `VAT_ACTIVITIES_WARNING_LABELS` (avec le test des tables ; AC-14 de 86-5a2), affiché par l'étape d'information de l'AC-7 — aucun refus (décision du décideur TVA du 2026-12-17) ; ex-86-6 (epic de suite) réemploiera `vat-activities.api.ts`, `.types.ts` et `-labels.ts` (aucun second client) et pourra compléter la méthode offerte au panneau d'un taux (la section ne reçoit que `years`) — aucune promesse de cette story ; ex-86-8 met son dialogue de transitions sur l'écran des réglages, hors de cette section. |
| **D-4** | Epics 81, 82, 85 | **Epic 85 fusionné dans la branche** (`4e93e7a1a`, tête `8a8c82df6`) ; lignes citées relues à la validation P7. **Ce que l'Epic 85 a livré et que cette story emploie** : `libelleOption` passe par `tauxCourt` → `formatSwissRate` (nombre seul) et les gabarits `vat-codes-select-option`, `…-no-box`, `…-foreign` **gardent** leur « % » selon la locale (`fr-CH/messages.ftl:5257`, `:5258`, `:5261`, espace ordinaire) — non « réduits à `{ $rate }` déjà formaté », comme la rédaction P4 l'attendait ; garde `ecriture-des-taux.test.ts` ; `libelleTaux` (`vat-rates-at-date.svelte.ts:119`) ; `PagePanel` (`components/ui/page-panel`) ; `VatCodeLabel.svelte` ; `reverseCharge` du corps des codes et de `payloadOf` (85-6b2). La story écrit ses taux selon C-2-19 et ne convertit ni les gabarits existants ni les tests qui figent leur libellé. Si l'Epic 85 modifie encore `VatCodeSelect` ou `payloadOf`, la fusion garde les deux intentions (l'activité de 86-2 et le formateur de 85-4b dans `libelleOption`). |

## Inventaire des sites non résolus (AC qui ferment une classe)

- **Champ `activityId` faux dans un `PUT` plein de code** (AC-10 ; un champ omis garde la valeur, Q-1b-1 de 86-1b, un `null` la retire) : ensemble clos des sites du frontend qui
  construisent un corps de `PUT /vat-codes/{id}` ou de `POST /vat-codes` — relevé à la tête par
  `grep -rn "updateVatCode\|createVatCode" frontend/src --include=*.ts --include=*.svelte | grep -v test` :
  `settings/vat-codes/+page.svelte:147` (`payloadOf`, `vat-codes.api.ts:91`) et `VatCodeDialog.svelte` (corps l. 264, appels l. 280-281) ;
  l'acceptation des codes proposés passe par la route de 86-1b (`POST …/codes`) et n'y entre pas. Chacun envoie
  `activityId` ; la liste est
  recomptée à l'étape 0 et au Dev Agent Record. Angle mort assumé : les clients externes de l'API (contrat de 86-1b,
  `docs/api-external.md`).
- **Code d'activité reconnu par son nom** (AC-11, principe 8) : sites du frontend qui décident du rendu d'un code —
  `libelleOption`, `libelleMarque`, `correspond`, `texteDeValeur` (`vat-code-select.ts`), colonne de la page des
  codes, dialogue des codes, `VatCodeLabel.svelte` (85-4b ; résolveur passé, AC-11) ; chacun lit `activityId` (et l'activité résolue par le magasin), aucun ne lit `code.code` pour en décider (grep de
  la section *Pièges*). Angle mort assumé : les libellés des codes du jeu (`codeLabel`), inchangés ; et deux lecteurs directs de
  `libelleOption` **sans résolveur**, qui montrent un code d'activité sans son activité (jamais par son nom) :
  `supplier-invoices/[id]/+page.svelte:168` (codes d'achat seulement, un code d'activité n'y paraît pas) et
  `accounts/vat-defaults/+page.svelte:93` (défaut d'un compte, posé dans le référentiel de la méthode effective).

## Règle de splitting — aucune dérogation nécessaire

La règle (CLAUDE.md) compte les **modules distincts** : crates Rust, paquets npm **ou modules métier de premier
niveau** (`frontend/src/features/invoices` en est l'exemple) ; le décompte se fait par module métier, comme 86-1a et
86-4a l'ont repris. Cette story en touche **cinq** : (1) `frontend/src/lib/features/vat-activities/` (neuf),
(2) `frontend/src/lib/features/vat-settings/` (montage), (3) `frontend/src/lib/features/vat-codes/` (sélecteur,
dialogue, types, client), (4) la page `frontend/src/routes/(app)/settings/vat-codes/` (colonne), (5) `kesh-i18n`
(catalogues). La spec E2E, `shared/i18n-keys.test.ts` (compteur) et `docs/` ne sont pas des modules métier ; aucun test
Rust n'est écrit (C-2-16). **Cinq n'est pas plus de cinq** : ni dérogation ni découpage, mais la story est **à la
limite** — si le développement touche un sixième module (un appelant de `VatCodeSelect`, un écran d'une autre feature),
la section « Dérogation à la règle de splitting » s'écrit alors (motif C-0-15) et la story se développe en deux temps :
(A) client, types, magasin, validation, section des activités ; (B) écran des codes, sélecteur, manuel, captures. Story
déjà découpée au kickoff (serveur 86-1, elle-même découpée en 86-1a et 86-1b ; écran 86-2) : non redécoupée.

## Notes de version (à assembler à la release)

- **Activités et taux nets** : *Paramètres → TVA* a une section *Activités* — numéro de l'AFC (cinq chiffres, ou code
  technique), libellé, et pour chaque année le taux net ou forfaitaire que l'AFC applique (taux propre ou non, date et
  référence de la décision). Une activité employée se désactive au lieu de se supprimer. Un taux d'une autre méthode
  que celle de l'année est signalé, sans bloquer ; un taux changé après le dépôt d'un décompte qui compte l'activité
  s'enregistre aussi, avec un avertissement (86-5a2, même release). Le taux se saisit dans un panneau de la page et s'affiche à la virgule (« 7,8 % »). Limite : le taux
  vaut pour l'année civile entière.
- À la création d'une activité, Kesh **propose** son code TVA de vente et les équivalences avec le code de vente
  suisse ; rien n'est créé sans confirmation, et la confirmation est tout ou rien.
- L'écran des codes TVA montre l'activité de chaque code d'activité, et le sélecteur de code la nomme partout.

## Choix autonomes et questions produit

Choix : **C-2-1 à C-2-21** ci-dessus (questions : Q-2-1 à Q-2-9) (à reporter au registre par l'orchestrateur ; **C-2-19 rétabli** à la validation P7 sous C-0-27, après son retrait en P4 ; C-2-21 neuf : charte d'interface).

- **Q-2-1** — Le sélecteur doit-il montrer le **taux net** de l'année à côté d'un code d'activité ? *Réponse retenue
  en attendant* : non — un code n'est pas un taux (principe 3) ; le sélecteur montre le taux légal affiché et
  l'activité ; le taux net se lit à l'écran des activités (et au formulaire TDFN, 86-5b).
- **Q-2-2** — Les cases de la proposition sont-elles **cochées** par défaut ? *Réponse retenue en attendant* : comme le
  serveur (`selected` : le code `normal` coché, les deux autres non), les équivalences cochées ; la confirmation est le
  bouton *Créer les codes cochés*, et *Annuler* n'écrit rien (C-2-6, Q-2-7).
- **Q-2-3** — Désactiver une activité désactive-t-il ses codes ? *Réponse retenue en attendant* : non, et la
  fenêtre de confirmation de désactivation le dit (C-2-12, Q-2-9).
- **Q-2-4** — La section s'affiche-t-elle sans année réglée en TDFN ou au taux forfaitaire ? *Réponse retenue en
  attendant* : oui, avec une phrase d'aide (C-2-2).
- **Q-2-5** — Quand le code suisse a déjà une équivalence pour la méthode (une autre activité), faut-il proposer de la
  **remplacer** ? *Réponse retenue en
  attendant* : non ; Kesh ne remplace jamais un rattachement choisi, il dit « déjà rattaché » (`existingEquivalences`,
  C-2-6) et le serveur refuse tout remplacement (C-2-7) ; l'utilisateur le change à l'écran des codes s'il le veut.
- **Q-2-7** — Le bouton qui ferme le panneau de proposition sans rien écrire s'appelle-t-il *Plus tard* ou
  *Annuler* ? *Réponse retenue* (validation P7, charte d'interface BO1 et VO2, décisions du mainteneur) : *Annuler*,
  placé avant *Créer les codes cochés*, avec une phrase qui dit que *Proposer les codes* rouvre la proposition.
  Réversible : oui.
- **Q-2-8** — Les **libellés en lecture seule** d'un code (`VatCodeLabel`, Epic 85 : fiche facture, avoir, liste des
  articles) nomment-ils l'activité ? *Réponse retenue* (validation P7, notes de version « le sélecteur de code la nomme
  partout ») : oui, par le même résolveur que le sélecteur ; les deux autres lecteurs directs restent sans activité
  (inventaire). Réversible : oui.
- **Q-2-9** — **Décision du mainteneur du 2026-12-17** (charte d'interface, ME5) : la **confirmation est retenue** pour la
  désactivation d'une activité. Le geste change le calcul des décomptes à venir : il entre dans le « coûteux » de ME5, même
  s'il se défait par *Réactiver*. La fenêtre (AC-4, C-2-17, C-2-21) a un titre en question, un corps qui dit que les codes de
  l'activité restent actifs (C-2-12, Q-2-3) et que les décomptes à venir changent, puis *Annuler* et *Désactiver* ; l'avis qui
  suit la désactivation confirmée est un simple `notifySuccess` (`vat-activities-deactivated`), sans bouton. *Réactiver* part
  sans fenêtre ; la suppression, irréversible, garde la sienne. La règle provisoire qui précédait (désactivation sans fenêtre,
  avis portant *Réactiver* par un helper neuf de `notify.ts`) est retirée : `notify.ts` n'est pas touché par 86-2. Un
  mécanisme général *Annuler / Rétablir* est un chantier propre du mainteneur, hors de l'Epic 86.
- **Q-2-6** — Règle d'interface du 10.12 (C-0-22) : (a) l'**activité** est-elle une « fiche à historique » qui
  demanderait sa page entière ? (b) le **dialogue des codes TVA** existant (dix champs) doit-il passer en panneau dès
  cette story ? *Réponse retenue en attendant* : (a) non — ses taux par année se lisent sous sa ligne, dans la page, et
  ses panneaux s'y ouvrent (C-2-17) ; (b) non — conversion tracée par une issue, hors du sujet des activités (C-2-18).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 86 (modèle A), `bmad-dev-story`, mode non interactif, 2026-12-18 → 2026-12-19.

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-86/e862/` (`vitest-*`, `mutations-a`, `mutations-b`, `final.log`,
`final2.log`, `textes*.log`, `final2/front-*.log`, `e2e-spec/`, `e2e-final2/`) ; captures :
`kesh-gate-logs/epic-tva/epic-86/86-2/captures/` (17 PNG, thème clair).

### Completion Notes List

**Étape 0 (T0) — lignes lues, décision prise.**
- Routes et formes de 86-1b relues au code (`crates/kesh-api/src/routes/vat_activities.rs:70-372`, `:436-460`,
  `:625-707`) : `ActivityResponse`, `NetRateResponse` (`rate` en chaîne à point), `PutNetRateResponse
  { netRate, warnings }`, `ProposedCode` (`selected`, `codeTaken`, `equivalences`, `reverseEquivalences`,
  `equivalenceCandidates`, `existingEquivalences`), `ConfirmCodesResponse { codes, updatedCodes }`, `params`
  `{ year, method, yearMethod }` ; refus `VAT_ACTIVITY_*`, `VAT_NET_RATE_*` (`errors.rs:1071-1106`). Conformes à D-1 :
  aucun écart.
- `vat_codes.rs` (route) : `activityId` rendu et reçu, tolérance de l'existant `regle_toleree` (`:520-540`) ; règle pure
  `valider_code` (`kesh-core/src/accounting/vat_codes.rs:444-458`) : mirées par `regleDActivite` (vente sans chiffre,
  pas d'effective, `activity-required` borné `CH` et tolérant).
- `reprises-croisees.md`, « Depuis 86-1b, temps 1 » : `vat-codes-frozen-reason` complété de l'activité (quatre
  locales, repli du dialogue, assertion au test du dialogue). Autres reprises visant 86-2 relues (86-1b P1/P2,
  C-1b-4, 86-3 P1/P2, 86-5a2, C-0-22, C-0-24/C-0-27) : appliquées par la fiche, conformes au code livré.
- `issues-a-ouvrir.md` : l'issue de la limite du taux annuel (86-1b) n'est **pas encore ouverte** — le manuel écrit
  « issue à venir », comme `docs/api-external.md:2695` ; l'issue « écran des codes en panneau » (C-2-18) reste à
  ouvrir par l'orchestrateur.
- Charte (`origin/main`) appliquée comme la fiche la décrit (C-2-21) ; `ConfirmDialog` absent : confirmations sur
  `Dialog`.

**Livré** : section des activités (AC-1 à AC-9, AC-18), activité des codes (AC-10), sélecteur et `VatCodeLabel`
(AC-11), libellés et i18n (AC-12), E2E et captures (AC-13 à AC-16), manuel (AC-17), correction de #2166
(`viderCachesDeSociete()`, quatre sites). `docs/api-external.md` relu, non modifié (contrat de 86-1b).

**Gates réellement exécutés** (scripts de l'epic) :
- `cargo fmt --all -- --check` : vert. Clippy non relancé (aucun fichier Rust touché par la story).
- nextest complète : `final` à `2997fa46b` rouge 9208/9209 (garde `les_comptes_cites_en_exemple…` : « 1000 à
  9999 » d'un message, corrigé) ; `final2` à `0bf413373` **9209/9209, 31 ignorés** ; après le dernier commit de code
  `e33f0580e` (frontend seul), `binary(textes_coherents)` relancé : **69/69**.
- Frontend complet (`front.sh 2 final2`, à `e33f0580e`) : check 0 erreur (31 avertissements préexistants), lint
  i18n vert, Vitest **9448/9448 (535 fichiers)**, build vert. Le premier passage (`final`) rougissait sur trois tests
  des gardes `i18n-entrees-a-variables` et `i18n-libelle-en-dur` (arguments non littéraux, compteur) : corrigés.
- E2E partiel (`e2e-final2`, à `e33f0580e`, port 3864) : `vat-activities`, `vat-settings`, `vat-codes`,
  `journal-entry-vat-codes`, `account-vat-defaults` — **13/13**.
- Mutations (une par règle, revenues après relevé) : M1, M4, M6, M7, M8, M11, M12 (`mutations-a`) et M2, M3, M5,
  M9, M10 (`mutations-b`) rougissent chacune au moins un test nommé ; M2 au second passage (la première mutation
  essayée ne visait que le filtre des équivalences cochées : test complété).

**Écarts à la fiche et à la méthode** (déclarés) :
- *Tests d'abord* : le premier passage « rouge » de T1-T3 a échoué sur l'environnement (`.svelte-kit` absent), non
  sur les assertions ; pour la section (T4), les tests ont été écrits après le composant. La preuve rouge de ces
  parties est celle des mutations ci-dessus. Les tests de T5 (codes, sélecteur, auth) ont été vus rouges (33
  échecs) avant le code.
- Une édition d'un fichier de test (`vat-code-select.test.ts`, trois remplacements) a été faite par un script et
  non par l'outil d'édition, contre la consigne ; contenu vérifié, aucun autre cas.
- Capture de la **proposition vide** (AC-16) non jouée en E2E : inatteignable à l'écran (bouton désactivé sur une
  activité inactive) ; couverte par Vitest.
- Un test existant du dialogue des codes (« cocher la méthode retire son équivalence ») change de fixture : une vente
  imposable qui devient valide au taux forfaitaire exige désormais une activité (86-1b AC-2.3) ; fixture passée à
  un code d'exportation (220).
- Message de l'année invalide : « L'année s'écrit en quatre chiffres. » (un nombre « 1000 à 9999 » est pris pour
  un compte par la garde des comptes cités).

**Choix autonomes** (à reporter au registre) :
- **C-2-22** — `VatCodeResponse.activityId` facultatif (`?? null`, patron de `reverseCharge`/`jurisdiction` :
  fixtures antérieures), `VatCodePayload.activityId` obligatoire. Réversible.
- **C-2-23** — Supprimer le taux d'une année passe par une fenêtre de confirmation (irréversible, charte ME5),
  absente de la table de C-2-17. Réversible.
- **C-2-24** — Le taux net se saisit dans un champ texte (`inputmode="decimal"`), virgule lue comme point avant
  `validateRateInput` ; la valeur envoyée est celle-là. Réversible.
- **C-2-25** — `activity-form-box` couvre aussi un genre autre que la vente (« un code d'activité est une vente
  sans chiffre ») ; ordre des contrôles : règles anciennes d'abord, comme `valider_code`. Réversible.
- **C-2-26** — Code d'activité dont l'activité n'est pas résolue : « nom, taux (CODE) », sans chiffre ni activité.
  Réversible.
- **C-2-27** — L'adresse `?activity=&year=` est lue par `window.location` au montage, vidée par
  `goto(…, { replaceState })` à la fermeture du panneau qu'elle a ouvert. Réversible.
- **C-2-28** — *Réactiver* refusé : notification d'erreur (`notifyError`) et liste relue, sans fenêtre. Réversible.
- **C-2-29** — Le dialogue des codes lit le magasin des activités à son ouverture seulement ; le magasin est
  réactif (`SvelteMap`) et expose `toutes()` (liste triée) en plus de `parId`. Réversible.
- **C-2-30** — Équivalence proposée écrite « A → B (méthode) » ; la phrase « plusieurs codes de vente possibles »
  ne paraît que s'il y a plusieurs candidats et aucune équivalence proposée. Réversible.

**Questions produit** : aucune neuve.

**Issues à ouvrir** (texte proposé, au rapport `done/dev-2.md`) : aucune neuve ; rappel des deux déjà listées
(limite du taux annuel ; écran des codes en panneau).

### File List

- `frontend/src/lib/features/vat-activities/` (neufs) : `VatActivitiesSection.svelte`, `VatActivitiesSection.test.ts`,
  `vat-activities.types.ts`, `vat-activities.api.ts`, `vat-activities.api.test.ts`, `vat-activities.validate.ts`,
  `vat-activities.validate.test.ts`, `vat-activities-proposal.ts`, `vat-activities-proposal.test.ts`,
  `vat-activities-labels.ts`, `vat-activities-labels.test.ts`, `vat-activities-store.svelte.ts`,
  `vat-activities-store.test.ts`, `vat-activities.href.ts`, `vat-activities.href.test.ts`
- `frontend/src/lib/features/vat-codes/` : `vat-codes.types.ts`, `vat-codes.api.ts`, `vat-codes.api.test.ts`,
  `vat-codes.validate.ts`, `vat-codes.validate.test.ts`, `vat-code-select.ts`, `vat-code-select.test.ts`,
  `VatCodeSelect.svelte`, `VatCodeSelect.test.ts`, `VatCodeLabel.svelte`, `VatCodeLabel.test.ts` (neuf),
  `VatCodeDialog.svelte`, `VatCodeDialog.test.ts`
- `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte`, `VatSettingsScreen.test.ts`
- `frontend/src/lib/features/vat-rates/vat-rates.store.svelte.ts` (commentaire)
- `frontend/src/lib/app/stores/auth.svelte.ts`, `auth.svelte.test.ts`
- `frontend/src/routes/(app)/settings/vat-codes/+page.svelte`, `vat-codes-page.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `ecriture-des-taux.test.ts`, `i18n-libelle-en-dur.test.ts`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/tests/e2e/vat-activities.spec.ts` (neuf)
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- `_bmad-output/implementation-artifacts/86-2-activites-taux-nets-ecran.md`

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, fiche d'origine ; aucune passe précédente, donc aucun recyclage).
  Décompte avant remédiation : **0 CRITICAL, 2 HIGH, 5 MEDIUM, 5 LOW**. Axes exercés : cohérence avec la fiche 86-1
  (routes, formes, refus, RBAC, proposition et confirmation, `activityId`), sélecteur unique de l'Epic 82 et appelants
  de `listVatCodes`, `payloadOf` et ses sites, captures, E2E, i18n et garde G28, manuel, fiches sœurs 86-3, 86-5b,
  86-6, 86-8, Epic 85 (85-4b, 85-7b), droit (aucune constante écrite ici), absence de nom de code en dur,
  multi-société et RBAC. Lignes citées de la fiche recontrôlées au `grep -nF` (toutes justes à la tête du worktree,
  sauf G34, déjà pris). Remédié : **HIGH** proposition et acceptation réécrites sur ce que 86-1 prescrit
  (`codeProposal`, `selected`, `codeTaken`, `equivalenceCandidates`, `existingEquivalences`, `GET …/code-proposal`,
  `POST …/codes` atomique : C-2-6, C-2-7, AC-8, AC-9, M2, E2E) ; **HIGH** `activity` absent de `vat-codes` (86-1 ne rend
  que `activityId`) : magasin des activités chargé par `VatCodeSelect` (C-2-4, AC-10, AC-11) ; **MEDIUM** refus
  `VAT_ACTIVITY_DUPLICATE`, `_NOT_FOUND`, `_IN_USE` au `PUT` (numéro figé si employée), C-2-15 ; **MEDIUM**
  `VAT_NET_RATE_FROZEN` retiré (86-5a) ; **MEDIUM** `VAT_CODE_ACTIVITY_RULES` n'existe pas (refus existant) et règle
  client `activity-required` (86-1, AC-12.3) ; **MEDIUM** garde Rust abandonnée (G34 déjà pris, aucune liste close
  livrée par 86-1 : C-2-16, test Vitest) ; **MEDIUM** `VAT_ACTIVITIES_HREF` attendu par 86-5b (C-2-14, AC-18) ; LOW :
  longueurs 128 et 64, cellule de parts supprimée (C-2-13), `params` d'avertissement non lus (C-2-8), ordre du
  nettoyage E2E, dépendances et splitting (deux modules). Choix ajoutés : C-2-14 à C-2-16. Statut : `drafted`
  (des HIGH ont été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée (remédiation de la P1, axes imposés : décisions du
  mainteneur C-0-21 et C-0-22, alignement sur 86-1a et 86-1b, reprises croisées qui visent 86-2). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 5 LOW**. Origine des MEDIUM : un **recyclé** (né de la remédiation
  P1 : la règle client `activity-required` ignorait la juridiction `CH` et la tolérance de l'existant de 86-1b, et
  aurait bloqué un `PUT` que le serveur admet) ; deux nés de la remédiation P1 par dérive de 86-1 (validée en P2 depuis :
  réponse `201 { codes, updatedCodes }` de la confirmation et versions des codes de vente ; `params` de
  `VAT_NET_RATE_METHOD_MISMATCH` et unité d'`expectedRate` désormais fixés) ; quatre de la fiche d'origine ou de
  décisions postérieures (C-0-22 non appliquée ; C-0-21 non appliquée ; renvois « 86-1 », « 86-5a », « 86-6 », « 86-8 »
  non précisés après les découpages et sorties C-0-16 à C-0-18, dont une promesse faite à 86-6 sortie ; D-2 qui envoyait
  `VAT_NET_RATE_MISSING` à la table des activités et laissait la forme de `parts` ouverte). Lignes recontrôlées au code
  (`grep -nF`) : `tauxCourt` `vat-code-select.ts:168`, `juridiction` `VatCodeDialog.svelte:172`, `LetteringGroupPanel`
  `OpenItemsScreen.svelte:483`, gabarits `fr-CH` du sélecteur `messages.ftl:5242-5246` (espace ordinaire avant « % »),
  `validateRateInput` `vat-rates.validate.ts:25`. Remédié : **C-2-17** (classement de chaque formulaire et dialogue :
  activité en fenêtre, deux champs ; taux net et proposition en **panneaux de la page**, patron `LetteringGroupPanel` ;
  confirmations en fenêtre) avec AC-2, AC-3, AC-5 à AC-9, AC-15, AC-16, AC-18, T4, séquence, M3, M5 ; **C-2-18** (dialogue
  des codes inchangé, conversion tracée par une issue à ouvrir) ; **C-2-19** (taux par `tauxCourt` seul, « % » après une
  espace insécable en `fr-CH`, gabarits existants du sélecteur alignés ; manuel « 8,1~\% ») ; C-2-7, AC-9, D-1
  (réponse `{ codes, updatedCodes }`, compte rendu lu de la réponse, aucune version périmée gardée ; E2E qui relit le
  code avant de retirer l'équivalence) ; C-2-8, AC-7 (texte lu des `params` `{ year, method, yearMethod }`) ; AC-5
  (taux attendu affiché) ; C-2-10, AC-10, M8 (`activity-required` borné aux codes `CH` et à ce qui ajoute une méthode
  TDFN, avec ses tests) ; renvois précisés en 86-1a / 86-1b (numéros d'AC renumérotés), 86-5a1 / 86-5a2, ex-86-6, ex-86-8,
  C-2-9 sans promesse à ex-86-6 ; C-2-13 et D-2 (zone sans prop ni snippet, `VAT_NET_RATE_MISSING` à
  `VAT_ENTRY_WARNING_LABELS` de 86-3) ; LOW : exemple de repli fictif au lieu de `VAT_NET_RATE_FROZEN`, forme exacte de
  `vatActivitiesHref` (requête avant l'ancre), liste des codes lue par le panneau de proposition pour nommer les
  équivalences, notes de version (taux figé : 86-5a2), citation de 86-3 dans C-2-4. Choix ajoutés : C-2-17 à C-2-19 ;
  question Q-2-6. Signal de découpage : un défaut recyclé, sévérité en baisse (HIGH → MEDIUM), toujours deux modules —
  déclaré, aucun découpage. Statut : `drafted` (des MEDIUM ont été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée (remédiation de la P2 ; axes : exactitude des lignes
  citées au code, cohérence avec 86-1a, 86-1b, 86-3, 86-5a2, 86-5b, faisabilité de l'E2E, reprises croisées). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW**. Origine des MEDIUM : un **recyclé** (né de la remédiation
  P1, C-2-4 : le magasin des activités n'était relu qu'après la confirmation des codes, donc périmé au sélecteur et à la
  colonne après un renommage ou une désactivation) ; deux de la fiche d'origine (E2E : un TDFN semestriel ne passe pas en
  effective, `VAT_PERIODICITY_INCOMPATIBLE`, `vat_settings.rs:209-218` ; décompte des modules contradictoire — « trois »
  en tête, « deux » à la section — et fait hors des modules métier de CLAUDE.md). Lignes recontrôlées au code
  (`grep -nF`) : `tauxCourt` `vat-code-select.ts:168`, `LetteringGroupPanel` `OpenItemsScreen.svelte:483` (le patron n'a
  ni Échap ni focus), `VatCodeDialog.svelte:172, 248, 262-263`, `messages.ftl:5242-5247` (et ses équivalents des trois
  autres locales), `i18n-keys.test.ts:1666`, formes de 86-1b AC-2 à AC-7 relues. Remédié : **C-2-4** (invalidation du
  magasin : `recharger()` après toute écriture d'activité et au montage de la section et de la page des codes,
  `parId` rend l'activité entière, paramètre résolveur unique des fonctions pures), AC-3, AC-4, mutation **M9** ;
  AC-15 (TDFN annuel, périodicité conservée) ; section « Règle de splitting » et en-tête (cinq modules métier, à la
  limite, dérogation prévue si un sixième apparaît) ; LOW : patron `LetteringGroupPanel` mal attribué (C-2-17), `original`
  `{ kind, formBox, activityId, methods }` au lieu de `originalMethods` (AC-10, C-2-10, test du code lu achat), dérivation
  du compte rendu d'acceptation (AC-9), locale de `tauxCourt` (C-2-19), ensemble clos des tests et commentaires qui
  figent un libellé `fr-CH` à taux (AC-11, Fichiers), tableau des fichiers rompu. Aucun choix ni question neufs. Signal
  de découpage : aucun (MEDIUM 7 → 3, un seul recyclé), la story est à cinq modules. Statut : `drafted` (des MEDIUM ont
  été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** — passe ciblée (remédiation de la P3 ; axe imposé C-0-24 : un
  seul formateur de taux, celui de 85-4b ; reprises croisées visant 86-2). Décompte avant remédiation : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 2 LOW**. MEDIUM : (1) `tauxCourt` + « % » du gabarit prescrits à C-2-5, C-2-19, AC-5 (deux sites,
  dont le gabarit `{ $expectedRate } %`), AC-11 et Dev Notes, contraires à C-0-24 — **recyclé** (C-2-19 né de la
  remédiation P2, précisé en P3, rendu caduc par l'arbitrage C-0-24) ; (2) D-4 disait que 85-4b emploie `VatCodeSelect`
  sans le modifier, alors que 85-4b (AC-18, C-4b-12) change `libelleOption` et les trois gabarits du sélecteur :
  dépendance non déclarée — fiche d'origine (lecture P1) ; (3) l'ensemble clos d'AC-11 et la ligne
  `JournalEntryForm.vat.test.ts` des Fichiers, ajoutés en P3, faisaient réécrire par 86-2 des tests que 85-4b convertit
  et touchaient un sixième module (`journal-entries`) contre le décompte de cinq — **recyclé** (remédiation P3). LOW :
  base de `sitesTotal` (5173) changée par l'Epic 85 ; T5 ne nommait pas le formateur. Lignes recontrôlées :
  `product-helpers.ts:43` (`formatVatRate` sans locale, « 8.10% » aujourd'hui), `vat-code-select.ts:168` et `:179`,
  `messages.ftl:5242-5247` (fr-CH), 85-4b AC-18 et C-4b-12, registre C-0-24 ; remédiations P3 confirmées au code
  (`PERIODICITES_TDFN` = S, Y et `PERIODICITES_EFFECTIVE` = M, Q, Y, `vat_settings_tests.rs:88-93` ;
  `LetteringGroupPanel.svelte` sans Échap ni focus). Remédié : **C-2-19 retiré** au profit de C-0-24 (numéro non
  réattribué) ; C-2-5, AC-5, AC-11, Dev Notes « Taux décimal », T5 sur `formatVatRate(d, locale)`, gabarits neufs à
  `{ $rate }` / `{ $expectedRate }` déjà formatés ; ensemble clos d'AC-11 et ligne `JournalEntryForm.vat.test.ts`
  retirés (conversion des gabarits et tests existants : 85-4b) ; D-4 réécrit (dépendance à 85-4b, arrêt signalé à T0
  si absente) ; base de `sitesTotal` lue à T0. Valeurs grepées après patch : `tauxCourt`, `C-2-19`, `} %`,
  `insécable`, `JournalEntryForm.vat` — restent les entrées passées du Change Log (non réécrites) et le manuel
  « 8,1~\% » (LaTeX, C-0-21). Aucun choix ni question neufs. Signal de découpage : aucun (la story revient à cinq
  modules). Statut : `drafted` (des MEDIUM ont été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** — passe ciblée (remédiation de la P4 ; reprises croisées visant
  86-2, dont celles de 86-1b P1 et P2 non encore appliquées). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 3 LOW**. Remédiations P4 relues et justes : C-2-19 retiré au profit de C-0-24 (registre l. 142-149), D-4
  (85-4b modifie bien `libelleOption` et réduit les gabarits à `{ $rate }`, AC-18 et C-4b-12 de 85-4b), ensemble clos et
  ligne `JournalEntryForm.vat.test.ts` retirés (cinq modules). MEDIUM : (1) AC-5 écrivait une raison `year_invalid` de
  `VAT_NET_RATE_INVALID` pour l'année, alors que 86-1b (AC-4, C-1b-3) rend `400 VALIDATION_ERROR` nommant `year` —
  fiche d'origine, reprise de 86-1b P1 non appliquée ; (2) *Proposer les codes* offerte « pour toute activité » (C-2-6,
  AC-2), alors que 86-1b (C-1b-4, AC-7) ne propose rien pour une activité inactive et refuse sa confirmation — fiche
  d'origine, reprise de 86-1b P2 non appliquée. LOW : reste « Story 86-2 : 5173 → N » à AC-12 (propagation incomplète
  de la P4, **recyclé**) ; C-2-19 ne disait pas que 85-4b **déplace** `formatVatRate` dans `vat-code-select.ts`, et
  `formatVatRate(rate, …)` / `(d, …)` coexistaient ; manuel d'AC-17 sans « codes rattachés aussitôt employés » ni « un
  code employé ne change pas d'activité » (reprise de 86-1b P1). Remédié : AC-5 ; **C-2-20** neuf (action désactivée
  sur une activité inactive, proposition vide, refus de confirmation affiché), AC-2, AC-8 et son test, C-2-6 ; AC-12 ;
  C-2-19 (déplacement) et paramètre `d` unifié (trois sites) ; AC-17 ; ligne « Choix » portée à C-2-20. Valeurs grepées
  après patch : `year_invalid`, `5173`, `formatVatRate(rate`, `toute activité`. Un choix neuf (C-2-20), aucune
  question. Signal de découpage : aucun (cinq modules). Statut : `drafted` (des MEDIUM ont été remédiés : une passe de
  plus est requise).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** — passe ciblée (remédiation de la P5 ; reprises croisées visant
  86-2). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, tous issus de la remédiation P5
  (recyclés, LOW). Remédiations P5 relues et justes au code et aux fiches : AC-5 (`annee_du_chemin`,
  `routes/vat_settings.rs:321-331`, 1000 à 9999, `400 VALIDATION_ERROR` nommant `year` ; 86-1b C-1b-3) ; C-2-20 et
  AC-2, AC-8 (86-1b l. 90, AC-6, AC-7 et C-1b-4 : `codes: []`, confirmation refusée nommant `activityId`) ; AC-12
  (base 5173 lue à T0) ; C-2-19 et `formatVatRate(d, locale)` (trois sites unifiés) ; AC-17 (phrase identique à 86-1b
  AC-7, l. 319-322). LOW : (1) AC-16 sans capture des deux états visibles neufs de C-2-20 ; (2) proposition vide
  attribuée à la seule activité « devenue inactive », alors que `POST` avec `active: false` rend aussi `codes: []`
  (86-1b AC-6) ; (3) infobulle portée par un bouton désactivé, qui ne reçoit pas le survol, et texte sans majuscule ;
  (4) C-2-6 disait l'action « pas offerte », C-2-20 « désactivée ». Remédié : AC-16 (capture de l'action désactivée et
  de la proposition vide) ; C-2-20 et AC-8 (activité créée inactive ou devenue inactive ; *Plus tard* seul) ; C-2-20
  (enveloppe `<span class="inline-flex" title=…>`, patron de `settings/fiscal-years/+page.svelte:551-557`, texte
  « Réactivez l'activité pour proposer ses codes. ») ; C-2-6 (« désactivée »). Valeurs grepées après patch :
  `pas offerte`, `réactivez`, `devenue inactive`. Aucun choix ni question neufs. Signal de découpage : aucun (cinq
  modules). Statut : **`ready-for-dev`** (aucun finding au-dessus de LOW).

- 2026-12-17 — **Validation P7 pour 86-2, P9 pour 86-3 (reprise de l'Epic 85)** *(écrite « PP7 » à sa date, comme les
  messages de commit `85c384c5c` et `b76a14ed9` et le rapport `86-23-reprise-p1.md` ; libellé corrigé en P8, annoté en P9)* —
  passe de reprise, modèle A, après la
  fusion de l'Epic 85 dans la branche (`4e93e7a1a`, tête `8a8c82df6`) ; hors plafond (décision du coordinateur). Décompte
  avant remédiation : **0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW**. **HIGH** (fiche d'origine, rendu faux par le code livré) :
  l'écriture des taux (C-2-5, C-2-19, AC-5, AC-11, AC-12, AC-17, T5, Pièges, D-4) prescrivait un `formatSwissRate` qui
  rendrait « % » et espace insécable et des gabarits sans « % » ; livré par 85-4b : `formatSwissRate`
  (`amount-format.ts:76`) rend le nombre seul, le « % » est au gabarit de chaque locale (`fr-CH/messages.ftl:5257`,
  espace ordinaire), `libelleTaux` (`vat-rates-at-date.svelte.ts:119`) pour un taux seul, garde
  `ecriture-des-taux.test.ts` (aucune insécable, inventaire clos des clés à taux) → C-2-19 rétabli sur cette forme, clés
  neuves à l'`INVENTAIRE`, condition d'arrêt de T0 levée. **MEDIUM** : (1) C-2-17 prescrivait d'écrire Échap et focus sur
  le patron `LetteringGroupPanel`, alors que 85-4b a posé `PagePanel` (`components/ui/page-panel`) qui les porte → employé ;
  (2) inventaire des sites qui rendent un code incomplet : `VatCodeLabel.svelte` (85-4b), `supplier-invoices/[id]/+page.svelte:168`,
  `accounts/vat-defaults/+page.svelte:93` → `VatCodeLabel` reçoit le résolveur (Q-2-8), les deux autres en angle mort
  écrit ; (3) charte d'interface non exercée par la fiche (règles et écarts laissés) → **C-2-21**, *Plus tard* devenu
  *Annuler* (BO1, VO2, Q-2-7). **LOW** : lignes citées relues (`VatSettingsScreen.svelte` 663 lignes, titre l. 431 ;
  `payloadOf` `vat-codes.api.ts:91`, `+page.svelte:147` ; `VatCodeDialog.svelte` `frozen` l. 87, corps l. 264, appels
  l. 280-281, `juridiction` l. 189 ; `libelleOption` l. 276, `correspond` l. 340, `tauxCourt` l. 266) ; `sitesTotal` 5340 à
  `i18n-keys.test.ts:1718` ; `listVatCodes()` sans objet d'options (`vat-codes.api.ts:31`) ; G35 pris (#1864) ; `reverseCharge`
  de 85-6b2 dans le corps des codes et le dialogue (dix champs). Remédiations de l'Epic 85 lues au code (lignes citées
  ci-dessus). Valeurs grepées après patch dans la fiche (`formatVatRate`, `insécable`, `U+00A0`, `Plus tard`, `5173`,
  `1666`, `C-0-24`, `déjà formaté`, `LetteringGroupPanel`, `includeInactive: true`) : restent les entrées passées du
  Change Log, la mention historique de C-2-19 et C-2-17, et la note de l'orchestrateur. Copies hors du lot signalées au
  rapport (86-4b, 86-5b). Complément de la même passe, sur la reprise de 86-1b (`0f077789e`, Q-1b-1) : un `PUT` de code
  sans `activityId` garde la valeur enregistrée et `null` la retire (patron de `reverseCharge`, C-6b1-3) — l. 92-94,
  AC-10, D-1 (c), Pièges et inventaire ne disent plus qu'il « s'efface » ; `payloadOf` et le dialogue envoient toujours
  le champ (M1 inchangée, motif récrit). Conflit signalé : C-0-27 écrit « aucun « % » écrit ailleurs » et « 8,1 % » rendu par le
  formateur ; le code et la fiche d'epic de l'Epic 85 posent le « % » au gabarit — la fiche suit le code. Statut :
  **`drafted`** (une passe ciblée suivra).

- 2026-12-17 — **Validation P8 (passe ciblée, modèle B)** — remédiation de la P7 (`85c384c5c`, `b76a14ed9`) relue au code
  de la branche (tête `4e93e7a1a`, `grep -nF` et lignes citées) et contre la charte et C-0-27 annoté (`e99f30ae0`).
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW**. Remédiations de la P7 confirmées au code :
  `formatSwissRate` nombre seul (`amount-format.ts:76`), gabarits `messages.ftl:5257`, `:5258`, `:5261` à espace
  ordinaire, `libelleTaux` (`vat-rates-at-date.svelte.ts:119`), `PagePanel` (Échap, focus, 48 rem, `h2`), `tauxCourt`
  l. 266, `libelleOption` l. 276, `payloadOf` l. 91 et `reverseCharge` l. 103, corps du dialogue l. 264 et appels
  l. 280-281, `sitesTotal` 5340 l. 1718. **MEDIUM** : (1) l'étape (2) de l'E2E et la mutation M1 donnaient la
  désactivation d'un code comme preuve bout à bout que `payloadOf` recopie `activityId` ; depuis Q-1b-1 (un `PUT` sans le
  champ garde l'activité) cette étape reste verte sans la recopie — preuve muette ; M1 ne rougit plus que par
  `vat-codes.api.test.ts`, fiche corrigée (AC-15, Pièges, tableau des mutations) ; (2) aucune AC ne prescrivait le
  bouton de création d'une activité — « + Nouvelle activité » n'était nommé qu'à C-2-21 pour l'état vide, et
  `EmptyState` ne porte ni bouton ni action : bouton d'en-tête ajouté à AC-2 (VO2, BO2), écart TA5 déclaré ;
  (3) C-2-21 rangeait la confirmation de désactivation (geste réversible) parmi les confirmations ME5, que la charte
  réserve à l'irréversible : écart déclaré, Q-2-9 au mainteneur. **LOW** : libellés « PP7 » repris en « P7 » ;
  `VatSettingsScreen` 663 lignes (« 664 » à C-2-1) ; page des codes 498 lignes, `vat-codes-col-status` l. 255 ;
  `INVENTAIRE` l. 41-61 (« 43-63 ») ; « neuf champs » du dialogue des codes à C-2-18 et Q-2-6, devenus dix ;
  `VatCodeLabel.test.ts` classé « modifié » alors qu'il n'existe pas ; gabarit du refus `{ $expectedRate }` cité sans
  son « % » ; phrase d'AC-10 sur `activityId` toujours envoyé, contraire à ce que fait `payloadOf` (valeur lue) ;
  `notifyError` existe dans la branche (6 s), l'écart ME2 vise celui de 98-7. Valeurs grepées après patch
  (`neuf champs`, `664`, `487`, `l. 254`, `43-63`, `PP7`, `preuve bout à bout`, `98-7 absent`) : plus rien hors des
  entrées passées du Change Log. Copies signalées hors de la fiche : 86-9 (« neuf champs », l. 54 et l. 732) ; registre
  (C-2-19 écrit « retiré au profit de C-0-24 » alors que la fiche l'a rétabli) ; Q-2-9 et C-2-21 à reporter. Statut :
  **`drafted`** (un MEDIUM au moins : une passe de plus suivra).

- 2026-12-17 — **Validation P9 (passe ciblée, modèle A)** — remédiation de la P8 (`5f2904321`) relue au code de la
  branche (`epic/tva-6-tdfn`, `grep -nF`, lignes citées), contre la charte d'interface de `main` (TA5, ME2, ME5, VO2,
  BO2, TE6) et ses écarts. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW**. Confirmé au code :
  `VatSettingsScreen.svelte` 663 lignes ; page des codes 498 lignes, `vat-codes-col-status` l. 255 ; `INVENTAIRE`
  l. 41-61 ; `VatCodeLabel.test.ts` absent (neuf) ; `payloadOf` l. 91 (valeur lue) et corps de désactivation
  `+page.svelte:147` ; `vat-codes.api.test.ts:107` (corps de désactivation par `payloadOf`, site de M1) ; `EmptyState`
  sans bouton (« Ni titre, ni icône, ni bouton ») et charte TA5 « action à ajouter » ; ME5 réservée à l'irréversible
  (charte l. 127), règle du mainteneur (l. 220) → Q-2-9 fondée. **MEDIUM** : l'écart ME2 récrit en P8 constatait que
  `notifyError` existe dans la branche, mais prescrivait encore de suivre « l'usage de l'écran » — `toast.error` direct
  (`VatSettingsScreen.svelte:312`), que la charte proscrit (ME2 : « plus aucun `toast.error` direct ») alors que le
  composant est là : la section passe par `notifyError` / `notifySuccess`, seul l'écart de durée reste (C-2-21).
  **LOW** : (1) le dialogue des codes compte onze champs avec *Activité* (dix existants, la case *Actif* l. 410
  comprise), non dix : table de C-2-17, C-2-18, C-2-21 et liste du contexte au code corrigées (Q-2-6, « existant (dix
  champs) », est juste) ; (2) Q-2-9 ne nommait pas les sites qui suivent sa réponse, ni AC-4 la dérogation : renvois
  ajoutés (AC-4, Q-2-9, `notifyInfo` en repli) ; (3) l'entrée de Change Log de la P7 renommée de « PP7 » en « P7 » par
  la P8 sans annotation, alors que commits et rapport portent « PP7 » : annotation datée ajoutée. Valeurs grepées
  après patch (`dix champs`, `10 avec`, `usage de l'écran`, `toast.error`) : plus rien hors des entrées passées et de
  Q-2-6. Copies hors de la fiche : 86-9 (« neuf champs avec *Activité* », l. 54 → onze) ; registre (C-2-19, C-2-21,
  Q-2-9). Statut : **`drafted`** (un MEDIUM : une passe de plus suivra).

- 2026-12-17 — **Validation P10 (passe ciblée, modèle B)** — remédiation de la P9 (`072faf792`) relue au code de la
  branche (`grep -nF`, lignes citées), contre la charte d'interface de `main` (ME1, ME2, ME5). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 0 LOW** ; rien ne change dans le corps de la fiche. Confirmé au code : `notify.ts` l. 33
  (`notifySuccess`, 4 s), l. 40 (`notifyInfo`), l. 58 (`notifyError`, 6 s, `ERROR_DURATION`) ; `VatSettingsScreen.svelte`
  l. 253 (`toast.success`) et l. 312 (`toast.error`) ; `VatCodeDialog.svelte` l. 410 (case *Actif*, `vat-codes-field-active`),
  dix champs existants (code, libellé, genre, chiffre, catégorie, méthodes, part déductible, *Actif*, autoliquidation,
  équivalences) donc onze avec *Activité* ; charte ME2 (« plus aucun `toast.error` direct ») et ME5 (« pas de
  confirmation pour un geste réversible ») ; Q-2-9 reste à soumettre au mainteneur, non tranchée. Valeur greppée
  (`dix champs`, `10 avec`, `onze champs`, `11 avec`, `usage de l'écran`) : les seuls « dix champs » restants sont Q-2-6
  (« existant », juste) et des entrées passées du Change Log ; aucun site de la fiche ne dit comment s'affiche une
  erreur hors C-2-21. Copies hors de la fiche (non touchées, fiche seule) : 86-9 l. 54 et l. 732 (« neuf champs »,
  dialogue des codes, onze avec *Activité*) ; registre (C-2-19, C-2-21, Q-2-9). Signal de découpage : aucun. Statut :
  **`ready-for-dev`** (rien au-dessus de LOW).

- 2026-12-17 — **Ajustement des replis de charte (proposition de l'utilisateur)** — Q-2-9 récrite : *proposition de l'utilisateur au
  mainteneur, en attente de sa réponse* ; règle provisoire, réversible : **pas de fenêtre de confirmation** pour la désactivation
  (geste réversible, charte ME5), un avis de réussite qui dit que les codes restent actifs et porte *Annuler* (`notify.ts:115` : le
  toast de la branche porte déjà une action ; helper neuf `notifySuccessWithAction`). Retour arrière écrit à Q-2-9. Valeur greppée
  (`confirmation de désactivation`, `fenêtre de confirmation`, `notifyInfo`, `dérogation`, `ME5`) et propagée : C-2-12, table de C-2-17,
  C-2-21 (écart ME5), AC-4 (test Vitest), AC-12 (quatre clés neuves), AC-15 (E2E, étape 4 bis), AC-16 (capture de l'avis), fichiers,
  T4, mutation M10. Entrées passées du Change Log non réécrites. Copies hors de la fiche : registre (Q-2-9). Statut : **`drafted`**
  (une passe ciblée suivra).

- 2026-12-17 — **Validation P11 (passe ciblée, modèle A)** — lentille unique : la remédiation `6c66b102d` (Q-2-9, part de 86-2).
  Lu au code : `notify.ts:113-121` (`toast.error` avec `action: { label, onClick }`, l. 115), `DEFAULT_DURATION = 4000` (l. 22),
  `notify.test.ts` (espion de `svelte-sonner`) ; `PUT /vat-activities/{id}` rend l'`activity` à sa nouvelle `version` (86-1b,
  tableau des routes l. 219 ; D-1 (a)) : l'*Annuler* qui renvoie la `version` reçue est juste ; charte de `main` ME1, ME2, ME5,
  VO2, BO4. Q-2-9 non tranchée. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW**, tous remédiés : (1) valeur périmée
  « la confirmation le dit » à C-2-12 et à Q-2-3 → « l'avis qui suit le geste » ; (2) clés de l'avis sans le nom de l'activité
  (charte ME1, « nomme la chose ») → `{ $number } { $label }` ; texte de `vat-activities-reactivated` écrit ; (3) *Désactiver
  plutôt* et le refus de l'annulation non reliés à l'avis → même avis avec *Annuler* ; `vat-activities-undo-refused` nommé ;
  (4) VO2 : l'« Annuler » de l'avis écrit, sens distinct de la fermeture sans enregistrer, non déclaré → écart écrit à C-2-21,
  tranché avec Q-2-9 (alternative « Réactiver ») ; (5) test du helper absent → `notify.test.ts` à AC-4 ; (6) retour arrière de
  Q-2-9 incomplet (C-2-12, Q-2-3, AC-12, AC-15, T4, fichiers, M10 manquaient) → complété ; ordre : étape (4 bis) d'AC-15 avant
  (5), M9 avant M10. Valeur greppée (`la confirmation le dit`, `confirmation`, `Annuler`, `vat-activities-deactivated`,
  `notifySuccessWithAction`) : aucun autre site. Copies hors de la fiche : registre (Q-2-9, inchangé, juste) ; aucune autre fiche.
  Statut : **`ready-for-dev`** (rien au-dessus de LOW).
- 2026-12-17 — **Alignement sur la décision Q-3-1** (décision du décideur TVA, registre, entrée datée du 2026-12-17 ; 86-3
  telle qu'intégrée, `8629d0cb8`, AC-12, AC-15). Les avertissements des parts, à la charge de 86-3, ne sont plus « 10 %,
  caducité » dans l'année : dépassement régulier (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, sens resserré, nom gardé) et
  caducité (`VAT_NET_RATE_LAPSED`), chacun sur trois années civiles closes de suite. Sites : « Ce que la conception
  demande », point 7 ; AC-12 (entrées annuelles de `VAT_ACTIVITIES_WARNING_LABELS` : clés et variables `{ $activity }`,
  `{ $threshold }`, `{ $periods }`, `{ $first }`, `{ $last }`, `{ $from }` de 86-3 AC-15) ; « Ce que cette story ne fait
  pas ». Zone `vat-activities-shares-slot` et D-2 inchangées. Valeurs grepées dans la fiche : « 10 % », « au-delà »,
  « second taux », « deux taux », « 50 % », « sharePct », « total », « à confirmer », « vous avez le droit » — restent :
  « deux taux » de l'AC-16 (capture d'une activité à deux taux nets annuels, sans rapport), les entrées passées du Change Log.
  Statut `drafted` (une passe ciblée suivra).

- 2026-12-17 — **Validation P12 (passe ciblée, modèle B)** sur `ae821239d` (fiche seule). Axes exercés : exactitude des
  trois sites au regard de 86-3 close à P13 (`df4f45d4b` : AC-12, AC-15, forme de `vatActivityWarningText`, clés
  `vat-activities-warning-share-above-threshold` et `vat-activities-warning-net-rate-lapsed`, variables `{ $activity }`,
  `{ $threshold }`, `{ $periods }`, `{ $first }`, `{ $last }`, `{ $from }`) et au fichier d'epic (lignes 105-108) ; survie des
  valeurs périmées (« 10 % », « seuil », « dépassement », « années ») : aucune dans le corps ; zone `vat-activities-shares-slot`
  et D-2 sans lien avec la décision. Non exercés : code (aucune compilation), les quatre autres fiches. Décompte : 0
  CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW. LOW remédié : l'AC-12 disait que les variables des deux avertissements annuels
  sont « des variables que la forme de `warningText` de cette story doit laisser passer » — faux au code (`warningText`,
  `vat-settings-labels.ts:59`, ne lit que `year` et `years`) et contraire à 86-3, qui rend ces textes par
  `vatActivityWarningText` ; reformulé : `warningText` ne les lit pas, 86-2 ne l'étend pas. Valeur greppée
  (`doit laisser passer`, `warningText`) : un seul site corrigé. Copies hors de la fiche : aucune. Statut :
  **`ready-for-dev`** (rien au-dessus de LOW).

- 2026-12-17 — **Décision du mainteneur sur Q-2-9 (charte ME5)** — la confirmation est retenue pour la désactivation d'une
  activité (geste coûteux : il change le calcul des décomptes à venir). Retirés : l'avis à bouton *Réactiver*, la clé
  `vat-activities-deactivated-reactivate`, le helper `notifySuccessWithAction` et son test (`notify.ts` n'est plus touché par
  86-2 : ligne retirée de la table des fichiers), la clé `vat-activities-undo-refused` (plus d'annulation depuis l'avis),
  l'étape (4 bis) de l'E2E, la mutation M10 dans sa forme d'avant. Remis : une fenêtre de confirmation de désactivation
  (`vat-activities-deactivate-confirm` ; titre en question, corps qui dit que les codes restent actifs et que les décomptes à
  venir changent, *Annuler* puis *Désactiver* ; clés `vat-activities-deactivate-confirm-title`, `-body`, `-submit` dans les
  quatre locales), test Vitest (aucun `PUT` avant la confirmation ni après *Annuler*), parcours E2E à l'étape (4), M10
  récrite, capture de la fenêtre ; l'avis qui suit est un simple `notifySuccess` (`vat-activities-deactivated`, texte réduit
  au nom de l'activité). *Désactiver plutôt* reste un choix de la fenêtre de suppression, qui montre le même corps. Sites :
  C-2-12, table de C-2-17 (ligne neuve), C-2-21 (ME5 conforme ; VO2 de l'avis sans objet ; écart `ConfirmDialog`, absent de
  la branche — `ls frontend/src/lib/components/ui` —, confirmations sur `Dialog`), AC-4, AC-12, AC-15, AC-16, T4, table des
  fichiers, M10, Q-2-3, Q-2-9 (récrite, avec la phrase *Annuler / Rétablir* : chantier du mainteneur). Valeurs greppées dans
  la fiche (`Réactiver` comme bouton d'avis, `notifySuccessWithAction`, `deactivated-reactivate`, `undo-refused`, `4 bis`,
  « sans dialogue », « aucune fenêtre », « proposition de l'utilisateur », « en attente ») : ne restent que *Réactiver* action
  de ligne (légitime) et les entrées passées du Change Log et la note du libellé, non réécrites (note annotée). Q-3-7 (VO7) :
  86-2 ne nomme aucun chemin de menu et n'a aucune notification à chemin ; rien ne la contredit. Statut : **`drafted`** (une
  passe suivra).

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.

*(Appliquée par la validation P7 du 2026-12-17 : C-2-19 récrit sur la forme livrée par 85-4b — nombre par
`formatSwissRate`, « % » par le gabarit de la locale, `libelleTaux` pour un taux seul.)*

- 2026-12-17 — **Validation P13 (passe ciblée, modèle B)** — une lentille, braquée sur la remédiation `7d60eb36d` (décision du
  mainteneur sur Q-2-9, confirmation de désactivation remise). Vérifié au code : `ConfirmDialog` absent
  (`ls frontend/src/lib/components/ui` : ni ce composant ni `confirm-dialog` ; `AlreadyBookedConfirmDialog` est propre à la
  réconciliation), `Dialog` et `Dialog.Footer` présents (`components/ui/dialog/index.ts`, `dialog-footer.svelte`) ; charte
  (`origin/main`) ME5 l. 127, BO1 l. 71, BO2 l. 72, BO4 l. 74, VO2 l. 138. Justes : écart `ConfirmDialog` déclaré (C-2-21) ;
  table de C-2-17 (0 champ, deux confirmations) ; clés `-title`, `-body`, `-submit` aux quatre locales, `vat-activities-deactivated`
  et `-reactivated` (AC-12) ; M10 (récrite, cohérente avec le Vitest d'AC-4) ; Q-2-3 ; aucune trace vivante de l'avis *Réactiver*,
  de `notifySuccessWithAction`, de `undo-refused` ni de `4 bis` (restent les entrées passées et la note annotée) ; AC-15
  (parcours E2E, *Annuler* puis *Désactiver*), AC-16 (capture de la fenêtre). Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  2 LOW, remédiés. **MEDIUM** — AC-4 prescrivait le bouton de la fenêtre « contour neutre, charte BO4 » : la fenêtre n'aurait
  eu aucun bouton plein, contre BO1 (« Annuler » en contour puis l'action en plein) et BO2 ; BO4 ne vise que le rouge et les
  boutons de la ligne. Remédié : bouton plein de la variante par défaut, non rouge ; C-2-21 (BO4) distingue la ligne et la
  fenêtre. LOW — (L1) C-2-12 disait que l'avis « redit » que les codes restent actifs, or le texte de
  `vat-activities-deactivated` n'a plus que le nom de l'activité : corrigé ; (L2) le refus (409 de version) « reste dans la
  fenêtre », sans test : ajouté au Vitest d'AC-4. Valeurs greppées après patch (`contour neutre`, `redit`, `BO4`) : les autres
  sites (BO4 de C-2-21, ligne de la liste) visent les boutons de la ligne, justes. Non exercés : code (aucune compilation),
  catalogues réels (les clés sont neuves). Corrections hors de 86-2, dans ce commit : `86-9-solde.md` (écarts de 86-2 : ME5, VO2
  retirés, écart `ConfirmDialog` ajouté ; VO7 de 86-3 retiré), `86-3-saisie-tdfn-parts-activites.md` (notes de version : les
  autres rôles lisent « Demandez à l'administrateur… »). Statut : **`ready-for-dev`** (rien au-dessus de LOW).

- 2026-12-17 — **Validation P14 (passe ciblée, modèle A)** — une lentille, braquée sur la remédiation `f110324e4` (P13).
  Vérifié contre la charte (`origin/main`) : BO1 l. 71 (« Annuler » en contour puis l'action en plein, pied d'une fenêtre),
  BO2 l. 72, BO4 l. 74 (motif : « deux niveaux de rouge », D1 règle 2 ; CO4 l. 202), ME5 l. 127 ; au code : variante
  `default` de `Button` (`ui/button/button.svelte:11`, `bg-primary`, non rouge), `ConfirmDialog` absent de `components/ui`.
  Juste : le bouton plein non rouge de la fenêtre de désactivation (AC-4), lecture de BO4 déclarée à C-2-21 ; C-2-12 (avis
  au seul nom, accordé au texte de `vat-activities-deactivated` de l'AC-12) ; Vitest du 409 dans la fenêtre, accordé à la
  phrase « un refus … reste dans la fenêtre (`refusalText`) » de l'AC-4. Hors de 86-2 : 86-9 (Contexte point 5, écart ME5
  `ConfirmDialog`, sans les écarts ME5/VO2/VO7 retirés) et 86-3 (notes de version accordées à Q-3-7 et à l'AC-13 l. 610) :
  justes. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, remédiés. (L1) C-2-21 (BO4), récrit par la P13, rangeait
  *Désactiver plutôt* parmi « les boutons de la ligne », or il est dans la fenêtre de suppression (AC-4, table de C-2-17) :
  récrit (contour neutre dans la fenêtre de suppression, où le seul plein est *Supprimer*). (L2) AC-4 : « la *Désactiver* de
  la ligne » → « le bouton *Désactiver* de la ligne ». Valeurs greppées après patch (`Désactiver plutôt`, `contour neutre`,
  `de la ligne`) : les autres sites (table de C-2-17, AC-4, AC-15, AC-16) placent *Désactiver plutôt* dans la fenêtre de
  suppression ; l'entrée P13 reste telle quelle (relevé daté). Non exercés : code (aucune compilation), catalogues réels.
  Statut : **`ready-for-dev`** (rien au-dessus de LOW).
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Le refus
  `409 VAT_NET_RATE_FROZEN` que 86-5a2 devait ajouter à cet écran n'existe plus : un taux changé ou supprimé après un dépôt
  s'enregistre, et 86-5a2 rend l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` au `PUT`. **L'avis à la place du
  refus** : principe 7, AC-5 (aucun refus lié aux décomptes déposés), AC-7 (l'étape d'information montre tout
  avertissement du `PUT`, test d'un code fictif), AC-12 (le code entre à la table des avertissements, non des refus),
  AC-17 (manuel), « Ce que cette story ne fait pas », D-1, D-3, notes de version. Aucun refus existant des Epics 84 et 88
  n'est touché. Valeur grepée : `VAT_NET_RATE_FROZEN` (ne restent que les entrées passées du Change Log). Statut
  `drafted`.
- 2026-12-17 — **Validation P15 (passe ciblée, modèle B)** sur la remédiation `8a376b085` (décision des périodes déposées), une seule
  lentille. Exercés : chaque changement de la fiche lu contre `vat-settings-labels.ts` (`warningText` rend le code d'un
  avertissement inconnu, `refusalText` le message du serveur : les deux phrases de l'AC-7 et de l'AC-5 sont justes), contre
  86-5a2 (AC-14, D-11 : entrée de table, clé `vat-activities-warning-net-rate-changed-after-filing`, année lue des `params`,
  `DELETE` `204`) et contre le fichier d'epic (§ Avertissements, routes, contrat) ; aucune dépendance neuve de 86-2 aux
  périodes déposées (le code fictif suffit à ses tests) ; valeurs greppées `FROZEN`, `figé`, `gelé`, `gel du`, `fait apparaître`,
  `CHANGED_AFTER`, `WARNING_LABELS`. Non exercés : code (aucune compilation), catalogues réels. Décompte : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 1 LOW, remédié. (L1) La généralisation de l'étape d'information à tout avertissement n'avait pas atteint le titre
  de l'AC-7 (« Avertissement de méthode »), son déclencheur (« enregistrement qui le fait apparaître », aussi à C-2-8) ni la
  mutation M5, restés limités à `VAT_NET_RATE_METHOD_MISMATCH` : corrigés (titre, deux déclencheurs, M5 ; AC-7 garde
  l'entrée de méthode pour la marque de la ligne, seule lue à la lecture). Copies hors de la fiche : aucune
  (86-5a2 AC-14 dit déjà « avertissement qui passe par l'étape d'information »). Statut : **`ready-for-dev`** (rien au-dessus de LOW).

### Libellé de l'avis de désactivation : *Réactiver* (écart VO2, décision du coordinateur), 2026-12-17

La charte réserve « Annuler » au sens « fermer sans enregistrer » (VO2). Le bouton de l'avis qui suit la désactivation
d'une activité s'appelle donc **« Réactiver »** : même retour en arrière en un clic (`PUT` plein, `active` rétabli, `version`
reçue), par `notifySuccessWithAction`. La clé `vat-activities-deactivated-undo` devient `vat-activities-deactivated-reactivate`
(fr « Réactiver », de « Reaktivieren », it « Riattiva », en « Reactivate »). Seuls le libellé, la clé, les quatre locales et
le test changent (AC-4, C-2-21, AC-12, AC-15 étape 4 bis, AC-16, table des fichiers, M10, Q-2-9, table de C-2-17) ; le
comportement, les AC et les mutations restent. Écart VO2 de C-2-21 : résolu. Q-2-9 reste une proposition de l'utilisateur,
en attente du mainteneur. Pas de passe de plus (décision du coordinateur). Les entrées passées du Change Log ne sont pas
réécrites. `vat-activities-undo-refused` (refus de l'annulation, 409 de version) garde son nom. Statut : **`ready-for-dev`**.

*(Annoté le 2026-12-17 : note dépassée par la décision du mainteneur sur Q-2-9 — confirmation de désactivation
retenue, avis sans bouton ; la clé `vat-activities-deactivated-reactivate`, `vat-activities-undo-refused` et
`notifySuccessWithAction` sont retirés de la fiche. Voir l'entrée du Change Log du même jour.)*

- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Ajouts : test A4 (AC-11, `vat-code-select.test.ts` : taux légal 8,1, taux net 6,2 de l'année, libellé « 8,1 % », jamais « 6,2 ») et mutation M11 ; renvoi à C-2-5. Aucun site de vocabulaire de méthode à renommer (les « taux net » de la fiche désignent le taux). Statut `ready-for-dev` → `drafted`. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).

- 2026-12-17 — Validation P16 (passe ciblée, modèle B), sur `08af8f06b`. Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW. MEDIUM : le test A4 et la mutation M11 n'étaient pas falsifiables — l'activité résolue par le magasin (D-1, `activity` sans taux, C-2-3 : taux nets par route séparée) ne porte aucun taux net, et `libelleOption(code, locale)` n'en reçoit pas ; « le magasin porte les taux nets » était faux. Remédié : le test A4 simule `listNetRates` (6,20) et vérifie « 8,1 % » jamais « 6,2 » ; `VatCodeSelect.test.ts` vérifie qu'aucun `listNetRates` n'est appelé au rendu du sélecteur et de `VatCodeLabel` ; M11 reformulée (le sélecteur lit le taux net) avec ses deux tests ; liste des tests prescrits complétée. Vérifié juste : « 8,1 » (`formatSwissRate`, C-2-5), `atDate.rate` (`vat-code-select.ts:278`), renvoi principe 3, aucun résidu « au taux net » de méthode, aucun décompte de mutations périmé. Valeurs greppées : `M11`, `A4`, `M10`, `taux net`. Statut : `drafted` (un MEDIUM rendu : une passe de plus suit).

- 2026-12-17 — Validation P17 (passe ciblée, modèle A), sur `2d8714d7a` (remédiation P16 : `39f0cc5ac`, `2d8714d7a`). Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW. MEDIUM : la moitié `vat-code-select.test.ts` du test A4, nommée test de M11, ne pouvait pas rougir — `libelleOption(code, locale)` (`vat-code-select.ts:276`) est pure et synchrone, un « `listNetRates` simulé » n'y a aucune entrée, et un composant qui lirait le taux net le passerait par un argument que le test de la fonction pure ne fournit pas ; de plus `VatCodeSelect.test.ts` ne rend pas `VatCodeLabel` (`VatCodeSelect.svelte` ne l'importe pas). Remédié : A4 et M11 portés aux tests de composants `VatCodeSelect.test.ts` (par `VatCodeSelectHarness.svelte`) et `VatCodeLabel.test.ts`, `vat-activities.api` simulé (`listVatActivities` rend l'activité 123, `listNetRates` espion à 6,20), sonde positive « act. 123 », « 8,1 % » jamais « 6,2 », `listNetRates` jamais appelé ; `vat-code-select.test.ts` garde le seul libellé « 8,1 % » en non-régression ; liste des tests prescrits complétée (`VatCodeLabel.test.ts`). Vérifié juste : `atDate.rate` l. 278, D-1 (`activity` sans taux), C-2-5 (« act. <numéro> »), registre (entrée A1 : « 86-2 test A4 et mutation M11 », sans fichier nommé, reste juste). Valeurs greppées : `listNetRates`, `6,2`, `6.20`, `VatCodeLabel.test`, `M11`, `A4`. Statut : `drafted` (un MEDIUM rendu : une passe de plus suit).

- 2026-12-17 — Validation P18 (passe ciblée, modèle B), sur `99a865ad5`. Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 0 LOW. Forme du test A4 et de M11 (composants, `vi.mock` de `vat-activities.api`, sonde « act. 123 », espion `listNetRates`) : elle tient — `libelleOption`, `VatCodeSelect.svelte` et `VatCodeLabel.svelte` relus au code, un mutant qui lit le taux net rougit par le texte ou par l'espion. MEDIUM 1 : le magasin est un module à instance partagée, et aucun test prescrit ne le remettait à zéro — un cache laissé par un test précédent rendait vide « le magasin n'est pas lu sans `activityId` » (la mutation « charger toujours » restait verte) et faussait « un seul appel » ; remédié : `reinitialiserActivites()` exportée par le magasin, appelée en tête de chaque test (AC-11, Tests prescrits). MEDIUM 2 : le cache n'était remis à zéro à aucune fin de session (`auth.svelte.ts:240` et `:270` ne remettent que `resetVatRatesCache()`) : les libellés d'activités d'une société restaient lus par la suivante dans la même session du navigateur ; remédié : C-2-4, ligne de la table des fichiers, `auth.svelte.test.ts`, mutation M12. Précisions (sans niveau) : double d'i18n de `VatCodeLabel.test.ts`, sonde attendue par `waitFor`, assertions négatives lues après elle. Valeurs greppées : `listNetRates`, `6,2`, `6.20`, `VatCodeLabel.test`, `M11`, `M12`, `resetVatRatesCache`, `reinitialiserActivites`. Statut : `drafted` (deux MEDIUM rendus : une passe de plus suit).

- 2026-12-17 — Validation P19 (passe ciblée, modèle A), sur `bb108409d`. Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW. MEDIUM : la remise à zéro du magasin aux deux seuls sites de fin de session (`auth.svelte.ts:240`, `:270`) ne séparait pas les sociétés dans la même session du navigateur — Kesh n'a pas de changement de société sans déconnexion (société portée par le jeton, `middleware/auth.rs:41`), mais une autre société entre dans un onglet par `login()` (`:186`) ou par la diffusion `auth-change` d'un autre onglet (`:442-448`, `hydrate()` lit `/me` sans `clearSession()`), deux chemins qui ne vidaient rien ; même défaut, préexistant, pour le cache des taux de TVA. Remédié : C-2-4 (fonction locale `viderCachesDeSociete()`, taux et activités, aux quatre sites ; la restauration recharge la page, `AdminRestorePanel.svelte:304`), table des fichiers (avec l'en-tête de `vat-rates.store.svelte.ts`), tests prescrits de `auth.svelte.test.ts` (quatre chemins, diffusion par un second canal), mutation M12 reformulée. LOW : `vat-rates.store.svelte.ts:36` citait le compteur ; `resetVatRatesCache` est à la ligne 96 (compteur `:39`) — corrigé. Vérifié juste : `reinitialiserActivites()` en tête de chaque test de composant avec `vi.clearAllMocks()` (cohérent avec le `beforeEach` de C-2-4), double d'i18n de `VatCodeLabel.test.ts`, sonde par `waitFor`, lignes 240 et 270. Valeurs greppées : `deux sites`, `fin de session`, `:36`, `reinitialiserActivites`, `resetVatRatesCache`, `auth-change`, `M12`. Statut : `drafted` (un MEDIUM rendu : une passe de plus suit).

- 2026-12-17 — Validation P20 (passe ciblée, modèle B), sur `64455cf9d`. Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW. MEDIUM : `viderCachesDeSociete()` prescrite sans condition à `login()` (site 3), or `login()` sert aussi au renouvellement silencieux de la session (`api-client.ts:174`, `{ broadcast: false }`, même utilisateur) : les caches se videraient à chaque renouvellement, les écrans montés perdraient leurs libellés d'activités (« act. <numéro> ») sans relecture, et l'affirmation « aucun autre effet qu'une relecture après une connexion » était fausse. Remédié : site (3) conditionné au changement d'identité (`_currentUser?.userId !== payload.userId`), tests et mutation M12 complétés (login du même utilisateur : aucun vidage). LOW : le test de diffusion supposait `fetch` non simulé alors que la réception appelle `hydrate()` ; `fetch` simulé prescrit. Vérifié juste : lignes 240, 270, 186, 442-448 d'`auth.svelte.ts`, `vat-rates.store.svelte.ts:96` et `:39`, faisabilité du test de diffusion (`BroadcastChannel` global de Node 22, jsdom ne le retire pas ; le module en crée déjà un à l'import, aucun test existant n'en poste un second ; Vitest en `jsdom`, `vitest-setup.ts` sans surcharge). Valeurs greppées : `login()`, `:186`, `quatre sites`, `viderCachesDeSociete`, `aucun autre effet`, `M12`. Statut : `drafted` (un MEDIUM rendu : une passe de plus suit).

- 2026-12-17 — Validation P21 (passe ciblée, modèle A), sur `098a1aa64`. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. Condition du site (3) jugée juste contre tous les appelants de `login()` : page de connexion (`routes/login/+page.svelte:67`, `String(data.userId)`), installation (`setup.api.ts:73`, `String(data.userId)`), renouvellement silencieux (`api-client.ts:174`, `String(meBody.userId)`, `{ broadcast: false }`) — l'identifiant est partout une chaîne (`LoginPayload.userId: string`, `auth.svelte.ts:104`), comme celui que pose `hydrate()` (`String(body.userId)`), donc la comparaison stricte ne confond pas `42` et `'42'` ; l'état nul (`_currentUser?.userId` vaut `undefined`) compte comme un changement, ce qui couvre la connexion après `clearSession()`, après `logout()` et après un `hydrate()` en 401 qui efface l'identité sans vider les caches ; un renouvellement qui rendrait un autre utilisateur (cookie remplacé par un autre onglet avant la diffusion) vide aussi, à juste titre. Le test de M12 discrimine les deux mutants (vidage inconditionnel : rouge par le `login()` du même utilisateur ; vidage seulement sur état nul : rouge par le `login()` d'un autre utilisateur). `fetch` simulé du test de diffusion : cohérent avec le fichier existant (`vi.stubGlobal('fetch', …)`, `auth.svelte.test.ts:17`). LOW 1 : la phrase prescrivant `auth.svelte.test.ts` mêlait l'exception (même utilisateur) au milieu de l'énumération et ne disait pas l'ordre du cas « autre utilisateur » ; réécrite. LOW 2 : le commentaire `auth.svelte.test.ts:289` (« dépend de `BroadcastChannel`, que jsdom ne garantit pas ») deviendrait faux avec le test de diffusion ; sa mise à jour est prescrite (commentaire seul). Valeurs greppées : `login()`, `userId`, `viderCachesDeSociete`, `aucun autre effet`, `quatre sites`, `M12`, `BroadcastChannel`. Copies hors de la fiche : aucune. Statut : **`ready-for-dev`** (rien au-dessus de LOW).
- 2026-12-17 — Coordinateur : la correction du cache des taux (C-2-4, `viderCachesDeSociete()`) porte l'issue #2166 ; commits `refs #2166`. Aucun autre changement.
- 2026-12-19 — **Développement** (`bmad-dev-story`, non interactif) : T0 à T9 faits (Dev Agent Record). Commits
  `d46b4aa9a` (client, magasin, validation, proposition, libellés, catalogues), `7b8483c06` (activité des codes,
  sélecteur, caches vidés à chaque changement d'identité, #2166), `ec94be4fd` (section), `c3ae8f2bc` (manuel),
  `2997fa46b` (E2E), `0bf413373` et `e33f0580e` (corrections relevées par la recette E2E et les gardes i18n). Gates :
  nextest 9209/9209 (à `0bf413373`), `textes_coherents` 69/69 et front complet 9448/9448 et E2E partiel 13/13 au
  dernier commit de code `e33f0580e`. Choix C-2-22 à C-2-30. Statut **`review`**.
- 2026-12-19 — **Revue de code P1** (passe complète, modèle B ; rapport hors dépôt `86-2-review-p1.md`). Décompte :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW**. Prémisses relues au code avant correction (`VatActivitiesSection.svelte:699`
  cellule de détail sans `whitespace-normal`, `table-cell.svelte:13` `whitespace-nowrap` par défaut ; `:472` deux
  instructions collées). **Corrigés** : MEDIUM-1 — la cellule de détail, puis la méthode, la référence, les avertissements
  et les actions du sous-tableau des taux passent à la ligne, la liste de la méthode tient dans sa colonne (captures 09 et
  11 refaites et relues ; deux assertions Vitest sur les classes) ; L1 ligne reformatée ; L2 « Fermer » sur la proposition
  vide (VO2) ; L3 focus au champ fautif après un refus de validation de l'activité et du taux (FO3, trois tests) ; L4 case
  « Afficher les activités inactives » et signal des activités non chargées au manuel ; L6 signal « activités non
  chargées » sous le sélecteur et dans `VatCodeLabel` (magasin : `enEchec()`, deux tests ; deux clés neuves aux quatre
  locales, `sitesTotal` 5469 → 5471) ; L7 écart TA9/BO5 inscrit à C-2-21. **Laissés, sur décision du coordinateur** : L4
  « (issue à venir) » (numéro à la PR) ; L5 `?activity=&year=` lu au montage (à contrôler par 86-5b). Rien renvoyé en
  issue. Tests vus rouges avant les correctifs (7 échecs). Valeurs grepées : `whitespace-nowrap` du composant,
  `vat-activities-proposal-cancel` (spec E2E : seul le panneau non vide l'emploie). Gates : `cargo fmt --check` vert ;
  nextest `binary(textes_coherents) | package(kesh-i18n)` 112/112 (à `d9a347837`, catalogues inchangés depuis) ; front
  complet 9455/9455, check 0 erreur, build vert (à `3b6149907`) ; E2E partiel 13/13 (à `3b6149907`, second passage : le
  premier, 2 échecs sur la connexion `/login` hors délai, sans rapport, relancé une fois). Clippy non relancé (aucun
  fichier Rust touché).
- 2026-12-20 — **Revue de code P2** (passe ciblée sur la remédiation P1, modèle A ; rapport hors dépôt
  `86-2-review-p2.md`). Décompte : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW**, tous du périmètre, tous corrigés ; prémisses
  relues (`VatActivitiesSection.svelte:647` cellule du libellé en `whitespace-nowrap` hérité ; `VatCodeSelect.svelte:336`
  signal sans test de l'activité manquante ; `:271` `describedBy` sans le signal ; `catch` d'`enregistrerActivite` sans
  focus). **Corrigés** : MEDIUM-1 — la cellule du libellé passe à la ligne (assertion Vitest) ; une capture d'un libellé
  de 128 caractères (`86-2-18-libelle-long`) et une assertion E2E neuve (le tableau des activités ne défile pas
  horizontalement) ont révélé que le sous-tableau des taux forçait encore la largeur : largeurs minimales réduites
  (méthode `min-w-32`, avertissements sans minimum). Copies grepées (`whitespace-nowrap` hérité) : restent le numéro,
  l'état, l'année, le taux, « taux propre » et la date, valeurs courtes. L1 signal du sélecteur seulement si une activité
  d'un code manque, et l'échec posé par la seule dernière lecture du magasin (deux tests) ; L2 signal relié au champ
  (`aria-describedby`) ; L3 focus au numéro après `VAT_ACTIVITY_DUPLICATE`, test de l'année ; L4 tests des classes de la
  P1 (méthode, actions, liste du panneau) ; L5 colonne *Méthode* et liste du panneau élargies ; L6 marque « (activité
  non chargée) » au manuel. Tests vus rouges avant les correctifs : 6 (deux tests neufs passaient déjà, sur un
  comportement existant : focus à l'année, `w-full` de la liste). Gates à `5ac303c15` : front complet 9462/9462, check
  0 erreur, build vert ; E2E partiel 13/13. Aucun catalogue ni fichier Rust touché.
- 2026-12-20 — **Revue de code P3** (passe ciblée, modèle B ; rapport hors dépôt `86-2-review-p3.md`). Décompte :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, corrigés en un lot : L1 `break-words` sur la cellule du libellé (un libellé de
  128 caractères sans espace), assertion Vitest ; L2 le manuel nomme aussi la fiche d'une facture fournisseur et les
  règlements d'une facture parmi les lieux de la marque « (activité non chargée) » (grep des appelants de
  `VatCodeLabel`) ; L3 l'assertion E2E « pas de défilement horizontal » vue rouge par mutation (cellule du libellé sans
  `whitespace-normal`, contrôle de vue neutralisé le temps du passage : « Expected <= 831, Received 1236 », journal
  `e862/e2e-mutation-p3b/`), mutation retirée ; L4 la même assertion couvre le conteneur du sous-tableau des taux.
  Statut laissé en `review` (L1 touche la production : une passe ciblée suit). Gates : au commit de ce lot (ci-dessous).
- 2026-12-20 — **Pause (redémarrage du serveur, consigne du coordinateur)**. Commité : `9ad3a4849` (lot P3, dernier
  commit de code). Gates de ce commit : front complet vert (`e862/review-p3/` : check, lint i18n, Vitest, build rc=0) ;
  E2E partiel `e2e-review-p3` 9 passés, 1 échec (`vat-codes.spec.ts:226`, page `/settings/vat-codes` non affichée à
  temps, sans rapport avec le lot), 3 non joués ; relance (avec `binary(textes_coherents)`, le manuel ayant changé)
  arrêtée avant son départ, en attente de place : **à relancer** (commande dans `done/86-2-pause.md`).
- 2026-12-20 — **Reprise après le redémarrage** : gates de la revue de code P3 relancés à `9ad3a4849` (bases `kesh_e862*`
  recréées par les scripts). `binary(textes_coherents)` **69/69** ; E2E partiel `e2e-review-p3b` (cinq specs, port 3864)
  **13/13** — `vat-codes.spec.ts:226`, en échec au premier passage, est vert. Avec le front complet vert du même commit
  (`review-p3/`), les gates du lot P3 sont verts. Statut **`review`** (une passe ciblée suit : L1 touche la production).
- 2026-12-20 — **Revue de code P4** (passe ciblée sur le lot P3, modèle A ; rapport hors dépôt `86-2-review-p4.md`).
  Décompte : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous du périmètre, corrigés en un lot. Annotation de l'entrée P3 :
  « libellé coupé même sans espace » n'était pas vrai — `break-words` (`overflow-wrap: break-word`) n'entre pas dans la
  largeur minimale d'une colonne de tableau. **M1** : `wrap-anywhere` remplace `break-words` sur la cellule du libellé
  (forme de `VatReturnDocumentsPanel.svelte:282`), assertion Vitest adaptée ; l'E2E emploie désormais un libellé de 128
  caractères dont 119 sans espace ; vu rouge par mutation (retour à `break-words`, contrôle de vue neutralisé le temps du
  passage) : « Expected <= 831, Received 1319 » (`e862/e2e-mutation-p4a/`). **L1** : même remède à la cellule
  « Référence » du sous-tableau (64 caractères), test Vitest neuf. **L2** : l'assertion du sous-tableau, mutée (sous-tableau
  forcé à 1400 px, assertion du tableau externe neutralisée), est **restée verte** (`e2e-mutation-p4b/`) : un sous-tableau
  trop large élargit le tableau qui le contient au lieu de défiler. Elle est réécrite (bord droit du sous-tableau dans la
  carte de la section) et vue rouge sous la même mutation : « Expected <= 1185, Received 1745 » (`e2e-mutation-p4c/`).
  Mutations retirées (grep `MUTATION`, `w-[1400px]`, `break-words` : seul reste l'assertion négative du test).
  Gates à `85c3ebb5d` : front complet 9463/9463, check 0 erreur, lint i18n et build verts (`review-p4/`) ; E2E partiel
  (cinq specs, port 3864) **13/13** (`e2e-review-p4/`) ; capture `86-2-18-libelle-long` relue (le libellé sans espace se
  coupe, tout tient dans la carte). Aucun test Rust, catalogue ni manuel touché. Statut **`review`**.
