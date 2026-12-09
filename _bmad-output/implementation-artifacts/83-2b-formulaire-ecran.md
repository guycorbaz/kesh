# Story 83-2b — Le formulaire : l'écran du décompte

Status: done

<!-- Fille de 83-2 (`83-2-formulaire-ecran-pdf.md`, découpage C-2-1), écrite par bmad-create-story le 2026-12-06 en
autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en validation, 83-2a à développer). Lignes citées : ce commit.
Validation P1 : lignes recontrôlées à la tête `8b9957951` (aucun changement de `frontend/`, `crates/` ni `docs/`
depuis) ; la fiche suit les filles 83-1a et 83-1b (et non plus la mère 83-1, découpée) et 83-2a validée P1. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective**,
je veux **un écran *Décompte TVA* qui me montre, pour l'année et la période que je choisis, le formulaire de l'AFC
rempli depuis mes livres, et, pour chaque chiffre, les lignes du grand livre qui le font**,
afin de **reporter mon décompte en confiance, de trouver d'un clic l'écriture derrière un montant, et de voir ce que
Kesh n'a pas pu compter**.

- Epic **83**, fille **b** de 83-2. **Aucune migration**, aucun changement de l'API. Modules : `frontend`,
  `kesh-i18n` (catalogues), `docs/manual/fr`, et la garde G33 (`kesh-api/tests`, extension) — sous le seuil.
- L'ancien onglet *Rapports* → *TVA* **reste** dans cette story ; il disparaît en 83-6 (partie A — ex-83-2c, C-0-8),
  qui pose aussi la redirection de `/reports?tab=vat` vers `/vat` (83-6 AC-4, C-2-10, Q-2-4) : rien à faire ici,
  sinon que `/vat` sans paramètre ouvre la période par défaut (AC-3), cible de cette redirection.
- Dépend de **83-1a** (le type `FormulaireTva`, `CHIFFRES_DU_FORMULAIRE`, les constantes `CHIFFRE_*`,
  `CodeAvertissementFormulaire::ALL`, `MotifFormulaireIndisponible::ALL`), de **83-1b** (les routes
  `GET /api/v1/vat-periods/{year}` et `…/{period}/form`, leurs refus) et de **83-2a** (l'export, les clés
  `vat-form-*` du PDF, `cle_du_titre_d_avertissement`, G33 (a) à (d), `CHIFFRE_TOTAL_IMPOT_DU`,
  `CHIFFRE_TOTAL_IMPOT_PREALABLE`) ; et, par l'ordre de développement C-0-9 (83-1a, 83-1b, 83-2a, **83-4a**, 83-2b),
  de **83-4a** (ses deux codes d'avertissement et leurs titres, AC-6) ; tableau exact en § *Dépendances*.

## Critères d'acceptation

### La page et la navigation

**AC-1 — Une page `/vat`, *Mensuel* → *Décompte TVA*** (C-2-8). Route SvelteKit `frontend/src/routes/(app)/vat/`
(`+page.svelte`, `+page.ts` avec `ssr = false`, patron `routes/(app)/settings/vat/+page.ts` **sans** sa redirection
de rôle), **tous rôles** (comme les routes de 83-1b, AC-7). Entrée de navigation dans le groupe `mensuel` de
`routes/(app)/+layout.svelte:139-150`, **après** *Rapports* (`:150`) : `{ i18nKey: 'nav-vat-form', fallback:
'Décompte TVA', href: '/vat' }` (clé `nav-vat-form` dans les quatre catalogues), dans `items` (visible de tous les
rôles), non dans `comptableOnly`. Titre d'onglet : `<svelte:head><title>` dans `+page.svelte` (`vat-form-title` —
« Décompte TVA »), exigé par l'inventaire `routes/(app)/titres-d-onglet.test.ts`. La vue vit dans
`frontend/src/lib/features/vat-form/` ; clés `vat-form-*` seulement (règle de `frontend/scripts/lint-i18n-ownership.js`
— les libellés d'autres dossiers s'obtiennent par **leurs fonctions exportées**, jamais par leurs clés : voir AC-4).
**Fichiers** (C-2-30, points d'extension exigés par la mère et par 83-3b) : `VatFormScreen.svelte` (la vue : choix,
en-tête, formulaire, place de la concordance, exports), `VatFormWarnings.svelte` (le bloc des avertissements, AC-6),
`VatFormBoxDetail.svelte` (le détail d'un chiffre, AC-7), `VatFormUncounted.svelte` (les lignes non comptées, AC-8),
`VatFormLinesTable.svelte` (le tableau de lignes commun à AC-7 et AC-8, une seule définition des colonnes et des
liens), `vat-form.api.ts`, `vat-form.types.ts`, `vat-form-labels.ts`, `vat-form-url.ts`, `vat-form-sum.ts` (la somme
décimale du pied des détails, AC-7 ; C-2-34). **Surface exportée pour 83-3b** (elle les réemploie, 83-3b AC-4, AC-8,
AC-9 ; aucune ne les récrit) : `vatFormWarningTitle(code)` (le titre d'un code d'avertissement, le code brut s'il est
inconnu), `sumAmounts(valeurs)` (AC-7) et le type `VatFormPeriod` de `vat-form.types.ts` (le champ `period` de la
réponse de `…/form`).

**AC-2 — L'état dans l'adresse** (patron Epic 55 : `lib/features/reports/reports-url.ts`, deux fonctions pures).
`vat-form-url.ts` : `parseVatFormUrl(searchParams)` et `buildVatFormSearch(state)`, ordre canonique `year`, `period`,
`box`, `rate` ; `year` entier de 1000 à 9999, `period` entier positif sûr (`parsePositiveSafeInt`,
`lib/shared/navigation/positive-int.ts:13`), `box` entier de 100 à 999, `rate` décimal positif (`8.10`, `8.1`), écrit
dans l'adresse sous la forme que rend l'API et **comparé par valeur** (`8.1` désigne la ligne de taux `8.10`) ;
`rate` sans `box`, `box` sans `period`, `period` sans `year` → ignorés ; chacun jugé seul, invalide → absent, adresse
normalisée par `goto('?…', { replaceState: true, keepFocus: true, noScroll: true })` sans entrée d'historique (patron
`routes/(app)/reports/+page.svelte:1180`) ; `rate` se **garde en chaîne** à la lecture (`8.10` ne devient pas `8.1`, sans
quoi l'aller-retour casserait) ; `build(parse(u)) === u` pour toute adresse canonique (tests par
exemples, au patron des tests « aller-retour » de `reports-url.test.ts:92`, `:233` — le dépôt n'a pas de bibliothèque
de tests de propriété). Changer d'année ou de période **pousse** une entrée d'historique (Retour revient à la période
précédente) ; changer d'année choisit la période par défaut **de cette année** (règle de l'AC-3 restreinte à elle) ;
ouvrir le détail d'un chiffre en pousse une. **Le formulaire se relit à chaque changement du couple (`year`,
`period`), et seulement alors** (C-2-35 ; aucun cache : revenir à une période déjà vue la relit) : ouvrir, fermer ou
changer le détail (`box`, `rate`) ne relit rien, car chaque lecture de `…/form` écrit une trace `report.generated`
(83-1b AC-7). **Réponse tardive ignorée** : toute réponse de `…/form` dont le couple (`year`, `period`) n'est plus
celui de l'état courant quand elle arrive est ignorée (ni affichée, ni écrite dans l'adresse) ; de même toute réponse
de `GET /vat-periods/{year}` **demandée par le sélecteur d'année** dont l'année n'est plus l'année de l'état. **La
recherche de la période par défaut de l'AC-3 ne se garde pas ainsi** : elle tourne quand l'adresse n'a **pas** de
`year` et lit d'autres années que celle de l'état (qui n'en a pas encore) ; une garde « année de la réponse = année de
l'état » la rendrait aveugle à toutes ses réponses. Elle se garde par une **recherche en cours** (un jeton, ou un
`AbortController`) que **tout choix posé entre-temps** — année ou période, par l'utilisateur ou par l'adresse (Retour
compris) — invalide : ses réponses sont alors ignorées et elle n'écrit rien dans l'adresse. Tests Vitest : ouvrir puis
fermer deux détails n'ajoute aucun appel à `…/form`, changer de période en ajoute un ; deux changements rapides de
période, la première réponse arrivant la dernière → seule la seconde s'affiche ; de même pour deux changements rapides
d'année et leurs listes de périodes ; **sans `year` dans l'adresse**, la recherche lit bien plusieurs années (la plus
récente sans période disponible, puis la suivante) et s'arrête à la première qui porte une période disponible close
(AC-3) ; **la plus récente n'ayant qu'une période provisoire**, la recherche lit aussi la précédente et choisit sa
période close (non la provisoire) ; **aucune période close dans aucune année** → la provisoire la plus récente ; **un choix de période posé
pendant que la recherche attend une réponse** → la réponse tardive n'écrit rien dans l'adresse. Retour depuis une écriture ouverte par un lien du détail ramène au
**même** détail, défilement compris (`installReturnScroll`, posé une fois par `routes/(app)/+layout.svelte:42` :
rien à installer, le détail se rouvre depuis l'adresse). Une adresse partagée ouvre le même état.

**AC-3 — Choix de l'année et de la période** (C-2-9). Années : celles de `GET /vat-settings` (`years[].year`,
`getVatSettings`, `lib/features/vat-settings/vat-settings.api.ts:29` — réemployée, non recopiée), décroissantes.
Périodes : `GET /api/v1/vat-periods/{year}` (83-1b AC-3 : `{ year, method, periodicity, consideration,
roundPayableTo5ct, periods: [{ number, calendarFrom, calendarTill, from, till, provisional, available,
unavailableReason }] }`), une option par période, libellée par la périodicité **de l'année** (champ de tête
`periodicity`, non d'une période) : clé `vat-form-period-<périodicité en kebab>` de 83-2a (`half_yearly` →
`vat-form-period-half-yearly`), variables `{ $number }`, `{ $year }` (« 2e trimestre 2025 »), rendue par la seule
fonction `vatFormPeriodLabel(periodicity, number, year)` de `vat-form-labels.ts` (AC-12) ; une période **non
disponible** (`available: false`) reste listée, **désactivée**, avec son motif (`unavailableReason`, libellé de
l'AC-9). **Sans `year`/`period` dans l'adresse** : la période disponible **la plus récente dont le dernier jour est
passé** (`provisional: false`) de l'année la plus récente qui en a une ; à défaut, la plus récente des périodes
disponibles (provisoire) ; à défaut (aucune période disponible dans aucune année : TDFN, taux forfaitaire,
contre-prestations reçues, ou aucune inscription), l'année la plus récente **non future** (sinon la plus récente) et
sa dernière période commencée (sinon la première), affichée **sans appel** de `…/form`, avec son motif (AC-9) ; aucune
année réglée : l'état de l'AC-9. Les listes de périodes se lisent année par année, de la plus récente à la plus
ancienne (au plus une lecture par année réglée) ; la recherche **s'arrête à la première année qui porte une période
disponible close** (`available: true`, `provisional: false`) — une réponse reçue ne suffit pas : une année dont les
seules périodes disponibles sont provisoires (cas de janvier, l'année neuve n'ayant que sa première période en cours)
ne l'arrête pas, elle retient la plus récente période provisoire rencontrée comme premier repli et passe à l'année
précédente ; sans période close dans aucune année, le premier repli s'applique, puis le second (toutes les années
lues). Le choix par
défaut s'écrit dans l'adresse par `replaceState`. Une `year` d'adresse absente des années réglées est traitée comme
une adresse sans `year` (normalisée). Les deux sélecteurs ont un `<label>` (accessibilité, axe à zéro violation).

### Le formulaire

