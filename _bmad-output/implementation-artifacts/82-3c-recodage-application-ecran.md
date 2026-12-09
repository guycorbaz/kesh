# Story 82-3c : Recodage — l'écran « Recoder la TVA des écritures »

Status: done

<!-- Fille de `82-3-recodage-defauts-application.md` (mère `split`, 2026-12-05, choix C-82-3-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `e23b2671d`. Les lignes citées valent à `e23b2671d` pour la branche de l'epic et à `816e77980` pour
     `epic/tva-8-gels` ; elles se relisent à T0. Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principe 6), § 7.2, § 8 (points 2 et 4), § 11 (risque 8 : « un aperçu avant d'appliquer »), § 12
ligne TVA-2.3. **Branche** : `story/82-3c-recodage-application-ecran`, partie de `epic/82-saisie-recodage`. **Issues** :
aucune. **Migration** : **aucune**. **Type** : écran neuf, aucun changement de l'API (les routes sont celles de 82-3b).

**Modules touchés (crates Rust et paquets npm) : deux** — `frontend` (page, feature, tests), `kesh-i18n` (textes, quatre
locales). Pas de découpage.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; écarts au Change Log avant la première ligne.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-3b** (serveur du recodage) | tout | `GET /api/v1/vat-recoding/lines` (paramètres `from`, `to` **exigés**, `accountIds`, `cursor`, `limit` ; réponse `firstAssessedYear`, `totals`, `entries[]` avec toutes les lignes, `candidate`, `lineOrder`, `proposal { vatCodeId, source, group | reason }` (**sept** raisons : `NO_DEFAULT`, `NOT_ASSESSED`, `DEFAULT_NOT_VALID` par ligne ; `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `VAT_LINE_TO_PAIR`, `ENTRY_PARTLY_CODED` d'écriture, portées par chacune de ses candidates), `vatAttributes` (forme `GestureVerdictResponse` : `verdict`, `cause { code, label, details }`), `fxRevaluation`, `check { warnings | refusal { code, line, group, reason? } }` (`line` = `lineOrder` 1-based dans l'écriture ; `reason` ∈ `not_registered` \| `year_not_set`, au refus de rang 3 seulement) — **codes et rangs, jamais une phrase** —, `reversesEntryId` / `reversesEntryNumber`, `reversedByEntryId` / `reversedByEntryNumber`, `nextCursor` ; page bornée à 5000 lignes, `MAX_RECODING_PAGE_LINES`) et `POST /api/v1/vat-recoding/apply` (`entries[{ entryId, version, lines[{ lineId, vatCodeId }] }]`, `acknowledgeClosedPeriods`, réponse `{ accepted, failed }` où `failed[]` porte `errorCode` et `details` **sans message** (C-82-3b-14), dans l'**ensemble clos** de son AC-4, bornes 200 écritures / 1000 lignes) — AC-1 à AC-5 de sa fiche ; quatre codes `VAT_RECODING_*` (`BEFORE_FIRST_YEAR`, `LINE_ALREADY_CODED`, `RECEIVED_MODE`, `NET_RATE_VAT_LINE`) au tableau de la § 10 de `docs/api-external.md`, **classés à `AUTRES_CODES_VAT` de la garde de 81-5a par 82-3b elle-même** (82-3b AC-5, C-82-3b-19 ; décision C-82-0-8 de l'orchestrateur : aucune fusion ne laisse une garde rouge) — 82-3c ne touche ni ce tableau ni cette liste *(validation P4)* | fiche **`ready-for-dev`**, non fusionnée *(relu à la validation PA1)* |
| **81-1b** (écran des codes) | tout | feature `frontend/src/lib/features/vat-codes/` : `listVatCodes(date?)` (`vat-codes.api.ts:29`), `codeLabel(c: { label: string })` (`vat-codes-labels.ts:85`), `VatCodeResponse` (`label`, `methods`, `active`) | **fusionnée** |
| **81-1c** (codes lisibles) | tout | jeu suisse aux codes lisibles (`TVA`, `IPM`, `IPI`…, `JEU_SUISSE`, `crates/kesh-core/src/accounting/vat_codes.rs:431`), `jurisdiction`, `GET /vat-codes?date=` et `atDate` (taux et chiffre à la date) ; les anciens noms (`VN`, `400N`…) n'existent plus | **fusionnée** |
| **81-1d** (sélecteur de code) | tout | `VatCodeSelect.svelte` (`frontend/src/lib/features/vat-codes/`, props `:39-66`, `data-testid` `:261`), `libelleOption` (`vat-code-select.ts:162`), `texteDeValeur` (`:264`), chargeur daté `CodesALaDate` (`vat-codes-at-date.svelte.ts:39`) — **le sélecteur de code de l'aperçu** (AC-3) | **fusionnée** |
| **88-2** (le plus strict l'emporte) | causes des gels | `freezeCauseLabel(cause: FreezeCause)` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17` sur `epic/tva-8-gels`) et `FreezeCause`, `GestureVerdict` de `journal-entries.types.ts` (`:180`, `:199`) : **six** causes (`FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `VAT_RETURN_FILED`, `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`, `ACCOUNT_FROZEN_AMOUNTS`), une phrase par cause (« L’exercice { $name } est clôturé. »…) ; la cause d'un verdict s'affiche par **cette** fonction, non par une seconde table | **fusionnée** dans `epic/82-saisie-recodage` (`61fce3404`) ; `edit-permission-messages.ts:17`, `journal-entries.types.ts:180`, `:199` relus sur la branche de l'epic *(validation PA1)* |
| **81-5a** (formulaire codé) | avertissements, comptes de TVA | `vat-entry-warnings.ts` (table close des avertissements de 81-4b, un gabarit `journal-entries-vat-warning-`) ; `isVatAccountRole(role)` de `vat-lines.ts` (AC-4 de sa fiche ; **déjà au code** de la branche, `frontend/src/lib/features/journal-entries/vat-lines.ts:27`, *validation PA1*). ⚠️ **Elle n'offre PAS** de table de messages de refus : ses refus (`vat-refusals.ts`, `isVatRefusalCode`) s'affichent avec le **message du serveur** (AC-8 de sa fiche) ; or `check.refusal` et `failed[]` de 82-3b ne portent pas de message. Elle impose enfin une garde sur le tableau des codes `VAT_*` de `docs/api-external.md`, que 82-3b tient verte pour ses quatre codes (AC-8) | fiche **`drafted`** |
| **82-2** (geste) et sa fille serveur **82-2a** | refus d'accusé | traduction côté client de `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)` et patron du dialogue d'accusé (`ProjectReassignDialog.svelte`, `send(acknowledge)`, `frontend/src/lib/features/projects/ProjectReassignDialog.svelte:75`). 82-2 ne promet **aucun composant d'accusé partagé** (son AC-11 ne fait que renvoyer au patron) ; si son écran est détaché en `82-2b`, T0 relit ce que la fille livre et réemploie un composant seulement s'il existe | 82-2a **fusionnée** (`24b61c6ce`) ; 82-2b fiche **`ready-for-dev`** *(validation PA1)* |
| **82-3a** (défauts des comptes) | lien seulement | la page `/accounts/vat-defaults`, vers laquelle l'écran renvoie quand la liste est vide faute de défauts | fiche **`ready-for-dev`** *(validation PA1)* ; si absente, le lien vise le plan comptable |

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux un écran où **choisir une période et des
comptes**, **voir écriture par écriture** les lignes sans code avec le code proposé et ce qui empêcherait de les recoder,
**corriger le code** d'une ligne, **sélectionner** ce que j'applique (une écriture et sa contre-passation ensemble), et
**appliquer par lots** avec un compte rendu, afin de **recoder mes écritures passées en sachant exactement ce qui change**.

## Contexte

- Le serveur (82-3b) liste, propose, juge à blanc et applique ; l'écran **n'ajoute aucune règle** : il montre la
  proposition et les verdicts du serveur, laisse choisir, envoie le choix et rend le compte rendu. Le serveur rejuge
  tout à l'application (« l'écran conseille, le serveur tranche »).
- **Générique** : méthode (effective, TDFN, taux forfaitaire), assujettissement par date et périodicité se règlent **par
  année** ; l'écran n'en applique aucune règle. Ce qu'elles changent lui arrive par `proposal` (code proposé ou `reason`
  `NOT_ASSESSED` / `DEFAULT_NOT_VALID`, ou une raison d'écriture) et par `check`. Le sélecteur de 81-1d reçoit seulement
  la **méthode de l'année** de l'écriture, lue dans `getVatSettings()` (`years[].method`), pour n'offrir que les codes
  actifs valides pour elle — le filtre propre du sélecteur (`optionsDuSelecteur`, `vat-code-select.ts:109`), non
  une règle de l'écran ; année non réglée ou lecture en échec : `method` `null`, et le serveur refuse un code non valide
  (AC-3, C-82-3c-15 ; *validation PA1*). Le mode « reçu » et les
  comptes différés (conception § 1.5) relèvent d'epics suivants : **l'écran n'en recode rien**, mais il **dit** les raisons
  que le serveur rend pour eux — `RECEIVED_MODE` (année en contre-prestations reçues) et `NET_RATE_VAT_LINE` (année en TDFN
  ou au taux forfaitaire, écriture portant une ligne de TVA) — et n'offre alors **aucun sélecteur** (l'application les
  refuse, `VAT_RECODING_RECEIVED_MODE`, `VAT_RECODING_NET_RATE_VAT_LINE` ; AC-3).
- **Ce que la liste montre pour une ligne non recodable** (C-82-3c-3) : l'écriture reste affichée, **grisée**, ses cases
  désactivées, avec sa **cause** — exercice clos, exercice postérieur clos, compte gelé complètement (numéro et borne),
  écriture de réévaluation de change —, ou ligne sans proposition (« compte sans code par défaut », « date hors
  assujettissement », « défaut non valide pour la méthode de l'année ») — cette dernière restant **codable à la main**
  par le sélecteur. Une écriture dont le **contrôle à blanc** refuse la proposition n'est pas gelée : elle se corrige
  (C-82-3c-6). Une écriture d'une **période verrouillée** est sélectionnable par un Administrateur, avec l'accusé ; un
  Comptable la voit avec la phrase « seul un Administrateur peut recoder une écriture d'une période verrouillée » et ses
  cases désactivées.

## Acceptance Criteria

**AC-1 — Où.** Composant d'écran `frontend/src/lib/features/vat-recoding/VatRecodingScreen.svelte` (patron
`VatSettingsScreen.svelte`) monté par la page `frontend/src/routes/(app)/journal-entries/vat-recoding/+page.svelte`, qui
pose seule son `<svelte:head><title>` (garde `titres-d-onglet.test.ts`, qui parcourt `routes/(app)`) ; un `+page.ts`
**neuf** (la page voisine `journal-entries/conversion` n'en a pas) renvoie à `/journal-entries` quiconque n'est ni
`Admin` ni `Comptable`, patron `settings/vat-rates/+page.ts` — défense en profondeur, le serveur refusant en `403`.
Bouton « Recoder la TVA » dans l'en-tête de la liste des écritures (`frontend/src/routes/(app)/journal-entries/+page.svelte`,
bloc `{#if mode === 'list'}` :404-417, à côté de « Conversion de devises » (:406-411) et de « Nouvelle écriture » (:412-415)),
visible pour l'Administrateur et le Comptable (`canEnterEntries`, `:76`) **et** quand la société a au moins une année de
TVA réglée : `getVatSettings()` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:29`, lisible par tous les
rôles, `crates/kesh-api/src/lib.rs:1395`) lu au chargement de la liste **seulement quand `canEnterEntries`** (aucun appel pour la Consultation — *validation P4*), `years.length > 0` ; un échec de lecture **masque** le bouton sans
bloquer la liste (le test `journal-entries-list-page.test.ts` gagne la lecture, ses doubles à jour). Un lien « Recoder la
TVA des écritures » depuis *Paramètres → TVA* (`VatSettingsScreen.svelte`, dans la section « Années » :430-491, après le tableau, visible quand
`years.length > 0`). Feature neuve `frontend/src/lib/features/vat-recoding/` (client, types, fonctions pures, composants).

**AC-1 bis — Une coque à onglets et des pièces détachées, pour 82-4b** *(validation P2 ; contrat C-82-4b-2 de la fiche
82-4b, C-82-3c-9)*. `VatRecodingScreen.svelte` est une **coque** qui tient la **période** (une valeur partagée), le
**dialogue d'accusé** et le **compte rendu**, et rend l'onglet choisi ; l'onglet de cette story, « Lignes sans code »,
vit dans `VatRecodingLinesTab.svelte`. La coque lit l'onglet dans l'URL (`?vue=lignes`, valeur par défaut ; une valeur
inconnue retombe sur `lignes` ; changement d'onglet par `goto` sans `replaceState`) et porte le **patron ARIA des
onglets** (`role="tablist"`, `role="tab"` avec `aria-selected` et `aria-controls`, `role="tabpanel"` étiqueté par son
onglet, un seul onglet dans l'ordre de tabulation, flèches gauche et droite) ; la liste des onglets est une table de la
coque, et la barre d'onglets ne s'affiche **qu'à partir de deux onglets** (avec le seul onglet de cette story, aucune barre :
82-4b y ajoute le sien). Pièces détachées, sous ces noms, dans la feature : `VatRecodingPeriodFilter.svelte` (période,
bouton de borne, message `firstAssessedYear: null` ; AC-2 ; la liste des comptes reste propre à l'onglet) ;
`VatRecodingPager.svelte` (pile de curseurs, 50 / 100 / 200, confirmation de changement de page ; AC-7) ;
`VatRecodingAcknowledgeDialog.svelte` (AC-5) ; `VatRecodingReport.svelte` (compte rendu générique sur l'élément : acceptés,
refusés avec `motifRefus`, avertissements, paire recodée d'un seul côté, rejeu, erreur globale, réponse perdue ; AC-6 ; **ses libellés (« écritures recodées », « refusées », paire, rejeu) sont des paramètres**, pour que 82-4b y mette « appariées » sans seconde copie ; et **la coque vide les résultats (compte rendu, page) de l'autre onglet après toute application, dans les deux sens** — un onglet ne montre jamais des lignes que l'autre vient de changer) ;
**`CodesParDate`** (`vat-recoding-codes.svelte.ts`, *validation PA1*) : la table des chargeurs `CodesALaDate` de 81-1d
**par date d'écriture**, tenue par la **coque** et partagée par les onglets (82-4b la réemploie pour ses libellés de code,
son AC-3) — `pour(date): CodesALaDate` crée le chargeur d'une date à sa première demande et appelle `charger(date)`,
puis rend toujours le même (table **non réactive**, un `Map` ordinaire : `pour` s'appelle depuis le script ou un `$derived`, jamais sous une écriture d'état réactif ; le chargeur lit son état sous `untrack`, `vat-codes-at-date.svelte.ts:26`, `:56`) ; aucune autre lecture du catalogue dans la feature ; la table vit autant que l'écran (une
page déjà vue ne relit rien ; la session porte la société, AC-11) ; la coque lit aussi **une fois** `getVatSettings()`
et expose `methodeALaDate(date): VatMethod | null` (`years[].method` de l'année civile de la date, `null` sans année réglée ou
en échec de lecture ; AC-3, C-82-3c-15) et `reglagesLus: boolean` (vrai dès que la lecture a abouti **ou échoué** : tant qu'elle est en vol,
`null` voudrait dire « pas encore », non « aucune méthode » ; AC-3) ;
dans `vat-recoding.ts`, `decouperEnLots(elements, { cle, nbLignes, partenaire })` générique sur l'élément (AC-4), que
`corpsApplication` appelle ; `etatEcriture` sur le type structurel `EcritureJugee` (AC-3). Les tests de cette story
portent sur ces pièces ; 82-4b les réemploie sans retouche d'assertion.

**AC-2 — Les filtres.**
- **Période** (du / au, **deux exigés**, `<input type="date">` avec `saisieDeFiltre` / `sortieDeFiltre`,
  `frontend/src/lib/shared/utils/date-filtre.ts:34`, `:44` : aucune date incomplète ne part ; affichage des dates en forme
  suisse). **Défaut : l'année civile en cours** (`todayInZurich`, `frontend/src/lib/shared/utils/local-date.ts:37`) —
  l'écran ne connaît pas `firstAssessedYear` avant la première réponse et **ne le recalcule pas** (règle du serveur ;
  C-82-3c-6). Aucun appel avant « Afficher ».
- **Comptes** : liste à cases avec champ de recherche (nom ou numéro), tirée de `fetchAccounts(true)`
  (`frontend/src/lib/features/accounts/accounts.api.ts:13` ; les comptes archivés **compris**, marqués « archivé » :
  82-3b les inclut dans sa sélection par défaut et le recodage historique en a), **imputables (`postable`) et hors rôle de TVA** (`isVatAccountRole` de 81-5a : le serveur refuse ces comptes en `400`) ;
  **200 au plus** (borne de `accountIds`, 82-3b : au-delà, les cases se désactivent avec la phrase de la borne) ; **aucun coché**
  = « les comptes qui portent un code par défaut » (libellé du champ).
- **« Afficher »** : première page ; un seul appel en vol (bouton désactivé pendant l'appel).
- **Borne** : `from` antérieur à la première année assujettie réglée → **`400 VAT_RECODING_BEFORE_FIRST_YEAR`** (et non
  `VALIDATION_ERROR` : 82-3b P3, C-82-3b-18), reconnu par son **`code`**, `details.firstAssessedYear` (un entier à la
  lecture) affiché sous le champ, avec un bouton « Commencer au 1er janvier <année> » qui y pose la date (dates suisses) ;
  si `to` est antérieure à cette date, le bouton pose aussi `to` au 31 décembre de la même année (sans quoi le serveur
  refuse `from > to`, `400 VALIDATION_ERROR` nommant `to`). **Tout autre `400`** (`VALIDATION_ERROR` : `from > to`,
  `accountIds`, `cursor`) s'affiche par le **message du serveur** (`errorMessageOf`,
  `frontend/src/lib/shared/utils/error-message.ts:59`), dans une région d'alerte sous le formulaire.
  `firstAssessedYear: null` (réponse `200` vide : **aucune année réglée n'est couverte par une inscription** à la TVA —
  qu'aucune année ne soit réglée, ou que les années réglées ne le soient que pour une société non inscrite à leurs dates,
  `premiere_annee_assujettie_reglee`, 82-3b AC-1) → message « Aucune année de TVA réglée n'est couverte par une
  inscription : le recodage ne s'applique qu'aux périodes où la société est assujettie », avec un lien vers
  *Paramètres → TVA* (années **et** inscriptions), rien d'autre — jamais « réglez d'abord une année », faux quand des
  années sont réglées *(validation P3)*.
- **Total du filtre** (`totals.linesWithoutCode`) : « 1834 lignes sans code dans cette période ». Liste vide faute de défaut
  → lien « Proposer les codes par défaut des comptes » (82-3a).

**AC-3 — L'aperçu, écriture par écriture.** Pour chaque écriture de la page : date (forme suisse, `formatSwissDate`,
`frontend/src/lib/shared/utils/swiss-date.ts:67`), numéro (**`EntryLink`**, `frontend/src/lib/shared/navigation/EntryLink.svelte`,
`newTab`, non un lien refait), journal, libellé, et **toutes ses lignes** (compte, débit, crédit, code actuel par
`libelleOption` de 81-1d, `vat-code-select.ts:162`, « nom clair, taux à la date (CODE · chiffre) », lu dans la liste du
chargeur de la date de l'écriture ; `#<id>` tant que cette liste n'est pas reçue ou si le code en est absent, patron de
`texteDeValeur` `:264` — *validation PA1*) ; pour les
candidates : le **sélecteur partagé de 81-1d** *(adaptation à 81-1d, C-82-3c-14)* — `VatCodeSelect`
(`VatCodeSelect.svelte:39-66`), **aucune liste déroulante ni fonction de libellé propre à l'écran** —, avec `idPrefix` =
`vat-recoding-<lineId>` (champ `vat-recoding-<lineId>-vat-code`), `label` = le nom accessible du sélecteur (ci-dessous,
*Accessibilité*), `codes` = la liste du chargeur **de la date de l'écriture** (`CodesParDate.pour(entryDate)`, AC-1 bis ;
C-82-3c-14), `accountType` = type du compte de la ligne (lu par `accountId` dans la liste **entière** de
`fetchAccounts(true)`, non dans la liste filtrée de l'AC-2 ; `null` si le compte n'y est pas), `method` =
`methodeALaDate(entryDate)` de la coque (AC-1 bis ; `null` sans année réglée ou en échec de lecture : le sélecteur offre
alors toutes les méthodes et le serveur refuse un code non valide ; C-82-3c-15), `kind` = `'outside'` pour une ligne de
raison `NOT_ASSESSED` (date hors assujettissement : les codes hors champ en tête, les autres sous « Autres codes… » ; le
serveur refuse un code qui exige l'assujettissement, `VAT_CODE_NOT_REGISTERED`), `null` sinon, `stored` = `null` (une
candidate est sans code), `jurisdiction` = `null`, `accountDefault` = `defaultVatCodeId` du compte de la ligne
(« (défaut du compte) » après un choix égal), et
`value` = le **code effectif** de la ligne (ci-dessous), avec `provenance` = `proposal.source` tant que l'utilisateur n'a
rien choisi (`account` → « Selon compte : … », `equivalence` → « Selon compte, équivalent pour la méthode : … » :
**le texte du sélecteur dit la source**, sans colonne ni clé propre à l'écran), `null` dès qu'il a choisi.
**Le choix d'une ligne a trois états** *(validation PA1, C-82-3c-16)* : *aucun choix* (code effectif = `proposal.vatCodeId`,
`null` sans proposition, « Aucune »), *« Aucune » choisie* (code effectif `null`, la proposition n'est plus montrée ; le choix tenu par l'écran est une table `ligne → identifiant | null`, une ligne absente de la table étant « aucun choix » : `null` et absence ne se confondent jamais) et
*un code choisi* (code effectif = ce code) ; `onchoose(id)` pose le choix (un identifiant ou `null`), jamais en le
confondant avec l'absence de choix. **Chargement** *(validation PA1)* : tant que le chargeur de la date n'est pas
`loaded`, **ou que `reglagesLus` est faux**, les sélecteurs de ses écritures sont `disabled`, avec en `hint` « Chargement des codes… », et leurs cases
désactivées (une proposition ne se confirme pas sans son libellé) ; en `error`, le `hint` dit l'échec et un bouton
« Réessayer », **un par écriture** sous son sélecteur (nom accessible propre à l'écriture), appelle `recharger()` du chargeur de sa date ; un `dernierEchec` sous une liste reçue ne désactive rien. Et une case,
**activable seulement quand le code effectif n'est pas `null`**. **La case est décochée au départ** : un code n'est
posé que sur confirmation de l'utilisateur (§ *Un appariement automatique propose, il ne crée jamais*) ; « Tout
sélectionner » est le geste de confirmation en bloc (AC-4). **États** (une fonction pure `etatEcriture(entry: EcritureJugee, role,
choix?)` de `vat-recoding.ts`, testée seule, **seule source** de la désactivation ; `EcritureJugee` = type structurel commun
aux projections de 82-3b et de 82-4a — `entryId`, `version`, `vatAttributes`, `fxRevaluation`, `check`,
`reversesEntryId`, `reversedByEntryId` —, sans `candidate` ni `proposal` ; `choix` **facultatif** (la table `ligne → identifiant | null` du choix, AC-3) : absent, un refus à
blanc ne se libère jamais (C-82-3c-9) ; `role` = `Admin` | `Comptable` ; tous les
utilisateurs de l'écran sont en session web). **Précédence, dans cet ordre** :
1. `refused` — `fxRevaluation`, ou `vatAttributes.verdict === 'refused'` → grisée, cases et sélecteurs désactivés ; cause :
   pour un gel, `freezeCauseLabel(vatAttributes.cause)` (88-2) **telle quelle** (le nom d'exercice est porté par `cause.label` ; si T0 montre que 82-3b peut rendre `FISCAL_YEAR_CLOSED` ou `LATER_FISCAL_YEAR_CLOSED` sans nom — `Gel::FiscalYearClosed { fiscal_year_name: Option }`, `freezes.rs:177` sur `epic/tva-8-gels` —, l'écran emploie alors la ligne de repli de `motifRefus(cause.code, null)` de l'AC-6, jamais une phrase à trou *(validation P5)*) — sa phrase dit le fait (« L’exercice X est
   clôturé. », « Le compte N est gelé complètement jusqu’au … ») ; **l'écran y ajoute** une phrase de remède par une
   **table close** `remedeGel(cause.code)` (`vat-recoding.ts`, patron de `motifRefus`, un seul site de gabarit
   `vat-recoding-remedy-`) : `FISCAL_YEAR_CLOSED` → « Rouvrez l’exercice pour recoder cette écriture. » ;
   `LATER_FISCAL_YEAR_CLOSED` → « Rouvrez l’exercice postérieur pour recoder cette écriture. » ; `ACCOUNT_FROZEN_FULL` →
   « Levez le gel du compte pour la recoder. » ; `VAT_RETURN_FILED` → aucune phrase (cause inerte avant TVA-4) ; une cause
   inconnue (ou une phrase vide de `freezeCauseLabel`, bundle périmé) s'affiche par son code, jamais vide ; pour une
   réévaluation de change, la phrase propre `vat-recoding-fx-revaluation` (aucune
   cause de gel n'existe : le geste la refuse en `ENTRY_IS_FX_REVALUATION`) ;
2. `checkRefused` — `check.refusal` présent : **proposition refusée à blanc**, motif traduit par
   `motifRefus(check.refusal.code, { line: check.refusal.line, group: check.refusal.group, reason: check.refusal.reason })`
   (AC-6 ; `line` est le `lineOrder` de la ligne refusée, rapproché de `lines[].lineOrder` pour la désigner à l'écran ;
   `VAT_CODE_NOT_REGISTERED` a deux phrases selon `reason` : `not_registered` → « la société n’est pas inscrite à la TVA à
   cette date », `year_not_set` → « aucune année de TVA n’est réglée pour cette date »), avec le rang de la ligne ; la case est désactivée **tant qu'aucun code d'une ligne de l'écriture n'a été changé** au sélecteur (un choix posé dont le code effectif diffère de la proposition, « Aucune » comprise : C-82-3c-16),
   puis se libère (l'aperçu ne jugeait que la proposition : le serveur rejuge le choix, C-82-3c-6) ;
3. `needsAcknowledgement` — sélectionnable par un `Admin` (pastille « période verrouillée — à confirmer », borne
   `vatAttributes.cause.details.through` en forme suisse) ; pour un `Comptable`, désactivée avec la phrase « seul un
   Administrateur peut recoder une écriture d’une période verrouillée » ;
4. `allowed` — sélectionnable ; `check.warnings` affichés sous l'écriture par `vat-entry-warnings.ts` (81-5a), « Ligne n »
   étant le rang serveur de la ligne dans l'écriture. **Avertissement d'aperçu, sans alarme** *(validation P3, 82-3b P3
   M1)* : en méthode effective, tout code imposable proposé sur une écriture sans ligne de TVA rend `VAT_AMOUNT_DEVIATION`
   avec `found` = `"0.00"` (forme `{ code, line, group, expected, found }`, 81-4b) : c'est attendu, non une erreur de
   l'écran. Une fonction pure `avertissementApercu(w)` de `vat-recoding.ts` rend, pour ce cas (`found` nul, test sur la
   chaîne décimale, non `Number`), la phrase propre `vat-recoding-note-no-tax-line` (« Ligne n : l'écriture ne porte pas de
   ligne de TVA (attendue : X). Le code ne la crée pas : passez-la si elle est due. »), en **note** neutre (`role="note"`,
   texte atténué, ni icône ni couleur d'alerte) ; tout autre avertissement passe par `vat-entry-warnings.ts`. Le compte
   rendu (AC-6) emploie la même fonction.
- Ligne **sans proposition** : raison traduite par une **table close** `raisonSansProposition(reason)` (`vat-recoding.ts`,
  patron de `motifRefus`, un seul site de gabarit `vat-recoding-reason-`, raison inconnue → son code) sur les **sept**
  raisons de 82-3b. **Raisons de ligne** — `NO_DEFAULT` (« compte sans code par défaut », lien vers 82-3a),
  `NOT_ASSESSED`, `DEFAULT_NOT_VALID` — : case décochée, **cochée dès qu'un code est choisi** au sélecteur (`onchoose` avec
  un identifiant) ; « Aucune » au sélecteur (`onchoose(null)`) pose l'état « Aucune choisie » (code effectif `null`, AC-3) : la case
  est alors décochée **et non activable**, jusqu'à un nouveau code. **Raisons d'écriture** (dites **une fois** pour l'écriture, non par ligne) : `ENTRY_PARTLY_CODED`
  (« l’écriture porte déjà des lignes codées : choisissez le code à la main ») et `VAT_LINE_TO_PAIR` (« sa ligne de TVA se
  rattache par l’appariement » ; le lien vers l'onglet `?vue=appariement` est ajouté par 82-4b) : sélecteurs offerts, le
  serveur ne les refuse pas (82-3b AC-4, pas 3) ; `RECEIVED_MODE` (« année en contre-prestations reçues : pas encore pris en
  charge par Kesh ») et `NET_RATE_VAT_LINE` (« en TDFN ou au taux forfaitaire, une écriture ne porte pas de ligne de TVA :
  ses lignes de TVA sont à revoir dans l'écriture ») : **aucun sélecteur ni case** (l'application les refuserait),
  écriture affichée sans être grisée comme un gel. *(Validation P3 : « corrigez-la » promettait une correction que
  le `PUT` refuse pour l'écriture d'une pièce ou une contre-passation — `journal_entries.rs:1981-1983` : `IS_A_REVERSAL`,
  code de la pièce ; la phrase ne promet donc rien, et la fiche d'une écriture corrigeable reste à un clic par `EntryLink`.)* `etatEcriture` n'en dépend pas : ces raisons règlent l'offre du sélecteur, non l'état de l'écriture.
- **Paire contre-passée** : « contre-passée par n° … » / « contre-passe n° … » (`reversedByEntryNumber` /
  `reversesEntryNumber` ; identifiants `reversedByEntryId` / `reversesEntryId` pour retrouver l'autre sur la page) ;
  cocher une ligne de l'une coche **toutes les lignes candidates dont la case est activable** (AC-3) de l'autre si elle est sur la page et
  sélectionnable (décocher ne se propage pas : le compte rendu signale alors la paire recodée d'un seul côté ; une
  contre-passation ne se contre-passe jamais — refus `IS_A_REVERSAL`, `ReversalBlocker::IsAReversal` de
  `reversal_blockers` (`crates/kesh-db/src/repositories/journal_entries.rs:3038-3039`), et une écriture n'a qu'une
  contre-passation (`UNIQUE (reverses_entry_id)`, `crates/kesh-db/migrations/20260828000002_journal_entries_reversal.sql:48`)
  *(validation P4 : la ligne `:965` citée jusqu'ici est la recherche d'écriture en double, non cette règle)* : une paire, jamais
  une chaîne, `partenaire` unique de `decouperEnLots` suffit) ; si elle est hors de la page ou non
  sélectionnable, une phrase le dit (« sa contre-passation n° … est à recoder aussi ») sans bloquer (82-2, Q-82-2-3).
- Les cases d'une écriture `refused` ne se cochent jamais, même par « Tout sélectionner ».
- **Accessibilité** : l'état grisé ne repose **jamais** sur la seule couleur — la cause est du texte lié à l'écriture
  (`aria-describedby`), les contrôles portent `disabled` ; chaque case et chaque sélecteur a un nom accessible qui nomme
  l'écriture et la ligne, **distinct** pour la case (« Recoder la ligne 2 de l’écriture n° 41 ») et pour le sélecteur
  (« Code TVA de la ligne 2 de l’écriture n° 41 » ; *validation PA1* : deux contrôles d'un même nom ne se distinguent pas
  au lecteur d'écran) ; le compteur de sélection et le compte rendu sont des
  régions `aria-live="polite"`.

**AC-4 — Sélection et envoi.** « Tout sélectionner sur la page » (écritures sélectionnables, **lignes candidates dont la case est activable** :
code effectif non `null`, codes de la date chargés — AC-3) ; compteur « N lignes de M écritures sélectionnées, dont K avec avertissement » (C-82-3c-11 ; K compte les **écritures** sélectionnées dont `check.warnings` n'est pas vide, notes d'`avertissementApercu` comprises — *validation P4*) ; bouton « Recoder la sélection », **désactivé pendant tout
l'envoi** (aucun double envoi) et quand la sélection est vide. Le corps se construit par une fonction pure
`corpsApplication(selection, entries)` (`vat-recoding.ts`, testée seule) : par écriture, `entryId`, `version` **de
l'aperçu**, les lignes cochées avec leur **code effectif** (AC-3, jamais `null` : une case ne se coche pas sans code) ; **découpé** en appels de 200 écritures et 1000 lignes au plus (constantes
partagées avec le serveur par la documentation, recopiées une fois dans `vat-recoding.types.ts` avec un commentaire qui
renvoie à 82-3b), envoyés **l'un après l'autre**, **en gardant ensemble** une écriture et sa contre-passation quand elles
sont toutes deux cochées (même lot, l'une derrière l'autre ; une écriture portant au plus 500 lignes, une paire tient
toujours dans un lot de 1000 lignes). Le découpage est fait par `decouperEnLots` (AC-1 bis), générique sur l'élément
(clé d'écriture, nombre de lignes comptées, partenaire contre-passé), que `corpsApplication` appelle et que 82-4b
réemploie.
`acknowledgeClosedPeriods` : `true` seulement après la confirmation de l'AC-5. Une écriture ne part jamais si elle n'a aucune
ligne cochée. La **sélection est conservée** (corps compris) jusqu'à la fin du compte rendu.

**AC-5 — L'accusé.** Si la sélection contient une écriture `needsAcknowledgement` (`Admin`), une confirmation **avant
l'envoi** nomme le **nombre d'écritures concernées**, **la borne du verrou** (`vatAttributes.cause.details.through`, la plus
tardive des écritures concernées, en forme suisse) et **la plage de leurs dates** — l'aperçu ne porte **pas** les noms
d'exercice d'un verrou de période ; ils ne viennent que de `details.fiscalYears` d'un refus (ci-dessous). Patron du dialogue
d'accusé de 36-16a / 82-2 (`ProjectReassignDialog.svelte:75`, `send(acknowledge)` ; composant réemployé seulement s'il
existe, Dépendances). « Confirmer » envoie avec `acknowledgeClosedPeriods: true` (le booléen vaut pour tout le lot ; le
serveur ne l'applique qu'aux écritures qui l'exigent), « Annuler » n'envoie rien. **Rejeu (C-82-3c-4)** : un refus
d'élément `LINE_ATTRIBUTES_CLOSED_PERIOD` (verrou posé entre l'aperçu et l'envoi, ou accusé non donné) apparaît au compte
rendu (AC-6) avec un bouton « Confirmer et réessayer » pour **ces écritures seules** : il ouvre la même confirmation, avec
`details.fiscalYears` et `details.lockedThrough` du refus, puis renvoie **le corps conservé** de ces écritures (même
`version`, mêmes lignes, mêmes codes corrigés — la relecture de l'AC-6 ne les efface pas) avec `acknowledgeClosedPeriods:
true`. Le bouton n'existe **que** pour `LINE_ATTRIBUTES_CLOSED_PERIOD` (un `Admin`) ; `…_ADMIN_ONLY` (un Comptable) n'a
pas de rejeu, son message est celui du motif.

**AC-6 — Le compte rendu.** Après les appels : « N écritures recodées, M refusées » ; la liste des refusées avec le motif
traduit depuis `errorCode` par `motifRefus(errorCode, details)` de `vat-recoding.ts` — **table close** (code →
`[suffixe de clé, repli français]`, un seul site de gabarit `i18nMsg`, préfixe `vat-recoding-refusal-`, patron de `vat-settings-labels.ts` et de
`vat-entry-warnings.ts`) des codes que `failed[]` et `check.refusal` peuvent porter, **dont aucun message n'existe côté
client** — **l'ensemble clos des `errorCode` d'un élément de 82-3b** (AC-4 de sa fiche) : `NOT_FOUND`,
`OPTIMISTIC_LOCK_CONFLICT` (« l'écriture a changé depuis l'affichage »),
`FISCAL_YEAR_CLOSED` (`details` nul : `DbError::FiscalYearClosed` est une variante sans donnée, `crates/kesh-api/src/errors.rs:7663` sur la branche de l'epic (`:7016` sur `epic/tva-8-gels`, relu à la validation PA1) ; **ligne propre de la table**, `vat-recoding-refusal-fiscal-year-closed`, « L’exercice de cette écriture est clôturé. », sous le gabarit unique — ni `freezeCauseLabel`, qui écrirait « L’exercice  est clôturé. » sans nom, ni la clé serveur `error-fiscal-year-closed-generic`, qui ferait un second site *(validation P4)*), `LATER_FISCAL_YEAR_CLOSED` (`details { fiscalYearId, fiscalYearName }`, `errors.rs:2620-2634` sur la branche de l'epic : la phrase **délègue** à `freezeCauseLabel` par l'adaptateur `causeDeRefus(code, details): FreezeCause | null` de `vat-recoding.ts`, qui bâtit `{ code, label: null, details: { fiscalYearName } }` ; pour `ACCOUNT_FROZEN`, `details { accountId, accountNumber, level, frozenThrough, attempted }`, `account_frozen_details`, `errors.rs:2463-2477` sur la branche de l'epic, il bâtit `{ code: ACCOUNT_FROZEN_FULL ou _AMOUNTS selon level (full / amounts, `FreezeLevel::as_str`, `freezes.rs:87-92`), label: null, details: { accountNumber, through: frozenThrough } }` — les clés ne sont pas celles de `FreezeCause`, d'où l'adaptateur, testé par code. **`causeDeRefus` rend `null`** quand un champ que la phrase emploie manque ou n'est pas une chaîne non vide (`fiscalYearName` ; `accountNumber`, `frozenThrough`, `level` hors `full` / `amounts`) ou pour tout autre code : `motifRefus` emploie alors **sa ligne de table** du code — `vat-recoding-refusal-later-fiscal-year-closed` (« Un exercice postérieur clôturé reprend cette écriture. ») ou `vat-recoding-refusal-account-frozen` (« Un compte de l’écriture est gelé. ») —, de sorte qu'aucune phrase ne sort avec un trou ; aucune seconde phrase du fait quand les détails sont là *(validation P4 : la « phrase sans nom » n'était définie nulle part)*),
`ACCOUNT_FROZEN`, `ENTRY_IS_FX_REVALUATION`, `LINE_ATTRIBUTES_CLOSED_PERIOD`, `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`,
`LINE_ATTRIBUTES_UNKNOWN_LINE` (« une ligne n’appartient plus à l’écriture : rechargez la page »),
les codes de TVA de 81-4b (`VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED` — deux phrases selon
`reason`, AC-3 —, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_TAX_LINE_NOT_ALLOWED`, `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`,
`VAT_BASE_LINE_ON_VAT_ACCOUNT`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`, `VAT_GROUP_MIXED_CODES`, `VAT_TAX_LINE_WITHOUT_BASE`),
`VAT_ROLE_DEFERRED_NOT_SUPPORTED` (défense : le recodage ne pose que le rôle `base`) et les **quatre** de 82-3b
(`VAT_RECODING_BEFORE_FIRST_YEAR`, `VAT_RECODING_LINE_ALREADY_CODED`, `VAT_RECODING_RECEIVED_MODE`,
`VAT_RECODING_NET_RATE_VAT_LINE`) — `VAT_RECODING_BEFORE_FIRST_YEAR` dit l'année quand `details.firstAssessedYear` est un entier, et, quand il est **`null`** (société sans année couverte par une inscription, 82-3b P3), la phrase de l'AC-2 ; `VAT_AMOUNT_DEVIATION` à `found` nul passe par `avertissementApercu` (AC-3) — ; la liste exacte se **relit à T0** dans l'ensemble clos de 82-3b (§ 10 de
`docs/api-external.md` et doc-comment de `refus_d_element`) et la fiche 82-2a. Un code inconnu s'affiche par son code
(bundle périmé), jamais vide. Un motif de TVA porte le rang de la ligne (`details.line` dans `failed[]`, `line` dans
`check.refusal`, adaptés à la même forme par l'appelant, AC-3). La table est **une seule** : 82-4b y ajoute la ligne de
`VAT_PAIRING_NO_LONGER_MATCHES`, **sous le même gabarit** `vat-recoding-refusal-` (un seul site de gabarit : une clé du bloc `vat-recoding-pairing-` ne pourrait pas en sortir — écart signalé à 82-4b, son AC-6), sans seconde table. Le compte rendu liste aussi les avertissements des écritures recodées, signale une **paire
contre-passée recodée d'un seul côté** (« la contre-passation n° … n'a pas été recodée »), puis la page **se relit**
(depuis le curseur de **la page affichée**, non `nextCursor` ; les lignes recodées disparaissent, `totals` se met à jour).
Une erreur globale (`400`, `403`, `500`) arrête les appels restants et le dit (« les lots suivants n'ont pas été
envoyés »), avec le nombre déjà recodé. **Réponse perdue** (réseau, délai) : le lot en vol a pu être appliqué — l'écran le
dit (« le résultat de ce lot est inconnu »), **n'en renvoie aucun**, se relit, et la `version` protège un renvoi manuel.

**AC-7 — Pagination.** « Page suivante » par `nextCursor`, « Page précédente » par une **pile de curseurs** tenue par
l'écran (le curseur est opaque) ; la sélection est **par page** (changer de page la vide, après confirmation si elle n'est
pas vide) ; `limit` 50 par défaut, choix 50 / 100 / 200. Une page peut porter **moins** d'écritures que `limit` (borne de
5000 lignes par page de 82-3b) : seule `nextCursor: null` marque la dernière page.

**AC-8 — i18n et gardes.** Toutes les chaînes dans les quatre catalogues (`crates/kesh-i18n/locales/*/messages.ftl`),
préfixe `vat-recoding-`, un seul repli `i18nMsg` par clé égal à la valeur fr-CH (gardes `i18n-un-repli-par-cle.test.ts`,
`lint-i18n-ownership` — la feature porte le préfixe de son dossier, et les clés lues par le composant d'écran vivent dans
la feature, non dans la page ; **deux exceptions de dossier** : le lien de *Paramètres → TVA* (`VatSettingsScreen.svelte`) lit une clé `vat-settings-recoding-link`, et le bouton de la liste des écritures (`routes/`, hors du lint) une clé `journal-entries-vat-recoding-button` — chacune dans le catalogue, un seul repli) ; aucune fonction `*Label` qui retourne un littéral (`i18n-libelle-en-dur.test.ts`) ;
`sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la source après la fusion ; les **trois**
tables closes de `vat-recoding.ts` (`motifRefus` → `vat-recoding-refusal-`, `raisonSansProposition` →
`vat-recoding-reason-`, `remedeGel` → `vat-recoding-remedy-`) suivent les **tables des gardes de clés dynamiques** de ce
même fichier (`MOTIFS_DYNAMIQUES` `:1579`, `CARDINALITES` `:1704`, `SITES_GABARIT_ATTENDUS` `:1806`, relus à la validation PA1, une ligne par site
de gabarit de `vat-recoding.ts`) — patron de 81-5a, T0 relit les noms ; titre
d'onglet (AC-1). **Garde de 81-5a sur `docs/api-external.md`** : **rien à faire ici** *(validation P4, décision C-82-0-8
de l'orchestrateur : aucune fusion ne laisse une garde rouge)*. Les **quatre** codes `VAT_RECODING_*` du tableau de la
§ 10 sont ajoutés **et** classés à `AUTRES_CODES_VAT` par 82-3b dans la même story (82-3b AC-5, C-82-3b-19) ; la garde
est donc verte à la fusion de 82-3b, et 82-3c ne touche ni ce tableau ni cette liste. T0 vérifie seulement que les
quatre codes figurent à `AUTRES_CODES_VAT` sur la branche de l'epic ; s'ils n'y sont pas, c'est un écart de 82-3b, écrit
au Change Log et signalé à l'orchestrateur, non corrigé par cette story.

**AC-9 — Tests.**
- **Vitest** : `etatEcriture` (chaque verdict × rôle, précédence réévaluation > refus > refus à blanc > accusé, refus à blanc
  qui se libère au changement de code **et à « Aucune » choisie** sur une ligne qui avait une proposition, mais non à un choix égal à la proposition ni à « Aucune » sur une ligne sans proposition) ; `corpsApplication` (lignes cochées seules, correction de code, découpage 200 /
  1000, paire gardée ensemble, écriture sans ligne omise, accusé) ; `decouperEnLots` (élément d'essai autre qu'une écriture
  de 82-3b) ; `etatEcriture` sans `choix` (refus à blanc jamais libéré) ; `motifRefus` (chaque code de l'ensemble clos,
  `VAT_CODE_NOT_REGISTERED` sous ses deux `reason`, `check.refusal` adapté, code inconnu) ; `raisonSansProposition` (les
  sept raisons, raison inconnue) ; `remedeGel` (chaque cause, cause inconnue) ;
  `avertissementApercu` (`found` `"0.00"` → note neutre, autre écart → phrase de 81-5a) ; `causeDeRefus` (`LATER_FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN` pleins et des montants ; `null` pour des `details` absents ou incomplets et pour tout autre code) et `motifRefus` qui retombe alors sur sa ligne de table, sans trou ; `FISCAL_YEAR_CLOSED` à `details` nul par sa ligne de table ; `VAT_RECODING_BEFORE_FIRST_YEAR` à année entière et à `null` ; coque : après une application, les résultats de l'autre onglet sont vidés (dans les deux sens, avec un faux second onglet d'essai) ; `VatRecodingReport` avec d'autres libellés ;
  sélecteur de 81-1d : réglages par ligne (`codes` du chargeur de la date de l'écriture, un seul chargement par date,
  `accountType`, `accountDefault`, `provenance` de la proposition, « Selon compte : … » sans choix), `onchoose` qui coche
  et « Aucune » qui décoche, *(validation PA1)* `CodesParDate` (deux écritures de même date : un seul appel ; deux dates :
  deux appels ; page revisitée : aucun appel de plus), sélecteurs et cases désactivés tant que la date charge **ou que la lecture des réglages est en vol** (`methodeALaDate` ne rend `null` « sans méthode » qu'après `reglagesLus`), « Réessayer »
  après un échec, code actuel `#<id>` sans liste, `method` de l'année de la date (`getVatSettings` doublé ; année non
  réglée et lecture en échec → `null`), `kind` `outside` pour `NOT_ASSESSED`, choix à trois états (« Aucune » choisie ne
  remontre pas la proposition, case non activable sans code effectif, corps sans ligne à code `null`), noms accessibles
  distincts de la case et du sélecteur, pilotés par les `data-testid` du composant (`vat-recoding-<lineId>-vat-code`,
  `-option-<code>`, `-none`) — le comportement du composant n'est pas re-testé (81-1d le couvre) ; **codes de test tirés
  de la fixture `jeu-suisse.test-helper.ts` de 81-1d ou d'une fixture propre, retrouvés par genre et catégorie, jamais
  par un ancien nom (`VN`, `400N`…)** ;
  page : coque (aucune barre d'onglets avec un seul onglet, `?vue` inconnue → `lignes`), raisons d'écriture (dites une
  fois ; aucun sélecteur pour `RECEIVED_MODE` et `NET_RATE_VAT_LINE` ; sélecteurs offerts pour `ENTRY_PARTLY_CODED` et
  `VAT_LINE_TO_PAIR`), page plus courte que `limit` avec `nextCursor`, filtres, défaut = année en cours, 400 de borne et bouton de borne, `firstAssessedYear: null`, liste vide et lien
  82-3a, `firstAssessedYear: null` avec années réglées (message de l'inscription, non « réglez d'abord »), bouton de borne qui ramène aussi `to`, autre `400` par le message du serveur, avertissement `found` nul en note, paire : cocher propage, décocher non, rendu d'une écriture de chaque état, **case décochée au départ**, paire contre-passée cochée ensemble, sélecteur,
  confirmation d'accusé, compte rendu avec refus, rejeu de l'accusé avec corps conservé, erreur globale qui arrête les lots,
  réponse perdue (aucun renvoi), double clic (un seul envoi), pagination avant/arrière, bouton absent pour la Consultation (et **aucun appel à `getVatSettings`**) et sans année réglée ; compteur de sélection (N, M, K : K compte les écritures à `check.warnings` non vide, note neutre comprise), redirection du `+page.ts`.
- **E2E partiel** (Playwright, `frontend/tests/e2e/vat-recoding.spec.ts`, sélecteurs par `data-testid`, jamais par un libellé
  traduit — garde `e2e-selecteurs-traduits.test.ts`) : société de démonstration assujettie (année réglée et inscription
  posées par l'API), défauts posés (par 82-3a ou l'API des comptes), trois écritures d'achat et une facture validée sans
  code, un exercice clos antérieur avec une écriture ; l'écran montre les propositions, l'écriture de l'exercice clos
  grisée avec sa cause ; l'utilisateur corrige un code — le code de remplacement se retrouve par l'API du catalogue
  (`GET /api/v1/vat-codes?date=`, par genre, catégorie et chiffre ; par exemple achat, chiffre 405, `rateCategory`
  `normal` : `IPI` dans le jeu de 81-1c), **jamais par un nom écrit en dur** *(adaptation à 81-1c)*, et se choisit par
  `vat-recoding-<lineId>-vat-code-option-<code>` —, recode la sélection ; la fiche d'une écriture recodée montre le code
  (colonne de 81-5a), ses montants inchangés ; la liste relue ne montre plus ces lignes. Puis période verrouillée : un
  Administrateur confirme l'accusé et recode ; un Comptable voit la phrase et les cases désactivées.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : le bouton de la liste des
  écritures, les filtres, une page d'aperçu avec chaque état (permis, à confirmer, refusé, refusé à blanc, sans proposition,
  paire, raison d'écriture sans sélecteur), le sélecteur ouvert, la confirmation d'accusé, le compte rendu avec un refus et son rejeu, le message de
  `firstAssessedYear: null` (« Aucune année de TVA réglée n'est couverte par une inscription… », AC-2) et le refus de
  borne avec son bouton — jointes au Dev Agent Record et au prompt de la revue de code.

**AC-10 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` : une sous-section
« Recoder la TVA des écritures existantes » (après celle de 82-2, « Modifier les attributs d'une écriture ») — à quoi
sert le recodage (le décompte tiré du grand livre), la borne (première année de TVA réglée), le choix des comptes, ce
que montre chaque état (table des gels, renvoi à la section des gels de l'Epic 88), la proposition qui n'est jamais posée
sans coche, corriger un code (le sélecteur n'offre que les codes valides pour la méthode de l'année ; « Aucune » retire
la ligne de l'envoi), la paire contre-passée, l'accusé de l'Administrateur et son rejeu, les lots, le compte rendu,
ce qui n'est pas recodé ici (lignes des comptes de TVA → appariement ; exercices clos → réouverture), et **chaque raison
sans proposition** avec son effet (codable à la main, ou non : années en contre-prestations reçues, écritures d'une année
en TDFN ou au taux forfaitaire qui portent une ligne de TVA), **l'avertissement « aucune ligne de TVA »** de l'aperçu (normal en méthode effective sur une écriture sans ligne de TVA : le code ne la crée pas) et le cas d'une société sans année couverte par une inscription ; deux
`\keshscreenshot` (aperçu, compte rendu) renvoyant aux captures ; renvoi depuis `plan-comptable.tex` (codes par défaut,
82-3a). PDF non commité dans la branche.

**AC-11 — Transversal.** *Audit* : aucun écrit côté client ; le serveur écrit une entrée `journal_entry.line_attributes_changed`
par écriture recodée (82-3b) — l'écran n'en ajoute pas. *RBAC* : Administrateur et Comptable ; Consultation absente (bouton,
`+page.ts`, `403` serveur) ; l'accusé reste celui de l'Administrateur connecté (une clé d'API n'est pas un utilisateur de
l'écran). *Multi-société* : l'écran ne passe aucun identifiant de société, la session le porte ; aucun cache entre sociétés.
*Registres de routes* : aucun (routes de 82-3b) ; l'inventaire des pages est la garde des titres d'onglet. *API externe,
MCP* : aucun changement (`docs/api-external.md` est tenu par 82-3b). *Migration* : aucune.

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances avant de commencer** : 82-3b fusionnée (forme exacte des réponses,
  `vat` des lignes, `check`, codes d'erreur, bornes) ; 81-1b (`codeLabel`, `listVatCodes`) ; 81-1d, fusionnée
  (`VatCodeSelect`, `libelleOption`, `CodesALaDate`) ; 81-3 (`getVatSettings`, `years[].method` ; C-82-3c-15) ; 88-2 (`freezeCauseLabel`,
  `FreezeCause`) ; 81-5a (`vat-entry-warnings.ts`, `isVatAccountRole`, les quatre `VAT_RECODING_*` déjà classés à `AUTRES_CODES_VAT` par 82-3b — AC-8, aucune retouche ici —, la fonction
  d'options de code de la cellule — sans objet depuis 81-1d : le sélecteur est `VatCodeSelect`, comme dans la cellule de
  81-5a reprise) ; 82-2 / 82-2a / 82-2b (composant
  d'accusé, codes de refus) ; lignes citées de la liste des écritures et de `VatSettingsScreen.svelte` ; la fiche 82-4b
  (C-82-4b-2 : noms des pièces qu'elle réemploie, AC-1 bis) — écart de nom ou de forme écrit au Change Log et signalé à
  l'orchestrateur. Écarts au Change Log, ligne lue citée.
- [x] **T1 — Feature** (AC-3 à AC-6) : client, types, `EcritureJugee`, `CodesParDate`, `etatEcriture`, `decouperEnLots`,
  `corpsApplication`, `motifRefus`, `raisonSansProposition`, `remedeGel` ; Vitest rouges d'abord.
- [x] **T2 — Coque, onglet, pièces détachées, page et liens** (AC-1, AC-1 bis, AC-2, AC-7) ; Vitest de page.
- [x] **T3 — i18n et gardes** (AC-8).
- [ ] **T4 — E2E partiel et captures** (AC-9) — spec écrite, **non jouée** (consigne de l'orchestrateur : aucune
  compilation Rust) ; captures sur API simulée (Dev Agent Record). *(Décochée à la revue de code P1, L9 : l'E2E
  n'a pas tourné.)*
- [x] **T5 — Manuel** (AC-10).
- [ ] **T6 — Gates** *(décochée à la revue de code P1, L9 : E2E partiel non joué ; gate frontend passé)* : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel ; `gate-ci` et E2E
  complet à la fin de l'epic. Propagation après chaque correctif : greper `vat-recoding`, `VAT_RECODING_`, `200`, `1000`
  dans la feature, la page, les catalogues et le manuel.

## Dev Notes

- **Existant** : liste des écritures `frontend/src/routes/(app)/journal-entries/+page.svelte:404-417` (boutons de l'en-tête,
  `canEnterEntries` `:76`) ; page statique voisine `journal-entries/conversion/` (sans `+page.ts`) ; `VatSettingsScreen.svelte`
  (`frontend/src/lib/features/vat-settings/`) ; `formatSwissDate` `frontend/src/lib/shared/utils/swiss-date.ts:67` ;
  `EntryLink.svelte` (`newTab`) ; `date-filtre.ts:34` ; `todayInZurich` `local-date.ts:37`.
- **Aucune règle côté client** : verdicts, propositions, groupes et contrôles viennent du serveur. L'écran ne calcule
  que l'état d'affichage (`etatEcriture`) et le corps (`corpsApplication`).
- **Une seule table des causes de gel** : `freezeCauseLabel` de 88-2. **Les motifs de refus de `failed[]` et de
  `check.refusal`** n'ont, eux, aucune table côté client avant cette story (Dépendances, 81-5a) : `motifRefus` en est la
  première ; Q-82-3c-2 est tranchée en ce sens (C-82-3b-14).
- **Ne rien envoyer d'implicite** : une ligne sans case cochée ne part pas ; *Aucun* au sélecteur décoche.
- **Volume** : une écriture peut porter 500 lignes (82-3b) : toutes sont rendues, mais les lignes non candidates d'une
  écriture de plus de 20 lignes se replient sous « Afficher les autres lignes » (contexte, pas d'action).
- **Délai du lot** *(validation P3)* : `apiClient.post` coupe à 30 s (`REQUEST_TIMEOUT_MS`, `api-client.ts:42`) et ne rejoue jamais un `POST` (`:405-420`). Un lot de 200 écritures peut dépasser ce délai sans que le serveur s'arrête : l'envoi passe `{ timeoutMs: 120_000, retry: false }` (`CallOptions`, `:75-80`), et un `TIMEOUT` ou `NETWORK_ERROR` reste traité en « réponse perdue » (AC-6).
- **Rendu d'une page** : jusqu'à 5000 lignes (50 écritures par défaut) ; à mesurer au développement avec une page pleine, `limit` par défaut abaissé si le rendu des sélecteurs est trop lent (affichage seul). *(Adaptation à 81-1d : chaque ligne candidate rend un `VatCodeSelect`, dont la liste n'est rendue qu'ouverte ; les chargements de codes sont un par date distincte de la page, C-82-3c-14 — à compter avec la mesure.)* *(Validation
  PA1 : au plus `limit` dates par page, donc jusqu'à 200 lectures lancées ensemble à `limit` 200 ; la mesure note le
  nombre d'appels et le temps jusqu'au dernier chargeur `loaded` ; au-delà d'un seuil écrit au Dev Agent Record, le repli
  « un chargeur par année » de C-82-3c-14 s'applique, écrit au Change Log.)*

### References

- Conception § 0, § 7.2, § 8, § 11 risque 8, § 12 TVA-2.3 ; fiches 82-3b (AC-2 à AC-4), 82-2 (AC-5, AC-11), 88-2 (AC-6),
  81-1b, 81-5a (AC-6, AC-8) ; mère 82-3.

## Notes de version

*Ajout.* **Écran « Recoder la TVA »** (Écritures comptables → *Recoder la TVA*) : choisissez une période et des comptes,
voyez écriture par écriture le code proposé pour chaque ligne sans code et ce qui empêche de recoder (exercice clos,
compte gelé, période verrouillée), corrigez un code, sélectionnez — une écriture et sa contre-passation ensemble — et
recodez par lots, avec un compte rendu des écritures recodées et refusées.

## Choix autonomes et questions produit

### Choix

- **C-82-3c-1** — La page vit sous *Écritures comptables* (`/journal-entries/vat-recoding`), avec un lien depuis
  *Paramètres → TVA* : le recodage agit sur les écritures et s'adresse au Comptable, alors que *Paramètres → TVA* est un
  écran d'Administrateur. Alternative : `/settings/vat/recoding`.
- **C-82-3c-2** — Sélection **par page**, lots envoyés l'un après l'autre : chaque appel est une transaction (conception
  § 11, risque 8) et l'utilisateur voit le compte rendu de ce qu'il a vu.
- **C-82-3c-3** — Les écritures non recodables restent **affichées, grisées, avec leur cause** (plutôt que masquées) :
  l'utilisateur sait pourquoi une ligne reste sans code. Pas de filtre « masquer » dans cette story.
- **C-82-3c-4** — L'accusé se confirme **avant** l'envoi quand l'aperçu l'annonce, et se rejoue pour les seules
  écritures refusées faute d'accusé, **avec le corps conservé** de l'envoi (même `version`).
- **C-82-3c-5** — Les bornes du lot sont recopiées une fois côté client, avec renvoi à 82-3b ; aucun lot ne dépasse la
  borne du serveur, qui reste la seule garde.
- **C-82-3c-6** *(validation P1)* — **Période par défaut = l'année civile en cours**, sans recalculer `firstAssessedYear`
  (règle du serveur, absente de l'écran avant la première réponse) ; le refus de borne propose la date. **Un refus à blanc
  n'est pas un gel** : l'écriture se libère dès qu'un code est changé, le serveur rejugeant le choix. Alternatives : lire
  la borne par un appel à vide (un aller-retour de plus) ; griser définitivement (l'utilisateur ne pourrait corriger qu'en
  changeant le défaut du compte). Réversible : affichage seul.
- **C-82-3c-7** *(validation P1)* — **Cases décochées au départ**, « Tout sélectionner » comme confirmation en bloc : Kesh
  propose, il ne pose rien sans geste (§ *Un appariement automatique propose*). Alternative : tout coché d'office,
  écartée (une ligne recodée par un clic distrait).
- **C-82-3c-8** *(validation P1)* — **Une table close de motifs de refus** (`motifRefus`) côté client, faute de message dans
  `failed[]` et `check.refusal` ; patron des tables closes de 81-3 / 81-5a. Réversible : si 82-3b ajoute un `message`
  traduit à ces réponses, la table se réduit aux codes de l'écran. *(Validation P2)* Confirmé : 82-3b a tranché
  Q-82-3c-2 sans message (C-82-3b-14) ; la table couvre son ensemble clos des `errorCode` et reste **unique** pour les deux
  onglets (82-4b y ajoute `VAT_PAIRING_NO_LONGER_MATCHES`).
- **C-82-3c-9** *(validation P2, contrat C-82-4b-2 de 82-4b)* — **L'écran naît en coque à onglets avec ses pièces
  détachées** (AC-1 bis) : période, accusé et compte rendu tenus par la coque ; filtre de période, pagination, dialogue
  d'accusé, compte rendu en composants ; `decouperEnLots` générique ; `etatEcriture` sur `EcritureJugee`, `choix`
  facultatif ; `?vue=` lue dès cette story ; barre d'onglets masquée tant qu'il n'y a qu'un onglet (une barre d'un seul
  onglet n'apporte rien et serait une capture de plus). Contexte : 82-4b ajoute un second onglet au même écran (C-82-4-2)
  et devait sinon extraire ces pièces à son T0, en retouchant un écran revu. Alternatives : écran monolithique et
  extraction par 82-4b (refusé : deux revues du même code) ; barre d'un seul onglet dès cette story (refusé, ci-dessus).
  Réversible : structure interne de la feature, sans effet sur l'API.

- **C-82-3c-10** *(validation P3)* — **Paire : cocher propage, décocher non.** Cocher une ligne coche toutes les lignes
  candidates à code de la partenaire (page, sélectionnable) ; décocher ne propage pas, le compte rendu signalant la paire
  recodée d'un seul côté. Alternative : propagation dans les deux sens (une décoche distraite défait l'autre côté).
  Réversible : affichage seul.
- **C-82-3c-11** *(validation P3)* — **« Tout sélectionner » prend aussi les écritures à avertissement** (le compteur dit
  combien : « dont K avec avertissement »), l'avertissement d'une écriture sans ligne de TVA étant le cas courant en
  méthode effective. Alternative : les exclure du geste en bloc (l'utilisateur ne confirme alors qu'une à une). Réversible.
- **C-82-3c-12** *(validation P3)* — **`avertissementApercu` et `causeDeRefus`** dans `vat-recoding.ts`, plutôt qu'une
  seconde ligne dans la table de 81-5a (une phrase par code) ou une table de causes neuve. Réversible : fonctions pures.
- **C-82-3c-13** *(validation P4)* — **Repli sans trou des motifs de gel au compte rendu** : `causeDeRefus` rend `null`
  dès qu'un détail employé par la phrase manque, et `motifRefus` emploie alors une ligne propre de sa table
  (`vat-recoding-refusal-later-fiscal-year-closed`, `vat-recoding-refusal-account-frozen`) ; `FISCAL_YEAR_CLOSED`, sans
  détails par construction, a toujours sa ligne propre (`vat-recoding-refusal-fiscal-year-closed`). Contexte : la phrase
  de `freezeCauseLabel` interpole le nom, le compte et la date sans garde, et la clé serveur
  `error-fiscal-year-closed-generic` aurait fait un second site de gabarit hors du préfixe de la table. Alternatives :
  réemployer `error-fiscal-year-closed-generic` (phrase longue, citant le CO, faite pour une erreur unitaire) ; laisser
  `freezeCauseLabel` écrire une phrase à trou. Réversible : textes et fonction pure.

- **C-82-3c-14** *(adaptation à 81-1c et 81-1d, 2026-12-05)* — **Le code se choisit par le sélecteur partagé de 81-1d,
  chargé à la date de chaque écriture.** Contexte : la décision de conception de 81-1c (§ 4) factorise le choix d'un code
  dans un seul composant, dont le libellé porte le taux **à la date de l'opération** ; une page couvre des écritures de
  dates diverses. Retenu : `VatCodeSelect` par ligne candidate, `codes` d'un chargeur `CodesALaDate` par date distincte de
  la page (au plus `limit` dates, 50 par défaut, un appel par date grâce à la table `CodesParDate` — *validation PA1* :
  l'adaptation l'attribuait au refus de doublon du chargeur, qui ne tient qu'une date), `method` de l'année
  (C-82-3c-15 ; `null` à l'adaptation), la proposition affichée par `provenance` (la colonne « source » et ses textes disparaissent). Alternatives :
  un seul chargeur à la date de fin de période (taux faux pour les écritures d'avant un changement de taux) ; un chargeur
  par année (moins d'appels, taux faux si une catégorie change en cours d'année) ; une liste sans date (aucun taux au
  libellé). Réversible : affichage seul ; si la mesure des Dev Notes (*Rendu d'une page*) montre trop d'appels, le
  regroupement par année est le repli, écrit au Change Log. *(Validation PA1)* Le chargeur `CodesALaDate` ne tient
  **qu'une date** à la fois (`vat-codes-at-date.svelte.ts:39-48`) : « un chargeur par date » est donc une **table de
  chargeurs** (`CodesParDate`, AC-1 bis), tenue par la coque pour que 82-4b la réemploie (son AC-3) ; c'est elle, non le
  chargeur, qui garantit un appel par date. Écart assumé avec 82-5b, qui lit la liste sans date (C-82-5-46) :
  Q-82-3c-3.
- **C-82-3c-15** *(validation PA1)* — **La méthode de l'année passe au sélecteur.** Contexte : avec `method` `null`, le
  sélecteur offrait à une année en TDFN ou au taux forfaitaire des codes que le serveur refuse ensuite
  (`VAT_CODE_NOT_VALID_FOR_METHOD`), alors que la méthode de chaque année est lisible par tous les rôles
  (`getVatSettings()`, `vat-settings.api.ts:29` ; `years[].method`, `vat-settings.types.ts:28-30`) et que 81-1d et 82-5b
  filtrent par elle. Retenu : `methodeALaDate(date)` de la coque, une lecture par écran ; `kind` `outside` pour une ligne
  `NOT_ASSESSED`. Ce n'est pas une règle de l'écran : le filtre est celui du sélecteur, et le serveur rejuge tout.
  Alternatives : `method` `null` (refus évitables) ; `GET /vat-settings/status?date=` par date (un appel de plus par
  date) ; une méthode rendue par 82-3b dans chaque écriture (changement de l'API d'une fiche voisine). Réversible :
  affichage seul.
- **C-82-3c-16** *(validation PA1)* — **Le choix d'une ligne a trois états** (aucun, « Aucune », un code) et la case ne
  s'active qu'avec un code effectif. Contexte : réduit à « choix ou proposition », « Aucune » faisait réapparaître la
  proposition (« Selon compte : … ») sur une ligne décochée, et une case recochée à la main ne disait pas quel code
  partirait. Alternatives : « Aucune » efface la ligne de la sélection sans état propre (même ambiguïté au réaffichage).
  Réversible : état d'affichage.

### Questions produit

- **Q-82-3c-1** — Faut-il un filtre « masquer les écritures non recodables » ? Proposé : non pour cette story (C-82-3c-3) ;
  à ajouter si les exercices clos encombrent la liste.
- **Q-82-3c-2** *(validation P1)* — Faut-il que 82-3b rende, dans `failed[]` et `check.refusal`, le **message traduit** du
  refus (comme la réponse d'erreur unitaire), pour qu'aucune table de motifs ne soit recopiée côté client (DRY) ? Proposé :
  oui, à arbitrer entre les fiches 82-3b et 82-3c avant leur développement ; sinon C-82-3c-8. **Tranchée** *(validation
  P2 de 82-3b, C-82-3b-14)* : aucun message dans `failed[]` ni `check.refusal` ; la table client (C-82-3c-8) est retenue.
- **Q-82-3c-3** *(validation PA1)* — Le libellé d'un code porte le taux à la date dans le recodage (82-3c, 82-4b :
  chargeurs par date) et ne le porte pas dans la revue des prestataires (82-5b, C-82-5-46 : liste lue sans date). Faut-il
  aligner les écrans ? Proposé : non — chaque fiche a pesé le nombre de lectures (une page de recodage couvre au plus
  `limit` dates, une revue de prestataire des centaines) ; le repli « un chargeur par année » reste ouvert aux deux.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (modèle A), skill `bmad-dev-story`, mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/e823c/` : `final/` (premier gate frontend, Vitest rouge —
garde des comptes en devise), `final2/` (vert), `final3/` (dernier commit de code), `captures/` et `captures.mjs`,
`manual/` (compilation du manuel hors dépôt).

### Completion Notes List

**Étape 0 (T0) — dépendances relues au code** (branche `story/82-3c-recodage-application-ecran`, partie de l'epic à
`c700434bd`) :
- 82-3b fusionnée : formes de `GET /vat-recoding/lines` et `POST /vat-recoding/apply` relues dans
  `crates/kesh-api/src/routes/vat_recoding.rs` (`RecodingEntryResponse`, `RecodingLineResponse`, `check_json`,
  `proposal_json`, `FailedRecoding`) ; bornes `MAX_RECODING_ENTRIES = 200`, `MAX_RECODING_LINES = 1000`,
  `MAX_RECODING_PAGE_LINES = 5000` (`crates/kesh-db/src/repositories/vat_recoding.rs:79`, `:81`, `:85`),
  `MAX_RECODING_ACCOUNT_IDS = 200` ; sept raisons (`kesh-core/src/accounting/vat_recoding.rs:137-143`) ; sources
  `account` / `equivalence` (`vat_lines.rs:176-177`) ; `details_d_element` (`errors.rs`) ; `400
  VAT_RECODING_BEFORE_FIRST_YEAR` de la lecture (`lire_page`, `refus_de_borne`). Conforme à la fiche.
- Les quatre `VAT_RECODING_*` figurent à `AUTRES_CODES_VAT` (`frontend/src/lib/features/journal-entries/vat-refusals.test.ts`,
  lignes « Story 82-3b ») : rien à faire (AC-8).
- 81-1d : `VatCodeSelect.svelte:39-66` (props), `data-testid` des options (`-option-<code>`, `-none`, `-others`),
  `libelleOption`, `texteDeValeur` ; `CodesALaDate` (`vat-codes-at-date.svelte.ts`). **Écart** : `recharger()` sans
  liste reçue relance à la date du jour de Zurich (`this.#enVol ?? this.date ?? todayInZurich()`), non à celle de
  l'écriture — « Réessayer » passe par `charger(date)` (`CodesParDate.reessayer`, C-82-3c-20).
- 88-2 : `freezeCauseLabel` (`edit-permission-messages.ts:17`), `FreezeCause`, `GestureVerdict`
  (`journal-entries.types.ts`) ; `Gel::FiscalYearClosed { fiscal_year_name: Option }`
  (`kesh-core/src/accounting/freezes.rs:244`) — un exercice clos sans nom est possible : repli de `phraseDeGel` sur
  la ligne de table de `motifRefus` (AC-3, validation P5).
- 81-5a : `vat-entry-warnings.ts` (`vatWarningText`), `isVatAccountRole` (`vat-lines.ts`), `VAT_LINE_REFUSAL_CODES`
  (`vat-refusals.ts`, douze codes, dont `VAT_TAX_LINE_JURISDICTION_MISMATCH` de 81-1c, ajouté à la table de
  `motifRefus`).
- 82-2b non fusionnée (fiche `ready-for-dev`) : aucun composant d'accusé partagé — `VatRecodingAcknowledgeDialog`
  suit le patron de `ProjectReassignDialog.svelte`. La sous-section « Modifier les attributs d'une écriture » du
  manuel n'existe pas : la sous-section de cette story se place avant « Numérotation » (C-82-3c-24).
- 82-3a fusionnée : la page `/accounts/vat-defaults` existe (liens de l'AC-2 et de la raison `NO_DEFAULT`).
- Liste des écritures : boutons de l'en-tête et `canEnterEntries` relus (`+page.svelte`) ; `VatSettingsScreen.svelte`,
  section « Années ».
- Fiche 82-4b : noms des pièces réemployées (`VatRecodingScreen`, `VatRecodingLinesTab`, `VatRecodingPeriodFilter`,
  `VatRecodingPager`, `VatRecodingAcknowledgeDialog`, `VatRecodingReport`, `CodesParDate`, `decouperEnLots`,
  `etatEcriture`, `EcritureJugee`, `motifRefus`, `avertissementApercu`, `causeDeRefus`) : tous livrés sous ces noms.

**Réalisé** :
- Feature `frontend/src/lib/features/vat-recoding/` : types (`EcritureJugee`, bornes recopiées une fois avec renvoi à
  82-3b), client (`applyRecoding` à 120 s, `retry: false`), fonctions pures (`codeEffectif` à trois états,
  `etatEcriture`, `caseActivable`, `lignesAPropager`, `decouperEnLots` générique, `corpsApplication`,
  `compteurDeSelection`, `motifRefus`, `causeDeRefus`, `phraseDeGel`, `raisonSansProposition`, `remedeGel`,
  `avertissementApercu`), envoi et compte rendu (`envoyerLots`, `construireRapport`, `accuseDuRejeu`), `CodesParDate`,
  contrat coque–onglets (`vat-recoding-ecran.ts`), composants (coque, onglet, écriture, filtre de période,
  pagination, accusé, compte rendu).
- Page `/journal-entries/vat-recoding` (titre d'onglet, `+page.ts` qui renvoie la Consultation à la liste), bouton
  « Recoder la TVA » de la liste des écritures (`getVatSettings` lu seulement pour l'Administrateur et le Comptable),
  lien de *Paramètres → TVA*.
- i18n : 102 clés par locale (recomptées au `grep -c` sur chaque catalogue) (`vat-recoding-*`, `journal-entries-vat-recoding-button`, `vat-settings-recoding-link`),
  quatre catalogues ; gardes : `MOTIFS_DYNAMIQUES`, `CARDINALITES`, `SITES_GABARIT_ATTENDUS` (trois tables closes),
  `sitesGabarit` 17 → 20, `sitesTotal` 4553 → 4626 (relevé par la garde), `CLASSES_ADMISES` de
  `i18n-libelle-en-dur.test.ts` (+ `vat-recoding-codes.svelte.ts`) ; exemption justifiée de la garde des comptes en
  devise (`fx-filtre-comptes : exempté —`, onglet des lignes).
- Manuel FR : sous-section « Recoder la TVA des écritures existantes » (`ecritures-comptables.tex`,
  `\label{sec:recodage-tva}`, deux `\keshscreenshot`) ; `plan-comptable.tex:465` ne dit plus « ligne par ligne » et
  renvoie à la sous-section (relevé de la passe P1 de 82-3b). Compilé hors dépôt (xelatex, deux passes, aucune
  erreur, référence résolue, texte contrôlé dans le PDF aplati) ; PDF non commité.
- E2E : `frontend/tests/e2e/vat-recoding.spec.ts` écrite (sélecteurs par `data-testid`, codes retrouvés par genre,
  catégorie et chiffre à la date) — **non jouée** : consigne de l'orchestrateur (aucune compilation Rust, pas
  d'E2E) ; **à jouer par l'orchestrateur** (`e2e.sh 3c … 3831 vat-recoding.spec.ts journal-entries.spec.ts
  vat-settings.spec.ts`). Elle n'a donc jamais rencontré le serveur réel : ses montages (exercice antérieur clôturé,
  verrou au 2 janvier, défauts par `POST /accounts/vat-defaults`, facture validée) peuvent demander un ajustement.
  Cas limite connu : du 1er au 2 janvier, le verrou au 2 janvier tombe sur les achats du jour.

**Tests d'abord** : les Vitest des fonctions pures (`vat-recoding.test.ts`) ont été écrits et constatés rouges (module
absent) avant le code ; ceux du bouton de la liste et du lien de *Paramètres → TVA*, constatés rouges avant le code.
Ceux de l'écran (`VatRecodingScreen.test.ts`) ont été écrits **après** une première version des composants — écart à
la règle, déclaré ici.

**Gates réellement exécutés** (aucun gate Rust : la story ne change pas de Rust, consigne de l'orchestrateur) :
- Vitest ciblés pendant le développement (feature, page, liste des écritures, *Paramètres → TVA*, gardes `shared/`).
- `front.sh 3c final` (au commit `ab26b9afe`) : check 0 erreur, lint vert, **test:unit rouge** — 1 échec,
  `fx-account-filter-inventory.test.ts` (l'onglet importe `fetchAccounts` sans marque ni exemption) ; corrigé
  (`75df7fc1b`).
- `front.sh 3c final2` (au commit `75df7fc1b`) : check 0 erreur (31 avertissements, aucun dans les fichiers de la
  story), lint vert, test:unit **428 fichiers, 7669 tests verts**, build vert.
- `front.sh 3c final3` (au dernier commit de code, `fd54c676e`) : check 0 erreur (31 avertissements, aucun dans les
  fichiers de la story), `lint-i18n-ownership` vert, test:unit **428 fichiers, 7669 tests verts**, build vert.
- Non exécutés : nextest, clippy, `gate-ci`, E2E (partiel et complet) ; les gardes Rust qui lisent les catalogues
  (`loader.rs::parity_between_locales`, `textes_coherents.rs`) n'ont pas tourné — les quatre catalogues portent les
  mêmes 102 clés (contrôlé au `grep` et au `diff` des listes) et aucun nombre à quatre chiffres hors années.

**Mesure du rendu** (Dev Notes, *Rendu d'une page*) : **non mesurée** sur une page pleine (aucun serveur réel) ; la
page simulée des captures (huit écritures, deux dates) se rend sans délai perceptible. Le repli « un chargeur par
année » n'est pas appliqué.

**Captures** (thème clair, frontend buildé servi par `vite preview`, API simulée par Playwright — aucun serveur Rust) :
`kesh-gate-logs/epic-tva/epic-82/e823c/captures/` — bouton de la liste, filtres, refus de borne et son bouton,
société sans année couverte, aperçu de chaque état (permis, à confirmer, refusé, refusé à blanc, sans proposition,
paire, raison d'écriture sans sélecteur), sélecteur ouvert, confirmation d'accusé, compte rendu avec un refus et son
rejeu, confirmation du rejeu. La première série a montré le libellé du code tronqué dans le champ : colonne du code
élargie (`fd54c676e`).

**Écarts à la fiche** : « Réessayer » par `charger(date)` (C-82-3c-20) ; nombres après un deux-points, sans pluriel
(C-82-3c-18) ; onglets tous montés (C-82-3c-19) ; `etatEcriture` lit `entry.lines` quand `choix` est donné
(C-82-3c-17) ; place de la sous-section du manuel (C-82-3c-24) ; tests d'écran écrits après le code (ci-dessus).

### File List

- `frontend/src/lib/features/vat-recoding/vat-recoding.types.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding.api.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding.test.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding-codes.svelte.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding-codes.test.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding-ecran.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-recoding-envoi.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingScreen.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingScreen.test.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingLinesTab.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingEntry.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingPeriodFilter.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingPager.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingAcknowledgeDialog.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingReport.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingReport.test.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/FauxOnglet.test.svelte` (neuf, module de test)
- `frontend/src/routes/(app)/journal-entries/vat-recoding/+page.svelte` (neuf)
- `frontend/src/routes/(app)/journal-entries/vat-recoding/+page.ts` (neuf)
- `frontend/src/routes/(app)/journal-entries/vat-recoding/vat-recoding-page.test.ts` (neuf)
- `frontend/src/routes/(app)/journal-entries/+page.svelte`
- `frontend/src/routes/(app)/journal-entries/journal-entries-list-page.test.ts`
- `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte`
- `frontend/src/lib/features/vat-settings/VatSettingsScreen.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/vat-recoding.spec.ts` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`
- `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`
- `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md`
- `_bmad-output/implementation-artifacts/82-3c-recodage-application-ecran.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-3 : dix AC, deux modules, dépendances 82-3b
  (fiche), 81-1b (en revue), 88-2 (done sur sa branche), 81-5a, 82-2 et 82-3a (fiches). Choix C-82-3c-1 à C-82-3c-5,
  question Q-82-3c-1. Statut `drafted`, validation à lancer.
- 2026-12-05 — **Validation P1** (contexte frais) : **0 CRITICAL, 1 HIGH, 8 MEDIUM, 10 LOW** avant remédiation ; origine :
  conception d'origine de la fiche, aucun recyclage. HIGH : la fiche promettait de « réemployer les traductions existantes »
  de refus (81-4b, 82-2, 88-2) alors qu'aucune n'existe côté client (81-5a affiche le message du serveur ; `failed[]` et
  `check.refusal` n'en portent pas) → `motifRefus` devient une table close (AC-6, C-82-3c-8, Q-82-3c-2). MEDIUM :
  période par défaut inconnaissable avant la première réponse (AC-2, C-82-3c-6) ; refus à blanc qui interdisait la
  correction (AC-3 état `checkRefused`) ; phrase « rouvrez l'exercice » absente de `freezeCauseLabel` et cause de
  réévaluation inexistante, exercices d'un verrou absents de l'aperçu (AC-3, AC-5) ; rejeu de l'accusé contradictoire
  avec la relecture, réponse perdue, double envoi (AC-5, AC-6) ; gardes de 81-5a sur `VAT_RECODING_*` et clés dynamiques
  (AC-8) ; sélection initiale non dite (AC-3, C-82-3c-7) ; paire séparée entre deux lots (AC-4, AC-6) ; méthodes et
  générique non dites (Contexte). LOW remédiés : paramètre `session`, `EntryLink` et `date-filtre` réemployés, accessibilité,
  pile de curseurs, comptes (rôles de TVA, borne de 200), `+page.ts` (garde de rôle), AC transversal (AC-11), dépendance
  82-2 / 82-2a (aucun composant d'accusé promis), lignes citées exactes (`:405-417`), manuel (`\keshscreenshot`).
  Axes exercés : contrat 82-3b (1), existence des noms 81-1b / 81-5a / 88-2 (2), sélection, lots, rejeu, grisés (3), i18n,
  gardes, manuel, captures, E2E, accessibilité (4), RBAC (5) ; non exercé : exécution (aucun gate, par consigne).
  Statut laissé `drafted` : une passe P2 est requise après un MEDIUM+ remédié.
- 2026-12-05 — **Validation P2** (contexte frais) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW** avant remédiation. MEDIUM :
  (M1) codes de 82-3b périmés — trois `VAT_RECODING_*` dont `TOO_MANY_GROUPS`, retiré par la P2 de 82-3b, au lieu des
  **quatre** (`BEFORE_FIRST_YEAR`, `LINE_ALREADY_CODED`, `RECEIVED_MODE`, `NET_RATE_VAT_LINE`) : la garde de 81-5a, qui
  relève toute ligne `VAT_*` du § 10 quel que soit son statut, aurait rougi ; `motifRefus` alignée sur l'ensemble clos des
  `errorCode` de 82-3b (`LINE_ATTRIBUTES_UNKNOWN_LINE` au lieu de `VALIDATION_ERROR`) (AC-6, AC-8, Dépendances) ; (M2)
  trois raisons sans proposition sur **sept** : `RECEIVED_MODE` et `NET_RATE_VAT_LINE` (aucun sélecteur, l'application les
  refuse), `ENTRY_PARTLY_CODED` et `VAT_LINE_TO_PAIR` (codables, dites une fois par écriture), table close
  `raisonSansProposition` ; le paragraphe « Générique » (remédiation de la P1) disait « aucun traitement ici » (Contexte,
  AC-3, AC-10) ; (M3) forme de `check.refusal` (`line` = `lineOrder`, `reason` au rang 3) non lue : adaptation à
  `motifRefus`, deux phrases de `VAT_CODE_NOT_REGISTERED` (AC-3, AC-6) ; (M4) contrat C-82-4b-2 de 82-4b non livré :
  coque à onglets (`?vue=`, patron ARIA, barre masquée à un onglet), pièces détachées nommées, `decouperEnLots`
  générique, `etatEcriture` sur `EcritureJugee` avec `choix` facultatif, table de motifs unique (AC-1 bis, C-82-3c-9).
  Origine : M1, M3, M4 viennent des fiches amont et aval (82-3b P2, 82-4b P1), non de la conception de cette fiche ; M2
  en partie d'une remédiation de la P1 (paragraphe « Générique ») devenue fausse après la P2 de 82-3b — recyclage partiel,
  sans dispersion (deux modules). LOW remédiés : table close des remèdes `remedeGel` (`LATER_FISCAL_YEAR_CLOSED`, cause
  inconnue jamais vide) ; comptes archivés offerts (`fetchAccounts(true)`) ; page plus courte que `limit` ; lignes citées
  (`:404-418`, `:406-411`, `:413-416`) ; numéros de la contre-passation (`reversedByEntryNumber`) ; Q-82-3c-2 tranchée,
  une paire tient toujours dans un lot. Écart signalé à 82-4b (fiche non modifiée ici) : sa clé de
  `VAT_PAIRING_NO_LONGER_MATCHES` doit sortir du gabarit `vat-recoding-refusal-` de `motifRefus`, non du bloc
  `vat-recoding-pairing-` (un seul site de gabarit) ; ses renvois à « la fonction de découpage de 82-3c » visent
  `decouperEnLots`. Axes exercés : reports de 82-3b et demandes de 82-4b (0), relecture au code des remédiations de la P1
  (1), i18n, gardes, manuel, captures, E2E (2), lignes citées relues au `grep` ; non exercés : exécution (aucun gate, par
  consigne), `droit-tva.md` au-delà des raisons de reçu et de TDFN (l'écran n'applique aucune règle). Statut laissé
  `drafted` : une passe P3 est requise après des MEDIUM remédiés.
- 2026-12-05 — **Validation P3** (contexte frais) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW** avant remédiation (dont les trois
  points de l'orchestrateur : phrase de `NET_RATE_VAT_LINE`, libellés de `VatRecodingReport`, vidage inter-onglets). MEDIUM :
  (M1) `details` de `FISCAL_YEAR_CLOSED` (aucun : variante sans donnée) et de `ACCOUNT_FROZEN` / `LATER_FISCAL_YEAR_CLOSED`
  (clés `frozenThrough`, `fiscalYearName`) non conformes à `FreezeCause` : « délègue quand `details` porte le nom » n'était
  pas réalisable — adaptateur `causeDeRefus` (AC-6, C-82-3c-12) ; (M2) `firstAssessedYear: null` dit « réglez d'abord une
  année » alors que des années peuvent être réglées sans inscription (non-assujetti), et `null` à l'application (AC-2,
  AC-6) ; (M3) `VAT_AMOUNT_DEVIATION` `found` `0.00` de l'aperçu, présent sur tout code imposable en méthode effective sans
  ligne de TVA, non traité : note neutre `avertissementApercu`, compteur « dont K avec avertissement » (AC-3, AC-4,
  C-82-3c-11). Origine : M2 et M3 viennent de la P3 de 82-3b (code `VAT_RECODING_BEFORE_FIRST_YEAR`, `null`, avertissement),
  M1 de la conception d'origine de la fiche ; aucun recyclage des remédiations de la P2 de cette fiche, dont la relecture au
  code (sept raisons, `check.refusal.line`, coque d'onglets, noms repris par 82-4b, `fetchAccounts(true)`, pagination) est
  conforme. LOW remédiés : code et message du `400` de borne, autre `400` par le message du serveur, bouton de borne qui
  ramène `to` ; phrase de `NET_RATE_VAT_LINE` (« corrigez-la » promettait ce que le `PUT` refuse, `journal_entries.rs:1981-1983`) ;
  `VatRecodingReport` à libellés paramétrés et vidage des résultats de l'autre onglet par la coque (AC-1 bis) ; paire (cocher
  propage, jamais de chaîne : `journal_entries.rs:965`, C-82-3c-10) ; clés `vat-settings-` et `journal-entries-` des deux
  liens (AC-8) ; fenêtre rouge de la garde de 81-5a entre 82-3b et 82-3c (AC-8) ; délai de 30 s du `POST` et rendu de page
  (Dev Notes) ; ligne citée du lien de `VatSettingsScreen` (`:430-491`). À signaler à l'orchestrateur : 82-3b n'est pas
  touchée ici ; 82-4b doit employer `avertissementApercu` et `causeDeRefus` (réemploi), et `VatRecodingReport` à libellés
  paramétrés. Axes exercés : reports de 82-3b P3 (0), remédiations de la P2 relues au code (1), contrat 82-3b, formes de
  `details` (`errors.rs`), gels (`freezes.rs:341-367`), `droit-tva` au sens des raisons de TDFN et de reçu, non-assujetti,
  i18n et ownership, client API, manuel, E2E ; non exercés : exécution (aucun gate), `droit-tva.md` au-delà des raisons.
  Statut laissé `drafted` : des MEDIUM appellent une passe P4.
- 2026-12-05 — **Validation P4** (contexte frais) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW** avant remédiation. MEDIUM :
  (M1) AC-8 « fenêtre rouge attendue » et « la story ajoute les quatre `VAT_RECODING_*` à `AUTRES_CODES_VAT` »,
  contraires à la décision C-82-0-8 de l'orchestrateur (aucune fusion ne laisse une garde rouge) et à 82-3b, qui classe
  elle-même ses quatre codes (C-82-3b-19, P4 de 82-3b en cours) — retirés ; 82-3c ne touche plus ni le § 10 ni
  `AUTRES_CODES_VAT`, T0 vérifie seulement le classement (AC-8, Dépendances 82-3b et 81-5a, T0) ; (M2) AC-6 contradictoire
  sur l'adaptateur `causeDeRefus` (remédiation C-82-3c-12 de la P3) : `FISCAL_YEAR_CLOSED` passait par la clé serveur
  `error-fiscal-year-closed-generic` (second site de gabarit hors de `vat-recoding-refusal-`) tandis que l'AC-9 la testait
  par `causeDeRefus`, et la « phrase sans nom » de repli n'était définie nulle part (`freezeCauseLabel` interpole nom,
  compte et date sans garde : « L’exercice  est clôturé. ») — `causeDeRefus` rend `null` sur détails incomplets ou autre
  code, `motifRefus` retombe sur trois lignes propres de sa table (AC-6, AC-9, C-82-3c-13). Origine : M1 d'une remédiation
  de la P3 (fenêtre rouge) rendue fausse par C-82-0-8 ; M2 d'une remédiation de la P3 — **recyclage**, signal déclaré à
  l'orchestrateur ; pas de découpage proposé (deux modules, défauts confinés au texte de deux AC, distincts de ceux de la
  P3). LOW remédiés : citation `journal_entries.rs:965` (recherche d'écriture en double) remplacée par
  `ReversalBlocker::IsAReversal` (`:3038-3039`) et `UNIQUE (reverses_entry_id)` (migration `20260828000002`, `:48`) ;
  capture du message « réglez d'abord une année », résidu de la P3, remplacée par celle du message de
  `firstAssessedYear: null` et du refus de borne ; K du compteur défini (écritures) ; `getVatSettings` lu seulement quand
  `canEnterEntries`. Relu au code et conforme : `errors.rs:7016`, `:2093-2106`, `:2215-2217` (`epic/tva-8-gels`),
  `FreezeLevel::as_str` (`full` / `amounts`), `freezeCauseLabel` et `FreezeCause` (88-2), table des gels (`VatAttributes`
  refusé par exercice clos, postérieur clos, décompte déposé, gel complet : `remedeGel` complète ; verrou de période
  toujours en accusé), `premiere_annee_assujettie_reglee` et `details.firstAssessedYear: null` (82-3b), forme
  `{ code, line, group, expected, found }` de `VAT_AMOUNT_DEVIATION` (81-4b), `CallOptions` et délai de 30 s
  (`api-client.ts:42`, `:75-80`, `:405-420`), lint d'appartenance (`error-` global, préfixes `vat-settings-` et
  `journal-entries-`), lignes de la liste des écritures (`:76`, `:404-418`), de `VatSettingsScreen.svelte`, des gardes i18n
  (`:1506`, `:1603`, `:1697`). Axes exercés : décision C-82-0-8 (0), remédiations de la P3 relues au code (1), relecture
  d'ensemble en contexte frais — contrat 82-3b, gels 88-2, conception § 8 et § 12 TVA-2.3, non-assujetti (codes hors champ
  admis au rang 3), RBAC, i18n, captures (2) ; non exercés : exécution (aucun gate, par consigne), `droit-tva.md` au-delà
  des raisons de reçu, de TDFN et du non-assujetti. Statut laissé `drafted` : des MEDIUM appellent une passe P5.
- 2026-12-05 — **Validation P5** (passe ciblée, contexte frais, une lentille : le seul commit de la P4) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation. Relu au code et conforme : `ReversalBlocker::IsAReversal`
  (`journal_entries.rs:3038-3039`) et `uq_journal_entries_reverses` (migration `20260828000002`, `:48`) ; `FreezeLevel::as_str`
  (`freezes.rs:87-92`), `account_frozen_details` et les `details` de `LATER_FISCAL_YEAR_CLOSED` (`errors.rs`), `FiscalYearClosed`
  sans détails (`errors.rs:7016`), `freezeCauseLabel` (interpolation sans garde) et `FreezeCause` (88-2) ; C-82-3b-19 et
  AC-5 de 82-3b (les quatre `VAT_RECODING_*` classés par 82-3b, AC-8 de cette fiche sans fenêtre rouge) ; `canEnterEntries`
  (`+page.svelte:76`), `getVatSettings` (`vat-settings.api.ts:29`) ; préfixe `vat-recoding-refusal-` unique (AC-6, AC-8,
  82-4b). LOW remédiés : (L1) le compteur « dont K » défini par la P4 n'avait aucun test, ajouté à l'AC-9 ; (L2) « aucun appel
  à `getVatSettings` pour la Consultation » (P4) sans test, ajouté à l'AC-9 ; (L3) AC-3 : `freezeCauseLabel` « telle quelle »
  peut écrire une phrase à trou si 82-3b rend `FISCAL_YEAR_CLOSED` sans nom (`Gel::FiscalYearClosed { fiscal_year_name:
  Option }`, `freezes.rs:177`) — T0 le vérifie, repli sur la ligne de table de `motifRefus`. Aucun MEDIUM+ : pas de
  recyclage constaté, pas de signal de découpage. Axes exercés : les phrases changées par la P4 (AC-3, AC-4, AC-6, AC-8,
  AC-9, Dépendances, T0, C-82-3c-13), citations de code, cohérence avec 82-3b ; non exercés : exécution (aucun gate), le
  reste de la fiche hors du diff. Statut : `ready-for-dev`.
- 2026-12-05 — **Adaptation à 81-1c et 81-1d (orchestrateur)**. 81-1c (codes lisibles, `atDate`, juridiction) et 81-1d
  (sélecteur partagé `VatCodeSelect`, chargeur daté `CodesALaDate`) sont fusionnées dans la branche de l'epic ; relu au
  code : `VatCodeSelect.svelte:39-66` (props), `:261` (`data-testid`), `vat-code-select.ts:162`, `:264`,
  `vat-codes-at-date.svelte.ts:39` (un appel par date, doublon ignoré), `vat-codes.api.ts:29`, `JEU_SUISSE`
  `vat_codes.rs:431`. Changements : Dépendances (81-1b, 81-1c, 81-1d fusionnées) ; AC-3, le « sélecteur natif » devient
  `VatCodeSelect` par ligne candidate (`codes` du chargeur de la date de l'écriture, `accountType`, `method` `null`,
  `accountDefault`, proposition affichée par `provenance` — la colonne « source » et sa paire de textes disparaissent),
  code actuel des autres lignes par `libelleOption`, case cochée par `onchoose` ; AC-9, Vitest et E2E sans ancien nom de
  code (codes retrouvés par genre, catégorie et chiffre via l'API du catalogue), sélecteur piloté par ses `data-testid` ;
  T0 ; Dev Notes (*Rendu d'une page*) ; choix C-82-3c-14 (un chargeur par date distincte de la page, repli par année).
  Modules : inchangés. Statut : `ready-for-dev` (inchangé) ; l'adaptation touche l'AC-3 et ajoute un chargement par date :
  une passe de validation complète est conseillée.
- 2026-12-05 — **Validation PA1** (série de l'adaptation, passe complète, contexte frais ; hors du compte des huit passes
  d'origine) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW** avant remédiation. MEDIUM : (M1) `method` `null` au sélecteur —
  codes non valides pour la méthode de l'année offerts puis refusés, alors que `getVatSettings` rend `years[].method` à
  tous les rôles et que 82-5b passe la méthode : `methodeALaDate(date)` de la coque, `kind` `outside` pour `NOT_ASSESSED`
  (Contexte, AC-1 bis, AC-3, C-82-3c-15) ; (M2) choix à deux états — « Aucune » confondue avec l'absence de choix, case
  sans code défini : trois états, code effectif, case activable seulement avec un code (AC-3, AC-4, C-82-3c-16) ; (M3)
  chargeur de la date en `loading` ou `error` non traité (`#<id>`, proposition confirmable sans libellé) : sélecteurs
  désactivés avec `hint`, « Réessayer », cases désactivées (AC-3) ; (M4) « un chargeur par date » sans pièce détachée
  alors que `CodesALaDate` ne tient qu'une date et que 82-4b réemploie ces chargeurs : `CodesParDate` tenue par la coque
  (AC-1 bis, C-82-3c-14). Origine : M1 conception d'origine de la fiche reconduite par l'adaptation ; M2 à M4 l'adaptation ;
  pas de recyclage entre passes de la série A, pas de signal de découpage (deux modules). LOW remédiés : états des
  dépendances (88-2 et 82-2a fusionnées, 82-3b, 82-2b, 82-3a `ready-for-dev`, `isVatAccountRole` au code
  `vat-lines.ts:27`) ; lignes citées relues sur la branche de l'epic (`errors.rs:7663`, `:2620-2634`, `:2463-2477`,
  `lib.rs:1395`, `i18n-keys.test.ts:1579`, `:1704`, `:1806`, `accounts.api.ts:13`, `+page.svelte:404-417`, `:412-415`) ;
  code actuel `#<id>` sans liste ; `accountType` lu dans la liste entière des comptes ; noms accessibles distincts de la
  case et du sélecteur ; écart de taux du libellé avec 82-5b (Q-82-3c-3) et nombre d'appels par page (Dev Notes). Relu
  conforme : props et `data-testid` de `VatCodeSelect` (`:39-66`, `:261`, `:305`), `libelleOption`, `texteDeValeur`,
  `ProvenanceDuCode`, fixture `jeu-suisse.test-helper.ts`, `GET /vat-codes?date=`, aucun ancien nom de code prescrit,
  aucune « limite provisoire ». Axes non exercés : exécution, `droit-tva.md` au-delà du rang 3 et de la méthode, AC-5 à
  AC-7 hors des points de l'adaptation, code de 82-3b (non fusionnée). Rapport :
  `kesh-gate-logs/epic-tva/epic-82/82-3c-validate-pA1.md`. Statut : **`drafted`** (repassé de `ready-for-dev`) : des
  MEDIUM appellent une passe PA2.
- 2026-12-05 — **Validation PA2** (série de l'adaptation, passe ciblée, une lentille : chasseur de régressions, braquée sur
  la seule remédiation de PA1, `a5185f087`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW** avant remédiation. Citations de la
  remédiation relues au code, ligne lue : `VatCodeSelect.svelte:39-66` (props `method`, `kind`, `disabled`, `hint`,
  `onchoose`, `provenance`), `optionsDuSelecteur` `vat-code-select.ts:109-120` (`method` `null` = aucun filtre ; `kind`
  `outside` = groupe principal), `texteDeValeur` `:264`, `CodesALaDate` `vat-codes-at-date.svelte.ts:39-76` (`recharger()`
  relance depuis `error`), `VatYearSetting.method` `vat-settings.types.ts:30`, route de `getVatSettings` tout rôle
  `lib.rs:1395`, `exige_l_assujettissement` `vat_lines.rs:145`, `fetchAccounts` `accounts.api.ts:13`, `vat-lines.ts:27`,
  `edit-permission-messages.ts:17`, `errors.rs:7663`, `:2620`, `:2463` : conformes. Aucune contradiction de fond, aucun ancien
  nom de code prescrit, aucune « limite provisoire ». LOW remédiés : (L1) paragraphe des raisons de ligne : « Aucune »
  « décoche » reformulé en état « Aucune choisie » non activable (copie du symptôme M2 oubliée) ; (L2) paire contre-passée :
  « lignes candidates à code » → « dont la case est activable » ; (L3) forme du `choix` (table `ligne → identifiant | null`,
  absence = aucun choix) et test de `etatEcriture` qui se libère à « Aucune » (règle de PA1 sans test) ; (L4) la lecture de
  `getVatSettings` en vol confondait `null` « pas encore » et « aucune méthode » : `reglagesLus`, sélecteurs désactivés
  jusque-là ; (L5) « Réessayer » : un par écriture, placement défini ; (L6) `CodesParDate` : table non réactive, appel
  depuis le script ou un `$derived`. Non remédiés, hors de la fiche : (L7) 82-4b C-82-4b-12 écrit « chaque onglet garde sa
  propre instance » et attribue l'appel unique au « refus de doublon du chargeur », contre la `CodesParDate` partagée par la
  coque de cette fiche — à traiter à la prochaine passe de 82-4b (T0 bis relit la pièce) ; (L8) Q-82-3c-3 absente du
  registre `epic-82-choix-autonomes.md` (écrit par union, hors du chemin commité ici). Origine : tous de la remédiation de
  PA1 (L1, L2, L3 : copies du symptôme M2 ; L4 : M1/M3 ; L5, L6 : M3/M4) ; pas de signal de découpage. Axes non exercés :
  exécution ; `droit-tva.md` ; AC-5 à AC-7 ; code de 82-3b. Rapport :
  `kesh-gate-logs/epic-tva/epic-82/82-3c-validate-pA2.md`. Statut : **`ready-for-dev`** (0 finding au-dessus de LOW).
- 2026-12-06 — **Développement** (agent de développement, mode non interactif). T0 : dépendances relues au code,
  lignes citées au Dev Agent Record ; écart relevé — `recharger()` de `CodesALaDate` relance à la date de Zurich sans
  liste reçue (`vat-codes-at-date.svelte.ts`, `this.#enVol ?? this.date ?? todayInZurich()`), d'où « Réessayer »
  par `charger(date)` (C-82-3c-20) ; les quatre `VAT_RECODING_*` déjà à `AUTRES_CODES_VAT` ; 82-2b non livrée
  (aucun composant d'accusé partagé, place de la sous-section du manuel, C-82-3c-24). Livré : feature
  `vat-recoding` (coque à onglets, onglet des lignes, pièces détachées nommées pour 82-4b, fonctions pures et trois
  tables closes), page et garde de route, bouton de la liste des écritures, lien de *Paramètres → TVA*, 102 clés
  par locale, gardes i18n recomptées (`sitesGabarit` 20, `sitesTotal` 4626), manuel FR et renvoi du plan comptable,
  spec E2E (non jouée, consigne), captures sur API simulée. Choix C-82-3c-17 à C-82-3c-24 (registre de l'epic).
  Gates : `front.sh 3c final3` au dernier commit de code (`fd54c676e`) vert, 7669 tests ; aucun gate Rust ni E2E
  (consigne de l'orchestrateur). Aucune migration, aucun changement d'API. Statut : **`review`**.
- 2026-12-06 — **Reprise de l'epic** (avant la remédiation de la revue P1) : `git merge --no-ff epic/82-saisie-recodage`
  (82-2b), commit de fusion séparé. Catalogues des quatre locales et registre : blocs des deux côtés gardés.
  `sitesTotal` recompté par la garde après la fusion : **4659** (4586 de l'epic + 73) ; `sitesGabarit` 20 et
  `CANDIDATES_ATTENDUES` 213 inchangés (gardes `i18n-keys` et `i18n-libelle-en-dur` vertes, 52 tests). Manuel : la
  sous-section `sec:recodage-tva` replacée après « Modifier les attributs d'une écriture » (C-82-3c-24, annoté au
  registre), déplacement vérifié ligne à ligne. La note d'étape 0 ci-dessus (« se place avant « Numérotation » ») reste
  comme relevé daté.
- 2026-12-06 — **Revue de code P1** (passe complète, modèle A ; trois lentilles) : **0 CRITICAL, 0 HIGH, 1 MEDIUM,
  10 LOW**, tous dans le périmètre. Prémisses relues au code avant tout correctif.
  - **M1 corrigé** (`VatRecodingLinesTab.svelte` : `charger`, `suivante`, `precedente`, `changerLimit`, `relire` lisaient
    le filtre vivant et posaient la pile avant la réponse) : instantané non réactif du filtre pris à « Afficher » et à la
    taille de page, réemployé par suivante, précédente, taille et relecture ; pile, taille et instantané posés après le
    succès seulement ; refus de borne à « Afficher » qui vide la page (C-82-3c-28). Tests : filtre changé puis suivante,
    relecture et taille ; échec de suivante (pile intacte, relecture de la page affichée) ; échec de la taille ; refus
    de borne.
  - **L1 corrigé** (`VatRecodingEntry.svelte` : en `checkRefused` sous verrou, rien ne disait le verrou) : Comptable → le
    motif et la phrase du verrou, sans « Changez le code » ; Administrateur → la pastille « à confirmer » et la borne ;
    pièce du verrou en un seul snippet (deux tests).
  - **L2 déclaré** : « Réessayer » au-dessus du tableau, un par écriture (C-82-3c-25).
  - **L3 corrigé** : compte rendu du rejeu cumulé à l'envoi initial (`cumulerRapports`, C-82-3c-27) ; tests unitaires et
    assertion « Écritures recodées : 2 · refusées : 0 » après le rejeu.
  - **L4 corrigé** : `LibellesRapport` porte `ligne` et `rejeu` ; `VatRecodingReport` n'a plus de libellé câblé
    (C-82-3c-29). `sitesTotal` **4658**, relevé par la garde (−3 sites au compte rendu, +2 à l'onglet).
  - **L5 déclaré, non faisable ici** : mesure du rendu d'une page pleine (200 dates) sans serveur ; à relever à l'E2E
    complet ou à l'intégration, seuil et repli « un chargeur par année » à écrire alors.
  - **L6 corrigé** : exemption de `fx-account-filter-inventory` inscrite au registre (C-82-3c-26).
  - **L7 corrigé** (`vat-recoding.spec.ts`) : compteur et résumés comparés en texte entier ; lot des défauts contrôlé
    (`failed` vide, deux acceptés). Spec toujours **non jouée**.
  - **L8 corrigé** : trois tests (borne de 200 comptes, repli au-delà de 20 lignes, « Afficher » à sélection non vide qui
    la vide sans confirmation — test de caractérisation).
  - **L9 corrigé** : T4 et T6 décochées tant que l'E2E n'a pas tourné.
  - **L10 corrigé** : région vivante `role="status"` toujours montée dans la coque (le compte rendu n'en porte plus) ;
    verdict `refused` sans cause → code du verdict, jamais de cause vide (deux tests).
  - Rejeté : aucun. Renvoyé en issue : aucun.
  - Tests rouges sans le correctif : les six fichiers de production remis à leur état d'avant → 14 tests rouges sur 97 ;
    le test « Afficher à sélection non vide » (caractérisation) y rougit par contagion des réponses simulées d'un test
    précédent en échec, non par un défaut.
  - Gates (frontend seul — aucune compilation Rust ni E2E, consigne de l'orchestrateur) : Vitest ciblé (feature,
    `shared`, liste des écritures) 53 fichiers, 829 tests verts ; `front.sh 3c review-p1` : check 0 erreur
    (31 avertissements, aucun dans la feature), `lint-i18n-ownership` vert, test:unit **432 fichiers, 7767 tests
    verts**, build vert. Non exécutés : nextest, clippy, gardes Rust des catalogues, E2E partiel.
- **Revue de code P2** (2026-12-07, passe ciblée sur la remédiation de P1 et la fusion de la 82-2b, modèle B) :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, tous du périmètre, prémisses vérifiées au code et corrigées en un lot
  (C-82-3c-30).
  - **L1 corrigé** (`vat-recoding-envoi.ts`, `cumulerRapports` l. 142 : `precedent.refusees.filter((r) =>
    !rejouees.has(r.entryId))` retirait toute écriture rejouée, alors que `envoyerLots` l. 48-52 n'inscrit nulle part
    celles d'un lot en erreur globale, perdu ou non envoyé) : seul un refus rejoué **traité** par le rejeu (recodé ou
    refusé de nouveau) est remplacé ; les autres gardent leur refus et « Confirmer et réessayer ». Tests : unitaire
    (erreur globale après un premier lot, réponse perdue) et écran (rejeu en 500 : « Écritures recodées : 1 · refusées :
    1 », refus et rejeu toujours là).
  - **L2 corrigé** (`VatRecodingLinesTab.svelte` l. 388 : `disabled={ctx.envoiEnCours || cochesEffectives.size === 0}`,
    alors que `charger` l. 149 sort sur `if (chargement) return;`) : « Recoder la sélection » désactivé pendant un
    chargement, et `recoder` refuse de même. Test : chargement en vol, bouton désactivé, aucun envoi.
  - **L3 corrigé** (même fichier l. 353 : `disabled={chargement || …}` sans `ctx.envoiEnCours`) : « Afficher » désactivé
    pendant un envoi, et `afficher` refuse de même. Test : envoi en vol, bouton désactivé, aucun chargement.
  - Manuel (`ecritures-comptables.tex`, `.tex` seul) : une phrase sur le compte rendu du rejeu, qui reprend l'envoi et
    garde le refus d'une écriture que le rejeu n'a pas pu envoyer (omission relevée par la passe).
  - Symptômes grepés : `cumulerRapports` et « refus rejoués » (feature, fiche, registre, manuel) ; `envoiEnCours` dans
    la feature (les autres onglets n'existent pas dans ce worktree). Aucun libellé i18n touché.
  - Rejeté : aucun. Renvoyé en issue : aucun.
  - Tests rouges sans le correctif : les deux fichiers de production remis à leur état d'avant → les 4 tests neufs
    rouges, 53 autres verts (57).
  - Gates (frontend seul — aucune compilation Rust ni E2E, consigne de l'orchestrateur) : Vitest ciblé
    (`VatRecodingReport.test.ts`, `VatRecodingScreen.test.ts`) 2 fichiers, 57 tests verts ; `front.sh 3c review-p2` :
    check 0 erreur (31 avertissements, aucun dans la feature), `lint-i18n-ownership` vert, test:unit **432 fichiers,
    7771 tests verts**, build vert. Non exécutés : nextest, clippy, gardes Rust des textes du manuel, E2E partiel.
- 2026-12-07 — **Revue de code P3** (passe ciblée, une lentille, modèle C ; sur `aa0c88870`). Décompte : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 0 LOW**. (M1) `cumulerRapports` reprenait l'erreur globale, la réponse perdue et les lots non
  envoyés du seul rejeu : après un rejeu réussi, l'erreur ou le lot non envoyé de l'envoi initial n'était plus signalé
  (prémisse vérifiée, `vat-recoding-envoi.ts:152-154`). Remédiation de l'orchestrateur : les erreurs s'additionnent
  (`erreurGlobale` du rejeu sinon de l'envoi, `reponsePerdue` et `lotsNonEnvoyes` en « ou »), doc-comment, phrase du
  manuel (`ecritures-comptables.tex`), test de la séquence (rouge sans le correctif : 1 échec sur 6, vert avec).
  Gates : Vitest de la feature 101/101, `npm run check` 0 erreur. Une passe ciblée suit (remédiation de
  l'orchestrateur).
- 2026-12-07 — **Revue de code P4** (passe ciblée, une lentille, chasseur de régressions ; modèle non indiqué par le rapport
  de passe ; sur `709ab04ff`). Décompte : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 2 LOW**, tous du périmètre, tous corrigés ; aucun rejeté, aucun renvoyé en issue.
  - (M1) Drapeaux d'erreur collants : `cumulerRapports` recevait le compte rendu déjà cumulé
    (`VatRecodingScreen.svelte:194`, `executer(…, { precedent: rapport, … })`) et additionnait
    (`vat-recoding-envoi.ts:154-156`, `rejeu.erreurGlobale ?? precedent.erreurGlobale`, `||`) : au troisième envoi,
    l'erreur ou la réponse perdue d'un rejeu 2 repris par le rejeu 3 restait dite. Prémisse vérifiée. Correctif : les
    erreurs se tiennent **par envoi** — type `ErreursEnvoi` (partagé par `ResultatEnvoi` et `Rapport`) ; les champs
    hérités du `Rapport` sont ceux de l'envoi initial, conservés à chaque rejeu ; `erreursRejeu` porte celles du
    **dernier** rejeu, remplacées à chaque rejeu (`null` s'il s'est fait sans erreur). Test à trois envois (initial en
    erreur globale avec lot non envoyé, rejeu 2 perdu, rejeu 3 réussi : seule l'erreur initiale subsiste ; même suite
    sans erreur initiale : aucune erreur) — rouge par construction sans le correctif (l'ancien cumul rend
    `reponsePerdue: true` après le rejeu 3 et n'a pas `erreursRejeu`) ; non rejoué sur l'ancien code.
  - (L1) Deux messages d'erreur globale (envoi, rejeu) n'en laissaient dire qu'un : les deux sont dits, dans deux
    alertes, celle du rejeu précédée de « Au nouvel essai : » (clé neuve `vat-recoding-report-replay-errors`, quatre
    locales ; identifiants `vat-recoding-report-replay-global-error` / `-replay-lost`).
  - (L2) Phrase « Les lots suivants n'ont pas été envoyés » en double : l'alerte d'un envoi est un seul paragraphe
    (snippet `erreurs`), la phrase y figure au plus une fois et se rattache à son envoi. Test d'affichage (initial
    perdu, rejeu en erreur globale : deux alertes, une phrase chacune).
  - Propagation : valeur grepée (`erreurGlobale`, `reponsePerdue`, `lotsNonEnvoyes`, `report-global-error`,
    `report-lost`, `batches-not-sent`) dans le code, les tests, les quatre catalogues, le manuel et la fiche ; test de
    l'écran du rejeu en erreur globale aligné sur l'alerte du rejeu ; manuel (`ecritures-comptables.tex`) : l'erreur du
    dernier rejeu est dite à part, précédée de « Au nouvel essai », jusqu'au rejeu suivant. `sitesTotal` inchangé (le
    site retiré de `batches-not-sent` compense le site neuf ; garde verte au Vitest complet).
  - E2E (précision de l'orchestrateur) : `vat-recoding.spec.ts` rougissait à son premier passage réel (`POST` de
    l'exercice antérieur refusé, `400 VALIDATION_ERROR` « chevauche un exercice existant ») : le préréglage
    `with-company` porte un exercice 2020-2030, qui chevauche tout exercice annuel et ne se clôture pas sans clore
    l'année en cours. La spec part désormais de `with-company-no-fy` (et reseede `with-company` en `afterAll`, comme
    les specs 63-1), lit `GET /fiscal-years`, reprend l'exercice civil de mêmes bornes ou le crée (année en cours
    ouverte, année antérieure clôturée) ; le second passage a révélé le compte 1020, absent du préréglage : remplacé
    par la banque 1100.
  - Gates : Vitest ciblé (`VatRecodingReport.test.ts`, `VatRecodingScreen.test.ts`) 2 fichiers, 59 tests verts ;
    `front.sh 3c review-p4` : check 0 erreur (31 avertissements, aucun dans la feature), `lint-i18n-ownership` vert,
    test:unit **432 fichiers, 7773 tests verts**, build vert ; E2E `vat-recoding.spec.ts` seul : 1/1 vert ;
    E2E partiel `vat-recoding.spec.ts`, `journal-entries.spec.ts`, `vat-settings.spec.ts` : **28 passés, 0 échec,
    6 ignorés** (les `test.skip` déjà présents de `journal-entries.spec.ts`). Non exécutés (consigne de l'orchestrateur : rien d'autre compilé côté Rust) : fmt/clippy, nextest
    (`kesh-i18n` touché par les seuls catalogues `.ftl`).
- 2026-12-07 — **Revue de code P5** (passe ciblée, une lentille, modèle A ; sur `6369c5705`). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW**. (L1) une réponse perdue au rejeu n'est plus dite au rejeu suivant ; si le lot avait été
  appliqué, le rejeu suivant le refuse pour version périmée : **comportement assumé**, écrit au manuel (relire la page
  pour vérifier) et au registre (C-82-3c-31). (L3) titre d'un test qui disait « s'ajoutent » : corrigé. (L4) manuel
  « qui la remplace » : « qui la remplace ou l'efface s'il aboutit ». (L2) aucun test d'affichage de l'alerte
  `replay-lost` : noté, couvert par le modèle (test à trois envois). Remédiation hors code de production (un titre de
  test, le manuel, le registre). **Boucle de revue close** : P1 0/0/1/10 → P2 0/0/0/3 → P3 ciblée 0/0/1/0 → P4 ciblée
  0/0/1/2 → P5 ciblée 0/0/0/4. Gates du dernier commit de code (`6369c5705`) : Vitest 7773, check, lint, build verts ;
  E2E partiel 28/28 (port 3831). Les gardes Rust des catalogues sont rejouées au gate d'intégration de l'epic.
  Statut : **`done`**.
