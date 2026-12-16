# Story 81-5b : Ligne d'écriture codée, côté saisie — écran des comptes, grand livre et journal

Status: done

<!-- Fille de `81-5-ligne-codee-saisie` (mère `split`, 2026-12-05 : recyclage constaté à la validation P2, déclencheur
     C-5-14 appliqué, choix C-5-21). Les lignes citées valent à `b293a4a8c` (branche `story/tva1-5-ligne-codee-saisie`,
     partie de `epic/tva-1-codes` : main v0.24.0, 81-1a, 81-2a, 81-3), sans le code de 81-1b, 81-2b, 81-4a ni 81-4b.
     Fiche écrite sur la branche `story/tva1-5a-ligne-codee-formulaire`. -->

**Epic** : 81 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md` ;
conception § 12, ligne 1.5). **Branche** : `story/tva1-5b-ligne-codee-comptes-rapports`, partie de `epic/tva-1-codes`,
**après la fusion de 81-4a** (et de 81-1b) dans la branche de l'epic. **Issue** : refs #396 (aucune fermeture : #396 se
ferme en TVA-5.5 ; commits et PR en `refs #396`). **Migration** : aucune.

**Dépend de** :
- **81-4a** (colonnes et transport) : colonne `journal_entry_lines.vat_code_id` (lue par les rapports), `defaultVatCodeId`
  des comptes (absent = inchangé, `null` = retiré, omis de la réponse quand il n'est pas posé, C-4a-v1-4), rôles de
  compte `VatPayableDeferred` et `VatRecoverableDeferred` (C-4-7 laisse l'écran à cette story), `AccountRole::ALL`
  (`crates/kesh-db/src/entities/account.rs:122-135`), refus `VAT_DEFAULT_ON_VAT_ACCOUNT` ;
- **81-1b** (écran des codes) : feature `frontend/src/lib/features/vat-codes/` (types, client de `GET /vat-codes`, fonction
  de libellé d'un code) — cette story l'**emploie** (liste des codes de l'écran des comptes) ; si 81-1b n'est pas
  fusionnée au démarrage, T0.
**Ne dépend pas de 81-5a** : le formulaire n'est pas nécessaire (les écritures codées de l'E2E se posent par l'API de
81-4a, sans les contrôles de 81-4b). Les deux filles se fusionnent dans l'ordre où elles sont prêtes ; la seconde
reprend la première et **recompte** les compteurs de `i18n-keys.test.ts` (AC-3). Si la fonction de libellé d'un code
n'est pas encore dans la feature `vat-codes` (T0), elle y est ajoutée par la première des deux filles qui en a besoin,
non recopiée.

**Modules touchés (règle de splitting, choix C-0-2 : crates Rust et paquets npm seuls) : trois** — `frontend` (écran des
comptes, vues du grand livre et du journal, tests), `kesh-i18n` (textes, quatre locales), `kesh-report` (le code de la
ligne au JSON du grand livre et du journal). `kesh-api` n'est pas touché : les routes des rapports sérialisent les
structures de `kesh-report` telles quelles (`crates/kesh-api/src/routes/reports.rs:400-410`, `:492`). Hors modules :
`docs/manual/fr/chapitres/utilisateur/{plan-comptable,rapports-comptables}.tex`, `docs/api-external.md`.

⚠️ **Taille** : découpée de la mère 81-5 le 2026-12-05 (C-5-14, C-5-21) ; petits ajouts sans logique propre, mais trois
modules, dont `kesh-report`.

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA**,
je veux **poser un code TVA par défaut sur mes comptes de produit et de charge, et retrouver le code de chaque ligne au
grand livre et au journal**,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1), sans que
l'écran d'une société sans TVA ne change.

## Contexte

Conception finale de la TVA opposable (hors dépôt, citée « conception ») :

- **§ 1.2** — le code TVA **par défaut** d'un compte est proposé à la saisie (jamais imposé) ; jamais sur un compte de
  TVA ; les rôles `VatPayableDeferred` et `VatRecoverableDeferred` (contre-prestations reçues) sont déclarés dès
  TVA-1 et employés en TVA-7.
- **§ 1.3** — la ligne porte `vat_code_id` ; **§ 12, ligne 1.5** — « code affiché au grand livre et au journal ».
- Principe : une société **non inscrite à la TVA** voit l'écran des comptes d'aujourd'hui (champ masqué, sauf sur un
  compte qui porte déjà un défaut, et alors seulement si la liste des codes s'est chargée ; seuls les deux rôles différés s'ajoutent à la liste des rôles), et une société
  **sans écriture codée** les rapports d'aujourd'hui (colonne absente). « Sans code TVA actif » n'est pas le critère :
  le jeu suisse est installé, actif, à toute société neuve (81-1a AC-9) *(validation P3, M-1, C-5-25)*. Le serveur
  reste juge (81-4a, 81-4b).

Note du mainteneur : les réglages TVA iront dans l'onglet TVA de *Paramètres* (`/settings/vat`), préparé par un epic
interne — sans effet ici, sinon que les renvois du manuel nomment *Paramètres → TVA* et *Paramètres → Codes TVA* tels
qu'ils existent au développement (relus à T0).

## Acceptance Criteria

### Écran des comptes

**AC-1 — Rôles différés et code par défaut** *(AC-11 de la mère)*. (C-4-7 de 81-4, laissé à cette story.)
- `AccountRole` et `ACCOUNT_ROLES` (`frontend/src/lib/features/accounts/accounts.types.ts:10-34`, commentaire « Les 10
  rôles » recompté) gagnent `VatPayableDeferred` et `VatRecoverableDeferred` **à la fin, dans l'ordre de
  `AccountRole::ALL`** de 81-4a (`crates/kesh-db/src/entities/account.rs:122-135`, où ils suivent
  `CurrentYearResult`) — le test miroir compare l'ordre (`toEqual`) : un ordre d'affichage propre le ferait mentir
  *(validation P2, L-1 : la fiche disait « après `VatPayable` »)* ;
  `ROLE_FALLBACK` (`routes/(app)/accounts/+page.svelte:68`, `Record<AccountRole, string>` : le compilateur l'exige) et
  les clés `account-role-vat-payable-deferred` / `account-role-vat-recoverable-deferred` (dérivées par `accountRoleKey`,
  `accounts.types.ts:41`) dans les quatre catalogues ; **les trois tests de `accounts.test.ts`** passent à douze, et
  leurs titres avec eux — le test de dérivation (`:33`, titre « pour les 10 rôles »), le test d'exhaustivité
  (`:50-58`, `toHaveLength(10)` et `new Set(keys).size` à `10`, `:54-55`) **et** le test miroir (`:61-75`, « les 10
  rôles du contrat backend »), liste en dur recopiée de `AccountRole::ALL` de 81-4a *(validation P3, L-5 : la fiche
  en comptait deux)* ; le commentaire de `ACCOUNT_ROLES` (« Les 10 rôles », `:22`) aussi (le
  jeton `10` se greppe, non sa phrase) ; et la famille résolue **en dur** `FAMILLES_RESOLUES['account-role-']` de
  `i18n-keys.test.ts` (`:1666-1670`) gagne `vat-payable-deferred` et `vat-recoverable-deferred` *(validation P2, L-2 :
  aucun test ne rougit sans elles — la garde de cette famille ne vérifie qu'une valeur au catalogue —, mais
  l'inventaire des clés demandées mentirait)*. Libellés, ceux de la conception (§ 1.5) : « TVA due sur créances
  ouvertes », « Impôt préalable sur dettes ouvertes » (fr-CH ; les trois autres locales traduites) *(validation P3,
  L-1 : la fiche en donnait d'autres)*. Le manuel dit que leur emploi viendra avec le mode « contre-prestations
  reçues », dans une version ultérieure (TVA-7 ; le manuel ne nomme pas d'epic interne).
- Les dialogues de création et de modification (`:733-833`, `:836-938`) gagnent un champ **Code TVA par défaut**,
  **posé par un composant et non par deux blocs recopiés** *(validation P6, M-1, C-5-32)* :
  `frontend/src/lib/features/accounts/AccountVatDefaultField.svelte`, patron d'`AccountMirrorField.svelte` (un
  `<select>` **natif**, comme lui : l'option du code inactif déjà posé reste sélectionnée ; propriétés `value`
  (`$bindable`), `codes`, `current` (ci-dessous), `disabled`, `idPrefix` valant `account-create` ou `account-edit`), `id`
  `{idPrefix}-vat-default`, `data-testid` `{idPrefix}-dialog-vat-default` (le `<select>`) et
  `{idPrefix}-dialog-vat-default-hint` (la phrase du champ désactivé) — les sélecteurs que lisent les tests de page et
  l'E2E (AC-5) ; son test `AccountVatDefaultField.test.ts` (patron `AccountMirrorField.test.ts`, avec son banc
  `AccountVatDefaultFieldHarness.svelte` qui lie `value` comme la page, patron `AccountMirrorFieldHarness.svelte`) ;
  les deux fonctions pures d'envoi, ci-dessous, vivent dans `features/accounts/vat-default.ts` (test
  `vat-default.test.ts`, patron `mirror.ts`). **Les options se calculent depuis le défaut du compte ouvert, non depuis
  `value`** *(validation P7, L-3)* : propriété de plus, `current` (le `defaultVatCodeId` du compte ouvert, `null` à la
  création), et fonction pure `vatDefaultOptions(codes, current)` de `vat-default.ts` (codes actifs, plus le code
  `current` s'il est inactif) — calculées depuis `value`, l'option du code inactif disparaîtrait dès qu'on choisit un
  autre code, et l'on ne pourrait plus y revenir ; et **sans** l'effet d'`AccountMirrorField` qui vide une valeur
  absente des candidats (`AccountMirrorField.svelte`, `$effect` sur `candidates`) : le code `current` y est toujours. Le champ offre la liste des codes actifs + *Aucun* ; un code inactif déjà posé s'affiche et reste choisi — le serveur l'admet, 81-4a,
  `check_default_vat_code_in_tx`, « sauf s'il est déjà le défaut du compte » ; libellé de chaque code par la fonction
  de la feature `vat-codes` (`codeLabel`, `vat-codes-labels.ts:85` de 81-1b), désactivé avec une phrase
  d'explication quand le rôle choisi est l'un des quatre rôles de TVA (conception § 1.2 ; le choix d'un tel rôle vide
  le champ, et le retour à un autre rôle ne le restaure pas : champ vide, choix à refaire, C-5-28 ; **le serveur juge
  l'état résultant** — un `PUT` qui porte à la fois un rôle de TVA et `defaultVatCodeId: null` passe : constaté au code de
  81-4a (commit `00605f738`, `crates/kesh-db/src/repositories/accounts.rs:1551`, `Clear` résout à `None`, puis `:895`,
  le refus ne joue que sur un défaut effectif) *(validation P5, L-2)* ; aucun test de 81-4a ne joue ce cas combiné, d'où
  l'étape de l'E2E (AC-5) ; relu à T0 après la fusion ; s'il le refusait, la story s'arrête et le dit, sans contournement
  par deux envois *(validation P4, M-4)*). **Les quatre rôles de TVA se reconnaissent par un seul prédicat**, `isVatAccountRole(role: string | null)`
  de `frontend/src/lib/features/journal-entries/vat-lines.ts` (81-5a AC-4, C-5-24 ; miroir de
  `AccountRole::is_vat_account` de 81-4a) : la page des comptes l'importe, ne recopie pas la liste (et lui passe `null` pour « Aucun » : `NO_ROLE` vaut `''`,
  `+page.svelte:94`, *validation P4, L-3*) ; s'il n'existe pas
  encore (81-5a non fusionnée), la première des deux filles qui en a besoin l'y ajoute, avec son test *(validation P3,
  M-4, C-5-26)*. **Le champ est affiché** *(validation P3, M-1 et M-2, C-5-25 ; validation P4, M-1, C-5-27)* par **le
  prédicat partagé du formulaire de 81-5a**, `showVatCodeField({ carriesCode, hasActiveCode, registration })` de
  `frontend/src/lib/features/vat-codes/vat-code-visibility.ts` (81-5a AC-1, C-5-27 : la première des deux filles qui en a
  besoin l'ajoute avec son test, l'autre l'importe — règle de C-5-26), **et seulement quand la liste des codes
  s'est chargée** : champ affiché = `listeChargée && showVatCodeField(…)` (une seule règle d'affichage pour les deux
  écrans ; la différence est dans la source de chaque entrée, non dans la règle). `carriesCode` : le compte ouvert porte
  déjà un défaut (pour le voir et le retirer) ; `hasActiveCode` : la liste (`listVatCodes`, `includeInactive=true`,
  `vat-codes.api.ts:26` de 81-1b) compte un code actif ; `registration`, à **quatre valeurs** comme au formulaire, se
  tire de `getVatSettings` (`vat-settings.api.ts:29`) : lecture **en vol** → `'pending'` ; `registrations` non vide
  (inscription de toute période : le défaut d'un compte n'est pas daté, C-5-25) → `'registered'` ; vide →
  `'not_registered'` ; lecture en échec → `'unknown'` (champ affiché, comme le statut illisible de C-5-22). D'où :
  une société **non inscrite** dont le jeu suisse est installé (il l'est à toute société neuve, 81-1a AC-9,
  `onboarding.rs:1216`) ne voit pas le champ, comme la colonne du formulaire de 81-5a (C-5-22) ; **tant que la lecture
  des inscriptions est en vol**, le champ est masqué (sauf compte qui porte un défaut) et paraît à son arrivée, y
  compris dans un dialogue déjà ouvert — dont la valeur du champ est posée **à l'ouverture** depuis le compte, non à
  l'apparition du champ ; et le champ est **toujours masqué si la liste des codes n'est pas chargée** (en vol ou en
  échec), même sur un compte qui porte un défaut (le sélecteur n'aurait pas l'option du code posé). Tests du tableau
  de vérité : les quatre valeurs de `registration` × compte portant ou non un défaut × liste chargée, en vol, en échec.
  **Chargement** *(validation P4, M-3, C-5-28)* : la liste des codes et les réglages TVA se lisent **une fois**, dans un
  `$effect` propre, patron de `loadCompany` (`+page.svelte:588-591`, « la société ne dépend pas de la case ») et non
  dans celui de `loadAccounts` (`:582-586`, relancé à chaque coche de `showArchived`), **lancé seulement pour un rôle
  qui ouvre les dialogues** (`canModify()`, `:576` ; les boutons de création et de modification sont derrière, `:627`,
  `:702` : le rôle Consultation ne fait aucune des deux lectures, test de page) *(validation P6, L-2)* ; les deux lectures sont
  indépendantes (l'échec de l'une ne touche pas l'autre : codes en échec → champ masqué ; réglages en échec →
  `'unknown'`), chacune à trois états (en vol, chargée, en échec). **Envoi, patron du compte miroir** (`mirror.ts:89-104`) :
  `vatDefaultFieldForCreate(selected, shown)` et `vatDefaultFieldForUpdate(account, selected, shown)`, fonctions pures de
  `features/accounts/vat-default.ts` testées seules — `shown` est le booléen même qui affiche le champ (`listeChargée &&
  showVatCodeField(…)`), et **`shown` faux rend `{}`**, quelle que soit la valeur de `selected` *(validation P5, M-1,
  C-5-31 : sans lui, le rôle de TVA choisi vide l'état du champ même masqué, et un `null` partait sur un compte qui porte
  un défaut quand la liste des codes est en vol ou en échec — défaut retiré sur un échec de chargement, contre C-5-8)* ;
  création : la clé seulement si un code est choisi ; modification : la clé
  **seulement si la valeur a changé** (`null` = retiré, l'identifiant sinon), **absente** si elle est inchangée ou si
  le champ est masqué (absent = inchangé, 81-4a AC-4) ; champ masqué, compte qui porte un défaut et rôle de TVA choisi :
  clé absente, le serveur refuse `VAT_DEFAULT_ON_VAT_ACCOUNT`, affiché au pied du formulaire (ci-dessous) — appelées depuis `createAccount` (`:271`) et `putAccount`
  (`:349-367`, d'où l'appel de `updateAccount` `:351`, partagé avec la confirmation du retypage). Ni un échec de
  chargement, ni une société non inscrite, ni une modification qui ne touche pas le champ ne changent le corps de la
  requête, et un échec de chargement ne retire jamais un défaut (C-5-8). **Refus du serveur** *(validation P4, M-2,
  C-5-28)* : `VALIDATION_ERROR` nommant `defaultVatCodeId` (code inconnu, inactif) et `VAT_DEFAULT_ON_VAT_ACCOUNT`
  s'affichent **au pied du formulaire**, message du serveur tel quel (`createError`, `editError`), champ affiché ou
  non : aucune fonction neuve, c'est la branche par défaut des trois blocs `catch` (`submitCreate`, `submitEdit`,
  `confirmRetype`, `:289`, `:394`, `:434`), qui reste après les branches de la devise et du miroir. Le `VALIDATION_ERROR`
  de ces refus est un texte sans champ structuré : au code de 81-4a (commit `00605f738`), `vat_code_reference_response`
  (`crates/kesh-api/src/errors.rs:2087`) le construit par `build_response`, code et message seuls, sans `details` ; et
  `VAT_DEFAULT_ON_VAT_ACCOUNT` (`:6241`) ne porte que `details.accountId` *(validation P5, L-1 : la fiche citait
  `AppError::Validation(String)`, `errors.rs:194`, qui n'est pas ce chemin)* : le placer « sous le champ » exigerait de
  deviner le champ du message. `AccountResponse`, `CreateAccountRequest`, `UpdateAccountRequest`
  (`accounts.types.ts:45`, `:115`, `:143`) gagnent le champ facultatif : `defaultVatCodeId?: number` dans la réponse
  (omis quand il n'est pas posé, C-4a-v1-4) et la création, `defaultVatCodeId?: number | null` dans la modification
  (absent = inchangé, `null` = retiré ; patron de `mirrorAccountId`) *(validation P5, L-4)*. Tests de page (`accounts-page.test.ts`) :
  création avec et sans code, modification qui retire, modification d'un autre champ → clé absente du corps, échec de
  chargement des codes → champ masqué et clé absente (compte qui porte un défaut compris), société non inscrite avec
  le jeu installé → champ masqué et clé absente, société non inscrite et compte qui porte un défaut → champ affiché,
  rôle de TVA → champ désactivé et vidé, rôle de TVA choisi sur un compte qui porte un défaut → corps à rôle et
  `defaultVatCodeId: null`, même rôle avec la liste des codes en échec → clé absente (M-1 de P5), refus affiché. Les tests existants des **trois** fichiers qui montent la page
  (`accounts-page.test.ts`, `accounts-mirror.test.ts`, `accounts-currency.test.ts`) gardent leurs corps attendus ;
  leurs mocks gagnent les clients des codes et des réglages TVA, seule modification (comme à l'AC-1 de 81-5a —
  validation P2, L-10 ; validation P3, L-3).

### Grand livre et journal

**AC-2 — Le code de la ligne au grand livre et au journal (JSON et écran)** *(AC-12 de la mère)*. `kesh-report` :
`LedgerLine` (`crates/kesh-report/src/general_ledger.rs:233`) et `JournalEntryLineRow`
(`crates/kesh-report/src/journal_report.rs:57`) gagnent `vat_code: Option<String>` (code court, `vat_codes.code`) avec
`#[serde(skip_serializing_if = "Option::is_none")]` — le JSON d'une ligne sans code ne change pas (test d'égalité) ;
lu par `LEFT JOIN vat_codes vc ON vc.id = jel.vat_code_id AND vc.company_id = je.company_id` — **le prédicat de
société est dans la jointure** *(validation P1)* : `journal_entry_lines` ne porte pas de `company_id` (le générateur le
rappelle, `reports.rs:395-398`), et un code d'une autre société ne doit jamais se lire dans un rapport, quoi qu'ait
admis un chemin d'écriture (avant 81-4b, un `codeId` étranger s'enregistrait, 81-4a AC-5) ; un code étranger rend
`NULL`, jamais son texte. Sites **exacts** du grand livre : `COLONNES_DES_LIGNES` (`general_ledger.rs:505`, gagne
`vc.code AS vat_code`), `LIGNES_DU_COMPTE` (`:514`, gagne la jointure — constante partagée avec `fetch_last_lines` et
`focus_rank`, où elle est inoffensive : clé primaire, cardinalité inchangée, rangs inchangés), `RawLine` (`:296`,
`FromRow`, gagne `vat_code: Option<String>`) et la construction `LedgerLine` (`:1029`) ; du journal : les deux
`SELECT` (`journal_report.rs:131-148`, `:159-175`), `RawJoinedRow` (`FromRow`, `:83`) et la construction (`:223`) ;
aucune requête ajoutée. Test à **deux sociétés** : une ligne dont `vat_code_id` désigne (par SQL direct) un code de
l'autre société rend un rapport sans `vatCode` — l'`UPDATE` pose aussi `vat_role` et `vat_group` (la contrainte
`chk_jel_vat_all_or_none` de la migration de 81-4a refuse un `vat_code_id` seul) *(validation P3, L-4)*. Les
sites de construction (`general_ledger.rs:1029`, `journal_report.rs:223`, et ceux des tests : `general_ledger.rs:1186`,
`csv.rs:1792`, `:1963`, `:2167`, `pdf.rs:2930`, `:3580`, `:3592`, `:3635`, `benches/export.rs:163`, `:175`) reçoivent le
champ (recomptés au Dev Agent Record). **Le CSV, le PDF et l'outil MCP du grand livre ne changent pas** (C-5-7,
précédents C-15-1b-6 et 37-4 ; l'outil MCP recopie les champs un à un, `kesh-api/src/mcp/outils/grand_livre.rs:186-205`,
et ne lit pas le champ neuf — validation P2, L-12) :
leurs tests à l'octet restent verts. Écrans : `GeneralLedgerView.svelte` (liste de colonnes `ALL_COLUMNS` `:232`,
libellés `columnLabel` `:269`, cellules `:527-583`) et `JournalReportView.svelte` (`:97`) montrent le code (colonne « Code
TVA » au grand livre, cellule nommée au journal, ci-dessous) **seulement si** une ligne du rapport **rendu** en porte un
(*validation P8, L-2* : le grand livre se sert par pages, `offset` / `limit`, `general_ledger.rs:987` ; la colonne se décide sur les lignes de la page reçue, comme « Justificatifs » — elle peut donc paraître ou disparaître d'une page à l'autre, sans changer le contenu des lignes ; non testé comme une règle à part, la mécanique est celle de 55-3b). Au grand livre, c'est **la mécanique de « Justificatifs »**
(55-3b : condition sur le rapport, liste `columns` effective, tous les `colspan` dérivés de `COLUMN_COUNT` et des
`indexOf`) : la colonne `vat` se place **après « Libellé » et « Justificatifs », avant « Contrepartie »**, si bien que
« Débit », « Crédit », le solde progressif et « Lettrage » gardent leur position relative et que `BALANCE_LABEL_SPAN`,
`AFTER_BALANCE`, `MOVEMENTS_LABEL_SPAN` et `AFTER_MOVEMENTS` se recalculent sans rien écrire en dur ; son libellé passe
par un appel littéral de `columnLabel` ; la liste effective filtre **deux** colonnes facultatives (`documents`,
`vat`), non plus une (`:249-251`). Au journal, le tableau des lignes d'une écriture n'a pas d'en-tête (`:95-117`) : la
cellule du code s'ajoute après « Crédit » sur **toutes** les lignes du rapport dès qu'une ligne en porte un (vide sur
une ligne sans code), et la ligne en devise, dont le `colspan="3"` est **écrit en dur** (`:112`), le dérive du nombre
de cellules de la ligne (validation P2, L-4). **Faute d'en-tête, la cellule se nomme elle-même** *(validation P3,
M-3)* : elle affiche le code, porte un `title` et, pour les lecteurs d'écran, un `<span class="sr-only">` (classe déjà
employée, `shared/navigation/EntryLink.svelte:54`), tous deux par un appel `i18nMsg` littéral de
`reports-journal-vat-code` (« Code TVA { $code } »), le code visible étant alors en `aria-hidden` — et non un
`aria-label` sur la `<td>`, rôle sur lequel il n'est pas pris en compte *(validation P4, L-1)* — et un
`data-testid="journal-line-vat-code"` ; c'est la seule clé neuve du journal, et c'est cette cellule que lisent le test
Vitest et l'E2E (AC-5), qui en comparent le texte au code (`toContainText`) — la cellule étant posée sur **toutes**
les lignes du rapport, vide sur une ligne sans code, le test vise la cellule de la ligne codée (filtrée sur le code,
ou par son rang dans l'écriture), non le premier `journal-line-vat-code` venu, qu'un mode strict de Playwright
refuserait *(validation P7, L-4)*. La cellule du grand livre porte
`data-testid="ledger-vat-code-{l.lineId}"` (patron de `ledger-counterpart-{l.lineId}`, `:571`) *(validation P4, L-2)*. Test : les lignes de rupture
d'exercice, d'ouverture et de total du grand livre gardent un `colspan` juste avec la colonne (somme des cellules =
nombre d'en-têtes). Types `JournalEntryLineRow` (`reports.types.ts:219`) et `LedgerLine` (`:458`) gagnent
`vatCode?: string`. Tests : Rust (une ligne codée, une sans code, JSON), Vitest des deux vues (colonne ou cellule
absente sans code, présente avec, `colspan` de la ligne en devise du journal).
`docs/api-external.md` : le champ `vatCode` des deux rapports, « depuis la release de l'Epic 81 » (C-1a-dev-7), absent
d'une ligne sans code, et — patron du paragraphe des justificatifs (`docs/api-external.md:322`) — les exports CSV et
PDF du journal et du grand livre inchangés, l'outil MCP du grand livre sans le champ *(validation P3, L-7)*.

### Textes, manuel, recette

**AC-3 — i18n, quatre locales, gardes** *(AC-13 de la mère, part des comptes et des rapports)*. Clés neuves dans les
quatre catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), dans un **bloc propre** à la
story : champ « Code TVA par défaut » de l'écran des comptes, son explication et son option *Aucun*, deux rôles, en-tête de la colonne du
grand livre, libellé de la cellule du journal (`reports-journal-vat-code`, AC-2). **Clés nommées** *(validation P4,
L-2)*, pour que l'inventaire des clés demandées soit écrit d'avance : `accounts-vat-default-label` (libellé du champ),
`accounts-vat-default-vat-account-hint` (la phrase du champ désactivé sur un rôle de TVA), `reports-ledger-column-vat-code`
(en-tête du grand livre, branche de `columnLabel`), `reports-journal-vat-code` ; l'option *Aucun* a sa clé, `accounts-vat-default-none` (fr-CH « Aucun ») *(validation P5, L-3 : la fiche réemployait
`accounts-mirror-none`, dont la valeur de-CH « Keines » s'accorde au neutre « das Konto », non à « der MWST-Code »,
qui appelle « Keiner »)*.
**Préfixes conformes au lint de propriété** *(validation P1)* : `reports-ledger-*` / `reports-journal-*` dans
`features/reports` (dossier d'un seul mot : premier segment `reports`), `vat-codes-*` pour tout texte de la feature
`vat-codes`, et les textes de l'écran des comptes sous `accounts-*` — ceux de la page (`routes/`, hors `features`,
non contrôlée) comme ceux du composant `features/accounts/AccountVatDefaultField.svelte`, dont le premier segment
`accounts` est le nom du dossier (`keyBelongsToFeature`, `frontend/scripts/lint-i18n-ownership.js`) *(validation P7,
L-2)* ; le libellé d'un code y passe par `codeLabel`, aucun appel `i18nMsg` à clé `vat-codes-*` dans `features/accounts` —
`npm run lint-i18n-ownership` vert, sans entrée neuve à `KNOWN_VIOLATIONS`. **Aucune clé fabriquée par gabarit** :
chaque texte passe par un appel `i18nMsg` littéral (le libellé de colonne par un appel littéral de `columnLabel`) ;
`sitesGabarit` ne bouge pas du fait de cette fiche. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts:1458`
(4317 à `b293a4a8c`) **recompté** depuis la source après le code, et de nouveau par le second arrivé après la fusion de
81-5a, 81-1b et 81-2b — avec `sitesNonResolus`, `relais` et `clesDepuisTsMin`, relevés par la garde dans le même
passage et inscrits seulement s'ils bougent, chacun avec sa cause. `FAMILLES_RESOLUES['account-role-']` (AC-1).
`i18n-entrees-a-variables.test.ts` vert (`reports-journal-vat-code` porte `$code`). **`i18n-libelle-en-dur.test.ts`**
*(validation P3, L-2)* : toute déclaration neuve à suffixe `Label`, `Text` ou `Display` dans les fichiers de la story
(p. ex. un `vatDefaultLabel`) change `CANDIDATES_ATTENDUES` et la partition (`conforme` 174 à `b293a4a8c`,
`:1078`) — à relever par la garde, nommer en commentaire comme les entrées précédentes, et recompter par le second
arrivé avec les compteurs de `i18n-keys.test.ts` ; `columnLabel` gagne une branche sans changer de classe. Gardes du serveur sur les catalogues (`parity_between_locales`,
`textes_coherents.rs` G9, G29 pour les chapitres du manuel) vertes. Tout repli Svelte égale la valeur `fr-CH` de sa clé.

**AC-4 — Manuel utilisateur FR** *(AC-14 de la mère, chapitres des comptes et des rapports)*. Sans PDF (consignes
communes). G29 : aucun `\section` neuf, sous-sections dans les chapitres existants (liste de `docs/manual/chapitres.txt`
inchangée).
- `chapitres/utilisateur/plan-comptable.tex` (*Ajout d'un compte* `:24-47`, *Modification d'un compte* `:49`, *Rôles
  des comptes* `:261`) : le code TVA par défaut (il propose, il ne s'impose pas ; changer le défaut ne touche aucune
  ligne ; jamais sur un compte de TVA ; le champ n'apparaît qu'à une société qui a enregistré au moins une inscription à la TVA
  — de toute période, dans *Paramètres → TVA* —, ou sur un compte qui porte déjà un défaut — AC-1) et les deux rôles différés (leur emploi viendra avec le mode « contre-prestations
  reçues », dans une version ultérieure, sans nom d'epic interne) ;
- `chapitres/utilisateur/rapports-comptables.tex` (*Grand livre* `:309`, *Journal des écritures* `:476`) : la colonne
  « Code TVA », absente des exports CSV et PDF.
Aucun PNG neuf n'entre au dépôt. Le manuel d'administration ne change pas.

**AC-5 — Tests, E2E et captures** *(AC-15 de la mère, part des comptes et des rapports)*.
- Vitest : écran des comptes (`accounts-page.test.ts`, `accounts.test.ts`), vues des rapports ; Rust : tests de
  `kesh-report` (AC-2).
- E2E neuve `frontend/tests/e2e/account-vat-default-reports.spec.ts` (préréglage `with-company` ; montage par l'API :
  jeu suisse installé, `POST /vat-codes/swiss-set`, idempotent si l'onboarding l'a déjà posé ; **inscription TVA**
  créée par `POST /vat-settings/registrations`, sans laquelle le champ est masqué — AC-1, validation P3, M-1) :
  constater d'abord le champ masqué avant l'inscription, puis poser le défaut d'un compte de produit par l'écran des
  comptes (le champ n'est actif que sur un compte hors rôle de TVA) ; grand livre et journal **avant** l'écriture
  codée : colonne et cellule absentes ; écriture codée posée **par l'API** (`vat` de 81-4a) ; grand livre et journal
  ensuite : en-tête « Code TVA » du grand livre et cellule `journal-line-vat-code` du journal présents, avec la
  valeur du code. Enfin *(validation P5, L-2)* : un second compte, sans écriture, créé par l'API avec un défaut,
  reçoit dans son dialogue un rôle de TVA différé (champ vidé et désactivé) ; l'enregistrement rend 200 et le compte
  relu n'a plus de `defaultVatCodeId` — seule preuve de bout en bout du `PUT` combiné rôle + `null` (AC-1). **Ce second
  compte est un compte de passif** *(validation P7, M-1)* : tout rôle autre que `DefaultRevenue` n'admet qu'un compte
  d'actif ou de passif (`accepts_account_type`, `crates/kesh-core/src/chart_of_accounts/mod.rs:175-180` au code de
  81-4a, appelé par `check_role_account_type`, `crates/kesh-db/src/repositories/accounts.rs:108`), si bien qu'un compte de produit
  recevrait `400 ACCOUNT_ROLE_INVALID_FOR_TYPE` et l'étape ne prouverait rien ; un défaut sur un compte de passif est
  admis (`check_default_vat_code_in_tx` ne refuse que le compte de TVA, `accounts.rs:895`), et les rôles différés ne
  sont pas des singletons (`is_singleton`, `chart_of_accounts/mod.rs:144-146`) : aucun conflit avec un autre compte de
  la base de l'E2E. Le sélecteur de rôle de l'écran n'écarte aucun rôle selon le type (`ACCOUNT_ROLES` entier,
  `+page.svelte:783`, `:886`) : le refus d'un rôle de TVA sur un compte de produit reste au pied du formulaire, comme
  aujourd'hui. Specs existantes vertes : `accounts.spec.ts`, `accounts-mirror.spec.ts`, `accounts-groups.spec.ts`
  (dialogues des comptes) et celles du grand livre et du journal (`reports.spec.ts`, `reports-entry-documents.spec.ts`,
  `reports-currency.spec.ts`, relues à T0) *(validation P3, L-3)*.
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/81-5b/captures/`) : dialogue d'un compte (champ masqué pour une
  société non inscrite, actif après l'inscription, puis désactivé sur un rôle de TVA) ; grand livre avec la colonne
  et journal avec la cellule du code.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [x] **T0 — Étape 0** : 81-4a et 81-1b fusionnées dans la branche de l'epic (sinon : s'arrêter et le dire) ; relire au
  code chaque ligne citée (valables à `b293a4a8c`), écarts au Change Log, ligne lue citée ; ordre de `AccountRole::ALL`
  de 81-4a ; client et fonction de libellé de la feature `vat-codes` (`listVatCodes`, `codeLabel`) ; présence de
  `isVatAccountRole` (`vat-lines.ts`) et de `showVatCodeField` (`vat-code-visibility.ts`, 81-5a, C-5-27) ; **`PUT` d'un
  compte portant un rôle de TVA et `defaultVatCodeId: null`** : jugé sur l'état résultant par 81-4a (AC-1, M-4 de P4) ; `getVatSettings` (`vat-settings.api.ts:29`) ; `sitesTotal`,
  `sitesNonResolus`, `relais`, `CANDIDATES_ATTENDUES` et la partition de `i18n-libelle-en-dur.test.ts` relus.
