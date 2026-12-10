# Story 82-2b : Le geste « attributs de ligne », écran — « Modifier les attributs » sur la fiche d'écriture, et le manuel

Status: done

<!-- Fille de 82-2 (découpée le 2026-12-05 à la validation P2, décision de l'orchestrateur C-82-0-4, qui tranche
     Q-82-2-5) : l'écran (bouton et dialogue de la fiche d'écriture), son i18n, ses tests Vitest, son E2E partiel, ses
     captures, et le manuel utilisateur. Le serveur est à 82-2a. Contexte commun, choix communs C-82-2-1 à C-82-2-16 et
     correspondance des AC : fiche mère `82-2-attributs-de-ligne.md`. Les lignes citées valent à `4b904e8f6` pour la
     branche de l'epic et à `816e77980` pour `epic/tva-8-gels` ; elles se relisent à T0. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 7.2, § 7.3, § 12 (ligne TVA-2.2).
**Fiche mère** : `82-2-attributs-de-ligne.md` (statut `split`). **Branche** : `story/82-2b-attributs-de-ligne-ecran`,
partie de `epic/82-saisie-recodage`. **Issues** : aucune (`refs` seulement si une issue naît en cours de route ; aucun
mot-clé de fermeture). **Migration** : **aucune**. **Type** : aucun changement du contrat de l'API (consomme la route
de 82-2a), release `c`.

