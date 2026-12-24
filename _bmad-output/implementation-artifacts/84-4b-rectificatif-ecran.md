# Story 84-4b — Le décompte rectificatif, l'écran

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie, sur `epic/tva-4-depots` (tête 680a8a9b3 : Epics
81, 82, la partie « gels » de l'Epic 88 et quatre stories de l'Epic 83 fusionnées ; fiches 84-1, 84-2, 84-3a, 84-4a,
84-6a écrites). La fiche 84-3b (l'écran du dépôt, dont celle-ci est la suite) et la fiche 83-2b développée (l'écran du
décompte, `/vat`) n'existent pas encore sur la branche : ce que cette story en attend est à la section
« Dépendances », par les noms partagés du fichier d'epic et les noms que 83-2b fixe ; tout se recontrôle à l'étape 0
du développement (T0). Lignes citées : ce commit. Validation à lancer. -->
<!-- Annoté à la validation P2 (2026-12-07) : la fiche 84-3b existe désormais (`drafted`) ; ses surfaces (dossier
`lib/features/vat-returns/`, `vatReturnStatusLabel`, `vatReturnKindLabel`, `canWriteVatReturns`, `VatFilingPanel`,
`VatReturnFileDialog` et son `notice`, `VatBooksLockProposal`, `onStale`, l'aide E2E `fileVatReturnViaApi`, la spec
`vat-returns.spec.ts`, les libellés d'auteur `filedByLabel` / `reopenedByLabel`) sont reprises ci-dessous par leur nom.
La règle C-0-12 (réouverture permise après une concordance déposée, avec avertissement) et C-0-14 remplacent ce que la
fiche disait de la concordance. -->


## Story

En tant qu'**assujetti à la TVA (ou son comptable) qui a déposé le décompte d'une période et y trouve une erreur**,
je veux, **depuis l'écran du décompte**, que l'Administrateur **rouvre** la dernière version déposée avec un motif, que
je **prépare le rectificatif** de la période après avoir corrigé l'écriture à sa vraie date, que je voie **l'écart,
chiffre par chiffre**, avec la version déposée, puis que je **dépose** le rectificatif,
afin de corriger l'erreur comme la loi le demande (art. 129 OTVA) sans jamais perdre ce qui a été déposé avant :
chaque version de la période reste lisible dans son **historique**, avec ses chiffres et son XML.

- Epic **84** (« Les décomptes TVA déposés », TVA-4 de la conception), story **84-4b** du découpage du kickoff
  (C-0-6) : l'écran ; le serveur est 84-4a. Fichier d'epic : `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`.
- **Modules touchés** (règle de splitting préventif) : `frontend` (dossier de l'écran du dépôt de 84-3b, page `/vat`
  de 83-2b, fiche d'écriture, recodage), `kesh-i18n` (quatre catalogues), et le manuel FR sous `docs/`. **Deux
  modules** (`frontend` est un paquet npm, `kesh-i18n` une crate ; `docs/` n'est pas un module — reprise croisée
  « décompte des modules ») : sous le seuil, sans dérogation. Aucune ligne Rust de production (`kesh-api`, `kesh-db`, `kesh-core` inchangés).
- **Aucune migration**, **aucun changement de contrat de l'API** (l'écran consomme les routes de 84-3a et 84-4a telles
  quelles). `docs/api-external.md` ne change pas (T9 le vérifie).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Contrôles visibles** : oui (boutons, dialogue, statut, tableau du delta, historique) → captures d'écran (AC-17).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 4 et § 6.1 ; fiche 84-4a.

1. **Erreur trouvée en cours d'année** (§ 4) : « décompte rectificatif de la période, `typeOfSubmission = 2` :
   réouverture par l'Administrateur avec motif, correction écrite **à sa vraie date dans la période**, nouveau dépôt de
   la période entière, qui se substitue au précédent ; nouvelle version figée, l'ancienne passe `superseded` et reste
   lisible avec son XML et ses pièces ; « la dernière correction déposée fait foi » ».
2. **Ajustement** (avoir, rabais, escompte, perte sur débiteur, art. 41 LTVA) : écriture codée datée de la période où
   elle est comptabilisée, **sans geste particulier** ; « ce qui distingue un ajustement d'une erreur, c'est la date de
   l'écriture » (§ 4). L'écran ne propose donc la réouverture que comme voie de l'erreur, et le manuel dit les deux.
3. **La réouverture** (§ 6.1) : Administrateur, avec motif, audit ; elle « dégèle les écritures de la période, et
   seulement elles. Le dépôt suivant refige la période, et l'historique garde chaque version ».
4. **Erreur trouvée à la clôture** : concordance annuelle (84-5), qui « ne se corrige plus » (aucun rectificatif d'une
   concordance, aucune seconde concordance). **Une concordance déposée ne ferme pas la réouverture d'une période de
   l'année** (C-0-12 ; conception § 4, « Erreur plus ancienne » ; art. 72 al. 2 LTVA) : la période se rouvre encore,
   avec un **avertissement** (notice `ANNUAL_RECONCILIATION_FILED`, 84-4a AC-5 et AC-6) qui montre ce que la
   concordance a déjà déclaré pour la période (`declaredDelta`) et dit le risque de déclarer deux fois la même
   différence. **Aucune période ne reste rouverte après le dépôt d'une concordance** (C-0-16) : les versions de l'année
   encore `reopened` y sont regelées (`reopened → filed`, leurs corrections déclarées par la concordance, C-0-14) ; une
   erreur trouvée ensuite se corrige en **rouvrant de nouveau** la période (C-0-12).
5. **Signaler, jamais bloquer, sauf certitude** (consignes) : les `notices` de la réouverture et du rectificatif
   (verrou de période, exercice clos, concordance déposée, prescription probable ou absolue) s'affichent ; l'écran ne
   lève rien d'office.

## Contexte au code (relevé à la tête 680a8a9b3)

- **Le modèle du dialogue de levée avec motif** — la réouverture d'exercice, `frontend/src/routes/(app)/settings/fiscal-years/+page.svelte` :
  état `:91-98`, `isAdmin` `:105`, contrôle client du motif **miroir du serveur** (`trim()` puis nombre de scalaires
  Unicode, 500 au plus, clés `error-fiscal-year-reopen-motif-empty` / `-too-long`) `:107-125`, ouverture et envoi
  `:392-426` (`errorMessageOf`, notification de succès), dialogue `:848` et suivantes. Et le dialogue de levée d'un gel
  de compte (Epic 88) : `frontend/src/lib/features/accounts/AccountUnfreezeDialog.svelte` (props `open`,
  `onOpenChange`, `submitting`, `errorMsg`, `onConfirm` ; saisie remise à zéro à chaque ouverture par `$effect` ;
  `escapeKeydownBehavior` et `interactOutsideBehavior` à `ignore` pendant l'envoi ; erreur du serveur en `role="alert"` ;
  motif obligatoire). **Le dialogue de cette story reprend ce composant-là comme patron** (composant à part, le parent
  appelle l'API et rend le refus) — C-4b-1.
- **Les refus du serveur sont traduits par le serveur** : `errorMessageOf(err, repli?)`
  (`frontend/src/lib/shared/utils/error-message.ts`) rend le `message` d'une `ApiError` tel quel ; `isApiError`
  (`api-error.ts`) donne `code`, `status`, `details`. Les raisons de `VAT_RETURN_NOT_REOPENABLE` et
  `VAT_RETURN_NOT_CORRECTABLE` ont leur message serveur par raison (84-4a AC-3, AC-8, AC-21) ; l'écran n'en recopie pas
  le texte, il y ajoute **l'action** (AC-10).
- **L'issue inconnue** d'un geste qui écrit : `isUnknownOutcome` (`frontend/src/lib/shared/utils/unknown-outcome.ts`) —
  réponse non parvenue (`TIMEOUT`, `NETWORK_ERROR`, 502, 504) ; la réouverture et le dépôt portent une `version`, un
  rejeu rend `409` : l'écran relit l'état au lieu de rejouer (AC-11).
- **Conflit de version** : `409 OPTIMISTIC_LOCK_CONFLICT` (patron de relecture : `lib/features/settings/company-conflict.ts`,
  en-tête) — ici, rien n'est saisi d'autre que le motif : on relit, on garde le motif, on le dit (AC-11).
- **Les rôles** : `Role = 'Admin' | 'Comptable' | 'Consultation'` (`frontend/src/lib/shared/types/user.ts:3`),
  `authState.currentUser?.role` (patron `fiscal-years/+page.svelte:102-105`).
- **La cause d'un gel sur la fiche d'écriture** — `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte` :
  `freezeNotice` (`:481`) rendu `:741-752` (`edit-permission-notice`, `-cause`, `-others`) ; texte par
  `freezeCauseLabel` (`lib/features/journal-entries/edit-permission-messages.ts:17`) et `editPermissionNotice`
  (`:104`). 84-2 remplace la cause inerte `VAT_RETURN_FILED` par `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED`, avec
  `details { vatReturnId, periodStart, periodEnd }` (fiche 84-2 AC-10) ; 84-3b rend la cause au formulaire d'écriture.
  **Le remède** (rouvrir le décompte) est laissé à cette story par 84-2 (« le remède, rouvrir le décompte, vient avec
  84-4b »).
- **Le remède des gels au recodage** : `VAT_RECODING_REMEDY_LABELS` et `remedeGel`
  (`lib/features/vat-recoding/vat-recoding.ts:475-491`, clés `vat-recoding-remedy-<suffixe>`) — aucune entrée pour les
  causes de TVA (84-2 : `remedeGel` rend `null` pour elles ; `vat-recoding.test.ts:412` et suivantes).
- **Propriété des clés i18n** : `frontend/scripts/lint-i18n-ownership.js:170-178` — dans `lib/features/<dossier>/`,
  seules les clés `<dossier>-*` (et les espaces globaux `error-`, `common-`, … `:16`) ; `sitesTotal` de
  `frontend/src/lib/shared/i18n-keys.test.ts:1606` (4798 à ce commit) se **recompte** (garde).
- **Montants** : chaînes décimales de l'API, `formatReportAmount` (`lib/features/reports/reports.api.ts:310`) ; aucun
  calcul côté client (le delta vient du serveur, 84-4a AC-11). Dates : `formatSwissDate`, `formatSwissDateTime`
  (`lib/shared/utils/swiss-date.ts:67`, `:79`).
- **Téléchargement** : `parseContentDispositionFilename` et `triggerDownload` (`lib/shared/utils/download.ts:26`, `:65`).
- **E2E** : `frontend/tests/e2e/journal-entry-vat-codes.spec.ts` (`seedTestState('with-company')` `:31`,
  `capturePath` `:34`, `authedApiContext`, `retirerInscriptions`, jeu suisse `:153`, inscription `:202`) ;
  `helpers/api-fixtures.ts` (`createUser` `:37`, `todayInZurich` `:527`, `createJournalEntryWithLinesViaApi` `:241`) ;
  `journal-entry-freezes.spec.ts` (cause de gel sur la fiche, `:107-140`).
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\subsection{Décompte TVA}`
  `\label{sec:decompte-tva}` (`:521`) ; macro `\keshscreenshot{<png>}{<légende>}` (`docs/manual/fr/user-manual.tex:15`),
  figures dans `docs/manual/fr/screenshots/`.

## Critères d'acceptation

### La période déposée et la réouverture

**AC-1 — « Rouvrir » sur la version déposée, pour l'Administrateur seul.** Sur l'écran du décompte (`/vat`, 83-2b),
dans le panneau de dépôt de la période choisie (84-3b), quand le statut de dépôt de la période est `filed`
(`periods[].filing.status` de `GET /api/v1/vat-returns?year=`, 84-3a AC-7) et que la version courante est de
`kind ∈ {initial, correction}` : un bouton **Rouvrir…** (`data-testid="vat-return-reopen"`), rendu **seulement** pour
`role === 'Admin'`. Comptable et Consultation ne le voient pas (aucun bouton désactivé, aucune phrase qui le promet) ;
le Comptable lit à sa place une ligne `vat-returns-reopen-ask-admin` (« Pour corriger ce décompte, un administrateur
doit le rouvrir. »). Une version `kind = annual` n'offre jamais le bouton ; une concordance `filed` pour l'année
ne retire **pas** le bouton d'une période (C-0-12 : avertissement de l'AC-2, notice de l'AC-5). La règle est **une fonction pure**
`periodCorrectionActions(filing, current, role)` → `{ reopen, prepareCorrection, fileCorrection, askAdmin }`
(fichier `vat-returns-correction.ts` du dossier de 84-3b), testée sur la table complète statut × rôle × `kind`. Les
gestes ouverts au Comptable (préparer, déposer, supprimer) se décident par **`canWriteVatReturns(role)`** de 84-3b
(`vat-returns-access.ts`, « seule condition d'écriture du dossier », 84-3b AC-1) ; seul Rouvrir ajoute `role ===
'Admin'` — aucune copie en ligne du test de rôle. Le panneau est `VatFilingPanel.svelte` de 84-3b (repère
`<!-- 84-4b : rouvrir, historique -->`).
**D'où viennent ses entrées** (le `filing` de 84-3a AC-7 ne porte ni `kind`, ni `version`, ni les champs de
réouverture) : `filing` est `periods[].filing` ; `current` est l'**entrée de `returns[]`** (même réponse de
`GET /api/v1/vat-returns?year=`) dont l'`id` vaut `filing.currentReturnId` (`null` si cet identifiant est nul : statuts
`none` et `draft`), avec ses champs `kind`, `version`, `reopenedAt`, `reopenedBy`, `reopenReason` (84-3a AC-7 complété
par 84-4a AC-16). Le verrou envoyé à `POST …/reopen` est `current.version` (`lockVersion`), jamais une valeur gardée
d'une lecture plus ancienne : le dialogue la relit à son ouverture. Une `current` introuvable dans `returns[]` alors que
`currentReturnId` est non nul est un état incohérent : aucun geste offert, bouton **Relire** (`vat-return-reload`).

**AC-2 — Le dialogue de réouverture.** Composant `VatReturnReopenDialog.svelte` (patron `AccountUnfreezeDialog.svelte`,
C-4b-1). Titre `vat-returns-reopen-title` (« Rouvrir le décompte { $period } », libellé de période par
`vatFormPeriodLabel` de 83-2b, jamais un second gabarit), puis, **avant** le motif, ce que la réouverture fait et ne fait
pas, en trois phrases (clés `vat-returns-reopen-effect-unfreeze`, `-effect-only-period`, `-effect-refile`) :
- « Les écritures que ce décompte compte, et les lignes codées datées de la période, redeviennent modifiables. »
- « Les autres périodes déposées restent gelées ; les autres gels (verrou de période, exercice clôturé, gel de compte)
  s'appliquent toujours. »
- « La période reste rouverte jusqu'au dépôt d'un décompte rectificatif ; la version déposée reste lisible dans
  l'historique. Une réouverture ne s'annule pas sans déposer. » (limite Q-4a-1).
Si `returns[]` de l'année porte une version `kind = annual` au statut `filed` (concordance déposée, 84-5), une
quatrième phrase, `vat-returns-reopen-effect-annual` : « Une concordance annuelle est déposée pour cette année : la
période se rouvre quand même, mais la concordance a pu déclarer déjà une part de la correction. » — un avertissement,
le bouton reste offert (C-0-12) ; la notice de la réponse le redit (AC-5).
Un champ **Motif (obligatoire)** (`textarea`, `data-testid="vat-return-reopen-motif"`), contrôle client miroir du
serveur (84-4a AC-2) : `trim()` non vide, au plus 500 scalaires Unicode du motif **trimé** (`[...motif.trim()].length`),
messages par les clés **globales du serveur** `error-vat-return-reopen-motif-empty` / `-too-long` (84-4a AC-21,
réemployées, non doublées) ; le bouton **Rouvrir** (`vat-return-reopen-confirm`) est désactivé tant que le contrôle
échoue ou pendant l'envoi. La saisie se remet à zéro à chaque ouverture **sauf** après un conflit de version (AC-11).
Pendant l'envoi : ni Échap ni clic extérieur ne ferment, pas de bouton de fermeture.

**AC-3 — L'envoi.** `POST /api/v1/vat-returns/{id}/reopen`, corps `{ version, motif: motif.trim() }` (`version` : le
verrou optimiste de la version, jamais `revision` — C-0-4), par une fonction `reopenVatReturn(id, req)` du fichier
d'API du dossier (`vat-returns.api.ts` de 84-3b, étendu). Succès : le dialogue se ferme, une notification
`vat-returns-reopened` (« Décompte rouvert. »), l'écran **relit** la liste de l'année et la version (aucune
mise à jour optimiste de l'état local). Échec : le message du serveur dans le dialogue (`role="alert"`,
`vat-return-reopen-error`), plus l'action de l'AC-10.

**AC-4 — Le statut « rouverte » : celui de 84-3b, non recopié.** Le badge « Rouverte » (vue d'ensemble, 84-3b AC-3) et
la ligne « Rouverte le { $date } par { $author } : { $reason } » de la version rouverte (84-3b AC-10 : `reopenedAt` en
date et heure suisses, **`reopenedByLabel`** rendu par le serveur, motif échappé) sont **ceux de 84-3b** : cette story
n'en écrit ni le gabarit ni la clé, elle les **voit** apparaître après sa réouverture (test de la page). Les libellés de
statut et de nature sont les fonctions de 84-3b, `vatReturnStatusLabel` (qui couvre `superseded` : « Remplacée ») et
`vatReturnKindLabel` (`vat-returns-labels.ts`, `switch` littéraux, C-3b-8) — aucune seconde table. **Auteurs** : le
serveur rend un libellé (`filedByLabel`, `reopenedByLabel` ; 84-3b C-3b-11, reprise croisée « libellés d'auteur »),
car la liste des utilisateurs (`GET /api/v1/users`) est réservée à l'Administrateur (`admin_routes`,
`lib.rs:333-337`) ; l'écran ne lit jamais cette liste. Libellé nul (utilisateur supprimé, ou champ non livré à T0) :
la variante sans nom de 84-3b (« Déposé le { $date } »), et, pour la réouverture et l'historique, la variante sans nom
de cette story (`vat-returns-reopened-no-user`, « Rouverte le { $date } : { $reason } », seulement si 84-3b n'en livre
pas une ; colonne « par » vide) — jamais un identifiant brut ni un nom inventé (C-4b-10).

**AC-5 — Ce que Kesh signale à la réouverture et au rectificatif.** Les `notices` de la réponse de réouverture
(84-4a AC-6, liste fermée de **cinq** codes : `BOOKS_LOCK_COVERS_PERIOD` `{ booksLockedThrough, periodEnd }`,
`FISCAL_YEAR_CLOSED_IN_PERIOD` `{ fiscalYearNames }` (liste), `ANNUAL_RECONCILIATION_FILED`
`{ year, annualReturnId, filedAt, declaredDelta }` (`declaredDelta` = `[{ box, amount }]`, chiffres non nuls que la
concordance a déclarés pour la période, calculé par 84-5 ; arbitrage A2 de l'harmonisation),
`PRESCRIPTION_LIKELY` `{ year, prescribedFrom }`, `PRESCRIPTION_ABSOLUTE` `{ year, absolutelyPrescribedFrom }`),
celles de la réponse `201` de la création du rectificatif (84-4a AC-8 : `ANNUAL_RECONCILIATION_FILED`,
`PRESCRIPTION_*`) et celles de la réponse du dépôt du rectificatif (`POST /{id}/file`) s'affichent en `role="status"` sous le statut (`vat-return-reopen-notices`), une phrase par code par
**une fonction `vatReturnNoticeLabel(notice)`** de `vat-returns-labels.ts` (`switch` littéral sur le code, comme les
libellés de 84-3b, C-3b-8 : aucun site de gabarit neuf ; clés `vat-returns-notice-<code en kebab>` écrites en
entier), avec la liste des codes connus exportée (`VAT_RETURN_NOTICE_CODES`) et testée contre les cinq codes de
84-4a. **Arbitrage A7 de l'harmonisation** : 84-5 ajoute à cette liste son code `PERIOD_REOPENED` et sa clé
`vat-returns-notice-period-reopened` (sa notice ne sort que de la concordance, jamais d'une réponse de cette story) ;
le test de la liste compare donc l'export à un littéral de ces cinq codes (84-5 y ajoute le sien et met le littéral à
jour dans sa propre story), et la phrase générique `vat-returns-notice-unknown` couvre tout code non livré. Variables : dates en forme suisse, noms d'exercice joints par la virgule. Chaque phrase dit **quoi faire** :
lever le verrou de période (lien vers *Paramètres* → *Verrou de période*) ; rouvrir l'exercice (lien vers
*Paramètres* → *Exercices*) ; **concordance déposée** : « Une concordance annuelle est déposée pour { $year } ; elle a
pu déclarer déjà une part de cette correction. Le rectificatif déclarera l'écart entier avec la version remplacée :
assurez-vous de ne pas déclarer deux fois la même différence. », suivi de **ce que la concordance a déjà déclaré pour
la période** — `declaredDelta`, une ligne par élément dans l'ordre servi : libellé du chiffre (même fonction de
résolution des libellés de chiffre de 83-2b que l'AC-8) et montant en forme suisse (`formatReportAmount`, chaîne
servie, aucun calcul) ; **rien** si `declaredDelta` est vide —, et un lien « Voir la concordance » vers
`/vat?returnId=<annualReturnId>` (AC-14) ; prescription probable ou absolue (aucun lien ; l'absolue : « aucune
interruption ne la prolonge »). Paramètres servis en plus de ceux nommés : ignorés sans erreur. Un code inconnu →
phrase générique `vat-returns-notice-unknown` et `console.warn` (jamais muet, jamais une clé brute). Les notices de la
réponse du dépôt (`POST /{id}/file`, rendues par 84-4a pour un rectificatif) s'affichent par la même fonction. Les notices restent affichées tant que l'écran
garde la réponse ; une relecture ultérieure ne les recalcule pas (le serveur ne les rend qu'au geste) : l'écran le dit
au manuel. **Aucun geste n'est fait d'office.**

### Le rectificatif

**AC-6 — « Préparer le rectificatif ».** Période `reopened` **sans** brouillon (`filing.draftId` nul) : bouton
**Préparer le rectificatif** (`vat-return-prepare-correction`), Comptable et Administrateur, précédé d'une phrase
`vat-returns-prepare-correction-hint` (« Corrigez d'abord les écritures de la période, à leur vraie date ; le
rectificatif reprend alors la période entière telle que le grand livre la donne. »). Clic →
`POST /api/v1/vat-returns/{reopenedId}/corrections`, corps `{ version }` de la version rouverte
(`createVatReturnCorrection`, 84-4a AC-8) ; `201` → l'écran relit et affiche le brouillon (AC-7). Refus
`VAT_RETURN_NOT_CORRECTABLE` (raison unique `not_reopened`) ou `VAT_RETURN_DRAFT_EXISTS` (84-4a AC-8 étapes 3 et 4) :
message serveur et action de l'AC-10 (`VAT_RETURN_DRAFT_EXISTS` → bouton « Voir le brouillon »). Les `notices` de la
réponse `201` s'affichent (AC-5). Consultation : aucun bouton.
**Période rouverte de nouveau après une concordance déposée** (C-0-16, C-0-12) : aucune période ne reste rouverte
après le dépôt d'une concordance (les versions encore `reopened` y sont regelées) ; une période `reopened` d'une année
dont `returns[]` porte une concordance `filed` a donc été rouverte **après** elle. Une phrase
`vat-returns-prepare-correction-annual` précède alors le bouton : « Une concordance annuelle est déposée pour cette
année ; elle a pu déclarer déjà une part de cette correction. Le rectificatif déclarera l'écart entier avec la version
remplacée. » — **signaler, non bloquer** : le bouton reste offert. Le détail de ce que la concordance a déclaré pour la
période (`declaredDelta`) vient de la notice `ANNUAL_RECONCILIATION_FILED` de la réouverture et de la création du
rectificatif (AC-5) ; un refus du serveur, s'il en pose un, se rend par l'AC-10 (raison absente du tableau → message
serveur seul). Q-4b-4.

**AC-7 — Le brouillon rectificatif à l'écran.** Période `reopened` **avec** brouillon : le panneau montre le brouillon
comme 84-3b montre un brouillon initial (mêmes composants : chiffres de l'instantané, XML téléchargeable, brouillon
périmé et accusé, suppression du brouillon, « J'ai déposé ce décompte » et sa confirmation) — **sans second
composant** (DRY, D-3) —, avec trois différences seulement :
1. le titre est **celui de 84-3b** pour un brouillon `correction` (« Brouillon du rectificatif — version
   { $revision } », 84-3b AC-5 ; aucun second gabarit) ; cette story y ajoute seulement le rappel de la version
   remplacée (« remplace la version { $previous } déposée le { $date } », `vat-returns-correction-replaces`,
   `previous` = `delta.previousRevision`, date = `filedAt` de l'entrée de `returns[]` d'id `supersedesId`) ;
2. le **delta** (AC-8) s'affiche au-dessus des chiffres ;
3. la confirmation du dépôt (`VatReturnFileDialog.svelte` de 84-3b) reçoit, par sa propriété **`notice`** (snippet
   rendu à l'étape 1, 84-3b AC-1), la phrase `vat-returns-file-correction-warning` (« La version { $previous } sera
   remplacée : elle restera lisible dans l'historique, mais ne fera plus foi. ») et le rappel que le fichier à envoyer
   est un **rectificatif** (type 2 du portail).
Supprimer le brouillon rectificatif laisse la période **rouverte** ; l'écran revient à l'état de l'AC-6.

**AC-8 — Le delta par chiffre.** Composant `VatReturnDelta.svelte`, alimenté **par le seul champ `delta`** de
`GET /api/v1/vat-returns/{id}` (84-4a AC-11 : `supersededId`, `revision`, `previousRevision`, `figures`,
`suppliesPerRate`, `acquisitions`, `totals` — aucun `amountDue`) — aucun calcul côté client, aucune soustraction (C-4b-3).
`delta.supersededId` désigne la version comparée et vaut `supersedesId` du détail : même lien, deux noms fixés par
84-4a (l'écran lit l'un ou l'autre, jamais les deux comme deux versions). Tableau `vat-return-delta` : une ligne par élément de
`delta.figures` **dans l'ordre servi**, colonnes chiffre (libellé du chiffre **par la fonction de résolution des
libellés de chiffre de 83-2b** : `formBoxLabel` pour un chiffre de code, `VAT_FORM_BOX_LABELS` pour un total du
formulaire, `vatCategoryLabel` pour une ligne 3xx ou 38x — 83-2b AC-4 ; si 83-2b n'en exporte pas une seule fonction,
T0 l'y fait exporter, jamais une seconde sélection écrite ici), « Déposé (v{ $previous }) », « Rectificatif
(v{ $revision }) », « Écart » ; écart affiché **signé** (`+` explicite pour un écart positif, fonction pure
`formatSignedAmount` de `vat-returns-correction.ts`, sur la chaîne, sans `Number`, les chiffres par
`formatReportAmount` ; T0 vérifie qu'aucun formateur signé de chaînes décimales n'existe déjà — `formatSignedUnits` de
`reconciliation/group-settlement.ts:67` travaille sur des `bigint`, il n'est pas réemployable tel quel), ligne mise en évidence si l'écart
n'est pas nul (`data-delta="nonzero"`) ; puis les lignes par taux (`suppliesPerRate`, `acquisitions`) dont la base ou
l'impôt a changé ; puis les totaux `taxDue`, `inputTax`, `payable`, `payableRounded` (libellés par les chiffres 399, 479,
500, 510 de 83-2b, constantes nommées `VAT_FORM_BOX_TAX_DUE`, `VAT_FORM_BOX_INPUT_TAX`, `VAT_FORM_BOX_PAYABLE`,
`VAT_FORM_BOX_CREDIT` — aucun numéro en dur ; `acquisitionBase` et `acquisitionTax` servis ne sont pas affichés, leurs
chiffres sont déjà dans `figures`). **Aucun montant confirmé** : 84-4a ne sert pas de `amountDue` dans le delta
(AC-11 de 84-4a ; C-0-9, C-0-11 : `amount_due` reste `NULL`) ; le type n'en déclare pas (C-4b-12). Les en-têtes
« Déposé » et « Rectificatif » portent `delta.previousRevision` et `delta.revision`. **Aucun écart** sur aucun élément → la phrase `vat-returns-delta-none` (« Aucun écart avec la version déposée : le rectificatif ne change
aucun chiffre. ») et le tableau replié. Une phrase fixe sous le tableau : `vat-returns-delta-not-booked` (« L'écart
n'est pas comptabilisé par Kesh : l'écriture de décompte viendra avec la comptabilisation du décompte. ») (C-0-3).
Le delta s'affiche aussi à la lecture d'une version `correction` **déposée ou remplacée** (AC-13) ; jamais pour un
`initial`.

**AC-9 — Après le dépôt du rectificatif.** Au succès du dépôt (chemin commun de 84-3b), l'écran relit : la période est
`filed` à la `revision` du rectificatif, l'historique (AC-12) montre l'ancienne version **Remplacée** et la nouvelle
**Déposée** ; la proposition d'avancer le verrou de période de 84-3b (`booksLock`) s'affiche comme pour un premier
dépôt. Test Vitest : la relecture est appelée, aucune donnée locale n'est modifiée à la main.

### Refus, conflits, issues inconnues

**AC-10 — Les refus traduits, et l'action qui suit.** Le message est celui du serveur (`errorMessageOf`) ; l'écran
ajoute **une** action par cas, par une fonction pure `correctionRefusalAction(err)` → `{ kind, … } | null`, testée sur
chaque cas :

| Refus (84-4a) | Action à l'écran |
|---|---|
| `VAT_RETURN_NOT_REOPENABLE` `superseded` | bouton « Ouvrir la version déposée » → la version courante de la période (relecture) |
| `… already_reopened` | relecture de la période (elle est déjà rouverte), dialogue fermé |
| `… not_filed` | relecture (la version visée est un brouillon) |
| `… annual_not_correctable` | aucune (le bouton n'est jamais offert sur une concordance ; défense) |
| `VAT_RETURN_DRAFT_EXISTS` (code propre, 84-3a AC-14 ; non une raison de `NOT_CORRECTABLE`) | bouton « Voir le brouillon » (`details.existingId`) |
| `VAT_RETURN_NOT_CORRECTABLE` `not_reopened` | relecture |
| `VAT_RETURN_ALREADY_FILED` `{ existingId, status, revision }` (84-3a ; dépôt concurrent du brouillon rectificatif) | relecture de la période, qui montre la version déposée |
| `OPTIMISTIC_LOCK_CONFLICT` | AC-11 |
| `403` (rôle retiré entre-temps) | relecture de l'utilisateur courant et de l'écran ; le bouton disparaît |
| `404 VAT_RETURN_NOT_FOUND` (`{ vatReturnId }`, autre société comprise ; C-0-10) | phrase `vat-returns-version-not-found` et retour à la vue de la période |

Les raisons de `VAT_RETURN_NOT_REOPENABLE` sont les **quatre** de 84-4a AC-3 (`not_filed`, `already_reopened`,
`superseded`, `annual_not_correctable`) ; **une concordance déposée n'est pas une raison de refus** (C-0-12) : elle
donne la notice de l'AC-5. Une raison absente du tableau → aucune action, message serveur seul (jamais d'exception). Le libellé de la raison
n'est jamais recopié à l'écran : seul le message serveur dit pourquoi.

**AC-11 — Conflit de version et issue inconnue.** *(Le serveur juge les **états** avant le verrou optimiste, 84-4a
AC-1 : une réouverture ou un dépôt concurrent change le statut, donc rend `VAT_RETURN_NOT_REOPENABLE` /
`VAT_RETURN_ALREADY_FILED`, traités à l'AC-10 ; `OPTIMISTIC_LOCK_CONFLICT` est la défense des cas où seul `version`
a bougé. Il se teste en Vitest, non en E2E.)* `409 OPTIMISTIC_LOCK_CONFLICT` à la réouverture : le dialogue reste
ouvert, **garde le motif saisi**, relit la version et affiche `vat-returns-conflict-reloaded` (« Le décompte a changé
depuis l'ouverture de cette fenêtre ; il a été relu. Vérifiez son état avant de confirmer. ») ; si la version relue
n'est plus `filed`, le dialogue se ferme et l'écran montre le nouvel état. Au rectificatif et au dépôt : relecture et
même phrase dans le panneau. **Issue inconnue** (`isUnknownOutcome`) d'une réouverture, d'une préparation ou d'un dépôt :
pas de rejeu automatique ; phrase `vat-returns-unknown-outcome` (« La réponse n'est pas parvenue ; Kesh relit le
décompte pour savoir si le geste a été fait. ») et relecture ; si la relecture échoue aussi, le bouton **Relire**
(`vat-return-reload`) reste offert.

### L'historique

**AC-12 — La liste des versions d'une période.** Section **Historique** (`VatReturnHistory.svelte`,
`data-testid="vat-return-history"`) sous le panneau, rendue dès que la période a **au moins une version non brouillon**
(sinon absente), lue par `GET /api/v1/vat-returns?year={year}&period={period}` (filtre de 84-4a AC-16) : une ligne par
version, **dans l'ordre servi** (révision croissante), brouillon compris, colonnes : version (`revision`), nature
(`vatReturnKindLabel` de 84-3b), statut (`vatReturnStatusLabel` de 84-3b, `superseded` → « Remplacée »), déposée le /
par, rouverte le / par et motif (s'il y a lieu), « remplacée par la version { $n } » (`supersededById` résolu en
révision dans la même liste) ; pas de colonne de montant (`amountDue` reste nul dans cet epic, C-4b-12) ; « par » :
`filedByLabel` / `reopenedByLabel` de l'entrée, vide s'il est nul (AC-4) ; un lien **Lire** (`vat-return-history-open-{id}`) par version. La version
qui fait foi (statut `filed`) porte la mention `vat-returns-history-authoritative` (« fait foi »). Lecture pour **tous
les rôles**. Une erreur de lecture de l'historique n'empêche pas le reste de l'écran (message local, bouton Relire).

**AC-13 — Lire une version passée.** **Lire** ouvre la version dans la vue en lecture seule d'un décompte déposé de
84-3b, **`VatReturnFiledView.svelte`** (propriété `vatReturn`), **livrée par 84-3b** et **réemployée** ici telle
quelle (D-3 ; arbitrage A4 de l'harmonisation, C-4b-13), alimentée par `GET /api/v1/vat-returns/{id}` et `GET …/{id}/lines` : en-tête « Version { $revision } —
{ statut } », dates de dépôt et, pour une version rouverte ou remplacée, de réouverture avec son motif ; **les chiffres
de l'instantané** (jamais ceux du grand livre courant ; test : après le rectificatif, les chiffres de la version 1
lus à l'écran égalent ceux de `GET /{id1}` et diffèrent du formulaire courant) ; le delta (AC-8) si c'est un
rectificatif ; le bouton **Télécharger le XML** de 84-3b (`GET …/{id}/xml`, nom de fichier par `Content-Disposition`,
suffixe `-rectificatif` du serveur pour un rectificatif) et, si le compte rendu du téléchargement dit
`matchesFiledSha256: false`, la phrase de 84-3b qui renvoie à la pièce `xml_sent` (C-3a-17). **Aucun geste d'écriture**
n'est offert sur une version `superseded` (ni Rouvrir, ni dépôt, ni suppression) ; sur une version `reopened`, le
panneau de la période (AC-6, AC-7) porte les gestes, non la vue de la version. Un bouton **Retour à la période**
(`vat-return-version-back`) ferme la vue.

**AC-14 — L'état dans l'adresse.** La version lue s'écrit dans l'adresse de `/vat` par un paramètre **`returnId=<id>`**
(identifiant d'un décompte déposé ; le nom `version` est écarté : c'est le verrou optimiste partout dans Kesh, C-0-4,
C-4b-11) ajouté aux deux fonctions pures de 83-2b (`parseVatFormUrl`, `buildVatFormSearch`, `vat-form-url.ts`), à la
fin de l'ordre canonique ; un `returnId` non entier ou ≤ 0 est ignoré (règle des invalides de 83-2b,
`parsePositiveSafeInt`). Ouvrir `/vat?returnId=<id>` seul : l'écran lit la version, en déduit `year` et `period`, et les
écrit dans l'adresse (`replaceState`, sans entrée d'historique en plus). **Ce que l'écran montre selon la version
désignée** : si c'est la version **courante** de sa période (`filing.currentReturnId`) ou son brouillon
(`filing.draftId`), c'est la **vue de la période** (le panneau et ses gestes, AC-1 à AC-9), `returnId` est retiré de
l'adresse (`replaceState`) ; sinon (version `superseded`, ou **concordance annuelle** `kind = annual`, période 0, qui
n'a pas de ligne dans `periods[]`) c'est la **vue de la version** en lecture seule (AC-13, sans aucun geste ; pour une
concordance, `period` n'est pas écrit dans l'adresse, seule l'année l'est), `returnId` reste dans l'adresse. Quand
84-5 livre l'écran de la concordance, elle peut y renvoyer une concordance (D-5). **Retour** du navigateur depuis la vue d'une version revient à la période (patron
Epic 55/56, `installReturnScroll`). Une version d'une autre société ou inconnue → `404 VAT_RETURN_NOT_FOUND` → AC-10. Tests :
`vat-form-url.test.ts` étendu (`build(parse(u)) === u` avec `returnId`, et sans lui pour toute adresse existante), et
Vitest de la page (les trois cas : courante, brouillon, remplacée).

### La fiche d'écriture et le recodage : le remède

**AC-15 — Le remède d'un gel de TVA.** Sur la fiche d'écriture (`journal-entries/[id]/+page.svelte:741-752`), quand
une cause `VAT_RETURN_FROZEN` ou `VAT_PERIOD_FILED` figure dans `editPermission.freezes` (cause principale ou
« Aussi »), avec `details.vatReturnId` : un lien **Voir le décompte déposé** (`journal-entries-freeze-vat-return-link`,
`data-testid="edit-permission-vat-return-link"`) vers `/vat?returnId=<vatReturnId>`, et la phrase
`journal-entries-freeze-vat-return-remedy` (« Pour corriger cette écriture dans sa période, un administrateur rouvre
le décompte déposé de cette période ; sinon, passez une écriture correctrice datée d'une période ouverte. »). La
phrase nomme **le décompte de la période**, non « ce décompte » : la cause peut venir d'une concordance annuelle
(`vatReturnId` d'une version `annual`), qui ne se rouvre pas ; son gel se lève par la réouverture de la période
concernée (C-0-12). Test : une cause dont le `vatReturnId` désigne une concordance rend la même phrase et un lien vers
la vue de la version (AC-14). Fonction pure
`vatReturnFreezeOf(editPermission)` → `{ vatReturnId } | null` dans `edit-permission-messages.ts` (première cause de
TVA dans l'ordre du serveur), testée. Non rendu pour Consultation (règle existante du bloc, `:738-740`). Au recodage,
`VAT_RECODING_REMEDY_LABELS` reçoit `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` (clés `vat-recoding-remedy-vat-return-frozen`,
`-vat-period-filed` : « Pour recoder cette écriture, un administrateur doit rouvrir le décompte de TVA de sa période. »),
`remedeGel` les rend, et `vat-recoding.test.ts` (bloc `remedeGel`, `:412`) passe de `null` à la phrase (test
rouge sans le code).

### RBAC, société, textes

**AC-16 — RBAC et société à l'écran.** Tableau de vérité (Vitest de `periodCorrectionActions` et de la page, E2E pour
les trois rôles) :

| Geste | Admin | Comptable | Consultation |
|---|---|---|---|
| Rouvrir | oui (`filed`, non `annual`) | non (phrase `ask-admin`) | non |
| Préparer le rectificatif, déposer, supprimer le brouillon | oui | oui | non |
| Historique, lire une version, télécharger son XML | oui | oui | oui |

Le serveur reste l'autorité (un `403` est rendu par l'AC-10). Société : celle de la session ; aucun identifiant de
société dans l'adresse ; un changement de société de session (s'il existe) relit l'écran.

**AC-17 — i18n, quatre locales.** Clés neuves dans `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc
`# Story 84-4b`, préfixe du dossier de l'écran du dépôt (`vat-returns-`, D-3 ; règle de propriété) : celles nommées
aux AC-1 à AC-14 (titre et effets du dialogue, dont l'effet « concordance déposée », variante sans nom de « rouverte
par » si 84-3b n'en livre pas, notices et repli, préparer et sa phrase « concordance », rappel de la version
remplacée, avertissement du dépôt, colonnes et phrases du delta, refus-actions, conflit, issue inconnue, historique,
« fait foi », version introuvable, retour), `journal-entries-freeze-vat-return-link`, `-remedy`,
`vat-recoding-remedy-vat-return-frozen`, `-vat-period-filed`. Les clés serveur (`error-vat-return-*`) et les libellés
de 83-2b et 84-3b (statuts, natures, badge et ligne « Rouverte », titres du brouillon et du dépôt d'un rectificatif)
sont **réemployés**, jamais doublés. Les notices passent par un `switch` littéral (AC-5, patron C-3b-8 : aucun site
de gabarit neuf) ; seule la table existante `VAT_RECODING_REMEDY_LABELS` (site dynamique `vat-recoding-remedy-…`)
gagne deux entrées, sa cardinalité aux gardes de `i18n-keys.test.ts` suivant la table exportée. `sitesTotal` est
**recompté** depuis la source (jamais additionné). Textes FR : phrases pour l'utilisateur ; aucun nom de code du jeu suisse ; aucun nom de personne.

### Manuel, captures, E2E

**AC-18 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
dans `sec:decompte-tva`, à la suite de « Déposer un décompte » (`sec:depot-tva`) : la sous-section **« Corriger un
décompte déposé »** (`\label{sec:decompte-tva-corriger}`), **créée par 84-4a avec les règles** (AC-22 de 84-4a), est
**complétée ici par l'écran** ; cette story ne crée ni ne renomme la sous-section ni son label. Ce qu'elle y ajoute dit,
dans cet ordre : (1) **ajustement ou erreur** — un avoir, un
rabais, un escompte, une perte sur débiteur s'écrit à sa date, dans une période ouverte, et entre dans le décompte de
cette période sans geste (art. 41 LTVA) ; une erreur se corrige dans sa période, par un décompte rectificatif
(art. 129 OTVA) ; (2) **le rectificatif pas à pas à l'écran** — Rouvrir (Administrateur, motif inscrit au journal
d'audit, ce qui se dégèle et seulement cela, les avertissements et ce qu'ils demandent), corriger l'écriture à sa vraie
date, Préparer le rectificatif (après la correction ; brouillon périmé sinon), lire l'écart, télécharger le XML (type
« rectificatif » du portail) et le déposer, « J'ai déposé ce décompte » : l'ancienne version passe « Remplacée » et la
période est de nouveau gelée ; (3) **l'historique** — chaque version, la version qui fait foi, lire une version passée
et son XML ; (4) **la concordance annuelle** — renvoi à la section de 84-5, et la règle (C-0-12) : après la
concordance déposée, une période de l'année **se rouvre encore**, avec un avertissement — la concordance a pu déclarer
déjà une part de la correction, le rectificatif déclare l'écart entier avec la version remplacée, à l'utilisateur de
ne pas déclarer deux fois la même différence, l'avertissement montrant ce que la concordance a déjà déclaré pour la
période ; la concordance elle-même ne se corrige plus ; les périodes encore rouvertes au dépôt de la concordance y sont
regelées, leurs corrections déclarées par elle (C-0-16, C-0-14), et une erreur trouvée ensuite se corrige en rouvrant
de nouveau la période ; (5) **limites** — une réouverture ne s'annule pas sans
déposer ; la prescription (relative ou absolue) est signalée, non contrôlée ; l'écart n'est pas comptabilisé ; les
avertissements ne s'affichent qu'au geste, non à une relecture. Les règles elles-mêmes sont celles qu'y a écrites
84-4a : ce complément ne les répète pas, il décrit l'écran. Figures `\keshscreenshot` d'au
moins quatre états (`01`, `04`, `05`, `07` de l'AC-19) : `tva-rectificatif-<état>.png` copiés dans
`docs/manual/fr/screenshots/` (données de démonstration). Le remède de la fiche d'écriture (AC-15) est dit en une
phrase au chapitre des écritures, là où 84-3b décrit la cause « décompte déposé ». Le prompt de revue nomme le manuel
(règle du `CLAUDE.md`) ; le PDF se contrôle à la release.

**AC-19 — Captures (thème clair).** Prises par la spec E2E (`capturePath`), une par état touché, rangées dans
`kesh-gate-logs/epic-tva/epic-84/e844b/captures/` (hors dépôt) et jointes au Dev Agent Record et au prompt de
revue : `01-periode-deposee-bouton-rouvrir` (Admin), `02-dialogue-reouverture-motif-vide`,
`03-dialogue-reouverture-refus` (`already_reopened`, réouverture faite dans le dos de l'écran), `04-periode-rouverte-avec-avertissements`,
`05-brouillon-rectificatif-et-ecart`, `06-confirmation-depot-rectificatif`, `07-historique-apres-depot`,
`08-lecture-version-remplacee`, `09-ecart-aucun`, `10-comptable-sans-rouvrir`, `11-consultation-historique`,
`12-fiche-ecriture-lien-decompte`.

**AC-20 — E2E neuf `frontend/tests/e2e/vat-return-correction.spec.ts`.** Un seul test séquentiel, `workers: 1`, état
partagé (patron `journal-entry-vat-codes.spec.ts`). **Mise en place par l'API** : `seedTestState('with-company')`,
jeu suisse, inscription, année **précédente** (`todayInZurich`, aucune date en dur) en `effective`, `quarterly`,
`agreed` ; codes retrouvés par genre, chiffre et catégorie (`GET /vat-codes`), jamais par nom ; une vente codée au
taux normal avec sa ligne de TVA au T1 ; brouillon et dépôt du T1 par l'API, par l'aide **`fileVatReturnViaApi(ctx,
year, period)`** de 84-3b (`frontend/tests/e2e/helpers/vat-form-fixtures.ts`, rend l'id ; seule aide « décompte
déposé » de l'epic, réemployée sans copie ni aide propre ; absente à T0 : écart signalé à l'orchestrateur) — les gestes
de 84-3b sont testés par sa spec. Parcours :
1. *(Administrateur)* `/vat?year=…&period=1` → statut « Déposée », bouton Rouvrir (capture 01) ; fiche de l'écriture
   comptée → cause de gel et lien « Voir le décompte déposé » (capture 12), clic → la vue de la période T1 (version 1,
   courante : `returnId` retiré de l'adresse, AC-14) ;
2. Rouvrir → dialogue, bouton désactivé motif vide (capture 02) ; motif de 501 scalaires → désactivé ; un motif
   valide → Rouvrir → « Rouverte », ligne « rouverte par », notices s'il y en a (capture 04) ; audit
   `vat_return.reopened` lu par l'API, motif trimé ;
3. **corriger l'écriture** : le `PUT` de l'écriture comptée, refusé avant la réouverture (`409 VAT_RETURN_FROZEN`, lu
   à l'étape 1 par l'API), passe maintenant (montant de la vente et de sa ligne de TVA modifiés par l'API, C-4b-6) ; la
   fiche de l'écriture ne montre plus la cause de TVA ;
4. Préparer le rectificatif → brouillon « version 2 » ; le delta à l'écran égale `GET /{id2}.delta` lu par l'API
   (chiffre 200 et chiffre de l'impôt, signés) (capture 05) ; XML téléchargé : `typeOfSubmission` = 2 dans le fichier,
   nom au suffixe `-rectificatif` ;
5. Déposer → confirmation avec l'avertissement de remplacement (capture 06) → « Déposée », révision 2 ; historique :
   v1 « Remplacée », v2 « Déposée — fait foi » (capture 07) ;
6. Lire v1 → chiffres de v1 égaux à `GET /{id1}`, différents de ceux de v2 ; XML de v1 au type 1 et
   `sha256(fichier) == xmlSha256` de v1 (capture 08) ; **Retour** du navigateur → la période ;
7. **refus** : dialogue de réouverture ouvert sur v2, puis réouverture de v2 par l'API dans le dos de l'écran,
   confirmation à l'écran → `409 VAT_RETURN_NOT_REOPENABLE` `already_reopened` (déterministe : l'état est jugé avant le
   verrou optimiste), message du serveur dans le dialogue, relecture, la période apparaît « Rouverte » (capture 03) ; un second
   rectificatif préparé **sans** correction → « Aucun écart » (capture 09), puis brouillon supprimé (la période reste
   rouverte) ;
8. *(Comptable, `createUser`)* : pas de Rouvrir, phrase « un administrateur doit le rouvrir », Préparer offert sur une
   période rouverte (capture 10) ; *(Consultation)* : historique et lecture, aucun geste (capture 11) ;
9. axe à zéro violation sur l'état peuplé (patron des specs existantes).
La réouverture après une concordance déposée (notice `ANNUAL_RECONCILIATION_FILED`, effet du dialogue, phrase de
l'AC-6) n'est pas atteignable avant 84-5 : testée en Vitest (AC-2, AC-5, AC-6) et ajoutée à cette spec par 84-5 (D-5). Spec ajoutée à la liste de l'E2E partiel du gate ; `docs/testing.md` § des échecs attendus
inchangé.

## Tâches

- [x] **T0 — Étape 0 : recontrôler les Dépendances** au code de la branche (83-2b développée et fusionnée ? 84-3b ?
      84-4a ? noms livrés : dossier, fichiers, composants, types, clés) et écrire au Change Log, ligne lue citée,
      chaque écart et sa résolution. Si 84-3b ou 84-4a n'est pas fusionnée dans `epic/tva-4-depots` : **arrêt**,
      signalé à l'orchestrateur. À relever en particulier, ligne lue citée : (i) les libellés d'auteur `filedByLabel` et
      `reopenedByLabel` livrés par 84-3a / 84-4a au détail **et** dans `returns[]` (AC-4, AC-12, C-4b-10 ; absents :
      variante sans nom, écart signalé) ; (ii) la fonction de libellé d'un chiffre de 83-2b, une seule (AC-8) ; (iii)
      la forme du `delta` de 84-4a (`previousRevision`, aucun `amountDue` ; AC-8, C-4b-12) ; (iv) le nom du paramètre
      d'adresse que 84-3b a pu déjà poser pour la lecture d'une version, à aligner sur `returnId` (AC-14, C-4b-11) ;
      (v) `VAT_RETURN_DRAFT_EXISTS` et `details.existingId` livrés par 84-3a (AC-6, AC-10) ; (vi) les surfaces de
      84-3b reprises ici (`canWriteVatReturns`, `vatReturnStatusLabel`, `vatReturnKindLabel`, `VatFilingPanel`,
      `notice` de `VatReturnFileDialog`, `VatBooksLockProposal`, `onStale`, `fileVatReturnViaApi` de
      `helpers/vat-form-fixtures.ts`) et la vue en lecture seule `VatReturnFiledView.svelte` livrée par 84-3b (AC-13,
      C-4b-13 ; absente : écart signalé, non extraite ici) ; (vii) les codes de notices et leurs `params` livrés par
      84-4a et 84-5 (AC-5 : `ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt, declaredDelta }`), et la regel
      des périodes rouvertes au dépôt de la concordance (C-0-16 ; AC-6, Q-4b-4). (tous AC)
- [x] **T1 — Tests d'abord** (rouges sans le code) : `vat-returns-correction.test.ts` (AC-1, AC-8 signe, AC-10,
      AC-16), `vat-returns-labels.test.ts` de 84-3b étendu (AC-5 : les cinq codes de 84-4a, repli, `declaredDelta` vide et non vide ; le code de 84-5 s'y ajoute avec sa story, A7), `VatReturnReopenDialog.test.ts` (AC-2, AC-3, AC-11), `VatReturnDelta.test.ts` (AC-8),
      `VatReturnHistory.test.ts` (AC-12, AC-13), `vat-form-url.test.ts` étendu (AC-14), test de la page `/vat`
      (AC-4 à AC-9, AC-14), `edit-permission-messages.test.ts` (AC-15), `vat-recoding.test.ts` (AC-15), gardes i18n.
- [x] **T2 — Fonctions pures et API** : `vat-returns-correction.ts` (`periodCorrectionActions`,
      `correctionRefusalAction`, `formatSignedAmount`) ; `vatReturnNoticeLabel` et `VAT_RETURN_NOTICE_CODES` dans
      `vat-returns-labels.ts` de 84-3b (étendu) ; `vat-returns.api.ts`
      (`reopenVatReturn`, `createVatReturnCorrection`, `listVatReturnsOfPeriod`) ; types (`delta`, `notices`, champs de
      l'historique) dans `vat-returns.types.ts`, miroir exact de 84-4a. (AC-1, AC-3, AC-6, AC-8, AC-10, AC-12)
- [x] **T3 — Composants** : `VatReturnReopenDialog.svelte`, `VatReturnDelta.svelte`, `VatReturnHistory.svelte` ;
      extension de `VatFilingPanel.svelte` de 84-3b (repère `<!-- 84-4b : rouvrir, historique -->`) et réemploi de
      `VatReturnFiledView.svelte` de 84-3b pour la vue d'une version (AC-6, AC-7, AC-9, AC-13, C-4b-13), sans composant
      parallèle. (AC-2 à AC-13)
- [x] **T4 — Adresse** : `returnId=` dans `vat-form-url.ts` (83-2b) et la page `/vat`. (AC-14)
- [x] **T5 — Remède** : fiche d'écriture (`vatReturnFreezeOf`, lien, phrase) et `VAT_RECODING_REMEDY_LABELS`. (AC-15)
- [x] **T6 — i18n** quatre locales, gardes et `sitesTotal` recompté. (AC-17)
- [x] **T7 — E2E et captures** : `vat-return-correction.spec.ts`, douze captures. (AC-19, AC-20)
- [x] **T8 — Manuel FR** (`.tex` et PNG, aucun PDF). (AC-18)
- [x] **T9 — `docs/api-external.md`** : relu contre ce que l'écran consomme ; aucune modification attendue (un écart
      est un défaut de 84-4a, signalé, non corrigé ici).
- [x] **T10 — Mutations** jouées et consignées (rouge constaté, code rétabli).
- [x] **T11 — Gates** au dernier commit de code : `front.sh 4b final` (check, lint-i18n-ownership, test:unit, build) ;
      E2E partiel (`place.sh 2 … e2e.sh 4b final <port> vat-return-correction.spec.ts` et les specs touchées :
      `journal-entry-freezes.spec.ts`, `vat-recoding.spec.ts`, et, **si elles existent à T0**, la spec de 84-3b
      (`vat-returns.spec.ts`) et celle de 83-2b (`vat-form.spec.ts`) — ni l'une ni l'autre n'existe à la tête
      680a8a9b3) ; aucune ligne Rust, mais
      **`nextest.sh 4b final` complet est exigé** : les quatre catalogues `.ftl` sont lus par des tests Rust
      (`crates/kesh-api/tests/textes_coherents.rs`, `vat_codes_libelles.rs`, `audit_label_registry.rs` et d'autres
      lisent `messages.ftl`). Chiffres déclarés tels qu'ils ont tourné.

## Dev Notes

### Ce que cette story ne fait pas

- Aucune route, aucune ligne Rust de production : la réouverture, le rectificatif, le delta, le filtre `period` et le
  type 2 du XML sont de 84-4a ; la liste, le détail, le XML, le dépôt et la suppression sont de 84-3a.
- Aucun calcul de chiffre ni d'écart côté client : l'écran affiche ce que le serveur rend.
- Pas de concordance (84-5), pas de pièces (84-6b : l'historique les montrera par sa story, s'il y a lieu), pas
  d'écriture de décompte (hors epic, C-0-3).
- Pas de levée d'office du verrou de période ni de réouverture d'office d'un exercice : liens seulement (AC-5).
- Pas de geste « annuler la réouverture » (Q-4a-1).

### Ce qui change, et ce qui se préserve

- **Change** : le panneau de dépôt de 84-3b (statut rouverte, gestes, brouillon rectificatif, delta), une section
  d'historique, une vue de version addressable, un dialogue, le remède sur la fiche d'écriture et au recodage.
- **Préserve** : le dépôt d'un premier décompte (84-3b) se comporte exactement comme avant — mêmes composants, mêmes
  tests verts ; le formulaire de 83-2b et son adresse (paramètres existants inchangés, `build(parse(u)) === u` pour
  toute adresse sans `returnId`) ; le bloc des gels de la fiche d'écriture pour les causes non TVA (tests de 88-2 et
  84-2 verts).

### Pièges

- **`revision` ≠ `version`** (C-0-4) : le corps porte `version` ; l'écran **affiche** `revision` (« version 2 » à
  l'utilisateur est la `revision`). Nommer les variables `revision` et `lockVersion` pour ne pas les confondre.
- **Le motif est une donnée de l'utilisateur** : rendu échappé, jamais `{@html}`, jamais interpolé dans une clé ;
  `grep -rn '@html' frontend/src/lib/features/<dossier>` vide au Dev Agent Record.
- **Aucune mise à jour optimiste** : chaque geste qui écrit relit l'état (deux utilisateurs, conflits, issues
  inconnues).
- **Les `notices` ne se relisent pas** : elles n'existent que dans la réponse du geste — réouverture, création du
  rectificatif (`201`) et dépôt (`POST /{id}/file`).
- **Le statut de la période** vient de `filing.status` (84-3a, fonction pure du serveur) — ne pas le recalculer depuis
  la liste des versions.
- **Une version `reopened` n'est pas lisible comme « en cours »** : ses chiffres sont ceux déposés ; c'est le brouillon
  rectificatif qui suit le grand livre.
- **Clés i18n** : préfixe du dossier (règle de propriété) ; les clés de la fiche d'écriture restent `journal-entries-*`
  dans son dossier, celles du recodage `vat-recoding-*`.
- **Dates** : instants du serveur en date et heure suisses ; jamais `new Date()` pour décider d'un état.

### Mutations prescrites (chacune doit faire rougir au moins un test nommé au Change Log)

1. `periodCorrectionActions` offre Rouvrir au Comptable → test de table (AC-1, AC-16) et E2E étape 8 rougissent.
2. Rouvrir offert sur une version `annual` → test de table rougit.
3. Le contrôle du motif compte les unités UTF-16 (`motif.length`) au lieu des scalaires → test avec un motif de 500
   caractères hors plan de base (émoji) rougit (AC-2).
4. Le motif est envoyé sans `trim()` → test du corps envoyé rougit (AC-3).
5. Le corps porte `revision` au lieu de `version` → test du corps envoyé rougit (AC-3).
6. `VatReturnDelta` recalcule l'écart (`current − previous`) au lieu de lire `delta` → test avec un `delta` servi
   volontairement différent de la soustraction rougit (AC-8, C-4b-3).
7. `formatSignedAmount` perd le `+` ou passe par `Number` (perte au-delà de 15 chiffres) → test rougit (AC-8).
8. Après le conflit de version, le motif est effacé → test (AC-11) rougit.
9. Le XML d'une version remplacée est demandé au formulaire courant (route `vat-periods`) au lieu de
   `GET /vat-returns/{id}/xml` → test de la vue (AC-13) et E2E étape 6 rougissent.
10. `vatReturnFreezeOf` ignore les causes de la liste « Aussi » → test (AC-15) rougit.
11. Une concordance déposée cache le bouton Rouvrir (refus côté écran au lieu de l'avertissement, C-0-12) → test de
    la page avec une concordance `filed` dans `returns[]` (bouton présent, phrase d'avertissement au dialogue) rougit
    (AC-1, AC-2).
12. `vatReturnNoticeLabel` rend la clé brute pour `PRESCRIPTION_ABSOLUTE` ou `ANNUAL_RECONCILIATION_FILED` → test
    des cinq codes (AC-5) rougit.

### Inventaire des sites non résolus (classe : « un geste offert sur une version qui ne fait pas foi »)

Ensemble clos des contrôles d'écriture que l'écran rend pour une version de décompte, à inventorier au code à l'étape
de revue (`grep -rn "onclick\|onConfirm" frontend/src/lib/features/<dossier>`) et à classer au Change Log chacun
« gardé par `periodCorrectionActions` ou par le statut » ou « angle mort assumé » :
1. Rouvrir — `filed` seul, non `annual`, Admin seul ;
2. Préparer le rectificatif — `reopened` sans brouillon ;
3. Déposer / Supprimer le brouillon — brouillon seul (84-3b) ;
4. Télécharger le XML — tout statut (lecture) ;
5. vue d'une version `superseded`, `reopened` ou `annual` — **aucun** geste d'écriture (AC-13, AC-14) ;
6. lien de la fiche d'écriture — lecture seule.
Un contrôle non classé est un finding de revue.

### Fichiers

- Dans le dossier de l'écran du dépôt de 84-3b (`frontend/src/lib/features/vat-returns/`, 84-3b AC-1, D-3) — neufs :
  `VatReturnReopenDialog.svelte`, `VatReturnDelta.svelte`, `VatReturnHistory.svelte`, `vat-returns-correction.ts` et
  leurs tests ; modifiés : `vat-returns.api.ts`, `vat-returns.types.ts`, `vat-returns-labels.ts` (notices),
  `VatFilingPanel.svelte` ; réemployé sans modification : `VatReturnFiledView.svelte` (84-3b, arbitrage A4).
- L'aide E2E de 84-3b, `fileVatReturnViaApi` (`frontend/tests/e2e/helpers/vat-form-fixtures.ts`), réemployée.
- `frontend/src/lib/features/vat-form/vat-form-url.ts` (+ test) et la page `frontend/src/routes/(app)/vat/+page.svelte`
  (83-2b).
- `frontend/src/lib/features/journal-entries/edit-permission-messages.ts` (+ test),
  `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`.
- `frontend/src/lib/features/vat-recoding/vat-recoding.ts` (+ test).
- `frontend/src/lib/shared/i18n-keys.test.ts` (tables dynamiques, `sitesTotal`).
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`.
- `frontend/tests/e2e/vat-return-correction.spec.ts` (neuf).
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, le chapitre des écritures (une phrase),
  `docs/manual/fr/screenshots/tva-rectificatif-*.png`.

### Références

- Conception `conception-finale.md` (hors dépôt) § 4, § 6.1, § 7.2, § 12 TVA-4 (4.4).
- `droit-tva.md` (hors dépôt) § 7 (art. 72 et 42 LTVA, art. 129 OTVA ; décompte de rectification, concordance).
- Fichier d'epic (noms partagés ; ligne 84-4b) ; registre `epic-84-choix-autonomes.md` (C-0-3, C-0-4, C-0-7, C-0-8, C-0-9, C-0-10, C-0-11, C-0-12, C-0-14, C-0-16) ; reprises croisées de l'epic (libellés d'auteur, `returnId`, surfaces de 84-3b).
- Fiches 84-3a (AC-5, AC-7, AC-8, AC-9, C-3a-17), 84-4a (AC-1 à AC-6, AC-8, AC-11, AC-16, AC-21, Q-4a-1, Q-4a-2),
  84-2 (AC-10), 83-2b (AC-1, AC-2, AC-4, AC-11, AC-14, AC-15).
- CLAUDE.md § Recette visuelle, § E2E, § Review Iteration Rule (le prompt nomme le manuel), § Travailler à plusieurs
  développeurs (fichiers communs : catalogues, `sitesTotal`, PDF non commités).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 84-4a | `POST /api/v1/vat-returns/{id}/reopen`, corps `{ version, motif }`, réponse `200` = détail de la version + `notices: [{ code, params }]` (cinq codes, liste fermée de l'AC-6 de 84-4a, dont `ANNUAL_RECONCILIATION_FILED` `{ year, annualReturnId, filedAt, declaredDelta }` — `declaredDelta` = `[{ box, amount }]`, calculé par 84-5, arbitrage A2 — et `PRESCRIPTION_ABSOLUTE`) ; refus `VAT_RETURN_NOT_REOPENABLE` avec `details.reason` dans les **quatre** raisons (`not_filed`, `already_reopened`, `superseded`, `annual_not_correctable` ; une concordance déposée n'est pas un refus, C-0-12) ; `400` motif (clés `error-vat-return-reopen-motif-empty`, `-too-long`, globales, réemployées par le client) ; `POST …/{id}/corrections`, corps `{ version }`, `201` = détail du brouillon avec `delta` et les `notices` d'état (`ANNUAL_RECONCILIATION_FILED`, `PRESCRIPTION_*`) ; refus `VAT_RETURN_NOT_CORRECTABLE` (raison unique `not_reopened`) et `VAT_RETURN_DRAFT_EXISTS` (`details.existingId`, code de 84-3a) ; `notices` aussi à la réponse du dépôt d'un rectificatif (`POST /{id}/file`) ; introuvable : `404 VAT_RETURN_NOT_FOUND` (C-0-10) ; `GET /?year=&period=` (versions de la période, révision croissante, champs de l'AC-16 de 84-4a dont `supersededById`, `reopenedAt`, `reopenedBy`, `reopenReason`, **et les libellés `filedByLabel`, `reopenedByLabel`** — reprise croisée « libellés d'auteur », à ajouter par 84-3a / 84-4a, « À reprendre ailleurs ») ; `delta` au détail d'un `correction` (forme de l'AC-11 de 84-4a : `supersededId`, `revision`, `previousRevision`, `figures`, `suppliesPerRate`, `acquisitions`, `totals`, aucun `amountDue` ; montants en chaînes, ordre servi) et `null` sinon ; lecture de toute version quel que soit son statut. Messages serveur traduits par raison. |
| **D-2** | 84-3a | `GET /?year=` avec `periods[].filing { status ∈ none|draft|filed|reopened, currentReturnId, revision, filedAt, draftId }` **et** `returns[]` (`id, period, kind, revision, status, filedAt, version`, complétée par 84-4a AC-16 de `filedBy`, `filedByLabel`, `supersedesId`, `supersededById`, `reopenedAt`, `reopenedBy`, `reopenedByLabel`, `reopenReason` : c'est de là que l'écran tire `kind` et `version` de la version courante, AC-1) ; `GET /{id}` (AC-5 : `kind`, `revision`, `status`, `filedAt`, `filedBy`, `filedByLabel`, `supersedesId`, `reopenedAt`, `reopenedBy`, `reopenedByLabel`, `reopenReason`, `version`, `amountDue`) ; `POST /{id}/file` refusé en `409 VAT_RETURN_ALREADY_FILED { existingId, status, revision }` sur un non-brouillon ; introuvable : `404 VAT_RETURN_NOT_FOUND` ; `GET /{id}/lines` ; `GET /{id}/xml` (nom `-rectificatif`, `Kesh-Vat-Xml-Report` avec `matchesFiledSha256`) ; `POST /{id}/file` dont la réponse porte `booksLock` ; `DELETE /{id}` (brouillon). |
| **D-3** | 84-3b | Telle que la fiche 84-3b la décrit (AC-1, AC-3, AC-5, AC-7, AC-8, AC-10, C-3b-1, C-3b-5, C-3b-8, C-3b-11) : dossier `lib/features/vat-returns/` (préfixe `vat-returns-`) ; `vat-returns.api.ts` et `vat-returns.types.ts` (étendus ici) ; `vat-returns-labels.ts` (`vatReturnStatusLabel` avec `reopened` et `superseded`, `vatReturnKindLabel` avec `annual`, `switch` littéraux) ; `canWriteVatReturns(role)` (`vat-returns-access.ts`) ; `VatFilingSection` (propriétaire de la liste de l'année) et `VatFilingPanel` (repères `<!-- 84-4b : … -->`, rappels `onUpdated`, `onStale`) ; le brouillon générique sur `kind`, titre du rectificatif compris (« Brouillon du rectificatif — version { $revision } ») ; `VatReturnFileDialog` et sa propriété `notice` ; `VatBooksLockProposal` ; la vue en lecture seule d'un dépôt, `VatReturnFiledView.svelte` (prop `vatReturn`), livrée par 84-3b (AC-8 de 84-3b ; arbitrage A4, réemployée ici, C-4b-13) ; le badge et la ligne « Rouverte … par … » (AC-10 de 84-3b, `reopenedByLabel`) ; les libellés d'auteur rendus par le serveur (`filedByLabel`) ; la cause « décompte déposé » au formulaire d'écriture ; la spec `vat-returns.spec.ts` et l'aide `fileVatReturnViaApi(ctx, year, period)` (`frontend/tests/e2e/helpers/vat-form-fixtures.ts`). Noms livrés font foi ; un écart se résout à T0 par extension, jamais par un composant parallèle. |
| **D-4** | 83-2b | Page `/vat` (`routes/(app)/vat/`), dossier `lib/features/vat-form/` : `vat-form-url.ts` (`parseVatFormUrl`, `buildVatFormSearch`, ordre canonique, invalides ignorés) que cette story étend de `returnId` (C-4b-11) ; `vatFormPeriodLabel` ; `VAT_FORM_BOX_LABELS` et libellés 3xx/38x et totaux ; patrons Retour (`installReturnScroll`). |
| **D-5** | 84-5 | Ajoute à `vat-return-correction.spec.ts` le cas de la réouverture après une concordance déposée (C-0-12 : Rouvrir offert, effet « concordance déposée » au dialogue, notice `ANNUAL_RECONCILIATION_FILED` affichée avec son lien vers la concordance) et, si elle livre un écran de la concordance, y renvoie `/vat?returnId=<annual>` (AC-14) ; rend la nature `annual` (libellé de 84-3b) dans sa propre vue. |
| **D-6** | 84-2 | Causes `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` dans `FreezeCauseCode`, `details { vatReturnId, periodStart, periodEnd }`, `freezeCauseLabel` à deux bras ; `remedeGel` → `null` pour elles (que cette story remplace) ; seule une version `filed` gèle (une période rouverte ne montre plus la cause). |
| **D-7** | 84-6b | Si elle ajoute les pièces à la vue d'un décompte déposé, elles apparaissent aussi à la lecture d'une version passée (même vue, D-3) ; rien n'est attendu d'elle par cette story. |

## Choix autonomes et questions produit

- **C-4b-1 — Dialogue à part, patron `AccountUnfreezeDialog.svelte`**, non le dialogue en ligne de la page des
  exercices : composant testable seul, parent qui appelle l'API, refus en `role="alert"`. Alternative : dialogue en
  ligne dans le panneau ; écartée (panneau déjà chargé par 84-3b). Réversible.
- **C-4b-2 — Rouvrir caché (non désactivé) pour le Comptable**, avec une phrase « un administrateur doit le rouvrir » :
  règle des boutons de Kesh (ne pas offrir ce qui ne peut pas réussir) et motif de l'écran des exercices (`isAdmin`).
  Réversible.
- **C-4b-3 — Le delta s'affiche tel que servi**, sans soustraction côté client : une seule source de vérité (84-4a
  AC-11, `Decimal` exact) ; la mutation 6 le garde.
- **C-4b-4 — Lignes du delta toutes rendues, écarts non nuls mis en évidence** ; « Aucun écart » quand tout est nul.
  Alternative : n'afficher que les écarts (perd la lecture « déposé / rectificatif » côte à côte) ; écartée.
  Réversible.
- **C-4b-5 — La version lue est dans l'adresse** (`returnId=<id>`, paramètre ajouté à `vat-form-url.ts`) : Retour du
  navigateur, lien depuis la fiche d'écriture, partage d'adresse ; patron des Epics 55-56. Alternative : vue modale sans
  adresse ; écartée (le lien de l'AC-15 en a besoin).
- **C-4b-6 — L'E2E corrige l'écriture par l'API**, et vérifie à l'écran ses effets (cause disparue, delta) : la saisie
  d'une écriture codée à l'écran est couverte par les specs des Epics 81-82 ; la story teste son geste (rouvrir,
  préparer, déposer, lire), non le formulaire d'écriture. Alternative : correction par le formulaire ; écartée
  (fragilité, hors périmètre). Réversible.
- **C-4b-7 — Préparer le rectificatif n'est jamais automatique après la réouverture** : le brouillon fige le grand livre
  à sa création ; préparé trop tôt, il serait périmé. L'écran dit de corriger d'abord (AC-6).
- **C-4b-8 — Les `notices` ont leurs libellés côté écran**, par un `switch` littéral (`vatReturnNoticeLabel`,
  `vat-returns-labels.ts` de 84-3b ; patron C-3b-8, aucun site de gabarit neuf) plutôt que le texte serveur : elles
  portent des liens d'action que seul l'écran sait faire (reprise croisée « avertissements de la réouverture : codes
  stables, textes côté écran »). Si 84-4a rend aussi un texte traduit, l'écran garde ses phrases (liens) et le test
  vérifie les mêmes codes. *(Récrit à la validation P2 : la fiche prévoyait une table à préfixe dynamique ; aligné sur
  les libellés de 84-3b.)*
- **C-4b-9 — Le remède du gel de TVA est donné sur la fiche d'écriture et au recodage** (lien vers la version
  déposée), comme 84-2 l'a laissé à cette story ; texte qui nomme les deux voies (réouverture ou écriture correctrice
  datée d'une période ouverte, C-0-7).
- **C-4b-10 — Les auteurs par le libellé du serveur, jamais par la liste des utilisateurs.** Le serveur rend
  `filedByLabel` et `reopenedByLabel` (reprise croisée « libellés d'auteur », 84-3b C-3b-11), car la liste des
  utilisateurs est réservée à l'Administrateur ; libellé nul (utilisateur supprimé, ou champ pas encore livré par
  84-3a / 84-4a à T0) : variante sans nom, jamais un identifiant brut. *(Récrit à la validation P2 : la fiche proposait
  une résolution côté écran qui rendait `null` hors Administrateur, et l'ajout de libellés « à proposer » ; la reprise
  croisée l'a décidé.)* Réversible.
- **C-4b-11 — Paramètre d'adresse `returnId`, non `version`** : `version` est le verrou optimiste (C-0-4) ; un
  paramètre de même nom qui désigne un identifiant de décompte prêterait à confusion dans le code, les tests et les
  adresses partagées. Réversible avant la fusion.
- **C-4b-12 — Aucun montant confirmé à l'écran** (ni dans le delta ni dans l'historique) : `amount_due` reste `NULL`
  pour tout l'epic (C-0-9, C-0-11) ; le montant calculé se lit dans l'instantané (`payable`, `payableRounded`,
  AC-8). Quand « Comptabiliser et payer » l'écrira, une colonne s'ajoutera à cette occasion. Réversible.
- **C-4b-13 — La vue en lecture seule d'un dépôt est un composant à part**, `VatReturnFiledView.svelte`, extrait de
  `VatFilingPanel` de 84-3b (son AC-8) si 84-3b ne l'a pas déjà isolé, sans changement de comportement : le panneau
  (version courante) et la vue d'une version passée (AC-13) l'emploient tous deux. Motif : DRY (une seule vue d'un
  dépôt). Alternative : paramétrer `VatFilingPanel` par une version arbitraire ; écartée (le panneau porte les gestes
  de la période, la vue d'une version n'en a aucun). Réversible. *(Remplacé par l'arbitrage A4 / harmonisation de
  l'epic : `VatReturnFiledView.svelte` est livrée par 84-3b ; 84-4b la réemploie et ne l'extrait pas.)* Règle vivante :
  le panneau (version courante) et la vue d'une version passée (AC-13) emploient tous deux `VatReturnFiledView.svelte`
  de 84-3b, sans modification ; son absence à T0 est un écart signalé, non une extraction faite ici.
- **C-4b-14 — Les avertissements « concordance déposée » se déduisent aussi de la liste de l'année** (dialogue de
  réouverture, AC-2 ; période rouverte que la concordance a déclarée, AC-6) : ils sont des signaux, jamais des refus
  (C-0-12, C-0-14) ; la seule source des refus reste le serveur. Réversible. *(Remplacé par C-0-16 / harmonisation de
  l'epic : aucune période ne reste rouverte après le dépôt d'une concordance ; le cas « période rouverte que la
  concordance a déclarée » n'existe plus.)* Règle vivante : l'avertissement du dialogue (AC-2) et la phrase avant
  *Préparer le rectificatif* (AC-6) se déduisent de la présence d'une concordance `filed` dans `returns[]` — la période
  `reopened` l'a alors été de nouveau après elle — ; le détail chiffré de ce que la concordance a déclaré vient de la
  notice `ANNUAL_RECONCILIATION_FILED` (`declaredDelta`, AC-5) ; signaux, jamais refus.
- **Q-4b-1 — Faut-il une liste de confirmation (« J'ai corrigé les écritures ») avant de préparer le rectificatif ?**
  La conception ne la demande pas ; le brouillon périmé (84-3a) et l'écart affiché suffisent à signaler un oubli.
  **Suivi : non** (signaler, jamais bloquer).
- **Q-4b-2 — Afficher à l'écran une échéance de dépôt du rectificatif** (aucune n'est légale pour un rectificatif hors
  de la date limite des corrections de l'exercice, § 3.3) ? **Suivi : non dans cette story** ; la date limite de
  l'exercice relève de 84-5 (concordance) et de l'échéancier.
- **Q-4b-3 — Les `notices` disparaissent à la relecture** (le serveur ne les rend qu'au geste : réouverture, création
  du rectificatif, dépôt). Faudrait-il les recalculer à la lecture d'une période rouverte ? **Suivi : non** (rendues au
  geste seul, manuel le dit) ; à proposer comme amélioration de 84-4a si l'usage le demande.

- **Q-4b-4 — Rectificatif d'une période rouverte que la concordance a déjà déclarée** (C-0-14 ; 84-5 AC-8, notice
  `PERIOD_REOPENED` : « ne recevront plus de rectificatif ») : 84-4a ne le refuse pas (AC-8 de 84-4a, raison unique
  `not_reopened`), 84-5 dit qu'il n'y en aura plus. **Suivi : l'écran signale, ne bloque pas** (AC-6) ; le serveur
  tranche ; écart entre 84-4a et 84-5 signalé à l'orchestrateur. *(Tranché par C-0-16 / harmonisation de l'epic : au
  dépôt de la concordance, les périodes encore rouvertes sont regelées ; `PERIOD_REOPENED { periods: [{ period,
  declaredDelta }] }` (84-5) dit qu'elles sont regelées au dépôt et que leurs corrections sont déclarées par la
  concordance. Une erreur trouvée ensuite se corrige en rouvrant de nouveau la période (C-0-12) ; la réouverture et le
  rectificatif portent la notice `ANNUAL_RECONCILIATION_FILED` avec `declaredDelta` (AC-5, AC-6). Plus d'écart.)*

## Notes de version (à assembler à la release)

- **Ajouté** — **Corriger un décompte de TVA déposé, à l'écran** : sur *Mensuel* → *Décompte TVA*, l'Administrateur
  rouvre la dernière version déposée d'une période, avec un motif inscrit au journal d'audit ; Kesh dit ce qui se
  dégèle (cette période seulement) et ce qui reste à faire ou à surveiller (verrou de période, exercice clôturé,
  concordance annuelle déjà déposée, prescription probable ou absolue) ; après la correction des écritures, le rectificatif se prépare, montre l'écart chiffre par chiffre avec
  la version déposée, se télécharge en XML (type « rectificatif ») et se dépose ; l'ancienne version passe
  « Remplacée ». L'**historique** d'une période liste chaque version, celle qui fait foi, et se lit avec ses chiffres et
  son XML. La fiche d'une écriture gelée par un décompte déposé mène à ce décompte et dit comment la corriger.
- ⚠️ **Limites** — une réouverture ne s'annule pas sans déposer de rectificatif ; après une concordance annuelle
  déposée, une période se rouvre encore (et une période encore rouverte au dépôt de la concordance est regelée par elle), mais Kesh ne retranche pas du rectificatif ce que la concordance a déjà
  déclaré (il avertit et montre ce qu'elle a déclaré pour la période) ; la concordance elle-même ne se corrige plus ; l'écart n'est pas comptabilisé ; les
  avertissements ne s'affichent qu'au geste.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), mode non interactif, skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-84/e844b/` : `vitest-rouge.log`, `vitest-rouge2.log` (tests
rouges), `vitest-vert1..3.log`, `check.log`, `mut1..12.log` (mutations), `i18n.log`, `final.log` (nextest à
`2b685d0f9`), `final2.log` (nextest à `536164209`), `clippy.log`, `final/` et `final2/` (`front.sh`), `e2e-cible*`
(itérations de la spec), `e2e-final/` (E2E partiel). Captures : `kesh-gate-logs/epic-tva/epic-84/84-4b/captures/`.

### Completion Notes List

**Ce qui est livré** (frontend et catalogues ; aucune ligne Rust de production, aucune route, aucune migration) :

- Règles pures `vat-returns-correction.ts` : `periodCorrectionActions(filing, current, role)` (table statut × rôle ×
  genre, `canWriteVatReturns` pour le Comptable, Rouvrir réservé à l'Administrateur, jamais sur une concordance,
  `reload` sur une version courante introuvable), `correctionRefusalAction(err)` (tableau de l'AC-10, raison inconnue
  → `null`), `formatSignedAmount` (sur la chaîne, `+` explicite), `isNonZeroDelta`.
- Client : `reopenVatReturn` (corps `{ version, motif trimé }`), `createVatReturnCorrection` (`{ version }`),
  `listVatReturnsOfPeriod` ; types `VatReturnDelta*`, `notices` au détail, champs d'historique de `returns[]`.
- Libellés : les cinq notices de 84-4a dans `vatReturnNoticeLabel` (`switch` littéral, repli inchangé),
  `VAT_RETURN_NOTICE_CODES` (cinq codes), `vatReturnNoticeAction` (liens *Verrou de période*, *Exercices
  comptables*, concordance par `returnId`), `vatReturnNoticeDeclaredDelta` (`declaredDelta`, libellé par
  `vatFormBoxLabel`, montant suisse).
- Composants : `VatReturnReopenDialog` (patron `AccountUnfreezeDialog`, motif en scalaires du motif trimé, reset à
  chaque ouverture seulement), `VatReturnDelta` (delta servi, aucune soustraction), `VatReturnHistory` (lecture
  propre par période, erreur locale, *Relire*), `VatReturnNotices` (commun au panneau et à l'étape « après le dépôt »
  de `VatReturnFileDialog`).
- `VatFilingPanel` (repère de 84-3b) : Rouvrir / phrase du Comptable / Préparer le rectificatif et sa phrase
  « concordance », notices, conflit relu, issue inconnue et *Relire*, actions des refus ; brouillon rectificatif :
  rappel de la version remplacée, écart au-dessus des chiffres, `notice` du dialogue de dépôt.
- `VatFilingSection` : rôle, libellé de période et `returns[]` passés au panneau ; vue d'une version passée
  (en-tête, réouverture, écart, `VatReturnFiledView` réemployée sans modification, *Retour à la période*) ;
  historique monté dès qu'une version est déposée, relu après chaque geste ; *Relire* si la liste ne se lit pas.
- Adresse : `returnId` dans `parseVatFormUrl` / `buildVatFormSearch` (fin de l'ordre canonique, indépendant de
  `year`) ; `VatFormScreen` résout `/vat?returnId=<id>` seul (année et période écrites sans entrée d'historique ;
  concordance : l'année seule) et passe `returnId` à la section.
- Remède : `vatReturnFreezeOf` et `vatReturnFreezeRemedy` (`edit-permission-messages.ts`), lien et phrase sur la fiche
  d'écriture (même bloc et mêmes rôles que les gels) ; `VAT_RECODING_REMEDY_LABELS` gagne les deux gels de TVA.
- i18n : bloc `# Story 84-4b` dans les quatre locales (60 clés), `sitesTotal` 5021 → **5087** relevé par la garde,
  cardinalité `vat-recoding-remedy-` 3 → 5, garde des libellés en dur 232 → **233** (`periodLabel`, écartée) ;
  exemptions G8/G9 de `kesh-i18n/src/loader.rs` (test) : +10 clés (réouverture d'un décompte, non d'un exercice).
- Manuel FR : `sec:decompte-tva-corriger` complétée (l'écran : rouvrir, corriger et préparer, l'historique, après
  la concordance, limites), quatre figures `tva-rectificatif-0{1,4,5,7}-….png` ; une phrase au chapitre des écritures.
- E2E neuf `vat-return-correction.spec.ts` (un test séquentiel, neuf étapes de l'AC-20), douze captures.

**Gates réellement exécutés** :
- `cargo fmt --all -- --check` : vert (à `536164209`).
- `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy.log`, à `536164209`).
- nextest complète, profil ci, place 1 : à `2b685d0f9` **8667 exécutés, 8664 passés, 3 échecs, 27 ignorés** —
  les trois gardes de `kesh-i18n` (`les_chemins_cites_aux_catalogues_existent`,
  `les_prescriptions_de_reouverture_disent_l_ordre`, `…_sont_bornees`) sur mes clés, corrigées par `536164209` ;
  à `536164209` **8667 exécutés, 8667 passés, 27 ignorés** (`final2.log`). `cargo nextest run -p kesh-i18n` entre
  les deux : 43/43.
- `front.sh 4b final` (à `536164209`) : `check` vert (0 erreur), `lint-i18n-ownership` vert, `build` vert,
  `test:unit` **8364/8366** — deux échecs de `i18n-libelle-en-dur.test.ts` (compte 232 → 233), corrigés par
  `1fcf9fd98` ; `front.sh 4b final2` (à `1fcf9fd98`, dernier commit de code) : `check` vert, `lint-i18n-ownership`
  vert, `test:unit` **8366/8366, 471 fichiers**, `build` vert. `1fcf9fd98` ne touche qu'un test frontend : la nextest
  et l'E2E de `536164209` valent pour lui.
- E2E partiel (place 1, port 3847, à `536164209`) : **6/6 passés** — `vat-return-correction.spec.ts`,
  `journal-entry-freezes.spec.ts` (2), `vat-recoding.spec.ts`, `vat-returns.spec.ts`, `vat-form.spec.ts`.
- Vitest ciblé pendant le développement : 113 → 517 → 3326 tests (dossiers touchés), rouges puis verts.

**Mutations (T10)** — douze prescrites, onze jouées en Vitest, chacune rouge puis code rétabli : M1 (Rouvrir au
Comptable : 2 tests rouges, table et panneau), M2 (Rouvrir sur `annual` : table), M3 (`motif.length` : test émoji
du dialogue), M4 (motif non trimé : `vat-returns.api.test.ts`), M5 (`revision` au corps : idem), M6 (écart recalculé :
`VatReturnDelta.test.ts`), M7 (`Number` dans `formatSignedAmount` : test à 17 chiffres), M8 (motif effacé après
conflit : dialogue et panneau, 2 rouges), M10 (« Aussi » ignoré : 2 rouges), M11 (concordance qui cache Rouvrir :
panneau), M12 (clé brute de `PRESCRIPTION_ABSOLUTE` : libellés). **M9 non jouée** en Vitest : le XML d'une version
passe par `VatReturnXmlButton` de 84-3b, inchangé ; gardée par l'étape 6 de l'E2E (type 1 et `sha256 = xmlSha256`
de v1).

**Inventaire des sites non résolus** (gestes d'écriture du dossier, `onclick`/`onConfirm`) : Rouvrir — gardé par
`periodCorrectionActions` (`filed`, non `annual`, Admin) ; Préparer le rectificatif — gardé (`reopened` sans
brouillon, `canWriteVatReturns`) ; Déposer / Supprimer le brouillon — 84-3b, brouillon seul (`draft.status`) ;
Télécharger le XML — lecture, tout statut ; vue d'une version (`superseded`, `annual`) — aucun geste (test de la
section) ; lien de la fiche d'écriture — lecture ; boutons des refus (« Ouvrir la version déposée », « Voir le
brouillon ») et *Relire* — relecture seule. Aucun angle mort assumé. `grep -rn '@html'
frontend/src/lib/features/vat-returns/` : deux commentaires seulement, aucun rendu.

**Écarts à la fiche et aux consignes** :
1. Quelques modifications de fichiers par script (Python ou ajout `>>`) au lieu de l'outil d'édition :
   `vat-returns.types.ts` (types), la fin de `edit-permission-messages.test.ts` et de `vat-returns.api.test.ts` ;
   diff relu. Le reste par l'outil d'édition.
2. Tests de `vat-returns-correction.ts` écrits avant le code mais lancés après lui (rouge non constaté pour ce
   fichier) ; les autres tests ont été constatés rouges (14 puis 27 échecs) avant le code ; les mutations
   apportent la preuve de rougeur pour ces règles.
3. Refus `already_reopened` : dialogue fermé, message dans le panneau (tableau de l'AC-10), au lieu du « message
   dans le dialogue » de l'étape 7 de l'AC-20 (C-4b-16) ; capture 03 = le panneau rouvert avec le refus.
4. La partie Consultation de l'E2E se joue dans une page neuve : la page du test épuisait ses ressources après trois
   téléchargements et quatre connexions (`net::ERR_INSUFFICIENT_RESOURCES` au chargement de `/login`, deux fois).
5. La vue d'une version est rendue par `VatFilingSection` (aucun fichier neuf), non par un composant à part
   (C-4b-18) ; `installReturnScroll` n'est pas employé : Retour suit l'entrée d'historique poussée par *Lire*.
6. Les notices s'affichent en tête du panneau (au-dessus de la version), non strictement « sous le statut ».
7. Libellés des totaux de l'écart : 500 ou 510 selon le signe, « (arrondi) » pour `payableRounded` (C-4b-15).
8. Notice `FISCAL_YEAR_CLOSED_IN_PERIOD` : la phrase dit « rouvrir les exercices clôturés jusqu'à celui-ci, en
   commençant par le plus récent » (gardes G8/G9) ; libellé du lien *Paramètres → Exercices comptables* (garde des
   chemins cités).
9. La réouverture après une concordance déposée n'est testée qu'en Vitest (D-5, 84-5).

**Choix** (registre, par union) : C-4b-15 à C-4b-18.

**Questions produit** : aucune neuve.

### File List

- `frontend/src/lib/features/vat-returns/vat-returns-correction.ts` (neuf) et `.test.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatReturnReopenDialog.svelte` (neuf) et `.test.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatReturnDelta.svelte` (neuf) et `.test.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatReturnHistory.svelte` (neuf) et `.test.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatReturnNotices.svelte` (neuf)
- `frontend/src/lib/features/vat-returns/VatFilingPanel.correction.test.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatFilingSection.correction.test.ts` (neuf)
- `frontend/src/lib/features/vat-returns/VatFilingPanel.svelte`, `VatFilingSection.svelte`, `VatReturnFileDialog.svelte`
- `frontend/src/lib/features/vat-returns/vat-returns.api.ts` (+ `.test.ts`), `vat-returns.types.ts`,
  `vat-returns-labels.ts` (+ `.test.ts`), `vat-returns.test-helper.ts`
- `frontend/src/lib/features/vat-form/vat-form-url.ts` (+ `.test.ts`), `VatFormScreen.svelte`
- `frontend/src/lib/features/journal-entries/edit-permission-messages.ts` (+ `.test.ts`)
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`
- `frontend/src/lib/features/vat-recoding/vat-recoding.ts` (+ `.test.ts`)
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/vat-return-correction.spec.ts` (neuf)
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, `crates/kesh-i18n/src/loader.rs` (tests)
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `ecritures-comptables.tex`,
  `docs/manual/fr/screenshots/tva-rectificatif-01-periode-deposee-bouton-rouvrir.png`, `…-04-…`, `…-05-…`, `…-07-…`
- `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (C-4b-15 à C-4b-18)
- `_bmad-output/implementation-artifacts/84-4b-rectificatif-ecran.md` (cette fiche)

## Change Log

- 2026-12-07 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 6 MEDIUM, 3 LOW** avant
  remédiation, tous issus de la fiche d'origine (aucune remédiation antérieure). Remédié, chacun grepé sur toute la
  fiche : (M1) le brouillon existant est `VAT_RETURN_DRAFT_EXISTS` / `details.existingId` (84-3a AC-14, 84-4a AC-8), non
  une raison de `NOT_CORRECTABLE` (AC-6, AC-10, D-1) ; (M2) source de `kind`, `version` et des champs de réouverture :
  l'entrée de `returns[]` désignée par `filing.currentReturnId`, `periodCorrectionActions(filing, current, role)`
  (AC-1, D-2) ; (M3) noms d'utilisateurs non résolubles hors Administrateur : variante sans nom, C-4b-10 (AC-4,
  AC-12) ; (M4) `amountDue` retiré du delta et de l'historique, C-0-9 et C-0-11, C-4b-12 (AC-8, AC-12) ; (M5)
  réouverture concurrente : l'état est jugé avant le verrou, E2E déterministe `already_reopened`, capture 03 renommée,
  conflit de version en Vitest (AC-11, AC-19, AC-20 étape 7) ; (M6) paramètre d'adresse `returnId` et comportement
  selon la version désignée (courante, brouillon, remplacée), C-4b-11 (AC-14, AC-15, T4) ; (L1) une seule fonction de
  libellé de chiffre de 83-2b et constantes des totaux (AC-8) ; (L2) `formatSignedAmount` : `formatSignedUnits` existant
  est en `bigint`, T0 le vérifie (AC-8) ; (L3) T11 : nextest complète exigée (les `.ftl` sont lus par des tests Rust),
  `vat-form.spec.ts` inexistant à ce commit. T0 relève cinq points supplémentaires. Lignes lues : `lib.rs:335-337`
  (liste des utilisateurs en `admin_routes`), `84-4a` AC-1, AC-3, AC-8, AC-16, `84-3a` AC-5, AC-7, AC-14,
  `AccountUnfreezeDialog.svelte:126`, `fiscal-years/+page.svelte:107-125`. Statut laissé à `drafted` (MEDIUM trouvés : une passe de plus).
  Signal de splitting : non levé (frontend seul, trois modules au sens de la fiche ; l'AC-15, détachable, serait la
  coupe si une passe ultérieure la demandait).
- 2026-12-07 — **Validation P2** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 5 MEDIUM, 4 LOW** avant
  remédiation. Origine : le HIGH et quatre MEDIUM viennent de la fiche d'origine, écrite avant C-0-12, C-0-14, les
  reprises croisées et la fiche 84-3b ; le MEDIUM M2 dépasse une remédiation de la P1 (M3, résolution des noms côté
  écran) ; un LOW est un résidu de la P1 (M6). Remédié, chaque symptôme grepé sur toute la fiche par sa valeur
  (`annual_reconciliation_filed`, `VAT_RETURNS_`, `reopen-notice`, `résoluble`, `étend de `version``,
  `sans `version``, `« Déposé »`) : (H1) **C-0-12** — la fiche refusait la réouverture après une concordance déposée
  (« Ce que la conception demande » 4, ligne du tableau de l'AC-10, AC-18 (4), AC-20, D-1, D-5, Notes de version) :
  réouverture permise avec avertissement (AC-1, effet du dialogue à l'AC-2, notice à l'AC-5), raisons de
  `VAT_RETURN_NOT_REOPENABLE` ramenées aux quatre de 84-4a AC-3, manuel et notes récrits (art. 72 al. 2 LTVA) ; (M1)
  notices : cinq codes de 84-4a AC-6 (`ANNUAL_RECONCILIATION_FILED`, `PRESCRIPTION_ABSOLUTE` ajoutés, `params`
  exacts), notices de la réponse `201` du rectificatif et du dépôt affichées (AC-5, AC-6) ; (M2) auteurs par
  `filedByLabel` / `reopenedByLabel` du serveur, non par la liste des utilisateurs (AC-4, AC-12, C-4b-10 récrit, T0
  (i)) ; (M3) alignement sur la fiche 84-3b telle qu'elle est : badge et ligne « Rouverte » de 84-3b AC-10 réemployés
  (AC-4 récrit), libellés `vatReturnStatusLabel` / `vatReturnKindLabel` (aucune table neuve), notices par `switch`
  littéral (C-4b-8 récrit, AC-17), titre du brouillon rectificatif de 84-3b AC-5, propriété `notice` de
  `VatReturnFileDialog`, `canWriteVatReturns`, `VatFilingPanel`, aide `fileVatReturnViaApi` et spec
  `vat-returns.spec.ts` (AC-1, AC-7, AC-20, T2, T3, T11, D-3, Fichiers), vue en lecture seule en composant à part
  (C-4b-13) ; (M4) remède d'un gel tenu par une concordance : la phrase nomme le décompte de la période (une
  concordance ne se rouvre pas), et `returnId` d'une concordance ouvre la vue de la version (AC-14, AC-15,
  inventaire 5) ; (M5) C-0-14 : période rouverte que la concordance a déjà déclarée — phrase d'avertissement avant
  *Préparer le rectificatif*, sans blocage (AC-6, C-4b-14, Q-4b-4) ; (L1) résidus `version` du paramètre d'adresse
  (Préserve, D-4) ; (L2) forme du `delta` : `previousRevision`, aucun `amountDue` (AC-7, AC-8, T0 (iii), D-1) ; (L3)
  libellé de statut « Déposée » à l'E2E ; (L4) modules : deux (reprise croisée), en-tête annoté, `lib.rs:333-337`.
  Mutations 11 et 12 ajoutées. Lignes lues : 84-4a AC-3, AC-5, AC-6, AC-8, AC-11, AC-16, AC-22 (arbre de travail) ;
  84-3b AC-1, AC-3, AC-5, AC-7, AC-8, AC-10, C-3b-8, C-3b-11 ; 84-5 AC-8, AC-15, C-5-3, C-5-14 ; registre C-0-12,
  C-0-14 ; `lib.rs:333-337` ; `lint-i18n-ownership.js:170-178` (dossier à tirets : préfixe `vat-returns-` exigé) ;
  `vat-recoding.ts:475-491` ; `journal-entries/[id]/+page.svelte:481`, `:741-752` ; `i18n-keys.test.ts:1606`
  (4798). Statut laissé à `drafted` (HIGH et MEDIUM trouvés : une passe de plus). Signal de splitting : non levé
  (deux modules ; défauts distincts, aucun recyclage hors M2).
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — Fiche alignée sur la table des interfaces de
  l'harmonisation et sur le registre (C-0-10, C-0-12, C-0-16 ; arbitrages A2 et A4). (1) **C-0-16** : aucune période
  ne reste `reopened` après le dépôt d'une concordance (regel `reopened → filed` par 84-5) ; récrits « Ce que la
  conception demande » 4, l'AC-6 (phrase `vat-returns-prepare-correction-annual` : la période a été rouverte de nouveau
  après la concordance ; comparaison `filedAt` / `reopenedAt` retirée), l'AC-18 (4), T0 (vii) ; C-4b-14 annoté
  remplacé, règle vivante écrite ; Q-4b-4 annotée tranchée (`PERIOD_REOPENED` dit la regel). (2) **A2** : notice
  `ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt, declaredDelta }` (AC-5, D-1, T0) ; l'écran affiche
  `declaredDelta` (libellé du chiffre, montant suisse, rien si vide) et le lien vers la concordance ; test ajouté à T1.
  (3) Origine des notices : réouverture, création du rectificatif (`201`) et dépôt (AC-5, Pièges, Q-4b-3, D-1). (4)
  **C-0-10** : `404 VAT_RETURN_NOT_FOUND` nommé (tableau de l'AC-10, AC-14, D-1, D-2) ; `VAT_RETURN_ALREADY_FILED`
  ajouté au tableau de l'AC-10 (relecture) et à D-2. (5) **A4** : `VatReturnFiledView.svelte` livrée par 84-3b et
  réemployée, non extraite (AC-13, T0 (vi), T3, Fichiers, D-3) ; C-4b-13 annoté remplacé, règle vivante écrite. (6)
  Champs de réouverture écrits en entier (`reopenedAt`, `reopenedBy`, `reopenedByLabel`, `reopenReason`, D-2) ;
  `delta.supersededId` = `supersedesId` du détail, noté à l'AC-8. (7) Manuel : la sous-section « Corriger un décompte
  déposé » (`sec:decompte-tva-corriger`) est créée par 84-4a avec les règles et complétée ici par l'écran (AC-18).
  (8) E2E : `fileVatReturnViaApi` de `frontend/tests/e2e/helpers/vat-form-fixtures.ts` réemployée, aucune aide propre
  (AC-20, T0, Fichiers, D-3). Références : C-0-10 et C-0-16 ajoutés. Statut inchangé (`drafted`).
- 2026-12-07 — **Validation P3 (ciblée sur l'harmonisation)**, passe ciblée, modèle C. **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW** avant remédiation. Axes exercés : les huit remédiations de l'harmonisation (C-0-16 dans l'AC-6, l'AC-18, T0 (vii), D-1 et Q-4b-4 ; A2 `ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt, declaredDelta }` dans l'AC-5 et D-1, reprise dans 84-4a AC-6 et 84-5 ; 404 `VAT_RETURN_NOT_FOUND` ; A4 `VatReturnFiledView` relevée dans 84-3b, lignes 134, 182, 193, 338 ; `filedByLabel` et `reopenedByLabel` relevés dans 84-3a et 84-3b, lignes 390 et 166 ; aide `fileVatReturnViaApi` relevée dans 84-3b, ligne 200) ; grep de la valeur de chaque symptôme sur toute la fiche (`reopenedBeforeFiling`, `plus de réouverture`, `ne se rouvre plus`, `404 NOT_FOUND`, `filedAt`, `reopenedAt`, `supersedesId`, `returnId`, `declaredDelta`, `PERIOD_REOPENED`, `A7`, `cinq codes`) ; cohérence avec la table des interfaces partagées (noms, formes, propriétaires) et avec le registre C-0-10, C-0-12, C-0-14, C-0-16. Axes non exercés : aucune compilation ni test (consignes du prompt) ; `docs/manual/` non rouvert ; code réel non relu (la branche ne contient pas encore `vat-returns/`, 84-3b n'étant pas développée) ; les lignes citées de `lib.rs` et de `AccountUnfreezeDialog.svelte` ne sont pas relues à nouveau. Remédié : (M1) **A7 absent de la fiche** — 84-5 ajoute `PERIOD_REOPENED` à la liste `VAT_RETURN_NOTICE_CODES` de 84-4b (arbitrage A7 de la table), mais l'AC-5 et le T1 testaient « les cinq codes » sans le dire : une fiche qui suit l'harmonisation écrit la règle, ajoutée à l'AC-5 et au T1 (AC-5). (L1, non remédié, laissé à la validation suivante) : les Notes de version disent « une période se rouvre encore » sans dire qu'une période encore rouverte au dépôt de la concordance est regelée (C-0-16) ; le manuel (AC-18 (4)) le dit. Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW. Statut laissé à `drafted` (un MEDIUM trouvé : une passe de plus, conformément à la règle de clôture).
- 2026-12-07 — **Validation P4 (ciblée sur la P3)**, passe ciblée, modèle C. **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation. Axes exercés : la remédiation de la P3 (arbitrage A7 de l'AC-5 et du T1) lue au code de la table des interfaces (ligne A7), de 84-4a AC-6 (cinq codes) et de 84-5 (AC-21 point 9 : `PERIOD_REOPENED` et `vat-returns-notice-period-reopened` ajoutés par 84-5, « 84-4b garde ses cinq codes ») ; cohérence avec la phrase générique `vat-returns-notice-unknown` de 84-3b (ligne 320) ; grep de la valeur (`PERIOD_REOPENED`, `VAT_RETURN_NOTICE_CODES`, `cinq codes`, `A7`) sur la fiche : aucune copie restante contradictoire. Axes non exercés : compilation et tests (consignes) ; `docs/manual/` ; code réel (84-3b non développée). Remédiés (LOW, fiche seule) : (L1) la condition temporelle « tant que 84-5 n'est pas fusionnée » rendait le test de la liste non décidable : remplacée par un littéral de cinq codes que 84-5 met à jour ; (L2, reprise du L1 de la P3) Notes de version : la regel d'une période encore rouverte au dépôt de la concordance est dite. Aucune incohérence à reprendre dans une autre fiche. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. Statut : `ready-for-dev`.
- 2026-12-09 — **Développement** (bmad-dev-story, non interactif, branche `story/84-4b-rectificatif-ecran` partie de
  `epic/tva-4-depots` à `0e1ba8e8c` : 84-1, 84-2, 84-3a, 84-3b, 84-4a fusionnées). **Étape 0 (T0), lignes lues** :
  (i) libellés d'auteur livrés au détail et dans `returns[]` — `crates/kesh-api/src/services/depots_tva.rs:552-575`
  (`ResumeDuDepot` : `filed_by_label`, `superseded_by_id`, `reopened_by_label`, `reopen_reason`) et `:701-740`
  (`DetailDuDepot`) : employés, aucune variante sans nom propre à cette story (celle de 84-3b,
  `vat-returns-reopened-on`, réemployée) ; (ii) libellé d'un chiffre — `vat-form-labels.ts:86` `vatFormBoxLabel`
  (chiffres et totaux) et `:93` `vatFormRateLineLabel` (lignes 3xx/38x, par catégorie) : employés, aucune seconde
  sélection ; constantes `VAT_FORM_BOX_TAX_DUE/INPUT_TAX/PAYABLE/CREDIT` `:28-34` ; (iii) forme du delta —
  `depots_tva.rs:1709-1715` `DeltaDuDepot { superseded_id, revision, previous_revision, #[serde(flatten)] delta }`,
  `kesh-core/src/accounting/vat_returns.rs:1176` `DeltaDecompte` sans `amountDue` : type miroir écrit ; (iv) 84-3b
  n'a posé aucun paramètre d'adresse de version (`VatFilingYearOverview.svelte:30` n'écrit que `year`, `period`) :
  `returnId` ajouté ; (v) `VAT_RETURN_DRAFT_EXISTS { existingId }` — `interfaces-partagees.md` § 3, ligne « refus » :
  géré ; (vi) surfaces de 84-3b — `vat-returns-access.ts:10`, `vat-returns-labels.ts` (`vatReturnStatusLabel`,
  `vatReturnKindLabel`, `vatReturnNoticeLabel` réduit au repli, `VAT_RETURN_NOTICE_CODES` vide), `VatFilingPanel.svelte`
  (repère `<!-- 84-4b : rouvrir, historique -->`, `onUpdated`, `onStale`), `VatReturnFileDialog.svelte` (prop
  `notice`), `VatBooksLockProposal`, `VatReturnFiledView.svelte`, `helpers/vat-form-fixtures.ts:66`
  `fileVatReturnViaApi` : tous présents, étendus ou réemployés sans copie ; (vii) notices — `depots_tva.rs:1396-1415`
  (`NOTICE_CODES`, cinq codes, ordre), `:1594-1598` (`ANNUAL_RECONCILIATION_FILED` avec `declaredDelta: []`),
  `:1630`, `:1652`, `:1472`, `:1482` (paramètres) ; chaque notice porte aussi `message` (C-4a-17), l'écran garde ses
  phrases (C-4b-8). **Reprises croisées lues** (`reprises-croisees.md`) : l. 13 (codes stables, textes à l'écran :
  appliqué), l. 14 (dossier et préfixe : appliqué), l. 29 et l. 37 (surfaces de 84-3b : réemployées), l. 30 (libellés
  d'auteur : appliqué), l. 31 (`returnId` : appliqué), l. 34 (quatre raisons, cinq notices, `fiscalYearNames` en liste :
  appliqué), l. 43 (paramètres d'`ANNUAL_RECONCILIATION_FILED` : appliqué), l. 44 (notices du dépôt affichées par le
  dialogue de 84-3b : rendues par `VatReturnNotices`), l. 45 (vue en lecture seule isolée : réemployée), l. 46 et
  l. 53 (sous-section du manuel complétée ; `vatReturnNoticeLabel` étendu, liste partie vide), l. 64-67 (C-0-20 :
  le dépôt d'un rectificatif passe par le dialogue de 84-3b, qui lit `acknowledgeable` — rien à changer ici).
  **Interfaces partagées lues** : § 4 (routes, refus, notices de 84-4a : noms et formes employés tels quels), § 7
  (surfaces de 84-3b), § 5 (`PERIOD_REOPENED` laissé à 84-5, A7). Aucune contradiction avec le registre C-0-*.
  **T9** : `docs/api-external.md` l. 247, 2661-2786 décrivent `reopen`, `corrections`, le filtre `period`, les champs
  de l'historique et le delta comme l'écran les consomme ; aucune modification. **Tests d'abord** : rouges constatés
  (14 échecs, puis 27 ; `vitest-rouge*.log`), puis le code. Gates, mutations, écarts et choix : Dev Agent Record.
  Statut : `review`.
- 2026-12-09 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**. Chaque
  prémisse vérifiée au code avant le correctif ; tests écrits d'abord, **10 rouges constatés** (`e844b/p1-rouge.log`),
  puis verts. **Corrigés** (commit `cb3fc2042`) :
  (M1) prémisse vraie — `VatFilingPanel.svelte`, `ouvrirReouverture` : un échec de `getVatReturn` autre que
  404/403/conflit/issue inconnue laissait `reopenOpen` vrai avec `submitting={… || lockVersion === null}`, donc ni
  Annuler, ni Échap, ni fermeture. Correctif : la lecture échouée ferme le dialogue et rend le refus dans le panneau
  (*Rouvrir…* reste offert) ; le dialogue reçoit `loading` (seul *Rouvrir* attend le verrou), `submitting` ne vaut
  plus que pendant l'envoi. Tests : « échec de la lecture (500) », « lecture en cours : Annuler reste actif ».
  (M2) prémisse vraie — `VatFilingSection.reload()` vidait `details` : `current` repassait à `null`, le panneau
  démontait le dialogue, le motif se perdait sur un conflit. Correctif : plus de vidage à la relecture (les décomptes
  lus restent affichés jusqu'à l'arrivée des nouveaux). Test d'intégration Section + panneau, relecture asynchrone :
  « conflit de version : … garde le motif ».
  (L2) notices effacées au dépôt et à la suppression (`surDepot`, `surSuppression`) ; deux tests.
  (L3) *Lire* masqué sur la version courante et le brouillon (`VatReturnHistory`, prop `shownIds`) ; un test.
  (L4) libellé 500/510 : `-0.00` n'est pas un avoir (`isNonZeroDelta`), changement de signe dit par les deux libellés
  (`vat-returns-delta-sign-change`) ; deux tests.
  (L5) brouillon périmé d'un rectificatif : phrase propre (`vat-returns-stale-later-correction`) ; un test.
  (L6) `Dialog.Description` (`vat-returns-reopen-description`), raison du *Rouvrir* désactivé dite dès l'ouverture
  (`aria-describedby`, texte discret puis rouge une fois le champ touché) ; un test ; axe sur le dialogue ouvert
  ajouté à l'étape 2 de l'E2E.
  **Rejeté** : (L1) le manuel promet « les chiffres qu'elle a déclarés pour la période » alors que `declaredDelta` vaut
  `[]` sur cette branche (`depots_tva.rs:1598`, prémisse vraie à ce commit) ; mais 84-5, livrée dans la même release,
  le calcule — branche `story/84-5-concordance-annuelle` lue : `depots_tva.rs` `notices_d_etat` (`"declaredDelta":
  declared`, par `delta_declare_de_la_periode`, `kesh-core/src/accounting/vat_annual.rs:748`), forme
  `MontantDeclare { box: u16, amount: Decimal }` sérialisée `{ box, amount }` (Decimal en chaîne, `serde-str` de
  `kesh-core/Cargo.toml:21`), chiffres non nuls seulement : **identique** à ce que lit `vatReturnNoticeDeclaredDelta`.
  Le manuel décrit la release ; aucune modification.
  **Renvoyé en issue** : le diagnostic de `ERR_INSUFFICIENT_RESOURCES` de l'E2E (point d'attention de la passe, hors
  périmètre ; texte au rapport `done/84-4b-remed-p1.md`).
  Symptômes grepés : `lockVersion === null`, `details = {}`, `stale-later`, `startsWith('-')`, `vat-return-history-open`
  (code, tests, quatre locales, manuel) : aucune autre copie. Trois clés neuves aux quatre locales, `sitesTotal` 5087 →
  **5090** relevé par la garde, `vat-returns-reopen-description` exemptée des gardes G8/G9 de `loader.rs` (37 → 38).
  **Gates réellement passés** (à `cb3fc2042`) : `cargo fmt --check` vert ; clippy workspace vert ; nextest complète
  (place 1) **8667/8667, 27 ignorés** ; `cargo nextest run -p kesh-i18n` 43/43 ; `front.sh 4b review-p1` : check
  vert, lint-i18n-ownership vert, test:unit **8376/8376 (471 fichiers)**, build vert ; E2E partiel **2/2**
  (`vat-return-correction.spec.ts`, `vat-returns.spec.ts`). Statut : `review`.
- 2026-12-09 — **Revue de code P2** (passe ciblée sur la remédiation P1, modèle A) : **0 CRITICAL, 0 HIGH, 0 MEDIUM,
  7 LOW**. Verdict de la passe sur la P1 : M1, M2, L2 à L6 justes et testés ; rejet de L1 fondé. Les sept LOW, dans
  le périmètre, corrigés en un lot (commit `28cb0e18b`), prémisses vérifiées au code, **5 tests rouges constatés**
  (`e844b/p2-rouge.log`) puis verts :
  (L-1) `VatFilingSection` ne passe au panneau qu'un détail **concordant** avec la liste relue (même statut, même
  révision ; `detailConcordant`) : l'ancien détail « déposé » n'est plus rendu sous « Rouverte » le temps d'un
  aller-retour ; un conflit ne change ni l'un ni l'autre, le dialogue reste monté (M2 gardé). Test d'intégration.
  (L-2) sur conflit dans le dialogue, `lockVersion = null` et la version refusée est retenue (`versionRefusee`) ;
  *Rouvrir* ne revient qu'avec le détail relu d'une autre version. Test (bouton désactivé, puis renvoi à la version 6).
  (L-3) jeton `reopenSeq` : la lecture d'un dialogue annulé (`fermerReouverture`) ou rouvert depuis est ignorée. Test.
  (L-4) depuis la vue d'une version passée, *Lire* sur la courante ou le brouillon ramène à la période. Test.
  (L-5) commentaire orphelin retiré (`VatReturnDelta.svelte`).
  (L-6) figure `tva-rectificatif-07-historique-apres-depot.png` reprise de l'E2E de la P1 (sans *Lire* sur la v2).
  (L-7) `vatReturnPayablePhrase` juge « négatif non nul » par `isNonZeroDelta`, règle commune avec l'écart (le site de
  84-3b, même dossier, unifié). Test « -.00 ».
  Aucun `.ftl` ni Rust touché. **Gates réellement passés** (à `28cb0e18b`) : `cargo fmt --check` vert ; Vitest ciblé
  234/234 et `npm run check` 0 erreur ; `front.sh 4b review-p2` : check, lint-i18n-ownership, test:unit **8381/8381
  (471 fichiers)**, build verts ; E2E partiel **2/2** (`vat-return-correction.spec.ts`, `vat-returns.spec.ts`).
  Clippy et nextest non relancés (aucune ligne Rust, aucun catalogue). Statut : `review`.