- [x] **T1 — Types** (AC-1, AC-2) : types des comptes et des rapports.
- [x] **T2 — Écran des comptes** (AC-1) : composant `AccountVatDefaultField.svelte`, son banc et son test, tests de `vatDefaultOptions`, `vatDefaultFieldForCreate` / `vatDefaultFieldForUpdate` (`vat-default.ts`), du tableau
  de vérité du prédicat partagé et tests de page (rouges ; dont l'arrivée tardive des réglages dans un dialogue ouvert,
  le chargement unique malgré la coche de `showArchived`, un refus affiché au pied du formulaire), puis `accounts.types.ts`, les deux fonctions, page des comptes, tests de `accounts.test.ts` à douze
  rôles.
- [x] **T3 — Rapports** (AC-2) : tests Rust (JSON, deux sociétés) et Vitest des vues (rouges), puis `kesh-report` et
  vues ; CSV et PDF inchangés constatés ; `docs/api-external.md`.
- [x] **T4 — Textes et manuel** (AC-3, AC-4) : clés ×4, `sitesTotal` recompté, manuel FR.
- [x] **T5 — E2E et captures** (AC-5).
- [x] **T6 — Gates** (consignes communes, au dernier commit de code) : `cargo fmt`, `clippy` ; nextest **complète**
  (`kesh-report` est touché ; les tests du grand livre et du journal tournent sur base) ; gate frontend (`front.sh`) ;
  E2E partiel des specs touchées et neuves (AC-5) ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`b293a4a8c`)