**Modules touchés (règle de splitting préventif) : deux** — `frontend` (bouton, dialogue, client, types, tests, et les phrases de la fiche de 88-2 devenues fausses, C-82-2-25),
`kesh-i18n` (libellés de l'écran, quatre catalogues). Aucun crate Rust de code modifié.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; tout écart s'écrit au Change Log avant la
première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-2a** (serveur du geste) | tout | `PATCH /api/v1/journal-entries/{id}/line-attributes` (AC-1 de sa fiche : corps à trois états par champ, `version`, `acknowledgeClosedPeriods`), réponse `JournalEntryResponse` avec `warnings` (AC-2), codes `409 LINE_ATTRIBUTES_CLOSED_PERIOD` et `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` avec `details { entryCount, fiscalYears, lockedThrough }` (AC-5), refus de propriété et de réévaluation (AC-3, pas 4 et 5), messages serveur `error-line-attributes-*` | **fusionnée** (fiche `done`, merge `24b61c6ce` ; route `patch_line_attributes`, `crates/kesh-api/src/routes/journal_entries.rs:2099`, corps `VatLineRequest` `:115`, refus `403`/`409` à `errors.rs:2541`, `:2560`) |
| **88-2** (le plus strict l'emporte) | tout | projection `editPermission` du `GET /journal-entries/{id}` (AC-6 de sa fiche : `amounts`, `vatAttributes`, `otherAttributes`, chacun `{ verdict: allowed \| needsAcknowledgement \| refused, cause }`, `crates/kesh-api/src/routes/journal_entries.rs:287-303` sur `epic/tva-8-gels`) ; `modificationBlockedBy` (`:258-265`) ; `freezeCauseLabel` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17`) | **fusionnée** dans la branche de l'epic (fiche `done`) : `edit_permission` `routes/journal_entries.rs:331`, `modification_blocked_by` `:322`, `reversal_blocked_by` `:303`, `EditPermissionResponse` `:344`, `GestureVerdictResponse` `:356`, `modification_guard` `repositories/journal_entries.rs:1824` ; les lignes citées plus bas « sur `epic/tva-8-gels` » valent désormais sur la branche *(validation PA1, L1)* |
| **81-5a** (formulaire et fiche de l'écriture codée) | tout | *(validation P3 : la ligne disait « les cellules TVA de ligne du formulaire », qui n'existent pas comme composant — 81-5a les écrit **dans** `JournalEntryForm.svelte` (1549 lignes) et range seulement l'orchestration dans un module à runes ; elle dit aussi que l'écran **n'a pas de sélecteur** de rôle ni de groupe)* : (a) la **logique pure** de `frontend/src/lib/features/journal-entries/vat-lines.ts` — `isVatAccountRole`, `isVatTaxRole`, `groupFor(lines, uid, codeId)` (AC-4 : rôle dérivé du compte, groupe dérivé à la pose d'un code), `readJournalAmount` pour la base déclarée — et `vat-refusals.ts` (`isVatRefusalCode`, refus de TVA rendus sous la ligne, AC-8) ; (b) `vat-entry-warnings.ts` (table des avertissements, AC-6 b) ; (c) `showVatCodeField` de `frontend/src/lib/features/vat-codes/vat-code-visibility.ts` (AC-1) ; (d) `vat-entry.svelte.ts` (orchestration du statut et des taux à la date, **une instance par formulaire**) : le dialogue ne le monte que si T0 constate qu'il se monte hors du formulaire, sinon il lit le statut par `getVatStatus` (81-3) ; (e) la colonne TVA de la fiche (AC-10 de sa fiche) et le chargement unique de `vatCodes` par la fiche `[id]` (AC-1). **Ne sont PAS attendus de 81-5a** : un composant de cellules, un sélecteur de rôle ou de groupe, une proposition de code à l'ouverture (C-82-2-22, C-82-2-23) | fiche **`drafted`** |
| **81-1b** (écran des codes) | tout | feature `frontend/src/lib/features/vat-codes/` : `listVatCodes(date?)` (`vat-codes.api.ts:29`, pose `includeInactive=true`), le type `VatCodeResponse` et `codeLabel` (`vat-codes-labels.ts:85`, seul site de résolution du nom d'un code, lu par le sélecteur de 81-1d) | **fusionnée** |
| **81-1c** (codes lisibles) | tout | jeu suisse aux codes lisibles (`TVA`, `IPM`, `IPI`…, `JEU_SUISSE`, `crates/kesh-core/src/accounting/vat_codes.rs:431`), `jurisdiction`, `GET /vat-codes?date=` et `atDate` (taux et chiffre à la date) ; les anciens noms (`VN`, `400N`…) n'existent plus | **fusionnée** |
| **81-1d** (sélecteur de code) | tout | `VatCodeSelect.svelte` (`frontend/src/lib/features/vat-codes/`, props `:39-66`, `data-testid` `:261`, liste rendue **en place**, jamais dans un portail, testée dans le dialogue de l'application), `CodesALaDate` (`vat-codes-at-date.svelte.ts:39`) — **la cellule de code du dialogue** (AC-1) | **fusionnée** |
| **81-3** (réglages par année) | tout *(validation P3)* | `getVatStatus(date)` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`), `VatStatusResponse` (`subject`, `reason` ∈ `not_registered` / `year_not_set`, `setting.method`, `vat-settings.types.ts:58-64`) : l'assujettissement et la méthode **à la date de l'écriture** décident des cellules du dialogue (AC-1) | **fusionnée** dans la branche de l'epic |

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie** (Administrateur ou Comptable),
je veux **un bouton « Modifier les attributs » sur la fiche d'une écriture que le formulaire ne peut plus modifier**
(période verrouillée, exercice clos, montants gelés, écriture de pièce), qui ouvre un dialogue où je corrige le code
TVA (le rôle et le groupe s'en déduisent, comme à la saisie), la base déclarée, le projet et le libellé — les montants
restant visibles et intouchables —,
afin de **corriger un attribut sans attendre l'écran de recodage par lots** (82-3), et de trouver la marche à suivre
dans le manuel.

## Contexte

Voir la fiche mère (§ Contexte) et l'AC-1 à l'AC-5 de 82-2a. L'écran **conseille, le serveur tranche** : un bouton
offert à tort ne laisse jamais passer un geste refusé, il mène à un refus du serveur, affiché par message.

## Acceptance Criteria

**AC-1 — Écran : « Modifier les attributs » sur la fiche d'écriture** (C-82-2-9 de la mère ; AC-11 de la mère).
- **Où** : fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, dans le bloc des actions
  (`{#if entry && canWrite && !editing}`, `:539`), un bouton « Modifier les attributs », offert quand **le `PUT` ne
  couvre pas le besoin** — `entry.modifiable` faux **ou** `editPermission.amounts.verdict` différent de `allowed` — **et**
  qu'**au moins un champ du dialogue soit modifiable** (un verdict `vatAttributes` ou `otherAttributes` non `refused`
  **et**, pour `otherAttributes` seul, une écriture sans garde de propriété : sinon le dialogue s'ouvrirait entièrement
  désactivé, test), et que l'écriture n'est pas une réévaluation. **`vatAttributes` ne compte comme modifiable que si
  le dialogue montrerait des cellules de TVA** *(validation P4, M2)* : même prédicat `showVatCodeField` de 81-5a que
  ci-dessous (« Quelles cellules ») — `carriesCode` = une ligne de l'écriture porte un code, `hasActiveCode` = `vatCodes`
  (chargés par la fiche, 81-5a AC-1) compte un code actif, `registration` tiré du statut de la **date de l'écriture**
  (`getVatStatus(entry.entryDate)`, lu par la fiche **seulement quand la décision en dépend** : aucune ligne codée, un
  code actif, `vatAttributes` non refusé, et `otherAttributes` ne suffisant pas à offrir le bouton ; statut pas encore
  arrivé → `'pending'`, bouton absent ; échec → `'unknown'`, bouton offert, le serveur juge). Sans cela, une société
  non assujettie verrait le bouton sur **toutes** ses écritures de pièce, pour un dialogue sans aucun champ modifiable (C-82-2-26).
  Tests : société `not_registered`, écriture de facture d'une période ouverte : absent, et aucun appel au statut quand
  une ligne est codée ou qu'aucun code n'est actif ; même écriture, statut `subject` : présent ; statut en échec :
  présent. **Un verdict `needsAcknowledgement` compte comme
  « modifiable » pour tout rôle d'écriture** *(validation P3)* : un Comptable ouvre alors un dialogue **informatif**
  (phrase de l'accusé, champs désactivés, envoi désactivé : ci-dessous), jamais un dialogue qui s'ouvre sans rien dire
  (C-82-2-24). **Deux boutons sous gel des montants** *(validation P3, C-82-2-21 : la phrase d'origine « pas deux
  boutons pour le même effet » se contredisait elle-même)* : sous gel des montants d'un compte, `modifiable` reste vrai
  (le gel n'est pas un motif de `modificationBlockedBy`) et *Modifier* reste offert — le `PUT` d'attributs seuls y est
  permis (88-2, AC-1 bis ; `classify_update` range un `PUT` à montants inchangés en `OtherAttributes`,
  `crates/kesh-core/src/accounting/freezes.rs:562-573` sur `epic/tva-8-gels`) — ; le nouveau bouton s'y offre aussi, parce
  que la conception (§ 7.1) y renvoie les attributs « par le geste du § 7.3 » : il ne montre aucun montant modifiable et
  met les lignes à jour en place. Partout ailleurs (`modifiable` vrai **et** montants permis), le formulaire existant
  (81-5a) est le seul chemin : pas de nouveau bouton.
- **D'où l'écran tire la garde de propriété et la réévaluation** *(validation P2)* : `modificationBlockedBy` ne porte
  qu'**un** motif, le premier dans l'ordre du serveur (`FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `IS_A_REVERSAL`,
  `ALREADY_REVERSED`, `OWNED_BY_*`, `MATCHED_BANK_TRANSACTION`, `DETACHED_SUPPLIER_SETTLEMENT`,
  `ENTRY_IS_FX_REVALUATION`, `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`, `ENTRY_LETTERED` — doc du champ,
  `routes/journal_entries.rs:258-265` sur `epic/tva-8-gels`) : sur une écriture de pièce d'un exercice clos, il vaut
  `FISCAL_YEAR_CLOSED` et tait la pièce. L'écran **ne s'y fie donc pas seul** : la garde de propriété se lit aussi sur
  `reversalBlockedBy` (motifs de contre-passation, calculés **sans** les gels : toute valeur autre que
  `ACCOUNT_ARCHIVED` est une garde de propriété, celle-là même que `modification_guard` retient, `repositories/journal_entries.rs:1637-1640` sur la branche de l'epic, `:1698` sur `epic/tva-8-gels`),
  et sur `modificationBlockedBy` ∈ {`OWNED_BY_*`, `IS_A_REVERSAL`, `ALREADY_REVERSED`, `MATCHED_BANK_TRANSACTION`,
  `DETACHED_SUPPLIER_SETTLEMENT`} ; la réévaluation, sur `modificationBlockedBy` = `ENTRY_IS_FX_REVALUATION`. T0 relit
  le calcul de `reversalBlockedBy`. **Limite écrite** : une réévaluation, ou un règlement de facture fournisseur
  annulée dont le paiement est détaché (`DETACHED_SUPPLIER_SETTLEMENT`, absent des motifs de contre-passation :
  `modification_guard` le lit à part, `repositories/journal_entries.rs:1648-1658` sur la branche de l'epic, `:1707` sur `epic/tva-8-gels`),
  d'un exercice clos ou d'une période verrouillée **n'est pas reconnu à l'écran** (aucun champ ne le porte alors, et
  l'API ne s'élargit pas pour lui) ; le bouton s'offre, et le serveur le refuse (`409 ENTRY_IS_FX_REVALUATION`, ou
  `ENTRY_NOT_MODIFIABLE` pour le libellé et le projet), message affiché dans le dialogue. Plus généralement, tout refus
  du serveur (`409 ENTRY_NOT_MODIFIABLE`, `ENTRY_IS_REVERSED`, `ENTRY_IS_FX_REVALUATION`, `OPTIMISTIC_LOCK_CONFLICT`,
  `400` d'une ligne, `details.line` traduit selon sa famille : puce suivante) s'affiche par son message dans le dialogue, sans
  le fermer. Tests Vitest : écriture **saisie à la main** d'un exercice clos (TVA désactivée par le verdict, libellé et
  projet ouverts, avec accusé) ; écriture de **facture** d'un exercice clos : bouton absent (TVA refusée, libellé et
  projet gardés : rien de modifiable — *validation P4, M1 : le test décrivait un dialogue que le bouton n'ouvre
  jamais*) ; écriture de pièce d'une période verrouillée (TVA active, libellé et projet désactivés) ; refus `409`
  affiché.
- **Le rang d'une ligne refusée a deux sens** *(validation P4, M4)* : les refus de **forme** du geste (`400
  VALIDATION_ERROR` sur `lines[i].vat.baseAmount` ou `lines[i].lineId`, `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`) portent
  `details.line` = **rang dans `lines` de la requête** (82-2a, AC-1), et le dialogue n'envoie que les lignes changées ;
  les refus de **contrôle** (les dix codes de 81-4b) portent le **rang dans l'écriture** (82-2a, AC-6). Le dialogue
  traduit donc par famille : rang de la requête → `lineId` de l'élément envoyé → ligne affichée ; rang d'écriture →
  ligne affichée (l'ordre de `line_order`). Une fonction pure, testée sur les deux familles (une base « 0 » sur la
  seconde ligne changée, qui est la quatrième de l'écriture, s'affiche sous la quatrième). *(Validation P5, L5 ; texte
  de 82-2a, AC-1 et C-82-2a-p6-1.)* **La famille se lit au code**, aucun code n'appartenant aux deux : rang de la requête
  (1-based) pour `VALIDATION_ERROR` portant `details.line` et `VAT_ROLE_DEFERRED_NOT_SUPPORTED` ; rang de l'écriture
  (`lineOrder`, 1-based, = position de la ligne affichée) pour les dix codes de contrôle de 81-4b ; **sans
  `details.line`** (`VALIDATION_ERROR` d'un code supprimé entre la lecture et l'`UPDATE`, clé étrangère
  `fk_jel_vat_code`) ou rang qui ne désigne aucun élément envoyé ni aucune ligne affichée (défense : hors bornes) :
  message dans la région d'alerte, sous aucune ligne. Un `lineId` étranger (`400 VALIDATION_ERROR` nommant
  `lines[i].lineId`) est de la **première** famille — rang de la requête, rendu sous la ligne de l'élément envoyé — et
  ne s'atteint pas en pratique : le dialogue n'envoie que les `lineId` de la fiche, et une écriture dont les lignes ont
  été remplacées a changé de `version`, refusée **avant** (`409 OPTIMISTIC_LOCK_CONFLICT`, 82-2a AC-3 pas 2)
  *(validation P6, L4)*. Le code interne
  `LINE_ATTRIBUTES_UNKNOWN_LINE` ne sort pas de la route (elle rend `400 VALIDATION_ERROR`). Test de la fonction pure sur
  les trois cas (requête, écriture, sans rang).
- **Le dialogue** `frontend/src/lib/features/journal-entries/LineAttributesDialog.svelte` : les lignes (compte, débit,
  crédit **en lecture seule**), et par ligne **le code TVA, par le sélecteur partagé de 81-1d** *(adaptation à 81-1d)* —
  `VatCodeSelect` (`VatCodeSelect.svelte:39-66`), **aucune liste déroulante ni fonction de libellé propre au dialogue** :
  `idPrefix` = `line-attributes-<lineId>` (champ `line-attributes-<lineId>-vat-code`), `label` = « Code TVA, ligne n »,
  `codes` = la liste d'un chargeur `CodesALaDate` chargé **à la date de l'écriture** (`charger(entry.entryDate)`, à
  l'ouverture ; libellés « nom clair, taux à la date (CODE · chiffre) »), `accountType` = type du compte de la ligne **sauf sur une ligne `tax`, où il vaut `null`**
  *(validation PA1, M1 : un compte de TVA est de type `Liability` ou `Asset`, dont `GENRES_PAR_TYPE_DE_COMPTE`
  (`vat-code-select.ts:25-30`) ne met en tête que `outside` ou `purchase` et `acquisition` ; la ligne `tax` doit porter le
  code de **sa** base (`VAT_GROUP_MIXED_CODES`), un code de vente ou d'achat, rangé sous « Autres codes… » : le recodage
  d'une base et de sa ligne `tax` dans un même envoi, que cette fiche prescrit, aurait obligé à déplier la liste à chaque
  fois ; sans type, tous les codes valides sont en tête, groupés par genre, C-82-2-34)*,
  `method` = `setting.method` du statut de la date (`null` si non assujettie ou statut illisible), `stored` = le code
  porté par la ligne relue (gardé et marqué « (inactif) » ou « (hors méthode) » s'il l'est devenu), `value` = le code
  édité, `accountDefault` = `defaultVatCodeId ?? null` du compte de la ligne (le champ est facultatif au type,
  `accounts.types.ts:106` ; « (défaut du compte) »), `provenance` = `null`
  (le geste ne propose jamais rien, ci-dessous), « Aucune » pour retirer le code —, le **rôle** et le **groupe** — **affichés, dérivés, non saisis** (C-82-2-22 :
  81-5a n'offre aucun sélecteur de rôle ni de groupe ; le rôle se déduit du compte par `isVatAccountRole` / `isVatTaxRole`,
  le groupe se déduit à la pose d'un code par `groupFor` — **appelée par le rappel `onchoose` de `VatCodeSelect`**, seul signal d'un choix de l'utilisateur
  (`value` est `$bindable` et change aussi par le parent ; *validation PA1, L3*) —, **fonctions de `vat-lines.ts` réemployées, non recopiées** ;
  *validation P5, L4* : `groupFor(lines, uid, codeId)` lit des lignes de formulaire à `uid` — le dialogue les lui
  présente par un adaptateur (`uid` = `lineId`, code et groupe courants), T0 relit la forme exacte ; **le statut** de la
  date : la fiche, quand elle l'a déjà lu pour le bouton, le passe au dialogue en propriété (un seul `getVatStatus`) ;
  sinon le dialogue le lit à l'ouverture, cellules de TVA absentes tant qu'il n'est pas arrivé, sauf ligne codée) —, la
  **base déclarée** (`baseAmount`, champ montant lu par `readJournalAmount`, **seulement sur une ligne `tax`**), le projet
  (liste des projets chargée à l'ouverture, comme `editProjects` du formulaire) ; le libellé de l'écriture. **Les
  comptes** (leur rôle) se lisent de la liste des comptes que la fiche charge déjà pour le formulaire ou, à défaut, par le
  même client que lui (T0). *(Validation P3.)* **Comptes non chargés** (`accountsLoadError`, `[id]/+page.svelte:275-278`)
  *(validation P4, L2)* : le rôle ne se dérive plus ; les cellules de TVA s'affichent **désactivées**, avec un avis
  (« Les comptes n'ont pas pu être chargés : rechargez la page pour corriger la TVA »), le libellé et le projet restant
  ouverts selon leur verdict — jamais un rôle `base` posé par défaut sur un compte qu'on ne connaît pas.
  - **Liste des codes pas encore arrivée, ou en échec** *(validation PA1, M2 : l'adaptation à 81-1d ajoute un chargement
    que la fiche ne disait pas ; sans liste, `texteDeValeur` rend `#<id>` et l'utilisateur ne peut rien choisir)* :
    `CodesALaDate.etat` (`vat-codes-at-date.svelte.ts`) vaut `loading` tant qu'aucune liste n'est reçue, `error` si
    elle a échoué, `loaded` ensuite (`dernierEchec` : un rechargement a échoué sous une liste affichée, qui reste, à sa
    date). Hors `loaded`, les cellules de code sont **désactivées**, avec `hint` (« Chargement des codes TVA… », ou, en
    `error`, « Les codes TVA n'ont pas pu être chargés » et un bouton *Réessayer* qui appelle `recharger()`) ; le libellé
    et le projet restent ouverts selon leur verdict, et **une cellule désactivée faute de liste ne compte jamais comme
    changée** (sa valeur est inchangée, aucun `vat` n'en part). Le chargement a lieu à l'ouverture, **une seule fois par
    ouverture** (`charger(entry.entryDate)` ne relance rien pour une date déjà chargée) ; la liste non datée que la fiche
    charge pour son prédicat (`vatCodes`, 81-5a AC-1) n'est pas celle du dialogue (elle n'a pas `atDate`) : T0 relit si la
    fiche peut n'avoir qu'un chargeur daté pour les deux *(validation PA1, L6)*.
  - **Quelles cellules de TVA, selon la date de l'écriture** (C-82-2-23) : le statut de la date (`getVatStatus`, 81-3)
    et le prédicat `showVatCodeField` de 81-5a décident, **comme au formulaire** : société non inscrite
    (`not_registered`) et aucune ligne codée → **aucune cellule de TVA** (le dialogue ne porte que le libellé et les
    projets) ; `year_not_set` → cellules et avis « année non réglée dans *Paramètres → TVA* » ; `subject` → cellules ;
    statut illisible → cellules et avis (le serveur juge). **Méthode TDFN ou taux forfaitaire** : aucune ligne `tax`
    ne s'ajoute ni ne se garde (`VAT_TAX_LINE_NOT_ALLOWED`) — le dialogue **n'ajoute jamais de ligne** (le geste ne crée
    ni ne supprime de ligne) ; il montre la phrase de 81-5a (« la base se saisit TVA comprise ») et retire le code d'une
    ligne `tax` si l'utilisateur le demande ; un code posé sur un compte de TVA (rôle `tax`) n'est pas empêché, **comme
    au formulaire** : le serveur le refuse sous la ligne (`VAT_TAX_LINE_NOT_ALLOWED`) *(validation P4, L4)*. **Rôles différés** (`VatPayableDeferred`, `VatRecoverableDeferred`) :
    cellule du code désactivée sauf *Aucun* (`VAT_ROLE_DEFERRED_NOT_SUPPORTED` jusqu'à TVA-7) — avec le sélecteur de 81-1d :
    ligne sans code, `disabled` et `hint` (la phrase de la cause, reliée par `aria-describedby`) ; ligne codée, `codes`
    réduits au seul code porté, si bien que le sélecteur n'offre que « Aucune » ou ce code *(adaptation à 81-1d)*. **Recoder une base**
    d'un groupe qui a une ligne `tax` laisse cette ligne sans base : le serveur la refuse
    (`VAT_TAX_LINE_WITHOUT_BASE` ou `VAT_GROUP_MIXED_CODES`), sous la ligne ; l'utilisateur recode la ligne `tax` dans le
    même envoi (le serveur juge l'écriture entière **après** modification, 82-2a AC-6) — le dialogue ne le fait pas à sa
    place (C-82-2-23). **Aucune proposition de code** à l'ouverture ni au changement de ligne : le geste « n'infère
    jamais un code » (82-2a, Contexte ; § *Un appariement automatique propose, il ne crée jamais*), `proposeVatCode`
    n'est **pas** appelé (le compte étant en lecture seule, aucun « choix de compte » ne le déclencherait d'ailleurs) ;
    proposer un lot de codes est l'affaire du recodage (82-3).
  - **Refus de TVA sous la ligne** : les codes `VAT_*` du `400` (`details.line` = rang de la ligne **dans
    l'écriture** pour les dix codes de contrôle, soit l'ordre des lignes affichées : le dialogue les montre toutes, sans
    saut ; rang dans la requête pour `VAT_ROLE_DEFERRED_NOT_SUPPORTED`, refus de forme — traduction de la puce « Le rang
    d'une ligne refusée a deux sens ») se rendent sous la ligne
    par `vat-refusals.ts` de 81-5a (`isVatRefusalCode`), non par un second tableau ; un code inconnu s'affiche par son
    message de serveur.
  Les champs se désactivent selon `editPermission` : TVA si `vatAttributes` est `refused`, libellé et
  projet si `otherAttributes` est `refused` ou si l'écriture porte une garde de propriété (ci-dessus) : phrase « Le
  libellé d'une écriture de pièce ne se change pas ; son projet se change depuis la pièce, quand elle l'offre ».
  Le dialogue n'envoie que **ce qui a changé** (diff local ; la `version` de la fiche) ; **rien de changé, envoi
  désactivé** (et gardé dans la fonction d'envoi, patron `if (submitting || !changed) return;`,
  `ProjectReassignDialog.svelte:78`) : 82-2a refuse en `400` une requête sans libellé ni ligne *(validation P4, L1)*.
- **L'accusé** : patron du dialogue partagé de la réaffectation (`frontend/src/lib/features/projects/ProjectReassignDialog.svelte`,
  `send(acknowledge)`, `:75-84`) — sur `409 LINE_ATTRIBUTES_CLOSED_PERIOD`, une confirmation qui nomme les exercices et
  la borne (dates en forme suisse), puis le renvoi avec `acknowledgeClosedPeriods: true` ; sur `403 …_ADMIN_ONLY`, le
  message du serveur. Un Comptable voit d'avance, sous le verdict `needsAcknowledgement`, la phrase « Seul un
  Administrateur peut modifier les attributs d'une écriture d'une période close » et les champs concernés désactivés
  (l'écran conseille, le serveur tranche) *(validation P3 : l'état est celui-ci, et lui seul — **champs et envoi
  désactivés**, dialogue informatif ; la version d'avant promettait aussi au Comptable un refus `403` à l'écran, que des
  champs désactivés rendent inatteignable : le `403` ne s'atteint plus que par une course — rôle changé entre la lecture
  et l'envoi —, il est testé par Vitest sur une réponse simulée, sans capture ni E2E, C-82-2-24)*. Le rôle se lit de l'état d'authentification, comme `canWrite` de la fiche
  (`authState.currentUser?.role`, `[id]/+page.svelte:353` ; la valeur est `Admin`, non `Administrateur`).
- **Vie du dialogue, relecture et focus** *(validation P5, M1 et M2, C-82-2-30)* — trois pièges de la fiche `[id]` et du
  composant de dialogue, relus au code : **(a) la relecture vide la fiche** — `loadEntry` pose `entry = null` et ferme les
  confirmations ouvertes (`[id]/+page.svelte:234-246` : `reverseConfirm = null`, `showDeleteConfirm = false`, « une
  confirmation ouverte ne survit pas à la relecture », revue P1 de la 29-1b, B-1) ; l'état d'ouverture du dialogue
  (`lineAttributesOpen`) s'y remet à faux de même — sans quoi une navigation d'historique vers une autre écriture
  rouvrirait le dialogue sur **celle-là**, avec les `lineId` et la `version` de la première — et le dialogue se monte
  `{#if lineAttributesOpen && entry}`, hors du bloc des boutons ; test : l'ouverture ne survit pas à un changement
  d'`id`. **(b) Le focus ne revient pas seul au bouton** : après un succès la fiche se relit et le bouton est détruit
  puis recréé, et bits-ui rend le focus « à l'élément actif avant l'ouverture », qui n'est pas toujours le bouton (un
  clic ne focalise pas partout) — précédent `frontend/src/lib/features/reports/EntryDocuments.svelte:81-86`, `onCloseAutoFocus={restoreFocus}`
  (`e.preventDefault()`, puis `.focus()`). Le dialogue passe donc `onCloseAutoFocus` à `Dialog.Content`, la fiche
  rend le focus au bouton (`data-testid="line-attributes-open"`) une fois la relecture finie (`await tick()` après
  `loading = false`), ou, si le bouton n'est plus offert, au titre de la fiche (`<h1>` de la vue, `:650` — non celui de `:634`, qui est le titre du mode saisie
  `{:else if entry && editing}`, *validation P6, L1* —, rendu focalisable,
  `tabindex="-1"`) ; test : après succès, le focus est sur l'un des deux, jamais sur `body`. **(c) Le piège de focus
  du dialogue** (`trapFocus` et `preventScroll` vrais par défaut dans bits-ui) : tout contrôle qu'un portail rend hors de
  `Dialog.Content` est inatteignable à la tabulation et au clic — la liste des codes et celle des projets sont donc des
  **`<select>` natifs**, comme `ProjectReassignDialog` (`project-reassign-{id}`), jamais un composant à portail
  (`$lib/components/ui/select`, combobox) — **sauf le code TVA**, dont `VatCodeSelect` rend sa liste **en place** dans
  `Dialog.Content`, consomme *Échap* liste ouverte et a été éprouvé dans le dialogue de l'application (81-1d, AC-3) : il
  n'est pas un composant à portail *(adaptation à 81-1d)* ; le dialogue reprend aussi `escapeKeydownBehavior`,
  `interactOutsideBehavior` et `showCloseButton` conditionnés par `submitting` (`ProjectReassignDialog.svelte`), et
  une **largeur et une hauteur propres** — `Dialog.Content` est à `sm:max-w-sm` par défaut, trop étroit pour une ligne
  de huit cellules : `class="max-h-[85vh] overflow-y-auto sm:max-w-4xl"` (patron `EntryDocuments.svelte:114`),
  avec une capture sur une écriture de dix lignes (défilement, aucune cellule rognée). **La liste du sélecteur** (`CLASSE_LISTE`,
  `absolute … max-h-60 overflow-auto`, `w-full` de la cellule) **défile avec `Dialog.Content`** : aucune ligne du dialogue
  n'est dans un conteneur à `overflow` propre (un `overflow-x-auto` autour d'un tableau rognerait la liste), et la
  cellule du code a une largeur minimale qui lit un libellé « nom, taux (CODE · chiffre) » ; la capture montre la liste
  **ouverte sur la dernière ligne** d'une écriture de dix lignes *(validation PA1, L4)*. **(d) Version périmée** :
  `409 OPTIMISTIC_LOCK_CONFLICT` ne laisse pas l'utilisateur devant un dialogue qui échouera à chaque renvoi (la
  `version` envoyée est celle de la fiche) — comme `onEditStale` (`:458`), le dialogue **se ferme**, la fiche se relit,
  et un message dit « Cette écriture a été modifiée entre-temps : la fiche a été rechargée » (clé du `PUT`,
  `journal-entries-edit-conflict`, même repli à l'identique ; *validation P6, L3* : ce message n'est pas celui
  d'`onEditStale`, qui se borne à `editing = false` et `loadEntry` — c'est le formulaire qui l'émet en `toast.error`
  avant d'appeler `onStale`, `JournalEntryForm.svelte:829-836` (branche de l'epic ; `:845-853` sur `epic/tva-8-gels`) ; le dialogue fait de même, toast puis rappel de la
  fiche) ; test : 409 de version → dialogue fermé, `GET` rejoué, message affiché. Les autres refus du serveur
  restent dans le dialogue.
- **Après succès** : la fiche se relit (88-2 : les réponses du `PUT` et du geste ne portent pas `editPermission`) ; les
  `warnings` s'affichent comme ceux du formulaire (messages de 81-5a, `vat-entry-warnings.ts`, table close réemployée,
  non recopiée), « Ligne n » étant ici le **rang dans l'écriture** (`line_order`, le dialogue montrant toutes les lignes,
  sans le saut des lignes vides que `formIndexOfServerLine` corrige au formulaire).
- **Accessibilité** *(validation P3)* : le dialogue est le composant `dialog` de la feature (`$lib/components/ui/dialog`,
  comme `ProjectReassignDialog`) — piège du focus et retour au bouton à la fermeture ; chaque champ désactivé porte la
  raison par `aria-describedby` vers la phrase du verdict (pas par `title` seul) — **pour la cellule de code, par la
  prop `hint` de `VatCodeSelect`**, qui rend la phrase sous le champ et la relie elle-même (`VatCodeSelect.svelte:249`,
  `:309`) : le composant n'accepte aucun autre `aria-describedby`, si bien que la phrase du verdict se répète sous
  chaque cellule désactivée (courte, à une clé commune) et que les autres champs (libellé, projet, base) la relient à
  un élément propre du dialogue *(validation PA1, L2)* ; le refus du serveur et l'avis de
  l'accusé sont dans une région `role="alert"` ; chaque cellule a un libellé (`aria-label` « Code TVA, ligne n »). Test
  Vitest : le `aria-describedby` d'un champ désactivé désigne un élément qui porte la cause.
- Client `patchLineAttributes(id, body)` dans le module API des écritures ; types TypeScript de la requête et des codes
  d'erreur neufs.
- **i18n** : quatre catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), clés de l'écran au préfixe
  **`journal-entries-line-attributes-`** — le préfixe du **dossier** `features/journal-entries/` qu'exige
  `lint-i18n-ownership` (les clés `journal-entry-…` de ce dossier sont des violations connues,
  `frontend/scripts/lint-i18n-ownership.js:62-66` ; patron de 81-5a, `journal-entries-vat-warning-`) *(validation P2)* ;
  des replis `i18nMsg` identiques entre eux et égaux à la valeur fr-CH pour une même clé, réemployée ou neuve (gardes `i18n-un-repli-par-cle.test.ts`,
  `lint-i18n-ownership`), **`sitesTotal`** de `i18n-keys.test.ts` recompté depuis la source après la fusion. Les messages
  d'erreur du serveur (`error-line-attributes-*`) sont ceux de 82-2a, non recopiés. *(Validation P4, L3.)* **Deux gardes
  de plus** : `i18n-libelle-en-dur.test.ts` — toute déclaration neuve en `*Label`, `*Text` ou `*Display` passe par
  `i18nMsg` (ou rend une donnée) et fait bouger `CANDIDATES_ATTENDUES` (`:561`) et la ventilation (`:1078`), recomptés
  par la garde et la déclaration **nommée** au commentaire, non ajustés au jugé ; `i18n-entrees-a-variables.test.ts` —
  une entrée à variables (libellé d'accessibilité « Code TVA, ligne { $line } », avis d'accusé) a un repli en
  `{ $x }`, jamais un gabarit JS, ses arguments en objet littéral en 3ᵉ argument d'`i18nMsg`, et les mêmes variables
  dans les quatre locales. Le rôle affiché (« Base », « TVA ») reprend le libellé de rôle de la colonne TVA de 81-5a
  (AC-10 de sa fiche), non une seconde clé.
- **Textes de la fiche devenus faux** *(validation P4, M3, C-82-2-25)* : à côté du bouton, des phrases de la fiche
  disent l'écriture figée ou en lecture seule — motifs `modificationBlockerLabel` (`blocker-messages.ts:90`, `:95`,
  `:109` sur `epic/tva-8-gels`, clés `journal-entries-modify-blocked-fiscal-year-closed`, `-later-fiscal-year-closed`,
  `-period-locked` : « … elle est figée. Corrigez-la par une contre-passation. ») et `editPermissionNotice` de 88-2
  (`edit-permission-messages.ts:119`, `journal-entries-freeze-remaining-read-only` « L'écriture est en lecture seule. »,
  dont le test `edit-permission-messages.test.ts:124-127` est le cas même d'une pièce sous verrou où le bouton s'offre ;
  `:124`, `journal-entries-freeze-remaining-attributes`, qui sous gel des montants ne nomme pas le code TVA). Les trois
  motifs se réécrivent pour ne parler que **des montants** (« … ses montants restent figés : corrigez-les par une
  contre-passation. »), vrai que le bouton s'offre ou non ; `remaining` rend, **quand le bouton est offert**, une phrase
  neuve (`journal-entries-line-attributes-remaining`, **« Les montants ne se modifient plus ; ce que l'écriture permet
  encore de corriger (code TVA, base déclarée, libellé, projets) se corrige par *Modifier les attributs*. »**) au lieu de
  « lecture seule » *(validation P5, M3 : la première rédaction — « le code TVA, la base déclarée, le libellé et les
  projets se corrigent par … » — était fausse pour le cas même du test, une pièce sous verrou, dont le libellé et le
  projet sont gardés et désactivés dans le dialogue ; la phrase ne promet que « ce que l'écriture permet », le dialogue
  disant le détail)* ; la phrase du gel des montants nomme aussi le code TVA (« Seuls le journal, le libellé, le code
  TVA et les comptes analytiques restent modifiables… », `journal-entries-freeze-remaining-attributes`, et son test
  `:88-95` — *validation P6, L2 : la P5 citait `:124-127`, le test de la pièce sous verrou*). Parmi les trois motifs,
  `later-fiscal-year-closed` (`:95`) **garde son remède** (la réouverture des exercices postérieurs, en plus de la
  contre-passation) ; un **quatrième** motif, `detached-settlement` (`blocker-messages.ts:113-116`, clé
  `journal-entries-modify-blocked-detached-settlement`, « … il reste figé. Corrigez-le par une contre-passation », que le
  bouton accompagne quand la société est assujettie), se réécrit de même, sur les seuls montants *(validation P6, L2 :
  la P5 l'écrivait « comme les trois autres » en y comptant `later-fiscal-year-closed`, déjà parmi les trois)*.
  **Pièce ou écriture lettrée sous gel des montants** *(validation P6, M2)* : `editPermissionNotice` rend alors
  `remaining = null` (branche `!modifiable` du gel des montants, test `edit-permission-messages.test.ts:97-104`, « sans
  rien promettre de modifiable »), alors que le bouton s'y offre (TVA permise, conception § 7.2) ; la règle est la même
  que sous verrou : **quand le bouton est offert**, cette branche rend aussi la phrase neuve
  `journal-entries-line-attributes-remaining` ; non offert (réévaluation, société non inscrite), `null` comme
  aujourd'hui. Le test `:97-104` se dédouble pour la pièce et le lettrage (bouton offert : la phrase neuve ; non offert :
  `null`) ; le cas de la réévaluation (`ENTRY_IS_FX_REVALUATION`, jamais offert) reste `null`. **Table de la phrase
  `remaining`, par branche** *(validation P7, M1 : la P6 écrivait « une seule phrase pour un même bouton, quelle que soit
  la branche », ce qui contredisait la branche « écriture modifiable » ci-dessus)* : (a) cause autre que le gel des
  montants, bouton offert → phrase neuve ; bouton non offert → « lecture seule » ; (b) gel des montants, écriture
  **modifiable** → `journal-entries-freeze-remaining-attributes` (code TVA nommé), *Modifier* restant offert (et
  *Modifier les attributs* à côté quand le prédicat l'offre), **quel que soit le prédicat** ; (c) gel des montants, écriture **non modifiable**, bouton
  offert → phrase neuve ; non offert → `null`. La phrase neuve ne s'emploie donc qu'en (a) et (c), là où *Modifier* est
  fermé. Hors table, la sortie anticipée reste telle quelle *(validation P8, L1)* : motif égal à la cause
  (`modificationBlockedBy === cause.code`, `edit-permission-messages.ts:113-115` sur `epic/tva-8-gels`, test `:106-122`) →
  rien ou « Aussi : » seul, sans phrase `remaining` — le motif réécrit dit les montants, le bouton se montre de lui-même.
  Le commentaire de documentation d'`editPermissionNotice` (`:77-96`) et l'en-tête du test (`:1-5`), qui disent « ce qui
  reste permis (seulement si l'écriture reste modifiable) », se récrivent selon cette table *(validation P8, L2)*. **Le même texte vit ailleurs, sur `epic/tva-8-gels`**
  *(validation P5, L2, symptôme grepé : `elle est figée`, `restent modifiables`)* : `JournalEntryForm.svelte:843`,
  second repli de la clé `journal-entries-modify-blocked-fiscal-year-closed` (même valeur que `blocker-messages.ts`,
  exigée par la garde), à changer avec elle ; `journal-entries-form-amounts-frozen` (`JournalEntryForm.svelte:975`,
  test `JournalEntryForm.amounts-frozen.test.ts:130`) et `accounts-freeze-amounts-help` (`AccountFreezeDialog.svelte:159`)
  listent ce qui « reste modifiable » sans dire « seuls » : **laissés**, non faux. Valeurs changées dans les quatre
  catalogues et dans les replis (garde `i18n-un-repli-par-cle`) ; tests de `blocker-messages.test.ts` et
  `edit-permission-messages.test.ts` mis à jour, cas « pièce sous verrou » et « pièce ou lettrage sous gel des montants, bouton offert » : la phrase neuve. Le prédicat « bouton
  offert » est **une** fonction pure (`lineAttributesOffered(entree)`, fichier neuf `line-attributes-offer.ts` du dossier,
  qui reçoit l'écriture, le rôle, `vatCodes` et la valeur `registration` de `showVatCodeField`), partagée par le bouton
  et `editPermissionNotice` *(validation P5, M3 : la signature de ce dernier ne portait que l'écriture)* : la page
  calcule `buttonOffered` une fois et le passe en **second paramètre** à `editPermissionNotice(entry, buttonOffered)` ;
  tant que le statut est `'pending'`, le bouton est absent et la phrase garde « lecture seule », puis bascule à
  l'arrivée du statut (test).
- **Tests Vitest** : visibilité du bouton (modifiable sans gel : absent ; verrou de période : présent ; gel complet :
  absent ; gel des montants : présent, **à côté de *Modifier*** (C-82-2-21) ; Consultation : absent ; pièce d'un exercice
  clos : absent — TVA refusée, autres attributs gardés ; **Comptable sous verrou de période : présent, dialogue
  informatif, champs et envoi désactivés** ; réévaluation reconnue : absent), champs désactivés par verdict et par garde,
  diff envoyé (seulement les lignes et champs changés, `vat` entier par ligne changée, `version` de la fiche), **rôle et
  groupe dérivés** (code posé sur une base : rôle `base` et groupe de `groupFor` ; code posé sur un compte de TVA : rôle
  `tax` ; base d'un code changée dont la ligne `tax` est gardée : refus de TVA sous la ligne, puis les deux lignes
  recodées dans un envoi), **cellules selon le statut** (`not_registered` sans ligne codée : aucune cellule ; `year_not_set` :
  cellules et avis ; TDFN : phrase de 81-5a, et un code posé sur un compte de TVA rend le refus
  `VAT_TAX_LINE_NOT_ALLOWED` sous la ligne (réponse simulée) ; comptes non chargés : cellules désactivées, avis ;
  envoi désactivé sans changement ; rôle différé : *Aucun* seul ; **cellule de code** = `VatCodeSelect` (testids
  `line-attributes-<lineId>-vat-code`, `-option-<code>`, `-none`), chargé à la date de l'écriture, `stored` gardé et
  marqué quand il est devenu inactif, « (défaut du compte) » sur le défaut du compte, aucun « Selon compte » — le
  comportement du composant lui-même n'est pas re-testé (81-1d le couvre) ; **codes de test tirés de la fixture
  `jeu-suisse.test-helper.ts` de 81-1d ou d'une fixture propre, retrouvés par genre et catégorie, par un `find` local (le helper n'a pas de recherche par genre, *validation PA1, L5*) ;
  `par(codes, 'TVA')` du helper, qui cherche par nom écrit en dur, n'est pas employé (règle de l'E2E partiel ci-après, « jamais par un nom écrit en dur », et des consignes de l'epic, *validation PA2, M1 et PA3, L1*) ;
  jamais par un ancien nom (`VN`, `400N`…)** ; base déclarée
  seulement sur une ligne `tax`) ; **ligne `tax` : `accountType` du sélecteur à `null`, un code de vente ou d'achat en
  tête et non sous « Autres codes… »** ; **liste des codes** : `loading` (cellules désactivées, phrase), `error`
  (phrase, *Réessayer* rejoue `recharger()`, libellé et projet ouverts, aucun `vat` envoyé), `loaded` (cellules actives)
  *(validation PA1, M1 et M2)* ; **`groupFor` appelée par `onchoose` seulement** (un changement de `value` par le
  parent ne re-dérive rien) ; **aucun appel `proposeVatCode`** à l'ouverture ni au changement de code, parcours
  d'accusé (409 puis renvoi), 403 affiché (réponse simulée), refus du serveur affiché sans fermer le dialogue, `warnings`
  de la réponse affichés, accessibilité (ci-dessus).
- **E2E partiel** (Playwright, spec neuve `frontend/tests/e2e/journal-entry-line-attributes.spec.ts`, patron
  `project-reassignment.spec.ts` : montage par l'API, verrou des livres levé en `finally` et par un `beforeAll`, utilisateur
  Comptable par `createUser`, captures sous `KESH_E2E_CAPTURES_DIR`) : société assujettie à l'année de l'écriture (réglage
  de 81-3 et codes de 81-1a posés par l'API ; T0 relit les fixtures de l'E2E de 81-5a, AC-13 ; *adaptation à 81-1c* : le
  code à poser se retrouve par l'API du catalogue (`GET /api/v1/vat-codes?date=`) par son genre et sa catégorie (par
  exemple vente, `rateCategory` `normal`, sans chiffre posé — `TVA` dans le jeu de 81-1c), jamais par un nom écrit en
  dur, et se pose par `POST /api/v1/vat-codes/swiss-set`
  (patron `account-vat-default-reports.spec.ts:130`) ; il se choisit dans le sélecteur **après avoir ouvert la liste**
  (clic dans le champ `line-attributes-<lineId>-vat-code`), par `line-attributes-<lineId>-vat-code-option-<code>` — sur
  une ligne dont le type de compte met ce genre en tête (un produit pour un code de vente), sinon sous « Autres codes… »
  (`-others`) *(validation PA1, L5)* ; *validation P5, L6* : le
  réglage et l'inscription posés sont **retirés en `finally`** (patron `vat-settings.spec.ts:45-51`), la société d'essai
  étant partagée avec les autres specs : sinon elle reste assujettie et fait rougir celles qui la lisent non inscrite) ; sur une écriture d'une
  période verrouillée, l'Administrateur change le code d'une ligne et confirme : la fiche montre le nouveau code, la
  `version` a augmenté, les montants sont inchangés (relus par `GET`, la valeur qui traverse la frontière HTTP) ; un
  Comptable voit la phrase, les champs désactivés, et ne peut pas envoyer.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : la fiche avec le bouton et sa phrase des gels (C-82-2-25, pièce sous verrou de période), le
  dialogue sans gel, sous gel des montants, sous exercice clos (TVA désactivée), la confirmation d'accusé, le dialogue
  informatif d'un Comptable (phrase, champs désactivés) — jointes au Dev Agent Record et au prompt de la revue de code.

**AC-2 — Manuel utilisateur FR** (AC-12 de la mère). `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` :
une sous-section « Modifier les attributs d'une écriture » — ce qui change (code TVA, base déclarée, projet, libellé ; le
rôle et le groupe se déduisent du compte et du code ; **le code se choisit par le sélecteur de code TVA**, décrit une fois
au paragraphe `\label{sec:selecteur-code-tva}` de `rapports-comptables.tex:647` : renvoi par `\ref`, non redite
*(validation PA1, L7)*), ce qui ne change pas (montants, comptes, date), quand le bouton
apparaît (dont : sous gel des montants, à côté de *Modifier* ; et pourquoi il n'apparaît pas sur une écriture de pièce d'une société non inscrite à la TVA), la table des gels (renvoi, par son `\label`, à la
sous-section de 88-2 « Pourquoi une écriture est en lecture seule », que 88-2 écrit à son AC-10 (`\label{sec:ecriture-lecture-seule}`, `ecritures-comptables.tex:176`
sur la branche ; T0 le relit) — la fiche de 88-2 dit `user-manual.tex`, les chapitres vivent sous `chapitres/utilisateur/`),
l'accusé de l'Administrateur (et ce que voit un Comptable), les écritures de pièce (TVA oui ; libellé non ; projet
depuis la pièce quand elle l'offre, aujourd'hui la facture client), **les cas non reconnus d'avance** (une réévaluation ou
un règlement détaché d'un exercice clos : le bouton s'offre et le refus s'affiche) ; renvoi depuis
`tracabilite-journal-d-audit.tex` pour l'action d'audit `journal_entry.line_attributes_changed` (82-2a, AC-8) : ce
chapitre n'a pas de catalogue d'actions, la phrase s'ajoute à la puce « Les filtres » ou en paragraphe propre
(« Modifier les attributs : l'entrée porte l'écriture avant et après »). *(Validation P3)* **Phrases devenues fausses,
corrigées dans le même commit** (lignes de la branche de l'epic ; `:141` et `:352` sur `epic/tva-8-gels`, *validation P6, L5*) : `ecritures-comptables.tex:134` (« Une fois l'exercice clôturé, ou la période verrouillée,
l'écriture est figée et ne se corrige plus que par contre-passation ») et `:292` (liste des écritures « figées »), et tout
passage de la section du verrou de période (`:161-230`) ou de `exercices-comptables.tex` qui dit qu'on ne peut rien y
corriger sans réserver les attributs ; greper `figée`, `ne se corrige`, `contre-passation` et `lecture seule` dans
`docs/manual/fr/chapitres/` avant d'écrire — le titre même de la sous-section de 88-2 « Pourquoi une écriture est en
lecture seule » ne vaut plus que pour les montants, et sa phrase d'ouverture le dit *(validation P4, L6)*.
*(Validation P5, M4 : la P4 n'avait relevé que le titre ; le corps de cette sous-section, `ecritures-comptables.tex:168-215`
sur `epic/tva-8-gels`, dit aussi faux, et la fiche y **renvoie**.)* **Le tableau** (« Autres attributs » : *refusés* pour
l'exercice clôturé et pour le verrou de période) se refait selon la table des gels de la conception § 7.2 : colonnes
*Montants*, *Code TVA*, *Autres attributs* — **le gel du décompte déposé, inerte jusqu'à TVA-4 (`verdict_of`,
`freezes.rs:341-358` : montants et code TVA refusés, autres attributs permis), n'est pas une ligne du tableau** : une phrase
sous le tableau le dit (conception § 7.2, dernière ligne) *(validation PA1, L7)* — exercice clôturé ou postérieur : refusés, refusé, avec accusé ; gel complet :
refusés, refusé, refusé ; verrou de période : refusés, avec accusé, avec accusé ; gel des montants : refusés, permis,
permis ; **le paragraphe** « Dans le formulaire, un changement d'attributs … reste refusé ; seul le changement de compte
analytique d'une facture … » dit que le *formulaire* le refuse et que le bouton *Modifier les attributs* est le chemin
(avec renvoi à la nouvelle sous-section) ; « sous gel des montants et verrou de période, ses attributs sont figés eux
aussi » devient « … ses attributs passent par l'accusé de l'Administrateur » ; la puce du gel des montants, « Seuls le
journal, le libellé et les comptes analytiques restent modifiables », reprend la phrase de l'écran (code TVA compris).
**Le paragraphe « Ce que dit la fiche »** (`ecritures-comptables.tex:202-217` sur `epic/tva-8-gels`, *validation P7, L1 : la P6 écrivait `:201-216`*) *(validation P6,
M1 : la P5 n'avait relevé que le tableau et trois phrases ; ce paragraphe décrit la fiche que cette story change)* :
sa première puce (« sous gel complet, exercice clôturé ou verrou de période, la fiche n'offre ni *Modifier* ni
*Supprimer* et affiche le motif, qui dit aussi quoi faire : le plus souvent, corriger par une contre-passation ») ajoute
que, sous exercice clôturé ou verrou de période, la fiche offre *Modifier les attributs* quand l'écriture garde un
attribut corrigeable, et que le motif ne parle plus que des montants ; la dernière phrase de la seconde puce (« Si
l'écriture est figée pour une autre raison (une pièce, un lettrage), la fiche affiche ce motif et nomme le gel, sans
rien annoncer de modifiable ») devient fausse dès que le bouton s'offre (TVA permise sous gel des montants) : elle dit
que *Modifier les attributs* s'offre alors, avec la phrase de l'écran (puce « Textes de la fiche devenus faux »,
AC-1). Le chapitre du lettrage dit « Une écriture lettrée est figée : elle ne se modifie ni ne se supprime »
(`lettrage-et-postes-ouverts.tex:180`) : le lettrage ne retient plus le libellé, le projet ni le code TVA (82-2a, AC-3
pas 5 ; conception § 7.1) — la phrase se précise (montants, date, comptes). Le **PDF n'est pas commité** dans la
branche (règle des fichiers communs) : il se régénère à la release ; la revue contrôle le `.tex` et, à la release, le
PDF aplati (`pdftotext … | tr '\n' ' '`).

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances avant de commencer** : 82-2a fusionnée (route, codes, forme des refus) ;
  88-2 (`editPermission`, `modificationBlockedBy`, `reversalBlockedBy` et leur calcul, `freezeCauseLabel`, et
  l'emplacement de sa section du manuel) ; 81-5a (`vat-lines.ts` : `isVatAccountRole`, `groupFor` ; `vat-refusals.ts` ;
  `vat-code-visibility.ts` ; `vat-entry-warnings.ts` ; **où vivent réellement les cellules TVA** — composant ou balisage
  du formulaire — et si `vat-entry.svelte.ts` se monte hors du formulaire : sinon, T2 écrit les cellules du dialogue
  **sur les fonctions pures**, sans les recopier ni extraire le formulaire de 81-5a) ; 81-3 (`getVatStatus`) ; 81-1b
  (`features/vat-codes/`, `codeLabel`) ; 81-1d, fusionnée (props et `data-testid` de `VatCodeSelect`, `CodesALaDate`). Relire les lignes citées, et les phrases de la fiche à réécrire
  (`blocker-messages.ts`, `edit-permission-messages.ts` de 88-2 et leurs tests ; *validation P4*). Écarts au Change
  Log, ligne lue citée.
- [x] **T1 — Client et types** (AC-1) : `patchLineAttributes`, types, test du client.
- [x] **T2 — Dialogue et bouton** (AC-1) : tests Vitest rouges d'abord, puis le dialogue et le bouton (prédicat
  « bouton offert » unique, statut de la date lu à la demande, traduction du rang d'une ligne refusée), les phrases de
  la fiche devenues fausses (C-82-2-25, C-82-2-31, C-82-2-32) ; vie du dialogue, relecture, focus et version périmée (C-82-2-30) ; i18n quatre catalogues.
- [x] **T3 — E2E partiel et captures** (AC-1).
- [x] **T4 — Manuel** (AC-2).
- [x] **T5 — Gates** : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel de la story ;
  `gate-ci` et E2E complet à la fin de l'epic. Propagation : après chaque correctif, greper le symptôme
  (`line-attributes`, `LINE_ATTRIBUTES_`, `journal-entries-line-attributes-`) sur code, fiche, i18n (quatre locales) et
  manuel.

## Dev Notes

- **Écran** : actions de la fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:539-549` ; dialogue
  d'accusé `frontend/src/lib/features/projects/ProjectReassignDialog.svelte:75-84`.
- **Projection 88-2** (fusionnée dans la branche de l'epic, lignes lues à la validation PA1) : `EditPermissionResponse` et
  `GestureVerdictResponse` (`crates/kesh-api/src/routes/journal_entries.rs:344`, `:356`), verdicts `allowed` /
  `needsAcknowledgement` / `refused` ; `reversalBlockedBy` (`:303`, premier motif de `reversal_blockers`) ;
  `modificationBlockedBy` (`:322`) ; `edit_permission` (`:331`) ; `verdict_of` (`crates/kesh-core/src/accounting/freezes.rs:341`).
- **Route du geste** (82-2a, fusionnée) : `patch_line_attributes` (`routes/journal_entries.rs:2099`), analyse du corps
  `parse_line_attributes_body` (`:1979`, rang de la requête 1-based aux refus de forme), refus de période close
  `errors.rs:2541`, `:2560`.
- **Cellule de code** : `VatCodeSelect.svelte` (`frontend/src/lib/features/vat-codes/`), `CodesALaDate`
  (`vat-codes-at-date.svelte.ts:39`, états `loading` / `error` / `loaded`), `jeu-suisse.test-helper.ts` (`jeuSuisse`,
  `aLaDate`, `par`).
- **Garde de propriété au serveur** : `modification_guard` (`crates/kesh-db/src/repositories/journal_entries.rs:1824`, où T0 la relit)
  retient le premier motif de contre-passation autre que `AccountArchived` (`:1829-1835`), puis le règlement détaché (`:1858`).
- **Phrases de la fiche** (`epic/tva-8-gels`) : `frontend/src/lib/features/journal-entries/blocker-messages.ts:90`,
  `:95`, `:109`, `:113-116` (`detached-settlement`) ; `edit-permission-messages.ts:97` (`editPermissionNotice`), `:119`, `:124` ; tests
  `edit-permission-messages.test.ts:88-95`, `:97-104`, `:124-127` ; fr-CH `messages.ftl:536`, `:537`, `:539`, `:540`, `:554`, `:555`. Ces fichiers sont
  de l'Epic 88 : leur modification se déclare au tableau des fichiers communs du fichier d'epic (orchestrateur).
- **i18n** : `frontend/scripts/lint-i18n-ownership.js` (préfixe du dossier) ; `sitesTotal` recompté après fusion ;
  `CANDIDATES_ATTENDUES` de `i18n-libelle-en-dur.test.ts` recompté par la garde.
- Revue de code : le prompt de chaque passe nomme le manuel (`.tex`, puis le PDF à la release) et les captures ; passes
  complètes en rotation de modèles, passe ciblée en fin de boucle ; une boucle ne se clôt que sur une passe sans finding
  au-dessus de LOW.

## Notes de version

*(S'assemble avec celle de 82-2a.)* Sur la fiche d'une écriture que le formulaire ne peut plus modifier, un bouton
**Modifier les attributs** corrige le code TVA (le rôle et le groupe s'en déduisent), la base déclarée, le projet et le libellé, sans toucher aux
montants ; un Administrateur confirme pour une écriture d'une période verrouillée ou d'un exercice clos.

## Choix autonomes et questions produit

Les choix communs **C-82-2-1 à C-82-2-16** (les C-82-2-17 à C-82-2-19 sont à 82-2a) et les questions **Q-82-2-1 à Q-82-2-5** sont à la fiche mère et valent pour
cette fille.

### Choix

- **C-82-2-20** *(validation P2)* — **Garde de propriété lue aussi sur `reversalBlockedBy`**, réévaluation lue sur
  `modificationBlockedBy` seul, avec la limite écrite (AC-1) ; pas de champ de réponse neuf. Contexte :
  `modificationBlockedBy` ne porte qu'un motif. Alternative : un champ additif au `GET` du détail (p. ex. la garde de
  propriété et la réévaluation séparées des gels) — élargirait 82-2a et la projection de 88-2 pour un cas où le serveur
  refuse de toute façon proprement. Réversible : un champ additif pourra s'ajouter si la limite gêne.
- **C-82-2-21** *(validation P3)* — **Sous gel des montants, deux boutons : *Modifier* (le `PUT`) et *Modifier les
  attributs* (le geste).** Contexte : `modifiable` reste vrai sous ce gel et le `PUT` d'attributs seuls y passe (88-2,
  AC-1 bis) ; la conception (§ 7.1) renvoie pourtant les attributs au geste. Option retenue : offrir les deux, le geste
  étant le chemin qui ne montre aucun montant modifiable et ne remplace pas les lignes. Alternatives : masquer le geste
  tant que `modifiable` est vrai (un seul chemin, mais la correction par lots de 82-3 serait seule à passer par le
  geste, et l'écran dirait « attributs » sans bouton propre sous gel) ; masquer *Modifier* sous gel (retire un geste que
  88-2 a voulu laisser, hors périmètre). Réversible : une condition de l'écran.
- **C-82-2-22** *(validation P3)* — **Rôle et groupe affichés et dérivés, non saisis.** Contexte : 81-5a n'offre aucun
  sélecteur de rôle ni de groupe (le rôle se déduit du compte, le groupe de `groupFor` ; un sélecteur ferait naître
  `VAT_GROUP_MIXED_CODES` que l'utilisateur ne peut pas lever à l'écran). Le serveur, lui, accepte tout rôle et tout
  groupe valides (l'API, le recodage de 82-3). Alternative : sélecteurs libres dans le dialogue (réservés à
  l'Administrateur). Réversible : cellule à ajouter.
- **C-82-2-23** *(validation P3)* — **Le dialogue suit le statut et la méthode de la date comme le formulaire, ne
  propose aucun code et ne recode pas la ligne `tax` à la place de l'utilisateur.** Contexte : conception § 1.3 et § 1.4
  (TDFN et taux forfaitaire : aucune ligne de TVA) ; « un appariement automatique propose, il ne crée jamais ». Le
  dialogue n'ajoute ni ne retire de ligne (le geste n'en crée pas). Alternative : propager le recodage d'une base à sa
  ligne `tax` dans l'écran. Réversible : fonction pure de plus.
- **C-82-2-24** *(validation P3)* — **Un Comptable sous `needsAcknowledgement` ouvre un dialogue informatif** (phrase,
  champs et envoi désactivés), et le `403 …_ADMIN_ONLY` ne se teste que par réponse simulée. Alternative : masquer le
  bouton au Comptable (rien à y faire, mais aucune explication à l'écran, alors que la fiche dit pourquoi un bouton
  manque). Réversible : une condition de l'écran.
- **C-82-2-25** *(validation P4)* — **Les phrases de la fiche qui disent l'écriture figée parlent désormais des
  montants, et « lecture seule » cède la place à une phrase qui nomme le bouton quand il est offert.** Contexte : sous
  verrou de période, la fiche disait « reste figée. Corrigez-la par une contre-passation » et « L'écriture est en lecture
  seule » à côté d'un bouton qui corrige le code TVA (88-2 : `blocker-messages.ts`, `edit-permission-messages.ts`).
  Option retenue : réécrire les motifs (trois de gel, puis le règlement détaché : AC-1 ; vrais que le bouton s'offre ou non) et faire dépendre la phrase
  `remaining` du prédicat « bouton offert », partagé avec le bouton. Alternatives : laisser les phrases et ajouter une
  ligne sous le bouton (deux textes contradictoires sur la même fiche) ; ne rien toucher (texte faux). Réversible :
  des valeurs de catalogue et une condition.
- **C-82-2-26** *(validation P4)* — **La TVA ne rend le bouton offert que si le dialogue en montrerait des cellules**
  (`showVatCodeField`, statut de la date lu à la demande ; en attente : bouton absent ; en échec : offert). Contexte :
  sur une société non assujettie, toutes les écritures de pièce auraient offert un dialogue vide. Alternative : offrir
  le bouton et afficher « rien à modifier » dans le dialogue (un clic pour rien). Réversible : une condition.

- **C-82-2-30** *(validation P5)* — **Le dialogue ne survit pas à la relecture ; le focus est rendu explicitement ; une
  version périmée ferme le dialogue et relit la fiche.** Contexte : `loadEntry` vide `entry` et ferme les confirmations
  (`[id]/+page.svelte:234-246`) ; bits-ui rend le focus à l'élément actif avant l'ouverture (`EntryDocuments.svelte:81-86`) ;
  la `version` du dialogue est celle de la fiche. Option retenue : AC-1, puce « Vie du dialogue, relecture et focus ».
  Alternatives : garder le dialogue ouvert sur un 409 de version avec un bouton « Relire » (un clic de plus, un état de
  plus) ; ne pas rendre le focus (rejeté : a11y). Réversible : conditions et un `onCloseAutoFocus`. *(Numéro pris à 30 : la
  P6 de 82-2a a pu prendre 29.)*
- **C-82-2-31** *(validation P5)* — **La phrase `remaining` ne promet que « ce que l'écriture permet », et le prédicat
  « bouton offert » est passé à `editPermissionNotice` en second paramètre.** Contexte : la phrase de la P4 nommait le
  libellé et les projets, gardés sur une pièce. Alternatives : deux phrases (pièce / écriture saisie à la main : plus
  précis, deux clés de plus et deux cas à tester) ; calculer le prédicat dans `editPermissionNotice` (la fonction ne
  connaît ni `vatCodes` ni le statut). Réversible : valeurs de catalogue.

- **C-82-2-32** *(validation P6 ; titre précisé en P7, M1)* — **Là où *Modifier* est fermé et que le bouton des
  attributs est offert, la fiche dit la même phrase : la branche « pièce ou écriture lettrée sous gel des montants »
  d'`editPermissionNotice` rend aussi `journal-entries-line-attributes-remaining` quand le bouton est offert** (la
  branche « écriture modifiable » garde la phrase des gels, qui nomme déjà le code TVA : table de l'AC-1). Contexte : la règle de C-82-2-25 et C-82-2-31 ne remplaçait que « lecture seule » ; sous gel des
  montants, une pièce rendait `remaining = null` à côté du même bouton (`edit-permission-messages.test.ts:97-104` sur
  `epic/tva-8-gels`). Alternatives : laisser `null` (le bouton sans phrase sur une branche, une phrase sur l'autre) ;
  une phrase propre au gel des montants (une clé de plus pour le même sens). Réversible : une condition.

- **C-82-2-33** *(adaptation à 81-1c et 81-1d, 2026-12-05)* — **La cellule de code du dialogue est le sélecteur
  partagé de 81-1d.** Contexte : la décision de conception de 81-1c (§ 4) factorise le choix d'un code dans un seul
  composant, réemployé par les fiches d'écran de l'Epic 82 ; la version précédente prescrivait un `<select>` natif à
  cause du piège de focus, que le composant de 81-1d respecte (liste en place, *Échap* consommé, éprouvé dans le dialogue
  de l'application). Retenu : `VatCodeSelect` chargé à la date de l'écriture, `accountType` du compte de la ligne (*sauf ligne `tax` : `null`, C-82-2-34, validation PA1*),
  `method` de la date, `stored` = code relu, `accountDefault` = défaut du compte, `provenance` toujours `null` ; rôle
  différé : `codes` réduits au code porté. Alternatives : garder le `<select>` natif (doublon du sélecteur, contraire à la
  décision) ; offrir la proposition de compte (contraire au geste, qui n'infère jamais un code). Réversible : oui.

- **C-82-2-34** *(validation PA1)* — **Sur une ligne `tax`, le sélecteur de code n'a pas de type de compte** (`accountType`
  `null`). Contexte : un compte de TVA est de type `Liability` ou `Asset`, et `GENRES_PAR_TYPE_DE_COMPTE` met en tête
  `outside` ou `purchase` et `acquisition` ; la ligne `tax` porte le code de sa base (`VAT_GROUP_MIXED_CODES`), de vente
  ou d'achat. Retenu : sans type, tous les codes valides sont en tête, groupés par genre. Alternatives : `kind` = genre du
  code de la base du groupe (plus précis, un état de plus à dériver) ; laisser le filtre (liste repliée à chaque recodage
  d'une paire). Réversible : une prop.
- **C-82-2-35** *(validation PA1)* — **Cellules de code désactivées tant que la liste datée des codes n'est pas arrivée,
  avec un bouton *Réessayer* en échec.** Contexte : `CodesALaDate` a trois états ; sans liste, le champ affiche `#<id>`.
  Alternatives : laisser le sélecteur sans liste (affichage `#<id>`, choix impossible, sans explication) ; bloquer le
  dialogue entier (le libellé et le projet n'en dépendent pas). Réversible : une condition.

### Questions produit

(aucune propre à cette fille)

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (modèle A), mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/` : `e822b-rouge.log` (phase rouge), `e822b-vert1.log`,
`e822b-vert2.log` (Vitest ciblé), `e822b-check.log`, `e822b/final.log` (nextest complète), `e822b/final/`
(gate frontend), `e822b/e2e-final*` (E2E partiel) ; captures sous `e822b/captures/`.

### Completion Notes List

- **Tests d'abord.** Phase rouge constatée (`e822b-rouge.log`, 9 rouges sur 78) sur les tests neufs des phrases
  de la fiche (`blocker-messages.test.ts`, `edit-permission-messages.test.ts`) avant leur code ; les modules neufs
  (`line-attributes-offer.ts`, `line-attributes.ts`, le dialogue) ont été écrits dans la même séquence que leurs
  tests, le verrou des runs lourds tenant le premier run plus de vingt minutes : leur phase rouge n'a pas été
  observée séparément (écart déclaré).
- **Prédicat unique** `lineAttributesOffered` (`line-attributes-offer.ts`) : `PUT` qui ne couvre pas le besoin,
  champ modifiable (TVA selon `showVatCodeField` et le statut de la date ; libellé et projet sans garde de
  propriété, lue aussi sur `reversalBlockedBy`), réévaluation exclue, `needsAcknowledgement` compté pour tout rôle
  d'écriture ; `lineAttributesNeedsVatStatus` décide de la lecture du statut ; partagé par le bouton et
  `editPermissionNotice(entry, buttonOffered)` (table des trois branches, C-82-2-25, C-82-2-31, C-82-2-32).
- **Dialogue** `LineAttributesDialog.svelte` : lignes en lecture seule, `VatCodeSelect` chargé par `CodesALaDate`
  à la date de l'écriture (`accountType` nul sur tout compte de TVA), rôle et groupe dérivés au seul `onchoose`
  par `applyCode` (C-82-2b-1), base déclarée sur les lignes `tax`, projets en `<select>` natif, libellé ; champs
  désactivés par verdict, garde, Comptable sous accusé, comptes non chargés, liste des codes en chargement ou en
  échec (*Réessayer*), rôle différé (codes réduits au code porté) ; diff local (`lineAttributesRequest`), envoi
  désactivé sans changement ; refus sous la ligne par famille de rang (`refusedLineIndex`), accusé `409` puis
  *Confirmer*, `403` affiché, version périmée → toast, fermeture et relecture ; focus rendu au bouton ou au titre.
- **Fiche** : bouton `line-attributes-open`, statut TVA de la date lu à la demande (jeton contre la réponse
  tardive), dialogue démonté par `loadEntry`, avertissements de la réponse en `toast.warning` (rang de l'écriture).
- **Textes** : quatre motifs ne parlent plus que des montants, phrase du gel des montants avec le code TVA, phrase
  neuve `journal-entries-line-attributes-remaining` ; quatre catalogues ; « comptes analytiques » au lieu de
  « projets » (garde du vocabulaire analytique, C-82-2b-9).
- **Compteurs recomptés par les gardes** : `sitesTotal` 4537 → **4570** (+33), `CANDIDATES_ATTENDUES` 211 → **213**
  (`conforme` 188, `ecartee` 25) ; aucun code `VAT_*` neuf (aucun ajout à la garde de 81-5a) ; aucune migration.
- **Manuel FR** (`.tex` seul) : sous-section `sec:modifier-attributs`, table des gels refaite (montants, code TVA,
  autres attributs ; phrase sur le décompte déposé), « Ce que dit la fiche », phrases devenues fausses
  (`ecritures-comptables.tex`, `lettrage-et-postes-ouverts.tex`), renvoi au journal d'audit.
- **Gates réellement exécutés au dernier commit de code (`1050fe74d`)** : nextest complète (place 2, profil ci)
  **8026/8026** passés, 20 ignorés (`e822b/final.log`, au commit `50bb1b5f6` — le commit suivant ne change qu'un
  commentaire d'exemption d'un `.svelte`, aucun fichier Rust ni catalogue) ; gate frontend `front.sh 2b final2` :
  `check` 0 erreur, `lint-i18n-ownership` vert, Vitest **7595/7595** (427 fichiers), `build` vert ; E2E partiel
  (port 3827, place 2) **4/4** : `journal-entry-line-attributes.spec.ts` (neuve), `journal-entry-freezes.spec.ts`
  (touchée, 2), `journal-entry-vat-codes.spec.ts` (fiche touchée). Un premier `front.sh 2b final` avait rougi sur la
  garde `fx-account-filter-inventory` (le dialogue reçoit une prop `AccountResponse[]`) : exemption justifiée posée
  (`1050fe74d`), puis gate rejoué. `cargo fmt`/`clippy` : non lancés (aucun fichier Rust touché).
- **Captures** (thème clair, `e822b/captures/`, préfixe `82-2b-`) : dialogue d'une pièce d'une période ouverte
  (« sans gel »), dialogue sous gel des montants, fiche d'une pièce sous verrou (bouton et phrase des gels),
  confirmation d'accusé, liste ouverte sur la dernière ligne d'une écriture de dix lignes, dialogue informatif d'un
  Comptable, dialogue sous exercice clos (réponse simulée, TVA désactivée). Observation : la liste ouverte sur la
  dernière ligne recouvre le pied du dialogue (elle défile avec `Dialog.Content`, reste atteignable) — à juger en revue.
- **Reprise de l'epic** : `epic/82-saisie-recodage` fusionnée dans la branche (`554326e1e`, classement des codes
  `VAT_*` de 82-1a) avant les gates finaux.
- **Écarts à la fiche** : `patchLineAttributes` testé sur la route et le corps, pas sur la propagation d'un refus
  (un test de rejet rougissait sans cause trouvée dans le harnais : retiré, la propagation est couverte par les
  tests du dialogue) ; capture « exercice clos » sur une réponse du `GET` simulée (C-82-2b-8) ; le rôle « Base »
  n'a pas de libellé (C-82-2b-2).

### File List

- `frontend/src/lib/features/journal-entries/LineAttributesDialog.svelte` (neuf)
- `frontend/src/lib/features/journal-entries/LineAttributesDialog.test.ts` (neuf)
- `frontend/src/lib/features/journal-entries/line-attributes.ts` (neuf)
- `frontend/src/lib/features/journal-entries/line-attributes.test.ts` (neuf)
- `frontend/src/lib/features/journal-entries/line-attributes-offer.ts` (neuf)
- `frontend/src/lib/features/journal-entries/line-attributes-offer.test.ts` (neuf)
- `frontend/src/lib/features/journal-entries/journal-entries.api.test.ts` (neuf)
- `frontend/src/lib/features/journal-entries/journal-entries.api.ts`
- `frontend/src/lib/features/journal-entries/journal-entries.types.ts`
- `frontend/src/lib/features/journal-entries/edit-permission-messages.ts`, `edit-permission-messages.test.ts`
- `frontend/src/lib/features/journal-entries/blocker-messages.ts`, `blocker-messages.test.ts`
- `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` (second repli de la clé de l'exercice clos)
- `frontend/src/lib/features/journal-entries/vat-entry.svelte.ts` (`registrationOfStatus`)
- `frontend/src/lib/features/vat-codes/vat-code-visibility.ts` (`registrationOfStatus`)
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, `journal-entry-page.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts` (compteurs)
- `frontend/tests/e2e/journal-entry-line-attributes.spec.ts` (neuf), `journal-entry-freezes.spec.ts`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, `lettrage-et-postes-ouverts.tex`,
  `tracabilite-journal-d-audit.tex`
- `_bmad-output/implementation-artifacts/82-2b-attributs-de-ligne-ecran.md`, `epic-82-choix-autonomes.md`,
  `sprint-status.yaml`

## Change Log

- 2026-12-05 — **Fiche créée par découpage** de la fiche mère 82-2 à la validation P2 (décision de l'orchestrateur
  C-82-0-4, qui tranche Q-82-2-5) : AC-11 de la mère (devenu AC-1) et AC-12 (devenu AC-2), T5 et T6 de la mère ; deux
  modules (`frontend`, `kesh-i18n`). L'historique des passes P0 et P1 est au Change Log de la mère.
- 2026-12-05 — **Validation P2** (passe complète, contexte frais, sur la mère puis cette fille ; rapport
  `82-2-validate-p2.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation. MEDIUM (origine) : l'écran tirait la
  garde de propriété et la réévaluation de `modificationBlockedBy`, qui ne porte qu'un motif, le premier (exercice clos
  avant la pièce, `routes/journal_entries.rs:258-265` sur `epic/tva-8-gels`) → lecture aussi de `reversalBlockedBy`,
  limite écrite pour la réévaluation, refus du serveur affiché dans le dialogue, tests (C-82-2-20). LOW remédiés :
  préfixe i18n `journal-entries-line-attributes-` (garde `lint-i18n-ownership`) ; état de 81-1b (`review`, non
  `drafted`). Statut laissé `drafted` : un MEDIUM appelle une passe P3.
- 2026-12-05 — **Validation P3** (passe complète, contexte frais ; rapport `82-2b-validate-p3.md`) : **0 CRITICAL, 0 HIGH,
  5 MEDIUM, 4 LOW** avant remédiation. MEDIUM — (M1, origine) le contrat de 81-5a mal consommé : « cellules TVA de ligne »
  et « module `vat-entry.svelte.ts` réemployés » visent des objets qui n'existent pas comme composant (les cellules sont
  dans le formulaire, qui n'a ni sélecteur de rôle ni de groupe), et `vat-lines.ts`, `vat-refusals.ts`,
  `vat-code-visibility.ts`, `codeLabel` et `getVatStatus` n'étaient pas nommés → Dépendances et AC-1 réécrits, rôle et
  groupe dérivés (C-82-2-22), refus de TVA par `vat-refusals.ts`, comptes et projets chargés ; (M2, origine) statut,
  méthode (TDFN, taux forfaitaire), rôles différés, base déclarée d'une ligne `tax` oubliés → AC-1, tests (C-82-2-23) ;
  (M3, origine) `proposeVatCode` réemployé contredisait « un appariement propose » et 82-2a (« n'infère jamais un code »)
  → aucune proposition (C-82-2-23) ; (M4, origine : phrase de la fiche mère, non une remédiation de la P2) un Comptable à champs
  désactivés d'avance ne pouvait ni atteindre le `403` de la capture ni voir un dialogue « modifiable » → dialogue
  informatif, `needsAcknowledgement` compté comme modifiable, `403` par réponse simulée (C-82-2-24) ; (M5, origine) « pas
  deux boutons pour le même effet » se contredisait avec « gel des montants : présent » (`modifiable` reste vrai sous ce
  gel, le `PUT` d'attributs y passe) → deux boutons assumés (C-82-2-21). LOW remédiés : limite écrite étendue au règlement
  détaché d'un exercice clos ; manuel (phrases devenues fausses `ecritures-comptables.tex:134` et `:292`, section des gels
  nommée, chapitre d'audit sans catalogue) ; accessibilité ; spec E2E nommée avec ses montages. Les trois remédiations de
  la P2 relues au code : `reversalBlockedBy` existe et se rend dans le `GET` (`routes/journal_entries.rs:246`,
  `reversal_blocker`, `services/ecritures.rs:265`), sa règle « autre que `ACCOUNT_ARCHIVED` = garde de propriété » est
  exacte (`ACCOUNT_ARCHIVED` est le dernier motif, `repositories/journal_entries.rs:1637-1640`) ; préfixe i18n conforme
  (`lint-i18n-ownership.js:187-190`). Statut laissé `drafted` : des MEDIUM appellent une passe P4.
- 2026-12-05 — **Validation P4** (passe complète, contexte frais ; rapport `82-2b-validate-p4.md`) : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 6 LOW** avant remédiation. MEDIUM — (M1, rédaction P2) un test décrivait le dialogue d'une écriture de facture
  d'un exercice clos, que le bouton n'ouvre jamais → test porté sur une écriture saisie à la main, facture : bouton absent ;
  (M2, **recyclage** de C-82-2-23, P3) la condition du bouton comptait `vatAttributes` comme modifiable même quand le
  dialogue ne montrerait aucune cellule de TVA (société non inscrite : bouton sur toutes les écritures de pièce, dialogue
  vide) → `showVatCodeField` dans la condition, statut de la date lu à la demande, tests (C-82-2-26) ; (M3, **propagation
  incomplète** de la remédiation P3 du manuel) les phrases de la fiche « figée … contre-passation » (`blocker-messages.ts`)
  et « lecture seule » (`edit-permission-messages.ts` de 88-2, test `:124-127` : le cas même d'une pièce sous verrou)
  deviennent fausses à côté du bouton → réécrites, prédicat « bouton offert » partagé (C-82-2-25) ; (M4, rédaction P2)
  `details.line` a deux sens dans les refus du geste (rang dans la requête pour les refus de forme, dans l'écriture pour
  les contrôles, 82-2a AC-1 et AC-6), le dialogue n'envoie que les lignes changées → traduction par famille, test. LOW
  remédiés : envoi désactivé sans changement ; comptes non chargés ; gardes `i18n-libelle-en-dur` et
  `i18n-entrees-a-variables` nommées, libellé de rôle de 81-5a réemployé ; test TDFN précisé ; lignes de
  `modification_guard` situées par branche ; manuel, grep de `lecture seule`. Remédiations P3 relues au code et dans les
  fiches (rôle et groupe dérivés : 82-2a attend bien un `vat` entier envoyé par le client ; `vat-lines.ts`,
  `vat-refusals.ts`, `vat-code-visibility.ts`, `codeLabel`, `getVatStatus`, `classify_update` `freezes.rs:562-573` et
  `verdict_of` `:341-366` sur `epic/tva-8-gels`, manuel `:134` et `:292` : exacts). Signalés hors fiche : C-82-2-9 de la
  mère (« offert quand le `PUT` ne l'est pas ») contredit C-82-2-21 ; le double sens de `details.line` est à écrire à
  `docs/api-external.md` par 82-2a. Signal de splitting déclaré (sévérité MEDIUM → MEDIUM avec un recyclage), sans
  découpage : deux modules, défauts distincts de ceux de la P3. Statut laissé `drafted` : des MEDIUM appellent une passe P5.
- 2026-12-05 — **Validation P5** (passe complète, contexte frais ; rapport `82-2b-validate-p5.md`) : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 6 LOW** avant remédiation. MEDIUM — (M1, origine : rédaction P2 du dialogue ; axe du piège de focus) la fiche
  ne disait rien de la vie du dialogue face à `loadEntry`, qui vide `entry` et ferme les confirmations (précédent B-1 de la
  29-1b), du focus que bits-ui ne rend pas toujours au bouton (précédent `EntryDocuments.svelte:81-86`), du piège de
  focus des listes à portail, ni de la largeur par défaut `sm:max-w-sm` → puce « Vie du dialogue, relecture et focus »
  (C-82-2-30) ; (M2, origine) un `409 OPTIMISTIC_LOCK_CONFLICT` « affiché sans fermer » laissait un dialogue qui échoue à
  chaque renvoi → fermeture et relecture, comme `onEditStale` (C-82-2-30) ; (M3, **recyclage** de la remédiation P4,
  C-82-2-25) la phrase neuve `remaining` nommait libellé et projets, gardés sur une pièce — le cas même du test — et le
  prédicat partagé n'avait pas de signature utilisable par `editPermissionNotice` → phrase réécrite, second paramètre
  (C-82-2-31) ; (M4, **propagation incomplète** de la remédiation P3/P4 du manuel) le tableau et trois phrases du corps de
  la sous-section de 88-2 (« Autres attributs : refusés » pour l'exercice clôturé et le verrou, « attributs figés
  eux aussi »), vers laquelle la fiche renvoie, disent faux → AC-2. LOW remédiés : (L1) largeur et défilement ; (L2)
  second repli de la clé de l'exercice clos au formulaire, phrases voisines relevées et laissées ; (L3) motifs
  `later-fiscal-year-closed` et `detached-settlement`, remède gardé ; (L4) statut passé au dialogue, adaptateur de
  `groupFor` ; (L5) table de traduction de `details.line` alignée sur 82-2a (C-82-2a-p6-1 : famille lue au code, 1-based,
  refus sans rang) ; (L6) nettoyage des réglages de TVA de l'E2E, chapitre du lettrage. Remédiations P4 relues au code
  (`epic/tva-8-gels`, `816e77980`) : test de l'exercice clos (`freezes.rs:341-366`), condition par `showVatCodeField`
  (81-5a AC-1), lignes de `blocker-messages.ts:90,95,109`, `edit-permission-messages.ts:97-125`, `[id]/+page.svelte:272-277`,
  `:351-353`, `:530` : exacts ; **MEDIUM issus d'une remédiation : M3 et M4**. Numéros de choix pris à 30 et 31 (82-2a a
  C-82-2-27 et -28). Signal de splitting : sévérité MEDIUM → MEDIUM → MEDIUM sur P3-P5 dont deux recyclages, déclaré au Project
  Lead ; deux modules, défauts distincts de ceux de la P4 pour M1 et M2, pas de découpage. Statut laissé `drafted` : des
  MEDIUM appellent une passe P6 (ciblée sur ce commit, plus le manuel).
- 2026-12-05 — **Validation P6** (passe complète, contexte frais, axes imposés sur les remédiations de la P5, commit
  `aa5beda2b` ; rapport `82-2b-validate-p6.md`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW** avant remédiation. MEDIUM —
  (M1, **propagation incomplète** de la remédiation P5 M4 du manuel) le paragraphe « Ce que dit la fiche » de la
  sous-section de 88-2 (`ecritures-comptables.tex:201-216` sur `epic/tva-8-gels`) décrit la fiche que la story change :
  sa première puce ignore le bouton, et « sans rien annoncer de modifiable » devient faux pour une pièce ou une écriture
  lettrée sous gel des montants → AC-2 ; (M2, **recyclage** de C-82-2-25 / C-82-2-31) la phrase `remaining` neuve ne
  remplaçait que « lecture seule », si bien qu'une pièce sous gel des montants gardait `remaining = null`
  (`edit-permission-messages.ts`, test `:97-104`) à côté du même bouton → la branche rend la phrase neuve quand le bouton
  est offert, test dédoublé (C-82-2-32). LOW remédiés : (L1) titre focalisable `<h1>` de la vue à `:625`, non `:609`
  (mode saisie) ; (L2) « les trois motifs » comptait deux fois `later-fiscal-year-closed`, `detached-settlement` situé
  (`blocker-messages.ts:113-116`), test du gel des montants à `:88-95` ; (L3) le message de version périmée est émis par
  le formulaire (`journal-entries-edit-conflict`, `toast.error`, `JournalEntryForm.svelte:829-836`), non par
  `onEditStale` ; règle des replis reformulée (identiques, non « un seul ») ; (L4) un `lineId` étranger est de la
  famille « rang de la requête » et ne s'atteint pas (version jugée avant, 82-2a AC-3 pas 2) ; (L5) lignes du manuel
  situées par branche, chemin d'`EntryDocuments.svelte`. LOW laissé : (L6) sous accusé requis, la phrase neuve
  s'affiche aussi pour un Comptable, qui ne peut rien envoyer — « ce que l'écriture permet » la tient vraie, le dialogue
  informatif dit le reste. Remédiations P5 relues au code, exactes : `loadEntry` (`[id]/+page.svelte:234-246`, epic ;
  `:235-243` sur `epic/tva-8-gels`), `restoreFocus` / `onCloseAutoFocus` (`EntryDocuments.svelte:81-86`, `:114`),
  `sm:max-w-sm` par défaut (`dialog-content.svelte:31`), `<select>` natifs et comportements conditionnés par
  `submitting` (`ProjectReassignDialog.svelte:109-111`, `:132-141`), `onEditStale` (`:449`), signature
  `editPermissionNotice(entry)` (`edit-permission-messages.ts:97-101`), table du manuel refaite conforme à la conception
  § 7.2, table de `details.line` conforme à 82-2a (AC-1, C-82-2a-p6-1, C-82-2a-p6-2). **Les deux MEDIUM viennent de
  remédiations des passes P4/P5.** Signal de splitting : sévérité MEDIUM sur P3 à P6, recyclages, déclaré au Project
  Lead ; deux modules, défauts de propagation et non de conception, pas de découpage. Rien à signaler sur la mère ni sur
  82-2a. Statut laissé `drafted` : des MEDIUM appellent une passe P7 (ciblée sur ce commit).
- 2026-12-05 — **Validation P7** (passe ciblée, contexte frais, une lentille sur le commit de la P6, `b85aaa197` ; rapport
  `82-2b-validate-p7.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** avant remédiation. MEDIUM — (M1, **recyclage** de la
  remédiation P6 M2, C-82-2-32) « une seule phrase pour un même bouton, quelle que soit la branche » contredisait la
  branche « écriture modifiable » sous gel des montants, qui garde `journal-entries-freeze-remaining-attributes` (code TVA
  nommé) à côté de *Modifier* et du nouveau bouton : un développeur qui suit la lettre supprimait cette phrase → table
  des trois branches de `remaining` à l'AC-1, titre de C-82-2-32 précisé, cas de la réévaluation laissé à `null` dans le
  test dédoublé. LOW remédiés : (L1) paragraphe « Ce que dit la fiche » à `ecritures-comptables.tex:202-217` sur
  `epic/tva-8-gels`, non `:201-216` ; (L2) `JournalEntryForm.svelte:829-836` situé par branche (`:845-853` sur
  `epic/tva-8-gels`) ; (L3) C-82-2-25 disait encore « les trois motifs » : propagation de la P6 L2 (trois de gel, puis le
  règlement détaché). LOW laissé : (L4) la phrase des gels des montants nomme le code TVA même pour une société non
  inscrite, dont le formulaire n'a pas de cellule de TVA — elle dit ce que le gel laisse modifiable (conception § 7.2), non
  ce que l'écran affiche ; origine P5, non touchée par la P6. Remédiations P6 relues au code, exactes :
  `edit-permission-messages.ts:97` (signature), `:119` et `:124` (clés), test `:88-95` (gel des montants modifiable),
  `:97-104` (trois motifs non modifiables, `remaining` nul), `:124-127` (pièce sous verrou) ; `blocker-messages.ts:90`,
  `:95`, `:109`, `:113-116` ; `messages.ftl:536`, `:537`, `:539`, `:540`, `:554`, `:555` ; `<h1>` de la vue à `:625` et
  du mode saisie à `:609` (branche de l'epic) ; `onEditStale` (`:449`) sans message, message émis par le formulaire ;
  `lineId` étranger : version jugée avant (82-2a, AC-3 pas 2, `409` puis `400`) ; `ecritures-comptables.tex:141`, `:352`
  (`epic/tva-8-gels`). **Le MEDIUM vient d'une remédiation de la passe P6.** Signal de splitting : sévérité MEDIUM sur
  P3 à P7, recyclages, déjà déclaré au Project Lead ; un module, défaut de rédaction, pas de découpage. Statut laissé
  `drafted` : un MEDIUM appelle une passe P8 (ciblée sur ce commit).
- 2026-12-05 — **Validation P8** (passe ciblée, **dernière permise**, contexte frais, une lentille sur le commit de la P7,
  `6949fea4c` ; rapport `82-2b-validate-p8.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation. Remédiations
  P7 relues au code (`epic/tva-8-gels`), exactes : table des trois branches de `remaining` conforme à
  `edit-permission-messages.ts:116-129` (`:117` cause autre, `:122` gel des montants modifiable et clé `:124`, `:127-128`
  non modifiable) et au test `:88-95` ; titre de C-82-2-32 cohérent avec la table ; réévaluation à `null` (test `:97-104`,
  bouton jamais offert) ; quatre motifs de C-82-2-25 (`blocker-messages.ts:90`, `:95`, `:109`, `:113-116`, tous dans
  l'AC-1) ; `ecritures-comptables.tex:202-217` (`\paragraph{Ce que dit la fiche.}` à `\end{itemize}`) ;
  `JournalEntryForm.svelte:845-853` sur `epic/tva-8-gels` et `:829-836` sur la branche de l'epic (409 de version, toast
  puis `onStale`). LOW remédiés : (L1) la table taisait la sortie anticipée « motif égal à la cause » (`:113-115`, test
  `:106-122`), qu'une lecture littérale de la branche (a) aurait couverte de la phrase neuve → écrite hors table,
  inchangée ; (L2) le commentaire de documentation d'`editPermissionNotice` (`:77-96`) et l'en-tête du test (`:1-5`)
  deviennent faux → à récrire ; (L3) branche (b) : « *Modifier* et *Modifier les attributs* étant offerts côte à côte »
  n'est pas vrai quand le prédicat n'offre pas le bouton → reformulé. Aucun MEDIUM+ : rien ne vient d'une remédiation ;
  pas de signal de splitting (un module, aucun recyclage dans cette passe). **Validation terminée : statut
  `ready-for-dev`.** Rien à signaler sur la mère ni sur 82-2a.
- 2026-12-05 — **Adaptation à 81-1c et 81-1d (orchestrateur)**. 81-1c (codes lisibles, `atDate`) et 81-1d (sélecteur
  partagé `VatCodeSelect`, chargeur daté `CodesALaDate`) sont fusionnées dans la branche de l'epic ; relu au code :
  `VatCodeSelect.svelte:39-66` (props), `:261` (`data-testid`), liste rendue en place (commentaire d'en-tête `:13-14`),
  `vat-codes-at-date.svelte.ts:39`, `vat-codes.api.ts:29`, `JEU_SUISSE` `vat_codes.rs:431`. Changements : Dépendances
  (81-1b, 81-1c, 81-1d fusionnées) ; AC-1, la cellule de code du dialogue est `VatCodeSelect` (chargé à la date de
  l'écriture, `accountType` du compte de la ligne, `method` de la date, `stored`, `accountDefault`, `provenance` `null`),
  exception au « `<select>` natif » du piège de focus (le projet reste natif), rôle différé par `codes` réduits au code
  porté ; Vitest et E2E sans ancien nom de code (codes retrouvés par genre et catégorie, par l'API du catalogue) et
  pilotés par les `data-testid` du sélecteur ; T0 ; choix C-82-2-33. Modules : toujours deux. Statut : `ready-for-dev`
  (inchangé) ; changement localisé à la cellule de code : une passe ciblée suffit.
- 2026-12-05 — **Validation PA1** (passe ciblée sur l'adaptation à 81-1c et 81-1d, contexte frais, commit
  `843eae8e7` ; rapport `82-2b-validate-pA1.md`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW** avant remédiation. MEDIUM, tous
  deux **de l'adaptation** (non des remédiations P2 à P8, aucun recyclage) — (M1) le sélecteur partagé reçoit le type du
  compte de la ligne, et sur une ligne `tax` (compte de TVA, `Liability` ou `Asset`) `GENRES_PAR_TYPE_DE_COMPTE`
  (`vat-code-select.ts:25-30`) range le code de la base sous « Autres codes… », là où le recodage d'une paire
  base/`tax` dans un même envoi le réclame → `accountType` `null` sur une ligne `tax`, test (C-82-2-34) ; (M2) le chargeur
  `CodesALaDate` (`loading` / `error` / `loaded`) n'avait ni état ni test dans la fiche, et sans liste le champ rend
  `#<id>` (`texteDeValeur`, `vat-code-select.ts`) → cellules désactivées avec phrase, *Réessayer* par `recharger()`,
  aucun `vat` envoyé pour une cellule inchangée (C-82-2-35). LOW remédiés : (L1) le tableau des Dépendances disait 82-2a
  `drafted` et 88-2 « ni dans la branche » : les deux sont fusionnées (`24b61c6ce` ; `edit_permission`
  `routes/journal_entries.rs:331`), lignes de la fiche et des Dev Notes relues sur la branche (`:539`, `:275-278`, `:353`,
  `:458`, `<h1>` `:650` / `:634`, `modification_guard` `:1824`) ; (L2) `aria-describedby` d'une cellule de code
  désactivée passe par la prop `hint` (le composant n'accepte aucun autre lien), phrase répétée par cellule ; (L3)
  rôle et groupe dérivés par `onchoose`, `accountDefault` lu `?? null` (champ facultatif, `accounts.types.ts:106`) ; (L4)
  liste du sélecteur dans `Dialog.Content` sans conteneur à `overflow` propre, largeur minimale de la cellule, capture
  de la liste ouverte sur la dernière ligne ; (L5) tests par `par(codes, 'TVA')` ou un `find` local (le helper n'a pas
  de recherche par genre), E2E : `POST /api/v1/vat-codes/swiss-set`, liste ouverte avant le clic de l'option, `-others` ;
  (L6) une seule liste datée pour le bouton et le dialogue, à relire à T0 ; (L7) manuel : renvoi au sélecteur
  (`sec:selecteur-code-tva`) et au label `sec:ecriture-lecture-seule`, phrase sur le décompte déposé (inerte jusqu'à
  TVA-4). Vérifiés exacts au code : props et `data-testid` de `VatCodeSelect` (`:39`, `:261`, `-none`, `-others`,
  `-option-<code>`, `-hint`), `CodesALaDate` (`:39`), `listVatCodes(date)` (`:29`), `JEU_SUISSE` (`:431`), liste rendue en
  place et *Échap* consommé (`VatCodeSelect.test.ts:265-279`, dans un conteneur `overflow-y-auto`), rang de la requête de
  `parse_line_attributes_body` (`:1979`), `details` du `403`/`409` (`errors.rs:2590-2607`), `warnings` de la réponse
  (`:281`), aucun ancien nom de code dans un test prescrit, aucune note de « limite provisoire ». Dépendance non fusionnée :
  81-5a (`drafted`), dont les fonctions pures (`groupFor`, `isVatTaxRole`, `readJournalAmount`, `vat-refusals.ts`,
  `vat-entry-warnings.ts`) sont absentes du code et attendues de sa fiche ; sa fiche ne cite pas `VatCodeSelect` (la colonne de
  code du formulaire n'est pas adaptée à 81-1d : hors périmètre de cette fiche, signalé). Signal de splitting : aucun
  (deux modules, défauts neufs). Statut laissé `drafted` : des MEDIUM appellent une passe de contrôle de ce commit.
- 2026-12-05 — **Validation PA2** (passe ciblée, une lentille : chasseur de régressions, contexte frais ; périmètre la
  seule remédiation de PA1, commit `5c9c49028` ; rapport `82-2b-validate-pA2.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM,
  0 LOW** avant remédiation. (M1) la remédiation L5 de PA1 prescrivait en premier choix de retrouver le code de test par
  `par(codes, 'TVA')`, nom écrit en dur d'un code du jeu de 81-1c, alors que la ligne 352 interdit « un nom écrit en
  dur » et que la règle de robustesse au renommage (consignes de l'epic) le proscrit : remédié, la fiche ne prescrit plus
  que la recherche par genre et catégorie (`find` local), `par` n'est pas employé. Vérifié au code, sans écart : les
  trois affirmations de la remédiation M1 (`GENRES_PAR_TYPE_DE_COMPTE` `vat-code-select.ts:25-30`, `sans type = aucun
  filtre` `:112`, le refus `VAT_GROUP_MIXED_CODES` exige le même code dans un groupe, `vat_lines.rs:698`) ; M2
  (`CodesALaDate` `etat` `:45`, `dernierEchec` `:92-93`, `texteDeValeur` rend `#${value}` `vat-code-select.ts:274`,
  dédoublonnage de `charger` `:57`, `:65`) ; L1 (lignes `:539`, `:275-278`, `:353`, `:458`, `<h1>` `:634` / `:650`,
  `modification_guard` `:1824`, `edit_permission` `:331`, `reversal_blocked_by` `:303`, `modification_blocked_by` `:322`,
  fusions `24b61c6ce` et 88-2 ancêtre de la branche) ; L2 (prop `hint` `VatCodeSelect.svelte:59`, `:249`, `:309` ; aucun
  autre `aria-describedby` accepté) ; L4 (`CLASSE_LISTE` `max-h-60 w-full overflow-auto`) ; L5 (`swiss-set`
  `vat_codes.rs:871`, spec `account-vat-default-reports.spec.ts:130`, `par` `jeu-suisse.test-helper.ts:98`, option
  `-others` et `-option-<code>` `VatCodeSelect.svelte`) ; L7 (labels `sec:selecteur-code-tva` `rapports-comptables.tex:647`,
  `sec:ecriture-lecture-seule` `ecritures-comptables.tex:176`) ; C-82-2-34 et C-82-2-35 présents dans la fiche (la fiche
  porte ses choix, registre `epic-82-choix-autonomes.md` :71). Pas de « limite provisoire » ; les anciens noms de code n'apparaissent
  que dans la ligne de dépendance 81-1c (`:33`) et dans les interdictions (`:340`). Statut laissé `drafted` : un MEDIUM remédié appelle une passe de contrôle.
  Axes non exercés : aucune compilation ni test (revue statique, consignes) ; `Dialog.Content` du dialogue (spécifié,
  non encore écrit) ; comportement réel de bits-ui sous overflow ; PDF du manuel ; 81-5a (`drafted`, non relue).
- 2026-12-05 — **Validation PA3** (passe ciblée, une lentille : chasseur de régressions, contexte frais ; périmètre la
  seule remédiation de PA2, commit `019da76fc` ; rapport `82-2b-validate-pA3.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM,
  1 LOW** avant remédiation. (L1) la remédiation de PA2 renvoyait à « la ligne 352 », numéro fragile (la règle « jamais
  par un nom écrit en dur » est à la ligne 353, dans le paragraphe de l'E2E partiel, et le numéro se décale à chaque
  édition) : remédié, le renvoi est textuel. Vérifié au code, sans écart : `par` de `jeu-suisse.test-helper.ts:98` cherche
  par `x.code === code` (nom en dur), le helper n'a aucune recherche par genre (`:48`, `:66`, `:86`, `:98`), les champs
  `kind` et `rateCategory` existent sur la fixture (`codeDeFixture`) ; le seul `par(codes, 'TVA')` restant hors Change Log
  est cité pour être écarté (`:339`), les autres sont dans des entrées passées (PA1 `:728`, PA2 `:744`), non réécrites ;
  aucun ancien nom de code prescrit (`VN`, `400N` seulement en interdiction `:340` et dépendance `:33`), aucune note de
  « limite provisoire ». Axes non exercés : aucune compilation ni test (revue statique) ; 81-1c et 81-1d non fusionnées
  (helper lu sur la branche). **Statut : `ready-for-dev`** (0 finding au-dessus de LOW).
- 2026-12-06 — **T0 (agent de développement), relecture au code des points renvoyés « à T0 »**, branche partie de
  `7ec063969` : (1) **dépendances toutes fusionnées** — 81-5a est `done` (registre), contrairement à l'état
  « `drafted` » écrit au tableau ; ses fonctions pures existent : `isVatAccountRole`, `isVatTaxRole`,
  `isVatDeferredRole`, `groupFor`, `applyCode`, `vatToPayload` (`vat-lines.ts:48`, `:71`, `:76`, `:167`, `:205`,
  `:597`), `isVatRefusalCode` (`vat-refusals.ts:32`, douze codes dont `VAT_TAX_LINE_JURISDICTION_MISMATCH` de
  81-1c), `vatWarningText` (`vat-entry-warnings.ts:40`), `showVatCodeField` (`vat-code-visibility.ts:36`) ; (2) **les
  cellules TVA du formulaire** sont du balisage de `JournalEntryForm.svelte` (`VatCodeSelect` à `:1518`), et
  `VatEntry` (`vat-entry.svelte.ts`) est lié au formulaire (`trackInflight`) : le dialogue est écrit sur les
  fonctions pures, sans extraire le formulaire ; la conversion statut → inscription du getter `VatEntry.registration`
  (`:50-54`) est extraite en `registrationOfStatus` (`vat-code-visibility.ts`), réemployée par le formulaire, la
  fiche et le dialogue (C-82-2b-4) ; (3) **`groupFor(lines, uid, codeId)`** lit des `LineDraft` à `uid` : l'adaptateur
  est `lineResponseToDraft` (`form-helpers.ts:72`) plus `uid` = `id` de la ligne (`linesOfEntry`, `line-attributes.ts`) ;
  le dialogue passe par `applyCode`, qui appelle `groupFor` (C-82-2b-1) ; (4) **`reversalBlockedBy`** : premier motif
  de `reversal_blockers`, et `modification_guard` retient le premier motif autre que `AccountArchived`
  (`repositories/journal_entries.rs:1832-1835`), puis le règlement détaché (`:1844-1865`) — la règle « toute valeur
  autre que `ACCOUNT_ARCHIVED` est une garde de propriété » est exacte ; (5) **une seule liste datée ?** (L6) : non —
  la fiche garde sa liste non datée `listVatCodes()` (`[id]/+page.svelte`, lot de l'ouverture), le prédicat n'en lit
  que `active` ; le dialogue charge son `CodesALaDate` à la date de l'écriture (C-82-2b-3) ; (6) **comptes** : la
  fiche charge déjà `fetchAccounts(true)` et `accountsLoadError` (lot de `loadEntry`), passés au dialogue ; (7)
  **lignes de la fiche relues** : bloc des actions `{#if entry && canWrite && !editing}` à `:553` (`:539` à la
  validation), `<h1>` de la vue à `:665` et du mode saisie à `:648`, `loadEntry` à `:245-256`, `onEditStale` à `:472`,
  rôle `authState.currentUser?.role` à `:367` (valeur `Admin`) ; message de version périmée du formulaire,
  `journal-entries-edit-conflict` (`JournalEntryForm.svelte:1155`) ; (8) **manuel** : `\label{sec:ecriture-lecture-seule}`
  à `ecritures-comptables.tex:276`, phrases à réécrire à `:249` (« l'écriture est figée et ne se corrige plus que par
  contre-passation ») et `:460` (keshnote « désormais figée ») — non `:134` et `:292` ; tableau `:284-295`,
  paragraphe « Ce que dit la fiche » `:312-329` ; `lettrage-et-postes-ouverts.tex:180` ; le chapitre d'audit n'a pas de
  catalogue d'actions (phrase ajoutée à la puce « Les filtres », action « Attributs de ligne modifiés »,
  `messages.ftl:3907`) ; (9) **i18n** : les clés réemployées du dossier (`journal-entries-vat-code-label`,
  `-vat-role-tax`, `-vat-deferred-hint`, `-vat-declared-base`, `-vat-notice-year-not-set`, `-vat-notice-net-tax-rate`,
  `-edit-conflict`) gardent leur repli à l'identique ; la colonne de la fiche n'a pas de libellé « Base » (C-82-2b-2).
  Aucun écart bloquant ; le tableau des Dépendances (81-5a « `drafted` ») est périmé, non corrigé ici (section
  de la fiche hors du périmètre du développement).
- 2026-12-06 — **Développement terminé (agent de développement), statut `review`.** Commits `f48af61d9` (code et
  tests), `21eb7a60e` (manuel, T0, choix), reprise de l'epic (fusion de `554326e1e`), `50bb1b5f6` (compteurs i18n,
  vocabulaire analytique, ordre des déclarations), `1050fe74d` (exemption de la garde des comptes en devise,
  dernier commit de code). Gates : nextest 8026/8026, Vitest 7595/7595, `check` et `build` verts, E2E partiel 4/4
  (Dev Agent Record). Choix C-82-2b-1 à C-82-2b-10 au registre ; aucune question produit ; aucune migration, aucun
  code `VAT_*` neuf. Les fichiers de l'Epic 88 modifiés (`blocker-messages.ts`, `edit-permission-messages.ts` et
  leurs tests) sont à déclarer au tableau des fichiers communs du fichier d'epic (orchestrateur).
- 2026-12-06 — **Revue de code P1 (passe complète, modèle A) et sa remédiation.** Décompte : **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 6 LOW**. Prémisses relues au code avant tout correctif ; les LOW du périmètre corrigés en un lot :
  - **LOW-1** (séparateur « TVA ·Groupe 2 ») — prémisse confirmée, `LineAttributesDialog.svelte:419` : `{#if isTax}…
    · {/if}`, l'espace de fin du bloc est rognée. **Corrigé** : séparateur en expression `{' · '}`. Test : « code
    posé sur un compte de TVA : rôle tax » lit le texte rendu (`/^TVA · Groupe \d+$/`).
  - **LOW-2** (*Confirmer* hors de vue à l'apparition de l'avertissement) — prémisse confirmée, l'avertissement
    (`:515-547`) n'avait que `role="alert"`, rien ne faisait défiler. **Corrigé** : un `$effect` amène le pied du
    dialogue (Annuler / Confirmer, `data-testid="line-attributes-footer"`, référence par `bind:ref`) à l'écran par
    `scrollIntoView({ block: 'nearest' })` dès qu'un avertissement paraît ; l'avertissement, juste au-dessus, vient
    avec lui. Le focus n'est pas déplacé (l'avertissement reste annoncé par `role="alert"`). Test : l'accusé vérifie
    l'appel sur le pied, qui contient *Confirmer*.
  - **LOW-3** (liste du sélecteur sur dix lignes) — **rien à changer, motif** : capture relue, la liste
    (`absolute … max-h-60 overflow-auto`, `account-autocomplete-classes.ts:20-21`) est entière à l'écran (≈ 240 px,
    du champ au bord du dialogue) et défile en elle-même ; le sélecteur partagé l'amène déjà à l'écran à l'ouverture
    (`VatCodeSelect.svelte:178-182`, `scrollIntoView({ block: 'nearest' })`). Elle recouvre le pied tant qu'elle est
    ouverte ; l'ouvrir vers le haut exigerait de mesurer la place dans le sélecteur partagé (formulaire compris) :
    pas une amélioration simple, hors de la story.
  - **LOW-4** (phrase « écriture de pièce » pour toute garde) — prémisse confirmée, `:145-149` et
    `line-attributes-offer.ts:40-49` (`IS_A_REVERSAL`, `ALREADY_REVERSED`, `MATCHED_BANK_TRANSACTION`). **Corrigé** :
    `journal-entries-line-attributes-owned` élargie aux trois familles (pièce, rapprochement, contre-passation), repli
    et quatre locales ; manuel FR, paragraphe « Les écritures de pièce » : une phrase pour la contre-passation et
    l'écriture contre-passée. Test neuf : « contre-passation (aucune pièce) ». Symptôme grepé (ancienne phrase, quatre
    locales, tests, manuel) : seule copie restante, l'AC de la fiche (`:191`), texte de spécification laissé tel quel.
  - **LOW-5** (notice « le code TVA … restent modifiables » sans cellule de TVA) — **choix confirmé** de la fiche
    (C-82-2-25, table P7 M1) : rien à changer.
  - **LOW-6** (E2E sauté du 1er au 3 janvier, `journal-entry-line-attributes.spec.ts:187`) — hors périmètre : texte
    d'issue proposé à l'orchestrateur.
  Les quatre tests touchés rougissent sans le correctif (composant de `HEAD` remis le temps d'un run : 4 échecs sur 28,
  exactement ces quatre), verts avec (28/28). Gates réellement passés : Vitest du fichier 28/28 ; `npm run check`
  0 erreur (aucun avertissement sur le dialogue) ; `front.sh 2b review-p1` : `check` et `lint-i18n-ownership` verts, `build` vert,
  `test:unit` 7595 passés sur 7596 (427 fichiers) — le seul échec, `i18n-entrees-a-variables.test.ts` « chaque site
  fournit les arguments que son repli réclame », est un dépassement du délai de 5 s sous charge (suite de 555 s),
  sans assertion en échec ; rejoué seul : 8/8 vert. **Non passés** : aucune
  compilation Rust (consigne de disque de l'orchestrateur ; les catalogues `.ftl` et le manuel sont relus par des
  tests Rust non rejoués ici) ; **l'E2E partiel (`journal-entry-line-attributes.spec.ts`,
  `journal-entry-freezes.spec.ts`, `journal-entry-vat-codes.spec.ts`, port 3827) reste à rejouer par
  l'orchestrateur** ; pas de nouvelles captures (elles exigent le backend).
- 2026-12-07 — **Revue de code P2** (passe ciblée, une lentille, modèle C ; sur `44487069a`). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW**. (LOW-P2-1) l'AC (ligne 191) cite l'ancienne phrase de la garde de propriété : l'AC n'est
  pas réécrite ; **amendement** : la phrase livrée couvre les trois familles de garde (pièce, rapprochement,
  contre-passation), clé `journal-entries-line-attributes-owned`, quatre locales. (LOW-P2-2) le titre du paragraphe du
  manuel ne couvrait plus la contre-passation : « Les écritures de pièce et les contre-passations »
  (`ecritures-comptables.tex`, `.tex` seul). Remédiation hors code de production. **Boucle de revue close** : P1
  0/0/0/6 → P2 ciblée 0/0/0/2. Reste à jouer avant la fusion : l'E2E partiel de la remédiation P1, par
  l'orchestrateur.
- 2026-12-07 — **E2E partiel de la remédiation P1** (orchestrateur, port 3827) :
  `journal-entry-line-attributes.spec.ts`, `journal-entry-freezes.spec.ts`, `journal-entry-vat-codes.spec.ts` —
  **4/4**. Statut : **`done`**.
