# Story 82-4b : Recodage — l'onglet « Lignes de TVA à apparier »

Status: done

<!-- Fille de `82-4-recodage-appariement-tva.md` (mère `split`, 2026-12-05, choix C-82-4-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `6ae7fbb3d`. Les lignes citées valent à `6ae7fbb3d` ; elles se relisent à T0. Statut `drafted` jusqu'à la clôture
     de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principe 6), § 7.2, § 8 (point 3), § 11 (risque 8 : « un aperçu avant d'appliquer »), § 12 ligne
TVA-2.4. **Branche** : `story/82-4b-appariement-tva-ecran`, partie de `epic/82-saisie-recodage`. **Issues** : aucune.
**Migration** : **aucune**. **Type** : onglet neuf d'un écran existant (82-3c), aucun changement de l'API (routes de 82-4a).

**Modules touchés (crates Rust et paquets npm) : deux** — `frontend` (onglet, fonctions pures, tests), `kesh-i18n`
(textes, quatre locales). Pas de découpage.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; écarts au Change Log avant la première ligne.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-4a** (appariement, serveur) | tout | `GET /api/v1/vat-recoding/pairings` (`from`, `to`, `cursor`, `limit` ; réponse `firstAssessedYear`, `totals.vatLinesToPair`, `entries[]` = projection de 82-3b + `pairing { reason, pairs[{ taxLineId, vatCodeId, group, baseLineIds, newBaseLineIds }], toAttach[{ lineId, reason }] }` + `check`, `nextCursor`) et `POST /api/v1/vat-recoding/pairings/apply` (`entries[{ entryId, version, pairs[{ taxLineId, vatCodeId, baseLineIds }] }]`, `acknowledgeClosedPeriods`, `{ accepted, failed }`, bornes de 82-3b) ; raisons `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `NOT_ASSESSED`, `DEFERRED_VAT_ACCOUNT`, `AMBIGUOUS`, `RATE_MISSING`, `SEVERAL_CODES`, `NO_BASE`, `NO_MATCH` ; code d'élément `VAT_PAIRING_NO_LONGER_MATCHES` — AC-1 à AC-4 de sa fiche ; **elle classe elle-même ce code à `AUTRES_CODES_VAT`** (C-82-4a-14, décision C-82-0-8) | fiche **`ready-for-dev`** (validation P4 faite) |
| **82-3c** (écran du recodage) | tout | page `frontend/src/routes/(app)/journal-entries/vat-recoding/+page.svelte` et `+page.ts` ; **coque à onglets** `frontend/src/lib/features/vat-recoding/VatRecodingScreen.svelte` (période partagée, accusé, compte rendu, `?vue=`, patron ARIA, table des onglets, barre affichée à partir de deux onglets) et pièces détachées **sous ces noms** : `VatRecodingPeriodFilter.svelte`, `VatRecodingPager.svelte`, `VatRecodingAcknowledgeDialog.svelte`, `VatRecodingReport.svelte` ; dans `vat-recoding.ts` : `decouperEnLots(elements, { cle, nbLignes, partenaire })`, `etatEcriture(entry: EcritureJugee, role, choix?)`, `motifRefus` (gabarit `vat-recoding-refusal-`), `raisonSansProposition` (gabarit `vat-recoding-reason-`) ; constantes de lot de `vat-recoding.types.ts` ; accessibilité (AC-1, **AC-1 bis**, AC-2 à AC-8 de sa fiche ; C-82-3c-9) ; la phrase de la raison `VAT_LINE_TO_PAIR`, dont **le lien vers `?vue=appariement` est ajouté par cette story** (82-3c AC-3) | fiche **`ready-for-dev`** (validation P5 faite) |
| **81-5a** (formulaire codé) | avertissements, garde | `vat-entry-warnings.ts` (table close des avertissements de 81-4b) ; la garde sur le tableau des codes `VAT_*` de `docs/api-external.md` et sa liste en dur `AUTRES_CODES_VAT` (fiche `81-5a-ligne-codee-formulaire.md`, ~:405-418 ; absente du code au 2026-12-05) — **simple vérification à T0** : 82-4a classe `VAT_PAIRING_NO_LONGER_MATCHES`, 82-3b les `VAT_RECODING_*` ; le formulaire d'écriture à cellules de TVA (chemin de rattachement à la main d'une écriture encore modifiable) | fiche **`drafted`** |
| **81-1b** (écran des codes) | libellés des codes | `listVatCodes(date?)` (`vat-codes.api.ts:29`), `codeLabel(c)` (`vat-codes-labels.ts:85`) | **fusionnée** |
| **81-1c** (codes lisibles) | libellés, E2E | jeu suisse aux codes lisibles (`TVA`, `IPM`, `IPI`…, `JEU_SUISSE`, `crates/kesh-core/src/accounting/vat_codes.rs:431`), `GET /vat-codes?date=` et `atDate` ; les anciens noms (`VN`, `400N`…) n'existent plus | **fusionnée** |
| **81-1d** (sélecteur de code) | libellés des codes | `libelleOption` (`frontend/src/lib/features/vat-codes/vat-code-select.ts:162`, « nom clair, taux à la date (CODE · chiffre) ») et le chargeur daté `CodesALaDate` (`vat-codes-at-date.svelte.ts:39`), par la table `CodesParDate` de 82-3c (AC-1 bis, C-82-3c-14 ; réemployée, C-82-4b-12) ; `texteDeValeur` (`vat-code-select.ts:264`, `#id` hors liste, C-82-4b-13) ; **le composant `VatCodeSelect` n'est pas employé ici** (aucun sélecteur de code dans l'onglet, C-82-4b-3) | **fusionnée** |
| **88-2** (le plus strict l'emporte) | causes des gels | `freezeCauseLabel(cause)` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17`), par `etatEcriture` de 82-3c | **fusionnée** dans la branche de l'epic *(validation PA1 : la ligne la disait non fusionnée ; `epic/tva-8-gels` est ancêtre de la branche, relu au code)* |
| **82-2b** (dialogue « Modifier les attributs ») | remède d'une ligne à rattacher | le bouton « Modifier les attributs » de la fiche d'écriture (AC-1 de sa fiche), **offert seulement quand le `PUT` ne couvre pas le besoin** (`entry.modifiable` faux ou montants gelés) : une écriture encore modifiable se rattache par le formulaire (81-5a), une autre par ce dialogue ; l'onglet n'y ajoute qu'un lien vers la fiche (`EntryLink`, `newTab`) | fiche **`ready-for-dev`** (validation P8 faite) |

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux, sur l'écran du recodage, un onglet où **voir
écriture par écriture les lignes de TVA sans code**, **les liens base ↔ TVA que Kesh propose** et **la raison** de celles
qu'il laisse à rattacher, **sélectionner** les liens que je confirme (une écriture et sa contre-passation ensemble) et
**les appliquer par lots** avec un compte rendu, afin de **rattacher la TVA de mes écritures passées en sachant
exactement ce qui change**.

## Contexte

- Le serveur (82-4a) décide, propose, juge à blanc et recalcule à l'application ; l'onglet **n'ajoute aucune règle** :
  il montre ce que le serveur rend, laisse choisir et rend le compte rendu (« l'écran conseille, le serveur tranche »).
- **Générique** : méthode, convenu ou reçu, assujettissement se règlent par année ; l'onglet ne les connaît pas : ils lui
  arrivent comme raisons (`NET_RATE_VAT_LINE`, `RECEIVED_MODE`, `NOT_ASSESSED`).
- **Un seul écran** (C-82-4-2) : la page de 82-3c gagne deux onglets, « Lignes sans code » (82-3c) et « Lignes de TVA à
  apparier » (cette story), qui partagent la période, l'accusé, le compte rendu et la pagination.

## Acceptance Criteria

**AC-1 — Où.** La page `/journal-entries/vat-recoding` (82-3c) gagne son second onglet : la story **ajoute une ligne à la
table des onglets de la coque** de 82-3c (`VatRecodingScreen.svelte`, AC-1 bis de sa fiche) — « Lignes de TVA à apparier »,
`?vue=appariement` — et la barre d'onglets, que la coque n'affiche qu'à partir de deux onglets, apparaît. ⚠️ **Le test de 82-3c « aucune barre
avec un seul onglet » se joue sur la table réelle** : il rougit dès cette ligne ajoutée. La story le **rejoue sur une table
d'un seul onglet injectée** : 82-3c teste déjà sa coque « avec un faux second onglet d'essai » (AC-9 de sa fiche, vidage
inter-onglets) : la table y est probablement substituable ; T0 relit par où (propriété, ou module de la table simulé par
le test). Si T0 ne trouve aucune substitution possible, la story ajoute à la coque une propriété facultative de table, **par défaut la table réelle** (retouche de code
de 82-3c sans changement de comportement), et y rejoue le test — l'assertion « aucune barre avec un seul onglet » est
**gardée, non supprimée** ; seul son montage change, **seule retouche d'un test de 82-3c, écrite au Change Log**
(C-82-4b-9). L'URL (`?vue=`,
valeur inconnue → `lignes`, `goto` sans `replaceState`), le patron ARIA des onglets (`tablist`, `tab`, `tabpanel`, flèches)
et la période partagée sont **ceux de la coque**, non réécrits ici ; le titre d'onglet de la page ne change pas. Composant
`frontend/src/lib/features/vat-recoding/VatPairingTab.svelte` ; client et types dans la feature `vat-recoding/`
(`vat-pairing.api.ts`, `vat-pairing.types.ts`), fonctions pures dans `vat-pairing.ts`. Même garde de rôle (`+page.ts` de
82-3c, inchangé), même bouton d'entrée depuis la liste des écritures. **Lien depuis l'autre onglet** : la phrase de la
raison `VAT_LINE_TO_PAIR` de l'onglet « Lignes sans code » (82-3c AC-3, « sa ligne de TVA se rattache par
l'appariement ») gagne un lien vers `?vue=appariement` (même période, aucun appel avant « Afficher »). **Période
partagée** (une seule valeur, tenue par la coque ; changer d'onglet ne relance aucun appel avant « Afficher »).
**Après un compte rendu d'application dans l'un des onglets, les résultats de l'autre sont périmés** (une base appariée a
reçu un code et quitte « Lignes sans code » ; une base recodée change les groupes que l'appariement proposerait) : la coque
les vide et l'onglet l'indique (« Relancez l'affichage »), sans appel automatique.

**AC-2 — Filtres et borne.** Ceux de 82-3c (AC-2 de sa fiche), **réemployés** (`VatRecodingPeriodFilter.svelte` ; C-82-4b-2),
sans liste de comptes. Borne basse, `firstAssessedYear: null` et refus `400` : mêmes affichages que 82-3c. Total : « N lignes
de TVA sans code dans cette période » (`totals.vatLinesToPair`).

**AC-3 — L'aperçu.** Pour chaque écriture : en-tête de 82-3c (date suisse, `EntryLink`, journal, libellé, paire
contre-passée), toutes ses lignes (compte, débit, crédit, code actuel). **Libellé d'un code** *(adaptation à 81-1d)* :
partout dans l'onglet, celui du sélecteur de 81-1d, `libelleOption` (`vat-code-select.ts:162`, « nom clair, taux à la
date (CODE · chiffre) »), lu dans la liste du chargeur `CodesALaDate` **de la date de l'écriture** (`entryDate` de la
projection), obtenu par `pour(entryDate)` de la table `CodesParDate` de 82-3c (AC-1 bis, C-82-3c-14), réemployée, non
recopiée (C-82-4b-12) ; **le libellé est rendu par `texteDeValeur`** (`vat-code-select.ts:264`) appelée avec `value` =
l'identifiant, `codes` = la liste du chargeur, `locale` = `i18nLocale()` (`VatCodeSelect.svelte:91`), `provenance` `null`,
`accountDefault` `null`, `method` `null` (sans code : « Aucune » ; hors liste : `#id` ; sinon `libelleOption` suivi de la marque « (inactif) » d'un code
inactif — jamais « (défaut du compte) » ni « (hors méthode) ») : **aucune fonction de libellé ni de repli `#id` propre à
l'onglet** (C-82-4b-13). **Tant que le chargeur de cette date n'a reçu aucune liste (`etat` `loading`), le libellé est un
espace réservé neutre (« … », `aria-busy`), jamais `#id`** ; si le chargement a échoué (`etat` `error`), `#id` et **une
seule phrase par page** (`vat-recoding-pairing-codes-unavailable`, littéral de l'onglet : « Les libellés des codes n'ont pas
pu être lus : les identifiants sont affichés ») ; la locale est celle du sélecteur de 81-1d, `i18nLocale()` (`VatCodeSelect.svelte:91`).
Puis :
- **chaque paire proposée** : « TVA ligne n ↔ base ligne(s) m » avec le code (`libelleOption`), la TVA et la base (montants en
  forme suisse), la mention « la base recevra aussi ce code » quand `newBaseLineIds` n'est pas vide, et une **case
  décochée au départ** (un lien n'est posé que sur confirmation ; `CLAUDE.md` § *Un appariement propose*) ;
- **chaque ligne à rattacher** : sa raison traduite par `raisonARattacher(reason)` (`vat-pairing.ts`, table close, AC-6), une
  phrase de remède **par famille** : `AMBIGUOUS`, `NO_MATCH`, `NO_BASE` : « rattachez-la à la main depuis la fiche de
  l'écriture » — par le **formulaire** si l'écriture est encore modifiable (cellules de TVA de 81-5a), sinon par
  *Modifier les attributs* (82-2b, bouton offert seulement quand le `PUT` ne couvre pas le besoin) ; pour `NO_BASE`, la base
  d'une TVA à l'importation s'y déclare ; `SEVERAL_CODES` : « une seule ligne de TVA pour plusieurs codes : si l'écriture a
  été saisie à la main, corrigez-la pour scinder la ligne ; celle d'une pièce (facture, facture fournisseur) ne se corrige
  pas : rattachez sa TVA à la main à l'une des bases depuis la fiche, l'écart sera signalé » (82-4a Q-82-4a-4 : le `PUT`
  est refusé pour l'écriture d'une pièce, `crates/kesh-db/src/repositories/journal_entries.rs:1981-1983` ; le geste pose la
  TVA sur un groupe en acceptant l'avertissement) ; `RATE_MISSING` : « aucun taux de TVA à cette date : complétez les
  taux » ; `DEFERRED_VAT_ACCOUNT` : « pas encore pris en charge par Kesh » ; `NOT_ASSESSED` (raison d'écriture, **phrase
  propre à l'onglet**, C-82-4b-11) : « date hors de l'assujettissement, ou année de TVA non réglée : une ligne de TVA n'y a
  pas sa place — vérifiez la date de l'écriture ou réglez l'année dans les paramètres TVA ; si c'est
  l'année qui n'était pas réglée, l'écriture redevient appariable une fois l'année réglée » (82-4a : `MotifNonAssujetti::HorsInscription` et `AnneeNonReglee`, aucune paire ;
  la même chaîne JSON désigne à 82-3c une **ligne de base** à qui choisir un code hors champ au sélecteur — un autre
  fait, un autre remède) ; **les deux raisons d'écriture partagées avec 82-3c** (`RECEIVED_MODE`, `NET_RATE_VAT_LINE`,
  mêmes chaînes JSON et même fait, 82-4a AC-1) : **la phrase de `raisonSansProposition` de 82-3c**, à laquelle
  `raisonARattacher` délègue (une clé par raison, `vat-recoding-reason-` ; C-82-4b-7) — dont la phrase de `NET_RATE_VAT_LINE` ne doit pas promettre une correction refusée pour l'écriture d'une
  pièce (82-3c l'a remédié à sa validation P3 : « ses lignes de TVA sont à revoir dans l'écriture » ; T0 le relit, et un test
  refuse toute promesse de correction) — et le lien vers la fiche de l'écriture
  (`EntryLink`, `newTab`) ; aucune case ; une raison d'écriture (`pairing.reason`) se dit **une fois** pour l'écriture, non
  par ligne ;
- **états** : `etatEcriture` de 82-3c **réemployée** (précédence réévaluation > refus de gel > refus à blanc > accusé >
  permis, rôle `Admin` / `Comptable`), appelée **sans `choix`** (aucun sélecteur) : un refus à blanc (`check.refusal`)
  désactive les cases de l'écriture **sans libération possible** (la remédiation passe par la fiche ; C-82-4b-3) et
  s'affiche par `motifRefus(check.refusal.code, …)` de 82-3c avec le rang de la ligne ; `check.warnings` affichés comme
  à 82-3c (AC-3) : **la règle d'`avertissementApercu(w)` de 82-3c réemployée** (un `VAT_AMOUNT_DEVIATION` à `found`
  `"0.00"` — ici celui d'un groupe existant resté sans ligne `tax`, que l'aperçu de 82-4a rend, C-82-4a-13 — est une
  **note neutre**, `role="note"`, non une alarme), tout autre avertissement par `vat-entry-warnings.ts` (81-5a). ⚠️ **Pas
  la phrase de 82-3c** (`vat-recoding-note-no-tax-line`, « l'écriture ne porte pas de ligne de TVA… ») : une écriture de
  cet onglet porte toujours une ligne de TVA, la phrase y serait fausse. Phrase propre
  `vat-recoding-pairing-note-group-without-tax` : « Ligne n : aucune ligne de TVA n'est rattachée à ce groupe (attendue :
  X). Si l'une des lignes de TVA de l'écriture lui revient, rattachez-la à la main depuis la fiche de l'écriture. » Si
  `avertissementApercu` de 82-3c ne sépare pas son test de sa phrase, la story **en extrait le prédicat** (`found` nul, test
  sur la chaîne décimale) **ou** lui fait prendre un **constructeur de phrase** facultatif (fonction, par défaut celui de
  82-3c), **sans changer la phrase ni les tests de 82-3c**. ⛔ **Jamais une clé passée en paramètre** : un `i18nMsg(cle, …)`
  à premier argument variable est un site non résolu de la garde de clés (`sitesNonResolus`), et la clé n'y serait plus lue
  par la garde B — une clé manquante à l'un des catalogues rendrait du français en repli, sans signal. Le littéral
  `i18nMsg('vat-recoding-pairing-note-group-without-tax', …)` vit **dans l'onglet** (et dans lui seul) ; le compte rendu
  (`VatRecodingReport`) reçoit **la fonction qui rend l'avertissement**, comme il reçoit ses libellés (C-82-4b-10) ; le
  compteur de l'AC-4 dit « dont K avec avertissement » comme celui de 82-3c (C-82-3c-11) ;
- **sélection partielle dans une écriture** : quand une écriture porte plusieurs paires et que certaines seulement sont
  cochées, une phrase sous l'écriture dit que **les liens non cochés ne seront plus proposés** après l'application et se
  rattacheront à la main (82-4a C-82-4a-9 : l'écriture, codée en partie, n'offre plus que ses groupes existants) ; aucune
  case n'est cochée d'office pour l'éviter (C-82-4b-6) ;
- **paire contre-passée** : une paire se **reconnaît par le rang de sa ligne de TVA** (`lineOrder` de la ligne `taxLineId`
  dans `lines[]` de la projection de 82-3b ; la contre-passation garde l'ordre des lignes,
  `crates/kesh-db/src/repositories/journal_entries.rs:3745-3750`, lecture `ORDER BY line_order` `:3761`) **et son `vatCodeId`** ; cocher une paire d'une écriture coche, dans sa contre-passation (nommée par
  `reversesEntryId` / `reversedByEntryId`), la paire de même rang de ligne de TVA et de même code, si elle est sur la page
  et sélectionnable ; sinon (absente de la page, refusée, ou aucune paire de ce rang et de ce code) une phrase le dit, sans
  bloquer (82-2, Q-82-2-3) ;
- **filtre local** « masquer les écritures sans proposition » (case, page courante seulement, aucun appel) ;
- **accessibilité** (exigences de 82-3c, AC-3) : cause en texte lié (`aria-describedby`), nom accessible de chaque case
  (« Apparier la TVA de la ligne 3 de l'écriture n° 41 »), compteur et compte rendu en `aria-live="polite"`.

**AC-4 — Sélection, envoi, accusé, compte rendu.** « Tout sélectionner sur la page » (paires des écritures
sélectionnables) ; compteur « N liens dans M écritures, dont K avec avertissement » (K : écritures sélectionnées dont `check.warnings` n'est
pas vide, notes neutres comprises, comme 82-3c C-82-3c-11) ; « Apparier la sélection », désactivé pendant l'envoi et sur
sélection vide. Corps par une fonction pure `corpsAppariement(selection, entries)` (`vat-pairing.ts`) : par écriture,
`entryId`, `version` de l'aperçu, les paires cochées (`taxLineId`, `vatCodeId`, `baseLineIds` tels que lus) ; découpage en
lots aux bornes de 82-3b (constantes de `vat-recoding.types.ts`, 82-3c, réemployées ; lignes comptées = **les lignes
citées** des paires cochées — chaque `taxLineId` et chaque élément de `baseLineIds`, bases déjà codées d'un groupe existant
comprises —, comme le serveur compte la borne avant toute lecture, 82-4a AC-4 et C-82-4a-10 ; une ligne n'étant citée
qu'une fois par lot, une écriture et sa contre-passation tiennent toujours dans un lot de 1000 lignes), une écriture et sa
contre-passation gardées ensemble — **par `decouperEnLots(elements, { cle, nbLignes, partenaire })` de 82-3c** (AC-1 bis
de sa fiche), `nbLignes` rendant ce compte (C-82-4b-2). Accusé avant l'envoi (`VatRecodingAcknowledgeDialog.svelte`), rejeu
« Confirmer et réessayer » avec le corps conservé, compte rendu (`VatRecodingReport.svelte` : « N écritures appariées, M
refusées »), arrêt sur erreur globale, réponse perdue : **ceux de 82-3c** (AC-5, AC-6 de sa fiche), réemployés ; les
libellés propres à l'onglet (« appariées », « appariée d'un seul côté ») passent au compte rendu par ses paramètres, sans
seconde copie du composant. `failed[]` porte un code de **l'ensemble clos des `errorCode` d'un élément de 82-3b**
(`NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT`, gels, accusé, codes de 81-4b, `VAT_RECODING_BEFORE_FIRST_YEAR`…), que
`motifRefus` couvre déjà, **complété** par 82-4a d'un seul code : `motifRefus` gagne `VAT_PAIRING_NO_LONGER_MATCHES` (« la
proposition a changé depuis l'affichage : rechargez la page », avec le rang de la ligne de TVA lu par `details.taxLineId`
dans l'aperçu, **adapté par l'onglet avant de passer `failed[]` au compte rendu** : `details.taxLineId` → `details.line`
= `lineOrder` de la ligne de l'aperçu, la forme `{ line }` de `motifRefus` ; id introuvable → phrase sans rang, jamais vide) **sous son gabarit unique
`vat-recoding-refusal-`** (AC-6) ; le compte rendu liste aussi les avertissements des écritures appariées (`warnings` de
`accepted[]`) et signale une paire contre-passée **appariée d'un seul côté** ; après le compte rendu, la page se relit (les
lignes appariées disparaissent ; une écriture dont une ligne de TVA reste à rattacher demeure listée).

**AC-5 — Pagination.** Celle de 82-3c (`VatRecodingPager.svelte` : pile de curseurs, sélection par page, 50 / 100 / 200),
réemployée.

**AC-6 — i18n et gardes.** Chaînes dans les quatre catalogues, préfixe `vat-recoding-pairing-` (la feature `vat-recoding/`
garde son préfixe pour `lint-i18n-ownership`) ; `raisonARattacher` est une table close (raison → `[suffixe de clé, repli
français]`, un seul site de gabarit `i18nMsg` sous `vat-recoding-pairing-reason-`, patron de `motifRefus`) des **sept**
raisons propres à l'onglet (`AMBIGUOUS`, `NO_MATCH`, `NO_BASE`, `SEVERAL_CODES`, `RATE_MISSING`,
`DEFERRED_VAT_ACCOUNT`, `NOT_ASSESSED` — C-82-4b-11), qui **délègue** les deux raisons partagées (`RECEIVED_MODE`,
`NET_RATE_VAT_LINE`) à `raisonSansProposition` de 82-3c, sans seconde clé (C-82-4b-7) ; **le bloc `vat-recoding-pairing-reason-` compte
sept clés** (cardinalité aux gardes), la note `vat-recoding-pairing-note-group-without-tax` et la phrase `vat-recoding-pairing-codes-unavailable` sont des **littéraux** de l'onglet
(AC-3) : `sitesNonResolus` et `relais` **ne bougent pas** ; changent, recomptés depuis la source après la fusion : `sitesTotal`,
et, pour le **site de gabarit neuf** de `raisonARattacher` *(validation P6)*, `ATTENDU.sitesGabarit` (`:1470`, **+1**, relu à T0), une
ligne de `SITES_GABARIT_ATTENDUS` (`<fichier de raisonARattacher>  vat-recoding-pairing-reason-`), un préfixe de
`MOTIFS_DYNAMIQUES` (sept valeurs) et sa ligne de `CARDINALITES`, ainsi que les deux nombres du titre du test « les N préfixes
dynamiques sont déclarés, et leurs M sites confrontés » (`:1912`, relu à T0 ; 12 et 14 au code à `6ae7fbb3d`, **valeurs indicatives** : 81-5a, 82-3c et d'autres stories ajoutent aussi des sites de gabarit — **recompter à la source à T0 et après chaque fusion**, ne jamais recopier ces nombres ; seul « +1 » est le fait de cette story) ; inscrite aux tables des gardes de clés
dynamiques de `frontend/src/lib/shared/i18n-keys.test.ts` (`MOTIFS_DYNAMIQUES` `:1506`, `CARDINALITES` `:1603`,
`SITES_GABARIT_ATTENDUS` `:1697`, relues à T0) ; une raison inconnue s'affiche par son code, jamais vide ;
`sitesTotal` recompté depuis la source après la fusion ; aucune fonction `*Label` à littéral ; un repli par clé. **Garde de
81-5a sur `docs/api-external.md`** : 82-4a ajoute `VAT_PAIRING_NO_LONGER_MATCHES` (qui commence par `VAT_`) au tableau des
codes d'erreur **et le classe elle-même à `AUTRES_CODES_VAT`** (C-82-4a-14, décision C-82-0-8 : aucune fusion ne laisse la
garde rouge) ; cette story **ne touche ni le tableau ni la liste** — T0 **vérifie seulement** que le code y figure (garde
promise par la fiche 81-5a, absente du code au 2026-12-05 ; si elle est au code et que le code manque, écart de 82-4a écrit
au Change Log, non corrigé en silence ici). La phrase de
`VAT_PAIRING_NO_LONGER_MATCHES` s'ajoute à la table de `motifRefus` **sous son gabarit unique** : sa clé est
`vat-recoding-refusal-<suffixe>` (une clé du bloc `vat-recoding-pairing-` ne pourrait pas sortir du seul site de gabarit de
`motifRefus` ; 82-3c AC-6), non une seconde table ; la cardinalité de `motifRefus` aux gardes de clés dynamiques monte
d'une unité.