- **Comptes** : `accounts.types.ts` (rôles `:10-34`, `accountRoleKey` `:41`, `AccountResponse` `:45`,
  `CreateAccountRequest` `:115`, `UpdateAccountRequest` `:143`, sémantique full-replace) ; page
  `routes/(app)/accounts/+page.svelte` (1070 lignes : `ROLE_FALLBACK` `:68`, création `:271`, ouverture de la
  modification `:312-325`, `putAccount` `:349-367` — seul appel de `updateAccount`, `:351` —, sélecteurs de rôle
  `:783`, `:886`, champs de devise et de miroir `:804-822`, `:907-927`) ; patron d'envoi du miroir
  `features/accounts/mirror.ts:89-104` et composant du champ `features/accounts/AccountMirrorField.svelte` (`idPrefix`, `data-testid` `{idPrefix}-dialog-mirror`) ; tests de `features/accounts/accounts.test.ts:33-75` ; pages montées par
  `accounts-page.test.ts`, `accounts-mirror.test.ts`, `accounts-currency.test.ts`.
- **Rapports** : `kesh-report` — `LedgerLine` `general_ledger.rs:233-283` (champs facultatifs en
  `skip_serializing_if`, patron `rate_source`), `COLONNES_DES_LIGNES` `:505`, `LIGNES_DU_COMPTE` `:514`, construction
  `:1029` ; `JournalEntryLineRow` `journal_report.rs:57-84`, requêtes `:131-148`, `:159-175`, construction `:223`.
  Routes `kesh-api/src/routes/reports.rs:400`, `:492` (sérialisation directe). Vues `GeneralLedgerView.svelte`
  (`ALL_COLUMNS` `:232`, `columnLabel` `:269`, cellules `:527-583`) et `JournalReportView.svelte` (`:97`). Types
  `reports.types.ts:219` (journal), `:458` (grand livre).