**AC-4 — Les chiffres et leurs libellés** (C-2-13). `GET /api/v1/vat-periods/{year}/{period}/form` (83-1b AC-7) ;
la vue rend trois sections (mêmes intitulés que le PDF de 83-2a : `vat-form-section-turnover`, `-tax`, `-other`),
**réparties comme au PDF** (83-2a AC-4) : I = les éléments de `figures` qui précèdent le premier chiffre de la
section II, II = de celui-ci aux chiffres de la section III exclus, III = les chiffres « autres flux de fonds » ; les
**bornes** sont des constantes nommées de `vat-form-labels.ts` (`VAT_FORM_TAX_SECTION_FIRST_BOX`, miroir de
`CHIFFRE_PREALABLE_CHARGES` ; `VAT_FORM_OTHER_FLOWS_BOXES`, miroir des `CHIFFRE_*` de 900 et 910), gardées par G33
(e) — **aucun seuil numérique** (« inférieur à 300 ») dans la vue :
- **I. Chiffre d'affaires** : les éléments de `figures` de la section I, dans leur ordre ;
- **II. Calcul de l'impôt** : `suppliesPerRate`, puis `acquisitions` (chiffre, catégorie et taux, base, impôt) —
  quand un chiffre d'acquisition porte **plusieurs** taux, ses lignes restent par taux (détail du calcul) et une
  mention suit la dernière, `vat-form-acquisition-mixed-rates` (« taux différents réunis », clé de 83-2a) avec la
  phrase `vat-form-acquisition-single-line` (« Le portail n'en reçoit qu'une ligne : elle figure au PDF et au
  XML. ») ; l'écran **ne calcule pas** cette ligne unique, que seule la crate écrit (`merge_acquisitions`, 83-2a
  C-2-23 ; consigne de l'epic « 383 agrégé », C-2-33) — **399** (`totals.taxDue`), les éléments de `figures` de la section II hors 500 et 510 (400 à 420), **479**
  (`totals.inputTax`), puis **500** ou **510** — celui des deux qui n'est pas nul, **500 à zéro** si les deux le sont
  (règle du PDF, 83-2a AC-4) — et, si `roundPayableTo5ct`, la ligne `vat-form-payable-rounded`
  (`totals.payableRounded`, **valeur absolue**, comme au PDF) ;
- **III. Autres flux de fonds** : les éléments de `figures` de la section III.
Chaque ligne : le **numéro du chiffre**, son **libellé**, le montant (`formatReportAmount`,
`lib/features/reports/reports.api.ts:310`, montants suisses). Libellés par `vat-form-labels.ts`, **une table par
sorte** : un chiffre d'un code → `formBoxLabel` (`lib/features/vat-codes/vat-codes-labels.ts:59`) ; un total propre
au formulaire → `VAT_FORM_BOX_LABELS` (`vat-form-box-<n>`, 200, 289, 299, 399, 479, 500, 510, clés de 83-2a) ; une
ligne 3xx ou 38x → `vatCategoryLabel` (`lib/shared/utils/vat-category-label.ts:18`) et le taux (une catégorie sans clé
s'affiche telle quelle, comme au PDF). En-tête de la vue : la méthode (`vatMethodLabel`,
`lib/shared/utils/vat-method-label.ts:31`), la périodicité et le mode (`periodicityLabel`, `considerationLabel`,
`lib/features/vat-settings/vat-settings-labels.ts:83`, `:97` — réemployées, non recopiées ; les types `VatMethod`,
`VatPeriodicity`, `VatConsideration` s'importent de `vat-settings.types.ts:9-11`), et les bornes assujetties de la
période (`period.from`–`period.till`, forme suisse) quand elles diffèrent des bornes calendaires. Libellés **dans les
quatre langues** (catalogues) ; test Vitest qui rend la vue avec les messages allemands (catalogue `de-CH` chargé dans
le test) et lit un libellé allemand. Aucun numéro de chiffre en dur dans la vue ni dans les composants : les lignes
viennent de la réponse, les totaux et les bornes des **constantes nommées de `vat-form-labels.ts`, chacune déclarée
sur une seule ligne** (lisible par G33 (e), AC-12 ; un nombre : `export const VAT_FORM_BOX_TAX_DUE = 399;`, une
liste : `export const VAT_FORM_TOTAL_BOXES: readonly number[] = [289, 299, 500, 510];` — **sans** `as const`, que le
motif de `liste_sur_une_ligne`, `textes_coherents.rs:2872-2876`, terminé par `];`, ne lirait pas) :
`VAT_FORM_BOX_TAX_DUE` (399), `VAT_FORM_BOX_INPUT_TAX` (479), `VAT_FORM_BOX_PAYABLE` (500), `VAT_FORM_BOX_CREDIT`
(510), `VAT_FORM_TAX_SECTION_FIRST_BOX` (400), `VAT_FORM_OTHER_FLOWS_BOXES` (900, 910) et **`VAT_FORM_TOTAL_BOXES`**
(289, 299, 500, 510 : les totaux du formulaire, qui ne reçoivent aucune contribution et ne sont pas des boutons,
AC-7). Côté écran, ces nombres ne s'écrivent que dans ces constantes et dans les clés de `VAT_FORM_BOX_LABELS`, toutes
gardées par G33 (e) (C-2-34). `VAT_FORM_BOX_LABELS` porte les totaux, plus 200 (qui reçoit des contributions, donc
bouton), 399 et 479. Les lignes 3xx et 38x réemploient les clés de 83-2a `vat-form-supply-rate` et
`vat-form-acquisition-rate` (variable `{ $category }` : le libellé de `vatCategoryLabel`), et les en-têtes de colonnes
des sections I à III les clés `vat-form-column-box`, `-rate`, `-base`, `-tax`, `-amount` de 83-2a. L'en-tête de la vue
est une ligne de valeurs : la méthode (légende `vat-form-header-method`), la périodicité et le mode (libellés
réemployés, sans légende propre), les jours inscrits (légende `vat-form-header-registered-days`) quand ils diffèrent
des bornes calendaires. Aucun `{@html}` dans le dossier : journal, libellé d'écriture et intitulé de compte sont des
données de l'utilisateur, rendues échappées (`grep -rn '@html' frontend/src/lib/features/vat-form` vide, au Dev Agent
Record).

**AC-5 — « Provisoire ».** Si `period.provisional` : un bandeau `role="status"` en tête du formulaire
(`vat-form-provisional`, clé de 83-2a), et le titre de la période (le libellé de `vatFormPeriodLabel`, AC-3, jamais
un second site de la clé composée) suffixé « (provisoire) » (`vat-form-period-provisional-suffix`). Test Vitest : présent si et seulement si `provisional`.