**AC-7 — Tests.**
- **Vitest** : `corpsAppariement` (paires cochées seules, lot découpé au compte des lignes **citées** — un groupe existant
  à nombreuses bases déjà codées compte toutes ses bases —, paire contre-passée gardée, écriture sans paire cochée omise,
  accusé) ; `raisonARattacher` (chaque raison propre, `NOT_ASSESSED` par sa phrase propre et non par celle de 82-3c, délégation des
  deux raisons partagées à `raisonSansProposition`, raison inconnue) ; libellé du code d'une paire par `libelleOption` à la
  date de l'écriture (deux écritures de dates de part et d'autre d'un changement de taux : deux taux au libellé), `#id` hors
liste, espace réservé pendant le chargement (jamais `#id`), `#id` et phrase unique en cas d'échec, « (inactif) » (codes de test tirés de la fixture `jeu-suisse.test-helper.ts` de 81-1d ou d'une
  fixture propre, **jamais d'un ancien nom** `VN`, `400N`…) ; onglet : barre à deux onglets et URL, lien depuis la raison `VAT_LINE_TO_PAIR` de l'autre onglet,
  période partagée, rendu d'une écriture de chaque état et de chaque raison, case décochée au départ, mention « la base
  recevra aussi ce code », phrase de sélection partielle (deux paires, une cochée), filtre local, paire contre-passée cochée
  ensemble (même `lineOrder` et même code ; sans paire de même rang : phrase), phrase de `SEVERAL_CODES` (deux recours :
  écriture saisie à la main, écriture d'une pièce), onglet périmé après application dans chacun des deux onglets, valeur de
  `vue` inconnue, clavier des onglets,
  confirmation d'accusé, compte rendu avec
  `VAT_PAIRING_NO_LONGER_MATCHES` (rang de la ligne de TVA par `lineOrder` ; `taxLineId` absent de l'aperçu : phrase sans
  rang, non vide), `check.warnings` à `found` `"0.00"` rendu en note neutre **par la phrase de l'onglet** (non celle de
  82-3c), à l'aperçu et au compte rendu, compteur « dont K avec avertissement », note de l'onglet à clé littérale (garde de clés : `sitesNonResolus` inchangé), relecture, double clic (un envoi), pagination.