- **Codes** (81-1a) : `GET /api/v1/vat-codes` (`crates/kesh-api/src/lib.rs:1356`), `VatCodeResponse`
  `routes/vat_codes.rs:85-102` (`code`, `label`, `kind`, `rateCategory`, `methods`, `deductiblePct` en chaîne,
  `active`) ; client frontal à 81-1b (`listVatCodes`, `codeLabel`). Jeu suisse installé à toute société neuve
  (`routes/onboarding.rs:1216`). Inscriptions TVA (81-3) : `GET /api/v1/vat-settings` (`lib.rs:1360`, tout rôle),
  `getVatSettings` (`features/vat-settings/vat-settings.api.ts:29`).
- **Manuel** : chapitres `docs/manual/fr/chapitres/utilisateur/` (77-0) ; `plan-comptable.tex:24-47`, `:49`, `:261`,
  `rapports-comptables.tex:309`, `:476`.

### Pièges

- **La jointure `vat_codes` des rapports porte le prédicat de société** (AC-2, C-5-17) : `journal_entry_lines` n'a pas
  de `company_id`.
- **Société non inscrite, ou sans écriture codée** : l'écran des comptes ne montre pas le champ et n'envoie pas
  `defaultVatCodeId` (AC-1), et les rapports n'ont aucune colonne (AC-2) — c'est ce qui garde verts leurs tests
  existants. ⚠️ « Société sans code » n'est **pas** le bon critère : le jeu suisse est installé, actif, à toute société
  neuve (81-1a AC-9) ; c'est l'inscription TVA qui fait apparaître le champ (C-5-25, comme C-5-22 au formulaire), par le **même** prédicat
  `showVatCodeField` et sa valeur `pending` (C-5-27) : jamais une seconde règle d'affichage dans la page des comptes.
- **Le corps du `PUT` ne porte `defaultVatCodeId` que s'il change** (patron du miroir) : jamais de `null` envoyé par
  défaut de chargement, aucun test existant à réécrire.
- **`LIGNES_DU_COMPTE` est partagée** (`fetch_last_lines`, `focus_rank`) : la jointure y est inoffensive (clé
  primaire), mais les rangs et la cardinalité sont à constater inchangés.

### Notes de version (à reprendre au CHANGELOG à la release)

- **Ajouté** — Code TVA par défaut d'un compte (écran des comptes) et deux rôles de compte pour les contre-prestations
  reçues (employés à partir d'une release ultérieure). Code TVA affiché au grand livre et au journal (écran et API,
  `vatCode`).
- **Inchangé** — Société non inscrite à la TVA : écran des comptes identique ; sans écriture codée, rapports
  identiques. Exports CSV et PDF du grand livre et du journal sans code.

### Questions produit (registre, par union)

Q-5-1 à Q-5-9 au registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` ; choix C-5-1 à C-5-33.
Concernent cette fiche : exports sans code (Q-5-4, C-5-7) ; défaut du compte omis si la liste ne s'est pas chargée
(C-5-8, C-5-18 deuxième phrase) ; affichage du champ par l'inscription TVA, envoi seulement s'il change (C-5-25,
Q-5-9), par le prédicat partagé et sa valeur `pending` (C-5-27) ; chargement unique, refus au pied du formulaire, rôle
de TVA qui vide le champ (C-5-28) ; envoi qui suit l'affichage, clé propre de *Aucun* (C-5-31) ; composant du champ et lectures réservées au rôle qui modifie (C-5-32) ; options tirées du défaut du compte ouvert, second compte de l'E2E au passif (C-5-33) ; prédicat unique des rôles de TVA (C-5-26) ; jointure de société (C-5-17) ; préfixes de clés des comptes et des rapports (C-5-16) ;
découpe (Q-5-7, C-5-14, C-5-21). Le reste est à 81-5a.

### Références

- Conception (hors dépôt) § 1.2, § 1.3, § 1.4, § 3.1, § 12 ligne 1.5.
- Fiche mère `81-5-ligne-codee-saisie.md` (statut `split`) : historique de validation, choix C-5-1 à C-5-20, Q-5-1 à Q-5-6.
- Fiches `81-4a-ligne-codee-schema.md`, `81-4b-ligne-codee-controles.md`, `81-1b-codes-tva-ecran.md`,
  `81-2b-taux-a-la-date-ecrans.md`, `81-3-reglages-tva-par-annee.md`.
- `CLAUDE.md` § *Recette visuelle*, § *Test Locally First*, § *Travailler à plusieurs développeurs* (fichiers communs :
  catalogues par bloc, `sitesTotal` recompté, pas de PDF).

## Dev Agent Record

### Agent Model Used

L'agent de développement (bmad-dev-story, mode non interactif), 2026-12-05.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/tva1/tva15b/` : `rouge-rust.log` (rouge Rust), `rouge-front.log`
(rouge Vitest), `final.log` (nextest complète), `clippy.log`, `final2/front-*.log` (gate frontend), `e2e-final2/`
(E2E partiel) ; captures `kesh-gate-logs/epic-tva/tva1/81-5b/captures/`.