**AC-6 — Les avertissements** (C-2-21). Si `warnings` n'est pas vide : un bloc **en tête** (`VatFormWarnings.svelte`),
`role="alert"` s'il y a au moins un avertissement `blocking`, `role="status"` sinon. Une ligne par **code** présent,
dans l'ordre de `CodeAvertissementFormulaire::ALL` (table de `vat-form-labels.ts`, même ordre) : son titre (clé
`vat-form-warning-<suffixe>` de 83-2a, en kebab minuscule, **sans variable** — le suffixe est celui de
`cle_du_titre_d_avertissement`, table `VAT_FORM_WARNING_LABELS` code → `[suffixe, repli]`, patron
`VAT_SETTINGS_WARNING_LABELS`, `vat-settings-labels.ts:27`) et le **nombre d'avertissements** de ce code — non le
nombre de lignes : un avertissement peut ne nommer aucune ligne (`lineId` facultatif, 83-1a C-1a-7) ; avec un
bloquant, la phrase `vat-form-pdf-not-fileable` (« … à corriger avant le dépôt »). Chaque ligne de code se déplie
en **une entrée par avertissement** : sa date et sa catégorie s'il en porte, et, si `lineId` désigne une ligne de
`lines`, le lien vers son écriture (`EntryLink`) ; un avertissement sans ligne de `lines` (ligne étrangère, débordement)
le dit (`vat-form-warning-no-line`, « ne vise aucune ligne du formulaire »). Le lien « voir les lignes non comptées »
(`vat-form-warning-show-uncounted`) ne s'affiche que pour un code **bloquant** et ouvre la section de l'AC-8 ; un code
non bloquant (`VAT_FORM_DECLARED_BASE_IGNORED` : ligne comptée ; `VAT_FORM_FOREIGN_LINE_IGNORED` : ligne écartée du décompte suisse, absente de `lines` — d'où « ne vise aucune ligne du formulaire » — ; et les deux codes
de 83-4a, `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` et `VAT_FORM_CORRECTION_NEGATIVE`, non bloquants, 83-4a AC-4 et AC-5)
n'y renvoie pas. Un
code inconnu de la table (code ajouté au serveur sans libellé, cas que G33 (f) interdit) s'affiche sous son code brut,
jamais masqué ; le titre d'un code s'obtient par la fonction exportée `vatFormWarningTitle(code)` (table
`VAT_FORM_WARNING_LABELS`, elle aussi **exportée** (AC-12), clé `vat-form-warning-<suffixe>`), que 83-3b réemploie. **Ordre de développement C-0-9** : 83-4a est développée **avant** 83-2b (83-1a, 83-1b, 83-2a, 83-4a, 83-2b) ; à
l'étape 0, `CodeAvertissementFormulaire::ALL` compte donc **huit** codes (les six de 83-1a AC-9 et, de 83-4a,
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` et `VAT_FORM_CORRECTION_NEGATIVE`, dont 83-4a AC-10 pose les titres
`vat-form-warning-non-deductible-not-split` et `vat-form-warning-correction-negative` aux catalogues) et la table
`VAT_FORM_WARNING_LABELS` porte **huit entrées d'emblée** ; 83-4a ne touche pas le frontend (G33 (f) n'est jamais
rouge). Si l'étape 0 trouve `ALL` à six (ordre rompu), la table porte six entrées, `MOTIFS_DYNAMIQUES['vat-form-warning-']` six
suffixes (AC-12), et 83-4a ajoute les siennes aux deux (G33 (f) et la couverture des clés rougissent sinon), ce que le
développement note au Change Log. 83-3b ajoute à ce composant les messages détaillés à variables de ses
codes (autres clés, C-2-21) sans le réécrire : l'entrée d'un avertissement est rendue en un seul endroit du composant
(un bloc `{#each}` par code, une entrée par avertissement), où 83-3b ajoute un import et une balise
(`VatFormWarningDetail`, appelée pour ses deux codes, 83-3b AC-9) ; aucune propriété ni `snippet` d'extension n'est
posé ici (il resterait vide et non exercé). Tests Vitest : bloquant → `alert` et lien vers les lignes non comptées ; non bloquant seul → `status`,
sans ce lien ; aucun → pas de bloc ; deux avertissements d'un code dont un sans `lineId` → « 2 » et deux entrées ; un
code de 83-4a (non bloquant) rendu sous son titre, sans lien vers les lignes non comptées.

**AC-7 — Le détail d'un chiffre** (C-2-15). Chaque montant de chiffre **qui reçoit des contributions** — les
éléments de `figures` hors de `VAT_FORM_TOTAL_BOXES` (AC-4 : 289, 299, 500, 510 ; **200 est un bouton**), chaque ligne
de `suppliesPerRate` et d'`acquisitions` — est un **bouton** (nom accessible : numéro et libellé du chiffre) qui ouvre,
sous le formulaire, le détail de ce chiffre (`VatFormBoxDetail.svelte` ; `box`, et `rate` pour une ligne 3xx/38x,
dans l'adresse). Les totaux (`VAT_FORM_TOTAL_BOXES`, et 399 et 479, qui ne sont pas des éléments de `figures`) ne sont
pas des boutons. Le détail liste, dans l'ordre de
`lines`, les lignes dont une contribution porte ce chiffre (et ce taux), avec (`VatFormLinesTable.svelte`) : date
(forme suisse, `formatSwissDate`, `lib/shared/utils/swiss-date.ts:67`), **numéro d'écriture lié** (`EntryLink`,
`lib/shared/navigation/EntryLink.svelte`, `entryId` et `lineId` : l'écriture s'ouvre, la ligne surlignée), journal
(tel que rendu par l'API, comme au grand livre, `GeneralLedgerView.svelte:566`), compte (numéro et intitulé), code TVA,
rôle (`vat-form-role-base`, `vat-form-role-tax`), débit, crédit, base déclarée, libellé, et la **contribution** à ce
chiffre. Pour une ligne 3xx ou 38x, la contribution se lit en **deux colonnes**, *base* et *impôt* (les deux
`part`), et le pied porte **deux totaux**, égaux à `base` et `tax` de la ligne de `suppliesPerRate`/`acquisitions` ;
pour un autre chiffre, une colonne et un total égal au montant du chiffre. Assertion Vitest : somme des
contributions affichées = montant(s) du chiffre, sur une fixture à deux taux, une ligne à deux contributions (200 et
303 base) et une ligne `tax` de 303 — plus **deux lignes `tax` pour une même base** (consigne de l'epic : plusieurs
lignes de TVA par base) et deux formulaires dont les chiffres diffèrent (302 et 303 : aucun numéro 3xx n'est écrit dans
la vue, les chiffres viennent de la réponse). La **contribution d'une ligne** à un chiffre est la somme de ses
contributions de ce (chiffre, taux, part). Somme **décimale exacte** : `sumAmounts(valeurs: string[]): string | null`
(`vat-form-sum.ts`, la seule du dossier, exportée pour 83-3b), faite en unités de 1/10 000 par `parseUnits` et
`formatUnits` de `lib/features/reconciliation/group-settlement.ts:38`, `:57` (réemployées, jamais de flottant ; il
n'existe aucune aide de ce genre sous `lib/shared/utils/`), rendue par **`formatUnits(somme, 4)`** — jamais par le
défaut à deux décimales, qui arrondit (`:57`) — puis affichée comme tout montant de l'écran (`formatReportAmount`, qui arrondit à deux décimales à l'affichage, comme
le chiffre qu'elle contrôle : la somme et le chiffre sont égaux **en valeur**, donc au même arrondi d'affichage) ; une
liste vide donne `"0.0000"` ; l'assertion
de Vitest compare **par valeur** (`parseUnits` des deux côtés), non par chaîne (`"12.5000"` contre `"12.50"`) ; une
valeur illisible (plus de quatre décimales) rend `null` et le pied affiche un tiret, sans plantage (test) : elle
s'affiche, ne remplace aucun chiffre. Un détail vide (chiffre à zéro) dit `vat-form-detail-empty`. Fermer le détail retire `box`/`rate` de
l'adresse ; un `box`/`rate` d'adresse qui ne désigne aucun chiffre du formulaire est retiré (`replaceState`). 83-3b
ajoute à ce composant le motif des 410/415/420 sans le réécrire.

**AC-8 — Les lignes non comptées.** Une section repliée par défaut (`VatFormUncounted.svelte`),
`vat-form-uncounted-title` (« Lignes codées non comptées »), liste les `lines` **sans contribution**, mêmes colonnes et
mêmes liens que l'AC-7 (sans colonne de contribution), chacune avec, **s'il en existe**, le titre du ou des
avertissements qui la nomment (`warnings[].lineId`) ; une ligne sans contribution qu'aucun avertissement ne nomme porte
la mention `vat-form-uncounted-not-declared` (« Ne se déclare pas : base d'un achat ou d'une correction — l'impôt
préalable se lit sur sa ligne de TVA —, ou ligne datée hors des jours d'inscription. ») — l'écran ne distingue pas
ces deux cas, faute du genre du code dans la réponse, et ne les recalcule pas (C-2-31). Elle s'ouvre d'elle-même par
le lien d'un avertissement bloquant (AC-6). Test Vitest : une ligne avertie et une ligne sans avertissement s'y
trouvent avec leur mention ; une ligne comptée n'y est pas, même nommée par `VAT_FORM_DECLARED_BASE_IGNORED`.

**AC-9 — Refus et états vides.** Aucune année réglée → message `vat-form-no-year` avec un lien vers *Paramètres* →
*TVA* (`/settings/vat`) — pour un non-Administrateur, sans lien et la phrase « demandez à l'administrateur »
(`vat-form-no-year-ask-admin`). Une période **indisponible** — choisie par défaut (AC-3), par l'adresse, ou rendue par
un `409 VAT_FORM_UNAVAILABLE` — affiche son motif : libellé `vat-form-unavailable-<motif en kebab>` (table
`VAT_FORM_UNAVAILABLE_LABELS` de `vat-form-labels.ts`, une entrée par valeur de `MotifFormulaireIndisponible::ALL`,
83-1a AC-2 : `year_not_set`, `not_registered`, `method_not_served`, `consideration_not_served`), le même libellé que
l'option désactivée de l'AC-3, et, pour `method_not_served`, la méthode de l'année (`vatMethodLabel`) avec la phrase
`vat-form-unavailable-later` (« Ce décompte n'est pas encore produit par Kesh. ») ; pour
`consideration_not_served`, le mode (`considerationLabel`) et la même phrase ; une période indisponible connue par la
liste n'appelle pas `…/form`. Période inexistante (`404 VAT_PERIOD_NOT_FOUND`) → l'adresse est normalisée vers le
choix par défaut. Toute autre erreur → message d'erreur commun (`errorMessageOf`,
`lib/shared/utils/error-message.ts:59`). Une période servie **sans aucune ligne** affiche le formulaire à zéro, avec
la phrase `vat-form-no-coded-line` (« Aucune ligne codée dans la période. Une écriture se compte au décompte dès
qu'elle porte un code TVA. ») — jamais un formulaire caché. Tests Vitest : aucune année (Administrateur, autre rôle) ;
409 de chaque motif ; défaut sans période disponible (année TDFN seule) ; 404 normalisé ; sans ligne.

**AC-10 — Exports.** Deux boutons, *PDF* et *CSV* (`vat-form-export-pdf`, `-csv`), appellent
`…/form/export?format=pdf|csv` (83-2a AC-1) par `apiClient.getBlob` (`lib/shared/utils/api-client.ts:655`) et
enregistrent le fichier **sous le nom que donne le serveur** (`parseContentDispositionFilename` puis `triggerDownload`,
`lib/shared/utils/download.ts:26`, `:65`, patron `audit-log.api.ts:49`) : aucun nom de fichier construit côté client
(repli si l'en-tête manque : `kesh-vat-form.<ext>`, constante, jamais affiché sans le serveur en temps normal). Un échec
s'affiche par `errorMessageOf`. Les boutons sont désactivés pendant le chargement et quand la période est
indisponible ; ils restent actifs avec un avertissement bloquant (l'export n'est jamais refusé pour un avertissement,
83-2a C-2-6). Place réservée : 83-5b y ajoute *XML* et sa case (commentaire repère `<!-- 83-5b : bouton XML -->`,
même rangée).

**AC-11 — Point de contact de 83-3b.** Sous le formulaire, un commentaire repère `<!-- 83-3b : section Concordance
-->` à l'endroit où 83-3b insérera sa section (une ligne d'import, une balise ; fiche 83-3, C-3-1). La vue expose à
cette section l'année et la période choisies (props `year`, `period`), rien d'autre ; la section n'est rendue que
pour une période servie (83-3b AC-1 : un `409` est montré par cet écran). Le repère se place **dans la branche où le
formulaire est affiché** (non dans celle d'un refus, d'un chargement ou d'un état vide), à la suite des exports et du
détail : 83-3b n'y ajoute qu'un import et une balise, sans sa propre condition.

### Libellés et garde

**AC-12 — Catalogues et G33 côté écran.** Clés neuves (quatre catalogues, bloc `# Story 83-2b`) : `nav-vat-form`,
`vat-form-title`, `vat-form-year`, `vat-form-period-provisional-suffix`, `vat-form-header-method`,
`vat-form-header-registered-days`, `vat-form-unavailable-<motif en kebab>` pour chaque valeur de
`MotifFormulaireIndisponible::ALL` (83-1a AC-2), `vat-form-unavailable-later`, `vat-form-warning-no-line`,
`vat-form-warning-show-uncounted`, `vat-form-detail-title`, `vat-form-detail-empty`, `vat-form-detail-total`,
`vat-form-uncounted-title`, `vat-form-uncounted-not-declared`, `vat-form-no-year`, `vat-form-no-year-ask-admin`,
`vat-form-no-coded-line`, `vat-form-export-pdf`, `vat-form-export-csv`, `vat-form-role-base`, `vat-form-role-tax`,
`vat-form-acquisition-single-line`,
colonnes du détail (`vat-form-column-date`, `-entry`, `-journal`, `-account`, `-code`, `-role`, `-debit`, `-credit`,
`-declared-base`, `-description`, `-contribution`, `-contribution-base`, `-contribution-tax`). Les clés de 83-2a
(période — dont `vat-form-period-label`, la légende du sélecteur de période, non doublée —, provisoire, sections,
colonnes `vat-form-column-box`, `-rate`, `-base`, `-tax`, `-amount`, `vat-form-supply-rate`, `vat-form-acquisition-rate`,
totaux `vat-form-box-<n>`, titres d'avertissement, `vat-form-pdf-not-fileable`, `vat-form-payable-rounded`) sont
réemployées, non doublées ; une clé à variables (`vat-form-period-*`) suit la garde
`lib/shared/i18n-entrees-a-variables.test.ts` (repli et quatre locales aux mêmes variables), et le repli français de
chaque clé égale sa valeur fr-CH (`i18n-repli-divergent-actif.test.ts`). `sitesTotal` de
`i18n-keys.test.ts` (`:1506`) **recompté** depuis la source par le test lui-même (jamais additionné de confiance),
commentaire daté de la story au patron des entrées voisines. **Les tables à clé composée sont des sites de gabarit**
(patron `vat-settings-labels.ts:66`, ``i18nMsg(`vat-settings-warning-${entry[0]}`…)``) : les quatre de cette story —
`vat-form-warning-` (`VAT_FORM_WARNING_LABELS`), `vat-form-unavailable-` (`VAT_FORM_UNAVAILABLE_LABELS`),
`vat-form-box-` (`VAT_FORM_BOX_LABELS`) et `vat-form-period-` (les quatre périodicités, `half-yearly` comprise) —
s'ajoutent, dans `i18n-keys.test.ts`, à `MOTIFS_DYNAMIQUES` (`:1583`, valeurs **en dur**), à `CARDINALITES` (`:1715`,
lues depuis la production quand une table l'exporte), à `SITES_GABARIT_ATTENDUS` (`:1824`) et à `ATTENDU.sitesGabarit`
(`:1533`, 18 → 22, recompté par la garde), avec leurs commentaires datés et les nombres écrits en toutes lettres dans
le fichier (titre du test « les 16 préfixes dynamiques sont déclarés, et leurs 18 sites confrontés », `:2047`, et les
docstrings « Les 16 préfixes dynamiques » et « Les 18 sites de gabarit » : 20 et 22, recomptés) ; **un seul site par
préfixe** : le libellé d'une période (option du sélecteur, AC-3, et titre de la période, AC-5) passe par une seule
fonction de `vat-form-labels.ts`, `vatFormPeriodLabel(periodicity, number, year)`, seul site du gabarit
`vat-form-period-` ; la table `MOTIFS_DYNAMIQUES['vat-form-warning-']` étant en dur, elle porte **d'emblée les huit
suffixes** des huit codes (ordre C-0-9, AC-6 ; 83-4a ne touche pas ce fichier ; repli de l'AC-6 si `ALL` compte six codes) — le test de cardinalité
(`:2039-2044`) en compare le **nombre** à `CARDINALITES['vat-form-warning-']`, écrite
`Object.keys(VAT_FORM_WARNING_LABELS).length` (table **exportée** de `vat-form-labels.ts`, patron des entrées lues
depuis la production, `:1715` et suivantes) ; les suffixes eux-mêmes se confrontent au catalogue par la couverture ; `nav-vat-form` s'inscrit à la famille `nav-`
de `FAMILLES_RESOLUES` (`:1756`) si la garde l'exige. Au gate de `front.sh`, ces cinq structures se relèvent depuis le
rouge de la garde, jamais s'additionnent de confiance. **G33 étendue** (`crates/kesh-api/tests/textes_coherents.rs`,
extracteur commun des tables TypeScript, `:2817`, patron G28 `:4841`) : (e) les clés de `VAT_FORM_BOX_LABELS`
égalent, **lu depuis les sources** (`CHIFFRES_COUVERTS`, `kesh-core/src/accounting/vat_codes.rs:694`, comme G33 (a) de
83-2a, aucune union recalculée), (`CHIFFRES_DU_FORMULAIRE` privé de `CHIFFRES_COUVERTS`) ∪ {`CHIFFRE_TOTAL_IMPOT_DU`,
`CHIFFRE_TOTAL_IMPOT_PREALABLE`}, dans les deux sens ; les constantes de `vat-form-labels.ts` (`VAT_FORM_BOX_TAX_DUE`,
`VAT_FORM_BOX_INPUT_TAX`, `VAT_FORM_BOX_PAYABLE`, `VAT_FORM_BOX_CREDIT`, `VAT_FORM_TAX_SECTION_FIRST_BOX`,
`VAT_FORM_OTHER_FLOWS_BOXES`, `VAT_FORM_TOTAL_BOXES`) égalent les constantes de `kesh-core` (`CHIFFRE_*`, dont celles de
289 et 299, noms relevés à l'étape 0) et de `kesh-report` qu'elles reflètent (AC-4) ; **l'extracteur lit des tables et
des listes sur une ligne** (`entrees_d_une_table`, `liste_sur_une_ligne`), non une constante entière : G33 gagne un
lecteur de constante entière sur une ligne (`export const NOM = 399;`), de la même famille, qui échoue fort (déclaration
introuvable, valeur illisible), avec son test d'extracteur au patron de `g24_l_extracteur_de_la_table_des_reason`
(`:2896`) ; (f) les clés de `VAT_FORM_WARNING_LABELS`
égalent `CodeAvertissementFormulaire::ALL`, dans les deux sens, chaque suffixe égal à celui de
`cle_du_titre_d_avertissement` (83-2a AC-7), et celles de `VAT_FORM_UNAVAILABLE_LABELS` égalent
`MotifFormulaireIndisponible::ALL`, dans les deux sens, chacune sa clé dans les quatre catalogues — si bien qu'une
story **postérieure** qui ajoute un code à `ALL` ajoute aussi son entrée à la table de l'écran (83-4a, développée
avant, n'en ajoute aucune : AC-6, C-0-9). Assertion positive adossée
(tables non vides) ; sonde négative au Dev Agent Record. Le renvoi des autres chiffres à `formBoxLabel` se teste en
Vitest (`vat-form-labels.test.ts`), non par G33.

### Manuel, E2E, captures

**AC-13 — Manuel utilisateur.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, § `sec:decompte-tva`
(`:521` et suivantes, jusqu'à la sous-section suivante) **réécrit** pour l'écran neuf (C-2-16) : où le trouver
(*Mensuel* → *Décompte TVA*), ce qu'il lit (les lignes **codées** du grand livre, datées de la période et des jours
inscrits — une facture validée dont l'écriture n'est pas codée ne compte à aucun chiffre, Q-1-2 ; les lignes d'une
TVA étrangère n'entrent pas au décompte suisse et le disent par un avertissement non bloquant), le choix de la
période et la période par défaut, « provisoire », **les périodes indisponibles et leur motif** (année non réglée,
période non couverte par une inscription, méthode TDFN ou taux forfaitaire, contre-prestations reçues — décomptes que
Kesh ne produit pas encore), les avertissements (bloquants ou non) et les lignes non comptées, le détail d'un chiffre
et ses liens, PDF et CSV ; le texte de l'ancien rapport (TVA due depuis les factures, alerte d'écart, « Limitation
actuelle (v0.3) ») est **retiré** — l'onglet *TVA* existe encore jusqu'à 83-6, et le manuel décrit le produit de la
release, où il n'existe plus. Une figure par état principal — au moins les captures `01`, `02`, `04` et `06` de
l'AC-15 — par la macro du manuel `\keshscreenshot{tva-decompte-<état>.png}{légende}` (`<état>` : le nom de la
capture sans son rang, `tva-decompte-detail-chiffre-3xx.png`) (patron du chapitre, `rapports-comptables.tex:42` ; sans le PNG, la
macro retombe sur `_placeholder.png` : le manuel paraîtrait terminé avec des figures vides), les PNG copiés dans
`docs/manual/fr/screenshots/` (versionnés, données de démonstration, C-2-36). Le `.tex` et ces PNG changent, **aucun
PDF commité** (`CLAUDE.md`, fichiers communs). `\label` inchangé (renvois existants). G25, G26, G29 vertes. Le chapitre est
achevé par 83-6.

**AC-14 — E2E neuf** `frontend/tests/e2e/vat-form.spec.ts`. Mise en place par l'API (patron
`journal-entry-vat-codes.spec.ts` : `seedTestState('with-company')` en `beforeAll`, `:30-31` ; jeu suisse
`POST /vat-codes/swiss-set`, `:138` ; inscription `CHE-109.322.551` et année `effective`, `quarterly`, `agreed`,
`:186-191` ; nettoyage par `retirerInscriptions`, `helpers/vat-settings`), deux années : l'année **précédente**
(périodes closes) et l'**année du jour** (`todayInZurich`, `helpers/api-fixtures.ts:527` ; période en cours
provisoire), plus une troisième, antérieure, en `net_tax_rate` (périodes indisponibles). Les codes se retrouvent
**par genre, chiffre et catégorie** (`GET /vat-codes`), jamais par leur nom (consigne de l'epic). Écritures **codées**
par `POST /journal-entries` dans un trimestre clos de l'année précédente : une vente au taux normal avec sa ligne de
TVA, une diminution (code de chiffre 235), un achat avec impôt préalable ; et, pour l'avertissement bloquant, une
vente codée avec sa ligne de TVA au premier trimestre de l'année précédente, puis l'inscription **reportée** au
lendemain de son écriture par `PUT /vat-settings/registrations/{id}` (corps : les champs de l'inscription **et sa
`version`**, lue par `GET /vat-settings`, `routes/vat_settings.rs:727` ; un `reason` y est joint, l'API l'exigeant dès
qu'un avertissement d'exception tombe, `:436`) → `VAT_FORM_LINE_OUTSIDE_REGISTRATION` (83-1a AC-13) ; l'année en
`net_tax_rate` se règle de même avec son `reason` (patron `journal-entry-vat-codes.spec.ts:337`, qui emploie l'année
suivante ; l'année antérieure ne s'emploie que si l'API l'admet, sinon l'année suivante, constatée au développement et
écrite au Dev Agent Record). Un **seul test séquentiel**, `workers: 1` et état partagé (patron `:125`). Parcours : (0) avant toute mise en place : état « aucune année réglée » avec lien (Administrateur) ; (1) la
navigation mène à `/vat`, la période par défaut est celle que donne la règle de l'AC-3, **calculée dans le test**
depuis `todayInZurich` et la liste `GET /vat-periods/{year}` (aucune date en dur) ; (2) 200, 3xx, 400, 500 affichés et
**égaux au JSON de `…/form`** lu par l'API dans le même test ; (3) clic sur le 3xx → détail, totaux base et impôt =
ligne du chiffre, clic sur le numéro d'écriture → la vue de l'écriture, ligne surlignée, **Retour** → le même détail ;
(4) période de l'année du jour → bandeau provisoire ; (5) période de l'avertissement → bloc en tête (`alert`), lien
vers les lignes non comptées, la ligne y figure ; (6) PDF et CSV téléchargés (`page.waitForEvent('download')`), nom
`suggestedFilename()` égal au `Content-Disposition` de la même route lue par l'API, CSV commençant par le BOM et
l'en-tête de 83-2a ; (7) période de l'année TDFN → option désactivée, motif affiché, adresse forcée → même motif ;
(8) un trimestre sans écriture → formulaire à zéro et `vat-form-no-coded-line` ; (9) axe à zéro violation, état
peuplé ; (10) rôle Consultation (`helpers/api-fixtures.ts:32`) : l'écran s'ouvre, sans lien vers les réglages dans
l'état vide. Spec ajoutée à la liste de `e2e.sh` du gate ; `docs/testing.md` § des échecs attendus inchangé.

**AC-15 — Captures (thème clair).** Prises par la spec (fonction locale `capturePath`, patron
`journal-entry-vat-codes.spec.ts:34`), une par état : `01-formulaire-periode-close`, `02-detail-chiffre-3xx`,
`03-periode-provisoire`, `04-avertissement-bloquant-et-lignes-non-comptees`, `05-aucune-annee-reglee` (Administrateur,
avec lien), `06-periode-indisponible`, `07-periode-sans-ligne-codee`, `08-navigation-mensuel` ; rangées dans
`kesh-gate-logs/epic-tva/epic-83/e832b/captures/`, jointes au Dev Agent Record et au prompt de revue ; les figures du
manuel en sont tirées (copiées sous `docs/manual/fr/screenshots/tva-decompte-<état>.png`, AC-13). La langue de l'interface est celle de l'installation (`KESH_LANG`, servie avec les messages,
`lib/shared/utils/i18n.svelte.ts:31-47`) : le gate E2E tourne en français, si bien que les libellés allemands se
vérifient en Vitest (AC-4) et non par une capture (C-2-32).

## Tâches

- [x] T0 — Étape 0 : relire les types et constantes **livrés** par 83-1a, 83-1b, 83-2a et 83-4a (`FormulaireTva` et sa
  sérialisation, la liste des périodes, `CHIFFRE_*`, `CHIFFRE_TOTAL_IMPOT_*`, `cle_du_titre_d_avertissement`, clés
  `vat-form-*` du catalogue, les **huit** codes de `CodeAvertissementFormulaire::ALL` et leurs huit titres) et noter tout écart au Change Log, ligne lue citée.
- [x] T1 — `lib/features/vat-form/` : types (miroir du `FormulaireTva` de 83-1a et de la liste des périodes de 83-1b ;
  types de réglage importés de `vat-settings.types.ts`), API (`getVatPeriods`, `getVatForm`, `downloadVatForm`),
  `vat-form-url.ts` et tests, `vat-form-labels.ts` (tables, constantes d'une ligne, `vatFormWarningTitle`,
  `vatFormPeriodLabel`) et tests,
  `vat-form-sum.ts` (`sumAmounts`) et tests.
- [x] T2 — `VatFormScreen.svelte`, `VatFormWarnings.svelte`, `VatFormBoxDetail.svelte`, `VatFormUncounted.svelte`,
  `VatFormLinesTable.svelte` (AC-3 à AC-11) et tests Vitest (états : peuplé, provisoire, avertissements, détail,
  lignes non comptées, refus, vide, de-CH, défaut).
- [x] T3 — Page `routes/(app)/vat/`, entrée de navigation, titre d'onglet.
- [x] T4 — Catalogues (AC-12), `sitesTotal` et les structures des sites de gabarit de `i18n-keys.test.ts` relevés par
  la garde, G33 (e)(f) et son lecteur de constante entière.
- [x] T5 — Manuel (AC-13) : le `.tex` et les PNG de `docs/manual/fr/screenshots/`.
- [x] T6 — E2E et captures (AC-14, AC-15).
- [x] T7 — Gates au dernier commit de code : `front.sh 2b final` ; gate ciblé `binary(textes_coherents)` par
  `lourd.sh` ; E2E partiel `vat-form.spec.ts` (`e2e.sh 2b final <port>`), et `reports*.spec.ts` (non-régression des
  Rapports, encore servis) ; pas de nextest complète requise (aucun fichier Rust de production touché ; la garde est
  un test), sauf si la G33 touche un fichier de `kesh-core`.

## Dev Notes

- **Ce que la page lit** : les deux routes de 83-1b et l'export de 83-2a ; **aucun calcul** côté client hors des
  sommes de contrôle du pied de détail (qui ne remplacent aucun chiffre : elles s'affichent, et un test vérifie
  qu'elles égalent le chiffre) ; aucune répartition des lignes recalculée (la répartition est dans `contributions`).
- **Montants** : chaînes décimales de l'API, formatées par `formatReportAmount` ; aucune conversion en `number` pour
  calculer (somme du pied : centimes entiers via `BigInt`, ou une aide existante de `lib/shared/utils/` — jamais de
  flottant ; jusqu'à quatre décimales).
- **Navigation, Retour** : patrons des Epics 55 et 56 (`reports-url.ts`, `return-scroll.svelte.ts`, `EntryLink`,
  `lib/features/reports/navigating.test-helper.svelte.ts`) ; le lien d'écriture s'ouvre dans le même onglet.
- **Réglages TVA réservés à l'Administrateur** (`routes/(app)/settings/vat/+page.ts`, `authState.currentUser?.role
  !== 'Admin'`) : le lien de l'AC-9 n'est rendu qu'à lui. `GET /vat-settings` est ouvert à tous les rôles
  (`crates/kesh-api/src/lib.rs:1366`, routes authentifiées) : le sélecteur d'années marche pour tous.
- **Contre-passation dans la même période** (Q-1-7, Q-2-3) : la vente au 200 et sa contre-passation au 235 s'affichent
  telles que le formulaire les rend ; aucun « netting » à l'écran.
- **Diminutions (décision du décideur TVA du 2026-12-06, Q-1-3 et Q-1-8, calcul de 83-1a)** : une diminution hérite
  du code de la ligne diminuée — une exportation diminuée (code `EXPORT` négatif) réduit le 200 et le 220, jamais le
  235 ; le code de chiffre 235 est réservé aux ventes imposables ; une diminution d'une vente ancienne va au chiffre et
  au taux anciens tant que le formulaire les porte. L'écran rend donc **toute** ligne de `suppliesPerRate`, chiffre
  ancien compris (une ligne 302 à 7,7 % peut côtoyer les lignes 303 d'un formulaire de 2024), sans liste de chiffres
  recopiée, et un 220 réduit tel quel ; rien à calculer à l'écran.
- **Société** : celle de la session (routes sans identifiant de société, 83-1b AC-7) ; aucun état de société dans
  l'adresse.
- **Epic 82** (en parallèle) touche le manuel de la TVA et ses écrans : à l'intégration, relire ensemble le
  § `sec:decompte-tva` et les sections de l'Epic 82 (fichier d'epic, « Fichiers communs »).

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `vat-form-url.test.ts` | lecture et écriture, invalides ignorés, `rate` par valeur, `build(parse(u)) === u` (exemples) |
| `vat-form-sum.test.ts` | somme exacte à quatre décimales (rendue à quatre, sans arrondi), négatifs, valeur illisible → `null`, liste vide |
| `vat-form-labels.test.ts` | chiffre d'un code → `formBoxLabel` ; total → `vat-form-box-<n>` ; 3xx → catégorie et taux ; catégorie sans clé ; avertissements et motifs complets ; répartition des `figures` en sections |
| `VatFormScreen.test.ts` (et tests des composants) | peuplé (sections, ordre, 500/510, arrondi), provisoire, avertissements (alert/status/rien, compte par avertissement, sans `lineId`), détail (sommes = chiffre, deux colonnes 3xx, liens `EntryLink`), lignes non comptées (avertie, non avertie, comptée exclue), refus (aucune année : Admin/autre, 409 ×4, 404), défaut (clos, provisoire, aucune disponible), vide, de-CH, exports (nom du serveur, désactivés si indisponible), lectures (aucune relecture de `…/form` au détail, réponses tardives de `…/form` et de `…/vat-periods` ignorées, recherche du défaut sans `year` qui lit plusieurs années, qui passe une année à période seulement provisoire, repli provisoire, recherche abandonnée par un choix), code de 83-4a (non bloquant, sans lien) |
| `textes_coherents.rs` | G33 (e), (f) |
| `vat-form.spec.ts` | AC-14, captures AC-15 |

**Angle mort assumé (revue de code P1, L7)** : le détail désigne un chiffre par (`box`, `rate`), alors que le serveur range
`suppliesPerRate` et `acquisitions` par (chiffre, taux, catégorie). Deux catégories au même taux sur un même chiffre
fusionneraient leurs contributions au détail, et `detailTarget` ouvrirait la première ligne. Aucun cas avec les taux
suisses (une catégorie par taux et par chiffre) ; à rouvrir si un jeu de codes en pose deux.

## Choix autonomes et questions produit

- **C-2-8** — Page à part `/vat`, *Mensuel* → *Décompte TVA*, et non un onglet des *Rapports* : la période d'un
  décompte se choisit par année de TVA et numéro de période, non par exercice et dates (`reports-url.ts`,
  `ClassicTab`, exige `fiscalYearId`) ; l'Epic 84 (décomptes déposés) y trouvera sa place. Alternative : onglet
  *TVA* refait dans les Rapports (sélecteur étranger aux autres onglets).
- **C-2-9** — Période par défaut : la dernière close disponible de l'année la plus récente qui en porte une (recherche
  année par année, arrêtée à la première, AC-3) ; sinon la dernière disponible ; sinon (validation P1)
  la dernière période commencée de l'année la plus récente non future, affichée avec son motif. Alternative : la
  période du jour (toujours provisoire, rarement celle qu'on déclare).
- **C-2-13** — Libellés : `vat-codes-box-*` réemployées pour les chiffres d'un code (par `formBoxLabel`),
  `vat-form-box-*` pour les totaux, catégorie et taux pour 3xx/38x ; une seule table par sorte, G33 dans les deux sens.
- **C-2-15** — Détail d'un chiffre sous le formulaire, état dans l'adresse (`box`, `rate`) ; lignes non comptées dans
  une section à part, repliée.
- **C-2-16** — Le § `sec:decompte-tva` du manuel est réécrit dès 83-2b pour l'écran neuf ; 83-6 l'achève.
- **C-2-30** *(validation P1)* — L'écran en cinq composants (vue, avertissements, détail, lignes non comptées, tableau
  de lignes commun) : 83-3b ajoute le motif des corrections au détail et ses messages aux avertissements sans
  réécrire la vue (exigence de la mère : « détail d'un chiffre en composant »). Sans effet sur le comportement.
- **C-2-31** *(validation P1)* — Une ligne sans contribution qu'aucun avertissement ne nomme porte une seule mention
  (« base d'un achat ou d'une correction, ou ligne hors des jours d'inscription ») : la réponse ne porte pas le genre
  du code, et l'écran ne recalcule rien. Alternatives : lire `GET /vat-codes` pour distinguer (second appel, règle
  recopiée) ; ajouter un champ au formulaire (change l'API de 83-1a). Réversible.
- **C-2-32** *(validation P1)* — Pas de capture en allemand : la langue de l'interface est celle de l'installation
  (`KESH_LANG`), le gate E2E tourne en français ; le rendu allemand se vérifie en Vitest. Alternative : un second
  backend de recette en `KESH_LANG=de` (coût d'un montage pour une seule image).
- **C-2-33** *(validation P1)* — Chiffre d'acquisition à plusieurs taux : l'écran garde les lignes par taux et dit,
  sans la calculer, que la ligne unique du portail est au PDF et au XML (`merge_acquisitions` n'existe que côté
  serveur). Alternatives : un champ de la ligne fusionnée dans `FormulaireTva` (change l'API de 83-1a) ; un calcul en
  TypeScript (seconde écriture de la règle de la crate). Réversible.
- **C-2-34** *(validation P2)* — Les nombres de structure de l'écran (399, 479, 500, 510, bornes des sections, **et les
  totaux sans contribution 289, 299, 500, 510**) sont des constantes d'une ligne de `vat-form-labels.ts`, lues par G33
  (e) grâce à un lecteur de constante entière de même famille que `liste_sur_une_ligne` ; la somme du pied des détails
  est `sumAmounts` (`vat-form-sum.ts`), bâtie sur `parseUnits`/`formatUnits` de la réconciliation, exportée pour 83-3b.
  Alternatives : déplacer `parseUnits` sous `lib/shared/utils/` (touche un autre epic) ; déduire les totaux de « aucune
  contribution » (un chiffre à zéro n'aurait alors plus de détail). Sans effet sur le comportement. Réversible.
- **C-2-35** *(validation P2 ; précisé en P3)* — Le formulaire se relit à chaque changement du couple (année,
  période), sans cache, et seulement alors ; ouvrir ou fermer un détail ne relit rien : chaque lecture de `…/form`
  écrit une trace `report.generated`, et l'écran n'a pas à en écrire une par clic. Une réponse de `…/form` ou de
  `…/vat-periods/{year}` qui ne correspond plus à l'état courant est ignorée (reprise croisée) ; la recherche du défaut, qui lit d'autres années
que celle de l'état, se garde par un jeton de recherche invalidé par tout choix (précisé en P4). Alternative : relire à
  chaque changement d'adresse (une trace par clic). Réversible.
- **C-2-36** *(validation P2)* — Les figures du manuel sont des PNG versionnés sous `docs/manual/fr/screenshots/`
  (macro `\keshscreenshot`, patron du chapitre), tirés des captures de l'AC-15 ; la règle « aucun PDF commité » ne
  vise pas les PNG. Alternative : laisser le `_placeholder` (manuel à figures vides). Sans effet sur le comportement.
- **Q-2-3** — Une écriture contre-passée **dans la même période** apparaît au 200 et au 235 (Q-1-7) : le mainteneur
  veut-il qu'on la « nette » à l'écran ? Suivi : non (le formulaire de 83-1 fait foi).

## Dépendances

| Story | Ce que 83-2b en attend, sous ce nom (contrôle à l'étape 0, ligne lue citée au Change Log) | État |
|---|---|---|
| **83-1a** | `FormulaireTva` sérialisé en `camelCase` (`period { year, number, periodicity, calendarFrom, calendarTill, from, till, provisional }`, `method`, `consideration`, `roundPayableTo5ct`, `figures [{ box, amount }]`, `suppliesPerRate` et `acquisitions [{ box, category, rate, base, tax }]`, `totals { taxDue, inputTax, payable, payableRounded, acquisitionBase, acquisitionTax }`, `lines [… contributions [{ box, rate, part, amount }]]`, `warnings [{ code, lineId?, category?, date?, box?, expected?, found?, blocking }]`) ; `CHIFFRES_DU_FORMULAIRE`, `CHIFFRE_*` (400, 900, 910, 500, 510) ; `CodeAvertissementFormulaire::ALL` ; `MotifFormulaireIndisponible::ALL` | drafted (validation) |
| **83-1b** | `GET /api/v1/vat-periods/{year}` (liste, AC-3) et `…/{period}/form` (AC-7), tous rôles ; `409 VAT_FORM_UNAVAILABLE` (`details.reason`, `details.method`), `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR` | drafted (validation) |
| **83-2a** | `…/form/export?format=pdf\|csv` et son `Content-Disposition` ; clés `vat-form-*` (période, provisoire, sections, colonnes, totaux, titres d'avertissement `vat-form-warning-<suffixe>`, `vat-form-pdf-not-fileable`, `vat-form-payable-rounded`, `vat-form-acquisition-mixed-rates`) ; `cle_du_titre_d_avertissement` ; `CHIFFRE_TOTAL_IMPOT_DU`, `CHIFFRE_TOTAL_IMPOT_PREALABLE` (`kesh-report`) ; G33 (a) à (d) | drafted (validation P1) |
| 81-1b | `formBoxLabel`, `vat-codes-box-<n>` | done |
| 81-3 | `GET /vat-settings`, `periodicityLabel`, `considerationLabel`, `/settings/vat` | done |
| 56-5 | `EntryLink.svelte`, `entryHref(entryId, lineId)` | done |
| 83-3b, 83-5b | consomment les composants (AC-1, AC-6, AC-7), la surface exportée (`vatFormWarningTitle`, `sumAmounts`, le type `VatFormPeriod`, AC-1), le repère de concordance (AC-11) et la place du bouton *XML* (AC-10) | aval |
| **83-4a** (développée **avant** 83-2b, C-0-9) | ses deux codes dans `CodeAvertissementFormulaire::ALL` (huit au total) et leurs deux titres `vat-form-warning-non-deductible-not-split`, `vat-form-warning-correction-negative` aux quatre catalogues (83-4a AC-10) ; 83-2b écrit d'emblée les huit entrées de `VAT_FORM_WARNING_LABELS` et les huit suffixes de `MOTIFS_DYNAMIQUES['vat-form-warning-']` (AC-6, AC-12, G33 (f)) ; 83-4a ne touche pas le frontend | ready-for-dev |
| 83-6 | pose la redirection de `/reports?tab=vat` vers `/vat` (83-6 AC-4) et achève le manuel | aval |

## Notes de version

Voir la fiche mère.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-83/e832b/` : `vitest-rouge-2.log`, `vitest-rouge-3.log` (rouges),
`vitest-vert-4.log`, `vitest-warn-2.log`, `vitest-i18n-1.log`, `vitest-i18n-2.log`, `check-1.log`, `g33.log`,
`g33-sonde-negative.log`, `clippy.log`, `final.log` (nextest complète), `manuel-taux.log`, `textes-apres-manuel.log`,
`final/` (gate frontend), `e2e-1/`, `e2e-2/`, `e2e-final/`, `e2e-final-2/` ; captures dans `e832b/captures/`.

### Completion Notes List

**Étape 0 (T0) — lignes lues, à la tête `b98f13f9b` (83-4a fusionnée)** :
- `FormulaireTva` (`crates/kesh-core/src/accounting/vat_form.rs:810`), `camelCase`, `roundPayableTo5ct` (`:816`),
  `figures`/`suppliesPerRate`/`acquisitions`/`totals`/`lines`/`warnings`, plus `corrections` et `nonDeductible` (83-4a,
  `:830-835`, toujours sérialisés) ; `Contribution { box, rate, part, amount }` (`:525`), `part` en minuscules ;
  `AvertissementFormulaire` (`:682`) : `lineId`, `category`, `date`, `box`, `expected`, `found` facultatifs, `blocking`.
  Montants et taux en chaînes (`rust_decimal`, `serde-str`, `crates/kesh-core/Cargo.toml:21`). Écart : aucun.
- `CodeAvertissementFormulaire::ALL` (`vat_form.rs:608`) compte **neuf** codes, non huit : le neuvième,
  `VAT_FORM_RATE_OF_OTHER_PERIOD`, posé par la revue de code de 83-4a (Q-4a-1, C-4a-14) ; son titre
  `vat-form-warning-rate-of-other-period` est aux quatre catalogues (fr-CH `:5402`). La table de l'écran et
  `MOTIFS_DYNAMIQUES['vat-form-warning-']` portent donc **neuf** entrées (reprise croisée « 83-2b (de 83-4a…) »).
- `MotifFormulaireIndisponible::ALL` (`vat_form.rs:342`) : `year_not_set`, `not_registered`, `method_not_served`,
  `consideration_not_served`. `CHIFFRES_DU_FORMULAIRE` (`:109`, 19 chiffres), `CHIFFRE_PREALABLE_CHARGES` 400 (`:82`),
  `CHIFFRE_DEDUCTIONS` 289 (`:78`), `CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE` 299 (`:80`), `CHIFFRE_IMPOT_DU` 500 (`:98`),
  `CHIFFRE_AVOIR` 510 (`:100`), `CHIFFRE_SUBVENTIONS` 900 (`:102`), `CHIFFRE_AUTRES_FONDS` 910 (`:104`) ;
  `CHIFFRE_TOTAL_IMPOT_DU` 399 et `CHIFFRE_TOTAL_IMPOT_PREALABLE` 479 (`crates/kesh-report/src/pdf/vat_form.rs:45`, `:49`) ;
  `CHIFFRES_COUVERTS` (`crates/kesh-core/src/accounting/vat_codes.rs:716`).
- Liste des périodes : `PeriodesDeLAnnee` / `PeriodeDeLaListe` (`crates/kesh-api/src/services/formulaire_tva.rs:187`,
  `:201`) ; `cle_du_titre_d_avertissement` (`:291`). Refus `409 VAT_FORM_UNAVAILABLE` (`details { reason, year, period,
  method? }`, `crates/kesh-api/src/errors.rs:1057`) et `404 VAT_PERIOD_NOT_FOUND` (`:1064`).
- Clés de 83-2a au catalogue (fr-CH `:5357-5395`) : réemployées sans doublon.

**Reprises croisées appliquées (`reprises-croisees.md`)** :
- « 83-2b : garde contre la réponse tardive de `…/form` et `…/vat-periods` » — appliquée : `fetchForm` ignore toute
  réponse dont le couple n'est plus celui de l'état ; la liste demandée par le sélecteur n'est appliquée que si son année
  est encore celle de l'état ; la recherche du défaut se garde par un jeton (`searchToken`) que tout choix invalide.
  Tests : deux changements rapides de période, d'année, choix posé pendant la recherche.
- « 83-2b (ordre C-0-9) : huit codes d'emblée » et « 83-2b (de 83-4a, Q-4a-1) : un neuvième code » — appliquées :
  **neuf** entrées dans `VAT_FORM_WARNING_LABELS` et `MOTIFS_DYNAMIQUES['vat-form-warning-']` ; G33 (f) les égale à
  `ALL`, dans l'ordre. 83-4a n'a pas touché le frontend.
- « 83-3b : nommer `sumAmounts`, `vatFormWarningTitle`, balise dans l'entrée de `VatFormWarnings.svelte` ; type
  `VatFormPeriod` » — surface posée et exportée sous ces noms ; l'entrée d'un avertissement est rendue en un seul
  `{#each}` (aucun `snippet`).
- « 83-3b : garde de réponse tardive sans le piège de 83-2b P4 M1 » — le jeton ne garde que la recherche ; les
  réponses de `…/form` et du sélecteur se comparent à l'état courant.
- « Fin d'epic : `onRetryAccounts` obligatoire sur `JournalEntryForm`… » — sans objet ici : l'écran ne monte ni
  `JournalEntryForm`, ni `ConversionAssistant`, ni `VatPurchaseAssistant`, ni `AccountAutocomplete` (à recontrôler à la
  fusion de `main` de fin d'epic, `sitesTotal` à recompter alors).
- Décisions du décideur TVA (Q-1-3, Q-1-8) : l'écran rend toute ligne de `suppliesPerRate`, chiffre ancien compris, sans
  liste recopiée ; rien à calculer.

**Réalisé** : page `/vat` (*Mensuel → Décompte TVA*, tous rôles, titre d'onglet), dossier `lib/features/vat-form/`
(cinq composants, API, types, URL, libellés, somme), catalogues des quatre locales (bloc `# Story 83-2b`, 42 clés par locale, recomptées),
gardes i18n relevées, G33 (e)(f) et son lecteur de constante entière, manuel (§ `sec:decompte-tva` réécrit, quatre
figures), E2E `vat-form.spec.ts` (huit captures). `grep -rn '@html' frontend/src/lib/features/vat-form` : vide.

**Tests d'abord** : `vat-form-url`, `vat-form-sum`, `vat-form-labels` rouges sur l'absence des modules
(`vitest-rouge-2.log`, 3 fichiers en échec ; le premier essai `vitest-rouge-1.log` échouait sur l'outillage — tsconfig
de SvelteKit non synchronisé —, non sur les tests), puis verts (27). Les quatre fichiers de composants rouges sur
l'absence des composants (`vitest-rouge-3.log`), puis verts ; le test de-CH est resté rouge jusqu'aux catalogues
(`vitest-vert-3.log`, 75/76).

**Gates réellement exécutés** (dernier commit de code `de0f12b0f`, qui ne change que les libellés de la spec E2E ;
gates complets à `76da89a28`) :
- `cargo fmt --all -- --check` : vert.
- `lourd.sh 2b clippy cargo clippy --workspace --all-targets -- -D warnings` : vert (à `7b371f089` + correctifs
  frontend seulement depuis).
- Gate ciblé `binary(textes_coherents)` (`place.sh 1 nextest.sh 2b g33`) : 53/53 ; sonde négative (entrée
  `VAT_FORM_RATE_OF_OTHER_PERIOD` retirée, `VAT_FORM_BOX_TAX_DUE = 398`, clé `479` retirée) : G33 (e)(f) rouge sur les
  trois écarts, fichier restauré (`g33-sonde-negative.log`).
- Nextest complète (`place.sh 1 nextest.sh 2b final`, à `76da89a28`) : **7947 exécutés, 7946 passés, 1 échec, 24
  ignorés** — l'échec, `kesh-db repositories::vat_rates::tests::le_manuel_cite_les_taux_poses_par_kesh`, exigeait une
  ligne « \textbf{TVA due} : la TVA facturée » portant les taux, retirée avec l'ancien texte du manuel ; phrase vraie
  pour l'écran neuf rétablie dans le § (commit docs), test relancé seul : 1/1 (`manuel-taux.log`) ; `textes_coherents`
  relancé après le manuel : 53/53. Aucun fichier de `crates/kesh-db/` modifié.
- Gate frontend (`front.sh 2b final`, à `76da89a28`) : check 0 erreur (31 avertissements préexistants, aucun dans
  `vat-form`), lint-i18n-ownership vert, **Vitest 7495 tests (424 fichiers)**, build vert.
- E2E partiel (`place.sh 1 e2e.sh 2b e2e-final 3835`, à `76da89a28`) : `vat-form.spec.ts` et les dix `reports*.spec.ts`
  — **41 passés, 0 échec** ; puis `vat-form.spec.ts` seul au commit `de0f12b0f` (`e2e-final-2`) : **1 passé** ; les quatre figures du manuel
  sont tirées de cette dernière série de captures. Avant : `e2e-1` rouge (exercice de l'année précédente déjà porté par
  le préréglage, création refusée en chevauchement → création conditionnelle), `e2e-2` vert.
- Axe (wcag2a, wcag2aa) sur `main`, état peuplé : zéro violation (étape 9 de l'E2E).

**Écarts à la fiche** :
- Neuf codes d'avertissement et non huit (Q-4a-1, voir T0).
- Clés `vat-form-warnings-no-line` et `vat-form-warnings-show-uncounted` au lieu de `vat-form-warning-…` (C-2b-1) ;
  trois clés de plus (C-2b-4).
- T7 prescrivait « pas de nextest complète requise » ; le prompt l'exige au dernier commit de code : jouée (elle a
  trouvé la garde du manuel ci-dessus).
- `docs/api-external.md` non modifié : la story ne change aucune route (le renvoi `<!-- 83-2 : retirer … -->` vise le
  retrait de l'ancien rapport, 83-6).
- `i18n-libelle-en-dur.test.ts` relevé aussi (205 → 209 candidates, `conforme` 183 → 187 : les quatre fonctions
  `*Label` de `vat-form-labels.ts`), non nommé par la fiche.

**Choix** : C-2b-1 à C-2b-9 au registre (`epic-83-choix-autonomes.md`). **Questions produit** : aucune neuve.

### File List

- `frontend/src/lib/features/vat-form/VatFormScreen.svelte` (neuf)
- `frontend/src/lib/features/vat-form/VatFormWarnings.svelte` (neuf)
- `frontend/src/lib/features/vat-form/VatFormBoxDetail.svelte` (neuf)
- `frontend/src/lib/features/vat-form/VatFormUncounted.svelte` (neuf)
- `frontend/src/lib/features/vat-form/VatFormLinesTable.svelte` (neuf)
- `frontend/src/lib/features/vat-form/vat-form.api.ts`, `vat-form.types.ts`, `vat-form-labels.ts`, `vat-form-url.ts`,
  `vat-form-sum.ts` (neufs)
- `frontend/src/lib/features/vat-form/VatFormScreen.test.ts`, `VatFormWarnings.test.ts`, `VatFormBoxDetail.test.ts`,
  `VatFormUncounted.test.ts`, `vat-form-labels.test.ts`, `vat-form-url.test.ts`, `vat-form-sum.test.ts` (neufs)
- `frontend/src/lib/features/vat-form/vat-form.test-helper.ts`, `vat-form-page.test-helper.svelte.ts` (neufs, tests)
- `frontend/src/routes/(app)/vat/+page.svelte`, `+page.ts` (neufs)
- `frontend/src/routes/(app)/+layout.svelte` (entrée de navigation)
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/vat-form.spec.ts` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `crates/kesh-api/tests/textes_coherents.rs` (G33 (e)(f), lecteur de constante entière)
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- `docs/manual/fr/screenshots/tva-decompte-formulaire-periode-close.png`, `tva-decompte-detail-chiffre-3xx.png`,
  `tva-decompte-avertissement-bloquant-et-lignes-non-comptees.png`, `tva-decompte-periode-indisponible.png` (neufs)
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-2b-1 à C-2b-9)
- `_bmad-output/implementation-artifacts/83-2b-formulaire-ecran.md` (cette fiche)

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 15 AC, choix C-2-8, C-2-9, C-2-13, C-2-15, C-2-16, question Q-2-3.
- 2026-12-06 — **Validation P1** (passe complète, modèle A ; première passe) : **0 CRITICAL, 0 HIGH, 11 MEDIUM,
  9 LOW**, tous de la rédaction d'origine (aucune remédiation antérieure). Lignes recontrôlées à la tête
  `8b9957951`. Remédié dans la fiche : avertissements comptés **par avertissement** et clés en kebab
  `vat-form-warning-<suffixe>` de 83-2a (C-2-21), et non « par code, nombre de lignes » ; renvoi aux lignes non
  comptées réservé aux codes bloquants (un code non bloquant ne nomme pas de ligne non comptée), entrées par
  avertissement avec lien d'écriture (attendu de 83-3b) ; détail d'une ligne 3xx/38x en deux colonnes et deux totaux
  (base, impôt) au lieu d'une somme mêlée ; bornes des sections et totaux par constantes nommées gardées par G33 (e),
  plus de seuil « < 300 » ni de composition des totaux (`vat-form-total-of` retirée) ; ligne non comptée sans
  avertissement (base hors des jours inscrits) couverte par une mention unique (C-2-31) ; défaut quand aucune période
  n'est disponible (TDFN, taux forfaitaire, reçues, non inscrit) et année d'adresse non réglée ; manuel : périodes
  indisponibles et leurs motifs, TVA étrangère, factures non codées ; E2E déterministe (avertissement bloquant par
  inscription reportée, codes retrouvés par genre et chiffre, étapes pour les captures 05 à 07, défaut calculé depuis
  la date du jour) ; capture allemande retirée (langue d'installation, C-2-32) ; composants extensibles nommés
  (C-2-30) ; chiffre d'acquisition à plusieurs taux : mention de la ligne unique du portail, sans calcul
  côté écran (consigne « 383 agrégé », C-2-33). LOW remédiés : périodicité en kebab et libellés `periodicityLabel`/`considerationLabel` réemployés, règle
  500/510 et arrondi en valeur absolue comme au PDF, `rate` comparé par valeur, tests d'aller-retour par exemples,
  libellés de rôle, clés à variables, changement d'année, boutons d'export désactivés sur période indisponible,
  dépendances 83-1a/83-1b/83-2a et redirection de 83-6 explicitées. Choix neufs C-2-30 à C-2-33 (numérotés au-delà des choix de 83-2a, dont la P2 a pris C-2-23 pendant cette passe ; C-2-9 précisé).
  Incohérences relevées dans d'autres fiches (au rapport, non corrigées ici). Statut laissé `drafted`.
- 2026-12-06 — **Validation P2** (passe complète, modèle A ; deuxième passe) : **0 CRITICAL, 0 HIGH, 5 MEDIUM,
  10 LOW** avant remédiation (P1 : 11 MEDIUM, 9 LOW ; la sévérité baisse, aucun signal de découpage : quatre modules).
  Remédiations de la P1 relues au code (M1 à M11, C-2-30 à C-2-33) : justes, sauf deux recyclages — la P1 a nommé les
  constantes de structure sans les totaux 289 et 299 ni l'extracteur de G33 qui ne lit pas une constante (M2), et a
  nommé les composants sans la surface que 83-3b réemploie (M5) ; les trois autres MEDIUM viennent de la conception
  d'origine. Remédié : les tables à clé composée sont des sites de gabarit de `i18n-keys.test.ts` (`MOTIFS_DYNAMIQUES`,
  `CARDINALITES`, `SITES_GABARIT_ATTENDUS`, `sitesGabarit`, famille `nav-`), que la fiche ne citait pas (AC-12, T4) ;
  constantes d'une ligne, `VAT_FORM_TOTAL_BOXES` (289, 299, 500, 510 : les boutons ne se déduisent plus d'une table
  ambiguë, 200 est un bouton) et lecteur de constante entière pour G33 (e), qui lit `CHIFFRES_COUVERTS` comme 83-2a
  (AC-4, AC-7, AC-12, C-2-34) ; figures du manuel par `\keshscreenshot` et PNG de `docs/manual/fr/screenshots/`, et non
  « seul le `.tex` change » (AC-13, AC-15, C-2-36) ; le formulaire ne se relit que par (année, période), non à chaque
  ouverture de détail (une trace `report.generated` par lecture), réponse périmée ignorée (AC-2, C-2-35) ; surface
  exportée pour 83-3b — `sumAmounts` (`vat-form-sum.ts`, sur `parseUnits`/`formatUnits` de la réconciliation, qui
  existent, alors que la fiche renvoyait à une aide de `lib/shared/utils/` qui n'existe pas), `vatFormWarningTitle`,
  snippet `detail` des avertissements (AC-1, AC-6, AC-7). LOW remédiés : `period` sans `year`, `goto` en `replaceState`,
  `rate` gardé en chaîne ; clés de 83-2a réemployées (colonnes, `vat-form-supply-rate`, `vat-form-acquisition-rate`,
  `vat-form-period-label` au lieu d'une clé `vat-form-period` doublon) et en-tête de la vue ; E2E (`version`, `reason`,
  année TDFN, test séquentiel) ; fixture à deux lignes `tax` pour une base et chiffres 302/303 ; repère de 83-3b dans la
  branche du formulaire ; aucun `{@html}` ; contribution d'une ligne = somme de ses contributions du (chiffre, taux,
  part) ; six codes d'avertissement aujourd'hui, huit après 83-4a, qui ajoute ses entrées à la table de l'écran
  (reprise croisée). Choix neufs C-2-34 à C-2-36. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p2.md`. Statut laissé `drafted` (cinq MEDIUM : une passe de plus).
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `5cc70f5df`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW** avant remédiation, tous
  remédiés. Justes au code : les cinq structures de `i18n-keys.test.ts` (`:1506`, `:1533`, `:1583`, `:1715`, `:1756`,
  `:1824`) et la règle d'expansion des préfixes (`clesDemandees`, `:1931`) ; `CHIFFRES_COUVERTS` (`vat_codes.rs:694`,
  14 chiffres) : (19 − 14) ∪ {399, 479} = les sept clés de `VAT_FORM_BOX_LABELS` ; `entrees_d_une_table` (`:2817`),
  `liste_sur_une_ligne` (`:2872`), `g24_l_extracteur_de_la_table_des_reason` (`:2896`) ; PNG du manuel versionnés
  (`git ls-files docs/manual/fr/screenshots` : 27) et macro `\keshscreenshot` qui retombe sur `_placeholder`
  (`user-manual.tex:15-21`) ; `parseUnits`/`formatUnits` exportées (`group-settlement.ts:38`, `:57`) et import entre
  dossiers de `features/` d'usage courant ; `goto` (`reports/+page.svelte:1180`). MEDIUM : (1) le `snippet` `detail` de
  `VatFormWarnings.svelte` posé par la P2 contredit 83-3b, qui appelle `VatFormWarningDetail` par une balise dans
  l'entrée (83-3b AC-9 et sa liste de fichiers) : propriété restée vide et non exercée — retirée, l'entrée est le point
  d'insertion (AC-6) ; (2) la reprise croisée « réponse tardive de `…/form` **et** de `…/vat-periods` » n'était appliquée
  qu'à `…/form` — étendue aux listes de périodes et à la recherche du défaut, avec tests (AC-2, C-2-35 précisé). LOW :
  `sumAmounts` rendue par `formatUnits(somme, 4)` (le défaut arrondit au centime) et comparée par valeur ; forme des
  constantes (`readonly number[]`, sans `as const`, que le motif de `liste_sur_une_ligne` ne lit pas) ; « seules
  écritures » contredit par les clés de `VAT_FORM_BOX_LABELS` (reformulé) ; nombres en toutes lettres du titre du test
  (`:2047`) et des docstrings, un seul site du gabarit `vat-form-period-` (`vatFormPeriodLabel`) ; suffixes de 83-4a
  aussi dans `MOTIFS_DYNAMIQUES` en dur ; type nommé `VatFormPeriod` ; « une fois par couple » lu comme un cache
  (reformulé : relu à chaque changement du couple) ; nom et choix des figures du manuel (`tva-decompte-<capture sans
  rang>`, au moins 01, 02, 04, 06). Valeurs grepées dans la fiche (`snippet`, `type \`period\``, `une fois par`,
  `seules écritures`) : seules restent les entrées historiques du Change Log. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p3.md`. Statut laissé `drafted` (deux MEDIUM : une passe de plus).
- 2026-12-06 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `3eaa3c7e4`, relues au code de la tête, plus les reprises croisées visant 83-2b) : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Justes au code : `parseUnits`/`formatUnits`
  (`group-settlement.ts:38`, `:57` : `formatUnits(u, 4)` n'arrondit pas, le défaut à deux décimales arrondit) ;
  `liste_sur_une_ligne` (`textes_coherents.rs:2872-2876`) lit `export const NOM: readonly number[] = [..];` (la partie
  `[^\n]*?=` absorbe le type) ; titre `:2047` et docstrings `:1539`, `:1809` de `i18n-keys.test.ts` (16 → 20, 18 → 22 :
  quatre préfixes à un site chacun) ; `VatFormPeriod`, `vatFormWarningTitle`, `sumAmounts` conformes à 83-3b (AC-9,
  l. 115, 199). MEDIUM : (1) la garde « réponse de `GET /vat-periods/{year}` dont l'année n'est plus celle de l'état »,
  écrite en P3, rendait **aveugle** la recherche de la période par défaut de l'AC-3, qui tourne sans `year` dans
  l'adresse et lit d'autres années — remédié : garde du sélecteur d'année distincte d'un jeton de recherche invalidé
  par tout choix, deux tests (AC-2, C-2-35) ; (2) l'ordre C-0-9 (83-4a développée avant 83-2b) n'était pas appliqué :
  « six codes, huit après 83-4a » et 83-4a qui ajoute ses entrées — remédié : huit entrées d'emblée dans
  `VAT_FORM_WARNING_LABELS` et huit suffixes dans `MOTIFS_DYNAMIQUES['vat-form-warning-']`, 83-4a en dépendance
  amont (en-tête, AC-6, AC-12, T0, § Dépendances), repli si l'étape 0 trouve `ALL` à six. LOW : `vatFormPeriodLabel`
  nommée aux AC-3 et AC-5 (et non seulement à l'AC-12) ; somme du pied affichée par `formatReportAmount` (arrondi à
  deux décimales à l'affichage, comme le chiffre), liste vide → `"0.0000"` ; test d'un code non bloquant de 83-4a.
  Valeurs grepées (`six`, `huit`, `snippet`, `type period`, `une fois par`) : seules restent les entrées historiques
  du Change Log. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p4.md`. Statut laissé `drafted` (deux
  MEDIUM : une passe de plus).
- 2026-12-06 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `e58d121fd`, relues au code de la tête et contre 83-1a, 83-1b et 83-4a — `ready-for-dev` —, et le registre
  C-0-9) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Justes au code et cohérentes :
  `parseUnits`/`formatUnits` (`group-settlement.ts:38`, `:57`), `formatReportAmount` (`reports.api.ts:310`) ; les deux
  codes de 83-4a non bloquants (83-4a AC-4, AC-5, C-4-10) et leurs titres (83-4a AC-10) ; ordre C-0-9 (registre,
  l. 304) ; aucun préfixe `vat-form-` dans `PREFIXES_A_COUVERTURE_CLOSE` (`i18n-keys.test.ts`), si bien que les titres
  posés par 83-4a sans frontend ne rougissent pas ; lignes `:1506`, `:1533`, `:1583`, `:1715`, `:1756`, `:1824`,
  `:2039-2044` relues. MEDIUM : le critère d'arrêt de la recherche de la période par défaut — « s'arrête à la première
  qui répond », écrit à l'AC-3 et repris par le test neuf de la P4 — se lisait « première réponse reçue » : en janvier,
  l'année neuve n'ayant qu'une période provisoire, l'écran l'aurait choisie au lieu de la période close de l'année
  précédente (contre C-2-9), sans qu'aucun test le voie — remédié : arrêt à la première année qui porte une période
  disponible close, repli provisoire retenu en chemin, deux tests (année seulement provisoire, repli). LOW : résidu
  « une story qui ajoute un code à `ALL` (83-4a) » de l'AC-12 (83-4a n'en ajoute aucune) ; repli « `ALL` à six » qui
  ne disait rien de `MOTIFS_DYNAMIQUES` ; « le test de cardinalité la compare à la table de production » précisé
  (nombre, par `CARDINALITES` lue de `VAT_FORM_WARNING_LABELS` exportée). Valeurs grepées (`qui répond`, `(83-4a)
  ajoute`, `six`, `huit`) : seules restent les entrées historiques du Change Log. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p5.md`. Statut laissé `drafted` (un MEDIUM : une passe de plus).
- 2026-12-06 — **Validation P6 (ciblée sur la P5)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `fb266a206`, relues au code de la tête et contre 83-1b, C-2-9 et la garde `i18n-keys.test.ts`) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation, tous remédiés. Justes et cohérentes : règle d'arrêt (année portant une
  période `available` et `provisional: false`, repli provisoire retenu en chemin, second repli sans période disponible ;
  accord avec l'AC-3, C-2-9 et l'E2E de l'AC-14, qui calcule la règle sur deux années) et ses deux tests (AC-2, table
  des tests) ; résidu de l'AC-12 (« story postérieure ») ; repli `ALL` à six étendu à `MOTIFS_DYNAMIQUES` (AC-6, AC-12 ;
  T0 en huit) ; `CARDINALITES['vat-form-warning-']` par `Object.keys(VAT_FORM_WARNING_LABELS).length`, patron relu à
  `i18n-keys.test.ts:1715-1729` et test `:2038-2044` (compare la longueur de la table en dur à la cardinalité). LOW :
  C-2-9 muet sur la recherche année par année ; l'exportation de `VAT_FORM_WARNING_LABELS` (nécessaire à la garde) dite
  seulement à l'AC-12, non à l'AC-6 — remédiés. Valeurs grepées (`s'arrête`, `qui répond`, `six`, `huit`,
  `CARDINALITES`) : seules restent les entrées historiques du Change Log. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-2b-validate-p6.md`. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées : **Q-1-3 et Q-1-8 tranchées** (calcul de 83-1a) —
  une diminution hérite du code de la ligne diminuée (exportation négative au 200 et au 220, jamais au 235 ; 235
  réservé aux ventes imposables), une diminution d'une vente ancienne au chiffre et au taux anciens tant que le
  formulaire les porte. Dev Notes : l'écran rend toute ligne de `suppliesPerRate`, chiffre ancien compris. Aucune
  mention « Q-1-8 ouverte » ni « diminution d'une exportation au 235 » n'était dans la fiche ; aucun AC changé. Statut
  inchangé.
- 2026-12-07 — **Développement** (modèle A, `bmad-dev-story`, non interactif) : écran `/vat` (*Mensuel → Décompte TVA*),
  cinq composants, API, URL, libellés, somme ; catalogues (42 clés par locale) ; `sitesTotal` 4449 → 4517,
  `sitesGabarit` 18 → 22, quatre préfixes dynamiques, candidates de `i18n-libelle-en-dur.test.ts` 205 → 209, relevés par
  les gardes ; G33 (e)(f) et lecteur de constante entière ; § `sec:decompte-tva` réécrit, quatre figures ; E2E
  `vat-form.spec.ts`. Étape 0 : `CodeAvertissementFormulaire::ALL` à **neuf** codes (`vat_form.rs:608`, Q-4a-1), neuf
  entrées posées. Choix C-2b-1 à C-2b-9. Commits `7b371f089`, `76da89a28`, `de0f12b0f` (code), puis docs. Gates au Dev
  Agent Record. Statut `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 10 LOW** ; prémisses
  relues au code avant correction (`VatFormScreen.svelte`, `vat_form.rs:985-991`) : aucun rejet, aucun renvoi en issue
  (les dix LOW sont du périmètre, corrigés en un lot). **Corrigés.** M1 : `requestedKey` remis à `null` sur chaque
  chemin de `applyUrl` qui quitte le couple sans lire `…/form` (année hors liste, liste non lue, période hors liste,
  période indisponible) : le Retour relit la période et ne reste plus sur « Chargement… » (deux tests Vitest, rouges
  sans le correctif). M2 : `listErrors[y]` retiré avant chaque relecture de liste, `searchError` remis à `null` au choix
  d'une année (deux tests, rouges sans le correctif). M3 : manuel `sec:decompte-tva` — la ligne étrangère est écartée du
  décompte suisse, sans lien, et non « comptée » ; parenthèse de l'AC-6 corrigée dans cette fiche. M4 : figure
  `tva-decompte-detail-chiffre-3xx.png` régénérée, et l'E2E remonte en haut de page avant **chaque** capture
  (`capturer()`) ; les figures `…avertissement-bloquant-…` et `…periode-indisponible.png` régénérées pour la même
  raison (la 04 aurait pris l'en-tête collant, le lien de la L5 faisant défiler). L1 : texte neutre de
  `vat-form-unavailable-later` dans les quatre locales (« Ce décompte n'est pas encore produit par Kesh. »). L2 : un 404
  sur la période que la liste donne déjà par défaut affiche l'erreur au lieu de « Chargement… » (test). L3 :
  `exportError` effacé à chaque lecture de période (test). L4 : le montant s'ajoute au nom accessible des boutons de
  chiffre (test). L5 : le lien « voir les lignes non comptées » ouvre la section, la fait défiler et lui donne le focus
  (test). L6 : manuel (boutons des chiffres non totaux, impôt seul sur une ligne 3xx/38x ; troisième repli de la
  période par défaut). L7 : angle mort écrit aux Dev Notes. L8 : `vat-form.api.test.ts` (nom du serveur, repli
  `kesh-vat-form.<format>`). L9 : l'E2E vérifie la restitution du défilement au Retour. L10 : taux du titre du détail
  par `formatReportAmount` ; suffixe « (provisoire) » retiré d'une période indisponible (test). Valeurs grepées :
  `vat-form-unavailable-later`, `pas encore produit`, `laisse la ligne comptée`, `FOREIGN_LINE_IGNORED` — copies
  traitées (catalogues, fiche, manuel) ; les autres occurrences sont des entrées historiques ou des tests justes.
  **Gates, au dernier état du code** : `cargo fmt --check` vert ; `clippy --workspace --all-targets -D warnings` vert
  (`clippy-p1.log`) ; nextest COMPLÈTE (`final2`, un fichier du manuel est lu par des tests de `kesh-db`) : 7947
  exécutés, 7947 passés, 24 ignorés ; `front.sh` (`final2`) : check, lint-i18n-ownership, test:unit **7505 passés
  (425 fichiers)**, build, tous verts — lancé avant la dernière retouche de `vat-form.spec.ts` (helper `capturer`), que
  couvrent `npm run check` rejoué (0 erreur) et l'E2E ; E2E partiel `vat-form.spec.ts` : 1 passé, avant (`e2e-p1`) et
  après (`e2e-p1b`) la retouche. Vitest ciblé du dossier `vat-form` : 87 passés avec le correctif ; sans le correctif de
  `VatFormScreen.svelte` (version d'avant), 9 tests rouges (M1 ×2, M2 ×2, L2, L3, L4, L5, L10), `p1-vitest-rouge.log`.
  Fichiers de production touchés : `VatFormScreen.svelte`, `VatFormBoxDetail.svelte`, quatre catalogues. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-2b-review-p1.md`.
- 2026-12-07 — **Revue de code P2 (ciblée sur la remédiation de la P1)** (passe complète, modèle B ; une seule lentille) :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW**, tous du périmètre. Prémisses relues au code puis corrigées : **L-A** (deux
  lectures du même couple en vol, la plus lente écrasait la plus récente : garde `requestedKey === key` seule dans
  `fetchForm`) — jeton de lecture `readToken` comparé à la réponse, en plus de la clé ; **L-B** (copies de la phrase
  `vat-form-unavailable-later`) — deux replis Svelte et AC-9 de la fiche alignés sur « Ce décompte n'est pas encore
  produit par Kesh. », test qui asserte la phrase complète ; **L-C** (manuel : « pour chacun… le lien ») — reformulé
  « selon l'avertissement, la date, la catégorie et, quand une ligne est visée, le lien vers son écriture » ;
  **L-D** (`exportError` survivant à une période indisponible et à un export en vol) — effacé dans `applyUrl` quand le
  couple change, et le résultat d'un export dont le couple n'est plus courant est ignoré ; **L-E** (test L9 en « au
  moins le défilement moins 5 px », informatif, aucun remède exigé) — rien. Rejetés : aucun. Renvoyés en issue : aucun.
  Reste signalé par la passe, sans effet visible et laissé tel quel : `listErrors[y]` écrit au rejet d'une année qui
  n'est plus celle de l'état (effacé au retour sur `y`). Valeurs grepées : « cette méthode n » (code, fiche, tests,
  catalogues, manuels : plus aucune occurrence de l'ancienne phrase). Tests : quatre Vitest neufs (L-A, L-B, L-D ×2),
  tous rouges sans le correctif de `VatFormScreen.svelte` (`p2-rouge.log`), verts avec. Gates passés : Vitest du dossier
  `vat-form` ; `front.sh 2b final3` (check 0 erreur, lint-i18n-ownership PASS, Vitest 7509 passés, build) ; nextest
  complète `place.sh 1 nextest.sh 2b final3` : 7947 exécutés, 7947 passés, 24 ignorés (le manuel a changé) ; E2E
  `vat-form.spec.ts` : 1 passé. Pas de clippy ni de fmt Rust : aucun fichier Rust touché. Fichiers de production
  touchés : `VatFormScreen.svelte`. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-2b-review-p2.md`.

- **Revue de code P3** (2026-12-07, passe ciblée sur le lot des LOW `28a47908c`, modèle A) : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 2 LOW — boucle de revue terminée. P3-L1 sans remède (erreur exacte) ; P3-L2 (boutons d'export grisés après
  un changement de période pendant un export, antérieur et cosmétique) proposé en issue P4. Trend : P1 complète
  0/0/4/10 → P2 ciblée 0/0/0/5 → P3 ciblée 0/0/0/2. Gate final à `28a47908c` : nextest complète 7947/7947, front.sh
  vert (Vitest 7509), E2E `vat-form.spec.ts` 1/1. Statut : done.