- **E2E partiel** (`frontend/tests/e2e/vat-pairing.spec.ts`, sélecteurs par `data-testid`) : société de démonstration
  assujettie (jeu suisse installé par `POST /api/v1/vat-codes/swiss-set`, patron de `account-vat-default-reports.spec.ts:130`
  et de `vat-rate-at-date.spec.ts:46` ; année réglée posée par l'API **après** la création des écritures, pour que celles-ci restent sans code), défaut
  de compte sur les charges, trois écritures d'achat sans code portant l'impôt préalable (une exacte, une à deux centimes,
  une à deux charges de codes par défaut distincts au même taux et deux lignes de TVA égales) — **les codes posés en
  défaut se retrouvent par l'API du catalogue** (`GET /api/v1/vat-codes?date=`, genre `purchase`, `rateCategory`
  `normal`, chiffres 400 et 405 : `IPM` et `IPI` dans le jeu de 81-1c, cités pour l'exemple), **jamais par un nom écrit
  en dur** *(adaptation à 81-1c)* ; l'onglet propose la
  première, laisse les deux autres à rattacher (`NO_MATCH`, `AMBIGUOUS`) ; l'utilisateur coche et applique ; la fiche de
  l'écriture appariée montre les codes, rôles et groupes (colonne de 81-5a), montants inchangés ; la liste relue ne la
  montre plus.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : les deux onglets, une page
  d'aperçu avec paire proposée (base déjà codée et base à coder), chaque famille de raison, une écriture gelée, la
  confirmation d'accusé, le compte rendu avec `VAT_PAIRING_NO_LONGER_MATCHES` — jointes au Dev Agent Record et au prompt de
  la revue de code.

**AC-8 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, dans la sous-section de
82-3c « Recoder la TVA des écritures existantes » : un paragraphe « Apparier les lignes de TVA » — ce que fait l'onglet, la
règle (base × taux à un centime près par ligne de base, part déductible, une seule lecture possible), la case jamais cochée
d'office, la sélection partielle (un lien non coché n'est plus proposé ensuite), chaque raison « à rattacher » et son
remède (fiche de l'écriture : formulaire si elle est encore modifiable, sinon dialogue « Modifier les attributs » de 82-2b ;
une TVA commune à plusieurs codes : correction de l'écriture saisie à la main, rattachement à la main avec écart signalé
pour l'écriture d'une pièce ; en TDFN ou au taux forfaitaire, l'écriture d'une pièce ne se corrige pas dans cette
version ; base déclarée d'une TVA à l'importation), le recalcul au moment d'appliquer ; un `\keshscreenshot` de
l'onglet. PDF non commité dans la branche.