### Completion Notes List

**Étape 0 (T0), relue au code de `c5c545b94`** (branche de la story, epic à jour : main v0.24.1, 81-1a, 81-1b, 81-2a,
81-2b, 81-3, 81-4a) — chaque point « à recontrôler au T0 » de la P8 :
1. 81-4a et 81-1b fusionnées ; `AccountRole::ALL` à douze, les deux rôles différés à la fin, après `CurrentYearResult`
   (`crates/kesh-db/src/entities/account.rs:122-135`, ligne lue : `pub const ALL: [AccountRole; 12] = [`) ;
   `is_vat_account` couvre les quatre rôles de TVA.
2. `PUT` rôle de TVA + `defaultVatCodeId: null` accepté : `accounts.rs:1554`, ligne lue
   `DefaultVatCodeChange::Unchanged | DefaultVatCodeChange::Clear => None,`, puis `:895`
   `if effective.is_some() && role.is_some_and(|r| r.is_vat_account())` — le refus ne joue que sur un défaut effectif.
   Prouvé de bout en bout par l'E2E (étape 6 : `PUT` 200, compte relu sans `defaultVatCodeId`).
3. `listVatCodes` (`vat-codes.api.ts:26`) et `codeLabel` (`vat-codes-labels.ts:85`) présents.
4. `isVatAccountRole` (`vat-lines.ts`) et `showVatCodeField` (`vat-code-visibility.ts`) **absents** (81-5a non
   fusionnée) : créés par cette story avec leurs tests, aux signatures de 81-5a (C-5-26, C-5-27, C-5b-dev-2).
5. Compteurs relus : `sitesTotal` **4409** (la fiche disait 4317 à `b293a4a8c` ; la reprise de 81-1b et 81-2b l'a porté
   à 4409), `sitesNonResolus` 32, `relais` 6, `sitesGabarit` 17, `clesDepuisTsMin` 5 ; `CANDIDATES_ATTENDUES` **204**,
   `conforme` 182, `ecartee` 22 (la fiche disait 195, 174, 21) — écarts dus aux fusions, non à cette story.
6. Citations de la page des comptes (`ROLE_FALLBACK` `:68`, création `:271`, `putAccount`, effets `:582-591`,
   `canModify()` `:576`, dialogues `:733`, `:836`), de `general_ledger.rs` (`:233`, `:296`, `:505`, `:514`, `:1029`) et de
   `journal_report.rs` (`:57`, `:83`, `:131-175`, `:223`) : retrouvées sans écart de structure.
7. `GET /vat-codes` et `GET /vat-settings` ouverts à tout rôle ; `getVatSettings` (`vat-settings.api.ts:29`).

**Tests d'abord.** Rust : `tests/ligne_codee.rs` écrit puis compilé contre le code d'avant → rouge (E0609, champ
`vat_code` absent, `rouge-rust.log`). Vitest : vues des rapports (5 échecs constatés), puis prédicats, champ, envoi,
page des comptes et `accounts.test.ts` à douze rôles (13 échecs et 4 fichiers en échec d'import constatés,
`rouge-front.log`) ; le code ensuite. ⚠️ Le développement a été interrompu puis repris à zéro sur demande de
l'orchestrateur (story 81-1c envisagée puis suspendue, C-0-9) : les tests réécrits à la reprise sont ceux constatés
rouges avant l'interruption. À la reprise, le rouge des tests de l'écran des comptes a été reconstaté
(`rouge-front.log`) ; celui des tests Rust et des vues des rapports vient de la première tentative (le code des vues
était déjà réécrit quand `rouge-front.log` a tourné).

**Réalisé.**
- AC-1 : rôles `VatPayableDeferred`, `VatRecoverableDeferred` (type, `ACCOUNT_ROLES` à la fin, `ROLE_FALLBACK`, clés ×4,
  `FAMILLES_RESOLUES`) ; composant `AccountVatDefaultField.svelte` (banc, test) ; `vat-default.ts` (`vatDefaultOptions`,
  `registrationOf`, `vatDefaultShown`, `vatDefaultFieldForCreate` / `ForUpdate`, `Lecture<T>`) ; page des comptes :
  deux lectures dans un effet propre, réservées à `canModify()`, champ dans les deux dialogues, envoi par les fonctions
  pures ; refus au pied du formulaire par la branche par défaut des trois `catch` (inchangés) ; types des comptes.
- AC-2 : `vat_code` sur `LedgerLine` et `JournalEntryLineRow` (`skip_serializing_if`), `LEFT JOIN vat_codes … AND
  vc.company_id = je.company_id` dans `LIGNES_DU_COMPTE` et les deux `SELECT` du journal ; **douze** sites de
  construction (2 dans `general_ledger.rs`, 1 dans `journal_report.rs`, 3 dans `csv.rs`, 4 dans `pdf.rs`, 2 dans
  `benches/export.rs`, recomptés par grep) ; colonne `vat` du grand livre (mécanique de « Justificatifs ») et cellule
  nommée du journal (`title`, `sr-only`, code en `aria-hidden`, `colspan` de la ligne en devise dérivé) ;
  `docs/api-external.md`. CSV, PDF et outil MCP inchangés (test Rust : CSV et texte PDF égaux avec et sans le champ).
- AC-3 : sept clés ×4 dans un bloc propre ; `sitesTotal` **4409 → 4414** (+5, relevé par la garde) ;
  `sitesNonResolus`, `relais`, `sitesGabarit`, `clesDepuisTsMin`, `CANDIDATES_ATTENDUES` et la partition inchangés
  (aucune déclaration `*Label`/`*Text`/`*Display` neuve) ; `lint-i18n-ownership` vert sans entrée neuve.
- AC-4 : `plan-comptable.tex` (puce et `\subsubsection` *Code TVA par défaut*, *Modification*, `\paragraph` des rôles
  différés), `rapports-comptables.tex` (puce du grand livre, `\paragraph` du journal) ; aucun `\section`, aucun PDF.
- AC-5 : E2E neuve `account-vat-default-reports.spec.ts` (les six étapes de l'AC) ; cinq captures, thème clair.

**Gates réellement exécutés, au dernier commit de code `f7022ad7e`** (sauf mention) :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (au commit
  `ef2cb75cf` ; les commits suivants ne touchent que la spec E2E).
- nextest **complète** (profil ci, base remise à zéro, place 2) au commit `f7e566cf8` (code Rust et catalogues
  identiques au dernier commit) : **7629 exécutés, 7629 passés, 20 ignorés** (1424,7 s), dont les deux tests de
  `kesh-report::ligne_codee`.
- Gate frontend (`front.sh 5b final2`, à `f7022ad7e`) : `check` 0 erreur, `lint-i18n-ownership` vert, `test:unit`
  **7162 tests, 410 fichiers, tous verts**, `build` vert. (Le passage `final` d'avant, à `f7e566cf8`, avait rendu 2
  échecs, les gardes `e2e-selecteurs-traduits` et `local-date-guard`, sur la spec E2E : corrigés au commit `f7022ad7e`.)
- E2E partiel (`e2e-final2`, port 3467, à `f7022ad7e`) : **37 passés sur 37** — `account-vat-default-reports`,
  `accounts`, `accounts-mirror`, `accounts-groups`, `reports`, `reports-entry-documents`, `reports-currency`.

**Écarts à la fiche.**
- Compteurs i18n de départ : 4409 / 204 au lieu de 4317 / 195 (T0, point 5).
- Le test du chargement unique et celui de la consultation sont dans `accounts-page.test.ts` ; le mock de
  `createAccount` de ce fichier devient un `vi.fn` nommé (pour lire le corps), en plus des clients des codes et des
  réglages TVA — les corps attendus des tests existants sont inchangés.
- Le « rôle de TVA choisi » des tests de page se joue sur le sélecteur réel (bits-ui, `pointerup`, patron de
  `users-roles-page.test.ts`).

**Choix** : C-5b-dev-1 à C-5b-dev-8 au registre. **Questions produit** : aucune neuve.

### File List

- `crates/kesh-report/src/general_ledger.rs`, `src/journal_report.rs`, `src/csv.rs`, `src/pdf.rs`, `benches/export.rs`
- `crates/kesh-report/tests/ligne_codee.rs` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/accounts/accounts.types.ts`, `accounts.test.ts`
- `frontend/src/lib/features/accounts/AccountVatDefaultField.svelte`, `AccountVatDefaultField.test.ts`,
  `AccountVatDefaultFieldHarness.svelte`, `vat-default.ts`, `vat-default.test.ts` (neufs)
- `frontend/src/lib/features/journal-entries/vat-lines.ts`, `vat-lines.test.ts` (neufs)
- `frontend/src/lib/features/vat-codes/vat-code-visibility.ts`, `vat-code-visibility.test.ts` (neufs)
- `frontend/src/lib/features/reports/GeneralLedgerView.svelte`, `JournalReportView.svelte`, `reports.types.ts`
- `frontend/src/lib/features/reports/GeneralLedgerView.vat-code.test.ts`, `JournalReportView.vat-code.test.ts` (neufs)
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/routes/(app)/accounts/+page.svelte`, `accounts-page.test.ts`, `accounts-mirror.test.ts`,
  `accounts-currency.test.ts`
- `frontend/tests/e2e/account-vat-default-reports.spec.ts` (neuf)
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`,
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, `sprint-status.yaml`, cette fiche

## Change Log

*(Historique de validation de la fiche mère `81-5-ligne-codee-saisie.md`, reporté tel quel : les renvois « AC-n » y désignent la numérotation de la mère.)*

- 2026-12-05 — fiche écrite (bmad-create-story) : 15 AC, choix C-5-1 à C-5-13, questions Q-5-1 à Q-5-6 ; trois modules ;
  signal de taille, découpe 5a / 5b proposée et non appliquée ; validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale de fiche, contexte frais ; rapport hors dépôt) : **0 CRITICAL,
  1 HIGH, 11 MEDIUM, 8 LOW** avant remédiation. HIGH — **H-1** : la génération « groupe sans ligne `tax` » doublait la
  TVA sans bruit sur une écriture relue, ou saisie à la main, qui porte sa TVA non codée sur le compte de TVA (AC-4,
  C-5-15). MEDIUM remédiés — M-1 préfixe `journal-entry-vat-*` non conforme à `lint-i18n-ownership` (dossier pluriel :
  `journal-entries-vat-*`, AC-13, C-5-16) ; M-2 gardes de `i18n-keys.test.ts` (table littérale des avertissements,
  provenance par appels littéraux, compteurs `sitesGabarit`/`sitesNonResolus`, AC-6, AC-13) ; M-3 jointure des rapports
  sans prédicat de société, et sites exacts (`COLONNES_DES_LIGNES`, `LIGNES_DU_COMPTE`, `RawLine`, `RawJoinedRow`,
  AC-12, C-5-17) ; M-4 clé `defaultVatCodeId` envoyée pour une société sans code (AC-11) ; M-5 assistant TVA achat
  sans scission, à `deductiblePct` < 100 (AC-9, C-5-18) ; M-6 propositions, statut et taux hors `inflight` et chargement
  au montage absent (AC-2) ; M-7 société non assujettie sans avis ni distinction de `reason` (AC-2) ; M-8 cycle de vie
  de la ligne générée incomplet — insertion, retrait, méthode changée, montant nul, base ambiguë, compte archivé,
  ligne `tax` manuelle (AC-4) ; M-9 « aucun appel neuf » contredit par le chargement des codes des pages, `includeInactive`,
  double point de chargement de la fiche `[id]`, tests de pages (AC-1) ; M-10 règle d'écart paraphrasée à côté de
  81-4b AC-5 (somme des lignes `tax`, `baseAmount` seule, AC-6) ; M-11 garde de l'AC-8 sous-définie (tableau de
  `docs/api-external.md` : inventaire du complément, AC-8). LOW remédiés — L-1 deux tests de `accounts.test.ts` et
  commentaire « 10 rôles » (AC-11) ; L-2 deux voies de `selectAccount` (AC-3) ; L-3 `tableColCount` 4 à 6 et colonne du
  grand livre par la mécanique « Justificatifs » (AC-1, AC-12) ; L-4 PNG du manuel et captures hors dépôt (AC-14) ;
  L-5 vecteurs lus plutôt que recopiés, module `vat-entry.svelte.ts` (T0, T3) ; L-6 rôle de réponse à quatre valeurs
  (AC-7) ; L-7 « Ligne n » au rang du formulaire (AC-6). L-8 **non remédié** (hors périmètre de la passe) : la ligne
  `81-5-ligne-codee-saisie` de `sprint-status.yaml` dit encore « découpe 5a/5b proposée, validation à lancer ». Taille :
  **non découpée** (C-5-14, déclencheur écrit). Valeurs grepées après chaque patch : `journal-entry-vat`, `5a`/`5b`,
  `aucun appel neuf`, `10 rôles`, `recopiée`. Statut inchangé (`drafted`) ; une passe P2 (autre modèle, contexte frais)
  est due.
- 2026-12-05 — **Validation P2** (passe P2, modèle B, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH,
  5 MEDIUM, 12 LOW** avant remédiation, tous remédiés sauf L-9. MEDIUM — **M-1** (recyclage de la M-2 de P1) : la fiche
  disait « aucune clé fabriquée par gabarit » en citant pour patron `vat-settings-labels.ts`, qui en est un (`:78`) et
  que trois tables de `i18n-keys.test.ts` déclarent, et nommait `clesDepuisTsMin` comme garde de cardinalité : un
  gabarit unique `journal-entries-vat-warning-`, déclaré à `SITES_GABARIT_ATTENDUS`, `MOTIFS_DYNAMIQUES`,
  `CARDINALITES`, `sitesGabarit` 14 → 15 (AC-6, AC-13, C-5-20) ; **M-2** (recyclage de la M-11) : la garde de l'AC-8 ne
  relevait que les lignes `` | `409` | `` du tableau, alors que les onze codes de ligne sont des `400` — tous statuts,
  tableau de la § 10 seul, liste `AUTRES_CODES_VAT` explicitée (AC-8, T0) ; **M-3** (recyclage de la H-1) : « une ligne
  sur le compte de TVA, codée ou non » bloquait la génération du second code d'une écriture dont la première ligne de
  TVA était relue, de l'assistant ou retouchée — seule une ligne **sans code** bloque (AC-4, Pièges, C-5-19 a) ;
  **M-4** (en partie recyclage de la M-8) : la paire de la scission sans cycle de vie (retouche, suppression, insertion
  de l'une des deux lignes) (AC-5, C-5-19 c) ; **M-5** (défaut d'origine) : un code proposé restait sur la ligne quand le
  compte changeait pour un compte sans défaut, un compte de TVA ou une proposition en échec — faux rattachement muet
  (AC-3, C-5-19 b). LOW remédiés — L-1 ordre des rôles différés (fin de `ACCOUNT_ROLES`, ordre de `AccountRole::ALL`,
  sans quoi le miroir ment) ; L-2 `FAMILLES_RESOLUES['account-role-']` en dur ; L-3 inscription au montage de l'E2E ;
  L-4 deux colonnes facultatives au grand livre, `colspan="3"` en dur du journal (`JournalReportView.svelte:112`) ;
  L-5 `\subsection` du manuel ; L-6 libellé d'un code par une seule fonction de la feature `vat-codes` ; L-7 rebond du
  statut vidé à l'envoi ; L-8 avertissement « aucune ligne de TVA » du serveur = `VAT_AMOUNT_DEVIATION`, `found`
  `0.00` (AC-9) ; L-10 mocks de `accounts-page.test.ts` ; L-11 recalcul sur un CHF changé sans geste ; L-12 outil MCP du
  grand livre inchangé. L-9 **non remédié** (écriture hors du périmètre permis de la passe) : la ligne de
  `sprint-status.yaml` (L-8 de P1). **Déclencheur de découpe (C-5-14)** : la sévérité **baisse** (P1 : HIGH ; P2 :
  MEDIUM), le signal « égale ou supérieure » n'est donc pas levé, et la story n'est pas découpée ; mais **quatre des cinq
  MEDIUM viennent des remédiations de P1** (M-1, M-2, M-3, en partie M-4), toutes dans la part 5a (AC-3 à AC-8, AC-13)
  — recyclage déclaré au Project Lead : si P3 rend un MEDIUM né des remédiations de P2, le déclencheur est atteint
  (sévérité égale, recyclage) et la découpe 5a / 5b se fait. Valeurs grepées après chaque patch : `codée ou non`,
  `409`, `gabarit`, `fabriqu`, `clesDepuisTsMin`, `après \`VatPayable\``, `i18nMsg(label`, `aucune ligne de TVA »`,
  `:113`/`:694` (citations corrigées en `:112`/`:695`). Statut inchangé (`drafted`) ; une passe P3 (autre modèle,
  contexte frais) est due.
- 2026-12-05 — **Découpage** (décision de l'orchestrateur, C-5-21, déclencheur écrit C-5-14) : la mère passe `split` ; cette fille reprend AC-11 et AC-12 de la mère (écran des comptes, grand livre et journal) et la part correspondante de ses AC-13 à AC-15 ; 81-5a reprend le formulaire. Choix C-5-21 et question Q-5-7 au registre. Statut `drafted` ; la boucle de validation de la fille reprend à sa passe P1 (autre modèle, contexte frais).
- 2026-12-05 — **Validation P3** (première passe sur la fille, numérotation continue ; passe P3, contexte frais ;
  rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 7 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1**
  (défaut d'origine, hérité de la mère) : le champ « Code TVA par défaut » s'affichait dès que la liste comptait un
  code ; or le jeu suisse est installé, actif, à toute société neuve (81-1a AC-9, `onboarding.rs:1216`) — le champ
  serait apparu à toute société non assujettie, contre le principe de la fiche et contre C-5-22 de 81-5a : critère par
  l'inscription TVA (`GET /vat-settings`), montage de l'E2E par une inscription (AC-1, Contexte, Pièges, AC-4, AC-5,
  C-5-25, Q-5-9) ; **M-2** (défaut d'origine) : « ou quand le compte porte déjà un défaut » affichait le champ quand
  la liste des codes avait échoué, sélecteur sans l'option du code posé — un `null` pouvait partir, contre C-5-8 ; et
  l'envoi « dès que le champ est affiché » s'écartait du patron du miroir (`mirror.ts:89-104`) : champ jamais affiché
  sur un échec de la liste, clé envoyée seulement si elle change, `vatDefaultFieldForCreate` / `ForUpdate` (AC-1, T2,
  Pièges) ; **M-3** (défaut d'origine) : le journal n'a pas d'en-tête, si bien qu'une « colonne « Code TVA » » n'y était
  ni nommée ni testable par l'E2E : cellule à `title` / `aria-label` (`reports-journal-vat-code`) et `data-testid`
  (AC-2, AC-3, AC-5) ; **M-4** (DRY) : les « quatre rôles de TVA » de l'écran des comptes auraient recopié
  `isVatAccountRole` de 81-5a — prédicat unique, ajouté par la première des deux filles (AC-1, T0, C-5-26). LOW — L-1
  libellés des rôles différés alignés sur la conception § 1.5 ; L-2 garde `i18n-libelle-en-dur.test.ts`
  (`CANDIDATES_ATTENDUES`, partition) nommée à l'AC-3 ; L-3 trois fichiers de test qui montent la page des comptes, et
  specs E2E des comptes et des rapports énumérées ; L-4 le SQL direct du test à deux sociétés pose aussi `vat_role` et
  `vat_group` (`chk_jel_vat_all_or_none`) ; L-5 citations (`:733-833`, `:836-938`, `ALL_COLUMNS` `:233`,
  `COLONNES_DES_LIGNES` `:505`, `plan-comptable.tex:24-47` et `:49`, `reports.types.ts:458`, trois tests de
  `accounts.test.ts`) ; L-6 le manuel ne nomme pas d'epic interne, *Modification d'un compte* ajoutée ; L-7
  `docs/api-external.md` dit aussi exports et outil MCP sans `vatCode`. **Recyclage** : aucun finding ne vient d'une
  remédiation de P1 ou P2 (tous d'origine, ou de la découpe pour M-4). Valeurs grepées
  après chaque patch : `compte un code`, `champ est affiché`, `société sans code`, `contre-prestations reçues)`,
  `deux tests`, `:242`, `:506`, `:24-49`, `:733-834`, `:836-942`, `« reçu »`, `:55-75`, `C-5-1 à C-5-2`, `Q-5-1 à Q-5-`
  (restes légitimes : entrées historiques de la mère). Statut inchangé (`drafted`) ; des MEDIUM ayant été remédiés dans
  la fiche, une passe P4 (autre modèle, contexte frais, ciblée possible sur cette remédiation) est due.
- 2026-12-05 — **Validation P4** (passe P4, contexte frais, relisant au code ce que la P3 a changé et alignant la fiche
  sur le prédicat de 81-5a ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 5 LOW** avant remédiation, tous
  remédiés. MEDIUM — **M-1** (alignement 81-5a, C-5-27) : l'AC-1 redisait la règle d'affichage de 81-5a en une seconde
  rédaction, sans la valeur `pending` (lecture des inscriptions en vol : non dite) ni le prédicat `showVatCodeField` :
  prédicat partagé, `registration` à quatre valeurs, « liste chargée » en conjonction, tableau de vérité testé ;
  **M-2** (défaut d'origine de P3, M-2) : « message du serveur sous le champ » pour `VALIDATION_ERROR` nommant
  `defaultVatCodeId` n'est pas réalisable — `AppError::Validation(String)` rend un code figé et aucun champ structuré
  (`errors.rs:194`), et la phrase voisine disait « refus de formulaire » : tout au pied du formulaire, branche par
  défaut des trois `catch` (`:289`, `:394`, `:434`) ; **M-3** (né de la remédiation P3 « liste chargée ») : « chargée
  avec la page » sans lieu ni états — l'effet de `loadAccounts` est relancé à chaque coche de `showArchived`
  (`:582-586`) : effet propre, patron de `loadCompany` (`:588-591`), deux lectures indépendantes à trois états ;
  **M-4** (défaut d'origine) : le geste nominal « choisir un rôle de TVA sur un compte qui porte un défaut » envoie le
  rôle et `defaultVatCodeId: null` ensemble, et 81-4a ne dit pas qu'elle juge l'état résultant : contrôle à T0, arrêt
  si refusé, retour au rôle sans restauration (C-5-28). LOW — L-1 `aria-label` sur une `<td>` (non pris en compte) :
  `title` et `<span class="sr-only">` ; L-2 clés neuves non nommées (champ, phrase, en-tête du grand livre ; *Aucun*
  réemploie `accounts-mirror-none`) et `data-testid` de la cellule du grand livre ; L-3 `isVatAccountRole` reçoit `null`
  pour `NO_ROLE` (`''`, `:94`) ; L-4 manuel : « au moins une inscription, de toute période » ; L-5 T0 et T2 nomment
  prédicat, tableau de vérité, chargement unique. Relus au code sans écart : citations des comptes (`:68`, `:271`,
  `:349-367`, `:351`), des rapports (`general_ledger.rs:233`, `:296`, `:505`, `:514`, `:1029` ; `journal_report.rs:57`,
  `:83`, `:223`), sites de construction (dix, recomptés par grep), jointure inoffensive de `focus_rank`, routes qui
  sérialisent sans transformer (`rapports.rs:562-567`), outil MCP (`grand_livre.rs:186`), colonnes du grand livre
  (`:232-251`) et `colspan="3"` du journal (`:112`), gardes i18n (`:1458`, `:1666`, `:561`, `:1078`), manuel
  (`:24`, `:49`, `:261`, `:309`, `:476`). **Recyclage** : M-3 vient de la remédiation P3 (M-2, « liste chargée »), M-1
  de la P4 de 81-5a ; M-2 et M-4 sont d'origine ; sévérité inchangée (MEDIUM), défauts distincts. Valeurs grepées après
  chaque patch : `sous le champ`, `chargée avec la page`, `aria-label`, `C-5-26`, `C-5-1 à C-5-2`, `quatre valeurs`
  (restes légitimes : entrées historiques). Statut inchangé (`drafted`) ; MEDIUM remédiés, une passe P5 (autre modèle,
  contexte frais) est due.
- 2026-12-05 — **Validation P5** (passe P5, contexte frais, relisant au code ce que la P4 a changé, au code de 81-4a
  commité sur sa branche (`00605f738`) et contre la fiche 81-5a après ses P6 à P8 ; rapport hors dépôt) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 4 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** (né de la remédiation P4, M-4, croisée
  avec la M-2 de P3) : le rôle de TVA vide l'état du champ, et `vatDefaultFieldForUpdate(account, selected)` ne savait
  pas si le champ était masqué ; sur un compte qui porte un défaut, liste des codes en vol ou en échec, un `null`
  partait — défaut retiré sur un échec de chargement, contre C-5-8 et contre le test « échec de chargement → clé
  absente » : paramètre `shown`, `{}` à champ masqué, refus `VAT_DEFAULT_ON_VAT_ACCOUNT` au pied du formulaire, test de
  page (AC-1, C-5-31). LOW — L-1 citation `AppError::Validation(String)`, `errors.rs:194`, remplacée par le chemin réel
  de 81-4a (`vat_code_reference_response`, `errors.rs:2087`, sans `details` ; `VAT_DEFAULT_ON_VAT_ACCOUNT`, `:6241`,
  `details.accountId`) ; L-2 `PUT` rôle de TVA + `null` constaté au code de 81-4a (`accounts.rs:1551`, `:895`) mais
  joué par aucun test de 81-4a : étape E2E (AC-1, AC-5) ; L-3 *Aucun* : `accounts-mirror-none` vaut « Keines » en
  de-CH, faux pour « der MWST-Code » — clé propre `accounts-vat-default-none` (AC-3, C-5-31 remplace C-5-28 d) ; L-4
  types : `number | null` à la modification seule (AC-1). Relus au code sans écart : prédicat `showVatCodeField`,
  `registration` à quatre valeurs et « liste chargée » (alignés sur 81-5a AC-1 et C-5-27, que C-0-5 garde), branches par
  défaut des trois `catch` (`:289`, `:394`, `:434` : `fxFieldErrorOf` ne capte que `FX_ACCOUNT_INVALID`,
  `mirrorFieldErrorOf` que `MIRROR_ACCOUNT_INVALID`), effets `:582-591`, `AccountRole::ALL` et `is_vat_account` de 81-4a
  (`account.rs:122-135`, `:158`), sites de `kesh-report` (`COLONNES_DES_LIGNES` toujours suivie de `LIGNES_DU_COMPTE`,
  `:583-584`, `:617-618`), dix sites de construction, aucun outil MCP du journal, gardes i18n (`:1458`, `:1666`, `:561`,
  `:1078`), routes de l'E2E (`lib.rs:369`, `:379`). **Recyclage** : M-1 naît de la remédiation P4 ; défaut distinct des
  précédents, sévérité inchangée (MEDIUM). Valeurs grepées après chaque patch : `accounts-mirror-none`, `errors.rs:194`,
  `AppError::Validation`, `ForCreate(selected)`, `ForUpdate(account, selected)`, `C-5-1 à C-5-28` (restes légitimes :
  entrées historiques de P4 et C-5-28 au registre). Statut inchangé (`drafted`) ; MEDIUM remédié, une passe P6 (autre
  modèle, contexte frais, ciblée possible sur cette remédiation) est due.
- 2026-12-05 — **Validation P6** (passe P6, contexte frais, relisant au code ce que la P5 a changé — C-5-31, le MEDIUM
  corrigé et ses LOW —, au code de 81-4a commité sur sa branche (`00605f738`, `23a8ebebb`) et contre la fiche 81-5a après
  sa P8 ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1**
  (défaut d'origine, DRY et testabilité) : le champ « Code TVA par défaut » s'ajoutait à deux dialogues sans composant ni
  sélecteur nommé, alors que le champ voisin (le compte miroir) est un composant à `idPrefix` et `data-testid`
  (`AccountMirrorField.svelte`) : deux blocs recopiés dans une page de 1070 lignes, et aucun sélecteur sur lequel écrire
  le test de page et l'E2E de l'AC-5 : `AccountVatDefaultField.svelte`, `data-testid` `{idPrefix}-dialog-vat-default` et
  `-hint`, fonctions d'envoi dans `features/accounts/vat-default.ts` (AC-1, T2, Dev Notes, C-5-32). LOW — L-1 `columnLabel`
  cité `:289` aux deux sites de la fiche, il est à `:269` (et `ALL_COLUMNS` à `:232`) ; L-2 les deux lectures (codes,
  réglages) se lançaient pour tout rôle, la consultation comprise, qui n'ouvre aucun dialogue : réservées à
  `canModify()` (AC-1, C-5-32) ; L-3 le Contexte disait « champ masqué, sauf sur un compte qui porte déjà un défaut » sans
  la condition « liste des codes chargée » de l'AC-1 et de C-5-31. Relus au code sans écart : C-5-31 (`shown` faux rend
  `{}` ; le `PUT` rôle de TVA + `null` passe, `accounts.rs:1551`, `:895` de 81-4a ; refus au pied du formulaire,
  `errors.rs:2087`, `:6241`, `details.accountId` seul), clé propre de *Aucun*, types (`accounts.types.ts:45`, `:115`,
  `:143`, `:87`, `:135`, `:185`), `ROLE_FALLBACK` et `FAMILLES_RESOLUES['account-role-']` (`:1666`), les trois tests de
  `accounts.test.ts`, `listVatCodes` / `codeLabel` de 81-1b (`vat-codes.api.ts:26`, `vat-codes-labels.ts:85`),
  `getVatSettings` (`vat-settings.api.ts:29`), lecture de `GET /vat-codes` et `/vat-settings` ouverte à tout rôle
  (`lib.rs:1356`, `:1360`), sites de `kesh-report` (`:233`, `:296`, `:505`, `:514`, `:1029`, `:57`, `:83`, `:131-175`,
  `:223`), dix sites de construction recomptés par grep, jointure inoffensive de `focus_rank`, colonnes du grand livre
  (`:232-263`), `colspan="3"` du journal (`:112`), contrainte `chk_jel_vat_all_or_none` de la migration de 81-4a, forme
  du `vat` de l'API (`codeId`, `role`, `group`) pour l'écriture codée de l'E2E, remise à zéro de `vat_registrations` par
  la réinitialisation des E2E (`TABLES_TO_TRUNCATE`, `backup.rs:130-131`), alignement sur 81-5a (`showVatCodeField`,
  `registration` à quatre valeurs, `isVatAccountRole(string | null)`). **Recyclage** : aucun finding ne vient d'une
  remédiation de P5 ; sévérité égale (P5 : un MEDIUM ; P6 : un MEDIUM), mais défaut distinct et d'origine, sans recyclage : le signal de découpe n'est pas levé (amendement du 2026-10-06, D5). Valeurs
  grepées après chaque patch : `:289`, `AccountMirrorField`, `canModify`, `C-5-1 à C-5-31`, `deux blocs` (restes
  légitimes : lignes de `catch` `:289` des entrées P4 et P5, qui citent le premier statement du bloc). Statut inchangé
  (`drafted`) ; la remédiation ne touche que la rédaction de l'AC-1 et de la liste des fichiers, une passe P7 (autre
  modèle, contexte frais, ciblée possible sur cette remédiation) est due.
- 2026-12-05 — **Validation P7** (passe P7, contexte frais, relisant au code ce que la P6 a changé — composant
  `AccountVatDefaultField`, `vat-default.ts`, `canModify()`, citations des colonnes — et la cohérence interne finale,
  au code de 81-4a (`00605f738`) et de 81-1b (`7fd39e700`) ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 1 MEDIUM,
  5 LOW** avant remédiation, tous remédiés sauf L-6. MEDIUM — **M-1** (défaut d'origine, dans l'étape E2E ajoutée par
  la P5, L-2) : le second compte de l'étape « rôle de TVA + `null` » n'avait pas de type, juste après un « compte de
  produit » ; or tout rôle autre que `DefaultRevenue` n'admet que l'actif ou le passif (`accepts_account_type`,
  `kesh-core/src/chart_of_accounts/mod.rs:175-180` ; `check_role_account_type`, `accounts.rs:108`) : sur un compte de
  produit, `400 ACCOUNT_ROLE_INVALID_FOR_TYPE`, et la seule preuve de bout en bout du `PUT` combiné ne prouvait rien —
  compte de passif, défaut admis (`:895`), rôles différés non singletons (AC-5, C-5-33 b). LOW — L-1 `ALL_COLUMNS` cité
  `:233` à l'AC-2, il est à `:232` (résidu de la L-1 de P6, corrigée aux seules Dev Notes) ; L-2 l'AC-3 plaçait les
  textes de l'écran des comptes « page de `routes/`, hors `features` », alors que le composant de P6 vit dans
  `features/accounts` (conforme : premier segment `accounts`, `keyBelongsToFeature`) ; L-3 les options du composant
  (codes actifs + code inactif posé) n'avaient pas de source : tirées de `value`, l'option inactive disparaissait au
  premier changement — propriété `current`, `vatDefaultOptions(codes, current)`, sans l'effet de vidage du miroir
  (AC-1, T2, C-5-33 a) ; L-4 `journal-line-vat-code` est posé sur toutes les lignes : le test vise la ligne codée (mode
  strict de Playwright) ; L-5 banc `AccountVatDefaultFieldHarness.svelte` nommé (patron du miroir, `value` lié). L-6
  **non remédié** (hors périmètre d'écriture de la passe) : la ligne `81-5b-…` de `sprint-status.yaml` dit encore
  « validation de la fille à lancer ». Relus au code sans écart : `AccountMirrorField.svelte` (`<select>` natif,
  `idPrefix`, `data-testid`), `mirror.ts:89-104`, `canModify()` `:576` et ses gardes `:627`, `:702`, effets `:582-591`,
  `ACCOUNT_ROLES` non filtré par type (`:783`, `:886`), `codeLabel` (`vat-codes-labels.ts:85`) et `listVatCodes`
  (`vat-codes.api.ts:26`) de 81-1b, `AccountRole::ALL` et `is_vat_account` de 81-4a, `columnLabel` `:269`,
  `colspan="3"` du journal (`:112`), règle de propriété des clés (`lint-i18n-ownership.js`). **Recyclage** : aucun
  finding ne naît d'une remédiation de P6 (L-1 en est un résidu de propagation, non un défaut introduit) ; sévérité
  égale (MEDIUM), défaut distinct et d'origine : signal de découpe non levé (D5). Valeurs grepées après chaque patch :
  `:233` (restes légitimes : `LedgerLine` `general_ledger.rs:233` et entrées historiques), `hors \`features\``,
  `second compte`, `current`, `Harness`, `C-5-1 à C-5-32` (reste légitime : entrée P6 et registre). Statut inchangé
  (`drafted`) ; MEDIUM remédié dans la rédaction de l'AC-5 et de l'AC-1 : une passe P8, dernière permise (autre
  modèle, contexte frais), est due.
- 2026-12-05 — **Validation P8** (huitième et dernière passe permise ; contexte frais ; rapport hors dépôt) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation, tous remédiés. LOW — **L-1** la ligne de `sprint-status.yaml` disait
  encore « validation de la fille à lancer » (L-8 de P1, L-9 de P2, L-6 de P7, non remédiés faute de permission) : état
  réel écrit ; **L-2** « seulement si une ligne du rapport en porte un » (AC-2) : le grand livre se sert par pages
  (`offset` / `limit`, `general_ledger.rs:987`), la colonne se décide donc sur la page reçue, comme « Justificatifs »
  (`GeneralLedgerView.svelte:248`) — précisé, sans règle neuve. Axes jamais relus, relus au code : compteurs i18n
  (`sitesTotal` 4317 `:1458`, `sitesNonResolus` 31, `relais` 6, `sitesGabarit` 14, `clesDepuisTsMin` 5 ; `conforme` 174 et
  `ecartee` 21 `:1078`, soit `CANDIDATES_ATTENDUES` 195 `:561` ; `FAMILLES_RESOLUES['account-role-']` `:1666-1670`),
  titres et lignes du manuel (`plan-comptable.tex:24`, `:49`, `:261` ; `rapports-comptables.tex:309`, `:476`), paragraphe
  des justificatifs de `docs/api-external.md:322` (patron de la phrase sur les exports CSV et PDF et l'outil MCP),
  liste fermée `docs/manual/chapitres.txt`. Relus au code, ce que la P7 a changé : `AccountMirrorField` / `mirror.ts:89-104`,
  `canModify()` `:576` et gardes `:627`, `:702`, `ACCOUNT_ROLES` `:783`, `:886`, `ALL_COLUMNS` `:232`, `accepts_account_type`
  et `AccountRole::ALL` à douze (commit `00605f738` de 81-4a, `account.rs:122-135`), onze sites de construction de
  `kesh-report` recomptés par grep (`general_ledger.rs:1029`, `:1186` ; `journal_report.rs:223` ; `csv.rs:1792`, `:1963`,
  `:2167` ; `pdf.rs:2930`, `:3580`, `:3592`, `:3635` ; `benches/export.rs:163`, `:175`), `vat_codes.company_id` et `code`
  (migration `20261203000001`). **Recyclage** : aucun ; sévérité en baisse (P7 : un MEDIUM ; P8 : aucun). **À recontrôler
  au T0** (ligne et prémisse ; aucun MEDIUM remédié en P8, liste de précaution) : (1) 81-4a et 81-1b fusionnées,
  `AccountRole::ALL` à douze dans l'ordre de la fiche (`account.rs:122-135` valent au commit `00605f738`, non à
  `b293a4a8c`, où `ALL` en compte dix) ; (2) `PUT` rôle de TVA + `defaultVatCodeId: null` accepté (`accounts.rs:1551`,
  `:895` de 81-4a) ; (3) `codeLabel` (`vat-codes-labels.ts:85`) et `listVatCodes` (`vat-codes.api.ts:26`) présents dans la
  feature `vat-codes`, absente de la branche de la fiche ; (4) `isVatAccountRole` et `showVatCodeField` de 81-5a présents,
  signatures `(string | null)` et `{ carriesCode, hasActiveCode, registration }` ; (5) `sitesTotal` 4317, `conforme` 174,
  `CANDIDATES_ATTENDUES` 195 relus avant d'écrire ; (6) citations de `+page.svelte` (`:68`, `:271`, `:349-367`, `:576`,
  `:588-591`, `:733`, `:836`), de `general_ledger.rs` (`:233`, `:296`, `:505`, `:514`, `:1029`) et de `journal_report.rs`
  (`:57`, `:83`, `:131-175`, `:223`) ; (7) lecture des codes et des réglages TVA ouverte à tout rôle (`lib.rs:1356`,
  `:1360`). Valeurs grepées après chaque patch : `rapport **rendu**`, `validation de la fille à lancer`. Statut
  inchangé (`drafted`) ; validation terminée au plafond de huit passes, sans MEDIUM à recontrôler.
- 2026-12-05 — **Développement** (bmad-dev-story, l'agent de développement) : étape 0 relue au code (Dev Agent Record,
  points 1 à 7, lignes lues citées ; écarts : compteurs i18n de départ 4409 / 204, `isVatAccountRole` et
  `showVatCodeField` absents, créés ici). Tests d'abord, constatés rouges, puis le code (commits `9f7ff58b1` code,
  `ef2cb75cf` docs, `f7e566cf8` et `f7022ad7e` spec E2E). Interrompu puis repris à zéro sur demande de l'orchestrateur
  (81-1c suspendue, C-0-9). Gates : nextest complète 7629/7629 (20 ignorés), clippy et fmt verts, gate frontend
  vert (7162 tests), E2E partiel 37/37. Choix C-5b-dev-1 à C-5b-dev-8. Statut `review`.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A ; contexte frais, lecture seule) : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 8 LOW. Remédiation (prémisse relue au code de chaque finding) : **corrigés, lot unique des LOW du
  périmètre** — L-1 (manuel : « Un compte — hors compte de TVA — peut porter un code TVA par défaut, en pratique un
  compte de produit ou de charge », conforme à `isVatAccountRole` et à `check_default_vat_code_in_tx`) ; L-3 (journal :
  largeur fixe `w-16` sur la cellule du code, débits et crédits alignés d'une écriture à l'autre, capture 04 refaite et
  relue) ; L-5 (test de page : refus `VALIDATION_ERROR` nommant `defaultVatCodeId` à la création, message au pied du
  formulaire) ; L-6 (E2E : `data-testid="ledger-column-{id}"` sur les en-têtes du grand livre, assertion du `title` par
  expression régulière sur le code seul, plus aucune assertion de texte traduit) ; L-7 (AC-5 aligné sur le chemin réel
  des captures, `81-5b/captures/`). **Rejeté** : L-2 (décision de l'orchestrateur : la fiche 81-5a sort dans la même
  release, la phrase du manuel reste). **Renvoyés en issue** : L-4 (code inactif non distingué dans la liste, déjà noté
  C-5b-dev-4), L-8 (champ offert sur un compte non postable ou miroir). Production touchée : `GeneralLedgerView.svelte`
  (attribut `data-testid`), `JournalReportView.svelte` (classe de largeur) ; aucun Rust. Valeurs grepées :
  `tva15b/captures` (aucune autre occurrence), `thead th` + `hasText: 'Code TVA'` (E2E). Gates : gate frontend vert
  (check, lint-i18n-ownership, Vitest 7163/7163 en 410 fichiers, build) ; E2E partiel `account-vat-default-reports`,
  `accounts`, `reports` 27/27 ; nextest non rejouée (aucun Rust touché).

## Correspondance avec la fiche mère

| Cette fiche | Fiche mère |
|---|---|
| AC-1 (comptes) | AC-11 |
| AC-2 (rapports) | AC-12 |
| AC-3 (textes) | AC-13, part des comptes et des rapports |
| AC-4 (manuel) | AC-14, chapitres du plan comptable et des rapports |
| AC-5 (tests, E2E, captures) | AC-15, part des comptes et des rapports |
| — (à 81-5a) | AC-1 à AC-10 ; part du formulaire des AC-13 à AC-15 |

Les renvois « AC-n » du corps de cette fiche suivent la numérotation de **cette** fiche (les rapports de validation de la mère citent celle de la mère).

### Clôture de la revue de code (2026-12-05)

Revue de code P1 complète (modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW ; lot des LOW du périmètre (L-1, L-3, L-5, L-6, L-7) au commit `4faad13b4`, L-2 rejeté (81-5a sort dans la même release), L-4 et L-8 en issues. P2 ciblée sur ce lot : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW (alignement des montants du journal, expression régulière non échappée d'un E2E), portés en issues. Boucle close sur une passe sans rien au-dessus de LOW. Prompts versionnés hors dépôt (`81-5b-review-p1.md`, `81-5b-review-p2.md`). Statut `done`.