**AC-9 — Transversal.** *Audit* : rien côté client (une entrée du geste par écriture, 82-4a). *RBAC* : Administrateur et
Comptable (garde de 82-3c, `403` du serveur) ; l'accusé est celui de l'Administrateur connecté. *Multi-société* : aucun
identifiant de société passé, aucun cache entre sociétés. *Registres de routes, API externe, MCP* : aucun changement.
*Migration* : aucune.

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances avant de commencer** : 82-4a fusionnée (formes exactes, raisons, code
  d'élément, bornes) ; 82-3c fusionnée (page, coque et pièces détachées de son AC-1 bis, `etatEcriture`, `EcritureJugee`,
  `decouperEnLots`, `corpsApplication`, `motifRefus`, `raisonSansProposition`, phrase de `VAT_LINE_TO_PAIR`) et ce qui en
  est réemployable tel quel — sinon le rendre générique sans changer le comportement de
  l'onglet de 82-3c (ses tests verts sans retouche d'assertion, **sauf** le test « aucune barre avec un seul onglet », AC-1, C-82-4b-9) ; 81-1b, 81-1d
  (fusionnée : `libelleOption`, `CodesALaDate`, table `CodesParDate` de 82-3c), 88-2, 81-5a (`vat-entry-warnings.ts`), 82-2b (bouton
  de la fiche) ; *(validation P4 : `NOT_ASSESSED` a sa phrase propre dans `raisonARattacher`, C-82-4b-11 — la phrase de 82-3c vise une ligne de base et son sélecteur ; T0 relit seulement que `raisonSansProposition` n'est pas appelée pour elle)* ; forme d'`avertissementApercu` de 82-3c relue (test de `found` nul séparable de sa phrase, ou non ; AC-3, C-82-4b-10). Écarts au Change Log, ligne lue citée.
- [x] **T0 bis** *(validation PA1, reprise PA2)* : relire que la table `CodesParDate` de 82-3c existe au code à la fusion et
  que la coque la passe à l'onglet (C-82-4b-12) ; relire `texteDeValeur` (`vat-code-select.ts:264`) comme rendu des libellés (C-82-4b-13).
- [x] **T1 — Fonctions pures et client** (AC-3, AC-4, AC-6) : `corpsAppariement`, `raisonARattacher` ; Vitest rouges d'abord.
- [x] **T2 — Onglets et onglet d'appariement** (AC-1 à AC-5) ; Vitest.
- [x] **T3 — i18n et gardes** (AC-6).
- [x] **T4 — E2E partiel et captures** (AC-7).
- [x] **T5 — Manuel** (AC-8).
- [x] **T6 — Gates** : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel ; `gate-ci` et E2E
  complet à la fin de l'epic. Propagation après chaque correctif : greper `vat-recoding-pairing`, `VAT_PAIRING_`, les noms
  des raisons, dans la feature, la page, les catalogues et le manuel.

## Dev Notes

- **Aucune règle côté client** : paires, raisons, verdicts et contrôles viennent du serveur ; l'onglet ne calcule que
  l'état d'affichage (`etatEcriture` de 82-3c) et le corps (`corpsAppariement`).
- **Réemployer, non recopier** : coque à onglets, `VatRecodingPeriodFilter`, `VatRecodingPager`,
  `VatRecodingAcknowledgeDialog`, `VatRecodingReport`, `decouperEnLots`, `etatEcriture` (sur `EcritureJugee`), `motifRefus`,
  `raisonSansProposition` sont ceux de 82-3c (AC-1 bis de sa fiche) ; si T0 constate un écart de nom ou de forme, il
  l'écrit au Change Log et rend la pièce générique sans changer le comportement de l'onglet de 82-3c (C-82-4b-2).
- **Aucun sélecteur de code** dans cet onglet : un lien se confirme tel que proposé, ou se pose à la main depuis la fiche
  (82-2b). Kesh ne devine pas d'alternative.
- **Existant** (branche de l'epic) : liste des écritures `frontend/src/routes/(app)/journal-entries/+page.svelte` ;
  `EntryLink.svelte` (`frontend/src/lib/shared/navigation/`) ; `formatSwissDate` `frontend/src/lib/shared/utils/swiss-date.ts:67`.

### References

- Conception § 0, § 7.2, § 8 point 3, § 11 risque 8, § 12 TVA-2.4 ; fiches 82-4a (AC-1 à AC-4), 82-3c (AC-1 à AC-8), 82-2b
  (AC-1), 88-2 (AC-6), 81-1b, 81-5a ; mère 82-4.

## Notes de version

*Ajout.* **Onglet « Lignes de TVA à apparier »** de l'écran *Recoder la TVA* : pour les écritures qui portent la TVA sur un
compte de TVA sans code, voyez les liens base ↔ TVA que Kesh propose et pourquoi il laisse les autres à rattacher,
confirmez les liens choisis — une écriture et sa contre-passation ensemble — et appliquez par lots, avec un compte rendu.

## Choix autonomes et questions produit

### Choix

- **C-82-4b-1** — **Onglet de l'écran de 82-3c**, non page neuve (C-82-4-2) ; onglet dans l'URL pour que le lien et le
  retour arrière y ramènent.
- **C-82-4b-2** — **Réemploi des pièces de 82-3c** (filtre de période, pagination, accusé, compte rendu, découpage,
  `etatEcriture`, `motifRefus`) ; extraites à T0 si 82-3c ne les a pas détachées. Alternative : recopier — refusé (DRY).
  ⚠️ *(validation P1)* **82-3c ne nomme aucune de ces pièces et ne prévoit aucun onglet** (sa fiche : un seul écran
  monolithique, `corpsApplication` qui découpe en lots à l'intérieur, `etatEcriture(entry, role, choix)` typée sur
  l'écriture de 82-3b avec `candidate` et `proposal`). *(Validation P2 : depuis la validation P2 de 82-3c, sa fiche livre
  ce contrat — AC-1 bis, C-82-3c-9 — sous les noms `VatRecodingScreen.svelte` (coque), `VatRecodingPeriodFilter.svelte`,
  `VatRecodingPager.svelte`, `VatRecodingAcknowledgeDialog.svelte`, `VatRecodingReport.svelte`, `decouperEnLots`,
  `EcritureJugee` ; la phrase ci-dessus vaut à la date de la P1.)* **Contrat que cette story relit à T0** : (a) une coque d'écran à onglets qui tient la période, l'accusé et le compte rendu ; (b) un composant de filtre de
  période ; (c) une fonction de découpage en lots générique sur l'élément (clé d'écriture, nombre de lignes, partenaire
  contre-passé) ; (d) `etatEcriture` sur un type structurel commun aux deux projections (identité, `version`, verdicts,
  `check`, partenaire), `choix` facultatif ; (e) le dialogue d'accusé et le compte rendu ; *(validation P5, reprise PA2)* (f) **au plus** deux
  retouches de code de 82-3c sans changement de comportement, chacune **seulement si T0 la constate nécessaire** *(validation
  P6)*, **comptées dans cette liste** : la table d'onglets
  substituable de la coque (AC-1) et la phrase d'avertissement de `avertissementApercu` / `VatRecodingReport` rendue
  substituable (AC-3). *(validation PA2)* Le chargeur par date n'en est pas une : `CodesParDate` de 82-3c est réemployée
  (C-82-4b-12) ; *(validation PA3)* (g) la **table `CodesParDate`** (`pour(date)`, AC-1 bis de 82-3c) que la coque tient et
  **transmet à l'onglet** (T0 bis relit le mode de transmission, propriété ou contexte ; les tests de l'onglet lui passent une
  table d'essai) — `pour` s'appelle depuis le script ou un `$derived`, jamais sous une écriture d'état réactif (la table
  n'est pas réactive, l'`etat` du chargeur l'est). Les tests de 82-3c restent verts
  sans retouche d'assertion *(validation P4 : sauf le test « aucune barre avec un seul onglet », rejoué sur une table
  injectée, C-82-4b-9)* ; si l'extraction touche plus que ces pièces, la story est redécoupée.
- **C-82-4b-3** — **Pas de sélecteur de code ni de rattachement manuel dans l'onglet** : la proposition se confirme ou non ;
  le rattachement manuel passe par la fiche (dialogue de 82-2b). Alternative : un éditeur de paires dans l'onglet — un
  second écran du geste, à ajouter si l'usage le demande (Q-82-4b-2).
- **C-82-4b-4** — **Cases décochées au départ**, « Tout sélectionner » comme confirmation en bloc (C-82-3c-7).
- **C-82-4b-5** — **Filtre local** « masquer les écritures sans proposition » sur la page courante seulement : le serveur ne
  sait pas filtrer par résultat sans calculer toute la période (pagination par curseur).
- **C-82-4b-6** *(validation P2)* — **Sélection partielle annoncée** : une écriture dont certaines paires seulement sont
  cochées porte une phrase qui dit que les liens non cochés ne seront plus proposés (82-4a C-82-4a-9). Contexte : ne pas
  cocher une paire vaut la rejeter, ce que rien ne disait à l'écran. Alternatives : une confirmation bloquante à l'envoi
  (un clic de plus par lot), ou cocher les paires d'une écriture ensemble (contraire à C-82-4a-9). Réversible : affichage
  seul.
- **C-82-4b-7** *(validation P2)* — **Une clé par raison partagée** : `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `NOT_ASSESSED`
  (mêmes chaînes que `RaisonSansProposition` de 82-3b, 82-4a AC-1) se traduisent par `raisonSansProposition` de 82-3c, à
  laquelle `raisonARattacher` délègue. *(Validation P4 : `NOT_ASSESSED` en sort, C-82-4b-11 ; restent `RECEIVED_MODE` et
  `NET_RATE_VAT_LINE`.)* Alternative : une seconde phrase par raison dans le bloc de cette story — deux textes
  du même fait, qui divergeraient (DRY). Réversible : table interne.
- **C-82-4b-8** *(validation P2)* — **Remède selon que l'écriture est modifiable** : la phrase renvoie à la fiche de
  l'écriture, où le formulaire (écriture modifiable) ou *Modifier les attributs* (82-2b, sinon) rattache la ligne ; l'onglet
  ne lit pas `modifiable` (absent de la projection de 82-3b) et dit les deux chemins. Pour `SEVERAL_CODES`, la phrase dit
  les deux recours (correction d'une écriture saisie à la main ; rattachement à la main, écart signalé, pour l'écriture
  d'une pièce), comme 82-4a Q-82-4a-4.
- **C-82-4b-9** *(validation P3)* — **Le test de la coque de 82-3c « aucune barre avec un seul onglet » est la seule
  assertion de 82-3c que cette story retouche** : ajouter la ligne de la table rend la barre visible, et le test, joué sur
  la table réelle, rougirait. Option retenue : le rejouer sur une table d'un onglet injectée si la coque la reçoit en
  propriété, sinon le remplacer par le test à deux onglets de l'AC-7 ; écrit au Change Log. À signaler à 82-3c (fiche non
  modifiée ici) : faire recevoir sa table d'onglets à la coque. Réversible (test seul). *(Validation P4 : le remplacement
  est retiré — il aurait laissé la branche « un seul onglet » de la coque sans test ; et 82-3c teste déjà sa coque avec un
  faux second onglet, donc elle reçoit une table d'essai. Option retenue : rejouer sur une table injectée ; à défaut
  d'injection, propriété facultative de table, par défaut la table réelle, ajoutée à la coque ; l'assertion est gardée.
  AC-1.)* *(Validation P6 : « donc elle reçoit une table d'essai » est une inférence — le faux second onglet de l'AC-9 de
  82-3c peut aussi passer par un module de table simulé par le test ; l'AC-1 fait foi : substitution probable, relue à T0,
  propriété facultative ajoutée seulement si T0 n'en trouve aucune.)*
- **C-82-4b-10** *(validation P3)* — **Avertissements de l'aperçu rendus comme à 82-3c** (`avertissementApercu`, compteur
  « dont K avec avertissement ») : l'aperçu de 82-4a rend tous les avertissements de 81-4b, dont `VAT_AMOUNT_DEVIATION` à
  `found` `"0.00"` d'un groupe existant sans ligne `tax` (C-82-4a-13) ; deux rendus d'un même fait divergeraient (DRY).
  Alternative : la table de `vat-entry-warnings.ts` seule — une alarme pour un cas attendu, refusé par 82-3c. Réversible.
  *(Validation P4 : la **règle** est réemployée — note neutre pour `found` nul —, non la **phrase** de 82-3c, fausse ici :
  « l'écriture ne porte pas de ligne de TVA » alors qu'une écriture de cet onglet en porte toujours une. Phrase propre
  `vat-recoding-pairing-note-group-without-tax`, passée au compte rendu par ses paramètres ; `avertissementApercu` rendue
  paramétrable par un constructeur de phrase (non par une clé : site non résolu de la garde de clés, validation P5) ou son prédicat extrait, sans changer la phrase ni les tests de 82-3c. AC-3.)*
- **C-82-4b-11** *(validation P4)* — **`NOT_ASSESSED` a sa phrase propre dans l'onglet**, non celle de
  `raisonSansProposition` : la même chaîne JSON nomme deux faits — à 82-3b/82-3c, une **ligne de base** à une date non
  assujettie, à qui l'on choisit un code hors champ au sélecteur ; à 82-4a, une **écriture** dont la ligne de TVA tombe à
  une date non assujettie ou dans une année non réglée (`MotifNonAssujetti::HorsInscription`, `AnneeNonReglee`), sans
  sélecteur, remède « vérifier la date ou régler l'année ». Contexte : la P3 avait laissé à T0 le soin de constater
  l'écart, avec un repli qui contredisait l'AC-6 (table de six raisons, trois déléguées) ; il se constate dès la fiche.
  Alternative : un paramètre de contexte à `raisonSansProposition` (une table, deux phrases par raison — moins lisible).
  Réversible : table interne ; une clé de plus au bloc `vat-recoding-pairing-reason-`.
- **C-82-4b-12** *(validation PA1, reprise PA2)* — **Les chargeurs par date : réemploi de `CodesParDate` de 82-3c.**
  Contexte : la validation PA1 écrivait que 82-3c ne nommait pas le chargeur par date, et proposait une troisième
  retouche de 82-3c pour en extraire un. C'est faux à la branche : la fiche de 82-3c (AC-1 bis, validation PA1 de 82-3c)
  détache la table **`CodesParDate`** (`vat-recoding-codes.svelte.ts`), tenue par la **coque** et partagée par les onglets ;
  `pour(date)` rend le `CodesALaDate` de la date, un seul appel par date (C-82-3c-14). Retenu : cet onglet **réemploie**
  `CodesParDate` reçue de la coque, sans troisième retouche de 82-3c et sans second chargeur. Alternative : un tenant
  propre à l'onglet — refusée (DRY : deux tables pour un même catalogue). Si T0 constate que la table n'a pas la forme
  de la fiche de 82-3c à la fusion, l'écart se note au Change Log, et seule alors une retouche de 82-3c se discute.
  Réversible (code interne).
- **C-82-4b-13** *(validation PA1)* — **Le libellé d'un code se rend par `texteDeValeur` de 81-1d**, appelée sans
  provenance ni défaut de compte, plutôt que par un `find` suivi de `libelleOption` : le repli `#id`, « Aucune » et la
  marque « (inactif) » y sont déjà, testés (`vat-code-select.ts:264`). Contexte : l'adaptation promettait à la fois
  `libelleOption` avec repli `#id` « patron de `texteDeValeur` » et « aucune fonction de libellé propre à l'onglet » : le repli
  exige du code ou le réemploi. Alternative : un petit enveloppeur dans `vat-pairing.ts` — second site du repli (DRY).
  Réversible : affichage seul.

### Questions produit

- **Q-82-4b-1** *(pour 82-3c, à porter par l'orchestrateur)* — 82-3c peut-elle détacher dès son développement ses pièces
  réemployables (composant de filtre de période, pagination, dialogue d'accusé, compte rendu, découpage en lots générique
  sur l'élément) et prévoir les onglets de sa page ? Proposé : oui ; sinon 82-4b les extrait (C-82-4b-2). **Réponse**
  *(validation P2)* : oui — validation P2 de 82-3c, AC-1 bis et C-82-3c-9.
- **Q-82-4b-2** — Faut-il, plus tard, un rattachement manuel **dans** l'onglet (choisir la base d'une ligne `AMBIGUOUS`) ?
  Proposé : non pour TVA-2 ; la fiche de l'écriture suffit, et chaque cas ambigu y reste visible.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (bmad-dev-story, mode non interactif).

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/e824b/` : `clippy.log`, `final/front-*.log`,
`e2e-final/`, `e2e-final2/`, `e2e-final3/` (E2E), `nextest-final.out` et le journal de `nextest.sh`, `manuel/latexmk.log`
(PDF du manuel compilé hors dépôt, contrôle du `.tex`). Captures : `e824b/captures/82-4b-*.png` (sept, thème clair).

### Completion Notes List

- **Implémenté** : l'onglet `VatPairingTab.svelte` (+ `VatPairingEntry.svelte`, une écriture), son client
  (`vat-pairing.api.ts`), ses types (`vat-pairing.types.ts`) et ses fonctions pures (`vat-pairing.ts` :
  `corpsAppariement`, `raisonARattacher` et sa table close `VAT_PAIRING_REASON_LABELS` de sept raisons, `paireJumelle`,
  `pairesCochees`, `selectionPartielle`, `compteurAppariement`, `adapterReponse`, `avertissementAppariement`,
  `rangDeLigne`) ; la ligne d'onglet `appariement` dans `ONGLETS` de la coque ; le lien de la raison `VAT_LINE_TO_PAIR`
  vers `?vue=appariement` ; `VAT_PAIRING_NO_LONGER_MATCHES` (et sa variante sans rang) dans `motifRefus` ; textes dans les
  quatre catalogues (30 clés par locale) ; manuel FR (paragraphe « Apparier les lignes de TVA », `\keshscreenshot`
  `tva-recodage-appariement.png`, image non commitée comme celles de 82-3c) ; E2E `vat-pairing.spec.ts`.
- **Retouches de 82-3c, sans changement de comportement** (C-82-4b-2 (f), au plus deux) : (1) `prefixe` des
  identifiants du filtre de période et de la pagination (C-82-4b-14) — la table d'onglets étant déjà substituable par la
  propriété `onglets`, aucune propriété n'a été ajoutée à la coque ; (2) phrase de la note neutre substituable :
  `avertissementApercu(w, phraseDeNote?)`, `construireRapport(res, info, avertir?)`, `DemandeApplication.avertir`
  (C-82-4b-10). Plus un élargissement **par les types seuls** de l'envoi (C-82-4b-17). Les appels `.map(avertissementApercu)`
  sont devenus `.map((w) => avertissementApercu(w))` (le second paramètre aurait reçu l'index).
- **Seul test de 82-3c retouché** : « un seul onglet : aucune barre » (`VatRecodingScreen.test.ts`), rejoué sur une table
  d'un onglet injectée ; assertion gardée (C-82-4b-9). Aucun autre test de 82-3c modifié.
- **Tests d'abord** : `vat-pairing.test.ts` écrit et constaté rouge (module absent) avant `vat-pairing.ts`. Les tests de
  l'onglet (`VatPairingTab.test.ts`) ont été écrits après le composant : constatés verts au premier passage, ils ont été
  éprouvés par trois mutations du composant (jumelle non cochée, note de 82-3c au compte rendu, onglet non marqué périmé),
  chacune attrapée (3 tests rouges), puis retirées.
- **Tests ajoutés** (de `5aef1ff9c` au dernier commit) : 23 dans `vat-pairing.test.ts`, 24 dans `VatPairingTab.test.ts`,
  une spec E2E (un test, sept captures).
- **Gardes i18n** recomptées à la source (garde exécutée) : `sitesTotal` 4708 → **4746** (+38), `sitesGabarit` 20 → **21**,
  `SITES_GABARIT_ATTENDUS` +1 ligne, `MOTIFS_DYNAMIQUES` et `CARDINALITES` + `vat-recoding-pairing-reason-` (7),
  `vat-recoding-refusal-` +2 (C-82-4b-15), titre « les 17 préfixes … leurs 19 sites » ; `sitesNonResolus` (33) et
  `relais` (6) inchangés.
- **Garde de 81-5a** : `VAT_PAIRING_NO_LONGER_MATCHES` présent dans `AUTRES_CODES_VAT` (`vat-refusals.test.ts:30`) et au
  § 10 de `docs/api-external.md` (`:2435`) — vérifié, non touché. Aucun code `VAT_*` neuf ; aucune route ni contrat changé :
  `docs/api-external.md` inchangé (AC-9).
- **Gates réellement exécutés** (dernier commit de code de production `3c9b8a276`, dernier commit de test `79999c0dc`) :
  `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (`clippy.log`, rc=0) ; front
  (`front.sh 4b final`, au commit `62b4e4c59`) : `check` 0 erreur, `lint-i18n-ownership` vert, Vitest **7926/7926**
  (437 fichiers), `build` vert ; E2E partiel (`place.sh 2 e2e.sh 4b e2e-final3 3832`, sur l'arbre commité aussitôt
  après en `79999c0dc`) `vat-pairing.spec.ts` et `vat-recoding.spec.ts` : **2/2** ; nextest complète (`place.sh 2 nextest.sh 4b final`, au commit `79999c0dc`) :
  **8153 exécutés, 8151 passés, 2 échecs, 21 ignorés** — les deux échecs, rejoués (TRY 2) et toujours rouges, sont
  `kesh-i18n loader::tests::les_prescriptions_de_reouverture_sont_bornees` et `…_disent_l_ordre`, sur la clé
  `vat-recoding-remedy-fiscal-year-closed` de 82-3c, que cette story ne touche pas (aucune valeur ajoutée ne porte le
  verbe « rouvrir ») : défaut connu de la branche de l'epic à `5aef1ff9c`, corrigé sur l'epic en `12466b3b1`, postérieur à
  la base de la story — à rejouer après la fusion de la story dans l'epic. Deux runs E2E précédents rouges, sur la spec seule : gel refusé au jour même (`e2e-final`), puis lot
  des défauts qui ne remplace pas un défaut posé (`e2e-final2`, où `vat-recoding.spec.ts` a aussi échoué une fois sur la
  visibilité du bouton de la liste, en 5 s, puis passé au run suivant sans changement de code — non reproduit).
- **Écarts à la fiche** : C-82-4b-14 à C-82-4b-19 (registre) ; la cardinalité de `motifRefus` monte de deux et non d'une
  (variante sans rang) ; le scénario E2E ambigu suit le test serveur (une ligne de TVA, deux charges) ; « Relancez
  l'affichage » n'est dit que dans l'onglet de l'appariement.
- ⚠️ **Écart de méthode** : une modification de `vat-recoding-envoi.ts` (import et signature d'`envoyerLots`) a été faite
  par un court script Python au lieu de l'outil d'édition, contrairement aux consignes ; le résultat a été relu
  (`npm run check` 0 erreur, tests verts). Toutes les autres modifications passent par l'outil d'édition.

### File List

- `frontend/src/lib/features/vat-recoding/VatPairingTab.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/VatPairingEntry.svelte` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-pairing.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-pairing.api.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-pairing.types.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/vat-pairing.test.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/VatPairingTab.test.ts` (neuf)
- `frontend/src/lib/features/vat-recoding/VatRecodingScreen.svelte`
- `frontend/src/lib/features/vat-recoding/VatRecodingScreen.test.ts`
- `frontend/src/lib/features/vat-recoding/VatRecodingEntry.svelte`
- `frontend/src/lib/features/vat-recoding/VatRecodingPager.svelte`
- `frontend/src/lib/features/vat-recoding/VatRecodingPeriodFilter.svelte`
- `frontend/src/lib/features/vat-recoding/vat-recoding.ts`
- `frontend/src/lib/features/vat-recoding/vat-recoding-envoi.ts`
- `frontend/src/lib/features/vat-recoding/vat-recoding-ecran.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/vat-pairing.spec.ts` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`
- `_bmad-output/implementation-artifacts/82-4b-appariement-tva-ecran.md`, `epic-82-choix-autonomes.md`, `sprint-status.yaml`

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-4 : neuf AC, deux modules, dépendances 82-4a,
  82-3c, 82-2b (fiches), 81-1b (en revue), 88-2 (done sur sa branche). Choix C-82-4b-1 à C-82-4b-5, questions Q-82-4b-1,
  Q-82-4b-2. Statut `drafted`, validation à lancer.
- 2026-12-05 — **Validation P1** (contexte frais) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 5 LOW** avant remédiation ; origine :
  conception d'origine de la fiche, aucun recyclage. MEDIUM : remède de `SEVERAL_CODES` faux (le dialogue de 82-2b ne scinde
  aucune ligne ; il faut corriger l'écriture, 82-4a AC-1) et `RATE_MISSING` sans remède (AC-3, AC-8) ; garde de 81-5a sur
  `docs/api-external.md` : `VAT_PAIRING_NO_LONGER_MATCHES` à classer dans `AUTRES_CODES_VAT` (AC-6) ; « paire de même rang »
  indéfinie pour la contre-passation (AC-3 : rang de la ligne de TVA et code) ; l'autre onglet restait périmé après une
  application (AC-1) ; pièces « réemployables » de 82-3c inexistantes sous ces noms, `etatEcriture` typée sur la projection
  de 82-3b (C-82-4b-2, contrat à extraire). LOW remédiés : refus à blanc sans motif affiché ni `choix` (AC-3), patron ARIA
  des onglets, valeur de `vue` inconnue et historique (AC-1), compte rendu incomplet et rang de `VAT_PAIRING_NO_LONGER_MATCHES`
  (AC-4), comptage des lignes d'un lot (AC-4), scénario E2E ambigu (AC-7). Axes exercés : contrat 82-4a (1), pièces de
  82-3c (2), renvoi à 82-2b (3), i18n, gardes, manuel, captures, E2E, accessibilité (4), RBAC, accusé, paire contre-passée
  (5) ; non exercé : exécution (aucun gate, par consigne). Statut laissé `drafted` : une passe P2 est requise après un
  MEDIUM+ remédié. Point à porter à 82-3c (fiche non modifiée ici) : prévoir les onglets de sa page et détacher les pièces
  de C-82-4b-2 (Q-82-4b-1).
- 2026-12-05 — **Validation P2** (contexte frais ; rapport `82-4b-validate-p2.md`) : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 5 LOW**
  avant remédiation. MEDIUM : (M1) lot compté par `newBaseLineIds` + lignes de TVA, alors que le serveur borne les lignes
  **citées** (`taxLineId` et tous les `baseLineIds`, C-82-4a-10) → AC-4, test (recyclage : remédiation de la P1) ; (M2)
  remèdes de `SEVERAL_CODES` et `NET_RATE_VAT_LINE` qui promettaient une correction de l'écriture, refusée par le `PUT`
  pour l'écriture d'une pièce (`journal_entries.rs:1981-1983`), et test « sans renvoi au dialogue » contraire au recours
  de 82-4a Q-82-4a-4 → phrase à deux recours, `NET_RATE_VAT_LINE` délégué à 82-3c (AC-3, AC-7, AC-8, C-82-4b-8 ;
  recyclage : remédiation de la P1) ; (M3) *Modifier les attributs* n'est offert que si le `PUT` ne couvre pas le besoin
  (82-2b AC-1) : le remède d'une écriture modifiable est le formulaire (Dépendances, AC-3, AC-8 ; origine) ; (M4) clé de
  `VAT_PAIRING_NO_LONGER_MATCHES` dans le bloc `vat-recoding-pairing-`, hors du seul site de gabarit de `motifRefus` →
  `vat-recoding-refusal-` (AC-4, AC-6 ; report de 82-3c P2, sur une remédiation de la P1) ; (M5) AC-1 et C-82-4b-2
  réécrivaient la coque, l'URL et le patron ARIA que 82-3c livre (AC-1 bis) et ne nommaient pas les pièces → la story
  ajoute une ligne à la table des onglets, pièces nommées (Dépendances, AC-1, AC-2, AC-4, AC-5, Dev Notes, T0, Q-82-4b-1
  répondue ; origine : fiche aval mise à jour) ; (M6) lien de la raison `VAT_LINE_TO_PAIR` vers `?vue=appariement`, délégué
  par 82-3c à cette story, absent → AC-1, test (origine) ; (M7) sélection partielle non annoncée alors qu'une paire non
  cochée n'est plus proposée (82-4a C-82-4a-9) → phrase, manuel, test, C-82-4b-6 (origine). LOW remédiés : rang de la paire
  contre-passée par `lineOrder` (ordre gardé, `journal_entries.rs:3744-3747`) ; 81-5a ajoutée aux Dépendances (garde
  `AUTRES_CODES_VAT` promise par sa fiche, absente du code) ; trois raisons partagées déléguées à `raisonSansProposition`
  (C-82-4b-7) ; onglet périmé dans les deux sens ; libellés du compte rendu par paramètres, ensemble clos de `failed[]`
  nommé. Signal de découpage : sévérité égale à la P1 (5 → 7 MEDIUM) et trois MEDIUM issus de remédiations (M1, M2, M4) —
  déclaré au Project Lead ; découpage non proposé : deux modules, les défauts tiennent aux contrats amont (82-4a P1, 82-3c
  P2) qui ont bougé, non à la largeur de la fiche. À signaler hors de cette fiche : 82-3c — la phrase de
  `NET_RATE_VAT_LINE` de `raisonSansProposition` (« corrigez-la ») promet une correction refusée pour l'écriture d'une
  pièce ; `VatRecodingReport` doit accepter ses libellés par paramètres ; la coque vide aussi l'onglet « Lignes sans code »
  après une application de l'appariement. Statut laissé `drafted` : passe P3 requise.
- 2026-12-05 — **Validation P3** (contexte frais ; rapport `82-4b-validate-p3.md`) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW**
  avant remédiation. MEDIUM : (M1) l'AC-6 faisait encore classer `VAT_PAIRING_NO_LONGER_MATCHES` à `AUTRES_CODES_VAT` par
  cette story, alors que 82-4a le fait (C-82-4a-14, décision C-82-0-8) : double classement ou garde rouge selon l'ordre de
  fusion → 82-4b vérifie seulement à T0 (AC-6, Dépendances ; origine : fiche voisine changée, non recyclage) ; (M2)
  `avertissementApercu` et le compteur « dont K avec avertissement » de 82-3c (C-82-3c-11, -12) absents : l'aperçu de
  82-4a rend `VAT_AMOUNT_DEVIATION` à `found` `"0.00"` pour un groupe existant sans `tax` (C-82-4a-13), qui aurait été une
  alarme (AC-3, AC-4, AC-7, C-82-4b-10 ; origine : fiche voisine changée) ; (M3) ajouter une ligne à la table des onglets
  fait rougir le test de 82-3c « aucune barre avec un seul onglet » (AC-1, T0, C-82-4b-9 ; conception d'origine). LOW
  remédiés : états des dépendances périmés (82-4a P4, 82-3c P5, 82-2b P8 `ready-for-dev`) ; citation
  `journal_entries.rs:3744-3747` → `:3745-3750` et `:3761` ; mention « écart signalé à 82-3c » de `NET_RATE_VAT_LINE`
  devenue fausse (remédié par 82-3c P3) ; qui adapte `details.taxLineId` en `{ line }` (l'onglet, avant le compte rendu) ;
  phrase de `NOT_ASSESSED` à relire à T0. Remédiations de la P2 relues (lignes citées C-82-4a-10, remèdes sans `PUT` pour
  une pièce, formulaire ou dialogue selon la modifiabilité, clé `vat-recoding-refusal-`, ligne de la table des onglets,
  lien `VAT_LINE_TO_PAIR`, C-82-4b-6, C-82-4b-7) : justes, aucun MEDIUM n'en vient. Signalé hors de cette fiche : 82-3c —
  faire recevoir sa table d'onglets à la coque (test à un onglet). Pas de signal de splitting (deux modules, aucun
  recyclage). Statut laissé `drafted` : MEDIUM remédiés, passe P4 ciblée requise.
- 2026-12-05 — **Validation P4** (passe ciblée sur la remédiation de la P3, commit `a2e4815f9`, contexte frais ; rapport
  `82-4b-validate-p4.md`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW** avant remédiation. MEDIUM : (M1) la note neutre
  réemployée de 82-3c (`vat-recoding-note-no-tax-line`, « l'écriture ne porte pas de ligne de TVA ») est **fausse dans cet
  onglet**, dont chaque écriture porte une ligne de TVA : la règle d'`avertissementApercu` est gardée, la phrase devient
  propre (`vat-recoding-pairing-note-group-without-tax`), passée au compte rendu par ses paramètres (AC-3, AC-7,
  C-82-4b-10) — origine : remédiation M2 de la P3 (**recyclage**) ; (M2) `NOT_ASSESSED` délégué à `raisonSansProposition`
  alors que la même chaîne nomme à 82-3c une ligne de base à coder hors champ au sélecteur, et à 82-4a une écriture à date
  non assujettie ou d'année non réglée (82-4a, `MotifNonAssujetti::AnneeNonReglee`) ; le repli de T0 ajouté en P3
  contredisait l'AC-6 (six raisons, trois déléguées) et l'AC-7 → phrase propre, sept raisons propres, deux déléguées
  (AC-3, AC-6, AC-7, T0, C-82-4b-7, C-82-4b-11) — origine : conception d'origine (C-82-4b-7, P2) rendue contradictoire par
  la remédiation de la P3. LOW remédiés : (L1) le repli « remplacer le test à un onglet » retiré — 82-3c teste déjà sa
  coque avec un faux second onglet ; à défaut d'injection, propriété de table facultative par défaut réelle, assertion
  gardée (AC-1, C-82-4b-9) ; (L2) compteur de l'AC-4 sans « dont K », contraire à l'AC-3 ; (L3) C-82-4b-2 disait encore
  « tests de 82-3c sans retouche d'assertion » sans l'exception C-82-4b-9 ; (L4) tests manquants (compteur K, `taxLineId`
  absent de l'aperçu → phrase sans rang). Relu et conforme : états des dépendances (82-4a P4, 82-3c P5, 82-2b P8
  `ready-for-dev` ; 81-5a `drafted`) ; `journal_entries.rs:3745-3750` (commentaire de l'ordre contractuel) et `:3761`
  (`ORDER BY line_order FOR UPDATE`), lignes de la contre-passation construites dans cet ordre ; AC-6 sans classement à
  `AUTRES_CODES_VAT` (C-82-4a-14) ; adaptation `taxLineId` → `line` (82-4a : `details.taxLineId` d'une paire citée, donc
  présente dans l'aperçu). Pas de signal de découpage (deux modules ; le recyclage M1 est confiné au texte d'un AC).
  Statut laissé `drafted` : passe P5 ciblée requise.
- 2026-12-05 — **Validation P5** (passe ciblée sur la remédiation de la P4, commit `d3a959a86`, contexte frais ; rapport
  `82-4b-validate-p5.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation. MEDIUM : (M1) l'option « paramètre de
  clé » d'`avertissementApercu` (AC-3, C-82-4b-10) ferait un `i18nMsg(cle, …)` à premier argument variable : site non résolu
  de la garde de clés (`i18n-keys.test.ts`, `sitesNonResolus: 31`, premier argument ni littéral ni gabarit), clé non lue par
  la garde B, donc repli français muet si un catalogue la manque — le défaut même que cette garde ferme ; remède : prédicat
  extrait ou constructeur de phrase (fonction), littéral dans l'onglet seul, test, AC-6 (sept clés du bloc `-reason-`,
  `sitesNonResolus` et `relais` inchangés) — origine : remédiation M1 de la P4 (**recyclage**). LOW remédiés : (L1) la phrase
  de `NOT_ASSESSED` promettait « une fois l'année réglée, appariable » aussi pour une date hors inscription ; (L2) AC-1 tirait
  de « faux second onglet d'essai » (82-3c AC-9) que la coque reçoit une table : inférence, rendue « probablement », mock de
  module admis ; (L3) les deux retouches de code de 82-3c (table d'onglets, phrase d'avertissement substituables) absentes de
  la liste de C-82-4b-2, ajoutées (f). Relu et conforme : cohérence AC-3, AC-6, AC-7, T0 sur sept raisons propres et deux
  déléguées (aucun « trois » ni « six » vivant) ; `NOT_ASSESSED` de 82-4a (`HorsInscription`, `AnneeNonReglee`, lignes 77-80,
  143) ; raisons de ligne de 82-3c (`NOT_ASSESSED` avec sélecteur, ligne 166) ; préfixe `vat-recoding-pairing-` ; compteur K
  (AC-4) et test. Pas de signal de découpage (deux modules ; retouches de 82-3c comptées). Statut laissé `drafted` : un MEDIUM
  remédié (écrit dans la fiche seule, aucune production), passe P6 ciblée requise.
- 2026-12-05 — **Validation P6** (passe ciblée sur la remédiation de la P5, commit `7b151ecdb`, contexte frais ; rapport
  `82-4b-validate-p6.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation. MEDIUM : (M1) l'AC-6 disait « seuls
  `sitesTotal` (recompté) et les cardinalités changent », faux au code : le site de gabarit neuf de `raisonARattacher`
  (`vat-recoding-pairing-reason-`) est relevé comme gabarit par la garde (`i18n-keys.test.ts`, `ATTENDU.sitesGabarit: 14`
  `:1470`, `expect(releve.gabarits.length).toBe(ATTENDU.sitesGabarit)` et liste `SITES_GABARIT_ATTENDUS` `:1697`, préfixes
  confrontés à `MOTIFS_DYNAMIQUES` `:1506`, titre « les 12 préfixes … leurs 14 sites » `:1912`) : `sitesGabarit` +1, une
  ligne de `SITES_GABARIT_ATTENDUS`, un préfixe et sa cardinalité, titre du test ; AC-6 corrigé — origine : remédiation M1
  de la P5 (**recyclage**, confiné au texte d'un AC). LOW remédiés : (L1) phrase de `NOT_ASSESSED` réécrite par la P5 devenue
  agrammaticale (« une année non réglée une fois réglée »), récrite ; (L2) C-82-4b-9 affirmait encore « donc elle reçoit une
  table d'essai », inférence adoucie par la P5 dans l'AC-1 seulement : annotation P6 ajoutée (annotation P4 non réécrite) ;
  (L3) C-82-4b-2 (f) comptait « deux » retouches de 82-3c comme certaines, alors que l'AC-1 et l'AC-3 les rendent
  conditionnelles à T0 : « au plus deux, seulement si T0 la constate nécessaire ». Relu et conforme au code : un
  constructeur de phrase passé en fonction n'est ni un relais (`findRelays`, `i18n-literal-reader.js:366-389`, exige deux
  paramètres `string` transmis à `i18nMsg`) ni un site non résolu (littéral dans l'onglet) — `sitesNonResolus: 31` et
  `relais: 6` (`:1459-1460`) inchangés ; « garde B » nommée en tête de `i18n-keys.test.ts:2` ; AC-6 sept clés du bloc
  `-reason-` ; test de l'AC-7 ; « faux second onglet d'essai » bien à l'AC-9 de 82-3c ; `avertissementApercu` et
  `VatRecodingReport` (82-3c AC-3, AC-1 bis). Signal de découpage déclaré : second recyclage consécutif (P5 issu de la P4,
  P6 issu de la P5), confiné à la rédaction des gardes ; deux modules, pas de découpage proposé. Statut laissé `drafted` :
  un MEDIUM remédié (fiche seule, aucune production), passe P7 ciblée requise.
- 2026-12-05 — **Validation P7** (passe ciblée sur la remédiation de la P6, commit `4643a8060`, contexte frais ; rapport
  `82-4b-validate-p7.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation. Relu au code : `ATTENDU.sitesGabarit: 14`
  (`i18n-keys.test.ts:1470`), `SITES_GABARIT_ATTENDUS` 14 lignes (`:1697`), `MOTIFS_DYNAMIQUES` (`:1506`) et `CARDINALITES`
  (`:1603`) 12 préfixes, titre « les 12 préfixes … leurs 14 sites » (`:1912`), `expect(releve.gabarits.length).toBe(ATTENDU.sitesGabarit)`
  et confrontation des préfixes vus aux clés de `MOTIFS_DYNAMIQUES` : les quatre changements de la garde énumérés à l'AC-6 sont
  exacts ; `findRelays` (`i18n-literal-reader.js:366-389`) exige deux paramètres `string` transmis à `i18nMsg`, `sitesNonResolus: 31` et
  `relais: 6` inchangés par cette story ; phrase `NOT_ASSESSED` grammaticale et conforme à 82-4a ; annotation de C-82-4b-9 et (f) de
  C-82-4b-2 cohérentes avec l'AC-1 et l'AC-3. LOW remédiés : (L1) « 12 et 14 au code, avant 82-3c » présentait comme base des valeurs
  que 81-5a, 82-3c et d'autres stories font bouger : réécrit en valeurs indicatives, « recompter à la source à T0 et après chaque
  fusion », seul « +1 » propre à cette story ; (L2) `:1470` et `:1912` sans « relu à T0 » (comme les trois autres lignes) : ajouté.
  Aucun recyclage au-dessus de LOW. Statut passé à `ready-for-dev`.
- 2026-12-05 — **Adaptation à 81-1c et 81-1d (orchestrateur)**. 81-1c (codes lisibles, `atDate`) et 81-1d (fonctions
  de libellé du sélecteur, chargeur daté `CodesALaDate`) sont fusionnées dans la branche de l'epic ; relu au code :
  `vat-code-select.ts:162` (`libelleOption`), `:264` (`texteDeValeur`, `#id`), `vat-codes-at-date.svelte.ts:39`,
  `vat-codes.api.ts:29`, `JEU_SUISSE` `vat_codes.rs:431`. L'onglet n'a toujours **aucun sélecteur de code** (C-82-4b-3,
  inchangé). Changements : Dépendances (81-1b, 81-1c, 81-1d fusionnées) ; AC-3, le libellé d'un code (paires et lignes)
  est `libelleOption` à la date de l'écriture, par les chargeurs par date de 82-3c (C-82-3c-14), au lieu de `codeLabel`
  seul ; AC-7, Vitest du libellé et E2E sans ancien nom de code (codes de défaut retrouvés par genre, catégorie et
  chiffre via l'API du catalogue) ; T0. Modules : inchangés. Statut : `ready-for-dev` (inchangé) ; changement localisé :
  une passe ciblée suffit.
- 2026-12-05 — **Validation PA1** (passe ciblée sur l'adaptation à 81-1c et 81-1d, commit `25a79ad3d`, contexte frais ;
  rapport `82-4b-validate-pA1.md`, série A hors du compte des huit passes d'origine) : **0 CRITICAL, 0 HIGH, 2 MEDIUM,
  3 LOW** avant remédiation. Origine : l'adaptation elle-même, aucun recyclage. MEDIUM : (M1) « les chargeurs par date de
  82-3c » réemployés sans pièce nommée : la fiche de 82-3c (AC-1 bis) ne les détache pas, ils sont tenus dans son onglet
  (`CodesALaDate` relu au code `vat-codes-at-date.svelte.ts:39`, mais aucun tenant par date) → T0 bis, extraction d'un
  tenant générique partagé, troisième retouche de 82-3c (AC-3, C-82-4b-2 (f), C-82-4b-12) ; (M2) AC-3 contradictoire —
  repli `#id` « patron de `texteDeValeur` » mais « aucune fonction de libellé propre », et `#id` rendu aussi pendant le
  chargement du chargeur de la date (faux pour un code qui existe) → `texteDeValeur` réemployée, espace réservé au
  chargement, `#id` et phrase unique en cas d'échec, tests (AC-3, AC-7, C-82-4b-13). LOW remédiés : (L1) E2E sans
  installation du jeu suisse (`POST /api/v1/vat-codes/swiss-set`, précédents `account-vat-default-reports.spec.ts:130`,
  `vat-rate-at-date.spec.ts:46`) : un catalogue vide ne rend aucun code d'achat (AC-7) ; (L2) ligne 88-2 des Dépendances
  périmée : `edit-permission-messages.ts:17` (`freezeCauseLabel`) est sur la branche, `epic/tva-8-gels` ancêtre ; (L3) locale
  du libellé non nommée (T0 bis). Relu et conforme au code : `libelleOption` `:162`, `texteDeValeur` `:264`, `CodesALaDate`
  `:39`, `listVatCodes(date?)` `vat-codes.api.ts:29`, `codeLabel` `vat-codes-labels.ts:85`, `JEU_SUISSE` `vat_codes.rs:431`,
  fixture `jeu-suisse.test-helper.ts` (`jeuSuisse`, `aLaDate`, `par` ; IPM 400 et IPI 405 genre `purchase`, catégorie
  `normal`), aucun ancien nom de code dans un test prescrit (les `VN`, `400N` ne sont cités que pour être interdits),
  aucune note ni phrase de « limite provisoire ». Pas de signal de découpage (deux modules ; trois retouches de 82-3c
  comptées). Statut repassé à `drafted` : deux MEDIUM remédiés (fiche seule, aucune production), passe PA2 ciblée requise.
- 2026-12-05 — **Validation PA2** (passe ciblée, une lentille, chasseur de régressions, sur la seule remédiation de PA1,
  commit `5efbcdbd6`, contexte frais ; rapport `82-4b-validate-pA2.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW** avant
  remédiation. MEDIUM : (M-PA2-1) la remédiation M1 de PA1 affirmait que 82-3c ne nomme pas le chargeur par date (C-82-4b-12,
  AC-3, T0 bis, Dépendances 81-1d, (f) de C-82-4b-2) et prescrivait une troisième retouche de 82-3c pour l'extraire ; c'est
  faux à la branche : la fiche de 82-3c (AC-1 bis, relue : `vat-recoding-codes.svelte.ts`, table `CodesParDate`, `pour(date)`,
  tenue par la coque, validation PA1 de 82-3c, commit `a5185f087`) détache précisément cette pièce, et C-82-3c-14 l'y
  renvoie ; la remédiation de PA1 (« tenus par l'écran », `VatRecodingLinesTab.svelte`) était périmée. Remédié : réemploi
  de `CodesParDate`, sans troisième retouche de 82-3c ni second chargeur ; (f) ramené à **au plus deux** retouches. LOW
  (L-PA2-1) : le contrat de `texteDeValeur` (`vat-code-select.ts:264`, `{ value, codes, locale, provenance, accountDefault,
  method }`) n'énumérait pas `codes` ni `locale` ; la locale n'était pas nommée (T0 bis) : `i18nLocale()`, comme
  `VatCodeSelect.svelte:91`. Remédié. Axes vérifiés au `grep -nF` / lecture, ligne citée : `libelleOption` `:162`, `texteDeValeur`
  `:264` (`#id` hors liste, « Aucune », `(inactif)` par `libelleMarque`, `method` `null` sans marque « hors méthode », pas
  de « défaut du compte » sans `accountDefault`), `CodesALaDate` `:39` (`etat` initial `loading`, `error`, un appel par
  date côté chargeur, date non stockable sans appel : sans effet, les dates d'écriture sont celles du serveur), `listVatCodes`
  `vat-codes.api.ts:29`, `codeLabel` `vat-codes-labels.ts:85`, `freezeCauseLabel` `edit-permission-messages.ts:17` (88-2, ancêtre
  vérifiée), `JEU_SUISSE` `vat_codes.rs:431`, route `POST /api/v1/vat-codes/swiss-set` (`routes/vat_codes.rs:871`) et ses
  deux précédents E2E (`account-vat-default-reports.spec.ts:130`, `vat-rate-at-date.spec.ts:46`), fixture
  `jeu-suisse.test-helper.ts` (`jeuSuisse`, `aLaDate`, `par` ; IPM 400 et IPI 405 genre `purchase`, catégorie `normal`), aucun
  ancien nom de code (`VN`, `400N`) prescrit en test ni en production, aucune note de « limite provisoire » (grep
  `provisoire` : aucune occurrence hors Change Log). Axes non exercés : exécution (aucun gate, aucune compilation) ;
  contenu réel de `CodesParDate` (82-3c non fusionnée : contrat lu dans sa fiche seulement) ; droit-tva.md et méthodes
  TDFN (hors périmètre de PA1). Statut : **`drafted`** (un MEDIUM remédié : passe suivante requise, ciblée).
- 2026-12-05 — **Validation PA3** (passe ciblée, une lentille, chasseur de régressions, sur la seule remédiation de PA2,
  commit `6799691a4`, contexte frais ; rapport `82-4b-validate-pA3.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** avant
  remédiation. Concordance avec la fiche de 82-3c relue (AC-1 bis : `CodesParDate`, `vat-recoding-codes.svelte.ts`, `pour(date)`,
  table non réactive, tenue par la coque, C-82-3c-14) : aucune contradiction, aucun résidu de « troisième retouche »,
  de chargeur propre à l'onglet ni de « tenus par l'écran » hors Change Log (grep de la valeur sur toute la fiche) ; (f) à
  « au plus deux » cohérent avec l'AC-1 et l'AC-3 ; aucun ancien nom de code prescrit, aucune note de « limite provisoire ».
  LOW (L-PA3-1) : le contrat de C-82-4b-2 ne rangeait pas `CodesParDate` ni son mode de transmission à l'onglet, et omettait
  la règle d'appel de `pour` (non réactive) : (g) ajouté, test d'onglet sur table d'essai. Remédié. Axes non exercés : exécution ;
  contenu réel de `CodesParDate` (82-3c non fusionnée). Statut : **`ready-for-dev`** (0 au-dessus de LOW).
- 2026-12-07 — **Étape 0 (T0, T0 bis), relu au code** sur `story/82-4b-appariement-tva-ecran` à `5aef1ff9c` (82-4a et 82-3c
  fusionnées dans l'epic, `b6ef78a6e` et `5aef1ff9c`). (1) **82-4a** : `GET /api/v1/vat-recoding/pairings` et
  `POST …/pairings/apply` (`crates/kesh-api/src/lib.rs:780`, `:784`) ; réponse `PairingsResponse` (`routes/vat_recoding.rs:665`,
  `firstAssessedYear`, `totals.vatLinesToPair`, `entries`, `nextCursor`), écriture = en-tête commun + `lines`
  (`LigneEcritureResponse`, `:212` : `lineId`, `lineOrder`, `accountId`, `accountNumber`, `debit`, `credit`, `vat?` — **sans**
  `candidate` ni `proposal`) + `pairing { reason, pairs[{ taxLineId, vatCodeId, group, baseLineIds, newBaseLineIds }],
  toAttach[{ lineId, reason }] }` + `check` ; corps `ApplyPairingsRequest` (`:832`) ; borne des lignes citées
  `1 + baseLineIds.len()` (`:900`) ; `accepted[]` = `{ entryId, version, pairs, warnings? }` (`:858`) ; raisons
  `RaisonARattacher::as_str` (`kesh-core/src/accounting/vat_recoding.rs:271-283`, les neuf, dont `RECEIVED_MODE`,
  `NET_RATE_VAT_LINE`, `NOT_ASSESSED` aux chaînes de `RaisonSansProposition`) ; `VAT_PAIRING_NO_LONGER_MATCHES`,
  `details.taxLineId` (`kesh-api/src/errors.rs:2186-2193`). (2) **Garde de 81-5a** : au code,
  `frontend/src/lib/features/journal-entries/vat-refusals.test.ts:30` porte `'VAT_PAIRING_NO_LONGER_MATCHES'` dans
  `AUTRES_CODES_VAT` (`:13`), et `docs/api-external.md:2435` au tableau du § 10 : vérifié, rien à toucher ici. (3) **82-3c** :
  coque `VatRecodingScreen.svelte` (propriété `onglets?: Onglet[]`, défaut `ONGLETS`, `:36-48`) — **la table est déjà
  substituable par propriété** : aucune propriété à ajouter, le test « un seul onglet » se rejoue sur
  `onglets: [{ id: 'lignes', … }]` injectée (C-82-4b-9) ; `CodesParDate` (`vat-recoding-codes.svelte.ts:22`, `pour(date)`),
  transmise à l'onglet par `ctx.codes` (`vat-recoding-ecran.ts:93`, contrat `ContexteRecodage`) : T0 bis conforme, aucune
  retouche ; `decouperEnLots(elements, { cle, nbLignes, partenaire })` (`vat-recoding.ts:250`) ; `etatEcriture(entry, role,
  choix?)` sur `EcritureJugee` (`:94`, `choix` absent : refus à blanc jamais libéré) ; `motifRefus` (`:404`, gabarit
  `vat-recoding-refusal-`) ; `raisonSansProposition` (`:463`, gabarit `vat-recoding-reason-`) ; phrase de `NET_RATE_VAT_LINE`
  (`:457`, « ses lignes de TVA sont à revoir dans l’écriture » : aucune promesse de correction) ; phrase de `VAT_LINE_TO_PAIR`
  (`:458`) rendue par `VatRecodingEntry.svelte:656` ; `LibellesRapport` (`vat-recoding-ecran.ts:21-32`, `ligne` et `rejeu`
  compris). (4) **`avertissementApercu`** (`vat-recoding.ts:508-521`) : le test de `found` nul (`decimalNul`) n'est **pas**
  séparé de sa phrase — retouche (f) n° 2 de C-82-4b-2 nécessaire : un constructeur de phrase facultatif, par défaut celui de
  82-3c (phrase et tests de 82-3c inchangés). Le compte rendu l'appelle dans `construireRapport`
  (`vat-recoding-envoi.ts:657`) : la fonction passe par la demande (`DemandeApplication`). (5) **Écart de forme** : l'envoi
  de la coque est typé sur le corps de 82-3b (`DemandeApplication.envoyer: (corps: CorpsApplication) => …`,
  `vat-recoding-ecran.ts:52` ; `envoyerLots`, `ResultatEnvoi.accepted: EcritureRecodee[]`) ; l'en-tête de
  `vat-recoding-envoi.ts:3-4` le dit pourtant « générique sur l'onglet ». Élargi **par les types seuls** à un lot générique
  (`{ entries: { entryId }[], acknowledgeClosedPeriods }`, éléments acceptés `{ entryId, warnings? }`), sans changement de
  comportement ; écrit ici comme écart de forme, non compté parmi les retouches (f). (6) **81-1d** : `texteDeValeur`
  (`vat-codes/vat-code-select.ts:264`), `libelleOption` (`:162`), `CodesALaDate.etat` initial `loading`
  (`vat-codes-at-date.svelte.ts:44`) ; locale `i18nLocale()`. (7) **88-2** `freezeCauseLabel`
  (`journal-entries/edit-permission-messages.ts:17`), **81-5a** `vatWarningText` (`vat-entry-warnings.ts`) : présents.
  (8) **`NOT_ASSESSED`** : phrase propre dans `raisonARattacher`, `raisonSansProposition` n'est appelée que pour
  `RECEIVED_MODE` et `NET_RATE_VAT_LINE`. (9) **Gardes i18n**, recomptées à la source à `5aef1ff9c`
  (`frontend/src/lib/shared/i18n-keys.test.ts`) : `sitesTotal: 4708` (`:1580`), `sitesNonResolus: 33`, `relais: 6`
  (`:1585-1586`), `sitesGabarit: 20` (`:1611`), titre « les 16 préfixes … leurs 18 sites » (`:2150`) — les valeurs « 12 et
  14 » de la fiche étaient indicatives ; seul « +1 » est le fait de cette story.
- 2026-12-07 — **Développement terminé** (bmad-dev-story, mode non interactif). Commits : `3c9b8a276` (tests rouges puis
  code, textes, gardes), `62b4e4c59` (E2E, manuel), `79999c0dc` (E2E : gel et verrou à la veille, défaut changé par le
  `PUT` du compte). Écarts à la fiche et choix : C-82-4b-14 à C-82-4b-19 (registre), détaillés au Dev Agent Record —
  préfixe des identifiants du filtre et de la pagination (retouche (f) n° 1, la table d'onglets étant déjà substituable),
  phrase de la note substituable (retouche (f) n° 2), envoi élargi par les types seuls, deux clés pour
  `VAT_PAIRING_NO_LONGER_MATCHES`, « relancez l'affichage » dans l'onglet de l'appariement seul, scénario E2E ambigu du test
  serveur. Gates au Dev Agent Record : clippy vert, Vitest 7926/7926, E2E partiel 2/2, nextest 8151/8153 (deux échecs
  connus de l'epic, hors périmètre, corrigés en `12466b3b1`). Statut **`review`**.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle A ; rapport hors dépôt, `82-4b-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW** (tous du périmètre). Avant la remédiation, `epic/82-saisie-recodage` reprise
  dans la branche (commit de fusion séparé : clés `vat-recoding-remedy-*` de `12466b3b1`) ; garde i18n verte,
  `sitesTotal` inchangé (4746), `cargo nextest run -p kesh-i18n` 43/43. Prémisses vérifiées au code avant chaque
  correctif :
  - **M1** (AC-1 « l'onglet l'indique » non tenu pour « Lignes sans code » ; `VatRecodingLinesTab.svelte:124-132` vide
    sans phrase, `VatPairingTab.svelte:272` seul porteur) — **corrigé sans retouche de l'onglet de 82-3c** : la coque
    tient les onglets dont l'affichage a été demandé (envoi du formulaire de filtres, qui remonte au panneau, ou
    application), marque périmés ceux qu'une application dans l'autre vide alors qu'ils montraient des résultats, et
    rend elle-même la phrase au-dessus du panneau (`vat-recoding-stale-{onglet}`, clé unique `vat-recoding-stale`,
    texte neutre « Des écritures ont été modifiées dans l'autre onglet : relancez l'affichage. ») jusqu'à la prochaine
    demande d'affichage ; l'onglet de l'appariement abandonne sa phrase et sa clé `vat-recoding-pairing-stale` (quatre
    locales). C-82-4b-20, qui remplace C-82-4b-16. Tests : le test « dans les deux sens » affirme désormais la phrase
    dans chaque panneau et sa chute à « Afficher » ; un test neuf : onglet jamais affiché, aucune phrase.
  - **M2** (manuel : le remède « lignes de TVA à revoir » couvrait aussi les contre-prestations reçues, que l'écran dit
    « pas encore pris en charge » — `messages.ftl` fr `vat-recoding-reason-received-mode`) — **corrigé** : deux points
    dans la liste de l'appariement **et**, même symptôme grepé, dans celle de 82-3c (même fichier) ; PDF compilé hors
    dépôt et aplati (`e824b/manuel-p1/plat.txt`) : les quatre points lus.
  - **L1** (décocher ne décochait pas la jumelle) — **corrigé** : décocher une paire décoche sa jumelle (C-82-4b-21) ;
    manuel ajusté ; test neuf.
  - **L2** (« appariez-la à part » impossible pour une contre-passation gelée ou verrouillée) — **corrigé** : phrase
    neutre (« … n'a pas pu être coché avec celui-ci. »), quatre locales et repli ; le test l'affirme.
  - **L3** (libellés en échec jamais relus) — **corrigé** : `charger` relance (`CodesParDate.reessayer`) le chargeur de
    chaque date resté en échec ; test neuf (échec, nouvel « Afficher », libellé lu, phrase retirée).
  - **L4** (`aria-busy` absent de la phrase d'une paire) — **corrigé** : `aria-busy` sur le texte de la paire pendant
    le chargement (identifiant `vat-recoding-pairing-pair-text-*`) ; affirmé au test de l'espace réservé.
  - **L5** (lien `VAT_LINE_TO_PAIR` en ancre simple) — **corrigé** : le clic passe par `allerALaVue` de
    `vat-recoding-ecran.ts`, désormais chemin commun de la barre de la coque (`goto` sans défilement ni perte du focus,
    `vue` posée sur l'URL courante), puis le focus va au bouton de l'onglet ; `href` gardé (C-82-4b-22) ; le test du lien
    l'affirme.
  - **L6** (rejeu de l'accusé non joué avec un corps d'appariement) — **corrigé** : test neuf (refus
    `LINE_ATTRIBUTES_CLOSED_PERIOD`, « Confirmer et réessayer », corps d'appariement de la seule refusée avec l'accusé,
    compte rendu cumulé) ; le titre « dans les deux sens » est désormais exact (M1).
  - **L7** (captures incomplètes) — **corrigé en partie** : l'E2E crée en plus une écriture à base déjà codée et trois
    familles de raisons (`NO_BASE`, `SEVERAL_CODES`, `DEFERRED_VAT_ACCOUNT`), les affirme et prend la capture
    `82-4b-08-apercu-base-codee-et-familles-de-raisons.png`. Non capturées, faute de les reproduire sans changer le
    réglage de l'année partagé par le parcours : `NOT_ASSESSED`, `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `RATE_MISSING`
    (couvertes par Vitest, « chaque raison à rattacher »).
  - **L8** (écart de méthode déclaré, script Python) — rien à corriger (résultat juste au diff).
  Rejeté : aucun. Renvoyé en issue : aucun. Mutations : les correctifs M1, L1, L3, L4 retirés ensemble font rougir
  quatre tests distincts de `VatPairingTab.test.ts` (4 échecs, 24 passés, un par correctif), puis rétablis à
  l'identique (`cmp`). Gates réellement passés (journaux `e824b/review-p1*`) : `cargo fmt --check` vert ; clippy
  workspace `-D warnings` vert ; nextest ciblée (aucun fichier `kesh-db` touché) : `-p kesh-i18n` 43/43 et les quatre
  binaires sans base de `kesh-api` qui lisent les catalogues (`vat_codes_libelles`, `audit_label_registry`,
  `configuration_transmise`, `textes_coherents`) 101/101 ; Vitest ciblé (feature `vat-recoding` + garde de clés)
  165/165 ; `npm run check` 0 erreur (aucun avertissement dans la feature) ; lint-i18n-ownership vert ; Vitest
  complet 7930/7930 (437 fichiers) ; `npm run build` vert ; E2E partiel (`vat-pairing.spec.ts`,
  `vat-recoding.spec.ts`, port 3832, serveur dev4) 2/2, rejoué 2/2 après le retrait d'un défilement qui faisait
  chevaucher l'en-tête collant dans la capture 08. Captures : `e824b/captures-p1/` (huit de 82-4b).
- 2026-12-07 — **Revue de code P2** (passe ciblée, une lentille, modèle B ; sur `f9db5a6f0`). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW**. (L-P2-1) un onglet compte comme « affiché » dès l'envoi du formulaire, même si le
  chargement échoue : la phrase « relancez l'affichage » peut apparaître sur un onglet vide ; (L-P2-3) la phrase, en
  `role="status"`, est rendue dans un panneau masqué et n'est pas annoncée à l'ouverture de l'onglet ; (L-P2-2) une
  course préexistante (chargement en vol pendant l'application de l'autre onglet). **Non corrigés dans la story**
  (le correctif toucherait l'écran et rouvrirait la boucle ; le plafond de la story de solde est atteint) : tracés en
  issues à ouvrir (registre). **Boucle de revue close** : P1 0/0/2/8 → P2 ciblée 0/0/0/3. Gates du dernier commit de
  code (`f9db5a6f0`) : fmt, clippy, nextest `-p kesh-i18n` 43/43, binaires sans base 101/101, Vitest 7930, check,
  lint, build verts ; E2E partiel 2/2. Statut : **`done`**.
